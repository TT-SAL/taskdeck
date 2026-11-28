#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use mimalloc::MiMalloc;
use std::sync::Arc;

use task_deck::{color, deck::{self, Deck}, initialization::{self, App, Config, get_check_and_set_config}, paths::AppDirs, phone, subscriptions, sync, tasks, ui::{TaskApp, TaskAppConfig}, weather::get_weather};
use winit::event_loop::{ControlFlow, EventLoop};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    #[cfg(not(debug_assertions))]
    task_deck::panic_abort::abort_on_panic();
    // `TaskDeck --import-check <folder>` (SYNC.md §9 step 4): no window; the
    // report and the genesis hash printed, exit 0, or 1 with the failure.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(task_deck::import_check::FLAG) {
        let (code, text) = task_deck::import_check::run_args(&args[1..]);
        use std::io::Write as _;
        let mut out = std::io::stdout();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
        std::process::exit(code);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        pollster::block_on(run());
    }
}

async fn run() {    
    let event_loop = EventLoop::new().unwrap();
    let proxy = event_loop.create_proxy();

    event_loop.set_control_flow(ControlFlow::Wait);

    // Every file the app touches hangs off these two folders, resolved once here
    // rather than from the working directory (which the launcher controls, and
    // which differs per platform — see `paths`).
    let dirs = AppDirs::resolve();

    let Config { start_in_fullscreen, coordinates, background, enable_fps_counter, window_size_startup, calendar_weeks_to_show, selected_monitor_name, mut selected_colorscheme_id, three_day_weather, background_image_tint_percent, background_blur_percent, background_light_percent, ui_scale_percent, phone_server_enabled, phone_server_port, mut phone_token, phone_bind_address, phone_public_url: _, frame_cap_fps, server_url, server_token: _ } = get_check_and_set_config(&dirs.config_file());

    // Collected non-fatal startup recovery messages (e.g. quarantined corrupt
    // files), surfaced in the error window once the UI is up.
    let mut startup_errors: Vec<String> = Vec::new();

    // The phone view's token is minted once and then kept: it is the secret in
    // the link on the phone, and a link that changed at every start would be
    // no link at all. Minted whether or not the view is on, so turning it on
    // later in Settings has a link to show straight away.
    if phone_token.is_empty() {
        phone_token = phone::generate_token();
        if let Err(e) = initialization::write_config_value(&dirs.config_file(), "phone_token", phone_token.clone()) {
            startup_errors.push(format!(
                "Could not save the phone view's key, so the phone link will change at the next start:\n{e}"
            ));
        }
    }

    // The phone view's request queue. Its thread sends; the UI thread serves
    // (`TaskApp::serve_phone_requests`), woken through the same proxy the
    // weather thread uses.
    let (phone_tx, phone_rx) = std::sync::mpsc::channel();

    // Wakes the event loop from another thread: the weather thread, the phone
    // view's server, and the sync engine all use it.
    let wake: phone::Wake = {
        let proxy = proxy.clone();
        Arc::new(move || {
            let _ = proxy.send_event(());
        })
    };

    let background_options = dirs.background_options();

    // Same treatment for the colour schemes: a corrupt file falls back to the
    // default scheme (inserted below) rather than panicking at boot.
    let mut colorschemes = match color::read_colorschemes(&dirs.data) {
        Ok(schemes) => schemes,
        Err(e) => {
            startup_errors.push(tasks::quarantine_corrupt_file(
                &dirs.data,
                "colorschemes.json",
                e.as_ref(),
            ));
            std::collections::HashMap::new()
        }
    };

    // The built-in palettes are (re)installed on every run, not seeded once into
    // an empty map: that way they are there after a wiped file, after an upgrade
    // from a version that didn't have them, and with the current colours rather
    // than whatever an old install happens to hold. Id 0 is COLORSCHEME ZERO, so
    // the untinted default look is unchanged.
    if color::install_builtins(&mut colorschemes, &mut selected_colorscheme_id) {
        if let Err(e) = color::save_colorschemes(&colorschemes, &dirs.data) {
            startup_errors.push(format!("Could not save the built-in colour schemes:\n{e}"));
        }
        // `install_builtins` may have moved a scheme off a reserved id; the
        // config has to follow, or the next run selects the built-in that took
        // its place.
        let _ = initialization::write_config_value(
            &dirs.config_file(),
            "selected_colorscheme_id",
            selected_colorscheme_id as i64,
        );
    }

    // A selection pointing at a scheme that is no longer there (hand-edited
    // file, deleted scheme) falls back to the untinted default rather than to
    // whatever `set_colorscheme` guesses later.
    if !colorschemes.contains_key(&selected_colorscheme_id) {
        selected_colorscheme_id = 0;
    }

    // The board: the data folder opened through the device runtime (stage
    // desktop, decision D1). With no sync configured it is local-only mode:
    // the core over today's plain files, which the facade reads and writes
    // in today's formats (device.md §9). Opened after the colour schemes are
    // settled, since the board's palette is read from them. The facade takes
    // the folder's lock itself; a second TaskDeck on it is warned about, as
    // before.
    //
    // This copy is no longer a client of a `taskdeck-server` (decision D4):
    // a configured server is said once, and the folder opens as its own board.
    if !server_url.is_empty() {
        startup_errors.push(format!(
            "This TaskDeck no longer keeps a copy of the board at {server_url}: the server setting is ignored, and this folder opens as its own board."
        ));
    }
    // A folder that was a server's replica is its own board again, as when
    // no server was set: the marker goes, and an outbox of edits meant for
    // that server is set aside.
    match sync::forget_replica(&dirs.data) {
        Ok(Some(note)) => startup_errors.push(note),
        Ok(None) => {}
        Err(why) => startup_errors.push(format!("Could not close this folder's replica state:\n{why}")),
    }
    let (board, problems) = Deck::open(deck::options(&dirs.data));
    startup_errors.extend(problems);
    if let Some(device) = board.device() {
        device.set_waker(Arc::clone(&wake));
    }
    // The home place is a board setting; the forecast follows it.
    let coordinates = board.home().unwrap_or(coordinates);

    // Today's calendars thread keeps fetching until the device's fetcher
    // exists (decision D5).
    let calendars = Some(subscriptions::start(board.subscriptions().to_vec(), board.overlay().clone(), Arc::clone(&wake)));

    let setup_config = TaskAppConfig {
        colorschemes,
        selected_colorscheme_id,
        board,
        dirs,
        background,
        background_options,
        coordinates,
        start_in_fullscreen,
        enable_fps_counter,
        calendar_weeks_to_show,
        selected_monitor_name: selected_monitor_name.clone(),
        three_day_weather,
        background_image_tint_percent,
        background_blur_percent,
        background_light_percent,
        ui_scale_percent,
        weather_service: get_weather(coordinates, Arc::clone(&wake)),
        calendars,
        startup_error: if startup_errors.is_empty() {
            None
        } else {
            Some(startup_errors.join("\n\n"))
        },
        phone_enabled: phone_server_enabled,
        phone_port: phone_server_port,
        phone_bind: phone_bind_address,
        phone_token,
        phone_tx,
        phone_rx,
        event_proxy: proxy,
        frame_cap_fps,
    };

    let mut task_app = TaskApp::new(setup_config);

    //Perform sort before initializing app
    task_app.summarize_calendar();

    let mut app = App::new(task_app, window_size_startup, selected_monitor_name);

    event_loop.run_app(&mut app).expect("Failed to run app");
}

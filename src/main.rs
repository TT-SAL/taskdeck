#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use mimalloc::MiMalloc;
use std::sync::Arc;

use task_deck::{color, deck::{self, Deck}, deck_sync, initialization::{self, App, Config, get_check_and_set_config}, paths::AppDirs, tasks, ui::{TaskApp, TaskAppConfig}};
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
    // `TaskDeck --data-folder`: the root and the data folder this build would
    // use, printed; nothing created; exit 0. A release build on Windows has no
    // console, so its output is read through a pipe there
    // (`.\TaskDeck.exe --data-folder | Out-String` in PowerShell).
    if args.first().map(String::as_str) == Some(task_deck::paths::DATA_FOLDER_FLAG) {
        let (code, text) = task_deck::paths::data_folder_args(&args[1..]);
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

    let Config { start_in_fullscreen, coordinates, background, enable_fps_counter, window_size_startup, calendar_weeks_to_show, selected_monitor_name, mut selected_colorscheme_id, three_day_weather, background_image_tint_percent, background_blur_percent, background_light_percent: _, ui_scale_percent, frame_cap_fps, presentation, trial_layout, trial_font, trial_glow, trial_text, trial_steady_cards, trial_panes, trial_neon, trial_skin, day_window } = get_check_and_set_config(&dirs.config_file());

    // Collected non-fatal startup recovery messages (e.g. quarantined corrupt
    // files), surfaced in the error window once the UI is up.
    let mut startup_errors: Vec<String> = Vec::new();

    // Wakes the event loop from another thread: the weather thread, the
    // calendars thread and the device runtime all use it.
    let wake: deck_sync::Wake = {
        let proxy = proxy.clone();
        Arc::new(move || {
            let _ = proxy.send_event(());
        })
    };

    // A first start, or an images folder with no picture in it, gets the
    // default photograph, so a new Mac or PC has a backdrop to show and to
    // choose (v2.0.1).
    dirs.seed_images(task_deck::ui::DEFAULT_BACKGROUND_NAME, task_deck::ui::DEFAULT_BACKGROUND_JPEG);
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
    let (board, problems) = Deck::open(deck::options(&dirs.data));
    startup_errors.extend(problems);
    if let Some(device) = board.device() {
        device.set_waker(Arc::clone(&wake));
    }
    // The home place is a board setting; the forecast follows it.
    let coordinates = board.home().unwrap_or(coordinates);

    // The calendars and the weather are the device runtime's threads now
    // (device.md §13; decision D5): the UI reads them from the facade.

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
        ui_scale_percent,
        startup_error: if startup_errors.is_empty() {
            None
        } else {
            Some(startup_errors.join("\n\n"))
        },
        event_proxy: proxy,
        frame_cap_fps,
        presentation,
        trial_layout,
        trial_font,
        trial_glow,
        trial_text,
        trial_steady_cards,
        trial_panes,
        trial_neon,
        trial_skin,
        day_window,
    };

    let mut task_app = TaskApp::new(setup_config);

    //Perform sort before initializing app
    task_app.summarize_calendar();

    let mut app = App::new(task_app, window_size_startup, selected_monitor_name);

    event_loop.run_app(&mut app).expect("Failed to run app");
}

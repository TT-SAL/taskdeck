//! The whole app without its window, for tests: frame by frame through a real
//! egui, on a board in a folder of its own, by a clock that the test sets.

use super::*;
use crate::board::Command;
use crate::initialization::get_check_and_set_config;
use crate::console::desk::Desk;
use chrono::TimeZone;
use egui::{Event, Modifiers, PointerButton};

struct Bench {
    ctx: Context,
    app: TaskApp,
    /// The machine's time in seconds, and the clock on the wall.
    time: f64,
    clock: DateTime<Local>,
    focused: bool,
    modifiers: Modifiers,
    /// How large the window is, in points of the system.
    size: egui::Vec2,
    /// Every text that the last frame has drawn, and where.
    texts: Vec<(String, Rect)>,
    _dir: tempfile::TempDir,
}

/// The parts of a text's place that a test aims for.
type Place = (f32, f32);

fn moment(text: &str) -> DateTime<Local> {
    let naive = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S").unwrap();
    Local.from_local_datetime(&naive).earliest().unwrap()
}

impl Bench {
    /// The app on a board that `make` has filled, with this screen's look.
    fn new(at: &str, make: impl FnOnce(&mut Deck)) -> Bench {
        Bench::with(at, "console", make)
    }

    fn with(at: &str, skin: &str, make: impl FnOnce(&mut Deck)) -> Bench {
        let dir = tempfile::tempdir().unwrap();
        let dirs = Bench::folders(&dir);
        for folder in [&dirs.data, &dirs.images] {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::write(dirs.config_file(), format!("trial_skin = \"{skin}\"\n")).unwrap();
        Bench::open(dir, moment(at), make)
    }

    fn folders(dir: &tempfile::TempDir) -> AppDirs {
        AppDirs { root: dir.path().into(), data: dir.path().join("taskdeck_data"), images: dir.path().join("images") }
    }

    /// Ends the app and starts it again on what it has left in its folder.
    fn restart(mut self) -> Bench {
        self.app.shutdown();
        drop(self.app);
        Bench::open(self._dir, self.clock, |_| {})
    }

    fn open(dir: tempfile::TempDir, clock: DateTime<Local>, make: impl FnOnce(&mut Deck)) -> Bench {
        let dirs = Bench::folders(&dir);
        crate::clock::SET.set(Some(clock));
        let config = get_check_and_set_config(&dirs.config_file());
        let (mut board, problems) = Deck::open(crate::deck::options(&dirs.data));
        assert!(problems.is_empty(), "{problems:?}");
        make(&mut board);
        let mut app = TaskApp::new(TaskAppConfig {
            colorschemes: HashMap::from([(0, ColorScheme::default_scheme())]),
            selected_colorscheme_id: 0,
            board,
            background_options: Vec::new(),
            dirs,
            background: config.background,
            coordinates: config.coordinates,
            start_in_fullscreen: false,
            enable_fps_counter: false,
            calendar_weeks_to_show: 5,
            selected_monitor_name: String::new(),
            three_day_weather: false,
            background_image_tint_percent: 30,
            background_blur_percent: 0,
            ui_scale_percent: 0,
            startup_error: None,
            wake: Arc::new(|| {}),
            frame_cap_fps: config.frame_cap_fps,
            presentation: config.presentation,
            trial_layout: config.trial_layout,
            trial_font: config.trial_font,
            trial_glow: config.trial_glow,
            trial_text: config.trial_text,
            trial_steady_cards: config.trial_steady_cards,
            trial_panes: config.trial_panes,
            trial_neon: config.trial_neon,
            trial_skin: config.trial_skin,
            days: config.days,
        });
        app.summarize_calendar();
        let ctx = Context::default();
        // As the window has it (`initialization`).
        ctx.options_mut(|options| options.max_passes = std::num::NonZeroUsize::MIN);
        app.init_with_context(&ctx);
        let mut bench = Bench { ctx, app, time: 1.0, clock, focused: true, modifiers: Modifiers::NONE, size: vec2(1920.0, 1080.0), texts: Vec::new(), _dir: dir };
        bench.quiet(3);
        bench
    }

    /// A frame, so many seconds after the last.
    fn after(&mut self, seconds: f64, events: Vec<Event>) {
        self.time += seconds;
        self.clock += chrono::Duration::microseconds((seconds * 1e6) as i64);
        crate::clock::SET.set(Some(self.clock));
        let mut input = egui::RawInput {
            events,
            time: Some(self.time),
            focused: self.focused,
            modifiers: self.modifiers,
            max_texture_side: Some(8192),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size / self.ctx.zoom_factor())),
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
        let app = &mut self.app;
        let output = self.ctx.run_ui(input, |ui| app.ui(ui));
        fn texts(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(text) => into.push((text.galley.text().into(), text.visual_bounding_rect())),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, into)),
                _ => {}
            }
        }
        self.texts.clear();
        output.shapes.iter().for_each(|clipped| texts(&clipped.shape, &mut self.texts));
    }

    /// The next frame.
    fn frame(&mut self, events: Vec<Event>) {
        self.after(1.0 / 60.0, events);
    }

    /// Frames in which nobody does anything.
    fn quiet(&mut self, frames: usize) {
        (0..frames).for_each(|_| self.frame(Vec::new()));
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown.contains(text))
    }

    /// Where a text is drawn, so many points from the left or more.
    fn text(&self, text: &str, from: f32) -> Place {
        let there = |(shown, at): &&(String, Rect)| shown.contains(text) && at.center().x >= from;
        self.texts.iter().find(there).unwrap_or_else(|| panic!("{text} is not shown: {:?}", self.texts)).1.center().into()
    }

    /// Keys, each let go in the next frame.
    fn keys(&mut self, keys: &[Key]) {
        for key in keys {
            self.frame(down(*key));
            self.frame(vec![pressed(*key, false)]);
            self.quiet(1);
        }
    }

    /// Words, as the keyboard writes them.
    fn types(&mut self, text: &str) {
        for letter in text.chars() {
            self.frame(vec![Event::Text(letter.into())]);
        }
        self.quiet(1);
    }

    fn click(&mut self, (x, y): Place) {
        self.frame(vec![Event::PointerMoved(pos2(x, y))]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
        }
        self.quiet(1);
    }

    fn desk(&self) -> &Desk {
        &self.app.console.desk
    }

    /// The board is changed, but not by this screen: it was another device.
    fn elsewhere(&mut self, command: Command) {
        self.app.board.apply(command).unwrap();
        self.app.after_board_change(false);
        self.quiet(2);
    }

    /// The names in the archive, the last first.
    fn archive(&self) -> Vec<&str> {
        self.app.board.archive.entries().iter().map(|row| row.name.as_str()).collect()
    }

    fn task(&self, name: &str) -> u64 {
        self.app.board.items.iter().find(|item| item.name == name).unwrap_or_else(|| panic!("no {name}")).id
    }
}

fn pressed(key: Key, pressed: bool) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }
}

/// A key as the window reports it, with the letter it writes.
fn down(key: Key) -> Vec<Event> {
    let letter = Some(key.name()).filter(|name| name.len() == 1).map(|name| Event::Text(name.to_lowercase()));
    std::iter::once(pressed(key, true)).chain(letter).collect()
}

/// Three tasks, by their names.
fn some_tasks(deck: &mut Deck) {
    for name in ["report", "essay", "letters"] {
        deck.apply(Command::QuickAdd { name: name.into(), deadline: None }).unwrap();
    }
}

/// Where the notes are.
fn notes() -> Place {
    let [x, y, ..] = side::notes_text();
    (x + 20.0, y + 8.0)
}

/// The second `f` forgets what the first has asked about, also when something
/// else has gone to the archive meanwhile; and nothing when that one has left.
#[test]
fn the_archive_forgets_what_it_asked_about() {
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
        some_tasks(deck);
        for (name, at) in [("report", "2026-12-18T09:00:00"), ("essay", "2026-12-18T10:00:00")] {
            let id = deck.items.iter().find(|item| item.name == name).unwrap().id;
            deck.apply(Command::Complete { id, at: Some(moment(at)) }).unwrap();
        }
    });
    assert_eq!(bench.archive(), ["essay", "report"]);
    bench.keys(&[Key::A, Key::J, Key::F]);
    assert!(bench.shows("press f again"), "{:?}", bench.texts);
    let letters = bench.task("letters");
    bench.elsewhere(Command::Complete { id: letters, at: Some(moment("2026-12-18T11:00:00")) });
    assert_eq!(bench.archive().len(), 3);
    bench.keys(&[Key::F]);
    assert_eq!(bench.archive(), ["letters", "essay"], "the report is gone for good");
    // What is asked about is put back on another device: there is nothing to
    // forget then.
    bench.keys(&[Key::F]);
    let row = bench.app.board.archive.entries().iter().find(|row| row.name == "essay").map(|row| (row.id, row.archived_at)).unwrap();
    bench.elsewhere(Command::Restore { id: row.0, archived_at: row.1 });
    bench.keys(&[Key::F]);
    assert_eq!(bench.archive(), ["letters"]);
}

/// What another device writes in the notes is there at once, also while the
/// keyboard is in them, unless something of one's own is not saved yet.
#[test]
fn notes_from_another_device_are_not_written_over() {
    let mut bench = Bench::new("2026-12-18T13:13:20", |_| {});
    bench.click(notes());
    assert!(bench.app.notes_focused);
    bench.types("eggs");
    bench.app.board.flush_notes_draft().unwrap();
    bench.quiet(2);
    assert_eq!((bench.app.board.notes_text().as_str(), bench.app.board.notes_unsaved()), ("eggs", false));
    bench.elsewhere(Command::SetNotes { text: "eggs\nmilk".into() });
    assert_eq!(bench.app.notes_input, "eggs\nmilk");
    bench.types("!");
    assert!(bench.app.notes_input.contains("milk") && bench.app.notes_input.contains('!'), "{:?}", bench.app.notes_input);
    bench.app.board.flush_notes_draft().unwrap();
    assert!(bench.app.board.notes_text().contains("milk"));
    // Shorter than where the cursor is, with all of it marked.
    bench.frame(vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]);
    bench.elsewhere(Command::SetNotes { text: "x".into() });
    bench.quiet(1);
    bench.types("y");
    assert!(["xy", "y"].contains(&bench.app.notes_input.as_str()), "{:?}", bench.app.notes_input);
    // One's own words that are not saved stand.
    bench.elsewhere(Command::SetNotes { text: "z".into() });
    bench.types("!");
    assert!(bench.app.notes_input.starts_with(['x', 'y']) && bench.app.notes_input.ends_with('!'), "{:?}", bench.app.notes_input);
}

/// Wherever the notes are clicked, what is typed next is written there, at
/// their end: also under the last line, and where there is none.
#[test]
fn a_click_anywhere_in_the_notes_writes_there() {
    let [x, y, w, h] = side::notes_text();
    for text in ["", "one", "one\ntwo\nthree\nfour\nfive\nsix\nseven"] {
        for down in [2.0, h / 2.0, h - 2.0] {
            let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
                some_tasks(deck);
                deck.apply(Command::SetNotes { text: text.into() }).unwrap();
            });
            bench.keys(&[Key::J]);
            bench.click((x + w / 2.0, y + down));
            bench.keys(&[Key::X]);
            assert_eq!((bench.app.notes_focused, bench.app.board.items.len(), bench.app.notes_input.len()), (true, 3, text.len() + 1), "{text:?} {down}");
            if text.len() < 4 {
                assert_eq!(bench.app.notes_input, format!("{text}x"), "{down}");
            }
            // A second click there leaves it as it is, and one beside it ends it.
            bench.click((x + w / 2.0, y + down));
            assert!(bench.app.notes_focused, "{text:?} {down}");
            bench.click((700.0, 1070.0));
            assert!(!bench.app.notes_focused, "{text:?} {down}");
        }
    }
}

/// Tab indents in the notes, and the next letters are for them, too.
#[test]
fn tab_stays_in_the_notes() {
    let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
    bench.click(notes());
    bench.types("ab");
    bench.keys(&[Key::Tab]);
    bench.types("c");
    bench.frame(vec![Event::Paste("\t1\r\n\t2".into())]);
    bench.types("d");
    assert_eq!((bench.app.notes_focused, bench.desk().line.open, bench.app.notes_input.as_str()), (true, false, "ab    c    1\n    2d"));
}

/// The screen does not go dark at once when it is switched to at night after
/// hours on another one; and what only wakes it puts the keyboard nowhere.
#[test]
fn the_night_begins_when_nobody_is_there() {
    let mut bench = Bench::with("2026-12-18T22:30:00", "leadlight", some_tasks);
    for n in 0..100 {
        bench.after(6.0, vec![Event::PointerMoved(pos2(400.0 + n as f32, 500.0))]);
    }
    bench.keys(&[Key::F4]);
    assert!(bench.app.skin().own_screen);
    bench.keys(&[Key::J]);
    bench.quiet(120);
    assert_eq!((bench.app.console.night.asleep(), bench.app.console.night.is_deaf()), (0.0, false));
    assert!(bench.desk().selected.is_some(), "the first key is heard");
    // Two hundred seconds later it sleeps. The pointer lies on the notes.
    bench.frame(vec![Event::PointerMoved(pos2(notes().0, notes().1))]);
    for _ in 0..200 {
        bench.after(1.0, Vec::new());
    }
    assert_eq!(bench.app.console.night.asleep(), 1.0);
    bench.click(notes());
    bench.quiet(120);
    assert_eq!((bench.app.console.night.asleep(), bench.app.notes_focused), (0.0, false));
    bench.keys(&[Key::K]);
    assert_eq!(bench.app.notes_input, "");
}

impl Bench {
    /// A place of the window where the board has what is wanted.
    fn place(&self, wanted: impl Fn(&crate::console::desk::Hit) -> bool) -> Place {
        let laid = self.app.console.laid.as_ref().unwrap();
        let mut places = (layout::BOARD_TOP..1080).step_by(3).flat_map(|y| (4..1448).step_by(6).map(move |x| (x as f32, y as f32)));
        places.find(|(x, y)| crate::console::hit::hit(&laid.board, &laid.scale, *x, *y).is_some_and(|hit| wanted(&hit))).expect("it is on the board")
    }

    fn button(&mut self, (x, y): Place, pressed: bool) {
        self.frame(vec![Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
    }

    /// The blocks of a task: their first minute, and how long they are.
    fn blocks(&self, name: &str) -> Vec<(u32, u32)> {
        use chrono::Timelike;
        self.app.board.items.iter().find(|item| item.name == name).unwrap().sessions.iter().map(|session| (session.start.hour() * 60 + session.start.minute(), session.minutes)).collect()
    }
}

fn on_a_block(hit: &crate::console::desk::Hit) -> bool {
    matches!(hit, crate::console::desk::Hit::Block { end: None, .. })
}

/// Three tasks, and a block of the first this evening.
fn a_block(deck: &mut Deck) {
    some_tasks(deck);
    let id = deck.items.iter().find(|item| item.name == "report").unwrap().id;
    deck.apply(Command::AddBlock { id, day: moment("2026-12-18T00:00:00").date_naive(), start: 1080, minutes: Some(120) }).unwrap();
}

/// A letter that follows a click into a field is written there, also when one
/// slow frame has both. On the board it would finish the task that is selected.
#[test]
fn a_letter_after_a_click_into_a_field_is_written() {
    let [x, y, _, h] = side::FIELD;
    for (field, place) in [("line", (x + 60.0, y + h / 2.0)), ("notes", notes())] {
        let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
        bench.keys(&[Key::J]);
        let pos = pos2(place.0, place.1);
        let click = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        bench.frame(vec![Event::PointerMoved(pos)]);
        bench.frame([vec![click(true), click(false)], down(Key::X), vec![pressed(Key::X, false)]].concat());
        bench.quiet(3);
        assert_eq!(bench.app.board.items.len(), 3, "{field}");
        let written = if field == "line" { &bench.desk().line.text } else { &bench.app.notes_input };
        assert_eq!(written, "x", "{field}");
    }
}

/// A block that is dragged is still held when the pointer leaves the window for
/// a moment, and is let go when another device has moved it meanwhile: put
/// down then, there would be two.
#[test]
fn a_drag_holds_what_it_took() {
    let mut bench = Bench::new("2026-12-18T13:13:20", a_block);
    let (x, y) = bench.place(on_a_block);
    let dragged = |bench: &Bench| bench.app.console.grabbed.as_ref().is_some_and(|grabbed| grabbed.drag.is_some());
    bench.frame(vec![Event::PointerMoved(pos2(x, y))]);
    bench.button((x, y), true);
    bench.frame(vec![Event::PointerMoved(pos2(x - 60.0, y))]);
    assert!(dragged(&bench));
    bench.frame(vec![Event::PointerGone]);
    bench.quiet(3);
    assert!(dragged(&bench));
    bench.frame(vec![Event::PointerMoved(pos2(x - 120.0, y))]);
    bench.button((x - 120.0, y), false);
    let moved = bench.blocks("report");
    assert!(moved.len() == 1 && moved[0].0 < 1080 && moved[0].1 == 120, "{moved:?}");

    let (x, y) = bench.place(on_a_block);
    bench.frame(vec![Event::PointerMoved(pos2(x, y))]);
    bench.button((x, y), true);
    bench.frame(vec![Event::PointerMoved(pos2(x + 60.0, y))]);
    assert!(dragged(&bench));
    let id = bench.task("report");
    bench.elsewhere(Command::MoveBlock { id, session: Some(0), day: moment("2026-12-19T00:00:00").date_naive(), start: 900, minutes: 120 });
    assert!(!dragged(&bench));
    assert_eq!(bench.desk().said.as_ref().map(|said| said.text.as_str()), Some("What was dragged has changed elsewhere and was let go"));
    bench.button((x + 60.0, y), false);
    bench.quiet(2);
    assert_eq!(bench.blocks("report"), [(900, 120)]);
}

/// A key that is held down stars once, and opens the sheet with all keys once.
#[test]
fn a_sign_that_is_held_down_counts_once() {
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
        deck.apply(Command::Create { kind: crate::board::Kind::Event, name: "party".into(), day: moment("2026-12-18T00:00:00").date_naive(), start: 1080, minutes: 60 }).unwrap();
    });
    bench.keys(&[Key::Tab]);
    let party = bench.task("party");
    for (sign, key) in [("*", Key::Quote), ("?", Key::Plus)] {
        // egui itself finds out that a key is held.
        for _ in 0..6 {
            bench.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::SHIFT }, Event::Text(sign.into())]);
        }
        bench.frame(vec![pressed(key, false)]);
    }
    assert_eq!((bench.app.console.marks.of_item(party).star, bench.desk().sheet), (true, true));
}

/// A menu on a day goes with its day at midnight.
#[test]
fn a_menu_does_not_go_over_midnight() {
    let mut bench = Bench::new("2026-12-18T23:59:58", some_tasks);
    bench.click(bench.place(|hit| matches!(hit, crate::console::desk::Hit::Day(5))));
    bench.app.console.menu = Some(Menu::Day { day: 1, at: [400.0, 400.0] });
    bench.quiet(1);
    assert!(bench.app.console.menu.is_some());
    bench.after(3.0, Vec::new());
    bench.quiet(1);
    assert!(bench.app.console.menu.is_none());
}

/// Whatever is written in a field, its layout has as many letters as it has
/// itself, in each of the typefaces a field is written in: egui counts by that,
/// and would end the app where a cursor is past the end.
#[test]
fn a_field_counts_its_letters() {
    let bench = Bench::new("2026-12-18T13:13:20", |_| {});
    let bits: Vec<char> = "שלוםمرحبaé\u{301}\u{5b0}\u{64e}👨👩\u{200d}\u{200b}\u{202e}\u{202b}\u{2067} bx日本\n\t\u{feff}ﬃ\u{fe0f}❤👍🏽\u{ad}\u{2028}.-3กำไทย".chars().collect();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |of: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % of as u64) as usize
    };
    let mut wrong = Vec::new();
    let _ = bench.ctx.run_ui(egui::RawInput::default(), |ui| {
        for n in 0..4_000 {
            // Each alone first, then any together.
            let text: String = bits.get(n).map_or_else(|| (0..1 + next(14)).map(|_| bits[next(bits.len())]).collect(), char::to_string);
            for (set, width) in [(look::words(15.0), f32::INFINITY), (look::set(look::WORD, 13.0), 300.0), (crate::skin::console::page::VALUE, f32::INFINITY), (look::set(look::MONO_SEMI, 10.0), f32::INFINITY)] {
                let galley = look::laid_out(ui, &text, set, Color32::WHITE, 17.0, width);
                if galley.end().index.0 != text.chars().count() {
                    wrong.push(format!("{text:?} {}", galley.end().index.0));
                }
            }
        }
    });
    assert!(wrong.is_empty(), "{} of them: {:?}", wrong.len(), wrong.iter().min_by_key(|text| text.len()));
}

/// Anything that is typed or pasted into a field of the settings, and every key
/// that edits: none of it ends the app.
#[test]
fn a_field_of_the_settings_takes_anything() {
    let written = |bench: &Bench| bench.app.console.page.as_ref().unwrap().open.writes.clone();
    let bits = ["שלום", "مرحبا", "é", "e\u{301}", "👨‍👩‍👧", "\u{200b}", "\u{202e}x", " ", "abc", "3h", "日本", "\r", "\n", "\t", ".", "mon 16", "\u{feff}", "ﬃ", "❤\u{fe0f}"];
    let edits = [Key::Delete, Key::Backspace, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End, Key::A, Key::Z, Key::Y, Key::K, Key::U, Key::W, Key::ArrowUp, Key::ArrowDown];
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
        deck.apply(Command::AddSubscription { name: "Uni".into(), url: "https://127.0.0.1:9/a.ics".into(), color: None }).unwrap();
    });
    bench.keys(&[Key::S]);
    while written(&bench).is_none() {
        bench.keys(&[Key::Tab]);
    }
    // Past the two letters and the list, to the words that star an event.
    bench.keys(&[Key::Tab, Key::Tab]);
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |of: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % of as u64) as usize
    };
    for _ in 0..600 {
        let events = match next(8) {
            0..=2 => {
                let text: String = (0..1 + next(3)).map(|_| bits[next(bits.len())]).collect();
                vec![if next(2) == 0 { Event::Paste(text) } else { Event::Text(text) }]
            }
            3..=6 => {
                bench.modifiers = [Modifiers::NONE, Modifiers::COMMAND, Modifiers::SHIFT, Modifiers::CTRL | Modifiers::COMMAND, Modifiers::ALT][next(5)];
                // Two in one frame, so that nothing mends the cursor between them.
                (0..2).map(|_| Event::Key { key: edits[next(edits.len())], physical_key: None, pressed: true, repeat: false, modifiers: bench.modifiers }).collect()
            }
            _ => vec![Event::Cut],
        };
        bench.frame(events);
        bench.modifiers = Modifiers::NONE;
        assert!(written(&bench).is_some());
    }
}

/// A plan that another device has made of the same tasks lies on top of the one
/// here. That is said, with what makes one plan of them again.
#[test]
fn a_second_plan_from_another_device_is_said() {
    let day = moment("2026-12-19T00:00:00").date_naive();
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
        some_tasks(deck);
        for (n, item) in deck.items.clone().iter().enumerate() {
            deck.apply(Command::SetEstimate { id: item.id, minutes: 60 }).unwrap();
            deck.apply(Command::AddBlock { id: item.id, day, start: 600 + 60 * n as i32, minutes: Some(60) }).unwrap();
        }
    });
    let said = |bench: &Bench| bench.desk().said.as_ref().map(|said| said.text.clone());
    assert_eq!(said(&bench), None);
    let ids: Vec<u64> = bench.app.board.items.iter().map(|item| item.id).collect();
    for (n, id) in ids.iter().enumerate() {
        bench.app.board.apply(Command::AddBlock { id: *id, day, start: 900 + 60 * n as i32, minutes: Some(60) }).unwrap();
    }
    bench.app.after_board_change(false);
    bench.quiet(2);
    assert_eq!(said(&bench).as_deref(), Some("Planned on another device, too: 3 tasks have more time than they need · g makes one plan of it"));
}

/// No key gets lost on the page with the settings, however many come in one
/// frame: Tab goes through its boxes, buttons and fields, one for each press.
#[test]
fn every_tab_counts_on_the_page_with_the_settings() {
    let stroke = |key: Key| vec![pressed(key, true), pressed(key, false)];
    let mut ends = Vec::new();
    for at_once in [1, 2, 5, 40] {
        let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
            for name in ["Uni", "Club"] {
                deck.apply(Command::AddSubscription { name: name.into(), url: format!("https://127.0.0.1:9/{name}.ics"), color: None }).unwrap();
            }
        });
        bench.keys(&[Key::S]);
        for _ in 0..40 / at_once {
            bench.frame((0..at_once).flat_map(|_| stroke(Key::Tab)).collect());
        }
        // What waits for the next frame is still to come.
        bench.quiet(60);
        let page = bench.app.console.page.as_ref().unwrap();
        let (page, stops) = (&page.open, page.controls.len());
        // After the last stop comes the first.
        assert_eq!(page.at, Some(39 % stops), "{at_once} at once");
        assert!(!bench.app.notes_focused, "nor does the keyboard get to the notes under it");
        ends.push((at_once, page.at, page.writes.clone()));
    }
    assert!(ends.iter().all(|(_, at, writes)| (*at, writes) == (ends[0].1, &ends[0].2)), "{ends:?}");
}

/// What is rolled up to its strip is so again after a restart.
#[test]
fn rolled_up_windows_stay_so_over_a_restart() {
    let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
    let (keys, top) = (crate::console::strip_keys(&bench.desk().view, BoardWindow::Weeks).len(), layout::BOARD_TOP as f32);
    let window = bench.app.console.laid.as_ref().unwrap().board.windows.iter().find(|window| window.window == BoardWindow::Weeks).unwrap().y as f32;
    let up = side::key_at(keys - 1, keys, top + window);
    bench.click((up[0] + side::KEY[0] / 2.0, up[1] + side::KEY[1] / 2.0));
    assert!(bench.desk().view.rolled.weeks);
    let mut bench = bench.restart();
    assert_eq!(bench.desk().view.rolled, crate::console::Rolled { weeks: true, ..Default::default() });
    // Nothing else of the view is kept: it is at rest again.
    bench.keys(&[Key::L]);
    assert_eq!(bench.desk().view.front, Some(1));
    assert_eq!(bench.restart().desk().view.front, None);
}

/// A week can be planned with the mouse alone, but for a name: from the list
/// onto a day, longer, onto a day that opens when the pointer rests on it,
/// split, off the board again; something new across open time; and the answer
/// when a block is over.
#[test]
fn a_week_goes_with_the_mouse_alone() {
    use crate::console::desk::{End, Hit};
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| {
        some_tasks(deck);
        let id = deck.items.iter().find(|item| item.name == "report").unwrap().id;
        deck.apply(Command::SetEstimate { id, minutes: 120 }).unwrap();
    });
    let open = |day: i32, minute: f32| move |hit: &Hit| matches!(hit, Hit::Open { day: on, minute: at, .. } if *on == day && (minute..minute + 6.0).contains(at));
    let drag = |bench: &mut Bench, from: Place, to: Place| {
        bench.frame(vec![Event::PointerMoved(from.into())]);
        bench.button(from, true);
        for part in [0.3, 0.7, 1.0] {
            bench.frame(vec![Event::PointerMoved(pos2(from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part))]);
        }
        bench.button(to, false);
        bench.quiet(2);
    };
    // From the list to ten o'clock tomorrow, and an hour longer.
    let list = 1455.0;
    let row = bench.text("report", list);
    let to = bench.place(open(1, 600.0));
    drag(&mut bench, row, to);
    assert_eq!(bench.blocks("report"), [(600, 120)]);
    let end = bench.place(|hit| matches!(hit, Hit::Block { end: Some(End::End), .. }));
    drag(&mut bench, end, (end.0 + 81.0, end.1));
    assert_eq!(bench.blocks("report"), [(600, 180)]);
    // Onto Tuesday, which opens under the pointer.
    let (block, small) = (bench.place(on_a_block), bench.place(open(4, 840.0)));
    bench.frame(vec![Event::PointerMoved(block.into())]);
    bench.button(block, true);
    bench.frame(vec![Event::PointerMoved(pos2(small.0, small.1 - 4.0))]);
    for _ in 0..40 {
        bench.frame(vec![Event::PointerMoved(small.into())]);
    }
    assert_eq!(bench.desk().view.front, Some(4));
    let there = bench.place(open(4, 840.0));
    bench.frame(vec![Event::PointerMoved(there.into())]);
    bench.button(there, false);
    bench.quiet(2);
    let on = |bench: &Bench| bench.app.board.items.iter().find(|item| item.name == "report").unwrap().sessions.iter().map(|session| session.start.date_naive().to_string()).collect::<Vec<_>>();
    let landed = bench.blocks("report");
    assert_eq!((on(&bench), landed.len(), landed[0].1), (vec!["2026-12-22".to_string()], 1, 180));
    // In two by its menu, and one of them back to the list.
    let menu = |bench: &mut Bench, at: Place, choice: &str| {
        bench.frame(vec![Event::PointerMoved(at.into())]);
        for pressed in [true, false] {
            bench.frame(vec![Event::PointerButton { pos: at.into(), button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE }]);
        }
        bench.quiet(2);
        bench.click(bench.text(choice, 0.0));
    };
    let block = bench.place(on_a_block);
    menu(&mut bench, block, "Split in two");
    assert_eq!(bench.blocks("report"), [(landed[0].0, 90), (landed[0].0 + 90, 90)]);
    let block = bench.place(on_a_block);
    drag(&mut bench, block, (1700.0, 500.0));
    assert_eq!(bench.blocks("report").len(), 1);
    // Something new across open time, of which only the name is typed. The task
    // is let go of first: the hours would be its own.
    bench.click(bench.text("report", list));
    assert_eq!(bench.desk().selected, None);
    let (from, to) = (bench.place(open(4, 1080.0)), bench.place(open(4, 1140.0)));
    drag(&mut bench, from, (to.0, from.1));
    assert!(bench.desk().line.open);
    bench.types("dinner");
    bench.keys(&[Key::Enter]);
    let dinner = |bench: &Bench| bench.app.board.items.iter().find(|item| item.name == "dinner").map(|item| (item.deadline.unwrap().format("%d.%m. %H:%M").to_string(), item.duration_minutes));
    assert_eq!(dinner(&bench), Some(("22.12. 18:00".to_string(), Some(60))));
    // A click picks it, and its menu takes it off.
    let on_an_event = |hit: &Hit| matches!(hit, Hit::Event { compact: false, .. });
    bench.click(bench.place(on_an_event));
    assert!(bench.desk().picked.is_some());
    let event = bench.place(on_an_event);
    menu(&mut bench, event, "Remove event");
    assert_eq!(dinner(&bench), None);
    // On Tuesday evening the card asks about the block, and takes the answer.
    bench.after(4.0 * 86_400.0 + 7.0 * 3600.0, Vec::new());
    bench.quiet(2);
    bench.click(bench.text("block needs an answer", list));
    bench.click(bench.text("did it", list));
    assert!(!bench.shows("FOLLOW-UP"));
    assert!(bench.shows("30m to plan"), "of two hours one and a half are done");
}

/// However long a name is, Next up says it within its window, or ends it with
/// "…": the landmarks stand beside it.
#[test]
fn next_up_keeps_to_its_window() {
    let name = "Seminar: Mathematical Methods of Physics, group three with guests from Turku and Oslo, and the discussion after it";
    let mut bench = Bench::new("2026-12-18T09:00:20", |deck| {
        deck.apply(Command::Create { kind: crate::board::Kind::Event, name: name.into(), day: moment("2026-12-18T00:00:00").date_naive(), start: 840, minutes: 120 }).unwrap();
        deck.apply(Command::Create { kind: crate::board::Kind::Event, name: format!("{name}, again"), day: moment("2026-12-19T00:00:00").date_naive(), start: 840, minutes: 120 }).unwrap();
    });
    // Hours before it, minutes before it, in the middle, and in the night.
    for (hours, large) in [(0.0, "Free until 14:00"), (4.95, "In "), (0.1, "Now: "), (9.0, "Tomorrow starts")] {
        bench.after(hours * 3600.0, Vec::new());
        bench.quiet(2);
        let window = side::next_up_frame(0.0);
        let (right, bottom) = (window.x + window.w, window.y + window.h);
        let there: Vec<_> = bench.texts.iter().filter(|(_, at)| at.center().y > 24.0 && at.center().y < bottom && at.left() < right - 5.0).collect();
        assert!(there.iter().any(|(text, _)| text.starts_with(large)), "{large}: {there:?}");
        for (text, at) in there {
            assert!(at.right() <= right, "{text:?} goes on to {}, and its window ends at {right}", at.right());
        }
    }
}

/// A click into the notes beside an open menu closes that and writes: the letter
/// after it does nothing on the board, where it would finish a task.
#[test]
fn a_letter_after_a_click_beside_a_menu_is_written() {
    let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
    bench.keys(&[Key::J]);
    let [x, w] = side::MENU_KEY;
    bench.click((x + w / 2.0, 12.0));
    assert!(bench.app.console.menu.is_some());
    bench.click(notes());
    assert!(bench.app.console.menu.is_none());
    bench.frame(down(Key::X));
    bench.frame(vec![pressed(Key::X, false)]);
    bench.quiet(2);
    assert_eq!((bench.app.board.items.len(), bench.app.notes_input.as_str()), (3, "x"));
}

/// Switched to, the screen is there at its own size or not at all: never as
/// large as the skin before it.
#[test]
fn it_never_shows_at_another_skins_size() {
    let mut bench = Bench::with("2026-12-18T13:13:20", "leadlight", some_tasks);
    bench.size = vec2(2560.0, 1440.0);
    bench.quiet(3);
    let mut seen = Vec::new();
    for events in [down(Key::F4), vec![pressed(Key::F4, false)], vec![], vec![], vec![]] {
        bench.frame(events);
        seen.push((bench.shows("TASKDECK"), bench.ctx.zoom_factor()));
    }
    assert!(bench.app.skin().own_screen);
    assert!(seen.iter().all(|(shown, zoom)| !shown || (zoom - 4.0 / 3.0).abs() < 0.001), "{seen:?}");
    assert!(seen[2].0, "and it is there at once: {seen:?}");
}

/// The night's pictures are there when it begins, made beside the frames, and
/// the day's when that begins; by day only its own is kept.
#[test]
fn the_nights_pictures_are_ready_in_time() {
    let mut bench = Bench::new("2026-12-18T21:55:30", some_tasks);
    let there = |bench: &Bench| bench.app.console.pictures.there();
    assert_eq!(there(&bench), [true, false, false]);
    bench.after(180.0, Vec::new());
    let begun = std::time::Instant::now();
    while there(&bench) != [true; 3] && begun.elapsed().as_secs() < 120 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        bench.after(0.02, Vec::new());
    }
    assert_eq!(there(&bench), [true; 3], "before ten o'clock");
    assert!(bench.clock.hour() == 21);
    bench.after(600.0, Vec::new());
    bench.quiet(1);
    assert_eq!(there(&bench), [true; 3]);
    bench.after(10.0 * 3600.0, Vec::new());
    bench.after(10.0, Vec::new());
    bench.quiet(1);
    assert_eq!(there(&bench), [true, false, false]);
}

/// So does one into the typed line: it opens, and has the letter.
#[test]
fn a_click_beside_a_menu_opens_the_line() {
    let [x, y, _, h] = side::FIELD;
    for menu in ["the app's", "a day's"] {
        let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
        bench.keys(&[Key::J]);
        if menu == "a day's" {
            bench.app.console.menu = Some(Menu::Day { day: 0, at: [400.0, 400.0] });
        } else {
            let [x, w] = side::MENU_KEY;
            bench.click((x + w / 2.0, 12.0));
        }
        // At once, before the menu has settled.
        bench.quiet(1);
        assert!(bench.app.console.menu.is_some());
        bench.click((x + 60.0, y + h / 2.0));
        bench.frame(down(Key::X));
        bench.frame(vec![pressed(Key::X, false)]);
        bench.quiet(2);
        assert_eq!((bench.app.board.items.len(), bench.desk().line.text.as_str(), bench.app.console.menu.is_none()), (3, "x", true), "{menu}");
    }
}

/// When another device writes in the notes while the keyboard is there, the
/// cursor stays behind the word it was behind, and `Ctrl+Z` takes back only
/// what was typed here.
#[test]
fn the_cursor_stays_at_its_word() {
    let mut bench = Bench::new("2026-12-18T13:13:20", |deck| deck.apply(Command::SetNotes { text: "eggs".into() }).map(drop).unwrap());
    bench.click(notes());
    let [_, y, _, h] = side::notes_text();
    bench.click((notes().0, y + h - 4.0));
    bench.elsewhere(Command::SetNotes { text: "bread and butter\neggs".into() });
    bench.types("!");
    assert_eq!(bench.app.notes_input, "bread and butter\neggs!");
    // Until it is saved, one's own letter stands.
    bench.app.flush_notes();
    bench.quiet(2);
    assert!(!bench.app.board.notes_unsaved());
    bench.elsewhere(Command::SetNotes { text: "bread and butter\neggs!\nmilk".into() });
    bench.types("?");
    assert_eq!(bench.app.notes_input, "bread and butter\neggs!?\nmilk");
    for _ in 0..3 {
        bench.modifiers = Modifiers::COMMAND | Modifiers::CTRL;
        let modifiers = bench.modifiers;
        bench.frame(vec![Event::Key { key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers }]);
        bench.modifiers = Modifiers::NONE;
        bench.frame(vec![pressed(Key::Z, false)]);
    }
    assert_eq!(bench.app.notes_input, "bread and butter\neggs!\nmilk");
}

#[test]
fn a_cursor_is_carried_along() {
    for (old, new, at, there) in [("eggs", "bread\neggs", 4, 10), ("eggs", "bread\neggs", 0, 0), ("eggs", "eggs\nmilk", 4, 4), ("a b c", "a x c", 5, 5), ("a b c", "a x c", 2, 2), ("a bbb c", "a c", 4, 2), ("", "new", 0, 0), ("old", "", 2, 0), ("aaa", "aaaa", 3, 3), ("x", "x", 1, 1)] {
        let at = super::carried(old, new, at);
        assert!(at <= new.chars().count());
        assert_eq!(at, there, "{old:?} to {new:?}");
    }
}

/// In one slow frame, too, a key acts on what was clicked before it: on the
/// task, or in the field, wherever the keyboard was.
#[test]
fn a_key_waits_for_the_click_before_it() {
    let click = |(x, y): Place| [true, false].map(|pressed| Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    let slow = |bench: &mut Bench, at: Place| {
        bench.frame(vec![Event::PointerMoved(at.into())]);
        bench.frame([click(at).to_vec(), down(Key::X), vec![pressed(Key::X, false)]].concat());
        bench.quiet(3);
    };
    let names = |bench: &Bench| bench.app.board.items.iter().map(|item| item.name.clone()).collect::<Vec<_>>();
    let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
    bench.keys(&[Key::J]);
    let first = bench.desk().selected;
    let other = bench.app.board.items.iter().find(|item| Some(item.id) != first).unwrap().name.clone();
    let at = bench.text(&other, 1455.0);
    slow(&mut bench, at);
    assert!(!names(&bench).contains(&other) && names(&bench).len() == 2, "{other} was clicked: {:?}", names(&bench));

    let [x, y, _, h] = side::FIELD;
    let line = (x + 60.0, y + h / 2.0);
    let mut bench = Bench::new("2026-12-18T13:13:20", some_tasks);
    bench.keys(&[Key::N]);
    bench.types("abc");
    slow(&mut bench, notes());
    assert_eq!((bench.desk().line.text.as_str(), bench.app.notes_input.as_str()), ("abc", "x"));
    slow(&mut bench, line);
    assert_eq!((bench.desk().line.text.contains('x'), bench.app.notes_input.as_str()), (true, "x"));
    assert_eq!(names(&bench).len(), 3);
}

/// Where the night ends before the day's picture is ready, the night's stays
/// until it is: there is never nothing behind the board.
#[test]
fn a_picture_is_always_there() {
    let mut bench = Bench::new("2026-12-18T23:00:20", some_tasks);
    assert_eq!(bench.app.console.pictures.there(), [false, true, false]);
    bench.app.console.settings.night.on = false;
    let begun = std::time::Instant::now();
    while bench.app.console.pictures.there() != [true, false, false] && begun.elapsed().as_secs() < 120 {
        bench.after(0.3, Vec::new());
        assert!(bench.app.console.pictures.there().contains(&true));
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    bench.after(10.0, Vec::new());
    bench.quiet(1);
    assert_eq!(bench.app.console.pictures.there(), [true, false, false]);
}

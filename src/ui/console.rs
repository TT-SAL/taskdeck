//! The new main screen, CONSOLE (DOCUMENTATION.md §14.19): one board on which
//! the week is seen and planned, drawn whole for the skin of that name
//! (`skin::Skin::own_screen`).
//!
//! Here is only what needs the window: reading the board, the keys, the mouse
//! and the notes' field. What the board holds is `plan`'s, gathered by
//! `console::gather`; where everything stands is `console`'s, worked out when
//! something changed and kept until then; how it looks is `skin::console`'s.
//! The app's windows (Settings, the archive, the questions) open over it as
//! over the other skins.

use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use chrono::NaiveDateTime;
use crate::console::{self as layout, Input, ListRow, Parts, Reading, Scale, Step, View, Window as BoardWindow, gather};
use crate::plan::{self, Plan};
use crate::skin::console::plates::{Level, Plates};
use crate::skin::console::{self as look, Frame, Pen, board, side};

/// What the screen keeps between frames.
pub(super) struct ConsoleState {
    /// Halos and glows, worked out once each.
    soft: Rc<RefCell<look::soft::Soft>>,
    /// The plates' pictures, and the picture behind the glass with the name of
    /// the file it was made from; both while the skin is on.
    plates: Option<Rc<Plates>>,
    picture: Option<(String, TextureHandle)>,
    /// What has been brought into view, counted from this day.
    view: View,
    from: Option<NaiveDate>,
    /// How far the task list is scrolled.
    scroll: f32,
    menu: bool,
    /// When the wheel last turned a page.
    wheel_at: f64,
    /// The hours every day row shows, from and to, in minutes.
    window: plan::Span,
    /// The board as it was last gathered, and as it was last laid out.
    held: Option<Rc<Held>>,
    laid: Option<Rc<Laid>>,
}

impl ConsoleState {
    pub(super) fn new([from, to]: [u32; 2]) -> ConsoleState {
        ConsoleState {
            soft: Rc::default(),
            plates: None,
            picture: None,
            view: View::default(),
            from: None,
            scroll: 0.0,
            menu: false,
            wheel_at: 0.0,
            window: (from as i32 * 60, to as i32 * 60),
            held: None,
            laid: None,
        }
    }

    /// Lets go of what is worked out while another skin is on. What was in
    /// view stays.
    pub(super) fn rest(&mut self) {
        self.soft = Rc::default();
        self.plates = None;
        self.picture = None;
        self.held = None;
        self.laid = None;
        self.menu = false;
    }
}

/// What the board was gathered from; another value of any of it is another
/// board.
#[derive(Clone, PartialEq)]
struct Source {
    version: u64,
    weather: u64,
    minute: NaiveDateTime,
    weeks_on: i32,
    filters: crate::subscriptions::FeedFilters,
}

/// The board, and what depends on nothing else.
struct Held {
    source: Source,
    plan: Plan,
    parts: Parts,
    load: Option<plan::Load>,
    weather: [Vec<Reading>; 2],
    marks: Vec<layout::Landmark>,
    tasks: Vec<ListRow>,
    finished: usize,
}

/// The board laid out for a view.
struct Laid {
    held: Rc<Held>,
    view: View,
    pixels_per_point: f32,
    scale: Scale,
    board: layout::Board,
}

/// What a real board shows before its later parts are built: the kinds of
/// day, the quiet evening and the questions about ended blocks are not there.
const SO_FAR: Parts = Parts { kinds: false, quiet: false, follow_up: false };

/// Whether a debug build shows the handover's demo board, all parts of it, to
/// be compared with the reference pictures. A release build never does.
fn demo() -> bool {
    cfg!(debug_assertions) && std::env::var_os("TASKDECK_DEMO").is_some()
}

/// Something on the board that takes a click.
struct Spot {
    /// In the stage's points: x, y, width, height.
    at: [f32; 4],
    step: Step,
    /// What a key does; the days say nothing.
    tip: Option<&'static str>,
}

impl TaskApp {
    /// The whole screen, in place of the top bar and the three columns.
    pub(super) fn show_console(&mut self, ui: &mut Ui, modal_owned_frame: bool) {
        let ctx = ui.ctx().clone();
        let window = ctx.content_rect();
        let ground = ctx.layer_painter(egui::LayerId::background());
        ground.rect_filled(window, CornerRadius::ZERO, Color32::BLACK);
        let stage = look::stage(window, ctx.pixels_per_point());
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ground.image(self.console_picture(&ctx).id(), stage, whole, Color32::WHITE);
        let plates = self.console.plates.get_or_insert_with(|| Rc::new(Plates::load(&ctx))).clone();
        let pen = Pen::new(ground.with_clip_rect(stage), stage, ctx.pixels_per_point(), self.console.soft.clone(), plates);

        // A window over the board owns the keys and the mouse, and so does the
        // menu, though that one is this screen's own.
        let covered = modal_owned_frame || self.any_modal_open();
        self.console_follow_midnight();
        let held = self.console_held();
        self.console_keys(&ctx, &held.plan, covered);
        let laid = self.console_laid(&pen);

        let under = covered || self.console.menu;
        self.console_board(ui, &pen, &laid, under);
        self.console_top(&pen, &laid.held);
        self.console_side(ui, &pen, &laid.held, under);
        // The light on the glass lies over everything but the menu.
        pen.cover();
        self.console_menu(ui, &pen, covered);
        pen.lay_soft();
    }

    /// The chosen picture as it lies behind the glass, made again when another
    /// is chosen. Its blur and brightness on the other skins do not count here:
    /// nothing about the look is a setting.
    fn console_picture(&mut self, ctx: &Context) -> TextureHandle {
        let name = self.background_options.get(self.selected_background_index).cloned().unwrap_or_default();
        if let Some((_, picture)) = self.console.picture.as_ref().filter(|(of, _)| *of == name) {
            return picture.clone();
        }
        let photo = read_background(&self.dirs, &name);
        let graded = look::picture::grade(photo.width() as usize, photo.height() as usize, photo.as_raw(), look::picture::LENS, look::picture::GRAIN);
        let picture = ctx.load_texture("console picture", graded, egui::TextureOptions::LINEAR);
        self.console.picture = Some((name, picture.clone()));
        picture
    }

    // ------------------------------------------------------------ the board, read

    /// The days in view are counted from today: when that has changed, the
    /// same days stay in view.
    fn console_follow_midnight(&mut self) {
        let today = self.date.date_naive();
        if let Some(from) = self.console.from.filter(|from| *from != today) {
            self.console.view.after_midnight((today - from).num_days() as i32);
        }
        self.console.from = Some(today);
    }

    /// The board as plain data, gathered again when something on it, the
    /// forecast, the minute or the weeks in view changed.
    fn console_held(&mut self) -> Rc<Held> {
        let now = self.date;
        let source = Source {
            version: self.board.version(),
            weather: self.board.weather_version(),
            minute: now.naive_local().with_second(0).and_then(|t| t.with_nanosecond(0)).unwrap_or(now.naive_local()),
            weeks_on: self.console.view.weeks_on,
            filters: self.feed_filters.clone(),
        };
        if let Some(held) = self.console.held.as_ref().filter(|held| held.source == source) {
            return held.clone();
        }
        let held = Rc::new(if demo() { held_demo(source, self.console.window) } else { self.console_gather(source) });
        self.console.held = Some(held.clone());
        held
    }

    fn console_gather(&self, source: Source) -> Held {
        let settings = plan::Settings { window: self.console.window, ..Default::default() };
        let sources = gather::Sources {
            items: &self.board.items,
            archive: self.board.archive.entries(),
            overlay: self.board.overlay(),
            subscriptions: self.board.subscriptions(),
            filters: &self.feed_filters,
            now: self.date,
        };
        // This week and the next, and five weeks from wherever they are paged.
        let ahead = 14 + 7 * (source.weeks_on + 5) + 1;
        let (plan, _) = gather::plan(&sources, settings, ahead);
        let today = self.date.date_naive();
        let weather = self
            .board
            .with_weather(|report| gather::weather(report.hours.iter().map(|hour| gather::Hour { time: &hour.t, degrees: hour.temp, code: hour.code }), today, self.console.window))
            .unwrap_or_default();
        Held {
            tasks: layout::task_list(&plan, &self.board.ranked_ids(self.date)),
            finished: self.board.archive.entries().iter().filter(|row| row.outcome == Outcome::Finished && !row.is_event && row.recurrence.is_none()).count(),
            marks: Vec::new(),
            parts: SO_FAR,
            load: None,
            weather,
            plan,
            source,
        }
    }

    /// The board laid out, again when it or the view has changed.
    fn console_laid(&mut self, pen: &Pen) -> Rc<Laid> {
        let held = self.console_held();
        let (view, pixels_per_point) = (self.console.view, pen.painter.ctx().pixels_per_point());
        if let Some(laid) = self.console.laid.as_ref().filter(|laid| Rc::ptr_eq(&laid.held, &held) && laid.view == view && laid.pixels_per_point == pixels_per_point) {
            return laid.clone();
        }
        let measure = |text: &str, size: f32, semibold: bool| look::words_width(&pen.painter, text, size, semibold);
        let input = Input { plan: &held.plan, view, parts: held.parts, load: held.load.as_ref(), weather: [&held.weather[0], &held.weather[1]], measure: &measure };
        let board = layout::board(&input);
        let laid = Rc::new(Laid { view, pixels_per_point, scale: Scale::new(held.plan.window()), board, held });
        self.console.laid = Some(laid.clone());
        laid
    }

    // ------------------------------------------------------------ the keys

    /// The keys that move the view; nothing answers while a field has the
    /// keyboard or a window lies over the board.
    fn console_keys(&mut self, ctx: &Context, plan: &Plan, covered: bool) {
        if covered || ctx.egui_wants_keyboard_input() {
            return;
        }
        let pressed: Vec<Key> = ctx.input(|i| {
            let plain = |event: &egui::Event| match event {
                egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.any() => Some(*key),
                _ => None,
            };
            i.events.iter().filter_map(plain).collect()
        });
        for key in pressed {
            if self.console.menu {
                // The topmost open thing owns the keyboard.
                self.console.menu = key != Key::Escape;
                continue;
            }
            let step = match key {
                Key::L | Key::ArrowRight => Step::Next,
                Key::H | Key::ArrowLeft => Step::Previous,
                Key::T => Step::Today,
                Key::Escape => Step::Back,
                Key::PageDown => Step::Weeks(5),
                Key::PageUp => Step::Weeks(-5),
                _ => continue,
            };
            self.console.view.step(plan, step);
        }
    }

    // ------------------------------------------------------------ the board, drawn

    /// The board's windows: plates, rows and strips. What was clicked is in
    /// view from the next frame on.
    fn console_board(&mut self, ui: &mut Ui, pen: &Pen, laid: &Laid, covered: bool) {
        let (plan, view) = (&laid.held.plan, laid.view);
        let top = layout::BOARD_TOP as f32;
        let level = |window: BoardWindow| match window {
            BoardWindow::Today => Level::Primary,
            BoardWindow::Earlier | BoardWindow::Tomorrow | BoardWindow::DaysAfter => Level::Normal,
            BoardWindow::Weeks => Level::Quiet,
        };
        let frames: Vec<Frame> = laid.board.windows.iter().map(|window| Frame::new(1.0, top + window.y as f32, 1448.0, window.h as f32, 16.0).lit(level(window.window))).collect();
        // The rows are a little wider than the screens, and lie over the
        // plates' sides.
        for frame in &frames {
            look::plate(pen, frame);
        }
        for row in &laid.board.days {
            board::day(pen, row, &plan.calendars, &laid.scale);
        }
        for row in &laid.board.weeks {
            board::week(pen, row, &plan.calendars);
        }

        let mut spots: Vec<Spot> = Vec::new();
        for row in laid.board.days.iter().filter(|row| row.day >= 0) {
            // A day's label brings it to the front; so does all of a compact
            // row, which has nothing else to click yet.
            let wide = if row.mode == layout::Mode::Compact { layout::LABEL + layout::TIME } else { layout::LABEL };
            spots.push(Spot { at: [0.0, top + row.y as f32, wide as f32, row.h as f32], step: Step::Front(row.day), tip: None });
        }
        for row in &laid.board.weeks {
            let y = top + row.y as f32;
            if let Some(first) = row.cells.first() {
                spots.push(Spot { at: [0.0, y, layout::LABEL as f32, row.h as f32], step: Step::Front(first.day), tip: None });
            }
            for (at, cell) in row.cells.iter().enumerate() {
                let (x, w) = board::cell_across(at);
                spots.push(Spot { at: [x, y, w, row.h as f32 - 3.0], step: Step::Front(cell.day), tip: None });
            }
        }

        // One lit title: the window the keys act on.
        let acts = match view.front {
            _ if view.back > 0 => BoardWindow::Earlier,
            None | Some(0) => BoardWindow::Today,
            Some(1) => BoardWindow::Tomorrow,
            Some(day) if day <= plan.last_row() => BoardWindow::DaysAfter,
            Some(_) => BoardWindow::Weeks,
        };
        for (window, frame) in laid.board.windows.iter().zip(&frames) {
            let (y, lit) = (frame.y, window.window == acts);
            let paged = format!("Weeks +{}", view.weeks_on);
            let legend = match window.window {
                BoardWindow::Earlier => "Earlier",
                BoardWindow::Today => "Today",
                BoardWindow::Tomorrow => "Tomorrow",
                BoardWindow::DaysAfter => "Days after",
                BoardWindow::Weeks if view.weeks_on > 0 => &paged,
                BoardWindow::Weeks => "Weeks ahead",
            };
            look::board_strip(pen, frame, legend, lit);
            match window.window {
                BoardWindow::Weeks if view.back > 0 && window.rolled => board::strip_note(pen, y, "folded while an earlier day is open", lit),
                BoardWindow::Weeks => board::strip_weekdays(pen, y, lit),
                shows => board::strip_hours(pen, y, &laid.scale, lit, shows != BoardWindow::Earlier),
            }
            let keys = layout::strip_keys(&view, window.window);
            for (at, (shows, step)) in keys.iter().enumerate() {
                let place = side::key_at(at, keys.len(), y);
                let at = [place[0], place[1], side::KEY[0], side::KEY[1]];
                side::key(pen, place, *shows, !covered && over(ui, pen, at));
                spots.push(Spot { at, step: *step, tip: Some(tip(*shows, window.window)) });
            }
        }

        if covered {
            return;
        }
        let mut taken = None;
        for (n, spot) in spots.iter().enumerate() {
            let [x, y, w, h] = spot.at;
            let answer = ui.interact(pen.rect(x, y, w, h), egui::Id::new(("console_spot", n)), egui::Sense::click());
            let answer = if let Some(tip) = spot.tip { answer.on_hover_text(tip) } else { answer };
            if answer.clicked() {
                taken = Some(spot.step);
            }
        }
        if let Some(step) = taken {
            self.console.view.step(plan, step);
            ui.ctx().request_repaint();
        }
        self.console_wheel(ui, pen, laid);
    }

    /// The wheel pages the weeks ahead, a week at a time, and walks through the
    /// earlier days while one is open.
    fn console_wheel(&mut self, ui: &Ui, pen: &Pen, laid: &Laid) {
        const APART: f64 = 0.14;
        let (time, turned) = ui.input(|i| {
            let by = |event: &egui::Event| if let egui::Event::MouseWheel { delta, .. } = event { Some(delta.y) } else { None };
            (i.time, i.events.iter().filter_map(by).sum::<f32>())
        });
        if turned == 0.0 || time - self.console.wheel_at < APART {
            return;
        }
        let top = layout::BOARD_TOP as f32;
        let under = laid.board.windows.iter().find(|window| over(ui, pen, [0.0, top + window.y as f32, 1450.0, window.h as f32]));
        let step = match under.map(|window| window.window) {
            Some(BoardWindow::Weeks) => Step::Weeks(if turned < 0.0 { 1 } else { -1 }),
            // Never past the last of them: closing Earlier is Esc's.
            Some(BoardWindow::Earlier) if turned > 0.0 || self.console.view.back > 1 => Step::Earlier(if turned < 0.0 { -1 } else { 1 }),
            _ => return,
        };
        self.console.wheel_at = time;
        self.console.view.step(&laid.held.plan, step);
        ui.ctx().request_repaint();
    }

    // ------------------------------------------------------------ around it

    /// The top band: the clock, Next up and the landmarks.
    fn console_top(&self, pen: &Pen, held: &Held) {
        let plan = &held.plan;
        let lines = side::ClockLines {
            day: self.date.format("%a %-d %b").to_string().to_uppercase(),
            week: format!(" · W{}", self.date.iso_week().week()),
            note: held.parts.kinds.then(|| layout::day_note(plan)).map(|(text, on)| (text.to_uppercase(), on)),
            weather: layout::weather_now(&held.weather[0], plan.now).map(|reading| format!("{}° {}", reading.degrees, reading.sky).to_uppercase()),
        };
        let clock = side::clock(pen, &lines, &self.date.format("%H:%M").to_string());
        let frame = side::next_up_frame(clock);
        let measure = |text: &str, size: f32, semibold: bool| look::words_width(&pen.painter, text, size, semibold);
        side::next_up(pen, &frame, &layout::headline(plan, side::next_up_room(&frame), &measure));
        side::landmarks(pen, plan, &held.marks);
    }

    /// The side column: the typed line, load, the tasks and the notes.
    fn console_side(&mut self, ui: &mut Ui, pen: &Pen, held: &Held, covered: bool) {
        let load_height = held.load.as_ref().map_or(side::LOAD_AT_REST, |load| side::load_height(side::load_notes(load, &held.plan).len()));
        let [taskdeck, load, tasks] = side::column(side::TASKDECK_AT_REST, load_height);

        let (lamp, mut words, hint) = self.console_sync();
        if self.enable_fps_counter {
            words = format!("{words}{}{}", if words.is_empty() { "" } else { " · " }, self.fps_counter.text());
        }
        let room = if lamp.is_some() { side::LAMP_ROOM } else { 0.0 };
        let (from, end) = side::window(pen, &taskdeck, "TaskDeck", "M-04", look::GLASS_SIDE, false, side::Beside { note: &words, room, keys: Some(side::MENU_KEY[0]), ..Default::default() });
        if let Some(lamp) = lamp {
            side::sync_lamp(pen, &taskdeck, from, lamp);
            if !covered {
                let _ = ui.interact(pen.rect(from, taskdeck.y + 5.0, end - from, 16.0), egui::Id::new("console_sync"), egui::Sense::hover()).on_hover_text(hint);
            }
        }

        match &held.load {
            Some(says) => side::load(pen, &load, says, &held.plan),
            None => {
                side::window(pen, &load, "Load", "M-05", look::GLASS_SIDE, false, side::Beside::default());
            }
        }

        let [x, y, w, room] = tasks.screen();
        if !covered && over(ui, pen, [x, y, w, room]) {
            self.console.scroll -= ui.input(|i| i.smooth_scroll_delta.y);
        }
        let sight = layout::in_sight(&held.tasks, self.console.scroll, room);
        self.console.scroll = sight.scroll;
        side::tasks(pen, &tasks, &held.tasks, &sight, &held.plan.calendars, held.finished);

        self.console_notes(ui, pen, covered);
    }

    /// How sync stands: the lamp, a few words, and all of it for the pointer.
    /// Nothing on a board that is not synced, as on the old screen.
    fn console_sync(&self) -> (Option<side::Lamp>, String, String) {
        if demo() {
            return (Some(side::Lamp::InSync), "in sync · 3 devices".into(), String::new());
        }
        let nothing = (None, String::new(), String::new());
        let Some(device) = self.board.device() else { return nothing };
        let status = device.status();
        let Some(engine) = status.engine.as_ref().filter(|_| status.mode == taskdeck_device::Mode::Synced) else { return nothing };
        let live = engine.session == taskdeck_sync::SessionState::Live;
        let devices = engine.devices.iter().filter(|device| device.status == taskdeck_sync::DeviceStatus::Current).count();
        let (lamp, words) = match (live, engine.queued) {
            (true, 0) => (side::Lamp::InSync, format!("in sync · {devices} device{}", if devices == 1 { "" } else { "s" })),
            (true, waiting) => (side::Lamp::Waiting, format!("sending {waiting}")),
            (false, 0) => (side::Lamp::Offline, "offline".to_string()),
            (false, waiting) => (side::Lamp::Waiting, format!("offline · {waiting} waiting")),
        };
        (Some(lamp), words, deck_sync::sync_line(engine, chrono::Utc::now().timestamp_millis()))
    }

    /// The notes: the same text and the same saving as the old notepad's
    /// (`show_notepad`), in the look's face.
    fn console_notes(&mut self, ui: &mut Ui, pen: &Pen, covered: bool) {
        let merging = self.board.notes_merge_open();
        let note = if merging { "not saved · Settings" } else if self.board.notes_unsaved() { "unsaved" } else { "" };
        let (from, end) = side::notes(pen, note, self.notes_focused);
        if merging && !covered {
            let link = ui
                .interact(pen.rect(from, side::NOTES.y + 5.0, end - from, 16.0), egui::Id::new("console_notes_merge"), egui::Sense::click())
                .on_hover_text("The notes changed on another device: choose in Settings → SYNC");
            if link.clicked() {
                self.settings_flag = true;
            }
        }

        let [x, y, w, h] = side::notes_text();
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(pen.rect(x, y, w, h)).layout(Layout::top_down(Align::Min)));
        inside.set_clip_rect(pen.rect(x, y - 4.0, w + 4.0, h + 8.0));
        inside.visuals_mut().text_cursor.stroke = Stroke::new(1.0, look::AMBER);
        inside.visuals_mut().selection.bg_fill = look::ink(255, 200, 87, 0.3);
        let mut lines = |ui: &Ui, text: &dyn egui::TextBuffer, width: f32| {
            let job = look::lines(text.as_str(), look::set(look::WORD, 13.0), look::TEXT, 17.0, width);
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let response = egui::ScrollArea::vertical()
            .id_salt("console_notes")
            .auto_shrink([false, false])
            .min_scrolled_height(h)
            .max_height(h)
            .show(&mut inside, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.notes_input)
                        .id_salt("console_notes_text")
                        .frame(egui::Frame::NONE)
                        .margin(Margin::ZERO)
                        .desired_width(w)
                        .desired_rows(1)
                        .min_size(vec2(0.0, h - 1.0))
                        .layouter(&mut lines),
                )
            })
            .inner;
        if response.changed() {
            if self.notes_input.contains('\t') {
                self.notes_input = utilities::detab(&self.notes_input);
            }
            if let Err(error) = self.board.set_notes_draft(self.notes_input.clone()) {
                self.show_error(error.message);
            }
        }
        self.notes_focused = response.has_focus();
        if response.lost_focus() {
            self.flush_notes();
        }
    }

    // ------------------------------------------------------------ the menu

    /// The menu's key, and the menu while it is open: what the old screen's
    /// top bar had and the board has no key for yet.
    fn console_menu(&mut self, ui: &mut Ui, pen: &Pen, covered: bool) {
        let [taskdeck, ..] = side::column(side::TASKDECK_AT_REST, side::LOAD_AT_REST);
        let place = [side::MENU_KEY[0], taskdeck.y + 3.0, side::MENU_KEY[1], taskdeck.strip];
        side::menu_key(pen, &taskdeck, !covered && over(ui, pen, place));
        if covered {
            self.console.menu = false;
            return;
        }
        let key = ui.interact(pen.rect(place[0], place[1], place[2], place[3]), egui::Id::new("console_menu"), egui::Sense::click()).on_hover_text("Settings, archive, quit");
        if key.clicked() {
            self.console.menu = !self.console.menu;
        } else if self.console.menu {
            let archived = self.board.archive.entries().len();
            let choice = |text: &str| side::MenuLine::Choice(text.to_string());
            let lines = [choice("Settings"), side::MenuLine::Choice(format!("Archive · {archived} in it")), side::MenuLine::Rule, choice("Quit")];
            let place = side::menu_box(&lines);
            let area = egui::Area::new(egui::Id::new("console_menu_lines")).order(egui::Order::Foreground).fade_in(false).fixed_pos(pen.rect(place[0], place[1], 1.0, 1.0).min);
            let chosen = area
                .show(ui.ctx(), |ui| {
                    let [x, y, w, h] = place;
                    ui.allocate_rect(pen.rect(x, y, w, h), egui::Sense::hover());
                    let (mut pointed, mut chosen) = (None, None);
                    for (n, [y, h]) in side::menu_choices(&lines).into_iter().enumerate() {
                        let row = ui.interact(pen.rect(x, y, w, h), ui.id().with(n), egui::Sense::click());
                        if row.hovered() {
                            pointed = Some(n);
                        }
                        if row.clicked() {
                            chosen = Some(n);
                        }
                    }
                    // The shadow reaches past the area.
                    side::menu(&pen.on(ui.ctx().layer_painter(ui.layer_id())), &lines, pointed);
                    chosen
                })
                .inner;
            match chosen {
                Some(0) => self.settings_flag = true,
                Some(1) => self.toggle_archive(),
                Some(_) => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
                None => {}
            }
            // A press anywhere else puts it away, and does nothing more.
            if chosen.is_some() || (ui.input(|i| i.pointer.any_pressed()) && !over(ui, pen, place)) {
                self.console.menu = false;
            }
        }
    }
}

/// The demo board as `TASKDECK_DEMO` shows it, at the clock's minute: with
/// everything the pictures have.
#[cfg(debug_assertions)]
fn held_demo(source: Source, window: plan::Span) -> Held {
    let demo = layout::demo::Demo::read(Some(source.minute), window);
    Held {
        tasks: layout::task_list(&demo.plan, &demo.ranked),
        marks: layout::landmarks(&demo.plan),
        load: Some(demo.plan.load()),
        parts: Parts { kinds: true, quiet: true, follow_up: true },
        finished: demo.finished,
        weather: demo.weather,
        plan: demo.plan,
        source,
    }
}

#[cfg(not(debug_assertions))]
fn held_demo(_: Source, _: plan::Span) -> Held {
    unreachable!("a release build has no demo board")
}

/// Whether the pointer is over a place of the stage.
fn over(ui: &Ui, pen: &Pen, [x, y, w, h]: [f32; 4]) -> bool {
    ui.input(|i| i.pointer.hover_pos()).is_some_and(|at| pen.rect(x, y, w, h).contains(at))
}

/// What a strip's key says to the pointer.
fn tip(key: layout::StripKey, window: BoardWindow) -> &'static str {
    use layout::StripKey;
    match (key, window) {
        (StripKey::ToFront, _) => "bring this day to the front",
        (StripKey::PutBack, _) => "put this day back",
        (StripKey::Up, _) => "roll this window up to its title bar",
        (StripKey::Down, _) => "roll this window down",
        (StripKey::Left, BoardWindow::Earlier) => "one day earlier  (←)",
        (StripKey::Right, BoardWindow::Earlier) => "one day later  (→)",
        (StripKey::Close, _) => "back to today  (Esc)",
        (StripKey::Left, _) => "five weeks back  (Page Up)",
        (StripKey::Right, _) => "five weeks further  (Page Down, or the wheel)",
    }
}

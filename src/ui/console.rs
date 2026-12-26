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

use std::collections::HashMap;

use super::*;
use chrono::NaiveDateTime;
use crate::console::changes::{Look, Said};
use crate::console::desk::{Act, Acting, Choice, Desk, Mode, Page, Press, Scene, USUAL};
use crate::console::line::For;
use crate::console::marks::{FeedEvent, Marks};
use crate::console::write::Undo;
use crate::console::{self as layout, Input, Item, ListRow, Parts, Reading, Scale, Step, View, Window as BoardWindow, gather};
use crate::plan::edit::Edit;
use crate::plan::{self, DayType, EventId, Plan};
use crate::skin::console::plates::{Level, Plates};
use crate::skin::console::{self as look, Frame, Pen, board, side};
use hands::Grabbed;
use typing::Keyboard;

#[cfg(test)]
mod bench;
mod hands;
mod lights;
mod pages;
mod typing;

/// What the screen keeps between frames.
pub(super) struct ConsoleState {
    /// Halos and glows, worked out once each.
    soft: Rc<RefCell<look::soft::Soft>>,
    /// The plates' pictures, and the picture behind the glass; both while the
    /// skin is on.
    plates: Option<Rc<Plates>>,
    pictures: lights::Pictures,
    /// The night, the screen's sleep, and whether something moves by itself.
    night: lights::Night,
    /// How many frames it may still wait for the size that fits.
    arrives: u8,
    /// What is being done on the board and what is in view, counted from this
    /// day; and the press of the mouse that is not over yet.
    desk: Desk,
    from: Option<NaiveDate>,
    grabbed: Option<Grabbed>,
    /// What takes the last change back.
    undo: Option<Undo>,
    /// This desktop's marks, once they were read; and how often the screen has
    /// changed the board or them.
    marks: Marks,
    marks_read: bool,
    /// Their file is there and could not be opened: nothing is written over it.
    files_rest: bool,
    changes: u64,
    /// What was done to the demo board.
    played: Vec<Edit>,
    /// The board has refused what a rule for the inbox wanted.
    rules_rest: bool,
    /// What the calendars have brought or changed still has to be looked at.
    unsorted: bool,
    /// What the calendars said when they were last looked at, and which state
    /// of them that was.
    said: Said,
    looked: Option<(u64, Vec<u64>, NaiveDate)>,
    /// How far the task list is scrolled, and the selection it was last
    /// scrolled for.
    scroll: f32,
    shown: Option<u64>,
    /// How far what a search has found is scrolled, and what it was last
    /// scrolled for: the words, and the row that is marked.
    found_scroll: f32,
    found_shown: Option<(String, usize)>,
    keyboard: Keyboard,
    /// The version of the board that the notes were last looked at in.
    notes_of: u64,
    /// So many tasks have more time than they need since another device has
    /// planned them, too; until that is said.
    twice: Option<usize>,
    menu: Option<Menu>,
    /// The page that lies over the board.
    page: Option<pages::Opened>,
    /// When the wheel last turned a page.
    wheel_at: f64,
    /// What this desktop has settled about its days: the hours a row shows, the
    /// usual week, the job's hours, and how much work a day may hold.
    settings: plan::Settings,
    /// What another device changed last, and when that was seen here.
    elsewhere: Option<(Rc<layout::Changed>, std::time::Instant)>,
    /// The board as it was last gathered, and as it was last laid out.
    held: Option<Rc<Held>>,
    laid: Option<Rc<Laid>>,
}

/// A menu that is open.
#[derive(Clone, Copy, PartialEq)]
enum Menu {
    /// The TaskDeck window's.
    App,
    /// The small one on a block or an event, where the pointer was.
    Item { item: Item, at: [f32; 2] },
    /// The kinds a day can be.
    Day { day: i32, at: [f32; 2] },
}

/// What the TaskDeck menu does.
#[derive(Clone, Copy, PartialEq)]
enum Task {
    Settings,
    Archive,
    Keys,
    /// `f` and `g`.
    Fill,
    Reset,
    BringBack(i64),
    ShowHidden,
    Quit,
}

impl ConsoleState {
    pub(super) fn new(settings: plan::Settings) -> ConsoleState {
        ConsoleState {
            soft: Rc::default(),
            plates: None,
            pictures: lights::Pictures::default(),
            night: lights::Night::default(),
            arrives: ARRIVES,
            desk: Desk::default(),
            from: None,
            grabbed: None,
            undo: None,
            marks: Marks::default(),
            marks_read: false,
            files_rest: false,
            changes: 0,
            played: Vec::new(),
            rules_rest: false,
            unsorted: false,
            said: Said::default(),
            looked: None,
            scroll: 0.0,
            shown: None,
            found_scroll: 0.0,
            found_shown: None,
            keyboard: Keyboard::default(),
            notes_of: 0,
            twice: None,
            menu: None,
            page: None,
            wheel_at: 0.0,
            settings,
            elsewhere: None,
            held: None,
            laid: None,
        }
    }

    /// This screen is switched to, by somebody who is there.
    pub(super) fn wakes(&mut self) {
        self.night = lights::Night::default();
        self.arrives = ARRIVES;
    }

    /// Lets go of what is worked out while another skin is on. What was in
    /// view stays.
    pub(super) fn rest(&mut self) {
        self.soft = Rc::default();
        self.plates = None;
        self.pictures = lights::Pictures::default();
        self.held = None;
        self.laid = None;
        self.menu = None;
        self.page = None;
        self.grabbed = None;
        self.desk.leave_line();
        self.keyboard = Keyboard::default();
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
    changes: u64,
}

/// The board, and what depends on nothing else.
struct Held {
    source: Source,
    plan: Plan,
    parts: Parts,
    load: Option<plan::Load>,
    weather: [Vec<Reading>; 2],
    marks: Vec<layout::Landmark>,
    alert: Option<layout::Alert>,
    cues: layout::Cues,
    tasks: Vec<ListRow>,
    /// The tasks as the list has them, from the top.
    order: Vec<u64>,
    finished: usize,
    /// The calendars' events as their files name them, by the ids they have on
    /// the board; and how many imported things wait to be sorted.
    feeds: HashMap<u64, FeedEvent>,
}

/// Where a cursor stands, by its letters from the start, once `old` has become
/// `new`: at the same word, unless that is one of those that changed.
fn carried(old: &str, new: &str, at: usize) -> usize {
    let same = |mut a: Box<dyn Iterator<Item = char> + '_>, mut b: Box<dyn Iterator<Item = char> + '_>| {
        let mut n = 0;
        while let (Some(x), Some(y)) = (a.next(), b.next())
            && x == y
        {
            n += 1;
        }
        n
    };
    let (was, is) = (old.chars().count(), new.chars().count());
    let first = same(Box::new(old.chars()), Box::new(new.chars()));
    let last = same(Box::new(old.chars().rev()), Box::new(new.chars().rev())).min(was.min(is) - first);
    if at <= first {
        at
    } else if at + last >= was {
        is - was.saturating_sub(at)
    } else {
        is - last
    }
}

/// The tasks of a list, from the top.
fn order_of(rows: &[ListRow]) -> Vec<u64> {
    rows.iter().filter_map(|row| if let ListRow::Task(task) = row { Some(task.id) } else { None }).collect()
}

impl Held {
    /// The same with its days as a preview would settle them: the load, the
    /// list and the landmarks follow.
    fn drafted(&self, plan: Plan) -> Held {
        let load = plan.load();
        Held {
            source: self.source.clone(),
            parts: self.parts,
            weather: self.weather.clone(),
            marks: layout::landmarks(&plan),
            cues: layout::cues(&plan),
            alert: layout::alert(&plan, self.parts, Some(&load)),
            tasks: layout::task_list(&plan, &self.order, Some(&load)),
            order: self.order.clone(),
            finished: self.finished,
            feeds: HashMap::new(),
            load: Some(load),
            plan,
        }
    }
}

/// The board laid out for a view, and for what is being done on it.
struct Laid {
    held: Rc<Held>,
    /// The board as a preview would settle its days, which shows in its place.
    drafted: Option<Held>,
    view: View,
    acting: Acting,
    /// The board while a block's end is pulled.
    draft: Option<Plan>,
    pixels_per_point: f32,
    scale: Scale,
    board: layout::Board,
}

impl Laid {
    /// The board that shows.
    fn shown(&self) -> &Held {
        self.drafted.as_ref().unwrap_or(&self.held)
    }
}

/// For how many frames this screen waits for its size, at most, when it is
/// switched to.
const ARRIVES: u8 = 4;

/// What the board shows: all of it.
const PARTS: Parts = Parts { kinds: true, quiet: true, follow_up: true };

/// Whether a debug build shows the handover's demo board, all parts of it, to
/// be compared with the reference pictures. A release build never does.
fn demo() -> bool {
    cfg!(debug_assertions) && std::env::var_os("TASKDECK_DEMO").is_some()
}

/// A key on a strip of the board.
struct Spot {
    /// In the stage's points: x, y, width, height.
    at: [f32; 4],
    step: Step,
    tip: &'static str,
}

impl TaskApp {
    /// The whole screen, in place of the top bar and the three columns.
    pub(super) fn show_console(&mut self, ui: &mut Ui, modal_owned_frame: bool) {
        let ctx = ui.ctx().clone();
        let window = ctx.content_rect();
        let ground = ctx.layer_painter(egui::LayerId::background());
        ground.rect_filled(window, CornerRadius::ZERO, Color32::BLACK);
        if self.console.arrives > 0 {
            // The size that fits holds from the next frame on. In the first one
            // the board would stand there as large as the skin before it was, and
            // every halo be worked out twice.
            self.console.arrives -= 1;
            let zoom = ctx.zoom_factor();
            if (zoom - look::fit(ctx.viewport_rect().size() * zoom)).abs() > 0.001 {
                ctx.request_repaint();
                return;
            }
            self.console.arrives = 0;
        }
        let stage = look::stage(window, ctx.pixels_per_point());
        self.console_behind(&ctx, &ground, stage);
        let plates = self.console.plates.get_or_insert_with(|| Rc::new(Plates::load(&ctx))).clone();
        let pen = Pen::new(ground.with_clip_rect(stage), stage, ctx.pixels_per_point(), self.console.soft.clone(), plates);

        // A window over the board owns the keys and the mouse, and so does the
        // menu, though that one is this screen's own.
        // In the dark nothing answers either, but to wake.
        // And so does a sheet with a code or a seed, also after the settings
        // that it came from were closed.
        let deaf = modal_owned_frame || self.any_modal_open() || self.wants_capture_excluded() || self.console.night.is_deaf();
        self.console_begin();
        self.console_followed();
        if self.console.page.is_some() && !self.console_page_writes() {
            // What was being written lies under it.
            ctx.memory_mut(|memory| memory.stop_text_input());
        }
        self.console_keys(&ctx, deaf);
        // A page lies over all of it, and has the keys now.
        let covered = deaf || self.console.page.is_some();
        let laid = self.console_laid(&pen);
        let shines = self.console_shines(&ctx, &laid);

        let under = covered || self.console.menu.is_some();
        let elsewhere = self.console.elsewhere.as_ref().map(|(changed, _)| changed.clone());
        let changed = elsewhere.as_deref().map(|changed| (changed, shines.changed));
        let mut spots = self.console_board(ui, &pen, &laid, board::Lights { begins: shines.begins, last: shines.last, changed }, under);
        let needs = self.console_engine().and_then(|status| deck_sync::needs_you(&status));
        let alert = layout::with_sync(laid.shown().alert.clone(), needs.clone());
        let next_up = self.console_top(&pen, laid.shown(), alert.as_ref());
        let (deck, list, load) = self.console_side(ui, &pen, laid.shown(), changed, under, covered);
        if !under {
            spots.extend(self.console_leads(ui, &pen, &laid, &load, alert.as_ref(), needs.is_some()));
        }
        if shines.next_up > 0.0 {
            side::next_up_shines(&pen, &next_up, laid.shown().cues.begins, shines.next_up);
        }
        if shines.alert > 0.0 && alert.is_some_and(|alert| !alert.grave) {
            side::alert_shines(&pen, shines.alert);
        }
        // The light on the glass lies over everything but what is dragged and
        // the menus.
        pen.cover();
        self.console_veil(&pen);
        self.console_dragged(ui, &pen, &laid);
        spots.push([side::MENU_KEY[0], 0.0, side::MENU_KEY[1], 25.0]);
        if !under {
            self.console_mouse(ui, &pen, &laid, &deck, &list, &spots);
        }
        self.console_menu(ui, &pen, &laid.held, covered);
        self.console_page(ui, &pen, deaf);
        self.console_line_keys(&ctx);
        pen.lay_soft();
        // Windows that were rolled up stay so over a restart.
        if self.console.marks.rolled != self.console.desk.view.rolled {
            self.console.marks.rolled = self.console.desk.view.rolled;
            self.console_save_marks();
        }
    }

    /// Before anything else: this desktop's marks, the first time, and the days
    /// counted from today.
    fn console_begin(&mut self) {
        if !self.console.marks_read {
            self.console.marks_read = true;
            if demo() {
                // Its own week, and what a picture needs otherwise.
                self.console.settings = demo_settings(&self.console.settings);
            } else {
                let folder = &self.dirs.data;
                match Marks::read(folder).and_then(|marks| Ok((marks, Said::read(folder)?))) {
                    Ok((marks, said)) => (self.console.marks, self.console.said) = (marks, said),
                    Err(error) => {
                        self.console.files_rest = true;
                        self.console.desk.warn(format!("This desktop's marks cannot be opened, so until the next start none is shown or kept: {error}"));
                    }
                }
                if self.console.marks.since.is_none() {
                    self.console.marks.since = Some(self.date);
                    self.console_save_marks();
                }
                self.console.desk.view.rolled = self.console.marks.rolled;
            }
        }
        self.console_follow_midnight();
    }

    // ------------------------------------------------------------ the board, read

    /// The days in view are counted from today: when that has changed, the
    /// same days stay in view.
    fn console_follow_midnight(&mut self) {
        let today = self.date.date_naive();
        if let Some(from) = self.console.from.filter(|from| *from != today) {
            self.console.desk.after_midnight((today - from).num_days() as i32);
            // A menu that is open would be about the day after its own.
            (self.console.grabbed, self.console.menu) = (None, None);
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
            // The entry of the inbox that is open may be weeks on.
            weeks_on: self.console.held.as_ref().map_or(self.console.desk.view.weeks_on, |held| self.console.desk.shown(&held.plan).weeks_on),
            filters: self.feed_filters.clone(),
            changes: self.console.changes,
        };
        if let Some(held) = self.console.held.as_ref().filter(|held| held.source == source) {
            return held.clone();
        }
        let held = Rc::new(if demo() { held_demo(source, &self.console.settings, &self.console.played) } else { self.console_gather(source) });
        if let Some(before) = self.console.held.as_ref().filter(|before| before.source.version != held.source.version && before.source.changes == held.source.changes && before.plan.today == held.plan.today) {
            // This screen has changed nothing meanwhile: it was another device.
            let changed = layout::changed(&before.plan, &held.plan);
            // Two whole plans that were made apart lie on top of each other.
            let over = |plan: &Plan| plan.tasks.iter().filter(|task| task.estimate.is_some_and(|estimate| plan.planned(task) >= estimate + 15)).count();
            let (few, many) = (over(&before.plan), over(&held.plan));
            self.console.twice = Some(many).filter(|many| *many >= few + 3);
            if changed != layout::Changed::default() {
                self.console.elsewhere = Some((Rc::new(changed), std::time::Instant::now()));
            }
        }
        self.console.held = Some(held.clone());
        held
    }

    fn console_gather(&self, source: Source) -> Held {
        let sources = gather::Sources {
            items: &self.board.items,
            archive: self.board.archive.entries(),
            overlay: self.board.overlay(),
            subscriptions: self.board.subscriptions(),
            filters: &self.feed_filters,
            marks: &self.console.marks,
            since: &self.console.said.since,
            now: self.date,
        };
        // This week and the next, five weeks from wherever they are paged, and
        // the two more in which `p` may look for room.
        let ahead = 14 + 7 * (source.weeks_on + 5) + 15;
        let gather::Gathered { plan, feeds } = gather::plan(&sources, self.console.settings, ahead);
        let today = self.date.date_naive();
        let weather = self
            .board
            .with_weather(|report| gather::weather(report.hours.iter().map(|hour| gather::Hour { time: &hour.t, degrees: hour.temp, code: hour.code }), today, self.console.settings.window))
            .unwrap_or_default();
        let load = plan.load();
        let tasks = layout::task_list(&plan, &self.board.ranked_ids(self.date), Some(&load));
        Held {
            order: order_of(&tasks),
            tasks,
            finished: self.board.archive.entries().iter().filter(|row| row.outcome == Outcome::Finished && !row.is_event && row.recurrence.is_none()).count(),
            marks: layout::landmarks(&plan),
            cues: layout::cues(&plan),
            alert: layout::alert(&plan, PARTS, Some(&load)),
            feeds,
            parts: PARTS,
            load: Some(load),
            weather,
            plan,
            source,
        }
    }

    /// The board laid out, again when it or the view has changed.
    fn console_laid(&mut self, pen: &Pen) -> Rc<Laid> {
        let held = self.console_held();
        let scene = Scene { plan: &held.plan, order: &held.order, parts: held.parts };
        let drag = self.console.grabbed.as_ref().and_then(|grabbed| grabbed.drag.as_ref());
        let (acting, draft) = (self.console.desk.acting(&scene, drag), drag.and_then(|drag| drag.draft(&held.plan)));
        let (view, pixels_per_point) = (self.console.desk.shown(&held.plan), pen.painter.ctx().pixels_per_point());
        let same = |laid: &&Rc<Laid>| {
            Rc::ptr_eq(&laid.held, &held) && laid.view == view && laid.acting == acting && laid.pixels_per_point == pixels_per_point && laid.draft.as_ref().map(|plan| &plan.blocks) == draft.as_ref().map(|plan| &plan.blocks)
        };
        if let Some(laid) = self.console.laid.as_ref().filter(same) {
            return laid.clone();
        }
        let measure = |text: &str, size: f32, semibold: bool| look::words_width(&pen.painter, text, size, semibold);
        let drafted = self.console.desk.draft(&held.plan).map(|plan| held.drafted(plan));
        let shown = drafted.as_ref().unwrap_or(&held);
        let plan = draft.as_ref().unwrap_or(&shown.plan);
        let input = Input { plan, view, parts: held.parts, load: shown.load.as_ref(), weather: [&held.weather[0], &held.weather[1]], measure: &measure, acting: &acting };
        let board = layout::board(&input);
        let laid = Rc::new(Laid { view, acting, draft, drafted, pixels_per_point, scale: Scale::new(held.plan.window()), board, held });
        self.console.laid = Some(laid.clone());
        laid
    }

    // ------------------------------------------------------------ the board, drawn

    /// The board's windows: plates, rows and strips. Returns where the strips'
    /// keys are.
    fn console_board(&mut self, ui: &mut Ui, pen: &Pen, laid: &Laid, lights: board::Lights, covered: bool) -> Vec<[f32; 4]> {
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
        // While a block is in hand, an item is typed or a day is filled, the
        // days it is not on step back.
        let placing = laid.acting.hand.is_some() || laid.acting.offer.as_ref().is_some_and(|offer| offer.only.is_some()) || laid.acting.would.as_ref().is_some_and(|would| (0..plan.days()).contains(&would.day));
        let steps = ui.ctx().animate_bool_with_time(egui::Id::new("console_steps_back"), placing, STEP_BACK);
        let strength = |front: bool, after: bool| 1.0 - (1.0 - if front { 1.0 } else if after { 0.82 } else { 0.5 }) * steps;
        for row in &laid.board.days {
            board::day(pen, row, &plan.calendars, &laid.scale, strength(row.in_front, row.after_front), lights);
        }
        for row in &laid.board.weeks {
            board::week(pen, row, &plan.calendars, strength(false, false));
        }

        // One lit title: the window the keys act on.
        let mut spots: Vec<Spot> = Vec::new();
        let day = match (view.front, self.console.desk.mode()) {
            (_, Mode::Typing | Mode::Asking | Mode::Sorting) => None,
            (_, Mode::Rest) if view.back > 0 => Some(-view.back),
            (None, Mode::Picked | Mode::Offered) => Some(0),
            (None, Mode::Rest) if laid.acting.selected.is_none() => Some(0),
            (front, _) => front,
        };
        let acts = day.map(|day| match day {
            ..0 => BoardWindow::Earlier,
            0 => BoardWindow::Today,
            1 => BoardWindow::Tomorrow,
            _ if day <= plan.last_row() => BoardWindow::DaysAfter,
            _ => BoardWindow::Weeks,
        });
        for (window, frame) in laid.board.windows.iter().zip(&frames) {
            let (y, lit) = (frame.y, Some(window.window) == acts);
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
                spots.push(Spot { at, step: *step, tip: tip(*shows, window.window) });
            }
        }

        if !covered {
            let decided = |step: Step| match &laid.acting.offer {
                // A preview is decided first; the days of one that is about
                // many can be looked at.
                Some(offer) => matches!(step, Step::Roll(_)) || offer.only.is_none(),
                None => true,
            };
            let mut taken = None;
            for (n, spot) in spots.iter().enumerate() {
                let [x, y, w, h] = spot.at;
                // Not one that Tab could go to: Tab is the board's.
                if ui.interact(pen.rect(x, y, w, h), egui::Id::new(("console_spot", n)), egui::Sense::CLICK).on_hover_text(spot.tip).clicked() {
                    taken = Some(spot.step);
                }
            }
            if let Some(step) = taken {
                if decided(step) || !self.console.desk.undecided() {
                    self.console.desk.look(plan, step);
                }
                ui.ctx().request_repaint();
            }
            self.console_wheel(ui, pen, laid);
        }
        spots.into_iter().map(|spot| spot.at).collect()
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
            Some(BoardWindow::Earlier) if turned > 0.0 || self.console.desk.view.back > 1 => Step::Earlier(if turned < 0.0 { -1 } else { 1 }),
            _ => return,
        };
        self.console.wheel_at = time;
        self.console.desk.said = None;
        self.console.desk.look(&laid.held.plan, step);
        ui.ctx().request_repaint();
    }

    // ------------------------------------------------------------ around it

    /// The top band: the clock, Next up and the landmarks. Returns where Next up
    /// is.
    fn console_top(&self, pen: &Pen, held: &Held, alert: Option<&layout::Alert>) -> Frame {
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
        let asleep = self.console.night.asleep();
        side::next_up(pen, &frame, &layout::headline(plan, side::next_up_room(&frame), &measure), held.cues, asleep);
        side::landmarks(pen, plan, &held.marks, alert, asleep);
        frame
    }

    /// What beside the board leads to a day: a landmark, and a week of the load.
    /// A click brings it to the front, or puts it back. What the alert means is
    /// for the pointer; where the sync `needs` the user, a click on it opens the
    /// settings. Returns where they are.
    fn console_leads(&mut self, ui: &mut Ui, pen: &Pen, laid: &Laid, load: &Frame, alert: Option<&layout::Alert>, needs: bool) -> Vec<[f32; 4]> {
        let held = laid.shown();
        let mut rows: Vec<(i32, [f32; 4], String)> = side::landmark_rows(&held.marks, alert.is_some()).into_iter().filter(|(day, _)| *day >= 0).map(|(day, at)| (day, at, String::new())).collect();
        if let Some(says) = &held.load {
            rows.extend(says.weeks.iter().zip(side::load_rows(load)).map(|(week, at)| (week.from, at, layout::week_told(&held.plan, week))));
        }
        let mut lead = None;
        for (n, (day, [x, y, w, h], tip)) in rows.iter().enumerate() {
            let mut response = ui.interact(pen.rect(*x, *y, *w, *h), egui::Id::new(("console_lead", n)), egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
            if !tip.is_empty() {
                response = response.on_hover_text(tip);
            }
            if response.clicked() {
                lead = Some(*day);
            }
        }
        if let Some(day) = lead {
            let many = laid.acting.offer.as_ref().is_none_or(|offer| offer.only.is_none());
            if many || !self.console.desk.undecided() {
                self.console.desk.said = None;
                self.console.desk.look(&held.plan, Step::Front(day));
            }
            ui.ctx().request_repaint();
        }
        let mut places: Vec<[f32; 4]> = rows.into_iter().map(|(_, at, _)| at).collect();
        if let Some(alert) = alert {
            let [x, y, w, h] = side::alert_plate();
            let sense = if needs { egui::Sense::CLICK } else { egui::Sense::hover() };
            if ui.interact(pen.rect(x, y, w, h), egui::Id::new("console_alert"), sense).on_hover_text(&*alert.tip).clicked() && !self.console.desk.undecided() {
                self.settings_flag = true;
            }
            places.push([x, y, w, h]);
        }
        places
    }

    /// What the TaskDeck window says: what the keys act on and which there are,
    /// or what just happened, and what waits for an answer.
    fn console_says(&self, held: &Held) -> side::Says {
        use side::{Line, Piece};
        let (desk, plan) = (&self.console.desk, &held.plan);
        let scene = Scene { plan, order: &held.order, parts: held.parts };
        let waiting = desk.waiting(&scene);
        let mode = desk.mode();
        let named = |id: u64| plan.task(id).map_or("", |task| task.name.as_str());
        // It stays open while the answer is typed.
        let question = desk.asked(&scene).filter(|_| matches!(mode, Mode::Asking | Mode::Typing)).map(|block| {
            let overlapped = !plan.ended(block);
            let day = match block.day {
                _ if overlapped => format!("an event now overlaps it · {}", layout::day_name(plan, block.day, false)),
                0 => "today".into(),
                -1 => "yesterday".into(),
                day => format!("{} days ago", -day),
            };
            side::Question {
                count: format!("{} of {}", desk.asking.unwrap_or(0) + 1, waiting.len()),
                when: format!("{day} {}–{}", layout::clock(block.start), layout::clock(block.end)),
                severity: plan.task(block.task).and_then(|task| task.severity),
                task: format!("{} · {}", named(block.task), layout::duration(block.minutes())),
                answers: if overlapped {
                    vec![("n", "plan it again"), ("s", "split around it"), ("d", "keep it there")]
                } else {
                    vec![("d", "did it"), ("p", "partly"), ("n", "not done"), ("x", "whole task finished")]
                },
            }
        });
        let plain = |hints: Vec<side::Hint>| hints.into_iter().map(|(key, does)| (key, does.into())).collect::<Vec<side::HintSaid>>();
        let mut syntax = false;
        let (line, hints) = match (mode, desk.hand.as_ref()) {
            (Mode::Offered, _) => desk.offer.as_ref().map_or((Line::Keys(Vec::new()), Vec::new()), |offer| (Line::Typed(offer.says(plan)), offer.keys(plan))),
            (Mode::Typing, _) => {
                let enter = match desk.line.purpose {
                    For::Find => "go to it",
                    For::Push => "reflow or push",
                    purpose if purpose.changes() || purpose.asks() => "save",
                    _ => "add",
                };
                let hints = match desk.line.purpose {
                    For::Find => vec![("↑ ↓", "choose"), ("Enter", enter), ("Esc", "cancel")],
                    purpose if purpose.asks() => vec![("Enter", enter), ("Esc", "cancel")],
                    _ => {
                        syntax = true;
                        vec![("Enter", enter), ("↑ ↓", "a day earlier / later"), ("Shift ↑ ↓", "15 min"), ("Esc", "cancel")]
                    }
                };
                (Line::Typed(desk.line_says(&scene)), plain(hints))
            }
            (Mode::Hand, Some(hand)) => (
                Line::Mode("IN HAND", format!("{} · {} {}–{}", named(hand.task), layout::day_name(plan, hand.day, false), layout::clock(hand.start), layout::clock(hand.end))),
                plain(vec![("← →", "move"), ("Tab", "next gap"), ("1–9", "that gap"), ("↑ ↓", "day"), ("{ }", "shorter / longer"), ("Enter", "drop"), ("Del", "remove"), ("Esc", "cancel")]),
            ),
            (Mode::Asking, _) => (Line::Mode("FOLLOW-UP", "what happened to this block?".into()), plain(vec![("j k", "next / previous"), ("u", "take back"), ("Esc", "leave")])),
            (Mode::Sorting, _) if desk.inbox.and_then(|at| plan.inbox.get(at)).is_some_and(|waiting| waiting.is_change()) => {
                (Line::Mode("INBOX", "what should this become?".into()), plain(vec![("Enter", "seen"), ("j k", "next / previous"), ("u", "undo"), ("Esc", "leave")]))
            }
            (Mode::Sorting, _) => (
                Line::Mode("INBOX", "what should this become?".into()),
                plain(vec![("j k", "next / previous"), ("r", "short name"), ("Shift", "this one only"), ("u", "take back"), ("Esc", "leave")]),
            ),
            (Mode::Picked, _) => {
                let event = if let Some(Item::Event(id)) = desk.picked { plan.event(id) } else { None };
                let block = if let Some(Item::Block(id)) = desk.picked { plan.block(id) } else { None };
                let text = event.map(|event| plan.event_line(event)).or_else(|| Some(plan.task_line(plan.task(block?.task)?)));
                let own = !matches!(desk.picked, Some(Item::Event(plan::EventId::Feed(_))));
                let mut hints = match (event.is_some(), own) {
                    (true, true) => vec![("Enter", "edit"), ("Del", "remove"), ("t", "add its prep task"), ("*", "star"), ("b", "backdrop or blocking")],
                    (true, false) => vec![("Del", "hide"), ("t", "add its prep task"), ("*", "star"), ("b", "backdrop or blocking")],
                    _ => vec![("Enter", "lift it"), ("x", "done"), ("Del", "remove")],
                };
                hints.extend([("Tab", "next item"), ("Esc", "leave")]);
                let edits = if own { vec![Piece::Words(" · ".into()), Piece::Key("e"), Piece::Words(" edits".into())] } else { Vec::new() };
                (Line::Item(text.unwrap_or_default(), edits), plain(hints))
            }
            _ => {
                let line = match desk.selected.and_then(|id| plan.task(id)) {
                    // Something half-typed that was left in the line.
                    _ if !desk.line.text.is_empty() => Line::Typed(desk.line_says(&scene)),
                    Some(task) => {
                        let mut after = desk.preview(&scene).map_or(Vec::new(), |(day, (start, end))| {
                            let when = format!(" {} {}–{}", layout::day_name(plan, day, false), layout::clock(start), layout::clock(end));
                            vec![Piece::Words(" · ".into()), Piece::Key("p"), Piece::Words(when)]
                        });
                        after.extend([Piece::Words(" · ".into()), Piece::Key("e"), Piece::Words(" edits".into())]);
                        Line::Item(plan.task_line(task), after)
                    }
                    None => Line::Keys(vec![("n", "new"), ("j k", "pick a task"), ("f", "fill the day"), ("g", "reset the plan"), ("?", "all keys")]),
                };
                (line, Vec::new())
            }
        };
        let line = match &desk.said {
            Some(said) => Line::Said { text: said.text.clone(), undo: said.undo && self.console.undo.is_some(), warns: said.warns },
            None => line,
        };
        let note = desk.review.as_ref().filter(|_| mode == Mode::Hand).and_then(|review| review.says(plan));
        let sheet = desk.sheet && mode == Mode::Rest;
        let card = desk.inbox.filter(|_| mode == Mode::Sorting).and_then(|at| layout::inbox::card(plan, at, held.load.as_ref()));
        side::Says { line, hints, syntax, note, sheet, waiting: waiting.len(), question, inbox: plan.inbox.len(), changes: plan.inbox.iter().filter(|waiting| waiting.is_change()).count(), card, aside: matches!(mode, Mode::Typing | Mode::Hand | Mode::Picked | Mode::Offered) }
    }

    /// The side column: the typed line, load, the tasks and the notes. Under a
    /// menu nothing of it answers but the two fields; where a window or a page
    /// lies over the screen, the line `rests` as well. Returns where things are
    /// in the first window, where the list is, and the load.
    fn console_side(&mut self, ui: &mut Ui, pen: &Pen, held: &Held, changed: Option<(&layout::Changed, f32)>, covered: bool, rests: bool) -> (side::Placed, [f32; 4], Frame) {
        let load_height = held.load.as_ref().map_or(side::LOAD_AT_REST, |load| side::load_height(side::load_notes(load, &held.plan).len()));
        let says = self.console_says(held);
        let placed = side::placed(pen, &says);
        let [taskdeck, load, tasks] = side::column(placed.height, load_height);
        let mode = self.console.desk.mode();

        let (lamp, mut words, hint) = self.console_sync();
        if self.enable_fps_counter {
            words = format!("{words}{}{}", if words.is_empty() { "" } else { " · " }, self.fps_counter.text());
        }
        let room = if lamp.is_some() { side::LAMP_ROOM } else { 0.0 };
        let (from, end) = side::window(pen, &taskdeck, "TaskDeck", "M-04", look::GLASS_SIDE, matches!(mode, Mode::Typing | Mode::Asking | Mode::Sorting), side::Beside { note: &words, room, keys: Some(side::MENU_KEY[0]), ..Default::default() });
        if let Some(lamp) = lamp {
            side::sync_lamp(pen, &taskdeck, from, lamp);
            if !covered {
                let _ = ui.interact(pen.rect(from, taskdeck.y + 5.0, end - from, 16.0), egui::Id::new("console_sync"), egui::Sense::hover()).on_hover_text(hint);
            }
        }

        side::deck(pen, &says, &placed, &held.plan.calendars);
        // A click into the line beside an open menu puts that away and opens the
        // line: were the next letter the board's, `x` would finish a task.
        self.console_field(ui, pen, rests);
        match &held.load {
            Some(says) => side::load(pen, &load, says, &held.plan),
            None => {
                side::window(pen, &load, "Load", "M-05", look::GLASS_SIDE, false, side::Beside::default());
            }
        }

        let [x, y, w, room] = tasks.screen();
        let turned = if !covered && over(ui, pen, [x, y, w, room]) { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        let desk = &self.console.desk;
        let found = desk.found(&Scene { plan: &held.plan, order: &held.order, parts: held.parts });
        let lit = mode == Mode::Rest && desk.selected.is_some() && desk.view.front.is_none() && desk.view.back == 0;
        let selected = desk.selected;
        let sight = if let Some((found, marked)) = found {
            let rows = layout::found_list(&held.plan, &found, held.load.as_ref());
            let shown = Some((desk.line.text.clone(), marked));
            let mut scroll = self.console.found_scroll - turned;
            if self.console.found_shown != shown {
                self.console.found_shown = shown;
                scroll = layout::scrolled_to(&rows, marked, scroll, room);
            }
            let sight = layout::in_sight(&rows, scroll, room);
            self.console.found_scroll = sight.scroll;
            side::tasks(pen, &tasks, &side::List { rows: &rows, sight, finished: held.finished, selected, found: Some((found.said(), marked)), lit: false, changed }, &held.plan.calendars);
            sight
        } else {
            (self.console.found_scroll, self.console.found_shown) = (0.0, None);
            self.console.scroll -= turned;
            self.console_show_selected(held, room);
            let sight = layout::in_sight(&held.tasks, self.console.scroll, room);
            self.console.scroll = sight.scroll;
            side::tasks(pen, &tasks, &side::List { rows: &held.tasks, sight, finished: held.finished, selected, found: None, lit, changed }, &held.plan.calendars);
            sight
        };

        self.console_notes(ui, pen, covered);
        (placed, [x, y, w, sight.height], load)
    }

    /// How sync stands: the lamp, a few words, and all of it for the pointer.
    /// Nothing on a board that is not synced, as on the old screen.
    fn console_sync(&self) -> (Option<side::Lamp>, String, String) {
        if demo() {
            return (Some(side::Lamp::InSync), "in sync · 3 devices".into(), String::new());
        }
        let (Some(device), Some(engine)) = (self.board.device(), self.console_engine()) else { return (None, String::new(), String::new()) };
        let live = engine.session == taskdeck_sync::SessionState::Live;
        let devices = engine.devices.iter().filter(|device| device.status == taskdeck_sync::DeviceStatus::Current).count();
        // What the sync has refused or replaced of one's own, and what has
        // happened to the board's devices and keys.
        let notices = deck_sync::open_notices(device.view().notices()).count() + engine.banners.iter().filter(|banner| !banner.acked).count();
        let (lamp, words) = match (live, engine.queued) {
            // Its connection may be up all the same.
            (_, 0) if !engine.stops.is_empty() => (side::Lamp::Offline, "sync stopped".to_string()),
            (_, waiting) if !engine.stops.is_empty() => (side::Lamp::Waiting, format!("sync stopped · {waiting} waiting")),
            (true, 0) if notices > 0 => (side::Lamp::InSync, format!("in sync · {}", layout::count(notices, "notice"))),
            (true, 0) => (side::Lamp::InSync, format!("in sync · {devices} device{}", if devices == 1 { "" } else { "s" })),
            (true, waiting) => (side::Lamp::Waiting, format!("sending {waiting}")),
            (false, 0) => (side::Lamp::Offline, "offline".to_string()),
            (false, waiting) => (side::Lamp::Waiting, format!("offline · {waiting} waiting")),
        };
        let mut hint = vec![deck_sync::sync_line(&engine, chrono::Utc::now().timestamp_millis())];
        hint.extend(engine.stops.iter().map(deck_sync::stop_line));
        if notices > 0 {
            hint.push(format!("{} in Settings → SYNC", layout::count(notices, "notice")));
        }
        (Some(lamp), words, hint.join("\n"))
    }

    /// The sync's own state, on a board that is synced.
    fn console_engine(&self) -> Option<taskdeck_sync::Status> {
        let status = self.board.device()?.status();
        status.engine.filter(|_| status.mode == taskdeck_device::Mode::Synced)
    }

    /// The notes: the same text and the same saving as the old notepad's
    /// (`show_notepad`), in the look's face.
    fn console_notes(&mut self, ui: &mut Ui, pen: &Pen, covered: bool) {
        // What another device has written is here at once, also while the
        // keyboard is in the notes: the next letter would write over it. Only
        // words of one's own that are not saved yet stand.
        let (version, id) = (self.board.version(), egui::Id::new("console_notes_text"));
        if std::mem::replace(&mut self.console.notes_of, version) != version && self.notes_focused && !self.board.notes_unsaved() {
            let text = self.board.notes_text();
            if text != self.notes_input {
                // The cursor stays at the word it was at, and `Ctrl+Z` takes back
                // only what was typed here.
                let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                if let Some(mut range) = state.cursor.char_range() {
                    for cursor in [&mut range.primary, &mut range.secondary] {
                        cursor.index = egui::text::CharIndex(carried(&self.notes_input, &text, cursor.index.0));
                    }
                    state.cursor.set_char_range(Some(range));
                }
                state.clear_undoer();
                state.store(ui.ctx(), id);
                self.notes_input = text;
            }
        }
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

        // A click that only wakes the screen does not begin to write.
        let only_wakes = self.console.night.is_deaf() && !self.notes_focused;

        // egui takes a carriage return for the end of a line in one place and
        // not in another, and a double click behind one would end the app.
        let one_kind = |text: &mut String| {
            if text.contains('\r') {
                *text = text.replace("\r\n", "\n").replace('\r', "\n");
            }
        };
        one_kind(&mut self.notes_input);
        // Tabs are spaces before the field has them, or its cursor would stand
        // among these afterwards.
        let writes = self.notes_focused;
        ui.input_mut(|input| {
            for event in &mut input.events {
                match event {
                    egui::Event::Paste(text) => {
                        one_kind(text);
                        *text = utilities::detab(text);
                    }
                    egui::Event::Key { key: Key::Tab, pressed: true, modifiers, .. } if writes && modifiers.is_none() => *event = egui::Event::Text(utilities::NOTEPAD_TAB.into()),
                    _ => {}
                }
            }
        });
        let [x, y, w, h] = side::notes_text();
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(pen.rect(x, y, w, h)).layout(Layout::top_down(Align::Min)));
        inside.set_clip_rect(pen.rect(x, y - 4.0, w + 4.0, h + 8.0));
        inside.visuals_mut().text_cursor.stroke = Stroke::new(1.0, look::AMBER);
        inside.visuals_mut().selection.bg_fill = look::ink(255, 200, 87, 0.3);
        let mut lines = |ui: &Ui, text: &dyn egui::TextBuffer, width: f32| {
            look::laid_out(ui, text.as_str(), look::set(look::WORD, 13.0), look::TEXT, 17.0, width)
        };
        let response = egui::ScrollArea::vertical()
            .id_salt("console_notes")
            .auto_shrink([false, false])
            .min_scrolled_height(h)
            .max_height(h)
            .show(&mut inside, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.notes_input)
                        .id(id)
                        // One beside an open menu or window does: were the letter
                        // after it the board's, `x` would finish a task.
                        .interactive(!only_wakes)
                        // Tab would open the typed line.
                        .lock_focus(true)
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
        // egui makes the field only as high as its words. What is clicked under
        // them is meant for the notes, too: the next letters must not be keys.
        let under = Rect::from_min_max(pos2(response.rect.left(), response.rect.bottom()), pen.rect(x, y - 4.0, w, h + 8.0).max);
        if !covered && under.is_positive() && {
            let under = ui.interact(under, egui::Id::new("console_notes_under"), egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::Text);
            under.is_pointer_button_down_on() || under.clicked()
        } {
            response.request_focus();
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(self.notes_input.chars().count()))));
            state.store(ui.ctx(), response.id);
        }
        self.notes_focused = response.has_focus();
        if response.lost_focus() {
            self.flush_notes();
        }
    }

    // ------------------------------------------------------------ the menus

    /// The menu's key on the TaskDeck strip, and the menu that is open: that
    /// one, with what the old screen's top bar had and the board has no key for
    /// yet, or the small one on an item.
    fn console_menu(&mut self, ui: &mut Ui, pen: &Pen, held: &Held, covered: bool) {
        let place = [side::MENU_KEY[0], 5.0, side::MENU_KEY[1], 20.0];
        // It lies over the light on the glass, but sleeps with the rest.
        side::menu_key(&pen.faded(1.0 - side::SLEEPS * self.console.night.asleep()), &Frame::new(1455.0, 2.0, 463.0, 0.0, 20.0), !covered && over(ui, pen, place));
        if covered {
            self.console.menu = None;
            return;
        }
        let key = ui.interact(pen.rect(place[0], place[1], place[2], place[3]), egui::Id::new("console_menu"), egui::Sense::CLICK).on_hover_text("Settings, archive, quit");
        if key.clicked() {
            self.console.menu = if self.console.menu == Some(Menu::App) { None } else { Some(Menu::App) };
            return;
        }
        let Some(menu) = self.console.menu else { return };
        let choice = |text: &str| side::MenuLine::Choice(text.to_string(), "");
        let (corner, lines, tasks, choices) = match menu {
            Menu::App => {
                let (lines, tasks) = self.console_app_menu(&held.plan);
                (side::MENU, lines, tasks, Vec::new())
            }
            Menu::Item { item, at } => {
                let choices = Desk::choices(&held.plan, item);
                (at, choices.iter().map(|(_, name)| choice(name)).collect(), Vec::new(), choices)
            }
            Menu::Day { day, at } => (at, day_menu(&held.plan, day), Vec::new(), Vec::new()),
        };
        let place = side::menu_box(corner, &lines, |text| look::words_width(&pen.painter, text, 12.0, false));
        // As large as it is, and where it is: egui would begin with 600 points,
        // push that back into the window, and let nothing through under it for
        // half a second.
        let there = pen.rect(place[0], place[1], place[2], place[3]);
        let area = egui::Area::new(egui::Id::new("console_menu_lines")).order(egui::Order::Foreground).fade_in(false).fixed_pos(there.min).default_size(there.size()).constrain(false);
        let chosen = area
            .show(ui.ctx(), |ui| {
                let [x, y, w, h] = place;
                ui.allocate_rect(pen.rect(x, y, w, h), egui::Sense::hover());
                let (mut pointed, mut chosen) = (None, None);
                for (n, [y, h]) in side::menu_choices(y, &lines).into_iter().enumerate() {
                    let row = ui.interact(pen.rect(x, y, w, h), ui.id().with(n), egui::Sense::CLICK);
                    if row.hovered() {
                        pointed = Some(n);
                    }
                    if row.clicked() {
                        chosen = Some(n);
                    }
                }
                // The shadow reaches past the area.
                side::menu(&pen.on(ui.ctx().layer_painter(ui.layer_id())), place, &lines, pointed);
                chosen
            })
            .inner;
        let mut next = None;
        match (menu, chosen) {
            (Menu::App, Some(n)) => {
                if let Some(task) = tasks.get(n) {
                    self.console_do(ui.ctx(), *task);
                }
            }
            (Menu::Item { item, at }, Some(n)) => match (choices.get(n), item) {
                (Some((Choice::Kinds, _)), Item::Event(EventId::Job(day, _))) => next = Some(Menu::Day { day, at }),
                (Some((choice, _)), _) => self.console_choose(item, *choice),
                (None, _) => {}
            },
            (Menu::Day { day, .. }, Some(n)) => {
                let held = self.console_followed();
                let selected = self.console.desk.returns_to();
                let act = match DayType::ALL.get(n) {
                    Some(kind) => self.console.desk.switch(&held.plan, &[day], *kind),
                    None if n == DayType::ALL.len() && is_changed(&held.plan, day) => self.console.desk.back_to_usual(&held.plan, day),
                    None => Act::Page(Page::Settings),
                };
                self.console_act(act, selected);
            }
            (_, None) => {}
        }
        // A press anywhere else puts it away, and does nothing more.
        if chosen.is_some() || (ui.input(|i| i.pointer.any_pressed()) && !over(ui, pen, place)) {
            self.console.menu = next;
        }
    }

    /// The TaskDeck menu: its lines, and what each of its choices does.
    fn console_app_menu(&self, plan: &Plan) -> (Vec<side::MenuLine>, Vec<Task>) {
        use side::MenuLine;
        let choice = |text: String, key| MenuLine::Choice(text, key);
        let mut lines = vec![
            choice("Settings".into(), "s"),
            choice(format!("Archive · {} in it", if demo() { demo_archive().len() } else { self.board.archive.entries().iter().filter(|row| layout::page::is_kept(row)).count() }), "a"),
            choice("All keys".into(), "?"),
            choice("Fill the day in front".into(), "f"),
            choice("Reset the plan".into(), "g"),
        ];
        let mut tasks = vec![Task::Settings, Task::Archive, Task::Keys, Task::Fill, Task::Reset];
        for old in &plan.old_plans {
            let day = if old.day == 0 { "today".into() } else { layout::day_name(plan, old.day, false) };
            lines.push(choice(format!("Bring back the plan from before the reset · {day} {}", layout::clock(old.minute)), ""));
            tasks.push(Task::BringBack(old.id));
        }
        let hidden = self.console.marks.hidden() + plan.skipped();
        if hidden > 0 {
            let events = if hidden == 1 { "hidden event".to_string() } else { format!("{hidden} hidden events") };
            lines.push(choice(format!("Show the {events} again"), ""));
            tasks.push(Task::ShowHidden);
        }
        let (from, to) = plan.window();
        lines.extend([MenuLine::Rule, MenuLine::Info(format!("Day window {}–{} · type window 7-24", layout::clock(from), layout::clock(to))), MenuLine::Rule, choice("Quit".into(), "")]);
        tasks.push(Task::Quit);
        (lines, tasks)
    }

    fn console_do(&mut self, ctx: &Context, task: Task) {
        let held = self.console_followed();
        let selected = self.console.desk.returns_to();
        match task {
            Task::Settings => drop(self.console_act(Act::Page(Page::Settings), selected)),
            Task::Archive => drop(self.console_act(Act::Page(Page::Archive), selected)),
            Task::Keys => self.console.desk.sheet = !self.console.desk.sheet,
            Task::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
            // The rest changes the board, and a preview is decided first.
            _ if self.console.desk.undecided() => {}
            Task::Fill | Task::Reset => {
                let key = Press::Key(if task == Task::Fill { 'f' } else { 'g' });
                let act = self.console.desk.from_rest(&Scene { plan: &held.plan, order: &held.order, parts: held.parts }, key);
                self.console_act(act, selected);
            }
            Task::BringBack(id) => {
                let act = self.console.desk.bring_back(&held.plan, id);
                self.console_act(act, selected);
            }
            Task::ShowHidden => {
                self.console.marks.show_hidden();
                self.console.changes += 1;
                self.console_save_marks();
                // What was skipped in the inbox waits there again.
                if let Some(sorting) = held.plan.sorting.unskipped()
                    && self.console_sort(sorting)
                {
                    let text = "What was skipped waits in the inbox again · i opens it".into();
                    self.console.desk.said = Some(crate::console::desk::Said { text, undo: true, warns: false, archives: None });
                }
            }
        }
    }

    fn console_choose(&mut self, item: Item, choice: Choice) {
        let held = self.console_followed();
        let selected = self.console.desk.returns_to();
        let act = self.console.desk.choose(&Scene { plan: &held.plan, order: &held.order, parts: held.parts }, item, choice);
        self.console_act(act, selected);
    }
}

/// What a day can be: the four kinds, the one it is marked, and the way back to
/// its usual one where it was changed.
fn day_menu(plan: &Plan, day: i32) -> Vec<side::MenuLine> {
    use crate::console::offer::{hours_said, named};
    use side::MenuLine;
    let (kind, own) = (plan.day_type(day), plan.own_job.contains_key(&day));
    let mut lines = vec![MenuLine::Info(layout::day_name(plan, day, true))];
    lines.extend(DayType::ALL.iter().map(|of| MenuLine::One(*of == kind && !own, format!("{} · {}", named(*of), hours_said(plan, *of)))));
    if is_changed(plan, day) {
        let hours = if own && !plan.switched.contains_key(&day) { " hours" } else { "" };
        lines.extend([MenuLine::Rule, MenuLine::Choice(format!("Back to the usual{hours}: {}", plan.usual_type(day).name().to_lowercase()), "")]);
    }
    lines.extend([MenuLine::Rule, MenuLine::Choice(USUAL.into(), "")]);
    lines
}

/// Whether a day is not as the usual week has it.
fn is_changed(plan: &Plan, day: i32) -> bool {
    plan.switched.contains_key(&day) || plan.own_job.contains_key(&day)
}

/// How long the other days take to step back, in seconds.
const STEP_BACK: f32 = 0.18;

/// The demo board as `TASKDECK_DEMO` shows it, at the clock's minute: with
/// everything the pictures have, and what was done to it since.
#[cfg(debug_assertions)]
fn held_demo(source: Source, settings: &plan::Settings, played: &[Edit]) -> Held {
    let mut demo = layout::demo::Demo::read(Some(source.minute), settings.window);
    if std::env::var_os("TASKDECK_DEMO").is_some_and(|which| which == "change") {
        demo = demo.after_a_fetch();
    }
    demo.plan.settings = *settings;
    demo.plan.carry_out(played);
    let sorting = demo.plan.sorting.clone();
    for (at, calendar) in demo.plan.calendars.iter_mut().enumerate() {
        if let Some(of) = sorting.calendars.get(&(at as u64)).filter(|of| !of.letters.is_empty()) {
            calendar.letters.clone_from(&of.letters);
        }
    }
    let load = demo.plan.load();
    let tasks = layout::task_list(&demo.plan, &demo.ranked, Some(&load));
    Held {
        order: order_of(&tasks),
        tasks,
        marks: layout::landmarks(&demo.plan),
        cues: layout::cues(&demo.plan),
        alert: layout::alert(&demo.plan, PARTS, Some(&load)),
        load: Some(load),
        parts: PARTS,
        feeds: HashMap::new(),
        finished: demo.archive.len(),
        weather: demo.weather,
        plan: demo.plan,
        source,
    }
}

#[cfg(debug_assertions)]
fn demo_archive() -> Vec<crate::archive::Archived> {
    layout::demo::Demo::read(None, plan::Settings::default().window).archive
}

/// The demo's usual week, with the window and the limit a picture is taken
/// with.
#[cfg(debug_assertions)]
fn demo_settings(own: &plan::Settings) -> plan::Settings {
    plan::Settings { window: own.window, limit: own.limit, ..layout::demo::Demo::read(None, own.window).plan.settings }
}

#[cfg(not(debug_assertions))]
fn held_demo(_: Source, _: &plan::Settings, _: &[Edit]) -> Held {
    unreachable!("a release build has no demo board")
}

#[cfg(not(debug_assertions))]
fn demo_archive() -> Vec<crate::archive::Archived> {
    Vec::new()
}

#[cfg(not(debug_assertions))]
fn demo_settings(own: &plan::Settings) -> plan::Settings {
    *own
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

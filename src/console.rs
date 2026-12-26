//! Where everything stands on the new main screen (CONSOLE, DOCUMENTATION.md
//! §14.19): how tall each row is, which lane an item and its name go into,
//! where a line stops at a word, what a week's cell says, what comes next, and
//! the order and the words of the task list.
//!
//! All of it is a function from a [`Plan`] and a [`View`] to positions, in
//! whole points of a stage 1920 by 1080; nothing here draws. A window is never
//! built in a test, so the tests hold these positions to the handover's
//! measurements instead (`tests`). Words are measured by whoever calls, in the
//! face they are drawn in ([`Measure`]).
//!
//! It follows the prototype's `render.js`, `day.js` and `weeks.js` (branch
//! `design/next-screen`) step by step; names in the comments are theirs.

use std::borrow::Cow;
use std::collections::HashMap;

use chrono::Datelike;
use serde::{Deserialize, Serialize};

use crate::plan::{self, Change, DayType, EventId, Horizon, Load, Plan, Span, Task};
use desk::Acting;

/// How wide `text` is at a size, medium or semibold, in the face for words.
pub type Measure<'a> = &'a dyn Fn(&str, f32, bool) -> f32;

/// A row's label, and the time area beside it.
pub const LABEL: i32 = 150;
pub const TIME: i32 = 1300;
/// The board: where it starts, and how tall it is.
pub const BOARD_TOP: i32 = 100;
pub const BOARD: i32 = 976;
/// What a board window spends above its rows and below them, and the gap to
/// the next one.
const STRIP: i32 = 19;
const FOOT: i32 = 3;
const GAP: i32 = 4;

// ---------------------------------------------------------------- words

pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const WEEKDAYS: [&str; 7] = crate::tasks::WEEKDAY_NAMES;

/// "13:05"; midnight at a day's end is "24:00".
pub fn clock(minute: i32) -> String {
    format!("{:02}:{:02}", minute.div_euclid(60), minute.rem_euclid(60))
}

/// The same for a minute that may lie on a later day: "02:00", not "26:00".
fn of_the_day(minute: i32) -> String {
    clock(if minute > plan::DAY { minute % plan::DAY } else { minute })
}

/// "45m", "2h", "1h30".
pub fn duration(minutes: i32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h{m:02}"),
    }
}

/// A length for a chart: whole hours from ten on, quarters below.
pub fn rough(minutes: i32) -> String {
    let near = |step: i32| (f64::from(minutes) / f64::from(step) + 0.5).floor() as i32;
    if minutes >= 600 { format!("{}h", near(60)) } else { duration(near(15) * 15) }
}

/// "1 item", "3 items".
pub fn count(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// "Mon 21", or with its month "Mon 21 Dec".
pub fn day_name(plan: &Plan, day: i32, month: bool) -> String {
    let date = plan.date(day);
    let short = format!("{} {}", WEEKDAYS[plan.weekday(day) as usize], date.day());
    if month { format!("{short} {}", MONTHS[date.month0() as usize]) } else { short }
}

/// The room `text` is given: every figure as wide as a 0, so that a name does
/// not move when a time in it does.
fn width(measure: Measure, text: &str, size: f32, semibold: bool) -> f32 {
    let even: String = text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
    measure(&even, size, semibold)
}

/// `width`, rounded up to a whole point.
fn whole(measure: Measure, text: &str, size: f32, semibold: bool) -> i32 {
    width(measure, text, size, semibold).ceil() as i32
}

// ---------------------------------------------------------------- the hour scale

/// The hours across a row: the day window over the whole time area, or all
/// but a cap at its end when the window closes before midnight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub from: i32,
    pub to: i32,
    /// How wide the hours are together, and the cap.
    pub width: i32,
    pub cap: i32,
}

impl Scale {
    pub fn new((from, to): Span) -> Scale {
        let cap = if to < plan::DAY { 91 } else { 0 };
        Scale { from, to, width: TIME - cap, cap }
    }

    /// Where a minute is, on a whole point.
    pub fn x(&self, minute: i32) -> i32 {
        let across = f64::from(minute - self.from) / f64::from(self.to - self.from) * f64::from(self.width);
        (across + 0.5).floor() as i32
    }

    /// The same, at the nearer edge for a minute outside the window.
    pub fn within(&self, minute: i32) -> i32 {
        self.x(minute).clamp(0, self.width)
    }

    /// How wide an hour is.
    pub fn hour(&self) -> f32 {
        self.width as f32 * 60.0 / (self.to - self.from) as f32
    }

    /// Where a point of time is, not on a whole point, and what time a point
    /// across is.
    pub fn across(&self, minute: f32) -> f32 {
        (minute - self.from as f32) / 60.0 * self.hour()
    }
    pub fn minute(&self, x: f32) -> f32 {
        self.from as f32 + x / self.hour() * 60.0
    }

    /// The window's whole hours.
    pub fn hours(&self) -> impl Iterator<Item = i32> {
        self.from / 60..self.to / 60
    }
}

// ---------------------------------------------------------------- what is in view

/// The windows on the board, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Window {
    Earlier,
    Today,
    Tomorrow,
    DaysAfter,
    Weeks,
}

/// What the user has brought into view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The day in front.
    pub front: Option<i32>,
    /// How many days are looked back; 0 for none.
    pub back: i32,
    /// How many weeks the far weeks are paged on.
    pub weeks_on: i32,
    pub rolled: Rolled,
}

/// Windows rolled up to their title strips. They stay so over a restart
/// (`marks`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rolled {
    pub tomorrow: bool,
    pub days_after: bool,
    pub weeks: bool,
}

impl View {
    fn rolled(&self, window: Window) -> bool {
        match window {
            Window::Earlier | Window::Today => false,
            Window::Tomorrow => self.rolled.tomorrow,
            Window::DaysAfter => self.rolled.days_after,
            // An earlier day needs the room.
            Window::Weeks => self.rolled.weeks || self.back > 0,
        }
    }
}

/// How far back the board can be looked at: as far as the calendars reach.
pub const DAYS_BACK: i32 = 60;

/// How far on the weeks can be paged.
const WEEKS_ON: i32 = 95;

/// A step through the board: a key, a click or the wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The next day to the front, or the one before; left of today is the
    /// past, a day at a time.
    Next,
    Previous,
    /// Back to the resting view; from there, today to the front.
    Today,
    /// One step back: Earlier, then the day in front, then the paged weeks.
    Back,
    /// So many weeks on, or back.
    Weeks(i32),
    /// A day to the front; the one that is there goes back.
    Front(i32),
    /// So many days further into the past, or nearer; 0 closes Earlier.
    Earlier(i32),
    /// Up to its title strip, or down again.
    Roll(Window),
}

impl View {
    /// Takes a step; `false` if it leads nowhere.
    pub fn step(&mut self, plan: &Plan, step: Step) -> bool {
        let before = *self;
        let last = plan.last_row();
        let shown = |view: &View| last + 1 + 7 * view.weeks_on..=last + 7 * (view.weeks_on + 5);
        match step {
            Step::Next if self.back > 0 => self.back -= 1,
            Step::Next => self.front = Some((self.front.unwrap_or(0) + 1).min(*shown(self).end())),
            Step::Previous if self.back > 0 || self.front.unwrap_or(0) == 0 => self.back = (self.back + 1).min(DAYS_BACK),
            Step::Previous => self.front = self.front.map(|day| day - 1),
            Step::Today if self.back > 0 || self.weeks_on > 0 || self.front.is_some() => (self.back, self.weeks_on, self.front) = (0, 0, None),
            Step::Today => self.front = Some(0),
            Step::Back if self.back > 0 => self.back = 0,
            Step::Back if self.front.is_some() => self.front = None,
            Step::Back => self.weeks_on = 0,
            Step::Weeks(by) => {
                self.weeks_on = (self.weeks_on + by).clamp(0, WEEKS_ON);
                let away = |day: &i32| *day > last && !shown(self).contains(day);
                self.front = self.front.filter(|day| !away(day));
            }
            Step::Front(day) => self.front = Some(day).filter(|_| self.front != Some(day)),
            Step::Earlier(0) => self.back = 0,
            Step::Earlier(by) => self.back = (self.back + by).clamp(0, DAYS_BACK),
            Step::Roll(Window::Tomorrow) => self.rolled.tomorrow = !self.rolled.tomorrow,
            Step::Roll(Window::DaysAfter) => self.rolled.days_after = !self.rolled.days_after,
            Step::Roll(Window::Weeks) => self.rolled.weeks = !self.rolled.weeks,
            Step::Roll(Window::Earlier | Window::Today) => {}
        }
        // A far day in front brings its week into view.
        self.weeks_on = page_for(plan, self);
        *self != before
    }

    /// The same days in view when `days` midnights have passed.
    pub fn after_midnight(&mut self, days: i32) {
        self.front = self.front.map(|day| day - days).filter(|day| *day >= 0);
        if self.back > 0 {
            self.back = (self.back + days).clamp(0, DAYS_BACK);
        }
    }
}

/// What a key on a board window's strip shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripKey {
    /// A window, and one before another: this day to the front, or back.
    ToFront,
    PutBack,
    Up,
    Down,
    Left,
    Right,
    Close,
}

/// The keys on a window's strip, from the left, and the step each takes. The
/// last ends 20 points before the strip does.
pub fn strip_keys(view: &View, window: Window) -> Vec<(StripKey, Step)> {
    let front = |day: i32| (if view.front == Some(day) { StripKey::PutBack } else { StripKey::ToFront }, Step::Front(day));
    let roll = |rolled: bool| (if rolled { StripKey::Down } else { StripKey::Up }, Step::Roll(window));
    match window {
        Window::Earlier => vec![(StripKey::Left, Step::Earlier(1)), (StripKey::Right, Step::Earlier(-1)), (StripKey::Close, Step::Earlier(0))],
        Window::Today => vec![front(0)],
        Window::Tomorrow => vec![front(1), roll(view.rolled.tomorrow)],
        Window::DaysAfter => vec![roll(view.rolled.days_after)],
        Window::Weeks => vec![(StripKey::Left, Step::Weeks(-5)), (StripKey::Right, Step::Weeks(5)), roll(view.rolled.weeks)],
    }
}

/// The parts of the board that wait for a later step on a real board; in a
/// test the demo data fills them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    /// The kinds of day, and what the clock says about today's.
    pub kinds: bool,
    /// The quiet evening.
    pub quiet: bool,
    /// Blocks whose time has passed ask what happened. Without it today's are
    /// drawn as over, and those of earlier days count as done.
    pub follow_up: bool,
}

/// The sky at an hour, in one word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub hour: i32,
    pub degrees: i32,
    pub sky: &'static str,
}

/// Everything the board is laid out from.
pub struct Input<'a> {
    pub plan: &'a Plan,
    pub view: View,
    pub parts: Parts,
    pub load: Option<&'a Load>,
    /// Today's and tomorrow's readings; empty without a forecast.
    pub weather: [&'a [Reading]; 2],
    pub measure: Measure<'a>,
    /// What is being done on the board.
    pub acting: &'a Acting,
}

impl Input<'_> {
    fn scale(&self) -> Scale {
        Scale::new(self.plan.window())
    }

    /// The block that is in hand has left its place.
    fn lifted(&self, id: u64) -> bool {
        self.acting.hand.as_ref().is_some_and(|hand| hand.from == Some(id))
    }

    /// It makes way for what is proposed.
    fn makes_way(&self, id: u64) -> bool {
        self.acting.offer.as_ref().is_some_and(|offer| offer.drops.contains(&id))
    }

    /// What is proposed on a day, by its place in the preview.
    fn proposed(&self, day: i32) -> impl Iterator<Item = (usize, &plan::planner::Proposed)> {
        self.acting.offer.iter().flat_map(|offer| &offer.blocks).enumerate().filter(move |(_, block)| block.day == day)
    }

    fn selected(&self, task: Option<u64>) -> bool {
        task.is_some() && task == self.acting.selected
    }

    /// How something with this name stands out: by the selection, or while a
    /// search goes on, by whether it is found.
    fn lit(&self, name: &str, selected: bool) -> Lit {
        match &self.acting.finds[..] {
            [] if selected => Lit::Selected,
            [] => Lit::No,
            words if line::has(name, words) => Lit::Found,
            _ => Lit::Faint,
        }
    }

    fn windows_of(&self, day: i32) -> Window {
        match day {
            ..0 => Window::Earlier,
            0 => Window::Today,
            1 => Window::Tomorrow,
            _ if day <= self.plan.last_row() => Window::DaysAfter,
            _ => Window::Weeks,
        }
    }
}

// ---------------------------------------------------------------- a day row

/// How a day is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Brought to the front: two lines an item.
    Front,
    /// Today and tomorrow at rest, the day after the one in front, Earlier.
    Large,
    /// One short line an item.
    Compact,
}

/// How near a deadline is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Urgency {
    /// Not today.
    Far,
    Today,
    LastHour,
    /// The last quarter of an hour.
    Final,
    /// Passed, not an hour ago.
    Missed,
    /// Passed longer ago.
    Past,
}

/// How near day and minute of a deadline are to now.
pub fn urgency(plan: &Plan, (day, minute): (i32, i32)) -> Urgency {
    match plan::abs(day, minute) - plan.now {
        ..-60 => Urgency::Past,
        -60..=0 => Urgency::Missed,
        1..=15 => Urgency::Final,
        16..=60 => Urgency::LastHour,
        _ if day == 0 => Urgency::Today,
        _ => Urgency::Far,
    }
}

/// The tag before a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    /// A calendar's two letters, by its place in the plan.
    Calendar(usize),
    /// A severity in a box; none is a dot.
    Severity(Option<u8>),
}

/// How a bar is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// An event, in its calendar's colour.
    Event,
    /// One nobody has sorted yet.
    Unsorted,
    Cancelled,
    /// A planned block.
    Planned,
    Running,
    /// Its time has passed, and nobody has said what happened.
    Waiting,
    Done,
    /// An event lies on it.
    Overlapped,
    /// A block of the preview; and the one under its cursor.
    Proposed,
    Marked,
}

impl Tag {
    /// The room it takes before a name: 14 for a calendar's letters and 13
    /// for a severity, 16 for either where a name is set at 15.
    pub fn width(self, size: f32) -> i32 {
        match self {
            _ if size == 15.0 => 16,
            Tag::Calendar(_) => 14,
            Tag::Severity(_) => 13,
        }
    }
}

/// What a bar stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Event(EventId),
    Block(u64),
    /// A block of the preview, by its place in it.
    Proposed(usize),
}

/// A bar of its exact length, and its whole name under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub item: Item,
    pub state: State,
    /// The colour of an event's bar.
    pub calendar: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub tag: Tag,
    /// The name's plate, and what it says: one line, or two.
    pub name_x: i32,
    pub name_y: i32,
    pub name_w: i32,
    pub name_h: i32,
    pub name: String,
    pub second: Option<String>,
    /// The name's size.
    pub size: f32,
    /// Over: drawn at 62 %.
    pub over: bool,
    /// It begins at this very minute.
    pub begins: bool,
    /// What is being done with it.
    pub lit: Lit,
}

/// How something stands out while something is done on the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lit {
    #[default]
    No,
    /// The selected task, a block or the deadline of it.
    Selected,
    /// The item cursor is on it.
    Picked,
    /// It is being dragged elsewhere: this is where it came from.
    Lifted,
    /// The inbox asks what it should become.
    Asked,
    /// A search has found it, or goes past it.
    Found,
    Faint,
}

impl Bar {
    /// Whether its name is semibold: planned work, and what is on two lines;
    /// not what is done or cancelled.
    pub fn semibold(&self) -> bool {
        match self.state {
            State::Event | State::Unsorted => self.second.is_some(),
            State::Planned | State::Running | State::Waiting | State::Overlapped | State::Proposed | State::Marked => true,
            State::Done | State::Cancelled => false,
        }
    }

    /// How wide the plate behind its name is painted, its words being `first`
    /// and `second` wide: 2 points, the tag, 5, the words, and 4. The lanes
    /// keep a little more free (`name_w`).
    pub fn plate_width(&self, first: f32, second: f32) -> f32 {
        (self.tag.width(self.size) as f32 + 5.0 + first).max(second) + 6.0
    }
}

/// A deadline's name on its plate.
#[derive(Clone, Debug, PartialEq)]
pub struct Plate {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// It ends at its pin; else it starts there.
    pub ends: bool,
    pub urgency: Urgency,
    /// Its tag; none for a deadline that is not a task yet.
    pub severity: Option<Option<u8>>,
    pub text: String,
    pub size: f32,
    /// The task it belongs to, if it is one.
    pub task: Option<u64>,
    pub lit: Lit,
}

/// A deadline's line, in the pieces between the words it would cross.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub x: i32,
    pub pieces: Vec<(f32, f32)>,
    pub urgency: Urgency,
    pub task: Option<u64>,
    pub lit: Lit,
}

/// Time that is spoken for.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub id: EventId,
    pub x: i32,
    pub w: i32,
    pub kind: ZoneKind,
    pub calendar: usize,
    /// Its name, where it says something and has room.
    pub name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKind {
    Routine,
    /// A routine of every day on a compact row: only the veil.
    Unmarked,
    Job,
    /// The way to the job, or from it.
    Way,
}

/// A free stretch, and its length where there is room to say it.
#[derive(Clone, Debug, PartialEq)]
pub struct Free {
    pub span: Span,
    pub x: i32,
    pub w: i32,
    pub text: Option<String>,
    /// Its number, while a block is in hand on this day.
    pub number: Option<usize>,
    /// Its words keep clear of the waiting now flag.
    pub after_flag: bool,
}

/// The block in hand, on its day; or the hours that are being typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub x: i32,
    pub w: i32,
    /// It ends after its task's deadline.
    pub late: bool,
    /// It is not in hand, but typed.
    pub typed: bool,
    /// What it says where the row has room for more than a bar.
    pub words: Option<HeldWords>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeldWords {
    /// When it starts and ends, on the scale.
    pub times: [String; 2],
    /// The free time before it and after it: from, how wide, how long.
    pub around: Vec<(i32, i32, String)>,
    pub name: String,
    /// The line under the name, its parts; those that count are set stronger.
    pub detail: Vec<(String, bool)>,
}

/// A deadline that is being typed, or an all-day event: a plate that says what
/// it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Typed {
    /// Where it starts, a deadline's at its minute, and its top; near the end
    /// of the hours it ends there.
    pub x: i32,
    pub y: i32,
    pub ends: bool,
    /// Its name, and what comes after it.
    pub name: String,
    pub more: String,
}

/// The now line of today's row.
#[derive(Clone, Debug, PartialEq)]
pub struct NowLine {
    pub x: i32,
    pub pieces: Vec<(f32, f32)>,
    /// The flag, on a large or front row: its text, how far down it is, and
    /// whether it stands left of the line.
    pub flag: Option<(String, i32, bool)>,
    /// Before the window's first hour, or after its last.
    pub waits: bool,
}

/// An all-day event's band.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub id: EventId,
    pub y: i32,
    pub calendar: usize,
    pub text: String,
    /// The item cursor is on it.
    pub picked: bool,
}

/// A backdrop: a dashed outline. While it is on, its words stand beside the
/// now line, `words` in from its left.
#[derive(Clone, Debug, PartialEq)]
pub struct Backdrop {
    pub id: EventId,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    /// Where it and its words begin and end: a short one has longer words, and
    /// late in the day they stand further left.
    pub reach: (i32, i32),
    pub calendar: usize,
    pub text: String,
    pub words: Option<i32>,
    pub picked: bool,
}

/// A line for something before the window, or after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    /// What can be picked here; not what began the day before.
    pub id: Option<EventId>,
    pub text: String,
    pub calendar: usize,
    /// On the last line there is height for: how many more there are.
    pub more: usize,
}

/// How far down in the cap at a row's end the line `n` stands; each is 13 high.
pub fn cap_line(n: usize) -> i32 {
    4 + 15 * n as i32
}

/// As many lines as there is height for.
fn that_fit(mut lines: Vec<Aside>, room: usize) -> Vec<Aside> {
    let more = lines.len().saturating_sub(room);
    lines.truncate(room);
    if let Some(last) = lines.last_mut() {
        last.more = more;
    }
    lines
}

/// How much on a row has no room, and where that is said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct More {
    pub count: usize,
    pub x: i32,
    pub w: i32,
}

/// What stands on a day's label.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub number: u32,
    pub weekday: &'static str,
    pub month: &'static str,
    /// The kind of day, and whether it was switched.
    pub kind: Option<(DayType, bool)>,
    /// "3 days ago" on an earlier day.
    pub ago: Option<String>,
    /// The parts of a large row's bar: taken, planned, still to plan.
    pub meter: [f32; 3],
    /// "0m", of "1h45".
    pub planned: String,
    pub share: Option<String>,
    pub over_limit: bool,
    /// "2h30", of a preview.
    pub proposed: Option<String>,
    pub free: String,
    pub tight: bool,
    /// "3 items".
    pub items: String,
    /// Hours worked on an earlier day.
    pub worked: Option<String>,
    /// A compact row's all-day event, and how many more there are.
    pub all_day: Option<(usize, String, usize)>,
    /// What was over before the window starts, or runs on from yesterday.
    pub before: Vec<Aside>,
}

impl Label {
    /// How far down in the row the line `n` for what lies before the window
    /// stands; each is 13 high.
    pub fn line(&self, compact: bool, n: usize) -> i32 {
        let first = if compact { 18 + if self.all_day.is_some() { 14 } else { 0 } } else { 73 + if self.proposed.is_some() { 13 } else { 0 } };
        first + 15 * n as i32
    }
}

/// A day row, laid out. Positions are from the time area's left edge and the
/// row's top.
#[derive(Clone, Debug, PartialEq)]
pub struct DayRow {
    pub day: i32,
    /// From the top of the board; the height without the gap to the next row.
    pub y: i32,
    pub h: i32,
    pub mode: Mode,
    pub in_front: bool,
    pub after_front: bool,
    pub weekend: bool,
    /// Today or tomorrow at rest, written to be read from the chair.
    pub at_rest: bool,
    pub label: Label,
    /// The height of its own hour scale; 0 where the title strip has it.
    pub scale: i32,
    pub taken: Vec<(i32, i32)>,
    pub free: Vec<Free>,
    pub zones: Vec<Zone>,
    /// The quiet evening: where, and where its word stands.
    pub quiet: Option<(i32, i32, Option<i32>)>,
    /// How much of today has passed.
    pub passed: i32,
    pub now: Option<NowLine>,
    /// A compact row's all-day event: a line along its top.
    pub all_day_line: Option<usize>,
    /// How far down the weather is, and its readings.
    pub weather: Option<(i32, Vec<(i32, Reading)>)>,
    pub bands: Vec<Band>,
    pub backdrops: Vec<Backdrop>,
    /// Where an event was before its calendar moved it: from, how wide, and
    /// whether there is room to say so.
    pub was: Vec<(i32, i32, bool)>,
    pub pins: Vec<Pin>,
    pub plates: Vec<Plate>,
    pub bars: Vec<Bar>,
    /// Names there was no room for.
    pub more: Option<More>,
    /// What starts after the window, or runs on past it.
    pub later: Vec<Aside>,
    /// Free time takes a block: a task is selected, or one is in hand.
    pub open: bool,
    /// Where `p` would put the selected task: from, how wide.
    pub preview: Option<(i32, i32)>,
    pub held: Option<Held>,
    pub typed: Option<Typed>,
}

/// An item on its way into a lane.
struct Placed {
    /// Its place in the plan, or in the row's deadlines.
    of: Of,
    start: i32,
    end: i32,
    title: String,
    line: String,
    detail: String,
    rank: u8,
    /// It has a tag before its name.
    tagged: bool,
    x: i32,
    w: i32,
    name_x: i32,
    name_w: i32,
    /// The left edge of what it needs, bar or name, and how much it needs.
    left: i32,
    needs: i32,
    /// A deadline's two places: ending at its pin, and starting at it.
    ends_at: Option<i32>,
    starts_at: i32,
    ends: bool,
    lane: usize,
}

#[derive(Clone, Copy)]
enum Of {
    Event(usize),
    Block(usize),
    Due(usize),
    Proposed(usize),
}

/// Deadlines on one minute that share a plate.
struct Due {
    minute: i32,
    urgency: Urgency,
    severity: Option<Option<u8>>,
    title: String,
    task: Option<u64>,
    /// The other tasks that share its plate, and the calendars' entries on it
    /// that nobody has made a task yet.
    others: Vec<u64>,
    entries: Vec<EventId>,
}

/// What stands above a row's lanes.
enum Lead {
    Weather(i32),
    AllDay(usize, i32),
    Backdrop(usize, i32),
}

/// A day row before its height is settled: what is in it, and how tall it
/// would like to be (`buildDay`).
struct Build {
    day: i32,
    mode: Mode,
    big: bool,
    /// The names' size at rest: 15 for today, 13 for tomorrow and an earlier
    /// day, 0 elsewhere.
    rest: i32,
    scale: i32,
    /// Where the lanes start, and how tall one is.
    lanes_top: i32,
    lane: i32,
    lanes: usize,
    two_lines: bool,
    items: Vec<Placed>,
    dues: Vec<Due>,
    lead: Vec<Lead>,
    all_day: Vec<usize>,
    natural: i32,
    /// What its label needs, and what that needs without any line for what lies
    /// before the window or runs all day.
    label: i32,
    bare: i32,
}

/// The room a tag takes before a name.
fn tag_width(event: bool, rest: i32) -> i32 {
    match (event, rest) {
        (_, 15) => 16,
        (true, _) => 14,
        (false, _) => 13,
    }
}

/// How often a title comes in the days in view: three or more is routine, for
/// a calendar does not say that an event repeats.
struct Titles(HashMap<String, usize>);

impl Titles {
    fn of(input: &Input) -> Titles {
        let plan = input.plan;
        let far = plan.last_row() + 1 + 7 * input.view.weeks_on;
        let in_view = |day: i32| (0..=plan.last_row()).contains(&day) || (far..far + 35).contains(&day);
        let mut seen = std::collections::HashSet::new();
        let mut counts = HashMap::new();
        for event in plan.events.iter().filter(|event| in_view(event.day) && !event.all_day) {
            if seen.insert((event.title.as_str(), event.day)) {
                *counts.entry(event.title.clone()).or_insert(0) += 1;
            }
        }
        Titles(counts)
    }

    fn often(&self, title: &str) -> bool {
        self.0.get(title).is_some_and(|n| *n >= 3)
    }
}

/// The state a block is in.
fn block_state(plan: &Plan, block: &plan::Block, parts: Parts) -> State {
    if block.done || (block.day < 0 && !parts.follow_up) {
        State::Done
    } else if plan.ended(block) {
        if parts.follow_up { State::Waiting } else { State::Planned }
    } else if block.day == 0 && block.start <= plan.now {
        State::Running
    } else if !block.kept && plan.overlapped(block) {
        State::Overlapped
    } else {
        State::Planned
    }
}

/// The name and severity of a block's task, also of one that is gone.
fn block_task(plan: &Plan, block: &plan::Block) -> (String, Option<u8>) {
    if let Some((name, severity)) = &block.gone {
        return (name.clone(), *severity);
    }
    plan.task(block.task).map_or_else(|| ("finished task".to_string(), Some(3)), |task| (task.name.clone(), task.severity))
}

/// The deadlines of a day; those on one minute share a flag, "+3 more", led by
/// the most severe. The day in front shows up to three apart.
fn dues_of(plan: &Plan, day: i32, apart: bool) -> Vec<Due> {
    let window_end = plan.window().1;
    let mut by_minute: std::collections::BTreeMap<i32, Vec<Due>> = std::collections::BTreeMap::new();
    for task in plan.due_on(day) {
        let (_, minute) = task.due.unwrap_or((day, window_end));
        let title = format!("{}{}", if task.star { "★ " } else { "" }, task.name);
        by_minute.entry(minute).or_default().push(Due { minute, urgency: urgency(plan, (day, minute)), severity: Some(task.severity), title, task: Some(task.id), others: Vec::new(), entries: Vec::new() });
    }
    for arrival in plan.arrivals.iter().filter(|arrival| arrival.due.0 == day) {
        let minute = arrival.due.1;
        by_minute.entry(minute).or_default().push(Due { minute, urgency: urgency(plan, arrival.due), severity: None, title: format!("{} ?", arrival.title), task: None, others: Vec::new(), entries: vec![arrival.id] });
    }
    let at = |minute: i32| if minute >= window_end { String::new() } else { format!(" · {}", clock(minute)) };
    let mut flags = Vec::new();
    for (minute, mut group) in by_minute {
        if group.len() == 1 || (apart && group.len() <= 3) {
            for due in &mut group {
                due.title.push_str(&at(minute));
            }
            flags.extend(group);
            continue;
        }
        let others = group.len() - 1;
        let weight = |due: &Due| due.severity.map_or(0, |severity| severity.unwrap_or(3));
        let mut lead = 0;
        for at in 1..group.len() {
            if weight(&group[at]) > weight(&group[lead]) {
                lead = at;
            }
        }
        let mut due = group.swap_remove(lead);
        due.others = group.iter().filter_map(|due| due.task).collect();
        due.entries.extend(group.iter().flat_map(|due| &due.entries));
        due.title = format!("{}  +{others} more{}", due.title, at(minute));
        flags.push(due);
    }
    flags
}

/// Words wider than the hours are cut this much before their end, which leaves
/// room to say how much is not shown.
pub const CUT_BEFORE: i32 = 72;

/// Puts the items into lanes (`lay`): from left to right, first fit, each with
/// 6 points free around its bar and its name; then each deadline on whichever
/// side of its pin reaches the higher lane. `by_rank` packs again for a row
/// that cannot hold them all: deadlines first, then blocks, one-off events,
/// and last what repeats; it keeps this stretch of the first lane free, from
/// and to. Returns how many lanes there are.
fn pack(items: &mut [Placed], scale: &Scale, measure: Measure, mode: Mode, rest: i32, two_lines: bool, by_rank: Option<(i32, i32)>) -> usize {
    let widest = scale.width - CUT_BEFORE;
    let size = if two_lines { 12.0 } else if rest > 0 { rest as f32 } else { 11.0 };
    for item in items.iter_mut() {
        item.x = scale.within(item.start);
        item.w = (scale.within(item.end) - item.x).max(3);
        if let Of::Due(_) = item.of {
            let size = due_size(mode, rest);
            let tag = if item.tagged { tag_width(false, rest) + 5 } else { 0 };
            item.needs = (whole(measure, &item.title, size, true) + tag + 16).min(widest);
            item.ends_at = (item.x - item.needs >= 0).then_some(item.x - item.needs);
            item.starts_at = item.x.min(scale.width - item.needs).max(0);
            continue;
        }
        let event = matches!(item.of, Of::Event(_));
        let tag = (tag_width(event, rest) + 5) as f32;
        let words = if two_lines {
            (width(measure, &item.title, 12.0, true) + tag).max(width(measure, &item.detail, 11.0, false))
        } else {
            width(measure, &item.line, size, !event) + tag
        };
        item.name_w = (words.ceil() as i32 + 7).min(widest);
        item.name_x = item.x.min(scale.width - item.name_w).max(0);
        item.left = item.x.min(item.name_x);
        item.needs = (item.x + item.w).max(item.name_x + item.name_w) - item.left;
    }

    let mut lanes: Vec<Vec<(i32, i32)>> = by_rank.filter(|(from, to)| from < to).map(|free| vec![free]).into_iter().collect();
    fn low(lanes: &[Vec<(i32, i32)>], from: i32, to: i32) -> usize {
        lanes.iter().position(|lane| lane.iter().all(|(a, b)| to + 6 <= *a || from >= b + 6)).unwrap_or(lanes.len())
    }
    let put = |lanes: &mut Vec<Vec<(i32, i32)>>, item: &mut Placed| {
        if let Of::Due(_) = item.of {
            let left = item.ends_at.map(|x| low(lanes, x, x + item.needs));
            let right = low(lanes, item.starts_at, item.starts_at + item.needs);
            item.ends = left.is_some_and(|left| left <= right);
            item.left = if item.ends { item.ends_at.unwrap_or(0) } else { item.starts_at };
        }
        let lane = low(lanes, item.left, item.left + item.needs);
        if lane == lanes.len() {
            lanes.push(Vec::new());
        }
        lanes[lane].push((item.left, item.left + item.needs));
        item.lane = lane;
    };
    let mut order: Vec<usize> = (0..items.len()).collect();
    if by_rank.is_some() {
        order.sort_by_key(|&at| (items[at].rank, items[at].x));
    } else {
        let due = |at: usize| matches!(items[at].of, Of::Due(_));
        order.sort_by_key(|&at| (due(at), if due(at) { items[at].x } else { items[at].left }));
    }
    for at in order {
        put(&mut lanes, &mut items[at]);
    }
    lanes.len()
}

fn due_size(mode: Mode, rest: i32) -> f32 {
    match (rest, mode) {
        (0, Mode::Front) => 12.0,
        (0, _) => 11.0,
        (rest, _) => rest as f32,
    }
}

impl Build {
    /// `buildDay`: what day `day` holds, shown as `mode`; `first` in its
    /// window, whose title strip is its hour scale.
    fn new(input: &Input, titles: &Titles, day: i32, mode: Mode, first: bool) -> Build {
        let (plan, scale) = (input.plan, input.scale());
        let front = mode == Mode::Front;
        let big = mode != Mode::Compact;
        let mut all_day: Vec<usize> = plan.placed_events_on(day).filter(|(_, event)| event.all_day).map(|(at, _)| at).collect();
        // One that starts today goes first, so a trip does not hide a holiday.
        all_day.sort_by_key(|&at| plan.events[at].day != day);
        let backdrops: Vec<usize> = plan.placed_events_on(day).filter(|(_, event)| event.backdrop && !event.all_day).map(|(at, _)| at).collect();

        let rest = if mode == Mode::Large && day < 2 && input.view.front.is_none() { if day == 0 { 15 } else { 13 } } else { 0 };
        let hours = if big && !first { if front { 17 } else if rest > 0 { 16 } else { 14 } } else { 0 };
        let mut y = hours + if big { 2 } else { 3 };
        let mut lead = Vec::new();
        if big && (0..2).contains(&day) {
            let forecast = !input.weather[day as usize].is_empty();
            if forecast {
                lead.push(Lead::Weather(y));
            }
            // The now flag hangs where the weather is, so today keeps its
            // place also without a forecast: nothing else may stand there.
            if forecast || day == 0 {
                y += 21;
            }
        }
        if big {
            for &at in &all_day {
                lead.push(Lead::AllDay(at, y));
                y += 17;
            }
        }
        for &at in &backdrops {
            lead.push(Lead::Backdrop(at, y));
            y += 17;
        }

        let dues = dues_of(plan, day, front);
        let mut items = Vec::new();
        let cancelled = |event: &plan::Event| event.change == Some(Change::Cancelled);
        let mut events: Vec<(usize, &plan::Event)> = plan
            .placed_events_on(day)
            .filter(|(_, event)| !event.all_day && !event.backdrop && !event.is_zone() && !event.over_by(scale.from) && event.start < scale.to)
            .collect();
        events.sort_by_key(|(_, event)| cancelled(event));
        for (at, event) in events {
            let mut title = String::new();
            if matches!(event.change, Some(Change::Moved { .. })) {
                title.push_str("⇄ ");
            }
            if event.star {
                title.push_str("★ ");
            }
            title.push_str(&event.title);
            if event.repeats {
                title.push_str(" ↻");
            }
            if event.unsorted {
                title.push_str(" ?");
            }
            if event.end > plan::DAY {
                title.push_str(&format!(" → {}", clock(event.end - plan::DAY)));
            }
            let routine = event.repeats || event.unsorted || titles.often(&event.title);
            items.push(Placed::new(Of::Event(at), event.start, event.end, title, &event.place, if routine { 3 } else { 2 }));
        }
        for (at, block) in input.proposed(day) {
            let title = plan.task(block.task).map_or("finished task", |task| task.name.as_str());
            items.push(Placed::new(Of::Proposed(at), block.start, block.end, title.into(), "", 1));
        }
        for (at, block) in plan.placed_blocks_on(day).filter(|(_, block)| !input.lifted(block.id) && !input.makes_way(block.id)) {
            let mark = match block_state(plan, block, input.parts) {
                State::Done => "✓ ",
                State::Waiting => "? ",
                State::Running => "▶ ",
                State::Overlapped => "! ",
                State::Event | State::Unsorted | State::Cancelled | State::Planned | State::Proposed | State::Marked => "",
            };
            items.push(Placed::new(Of::Block(at), block.start, block.end, format!("{mark}{}", block_task(plan, block).0), "", 1));
        }
        for (at, due) in dues.iter().enumerate() {
            let mut item = Placed::new(Of::Due(at), due.minute, due.minute, due.title.clone(), "", 0);
            // A deadline that is not a task yet has no severity to show.
            item.tagged = due.severity.is_some();
            items.push(item);
        }
        items.sort_by_key(|item| (item.start, -item.end));

        let mut two_lines = front;
        let mut lanes = pack(&mut items, &scale, input.measure, mode, rest, two_lines, None);
        if two_lines && lanes > 4 {
            // A crowded day in front falls back to one line each.
            two_lines = false;
            lanes = pack(&mut items, &scale, input.measure, mode, rest, false, None);
        }
        let lane = if two_lines { 43 } else if rest > 0 { rest + 14 } else if big { 22 } else { 18 };
        let body = y + lanes.max(1) as i32 * lane;
        let before = plan.at_its_hour(day).filter(|event| event.over_by(scale.from) && event.routine.is_none()).count() + plan.running_on(day).count();
        let before = before as i32;
        let proposed = input.proposed(day).next().is_some();
        let label = label_height(big, proposed, !all_day.is_empty(), before);
        let bare = label_height(big, proposed, false, 0) + 3;
        let least = if front { 236 } else if big { 86 } else { 0 };
        let natural = (if big { body + 21 + if front { 74 } else { 0 } } else { body + 1 }).max(least).max(label) + 3;
        Build { day, mode, big, rest, scale: hours, lanes_top: y, lane, lanes, two_lines, items, dues, lead, all_day, natural, label: (label + 3).max(24), bare }
    }

    /// How little it can do with. A compact row under a backdrop keeps room
    /// for one whole name, which the prototype does not: with a far day in
    /// front it cut today's by 8 points.
    fn least(&self) -> i32 {
        match self.mode {
            Mode::Front => 230,
            Mode::Large => self.label.max(76),
            Mode::Compact if self.lead.is_empty() || self.items.is_empty() => self.label,
            Mode::Compact => self.label.max(self.lanes_top + self.lane + 1 + 3),
        }
    }

    /// How little it comes down to when the days ask for more than the whole
    /// board. The prototype goes on taking it from today and tomorrow, until
    /// the other rows lie over them.
    fn last_resort(&self) -> i32 {
        if self.mode == Mode::Front { 150 } else { self.bare }
    }

    /// How many lanes there are in a row so high, without the gap under it.
    fn lanes_in(&self, h: i32) -> usize {
        ((h - self.lanes_top - if self.big { 20 } else { 1 }).div_euclid(self.lane)).max(1) as usize
    }

    /// Leaves out what stands above the lanes, the last first, until one lane
    /// is on the row, whose names would be cut otherwise. Returns how much
    /// that was.
    fn fit(&mut self, h: i32) -> usize {
        let mut left_out = 0;
        while let Some(Lead::AllDay(_, y) | Lead::Backdrop(_, y)) = self.lead.last() {
            let needs = if self.items.is_empty() { y + 15 } else { self.lanes_top + self.lane };
            if needs <= h {
                break;
            }
            self.lead.pop();
            self.lanes_top -= 17;
            left_out += 1;
        }
        left_out
    }
}

/// How tall a day's label is with so many lines for what lies before the
/// window; on a compact row an all-day event has one, too.
fn label_height(big: bool, proposed: bool, all_day: bool, before: i32) -> i32 {
    if big {
        return 74 + if proposed { 14 } else { 0 } + 15 * before;
    }
    let first = 7 + 14 * (1 + i32::from(all_day));
    // The prototype counts 14 a line, which is short of what they take from
    // the sixth on.
    first + (14 * before).max(15 * before - 5)
}

impl Placed {
    fn new(of: Of, start: i32, end: i32, title: String, place: &str, rank: u8) -> Placed {
        let line = match of {
            Of::Event(_) => format!("{} {title}", clock(start)),
            Of::Block(_) | Of::Proposed(_) => format!("{title} · {}", duration(end - start)),
            Of::Due(_) => title.clone(),
        };
        let shown_end = if end > plan::DAY { end - plan::DAY } else { end };
        let place = if place.is_empty() { String::new() } else { format!("{place} · ") };
        // One without a length has only its moment.
        let detail = if end > start { format!("{place}{}–{} · {}", clock(start), clock(shown_end), duration(end - start)) } else { format!("{place}{}", clock(start)) };
        Placed { of, start, end, title, line, detail, rank, tagged: true, x: 0, w: 0, name_x: 0, name_w: 0, left: 0, needs: 0, ends_at: None, starts_at: 0, ends: false, lane: 0 }
    }
}

/// Words a line must not run through, or a name must keep clear of: from and
/// to across, from and to down.
type Rectangle = [f32; 4];

/// The pieces of the line at `x` from `from` to `to` that cross none of
/// `words`.
fn between(words: &[Rectangle], x: i32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let x = x as f32;
    let mut pieces = vec![(from, to)];
    for [_, _, top, bottom] in words.iter().copied().filter(|word| x > word[0] - 1.0 && x < word[1] + 1.0) {
        pieces = pieces
            .into_iter()
            .flat_map(|(a, b)| if bottom <= a || top >= b { vec![(a, b)] } else { [(a, top), (bottom, b)].into_iter().filter(|(a, b)| b - a >= 2.0).collect() })
            .collect();
    }
    pieces
}

/// Where a box `w` wide starts that stands as far to the right as it can in a
/// line `wide` long, as clear of all that is `taken` as names in a lane are of
/// each other.
fn rightmost(wide: i32, w: i32, taken: &[(f32, f32)]) -> Option<i32> {
    let last = wide - 2 - w;
    let free = |x: &i32| (0..=last).contains(x) && taken.iter().all(|(from, to)| (x + w + 6) as f32 <= *from || (x - 6) as f32 >= *to);
    taken.iter().map(|(from, _)| from.floor() as i32 - 6 - w).chain([last]).filter(free).max()
}

/// `renderDay`: the row at the height the screen gives it.
fn day_row(input: &Input, mut build: Build, y: i32, given: i32) -> DayRow {
    let (plan, scale, measure) = (input.plan, input.scale(), input.measure);
    let (day, big, rest, lane) = (build.day, build.big, build.rest, build.lane);
    let (now, h) = (plan.now, given - 3);
    let front = input.view.front;
    let in_window = (scale.from..scale.to).contains(&now);

    let mut left_out = build.fit(h);
    let label = label(input, &build, h, &mut left_out);
    let bar_h = if build.two_lines { 12 } else if rest > 0 { 9 } else if big { 7 } else { 4 };
    let name_down = if big { bar_h + 1 } else { bar_h };
    let name_h = if build.two_lines { 28 } else if rest > 0 { rest + 3 } else { 13 };
    let plate_h = if rest > 0 { rest + 7 } else if big { 18 } else { 15 };
    let room = build.lanes_in(h);
    // The now flag: right of the line, or left of it if that keeps a reading
    // of the weather clear.
    let readings: &[Reading] = if (0..2).contains(&day) { input.weather[day as usize] } else { &[] };
    let flag = (day == 0 && big && in_window).then(|| {
        let x = scale.x(now);
        let hit = |from: i32, to: i32| readings.iter().map(|r| scale.x(r.hour * 60)).find(|r| from < r + 62 && to > r + 4);
        let room = if rest > 0 { 50 } else { 44 };
        let (right, left) = (hit(x + 3, x + 3 + room), hit(x - 3 - room, x - 3));
        let flips = x > scale.width - 64 || (right.is_some() && left.is_none() && x > room + 6);
        // The reading under it is left out.
        (flips, if flips { left } else if left.is_some() { right } else { None })
    });
    let running = |event: &plan::Event| day == 0 && event.start < now && event.end > now;
    let mut pins_from = build.scale;
    let mut above: Vec<Rectangle> = Vec::new();
    let widest = (scale.width - CUT_BEFORE) as f32;
    for lead in &build.lead {
        match *lead {
            Lead::Weather(y) => pins_from = y + 20,
            Lead::AllDay(at, y) => {
                let event = &plan.events[at];
                let text = format!("{}{} · day 1 of {}", if event.star { "★ " } else { "" }, event.title, event.days);
                above.push([0.0, (28.0 + width(measure, &text, 11.0, false)).min(widest), y as f32, (y + 15) as f32]);
            }
            Lead::Backdrop(at, y) => {
                let event = &plan.events[at];
                let x = if running(event) { scale.x(now) } else { scale.within(event.start) } as f32;
                let wide = (90.0 + width(measure, &event.title, 11.0, false)).min(widest);
                // Late in the day its words stand further left.
                let x = if running(event) { x } else { x.min(scale.width as f32 - wide).max(0.0) };
                above.push([x, x + wide, y as f32, (y + 15) as f32]);
            }
        }
    }

    // Where names stand is settled first, so that lines and zones' names can
    // keep out of their way.
    let (lanes_top, mode, two_lines) = (build.lanes_top, build.mode, build.two_lines);
    let lane_top = |item: &Placed| lanes_top + item.lane as i32 * lane;
    let by_rank = |items: &mut [Placed], free: (i32, i32)| pack(items, &scale, measure, mode, rest, two_lines, Some(free));
    // The deadline of the task that is being planned keeps its name: where its
    // lane has no room, at the top of its pin.
    let (dues, tag_y) = (&build.dues, build.scale + 2);
    let tagged = |item: &Placed| matches!(item.of, Of::Due(at) if input.selected(dues[at].task) || dues[at].others.iter().any(|task| input.selected(Some(*task))));
    let name_at = |item: &Placed| -> Rectangle {
        let top = if item.lane < room { lane_top(item) } else { tag_y };
        let (x, w, h) = if let Of::Due(_) = item.of { (item.left, item.needs, plate_h) } else { (item.name_x, item.name_w, name_down + name_h) };
        [x as f32, (x + w) as f32, top as f32, (top + h) as f32]
    };
    let names_and_words = |items: &[Placed]| {
        let shown = || items.iter().filter(|item| item.lane < room || tagged(item));
        // A line may pass a bar, but not the words under it; a deadline's plate
        // simply covers it.
        let under_bar = |[left, right, top, bottom]: Rectangle| [left, right, top + name_down as f32, bottom];
        let words = above.iter().copied().chain(shown().filter(|item| !matches!(item.of, Of::Due(_))).map(|item| under_bar(name_at(item))));
        (shown().map(name_at).collect::<Vec<_>>(), words.collect::<Vec<_>>())
    };
    if build.lanes > room {
        by_rank(&mut build.items, (0, 0));
    }
    let (mut names, mut words) = names_and_words(&build.items);

    // How much has no room is said at the end of the hours, but on no name and
    // not on the now flag: rather before it. Where names fill the whole lane,
    // they make room.
    let hidden = |items: &[Placed]| left_out + items.iter().filter(|item| item.lane >= room && !tagged(item)).count();
    let wide = |count: usize| (measure(&format!("+{count} more"), 11.0, true) + 12.0).ceil() as i32;
    let count_at = |count: usize, names: &[Rectangle], words: &[Rectangle]| {
        let (from, to) = (tag_y as f32, (tag_y + 16) as f32);
        let mut taken: Vec<(f32, f32)> = names.iter().chain(words).filter(|o| o[2] < to && o[3] > from).map(|o| (o[0], o[1])).collect();
        if day == 0 && big && now >= scale.from {
            // After the last hour it points to where now is, and is wider.
            let (x, room) = (scale.within(now) as f32, if in_window { 50.0 } else { 72.0 });
            taken.push(if flag.is_none_or(|(flips, _)| flips) { (x - 2.0 - room, x) } else { (x - 1.0, x + 2.0 + room) });
        }
        rightmost(scale.width, wide(count), &taken)
    };
    let mut count = hidden(&build.items);
    let mut more_x = if count > 0 { count_at(count, &names, &words) } else { None };
    if count > 0 && more_x.is_none() {
        let at_most = left_out + build.items.len();
        let stays: Vec<Rectangle> = build.items.iter().filter(|item| tagged(item)).map(name_at).collect();
        let x = count_at(at_most, &stays, &above).unwrap_or(scale.width - 2 - wide(at_most));
        by_rank(&mut build.items, (x, x + wide(at_most)));
        (names, words) = names_and_words(&build.items);
        count = hidden(&build.items);
        // If all else fails it lies on what a long backdrop is called.
        more_x = count_at(count, &names, &words).or_else(|| count_at(count, &names, &[]));
    }
    let more = (count > 0).then(|| More { count, x: more_x.unwrap_or(scale.width - 2 - wide(count)), w: wide(count) });
    if let Some(more) = more {
        names.push([more.x as f32, (more.x + more.w) as f32, tag_y as f32, (tag_y + 16) as f32]);
    }
    if day == 0 && big && now < scale.from {
        // Before the first hour the now flag waits in this corner.
        names.push([0.0, 64.0, (h - 20) as f32, h as f32]);
    }
    let clear = |names: &[Rectangle], x0: i32, x1: i32, y0: i32, y1: i32| {
        !names.iter().any(|o| o[0] < x1 as f32 && o[1] > x0 as f32 && o[2] < y1 as f32 && o[3] > y0 as f32)
    };

    let lifted = |id: u64| input.lifted(id);
    let across = |start: i32, end: i32| (scale.within(start), scale.within(end) - scale.within(start));
    let taken = plan.busy(day, &lifted, false).into_iter().filter(|(start, end)| *end > scale.from && *start < scale.to).map(|(start, end)| across(start, end)).collect();

    // Free time, with its length written in it, and with a block in hand its
    // number; but nothing where that one is.
    let hand = input.acting.hand.as_ref().filter(|hand| hand.day == day);
    let would = input.acting.would.as_ref().filter(|would| would.day == day);
    let typed_hours = would.and_then(|would| if let line::Be::Hours(span) = would.be { Some(span) } else { None });
    let mut gaps = if day < 0 { Vec::new() } else { plan.gaps(day, &lifted, false) };
    for (_, block) in input.proposed(day) {
        let cut = |(from, to): Span| if block.end <= from || block.start >= to { vec![(from, to)] } else { vec![(from, block.start), (block.end, to)].into_iter().filter(|(from, to)| to - from >= 15).collect() };
        gaps = gaps.into_iter().flat_map(cut).collect();
    }
    let mut free = Vec::new();
    for (start, end) in gaps {
        let (x, w) = (scale.x(start), scale.x(end) - scale.x(start));
        let under = hand.map(|hand| (hand.start, hand.end)).into_iter().chain(typed_hours).any(|(from, to)| from < end && to > start);
        let number = hand.filter(|_| big && !under).and_then(|hand| hand.number_of((start, end))).filter(|number| *number <= 9);
        let room = if number.is_some() { 20 } else { 0 };
        let text = (big && !under && w > 34 + room).then(|| format!("{}{}", duration(end - start), if w > 84 + room { " free" } else { "" }));
        if text.is_some() || number.is_some() {
            let letters = text.as_ref().map_or(0, |text| text.chars().count());
            let half = letters as f32 * if rest > 0 { 13.0 } else { 11.0 } * 0.3 + if number.is_some() { 14.0 } else { 4.0 };
            let middle = x as f32 + w as f32 / 2.0;
            words.push([middle - half, middle + half, (h - if rest > 0 { 20 } else { 17 }) as f32, h as f32]);
        }
        free.push(Free { span: (start, end), x, w, text, number, after_flag: day == 0 && now < scale.from && start <= scale.from });
    }

    // Routines and the job's hours: zones, never bars.
    let mut zones = Vec::new();
    for event in plan.timed(day).filter(|event| event.is_zone() && event.end > scale.from && event.start < scale.to) {
        let (x, w) = across(event.start, event.end);
        let name = zone_name(event, big);
        let needs = (width(measure, &name.to_uppercase(), 10.0, true) + name.chars().count() as f32 * 0.8).ceil() as i32;
        let says = !name.is_empty() && w - 10 >= needs && clear(&names, x + 5, x + 9 + needs, h - 15, h - 2);
        if says {
            words.push([(x + 4) as f32, (x + 10 + needs) as f32, (h - 15) as f32, h as f32]);
        }
        let kind = match event.job {
            Some(piece) if piece.work => ZoneKind::Job,
            Some(_) => ZoneKind::Way,
            None if !big && event.every_day() => ZoneKind::Unmarked,
            None => ZoneKind::Routine,
        };
        zones.push(Zone { id: event.id, x, w, kind, calendar: event.calendar, name: says.then_some(name) });
    }

    let mut quiet = None;
    if big && day >= 0 && input.parts.quiet && plan.settings.quiet > 0 {
        let (from, bed) = (plan.quiet_from(day), plan.bedtime(day));
        if bed - from >= 45 {
            let (left, right) = (scale.within(from), scale.within(bed));
            let word = [right - 44, left + 3].into_iter().find(|&x| {
                clear(&names, x, x + 41, h - 15, h) && !words.iter().any(|o| o[2] >= (h - 21) as f32 && o[0] < (x + 45) as f32 && o[1] > (x - 4) as f32)
            });
            if let Some(x) = word {
                words.push([x as f32, (x + 41) as f32, (h - 15) as f32, h as f32]);
            }
            quiet = Some((left, right - left, word));
        }
    }

    let now_line = (day == 0).then(|| {
        let (before, after) = (now < scale.from, now >= scale.to);
        let x = if before { 0 } else if after { scale.width } else { scale.x(now) };
        let flips = !before && flag.map_or(x > scale.width - 64, |(flips, _)| flips);
        let text = if before { format!("◂ {}", clock(now)) } else if after { format!("{} ▸", clock(now)) } else { clock(now) };
        NowLine {
            x,
            pieces: if before || after { Vec::new() } else { between(&words, x, 0.0, h as f32) },
            flag: big.then(|| (text, if before { h - 18 } else { build.scale }, flips)),
            waits: before || after,
        }
    });

    // What stands above the lanes.
    let picked = |id: EventId| input.acting.picked == Some(Item::Event(id));
    let (mut weather, mut bands, mut backdrops) = (None, Vec::new(), Vec::new());
    for lead in &build.lead {
        match *lead {
            Lead::Weather(y) => {
                let skipped = flag.and_then(|(_, skipped)| skipped);
                let line = scale.x(now);
                let readings = readings.iter().filter(|r| (scale.from..scale.to).contains(&(r.hour * 60))).filter_map(|reading| {
                    let x = scale.x(reading.hour * 60);
                    // One that the now line would cross moves to its right.
                    let x_now = if day == 0 && in_window && line > x - 3 && line < x + 16 { line + 1 } else { x };
                    let counted = more.is_some_and(|more: More| x_now + 64 > more.x && x_now + 4 < more.x + more.w);
                    (skipped != Some(x) && !counted).then(|| (x_now, reading.clone()))
                });
                weather = Some((y, readings.collect()));
            }
            Lead::AllDay(at, y) => {
                let event = &plan.events[at];
                let when = if event.days > 1 { format!("day {} of {}", day - event.day + 1, event.days) } else { "all day".into() };
                bands.push(Band { id: event.id, y, calendar: event.calendar, text: format!("{}{} · {when}", if event.star { "★ " } else { "" }, event.title), picked: picked(event.id) });
            }
            Lead::Backdrop(at, y) => {
                let event = &plan.events[at];
                let (x, w) = across(event.start, event.end);
                let on = running(event) && scale.within(event.end) - scale.x(now) > 170;
                let when = if on { format!("until {}", of_the_day(event.end)) } else { format!("{}–{}", clock(event.start), of_the_day(event.end)) };
                let text = format!("{when} {}", event.title);
                // Before the first hour its words wait where the hours begin.
                let words = on.then(|| scale.within(now) - x + 8);
                let wide = 28 + (width(measure, &text, 11.0, false).ceil() as i32).min(scale.width - CUT_BEFORE - 28);
                let from = words.map_or(x.min(scale.width - wide).max(0), |words| x + words);
                let reach = (x.min(from), (x + w).max(from + wide));
                backdrops.push(Backdrop { id: event.id, x, y, w, reach, calendar: event.calendar, text, words, picked: picked(event.id) });
            }
        }
    }

    let (mut pins, mut plates, mut bars) = (Vec::new(), Vec::new(), Vec::new());
    for item in &build.items {
        let hidden = item.lane >= room;
        let top = lane_top(item);
        if let Of::Due(at) = item.of {
            let due = &dues[at];
            // A pin costs no height, so it stays also when its name does not.
            let selected = input.selected(due.task) || due.others.iter().any(|task| input.selected(Some(*task)));
            let lit = if due.entries.iter().any(|id| input.acting.sorted.contains(id)) { Lit::Asked } else { input.lit(&due.title, selected) };
            pins.push(Pin { x: item.x.min(scale.width - 1), pieces: between(&words, item.x, pins_from as f32, h as f32), urgency: due.urgency, task: due.task, lit });
            if hidden && !tagged(item) {
                continue;
            }
            plates.push(Plate {
                x: item.left,
                y: if hidden { tag_y } else { top },
                w: item.needs,
                h: plate_h,
                ends: item.ends,
                urgency: due.urgency,
                severity: due.severity,
                text: due.title.clone(),
                size: due_size(build.mode, rest),
                task: due.task,
                lit,
            });
            continue;
        }
        if hidden {
            continue;
        }
        let (item_of, state, calendar, tag) = match item.of {
            Of::Event(at) => {
                let event = &plan.events[at];
                let state = if event.change == Some(Change::Cancelled) { State::Cancelled } else if event.unsorted { State::Unsorted } else { State::Event };
                (Item::Event(event.id), state, event.calendar, Tag::Calendar(event.calendar))
            }
            Of::Block(at) => {
                let block = &plan.blocks[at];
                (Item::Block(block.id), block_state(plan, block, input.parts), 0, Tag::Severity(block_task(plan, block).1))
            }
            Of::Proposed(at) => {
                let offer = input.acting.offer.as_ref();
                let task = offer.and_then(|offer| offer.blocks.get(at)).and_then(|block| plan.task(block.task));
                (Item::Proposed(at), if offer.is_some_and(|offer| offer.at == at) { State::Marked } else { State::Proposed }, 0, Tag::Severity(task.and_then(|task| task.severity)))
            }
            Of::Due(_) => unreachable!("a deadline has a pin"),
        };
        let acting = input.acting;
        let block = if let Item::Block(id) = item_of { plan.block(id) } else { None };
        let lit = if acting.picked == Some(item_of) {
            Lit::Picked
        } else if block.is_some_and(|block| acting.lifted == Some(block.id)) {
            Lit::Lifted
        } else if matches!(item_of, Item::Event(id) if acting.sorted.contains(&id)) {
            Lit::Asked
        } else {
            input.lit(&item.title, input.selected(block.filter(|block| block.gone.is_none()).map(|block| block.task)))
        };
        bars.push(Bar {
            lit,
            item: item_of,
            state,
            calendar,
            x: item.x,
            y: top,
            w: item.w,
            h: bar_h,
            tag,
            name_x: item.name_x,
            name_y: top + name_down,
            name_w: item.name_w,
            name_h,
            name: if build.two_lines { item.title.clone() } else { item.line.clone() },
            second: build.two_lines.then(|| item.detail.clone()),
            size: if build.two_lines { 12.0 } else if rest > 0 { rest as f32 } else { 11.0 },
            over: day == 0 && item.end <= now && state != State::Waiting,
            begins: day == 0 && item.start == now && !matches!(state, State::Proposed | State::Marked | State::Cancelled),
        });
    }

    let mut later: Vec<Aside> = Vec::new();
    let named = |event: &&plan::Event| event.routine.is_none();
    if scale.cap > 0 {
        let runs_on = |event: &&plan::Event| event.end > scale.to && event.start < scale.to;
        for event in plan.timed(day).chain(plan.events_on(day).filter(|e| e.backdrop && !e.all_day)).filter(runs_on).filter(named) {
            later.push(Aside { id: Some(event.id), text: format!("→ {}", of_the_day(event.end)), calendar: event.calendar, more: 0 });
        }
        for event in plan.at_its_hour(day).filter(|event| event.start >= scale.to).filter(named) {
            later.push(Aside { id: Some(event.id), text: format!("{} {}", clock(event.start), event.title), calendar: event.calendar, more: 0 });
        }
    }

    // Where something was before its calendar moved it.
    let was = plan.events.iter().filter_map(|event| if let Some(Change::Moved { day: from, start, end }) = event.change { Some((from, start, end)) } else { None });
    let was = was.filter(|(from, start, end)| *from == day && *end > scale.from && *start < scale.to).map(|(_, start, end)| {
        let (x, w) = (scale.within(start), scale.within(end) - scale.within(start));
        let lies_on = |left: i32, top: i32, wide: i32| left < x + 56 && left + wide > x && top < 14;
        let free = weather.is_none() && bands.is_empty() && backdrops.is_empty() && !more.is_some_and(|more| lies_on(more.x, 2, more.w)) && !bars.iter().any(|bar| lies_on(bar.x, bar.y, bar.w) || lies_on(bar.name_x, bar.name_y, bar.name_w)) && !plates.iter().any(|plate| lies_on(plate.x, plate.y, plate.w));
        (x, w, big && w > 70 && free)
    });
    let was: Vec<(i32, i32, bool)> = was.collect();
    DayRow {
        day,
        y,
        h,
        mode: build.mode,
        in_front: front == Some(day),
        after_front: front.is_some_and(|front| day == front + 1),
        weekend: plan.weekday(day) > 4,
        at_rest: rest > 0,
        label,
        scale: build.scale,
        taken,
        free,
        zones,
        quiet,
        passed: now_line.as_ref().map_or(0, |line| line.x),
        now: now_line,
        all_day_line: if big { None } else { build.all_day.first().map(|&at| plan.events[at].calendar) },
        weather,
        bands,
        backdrops,
        was,
        pins,
        plates,
        bars,
        more,
        // The first is 4 down, and each is 15 under the last.
        later: that_fit(later, ((h - 2) / 15).max(1) as usize),
        open: input.acting.selected.is_some() || input.acting.hand.is_some(),
        preview: input.acting.preview.filter(|(on, _)| *on == day).map(|(_, (start, end))| (scale.within(start), (scale.within(end) - scale.within(start)).max(3))),
        held: hand.map(|hand| held(plan, &scale, hand, h)).or_else(|| Some(typed_event(plan, &scale, would?, typed_hours?, h))),
        typed: would.and_then(|would| typed_mark(&scale, would, build.scale, h)),
    }
}

/// How far a stretch of `day` is from what comes before it and after it:
/// where, how wide, how long. `own` is left out of what is taken.
fn around(plan: &Plan, scale: &Scale, day: i32, (start, end): Span, own: Option<u64>, job: bool) -> Vec<(i32, i32, String)> {
    let taken = plan.busy(day, &|id| own == Some(id), job);
    let before = taken.iter().filter(|span| span.1 <= start).map(|span| span.1).fold(plan.day_start(day), i32::max);
    let after = taken.iter().filter(|span| span.0 >= end).map(|span| span.0).fold(scale.to, i32::min);
    [(before, start), (end, after)]
        .into_iter()
        .map(|(from, to)| (scale.within(from), scale.within(to) - scale.within(from), to - from))
        .filter(|(_, w, minutes)| *minutes >= 5 && *w > 26)
        .map(|(x, w, minutes)| (x, w, duration(minutes)))
        .collect()
}

/// An event that is being typed, on a row `h` points high.
fn typed_event(plan: &Plan, scale: &Scale, would: &line::Would, (start, end): Span, h: i32) -> Held {
    let (x, right) = (scale.within(start), scale.within(end));
    let until = clock(if end > plan::DAY { end - plan::DAY } else { end });
    let words = (h >= 100).then(|| HeldWords {
        times: [clock(start), until.clone()],
        around: around(plan, scale, would.day, (start, end), None, false),
        name: would.title.clone(),
        detail: vec![(format!("{}–{until} · ", clock(start)), false), (duration(end - start), true), (format!(" · {}", enter(would)), false)],
    });
    Held { x, w: (right - x).max(3), late: false, typed: true, words }
}

fn enter(would: &line::Would) -> &'static str {
    if would.saves { "Enter saves it" } else { "Enter adds it" }
}

/// A deadline or an all-day event that is being typed.
fn typed_mark(scale: &Scale, would: &line::Would, tape: i32, h: i32) -> Option<Typed> {
    match would.be {
        line::Be::Hours(_) => None,
        line::Be::Due(minute) => {
            Some(Typed { x: scale.within(minute), y: (h - 50).max(tape + 2), ends: minute > 1000, name: format!("▲ {} {}", clock(minute), would.title), more: String::new() })
        }
        line::Be::AllDay => Some(Typed { x: 4, y: tape + 4, ends: false, name: would.title.clone(), more: format!(" · all day · {}", enter(would)) }),
    }
}

/// `handHTML`: the block in hand on a row `h` points high.
fn held(plan: &Plan, scale: &Scale, hand: &desk::InHand, h: i32) -> Held {
    let (day, start, end) = (hand.day, hand.start, hand.end);
    let (x, right) = (scale.within(start), scale.within(end));
    let task = plan.task(hand.task);
    let late = task.is_some_and(|task| desk::too_late(plan, task, day, end));
    let words = (h >= 100).then(|| {
        let around = around(plan, scale, day, (start, end), hand.from, plan.is_job(hand.task));
        let mut detail = vec![(format!("{}–{} · ", clock(start), clock(end)), false), (duration(end - start), true)];
        let mut say = |text: String| detail.push((text, false));
        let was = hand.from.and_then(|id| plan.block(id)).map(plan::Block::minutes);
        let left = task.map_or(0, |task| plan.left(task)) - (end - start);
        match was {
            Some(was) if was > end - start => say(format!(" · {} shorter than it was", duration(was - (end - start)))),
            None if left > 0 => say(format!(" · {} more to plan", duration(left))),
            _ => {}
        }
        if let Some((task, due)) = task.and_then(|task| Some((task, task.due?))) {
            let when = desk::due_said(plan, due);
            if late {
                say(" · ".into());
                detail.push(("AFTER ITS DEADLINE".into(), true));
                detail.push((format!(", {when}"), false));
            } else {
                say(format!(" · {} {when}", if plan.overdue(task) { "was due" } else { "due" }));
            }
        }
        HeldWords { times: [clock(start), clock(end)], around, name: task.map_or(String::new(), |task| task.name.clone()), detail }
    });
    Held { x, w: (right - x).max(3), late, typed: false, words }
}

/// A zone's name, where it says something: on compact rows a routine of every
/// day is a shade without a name, and the job has a short one.
fn zone_name(event: &plan::Event, big: bool) -> String {
    if event.routine.is_some() && event.title == "Off" {
        if big { "off".into() } else { String::new() }
    } else if big {
        event.title.clone()
    } else if event.job.is_some_and(|piece| piece.of == DayType::Remote) {
        "job".into()
    } else if event.every_day() {
        String::new()
    } else {
        event.title.clone()
    }
}

/// What the label of a row `h` high says. What there is no height for at all is
/// added to `more`.
fn label(input: &Input, build: &Build, h: i32, more: &mut usize) -> Label {
    let (plan, day) = (input.plan, build.day);
    let date = plan.date(day);
    let (from, to) = (plan.day_start(day), plan.window().1);
    let clip = |start: i32, end: i32| (end.min(to) - start.max(from)).max(0);
    let all: i32 = plan.busy(day, &|_| false, false).iter().map(|(start, end)| clip(*start, *end)).sum();
    let planned: i32 = plan.blocks_on(day).map(|block| clip(block.start, block.end)).sum();
    let free = to - from - all;
    let load = input.load.and_then(|load| load.days.get(usize::try_from(day).ok()?)).copied().unwrap_or_default();
    let part = |minutes: i32| if to > from { minutes as f32 / (to - from) as f32 } else { 0.0 };

    let mut before: Vec<Aside> =
        plan.running_on(day).map(|event| Aside { id: None, text: format!("until {} {}", of_the_day(event.end), event.title), calendar: event.calendar, more: 0 }).collect();
    before.extend(
        plan.at_its_hour(day)
            .filter(|event| event.over_by(plan.window().0) && event.routine.is_none())
            .map(|event| Aside { id: Some(event.id), text: format!("{} {}", clock(event.start), event.title), calendar: event.calendar, more: 0 }),
    );
    let tall = |all_day: bool, lines: usize| label_height(build.big, input.proposed(day).next().is_some(), all_day, lines as i32);
    let mut all_day = build.all_day.first().filter(|_| !build.big);
    if all_day.is_some() && tall(true, 0) > h {
        *more += build.all_day.len();
        all_day = None;
    }
    let room = (0..=before.len()).rev().find(|lines| tall(all_day.is_some(), *lines) <= h).unwrap_or(0);
    // An earlier day's label has no such lines.
    if room == 0 && day >= 0 {
        *more += before.len();
    }
    Label {
        number: date.day(),
        weekday: WEEKDAYS[plan.weekday(day) as usize],
        month: MONTHS[date.month0() as usize],
        kind: (input.parts.kinds && day >= 0).then(|| (plan.day_type(day), plan.switched.contains_key(&day))),
        ago: (day < 0).then(|| if day == -1 { "yesterday".into() } else { format!("{} days ago", -day) }),
        // Blocks that lie on each other are planned twice, but take the time once.
        meter: [part((all - planned).max(0)), part(planned.min(all)), part(load.pace)],
        planned: duration(planned),
        share: (load.pace > 0).then(|| duration(planned + load.pace)),
        over_limit: load.over,
        proposed: {
            let minutes: i32 = input.proposed(day).map(|(_, block)| block.minutes()).sum();
            (minutes > 0).then(|| duration(minutes))
        },
        free: duration(free.max(0)),
        tight: planned > 0 && planned > 2 * free,
        items: count(plan.items_on(day), "item"),
        worked: (day < 0).then(|| {
            // A block that ended before anyone could say so counts as done.
            duration(plan.blocks_on(day).filter(|block| block.done || !input.parts.follow_up).map(plan::Block::minutes).sum())
        }),
        all_day: all_day.map(|&at| (plan.events[at].calendar, plan.events[at].title.clone(), build.all_day.len() - 1)),
        before: that_fit(before, room),
    }
}

// ---------------------------------------------------------------- the weeks ahead

/// How a line of a week's cell is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Plain,
    /// A landmark.
    Star,
    /// "+2 more", "2 routines".
    Dim,
    /// "+ report 2h", of a preview; and the one under its cursor.
    Proposed,
    Marked,
}

/// A line of a cell.
#[derive(Clone, Debug, PartialEq)]
pub struct CellLine {
    pub text: String,
    pub kind: LineKind,
    pub lit: Lit,
    /// On a short row the date stands before the first name.
    pub date: Option<String>,
}

/// A piece of the strip that shows when things are, in parts of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: f32,
    pub to: f32,
    pub kind: PieceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceKind {
    Event(usize),
    /// The job, a paler band.
    Job(usize),
    Block,
    Proposed,
    Due(Urgency),
}

/// A day of the weeks ahead.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub day: i32,
    pub date: String,
    pub kind: Option<(DayType, bool)>,
    /// Its free time, where that is well under the usual.
    pub free: Option<String>,
    pub empty: bool,
    pub weekend: bool,
    pub lines: Vec<CellLine>,
    pub strip: Vec<Piece>,
    pub frame: CellFrame,
}

/// How a cell is framed while something is done on the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellFrame {
    #[default]
    Plain,
    /// The selected task has something here.
    Selected,
    /// The block in hand is on this day.
    Hand,
    /// `p` would put the selected task here.
    Preview,
}

/// A week's row.
#[derive(Clone, Debug, PartialEq)]
pub struct WeekRow {
    pub y: i32,
    pub h: i32,
    /// Its number in the year, and its first and last day.
    pub number: u32,
    pub dates: String,
    pub load: Option<plan::WeekLoad>,
    /// It is paged past the weeks whose load is known.
    pub past_load: bool,
    pub items: String,
    pub stars: usize,
    /// Under 50 points: no line of its own for the dates.
    pub short: bool,
    pub cells: Vec<Cell>,
}

/// A cell's width, in points; its box is 2 in from its left and 1 short.
pub const CELL: f32 = TIME as f32 / 7.0;

/// A week's row under this has no line for the dates alone.
const SHORT: i32 = 50;

/// How many lines a cell has under its date, in a row so high.
fn week_lines(h: i32) -> usize {
    ((h - if h < SHORT { 10 } else { 23 }).div_euclid(13)).max(1) as usize
}

/// `renderWeek`: the week starting on `first`, the `at`th in view.
fn week_row(input: &Input, titles: &Titles, usual_free: i32, first: i32, at: usize, y: i32, h: i32) -> WeekRow {
    let plan = input.plan;
    let (from, to) = plan.window();
    let short = h < SHORT;
    let room = week_lines(h);
    let (mut items, mut stars) = (0, 0);
    let mut cells = Vec::with_capacity(7);
    for day in first..first + 7 {
        let events: Vec<&plan::Event> = plan.events_on(day).collect();
        let dues: Vec<&Task> = plan.due_on(day).collect();
        let count_here = plan.items_on(day) + input.proposed(day).count() - plan.blocks_on(day).filter(|block| input.makes_way(block.id)).count();
        items += count_here;
        // What a calendar has changed is named, however often it comes.
        let often = |event: &plan::Event| event.change.is_none() && (event.repeats || titles.often(&event.title));
        let signs = |event: &plan::Event| match event.change {
            Some(Change::Moved { .. }) => ("⇄ ", ""),
            Some(Change::Cancelled) => ("", " ✕ cancelled"),
            None => ("", ""),
        };
        // Names, the most important first.
        let mut names: Vec<(LineKind, String, bool)> = Vec::new();
        let mut own = |kind, text, task: u64| names.push((kind, text, input.selected(Some(task))));
        let mut name = |kind, text| own(kind, text, 0);
        for event in events.iter().filter(|event| event.star) {
            let (moved, gone) = signs(event);
            name(LineKind::Star, format!("★ {moved}{}{}{gone}", if event.all_day { String::new() } else { format!("{} ", clock(event.start)) }, event.title));
        }
        for task in dues.iter().filter(|task| task.star) {
            own(LineKind::Star, format!("★ ▲ {}", task.name), task.id);
        }
        let mut name = |kind, text| own(kind, text, 0);
        for event in events.iter().filter(|event| !event.star && event.all_day) {
            name(LineKind::Plain, format!("{}{}", if event.days > 1 && day > event.day { "… " } else { "" }, event.title));
        }
        for task in dues.iter().filter(|task| !task.star) {
            own(LineKind::Plain, format!("▲ {}", task.name), task.id);
        }
        let mut name = |kind, text| own(kind, text, 0);
        for event in events.iter().filter(|event| !event.star && event.backdrop && !event.all_day) {
            name(LineKind::Plain, event.title.clone());
        }
        let mut once: Vec<&&plan::Event> = events.iter().filter(|e| !e.star && !e.all_day && !e.backdrop && !e.is_zone() && !often(e)).collect();
        once.sort_by_key(|event| event.start);
        for event in once {
            let (moved, gone) = signs(event);
            name(LineKind::Plain, format!("{moved}{} {}{}{gone}", clock(event.start), event.title, if event.unsorted { " ?" } else { "" }));
        }
        for block in plan.blocks_on(day).filter(|block| !input.makes_way(block.id)) {
            own(LineKind::Plain, format!("■ {} {}", block_task(plan, block).0, duration(block.minutes())), block.task);
        }
        let marked = input.acting.offer.as_ref().map(|offer| offer.at);
        for (at, block) in input.proposed(day) {
            let name = plan.task(block.task).map_or("", |task| task.name.as_str());
            own(if marked == Some(at) { LineKind::Marked } else { LineKind::Proposed }, format!("+ {name} {}", duration(block.minutes())), block.task);
        }
        // The selected task's own lines first, so that a full cell never hides
        // them.
        names.sort_by_key(|(.., selected)| !selected);
        // Counted, not named: a weekly routine of your own, and what comes on
        // three or more of the days in view.
        let routines = events
            .iter()
            .filter(|e| !e.star && !e.all_day && !e.backdrop && e.job.is_none())
            .filter(|e| if e.routine.is_some() { e.routine == Some(plan::Cadence::Weekly) } else { often(e) })
            .count();
        stars += names.iter().filter(|(kind, ..)| *kind == LineKind::Star).count();
        let selected = names.iter().any(|(.., selected)| *selected);

        let shown = if names.len() > room { room - 1 } else { names.len() };
        let more = names.len() - shown;
        let date = plan.date(day);
        let date_text = if date.day() == 1 || day == first { format!("{} {}", date.day(), MONTHS[date.month0() as usize]) } else { date.day().to_string() };
        let line = |text: String, kind: LineKind| CellLine { lit: input.lit(&text, false), text, kind, date: None };
        let mut lines: Vec<CellLine> = names.into_iter().take(shown).map(|(kind, text, selected)| CellLine { lit: input.lit(&text, selected), ..line(text, kind) }).collect();
        if more > 0 {
            lines.push(line(format!("+{more} more"), LineKind::Dim));
        }
        if routines > 0 && lines.len() < room {
            lines.push(line(count(routines, "routine"), LineKind::Dim));
        }
        if short {
            // The date stands before the first name; alone, or before a count,
            // it has a line of its own.
            if shown > 0 {
                lines[0].date = Some(date_text.clone());
            } else {
                lines.insert(0, CellLine { date: Some(date_text.clone()), ..line(String::new(), LineKind::Plain) });
            }
        }

        let part = |minute: i32| (minute - from) as f32 / (to - from) as f32;
        // What is the same in every cell stays out: routines of every day, and
        // the ways to and from the office.
        let mut timed: Vec<&plan::Event> = plan.timed(day).filter(|e| e.job.map_or(!e.every_day(), |piece| piece.work)).collect();
        timed.sort_by_key(|event| event.job.is_none());
        let mut strip: Vec<Piece> = timed
            .iter()
            .map(|e| Piece { from: part(e.start), to: part(e.end), kind: if e.job.is_some() { PieceKind::Job(e.calendar) } else { PieceKind::Event(e.calendar) } })
            .collect();
        strip.extend(plan.blocks_on(day).filter(|block| !input.makes_way(block.id)).map(|block| Piece { from: part(block.start), to: part(block.end), kind: PieceKind::Block }));
        strip.extend(input.proposed(day).map(|(_, block)| Piece { from: part(block.start), to: part(block.end), kind: PieceKind::Proposed }));
        strip.extend(dues.iter().filter_map(|task| task.due).map(|due| {
            let at = part(due.1).min(0.99);
            Piece { from: at, to: at, kind: PieceKind::Due(urgency(plan, due)) }
        }));

        let kind = plan.day_type(day);
        let switched = plan.switched.contains_key(&day);
        let tells = switched || matches!(kind, DayType::Office | DayType::Off);
        let minutes = plan.free_minutes(day);
        cells.push(Cell {
            day,
            date: date_text,
            kind: (input.parts.kinds && !short && tells).then_some((kind, switched)),
            free: (!short && usual_free > 0 && f64::from(minutes) < f64::from(usual_free) * 0.75).then(|| format!("{} free", duration(minutes))),
            empty: count_here == 0,
            weekend: plan.weekday(day) > 4,
            lines,
            strip,
            frame: if selected {
                CellFrame::Selected
            } else if events.iter().any(|event| input.acting.sorted.contains(&event.id)) || input.acting.hand.as_ref().map(|hand| hand.day).or(input.acting.would.as_ref().map(|would| would.day)) == Some(day) || (input.acting.offer.as_ref().is_some_and(|offer| offer.only.is_none()) && input.proposed(day).any(|(at, _)| marked == Some(at))) {
                CellFrame::Hand
            } else if input.acting.preview.is_some_and(|(on, _)| on == day) {
                CellFrame::Preview
            } else {
                CellFrame::Plain
            },
        });
    }
    let (start, end) = (plan.date(first), plan.date(first + 6));
    let named = |date: chrono::NaiveDate| format!("{} {}", date.day(), MONTHS[date.month0() as usize]);
    WeekRow {
        y,
        h,
        number: start.iso_week().week(),
        dates: format!("{} – {}", named(start), named(end)),
        load: input.load.filter(|_| input.view.weeks_on == 0).and_then(|load| load.weeks.get(at + 2)).copied(),
        past_load: input.load.is_some() && input.view.weeks_on != 0,
        items: count(items, "item"),
        stars,
        short,
        cells,
    }
}

// ---------------------------------------------------------------- the board

/// A window on the board: from the top of its strip to its lower edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowBox {
    pub window: Window,
    pub y: i32,
    pub h: i32,
    pub rolled: bool,
}

/// The board, laid out: its windows and their rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub windows: Vec<WindowBox>,
    pub days: Vec<DayRow>,
    pub weeks: Vec<WeekRow>,
}

/// Something that takes height, with how much it asks for, how little it can
/// do with, and when it gives way: the lowest first.
struct Slot {
    what: What,
    height: f64,
    least: i32,
    /// What its label needs.
    label: i32,
    /// How little it comes down to when all the others together are too much.
    last_resort: i32,
    gives_way: u8,
}

impl Slot {
    /// Whether it would show less if it were so many points lower.
    fn loses_by(&self, points: f64) -> bool {
        let shows = |height: i32| match &self.what {
            What::Day(build) => (build.lanes_in(height - 3).min(build.lanes), height >= build.label),
            What::Week { .. } => (week_lines(height), true),
            What::Strip | What::Foot(_) => (0, true),
        };
        shows(self.height as i32) != shows((self.height - points) as i32)
    }
}

enum What {
    Strip,
    Day(Box<Build>),
    Week { first: i32, at: usize },
    Foot(Window),
}

/// The last day that the far weeks can be paged to, some two years ahead.
pub fn last_day(plan: &Plan) -> i32 {
    plan.last_row() + 7 * (WEEKS_ON + 5)
}

/// How far the weeks have to be paged for the day in front to be in view.
pub fn page_for(plan: &Plan, view: &View) -> i32 {
    let Some(front) = view.front.filter(|front| *front > plan.last_row()) else { return view.weeks_on };
    let week = (front - plan.last_row() - 1).div_euclid(7);
    if week < view.weeks_on || week > view.weeks_on + 4 { (week - 1).clamp(0, WEEKS_ON) } else { view.weeks_on }
}

/// `rowList` and `layout`: every row at its place. Each asks for the height
/// its content needs; when that is more than there is, the far weeks give way
/// first, then next week and the rest of this week, down to what their labels
/// need, then today, tomorrow and Earlier, and the day in front last.
pub fn board(input: &Input) -> Board {
    let plan = input.plan;
    // A day that no row can show is not in front.
    let input = &Input { view: View { front: input.view.front.filter(|front| *front <= last_day(plan)), ..input.view }, ..*input };
    let titles = Titles::of(input);
    let front = input.view.front;
    let mut slots: Vec<Slot> = Vec::new();
    let day_slot = |day: i32, first: bool| {
        let mode = match front {
            None if day < 2 => Mode::Large,
            Some(front) if day == front => Mode::Front,
            Some(front) if day == front + 1 => Mode::Large,
            _ => Mode::Compact,
        };
        let build = Build::new(input, &titles, day, mode, first);
        let gives_way = if mode == Mode::Front { 9 } else if day < 2 { 8 } else if day <= plan.week_end() { 6 } else { 4 };
        Slot { height: f64::from(build.natural), least: build.least(), label: build.label, last_resort: build.last_resort(), gives_way, what: What::Day(Box::new(build)) }
    };
    let fixed = |what: What, height: i32| Slot { what, height: f64::from(height), least: height, label: height, last_resort: height, gives_way: 0 };
    let mut windows = vec![Window::Today, Window::Tomorrow, Window::DaysAfter, Window::Weeks];
    if input.view.back > 0 {
        windows.insert(0, Window::Earlier);
    }
    let mut rolled_up = Vec::new();
    for window in windows {
        slots.push(fixed(What::Strip, STRIP));
        // A rolled-up window opens by itself while its day is in front.
        let rolled = input.view.rolled(window) && !front.is_some_and(|front| input.windows_of(front) == window);
        rolled_up.push((window, rolled));
        if !rolled {
            match window {
                Window::Earlier => {
                    let build = Build::new(input, &titles, -input.view.back, Mode::Large, true);
                    slots.push(Slot { height: f64::from(build.natural), least: 76, label: 76, last_resort: 76, gives_way: 8, what: What::Day(Box::new(build)) });
                }
                Window::Today => slots.push(day_slot(0, true)),
                Window::Tomorrow => slots.push(day_slot(1, true)),
                Window::DaysAfter => slots.extend((2..=plan.last_row()).map(|day| day_slot(day, day == 2))),
                Window::Weeks => {
                    for at in 0..5 {
                        let first = plan.last_row() + 1 + 7 * (at as i32 + input.view.weeks_on);
                        slots.push(Slot { what: What::Week { first, at }, height: 66.0, least: 38, label: 38, last_resort: 38, gives_way: 2 });
                        // A far day opens under its week.
                        if let Some(front) = front.filter(|front| (first..first + 7).contains(front)) {
                            slots.push(day_slot(front, false));
                            if front + 1 < first + 7 {
                                slots.push(day_slot(front + 1, false));
                            }
                        }
                    }
                }
            }
        }
        slots.push(fixed(What::Foot(window), FOOT + GAP));
    }
    if let Some(last) = slots.last_mut() {
        // Nothing follows the last window.
        last.height = f64::from(FOOT);
    }

    let mut over = slots.iter().map(|slot| slot.height).sum::<f64>() - f64::from(BOARD);
    let least: fn(&Slot) -> f64 = |slot| f64::from(slot.least);
    // The later days come down to what their labels need, holidays and all,
    // before today and tomorrow give anything; a name under a backdrop has
    // no lane of its own then, and is counted. Below that nobody goes while
    // another has something left to give.
    let label: fn(&Slot) -> f64 = |slot| f64::from(slot.label.min(slot.least));
    let last_resort: fn(&Slot) -> f64 = |slot| f64::from(slot.last_resort.min(slot.least));
    for (group, to) in [(2, least), (4, least), (6, least), (4, label), (6, label), (8, least), (9, least), (4, last_resort), (6, last_resort), (8, last_resort), (9, last_resort)] {
        if over <= 0.0 {
            break;
        }
        let room: f64 = slots.iter().filter(|slot| slot.gives_way == group).map(|slot| slot.height - to(slot)).sum();
        let cut = over.min(room);
        if room > 0.0 {
            for slot in slots.iter_mut().filter(|slot| slot.gives_way == group) {
                slot.height -= (slot.height - to(slot)) / room * cut;
            }
        }
        over -= cut;
    }
    for slot in &mut slots {
        slot.height = (slot.height + 0.5).floor();
    }
    // Room left over goes to the day in front, or to today and tomorrow, and a
    // point too many that rounding has given comes from them.
    let mut spare = f64::from(BOARD) - slots.iter().map(|slot| slot.height).sum::<f64>();
    let day_of = |slot: &Slot| if let What::Day(build) = &slot.what { Some(build.day) } else { None };
    let mut takers: Vec<usize> = (0..slots.len()).filter(|&at| day_of(&slots[at]).is_some_and(|day| front.map_or(day < 2, |front| day == front))).collect();
    if takers.is_empty() {
        takers = (0..slots.len()).filter(|&at| day_of(&slots[at]).is_some()).take(1).collect();
    }
    let share = |spare: f64, n: usize| {
        let each = (spare / takers.len() as f64).floor();
        if n == 0 { spare - each * (takers.len() - 1) as f64 } else { each }
    };
    if spare < 0.0 && takers.iter().enumerate().any(|(n, &at)| slots[at].loses_by(-share(spare, n))) {
        // They would lose a whole line by it: another gives it that shows as much
        // without.
        while spare < 0.0 {
            let gives = slots.iter_mut().filter(|slot| slot.gives_way > 0 && slot.height > last_resort(slot));
            let Some(slot) = gives.min_by_key(|slot| (slot.loses_by(1.0), slot.height <= least(slot), slot.gives_way)) else { break };
            slot.height -= 1.0;
            spare += 1.0;
        }
    }
    for (n, &at) in takers.iter().enumerate() {
        slots[at].height += share(spare, n);
    }

    // The usual free time of a far day: a cell names its own only when it is
    // well under this.
    let first_far = plan.last_row() + 1 + 7 * input.view.weeks_on;
    let mut free: Vec<i32> = (first_far..first_far + 35).map(|day| plan.free_minutes(day)).collect();
    free.sort_unstable();
    let usual_free = free[free.len() / 2];

    let mut board = Board { windows: Vec::new(), days: Vec::new(), weeks: Vec::new() };
    let (mut y, mut top) = (0, 0);
    for slot in slots {
        let height = slot.height as i32;
        match slot.what {
            What::Strip => top = y,
            What::Foot(window) => {
                let rolled = rolled_up.iter().any(|(other, rolled)| *other == window && *rolled);
                board.windows.push(WindowBox { window, y: top, h: y + FOOT - top, rolled });
            }
            What::Day(build) => board.days.push(day_row(input, *build, y, height)),
            What::Week { first, at } => board.weeks.push(week_row(input, &titles, usual_free, first, at, y, height)),
        }
        y += height;
    }
    board
}

// ---------------------------------------------------------------- what is on now, and next

/// Something that takes time, across yesterday, today and tomorrow; times are
/// counted from today's midnight.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    start: i32,
    end: i32,
    title: String,
    day: i32,
    kind: EntryKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum EntryKind {
    /// A block wins over an event, and both over the job and routines.
    Block,
    Event,
    Job,
    Routine,
}

/// What Next up says: one thing large and one line under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Headline {
    pub large: String,
    pub small: String,
    pub large_size: f32,
    pub small_size: f32,
    /// How much of what runs now, or of the free stretch, has passed.
    pub passed: f32,
    /// Something starts within five minutes.
    pub soon: bool,
}

/// Whether a minute of the day is in the night.
pub fn night_at(night: plan::Night, minute: i32) -> bool {
    night.on && if night.from > night.to { minute >= night.from || minute < night.to } else { (night.from..night.to).contains(&minute) }
}

/// Whether the screen has its night look at this minute.
pub fn is_night(plan: &Plan) -> bool {
    night_at(plan.settings.night, plan.now)
}

/// What has its hour on these days, the earliest first; a mere moment after
/// what begins with it and lasts.
fn entries(plan: &Plan, days: std::ops::RangeInclusive<i32>) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for day in days {
        let shift = day * plan::DAY;
        for event in plan.at_its_hour(day).filter(|event| event.day == day) {
            let kind = if event.routine.is_some() { EntryKind::Routine } else if event.job.is_some() { EntryKind::Job } else { EntryKind::Event };
            entries.push(Entry { start: event.start + shift, end: event.end + shift, title: event.title.clone(), day, kind });
        }
        for block in plan.blocks_on(day).filter(|block| !block.done) {
            entries.push(Entry { start: block.start + shift, end: block.end + shift, title: block_task(plan, block).0, day, kind: EntryKind::Block });
        }
    }
    entries.sort_by_key(|entry| (entry.start, entry.is_moment(), entry.end));
    entries
}

impl Entry {
    fn is_moment(&self) -> bool {
        self.end == self.start
    }
}

/// What runs now, and what starts next.
fn now_and_next(entries: &[Entry], now: i32) -> (Option<&Entry>, Option<&Entry>) {
    let weight = |entry: &Entry| match entry.kind {
        EntryKind::Block => 0,
        EntryKind::Event => 1,
        EntryKind::Job | EntryKind::Routine => 2,
    };
    // A mere moment is on for its minute.
    let runs = |entry: &&Entry| entry.start <= now && entry.end.max(entry.start + 1) > now;
    let current = entries.iter().filter(runs).min_by_key(|entry| (weight(entry), -entry.start, entry.end));
    (current, entries.iter().find(|entry| entry.start > now))
}

/// How soon something asks for a glance before it starts, or a block before it
/// ends, in minutes.
const SOON: i32 = 5;

/// What of a board another hand has changed: tasks that are new or say
/// something else, and blocks and events that are new or have moved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changed {
    pub tasks: std::collections::HashSet<u64>,
    /// By their keys on the screen.
    pub items: std::collections::HashSet<Item>,
}

/// What is not the same on two boards of one day. The marks of this desktop do
/// not count: nobody else makes them. Nor do the calendars' events: what became
/// of those is said by the inbox.
pub fn changed(before: &Plan, after: &Plan) -> Changed {
    let says = |task: &Task| (task.name.clone(), task.due, task.horizon, task.estimate, task.severity);
    let known: std::collections::HashMap<u64, _> = before.tasks.iter().map(|task| (task.id, says(task))).collect();
    let place = |block: &plan::Block| (block.task, block.day, block.start, block.end);
    let there: std::collections::HashSet<_> = before.blocks.iter().map(place).collect();
    let mut changed = Changed { tasks: after.tasks.iter().filter(|task| known.get(&task.id) != Some(&says(task))).map(|task| task.id).collect(), ..Changed::default() };
    for block in after.blocks.iter().filter(|block| block.gone.is_none() && !there.contains(&place(block))) {
        changed.items.insert(Item::Block(block.id));
        changed.tasks.insert(block.task);
    }
    // Both boards may know another number of days.
    let days = before.days().min(after.days());
    let says = |event: &plan::Event| (event.id, event.day, event.start, event.end, event.title.clone());
    let known: std::collections::HashSet<_> = before.events.iter().map(says).collect();
    let new = |event: &&plan::Event| matches!(event.id, EventId::Item(_)) && event.day < days && !known.contains(&says(event));
    changed.items.extend(after.events.iter().filter(new).map(|event| Item::Event(event.id)));
    changed
}

/// What asks for a glance at this minute (`cueState`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cues {
    /// Something starts soon, or the block that runs is nearly over.
    pub soon: bool,
    /// Something starts now.
    pub begins: bool,
    /// A block has just ended, and nobody has said what became of it.
    pub ended: bool,
}

pub fn cues(plan: &Plan) -> Cues {
    let (now, entries) = (plan.now, entries(plan, -1..=1));
    let (current, next) = now_and_next(&entries, now);
    Cues {
        soon: next.is_some_and(|next| next.start - now <= SOON) || current.is_some_and(|entry| entry.kind == EntryKind::Block && entry.end - now <= SOON),
        begins: current.is_some_and(|entry| entry.start == now),
        ended: plan.waiting().iter().any(|block| block.day == 0 && block.end == now),
    }
}

/// `nowNext` and `hud`: what runs now and what comes next, today and tomorrow,
/// in the longest words that fit `room` points at full size; names give way
/// before the type shrinks.
pub fn headline(plan: &Plan, room: f32, measure: Measure) -> Headline {
    let now = plan.now;
    let to = plan.window().1;
    let near = entries(plan, -1..=1);
    let (current, next) = now_and_next(&near, now);
    // The first moment when nothing that runs now is still running.
    let mut clear = current.map_or(now, |entry| entry.end);
    if current.is_some() {
        for _ in 0..30 {
            match near.iter().filter(|entry| entry.start <= clear && entry.end > clear).map(|entry| entry.end).max() {
                Some(end) => clear = end,
                None => break,
            }
        }
    }
    let after = if current.is_some() && clear < to { next.map_or(to, |next| next.start).min(to) - clear } else { 0 };
    let passed = match current {
        Some(entry) => f64::from(now - entry.start) / f64::from((entry.end - entry.start).max(1)),
        None => {
            let from = near.iter().filter(|entry| entry.end <= now).map(|entry| entry.end).fold(plan.window().0, i32::max);
            let until = next.map_or(to, |next| next.start).min(to);
            f64::from(now - from) / f64::from((until - from).max(1))
        }
    };
    let morning = near.iter().find(|entry| entry.start > now && entry.kind != EntryKind::Routine);

    let today = next.filter(|next| next.start < to);
    let until = today.map_or(to, |next| next.start);
    let free = until - now;
    let short = |entry: &Entry| if entry.title == "Off" { "off".to_string() } else { entry.title.clone() };
    let at = |entry: &Entry| format!("{}{}", if entry.day > 0 { "tomorrow " } else { "" }, clock(entry.start.rem_euclid(plan::DAY)));
    let soon = next.filter(|next| next.start - now <= SOON);
    let letters = room / 10.5;
    let fits = |lines: Vec<String>| {
        let last = lines.len() - 1;
        let at = lines.iter().position(|line| line.chars().count() as f32 <= letters).unwrap_or(last);
        lines.into_iter().nth(at).unwrap_or_default()
    };

    let mut large = match (current, today) {
        (Some(entry), _) => format!("Now: {}", entry.title),
        _ if free < 5 => "Free".to_string(),
        (None, Some(_)) => format!("Free until {}", clock(until)),
        (None, None) => "Free for the rest of the day".to_string(),
    };
    let mut small = match (current, soon, today, next) {
        (Some(entry), Some(_), ..) if entry.is_moment() => format!("now {}", entry.title),
        (Some(entry), Some(_), ..) => format!("now {} · {} left", entry.title, duration(entry.end - now)),
        (Some(entry), None, today, _) => {
            let rest = match today {
                None => vec!["nothing more today".to_string()],
                Some(next) if next.start < clear => vec![format!("{} {}", clock(next.start), short(next))],
                Some(next) if after < 15 => vec![format!("then {}", short(next))],
                Some(next) => {
                    let gap = if clear - entry.end >= 5 { format!("free {}–{}", clock(clear.rem_euclid(plan::DAY)), clock(until)) } else { format!("then free until {}", clock(until)) };
                    vec![format!("{gap}, then {}", short(next)), gap]
                }
            };
            let on = if entry.is_moment() { format!("at {}", clock(entry.start)) } else { format!("{} left · until {}", duration(entry.end - now), clock(entry.end.rem_euclid(plan::DAY))) };
            fits(rest.into_iter().map(|rest| format!("{on} · {rest}")).collect())
        }
        (None, Some(next), ..) if next.is_moment() => format!("at {}", at(next)),
        (None, Some(next), ..) => format!("at {} · {}", at(next), duration(next.end - next.start)),
        (None, None, Some(next), _) => format!("{} · then {}", duration(free), short(next)),
        (None, None, None, Some(next)) => format!("next {} {}", at(next), next.title),
        (None, None, None, None) => "nothing more today or tomorrow".to_string(),
    };
    if let Some(next) = soon {
        large = format!("In {} min: {}", next.start - now, next.title);
    }
    let mut passed = passed.clamp(0.0, 1.0) as f32;
    if is_night(plan) && current.is_none_or(|entry| entry.kind == EntryKind::Routine) && soon.is_none() {
        // The day is over: when does the next one start?
        match morning {
            Some(entry) => {
                large = format!("{} starts {}", if entry.day > 0 { "Tomorrow" } else { "Today" }, clock(entry.start.rem_euclid(plan::DAY)));
                small = format!("{} · in {}", entry.title, duration(entry.start - now));
            }
            None => {
                large = "Nothing planned tomorrow".into();
                // Before midnight the second of the two is one further on.
                let then = entries(plan, 2..=2).into_iter().find(|entry| now >= plan::DAY / 2 && entry.kind != EntryKind::Routine);
                small = then.map_or("the next two days are free".into(), |entry| format!("next {} {} {}", WEEKDAYS[plan.weekday(2) as usize], clock(entry.start - 2 * plan::DAY), entry.title));
            }
        }
        passed = 0.0;
    }
    let mut large_size = 34.0;
    while large_size > 22.0 && width(measure, &large, large_size, true) > room {
        large_size -= 1.0;
    }
    let mut small_size = 18.0;
    while small_size > 15.0 && small.chars().count() as f32 * small_size * 0.6 > room {
        small_size -= 1.0;
    }
    Headline { large, small, large_size, small_size, passed, soon: soon.is_some() }
}

/// What the clock says about today's job: the one thing to act on, and
/// whether there still is one (`dayNote`).
pub fn day_note(plan: &Plan) -> (String, bool) {
    let mut pieces: Vec<&plan::Event> = plan.timed(0).filter(|event| event.job.is_some()).collect();
    pieces.sort_by_key(|event| event.start);
    let work = |event: &plan::Event| event.job.is_some_and(|piece| piece.work);
    let kind = plan.day_type(0);
    if let Some(on) = pieces.iter().find(|event| event.start <= plan.now && event.end > plan.now) {
        let job = pieces.iter().find(|event| work(event)).map_or(0, |event| event.start);
        return (if work(on) { format!("job until {}", clock(on.end)) } else if on.start < job { "to the office".into() } else { format!("home {}", clock(on.end)) }, true);
    }
    if let Some(next) = pieces.iter().find(|event| event.start > plan.now) {
        let first = std::ptr::eq(*next, pieces[0]);
        let text = if work(next) {
            format!("{} {}", if kind == DayType::Office { "office" } else { "daily" }, clock(next.start))
        } else if first {
            format!("leave {}", clock(next.start))
        } else {
            format!("{} {}", next.title.to_lowercase(), clock(next.start))
        };
        return (text, true);
    }
    let text = if !pieces.is_empty() { "job done" } else if kind == DayType::Off { "day off" } else { "no job today" };
    (text.into(), false)
}

/// The reading for now: the latest hour that has begun, else the first.
pub fn weather_now(readings: &[Reading], now: i32) -> Option<&Reading> {
    readings.iter().rfind(|reading| reading.hour * 60 <= now).or_else(|| readings.first())
}

// ---------------------------------------------------------------- landmarks

/// A starred event or deadline, counted down to.
#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    pub day: i32,
    pub minute: i32,
    /// An event of whole days; and one that has begun on an earlier day and is
    /// still on. Only a deadline can be late.
    pub all_day: bool,
    pub on: bool,
    pub title: String,
    /// The task that prepares for it.
    pub task: Option<u64>,
}

/// `marksList`: the landmarks, the nearest first.
pub fn landmarks(plan: &Plan) -> Vec<Landmark> {
    let from = plan.window().0;
    let mut marks: Vec<Landmark> = plan
        .events
        .iter()
        .filter(|event| event.star && event.day + event.days > 0)
        .map(|event| Landmark {
            day: event.day,
            minute: if event.all_day { from } else { event.start },
            all_day: event.all_day,
            on: event.day < 0,
            title: event.title.clone(),
            // How much of it is planned: without an estimate nobody can say.
            task: plan.tasks.iter().find(|task| task.prepares == Some(event.id)).filter(|task| task.estimate.is_some()).map(|task| task.id),
        })
        .collect();
    marks.extend(plan.tasks.iter().filter(|task| task.star).filter_map(|task| {
        let (day, minute) = task.due?;
        Some(Landmark { day, minute, all_day: false, on: false, title: format!("{} due", task.name), task: task.estimate.map(|_| task.id) })
    }));
    marks.sort_by_key(|mark| (mark.day, mark.minute));
    marks
}

/// What is wrong, over the landmarks: one thing at a time, the worst first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alert {
    /// Large on its left: how much, or how many.
    pub figure: String,
    pub head: String,
    pub text: String,
    /// Something will be missed: a red plate.
    pub grave: bool,
    /// What it means and what helps, for the pointer.
    pub tip: Cow<'static, str>,
}

/// A moment as the load says it: "Mon 21 Dec 12:00"; the end of a day belongs
/// to that day, and says no time.
pub fn moment(plan: &Plan, at: i32) -> String {
    let (day, minute) = (at.div_euclid(plan::DAY), at.rem_euclid(plan::DAY));
    let (day, minute) = if minute == 0 { (day - 1, plan::DAY) } else { (day, minute) };
    let date = day_name(plan, day, true);
    if minute >= plan.window().1 { date } else { format!("{date} {}", clock(minute)) }
}

/// What the load has to say before all else: work that cannot be done in time,
/// blocks after their deadline, or a deadline that has just passed.
fn load_alert(plan: &Plan, load: &Load) -> Option<Alert> {
    let near = |minutes: i32| duration((minutes + 7).div_euclid(15) * 15);
    let name = |id: u64| plan.task(id).map_or(String::new(), |task| task.name.clone());
    // The largest first, and how many more.
    let names = |jobs: &[&plan::Job]| {
        let more = if jobs.len() > 1 { format!(" +{}", jobs.len() - 1) } else { String::new() };
        jobs.first().map_or(String::new(), |job| format!("{}{more}", name(job.task)))
    };
    // Those that are not overdue first, where they are as large.
    let largest = |wanted: &dyn Fn(&plan::Job) -> bool| {
        let mut jobs: Vec<&plan::Job> = load.jobs.iter().filter(|job| wanted(job)).collect();
        jobs.sort_by_key(|job| (std::cmp::Reverse(job.open), job.overdue));
        jobs
    };
    if let Some(miss) = load.miss.filter(|_| load.short > 0) {
        let jobs = largest(&|job| job.due == miss);
        let overdue = if load.overdue > 0 { format!(" · {} already overdue", near(load.overdue)) } else { String::new() };
        return Some(Alert { figure: format!("−{}", near(load.short)), head: "will not fit".into(), text: format!("first miss {} · {}{overdue}", moment(plan, miss), names(&jobs)), grave: true, tip: "Even with every open hour used, up to your daily limit, this much work cannot be done before its deadline. Move a deadline, shorten an estimate, drop something, or raise the limit.".into() });
    }
    if let Some((first, _)) = load.late.first() {
        let more = if load.late.len() > 1 { format!(" +{}", load.late.len() - 1) } else { String::new() };
        let minutes = load.late.iter().map(|(_, minutes)| minutes).sum();
        return Some(Alert { figure: near(minutes), head: "planned too late".into(), text: format!("after its deadline · {}{more}", name(*first)), grave: true, tip: "These blocks sit after the deadline of their task, so they do not help to meet it.".into() });
    }
    // For the first hour after it.
    let missed = largest(&|job| job.overdue && plan.task(job.task).and_then(|task| task.due).is_some_and(|(day, minute)| plan.now - plan::abs(day, minute) <= 60));
    (!missed.is_empty()).then(|| Alert { figure: near(missed.iter().map(|job| job.open).sum()), head: "overdue".into(), text: format!("{} · just passed its deadline", names(&missed)), grave: true, tip: "For the first hour after a deadline passes, the work still to plan shows here. After that it waits at the top of the tasks.".into() })
}

/// A week of the load, all of it: "Fri 18 Dec – Sun 20 Dec: 1h30 planned + 5h15
/// to plan, of 16h capacity (at most 7h a day with the job)".
pub fn week_told(plan: &Plan, week: &plan::WeekLoad) -> String {
    let limit = if plan.settings.limit >= plan::DAY { "no daily limit".to_string() } else { format!("at most {} a day with the job", duration(plan.settings.limit)) };
    let (from, to) = (day_name(plan, week.from, true), day_name(plan, week.to, true));
    format!("{from} – {to}: {} planned + {} to plan, of {} capacity ({limit})", duration(week.placed), duration(week.pace), duration(week.capacity))
}

/// What the sync waits for the user to do goes before all that can wait, and
/// after what will be missed. Whichever stands there says that the other is
/// there, too.
pub fn with_sync(alert: Option<Alert>, needs: Option<(String, String)>) -> Option<Alert> {
    let Some((words, line)) = needs else { return alert };
    let sync = Alert { figure: "sync".into(), head: "needs you".into(), text: words, grave: false, tip: format!("{line} A click opens the settings, where it stands under SYNC.").into() };
    Some(match alert {
        Some(mut alert) if alert.grave => {
            alert.text += " · the sync needs you";
            alert
        }
        Some(alert) => Alert { text: format!("{} · {} {}", sync.text, alert.figure, alert.head), ..sync },
        None => sync,
    })
}

/// What stands over the landmarks: what the load has to say, or the blocks that
/// ended without an answer or that an event has landed on.
pub fn alert(plan: &Plan, parts: Parts, load: Option<&Load>) -> Option<Alert> {
    let waiting = if parts.follow_up { plan.waiting() } else { Vec::new() };
    let changes = plan.inbox.iter().filter(|waiting| waiting.is_change()).count();
    let changed = if changes > 0 { format!(" · {} (i)", count(changes, "calendar change")) } else { String::new() };
    if let Some(mut alert) = load.and_then(|load| load_alert(plan, load)) {
        if !waiting.is_empty() {
            alert.text += &format!(" · {} to confirm (c)", count(waiting.len(), "block"));
        }
        alert.text += &changed;
        return Some(alert);
    }
    let late: Vec<_> = waiting.iter().filter(|block| plan.ended(block)).collect();
    if waiting.is_empty() {
        let head = if changes == 1 { "calendar change" } else { "calendar changes" };
        let tip = "A calendar changed an item after you sorted it. The change is already applied; look at it in the inbox.".into();
        return (changes > 0).then(|| Alert { figure: changes.to_string(), head: head.into(), text: "something you had sorted moved or was cancelled · press i".into(), grave: false, tip });
    }
    if late.is_empty() {
        let head = if waiting.len() == 1 { "block overlapped" } else { "blocks overlapped" };
        return Some(Alert { figure: waiting.len().to_string(), head: head.into(), text: format!("an event now lies on planned time · press c{changed}"), grave: false, tip: "An event has landed on time you had planned.".into() });
    }
    let mut text = format!("{} ended without an answer · c answers, r reflows", count(late.len(), "block"));
    if waiting.len() > late.len() {
        text += &format!(" · {} overlapped", waiting.len() - late.len());
    }
    text += &changed;
    Some(Alert { figure: duration(late.iter().map(|block| block.minutes()).sum()), head: "behind".into(), text, grave: false, tip: "Planned blocks whose time has passed. Say whether you did them, or reflow them past now.".into() })
}

// ---------------------------------------------------------------- the task list

/// The list's groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Overdue,
    ToPlan,
    Planned,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Overdue => "Overdue",
            Group::ToPlan => "To plan",
            Group::Planned => "Planned",
        }
    }
}

/// A task in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskRow {
    pub id: u64,
    pub severity: Option<u8>,
    pub name: String,
    /// Two lines, or one.
    pub tall: bool,
    /// How much is planned, before how much is left: "45m of 2h".
    pub planned: Option<String>,
    /// "1h15 to plan", "no estimate"; and whether it is the part that counts.
    pub left: String,
    pub counts: bool,
    /// The bar: as long as the estimate, and how much of it is planned. It is
    /// drawn shorter where a long date needs the room.
    pub bar: Option<(f32, f32)>,
    pub due: String,
    pub urgency: Urgency,
    /// "overdue 19h" is boxed.
    pub overdue: bool,
    /// As things stand it will not all be done in time.
    pub at_risk: bool,
    /// The calendar it belongs to, if it does: a job task's.
    pub calendar: Option<usize>,
    /// On one line, at its end: what is left to plan, or what is planned.
    pub amount: String,
    pub settled: bool,
}

/// An event in the list of what a search has found.
#[derive(Clone, Debug, PartialEq)]
pub struct EventRow {
    pub title: String,
    pub calendar: usize,
    /// "tomorrow 12:00".
    pub when: String,
}

/// A row of the list: a group's heading, or a task; or of a search, an event.
#[derive(Clone, Debug, PartialEq)]
pub enum ListRow {
    Heading(Group, usize),
    Task(TaskRow),
    Event(EventRow),
}

/// How tall the list's rows are.
pub const HEADING: f32 = 17.0;
pub const TALL_ROW: f32 = 36.0;
pub const SHORT_ROW: f32 = 19.0;

impl ListRow {
    pub fn height(&self) -> f32 {
        match self {
            ListRow::Heading(..) => HEADING,
            ListRow::Task(row) if row.tall => TALL_ROW,
            ListRow::Task(_) | ListRow::Event(_) => SHORT_ROW,
        }
    }
}

/// The part of the list in sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InSight {
    /// How far it is scrolled, never past its end.
    pub scroll: f32,
    /// How much of it shows.
    pub height: f32,
    /// How many rows are out of sight below: "▼ 17 more below", which takes a
    /// line of its own.
    pub below: usize,
}

/// The list scrolled by `scroll` in a window `room` points high.
pub fn in_sight(rows: &[ListRow], scroll: f32, room: f32) -> InSight {
    const LINE: f32 = 14.0;
    let whole: f32 = rows.iter().map(ListRow::height).sum();
    let furthest = (whole - room).max(0.0);
    let scroll = scroll.clamp(0.0, furthest);
    if scroll >= furthest {
        return InSight { scroll, height: room, below: 0 };
    }
    let (mut end, mut below) = (0.0, 0);
    for row in rows {
        end += row.height();
        below += usize::from(end > scroll + room - LINE + 1.0);
    }
    InSight { scroll, height: room - LINE, below }
}

/// How far the list has to be scrolled for its row `at` to be in sight, if it
/// is not already: a group's heading stays at the top, so a row stops below it.
pub fn scrolled_to(rows: &[ListRow], at: usize, scroll: f32, room: f32) -> f32 {
    let mut top = 0.0;
    for (n, row) in rows.iter().enumerate() {
        if n == at {
            let bottom = top + row.height();
            let above = if matches!(rows.first(), Some(ListRow::Heading(..))) { HEADING } else { 0.0 };
            let sight = in_sight(rows, scroll, room);
            return if top - above < sight.scroll {
                (top - above).max(0.0)
            } else if bottom > sight.scroll + room - 14.0 {
                bottom - room + 14.0
            } else {
                scroll
            };
        }
        top += row.height();
    }
    scroll
}

/// When a task is due, in the list's words (`dueShort`).
pub fn due_words(plan: &Plan, task: &Task) -> String {
    let Some((day, minute)) = task.due else {
        return match task.horizon {
            Horizon::Whenever => "whenever",
            Horizon::Days => "~ days",
            Horizon::Week => "~ a week",
            Horizon::Month => "~ a month",
        }
        .into();
    };
    let when = match day {
        0 => "today".to_string(),
        1 => "tmrw".to_string(),
        _ => day_name(plan, day, !(0..=6).contains(&day)),
    };
    if minute == plan::DAY { when } else { format!("{when} {}", clock(minute)) }
}

/// How long ago, roughly.
fn ago(minutes: i32) -> String {
    let near = |step: i32| (f64::from(minutes) / f64::from(step) + 0.5).floor() as i32;
    if minutes < 60 {
        format!("{minutes}m")
    } else if minutes < 2880 {
        format!("{}h", near(60))
    } else {
        format!("{} d", near(1440))
    }
}

/// The task list: what is overdue, what is still to plan, and what is planned,
/// each in the order `ranked` gives (the board's own). The first twelve that
/// need time have two lines.
pub fn task_list(plan: &Plan, ranked: &[u64], load: Option<&Load>) -> Vec<ListRow> {
    let tasks: Vec<&Task> = ranked.iter().filter_map(|id| plan.task(*id)).collect();
    let group_of = |task: &Task| if plan.overdue(task) { Group::Overdue } else if plan.fully_planned(task) { Group::Planned } else { Group::ToPlan };
    let groups: Vec<(Group, Vec<&Task>)> = [Group::Overdue, Group::ToPlan, Group::Planned]
        .into_iter()
        .map(|group| (group, tasks.iter().copied().filter(|task| group_of(task) == group).collect::<Vec<_>>()))
        .filter(|(_, tasks)| !tasks.is_empty())
        .collect();
    let mut rows = Vec::new();
    let mut tall = 0;
    for (group, tasks) in &groups {
        if groups.len() > 1 {
            rows.push(ListRow::Heading(*group, tasks.len()));
        }
        for task in tasks {
            let two = *group != Group::Planned && tall < 12;
            tall += usize::from(two);
            rows.push(ListRow::Task(task_row(plan, task, two, load)));
        }
    }
    rows
}

/// What a search has found, a row each: the tasks, and then the events.
pub fn found_list(plan: &Plan, found: &line::Found, load: Option<&Load>) -> Vec<ListRow> {
    let tasks = found.tasks.iter().filter_map(|id| plan.task(*id)).enumerate().map(|(n, task)| ListRow::Task(task_row(plan, task, n < 12, load)));
    let events = found.events.iter().filter_map(|(id, day)| plan.events_on(*day).find(|event| event.id == *id)).map(|event| {
        let day = match event.day {
            0 => "today".to_string(),
            1 => "tomorrow".to_string(),
            day => day_name(plan, day, true),
        };
        ListRow::Event(EventRow { title: event.title.clone(), calendar: event.calendar, when: if event.all_day { day } else { format!("{day} {}", clock(event.start)) } })
    });
    tasks.chain(events).collect()
}

fn task_row(plan: &Plan, task: &Task, tall: bool, load: Option<&Load>) -> TaskRow {
    let at_risk = load.is_some_and(|load| load.at_risk.contains(&task.id));
    let (planned, left) = (plan.planned(task), plan.left(task));
    let overdue = plan.overdue(task);
    let (before, words, counts) = match task.estimate {
        Some(estimate) if left > 0 => ((planned > 0).then(|| format!("{} of {} · ", duration(planned), duration(estimate))), format!("{} to plan", duration(left)), true),
        Some(estimate) if planned >= estimate + 15 => (None, format!("{} planned, {} estimated", duration(planned), duration(estimate)), false),
        Some(estimate) => (None, format!("all {} planned", duration(estimate)), false),
        None if planned > 0 => (None, format!("{} planned · no estimate", duration(planned)), false),
        None => (None, "no estimate".to_string(), false),
    };
    TaskRow {
        id: task.id,
        severity: task.severity,
        name: format!("{}{}", if task.star || task.prepares.is_some() { "★ " } else { "" }, task.name),
        tall,
        planned: before,
        left: words,
        counts,
        bar: task.estimate.map(|estimate| ((estimate as f32 * 0.16).clamp(6.0, 190.0), (planned as f32 / estimate.max(1) as f32).min(1.0))),
        due: {
            // Its calendar has moved the deadline, or taken it away.
            let changed = if task.made_of.is_some_and(|entry| plan.changed(entry).is_some()) { "⇄ " } else { "" };
            match task.due {
                Some((day, minute)) if overdue => format!("overdue {}", ago(plan.now - plan::abs(day, minute))),
                _ if at_risk => format!("✕ {changed}{}", due_words(plan, task)),
                _ => format!("{changed}{}", due_words(plan, task)),
            }
        },
        at_risk,
        urgency: task.due.map_or(Urgency::Far, |due| urgency(plan, due)),
        overdue,
        calendar: plan.calendars.iter().position(|calendar| calendar.work).filter(|_| task.job),
        amount: if left > 0 { duration(left) } else if planned > 0 { duration(planned) } else { "—".into() },
        settled: plan.fully_planned(task) && !overdue,
    }
}

pub mod changes;
pub mod days;
pub mod desk;
pub mod gather;
pub mod hit;
pub mod inbox;
pub mod line;
pub mod marks;
pub mod offer;
pub mod page;
pub mod watch;
pub mod write;

#[cfg(any(test, debug_assertions))]
pub mod demo;

#[cfg(test)]
mod tests;

//! What the days hold and what of them is free: the plain data behind the new
//! main screen (CONSOLE, DOCUMENTATION.md §14.19), and the rules that read it.
//! No window and no board in here: `ui/console.rs` fills a [`Plan`] from the
//! board, the calendars and this desktop's own settings, `console.rs` lays it
//! out.
//!
//! Every time is a whole minute. A day is counted from today, which is 0; an
//! earlier one is negative. The rules are the prototype's (`render.js`,
//! `daytype.js` and `lib.js` on the branch `design/next-screen`), which wins
//! where a text about it says something else.

use std::collections::HashMap;
use std::rc::Rc;

use chrono::{Datelike, Days, NaiveDate};

/// The minutes of a day.
pub const DAY: i32 = 1440;

/// The farthest day that is counted, in both directions: some 2,700 years. The
/// minutes of days much farther on are more than an `i32` holds.
pub const FARTHEST: i32 = 1_000_000;

/// Minute `m` of day `d`, counted from today's midnight.
pub fn abs(d: i32, m: i32) -> i32 {
    d * DAY + m
}

/// `m` rounded up to a quarter of an hour: blocks are whole quarters, so what
/// a task still needs is, too.
pub fn quarter_up(m: i32) -> i32 {
    (m + 14).div_euclid(15) * 15
}

/// `m` rounded down to a quarter of an hour.
pub fn quarter_down(m: i32) -> i32 {
    m.div_euclid(15) * 15
}

// ---------------------------------------------------------------- the days

/// What kind of a day it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DayType {
    /// The way there, the office's hours, the way home.
    Office,
    /// The daily, then the job for about a few hours.
    Remote,
    /// No job; tasks may be planned.
    Free,
    /// No job, and nothing is planned: a day of rest, or a trip.
    Off,
}

impl DayType {
    pub const ALL: [DayType; 4] = [DayType::Office, DayType::Remote, DayType::Free, DayType::Off];

    pub fn name(self) -> &'static str {
        match self {
            DayType::Office => "Office",
            DayType::Remote => "Remote",
            DayType::Free => "No job",
            DayType::Off => "Off",
        }
    }

    /// As a large row's label says it.
    pub fn long_name(self) -> &'static str {
        match self {
            DayType::Office => "Office day",
            DayType::Remote => "Remote day",
            DayType::Free => "No job",
            DayType::Off => "Off day",
        }
    }
}

/// A piece of the job's day: the work itself, or the way to it and home.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JobHours {
    pub title: String,
    pub start: i32,
    pub end: i32,
    pub work: bool,
}

/// What of one day was settled by hand.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ByHand {
    /// The kind it was switched to, where that is not its weekday's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<DayType>,
    /// Its job's hours, where they were changed for this day alone. A change of
    /// the usual hours leaves them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<Vec<JobHours>>,
}

/// An office day's hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Office {
    pub leave: i32,
    pub from: i32,
    pub to: i32,
    pub home: i32,
}

/// A remote day's: when the daily is, and how long the job runs from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Remote {
    pub from: i32,
    pub len: i32,
}

/// The hours at which the screen goes quiet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Night {
    pub on: bool,
    pub from: i32,
    pub to: i32,
}

/// What this desktop has settled about its days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    /// The hours a day row shows.
    pub window: (i32, i32),
    /// The most work in one day, the job included; a day or more is no limit.
    pub limit: i32,
    /// The room the planner keeps between its blocks and everything else.
    pub breath: i32,
    /// How long before bedtime nothing is planned that can wait; 0 for none.
    pub quiet: i32,
    pub night: Night,
    /// The usual kind of each weekday, Monday first.
    pub week: [DayType; 7],
    pub office: Office,
    pub remote: Remote,
}

impl Default for Settings {
    /// No job on any day: whose week it is, their own settings say. The hours
    /// only matter once a day is made an office or a remote day.
    fn default() -> Self {
        Settings {
            window: (480, 1440),
            limit: 420,
            breath: 10,
            quiet: 180,
            night: Night { on: true, from: 1320, to: 420 },
            week: [DayType::Free; 7],
            office: Office { leave: 570, from: 600, to: 960, home: 1005 },
            remote: Remote { from: 720, len: 180 },
        }
    }
}

// ---------------------------------------------------------------- what is on them

/// The calendars every board has, by their places in `Plan::calendars`: the
/// user's own, the routines', and the job's. The subscribed ones follow.
pub const OWN: usize = 0;
pub const ROUTINES: usize = 1;
pub const JOB: usize = 2;

/// A calendar: the user's own, one that is subscribed to, or the routines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub name: String,
    /// Two letters that stand for it.
    pub letters: String,
    pub colour: [u8; 3],
    /// Its meetings are the job's, and count against the daily limit.
    pub work: bool,
}

/// How often a routine comes round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    /// Every day, or every weekday: the same everywhere, so hardly a word is
    /// said about it.
    Daily,
    /// On some weekdays.
    Weekly,
    /// On this day only.
    Once,
}

/// Every weekday, and Monday to Friday, as a routine's weekdays: bit 0 is
/// Monday.
pub const EVERY_DAY: u8 = 0b111_1111;
pub const WEEKDAYS: u8 = 0b1_1111;

impl Cadence {
    /// How often a routine on these weekdays comes round.
    pub fn of(weekdays: u8) -> Cadence {
        match weekdays & EVERY_DAY {
            0 => Cadence::Once,
            EVERY_DAY | WEEKDAYS => Cadence::Daily,
            _ => Cadence::Weekly,
        }
    }
}

/// A piece of the job's day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobPiece {
    pub of: DayType,
    /// The job itself, or the way to it and from it.
    pub work: bool,
}

/// What an event is, for what may be done with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventId {
    /// An item of the board: an event of the user's own, or a routine.
    Item(u64),
    /// An event of a subscribed calendar, by what it says of itself.
    Feed(u64),
    /// A piece of the job's day: which day's, and which of its pieces.
    Job(i32, u8),
}

/// What became of an event after it had been sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Its calendar moved it; it was on `day` from `start` to `end`.
    Moved { day: i32, start: i32, end: i32 },
    /// Its calendar cancelled it: it takes no time.
    Cancelled,
}

/// Something on a day that is not the user's to plan: an event, a routine, or
/// the job's hours.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: EventId,
    /// The day it starts on.
    pub day: i32,
    /// Minutes of that day; the end may lie past midnight.
    pub start: i32,
    pub end: i32,
    pub title: String,
    pub place: String,
    /// Its calendar, as an index into `Plan::calendars`.
    pub calendar: usize,
    pub all_day: bool,
    /// How many days an all-day event goes on.
    pub days: i32,
    /// Shown, but it takes no time.
    pub backdrop: bool,
    /// Known to come again.
    pub repeats: bool,
    /// A landmark.
    pub star: bool,
    /// From a calendar, and nobody has said yet what it is.
    pub unsorted: bool,
    pub change: Option<Change>,
    pub routine: Option<Cadence>,
    pub job: Option<JobPiece>,
    /// The entry of a calendar that an event of the user's own was made of.
    pub made_of: Option<EventId>,
}

impl Event {
    /// A plain event of `calendar` on `day`.
    pub fn new(id: EventId, day: i32, start: i32, end: i32, title: impl Into<String>, calendar: usize) -> Event {
        Event {
            id,
            day,
            start,
            end,
            title: title.into(),
            place: String::new(),
            calendar,
            all_day: false,
            days: 1,
            backdrop: false,
            repeats: false,
            star: false,
            unsorted: false,
            change: None,
            routine: None,
            job: None,
            made_of: None,
        }
    }

    /// Takes time: not an all-day event, not a backdrop, not cancelled, and
    /// not a mere moment.
    pub fn takes_time(&self) -> bool {
        !self.all_day && !self.backdrop && self.change != Some(Change::Cancelled) && self.end > self.start
    }

    /// A mere moment, without a length: it takes no time, but it begins.
    pub fn is_moment(&self) -> bool {
        self.is_item() && self.end == self.start
    }

    /// Whether it is over before `minute`; a mere moment at it is not.
    pub fn over_by(&self, minute: i32) -> bool {
        if self.end > self.start { self.end <= minute } else { self.start < minute }
    }

    /// Something at its hour that can be picked: what takes time, and a mere
    /// moment, as the app's older dialogs make them.
    pub fn is_item(&self) -> bool {
        !self.all_day && !self.backdrop && self.change != Some(Change::Cancelled) && !self.is_zone()
    }

    /// The same every day or every weekday.
    pub fn every_day(&self) -> bool {
        self.routine == Some(Cadence::Daily)
    }

    /// A routine or the job's hours: a zone on the board, never a bar.
    pub fn is_zone(&self) -> bool {
        self.routine.is_some() || self.job.is_some()
    }
}

/// How soon a task without a deadline is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Horizon {
    Days,
    Week,
    Month,
    Whenever,
}

impl Horizon {
    /// The day at whose end it is wanted.
    pub fn days(self) -> i32 {
        match self {
            Horizon::Days => 3,
            Horizon::Week => 7,
            Horizon::Month => 30,
            Horizon::Whenever => 120,
        }
    }
}

/// A task on the board.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: u64,
    pub name: String,
    /// 1 to 5; `None` is not said, and counts as 3.
    pub severity: Option<u8>,
    /// How long it takes, in minutes.
    pub estimate: Option<i32>,
    /// The day and minute it is due.
    pub due: Option<(i32, i32)>,
    pub horizon: Horizon,
    pub star: bool,
    /// The job's own work, which belongs into the job's hours.
    pub job: bool,
    /// Minutes done on earlier days whose blocks are no longer kept.
    pub done: i32,
    /// The event it prepares for.
    pub prepares: Option<EventId>,
    /// The entry of a calendar it was made of.
    pub made_of: Option<EventId>,
}

impl Task {
    pub fn new(id: u64, name: impl Into<String>) -> Task {
        Task { id, name: name.into(), severity: None, estimate: None, due: None, horizon: Horizon::Month, star: false, job: false, done: 0, prepares: None, made_of: None }
    }

    /// Its severity where it counts: 3 when none is said.
    pub fn weight(&self) -> i32 {
        i32::from(self.severity.unwrap_or(3))
    }
}

/// Why the planner put a block where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// Needed on this day to make a deadline.
    Must,
    /// A steady step toward it.
    Pace,
    /// Done early, because the day had room.
    Early,
    /// A job task, inside the job's hours.
    Job,
    /// The most urgent work that fits on the day.
    Next,
    /// Moved when a day changed its kind.
    Moved,
}

/// Time set aside for a task.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Its own key on the screen; not the board's.
    pub id: u64,
    /// Its task; one that has left the board keeps its name here instead.
    pub task: u64,
    pub gone: Option<(String, Option<u8>)>,
    pub day: i32,
    pub start: i32,
    pub end: i32,
    pub done: bool,
    /// An event lies on it, and the user said to leave it there.
    pub kept: bool,
    pub by_planner: bool,
    pub why: Option<Why>,
    /// The new plan it came with, by when that was made.
    pub reset: Option<i64>,
}

impl Block {
    pub fn new(id: u64, task: u64, day: i32, start: i32, end: i32) -> Block {
        Block { id, task, gone: None, day, start, end, done: false, kept: false, by_planner: false, why: None, reset: None }
    }

    pub fn minutes(&self) -> i32 {
        self.end - self.start
    }
}

/// A deadline from a calendar that nobody has made a task yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrival {
    pub id: EventId,
    pub title: String,
    pub calendar: usize,
    pub due: (i32, i32),
}

/// What a new plan has replaced, to be brought back later.
#[derive(Clone, Debug, PartialEq)]
pub struct OldPlan {
    /// What it is known by: when the new one was made, in milliseconds.
    pub id: i64,
    /// The same, as a day counted from today and a minute.
    pub day: i32,
    pub minute: i32,
    pub blocks: Vec<Block>,
}

// ---------------------------------------------------------------- the plan

/// A stretch of a day, from a minute to a minute.
pub type Span = (i32, i32);

/// A name in one line. The board and the calendars may keep one in several;
/// here a break or a tab in it is a space, for names stand on single lines and
/// are written out in one.
pub fn one_line(name: &str) -> String {
    let breaks = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    if name.contains(breaks) { name.replace("\r\n", " ").replace(breaks, " ") } else { name.into() }
}

/// Everything the board shows and the planner reads, from the earliest day
/// that is looked back to, to the last one in view.
#[derive(Clone, Debug)]
pub struct Plan {
    /// The date of day 0.
    pub today: NaiveDate,
    /// The minute it is.
    pub now: i32,
    pub settings: Settings,
    pub calendars: Vec<Calendar>,
    pub tasks: Vec<Task>,
    pub blocks: Vec<Block>,
    pub events: Vec<Event>,
    pub arrivals: Vec<Arrival>,
    /// Days whose kind is not their weekday's usual one, and days whose job was
    /// changed by hand.
    pub switched: HashMap<i32, DayType>,
    pub own_job: HashMap<i32, Vec<JobHours>>,
    /// The plans the last resets replaced, the newest first.
    pub old_plans: Vec<OldPlan>,
    /// What the subscribed calendars say, all of it, and what was decided of
    /// that. The events of theirs, `arrivals` and `inbox` are made from these
    /// (`sort_out`).
    pub entries: Rc<Vec<sorting::Entry>>,
    pub sorting: Rc<sorting::Sorting>,
    pub inbox: Vec<sorting::Waiting>,
    /// What the calendars have changed of what was sorted, until that was seen.
    pub changes: Vec<sorting::Changed>,
    /// Where each entry stands among `entries`.
    entry_at: Rc<HashMap<u64, usize>>,
    /// The events of each day, by their place in `events`, and the blocks.
    events_of: HashMap<i32, Vec<usize>>,
    blocks_of: HashMap<i32, Vec<usize>>,
}

impl Plan {
    /// An empty plan at `now` of `today`.
    pub fn new(today: NaiveDate, now: i32, settings: Settings) -> Plan {
        Plan {
            today,
            now,
            settings,
            calendars: Vec::new(),
            tasks: Vec::new(),
            blocks: Vec::new(),
            events: Vec::new(),
            arrivals: Vec::new(),
            switched: HashMap::new(),
            own_job: HashMap::new(),
            old_plans: Vec::new(),
            entries: Rc::default(),
            sorting: Rc::default(),
            inbox: Vec::new(),
            changes: Vec::new(),
            entry_at: Rc::default(),
            events_of: HashMap::new(),
            blocks_of: HashMap::new(),
        }
    }

    /// Notes what is on which day. To be called once `events` and `blocks`
    /// are in, and after every change of them.
    pub fn index(&mut self) {
        self.events_of.clear();
        for (at, event) in self.events.iter().enumerate() {
            for day in event.day..event.day + event.days.max(1) {
                self.events_of.entry(day).or_default().push(at);
            }
        }
        self.blocks_of.clear();
        for (at, block) in self.blocks.iter().enumerate() {
            self.blocks_of.entry(block.day).or_default().push(at);
        }
    }

    // ---- days

    pub fn date(&self, day: i32) -> NaiveDate {
        let step = Days::new(u64::from(day.unsigned_abs()));
        let date = if day < 0 { self.today.checked_sub_days(step) } else { self.today.checked_add_days(step) };
        date.unwrap_or(self.today)
    }

    /// 0 for Monday.
    pub fn weekday(&self, day: i32) -> i32 {
        (self.today.weekday().num_days_from_monday() as i32 + day).rem_euclid(7)
    }

    /// The last day of this week: its Sunday.
    pub fn week_end(&self) -> i32 {
        6 - self.weekday(0)
    }

    /// The last day that has a row of its own: next week's Sunday.
    pub fn last_row(&self) -> i32 {
        self.week_end() + 7
    }

    /// How many days are in view, today included: the rows, and five weeks
    /// after them.
    pub fn days(&self) -> i32 {
        self.last_row() + 36
    }

    pub fn window(&self) -> Span {
        self.settings.window
    }

    /// Where the free time of `day` starts: today at the next five minutes.
    pub fn day_start(&self, day: i32) -> i32 {
        let (from, to) = self.window();
        if day == 0 { ((self.now + 4).div_euclid(5) * 5).max(from).min(to) } else { from }
    }

    pub fn usual_type(&self, day: i32) -> DayType {
        self.settings.week[self.weekday(day) as usize]
    }

    pub fn day_type(&self, day: i32) -> DayType {
        self.switched.get(&day).copied().unwrap_or_else(|| self.usual_type(day))
    }

    /// What of a day was settled by hand.
    pub fn by_hand(&self, day: i32) -> ByHand {
        ByHand { kind: self.switched.get(&day).copied(), job: self.own_job.get(&day).cloned() }
    }

    /// The pieces of the job on a day of this kind.
    pub fn job_pieces(&self, kind: DayType) -> Vec<JobHours> {
        let piece = |title: &str, start, end, work| JobHours { title: title.into(), start, end, work };
        match kind {
            DayType::Office => {
                let o = self.settings.office;
                let pieces = [piece("To the office", o.leave, o.from, false), piece("Office", o.from, o.to, true), piece("Way home", o.to, o.home, false)];
                pieces.into_iter().filter(|piece| piece.end - piece.start >= 5).collect()
            }
            DayType::Remote => {
                let r = self.settings.remote;
                vec![piece("Daily, then job", r.from, (r.from + r.len).min(DAY), true)]
            }
            DayType::Free | DayType::Off => Vec::new(),
        }
    }

    /// Puts the job's hours on each day of `days`, by its kind or as they were
    /// changed by hand, in the colour of `calendar`.
    pub fn add_job_hours(&mut self, days: std::ops::Range<i32>, calendar: usize) {
        for day in days {
            let of = self.day_type(day);
            let pieces = self.own_job.get(&day).cloned().unwrap_or_else(|| self.job_pieces(of));
            for (n, piece) in pieces.into_iter().enumerate() {
                let mut event = Event::new(EventId::Job(day, n as u8), day, piece.start, piece.end, piece.title, calendar);
                event.repeats = true;
                event.job = Some(JobPiece { of, work: piece.work });
                self.events.push(event);
            }
        }
    }

    /// The pieces of the job as they are on a day.
    pub fn job_on(&self, day: i32) -> Vec<JobHours> {
        let mut pieces: Vec<(u8, &Event)> = self.events_on(day).filter_map(|event| if let EventId::Job(_, at) = event.id { Some((at, event)) } else { None }).collect();
        pieces.sort_by_key(|(at, _)| *at);
        let hours = |event: &Event| JobHours { title: event.title.clone(), start: event.start, end: event.end, work: event.job.is_some_and(|piece| piece.work) };
        pieces.into_iter().map(|(_, event)| hours(event)).collect()
    }

    /// Settles a day by hand, and gives it its job's hours anew.
    pub fn settle(&mut self, day: i32, by_hand: &ByHand, calendar: usize) {
        match by_hand.kind.filter(|kind| *kind != self.usual_type(day)) {
            Some(kind) => drop(self.switched.insert(day, kind)),
            None => drop(self.switched.remove(&day)),
        }
        match &by_hand.job {
            Some(job) => drop(self.own_job.insert(day, job.clone())),
            None => drop(self.own_job.remove(&day)),
        }
        self.events.retain(|event| !(event.day == day && event.job.is_some()));
        self.add_job_hours(day..day + 1, calendar);
        self.index();
    }

    // ---- what is on a day

    /// Everything on `day` but the blocks, in the order it was put in: an
    /// event of several days is on every one of them.
    pub fn events_on(&self, day: i32) -> impl Iterator<Item = &Event> {
        self.events_of.get(&day).into_iter().flatten().map(|&at| &self.events[at])
    }

    /// The same, each with its place in `events`.
    pub fn placed_events_on(&self, day: i32) -> impl Iterator<Item = (usize, &Event)> {
        self.events_of.get(&day).into_iter().flatten().map(|&at| (at, &self.events[at]))
    }

    /// The blocks of `day`, each with its place in `blocks`.
    pub fn placed_blocks_on(&self, day: i32) -> impl Iterator<Item = (usize, &Block)> {
        self.blocks_of.get(&day).into_iter().flatten().map(|&at| (at, &self.blocks[at]))
    }

    /// What takes time on `day`.
    pub fn timed(&self, day: i32) -> impl Iterator<Item = &Event> {
        self.events_on(day).filter(|event| event.takes_time())
    }

    /// What has its hour on `day`: what takes time, and mere moments.
    pub fn at_its_hour(&self, day: i32) -> impl Iterator<Item = &Event> {
        self.events_on(day).filter(|event| event.takes_time() || event.is_moment())
    }

    /// Events of the day before that run on past midnight.
    pub fn running_on(&self, day: i32) -> impl Iterator<Item = &Event> {
        self.events_on(day - 1).filter(move |event| event.day == day - 1 && event.end > DAY && !event.all_day)
    }

    pub fn blocks_on(&self, day: i32) -> impl Iterator<Item = &Block> {
        self.blocks_of.get(&day).into_iter().flatten().map(|&at| &self.blocks[at])
    }

    pub fn due_on(&self, day: i32) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(move |task| task.due.is_some_and(|(d, _)| d == day))
    }

    pub fn task(&self, id: u64) -> Option<&Task> {
        self.tasks.iter().find(|task| task.id == id)
    }

    /// Events, blocks and deadlines: what is really on a day, without the
    /// routines and the job's hours that every day has.
    pub fn items_on(&self, day: i32) -> usize {
        self.events_on(day).filter(|event| !event.is_zone()).count() + self.blocks_on(day).count() + self.due_on(day).count()
    }

    // ---- tasks

    /// The blocks a task has on the board.
    pub fn blocks_of_task(&self, id: u64) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(move |block| block.task == id && block.gone.is_none())
    }

    /// Minutes done on earlier days, and every block's.
    pub fn planned(&self, task: &Task) -> i32 {
        task.done + self.blocks_of_task(task.id).map(Block::minutes).sum::<i32>()
    }

    /// What is left to plan of its estimate.
    pub fn left(&self, task: &Task) -> i32 {
        (task.estimate.unwrap_or(0) - self.planned(task)).max(0)
    }

    pub fn overdue(&self, task: &Task) -> bool {
        task.due.is_some_and(|(day, minute)| day < 0 || (day == 0 && minute <= self.now))
    }

    /// All of an estimated task's time has blocks; a task without an estimate
    /// counts once it has any.
    pub fn fully_planned(&self, task: &Task) -> bool {
        if task.estimate.is_some() { self.left(task) == 0 } else { self.planned(task) > 0 }
    }

    // ---- blocks

    /// Its time has passed.
    pub fn ended(&self, block: &Block) -> bool {
        block.day < 0 || (block.day == 0 && block.end <= self.now)
    }

    /// Whether a task is the job's own work.
    pub fn is_job(&self, id: u64) -> bool {
        self.task(id).is_some_and(|task| task.job)
    }

    /// Something that takes time lies on the block now.
    pub fn overlapped(&self, block: &Block) -> bool {
        let job = self.is_job(block.task);
        block.day >= 0 && self.timed(block.day).any(|e| !(job && e.job.is_some_and(|piece| piece.work)) && e.start < block.end && e.end > block.start)
    }

    /// The blocks that wait for an answer: their time has passed, or an event
    /// has landed on them. The earliest first.
    pub fn waiting(&self) -> Vec<&Block> {
        let mut waiting: Vec<&Block> =
            self.blocks.iter().filter(|block| block.gone.is_none() && !block.done && (self.ended(block) || (!block.kept && self.overlapped(block)))).collect();
        waiting.sort_by_key(|block| (block.day, block.start));
        waiting
    }

    // ---- free time

    /// The time that is taken on `day`, joined where it touches: what takes
    /// time, what still runs from the day before, and the blocks but those
    /// `skip` names. For a job task (`job`) the job's own hours are not taken.
    pub fn busy(&self, day: i32, skip: &dyn Fn(u64) -> bool, job: bool) -> Vec<Span> {
        let mut spans: Vec<Span> = self
            .timed(day)
            .filter(|event| !(job && event.job.is_some_and(|piece| piece.work)))
            .map(|event| (event.start, event.end))
            .chain(self.running_on(day).filter(|event| event.takes_time()).map(|event| (0, event.end - DAY)))
            .chain(self.blocks_on(day).filter(|block| !skip(block.id)).map(|block| (block.start, block.end)))
            .collect();
        spans.sort_by_key(|span| span.0);
        let mut joined: Vec<Span> = Vec::with_capacity(spans.len());
        for (start, end) in spans {
            match joined.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => joined.push((start, end)),
            }
        }
        joined
    }

    /// The free stretches of `day` inside the day window, at least a quarter
    /// of an hour long; today's from now.
    pub fn gaps(&self, day: i32, skip: &dyn Fn(u64) -> bool, job: bool) -> Vec<Span> {
        let to = self.window().1;
        let mut gaps = Vec::new();
        let mut at = self.day_start(day);
        for (start, end) in self.busy(day, skip, job) {
            if start >= to {
                break;
            }
            if start - at >= 15 {
                gaps.push((at, start));
            }
            at = at.max(end);
        }
        if to - at >= 15 {
            gaps.push((at, to));
        }
        gaps
    }

    /// The free stretches with the planner's breathing room: that much kept
    /// from everything that ends before one or starts after it, also from
    /// what ended just before now. The window's edges need none.
    pub fn roomy_gaps(&self, day: i32, skip: &dyn Fn(u64) -> bool, job: bool) -> Vec<Span> {
        let busy = self.busy(day, skip, job);
        let breath = self.settings.breath;
        self.gaps(day, skip, job)
            .into_iter()
            .map(|(start, end)| {
                let from = busy.iter().filter(|z| z.1 <= start).map(|z| z.1 + breath).fold(start, i32::max);
                let to = busy.iter().filter(|z| z.0 >= end).map(|z| z.0 - breath).fold(end, i32::min);
                (from, to)
            })
            .filter(|(start, end)| end - start >= 15)
            .collect()
    }

    /// The free minutes of `day`.
    pub fn free_minutes(&self, day: i32) -> i32 {
        self.gaps(day, &|_| false, false).iter().map(|(start, end)| end - start).sum()
    }

    // ---- the evening

    /// When the day ends: a repeating routine from 17:00 on that runs to
    /// within half an hour of the window's end, else the hour Night starts,
    /// else the window's end.
    pub fn bedtime(&self, day: i32) -> i32 {
        let to = self.window().1;
        let off = self.timed(day).filter(|e| e.routine.is_some() && e.repeats && e.start >= 1020 && e.end >= to.min(DAY) - 30).map(|e| e.start).min();
        let night = self.settings.night;
        to.min(off.unwrap_or(if night.on && night.from >= 1020 { night.from } else { to }))
    }

    /// From when the evening is kept quiet: nothing that can wait is planned
    /// after it.
    pub fn quiet_from(&self, day: i32) -> i32 {
        let (from, to) = self.window();
        if self.settings.quiet > 0 { from.max(self.bedtime(day) - self.settings.quiet) } else { to }
    }

    // ---- how much a day can take

    /// The job's minutes on `day`: its hours and the work calendars'
    /// meetings, overlaps counted once.
    pub fn job_minutes(&self, day: i32) -> i32 {
        let mut spans: Vec<Span> = self
            .timed(day)
            .filter(|e| e.job.map_or_else(|| e.routine.is_none() && self.calendars.get(e.calendar).is_some_and(|c| c.work), |piece| piece.work))
            .map(|e| (e.start, e.end.min(DAY)))
            .collect();
        spans.sort_by_key(|span| span.0);
        let (mut total, mut until) = (0, -1);
        for (start, end) in spans {
            let from = start.max(until);
            if end > from {
                total += end - from;
                until = end;
            }
        }
        total
    }

    /// What `day` can take of planned work before any block: the daily limit
    /// less the job. An off day takes none.
    pub fn day_limit(&self, day: i32) -> i32 {
        if self.day_type(day) == DayType::Off {
            0
        } else if self.settings.limit >= DAY {
            DAY
        } else {
            (self.settings.limit - self.job_minutes(day)).max(0)
        }
    }

    /// What a block costs its day: its length, but the part of a job task in
    /// the job's hours is the job's own time.
    pub fn block_load(&self, block: &Block) -> i32 {
        if !self.is_job(block.task) {
            return block.minutes();
        }
        let inside: i32 = self
            .timed(block.day)
            .filter(|e| e.job.is_some_and(|piece| piece.work))
            .map(|e| (e.end.min(block.end) - e.start.max(block.start)).max(0))
            .sum();
        block.minutes() - inside
    }

    /// What the blocks on `day` cost it, but those `skip` names.
    pub fn day_load(&self, day: i32, skip: &dyn Fn(u64) -> bool) -> i32 {
        self.blocks_on(day).filter(|block| !skip(block.id)).map(|block| self.block_load(block)).sum()
    }
}

// ---------------------------------------------------------------- load

/// How much of the free job time job tasks may take: a quarter stays open.
const JOB_FILL: f64 = 0.75;

/// One day's part of the load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DayLoad {
    /// Free time that could still take planned work, at most the day's limit.
    pub free: i32,
    /// Minutes of blocks still to come.
    pub placed: i32,
    /// The day's share of what is still to plan, at the steady pace.
    pub pace: i32,
    /// More is planned than the daily limit allows.
    pub over: bool,
}

/// A week's part of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeekLoad {
    pub from: i32,
    pub to: i32,
    pub free: i32,
    pub placed: i32,
    pub pace: i32,
    /// Free time and planned time together.
    pub capacity: i32,
    /// Planned work and the week's share of what is still to plan.
    pub needs: i32,
    /// Nearly all of the capacity is needed.
    pub full: bool,
}

/// Work with a time by which it is to be done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Job {
    pub task: u64,
    /// Minutes that still need a place.
    pub open: i32,
    /// When it is due, as `abs` counts; overdue work by tomorrow night.
    pub due: i32,
    pub overdue: bool,
}

/// Work compared with the time there is for it.
#[derive(Clone, Debug, Default)]
pub struct Load {
    pub days: Vec<DayLoad>,
    /// This week, the next, and the five in view after them.
    pub weeks: Vec<WeekLoad>,
    /// What still needs a place before a deadline or a horizon, the soonest
    /// first.
    pub jobs: Vec<Job>,
    /// Tasks with a deadline or a horizon but no estimate: not counted.
    pub without_estimate: usize,
    /// Minutes of work that may wait for ever, and of work due after the view.
    pub floating: i32,
    pub later: i32,
    pub overdue: i32,
    /// Tasks with blocks after their own deadline, and how much.
    pub late: Vec<(u64, i32)>,
    /// How much will not fit before a deadline, and the first one missed.
    pub short: i32,
    pub miss: Option<i32>,
    /// Tasks that will not all be done in time as things stand.
    pub at_risk: Vec<u64>,
    /// Until when every free hour is needed.
    pub full_until: Option<i32>,
}

/// JavaScript's rounding, half up, which the prototype's figures are made with.
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

/// What of `room` a job task takes that needs `need`: the open quarter gives
/// way only for the last quarter of an hour of a task.
fn job_take(need: i32, room: i32) -> i32 {
    if room >= 15 && need - room == 15 { need } else { need.min(room) }
}

/// How much of `spans` job tasks may take before minute `until`: three
/// quarters, in whole quarters of an hour.
fn job_share(spans: &[Span], until: i32) -> i32 {
    let open: i32 = spans.iter().map(|(start, end)| (end.min(&until) - start).max(0)).sum();
    (f64::from(open) * JOB_FILL / 15.0).floor() as i32 * 15
}

impl Plan {
    /// The free stretches inside the job's hours of `day`, in whole quarters.
    pub fn job_gaps(&self, day: i32, skip: &dyn Fn(u64) -> bool) -> Vec<Span> {
        let mut gaps = Vec::new();
        for piece in self.timed(day).filter(|e| e.job.is_some_and(|piece| piece.work)) {
            for (start, end) in self.roomy_gaps(day, skip, true) {
                let from = quarter_up(start.max(piece.start));
                let to = quarter_down(end.min(piece.end));
                if to - from >= 15 {
                    gaps.push((from, to));
                }
            }
        }
        gaps
    }

    /// When a task is wanted: its deadline, or the end of its horizon's day.
    fn wanted(&self, task: &Task) -> i32 {
        task.due.map_or_else(|| abs(task.horizon.days(), self.window().1), |(day, minute)| abs(day, minute))
    }

    /// The load: the work with a deadline or a horizon against the time there
    /// is for it, and the lightest even pace that still meets every deadline.
    pub fn load(&self) -> Load {
        let none = |_: u64| false;
        let days = self.days();
        let now = abs(0, self.now);
        let night = abs(1, self.window().1);
        // The part of a block that is still to come.
        let ahead = |block: &Block| {
            if block.done || block.day < 0 {
                0
            } else {
                (block.end - block.start.max(if block.day == 0 { self.now } else { 0 })).max(0)
            }
        };
        let mut load = Load::default();

        // Job tasks first use the job's own hours, the soonest due first; only
        // what does not fit there is load.
        let mut job_gaps: HashMap<i32, Vec<Span>> = HashMap::new();
        let mut used: HashMap<i32, i32> = HashMap::new();
        let mut in_job: HashMap<u64, i32> = HashMap::new();
        let mut job_tasks: Vec<&Task> = self.tasks.iter().filter(|task| task.estimate.is_some() && task.job).collect();
        job_tasks.sort_by_key(|task| (self.wanted(task), -task.weight()));
        for task in job_tasks {
            let due = self.wanted(task);
            let mut need = self.left(task);
            for day in 0..days {
                if abs(day, 0) >= due || need < 15 {
                    break;
                }
                let gaps = job_gaps.entry(day).or_insert_with(|| self.job_gaps(day, &none));
                let taken = used.entry(day).or_insert(0);
                let take = job_take(need, job_share(gaps, due - abs(day, 0)) - *taken);
                if take >= need.min(30) {
                    *taken += take;
                    need -= take;
                    *in_job.entry(task.id).or_insert(0) += take;
                }
            }
        }

        // The rest, by when it is due.
        struct Work {
            job: Job,
            /// Open and planned but not yet done.
            rest: i32,
        }
        let mut work: Vec<Work> = Vec::new();
        let mut open = 0;
        for task in &self.tasks {
            let due = match (task.due, task.horizon) {
                (None, Horizon::Whenever) => None,
                _ => Some(self.wanted(task)),
            };
            let overdue = task.due.is_some() && due.is_some_and(|due| due <= now);
            if task.estimate.is_none() {
                load.without_estimate += usize::from(due.is_some());
                continue;
            }
            let blocks: Vec<&Block> = self.blocks.iter().filter(|block| block.task == task.id && block.gone.is_none()).collect();
            let need = self.left(task) - in_job.get(&task.id).copied().unwrap_or(0);
            let coming: i32 = blocks.iter().map(|block| ahead(block)).sum();
            if let (Some(_), Some(due), false) = (task.due, due, overdue) {
                // A block after the deadline does not help to meet it.
                let late: i32 = blocks.iter().filter(|block| abs(block.day, block.end) > due).map(|block| ahead(block)).sum();
                if late > 0 {
                    load.late.push((task.id, late));
                    load.at_risk.push(task.id);
                    open += late;
                }
            }
            let Some(due) = due else {
                load.floating += need;
                continue;
            };
            if due >= abs(days, 0) {
                load.later += need;
                continue;
            }
            if overdue {
                load.overdue += need;
            }
            if need + coming <= 0 {
                continue;
            }
            work.push(Work { job: Job { task: task.id, open: need, due: if overdue { night } else { due }, overdue }, rest: need + coming });
            open += need;
        }
        work.sort_by_key(|work| work.job.due);
        load.jobs = work.iter().map(|work| work.job).filter(|job| job.open > 0).collect();
        let counted: std::collections::HashSet<u64> = work.iter().map(|work| work.job.task).collect();

        // The capacity: free time alone, and free time with what is planned.
        let mut free_spans: Vec<Span> = Vec::new();
        let mut all_spans: Vec<(i32, i32, i32)> = Vec::new();
        let mut placed_counted = vec![0; days as usize];
        for day in 0..days {
            let limit = self.day_limit(day);
            let total = self.day_load(day, &none);
            let mut room = (limit - total).max(0);
            let mut of = DayLoad { over: self.day_type(day) != DayType::Off && total > limit, ..DayLoad::default() };
            for (start, end) in self.gaps(day, &none, false) {
                let part = (end - start).min(room);
                if part <= 0 {
                    break;
                }
                free_spans.push((abs(day, start), abs(day, start + part)));
                all_spans.push((abs(day, start), abs(day, start + part), day));
                of.free += part;
                room -= part;
            }
            for block in self.blocks_on(day) {
                let part = ahead(block);
                if part == 0 {
                    continue;
                }
                of.placed += part;
                if counted.contains(&block.task) {
                    placed_counted[day as usize] += part;
                    all_spans.push((abs(day, block.end - part), abs(day, block.end), day));
                }
            }
            load.days.push(of);
        }

        // Whether what has no place yet still fits before each deadline.
        let until = |due: i32| free_spans.iter().map(|(start, end)| (end.min(&due) - start).max(0)).sum::<i32>();
        let mut sum = 0;
        for (at, job) in load.jobs.iter().enumerate() {
            sum += job.open;
            if load.jobs.get(at + 1).is_some_and(|next| next.due == job.due) {
                continue;
            }
            let gap = sum - until(job.due);
            if gap < 15 {
                continue;
            }
            if load.miss.is_none() {
                load.miss = Some(job.due);
                load.at_risk.extend(load.jobs.iter().filter(|other| other.due == job.due).map(|other| other.task));
            }
            load.short = load.short.max(gap);
        }

        // The steady pace, from all the work that is left, planned or not,
        // against all the time, so that placing a block does not move it: the
        // upper hull of the work due by a time over the time there is until
        // then.
        let capacity = |due: i32| all_spans.iter().map(|(start, end, _)| (end.min(&due) - start).max(0)).sum::<i32>();
        let mut points = vec![(now, 0, 0)];
        let mut sum = 0;
        for (at, one) in work.iter().enumerate() {
            sum += one.rest;
            if work.get(at + 1).is_none_or(|next| next.job.due != one.job.due) {
                points.push((one.job.due, capacity(one.job.due), sum));
            }
        }
        let mut stretches: Vec<(i32, i32, f64)> = Vec::new();
        let (mut at, mut got) = (0, 0.0);
        while at + 1 < points.len() {
            let (mut best, mut steepest) = (at + 1, -1.0);
            for later in at + 1..points.len() {
                let across = f64::from(points[later].1 - points[at].1);
                let up = f64::from(points[later].2) - got;
                let slope = if across > 0.0 { up / across } else if up > 0.0 { f64::INFINITY } else { 0.0 };
                if slope >= steepest {
                    steepest = slope;
                    best = later;
                }
            }
            stretches.push((points[at].0, points[best].0, steepest.clamp(0.0, 1.0)));
            // What cannot be done in time is carried on.
            got = if steepest > 1.0 { got + f64::from(points[best].1 - points[at].1) } else { f64::from(points[best].2) };
            at = best;
        }
        let last = points[points.len() - 1];
        if f64::from(last.2) - got >= 15.0 {
            stretches.push((last.0, i32::MAX, 1.0));
        }
        let mut target = vec![0.0; days as usize];
        for (start, end, day) in &all_spans {
            for (from, to, slope) in &stretches {
                let over = end.min(to) - start.max(from);
                if over > 0 {
                    target[*day as usize] += f64::from(over) * slope;
                }
            }
        }
        // Each day's share: the pace so far, less what is planned and what
        // earlier days were given, never more than the day or the work has.
        let (mut wanted, mut placed, mut given) = (0.0, 0, 0);
        for (day, of) in load.days.iter_mut().enumerate() {
            wanted += target[day];
            placed += placed_counted[day];
            let share = round((wanted - f64::from(placed) - f64::from(given)).max(0.0) / 15.0) * 15;
            of.pace = of.free.min(open).min(share);
            given += of.pace;
            open -= of.pace;
        }
        load.full_until = stretches.first().filter(|(_, to, slope)| *slope >= 0.97 && *to != i32::MAX).map(|(_, to, _)| *to);

        let mut week = |from: i32, to: i32| {
            let of = &load.days[from as usize..=to as usize];
            let (free, placed, pace) = (of.iter().map(|d| d.free).sum(), of.iter().map(|d| d.placed).sum(), of.iter().map(|d| d.pace).sum::<i32>());
            let (capacity, needs): (i32, i32) = (free + placed, placed + pace);
            load.weeks.push(WeekLoad { from, to, free, placed, pace, capacity, needs, full: capacity > 0 && f64::from(needs) >= f64::from(capacity) * 0.97 });
        };
        week(0, self.week_end());
        week(self.week_end() + 1, self.last_row());
        for ahead in 0..5 {
            week(self.last_row() + 1 + 7 * ahead, self.last_row() + 7 + 7 * ahead);
        }
        load
    }
}

pub mod edit;
pub mod feeds;
pub mod planner;
pub mod sorting;
pub mod typed;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The boards the prototype was asked about, with its answers (the
    /// handover's `planner/boards.json`): 31 small ones, each for a rule, and
    /// 60 random ones. Their week and everything on them is invented.
    pub(crate) fn boards() -> Vec<serde_json::Value> {
        serde_json::from_str(include_str!("plan/boards.json")).unwrap()
    }

    fn int(value: &serde_json::Value) -> i32 {
        value.as_i64().unwrap() as i32
    }

    fn day_type(value: &serde_json::Value) -> DayType {
        match value.as_str().unwrap() {
            "office" => DayType::Office,
            "remote" => DayType::Remote,
            "free" => DayType::Free,
            "off" => DayType::Off,
            other => panic!("{other} is no kind of day"),
        }
    }

    /// A board of the file as a plan. Its tasks and blocks are named; here
    /// they are numbered in the file's order, from 1.
    pub(crate) fn plan_of(board: &serde_json::Value) -> Plan {
        let now = chrono::NaiveDateTime::parse_from_str(board["now"].as_str().unwrap(), "%Y-%m-%dT%H:%M").unwrap();
        let s = &board["settings"];
        let settings = Settings {
            window: (int(&s["window"][0]), int(&s["window"][1])),
            limit: int(&s["limit"]),
            breath: int(&s["breath"]),
            quiet: int(&s["quiet"]),
            night: Night { on: s["night"]["on"].as_bool().unwrap(), from: int(&s["night"]["from"]), to: int(&s["night"]["to"]) },
            week: std::array::from_fn(|i| day_type(&s["week"][i])),
            office: Office { leave: int(&s["office"]["leave"]), from: int(&s["office"]["from"]), to: int(&s["office"]["to"]), home: int(&s["office"]["home"]) },
            remote: Remote { from: int(&s["remote"]["from"]), len: int(&s["remote"]["len"]) },
        };
        let mut plan = Plan::new(now.date(), chrono::Timelike::hour(&now) as i32 * 60 + chrono::Timelike::minute(&now) as i32, settings);
        let calendar = |name: &str, work| Calendar { name: name.into(), letters: name[..2].to_uppercase(), colour: [0; 3], work };
        plan.calendars = vec![calendar("Mine", false), calendar("Work", true)];
        for (day, kind) in board["switched"].as_object().unwrap() {
            plan.switched.insert(day.parse().unwrap(), day_type(kind));
        }
        for (day, spans) in board["busy"].as_object().unwrap() {
            let day: i32 = day.parse().unwrap();
            for (n, span) in spans.as_array().unwrap().iter().enumerate() {
                let kind = span[2].as_str().unwrap();
                let mut event = Event::new(EventId::Feed((day as u64) << 8 | n as u64), day, int(&span[0]), int(&span[1]), kind, usize::from(kind == "w"));
                match kind {
                    "e" | "w" => {}
                    "r" => (event.routine, event.repeats) = (Some(Cadence::Daily), true),
                    "j" | "t" => event.job = Some(JobPiece { of: plan.day_type(day), work: kind == "j" }),
                    other => panic!("{other} takes no time"),
                }
                plan.events.push(event);
            }
        }
        // All-day events take no time, so `busy` does not have them.
        for (n, e) in board["events"].as_array().unwrap().iter().enumerate().filter(|(_, e)| e.get("all").is_some()) {
            let mut event = Event::new(EventId::Item(n as u64), int(&e["d"]), settings.window.0, settings.window.1, e["name"].as_str().unwrap(), 0);
            (event.all_day, event.days) = (true, e.get("days").map_or(1, int));
            plan.events.push(event);
        }
        for (n, t) in board["tasks"].as_array().unwrap().iter().enumerate() {
            let mut task = Task::new(n as u64 + 1, t["id"].as_str().unwrap());
            task.severity = t["sev"].as_u64().map(|sev| sev as u8);
            task.estimate = t["est"].as_i64().map(|est| est as i32);
            task.due = t.get("due").map(|due| (int(&due["d"]), int(&due["m"])));
            task.horizon = match t.get("horizon").and_then(|h| h.as_str()) {
                Some("days") => Horizon::Days,
                Some("week") => Horizon::Week,
                Some("whenever") => Horizon::Whenever,
                _ => Horizon::Month,
            };
            task.star = t.get("star").is_some_and(|star| star.as_bool().unwrap());
            task.job = t.get("job").is_some_and(|job| job.as_bool().unwrap());
            task.done = t.get("done").map_or(0, int);
            plan.tasks.push(task);
        }
        for (n, b) in board["blocks"].as_array().unwrap().iter().enumerate() {
            let task = plan.tasks.iter().find(|task| task.name == b["task"].as_str().unwrap()).unwrap().id;
            let mut block = Block::new(n as u64 + 1, task, int(&b["d"]), int(&b["s"]), int(&b["e"]));
            block.by_planner = b.get("by").is_some_and(|by| by == "planner");
            block.done = b.get("done").is_some_and(|done| done.as_bool().unwrap());
            plan.blocks.push(block);
        }
        plan.index();
        plan
    }

    /// Every board's days, evenings and limits, and its whole load, are what
    /// the prototype says: free time, the job's hours and the breathing room
    /// under them are therefore, too.
    #[test]
    fn every_board_has_the_prototypes_load() {
        let boards = boards();
        assert_eq!(boards.len(), 91);
        for board in &boards {
            let (id, plan) = (board["id"].as_str().unwrap(), plan_of(board));
            let days = int(&board["days"]);
            assert_eq!(plan.days(), days, "{id}: the days in view");
            let list = |name: &str| board[name].as_array().unwrap().iter().map(int).collect::<Vec<_>>();
            assert_eq!((0..days).map(|d| plan.day_type(d)).collect::<Vec<_>>(), board["dayType"].as_array().unwrap().iter().map(day_type).collect::<Vec<_>>(), "{id}: the days' kinds");
            assert_eq!((0..days).map(|d| plan.quiet_from(d)).collect::<Vec<_>>(), list("quietFrom"), "{id}: the quiet evenings");
            assert_eq!((0..days).map(|d| plan.day_limit(d)).collect::<Vec<_>>(), list("limitLeftByJob"), "{id}: the limits");
            let (load, expected) = (plan.load(), &board["load"]);
            let part = |name: &str| expected[name].as_array().unwrap().iter().map(int).collect::<Vec<_>>();
            assert_eq!(load.days.iter().map(|d| d.free).collect::<Vec<_>>(), part("free"), "{id}: free");
            assert_eq!(load.days.iter().map(|d| d.placed).collect::<Vec<_>>(), part("placed"), "{id}: placed");
            assert_eq!(load.days.iter().map(|d| d.pace).collect::<Vec<_>>(), part("pace"), "{id}: pace");
            let weeks: Vec<[i32; 3]> = expected["weeks"].as_array().unwrap().iter().map(|w| std::array::from_fn(|i| int(&w[i]))).collect();
            assert_eq!(load.weeks.iter().map(|w| [w.placed, w.pace, w.capacity]).collect::<Vec<_>>(), weeks, "{id}: weeks");
            assert_eq!((load.short, load.overdue), (int(&expected["short"]), int(&expected["overdue"])), "{id}: short, overdue");
            assert_eq!(load.miss, expected["miss"].as_i64().map(|miss| miss as i32), "{id}: the first miss");
        }
    }

    fn day_zero() -> NaiveDate {
        // A Friday.
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap()
    }

    fn plan() -> Plan {
        let mut plan = Plan::new(day_zero(), 793, Settings::default());
        plan.calendars = vec![
            Calendar { name: "Mine".into(), letters: "ME".into(), colour: [116, 180, 217], work: false },
            Calendar { name: "Work".into(), letters: "WK".into(), colour: [207, 188, 245], work: true },
        ];
        plan
    }

    /// The week runs to its Sunday, the rows to the next one, and the weeks
    /// after them are in view: from a Friday, 2, 9 and 45 days.
    #[test]
    fn the_days_in_view_end_with_a_week() {
        let plan = plan();
        assert_eq!((plan.weekday(0), plan.weekday(3), plan.weekday(-4), plan.weekday(-5)), (4, 0, 0, 6));
        assert_eq!((plan.week_end(), plan.last_row(), plan.days()), (2, 9, 45));
        assert_eq!(plan.date(14).to_string(), "2027-01-01");
        assert_eq!(plan.date(-18).to_string(), "2026-11-30");
    }

    /// Free time lies between what takes time, inside the window, today from
    /// the next five minutes; backdrops, all-day events and cancelled ones
    /// take none, and what runs on past midnight takes the next morning's.
    #[test]
    fn free_time_lies_between_what_takes_time() {
        let mut plan = plan();
        let mut show = Event::new(EventId::Item(1), 1, 500, 1200, "open day", 0);
        show.backdrop = true;
        let mut trip = Event::new(EventId::Item(2), 1, 480, 1440, "trip", 0);
        trip.all_day = true;
        trip.days = 3;
        let mut gone = Event::new(EventId::Item(3), 1, 900, 960, "cancelled", 0);
        gone.change = Some(Change::Cancelled);
        plan.events = vec![
            show,
            trip,
            gone,
            Event::new(EventId::Item(4), 1, 600, 660, "a", 0),
            Event::new(EventId::Item(5), 1, 660, 700, "touches it", 0),
            Event::new(EventId::Item(6), 1, 710, 720, "ten minutes later", 0),
            Event::new(EventId::Item(7), 0, 1380, 1500, "past midnight", 0),
        ];
        plan.blocks = vec![Block::new(9, 1, 1, 780, 840)];
        plan.index();
        let none = |_: u64| false;
        assert_eq!(plan.busy(1, &none, false), [(0, 60), (600, 700), (710, 720), (780, 840)]);
        assert_eq!(plan.gaps(1, &none, false), [(480, 600), (720, 780), (840, 1440)], "ten minutes are no stretch");
        assert_eq!(plan.gaps(1, &|id| id == 9, false), [(480, 600), (720, 1440)]);
        assert_eq!(plan.roomy_gaps(1, &none, false), [(480, 590), (730, 770), (850, 1440)]);
        assert_eq!(plan.gaps(0, &none, false), [(795, 1380)], "from the next five minutes");
        assert_eq!(plan.events_on(3).count(), 1, "the trip's third day");
        assert_eq!(plan.events_on(4).count(), 0);
        assert_eq!(plan.items_on(1), 7);
    }

    /// The job's hours come from the kind of day; they and a work calendar's
    /// meetings count against the limit, overlaps once; a job task's block in
    /// them costs the day nothing.
    #[test]
    fn the_job_counts_against_the_limit_once() {
        let mut plan = plan();
        assert_eq!(plan.day_type(3), DayType::Free, "no job on any day, unless it is said");
        plan.switched.insert(3, DayType::Office);
        plan.switched.insert(4, DayType::Off);
        plan.add_job_hours(0..5, 1);
        plan.events.push(Event::new(EventId::Item(1), 3, 900, 1020, "meeting", 1));
        let mut task = Task::new(5, "job task");
        task.job = true;
        plan.tasks = vec![task, Task::new(6, "own task")];
        plan.blocks = vec![Block::new(1, 5, 3, 930, 990), Block::new(2, 6, 3, 1080, 1110)];
        plan.index();
        assert_eq!(plan.timed(3).filter(|e| e.job.is_some()).count(), 3, "there, the office, and back");
        assert_eq!(plan.job_minutes(3), 420, "ten to four, and the meeting until five");
        assert_eq!(plan.day_limit(3), 0);
        assert_eq!((plan.day_limit(1), plan.day_limit(4)), (420, 0));
        assert_eq!(plan.block_load(&plan.blocks[0]), 30, "half of it lies in the office's hours");
        assert_eq!(plan.day_load(3, &|_| false), 60);
        assert!(plan.overlapped(&plan.blocks[0]), "by the meeting and the way home");
        assert!(!plan.overlapped(&plan.blocks[1]));
    }

    /// The evening is quiet for three hours before the night off, which is a
    /// routine that runs into the night, or the hour Night starts.
    #[test]
    fn the_quiet_evening_ends_at_bedtime() {
        let mut plan = plan();
        assert_eq!((plan.bedtime(1), plan.quiet_from(1)), (1320, 1140));
        let mut off = Event::new(EventId::Item(1), 1, 1260, 1440, "Off", 0);
        off.routine = Some(Cadence::Daily);
        off.repeats = true;
        plan.events = vec![off];
        plan.index();
        assert_eq!((plan.bedtime(1), plan.quiet_from(1)), (1260, 1080));
        plan.settings.quiet = 0;
        assert_eq!(plan.quiet_from(1), 1440);
    }
}

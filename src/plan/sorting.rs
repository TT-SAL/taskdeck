//! What the subscribed calendars' entries become (DOCUMENTATION.md §14.19,
//! §23.1). What was decided of them on this desktop is plain data
//! ([`Sorting`]); from that and the entries [`Plan::sort_out`] makes the events
//! on the board, the deadlines nobody has made a task yet, and the inbox. So a
//! decision is taken back by putting the former data in its place, and the
//! next fetch changes nothing that was decided.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::edit::Edit;
use super::feeds::{Named, is_due, named, opens, shape};
use super::{Arrival, Change, DAY, Event, EventId, Plan, Task, abs};
use crate::subscriptions::LONG_EVENT_MINUTES;

/// An event of a calendar as its file names it. What was decided and marked is
/// kept by this, for a calendar hands out nothing that would hold longer.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FeedEvent {
    pub calendar: u64,
    pub title: String,
    pub day: NaiveDate,
    pub start: i32,
    /// Which one it is of those that are called the same and begin together:
    /// a calendar that is published without its names has many a "Busy", and a
    /// course site an "Assignment 1" for each course.
    #[serde(default, skip_serializing_if = "is_first")]
    pub nth: u32,
}

fn is_first(nth: &u32) -> bool {
    *nth == 0
}

/// What this desktop has marked on an event of a calendar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfEvent {
    /// A landmark or not, where the user has said so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star: Option<bool>,
    /// Whether it is a backdrop, likewise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<bool>,
    #[serde(skip_serializing_if = "is_off")]
    pub hidden: bool,
}

fn is_off(mark: &bool) -> bool {
    !mark
}

/// An entry of a subscribed calendar, whole again where a reader had cut it at
/// midnight.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: u64,
    pub by: FeedEvent,
    /// Its calendar, as an index into `Plan::calendars`.
    pub calendar: usize,
    pub day: i32,
    pub start: i32,
    pub end: i32,
    pub all_day: bool,
    /// How many days an all-day entry goes on.
    pub days: i32,
    /// It frames the day and does not fill it: its calendar says that it takes
    /// no time, or it is very long.
    pub frames: bool,
    pub place: String,
    pub named: Named,
    pub marked: OfEvent,
    /// What there is to say of it when it waits, besides that it is new.
    pub note: Option<String>,
    /// It was still ahead when its calendar was first read here. A deadline
    /// that has passed since then goes on waiting; an event does not, for when
    /// it is over there is nothing left to decide.
    pub waited: bool,
    /// Its calendar no longer has it: this is what was remembered of it.
    pub gone: bool,
}

/// When an entry is: its day, and its start and end there. An all-day one has
/// the whole day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct When(pub NaiveDate, pub i32, pub i32);

/// What a calendar has changed of an entry that was sorted, until the user has
/// seen it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changed {
    /// The entry as it is now; a cancelled one as it was.
    #[serde(flatten)]
    pub entry: FeedEvent,
    pub end: i32,
    /// When it was before. Without that it was cancelled.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub was: Option<When>,
}

/// What a calendar's entries are used for until the user decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// They block time.
    #[default]
    Block,
    /// They do, and count as the job's.
    Work,
    /// Shown as a backdrop.
    Show,
    /// They become tasks: what has no hours of its own is a deadline.
    Task,
    /// The user's own entries, which nobody has to sort.
    Own,
}

impl Role {
    pub const ALL: [Role; 5] = [Role::Block, Role::Work, Role::Show, Role::Task, Role::Own];
}

/// What this desktop has settled about a calendar.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfCalendar {
    pub role: Role,
    /// Its two letters, where they are not the first of its name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub letters: String,
    /// Words in the names of events that are landmarks once they are accepted.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stars: String,
}

/// What an entry becomes when it is sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Becomes {
    /// An event that takes its time, or one that does not.
    Attend,
    Backdrop,
    /// An event, and the work it needs a task.
    Both,
    /// An item of the user's own: a task, or an event at the hours a deadline
    /// is about. Then it is on the board, and the entry is done with.
    Task,
    Event,
    Skip,
}

/// What is the same of a thing each time it comes: its calendar, its course,
/// and its name in that.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Series {
    pub calendar: u64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub code: Option<String>,
    pub name: String,
}

/// What a decision is about: one entry, or all of a series, also those yet to
/// come.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Which {
    One(FeedEvent),
    All(Series),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decided {
    #[serde(flatten)]
    pub which: Which,
    pub becomes: Becomes,
}

/// The kind of an entry: the same calendar, the same course, and the same name
/// with its numbers ignored.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Kind {
    pub calendar: u64,
    /// Of a deadline, not of an event.
    pub due: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub code: Option<String>,
    pub shape: String,
}

/// How an entry is decided, as far as it can be said for others like it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct How {
    pub becomes: Becomes,
    /// How long the work of a task takes, 0 for nobody knows; and how long
    /// before its deadline an event begins.
    #[serde(default)]
    pub estimate: i32,
    #[serde(default)]
    pub length: i32,
    /// The event is at the hours that the deadline's name says.
    #[serde(default)]
    pub own_hours: bool,
}

impl From<Becomes> for How {
    fn from(becomes: Becomes) -> How {
        How { becomes, estimate: 0, length: 0, own_hours: false }
    }
}

/// A decision that holds for a kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(flatten)]
    pub kind: Kind,
    /// Its name with "#" for the numbers.
    pub label: String,
    #[serde(flatten)]
    pub how: How,
    /// How many entries of the inbox it has handled.
    #[serde(default)]
    pub used: u32,
}

/// What this desktop has decided about the calendars and what is in them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sorting {
    pub calendars: BTreeMap<u64, OfCalendar>,
    /// The user's own short names of courses, by their codes.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    pub rules: Vec<Rule>,
    pub decided: Vec<Decided>,
}

/// More decisions about single entries than this are not kept; the oldest go.
/// Those about what is long over are forgotten before (`Marks::tidy`).
const DECIDED_MAX: usize = 20_000;

impl Series {
    /// What it is called as an event, or as a deadline.
    fn called(&self, due: bool) -> &str {
        is_due(&self.name).filter(|_| due).unwrap_or(&self.name)
    }

    /// The kind that it is one of, as an event or as a deadline.
    fn kind(&self, due: bool) -> Kind {
        Kind { calendar: self.calendar, due, code: self.code.clone(), shape: shape(self.called(due)) }
    }
}

impl Sorting {
    /// Whether something holds for all of a series: a decision, or a rule.
    pub fn knows_all(&self, series: &Series) -> bool {
        self.decided.iter().any(|decided| decided.which == Which::All(series.clone())) || [false, true].into_iter().any(|due| self.rule(&series.kind(due)).is_some())
    }

    /// A series is called otherwise now: what holds for all of it goes along. A
    /// rule may hold for others of its kind, too, and stays there as well.
    pub fn rename(&mut self, old: &Series, new: &Series) {
        let of = |series: &Series| self.decided.iter().position(|decided| decided.which == Which::All(series.clone()));
        if let (Some(at), None) = (of(old), of(new)) {
            self.decided[at].which = Which::All(new.clone());
        }
        for due in [false, true] {
            if let (Some(rule), None) = (self.rule(&old.kind(due)).cloned(), self.rule(&new.kind(due))) {
                // "Course · Kind": what is called otherwise stands at the end.
                let (from, to) = (numbers_out(old.called(due)), numbers_out(new.called(due)));
                let label = rule.label.strip_suffix(&from).map_or_else(|| to.clone(), |course| format!("{course}{to}"));
                self.rules.push(Rule { kind: new.kind(due), label, used: 0, ..rule });
            }
        }
    }

    /// Of an entry that stands for another one from now on nobody is asked
    /// again.
    pub fn stand_in(&mut self, event: &FeedEvent, becomes: Becomes) {
        let which = Which::One(event.clone());
        if !self.decided.iter().any(|decided| decided.which == which) {
            self.decided.push(Decided { which, becomes });
        }
    }

    pub fn role(&self, calendar: u64) -> Role {
        self.calendars.get(&calendar).map(|of| of.role).unwrap_or_default()
    }

    /// Notes what was decided, in place of what was decided before.
    pub fn decide(&mut self, which: Which, becomes: Becomes) {
        self.decided.retain(|decided| decided.which != which);
        self.decided.push(Decided { which, becomes });
        let mut more = self.decided.len().saturating_sub(DECIDED_MAX);
        if more > 0 {
            self.decided.retain(|decided| {
                let goes = more > 0 && matches!(decided.which, Which::One(_));
                more -= usize::from(goes);
                !goes
            });
        }
    }

    /// This with what is different in `to` than in `from`: what was decided
    /// otherwise meanwhile, by a rule or by a calendar that moved something,
    /// stays. `None` where that is about the same.
    pub fn with(&self, from: &Sorting, to: &Sorting) -> Option<Sorting> {
        /// `mine` with what `from` and `to` have not in common.
        fn map<K: Ord + Clone, V: PartialEq + Clone>(mine: &mut BTreeMap<K, V>, from: &BTreeMap<K, V>, to: &BTreeMap<K, V>) -> bool {
            let keys: std::collections::BTreeSet<&K> = from.keys().chain(to.keys()).collect();
            keys.into_iter().filter(|key| from.get(key) != to.get(key)).all(|key| {
                let same = mine.get(key) == from.get(key);
                match to.get(key) {
                    Some(value) => drop(mine.insert(key.clone(), value.clone())),
                    None => drop(mine.remove(key)),
                }
                same
            })
        }
        /// The same for a list, whose entries are known by `key`.
        fn list<T: PartialEq + Clone, K: std::hash::Hash + Eq>(mine: &mut Vec<T>, from: &[T], to: &[T], key: impl Fn(&T) -> K, same: impl Fn(&T, &T) -> bool) -> bool {
            let (before, after): (HashMap<K, &T>, HashMap<K, &T>) = (from.iter().map(|one| (key(one), one)).collect(), to.iter().map(|one| (key(one), one)).collect());
            let mut holds = true;
            for one in from.iter().filter(|one| after.get(&key(one)).is_none_or(|now| !same(now, one))) {
                let at = mine.iter().position(|other| key(other) == key(one));
                holds &= at.is_some_and(|at| same(&mine[at], one));
                match (at, after.get(&key(one))) {
                    (Some(at), Some(now)) => mine[at] = (*now).clone(),
                    (Some(at), None) => drop(mine.remove(at)),
                    (None, _) => {}
                }
            }
            for one in to.iter().filter(|one| !before.contains_key(&key(one))) {
                holds &= !mine.iter().any(|other| key(other) == key(one));
                mine.push(one.clone());
            }
            holds
        }
        let mut now = self.clone();
        let holds = map(&mut now.calendars, &from.calendars, &to.calendars)
            && map(&mut now.names, &from.names, &to.names)
            // How often a rule was used is no other rule.
            && list(&mut now.rules, &from.rules, &to.rules, |rule| rule.kind.clone(), |a, b| (a.how, &a.label) == (b.how, &b.label))
            && list(&mut now.decided, &from.decided, &to.decided, |decided| decided.which.clone(), PartialEq::eq);
        holds.then_some(now)
    }

    pub fn rule(&self, kind: &Kind) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.kind == *kind)
    }

    /// This with nothing skipped any more, neither by itself nor by a rule.
    /// `None` where nothing is.
    pub fn unskipped(&self) -> Option<Sorting> {
        let mut to = self.clone();
        to.decided.retain(|decided| decided.becomes != Becomes::Skip);
        to.rules.retain(|rule| rule.how.becomes != Becomes::Skip);
        (to != *self).then_some(to)
    }
}

/// What was decided, by what it was decided about.
pub struct Decisions<'a>(HashMap<&'a Which, Becomes>);

impl<'a> Decisions<'a> {
    pub fn of(sorting: &'a Sorting) -> Decisions<'a> {
        Decisions(sorting.decided.iter().map(|decided| (&decided.which, decided.becomes)).collect())
    }

    /// Of one entry for it alone.
    pub fn alone(&self, by: &FeedEvent) -> Option<Becomes> {
        self.0.get(&Which::One(by.clone())).copied()
    }

    /// Of one entry: for it alone, or for its series.
    pub fn about(&self, entry: &Entry) -> Option<Becomes> {
        self.alone(&entry.by).or_else(|| self.0.get(&Which::All(entry.series())).copied())
    }
}

/// Something in the inbox.
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    pub of: Waits,
    /// What it is called, and its kind.
    pub title: String,
    pub kind: Kind,
    /// What there is to say of it, besides that it is new.
    pub note: Option<String>,
    /// From when on a deadline's work can be done, where that is to come.
    pub opens: Option<(i32, i32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Waits {
    /// Events of one name in one calendar that are new, from the first on.
    Events(Vec<EventId>),
    /// A deadline that nobody has made a task yet.
    Due(EventId),
    /// Entries that were sorted, and that their calendar has changed since, all
    /// in the same way.
    Changed(Vec<EventId>),
}

impl Waiting {
    /// A deadline, not an event.
    pub fn is_due(&self) -> bool {
        matches!(self.of, Waits::Due(_))
    }

    /// A change of its calendar, and nothing that is new.
    pub fn is_change(&self) -> bool {
        matches!(self.of, Waits::Changed(_))
    }

    /// The entries it is about.
    pub fn entries(&self) -> &[EventId] {
        match &self.of {
            Waits::Events(ids) | Waits::Changed(ids) => ids,
            Waits::Due(id) => std::slice::from_ref(id),
        }
    }

    /// The first of them.
    pub fn first(&self) -> EventId {
        self.entries()[0]
    }
}

/// What an entry is by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    Event,
    Due,
    /// The moment from which something can be done.
    Opens,
}

/// A reader gives an entry without a length this many minutes.
const MOMENT: i32 = 15;

impl Entry {
    /// What an entry is known by on the screen.
    pub fn id_of(by: &FeedEvent, all_day: bool) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        (by.calendar, &by.title, by.day, by.start, all_day).hash(&mut hasher);
        if by.nth > 0 {
            by.nth.hash(&mut hasher);
        }
        hasher.finish()
    }

    /// One that its calendar no longer has, from what was remembered: its name
    /// and when it was, `day` days from today. `calendar` is its place in the
    /// plan's.
    pub fn remembered(by: FeedEvent, end: i32, calendar: usize, day: i32) -> Entry {
        let all_day = (by.start, end) == (0, DAY);
        Entry {
            id: Entry::id_of(&by, all_day),
            calendar,
            day,
            start: by.start,
            end,
            all_day,
            days: 1,
            frames: !all_day && end - by.start >= LONG_EVENT_MINUTES,
            place: String::new(),
            named: named(&by.title, ""),
            marked: OfEvent::default(),
            note: None,
            waited: false,
            gone: true,
            by,
        }
    }

    pub fn when(&self) -> When {
        if self.all_day { When(self.by.day, 0, DAY) } else { When(self.by.day, self.start, self.end) }
    }

    fn is(&self, role: Role) -> Is {
        let what = self.named.what();
        let moment = !self.all_day && self.end - self.start <= MOMENT;
        // One at the very end of a day is no event that lasts into the next.
        let at_midnight = moment && self.start >= DAY - MOMENT;
        match role {
            Role::Own => Is::Event,
            _ if moment && opens(what).is_some() => Is::Opens,
            _ if at_midnight || moment && is_due(what).is_some() => Is::Due,
            Role::Task if moment || self.all_day && self.days == 1 => Is::Due,
            _ => Is::Event,
        }
    }

    /// In a calendar that is used for this it is a deadline, and no event.
    pub fn is_deadline(&self, role: Role) -> bool {
        self.is(role) == Is::Due
    }

    /// When it is due, as a day and a minute of that.
    pub fn due(&self) -> (i32, i32) {
        (self.day, if self.all_day || self.start == DAY - 1 { DAY } else { self.start })
    }

    /// Whether it frames the day and does not fill it, where the user has not
    /// said otherwise.
    pub fn is_frame(&self) -> bool {
        self.marked.backdrop.unwrap_or(self.frames)
    }

    /// When the work for it is due: when it starts, but a backdrop's when it is
    /// over.
    pub fn work_due(&self) -> (i32, i32) {
        (self.day, if self.is_frame() { self.end.min(DAY - 1) } else { self.start })
    }

    pub fn is_over(&self, now: i32) -> bool {
        if self.all_day { self.day + self.days <= 0 } else { abs(self.day, self.end) <= now }
    }

    pub fn series(&self) -> Series {
        Series { calendar: self.by.calendar, code: self.named.code.clone(), name: self.named.what().into() }
    }
}

/// What courses are called.
struct Titles<'a> {
    sorting: &'a Sorting,
    /// The first name that stands beside a code; first those of a timetable,
    /// for a course site writes them shorter.
    found: HashMap<&'a str, &'a str>,
}

impl<'a> Titles<'a> {
    fn of(entries: &'a [Entry], sorting: &'a Sorting) -> Titles<'a> {
        let mut found = HashMap::new();
        let lasts = |entry: &&Entry| entry.end - entry.start > MOMENT;
        for named in entries.iter().filter(lasts).chain(entries.iter().filter(|entry| !lasts(entry))).map(|entry| &entry.named) {
            if let Some(code) = named.code.as_deref().filter(|code| *code != named.course) {
                found.entry(code).or_insert(named.course.as_str());
            }
        }
        Titles { sorting, found }
    }

    fn course(&self, named: &'a Named) -> &'a str {
        let Some(code) = named.code.as_deref() else { return &named.course };
        self.sorting.names.get(code).map(String::as_str).or_else(|| self.found.get(code).copied()).unwrap_or(&named.course)
    }

    /// "Course · Kind"; a deadline is "Course: what is due".
    fn title(&self, named: &'a Named, due: bool) -> String {
        let (course, what) = (self.course(named), named.what());
        let what = if due { is_due(what).unwrap_or(what) } else { what };
        match (named.kind.is_empty(), due) {
            (true, true) => what.into(),
            (true, false) => course.into(),
            (false, true) => format!("{course}: {what}"),
            (false, false) => format!("{course} · {what}"),
        }
    }
}

/// Whether a name has one of the words that make a landmark.
fn has_word(words: &str, title: &str) -> bool {
    let title = title.to_lowercase();
    words.to_lowercase().split([',', ' ']).any(|word| !word.is_empty() && title.contains(word))
}

/// What changes have to have in common to be one thing to look at: the kind of
/// the entry, and by how much it was moved, or its name where it is gone.
type Alike = (Kind, Result<(i64, i32, i32), Series>);

impl Plan {
    /// Makes of the calendars' entries what was decided of them: events,
    /// deadlines that wait, and the inbox. First in that is what a calendar has
    /// changed.
    pub fn sort_out(&mut self) {
        let (entries, sorting) = (self.entries.clone(), self.sorting.clone());
        let ids: Rc<HashMap<u64, usize>> = Rc::new(entries.iter().enumerate().map(|(at, entry)| (entry.id, at)).collect());
        self.entry_at = ids.clone();
        let theirs = |id: EventId| matches!(id, EventId::Feed(id) if ids.contains_key(&id));
        self.events.retain(|event| !theirs(event.id));
        self.arrivals.retain(|arrival| !theirs(arrival.id));
        self.inbox.clear();

        let titles = Titles::of(&entries, &sorting);
        let decided = Decisions::of(&sorting);
        let now = abs(0, self.now);
        let role = |entry: &Entry| sorting.role(entry.by.calendar);
        let becomes_of: Vec<Option<Becomes>> = entries.iter().map(|entry| decided.about(entry)).collect();
        let what_opens = |entry: &Entry| opens(entry.named.what()).map(|what| (entry.named.code.clone(), what.to_string()));
        let what_is_due = |entry: &Entry| (entry.named.code.clone(), is_due(entry.named.what()).unwrap_or(entry.named.what()).to_string());
        let opening: HashMap<(Option<String>, String), (i32, i32)> =
            entries.iter().filter(|entry| entry.is(role(entry)) == Is::Opens).filter_map(|entry| Some((what_opens(entry)?, (entry.day, entry.start)))).collect();
        // Something that opens is only said of what closes again. Where nothing
        // does, it is an event like any other; but not in a calendar of tasks,
        // for there is nothing to be done by then.
        let closing: HashSet<(Option<String>, String)> = if opening.is_empty() { HashSet::new() } else { entries.iter().filter(|entry| entry.is(role(entry)) == Is::Due).map(what_is_due).collect() };
        let kind_of = |entry: &Entry| match entry.is(role(entry)) {
            Is::Opens if role(entry) != Role::Task && what_opens(entry).is_none_or(|what| !closing.contains(&what)) => Is::Event,
            is => is,
        };

        // The same session from two calendars, or once for each of its rooms,
        // is one: by its course, day and start. Which of them was decided about
        // stands for it, whichever calendar comes first; and a deadline that
        // two calendars have is one, too.
        let session_of = |entry: &Entry| match &entry.named.code {
            Some(code) => (code.clone(), entry.day, entry.start, 0),
            None => (entry.named.course.clone(), entry.day, entry.start, entry.end),
        };
        let deadline_of = |entry: &Entry| (what_is_due(entry), entry.due());
        // Two courses may each have an "Assignment 1" at the last minute of a
        // day. So the first of them in one calendar is the first in another, and
        // the second the second.
        let mut before: HashMap<_, usize> = HashMap::new();
        let deadlines_of: HashMap<u64, _> = entries
            .iter()
            .filter(|entry| kind_of(entry) == Is::Due && !entry.gone && !entry.marked.hidden)
            .map(|entry| {
                let of = deadline_of(entry);
                let nth = before.entry((entry.by.calendar, of.clone())).or_default();
                *nth += 1;
                (entry.id, (of, *nth))
            })
            .collect();
        let (mut settled, mut settled_due) = (HashMap::new(), HashSet::new());
        for (entry, becomes) in entries.iter().zip(&becomes_of).filter_map(|(entry, becomes)| Some((entry, (*becomes)?))).filter(|(entry, _)| !entry.gone) {
            match kind_of(entry) {
                Is::Event => drop(settled.entry(session_of(entry)).or_insert((entry.id, becomes))),
                Is::Due => settled_due.extend(deadlines_of.get(&entry.id)),
                Is::Opens => {}
            }
        }
        let mut sessions: HashMap<(String, i32, i32, i32), (Option<usize>, &Entry)> = HashMap::new();
        let mut deadlines = HashSet::new();
        // Of something that comes again and again, and becomes a task each time,
        // only the dates in view are made tasks; the rest follow in their time.
        let each_a_task: HashSet<&Kind> = sorting.rules.iter().filter(|rule| matches!(rule.how.becomes, Becomes::Task | Becomes::Event)).map(|rule| &rule.kind).collect();
        let mut came: HashSet<Series> = HashSet::new();
        // A series keeps its place in the inbox when the first of it is sorted
        // alone, so that the rest is still at hand.
        let mut series: HashMap<Series, usize> = HashMap::new();
        let mut begins: HashMap<Series, (i32, i32)> = HashMap::new();
        // What was moved in the same way is one thing to look at, and so are
        // those of one name that are gone.
        let changed: HashMap<FeedEvent, Option<When>> = self.changes.iter().map(|changed| (changed.entry.clone(), changed.was)).collect();
        let mut news: Vec<(Alike, Waiting)> = Vec::new();
        let mut note = |entry: &Entry, due: bool, was: Option<When>, title: String| {
            let by = was.map(|When(day, start, end)| ((entry.by.day - day).num_days(), entry.by.start - start, entry.when().2 - end));
            let key = (Self::kind(entry, due), by.ok_or_else(|| entry.series()));
            let id = EventId::Feed(entry.id);
            match news.iter_mut().find(|(other, _)| *other == key) {
                Some((_, Waiting { of: Waits::Changed(ids), .. })) => ids.push(id),
                _ => news.push((key.clone(), Waiting { of: Waits::Changed(vec![id]), title, kind: key.0, note: None, opens: None })),
            }
        };
        // What is gone comes last: where another calendar still has it, nothing
        // was cancelled.
        let there = |gone: bool| entries.iter().zip(&becomes_of).filter(move |(entry, _)| entry.gone == gone && !entry.marked.hidden);
        for (entry, becomes) in there(false).chain(there(true)) {
            let becomes = *becomes;
            let change = changed.get(&entry.by).copied().filter(|was| was.is_some() || entry.gone);
            if entry.gone && change.is_none() {
                // That has been seen.
                continue;
            }
            let (id, role) = (EventId::Feed(entry.id), role(entry));
            let is = kind_of(entry);
            if is == Is::Opens {
                continue;
            }
            if !each_a_task.is_empty() && each_a_task.contains(&Self::kind(entry, is == Is::Due)) && !came.insert(entry.series()) && becomes.is_none() && entry.day >= self.days() {
                continue;
            }
            let title = titles.title(&entry.named, is == Is::Due);
            let over = entry.is_over(now);
            if let (Some(was), Some(Becomes::Task | Becomes::Event)) = (change, becomes) {
                // What was made of it is the user's, and is there or not.
                let task = self.tasks.iter().find(|task| task.made_of == Some(id)).map(|task| task.name.clone());
                if let Some(name) = task.or_else(|| self.events.iter().find(|event| event.made_of == Some(id)).map(|event| event.title.clone())) {
                    note(entry, true, was, name);
                }
            }
            if is == Is::Due {
                let due = entry.due();
                let of = deadlines_of.get(&entry.id);
                if of.is_none_or(|of| becomes.is_none() && settled_due.contains(of) || !deadlines.insert(of)) {
                    continue;
                }
                if becomes.is_none() && (entry.waited || abs(due.0, due.1) > now) {
                    let what = entry.named.what();
                    let opens = opening.get(&(entry.named.code.clone(), is_due(what).unwrap_or(what).to_string())).copied();
                    self.arrivals.push(Arrival { id, title: title.clone(), calendar: entry.calendar, due });
                    let opens = opens.filter(|(day, minute)| abs(*day, *minute) > now);
                    self.inbox.push(Waiting { of: Waits::Due(id), title, kind: Self::kind(entry, true), note: entry.note.clone(), opens });
                }
                continue;
            }
            let session = session_of(entry);
            // What is in the user's own calendar stays there, also when the same
            // is skipped in another one.
            let own = role == Role::Own;
            let off = |becomes: Becomes| matches!(becomes, Becomes::Skip | Becomes::Task | Becomes::Event);
            if becomes.is_none() && settled.get(&session).is_some_and(|(other, becomes)| *other != entry.id && !(own && off(*becomes))) {
                continue;
            }
            // A lecture that is gone is not the exercise that is in its place.
            let another = |other: &Entry| entry.gone && other.by.calendar == entry.by.calendar && other.named.what() != entry.named.what();
            if let Some((there, _)) = sessions.get(&session).filter(|(there, other)| !another(other) && (there.is_some() || !own)) {
                // Its room may be another one.
                if let Some(event) = there.map(|at| &mut self.events[at]).filter(|event| !event.place.contains(&entry.place)) {
                    event.place = if event.place.is_empty() { entry.place.clone() } else { format!("{} / {}", event.place, entry.place) };
                }
                continue;
            }
            if !over {
                begins.entry(entry.series()).or_insert((entry.day, entry.start));
            }
            sessions.insert(session.clone(), (None, entry));
            if becomes.is_some_and(off) {
                continue;
            }
            let change = change.filter(|_| becomes.is_some());
            if let Some(was) = change {
                note(entry, false, was, title.clone());
            } else if entry.gone {
                continue;
            }
            // What lasts whole days takes no time in any case: there is nothing
            // to decide.
            let waits = becomes.is_none() && !over && role != Role::Own && !entry.all_day;
            if waits {
                let at = *series.entry(entry.series()).or_insert_with(|| {
                    self.inbox.push(Waiting { of: Waits::Events(Vec::new()), title: title.clone(), kind: Self::kind(entry, false), note: entry.note.clone(), opens: None });
                    self.inbox.len() - 1
                });
                if let Waits::Events(ids) = &mut self.inbox[at].of {
                    ids.push(id);
                }
            }
            let by_itself = match becomes {
                Some(Becomes::Attend) => false,
                Some(Becomes::Backdrop) => true,
                None if waits && role == Role::Show => true,
                _ => entry.frames,
            };
            let words = sorting.calendars.get(&entry.by.calendar).map_or("", |of| of.stars.as_str());
            let mut event = Event::new(id, entry.day, entry.start, entry.end, title, entry.calendar);
            event.star = entry.marked.star.unwrap_or(!waits && has_word(words, &event.title));
            event.backdrop = !entry.all_day && entry.marked.backdrop.unwrap_or(by_itself);
            (event.place, event.all_day, event.days, event.unsorted) = (entry.place.clone(), entry.all_day, entry.days, waits);
            event.change = change.map(|was| match was {
                Some(When(day, start, end)) => Change::Moved { day: i32::try_from((day - self.today).num_days()).unwrap_or(i32::MIN), start, end },
                None => Change::Cancelled,
            });
            sessions.insert(session, (Some(self.events.len()), entry));
            self.events.push(event);
        }
        self.inbox.sort_by_key(|waiting| {
            let entry = if let EventId::Feed(id) = waiting.first() { &entries[*ids.get(&id)?] } else { return None };
            Some(begins.get(&entry.series()).copied().filter(|_| !waiting.is_due()).unwrap_or((entry.day, entry.start)))
        });
        let mut news: Vec<Waiting> = news.into_iter().map(|(_, waiting)| waiting).collect();
        news.sort_by_key(|waiting| self.entry(waiting.first()).map(|entry| (entry.day, entry.start)));
        self.inbox.splice(0..0, news);
        self.index();
    }

    /// What its calendar has changed of an entry that was sorted, and nobody
    /// has seen yet.
    pub fn changed(&self, id: EventId) -> Option<&Changed> {
        let entry = self.entry(id)?;
        self.changes.iter().find(|changed| changed.entry == entry.by)
    }

    pub fn entry(&self, id: EventId) -> Option<&Entry> {
        let EventId::Feed(id) = id else { return None };
        self.entry_at.get(&id).and_then(|at| self.entries.get(*at))
    }

    /// The kind of an entry, of a deadline or of an event.
    fn kind(entry: &Entry, due: bool) -> Kind {
        let what = entry.named.what();
        Kind { calendar: entry.by.calendar, due, code: entry.named.code.clone(), shape: shape(if due { is_due(what).unwrap_or(what) } else { what }) }
    }

    /// How many more of its kind wait in the inbox.
    pub fn alike(&self, waiting: &Waiting) -> usize {
        self.inbox.iter().filter(|other| !other.is_change() && other.kind == waiting.kind).count().saturating_sub(1)
    }

    /// On how many of the days in view the series is that waits with an entry.
    pub fn dates_in_view(&self, id: EventId) -> usize {
        let waiting = self.inbox.iter().find(|waiting| !waiting.is_change() && waiting.entries().contains(&id));
        waiting.map_or(0, |waiting| waiting.entries().iter().filter(|id| self.entry(**id).is_some_and(|entry| entry.day < self.days())).count())
    }

    fn title(&self, entry: &Entry, due: bool) -> String {
        Titles::of(&self.entries, &self.sorting).title(&entry.named, due)
    }

    /// How many entries that are not over were skipped.
    pub fn skipped(&self) -> usize {
        let (decided, now) = (Decisions::of(&self.sorting), abs(0, self.now));
        self.entries.iter().filter(|entry| !entry.is_over(now) && decided.about(entry) == Some(Becomes::Skip)).count()
    }

    /// The day an entry of the inbox is on, and its minutes.
    pub fn when(&self, waiting: &Waiting) -> Option<(i32, i32, i32)> {
        let entry = self.entry(waiting.first())?;
        Some(if waiting.is_due() { (entry.due().0, entry.due().1, entry.due().1) } else { (entry.day, entry.start, entry.end) })
    }

    /// Notes in `sorting` that `waiting` becomes this, and gives the items that
    /// have to be made for it. `None` where it cannot: a deadline without
    /// hours in its name stays where it is.
    fn settle_waiting(&self, sorting: &mut Sorting, waiting: &Waiting, how: How) -> Option<Vec<Edit>> {
        let title = waiting.title.clone();
        let first = self.entry(waiting.first())?;
        let work = self.calendars.get(first.calendar).is_some_and(|calendar| calendar.work);
        let estimate = Some(how.estimate).filter(|minutes| *minutes > 0);
        let task = |name: String, due: (i32, i32)| Task { severity: Some(3), due: Some(due), estimate, job: work, ..Task::new(0, name) };
        let from = |entry: &Entry| Some(EventId::Feed(entry.id));
        let due = |entry: &Entry| entry.work_due();
        let made = |to: Task| Edit::Task { from: None, to: Some(to) };
        match (&waiting.of, how.becomes) {
            (Waits::Events(ids), Becomes::Task | Becomes::Event) => {
                let entries: Vec<&Entry> = ids.iter().filter_map(|id| self.entry(*id)).collect();
                entries.iter().for_each(|entry| sorting.decide(Which::One(entry.by.clone()), Becomes::Task));
                Some(entries.into_iter().map(|entry| made(Task { made_of: from(entry), ..task(title.clone(), due(entry)) })).collect())
            }
            (Waits::Events(ids), becomes) => {
                sorting.decide(self.which(waiting)?, becomes);
                if becomes != Becomes::Both {
                    // What was marked on one before gives way to what is said
                    // now.
                    let otherwise = |id: &&EventId| self.entry(**id).and_then(|entry| entry.marked.backdrop).is_some_and(|marked| marked != (becomes == Becomes::Backdrop));
                    return Some(ids.iter().filter(otherwise).filter(|_| becomes != Becomes::Skip).map(|id| Edit::Backdrop(*id, becomes == Becomes::Backdrop)).collect());
                }
                Some(vec![made(Task { prepares: Some(ids[0]), ..task(work_of(first, &title), due(first)) }), Edit::Star(ids[0], true)])
            }
            (Waits::Changed(_), _) => None,
            (Waits::Due(_), becomes) => {
                let (day, minute) = first.due();
                let edits = match becomes {
                    Becomes::Task => vec![made(Task { made_of: from(first), ..task(title, (day, minute)) })],
                    Becomes::Event => {
                        let (day, from, to) = if how.own_hours { self.hours_in(first)? } else { (day, (minute - if how.length > 0 { how.length } else { 60 }).max(0), minute) };
                        vec![Edit::Event { from: None, to: Some(Event { made_of: Some(waiting.first()), ..Event::new(EventId::Item(0), day, from, to, title, super::OWN) }) }]
                    }
                    _ => Vec::new(),
                };
                sorting.decide(Which::One(first.by.clone()), becomes);
                Some(edits)
            }
        }
    }

    /// What a decision about it is about: all of a series, or one alone.
    pub fn which(&self, waiting: &Waiting) -> Option<Which> {
        let entry = self.entry(waiting.first())?;
        Some(if waiting.entries().len() > 1 { Which::All(entry.series()) } else { Which::One(entry.by.clone()) })
    }

    /// The hours an event gets that is made of a deadline: those its name says,
    /// or the hour before it; and whether it was its name.
    pub fn hours_for(&self, entry: &Entry) -> ((i32, i32, i32), bool) {
        let (day, minute) = entry.due();
        self.hours_in(entry).map_or(((day, (minute - 60).max(0), minute), false), |hours| (hours, true))
    }

    /// The hours that a deadline's name says, if they are still to come.
    pub fn hours_in(&self, entry: &Entry) -> Option<(i32, i32, i32)> {
        let (date, from, to) = super::feeds::meets(entry.named.what(), self.date(entry.day))?;
        let day = i32::try_from((date - self.today).num_days()).ok()?;
        (day >= 0).then_some((day, from, to))
    }

    /// Decides one entry of the inbox. With `for_kind` this is remembered for
    /// all like it, and applied to those that wait now; how many those were
    /// comes back with the edits.
    pub fn sort(&self, waiting: &Waiting, how: How, for_kind: bool) -> (Vec<Edit>, usize) {
        let mut sorting = (*self.sorting).clone();
        let mut edits = self.settle_waiting(&mut sorting, waiting, how).unwrap_or_default();
        let more = match self.entry(waiting.first()).filter(|_| for_kind) {
            Some(entry) => self.remember(&mut sorting, entry, waiting.is_due(), how, &mut edits),
            None => 0,
        };
        // Last, so that nothing counts as sorted whose item the board refused.
        edits.push(self.sorted(sorting));
        (edits, more)
    }

    /// The edit that makes `sorting` what holds.
    pub fn sorted(&self, sorting: Sorting) -> Edit {
        Edit::Sorting { from: self.sorting.clone(), to: Rc::new(sorting) }
    }

    /// Remembers `how` for the kind of an entry and applies it to what of it
    /// waits, but for what `sorting` has decided already. Returns how many
    /// those were.
    pub fn remember(&self, sorting: &mut Sorting, entry: &Entry, due: bool, how: How, edits: &mut Vec<Edit>) -> usize {
        let kind = Self::kind(entry, due);
        match sorting.rules.iter_mut().find(|rule| rule.kind == kind) {
            Some(rule) => rule.how = how,
            None => sorting.rules.push(Rule { label: numbers_out(&self.title(entry, due)), kind: kind.clone(), how, used: 0 }),
        }
        let mut after = self.clone();
        after.sorting = Rc::new(sorting.clone());
        after.sort_out();
        let mut handled = 0;
        for waiting in after.inbox.iter().filter(|waiting| !waiting.is_change() && waiting.kind == kind) {
            if let Some(made) = after.settle_waiting(sorting, waiting, how) {
                edits.extend(made);
                handled += 1;
            }
        }
        if let Some(rule) = sorting.rules.iter_mut().find(|rule| rule.kind == kind) {
            rule.used += handled as u32;
        }
        handled
    }

    /// What the rules make of all that waits: the edits, and how many entries
    /// of the inbox they handle. Nothing where no rule is about any of it.
    pub fn follow_rules(&self) -> Option<(Vec<Edit>, usize)> {
        let (mut sorting, mut edits, mut handled) = ((*self.sorting).clone(), Vec::new(), 0);
        for waiting in self.inbox.iter().filter(|waiting| !waiting.is_change()) {
            let Some(how) = sorting.rule(&waiting.kind).map(|rule| rule.how) else { continue };
            if let Some(made) = self.settle_waiting(&mut sorting, waiting, how) {
                edits.extend(made);
                handled += 1;
                if let Some(rule) = sorting.rules.iter_mut().find(|rule| rule.kind == waiting.kind) {
                    rule.used += 1;
                }
            }
        }
        if handled == 0 {
            return None;
        }
        edits.push(self.sorted(sorting));
        Some((edits, handled))
    }
}

/// What the work for an event called `title` is called.
pub fn work_of(entry: &Entry, title: &str) -> String {
    if entry.is_frame() { title.to_string() } else { format!("Prepare for {title}") }
}

/// A name with "#" for each number.
fn numbers_out(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::feeds::named;
    use crate::plan::{Calendar, Settings};

    const LECTURES: u64 = 7;
    const SITE: u64 = 8;

    fn date(day: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 18).unwrap() + chrono::Duration::days(i64::from(day))
    }

    fn entry(calendar: u64, day: i32, start: i32, end: i32, title: &str) -> Entry {
        let by = FeedEvent { calendar, title: title.into(), day: date(day), start, nth: 0 };
        let named = named(title, "");
        let id = 1000 * (day + 100) as u64 + 10 * start as u64 + calendar + title.len() as u64 * 1_000_000;
        Entry { id, by, calendar: (calendar - 4) as usize, day, start, end, all_day: false, days: 1, frames: end - start >= 720, place: named.room.clone(), named, marked: OfEvent::default(), note: None, waited: false, gone: false }
    }

    fn whole_day(calendar: u64, day: i32, title: &str) -> Entry {
        Entry { all_day: true, ..entry(calendar, day, 480, DAY, title) }
    }

    /// Friday at 13:13, with what two calendars say.
    fn plan(entries: Vec<Entry>, sorting: Sorting) -> Plan {
        let mut plan = Plan::new(date(0), 793, Settings::default());
        let calendar = |name: &str| Calendar { name: name.into(), letters: name[..2].to_uppercase(), colour: [9; 3], work: false };
        plan.calendars = ["Mine", "Routines", "Work", "Lectures", "Site"].map(calendar).to_vec();
        (plan.entries, plan.sorting) = (Rc::new(entries), Rc::new(sorting));
        plan.sort_out();
        plan
    }

    /// The events as "day title", with what is said of them, and the inbox.
    fn shown(plan: &Plan) -> (Vec<String>, Vec<String>) {
        let sign = |on: bool, sign: &'static str| if on { sign } else { "" };
        let events = plan.events.iter().map(|event| format!("{} {}{}{}{}", event.day, event.title, sign(event.unsorted, " ?"), sign(event.backdrop, " ~"), sign(event.star, " *")));
        let inbox = plan.inbox.iter().map(|waiting| match &waiting.of {
            Waits::Events(ids) => format!("{}x {}", ids.len(), waiting.title),
            Waits::Due(_) => format!("due {}", waiting.title),
            Waits::Changed(ids) => format!("changed {}x {}", ids.len(), waiting.title),
        });
        (events.collect(), inbox.collect())
    }

    fn lecture(day: i32, start: i32) -> Entry {
        entry(LECTURES, day, start, start + 105, "ABC-D1234, Navigation, Navigation, spring 12.1.-28.4.2027 - Lecture - Group 1 - Dome A1")
    }

    fn exercise(day: i32, group: u32) -> Entry {
        entry(LECTURES, day, 960, 1050, &format!("ABC-D1234, Navigation, spring 12.1.-28.4.2027 - Exercise - H0{group} - Dome B{group}"))
    }

    /// What is new waits, a series once, soonest first; until then the
    /// calendar's role holds.
    #[test]
    fn what_is_new_waits_and_the_role_holds_until_then() {
        let of = |role| Sorting { calendars: [(LECTURES, OfCalendar { role, ..OfCalendar::default() })].into(), ..Sorting::default() };
        let all = vec![lecture(3, 600), entry(SITE, 1, 900, 1000, "Trip / Ausflug"), lecture(10, 600), whole_day(LECTURES, 2, "Holiday"), entry(LECTURES, 0, 600, 700, "Over"), entry(LECTURES, 5, 420, 1200, "Fair")];
        assert_eq!(
            shown(&plan(all.clone(), Sorting::default())),
            (
                ["3 Navigation · Lecture ?", "1 Trip ?", "10 Navigation · Lecture ?", "2 Holiday", "0 Over", "5 Fair ? ~"].map(String::from).to_vec(),
                ["1x Trip", "2x Navigation · Lecture", "1x Fair"].map(String::from).to_vec()
            )
        );
        let (events, inbox) = shown(&plan(all.clone(), of(Role::Show)));
        assert_eq!((events[0].as_str(), inbox.len()), ("3 Navigation · Lecture ? ~", 3));
        let (events, inbox) = shown(&plan(all.clone(), of(Role::Own)));
        assert_eq!((events[0].as_str(), inbox), ("3 Navigation · Lecture", vec!["1x Trip".to_string()]), "the user's own entries are not asked about");
        let (events, inbox) = shown(&plan(all, of(Role::Task)));
        assert_eq!((events.len(), inbox[1].as_str()), (5, "due Holiday"), "a whole day in a calendar of tasks is a deadline");
    }

    /// Nothing that was skipped comes back with the next fetch, nor is
    /// anything asked twice, also when more of it comes; what was decided for
    /// one alone holds for that one.
    #[test]
    fn what_was_decided_holds_for_the_next_fetch() {
        let now = plan(vec![lecture(3, 600), lecture(10, 600), exercise(4, 1), entry(SITE, 4, 600, 660, "Party 1"), entry(SITE, 6, 600, 660, "Party 2")], Sorting::default());
        let mut after = now.clone();
        for (title, becomes, kind) in [("Navigation · Lecture", Becomes::Attend, false), ("Navigation · Exercise", Becomes::Skip, true), ("Party 1", Becomes::Skip, false)] {
            let waiting = after.inbox.iter().find(|waiting| waiting.title == title).cloned().unwrap();
            let (edits, more) = after.sort(&waiting, becomes.into(), kind);
            assert_eq!((edits.len(), more), (1, 0));
            after.carry_out(&edits);
        }
        assert_eq!(shown(&after), (["3 Navigation · Lecture", "10 Navigation · Lecture", "6 Party 2 ?"].map(String::from).to_vec(), vec!["1x Party 2".to_string()]));
        // The next term's plan has more lectures and exercises, and a third party.
        let mut next = plan([(*now.entries).clone(), vec![lecture(17, 600), exercise(11, 2), entry(SITE, 9, 600, 660, "Party 1")]].concat(), (*after.sorting).clone());
        let (edits, handled) = next.follow_rules().unwrap_or_default();
        next.carry_out(&edits);
        assert_eq!(shown(&next).0, ["3 Navigation · Lecture", "10 Navigation · Lecture", "6 Party 2 ?", "17 Navigation · Lecture", "9 Party 1 ?"]);
        assert_eq!((handled, next.follow_rules()), (1, None), "the new exercise is skipped by the letter that decided for its kind");
    }

    /// One letter decides for all that is alike but for its numbers, now and
    /// later, and says how often it did.
    #[test]
    fn a_rule_handles_what_is_alike() {
        let quiz = |n: i32, day| entry(SITE, day, 1200, 1215, &format!("Quiz {n} closes"));
        let mut now = plan(vec![quiz(1, 2), quiz(2, 9), quiz(3, 16), entry(SITE, 3, 1439, 1454, "Essay"), entry(SITE, 1, 600, 615, "Quiz 1 opens")], Sorting::default());
        assert_eq!(shown(&now), (vec![], ["due Quiz 1", "due Essay", "due Quiz 2", "due Quiz 3"].map(String::from).to_vec()));
        assert_eq!((now.inbox[0].opens, now.arrivals[3].due), (Some((1, 600)), (3, DAY)), "at the end of the day");
        let (edits, more) = now.sort(&now.inbox[0], How { estimate: 45, ..Becomes::Task.into() }, true);
        now.carry_out(&edits);
        assert_eq!((more, shown(&now).1), (2, vec!["due Essay".to_string()]));
        let tasks: Vec<_> = now.tasks.iter().map(|task| (task.name.as_str(), task.due, task.estimate, task.severity)).collect();
        assert_eq!(tasks, [("Quiz 1", Some((2, 1200)), Some(45), Some(3)), ("Quiz 2", Some((9, 1200)), Some(45), Some(3)), ("Quiz 3", Some((16, 1200)), Some(45), Some(3))]);
        assert_eq!(now.sorting.rules.iter().map(|rule| (rule.label.as_str(), rule.used)).collect::<Vec<_>>(), [("Quiz #", 2)]);
        // The next fetch brings a fourth.
        let mut next = plan([(*now.entries).clone(), vec![quiz(4, 23)]].concat(), (*now.sorting).clone());
        assert_eq!(shown(&next).1, ["due Essay", "due Quiz 4"]);
        let (edits, handled) = next.follow_rules().unwrap();
        next.carry_out(&edits);
        assert_eq!((handled, next.tasks.len(), next.follow_rules(), next.sorting.rules[0].used), (1, 1, None, 3));
        // Without its rule, what it did stays.
        let mut sorting = (*next.sorting).clone();
        sorting.rules.clear();
        assert_eq!(shown(&plan((*next.entries).clone(), sorting)).1, ["due Essay"]);
    }

    /// What was skipped can wait again, with the rule that would only skip it
    /// once more gone; the rest stays as it was decided.
    #[test]
    fn what_was_skipped_comes_back() {
        let mut now = plan(vec![entry(SITE, 1, 600, 660, "Sprint 12 review"), entry(SITE, 2, 600, 660, "Demo"), entry(SITE, 8, 600, 660, "Sprint 13 review"), entry(SITE, -3, 600, 660, "Sprint 11 review")], Sorting::default());
        assert_eq!((now.skipped(), now.sorting.unskipped()), (0, None));
        for (at, becomes) in [(0, Becomes::Skip), (0, Becomes::Attend)] {
            let (edits, _) = now.sort(&now.inbox[at], becomes.into(), true);
            now.carry_out(&edits);
        }
        assert_eq!((shown(&now), now.skipped()), ((vec!["2 Demo".into(), "-3 Sprint 11 review".into()], vec![]), 2));
        let sorting = now.sorting.unskipped().unwrap();
        now.carry_out(&[now.sorted(sorting)]);
        assert_eq!((shown(&now).1.len(), now.follow_rules(), now.sorting.rules.len(), now.skipped()), (2, None, 1, 0));
    }

    /// The same session from two calendars is one, with both of its rooms, and
    /// what was decided of the first holds for it.
    #[test]
    fn the_same_session_from_two_calendars_is_one() {
        let other = |day, start| entry(SITE, day, start, start + 105, "ABC-D1234, Navigation, spring 12.1.-28.4.2027 - Luento - All - Annex 3");
        let mut now = plan(vec![lecture(3, 600), other(3, 600), other(4, 600)], Sorting::default());
        assert_eq!(now.events.iter().map(|event| (event.title.as_str(), event.place.as_str())).collect::<Vec<_>>(), [("Navigation · Lecture", "Dome A1 / Annex 3"), ("Navigation · Luento", "Annex 3")]);
        let (edits, _) = now.sort(&now.inbox[0], Becomes::Skip.into(), false);
        now.carry_out(&edits);
        assert_eq!(shown(&now).0, ["4 Navigation · Luento ?"], "nor does the other calendar bring it back");
    }

    /// Short names hold everywhere, and the words of a calendar make landmarks
    /// of what was accepted, where the user has not said otherwise.
    #[test]
    fn short_names_and_words_that_star() {
        let exam = |day| entry(LECTURES, day, 540, 720, "ABC-D1234, Navigation, Tentti 15.1.2027 - Dome");
        let mut sorting = Sorting { names: [("ABC-D1234".into(), "Nav".into())].into(), calendars: [(LECTURES, OfCalendar { stars: "exam, tentti".into(), ..OfCalendar::default() })].into(), ..Sorting::default() };
        let now = plan(vec![exam(3), lecture(4, 600)], sorting.clone());
        assert_eq!(shown(&now).0, ["3 Nav · Tentti ?", "4 Nav · Lecture ?"]);
        sorting.decide(Which::One(exam(3).by), Becomes::Attend);
        let mut now = plan(vec![exam(3), lecture(4, 600)], sorting);
        assert_eq!(shown(&now).0, ["3 Nav · Tentti *", "4 Nav · Lecture ?"]);
        now.carry_out(&[Edit::Star(EventId::Feed(exam(3).id), false)]);
        now.sort_out();
        assert_eq!(shown(&now).0[0], "3 Nav · Tentti");
    }

    /// The file keeps all of it.
    #[test]
    fn decisions_are_read_back_as_they_were() {
        let mut now = plan(vec![lecture(3, 600), lecture(10, 600), entry(SITE, 2, 1200, 1215, "Quiz 1 closes"), entry(SITE, 4, 600, 700, "Party")], Sorting::default());
        for (how, kind) in [(How { estimate: 30, ..Becomes::Task.into() }, true), (Becomes::Attend.into(), true), (Becomes::Both.into(), false)] {
            let (edits, _) = now.sort(&now.inbox[0], how, kind);
            now.carry_out(&edits);
        }
        assert!(now.inbox.is_empty());
        assert_eq!(now.tasks.iter().map(|task| (task.name.as_str(), task.prepares)).collect::<Vec<_>>(), [("Quiz 1", None), ("Prepare for Party", Some(now.entries[3].id).map(EventId::Feed))]);
        let mut sorting = (*now.sorting).clone();
        sorting.calendars.insert(SITE, OfCalendar { role: Role::Task, letters: "SI".into(), stars: "exam".into() });
        sorting.names.insert("ABC-D1234".into(), "Nav".into());
        let text = serde_json::to_string_pretty(&sorting).unwrap();
        assert_eq!(serde_json::from_str::<Sorting>(&text).unwrap(), sorting, "{text}");
    }
}

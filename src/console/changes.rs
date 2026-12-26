//! What the subscribed calendars change after it was sorted (CONSOLE,
//! DOCUMENTATION.md §14.19). A calendar says what it holds now, and nothing of
//! what it held before. So what each of them said is kept in a file beside the
//! marks, and compared with what it says after the next fetch: an entry that is
//! at another time was moved, one that is nowhere was cancelled. What is found
//! holds at once, and what is known of the entry goes along with it. The user
//! is told in the inbox.

use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::Path;

use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone};
use serde::{Deserialize, Serialize};

use super::gather::{places, wholes};
use super::marks::{FeedEvent, Marks, Prepares, read_if_there};
use crate::plan::edit::Edit;
use crate::plan::feeds::{Named, is_due, named, opens};
use crate::plan::sorting::{Becomes, Changed, Decisions, Entry, Role, Series, When};
use crate::plan::{DAY, Event, EventId, Plan, Task, abs};
use crate::subscriptions::{FeedFilters, FetchOutcome, Overlay, OverlayEvent, Subscription};

/// The file, in the data folder. It can be lost: then the next fetch is the
/// first.
pub const SAID_FILE: &str = "desktop-calendars.json";

/// What the calendars said: for each of them its entries' names, and when each
/// is. What is over is left out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Said {
    /// The time zone that the times of each calendar are in, as its minutes
    /// from UTC in winter and in summer. In another one all of them are others,
    /// and nothing has moved.
    zones: BTreeMap<u64, (i32, i32)>,
    /// Since when each calendar has been looked at here.
    pub since: BTreeMap<u64, DateTime<Local>>,
    calendars: BTreeMap<u64, BTreeMap<String, Vec<When>>>,
    /// The deadlines that have passed, for so many days: they may be put off.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    passed: BTreeMap<u64, BTreeMap<String, Vec<When>>>,
}

const PASSED: i32 = 60;

/// The computer's time zone in the year of a day.
fn zone(today: NaiveDate) -> (i32, i32) {
    let on = |month| Local.with_ymd_and_hms(today.year(), month, 1, 12, 0, 0).earliest().map_or(0, |time| time.offset().local_minus_utc() / 60);
    (on(1), on(7))
}

impl Said {
    /// What those that are switched on say now, after they said `before`.
    pub fn of(overlay: &Overlay, subscriptions: &[Subscription], now: DateTime<Local>, before: &Said) -> Said {
        let today = now.date_naive();
        let on = || subscriptions.iter().filter(|subscription| subscription.enabled).map(|subscription| subscription.id);
        let zone = zone(today);
        let mut said = Said { zones: on().map(|id| (id, zone)).collect(), since: on().map(|id| (id, now)).collect(), ..Said::default() };
        for whole in wholes(overlay, &places(subscriptions), today, |_| false) {
            let over = if whole.event.all_day { whole.day + whole.days <= 0 } else { abs(whole.day, whole.end) <= 0 };
            let when = if whole.event.all_day { When(whole.event.day, 0, DAY) } else { When(whole.event.day, whole.event.start, whole.end) };
            let was_due = || whole.day >= -PASSED && !whole.event.all_day && One::new(whole.event.subscription, &whole.event.summary, when, 0).says().1;
            let calendars = match over {
                false => &mut said.calendars,
                true if was_due() => &mut said.passed,
                true => continue,
            };
            calendars.entry(whole.event.subscription).or_default().entry(whole.event.summary.clone()).or_default().push(when);
        }
        said.as_before(before, today);
        said
    }

    /// At the start a calendar says what it said last, until it is fetched
    /// again: in the time zone of that day, wherever the computer is by now.
    fn as_before(&mut self, before: &Said, today: NaiveDate) {
        // Left out since.
        let over = |When(day, _, end): When| (day - today).num_days() * i64::from(DAY) + i64::from(end) <= 0;
        for (calendar, zone) in &mut self.zones {
            let (Some(names), Some(then)) = (self.calendars.get(calendar), before.zones.get(calendar)) else { continue };
            let all = |names: &BTreeMap<String, Vec<When>>| names.iter().flat_map(|(title, at)| at.iter().map(|when| (title.clone(), *when))).filter(|(_, when)| !over(*when)).collect::<BTreeSet<_>>();
            if before.calendars.get(calendar).is_some_and(|before| all(before) == all(names)) {
                *zone = *then;
            }
        }
    }

    /// What they said last; nothing where there is no file, or none that can be
    /// understood. An error is as with the marks.
    pub fn read(data_dir: &Path) -> Result<Said, String> {
        Ok(read_if_there(&data_dir.join(SAID_FILE))?.and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default())
    }

    /// Writes it, in one piece or not at all.
    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        crate::subscriptions::write_atomically(data_dir, SAID_FILE, &text).map_err(|error| error.to_string())
    }

    /// Its entries: the name, when it is, and which of those of that name that
    /// begin then.
    fn entries(&self, calendar: u64) -> impl Iterator<Item = (&str, When, u32)> {
        let which = |at: &[When], n: usize| at[..n].iter().filter(|other| (other.0, other.1) == (at[n].0, at[n].1)).count() as u32;
        self.calendars.get(&calendar).into_iter().flatten().flat_map(move |(title, at)| at.iter().enumerate().map(move |(n, when)| (title.as_str(), *when, which(at, n))))
    }

    /// When a calendar has something of this name, also when that has passed.
    fn times(&self, calendar: u64, title: &str) -> Vec<When> {
        [&self.calendars, &self.passed].into_iter().filter_map(|of| of.get(&calendar)?.get(title)).flatten().copied().collect()
    }

    /// The deadlines of a calendar of which each has a name for itself, and
    /// that are over.
    fn late(&self, calendar: u64, is_over: impl Fn(When) -> bool) -> Vec<One> {
        let names: BTreeSet<&String> = [&self.calendars, &self.passed].into_iter().filter_map(|of| of.get(&calendar)).flat_map(|names| names.keys()).collect();
        let only = names.into_iter().filter_map(|title| Some((title, *self.times(calendar, title).first().filter(|when| is_over(**when) && self.times(calendar, title).len() == 1)?)));
        only.map(|(title, when)| One::new(calendar, title, when, 0)).filter(|one| one.says().1).collect()
    }

    /// How many entries of a calendar are called the same and begin together.
    fn together(&self, by: &FeedEvent) -> u32 {
        self.calendars.get(&by.calendar).and_then(|names| names.get(&by.title)).map_or(0, |at| at.iter().filter(|when| (when.0, when.1) == (by.day, by.start)).count() as u32)
    }

    /// Whether a calendar has as many of these as `nth` says, and one more.
    fn has(&self, calendar: u64, title: &str, when: When, nth: usize) -> bool {
        self.calendars.get(&calendar).and_then(|names| names.get(title)).is_some_and(|at| at.iter().filter(|other| **other == when).count() > nth)
    }

    /// The entries of a calendar that `other` does not have.
    fn without(&self, calendar: u64, other: &Said) -> Vec<One> {
        let mut same: HashMap<(&str, When), usize> = HashMap::new();
        let only = self.entries(calendar).filter(|(title, when, _)| {
            let nth = same.entry((title, *when)).or_default();
            *nth += 1;
            !other.has(calendar, title, *when, *nth - 1)
        });
        only.map(|(title, when, nth)| One::new(calendar, title, when, nth)).collect()
    }

    /// The entries of a calendar that both have, but as another one of those
    /// that are called the same and begin together.
    fn counted_otherwise(&self, calendar: u64, now: &Said) -> Vec<(FeedEvent, FeedEvent)> {
        if !self.entries(calendar).chain(now.entries(calendar)).any(|(.., nth)| nth > 0) {
            return Vec::new();
        }
        let mut there: HashMap<(&str, When), VecDeque<u32>> = HashMap::new();
        now.entries(calendar).for_each(|(title, when, nth)| there.entry((title, when)).or_default().push_back(nth));
        let by = |title: &str, when: When, nth: u32| FeedEvent { calendar, title: title.into(), day: when.0, start: when.1, nth };
        self.entries(calendar)
            .filter_map(|(title, when, nth)| Some((title, when, nth, there.get_mut(&(title, when))?.pop_front()?)))
            .filter(|(.., before, now)| before != now)
            .map(|(title, when, before, now)| (by(title, when, before), by(title, when, now)))
            .collect()
    }

    /// What is kept until the next comparison: what those say that were `read`
    /// whole, and what the others had said.
    pub fn after(&self, former: &Said, subscriptions: &[Subscription], read: impl Fn(u64) -> bool) -> Said {
        // One that was never looked at begins with what it said last.
        let of = |id: u64| if read(id) || !former.calendars.contains_key(&id) { self } else { former };
        let kept = |calendars: fn(&Said) -> &BTreeMap<u64, BTreeMap<String, Vec<When>>>| subscriptions.iter().filter_map(|one| Some((one.id, calendars(of(one.id)).get(&one.id)?.clone()))).collect();
        let ids = || subscriptions.iter().map(|subscription| subscription.id);
        let since = ids().filter_map(|id| Some((id, *former.since.get(&id).or_else(|| self.since.get(&id))?))).collect();
        Said { zones: ids().filter_map(|id| Some((id, *of(id).zones.get(&id)?))).collect(), since, calendars: kept(|said| &said.calendars), passed: kept(|said| &said.passed) }
    }

    /// Whether the last fetch of a calendar brought all that it holds. A server
    /// that is down is nobody who cancels a meeting, and neither is one that
    /// has nothing to say any more where there was more than a little.
    pub fn was_read(&self, overlay: &Overlay, calendar: u64) -> bool {
        let whole = |outcome: &FetchOutcome| matches!(outcome, FetchOutcome::Ok { problems, .. } if !problems.iter().any(|line| line.starts_with(taskdeck_core::overlay::CUT_NOTE)));
        overlay.status_for(calendar).is_some_and(|status| whole(&status.outcome)) && (overlay.events.iter().any(|event| event.subscription == calendar) || self.entries(calendar).count() <= LITTLE)
    }
}

const LITTLE: usize = 3;

/// What the calendars have changed.
#[derive(Default)]
pub struct Noticed {
    /// Entries that have another time or name now.
    pub moved: Vec<(FeedEvent, FeedEvent)>,
    /// All that nobody has seen yet, with what was not seen before.
    pub changes: Vec<Changed>,
    /// How many entries that were sorted have changed now.
    pub count: usize,
    /// Those that were moved, if something was made of them or for them: that
    /// goes along.
    pub went: Vec<(One, One)>,
    /// Series that have another name now.
    pub renamed: Vec<(Series, Series)>,
    /// Entries of other calendars that stand for one that is gone from its own,
    /// or whose calendar is switched off: what was decided of that one.
    pub stands: Vec<(FeedEvent, Becomes)>,
}

impl Noticed {
    /// `twin` stands for `old` from now on, unless something was decided of it
    /// already. What is in the user's `own` calendar stays on the board.
    fn stands(&mut self, old: &One, twin: One, about: impl Fn(&One) -> Option<Becomes>, own: bool) {
        let becomes = about(old);
        if about(&twin).is_none() && !(own && matches!(becomes, Some(Becomes::Skip | Becomes::Task | Becomes::Event))) {
            self.stands.extend(becomes.map(|becomes| (twin.by.clone(), becomes)));
            self.moved.push((old.by.clone(), twin.by));
        }
    }
}

/// One that is missing where it was, or that was not there before.
pub struct One {
    by: FeedEvent,
    when: When,
    named: Named,
}

impl One {
    fn new(calendar: u64, title: &str, when: When, nth: u32) -> One {
        One { by: FeedEvent { calendar, title: title.into(), day: when.0, start: when.1, nth }, when, named: named(title, "") }
    }

    /// The same as it was remembered in a change.
    fn of(changed: &Changed) -> One {
        One { by: changed.entry.clone(), when: When(changed.entry.day, changed.entry.start, changed.end), named: named(&changed.entry.title, "") }
    }

    /// What its name says of its own, without the course; and whether that is
    /// due, by its name or as a moment at the very end of a day.
    fn says(&self) -> (&str, bool) {
        let what = self.named.what();
        let last = self.when.1 >= DAY - 15 && self.when.2 - self.when.1 <= 15;
        is_due(what).map_or_else(|| (opens(what).unwrap_or(what), last), |what| (what, true))
    }

    fn series(&self) -> Series {
        Series { calendar: self.by.calendar, code: self.named.code.clone(), name: self.named.what().into() }
    }

    /// The same session, whichever calendar it is in. Another calendar may call
    /// a lecture otherwise; but a course has many deadlines, and all of them at
    /// the last minute of a day.
    fn is_session(&self, other: &One) -> bool {
        if (self.when.0, self.when.1) != (other.when.0, other.when.1) {
            return false;
        }
        let ((a, a_due), (b, b_due)) = (self.says(), other.says());
        let apart = self.by.calendar != other.by.calendar;
        match &self.named.code {
            _ if a_due || b_due => apart && a_due == b_due && a == b && self.named.code == other.named.code,
            Some(code) => other.named.code.as_ref() == Some(code) && (a == b || apart),
            None => self.named.course == other.named.course && self.when.2 == other.when.2,
        }
    }
}

/// So far, in days, an entry is looked for when it is no longer where it was.
const NEAR: i64 = 14;

/// The words of a name, or its numbers.
fn words(name: &str, digits: bool) -> HashSet<String> {
    let word = |word: &&str| if word.chars().all(|c| c.is_ascii_digit()) { digits && !word.is_empty() } else { !digits && word.chars().count() > 2 };
    name.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(word).map(String::from).collect()
}

/// Whether they are lessons of one course, which has one at a time, in whatever
/// language.
fn one_lesson(a: &One, b: &One) -> bool {
    a.named.code.is_some() && a.named.code == b.named.code && !a.says().1 && !b.says().1
}

/// Whether one of two names holds all the words of the other: "Team lunch (new
/// cafeteria)" is the "Team lunch", and a "Team review" is not.
fn holds(a: &One, b: &One) -> bool {
    let (mine, theirs) = (words(a.says().0, false), words(b.says().0, false));
    !mine.is_empty() && !theirs.is_empty() && (mine.is_subset(&theirs) || theirs.is_subset(&mine))
}

/// Whether one thing at one time may well have had these two names: they have
/// at least half of the shorter one's words in common. Deadlines are told
/// apart by their numbers, too: "Quiz 3" is not what "Quiz 2" was.
fn alike(a: &One, b: &One) -> bool {
    let ((a, a_due), (b, b_due)) = (a.says(), b.says());
    let (mine, theirs) = (words(a, false), words(b, false));
    let common = mine.intersection(&theirs).count();
    common > 0 && 2 * common >= mine.len().min(theirs.len()) && a_due == b_due && !(a_due && words(a, true) != words(b, true))
}

/// By how many minutes `new` is later than `old`.
fn later(old: &One, new: &One) -> i64 {
    (new.when.0 - old.when.0).num_days() * i64::from(DAY) + i64::from(new.when.1 - old.when.1)
}

/// How well a `new` one of the same series may be what `old` has become, the
/// least the best: the same, or the same but for its length, or at the same
/// time; or at another time, the nearest first. At the same time, but between
/// these and those, is one of another series with a like name (3).
fn fits(old: &One, new: &One) -> Option<i64> {
    let whole_day = |one: &One| (one.when.1, one.when.2) == (0, DAY);
    match later(old, new).abs() {
        0 if old.by.title == new.by.title => Some(i64::from(old.when != new.when)),
        0 if old.when == new.when => Some(2),
        apart if apart <= NEAR * i64::from(DAY) && whole_day(old) == whole_day(new) => Some(4 + apart),
        _ => None,
    }
}

/// Each that is missing with the new one it has become, and those that are
/// nowhere. Where all of a name have gone and as many are new, they were moved
/// together, in their order: by the same time all, however far; or by a journey
/// into another time zone (`elsewhere`).
fn paired(mut missing: Vec<One>, mut new: Vec<One>, stayed: impl Fn(&str) -> bool, elsewhere: bool) -> (Vec<(One, One)>, Vec<One>) {
    let mut together: BTreeMap<String, (Vec<One>, Vec<One>)> = BTreeMap::new();
    let (mut old_left, mut new_left) = (Vec::new(), Vec::new());
    for one in missing.drain(..) {
        if stayed(&one.by.title) { old_left.push(one) } else { together.entry(one.by.title.clone()).or_default().0.push(one) }
    }
    for one in new.drain(..) {
        if let Some(of) = together.get_mut(&one.by.title) { of.1.push(one) } else { new_left.push(one) }
    }
    let mut moved = Vec::new();
    for (mut old, mut now) in together.into_values() {
        let order = |one: &One| (one.when, one.by.nth);
        old.sort_by_key(order);
        now.sort_by_key(order);
        let by = |(old, new): (&One, &One)| (later(old, new), new.when.2 - new.when.1 - old.when.2 + old.when.1);
        let mut steps = old.iter().zip(&now).map(by);
        let first = steps.next();
        if old.len() == now.len() && (elsewhere || steps.all(|step| Some(step) == first)) {
            moved.extend(old.into_iter().zip(now));
        } else {
            old_left.extend(old);
            new_left.extend(now);
        }
    }
    (missing, new) = (old_left, new_left);
    let (mut by_series, mut by_time): (HashMap<Series, Vec<usize>>, HashMap<When, Vec<usize>>) = Default::default();
    for (at, one) in new.iter().enumerate() {
        by_series.entry(one.series()).or_default().push(at);
        by_time.entry(one.when).or_default().push(at);
    }
    let mut pairs: Vec<(i64, usize, usize)> = Vec::new();
    for (from, old) in missing.iter().enumerate() {
        pairs.extend(by_series.get(&old.series()).into_iter().flatten().filter_map(|to| Some((fits(old, &new[*to])?, from, *to))));
        pairs.extend(by_time.get(&old.when).into_iter().flatten().filter(|to| one_lesson(old, &new[**to]) || alike(old, &new[**to])).map(|to| (3, from, *to)));
    }
    pairs.sort_unstable();
    let (mut taken, mut to_of): (HashSet<usize>, HashMap<usize, usize>) = Default::default();
    for (_, from, to) in pairs {
        if !to_of.contains_key(&from) && taken.insert(to) {
            to_of.insert(from, to);
        }
    }
    let mut new: Vec<Option<One>> = new.drain(..).map(Some).collect();
    let mut nowhere = Vec::new();
    for (from, old) in missing.into_iter().enumerate() {
        match to_of.get(&from).and_then(|to| new[*to].take()) {
            Some(to) => moved.push((old, to)),
            None => nowhere.push(old),
        }
    }
    (moved, nowhere)
}

/// What the comparison needs to know besides what was said.
pub struct Look<'a> {
    pub plan: &'a Plan,
    pub marks: &'a Marks,
    pub filters: &'a FeedFilters,
    pub subscriptions: &'a [Subscription],
    /// The last day the calendars were read for.
    pub until: NaiveDate,
}

impl Look<'_> {
    fn is_over(&self, When(day, _, end): When) -> bool {
        abs(self.day(day), end) <= abs(0, self.plan.now)
    }

    /// Some calendars list only what is ahead: what has begun was not cancelled.
    fn has_begun(&self, When(day, start, _): When) -> bool {
        abs(self.day(day), start) <= abs(0, self.plan.now)
    }

    fn day(&self, date: NaiveDate) -> i32 {
        i32::try_from((date - self.plan.today).num_days()).unwrap_or(i32::MAX)
    }

    /// The entry as the plan would have it.
    fn entry(&self, one: &One) -> Entry {
        let entry = Entry::remembered(one.by.clone(), one.when.2, 0, self.day(one.when.0));
        Entry { marked: self.marks.of_event(&one.by), ..entry }
    }

    /// Compares what the calendars that were `read` whole say `now` with what
    /// they said `before`.
    pub fn notice(&self, before: &Said, now: &Said, read: impl Fn(u64) -> bool) -> Noticed {
        let (plan, marks) = (self.plan, self.marks);
        // The very one, and not another of its name.
        let listed = |changed: &Changed| {
            let when = When(changed.entry.day, changed.entry.start, changed.end);
            now.entries(changed.entry.calendar).any(|(title, at, nth)| (title, at, nth) == (changed.entry.title.as_str(), when, changed.entry.nth))
        };
        let mut noticed = Noticed { changes: marks.changes.clone(), ..Noticed::default() };
        // What it was cancelled from, it has again.
        noticed.changes.retain(|changed| changed.was.is_some() || !listed(changed));

        let decided = Decisions::of(&marks.sorting);
        let made: HashMap<&FeedEvent, u64> = marks.items().filter_map(|(id, mark)| Some((mark.made_of.as_ref()?, id))).collect();
        let there = |id: u64| plan.task(id).is_some() || plan.event(EventId::Item(id)).is_some();
        // Whether the user has sorted it, and it is on the board or something
        // that was made of it is.
        let matters = |one: &One| {
            let entry = self.entry(one);
            let hides = self.filters.hides(&OverlayEvent { subscription: one.by.calendar, day: one.by.day, start: one.by.start, end: one.by.start, all_day: false, free: false, summary: one.by.title.clone(), location: String::new(), description: String::new() });
            !hides && !entry.marked.hidden && match decided.about(&entry) {
                Some(Becomes::Attend | Becomes::Backdrop | Becomes::Both) => true,
                Some(Becomes::Task | Becomes::Event) => made.get(&one.by).is_some_and(|id| there(*id)),
                Some(Becomes::Skip) | None => false,
            }
        };

        let is_on = |calendar: &u64| self.subscriptions.iter().any(|subscription| subscription.id == *calendar && subscription.enabled);
        let is_own = |one: &One| marks.sorting.role(one.by.calendar) == Role::Own;
        // The same in another calendar, which stands for one that is gone.
        let mut at_time: HashMap<(NaiveDate, i32), Vec<(u64, &str, When, u32)>> = HashMap::new();
        for calendar in now.calendars.keys() {
            now.entries(*calendar).for_each(|(title, when, nth)| at_time.entry((when.0, when.1)).or_default().push((*calendar, title, when, nth)));
        }
        let twin_of = |old: &One| at_time.get(&(old.when.0, old.when.1))?.iter().map(|(calendar, title, when, nth)| One::new(*calendar, title, *when, *nth)).find(|one| old.is_session(one));
        // What a task prepares for it follows, whether it was sorted or not: the
        // user's own calendars are not.
        // What has not been seen of the changes before; what is new now is kept
        // apart, for where one thing goes away another may come to stand.
        let mut former: Vec<Option<Changed>> = std::mem::take(&mut noticed.changes).into_iter().map(Some).collect();
        let prepared: HashSet<&FeedEvent> = marks.items().filter_map(|(_, mark)| if let Some(Prepares::Event(event)) = &mark.prepares { Some(event) } else { None }).collect();
        let mut series: HashMap<Series, HashSet<Series>> = HashMap::new();
        let known: BTreeSet<u64> = before.calendars.keys().chain(before.passed.keys()).copied().collect();
        for calendar in known.iter().copied().filter(|calendar| is_on(calendar) && read(*calendar)) {
            // In another time zone everything is at another time, and what is
            // known goes along; but nothing has changed.
            let elsewhere = before.zones.get(&calendar) != now.zones.get(&calendar);
            let unseen = former.iter().flatten().filter(|changed| changed.entry.calendar == calendar && changed.was.is_none()).map(One::of);
            let nothing = Said::default();
            let gone = before.without(calendar, if elsewhere { &nothing } else { now });
            let mut once: HashSet<FeedEvent> = HashSet::new();
            let missing: Vec<One> = unseen.chain(gone).filter(|one| !self.is_over(one.when) && one.when.0 <= self.until && once.insert(one.by.clone())).collect();
            // A deadline can be put off when it has passed. What was made of it
            // is still to be done then: if it is not, the later one is another.
            let late = if elsewhere { Vec::new() } else { before.late(calendar, |when| self.is_over(when)) };
            let late: Vec<One> = late.into_iter().filter(|one| matters(one) && now.times(calendar, &one.by.title).len() == 1).collect();
            if !elsewhere {
                let counted = before.counted_otherwise(calendar, now);
                for (old, new) in &counted {
                    former.iter_mut().flatten().filter(|changed| changed.entry == *old).for_each(|changed| changed.entry.clone_from(new));
                }
                noticed.moved.extend(counted);
            }
            if missing.is_empty() && late.is_empty() {
                continue;
            }
            let mut new = now.without(calendar, if elsewhere { &nothing } else { before });
            let mut put_off = Vec::new();
            for old in late {
                // What comes every week is another one each week.
                let is_later = |new: &One| {
                    let apart = later(&old, new);
                    new.by.title == old.by.title && (1..=NEAR * i64::from(DAY)).contains(&apart) && (apart % (7 * i64::from(DAY)) != 0 || !words(old.says().0, true).is_empty())
                };
                if let Some(at) = new.iter().position(is_later) {
                    put_off.push((old, new.remove(at)));
                }
            }
            let stayed: HashSet<&str> = if elsewhere { HashSet::new() } else { now.entries(calendar).filter(|(title, when, _)| before.has(calendar, title, *when, 0)).map(|(title, ..)| title).collect() };
            let (moved, mut nowhere) = paired(missing, new, |title| stayed.contains(title), elsewhere);
            // Where a calendar lists only the days ahead, one that has begun has
            // left it, and another day has joined at its end.
            let left = |(old, new): &(One, One)| !elsewhere && self.has_begun(old.when) && old.when.0 != new.when.0;
            let still = LazyCell::new(|| now.entries(calendar).filter(|(_, when, _)| !self.is_over(*when)).map(|(title, when, nth)| One::new(calendar, title, when, nth).series()).collect::<HashSet<Series>>());
            for (old, new) in put_off.into_iter().chain(moved.into_iter().filter(|pair| !left(pair))) {
                // What is skipped is not seen. So of something that only has a like
                // name at its hour the user is asked, and of an exam that is in the
                // place of one lecture, too; but not where all of a course are
                // called otherwise.
                if old.series() != new.series() && decided.about(&self.entry(&old)) == Some(Becomes::Skip) && !holds(&old, &new) && !(one_lesson(&old, &new) && !still.contains(&old.series())) {
                    continue;
                }
                let matters = !elsewhere && matters(&old);
                // A lecture that has become something of which all is skipped
                // would leave the board without a word.
                if matters && decided.alone(&old.by).is_none() && decided.about(&self.entry(&new)) == Some(Becomes::Skip) {
                    nowhere.push(old);
                    continue;
                }
                if old.series() != new.series() {
                    series.entry(old.series()).or_default().insert(new.series());
                }
                let former = former.iter_mut().find(|changed| changed.as_ref().is_some_and(|changed| changed.entry == old.by)).and_then(Option::take);
                if matters && old.when != new.when {
                    // A second change does not make the first place forgotten.
                    let was = former.and_then(|changed| changed.was).unwrap_or(old.when);
                    if was != new.when {
                        noticed.changes.push(Changed { entry: new.by.clone(), end: new.when.2, was: Some(was) });
                        noticed.count += 1;
                    }
                } else if let Some(changed) = former {
                    noticed.changes.push(Changed { entry: new.by.clone(), ..changed });
                }
                if old.by != new.by {
                    noticed.moved.push((old.by.clone(), new.by.clone()));
                }
                if (matters || !elsewhere && prepared.contains(&old.by)) && old.when != new.when {
                    noticed.went.push((old, new));
                }
            }
            let gone: HashSet<FeedEvent> = nowhere.iter().map(|old| old.by.clone()).collect();
            for mut old in nowhere.into_iter().filter(|old| !self.has_begun(old.when)) {
                let known = former.iter().position(|changed| changed.as_ref().is_some_and(|changed| changed.entry == old.by));
                if elsewhere || known.and_then(|at| former[at].as_ref()).is_some_and(|changed| changed.was.is_none()) {
                    continue;
                }
                // Another calendar may still have it: then that one stands for
                // it from now on, also where it was skipped.
                if decided.about(&self.entry(&old)).is_some()
                    && let Some(twin) = twin_of(&old)
                {
                    let own = is_own(&twin);
                    noticed.stands(&old, twin, |one| decided.about(&self.entry(one)), own);
                    continue;
                }
                if !matters(&old) {
                    continue;
                }
                known.map(|at| former[at].take());
                if now.together(&old.by) > old.by.nth {
                    // Another one of its name has its number now.
                    let taken = |by: &FeedEvent| gone.contains(by) || former.iter().flatten().chain(&noticed.changes).any(|changed| changed.entry == *by);
                    let mut by = FeedEvent { nth: now.together(&old.by), ..old.by.clone() };
                    while taken(&by) {
                        by.nth += 1;
                    }
                    noticed.moved.push((old.by, by.clone()));
                    old.by = by;
                }
                noticed.changes.push(Changed { entry: old.by, end: old.when.2, was: None });
                noticed.count += 1;
            }
        }
        noticed.changes.splice(0..0, former.into_iter().flatten());
        // A series that has another name everywhere is the same one to the user:
        // what was decided of all of it holds for all of it.
        for (old, new) in series {
            let left = || now.entries(old.calendar).any(|(title, when, nth)| !self.is_over(when) && One::new(old.calendar, title, when, nth).series() == old);
            if let (true, Some(new)) = (new.len() == 1, new.into_iter().next())
                && marks.sorting.knows_all(&old)
                && !left()
            {
                noticed.renamed.push((old, new));
            }
        }
        // What was decided in a calendar that is switched off holds for the same
        // in another one.
        for calendar in known.into_iter().filter(|calendar| !is_on(calendar)) {
            for old in before.entries(calendar).map(|(title, when, nth)| One::new(calendar, title, when, nth)).filter(|old| !self.is_over(old.when)) {
                if decided.about(&self.entry(&old)).is_some()
                    && let Some(twin) = twin_of(&old)
                {
                    let own = is_own(&twin);
                    noticed.stands(&old, twin, |one| decided.about(&self.entry(one)), own);
                }
            }
        }
        // Nobody has to look at what is over, or at a calendar that is gone.
        noticed.changes.retain(|changed| {
            let now = When(changed.entry.day, changed.entry.start, changed.end);
            let over = self.is_over(now) && changed.was.is_none_or(|was| self.is_over(was));
            !over && self.subscriptions.iter().any(|subscription| subscription.id == changed.entry.calendar)
        });
        noticed
    }

    /// What was made of those that `went` elsewhere, or for them, goes along
    /// where it still has the time it got from them. What the user has set
    /// otherwise stays. The marks know the entries by their new times already.
    pub fn along(&self, went: &[(One, One)]) -> Vec<Edit> {
        let mut edits = Vec::new();
        for (old, new) in went {
            let role = self.marks.sorting.role(new.by.calendar);
            // The marks of the old one are the new one's now.
            let new = self.entry(new);
            let old = Entry { marked: new.marked, ..self.entry(old) };
            for (id, mark) in self.marks.items() {
                let prepares = matches!(&mark.prepares, Some(Prepares::Event(event)) if *event == new.by);
                if !prepares && mark.made_of.as_ref() != Some(&new.by) {
                    continue;
                }
                let due = |entry: &Entry| if !prepares && entry.is_deadline(role) { entry.due() } else { entry.work_due() };
                let ((day, minute), then) = (due(&new), due(&old));
                // An event is kept on quarters of an hour, which a deadline
                // need not be on.
                let ends_there = |event: &&Event| (abs(event.day, event.end) - abs(then.0, then.1)).abs() < 15;
                if let Some(task) = self.plan.task(id).filter(|task| task.due == Some(then)) {
                    edits.push(Edit::Task { from: Some(task.clone()), to: Some(Task { due: Some((day, minute)), ..task.clone() }) });
                } else if let Some(event) = self.plan.event(EventId::Item(id)).filter(ends_there) {
                    let start = (minute - (event.end - event.start)).max(0);
                    edits.push(Edit::Event { from: Some(event.clone()), to: Some(Event { day, start, end: minute, ..event.clone() }) });
                }
            }
        }
        edits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::desk::{Act, Desk, Press, Scene};
    use crate::console::gather::{self, Gathered, Sources};
    use crate::console::{Parts, inbox};
    use crate::plan::sorting::{How, OfCalendar, Role, Waits, Which};
    use crate::plan::{Change, Settings};
    use crate::subscriptions::{Covered, FeedFilter, FetchStatus};
    use crate::tasks::Active;

    mod real;

    const UNI: u64 = 7;
    const CLUB: u64 = 9;

    /// Friday, 18 December 2026, 13:13; `day` 0 is that day.
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 18, 13, 13, 0).single().unwrap()
    }

    fn date(day: i32) -> NaiveDate {
        now().date_naive() + chrono::Duration::days(i64::from(day))
    }

    fn at(day: i32, minute: i32) -> DateTime<Local> {
        crate::planner::resolve_on_day(date(day), minute).unwrap()
    }

    fn event(calendar: u64, day: i32, start: i32, end: i32, title: &str) -> OverlayEvent {
        OverlayEvent { subscription: calendar, day: date(day), start, end, all_day: false, free: false, summary: title.into(), location: String::new(), description: String::new() }
    }

    fn name(calendar: u64, day: i32, start: i32, title: &str) -> FeedEvent {
        FeedEvent { calendar, title: title.into(), day: date(day), start, nth: 0 }
    }

    /// The board, this desktop's marks and what the calendars said last. It
    /// goes through a fetch as the app does.
    struct Table {
        items: Vec<Active>,
        marks: Marks,
        filters: FeedFilters,
        subscriptions: Vec<Subscription>,
        overlay: Overlay,
        said: Said,
        desk: Desk,
        now: DateTime<Local>,
    }

    impl Table {
        fn new(events: Vec<OverlayEvent>) -> Table {
            let feed = |id: u64, name: &str| Subscription { id, name: name.into(), url: String::new(), color: [1, 2, 3, 255], enabled: true };
            let subscriptions = vec![feed(UNI, "Uni"), feed(CLUB, "Club")];
            let mut table = Table { items: Vec::new(), marks: Marks::default(), filters: FeedFilters::default(), subscriptions, overlay: Overlay::default(), said: Said::default(), desk: Desk::default(), now: now() };
            assert_eq!(table.fetch(events), 0, "the first fetch has nothing to compare with");
            table
        }

        fn gathered(&self) -> Gathered {
            let sources = Sources { items: &self.items, archive: &[], overlay: &self.overlay, subscriptions: &self.subscriptions, filters: &self.filters, marks: &self.marks, since: &self.said.since, now: self.now };
            gather::plan(&sources, Settings::default(), 0)
        }

        fn plan(&self) -> Plan {
            self.gathered().plan
        }

        fn status(&mut self, calendar: u64, outcome: FetchOutcome) {
            self.overlay.status.retain(|status| status.subscription != calendar);
            self.overlay.status.push(FetchStatus { subscription: calendar, at: now(), outcome });
        }

        /// Another fetch, in which every calendar was read. Returns how many
        /// things have changed.
        fn fetch(&mut self, events: Vec<OverlayEvent>) -> usize {
            self.overlay = Overlay { events, ..Overlay::default() }.covering(Some(Covered { from: date(-60), until: date(400) }));
            for calendar in [UNI, CLUB] {
                self.status(calendar, FetchOutcome::Ok { events: 0, problems: Vec::new(), title: None });
            }
            self.look()
        }

        fn look(&mut self) -> usize {
            let plan = self.plan();
            let now = Said::of(&self.overlay, &self.subscriptions, self.now, &self.said);
            let read = |calendar| self.said.was_read(&self.overlay, calendar);
            let noticed = Look { plan: &plan, marks: &self.marks, filters: &self.filters, subscriptions: &self.subscriptions, until: date(400) }.notice(&self.said, &now, read);
            let after = now.after(&self.said, &self.subscriptions, read);
            self.said = after;
            self.marks.follow(&noticed.moved, &noticed.renamed, &noticed.stands);
            self.marks.changes = noticed.changes;
            let plan = self.plan();
            let along = Look { plan: &plan, marks: &self.marks, filters: &self.filters, subscriptions: &self.subscriptions, until: date(400) }.along(&noticed.went);
            self.write(&along);
            noticed.count
        }

        /// A minute of a day that is counted from the day it is now.
        fn at(&self, day: i32, minute: i32) -> DateTime<Local> {
            at((self.now.date_naive() - now().date_naive()).num_days() as i32 + day, minute.min(DAY - 1))
        }

        /// Carries out what is about tasks and marks, as the board would.
        fn write(&mut self, edits: &[Edit]) {
            let feeds = self.gathered().feeds;
            for edit in edits {
                match edit {
                    Edit::Task { from: Some(from), to: Some(to) } => {
                        let deadline = to.due.map(|(day, minute)| self.at(day, minute));
                        self.items.iter_mut().find(|item| item.id == from.id).unwrap().deadline = deadline;
                    }
                    Edit::Task { from: None, to: Some(to) } => {
                        let id = self.item(&to.name, to.due);
                        let made_of = to.made_of.and_then(|of| if let EventId::Feed(of) = of { feeds.get(&of).cloned() } else { None });
                        let prepares = to.prepares.and_then(|of| if let EventId::Feed(of) = of { feeds.get(&of).cloned() } else { None });
                        self.marks.mark_item(id, |mark| (mark.made_of, mark.prepares) = (made_of, prepares.map(Prepares::Event)));
                    }
                    Edit::Event { from: None, to: Some(to) } => {
                        let id = self.item(&to.title, Some((to.day, to.start)));
                        let item = self.items.last_mut().unwrap();
                        (item.is_event, item.duration_minutes) = (true, Some((to.end - to.start) as u32));
                        let made_of = to.made_of.and_then(|of| if let EventId::Feed(of) = of { feeds.get(&of).cloned() } else { None });
                        self.marks.mark_item(id, |mark| mark.made_of = made_of);
                    }
                    Edit::Event { from: Some(Event { id: EventId::Item(id), .. }), to: Some(to) } => {
                        let deadline = Some(self.at(to.day, to.start));
                        let item = self.items.iter_mut().find(|item| item.id == *id).unwrap();
                        (item.deadline, item.duration_minutes) = (deadline, Some((to.end - to.start) as u32));
                    }
                    Edit::Drop(id) => self.items.retain(|item| item.id != *id),
                    Edit::Sorting { to, .. } => self.marks.sorting = (**to).clone(),
                    Edit::Changes { to, .. } => self.marks.changes.clone_from(to),
                    Edit::Star(EventId::Feed(id), on) => self.marks.mark_event(&feeds[id], |mark| mark.star = Some(*on)),
                    other => panic!("{other:?}"),
                }
            }
        }

        fn item(&mut self, name: &str, due: Option<(i32, i32)>) -> u64 {
            let id = self.items.iter().map(|item| item.id).max().unwrap_or(100) + 1;
            let deadline = due.map(|(day, minute)| self.at(day, minute));
            self.items.push(Active { id, importance: Some(2), time_importance: None, name: name.into(), created: now(), deadline, is_event: false, sessions: Vec::new(), planned_start: None, duration_minutes: None, recurrence: None });
            id
        }

        /// Sorts everything that waits like this, a series as a whole.
        fn sort(&mut self, becomes: Becomes) {
            while let Some(waiting) = self.plan().inbox.into_iter().find(|waiting| !waiting.is_change()) {
                let (edits, _) = self.plan().sort(&waiting, How::from(becomes), false);
                self.write(&edits);
            }
        }

        fn press(&mut self, key: Press) -> String {
            let plan = self.plan();
            let order: Vec<u64> = plan.tasks.iter().map(|task| task.id).collect();
            let scene = Scene { plan: &plan, order: &order, parts: Parts { kinds: true, quiet: true, follow_up: true } };
            if let Act::Edit(edits) = self.desk.press(&scene, key) {
                self.write(&edits);
            }
            let plan = self.plan();
            self.desk.follow(&Scene { plan: &plan, order: &order, parts: Parts { kinds: true, quiet: true, follow_up: true } });
            self.desk.said.as_ref().map_or(String::new(), |said| said.text.clone())
        }

        /// The events of the calendars, with what became of them, and what the
        /// inbox holds.
        fn shows(&self) -> (Vec<String>, Vec<String>) {
            let plan = self.plan();
            let events = plan.events.iter().filter(|event| matches!(event.id, EventId::Feed(_))).map(|event| {
                let change = match event.change {
                    Some(Change::Moved { day, start, end }) => format!(" from {day} {start}-{end}"),
                    Some(Change::Cancelled) => " cancelled".into(),
                    None => String::new(),
                };
                format!("{} {} {}{}{change}", event.day, event.start, event.title, if event.unsorted { " ?" } else { "" })
            });
            let inbox = plan.inbox.iter().map(|waiting| format!("{}{} ×{}", if matches!(waiting.of, Waits::Changed(_)) { "⇄ " } else { "" }, waiting.title, waiting.entries().len()));
            let mut events: Vec<String> = events.collect();
            events.sort();
            (events, inbox.collect())
        }

        fn card(&self, n: usize) -> (String, Vec<String>, Vec<&'static str>) {
            let card = inbox::card(&self.plan(), n, None).unwrap();
            assert_eq!((card.note.as_str(), card.warns), ("changed by the calendar", true));
            (card.title, card.why.iter().map(|words| words.iter().map(|(_, text)| text.as_str()).collect()).collect(), card.answers.iter().map(|(key, _)| *key).collect())
        }
    }

    fn strings(all: &[&str]) -> Vec<String> {
        all.iter().map(|text| (*text).to_string()).collect()
    }

    /// A lecture that was accepted is moved: it stands where it is now, it says
    /// where it was, and the inbox has it first. Its prep task goes along.
    #[test]
    fn a_moved_lecture_is_noticed() {
        let lecture = |day, start| event(UNI, day, start, start + 105, "ABC-D1234, Navigation, spring 1.1.-1.5.2027 - Lecture - All - Dome");
        let mut table = Table::new(vec![lecture(3, 600), lecture(10, 600), event(CLUB, 4, 900, 960, "Something new")]);
        table.write(&[Edit::Sorting { from: Default::default(), to: std::rc::Rc::new(table.plan().sorting.as_ref().clone()) }]);
        let waiting = table.plan().inbox[0].clone();
        let (edits, _) = table.plan().sort(&waiting, How { estimate: 60, ..Becomes::Both.into() }, false);
        table.write(&edits);
        assert_eq!(table.plan().tasks[0].due, Some((3, 600)));

        assert_eq!(table.fetch(vec![lecture(4, 720), lecture(10, 600), event(CLUB, 4, 900, 960, "Something new")]), 1);
        assert_eq!(table.shows(), (strings(&["10 600 Navigation · Lecture", "4 720 Navigation · Lecture from 3 600-705", "4 900 Something new ?"]), strings(&["⇄ Navigation · Lecture ×1", "Something new ×1"])));
        let task = &table.plan().tasks[0];
        assert_eq!((task.due, task.prepares), (Some((4, 720)), Some(table.plan().inbox[0].first())), "its prep task goes along");
        let (title, why, keys) = table.card(0);
        assert_eq!(title, "Navigation · Lecture · now Tue 22 Dec 12:00–13:45");
        assert_eq!(why, ["Moved by the calendar. It was Mon 21 Dec 10:00–11:45; that time is free again.", "Its prep task is now due Tue 22 12:00."]);
        assert_eq!(keys, ["Enter"]);
        // The same fetch again says nothing more, and it was seen with Enter.
        assert_eq!(table.look(), 0);
        table.press(Press::Key('i'));
        assert_eq!(table.press(Press::Enter), "Seen: Navigation · Lecture");
        assert_eq!(table.shows(), (strings(&["10 600 Navigation · Lecture", "4 720 Navigation · Lecture", "4 900 Something new ?"]), strings(&["Something new ×1"])));
    }

    /// A deadline that passes before anybody has sorted it goes on waiting, for
    /// it may still be open. An event that is over does not, nor does what was
    /// over when its calendar was first looked at here.
    #[test]
    fn a_deadline_that_passes_goes_on_waiting() {
        let all = vec![event(UNI, -1, 720, 720, "Essay is due"), event(UNI, 1, 720, 720, "Quiz is due"), event(UNI, 1, 600, 660, "Seminar"), event(UNI, 9, 960, 960, "Report is due")];
        let mut table = Table::new(all.clone());
        assert_eq!(table.shows().1, strings(&["Seminar ×1", "Quiz ×1", "Report ×1"]));
        table.now = at(3, 600);
        assert_eq!(table.shows().1, strings(&["Quiz ×1", "Report ×1"]), "two days late");
        // The same when the calendars are read again, also one that is new.
        table.subscriptions.push(Subscription { id: 11, name: "New".into(), ..table.subscriptions[0].clone() });
        assert_eq!(table.fetch([all, vec![event(11, 2, 720, 720, "Old essay is due"), event(11, 4, 720, 720, "New essay is due")]].concat()), 0);
        assert_eq!(table.shows().1, strings(&["Quiz ×1", "New essay ×1", "Report ×1"]));
        // It is not on the board any more, so nothing comes to the front; and it
        // can still become a task, an overdue one.
        table.press(Press::Key('i'));
        assert_eq!(table.desk.shown(&table.plan()).front, None);
        assert_eq!(inbox::card(&table.plan(), 0, None).unwrap().title, "Quiz · due Sat 19 Dec 12:00");
        table.press(Press::Key('t'));
        assert_eq!(table.press(Press::Enter), "Added: Quiz · remembered for this kind");
        assert_eq!(table.plan().tasks.iter().map(|task| (task.name.as_str(), task.due)).collect::<Vec<_>>(), [("Quiz", Some((-2, 720)))]);
        assert_eq!(table.shows().1, strings(&["New essay ×1", "Report ×1"]));
    }

    /// A cancelled one stays, struck through and without its time, until that
    /// was seen; and if its calendar has it again before that, nothing was.
    #[test]
    fn a_cancelled_event_takes_no_time() {
        let all = vec![event(CLUB, 2, 1080, 1200, "Training"), event(CLUB, 9, 1080, 1200, "Training"), event(CLUB, 5, 600, 660, "Yard work")];
        let mut table = Table::new(all.clone());
        table.sort(Becomes::Attend);
        assert_eq!(table.fetch(vec![all[1].clone(), all[2].clone()]), 1);
        assert_eq!(table.shows(), (strings(&["2 1080 Training cancelled", "5 600 Yard work", "9 1080 Training"]), strings(&["⇄ Training ×1"])));
        assert!(table.plan().timed(2).next().is_none(), "its time is free");
        assert_eq!(table.fetch(all.clone()), 0, "it is back");
        assert_eq!(table.shows(), (strings(&["2 1080 Training", "5 600 Yard work", "9 1080 Training"]), vec![]));

        table.fetch(vec![all[1].clone(), all[2].clone()]);
        let (title, why, keys) = table.card(0);
        assert_eq!((title.as_str(), why[0].as_str(), keys), ("Training · cancelled", "Cancelled by the calendar. Its time, Sun 20 Dec 18:00–20:00, is free again.", vec!["Enter", "m"]));
        table.press(Press::Key('i'));
        assert_eq!(table.press(Press::Key('x')), "", "no other key does anything");
        assert_eq!(table.press(Press::Enter), "Taken off the board: Training");
        assert_eq!(table.shows(), (strings(&["5 600 Yard work", "9 1080 Training"]), vec![]));
        assert_eq!(table.look(), 0, "it is not asked about again");

        // Or it is kept as the user's own.
        table.fetch(vec![all[1].clone()]);
        table.press(Press::Key('i'));
        assert_eq!(table.press(Press::Key('m')), "Kept as your own event: Yard work");
        assert_eq!(table.shows(), (strings(&["9 1080 Training"]), vec![]));
        assert_eq!(table.plan().events.iter().filter(|event| event.id == EventId::Item(101)).map(|event| (event.day, event.start, event.end, event.title.as_str())).collect::<Vec<_>>(), [(5, 600, 660, "Yard work")]);
    }

    /// Everything that is known of an entry goes along when it is moved: that
    /// it was skipped or hidden, a star, and the decision for it alone. Nothing
    /// that was skipped comes back.
    #[test]
    fn what_is_known_goes_along() {
        let all = [event(CLUB, 2, 600, 660, "Skipped"), event(CLUB, 3, 600, 660, "Hidden"), event(CLUB, 4, 600, 660, "Starred"), event(CLUB, 6, 600, 660, "Waiting")];
        let mut table = Table::new(all.to_vec());
        for becomes in [Becomes::Skip, Becomes::Attend, Becomes::Attend] {
            let (edits, _) = table.plan().sort(&table.plan().inbox[0], How::from(becomes), true);
            table.write(&edits);
        }
        table.marks.mark_event(&name(CLUB, 3, 600, "Hidden"), |mark| mark.hidden = true);
        table.marks.mark_event(&name(CLUB, 4, 600, "Starred"), |mark| mark.star = Some(true));
        let later = |event: &OverlayEvent| OverlayEvent { day: event.day + chrono::Duration::days(1), ..event.clone() };
        assert_eq!(table.fetch(all.iter().map(later).collect()), 1, "only what was accepted and is shown is told");
        assert_eq!(table.shows(), (strings(&["5 600 Starred from 4 600-660", "7 600 Waiting ?"]), strings(&["⇄ Starred ×1", "Waiting ×1"])));
        assert!(table.marks.of_event(&name(CLUB, 4, 600, "Hidden")).hidden && table.plan().events.iter().any(|event| event.star));
        assert!(table.marks.sorting.decided.iter().any(|decided| decided.which == Which::One(name(CLUB, 3, 600, "Skipped"))));
    }

    /// Another room, or some more words, make no other event of it; another
    /// name at the same time does.
    #[test]
    fn a_new_name_at_the_same_time() {
        let lecture = |room: &str| event(UNI, 3, 600, 705, &format!("ABC-D1234, Navigation, spring 1.1.-1.5.2027 - Lecture - All - {room}"));
        let mut table = Table::new(vec![lecture("Dome"), event(CLUB, 4, 600, 660, "Meeting with Bob"), event(CLUB, 5, 600, 660, "Dentist")]);
        for _ in 0..3 {
            let (edits, _) = table.plan().sort(&table.plan().inbox[0], Becomes::Attend.into(), false);
            table.write(&edits);
        }
        assert_eq!(table.fetch(vec![lecture("Annex"), event(CLUB, 4, 600, 660, "Meeting with Bob and Ann"), event(CLUB, 5, 600, 660, "Lunch 7")]), 1);
        assert_eq!(table.shows(), (strings(&["3 600 Navigation · Lecture", "4 600 Meeting with Bob and Ann", "5 600 Dentist cancelled", "5 600 Lunch 7 ?"]), strings(&["⇄ Dentist ×1", "Lunch 7 ×1"])));
    }

    /// A whole term that is moved is one thing to look at. When it only begins
    /// a week later, one is cancelled, and the new last one was decided long
    /// ago.
    #[test]
    fn a_term_is_moved_as_a_whole() {
        let term = |weeks: std::ops::Range<i32>, day: i32, start: i32| weeks.map(|week| event(UNI, 7 * week + day, start, start + 90, "Seminar")).collect::<Vec<_>>();
        let mut table = Table::new(term(0..12, 3, 600));
        table.sort(Becomes::Attend);
        assert_eq!(table.fetch(term(0..12, 4, 720)), 12);
        assert_eq!(table.shows().1, ["⇄ Seminar ×12"]);
        let (title, why, _) = table.card(0);
        assert_eq!(title, "Seminar · now Tue 22 Dec 12:00–13:30 · and 11 more");
        assert_eq!(why[0], "Moved by the calendar. It was Mon 21 Dec 10:00–11:30; that time is free again. The 11 after it moved the same way.");
        // Moved once more before that was seen: it says where it was at first.
        table.fetch(term(0..12, 5, 720));
        assert_eq!(table.card(0).1[0], why[0]);
        // And back again: nothing has changed.
        table.fetch(term(0..12, 3, 600));
        assert_eq!((table.shows().1, table.marks.changes.len()), (vec![], 0));
        assert_eq!(table.fetch(term(1..13, 3, 600)), 1);
        assert_eq!(table.shows().1, ["⇄ Seminar ×1"]);
        assert_eq!(table.card(0).0, "Seminar · cancelled");
        // Three that are cancelled are one thing as well.
        assert_eq!(table.fetch(term(4..13, 3, 600)), 3);
        assert_eq!(table.card(0).1[0], "Cancelled by the calendar. Its time, Mon 21 Dec 10:00–11:30, is free again. The 3 after it are cancelled as well.");
        table.press(Press::Key('i'));
        assert_eq!(table.press(Press::Enter), "Taken off the board: Seminar and 3 more");
        assert_eq!(table.shows().1, Vec::<String>::new());
    }

    /// A deadline takes the task along that was made of it, unless the user has
    /// given that another one, which is said. When the deadline is gone the
    /// task stays until the user has decided.
    #[test]
    fn a_deadline_takes_its_task_along() {
        let quiz = |n: i32, day, start| event(UNI, day, start, start + 15, &format!("Quiz {n} closes"));
        let mut table = Table::new(vec![quiz(1, 5, 1080), quiz(2, 12, 1439)]);
        table.sort(Becomes::Task);
        table.items[1].name = "Second quiz".into();
        assert_eq!(table.plan().tasks.iter().map(|task| task.due).collect::<Vec<_>>(), [Some((5, 1080)), Some((12, DAY))]);
        assert_eq!(table.fetch(vec![quiz(1, 4, 720), quiz(2, 14, 1439)]), 2);
        assert_eq!(table.plan().tasks.iter().map(|task| task.due).collect::<Vec<_>>(), [Some((4, 720)), Some((14, DAY))]);
        assert_eq!(table.shows(), (vec![], strings(&["⇄ Quiz 1 ×1", "⇄ Second quiz ×1"])));
        let (title, why, keys) = table.card(0);
        assert_eq!((title.as_str(), why[0].as_str(), keys), ("Quiz 1 · now due Tue 22 12:00", "The calendar moved the deadline: it was Wed 23 Dec 18:00, so 1 day earlier.", vec!["Enter", "p"]));
        assert_eq!(table.card(1).1[0], "The calendar moved the deadline: it was Wed 30 Dec, so 2 days later.");

        // The user has set another deadline: it stays.
        table.items[0].deadline = Some(at(3, 600));
        table.fetch(vec![quiz(1, 2, 720), quiz(2, 14, 1439)]);
        assert_eq!(table.plan().tasks[0].due, Some((3, 600)));
        let (title, why, _) = table.card(0);
        assert_eq!(title, "Quiz 1 · now due Sun 20 12:00");
        assert_eq!(why[..2], ["The calendar moved the deadline: it was Wed 23 Dec 18:00, so 3 days earlier.", "The task keeps the deadline you gave it, Mon 21 10:00."]);

        // Both are gone.
        assert_eq!(table.fetch(vec![event(UNI, 1, 600, 660, "Else")]), 2);
        let (title, why, keys) = table.card(0);
        assert_eq!((title.as_str(), why[0].as_str(), keys), ("Quiz 1 · deadline removed", "The calendar no longer lists this deadline. The task stays until you say.", vec!["Enter", "Del"]));
        table.press(Press::Key('i'));
        assert_eq!(table.press(Press::Enter), "Kept without a deadline: Quiz 1");
        assert_eq!(table.press(Press::Remove), "Dropped: Second quiz");
        assert_eq!(table.plan().tasks.iter().map(|task| (task.name.as_str(), task.due)).collect::<Vec<_>>(), [("Quiz 1", None)]);
        // Should the calendar list it again, it is asked about.
        assert_eq!(table.fetch(vec![quiz(1, 2, 720), event(UNI, 1, 600, 660, "Else")]), 0);
        assert_eq!(table.shows().1, ["Else ×1", "Quiz 1 ×1"]);
    }

    /// An event that was made of a deadline moves with it as long as it ends
    /// there.
    #[test]
    fn an_event_made_of_a_deadline_goes_along() {
        let due = |day| event(UNI, day, 960, 975, "Group talk is due");
        let mut table = Table::new(vec![due(5)]);
        let (edits, _) = table.plan().sort(&table.plan().inbox[0], How { length: 90, ..Becomes::Event.into() }, false);
        table.write(&edits);
        let own = |table: &Table| table.plan().events.iter().filter(|event| event.made_of.is_some()).map(|event| (event.day, event.start, event.end)).collect::<Vec<_>>();
        assert_eq!(own(&table), [(5, 870, 960)]);
        assert_eq!((table.fetch(vec![due(6)]), own(&table)), (1, vec![(6, 870, 960)]));
        assert_eq!(table.card(0).1[1], "Your event is Thu 24 Dec 14:30–16:00.");
        // Kept on a quarter of an hour, it still goes along.
        table.items[0].duration_minutes = Some(80);
        assert_eq!((table.fetch(vec![due(8)]), own(&table)), (1, vec![(8, 880, 960)]));
        // The user has moved it: now it stays.
        table.items[0].duration_minutes = Some(90);
        table.items[0].deadline = Some(at(6, 600));
        assert_eq!((table.fetch(vec![due(7)]), own(&table)), (1, vec![(6, 600, 690)]));
    }

    /// A server that is down cancels nothing, nor does one that has suddenly
    /// nothing to say, or a calendar that could not be read whole. What has
    /// changed meanwhile is noticed when it is back.
    #[test]
    fn an_outage_cancels_nothing() {
        let all: Vec<OverlayEvent> = (1..6).map(|day| event(CLUB, day, 1080, 1200, &format!("Training {}", ["one", "two", "three", "four", "five"][day as usize - 1]))).collect();
        let mut table = Table::new(all.clone());
        table.sort(Becomes::Attend);
        assert_eq!((table.fetch(vec![]), table.shows()), (0, (vec![], vec![])), "it has nothing to say");
        table.overlay.events = all[1..].to_vec();
        table.status(CLUB, FetchOutcome::Failed { why: "no answer".into() });
        assert_eq!(table.look(), 0);
        table.status(CLUB, FetchOutcome::Ok { events: 4, problems: vec![format!("{}1 event", taskdeck_core::overlay::CUT_NOTE)], title: None });
        assert_eq!(table.look(), 0);
        table.subscriptions[1].enabled = false;
        assert_eq!((table.look(), table.shows().0.len()), (0, 0));
        table.subscriptions[1].enabled = true;
        assert_eq!((table.fetch(all[1..].to_vec()), table.shows().1), (1, strings(&["⇄ Training one ×1"])));
        // A calendar that is taken off the list takes its changes with it.
        table.subscriptions.pop();
        assert_eq!((table.look(), table.marks.changes.len()), (0, 0));
    }

    /// Two that are looked for find each their own, and as quickly as may be:
    /// a daily event of a whole year is another hour.
    #[test]
    fn a_daily_event_is_moved_at_once() {
        let every_day = |start: i32| (0..380).map(|day| event(CLUB, day + 1, start, start + 30, "Stand-up")).collect::<Vec<_>>();
        let mut table = Table::new(every_day(540));
        table.sort(Becomes::Attend);
        assert_eq!(table.fetch(every_day(600)), 380);
        assert!(table.marks.changes.iter().all(|changed| changed.was == Some(When(changed.entry.day, 540, 570)) && changed.entry.start == 600));
        assert_eq!(table.shows().1, ["⇄ Stand-up ×380"]);
    }

    /// In another time zone everything stands at another time. That is no
    /// change, but what is known goes along.
    #[test]
    fn a_journey_moves_nothing() {
        let all = |hours: i32| vec![event(CLUB, 2, 600 + 60 * hours, 660 + 60 * hours, "Skipped"), event(CLUB, 3, 600 + 60 * hours, 660 + 60 * hours, "Lunch"), event(CLUB, 9, 600 + 60 * hours, 660 + 60 * hours, "Lunch")];
        let mut table = Table::new(all(0));
        for becomes in [Becomes::Skip, Becomes::Attend] {
            let (edits, _) = table.plan().sort(&table.plan().inbox[0], How::from(becomes), false);
            table.write(&edits);
        }
        table.said.zones.get_mut(&CLUB).unwrap().0 += 60;
        assert_eq!(table.fetch(all(-1)), 0);
        assert_eq!(table.shows(), (strings(&["3 540 Lunch", "9 540 Lunch"]), vec![]));
        assert_eq!(table.fetch(all(0)), 2, "from then on in the same zone");
    }

    /// What another calendar still has was not cancelled; what the app's
    /// filters hide is not told; what is over, or was only read for the days
    /// before, is not asked about.
    #[test]
    fn what_nobody_has_to_look_at() {
        let title = "ABC-D1234, Navigation, spring 1.1.-1.5.2027 - Lecture - All - Dome";
        let mut table = Table::new(vec![event(UNI, 3, 600, 705, title), event(CLUB, 3, 600, 705, title), event(CLUB, 0, 480, 540, "Over"), event(CLUB, 4, 600, 660, "Loud thing"), event(CLUB, 500, 600, 660, "Far off")]);
        table.sort(Becomes::Attend);
        table.filters.feeds.insert(CLUB, FeedFilter { titles: vec!["Loud thing".into()], ..FeedFilter::default() });
        assert_eq!(table.fetch(vec![event(CLUB, 3, 600, 705, title)]), 0);
        assert_eq!(table.shows(), (strings(&["3 600 Navigation · Lecture"]), vec![]));
        // One that is over meanwhile does not have to be looked at any more.
        table.marks.changes = vec![Changed { entry: name(CLUB, -1, 600, "Yesterday"), end: 660, was: None }];
        assert_eq!((table.look(), table.marks.changes.len()), (0, 0));
    }

    /// What is written is read back as it was, and what cannot be read is
    /// nothing.
    #[test]
    fn what_was_said_is_read_back() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Said::read(dir.path()), Ok(Said::default()));
        let table = Table::new(vec![event(UNI, 3, 600, 705, "Lecture"), event(UNI, 10, 600, 705, "Lecture"), event(CLUB, 4, 1320, 1440, "Late"), event(CLUB, 5, 0, 60, "Late"), OverlayEvent { all_day: true, end: DAY, ..event(CLUB, 6, 0, DAY, "Trip") }]);
        table.said.save(dir.path()).unwrap();
        assert_eq!(std::fs::read_to_string(dir.path().join(SAID_FILE)).unwrap(), format!(r#"{{"zones":{{"7":{0:?},"9":{0:?}}},"since":{1},"calendars":{{"7":{{"Lecture":[["2026-12-21",600,705],["2026-12-28",600,705]]}},"9":{{"Late":[["2026-12-22",1320,1500]],"Trip":[["2026-12-24",0,1440]]}}}}}}"#, <[i32; 2]>::from(table.said.zones[&UNI]), serde_json::to_string(&table.said.since).unwrap()).replace(", ", ","));
        assert_eq!(Said::read(dir.path()).as_ref(), Ok(&table.said));
        std::fs::write(dir.path().join(SAID_FILE), "{").unwrap();
        assert_eq!(Said::read(dir.path()), Ok(Said::default()));
        // A calendar with a role other than usual says the same.
        let mut table = table;
        table.marks.sorting.calendars.insert(CLUB, OfCalendar { role: Role::Show, ..OfCalendar::default() });
        assert_eq!(table.look(), 0);
    }
}

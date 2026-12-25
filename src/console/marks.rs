//! What this desktop knows of the board beyond the board's own format
//! (CONSOLE, DOCUMENTATION.md §14.19): that a block was done or may lie under
//! an event, which one the planner made, what is a landmark, and what of the
//! calendars is only a backdrop or not shown. It is kept in a file of its own
//! beside `feed-filters.json` and never leaves this computer: the board's
//! format, the sync and the phone do not know it.
//!
//! A mark names a block by its item and its time. When a block of that time is
//! no longer there, someone has moved it, here on the other screen or on the
//! phone, and the mark is of no use any more.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};

use super::{Rolled, gather};
pub use crate::plan::sorting::{FeedEvent, OfEvent};
use crate::plan::sorting::{Changed, Series, Sorting, Which};
use crate::plan::{Block, ByHand, Event, EventId, JOB, OldPlan, Why};
use crate::planner;
use crate::tasks::{Active, Session};

/// The file, in the data folder.
pub const MARKS_FILE: &str = "desktop-marks.json";

/// How long marks of what has left the board are kept, in days: as far back
/// as the board looks, and some more to put something back.
const KEPT: i64 = 90;

/// Everything that is marked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks {
    /// When this screen was first used. What ended before counts as done:
    /// nobody has to answer for weeks that are over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<DateTime<Local>>,
    blocks: Vec<BlockMark>,
    items: BTreeMap<u64, ItemMark>,
    events: Vec<EventMark>,
    /// Days that were settled by hand.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    days: BTreeMap<NaiveDate, ByHand>,
    /// What the last resets of the whole plan replaced, the newest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    replaced: Vec<Replaced>,
    /// What was decided about the calendars and what is in them.
    #[serde(skip_serializing_if = "is_empty")]
    pub sorting: Sorting,
    /// What the calendars have changed of that since, until it was seen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<Changed>,
    /// The windows of the board that are rolled up.
    #[serde(skip_serializing_if = "is_empty")]
    pub rolled: Rolled,
}

/// A plan that a reset has replaced.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Replaced {
    /// When, in milliseconds: what it is known by.
    at: i64,
    blocks: Vec<BlockMark>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct BlockMark {
    item: u64,
    start: DateTime<Local>,
    minutes: u32,
    #[serde(flatten)]
    of: OfBlock,
}

/// What is known of a block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfBlock {
    /// The user said it was done.
    #[serde(skip_serializing_if = "is_off")]
    pub done: bool,
    /// An event lies on it, and the user said to leave it there.
    #[serde(skip_serializing_if = "is_off")]
    pub kept: bool,
    /// The planner made it, and why it is where it is.
    #[serde(skip_serializing_if = "is_off")]
    pub planner: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Why>,
    /// The reset it came with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset: Option<i64>,
}

impl OfBlock {
    pub fn of(block: &Block) -> OfBlock {
        OfBlock { done: block.done, kept: block.kept, planner: block.by_planner, why: block.why, reset: block.reset }
    }

    pub fn put_on(self, block: &mut Block) {
        (block.done, block.kept, block.by_planner, block.why, block.reset) = (self.done, self.kept, self.planner, self.why, self.reset);
    }
}

/// What is known of an item of the board.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemMark {
    #[serde(skip_serializing_if = "is_off")]
    pub star: bool,
    /// An event of the user's own that takes no time.
    #[serde(skip_serializing_if = "is_off")]
    pub backdrop: bool,
    /// The job's: a task that belongs into its hours, or a meeting of it.
    #[serde(skip_serializing_if = "is_off")]
    pub job: bool,
    /// The event a task prepares for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prepares: Option<Prepares>,
    /// The entry of a calendar that it was made of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_of: Option<FeedEvent>,
}

/// An event a task prepares for: an item of the board, or one of a calendar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prepares {
    Item(u64),
    Event(FeedEvent),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct EventMark {
    #[serde(flatten)]
    event: FeedEvent,
    #[serde(flatten)]
    of: OfEvent,
}

/// What is in a file; `None` where there is none. One that another program
/// holds for a moment is tried again.
pub(super) fn read_if_there(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let mut tries = 0;
    loop {
        match std::fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) if tries == 5 => return Err(error.to_string()),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(40)),
        }
        tries += 1;
    }
}

fn is_off(mark: &bool) -> bool {
    !mark
}

fn is_empty<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

impl Marks {
    /// No marks yet, on a screen first used at `now`.
    pub fn from(now: DateTime<Local>) -> Marks {
        Marks { since: Some(now), ..Marks::default() }
    }

    /// This desktop's marks. Without a file there are none; one that says
    /// nothing is kept aside once, and the board begins without marks. An error
    /// is a file that is there and cannot be opened: it must not be written
    /// over.
    pub fn read(data_dir: &Path) -> Result<Marks, String> {
        let path = data_dir.join(MARKS_FILE);
        let Some(bytes) = read_if_there(&path)? else { return Ok(Marks::default()) };
        Ok(serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            let aside = data_dir.join(format!("{MARKS_FILE}.unreadable"));
            if !aside.exists() {
                let _ = std::fs::write(aside, &bytes);
            }
            Marks::default()
        }))
    }

    /// Writes them, in one piece or not at all.
    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        crate::subscriptions::write_atomically(data_dir, MARKS_FILE, &text).map_err(|error| error.to_string())
    }

    pub fn of_block(&self, item: u64, session: &Session) -> OfBlock {
        self.blocks.iter().find(|mark| mark.item == item && mark.start == session.start && mark.minutes == session.minutes).map(|mark| mark.of).unwrap_or_default()
    }

    /// Forgets what was known of a block of this time.
    pub fn clear_block(&mut self, item: u64, start: DateTime<Local>, minutes: u32) {
        self.blocks.retain(|mark| (mark.item, mark.start, mark.minutes) != (item, start, minutes));
    }

    pub fn mark_block(&mut self, item: u64, start: DateTime<Local>, minutes: u32, of: OfBlock) {
        self.clear_block(item, start, minutes);
        if of != OfBlock::default() {
            self.blocks.push(BlockMark { item, start, minutes, of });
        }
    }

    pub fn of_item(&self, item: u64) -> ItemMark {
        self.items.get(&item).cloned().unwrap_or_default()
    }

    /// Forgets all that was known of an item.
    pub fn clear_item(&mut self, item: u64) {
        self.items.remove(&item);
    }

    pub fn mark_item(&mut self, item: u64, change: impl FnOnce(&mut ItemMark)) {
        let mark = self.items.entry(item).or_default();
        change(mark);
        if *mark == ItemMark::default() {
            self.items.remove(&item);
        }
    }

    /// The items of the board that something is known of.
    pub fn items(&self) -> impl Iterator<Item = (u64, &ItemMark)> {
        self.items.iter().map(|(id, mark)| (*id, mark))
    }

    /// Entries of the calendars are at another time now, or have another name,
    /// and so have whole series: everything that is known of them goes along.
    pub fn follow(&mut self, moved: &[(FeedEvent, FeedEvent)], renamed: &[(Series, Series)]) {
        // Where something comes to stand in the place of another, that one's
        // decision is over.
        let from: std::collections::HashSet<&FeedEvent> = moved.iter().map(|(from, _)| from).collect();
        let taken: std::collections::HashSet<&FeedEvent> = moved.iter().map(|(_, to)| to).filter(|to| !from.contains(to)).collect();
        self.events.retain(|mark| !taken.contains(&mark.event));
        self.sorting.decided.retain(|decided| !matches!(&decided.which, Which::One(event) if taken.contains(event)));
        let to: std::collections::HashMap<&FeedEvent, &FeedEvent> = moved.iter().map(|(from, to)| (from, to)).collect();
        let follow = |event: &mut FeedEvent| {
            if let Some(to) = to.get(event) {
                event.clone_from(to);
            }
        };
        self.events.iter_mut().for_each(|mark| follow(&mut mark.event));
        for mark in self.items.values_mut() {
            mark.made_of.iter_mut().for_each(follow);
            if let Some(Prepares::Event(event)) = &mut mark.prepares {
                follow(event);
            }
        }
        for decided in &mut self.sorting.decided {
            if let Which::One(event) = &mut decided.which {
                follow(event);
            }
        }
        for (old, new) in renamed {
            let of = |series: &Series| self.sorting.decided.iter().position(|decided| decided.which == Which::All(series.clone()));
            if let (Some(at), None) = (of(old), of(new)) {
                self.sorting.decided[at].which = Which::All(new.clone());
            }
        }
    }

    /// The events of the calendars that something is known of.
    pub fn events(&self) -> impl Iterator<Item = (&FeedEvent, OfEvent)> {
        self.events.iter().map(|mark| (&mark.event, mark.of))
    }

    pub fn of_event(&self, event: &FeedEvent) -> OfEvent {
        self.events.iter().find(|mark| mark.event == *event).map(|mark| mark.of).unwrap_or_default()
    }

    pub fn mark_event(&mut self, event: &FeedEvent, change: impl FnOnce(&mut OfEvent)) {
        let mut of = self.of_event(event);
        change(&mut of);
        self.events.retain(|mark| mark.event != *event);
        if of != OfEvent::default() {
            self.events.push(EventMark { event: event.clone(), of });
        }
    }

    /// What of a day was settled by hand.
    pub fn settle(&mut self, date: NaiveDate, by_hand: &ByHand) {
        if *by_hand == ByHand::default() {
            self.days.remove(&date);
        } else {
            self.days.insert(date, by_hand.clone());
        }
    }

    pub fn settled(&self) -> impl Iterator<Item = (NaiveDate, &ByHand)> {
        self.days.iter().map(|(date, by_hand)| (*date, by_hand))
    }

    /// Keeps the plans that resets have replaced. Their days are counted from
    /// `today`.
    pub fn keep_plans(&mut self, plans: &[OldPlan], today: NaiveDate) {
        let kept = |block: &Block| {
            let start = planner::resolve_on_day(today + Duration::days(i64::from(block.day)), block.start)?;
            Some(BlockMark { item: block.task, start, minutes: block.minutes().unsigned_abs(), of: OfBlock::of(block) })
        };
        self.replaced = plans.iter().map(|plan| Replaced { at: plan.id, blocks: plan.blocks.iter().filter_map(kept).collect() }).collect();
    }

    pub fn kept_plans(&self, today: NaiveDate) -> Vec<OldPlan> {
        let plan = |replaced: &Replaced| {
            let (day, minute) = gather::moment(today, DateTime::from_timestamp_millis(replaced.at)?.with_timezone(&Local));
            let blocks = replaced.blocks.iter().map(|mark| {
                let (day, start) = gather::moment(today, mark.start);
                let mut block = Block::new(0, mark.item, day, start, start + mark.minutes as i32);
                mark.of.put_on(&mut block);
                block
            });
            Some(OldPlan { id: replaced.at, day, minute, blocks: blocks.collect() })
        };
        self.replaced.iter().filter_map(plan).collect()
    }

    /// How many events of the calendars are not shown.
    pub fn hidden(&self) -> usize {
        self.events.iter().filter(|mark| mark.of.hidden).count()
    }

    /// Shows them all again.
    pub fn show_hidden(&mut self) {
        for mark in &mut self.events {
            mark.of.hidden = false;
        }
        self.events.retain(|mark| mark.of != OfEvent::default());
    }

    /// Puts what is known of it on an event of the user's own.
    pub fn put_on(&self, event: &mut Event) {
        let EventId::Item(id) = event.id else { return };
        let of = self.of_item(id);
        event.star = of.star;
        event.backdrop |= of.backdrop;
        if of.job {
            event.calendar = JOB;
        }
    }

    /// Forgets the marks that no longer mean anything: of blocks an item on
    /// the board no longer has, and of what was over long ago.
    pub fn tidy(&mut self, items: &[Active], now: DateTime<Local>) {
        let old = now - Duration::days(KEPT);
        self.blocks.retain(|mark| {
            let there = |item: &Active| item.sessions.iter().any(|session| session.start == mark.start && session.minutes == mark.minutes);
            match items.iter().find(|item| item.id == mark.item) {
                Some(item) => there(item),
                // It may be put back.
                None => mark.start > old,
            }
        });
        self.events.retain(|mark| mark.event.day > old.date_naive());
        self.sorting.decided.retain(|decided| !matches!(&decided.which, Which::One(event) if event.day <= old.date_naive()));
        self.days.retain(|date, _| *date > old.date_naive());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(day: u32, hour: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, day, hour, 0, 0).single().unwrap()
    }

    fn lecture() -> FeedEvent {
        FeedEvent { calendar: 7, title: "Lecture".into(), day: NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(), start: 600, nth: 0 }
    }

    /// What is marked is read back from the file as it was; without one, and
    /// with one that says nothing, there are no marks.
    #[test]
    fn marks_are_kept_in_their_file() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Marks::read(dir.path()), Ok(Marks::default()));
        let mut marks = Marks::from(at(1, 8));
        marks.mark_block(3, at(17, 9), 60, OfBlock { done: true, ..OfBlock::default() });
        marks.mark_block(3, at(21, 9), 45, OfBlock { planner: true, why: Some(Why::Pace), ..OfBlock::default() });
        marks.mark_item(8, |mark| mark.star = true);
        marks.mark_event(&lecture(), |mark| mark.backdrop = Some(false));
        marks.save(dir.path()).unwrap();
        assert_eq!(Marks::read(dir.path()).as_ref(), Ok(&marks));
        assert!(marks.of_block(3, &Session { start: at(17, 9), minutes: 60 }).done);
        assert_eq!(marks.of_block(3, &Session { start: at(17, 9), minutes: 45 }), OfBlock::default(), "another length is another block");
        std::fs::write(dir.path().join(MARKS_FILE), b"{ not json, \xff\xfe").unwrap();
        assert_eq!(Marks::read(dir.path()), Ok(Marks::default()));
        assert_eq!(std::fs::read(dir.path().join(format!("{MARKS_FILE}.unreadable"))).unwrap(), b"{ not json, \xff\xfe", "it is kept aside");
    }

    /// A file that is there and cannot be opened is not the same as none: what
    /// is in it would be written over.
    #[test]
    fn a_file_that_cannot_be_opened_is_no_empty_one() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(MARKS_FILE)).unwrap();
        assert!(Marks::read(dir.path()).is_err());
    }

    /// Unmarking leaves nothing behind.
    #[test]
    fn what_is_taken_back_is_gone() {
        let mut marks = Marks::default();
        marks.mark_block(3, at(17, 9), 60, OfBlock { done: true, ..OfBlock::default() });
        marks.mark_block(3, at(17, 9), 60, OfBlock::default());
        marks.mark_item(8, |mark| mark.star = true);
        marks.mark_item(8, |mark| mark.star = false);
        marks.mark_event(&lecture(), |mark| mark.hidden = true);
        assert_eq!(marks.hidden(), 1);
        marks.show_hidden();
        assert_eq!(marks, Marks::default());
    }

    /// Marks of blocks that were moved elsewhere go; those of a finished task
    /// stay a while, for it may be put back.
    #[test]
    fn marks_without_a_block_are_forgotten() {
        let mut item = Active {
            id: 3, importance: None, time_importance: None, name: "report".into(), created: at(1, 9), deadline: None, is_event: false,
            sessions: vec![Session { start: at(17, 9), minutes: 60 }], planned_start: None, duration_minutes: None, recurrence: None,
        };
        let mut marks = Marks::default();
        let done = OfBlock { done: true, ..OfBlock::default() };
        for (id, day) in [(3, 17), (3, 16), (4, 10)] {
            marks.mark_block(id, at(day, 9), 60, done);
        }
        marks.mark_block(5, at(1, 9) - Duration::days(120), 60, done);
        marks.tidy(&[item.clone()], at(18, 13));
        assert_eq!(marks.blocks.iter().map(|mark| (mark.item, mark.start)).collect::<Vec<_>>(), [(3, at(17, 9)), (4, at(10, 9))]);
        item.sessions[0].minutes = 90;
        marks.tidy(&[item], at(18, 13));
        assert_eq!(marks.blocks.len(), 1);
    }
}

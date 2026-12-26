//! Carries out on the real board what the main screen asks for
//! ([`Edit`]): what the board knows through `Deck::apply`, each a durable
//! command of its own, and the rest as marks of this desktop.
//!
//! The screen names a block by its task and its time, so nothing here depends
//! on where in its task a block stands, which shifts when another goes.

use std::collections::HashMap;

use chrono::{DateTime, Days, Local, NaiveDate, Timelike};

use super::gather::{event_of, horizon_level, routine_of, task_of};
use super::marks::{FeedEvent, Marks, OfBlock, Prepares};
use crate::archive::Archived;
use crate::board::{BoardError, Command, Kind, Reply};
use crate::deck::Deck;
use crate::plan::edit::{Edit, Routine};
use crate::plan::{Block, DAY, Event, EventId, JOB, Settings, Task};
use crate::planner::{self, MIN_BLOCK_MINUTES};
use crate::tasks::{Active, Session};

/// The last change, as what takes it back.
#[derive(Clone, Debug)]
pub struct Undo {
    pub back: Back,
    /// The day it counts from.
    pub today: NaiveDate,
    /// The task that was selected before.
    pub selected: Option<u64>,
}

#[derive(Clone, Debug)]
pub enum Back {
    /// These are carried out.
    Edits(Vec<Edit>),
    /// This desktop's settings are these again.
    Settings(Settings),
    /// What was put back from the archive goes there again, as it was there.
    Archive { id: u64, archived_at: DateTime<Local>, dropped: bool },
}

/// What came of writing edits.
#[derive(Debug, Default)]
pub struct Written {
    /// What was done, in order, with what the board has made of it: enough to
    /// take it back.
    pub done: Vec<Edit>,
    /// What had to stay as it was, for the board cannot clear it once it is
    /// set.
    pub stays: Vec<Stays>,
    /// Why it stopped before the end.
    pub refused: Option<BoardError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    /// How long a task takes, in minutes.
    Length(i32),
    Severity(u8),
    /// An event off the quarters of an hour, or without a length: now it is
    /// from here to there.
    Quarters(i32, i32),
}

/// The board, this desktop's marks, and the calendars' events by the ids the
/// screen has for them.
pub struct Desktop<'a> {
    pub deck: &'a mut Deck,
    pub marks: &'a mut Marks,
    pub feeds: &'a HashMap<u64, FeedEvent>,
    pub today: NaiveDate,
}

/// The date `days` from `today`.
fn date(today: NaiveDate, days: i32) -> NaiveDate {
    let step = Days::new(u64::from(days.unsigned_abs()));
    (if days < 0 { today.checked_sub_days(step) } else { today.checked_add_days(step) }).unwrap_or(today)
}

fn gone(what: &str) -> BoardError {
    BoardError { status: 410, message: format!("{what} is no longer on the board.") }
}

impl Desktop<'_> {
    fn item(&self, id: u64) -> Option<&Active> {
        self.deck.items.iter().find(|item| item.id == id)
    }

    /// Which session of its task a block is, and that session.
    fn session_of(&self, block: &Block) -> Option<(usize, Session)> {
        self.session_in(&self.item(block.task)?.sessions, block)
    }

    fn session_in(&self, sessions: &[Session], block: &Block) -> Option<(usize, Session)> {
        let on = date(self.today, block.day);
        sessions.iter().copied().enumerate().find(|(_, session)| {
            let start = session.start.naive_local();
            start.date() == on && (start.hour() * 60 + start.minute()) as i32 == block.start && session.minutes.max(MIN_BLOCK_MINUTES) as i32 == block.minutes()
        })
    }

    /// Where a block stands on the board now that it was written.
    fn written(&self, task: u64, session: Option<usize>) -> Option<Session> {
        self.item(task)?.sessions.get(session?).copied()
    }

    /// Whether everything these edits begin with is still as they say, and
    /// what they bring back is still in the archive.
    pub fn can(&self, edits: &[Edit]) -> bool {
        edits.iter().all(|edit| match edit {
            // A block may come back with its task.
            Edit::Block { from: Some(from), .. } => {
                let archived = || self.archived(from.task).filter(|_| edits.contains(&Edit::Restore(from.task)));
                self.session_of(from).or_else(|| self.session_in(&archived()?.sessions, from)).is_some()
            }
            // What was made and is to be unmade must not have been worked on.
            Edit::Task { from: Some(from), to } => {
                let item = self.item(from.id).filter(|item| to.is_some() || item.sessions.is_empty());
                item.is_some_and(|item| Task { prepares: from.prepares, made_of: from.made_of, done: from.done, ..task_of(item, self.today, self.marks) } == *from)
            }
            Edit::Event { from: Some(from), .. } => self.item(item_of(from)).and_then(|item| event_of(item, self.today, self.marks)).is_some_and(|event| Event { made_of: from.made_of, ..event } == *from),
            Edit::Routine { from: Some(from), .. } => self.item(from.id).and_then(|item| routine_of(item, self.today)).is_some_and(|routine| same_rule(&routine, from)),
            Edit::Restore(id) => self.archived(*id).is_some(),
            Edit::Sorting { from, to } => self.marks.sorting.with(from, to).is_some(),
            Edit::Changes { from, .. } => self.marks.changes == *from,
            _ => true,
        })
    }

    /// An item as it went to the archive, the last time it did.
    fn archived(&self, id: u64) -> Option<&Archived> {
        self.deck.archive.entries().iter().filter(|row| row.id == id).max_by_key(|row| row.archived_at)
    }

    /// Carries the edits out in order. At the first the board refuses it
    /// stops; what was done until then stays.
    pub fn carry_out(&mut self, edits: &[Edit]) -> Written {
        let mut written = Written::default();
        // A block may move to where another of its task still is, so marks are
        // set when all have moved.
        let mut marks = Vec::new();
        for edit in edits {
            if let Err(error) = self.one(edit, &mut marks, &mut written) {
                written.refused = Some(error);
                break;
            }
        }
        for (item, session, of) in marks {
            self.marks.mark_block(item, session.start, session.minutes, of);
        }
        written
    }

    /// Carries out one edit, and notes in `written` what of it was done.
    fn one(&mut self, edit: &Edit, marks: &mut Vec<(u64, Session, OfBlock)>, written: &mut Written) -> Result<(), BoardError> {
        let feed = |id: u64| self.feeds.get(&id).cloned().ok_or_else(|| gone("That event"));
        match edit {
            Edit::Block { from, to } => self.block(from.as_ref(), to.as_ref(), marks)?,
            Edit::Task { from, to: Some(to) } => return self.task(from.as_ref(), to, written),
            Edit::Event { from, to: Some(to) } => return self.event(from.as_ref(), to, written),
            Edit::Routine { from, to: Some(to) } => return self.routine(from.as_ref(), to, written),
            Edit::Task { from: Some(Task { id, .. }), to: None } | Edit::Routine { from: Some(Routine { id, .. }), to: None } => self.unmake(*id)?,
            Edit::Event { from: Some(event), to: None } => self.unmake(item_of(event))?,
            Edit::Task { from: None, to: None } | Edit::Event { from: None, to: None } | Edit::Routine { from: None, to: None } => {}
            Edit::Day { day, to, .. } => self.marks.settle(date(self.today, *day), to),
            Edit::Plans { to, .. } => self.marks.keep_plans(to, self.today),
            Edit::Finish(id) => drop(self.deck.apply(Command::Complete { id: *id, at: None })?),
            Edit::Drop(id) => drop(self.deck.apply(Command::Delete { id: *id, at: None })?),
            Edit::Restore(id) => {
                let archived_at = self.archived(*id).ok_or_else(|| gone("That row"))?.archived_at;
                self.deck.apply(Command::Restore { id: *id, archived_at })?;
            }
            Edit::Star(EventId::Item(id), on) => self.marks.mark_item(*id, |mark| mark.star = *on),
            Edit::Backdrop(EventId::Item(id), on) => self.marks.mark_item(*id, |mark| mark.backdrop = *on),
            Edit::Star(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.star = Some(*on));
            }
            Edit::Backdrop(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.backdrop = Some(*on));
            }
            // What a rule or a calendar has decided since is not taken back.
            Edit::Sorting { from, to } => self.marks.sorting = self.marks.sorting.with(from, to).unwrap_or_else(|| (**to).clone()),
            Edit::Changes { to, .. } => self.marks.changes.clone_from(to),
            Edit::Hide(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.hidden = *on);
            }
            Edit::Hide(EventId::Item(_), _) | Edit::Star(EventId::Job(..), _) | Edit::Backdrop(EventId::Job(..), _) | Edit::Hide(EventId::Job(..), _) => {
                return Err(BoardError { status: 400, message: "Only a calendar's events are hidden.".into() });
            }
        }
        written.done.push(edit.clone());
        Ok(())
    }

    fn block(&mut self, from: Option<&Block>, to: Option<&Block>, marks: &mut Vec<(u64, Session, OfBlock)>) -> Result<(), BoardError> {
        let was = match from {
            Some(from) => Some(self.session_of(from).ok_or_else(|| gone("That block"))?),
            None => None,
        };
        let session = match (was, to) {
            (Some((_, session)), Some(to)) if from.is_some_and(|from| (from.day, from.start, from.end) == (to.day, to.start, to.end)) => Some(session),
            (Some((at, _)), Some(to)) => {
                let day = date(self.today, to.day);
                self.deck.apply(Command::MoveBlock { id: to.task, session: Some(at), day, start: to.start, minutes: to.minutes().unsigned_abs() })?;
                self.written(to.task, Some(at))
            }
            (Some((at, _)), None) => {
                self.deck.apply(Command::RemoveBlock { id: from.map_or(0, |from| from.task), session: at })?;
                None
            }
            (None, Some(to)) => {
                let day = date(self.today, to.day);
                let Reply { session, .. } = self.deck.apply(Command::AddBlock { id: to.task, day, start: to.start, minutes: Some(to.minutes().unsigned_abs()) })?;
                self.written(to.task, session)
            }
            (None, None) => None,
        };
        if let (Some(from), Some((_, was))) = (from, was) {
            self.marks.clear_block(from.task, was.start, was.minutes);
        }
        if let (Some(to), Some(session)) = (to, session) {
            marks.push((to.task, session, OfBlock::of(to)));
        }
        Ok(())
    }

    // ------------------------------------------------------------ what the typed line makes

    /// Makes a task, or makes the one there is into `to`, a command for each
    /// thing that differs. What the board cannot clear is noted.
    fn task(&mut self, from: Option<&Task>, to: &Task, written: &mut Written) -> Result<(), BoardError> {
        let mut now = match from {
            Some(from) => from.clone(),
            None => {
                let undated = to.due.is_none();
                let made = self.deck.apply(Command::Add {
                    name: to.name.clone(),
                    deadline: self.deadline(to.due)?,
                    importance: to.severity.map(|severity| severity - 1),
                    is_event: false,
                    time_importance: undated.then(|| horizon_level(to.horizon)),
                })?;
                let id = made.id.ok_or_else(|| gone("That task"))?;
                self.marks.clear_item(id);
                Task { id, estimate: None, star: false, job: false, prepares: None, made_of: None, ..to.clone() }
            }
        };
        let result = self.change_task(&mut now, to, written);
        // What the board says of it: beside a deadline there is no horizon.
        now.horizon = self.item(now.id).map_or(now.horizon, |item| task_of(item, self.today, self.marks).horizon);
        if from != Some(&now) {
            written.done.push(Edit::Task { from: from.cloned(), to: Some(now) });
        }
        result
    }

    fn change_task(&mut self, now: &mut Task, to: &Task, written: &mut Written) -> Result<(), BoardError> {
        let id = now.id;
        if now.name != to.name {
            self.deck.apply(Command::Rename { id, name: to.name.clone() })?;
            now.name = to.name.clone();
        }
        if now.due != to.due {
            self.deck.apply(Command::SetDeadline { id, deadline: self.deadline(to.due)? })?;
            now.due = to.due;
            // With its first deadline a task gets a severity, too.
            now.severity = self.item(id).and_then(|item| item.importance).map(|importance| importance + 1);
        }
        match (now.severity, to.severity) {
            (now, to) if now == to => {}
            (_, Some(severity)) => {
                self.deck.apply(Command::SetSeverity { id, level: severity - 1 })?;
                now.severity = to.severity;
            }
            (Some(severity), None) => written.stays.push(Stays::Severity(severity)),
            _ => {}
        }
        match (now.estimate, to.estimate) {
            (now, to) if now == to => {}
            (_, Some(estimate)) => {
                self.deck.apply(Command::SetEstimate { id, minutes: estimate.unsigned_abs() })?;
                now.estimate = to.estimate;
            }
            (Some(estimate), None) => written.stays.push(Stays::Length(estimate)),
            _ => {}
        }
        if now.horizon != to.horizon && to.due.is_none() {
            self.deck.apply(Command::SetHorizon { id, level: horizon_level(to.horizon) })?;
            now.horizon = to.horizon;
        }
        let prepares = match to.prepares {
            Some(EventId::Item(event)) => Some(Prepares::Item(event)),
            Some(EventId::Feed(event)) => self.feeds.get(&event).cloned().map(Prepares::Event),
            _ => None,
        };
        // What the screen does not know at the moment, because its calendar is
        // switched off, is not forgotten here.
        let (prepares, made_of) = ((now.prepares != to.prepares).then_some(prepares), (now.made_of != to.made_of).then(|| self.entry(to.made_of)));
        self.marks.mark_item(id, |mark| {
            (mark.star, mark.job) = (to.star, to.job);
            mark.prepares = prepares.unwrap_or_else(|| mark.prepares.take());
            mark.made_of = made_of.unwrap_or_else(|| mark.made_of.take());
        });
        (now.star, now.job, now.prepares, now.made_of) = (to.star, to.job, to.prepares, to.made_of);
        Ok(())
    }

    /// The entry of a calendar that the screen knows by this id.
    fn entry(&self, id: Option<EventId>) -> Option<FeedEvent> {
        if let Some(EventId::Feed(id)) = id { self.feeds.get(&id).cloned() } else { None }
    }

    /// Makes an event of the user's own, or makes the one there is into `to`.
    fn event(&mut self, from: Option<&Event>, to: &Event, written: &mut Written) -> Result<(), BoardError> {
        let place = (date(self.today, to.day), to.start, self.minutes_of(to));
        let id = match from {
            Some(from) => item_of(from),
            None => self.make(Kind::Event, &to.title, place)?,
        };
        let result = from.map_or(Ok(()), |from| {
            if from.title != to.title {
                self.deck.apply(Command::Rename { id, name: to.title.clone() })?;
            }
            if (from.day, from.start, from.end) != (to.day, to.start, to.end) {
                self.deck.apply(Command::MoveBlock { id, session: None, day: place.0, start: place.1, minutes: place.2 })?;
            }
            Ok(())
        });
        if result.is_ok() {
            let made_of = (from.and_then(|from| from.made_of) != to.made_of).then(|| self.entry(to.made_of));
            self.marks.mark_item(id, |mark| {
                (mark.star, mark.backdrop, mark.job) = (to.star, to.backdrop, to.calendar == JOB);
                mark.made_of = made_of.unwrap_or_else(|| mark.made_of.take());
            });
        }
        // As far as it came, it can be taken back.
        let now = self.item(id).and_then(|item| event_of(item, self.today, self.marks)).ok_or_else(|| gone("That event"))?;
        let now = Event { made_of: to.made_of, ..now };
        if (now.day, now.start, now.end) != (to.day, to.start, to.end) {
            written.stays.push(Stays::Quarters(now.start, now.end));
        }
        if from != Some(&now) {
            written.done.push(Edit::Event { from: from.cloned(), to: Some(now) });
        }
        result
    }

    /// Makes a routine, or makes the rule there is into `to`.
    fn routine(&mut self, from: Option<&Routine>, to: &Routine, written: &mut Written) -> Result<(), BoardError> {
        let day = date(self.today, to.day);
        let minutes = (to.end.min(DAY) - to.start).unsigned_abs();
        let id = match from {
            Some(from) => from.id,
            None => self.make(Kind::Routine, &to.name, (day, to.start, minutes))?,
        };
        // One that was just made is on its day alone.
        let was = from.cloned().unwrap_or(Routine { id, weekdays: 0, ..to.clone() });
        let result = (|| {
            if was.name != to.name {
                self.deck.apply(Command::Rename { id, name: to.name.clone() })?;
            }
            if (was.start, was.end) != (to.start, to.end) {
                self.deck.apply(Command::MoveBlock { id, session: None, day, start: to.start, minutes })?;
            }
            if was.weekdays != to.weekdays || (to.weekdays == 0 && was.day != to.day) {
                self.deck.apply(Command::SetRepeat { id, days: to.weekdays, day })?;
            }
            Ok(())
        })();
        let now = self.item(id).and_then(|item| routine_of(item, self.today)).ok_or_else(|| gone("That routine"))?;
        if from != Some(&now) {
            written.done.push(Edit::Routine { from: from.cloned(), to: Some(now) });
        }
        result
    }

    /// How long an event takes, in the minutes that pass: in the night in which
    /// the clocks change that is not what they show.
    fn minutes_of(&self, event: &Event) -> u32 {
        let at = |minute: i32| planner::resolve_on_day(date(self.today, event.day + minute.div_euclid(DAY)), minute.rem_euclid(DAY));
        let passed = at(event.start).zip(at(event.end)).map(|(from, to)| (to - from).num_minutes());
        passed.and_then(|minutes| u32::try_from(minutes).ok()).unwrap_or((event.end - event.start).unsigned_abs())
    }

    fn make(&mut self, kind: Kind, name: &str, (day, start, minutes): (NaiveDate, i32, u32)) -> Result<u64, BoardError> {
        let id = self.deck.apply(Command::Create { kind, name: name.into(), day, start, minutes })?.id.ok_or_else(|| gone("What was made"))?;
        // A number may be given out again when the item that had it is
        // forgotten for good.
        self.marks.clear_item(id);
        Ok(id)
    }

    /// Takes back what was just made, without a trace.
    fn unmake(&mut self, id: u64) -> Result<(), BoardError> {
        self.deck.apply(Command::Forget { id })?;
        self.marks.clear_item(id);
        Ok(())
    }

    /// A deadline as the board has it: a time, and for the end of a day its
    /// last minute.
    fn deadline(&self, due: Option<(i32, i32)>) -> Result<Option<DateTime<Local>>, BoardError> {
        let Some((day, minute)) = due else { return Ok(None) };
        let time = planner::resolve_on_day(date(self.today, day), minute.min(DAY - 1));
        time.map(Some).ok_or_else(|| BoardError { status: 400, message: "There is no such time on that day.".into() })
    }
}

/// The board's id of an event of the user's own.
fn item_of(event: &Event) -> u64 {
    if let EventId::Item(id) = event.id { id } else { 0 }
}

/// Whether two are the same rule. The day of one that repeats is only where it
/// was first drawn.
fn same_rule(a: &Routine, b: &Routine) -> bool {
    let day = if a.weekdays == 0 { a.day } else { b.day };
    Routine { day, ..a.clone() } == *b
}

#[cfg(test)]
mod tests {
    use super::super::gather::{self, Gathered, Sources};
    use super::super::offer::Offer;
    use super::*;
    use crate::plan::planner::Redo;
    use crate::plan::{ByHand, DayType, Horizon, JobHours, OWN, Plan, Settings, Why};
    use crate::subscriptions::{FeedFilters, Overlay, OverlayEvent, Subscription};
    use chrono::TimeZone;

    /// Friday, 18 December 2026, 13:13.
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 18, 13, 13, 0).single().unwrap()
    }

    /// A board in a folder of its own, its marks, and a calendar beside it.
    struct Desk {
        _dir: tempfile::TempDir,
        deck: Deck,
        marks: Marks,
        overlay: Overlay,
    }

    impl Desk {
        fn new() -> Desk {
            let dir = tempfile::tempdir().unwrap();
            let (mut deck, messages) = Deck::open(crate::deck::options(dir.path()));
            assert!(messages.is_empty(), "{messages:?}");
            for name in ["report", "essay", "letters"] {
                let id = deck.apply(Command::QuickAdd { name: name.into(), deadline: None }).unwrap().id.unwrap();
                deck.apply(Command::SetEstimate { id, minutes: 120 }).unwrap();
            }
            let lecture = OverlayEvent {
                subscription: 7,
                day: NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
                start: 600,
                end: 720,
                all_day: false,
                free: false,
                summary: "Lecture".into(),
                location: String::new(),
                description: String::new(),
            };
            Desk { _dir: dir, deck, marks: Marks::from(now()), overlay: Overlay { events: vec![lecture], ..Overlay::default() } }
        }

        fn read(&self) -> Gathered {
            self.read_at(now())
        }

        fn read_at(&self, now: DateTime<Local>) -> Gathered {
            let calendar = Subscription { id: 7, name: "Lectures".into(), url: String::new(), color: [1, 2, 3, 255], enabled: true };
            let filters = FeedFilters::default();
            let sources = Sources { items: &self.deck.items, archive: self.deck.archive.entries(), overlay: &self.overlay, subscriptions: &[calendar], filters: &filters, marks: &self.marks, since: &Default::default(), now };
            gather::plan(&sources, Settings::default(), 0)
        }

        fn write(&mut self, edits: &[Edit]) -> Written {
            let feeds = self.read().feeds;
            Desktop { deck: &mut self.deck, marks: &mut self.marks, feeds: &feeds, today: now().date_naive() }.carry_out(edits)
        }

        fn task(&self, name: &str) -> u64 {
            self.deck.items.iter().find(|item| item.name == name).unwrap().id
        }
    }

    /// What of a plan has to be the same again: everything but the order.
    fn state(plan: &Plan) -> (Vec<String>, Vec<String>, Vec<String>) {
        let sorted = |mut list: Vec<String>| {
            list.sort();
            list
        };
        (
            sorted(plan.blocks.iter().map(|b| format!("{b:?}")).collect()),
            sorted(plan.tasks.iter().map(|t| format!("{t:?}")).collect()),
            sorted(plan.events.iter().map(|e| format!("{e:?}")).collect()),
        )
    }

    /// Whatever the screen changes, the board and its marks say the same when
    /// they are read again as the plan it was worked out on; and taken back,
    /// all of it is as it was.
    #[test]
    fn the_board_follows_the_plan_and_back() {
        let mut desk = Desk::new();
        let (report, essay) = (desk.task("report"), desk.task("essay"));
        let block = |task, day, start, end| Block { by_planner: true, why: Some(Why::Pace), ..Block::new(0, task, day, start, end) };
        let mark = |block: &Block, change: fn(&mut Block)| {
            let mut to = block.clone();
            change(&mut to);
            Edit::Block { from: Some(block.clone()), to: Some(to) }
        };
        let steps: Vec<Box<dyn Fn(&Plan) -> Vec<Edit>>> = vec![
            Box::new(move |_| vec![Edit::Block { from: None, to: Some(block(report, 1, 600, 660)) }, Edit::Block { from: None, to: Some(block(report, 1, 720, 780)) }]),
            // One goes where the other was, which goes on, and both are marked.
            Box::new(move |plan| {
                let mut after = plan.clone();
                (after.blocks[0].start, after.blocks[0].end, after.blocks[0].done) = (720, 780, true);
                (after.blocks[1].start, after.blocks[1].end, after.blocks[1].kept) = (780, 840, true);
                plan.block_edits(&after)
            }),
            Box::new(move |plan| vec![mark(&plan.blocks[0], |b| b.done = !b.done)]),
            Box::new(move |plan| vec![Edit::Block { from: Some(plan.blocks[0].clone()), to: None }, Edit::Block { from: None, to: Some(Block::new(0, essay, 45, 480, 510)) }]),
            Box::new(|plan| {
                let lecture = plan.events.iter().find(|event| event.title == "Lecture").unwrap().id;
                vec![Edit::Star(lecture, true), Edit::Backdrop(lecture, true)]
            }),
            Box::new(|plan| vec![Edit::Hide(plan.events.iter().find(|event| event.title == "Lecture").unwrap().id, true)]),
            Box::new(move |_| vec![Edit::Finish(essay)]),
            Box::new(move |_| vec![Edit::Drop(report)]),
            // What the typed line makes and changes.
            Box::new(move |_| {
                let new = |name: &str| Task { horizon: Horizon::Whenever, ..Task::new(0, name) };
                vec![
                    Edit::Task { from: None, to: Some(Task { due: Some((5, 720)), severity: Some(4), estimate: Some(180), star: true, ..new("draft") }) },
                    Edit::Task { from: None, to: Some(Task { horizon: Horizon::Days, job: true, ..new("mails") }) },
                    Edit::Task { from: None, to: Some(Task { due: Some((0, DAY)), severity: Some(3), ..new("by tonight") }) },
                ]
            }),
            Box::new(|plan| {
                let was = plan.tasks.iter().find(|task| task.name == "draft").unwrap().clone();
                let to = Task { name: "essay, second draft".into(), due: Some((9, DAY)), severity: Some(5), estimate: Some(45), star: false, job: true, ..was.clone() };
                vec![Edit::Task { from: Some(was), to: Some(to) }]
            }),
            // An event past midnight and one of the job's, then both changed.
            Box::new(|_| {
                let event = |title: &str, day, start, end, calendar| Event::new(EventId::Item(0), day, start, end, title, calendar);
                vec![Edit::Event { from: None, to: Some(Event { star: true, ..event("party", 1, 1260, 1560, OWN) }) }, Edit::Event { from: None, to: Some(event("review", 3, 600, 645, JOB)) }]
            }),
            Box::new(|plan| {
                let was = |title: &str| plan.events.iter().find(|event| event.title == title).unwrap().clone();
                let (party, review) = (was("party"), was("review"));
                vec![
                    Edit::Event { from: Some(party.clone()), to: Some(Event { day: 2, start: 1200, end: 1320, star: false, ..party }) },
                    Edit::Event { from: Some(review.clone()), to: Some(Event { title: "review, moved".into(), calendar: OWN, backdrop: true, ..review }) },
                ]
            }),
            Box::new(|_| {
                let routine = |name: &str, weekdays, day, start, end| Edit::Routine { from: None, to: Some(Routine { id: 0, name: name.into(), weekdays, day, start, end }) };
                vec![routine("gym", 0b10, 4, 1080, 1170), routine("sleep", 0b111_1111, 0, 0, 420), routine("off", 0, 2, 1140, 1440)]
            }),
            Box::new(|plan| {
                let was = |name: &str| plan.routine(plan.events.iter().find(|event| event.title == name).map(|event| item_of(event)).unwrap()).unwrap();
                let change = |from: Routine, change: fn(&mut Routine)| {
                    let mut to = from.clone();
                    change(&mut to);
                    Edit::Routine { from: Some(from), to: Some(to) }
                };
                vec![change(was("gym"), |r| (r.weekdays, r.start) = (0b100, 1050)), change(was("off"), |r| (r.day, r.name) = (5, "rest".into()))]
            }),
            // A task that becomes an event.
            Box::new(|plan| {
                let was = plan.tasks.iter().find(|task| task.name == "mails").unwrap().id;
                vec![Edit::Drop(was), Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), 6, 540, 600, "mails", OWN)) }]
            }),
        ];
        for (n, step) in steps.iter().enumerate() {
            let before = desk.read().plan;
            let marks = desk.marks.clone();
            let edits = step(&before);
            let Written { done, refused, .. } = desk.write(&edits);
            assert!(refused.is_none(), "step {n}: {refused:?}");
            assert_eq!(done.len(), edits.len());
            // With the ids the board has given to what is new.
            let mut expected = before.clone();
            expected.carry_out(&done);
            assert_eq!(state(&desk.read().plan), state(&expected), "step {n}");
            let back: Vec<Edit> = done.iter().rev().map(Edit::inverse).collect();
            let feeds = desk.read().feeds;
            assert!(Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.can(&back));
            let written = Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.carry_out(&back);
            assert!(written.refused.is_none() && written.stays.is_empty(), "step {n}: {written:?}");
            assert_eq!(state(&desk.read().plan), state(&before), "step {n}, taken back");
            assert_eq!(desk.marks.since, marks.since);
            // And again, for the next step to go on from.
            assert!(desk.write(&edits).refused.is_none());
        }
    }

    /// A task keeps the event it prepares for, one of a calendar by what the
    /// calendar says of it; when that is gone, it prepares for nothing.
    /// What was settled about single days, and the plans that resets have
    /// replaced, are this desktop's: they stand in its marks by their dates,
    /// and after a restart two days later the menu still has the old plan.
    #[test]
    fn days_and_replaced_plans_are_kept_here() {
        let mut desk = Desk::new();
        let (report, essay) = (desk.task("report"), desk.task("essay"));
        desk.write(&[Edit::Block { from: None, to: Some(Block::new(0, report, 3, 960, 1080)) }]);
        let mine = desk.read().plan;

        // Tuesday becomes an office day whose way home is late.
        let hours = |start, end, work| JobHours { title: "Shift".into(), start, end, work };
        let tuesday = ByHand { kind: Some(DayType::Office), job: Some(vec![hours(600, 1000, true), hours(1000, 1100, false)]) };
        let day = Edit::Day { day: 4, from: ByHand::default(), to: tuesday.clone() };
        desk.write(std::slice::from_ref(&day));
        let plan = desk.read().plan;
        assert_eq!((plan.by_hand(4), plan.job_on(4)), (tuesday, vec![hours(600, 1000, true), hours(1000, 1100, false)]));
        assert_eq!(plan.job_minutes(4), 400, "the way is no work");

        // Everything is planned anew, the user's own block with it.
        let reset = |desk: &mut Desk, made: i64| {
            let plan = desk.read().plan;
            let (edits, _) = Offer::reset(&plan, Redo::All, None).unwrap().accept(&plan, made);
            assert!(desk.write(&edits).refused.is_none());
            edits
        };
        let made = now().timestamp_millis();
        let edits = reset(&mut desk, made);
        let planned = desk.read().plan;
        assert!(planned.blocks.len() > 2 && planned.blocks.iter().all(|block| block.by_planner && block.reset == Some(made) && block.why.is_some()), "{:?}", planned.blocks);
        // Taken back in one step, and done again.
        desk.write(&edits.iter().rev().map(Edit::inverse).collect::<Vec<Edit>>());
        assert_eq!(state(&desk.read().plan).0, state(&mine).0);
        assert_eq!(desk.read().plan.old_plans, []);
        reset(&mut desk, made);
        reset(&mut desk, made + 5);
        assert_eq!(desk.read().plan.old_plans.iter().map(|old| (old.id, old.blocks.len())).collect::<Vec<_>>(), [(made + 5, planned.blocks.len()), (made, 1)]);

        // The marks are a file; it is read again on Sunday.
        let folder = tempfile::tempdir().unwrap();
        desk.marks.save(folder.path()).unwrap();
        desk.marks = Marks::read(folder.path()).unwrap();
        let sunday = desk.read_at(now() + chrono::Duration::days(2)).plan;
        assert_eq!((sunday.day_type(2), sunday.job_on(2).len()), (DayType::Office, 2));
        assert_eq!(sunday.old_plans.iter().map(|old| (old.day, old.minute)).collect::<Vec<_>>(), [(-2, 793); 2]);
        let (mut after, back, lost) = sunday.bring_back(made).unwrap();
        after.key_blocks();
        assert_eq!((back, lost), (1, 0), "the block from before the first of them");
        let to_come: Vec<(u64, i32, i32)> = after.blocks.iter().filter(|block| after.to_come(block)).map(|block| (block.task, block.day, block.start)).collect();
        assert_eq!(to_come, [(report, 1, 960)]);
        assert!(after.old_plans.is_empty() && after.left(after.task(essay).unwrap()) > 0);
        let feeds = desk.read_at(now() + chrono::Duration::days(2)).feeds;
        let today = now().date_naive() + chrono::Duration::days(2);
        let written = Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today }.carry_out(&sunday.edits_to(&after));
        assert!(written.refused.is_none());
        assert_eq!(state(&desk.read_at(now() + chrono::Duration::days(2)).plan).0, state(&after).0);
    }

    #[test]
    fn a_prep_task_keeps_its_event() {
        let mut desk = Desk::new();
        let made = desk.write(&[Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), 2, 600, 660, "talk", OWN)) }]).done;
        let Edit::Event { to: Some(talk), .. } = &made[0] else { panic!("an event") };
        let lecture = desk.read().plan.events.iter().find(|event| event.title == "Lecture").unwrap().id;
        for (name, event) in [("read", lecture), ("slides", talk.id)] {
            let task = Task { prepares: Some(event), due: Some((3, 600)), severity: Some(3), horizon: Horizon::Whenever, ..Task::new(0, name) };
            assert!(desk.write(&[Edit::Task { from: None, to: Some(task) }]).refused.is_none());
            let id = desk.task(name);
            assert_eq!(desk.read().plan.task(id).unwrap().prepares, Some(event));
        }
        let text = serde_json::to_string(&desk.marks).unwrap();
        let again: Marks = serde_json::from_str(&text).unwrap();
        assert_eq!(again, desk.marks, "also from the file");
        // While its calendar is silent the screen does not know the event. The
        // link is there again with it, also when the task was changed meanwhile.
        let events = std::mem::take(&mut desk.overlay.events);
        let id = desk.task("read");
        let was = desk.read().plan.task(id).unwrap().clone();
        assert_eq!(was.prepares, None);
        assert!(desk.write(&[Edit::Task { from: Some(was.clone()), to: Some(Task { estimate: Some(30), ..was }) }]).refused.is_none());
        desk.overlay.events = events;
        let was = desk.read().plan.task(id).unwrap().clone();
        assert_eq!((was.prepares, was.estimate), (Some(lecture), Some(30)));
        // But one that is taken off is off.
        desk.write(&[Edit::Task { from: Some(was.clone()), to: Some(Task { prepares: None, ..was }) }]);
        assert_eq!(desk.read().plan.task(id).unwrap().prepares, None);
    }

    /// A name that the board has in several lines is one line here, and stays
    /// as it is there until the user writes another.
    #[test]
    fn a_name_in_two_lines_is_left_alone() {
        let mut desk = Desk::new();
        let id = desk.deck.items[0].id;
        let name = "call\r\nMum\tand\u{2028}Dad";
        desk.deck.apply(Command::Rename { id, name: name.into() }).unwrap();
        assert_eq!(desk.deck.items[0].name, name, "the board keeps such a name");
        desk.overlay.events[0].summary = "Lecture\nin two lines".into();
        let plan = desk.read().plan;
        let was = plan.task(id).unwrap().clone();
        assert_eq!((was.name.as_str(), plan.events[0].title.as_str()), ("call Mum and Dad", "Lecture in two lines"));
        assert_eq!(plan.read(&plan.task_line(&was), 0, None).unwrap().title, was.name, "written out and read again");
        let longer = Edit::Task { from: Some(was.clone()), to: Some(Task { estimate: Some(30), ..was }) };
        let feeds = desk.read().feeds;
        assert!(Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.can(&[longer]));
    }

    /// What was sorted last is taken back also after a rule has sorted more, or
    /// a calendar has moved something: those stay. Not where the same thing was
    /// decided otherwise since.
    #[test]
    fn what_was_sorted_is_taken_back_alone() {
        use crate::plan::sorting::{Becomes, Decided, How, Kind, Rule, Series, Sorting, Which};
        use std::rc::Rc;
        let one = |title: &str| Which::One(FeedEvent { calendar: 7, title: title.into(), day: now().date_naive(), start: 600, nth: 0 });
        let rule = |shape: &str, becomes: Becomes, used| Rule { kind: Kind { calendar: 7, due: true, code: None, shape: shape.into() }, label: shape.into(), how: How::from(becomes), used };
        let of = |decided: &[(&str, Becomes)], rules: Vec<Rule>| Sorting { decided: decided.iter().map(|(title, becomes)| Decided { which: one(title), becomes: *becomes }).collect(), rules, ..Sorting::default() };
        let before = of(&[("Quiz 1", Becomes::Task)], vec![rule("quiz #", Becomes::Task, 1)]);
        let after = of(&[("Quiz 1", Becomes::Task), ("Dinner", Becomes::Skip)], vec![rule("quiz #", Becomes::Task, 1), rule("dinner", Becomes::Skip, 1)]);
        let edit = Edit::Sorting { from: Rc::new(before), to: Rc::new(after.clone()) };
        let mut desk = Desk::new();
        desk.marks.sorting = after;
        // A rule handles the next quiz.
        desk.marks.sorting.decide(one("Quiz 2"), Becomes::Task);
        desk.marks.sorting.rules[0].used += 1;
        desk.marks.sorting.decide(Which::All(Series { calendar: 7, code: None, name: "Choir".into() }), Becomes::Attend);
        let back = [edit.inverse()];
        let can = |desk: &mut Desk| Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &HashMap::new(), today: now().date_naive() }.can(&back);
        assert!(can(&mut desk));
        let mut otherwise = desk.marks.clone();
        assert!(desk.write(&back).refused.is_none());
        let names: Vec<String> = desk.marks.sorting.decided.iter().map(|decided| match &decided.which { Which::One(event) => event.title.clone(), Which::All(series) => series.name.clone() }).collect();
        assert_eq!((names, desk.marks.sorting.rules.len(), desk.marks.sorting.rules[0].used), (vec!["Quiz 1".into(), "Quiz 2".into(), "Choir".into()], 1, 2));
        assert!(!can(&mut desk), "it is taken back already");
        otherwise.sorting.decide(one("Dinner"), Becomes::Attend);
        desk.marks = otherwise;
        assert!(!can(&mut desk), "that was decided otherwise since");
    }

    /// The board, the keys and what the last change was, as the window has them.
    struct Seat {
        desk: Desk,
        keys: crate::console::desk::Desk,
        back: Vec<Edit>,
    }

    impl Seat {
        fn new(desk: Desk) -> Seat {
            Seat { desk, keys: Default::default(), back: Vec::new() }
        }

        /// Does something with the keys on the board as it is, and carries out
        /// what comes of it.
        fn act(&mut self, act: impl FnOnce(&mut crate::console::desk::Desk, &crate::console::desk::Scene) -> crate::console::desk::Act) -> Option<Written> {
            let plan = self.desk.read().plan;
            let order: Vec<u64> = plan.tasks.iter().map(|task| task.id).collect();
            let scene = crate::console::desk::Scene { plan: &plan, order: &order, parts: crate::console::Parts { kinds: true, quiet: true, follow_up: true } };
            let crate::console::desk::Act::Edit(edits) = act(&mut self.keys, &scene) else { return None };
            let written = self.desk.write(&edits);
            self.keys.carried_out(&written.done);
            self.back = written.done.iter().rev().map(Edit::inverse).collect();
            Some(written)
        }

        fn press(&mut self, key: crate::console::desk::Press) -> Option<Written> {
            self.act(|keys, scene| keys.press(scene, key))
        }

        /// The typed line says this now.
        fn typed(&mut self, text: &str) {
            let plan = self.desk.read().plan;
            self.keys.typed(&plan, text.into());
        }

        /// `u`: what had to stay, or nothing if it could not be done.
        fn take_back(&mut self) -> Option<Vec<Stays>> {
            let feeds = self.desk.read().feeds;
            let mut desktop = Desktop { deck: &mut self.desk.deck, marks: &mut self.desk.marks, feeds: &feeds, today: now().date_naive() };
            if !desktop.can(&self.back) {
                return None;
            }
            let written = desktop.carry_out(&self.back);
            assert!(written.refused.is_none(), "{written:?}");
            Some(written.stays)
        }

        /// The board to the last field, without its archive.
        fn board(&self) -> String {
            serde_json::to_string(&self.desk.deck.items).unwrap()
        }
    }

    /// A task that is finished from the card, with a block that was worked on,
    /// comes back with that block as it was.
    #[test]
    fn a_task_finished_with_its_block_comes_back_with_it() {
        let mut seat = Seat::new(Desk::new());
        // What was over before the screen was first used counts as done.
        seat.desk.marks.since = Some(now() - chrono::Duration::days(1));
        let report = seat.desk.task("report");
        seat.desk.write(&[Edit::Block { from: None, to: Some(Block::new(0, report, 0, 660, 720)) }]);
        let (board, marks) = (seat.board(), seat.desk.marks.clone());
        let block = seat.desk.read().plan.blocks[0].clone();
        let written = seat.act(|_, _| crate::console::desk::Act::Edit(vec![Edit::Block { from: Some(block.clone()), to: Some(Block { done: true, ..block.clone() }) }, Edit::Finish(report)])).unwrap();
        assert!(written.refused.is_none() && seat.desk.read().plan.task(report).is_none());
        assert_eq!(seat.take_back(), Some(vec![]));
        assert_eq!(seat.board(), board);
        assert_eq!(seat.desk.marks, marks);
        // The block has to have gone with it, though.
        seat.back = vec![Edit::Restore(report), Edit::Block { from: Some(Block { start: 675, ..block }), to: None }];
        seat.desk.write(&[Edit::Finish(report)]);
        assert_eq!(seat.take_back(), None);
    }

    /// A task that is made with a deadline and a horizon has none on the
    /// board, and can be taken back.
    #[test]
    fn beside_a_deadline_there_is_no_horizon() {
        let mut desk = Desk::new();
        let made = desk.write(&[Edit::Task { from: None, to: Some(Task { due: Some((5, 720)), horizon: Horizon::Month, severity: Some(3), ..Task::new(0, "quiz") }) }]);
        let id = desk.task("quiz");
        assert_eq!(desk.deck.items.iter().find(|item| item.id == id).unwrap().time_importance, None);
        let back: Vec<Edit> = made.done.iter().map(Edit::inverse).collect();
        assert!(Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &HashMap::new(), today: now().date_naive() }.can(&back));
        assert!(desk.write(&back).refused.is_none() && desk.deck.items.iter().all(|item| item.id != id));
    }

    /// Two blocks of a task that begin together each have their own marks.
    #[test]
    fn blocks_that_begin_together_are_marked_apart() {
        let mut desk = Desk::new();
        let report = desk.task("report");
        let block = |end| Block::new(0, report, 0, 600, end);
        desk.write(&[Edit::Block { from: None, to: Some(block(660)) }, Edit::Block { from: None, to: Some(block(690)) }]);
        for end in [660, 690] {
            desk.write(&[Edit::Block { from: Some(block(end)), to: Some(Block { done: true, ..block(end) }) }]);
        }
        assert!(desk.read().plan.blocks.iter().all(|block| block.done), "{:?}", desk.read().plan.blocks);
    }

    /// An event ends when its line says, also in the nights in which the
    /// clocks change (in a time zone that has such nights).
    #[test]
    fn an_event_ends_by_the_clock() {
        let mut desk = Desk::new();
        let offset = |day: i32| (date(now().date_naive(), day).and_hms_opt(12, 0, 0).unwrap().and_local_timezone(Local).unwrap()).offset().to_string();
        let nights: Vec<i32> = (0..400).filter(|day| offset(*day) != offset(day + 1)).chain([3]).collect();
        for day in nights {
            for (start, end) in [(1320, DAY + 360), (1380, DAY + 60), (1200, DAY + 240)] {
                let written = desk.write(&[Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), day, start, end, "train", OWN)) }]);
                let Some(Edit::Event { to: Some(train), .. }) = written.done.first() else { panic!("{written:?}") };
                assert_eq!((train.day, train.start, train.end), (day, start, end), "{day}");
                let Written { done, .. } = desk.write(&[Edit::Event { from: Some(train.clone()), to: Some(Event { start: start + 30, ..train.clone() }) }]);
                let Some(Edit::Event { to: Some(train), .. }) = done.first() else { panic!("{done:?}") };
                assert_eq!((train.day, train.start, train.end), (day, start + 30, end), "{day}");
            }
        }
    }

    /// The board may give a number out again when the item that had it is
    /// forgotten for good. What was marked on that one is not the new one's.
    #[test]
    fn a_new_item_has_no_marks_of_an_old_one() {
        let mut desk = Desk::new();
        let next = desk.deck.items.iter().map(|item| item.id).max().unwrap() + 1;
        let lecture = desk.read().feeds.values().next().unwrap().clone();
        for id in next..next + 3 {
            desk.marks.mark_item(id, |mark| (mark.star, mark.backdrop, mark.made_of, mark.prepares) = (true, true, Some(lecture.clone()), Some(Prepares::Event(lecture.clone()))));
        }
        desk.write(&[
            Edit::Task { from: None, to: Some(Task::new(0, "milk")) },
            Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), 2, 600, 660, "talk", OWN)) },
            Edit::Routine { from: None, to: Some(Routine { id: 0, name: "gym".into(), weekdays: 0b10, day: 4, start: 1080, end: 1170 }) },
        ]);
        assert_eq!(desk.marks.items().count(), 0, "{:?}", desk.marks.items().collect::<Vec<_>>());
    }

    /// An event of the app's older dialogs has no length and may begin off the
    /// quarters. A new name changes nothing of that; other hours do, and taken
    /// back it says what the board cannot keep.
    #[test]
    fn an_event_without_a_length_is_only_named_anew() {
        use crate::console::desk::Press;
        let mut seat = Seat::new(Desk::new());
        let id = seat.desk.deck.apply(Command::Add { name: "Train".into(), deadline: Local.with_ymd_and_hms(2026, 12, 21, 14, 10, 0).single(), importance: None, is_event: true, time_importance: None }).unwrap().id.unwrap();
        let of = |seat: &Seat| {
            let event = seat.desk.read().plan.event(EventId::Item(id)).cloned().unwrap();
            (event.title.clone(), event.start, event.end)
        };
        let save = |seat: &mut Seat, from: &str, to: &str| {
            seat.act(|keys, scene| keys.choose(scene, crate::console::Item::Event(EventId::Item(id)), crate::console::desk::Choice::Edit));
            let line = seat.keys.line.text.replace(from, to);
            seat.typed(&line);
            seat.press(Press::Enter).expect("a change")
        };
        let board = seat.board();
        save(&mut seat, "Train", "Train to Turku");
        assert_eq!(of(&seat), ("Train to Turku".into(), 850, 850));
        assert_eq!((seat.take_back(), seat.board()), (Some(vec![]), board));
        save(&mut seat, "14:10", "15:00-16:30");
        assert_eq!(of(&seat), ("Train".into(), 900, 990));
        assert_eq!(seat.take_back(), Some(vec![Stays::Quarters(855, 870)]));
        assert_eq!(of(&seat), ("Train".into(), 855, 870));
    }

    /// When the board refuses what a task is to become, the task is still
    /// there.
    #[test]
    fn a_task_goes_only_when_what_it_becomes_is_there() {
        use crate::console::desk::Press;
        let mut seat = Seat::new(Desk::new());
        let board = seat.board();
        seat.keys.selected = Some(seat.desk.task("report"));
        seat.press(Press::Key('e'));
        let line = seat.keys.line.clone();
        seat.typed(&format!("\"{}\" 9-10", "report ".repeat(40)));
        let written = seat.press(Press::Enter).unwrap();
        assert!(written.refused.is_some() && written.done.is_empty(), "{written:?}");
        assert_eq!(seat.board(), board);
        // One that it takes is there instead, and taken back it is a task again.
        seat.keys.line = line;
        seat.typed("report 9-10");
        seat.press(Press::Enter).unwrap();
        assert!(seat.desk.read().plan.tasks.iter().all(|task| task.name != "report"));
        assert!(seat.take_back().is_some());
        assert_eq!(seat.desk.read().plan.tasks.iter().filter(|task| task.name == "report").count(), 1);
    }

    /// What is opened as a line and saved as it is stays as it is on the board,
    /// to the last field: also what the app's older dialogs make, events
    /// without a length and off the quarters, and names of every kind.
    #[test]
    fn what_is_only_looked_at_stays_as_it_is() {
        use crate::console::desk::{Act, Choice, Desk as Table, Press, Scene};
        use crate::console::{Item, Parts};
        let mut desk = Desk::new();
        let at = |day: u32, hour: u32, minute: u32| Local.with_ymd_and_hms(2026, 12, day, hour, minute, 0).single();
        let mut add = |name: &str, deadline: Option<DateTime<Local>>, is_event: bool| desk.deck.apply(Command::Add { name: name.into(), deadline, importance: (!is_event).then_some(3), is_event, time_importance: None }).unwrap().id.unwrap();
        for (name, deadline, is_event) in [
            ("Concert", at(21, 19, 0), true),
            ("Train to Turku", at(22, 14, 20), true),
            ("Off-site meeting", at(21, 9, 0), true),
            ("Off to Stockholm", at(24, 7, 10), true),
            ("off", at(24, 23, 55), true),
            ("Read \"Dune\"", at(24, 12, 0), false),
            ("Off-site report by fri 15 !2", at(24, 12, 5), false),
            ("24\" monitor 9-10", None, false),
            ("by 24.12 * @work", at(24, 23, 59), false),
        ] {
            add(name, deadline, is_event);
        }
        let long = add("Off work \"early\"", at(23, 17, 0), true);
        desk.deck.apply(Command::MoveBlock { id: long, session: None, day: at(23, 17, 0).unwrap().date_naive(), start: 1020, minutes: 600 }).unwrap();
        for (name, days) in [("Off work", 0b1_1111), ("Gym \"A\"", 0b101), ("off", 0b111_1111), ("Off once", 0)] {
            let id = desk.deck.apply(Command::Create { kind: Kind::Routine, name: name.into(), day: now().date_naive(), start: 1020, minutes: 60 }).unwrap().id.unwrap();
            desk.deck.apply(Command::SetRepeat { id, days, day: now().date_naive() }).unwrap();
        }
        let before = serde_json::to_string(&desk.deck.items).unwrap();
        for item in desk.deck.items.clone() {
            let plan = desk.read().plan;
            let order: Vec<u64> = plan.tasks.iter().map(|task| task.id).collect();
            let scene = Scene { plan: &plan, order: &order, parts: Parts { kinds: true, quiet: true, follow_up: true } };
            let mut table = Table::default();
            if item.is_event || item.recurrence.is_some() {
                table.choose(&scene, Item::Event(EventId::Item(item.id)), Choice::Edit);
            } else {
                table.selected = Some(item.id);
                table.press(&scene, Press::Key('e'));
            }
            let line = table.line.text.clone();
            assert!(!line.is_empty(), "{:?}", item.name);
            if let Act::Edit(edits) = table.press(&scene, Press::Enter) {
                let written = desk.write(&edits);
                assert!(written.refused.is_none(), "{line}: {written:?}");
            }
            assert_eq!(serde_json::to_string(&desk.deck.items).unwrap(), before, "{line}");
        }
        assert!(desk.deck.archive.entries().is_empty(), "nothing was replaced");
    }

    /// The board cannot clear a length or a severity: taking back the first
    /// one leaves it, and says so.
    #[test]
    fn what_cannot_be_cleared_stays() {
        let mut desk = Desk::new();
        let id = desk.deck.apply(Command::QuickAdd { name: "wish".into(), deadline: None }).unwrap().id.unwrap();
        let was = desk.read().plan.task(id).unwrap().clone();
        let to = Task { estimate: Some(60), due: Some((2, 900)), severity: Some(3), ..was.clone() };
        let edit = Edit::Task { from: Some(was.clone()), to: Some(to) };
        let done = desk.write(&[edit]).done;
        assert_eq!(done.len(), 1);
        let written = desk.write(&[done[0].inverse()]);
        assert!(written.refused.is_none());
        assert_eq!(written.stays, [Stays::Severity(3), Stays::Length(60)]);
        let now = desk.read().plan.task(id).unwrap().clone();
        assert_eq!((now.due, now.estimate, now.severity), (None, Some(60), Some(3)), "all the rest is as it was");
    }

    /// What is refused half-way is noted as far as it came, and can be taken
    /// back.
    #[test]
    fn a_refusal_leaves_what_was_done() {
        let mut desk = Desk::new();
        let before = desk.read().plan;
        let task = Task { estimate: Some(5000), due: Some((1, 600)), severity: Some(3), horizon: Horizon::Whenever, ..Task::new(0, "too long") };
        let written = desk.write(&[Edit::Task { from: None, to: Some(task) }]);
        assert!(written.refused.is_some(), "no task takes 5000 minutes");
        assert_eq!(desk.read().plan.tasks.len(), 4, "it is there without a length");
        let written = desk.write(&written.done.iter().rev().map(Edit::inverse).collect::<Vec<_>>());
        assert!(written.refused.is_none());
        assert_eq!(state(&desk.read().plan), state(&before));
        assert!(desk.deck.archive.entries().is_empty(), "and nothing in the archive tells of it");
        let long = "x".repeat(201);
        let written = desk.write(&[Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), 1, 600, 660, long, OWN)) }]);
        assert!(written.refused.is_some() && written.done.is_empty());
    }

    /// What was made here and worked on elsewhere since is not unmade.
    #[test]
    fn what_was_worked_on_since_is_not_taken_back() {
        let mut desk = Desk::new();
        let done = desk.write(&[Edit::Task { from: None, to: Some(Task { estimate: Some(60), horizon: Horizon::Week, ..Task::new(0, "new") }) }]).done;
        let back: Vec<Edit> = done.iter().map(Edit::inverse).collect();
        let id = desk.task("new");
        let can = |desk: &mut Desk| {
            let feeds = HashMap::new();
            Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.can(&back)
        };
        assert!(can(&mut desk));
        desk.deck.apply(Command::AddBlock { id, day: NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(), start: 600, minutes: Some(60) }).unwrap();
        assert!(!can(&mut desk), "it is planned");
        desk.deck.apply(Command::RemoveBlock { id, session: 0 }).unwrap();
        desk.deck.apply(Command::Rename { id, name: "renamed".into() }).unwrap();
        assert!(!can(&mut desk), "it is another one now");
    }

    /// What is not there any more cannot be changed: nothing is written, and
    /// the refusal says why.
    #[test]
    fn a_block_someone_else_moved_is_refused() {
        let mut desk = Desk::new();
        let report = desk.task("report");
        let here = Block::new(0, report, 1, 600, 660);
        assert!(desk.write(&[Edit::Block { from: None, to: Some(here.clone()) }]).refused.is_none());
        let away = Block::new(0, report, 1, 900, 960);
        desk.deck.apply(Command::MoveBlock { id: report, session: Some(0), day: NaiveDate::from_ymd_opt(2026, 12, 22).unwrap(), start: 600, minutes: 60 }).unwrap();
        let feeds = HashMap::new();
        let mut desktop = Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() };
        let edits = [Edit::Star(EventId::Item(1), true), Edit::Block { from: Some(here), to: Some(away) }, Edit::Finish(report)];
        assert!(!desktop.can(&edits));
        let written = desktop.carry_out(&edits);
        assert_eq!(written.done, edits[..1], "it stops there");
        assert!(written.refused.unwrap().message.contains("no longer on the board"));
        assert!(desk.deck.items.iter().any(|item| item.id == report));
    }
}

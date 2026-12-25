//! Carries out on the real board what the main screen asks for
//! ([`Edit`]): what the board knows through `Deck::apply`, each a durable
//! command of its own, and the rest as marks of this desktop.
//!
//! The screen names a block by its task and its time, so nothing here depends
//! on where in its task a block stands, which shifts when another goes.

use std::collections::HashMap;

use chrono::{DateTime, Days, Local, NaiveDate, Timelike};

use super::marks::{FeedEvent, Marks, OfBlock};
use crate::board::{BoardError, Command, Reply};
use crate::deck::Deck;
use crate::plan::edit::Edit;
use crate::plan::{Block, EventId};
use crate::planner::MIN_BLOCK_MINUTES;
use crate::tasks::Session;

/// The last change, as what takes it back.
#[derive(Clone, Debug)]
pub struct Undo {
    pub edits: Vec<Edit>,
    /// The day the edits count from.
    pub today: NaiveDate,
    /// The task that was selected before.
    pub selected: Option<u64>,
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
    /// Which session of its task a block is, and that session.
    fn session_of(&self, block: &Block) -> Option<(usize, Session)> {
        let item = self.deck.items.iter().find(|item| item.id == block.task)?;
        let on = date(self.today, block.day);
        item.sessions.iter().copied().enumerate().find(|(_, session)| {
            let start = session.start.naive_local();
            start.date() == on && (start.hour() * 60 + start.minute()) as i32 == block.start && session.minutes.max(MIN_BLOCK_MINUTES) as i32 == block.minutes()
        })
    }

    /// Where a block stands on the board now that it was written.
    fn written(&self, task: u64, session: Option<usize>) -> Option<Session> {
        self.deck.items.iter().find(|item| item.id == task)?.sessions.get(session?).copied()
    }

    /// Whether every block these edits begin with is still where they say, and
    /// what they bring back is still in the archive.
    pub fn can(&self, edits: &[Edit]) -> bool {
        edits.iter().all(|edit| match edit {
            Edit::Block { from: Some(from), .. } => self.session_of(from).is_some(),
            Edit::Restore(id) => self.archived(*id).is_some(),
            _ => true,
        })
    }

    /// When an item went to the archive, the last time it did.
    fn archived(&self, id: u64) -> Option<DateTime<Local>> {
        self.deck.archive.entries().iter().filter(|row| row.id == id).map(|row| row.archived_at).max()
    }

    /// Carries the edits out in order. At the first the board refuses it
    /// stops; what was done until then stays. Returns that, and the refusal.
    pub fn carry_out(&mut self, edits: &[Edit]) -> (Vec<Edit>, Result<(), BoardError>) {
        let mut done = Vec::new();
        // A block may move to where another of its task still is, so marks are
        // set when all have moved.
        let mut marks = Vec::new();
        let mut result = Ok(());
        for edit in edits {
            match self.one(edit, &mut marks) {
                Ok(()) => done.push(edit.clone()),
                Err(error) => {
                    result = Err(error);
                    break;
                }
            }
        }
        for (item, session, of) in marks {
            self.marks.mark_block(item, session.start, session.minutes, of);
        }
        (done, result)
    }

    fn one(&mut self, edit: &Edit, marks: &mut Vec<(u64, Session, OfBlock)>) -> Result<(), BoardError> {
        let feed = |id: u64| self.feeds.get(&id).cloned().ok_or_else(|| gone("That event"));
        match edit {
            Edit::Block { from, to } => return self.block(from.as_ref(), to.as_ref(), marks),
            Edit::Finish(id) => drop(self.deck.apply(Command::Complete { id: *id, at: None })?),
            Edit::Drop(id) => drop(self.deck.apply(Command::Delete { id: *id, at: None })?),
            Edit::Restore(id) => {
                let archived_at = self.archived(*id).ok_or_else(|| gone("That row"))?;
                self.deck.apply(Command::Restore { id: *id, archived_at })?;
            }
            Edit::Star(EventId::Item(id), on) => self.marks.mark_item(*id, |mark| mark.star = *on),
            Edit::Backdrop(EventId::Item(id), on) => self.marks.mark_item(*id, |mark| mark.backdrop = *on),
            Edit::Star(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.star = *on);
            }
            Edit::Backdrop(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.backdrop = Some(*on));
            }
            Edit::Hide(EventId::Feed(id), on) => {
                let event = feed(*id)?;
                self.marks.mark_event(&event, |mark| mark.hidden = *on);
            }
            Edit::Hide(EventId::Item(_), _) | Edit::Star(EventId::Job(_), _) | Edit::Backdrop(EventId::Job(_), _) | Edit::Hide(EventId::Job(_), _) => {
                return Err(BoardError { status: 400, message: "Only a calendar's events are hidden.".into() });
            }
        }
        Ok(())
    }

    fn block(&mut self, from: Option<&Block>, to: Option<&Block>, marks: &mut Vec<(u64, Session, OfBlock)>) -> Result<(), BoardError> {
        let was = match from {
            Some(from) => Some(self.session_of(from).ok_or_else(|| gone("That block"))?),
            None => None,
        };
        let mark = |block: &Block| OfBlock { done: block.done, kept: block.kept, planner: block.by_planner, why: block.why };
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
            self.marks.clear_block(from.task, was.start);
        }
        if let (Some(to), Some(session)) = (to, session) {
            marks.push((to.task, session, mark(to)));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::gather::{self, Gathered, Sources};
    use super::*;
    use crate::plan::{Plan, Settings, Why};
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
            let calendar = Subscription { id: 7, name: "Lectures".into(), url: String::new(), color: [1, 2, 3, 255], enabled: true };
            let filters = FeedFilters::default();
            let sources = Sources { items: &self.deck.items, archive: self.deck.archive.entries(), overlay: &self.overlay, subscriptions: &[calendar], filters: &filters, marks: &self.marks, now: now() };
            gather::plan(&sources, Settings::default(), 0)
        }

        fn write(&mut self, edits: &[Edit]) -> (Vec<Edit>, Result<(), BoardError>) {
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
        ];
        for (n, step) in steps.iter().enumerate() {
            let before = desk.read().plan;
            let marks = desk.marks.clone();
            let edits = step(&before);
            let mut expected = before.clone();
            expected.carry_out(&edits);
            let (done, result) = desk.write(&edits);
            result.unwrap();
            assert_eq!(done, edits);
            assert_eq!(state(&desk.read().plan), state(&expected), "step {n}");
            let back: Vec<Edit> = done.iter().rev().map(Edit::inverse).collect();
            let feeds = desk.read().feeds;
            assert!(Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.can(&back));
            Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() }.carry_out(&back).1.unwrap();
            assert_eq!(state(&desk.read().plan), state(&before), "step {n}, taken back");
            assert_eq!(desk.marks.since, marks.since);
            // And again, for the next step to go on from.
            desk.write(&edits).1.unwrap();
        }
    }

    /// What is not there any more cannot be changed: nothing is written, and
    /// the refusal says why.
    #[test]
    fn a_block_someone_else_moved_is_refused() {
        let mut desk = Desk::new();
        let report = desk.task("report");
        let here = Block::new(0, report, 1, 600, 660);
        desk.write(&[Edit::Block { from: None, to: Some(here.clone()) }]).1.unwrap();
        let away = Block::new(0, report, 1, 900, 960);
        desk.deck.apply(Command::MoveBlock { id: report, session: Some(0), day: NaiveDate::from_ymd_opt(2026, 12, 22).unwrap(), start: 600, minutes: 60 }).unwrap();
        let feeds = HashMap::new();
        let mut desktop = Desktop { deck: &mut desk.deck, marks: &mut desk.marks, feeds: &feeds, today: now().date_naive() };
        let edits = [Edit::Star(EventId::Item(1), true), Edit::Block { from: Some(here), to: Some(away) }, Edit::Finish(report)];
        assert!(!desktop.can(&edits));
        let (done, result) = desktop.carry_out(&edits);
        assert_eq!(done, edits[..1], "it stops there");
        assert!(result.unwrap_err().message.contains("no longer on the board"));
        assert!(desk.deck.items.iter().any(|item| item.id == report));
    }
}

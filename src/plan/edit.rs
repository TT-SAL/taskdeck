//! A change of the board as the main screen asks for it (CONSOLE,
//! DOCUMENTATION.md §14.19), and what it makes of a [`Plan`]. Whoever holds
//! the board carries it out there too: `console::write` on the real one.
//!
//! What the keys and the mouse do is worked out on a plan first. The
//! difference between the plan before and after is the smallest set of edits
//! that says it, so that a change of one block writes one block.

use std::hash::{Hash, Hasher};
use std::rc::Rc;

use chrono::NaiveDate;

use super::sorting::{Changed, OfEvent, Sorting};
use super::{Block, ByHand, Cadence, DAY, Event, EventId, JOB, OldPlan, Plan, ROUTINES, Task};

/// A routine as its rule: one record for every day it comes round on.
#[derive(Clone, Debug, PartialEq)]
pub struct Routine {
    pub id: u64,
    pub name: String,
    /// The weekdays it comes round on, bit 0 for Monday; none of them is only
    /// `day`.
    pub weekdays: u8,
    /// A day it is on, counted from today.
    pub day: i32,
    pub start: i32,
    pub end: i32,
}

/// One change. The days in it are counted from the plan's today. What is new
/// has no id yet (0): the board gives it one.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// A block that is set aside (`from` nothing), taken back (`to` nothing),
    /// moved, or marked.
    Block { from: Option<Block>, to: Option<Block> },
    /// A task that is made (`from` nothing), changed, or unmade (`to`
    /// nothing): then it is as if it had never been there.
    Task { from: Option<Task>, to: Option<Task> },
    /// An event of the user's own, likewise.
    Event { from: Option<Event>, to: Option<Event> },
    /// A routine, all of its days at once.
    Routine { from: Option<Routine>, to: Option<Routine> },
    /// A day is settled by hand: its kind, or its job's hours.
    Day { day: i32, from: ByHand, to: ByHand },
    /// The plans that are kept to be brought back.
    Plans { from: Vec<OldPlan>, to: Vec<OldPlan> },
    /// A task that is done leaves the board for the archive.
    Finish(u64),
    /// An item that is dropped, too: a task, or an event of the user's own.
    Drop(u64),
    /// What went to the archive comes back.
    Restore(u64),
    /// A landmark, or no longer one.
    Star(EventId, bool),
    /// An event that takes no time, or one that does.
    Backdrop(EventId, bool),
    /// An event of a calendar that this desktop does not show.
    Hide(EventId, bool),
    /// What was decided of the calendars' entries.
    Sorting { from: Rc<Sorting>, to: Rc<Sorting> },
    /// What the calendars have changed that nobody has seen yet.
    Changes { from: Vec<Changed>, to: Vec<Changed> },
}

impl Edit {
    /// What takes it back.
    pub fn inverse(&self) -> Edit {
        match self {
            Edit::Block { from, to } => Edit::Block { from: to.clone(), to: from.clone() },
            Edit::Task { from, to } => Edit::Task { from: to.clone(), to: from.clone() },
            Edit::Event { from, to } => Edit::Event { from: to.clone(), to: from.clone() },
            Edit::Routine { from, to } => Edit::Routine { from: to.clone(), to: from.clone() },
            Edit::Day { day, from, to } => Edit::Day { day: *day, from: to.clone(), to: from.clone() },
            Edit::Plans { from, to } => Edit::Plans { from: to.clone(), to: from.clone() },
            // The archive knows how it left the board.
            Edit::Finish(id) | Edit::Drop(id) => Edit::Restore(*id),
            Edit::Restore(id) => Edit::Drop(*id),
            Edit::Star(id, on) => Edit::Star(*id, !on),
            Edit::Backdrop(id, on) => Edit::Backdrop(*id, !on),
            Edit::Hide(id, on) => Edit::Hide(*id, !on),
            Edit::Sorting { from, to } => Edit::Sorting { from: to.clone(), to: from.clone() },
            Edit::Changes { from, to } => Edit::Changes { from: to.clone(), to: from.clone() },
        }
    }

    /// The same change when `days` midnights have passed.
    pub fn after_midnight(&mut self, days: i32) {
        match self {
            Edit::Block { from, to } => [from, to].into_iter().flatten().for_each(|block| block.day -= days),
            Edit::Task { from, to } => [from, to].into_iter().flatten().filter_map(|task| task.due.as_mut()).for_each(|due| due.0 -= days),
            Edit::Event { from, to } => [from, to].into_iter().flatten().for_each(|event| event.day -= days),
            Edit::Routine { from, to } => [from, to].into_iter().flatten().for_each(|routine| routine.day -= days),
            Edit::Day { day, .. } => *day -= days,
            Edit::Plans { from, to } => from.iter_mut().chain(to).for_each(|old| {
                old.day -= days;
                old.blocks.iter_mut().for_each(|block| block.day -= days);
            }),
            Edit::Finish(_) | Edit::Drop(_) | Edit::Restore(_) | Edit::Star(..) | Edit::Backdrop(..) | Edit::Hide(..) | Edit::Sorting { .. } | Edit::Changes { .. } => {}
        }
    }
}

/// What a block is known by on the screen: its task and when it starts, so
/// that it is the same one however often the board is read again. `nth` tells
/// two of one task apart that start together.
pub fn block_key(task: u64, date: NaiveDate, start: i32, nth: usize) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    (task, date, start, nth).hash(&mut hasher);
    hasher.finish()
}

/// Whether two blocks are the same time of the same task.
fn same_time(a: &Block, b: &Block) -> bool {
    (a.task, a.day, a.start, a.end) == (b.task, b.day, b.start, b.end)
}

/// Whether nothing at all about them differs but their keys.
fn same(a: &Block, b: &Block) -> bool {
    Block { id: b.id, ..a.clone() } == *b
}

impl Plan {
    /// Gives every block its key (`block_key`). To be called after the blocks
    /// are in or have changed; it does `index`'s work, too.
    pub fn key_blocks(&mut self) {
        let mut seen: std::collections::HashMap<(u64, i32, i32), usize> = std::collections::HashMap::new();
        for at in 0..self.blocks.len() {
            let (task, day, start) = (self.blocks[at].task, self.blocks[at].day, self.blocks[at].start);
            let nth = seen.entry((task, day, start)).or_insert(0);
            self.blocks[at].id = block_key(task, self.date(day), start, *nth);
            *nth += 1;
        }
        self.index();
    }

    /// The block with this key.
    pub fn block(&self, id: u64) -> Option<&Block> {
        self.blocks.iter().find(|block| block.id == id)
    }

    /// The event with this id; of a routine, today's or the next.
    pub fn event(&self, id: EventId) -> Option<&Event> {
        self.events.iter().find(|event| event.id == id)
    }

    /// The rule behind a routine's days. Its weekdays are those of the week
    /// that begins today.
    pub fn routine(&self, id: u64) -> Option<Routine> {
        let own = || self.events.iter().filter(move |event| event.id == EventId::Item(id) && event.routine.is_some());
        let first = own().min_by_key(|event| event.day)?;
        let weekdays = if first.repeats { own().filter(|event| (0..7).contains(&event.day)).fold(0, |set, event| set | 1 << self.weekday(event.day)) } else { 0 };
        Some(Routine { id, name: first.title.clone(), weekdays, day: first.day, start: first.start, end: first.end })
    }

    /// The routines that come round, in the order the board has them.
    pub fn routines(&self) -> Vec<Routine> {
        let mut ids: Vec<u64> = Vec::new();
        for event in self.events.iter().filter(|event| event.repeats) {
            if let EventId::Item(id) = event.id
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
        ids.into_iter().filter_map(|id| self.routine(id)).filter(|routine| routine.weekdays != 0).collect()
    }

    /// Whether a routine is on a day.
    pub fn falls_on(&self, routine: &Routine, day: i32) -> bool {
        if routine.weekdays == 0 { day == routine.day } else { routine.weekdays >> self.weekday(day) & 1 == 1 }
    }

    /// Puts a routine on each of its days from today on, up to `ahead` days
    /// on. It ends by midnight.
    pub fn add_routine(&mut self, routine: &Routine, ahead: i32) {
        for day in (0..ahead).filter(|day| self.falls_on(routine, *day)).collect::<Vec<_>>() {
            let mut event = Event::new(EventId::Item(routine.id), day, routine.start, routine.end.min(DAY), routine.name.as_str(), ROUTINES);
            (event.routine, event.repeats) = (Some(Cadence::of(routine.weekdays)), routine.weekdays != 0);
            self.events.push(event);
        }
    }

    /// Marks an entry of a calendar. `false` where there is none.
    fn mark_entry(&mut self, id: EventId, mark: impl FnOnce(&mut OfEvent)) -> bool {
        let at = self.entries.iter().position(|entry| EventId::Feed(entry.id) == id);
        at.map(|at| mark(&mut Rc::make_mut(&mut self.entries)[at].marked)).is_some()
    }

    /// An id no item has yet.
    fn unused_item(&self) -> u64 {
        let events = self.events.iter().filter_map(|event| if let EventId::Item(id) = event.id { Some(id) } else { None });
        self.tasks.iter().map(|task| task.id).chain(events).max().map_or(1, |last| last + 1)
    }

    /// The edits with an id for everything that is new in them, as this plan
    /// would give them. Where a board holds the plan, that one does.
    pub fn numbered(&self, edits: &[Edit]) -> Vec<Edit> {
        let (mut edits, mut next) = (edits.to_vec(), self.unused_item());
        let mut number = |id: &mut u64| {
            if *id == 0 {
                (*id, next) = (next, next + 1);
            }
        };
        for edit in &mut edits {
            match edit {
                Edit::Task { from: None, to: Some(task) } => number(&mut task.id),
                Edit::Event { from: None, to: Some(Event { id: EventId::Item(id), .. }) } => number(id),
                Edit::Routine { from: None, to: Some(routine) } => number(&mut routine.id),
                _ => {}
            }
        }
        edits
    }

    /// A key no block has yet, for one that is only being worked out.
    pub(crate) fn unused_key(&self) -> u64 {
        (1..).find(|id| self.block(*id).is_none()).unwrap_or(0)
    }

    /// Makes the changes in this plan. What has left the board cannot come
    /// back here: only the board's archive knows it.
    pub fn carry_out(&mut self, edits: &[Edit]) {
        for edit in &self.numbered(edits) {
            match edit {
                Edit::Task { from, to } => {
                    let at = from.as_ref().and_then(|from| self.tasks.iter().position(|task| task.id == from.id));
                    match (at, to) {
                        (Some(at), Some(to)) => self.tasks[at] = to.clone(),
                        (Some(at), None) => {
                            let gone = self.tasks.remove(at).id;
                            self.blocks.retain(|block| block.task != gone);
                        }
                        (None, Some(to)) => self.tasks.push(to.clone()),
                        (None, None) => {}
                    }
                }
                Edit::Event { from, to } => {
                    let at = from.as_ref().and_then(|from| self.events.iter().position(|event| event.id == from.id));
                    match (at, to) {
                        (Some(at), Some(to)) => self.events[at] = to.clone(),
                        (Some(at), None) => drop(self.events.remove(at)),
                        (None, Some(to)) => self.events.push(to.clone()),
                        (None, None) => {}
                    }
                }
                Edit::Routine { from, to } => {
                    if let Some(from) = from {
                        self.events.retain(|event| event.id != EventId::Item(from.id));
                    }
                    if let Some(to) = to {
                        self.add_routine(to, self.days());
                    }
                }
                Edit::Day { day, to, .. } => self.settle(*day, to, JOB),
                Edit::Plans { to, .. } => self.old_plans = to.clone(),
                Edit::Block { from, to } => {
                    let at = from.as_ref().and_then(|from| self.blocks.iter().position(|block| block.gone.is_none() && same_time(block, from)));
                    match (at, to) {
                        (Some(at), Some(to)) => self.blocks[at] = to.clone(),
                        (Some(at), None) => {
                            self.blocks.remove(at);
                        }
                        (None, Some(to)) => self.blocks.push(to.clone()),
                        (None, None) => {}
                    }
                }
                Edit::Finish(id) | Edit::Drop(id) => {
                    let name = self.task(*id).map(|task| (task.name.clone(), task.severity));
                    self.tasks.retain(|task| task.id != *id);
                    self.events.retain(|event| event.id != EventId::Item(*id));
                    // What was worked on earlier days stays there.
                    self.blocks.retain_mut(|block| {
                        if block.task != *id || block.gone.is_some() {
                            return true;
                        }
                        block.gone = name.clone();
                        block.done && block.day < 0
                    });
                }
                Edit::Restore(_) => {}
                Edit::Star(id, on) => {
                    self.events.iter_mut().filter(|event| event.id == *id).for_each(|event| event.star = *on);
                    self.mark_entry(*id, |mark| mark.star = Some(*on));
                }
                Edit::Backdrop(id, on) => {
                    self.events.iter_mut().filter(|event| event.id == *id).for_each(|event| event.backdrop = *on);
                    self.mark_entry(*id, |mark| mark.backdrop = Some(*on));
                }
                Edit::Hide(id, on) => {
                    if self.mark_entry(*id, |mark| mark.hidden = *on) {
                        self.sort_out();
                    } else if *on {
                        self.events.retain(|event| event.id != *id);
                    }
                }
                Edit::Sorting { to, .. } => {
                    self.sorting = to.clone();
                    self.sort_out();
                }
                Edit::Changes { to, .. } => {
                    self.changes = to.clone();
                    self.sort_out();
                }
            }
        }
        self.key_blocks();
    }

    /// The edits that make this plan `after`: the days that were settled by
    /// hand, the kept plans, and the blocks.
    pub fn edits_to(&self, after: &Plan) -> Vec<Edit> {
        let mut days: Vec<i32> = [self, after].into_iter().flat_map(|plan| plan.switched.keys().chain(plan.own_job.keys())).copied().collect();
        days.sort_unstable();
        days.dedup();
        let mut edits: Vec<Edit> = days.into_iter().map(|day| Edit::Day { day, from: self.by_hand(day), to: after.by_hand(day) }).filter(|edit| !matches!(edit, Edit::Day { from, to, .. } if from == to)).collect();
        if self.old_plans != after.old_plans {
            edits.push(Edit::Plans { from: self.old_plans.clone(), to: after.old_plans.clone() });
        }
        edits.extend(self.block_edits(after));
        edits
    }

    /// The edits that make this plan's blocks `after`'s: what stays as it is
    /// is not touched, and where a task's block only goes elsewhere it is
    /// moved, not taken back and set aside anew.
    pub fn block_edits(&self, after: &Plan) -> Vec<Edit> {
        let live = |plan: &Plan| plan.blocks.iter().filter(|block| block.gone.is_none()).cloned().collect::<Vec<_>>();
        let (mut old, mut new) = (live(self), live(after));
        let mut edits = Vec::new();
        // At the same time: untouched, or only marked otherwise.
        new.retain(|to| {
            let Some(at) = old.iter().position(|from| same_time(from, to)) else { return true };
            let from = old.remove(at);
            if !same(&from, to) {
                edits.push(Edit::Block { from: Some(from), to: Some(to.clone()) });
            }
            false
        });
        // Of the rest, each new one takes the place of an old one of its task:
        // the one it was, or the first.
        let by_time = |block: &Block| (block.day, block.start, block.end);
        old.sort_by_key(by_time);
        new.sort_by_key(by_time);
        let mut moved = Vec::new();
        for own in [true, false] {
            new.retain(|to| {
                let Some(at) = old.iter().position(|from| from.task == to.task && (!own || from.id == to.id)) else { return true };
                moved.push(Edit::Block { from: Some(old.remove(at)), to: Some(to.clone()) });
                false
            });
        }
        edits.extend(old.into_iter().map(|from| Edit::Block { from: Some(from), to: None }));
        edits.extend(moved);
        edits.extend(new.into_iter().map(|to| Edit::Block { from: None, to: Some(to) }));
        edits
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Event, Settings, Task};
    use super::*;

    fn plan(blocks: &[(u64, i32, i32, i32)]) -> Plan {
        let mut plan = Plan::new(NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), 793, Settings::default());
        plan.tasks = (1..=3).map(|id| Task::new(id, format!("task {id}"))).collect();
        plan.events = vec![Event::new(EventId::Item(9), 1, 600, 660, "lunch", 0), Event::new(EventId::Feed(7), 1, 700, 760, "lecture", 0)];
        plan.blocks = blocks.iter().map(|(task, day, start, end)| Block::new(0, *task, *day, *start, *end)).collect();
        plan.key_blocks();
        plan
    }

    fn times(plan: &Plan) -> Vec<(u64, i32, i32, i32)> {
        let mut times: Vec<_> = plan.blocks.iter().map(|b| (b.task, b.day, b.start, b.end)).collect();
        times.sort_unstable();
        times
    }

    /// The edits between two plans, carried out, make the one the other, and
    /// their inverses in turn take it back; only what differs is touched.
    #[test]
    fn a_difference_is_said_and_taken_back() {
        let before = plan(&[(1, 1, 600, 660), (1, 1, 700, 760), (2, 1, 800, 860), (3, 2, 600, 660)]);
        // One of task 1's shifts onto the other's place, which goes on; 2's
        // goes; 3 gets a second.
        let mut after = plan(&[(1, 1, 700, 760), (1, 1, 760, 820), (3, 2, 600, 660), (3, 3, 600, 630)]);
        after.blocks[2].done = true;
        let edits = before.block_edits(&after);
        assert_eq!(edits.len(), 4, "{edits:?}");
        let mut now = before.clone();
        now.carry_out(&edits);
        assert_eq!(times(&now), times(&after));
        assert!(now.blocks.iter().find(|b| (b.task, b.day) == (3, 2)).unwrap().done);
        let back: Vec<Edit> = edits.iter().rev().map(Edit::inverse).collect();
        now.carry_out(&back);
        assert_eq!(times(&now), times(&before));
        assert!(before.block_edits(&now).is_empty());
        assert!(before.block_edits(&before).is_empty());
    }

    /// A key stays the same over readings, and differs for two that start
    /// together.
    #[test]
    fn a_block_keeps_its_key() {
        let one = plan(&[(1, 1, 600, 660), (2, 1, 600, 660)]);
        let two = plan(&[(3, 0, 900, 960), (2, 1, 600, 630), (1, 1, 600, 660), (1, 1, 600, 720)]);
        assert_eq!(one.blocks[0].id, two.blocks[2].id);
        assert_eq!(one.blocks[1].id, two.blocks[1].id, "a longer one is the same block");
        assert_ne!(two.blocks[2].id, two.blocks[3].id);
    }

    /// A finished task leaves with what was still to come; what was worked
    /// stays on its days, under its name.
    #[test]
    fn what_leaves_the_board_leaves_its_work_behind() {
        let mut plan = plan(&[(1, -1, 600, 660), (1, 0, 600, 660), (1, 1, 800, 860), (2, 1, 900, 960)]);
        for at in [0, 1] {
            plan.blocks[at].done = true;
        }
        plan.blocks.push(Block::new(0, 1, -2, 600, 660));
        plan.key_blocks();
        plan.carry_out(&[Edit::Finish(1)]);
        assert_eq!(plan.tasks.len(), 2);
        assert_eq!(times(&plan), [(1, -1, 600, 660), (2, 1, 900, 960)], "today's shows from tomorrow on; one nobody confirmed was not worked");
        assert_eq!(plan.blocks[0].gone.as_ref().unwrap().0, "task 1");
        plan.carry_out(&[Edit::Star(EventId::Item(9), true), Edit::Backdrop(EventId::Item(9), true), Edit::Hide(EventId::Feed(7), true)]);
        assert_eq!(plan.events.len(), 1);
        assert!(plan.events[0].star && plan.events[0].backdrop);
        plan.carry_out(&[Edit::Drop(9)]);
        assert!(plan.events.is_empty());
    }

    /// After midnight an edit still names the same day.
    #[test]
    fn an_edit_follows_midnight() {
        let mut edit = Edit::Block { from: None, to: Some(Block::new(1, 1, 2, 600, 660)) };
        edit.after_midnight(1);
        assert_eq!(edit.inverse(), Edit::Block { from: Some(Block::new(1, 1, 1, 600, 660)), to: None });
    }
}

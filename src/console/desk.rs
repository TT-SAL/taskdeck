//! What the keys and the mouse do on the main screen (CONSOLE,
//! DOCUMENTATION.md §14.19): which task is selected, the block that is in
//! hand, the picked item, the question about a block that has ended, the typed
//! line (`line`), a preview that waits for an answer (`offer`), and what was
//! last said about it all.
//!
//! No window and no board in here: a key, or a press of the mouse on something,
//! goes in with the board as it is, and out come the changes to make
//! ([`Edit`]). It is the prototype's `act.js` and `mouse.js` (branch
//! `design/next-screen`); where it does something else, the comment says so.

use std::collections::BTreeMap;

use super::line::{self, Does, For, Found, Ink, Line, Made, Was, Words, Would};
use super::offer::{Of, Offer};
use super::{Item, Parts, Scale, Step, View, clock, day_name, duration, plan};
use crate::plan::edit::Edit;
use crate::plan::planner::{Fill, Proposed, Redo};
use crate::plan::sorting::Waiting;
use crate::plan::typed::{amount, hours, quoted, window};
use crate::plan::{Block, ByHand, DayType, EventId, JOB, JobHours, Plan, Span, Task, Why, quarter_down, quarter_up};

/// The board as the keys act on it.
pub struct Scene<'a> {
    pub plan: &'a Plan,
    /// The tasks from the top of the list down.
    pub order: &'a [u64],
    pub parts: Parts,
}

impl Scene<'_> {
    /// The last day the board can show with the weeks paged like this.
    fn last(&self, view: &View) -> i32 {
        (self.plan.days() - 1).max(self.plan.last_row() + 7 * (view.weeks_on + 5))
    }
}

/// A key, by what it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Left,
    Right,
    Up,
    Down,
    /// Tab, and Shift with it.
    Tab,
    BackTab,
    /// `{` `[` or Shift ←, and `}` `]` or Shift →.
    Shorter,
    Longer,
    /// Enter, or the space bar.
    Enter,
    Escape,
    /// Delete, or Backspace.
    Remove,
    /// Page Down and Page Up.
    Further,
    Nearer,
    /// Shift with ↑ and ↓, in the typed line: a quarter of an hour.
    Sooner,
    Later,
    /// A letter, small, a digit or a sign.
    Key(char),
    /// A letter with Shift, small as well: this one alone.
    Alone(char),
}

/// What the keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The typed line.
    Typing,
    /// The board and the task list.
    Rest,
    Hand,
    /// A preview.
    Offered,
    Asking,
    /// An entry of the inbox.
    Sorting,
    Picked,
}

/// What came of a key or a press.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// It means nothing here.
    Nothing,
    /// Only what is shown has changed, if anything.
    Shown,
    /// The board is to be changed, all of it one step for `u`.
    Edit(Vec<Edit>),
    /// The last change is to be taken back.
    Undo,
    /// Every day row is to show these hours, from and to.
    Window(Span),
    /// One of the pages is to open.
    Page(Page),
}

/// What is not on the main screen has a page of its own over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Settings,
    Archive,
}

/// A block that is held: a new one for a task, or one that was lifted.
#[derive(Clone, Debug, PartialEq)]
pub struct Hand {
    pub task: u64,
    pub day: i32,
    pub start: i32,
    pub end: i32,
    /// How long it would like to be; a short stretch cuts it.
    pub want: i32,
    pub from: Option<Block>,
    /// Nothing follows it: a block that is planned again after an answer.
    once: bool,
}

impl Hand {
    pub fn minutes(&self) -> i32 {
        self.end - self.start
    }

    /// Whether a block is the one it was lifted from, which is not in its way.
    fn left_out(&self) -> impl Fn(u64) -> bool + use<> {
        let from = self.from.as_ref().map(|block| block.id);
        move |id| from == Some(id)
    }

    fn put(&mut self, day: i32, (start, end): Span) {
        (self.day, self.start, self.end) = (day, start, end);
    }
}

/// What is being done, as far as it shows on the board.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acting {
    pub selected: Option<u64>,
    pub hand: Option<InHand>,
    /// Where `p` would put the selected task.
    pub preview: Option<(i32, Span)>,
    pub picked: Option<Item>,
    /// The events that the open entry of the inbox is about.
    pub sorted: Vec<EventId>,
    /// The block that is being dragged elsewhere.
    pub lifted: Option<u64>,
    /// What the typed line would make.
    pub would: Option<Would>,
    /// The words that are searched for: what has them stands out, and the rest
    /// steps back.
    pub finds: Vec<String>,
    pub offer: Option<Offered>,
}

/// A preview as the board shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offered {
    pub blocks: Vec<Proposed>,
    /// The one under the cursor.
    pub at: usize,
    /// The blocks that make way: not shown meanwhile.
    pub drops: Vec<u64>,
    /// Only this day is planned, and the others step back.
    pub only: Option<i32>,
    /// The days that are settled with it.
    pub days: Vec<(i32, ByHand)>,
}

/// The block in hand as its day shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct InHand {
    pub task: u64,
    pub day: i32,
    pub start: i32,
    pub end: i32,
    /// The block it was lifted from: that one is not there meanwhile.
    pub from: Option<u64>,
    /// The day's free stretches by their numbers less one.
    numbers: Vec<Span>,
}

impl InHand {
    /// The number of a free stretch, which lies within the one that had it.
    pub fn number_of(&self, span: Span) -> Option<usize> {
        self.numbers.iter().position(|base| span.0 >= base.0 && span.1 <= base.1).map(|at| at + 1)
    }
}

/// The line under the typed line after a change, until the next key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    /// "u takes it back" goes with it.
    pub undo: bool,
    /// Something did not work.
    pub warns: bool,
    /// The task that it offers to archive with `x`.
    pub archives: Option<u64>,
}

/// What leads to the page where the usual week is set.
pub const USUAL: &str = "Usual week and hours…";

/// A choice of the small menu on an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// As a line; a routine, all of its days.
    Edit,
    /// A task that prepares for it.
    Prepare,
    Split,
    /// The day after its own.
    NextDay,
    RemoveBlock,
    Star,
    Backdrop,
    RemoveEvent,
    /// Of the job on one day: half an hour longer, or shorter, or none.
    LongerJob,
    ShorterJob,
    NoJob,
    /// The kinds that day can be, in a menu of their own; and the page where
    /// the usual week is set.
    Kinds,
    Usual,
    /// The days of an event over several days become off days.
    OffDays,
}

/// This week's share, gone through task by task with each block in hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    /// The tasks that are left, and how much of each belongs to this week.
    pub queue: Vec<(u64, i32)>,
    pub of: usize,
}

impl Review {
    /// How far it is: "This week's share · 1 of 4 · Renew home insurance: 30m
    /// to plan this week".
    pub fn says(&self, plan: &Plan) -> Option<String> {
        let (id, need) = self.queue.first()?;
        Some(format!("This week’s share · {} of {} · {}: {} to plan this week", self.of - self.queue.len() + 1, self.of, plan.task(*id)?.name, duration(*need)))
    }
}

/// What is being done on the board.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub view: View,
    pub selected: Option<u64>,
    pub hand: Option<Hand>,
    pub picked: Option<Item>,
    /// The question that is open, by its place among those that wait; and the
    /// block it is about, as long as it was not answered.
    pub asking: Option<usize>,
    asks: Option<u64>,
    /// The entry of the inbox that is open, by its place; and what it is
    /// about, as long as nothing was decided there.
    pub inbox: Option<usize>,
    reads: Option<EventId>,
    pub line: Line,
    pub offer: Option<Offer>,
    pub review: Option<Review>,
    /// The sheet with all keys is open.
    pub sheet: bool,
    pub said: Option<Said>,
    /// The free stretches as they were when the block was taken in hand, each
    /// by its number less one, so that "3" is still "3" after a drop.
    numbers: BTreeMap<i32, Vec<Span>>,
    /// The board has changed by what was done here.
    mine: bool,
    /// How many midnights have passed since the board was last followed.
    passed: i32,
}

impl Desk {
    pub fn mode(&self) -> Mode {
        if self.line.open {
            Mode::Typing
        } else if self.hand.is_some() {
            Mode::Hand
        } else if self.offer.is_some() {
            Mode::Offered
        } else if self.asking.is_some() {
            Mode::Asking
        } else if self.inbox.is_some() {
            Mode::Sorting
        } else if self.picked.is_some() {
            Mode::Picked
        } else {
            Mode::Rest
        }
    }

    /// What is in view: the day of the block in hand is in front, whatever was
    /// there before, and so is that of something that is typed.
    pub fn shown(&self, plan: &Plan) -> View {
        let mut view = self.view;
        if let Some(hand) = &self.hand {
            view.front = Some(hand.day);
        } else if let Some(day) = self.offer.as_ref().and_then(Offer::day) {
            view.front = Some(day);
        } else if let Some(day) = self.typed_day(plan).filter(|day| self.line.open && (0..plan.days()).contains(day)) {
            view.front = Some(day);
        } else if let Some(day) = self.sorted_day(plan) {
            // Its week comes into view, or it to the front. A deadline that has
            // passed is not on the board any more.
            let there = super::page_for(plan, &View { front: Some(day), ..view });
            (view.front, view.weeks_on) = (Some(day).filter(|day| (0..plan.days()).contains(day)).or(view.front), there);
        }
        view.weeks_on = super::page_for(plan, &view);
        view
    }

    /// The day of the entry of the inbox that is open.
    fn sorted_day(&self, plan: &Plan) -> Option<i32> {
        Some(plan.when(plan.inbox.get(self.inbox?)?)?.0)
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.said = Some(Said { text: text.into(), undo: false, warns: false, archives: None });
    }

    /// Says that a change was taken back. `waited` entries of the inbox had been
    /// there before: one that has come back is not in sight on the board.
    pub fn taken_back(&mut self, plan: &Plan, waited: usize) {
        let again = plan.inbox.len() > waited && self.mode() == Mode::Rest;
        self.say(if again { "Taken back: it waits in the inbox again · i opens it" } else { "Taken back" });
    }

    /// The selection that taking the next change back returns to: a preview has
    /// one of its own while it is open.
    pub fn returns_to(&self) -> Option<u64> {
        self.offer.as_ref().map_or(self.selected, |offer| offer.selected)
    }

    /// Another part of the board is looked at. Where the weeks start then is
    /// said, for their rows all look alike.
    pub fn look(&mut self, plan: &Plan, step: Step) {
        if let Step::Front(day) = step
            && !self.reaches(plan, day)
        {
            return;
        }
        self.view.step(plan, step);
        if let Step::Weeks(_) = step {
            self.say(match self.view.weeks_on {
                0 => "Weeks ahead: back to the nearest five".to_string(),
                on => format!("Weeks ahead now start {} · {} further on · Esc or t returns", day_name(plan, plan.last_row() + 1 + 7 * on, true), super::count(on as usize, "week")),
            });
        }
    }

    /// Whether the board can show a day at all, and if not, says so.
    fn reaches(&mut self, plan: &Plan, day: i32) -> bool {
        let there = day <= super::last_day(plan);
        if !there {
            let date = |day: i32| plan.date(day).format("%-d %b %Y");
            self.warn(format!("{} is further ahead than the board goes: that is {}", date(day), date(super::last_day(plan))));
        }
        there
    }

    /// Says why something did not work.
    pub fn warn(&mut self, text: impl Into<String>) {
        self.said = Some(Said { text: text.into(), undo: false, warns: true, archives: None });
    }

    /// Says what a change did; it can be taken back.
    pub(super) fn told(&mut self, text: impl Into<String>, edits: Vec<Edit>) -> Act {
        self.said = Some(Said { text: text.into(), undo: true, warns: false, archives: None });
        Act::Edit(edits)
    }

    /// The number a free stretch of `day` has while a block is in hand.
    fn number_of(&self, day: i32, span: Span) -> Option<usize> {
        self.numbers.get(&day)?.iter().position(|base| span.0 >= base.0 && span.1 <= base.1).map(|at| at + 1)
    }

    /// All of it that shows on the board. While something is dragged nothing
    /// else is going on.
    pub fn acting(&self, scene: &Scene, drag: Option<&Drag>) -> Acting {
        let hand = self.hand.as_ref().map(|hand| InHand {
            task: hand.task,
            day: hand.day,
            start: hand.start,
            end: hand.end,
            from: hand.from.as_ref().map(|from| from.id),
            numbers: self.numbers.get(&hand.day).cloned().unwrap_or_default(),
        });
        Acting {
            selected: self.selected,
            hand,
            preview: if drag.is_some() { None } else { self.preview(scene) },
            picked: self.picked,
            sorted: self.inbox.and_then(|at| scene.plan.inbox.get(at)).map_or(Vec::new(), |waiting| waiting.entries().to_vec()),
            lifted: drag.and_then(Drag::lifted),
            would: self.made(scene.plan).and_then(|made| made.shown),
            finds: self.finds(),
            offer: self.offer.as_ref().map(|offer| Offered {
                blocks: offer.blocks.clone(),
                at: offer.at,
                drops: offer.drops.clone(),
                only: if let Of::Day { day, .. } = offer.of { Some(day) } else { None },
                days: offer.days.clone(),
            }),
        }
    }

    /// The board as the preview would settle its days, which show at once.
    pub fn draft(&self, plan: &Plan) -> Option<Plan> {
        self.offer.as_ref()?.draft(plan)
    }

    /// Where `p` would put the selected task, while nothing else is going on.
    pub fn preview(&self, scene: &Scene) -> Option<(i32, Span)> {
        if self.mode() != Mode::Rest || self.view.back > 0 {
            return None;
        }
        let plan = scene.plan;
        let task = plan.task(self.selected?).filter(|task| !plan.fully_planned(task))?;
        let landing = plan.place(task, self.view.front.unwrap_or(0), scene.last(&self.view))?;
        Some((landing.day, (landing.start, landing.end)))
    }

    /// What was asked for has been done: a task that was just made is the one
    /// to go on with.
    pub fn carried_out(&mut self, edits: &[Edit]) {
        (self.asks, self.mine) = (None, true);
        let made = edits.iter().find_map(|edit| if let Edit::Task { from: None, to: Some(task) } = edit { Some(task.id) } else { None });
        self.selected = made.or(self.selected);
    }

    /// The last change was taken back, and this is selected again.
    pub fn returned(&mut self, selected: Option<u64>) {
        (self.selected, self.asks, self.mine) = (selected, None, true);
    }

    /// Goes on after the board has changed, here or on another device: what is
    /// no longer there is let go of. Where that was not done here it is said,
    /// for the next key would act on something else.
    pub fn follow(&mut self, scene: &Scene) {
        let plan = scene.plan;
        let elsewhere = !std::mem::take(&mut self.mine);
        let held = (self.selected, self.picked);
        self.selected = self.selected.filter(|id| plan.task(*id).is_some());
        self.picked = self.picked.filter(|item| match item {
            Item::Event(id) => plan.event(*id).is_some(),
            Item::Block(id) => plan.block(*id).is_some(),
            Item::Proposed(_) => false,
        });
        if elsewhere && held != (self.selected, self.picked) {
            // Nor is a task selected any more that lay under what was picked.
            (self.selected, self.picked) = (None, None);
            self.warn("What was selected has changed elsewhere and was let go");
        }
        if let Some(hand) = &self.hand {
            let there = plan.task(hand.task).is_some() && hand.from.as_ref().is_none_or(|from| plan.block(from.id).is_some_and(|block| block.end == from.end));
            if !there {
                self.hand = None;
                self.warn("The block in hand has changed elsewhere and was put away");
            }
        }
        match std::mem::take(&mut self.passed) {
            0 => {}
            days => self.line.dates_again(plan, days),
        }
        let there = match self.line.purpose {
            For::Task(id) => plan.task(id).is_some(),
            For::Event(id) | For::Routine(id) => plan.event(EventId::Item(id)).is_some(),
            For::Job(day, at) => plan.event(EventId::Job(day, at)).is_some(),
            For::Prepare(id) => plan.event(id).is_some(),
            For::Worked(id) => plan.block(id).is_some(),
            For::Sort { entry, .. } | For::ShortName(entry) => plan.entry(entry).is_some(),
            For::New | For::Push | For::Find => true,
        };
        if !there {
            if self.line.purpose.is_once() {
                self.close_line();
            } else {
                self.line.purpose = For::New;
                self.warn("It has left the board meanwhile · Enter adds it anew");
            }
        }
        if self.offer.as_ref().is_some_and(|offer| !offer.holds(plan)) {
            self.put_away();
            self.warn("The board has changed meanwhile, so the preview was put away");
        }
        // The question that is open stays with its block.
        let waiting = self.waiting(scene);
        let still = self.asks.map(|id| waiting.iter().position(|block| block.id == id));
        if still == Some(None) && self.asking.take().is_some() {
            self.warn("The block that was asked about has changed elsewhere");
        }
        self.asking = self.asking.filter(|_| !waiting.is_empty()).map(|at| still.flatten().unwrap_or(at).min(waiting.len().saturating_sub(1)));
        self.asks = self.asking.and_then(|at| waiting.get(at)).map(|block| block.id);
        // The entry that is being read stays open, also where a calendar has
        // brought something before it.
        let still = self.reads.and_then(|id| plan.inbox.iter().position(|waiting| waiting.first() == id));
        self.inbox = self.inbox.filter(|_| !plan.inbox.is_empty()).map(|at| still.unwrap_or(at).min(plan.inbox.len().saturating_sub(1)));
        self.reads = self.inbox.and_then(|at| plan.inbox.get(at)).map(Waiting::first);
        self.number(plan);
    }

    /// When `days` midnights have passed the days are called otherwise, but
    /// stay the same.
    pub fn after_midnight(&mut self, days: i32) {
        self.view.after_midnight(days);
        if let Some(mut hand) = self.hand.take().filter(|hand| hand.day >= days) {
            hand.day -= days;
            if let Some(from) = &mut hand.from {
                from.day -= days;
            }
            self.hand = Some(hand);
        }
        self.numbers.clear();
        self.line.after_midnight(days);
        self.passed += days;
        if self.offer.is_some() {
            self.put_away();
            self.warn("Midnight: the preview was put away · nothing was changed");
        }
    }

    /// The blocks that wait for an answer.
    pub fn waiting<'a>(&self, scene: &Scene<'a>) -> Vec<&'a Block> {
        if scene.parts.follow_up { scene.plan.waiting() } else { Vec::new() }
    }

    /// The block the open question is about.
    pub fn asked<'a>(&self, scene: &Scene<'a>) -> Option<&'a Block> {
        self.waiting(scene).get(self.asking?).copied()
    }

    // ------------------------------------------------------------ the keys

    /// A key is pressed.
    pub fn press(&mut self, scene: &Scene, key: Press) -> Act {
        let offered = self.said.take().and_then(|said| said.archives);
        let act = match self.mode() {
            Mode::Rest if key == Press::Key('x') && offered.is_some() => self.leave(scene, offered, true),
            Mode::Typing => self.line_key(scene, key),
            Mode::Hand => self.hand_key(scene, key),
            Mode::Offered => self.offer_key(scene.plan, key),
            Mode::Asking => self.asking_key(scene, key),
            Mode::Sorting => self.inbox_key(scene, key),
            Mode::Picked => self.picked_key(scene, key),
            Mode::Rest => self.rest_key(scene, key),
        };
        self.settle(scene.plan, act)
    }

    /// Numbers the free stretches for what is in hand now. Where the board is
    /// to change first, `follow` does it after.
    fn settle(&mut self, plan: &Plan, act: Act) -> Act {
        if !matches!(act, Act::Edit(_)) {
            self.number(plan);
        }
        self.asks = self.asking.filter(|_| !matches!(act, Act::Edit(_) | Act::Undo)).and_then(|at| plan.waiting().get(at).map(|block| block.id));
        // Where something was decided, the next one takes its place.
        self.reads = self.inbox.filter(|_| !matches!(act, Act::Edit(_) | Act::Undo)).and_then(|at| plan.inbox.get(at)).map(Waiting::first);
        act
    }

    /// The keys that act on the board and on the list.
    pub(super) fn rest_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let day = self.view.front.unwrap_or(0);
        let place = self.selected.and_then(|id| scene.order.iter().position(|other| *other == id));
        let step = |desk: &mut Desk, step: Step| {
            desk.look(plan, step);
            Act::Shown
        };
        match key {
            Press::Tab | Press::BackTab => {
                self.picked = self.next_item(plan, day, key == Press::Tab);
                Act::Shown
            }
            // The list goes round: past the last task is the first.
            Press::Down | Press::Key('j') if !scene.order.is_empty() => {
                self.selected = Some(scene.order[place.map_or(0, |at| (at + 1) % scene.order.len())]);
                Act::Shown
            }
            Press::Up | Press::Key('k') if !scene.order.is_empty() => {
                let last = scene.order.len() - 1;
                self.selected = Some(scene.order[place.map_or(last, |at| at.checked_sub(1).unwrap_or(last))]);
                Act::Shown
            }
            Press::Enter | Press::Key('p') => {
                let Some(task) = self.selected.and_then(|id| plan.task(id)) else { return Act::Nothing };
                match plan.place(task, day, scene.last(&self.view)) {
                    Some(landing) => {
                        let from = landing.lifts.and_then(|id| plan.block(id)).cloned();
                        let want = if from.is_some() { landing.end - landing.start } else { self.need_of(plan, task) };
                        self.hand = Some(Hand { task: task.id, day: landing.day, start: landing.start, end: landing.end, want, from, once: false });
                    }
                    None => self.warn(format!("No day in view has a free stretch for {}", task.name)),
                }
                Act::Shown
            }
            Press::Key('x') => self.leave(scene, self.selected, true),
            Press::Remove => self.leave(scene, self.selected, false),
            Press::Key('b') => {
                if let Some(first) = blocks_of(plan, day).first() {
                    self.lift(first);
                }
                Act::Shown
            }
            Press::Key('c') if scene.parts.follow_up => {
                if self.waiting(scene).is_empty() {
                    self.say("No block is waiting for an answer");
                } else {
                    self.asking = Some(0);
                }
                Act::Shown
            }
            Press::Key('i') => {
                if plan.inbox.is_empty() {
                    self.say("Nothing waits in the inbox");
                } else {
                    self.inbox = Some(0);
                }
                Act::Shown
            }
            Press::Key('u') => Act::Undo,
            // Always a new line, never the rest of a change that was left.
            Press::Key('n') => {
                if self.line.purpose == For::New && !self.line.text.is_empty() {
                    self.line.open = true;
                } else {
                    self.open_line(plan, For::New, String::new());
                }
                Act::Shown
            }
            Press::Key('e') => {
                let Some(task) = self.selected.and_then(|id| plan.task(id)) else { return Act::Nothing };
                self.open_line(plan, For::Task(task.id), plan.task_line(task));
                Act::Shown
            }
            Press::Key('/') => {
                self.open_line(plan, For::Find, String::new());
                Act::Shown
            }
            Press::Key('r') => {
                self.open_line(plan, For::Push, String::new());
                Act::Shown
            }
            Press::Key('o') => {
                let until = plan.window().1 / 60;
                self.open_line(plan, For::New, format!("off {} {}-{until} ", plan.day_written(day), 19.min(until - 1)));
                Act::Shown
            }
            Press::Key('f' | 'g') if self.view.back > 0 => {
                self.say("Earlier days cannot be planned");
                Act::Shown
            }
            Press::Key('f') => {
                let offer = Offer::fill(plan, day, Fill::Room, self.selected);
                self.offered(offer)
            }
            Press::Key('g') => {
                let offer = Offer::reset(plan, Redo::Planners, self.selected);
                self.offered(offer)
            }
            Press::Key('d') if self.view.back > 0 => {
                self.say("Earlier days cannot be switched");
                Act::Shown
            }
            Press::Key('d') => self.switch(plan, &[day], if plan.day_type(day) == DayType::Remote { DayType::Office } else { DayType::Remote }),
            Press::Key('w') => self.start_review(scene, day),
            Press::Right | Press::Key('l') => step(self, Step::Next),
            Press::Left | Press::Key('h') => step(self, Step::Previous),
            Press::Key('t') => step(self, Step::Today),
            Press::Further => step(self, Step::Weeks(5)),
            Press::Nearer => step(self, Step::Weeks(-5)),
            Press::Key('?') => {
                self.sheet = !self.sheet;
                Act::Shown
            }
            Press::Key('s') => Act::Page(Page::Settings),
            Press::Key('a') => Act::Page(Page::Archive),
            Press::Escape if self.sheet => {
                self.sheet = false;
                Act::Shown
            }
            Press::Escape => {
                if !self.view.step(plan, Step::Back) {
                    self.selected = None;
                }
                Act::Shown
            }
            _ => Act::Nothing,
        }
    }

    /// A task leaves the board, finished or dropped. If it was selected, the
    /// next one is.
    fn leave(&mut self, scene: &Scene, id: Option<u64>, finished: bool) -> Act {
        let Some(task) = id.and_then(|id| scene.plan.task(id)) else { return Act::Nothing };
        if self.selected == id {
            let at = scene.order.iter().position(|id| *id == task.id).unwrap_or(0);
            self.selected = scene.order.get(at + 1).or_else(|| at.checked_sub(1).and_then(|before| scene.order.get(before))).copied();
        }
        if finished {
            self.told(format!("Done: {}", task.name), vec![Edit::Finish(task.id)])
        } else {
            self.told(format!("Dropped into the archive: {}", task.name), vec![Edit::Drop(task.id)])
        }
    }

    // ------------------------------------------------------------ a block in hand

    /// What a new block for a task would like to be, in minutes: what is left
    /// to plan, or an hour.
    fn need_of(&self, plan: &Plan, task: &Task) -> i32 {
        let left = if plan.fully_planned(task) { task.estimate.unwrap_or(0) } else { plan.left(task) };
        if left > 0 { quarter_up(left) } else { 60 }
    }

    /// Takes a block of the board in hand.
    fn lift(&mut self, block: &Block) {
        self.picked = None;
        self.hand = Some(Hand { task: block.task, day: block.day, start: block.start, end: block.end, want: block.minutes(), from: Some(block.clone()), once: false });
    }

    /// Takes a new block of `want` minutes in hand, from `day` on; `after`
    /// leaves out what begins earlier on it, `only` keeps to it. `false` where
    /// nothing is free.
    #[allow(clippy::too_many_arguments)]
    fn take(&mut self, plan: &Plan, task: u64, day: i32, last: i32, want: i32, after: i32, only: bool, once: bool) -> bool {
        let Some((day, span)) = plan.stretch_for(want, day, last.max(day + 13), after, only, plan.is_job(task)) else { return false };
        let (start, end) = plan.seated(span, want, false);
        self.hand = Some(Hand { task, day, start, end, want, from: None, once });
        true
    }

    /// Keeps the free stretches' numbers while a block is in hand, and forgets
    /// them after. Its week stays in view.
    fn number(&mut self, plan: &Plan) {
        self.view.weeks_on = self.shown(plan).weeks_on;
        let Some(hand) = &self.hand else { return self.numbers.clear() };
        let stretches = stretches(plan, hand, hand.day);
        let day = hand.day;
        let base = self.numbers.entry(day).or_insert_with(|| stretches.clone());
        for span in stretches {
            if !base.iter().any(|base| span.0 >= base.0 && span.1 <= base.1) {
                base.push(span);
            }
        }
    }

    fn hand_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let Some(mut hand) = self.hand.clone() else { return Act::Nothing };
        let free = stretches(plan, &hand, hand.day);
        let here = free.iter().position(|span| span.0 <= hand.start && span.1 >= hand.end);
        let around = here.map(|at| free[at]);
        // One that was lifted from where it cannot be put, being over, has the
        // day's first stretch after it.
        let next = free.get(here.map_or(0, |at| at + 1)).copied();
        let before = here.and_then(|at| at.checked_sub(1)).map(|at| free[at]);
        match key {
            Press::Right => match around {
                Some(span) if hand.end + 15 <= span.1 => hand.put(hand.day, (hand.start + 15, hand.end + 15)),
                _ => next.into_iter().for_each(|span| hand.put(hand.day, plan.seated(span, hand.want, false))),
            },
            Press::Left => match around {
                Some(span) if hand.start - 15 >= span.0 => hand.put(hand.day, (hand.start - 15, hand.end - 15)),
                _ => before.into_iter().for_each(|span| hand.put(hand.day, plan.seated(span, hand.want, true))),
            },
            Press::Tab => match next {
                Some(span) => hand.put(hand.day, plan.seated(span, hand.want, false)),
                None => self.say("No later gap on this day · ↓ goes to the next day"),
            },
            Press::BackTab => match before {
                Some(span) => hand.put(hand.day, plan.seated(span, hand.want, false)),
                None => self.say("That was the first gap of this day"),
            },
            Press::Up | Press::Down => {
                let step = if key == Press::Down { 1 } else { -1 };
                let last = scene.last(&self.view);
                let mut day = hand.day + step;
                while (0..=last).contains(&day) && !self.to_day(plan, &mut hand, day) {
                    day += step;
                }
            }
            Press::Longer => {
                if around.is_some_and(|span| hand.end + 15 <= span.1) {
                    hand.end += 15;
                    hand.want = hand.minutes();
                }
            }
            Press::Shorter => {
                if hand.minutes() > 15 {
                    hand.end -= 15;
                    hand.want = hand.minutes();
                }
            }
            Press::Key(digit @ '1'..='9') => {
                let number = digit as usize - '0' as usize;
                match free.iter().find(|span| self.number_of(hand.day, **span) == Some(number)) {
                    Some(span) => hand.put(hand.day, plan.seated(*span, hand.want, false)),
                    None => self.say(format!("Gap {digit} is taken now")),
                }
            }
            Press::Enter => return self.drop_hand(scene),
            Press::Remove => {
                (self.hand, self.review) = (None, None);
                let Some(from) = hand.from else { return Act::Shown };
                self.view.front = Some(hand.day);
                return self.told("Removed", vec![Edit::Block { from: Some(from), to: None }]);
            }
            Press::Key('x') => self.say(if hand.from.is_some() { "x means done · Delete removes this block, Esc puts it back" } else { "Esc puts it back in the list" }),
            Press::Key('b') if hand.from.is_some() => {
                let blocks = blocks_of(plan, hand.day);
                let own = blocks.iter().position(|block| Some(block.id) == hand.from.as_ref().map(|from| from.id));
                if let Some(next) = blocks.get(own.map_or(0, |at| (at + 1) % blocks.len())) {
                    self.lift(next);
                }
                return Act::Shown;
            }
            Press::Escape => {
                (self.hand, self.review) = (None, None);
                return Act::Shown;
            }
            Press::Key('u') => {
                (self.hand, self.review) = (None, None);
                return Act::Undo;
            }
            _ => return Act::Nothing,
        }
        self.hand = Some(hand);
        Act::Shown
    }

    /// Moves the hand to `day`: to the same time if half an hour is free there,
    /// else into the first stretch after it, else into the day's first.
    /// `false` on a day without free time.
    fn to_day(&self, plan: &Plan, hand: &mut Hand, day: i32) -> bool {
        let free = stretches(plan, hand, day);
        let Some(first) = free.first() else { return false };
        let same = plan.fit(day, hand.start, hand.want, &hand.left_out(), plan.is_job(hand.task)).filter(|(start, end)| end - start >= hand.want.min(30) && end % 15 == 0);
        let place = same.unwrap_or_else(|| {
            let after = free.iter().find(|span| span.1 > hand.start && span.1 - span.0.max(hand.start) >= 15).unwrap_or(first);
            plan.seated(*after, hand.want, false)
        });
        hand.put(day, place);
        true
    }

    /// Puts the block down where it is. The day stays in front.
    fn drop_hand(&mut self, scene: &Scene) -> Act {
        let plan = scene.plan;
        let Some(hand) = self.hand.take() else { return Act::Nothing };
        let (day, start, end) = (hand.day, hand.start, hand.end);
        let within = hand.from.as_ref().is_some_and(|from| from.day == day && from.start <= start && from.end >= end);
        // The board may have changed while it was held.
        if !within && plan.fit(day, start, end - start, &hand.left_out(), plan.is_job(hand.task)).is_none_or(|(_, until)| until < end) {
            self.hand = Some(hand);
            self.warn("Something is there now · move it on, or Esc");
            return Act::Shown;
        }
        self.view.front = Some(day);
        let when = format!("{} {}–{}", day_name(plan, day, false), clock(start), clock(end));
        let after = with_block(plan, hand.from.as_ref(), hand.task, day, (start, end));
        let edits = plan.block_edits(&after);
        if let Some(from) = &hand.from {
            if edits.is_empty() {
                self.say("Put back where it was");
                return Act::Shown;
            }
            let cut = from.minutes() - (end - start);
            let shorter = if cut > 0 { format!(" · {} shorter: that time is back on the task", duration(cut)) } else { String::new() };
            return self.told(format!("Moved to {when}{shorter}"), edits);
        }
        let Some(task) = after.task(hand.task) else { return Act::Shown };
        let mut text = format!("Planned {} · {when}", task.name);
        if let Some(mut review) = self.review.take() {
            // On with this week's share: the rest of this task's, or the next.
            if let Some((id, need)) = review.queue.first_mut() {
                *need -= end - start;
                let (id, need) = (*id, (*need).min(after.left(task)));
                if need >= 15 && self.take(&after, id, day, scene.last(&self.view), quarter_up(need), end, false, false) {
                    self.review = Some(review);
                    return self.told(text, edits);
                }
                review.queue.remove(0);
            }
            self.go_on(&after, scene.last(&self.view), review, day);
            if self.hand.is_none() {
                text = self.said.take().map_or(text, |said| said.text);
            }
            return self.told(text, edits);
        }
        if !hand.once {
            let left = after.left(task);
            if task.estimate.is_some() && left > 0 {
                // The rest is in hand at once, later on the same day or earlier.
                if !self.take(&after, task.id, day, day, quarter_up(left), end, true, false) {
                    text = format!("{text} · {} still to plan, no room left on {}", duration(left), day_name(plan, day, false));
                }
            } else {
                // The next in the list that needs time, as the list was.
                let at = scene.order.iter().position(|id| *id == task.id).unwrap_or(0);
                let others = scene.order.iter().skip(at + 1).chain(scene.order.iter().take(at));
                if let Some(next) = others.copied().find(|id| after.task(*id).is_some_and(|task| !after.fully_planned(task))) {
                    self.selected = Some(next);
                }
            }
        }
        self.told(text, edits)
    }

    // ------------------------------------------------------------ the picked item

    /// The next item of `day`: events and blocks by when they start. Today the
    /// first is what runs, or comes next. Routines, the job's hours, all-day
    /// events and backdrops are not what one plans around.
    fn next_item(&self, plan: &Plan, day: i32, on: bool) -> Option<Item> {
        let (from, to) = plan.window();
        let mut items: Vec<(i32, i32, Item)> = plan
            .events_on(day)
            .filter(|event| event.is_item() && event.end.max(event.start + 1) > from && event.start < to)
            .map(|event| (event.start, event.end, Item::Event(event.id)))
            .chain(plan.blocks_on(day).filter(|block| block.gone.is_none()).map(|block| (block.start, block.end, Item::Block(block.id))))
            .collect();
        items.sort_by_key(|(start, ..)| *start);
        let count = items.len();
        let first = if day == 0 { items.iter().position(|(_, end, _)| *end > plan.now).unwrap_or(0) } else { 0 };
        let at = match (self.picked.and_then(|item| items.iter().position(|(.., other)| *other == item)), on) {
            _ if count == 0 => return None,
            (None, true) => first,
            (None, false) => (first + count - 1) % count,
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
        };
        Some(items[at].2)
    }

    fn picked_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let Some(item) = self.picked else { return Act::Nothing };
        if matches!(key, Press::Tab | Press::BackTab) {
            return self.rest_key(scene, key);
        }
        self.picked = None;
        match (key, item) {
            (Press::Escape, _) => Act::Shown,
            (Press::Enter | Press::Key('e' | 'p'), Item::Block(id)) => {
                if let Some(block) = plan.block(id) {
                    self.selected = Some(block.task);
                    self.lift(block);
                }
                Act::Shown
            }
            (Press::Enter | Press::Key('e' | 'p'), Item::Event(id)) => self.write_out(plan, id),
            (Press::Key('t'), Item::Event(id)) => self.prepare_for(plan, id),
            (Press::Remove, _) => self.remove(plan, item),
            (Press::Key('x'), Item::Block(id)) => match plan.block(id) {
                Some(block) => self.confirm(scene, block),
                None => Act::Shown,
            },
            (Press::Key('x'), Item::Event(_)) => {
                self.picked = Some(item);
                self.say("x marks a block done · Delete removes this event");
                Act::Shown
            }
            (Press::Key('*'), Item::Event(id)) => {
                self.picked = Some(item);
                self.star(plan, id)
            }
            (Press::Key('b'), Item::Event(id)) => self.backdrop(plan, id),
            // Any other key lets go of the item, and does what it always does.
            _ => self.rest_key(scene, key),
        }
    }

    /// Takes a block or an event off the board. An event of a calendar is only
    /// hidden on this desktop.
    fn remove(&mut self, plan: &Plan, item: Item) -> Act {
        match item {
            Item::Block(id) => match plan.block(id) {
                Some(block) => self.told("Removed", vec![Edit::Block { from: Some(block.clone()), to: None }]),
                None => Act::Shown,
            },
            Item::Proposed(_) => Act::Shown,
            Item::Event(id) => {
                let event = plan.event(id);
                let name = event.map_or(String::new(), |event| event.title.clone());
                // A routine goes with all of its days.
                let all = if event.is_some_and(|event| event.routine.is_some() && event.repeats) { ", every day" } else { "" };
                match id {
                    EventId::Item(own) => self.told(format!("Removed: {name}{all}"), vec![Edit::Drop(own)]),
                    EventId::Feed(_) => self.told(format!("Hidden on this desktop: {name}"), vec![Edit::Hide(id, true)]),
                    EventId::Job(..) => Act::Shown,
                }
            }
        }
    }

    fn star(&mut self, plan: &Plan, id: EventId) -> Act {
        let Some(event) = plan.event(id) else { return Act::Shown };
        let text = if event.star { format!("Star removed: {}", event.title) } else { format!("A landmark now: {}", event.title) };
        self.told(text, vec![Edit::Star(id, !event.star)])
    }

    fn backdrop(&mut self, plan: &Plan, id: EventId) -> Act {
        let Some(event) = plan.event(id).filter(|event| !event.all_day) else { return Act::Shown };
        self.told(if event.backdrop { "Now blocks time" } else { "Now a backdrop: it no longer blocks time" }, vec![Edit::Backdrop(id, !event.backdrop)])
    }

    /// The user says that a block was done.
    fn confirm(&mut self, scene: &Scene, block: &Block) -> Act {
        let plan = scene.plan;
        let done = Block { done: true, ..block.clone() };
        let mut text = plan.task(block.task).map_or(String::new(), |task| format!("Done: {} · {}", task.name, duration(block.minutes())));
        let mut archives = None;
        let others = plan.blocks.iter().any(|other| other.task == block.task && other.gone.is_none() && !other.done && other.id != block.id);
        if plan.task(block.task).is_some_and(|task| task.estimate.is_some() && plan.left(task) == 0) && !others {
            text += " · all of its time is done";
            // The next x is this task's, unless another question comes first.
            archives = Some(block.task).filter(|_| self.asking.is_none() || self.waiting(scene).len() == 1);
            text += if archives.is_some() { ", x archives it" } else { "" };
        }
        let act = self.told(text, vec![Edit::Block { from: Some(block.clone()), to: Some(done) }]);
        if let Some(said) = &mut self.said {
            said.archives = archives;
        }
        act
    }

    // ------------------------------------------------------------ what happened to a block

    fn asking_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let count = self.waiting(scene).len();
        let (Some(at), Some(block)) = (self.asking, self.asked(scene).cloned()) else {
            self.asking = None;
            return Act::Shown;
        };
        let Some(task) = plan.task(block.task) else { return Act::Shown };
        // One an event lies on can only be placed again, or kept.
        let overlapped = !plan.ended(&block);
        let length = duration(block.minutes());
        match key {
            Press::Escape | Press::Key('c') => self.asking = None,
            Press::Down | Press::Key('j') => self.asking = Some((at + 1) % count),
            Press::Up | Press::Key('k') => self.asking = Some((at + count - 1) % count),
            Press::Key('u') => return Act::Undo,
            Press::Enter | Press::Key('d') if overlapped => {
                let kept = Block { kept: true, ..block.clone() };
                return self.told("Kept where it is", vec![Edit::Block { from: Some(block), to: Some(kept) }]);
            }
            Press::Enter | Press::Key('d') => return self.confirm(scene, &block),
            Press::Key('n') => {
                // Straight back in hand.
                let mut after = plan.clone();
                let edits = vec![Edit::Block { from: Some(block.clone()), to: None }];
                after.carry_out(&edits);
                let day = if overlapped { block.day } else { 0 };
                let last = scene.last(&self.view);
                self.take(&after, block.task, day, last, quarter_up(block.minutes()), 0, false, true);
                return self.told(format!("Not done: {length} is back on {}", task.name), edits);
            }
            Press::Key('s') if overlapped => return self.split_around(plan, &block, &task.name),
            Press::Key('p') if !overlapped => self.open_line(plan, For::Worked(block.id), String::new()),
            Press::Key('x') if !overlapped => {
                let done = Block { done: true, ..block.clone() };
                self.selected = self.selected.filter(|id| *id != task.id);
                return self.told(format!("Finished and archived: {}", task.name), vec![Edit::Block { from: Some(block.clone()), to: Some(done) }, Edit::Finish(task.id)]);
            }
            _ => return Act::Nothing,
        }
        Act::Shown
    }

    /// Keeps what of a block lies outside the events on it, in whole quarters;
    /// the rest is back on its task. The job's own hours are no event to a job
    /// task, which the prototype forgot here.
    fn split_around(&mut self, plan: &Plan, block: &Block, name: &str) -> Act {
        let mut taken: Vec<Span> = plan
            .timed(block.day)
            .filter(|event| !(plan.is_job(block.task) && event.job.is_some_and(|piece| piece.work)))
            .map(|event| (event.start, event.end))
            .filter(|(start, end)| *start < block.end && *end > block.start)
            .collect();
        taken.sort_unstable();
        taken.push((block.end, block.end));
        let (mut kept, mut from) = (Vec::new(), block.start);
        for (start, end) in taken {
            let piece = (quarter_up(from), quarter_down(start));
            if piece.1 - piece.0 >= 15 {
                kept.push(piece);
            }
            from = from.max(end);
        }
        let mut edits = vec![];
        let mut pieces = kept.iter().map(|(start, end)| Block { start: *start, end: *end, ..block.clone() });
        edits.push(Edit::Block { from: Some(block.clone()), to: pieces.next() });
        edits.extend(pieces.map(|piece| Edit::Block { from: None, to: Some(piece) }));
        let lost = duration(block.minutes() - kept.iter().map(|(start, end)| end - start).sum::<i32>());
        let text = if kept.is_empty() {
            format!("None of it lay outside the event: {lost} is back on {name}")
        } else {
            let times: Vec<String> = kept.iter().map(|(start, end)| format!("{}–{}", clock(*start), clock(*end))).collect();
            format!("Split around it: {} kept · {lost} is back on {name}", times.join(" and "))
        };
        self.told(text, edits)
    }

    // ------------------------------------------------------------ the small menu

    /// What the menu on an item offers, and how each is called.
    pub fn choices(plan: &Plan, item: Item) -> Vec<(Choice, String)> {
        match item {
            Item::Block(id) => {
                let Some(block) = plan.block(id).filter(|block| block.gone.is_none()) else { return Vec::new() };
                let mut choices = Vec::new();
                if block.minutes() >= 30 {
                    choices.push((Choice::Split, "Split in two".to_string()));
                }
                if block.day >= -1 {
                    choices.push((Choice::NextDay, format!("Move to {}", day_name(plan, block.day + 1, false))));
                }
                choices.push((Choice::RemoveBlock, "Remove block".to_string()));
                choices
            }
            Item::Event(id) => {
                let Some(event) = plan.event(id) else { return Vec::new() };
                if let Some(piece) = event.job {
                    let mut choices = vec![(Choice::Edit, "Edit this day only".to_string())];
                    if piece.work {
                        choices.extend([(Choice::LongerJob, "Half an hour longer".to_string()), (Choice::ShorterJob, "Half an hour shorter".to_string())]);
                    }
                    choices.push((Choice::Kinds, format!("Make {} another kind of day…", day_name(plan, event.day, false))));
                    choices.push((Choice::Usual, USUAL.to_string()));
                    choices.push((Choice::NoJob, "No job on this day".to_string()));
                    return choices;
                }
                if event.routine.is_some() {
                    // The board has a routine as one rule: a day of it cannot be
                    // changed alone.
                    let names = if event.repeats { ["Edit the routine, every day", "Remove the routine, every day"] } else { ["Edit as text", "Remove"] };
                    return [Choice::Edit, Choice::RemoveEvent].into_iter().zip(names.map(String::from)).collect();
                }
                let mut choices = Vec::new();
                if matches!(id, EventId::Item(_)) {
                    choices.push((Choice::Edit, "Edit as text".to_string()));
                }
                choices.push((Choice::Prepare, "Add its prep task".to_string()));
                choices.push((Choice::Star, if event.star { "Remove star" } else { "★ Star as landmark" }.to_string()));
                if !event.all_day {
                    choices.push((Choice::Backdrop, if event.backdrop { "Make it block time" } else { "Make it a backdrop" }.to_string()));
                }
                if event.all_day && event.days > 1 {
                    choices.push((Choice::OffDays, format!("Off days {}–{}: plan nothing", day_name(plan, event.day.max(0), false), day_name(plan, event.day + event.days - 1, false))));
                }
                choices.push((Choice::RemoveEvent, if matches!(id, EventId::Feed(_)) { "Hide on this desktop" } else { "Remove event" }.to_string()));
                choices
            }
            Item::Proposed(_) => Vec::new(),
        }
    }

    /// A choice of the menu on `item` is made.
    pub fn choose(&mut self, scene: &Scene, item: Item, choice: Choice) -> Act {
        self.said = None;
        self.picked = None;
        let plan = scene.plan;
        let block = if let Item::Block(id) = item { plan.block(id) } else { None };
        match (choice, item, block) {
            (Choice::Split, _, Some(block)) => {
                // Two that touch, and stay two.
                let middle = block.start + (block.minutes() + 15) / 30 * 15;
                let half = |start: i32, end: i32| Block { start, end, by_planner: false, why: None, ..block.clone() };
                let edits = vec![Edit::Block { from: Some(block.clone()), to: Some(half(block.start, middle)) }, Edit::Block { from: None, to: Some(half(middle, block.end)) }];
                self.told(format!("Split at {}", clock(middle)), edits)
            }
            (Choice::NextDay, _, Some(block)) => {
                let (day, length, job) = (block.day + 1, block.minutes(), plan.is_job(block.task));
                let own = |id: u64| id == block.id;
                let same = plan.fit(day, block.start, length, &own, job).filter(|(start, end)| end - start == length);
                let place = same.or_else(|| {
                    let mut free = plan.gaps(day, &own, job).into_iter().map(|(start, end)| (quarter_up(start), end));
                    free.find(|(start, end)| end - start >= length).map(|(start, _)| (start, start + length))
                });
                let Some(place) = place else {
                    self.warn(format!("No free stretch of {} on {}", duration(length), day_name(plan, day, false)));
                    return Act::Shown;
                };
                let after = with_block(plan, Some(block), block.task, day, place);
                self.told(format!("Moved to {} {}–{}", day_name(plan, day, false), clock(place.0), clock(place.1)), plan.block_edits(&after))
            }
            (Choice::RemoveBlock | Choice::RemoveEvent, ..) => self.remove(plan, item),
            (Choice::Usual, ..) => Act::Page(Page::Settings),
            (Choice::LongerJob, Item::Event(id), _) => self.stretch(plan, id, 30),
            (Choice::ShorterJob, Item::Event(id), _) => self.stretch(plan, id, -30),
            (Choice::NoJob, Item::Event(EventId::Job(day, _)), _) => self.switch(plan, &[day], DayType::Free),
            (Choice::OffDays, Item::Event(id), _) => match plan.event(id) {
                Some(event) => self.switch(plan, &(event.day.max(0)..event.day + event.days).collect::<Vec<i32>>(), DayType::Off),
                None => Act::Shown,
            },
            (Choice::Edit, Item::Event(id), _) => self.write_out(plan, id),
            (Choice::Prepare, Item::Event(id), _) => self.prepare_for(plan, id),
            (Choice::Star, Item::Event(id), _) => self.star(plan, id),
            (Choice::Backdrop, Item::Event(id), _) => self.backdrop(plan, id),
            _ => Act::Shown,
        }
    }

    // ------------------------------------------------------------ a preview

    /// A key as it is meant on the board at rest, from the menu: what is in
    /// hand, picked or asked is let go first.
    pub fn from_rest(&mut self, scene: &Scene, key: Press) -> Act {
        (self.hand, self.review, self.picked, self.asking, self.inbox) = (None, None, None, None, None);
        self.leave_line();
        self.press(scene, key)
    }

    /// Shows a preview, or says why there is none.
    fn offered(&mut self, offer: Result<Offer, String>) -> Act {
        match offer {
            Ok(offer) => {
                (self.picked, self.hand, self.review) = (None, None, None);
                self.selected = offer.task().or(self.selected);
                self.offer = Some(offer);
            }
            Err(why) => self.say(why),
        }
        Act::Shown
    }

    /// A preview is decided before anything else changes, and this says so.
    pub fn undecided(&mut self) -> bool {
        if self.offer.is_some() {
            self.say("Enter applies the preview, Esc puts it away");
        }
        self.offer.is_some()
    }

    /// Puts the preview away: all is as it was.
    fn put_away(&mut self) {
        if let Some(offer) = self.offer.take() {
            self.selected = offer.selected;
        }
    }

    fn offer_key(&mut self, plan: &Plan, key: Press) -> Act {
        let Some(mut offer) = self.offer.clone() else { return Act::Nothing };
        match key {
            Press::Enter => {
                self.put_away();
                if let Of::Day { day, .. } = offer.of {
                    // The day that was planned stays in front.
                    self.view.front = Some(day);
                }
                let (edits, text) = offer.accept(plan, moment(plan));
                return self.told(text, edits);
            }
            Press::Escape | Press::Key('u') => {
                self.put_away();
                self.say(offer.put_away(plan));
                return Act::Shown;
            }
            Press::Tab => offer.step(true),
            Press::BackTab => offer.step(false),
            Press::Remove => {
                if !offer.leave_out() {
                    self.put_away();
                    self.say("Nothing is left in the proposal");
                    return Act::Shown;
                }
            }
            Press::Key('f') => {
                let (Of::Day { day, .. }, Some(next)) = (&offer.of, offer.next_fill(plan)) else { return Act::Nothing };
                let next = Offer::fill(plan, *day, next, offer.selected);
                return self.offered(next);
            }
            Press::Key(key @ ('a' | 'g')) => {
                let Some(next) = (if key == 'a' { offer.leave_trip(plan) } else { offer.other_redo(plan) }) else { return Act::Nothing };
                if next.is_err() {
                    self.put_away();
                }
                return self.offered(next);
            }
            _ => return Act::Nothing,
        }
        self.offered(Ok(offer))
    }

    /// Days get another kind: at once, or after a preview of where the blocks
    /// in the way go.
    pub fn switch(&mut self, plan: &Plan, days: &[i32], kind: DayType) -> Act {
        match Offer::switch(plan, days, kind, self.selected) {
            Ok(offer) => self.offered(Ok(offer)),
            Err(Ok((edits, text))) => self.told(text, edits),
            Err(Err(why)) => self.offered(Err(why)),
        }
    }

    /// A day goes back to its weekday's usual kind and hours.
    pub fn back_to_usual(&mut self, plan: &Plan, day: i32) -> Act {
        self.switch(plan, &[day], plan.usual_type(day))
    }

    /// The job runs longer or shorter on one day, and what comes after it moves
    /// along.
    fn stretch(&mut self, plan: &Plan, id: EventId, by: i32) -> Act {
        let (EventId::Job(day, at), Some(event)) = (id, plan.event(id)) else { return Act::Shown };
        let end = (event.end + by).clamp(event.start + 15, plan::DAY);
        let by = end - event.end;
        let mut pieces = plan.job_on(day);
        for (n, piece) in pieces.iter_mut().enumerate() {
            if n == usize::from(at) {
                piece.end = end;
            } else if piece.start >= event.end - 5 {
                (piece.start, piece.end) = ((piece.start + by).min(plan::DAY - 5), (piece.end + by).min(plan::DAY));
            }
        }
        self.job_by_hand(plan, day, pieces, &format!("{} until {}", event.title, clock(end)))
    }

    /// The job of one day is set by hand.
    fn job_by_hand(&mut self, plan: &Plan, day: i32, pieces: Vec<JobHours>, what: &str) -> Act {
        let from = plan.by_hand(day);
        let to = ByHand { job: Some(pieces), ..from.clone() };
        let mut after = plan.clone();
        after.settle(day, &to, JOB);
        let overlapped = after.blocks_on(day).any(|block| !block.done && block.gone.is_none() && after.overlapped(block));
        let tail = if overlapped {
            "a block now overlaps it, c sorts that out".into()
        } else {
            format!("{} of the limit left for tasks", duration((after.day_limit(day) - after.day_load(day, &|_| false)).max(0)))
        };
        self.told(format!("{what} on {} · {tail}", day_name(plan, day, false)), vec![Edit::Day { day, from, to }])
    }

    /// Brings back the plan from before a reset.
    pub fn bring_back(&mut self, plan: &Plan, id: i64) -> Act {
        self.said = None;
        let Some((after, back, lost)) = plan.bring_back(id) else { return Act::Shown };
        let lost = if lost > 0 { format!(" · {lost} could not return (past, done, or that time is taken)") } else { String::new() };
        self.told(format!("The plan from before the reset is back: {}{lost}", super::count(back, "block")), plan.edits_to(&after))
    }

    // ------------------------------------------------------------ this week's share

    /// `w`: this week's share of all work with a deadline, the nearest first,
    /// each block in hand.
    fn start_review(&mut self, scene: &Scene, day: i32) -> Act {
        let plan = scene.plan;
        let load = plan.load();
        let mut share = load.weeks.first().map_or(0, |week| week.pace);
        let mut queue = Vec::new();
        for job in &load.jobs {
            if share < 15 {
                break;
            }
            let need = ((job.open.min(share) + 7) / 15 * 15).max(15);
            queue.push((job.task, need));
            share -= need;
        }
        if queue.is_empty() {
            self.say(if load.weeks.first().is_some_and(|week| week.free < 15) { "No free time is left this week" } else { "This week is on pace: nothing more to plan" });
            return Act::Shown;
        }
        let of = queue.len();
        self.go_on(plan, scene.last(&self.view), Review { queue, of }, day);
        Act::Shown
    }

    /// The first of the tasks that finds room is in hand.
    fn go_on(&mut self, plan: &Plan, last: i32, mut review: Review, day: i32) {
        while let Some((id, need)) = review.queue.first().copied() {
            self.selected = Some(id);
            if plan.task(id).is_some() && self.take(plan, id, day, last, quarter_up(need), 0, false, false) {
                self.review = Some(review);
                return;
            }
            review.queue.remove(0);
        }
        self.say(format!("This week’s share is planned · {}", super::count(review.of, "task")));
    }

    // ------------------------------------------------------------ the typed line

    /// Opens the line for something, with these words in it.
    pub(super) fn open_line(&mut self, plan: &Plan, purpose: For, text: String) {
        self.close_line();
        self.line = Line { purpose, text, open: true, opened: self.line.opened + 1, was: Was::of(plan, purpose), ..Line::default() };
        self.turn_page(plan);
    }

    /// Puts the line away with all that is in it, so that also a click into it
    /// begins a new one. The weeks go back to where they were.
    pub(super) fn close_line(&mut self) {
        if let Some(weeks) = self.line.weeks_before {
            self.view.weeks_on = weeks;
        }
        self.line = Line { opened: self.line.opened + 1, ..Line::default() };
    }

    /// The mouse went into the line: it goes on with what is there. `false`
    /// while a preview waits for its answer.
    pub fn enter_line(&mut self) -> bool {
        if self.undecided() {
            return false;
        }
        if !self.line.open {
            self.said = None;
            self.line.open = true;
        }
        true
    }

    /// The keys go elsewhere. A half-typed item stays, on the board, too; a
    /// question does not.
    pub fn leave_line(&mut self) {
        self.line.open = false;
        if self.line.purpose.is_once() || self.line.text.trim().is_empty() {
            self.close_line();
        }
    }

    /// The words in the line have changed.
    pub fn typed(&mut self, plan: &Plan, text: String) {
        self.said = None;
        (self.line.text, self.line.moved, self.line.chosen) = (text, (0, 0), 0);
        self.turn_page(plan);
    }

    /// A date beyond the weeks in view takes them there, and only as long as it
    /// is typed.
    fn turn_page(&mut self, plan: &Plan) {
        let day = self.typed_day(plan).filter(|day| *day > plan.last_row());
        let before = self.line.weeks_before.unwrap_or(self.view.weeks_on);
        match day {
            Some(day) => {
                self.view.weeks_on = super::page_for(plan, &View { front: Some(day), ..self.view });
                self.line.weeks_before = Some(before);
            }
            None => (self.view.weeks_on, self.line.weeks_before) = (before, None),
        }
    }

    /// The words read, unless the line asks for something else. What names no
    /// day is on the one in front.
    fn read(&self, plan: &Plan) -> Option<plan::typed::Typed> {
        if self.line.text.is_empty() || self.line.purpose.asks() || window(&self.line.text).is_some() {
            return None;
        }
        line::typed(plan, &self.line, self.view.front.unwrap_or(0))
    }

    fn typed_day(&self, plan: &Plan) -> Option<i32> {
        line::day_of(&self.read(plan)?)
    }

    /// What the line makes, once there is a name in it.
    pub fn made(&self, plan: &Plan) -> Option<Made> {
        self.read(plan)?;
        line::made(plan, &self.line, self.view.front.unwrap_or(0))
    }

    /// What is said of the words in the line, or of the line while it is empty.
    pub fn line_says(&self, scene: &Scene) -> Words {
        let plan = scene.plan;
        let text = self.line.text.trim();
        if self.line.purpose.asks() {
            return line::asks(plan, scene.order, &self.line);
        }
        if let Some(hours) = window(text) {
            return match hours {
                Some(_) => vec![(Ink::Mode, "SETTING".into()), (Ink::Plain, " the hours every day row shows · Enter applies".into())],
                None => vec![(Ink::Warn, "the day window needs two whole hours, like window 7-24".into())],
            };
        }
        match self.made(plan) {
            Some(made) => made.says,
            None if text.is_empty() => vec![(Ink::Dim, "a task, or an event if it has hours".into())],
            None => vec![(Ink::Dim, "needs a name".into())],
        }
    }

    /// The words that are searched for.
    fn finds(&self) -> Vec<String> {
        if self.line.purpose == For::Find { line::words(&self.line.text) } else { Vec::new() }
    }

    /// What a search has found, once there is a word to search for; and which
    /// of it is marked.
    pub fn found(&self, scene: &Scene) -> Option<(Found, usize)> {
        let words = self.finds();
        (!words.is_empty()).then(|| (line::find(scene.plan, scene.order, &words), self.line.chosen))
    }

    /// The keys that are the line's own; all others write in it.
    fn line_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let step = match key {
            Press::Escape => {
                self.close_line();
                return Act::Shown;
            }
            Press::Enter => {
                return match self.line.purpose {
                    For::Find => self.go_to(scene),
                    For::Push => self.run_late(plan),
                    For::Worked(id) => self.partly(scene, id),
                    For::ShortName(id) => self.name_course(plan, id),
                    _ => self.add_or_save(plan),
                };
            }
            Press::Up => (-1, 0),
            Press::Down => (1, 0),
            Press::Sooner => (0, -15),
            Press::Later => (0, 15),
            _ => return Act::Nothing,
        };
        if self.line.purpose == For::Find {
            if let (Some((found, at)), true) = (self.found(scene).filter(|(found, _)| !found.is_empty()), step.0 != 0) {
                self.line.chosen = (at as i32 + step.0).rem_euclid(found.len() as i32) as usize;
            }
            return Act::Shown;
        }
        let before = self.read(plan);
        let moved = self.line.moved;
        self.line.moved = (moved.0 + step.0, moved.1 + step.1);
        // At today, and at the ends of a day, it goes no further.
        if self.read(plan) == before {
            self.line.moved = moved;
        }
        self.turn_page(plan);
        Act::Shown
    }

    /// Enter: what the line says is made, or takes its item's place.
    fn add_or_save(&mut self, plan: &Plan) -> Act {
        if let Some(hours) = window(&self.line.text) {
            return match hours {
                Some((from, to)) if to <= 24 && to - from >= 6 => {
                    self.close_line();
                    self.said = Some(Said { text: format!("Day window is now {}–{}", clock(from * 60), clock(to * 60)), undo: true, warns: false, archives: None });
                    Act::Window((from * 60, to * 60))
                }
                Some(_) => {
                    self.warn("A day window needs at least six hours and ends by 24, like  window 7-24");
                    Act::Shown
                }
                None => {
                    self.warn("The day window needs two whole hours, like  window 7-24");
                    Act::Shown
                }
            };
        }
        let Some(made) = self.made(plan) else {
            if !self.line.text.trim().is_empty() {
                self.warn("It needs a name");
            }
            return Act::Shown;
        };
        match made.does {
            Does::Nothing(why) => {
                self.warn(format!("The board keeps {why}"));
                Act::Shown
            }
            Does::Off(days) => {
                self.close_line();
                self.switch(plan, &days, DayType::Off)
            }
            Does::Edit(mut edits, mut after) => {
                if let For::Sort { entry, becomes, kind } = self.line.purpose {
                    after = Self::sort_by_line(plan, entry, becomes, kind, &mut edits, after);
                }
                // The weeks stay where the new thing has landed.
                self.line.weeks_before = None;
                self.close_line();
                if edits.is_empty() {
                    self.say("Nothing has changed");
                    return Act::Shown;
                }
                self.told(after, edits)
            }
        }
    }

    /// An event or a routine as a line, to be written over.
    fn write_out(&mut self, plan: &Plan, id: EventId) -> Act {
        let Some(event) = plan.event(id) else { return Act::Shown };
        match id {
            EventId::Item(own) => match plan.routine(own) {
                Some(routine) => self.open_line(plan, For::Routine(own), plan.routine_line(&routine)),
                None => self.open_line(plan, For::Event(own), plan.event_line(event)),
            },
            EventId::Feed(_) => {
                self.picked = Some(Item::Event(id));
                self.warn(format!("{} is its calendar's and cannot be edited here", event.title));
            }
            EventId::Job(day, at) => self.open_line(plan, For::Job(day, at), plan.event_line(event)),
        }
        Act::Shown
    }

    /// A line for the task that prepares for an event.
    fn prepare_for(&mut self, plan: &Plan, id: EventId) -> Act {
        if let Some(event) = plan.event(id) {
            self.open_line(plan, For::Prepare(id), format!("{} ", quoted(&format!("Prepare for {}", event.title))));
        }
        Act::Shown
    }

    /// The selected or the picked item as a line, for a click on it.
    pub fn edit_shown(&mut self, scene: &Scene) -> Act {
        let plan = scene.plan;
        self.said = None;
        match self.picked.take() {
            Some(Item::Event(id)) => self.write_out(plan, id),
            picked => {
                let block = picked.and_then(|item| if let Item::Block(id) = item { plan.block(id) } else { None });
                if let Some(task) = block.map(|block| block.task).or(self.selected).and_then(|id| plan.task(id)) {
                    self.open_line(plan, For::Task(task.id), plan.task_line(task));
                }
                Act::Shown
            }
        }
    }

    /// Part of a block was done: that stays, and the rest is in hand.
    fn partly(&mut self, scene: &Scene, id: u64) -> Act {
        let plan = scene.plan;
        let (Some(block), Some(minutes)) = (plan.block(id).cloned(), amount(&self.line.text)) else {
            if !self.line.text.trim().is_empty() {
                self.warn("A length, like 20 or 1h");
            }
            return Act::Shown;
        };
        let whole = block.minutes();
        let done = line::worked(minutes, whole);
        self.close_line();
        let edits = vec![Edit::Block { from: Some(block.clone()), to: Some(Block { end: block.start + done, done: true, ..block.clone() }) }];
        if whole - done >= 15 {
            let mut after = plan.clone();
            after.carry_out(&edits);
            self.take(&after, block.task, 0, scene.last(&self.view), quarter_up(whole - done), 0, false, true);
        }
        let name = plan.task(block.task).map_or("", |task| task.name.as_str());
        self.told(format!("Done {} of {} on {name}", duration(done), duration(whole)), edits)
    }

    /// The day runs late: what is behind moves to now, or all that is left of
    /// today is pushed by an amount.
    fn run_late(&mut self, plan: &Plan) -> Act {
        let by = amount(&self.line.text).map(line::near_quarter);
        if by.is_none() && !self.line.text.trim().is_empty() {
            self.warn("A length, like 30 or 1h; or nothing, and Enter moves what is behind to now");
            return Act::Shown;
        }
        self.close_line();
        let late = match by {
            Some(by) => plan.push(by),
            None => match plan.reflow() {
                Some(late) => late,
                None => {
                    self.say("Nothing is behind. To push the rest of today later, press r and type how far, like 30");
                    return Act::Shown;
                }
            },
        };
        if late.put.is_empty() && late.back.is_empty() {
            self.say("Nothing planned is left today to push");
            return Act::Shown;
        }
        let mut after = plan.clone();
        after.blocks.retain(|block| !late.back.contains(&block.id));
        for (id, start, end) in &late.put {
            if let Some(block) = after.blocks.iter_mut().find(|block| block.id == *id) {
                block.kept &= block.start == *start;
                (block.start, block.end) = (*start, *end);
            }
        }
        let edits = plan.block_edits(&after);
        let moved = late.put.iter().filter(|(id, start, end)| plan.block(*id).is_some_and(|block| (block.start, block.end) != (*start, *end))).count();
        let moved = if moved == 1 { "1 block moved".to_string() } else { format!("{moved} blocks moved") };
        let mut text = match by {
            Some(by) => format!("Pushed the rest of today by {}: {moved}", duration(by)),
            None => format!("Reflowed: {moved}"),
        };
        match late.back.len() {
            0 => {}
            1 => text += " · 1 no longer fits today and went back to the list",
            more => text += &format!(" · {more} no longer fit today and went back to the list"),
        }
        if let (Some(by), true) = (by, late.short > 0) {
            text += &format!(" · the running block could only grow {}", duration(by - late.short));
        }
        if edits.is_empty() {
            self.say(text);
            return Act::Shown;
        }
        self.told(text, edits)
    }

    /// The search ends at what is marked: a task is selected, an event's day
    /// comes to the front.
    fn go_to(&mut self, scene: &Scene) -> Act {
        let plan = scene.plan;
        let Some((found, at)) = self.found(scene) else {
            self.close_line();
            return Act::Shown;
        };
        self.go_to_found(plan, &found, at);
        Act::Shown
    }

    /// The same for one of the list that is clicked.
    pub fn go_to_found(&mut self, plan: &Plan, found: &Found, at: usize) {
        self.close_line();
        self.picked = None;
        if let Some(task) = found.tasks.get(at).and_then(|id| plan.task(*id)) {
            self.selected = Some(task.id);
            self.say(format!("Selected: {} · p plans it, e edits it", task.name));
            return;
        }
        let event = at.checked_sub(found.tasks.len()).and_then(|at| found.events.get(at)).and_then(|(id, day)| Some((plan.events_on(*day).find(|event| event.id == *id)?, *day)));
        let Some((event, day)) = event else { return self.warn("Nothing by that name") };
        if !self.reaches(plan, day) {
            return;
        }
        (self.view.front, self.view.back) = (Some(day), 0);
        self.view.weeks_on = super::page_for(plan, &self.view);
        self.picked = Some(Item::Event(event.id)).filter(|_| event.is_item());
        let when = match day {
            0 => "today".into(),
            1 => "tomorrow".into(),
            _ => day_name(plan, day, true),
        };
        let time = if event.all_day { String::new() } else { format!(" {}", clock(event.start)) };
        self.say(format!("{} · {when}{time} · Esc goes back to today", event.title));
    }

    // ------------------------------------------------------------ the mouse

    /// A click on something of the board or the list.
    pub fn click(&mut self, scene: &Scene, on: Hit) -> Act {
        self.said = None;
        let plan = scene.plan;
        // With a block in hand a click on a day puts it there; within its own
        // place it simply drops.
        if let Some(mut hand) = self.hand.clone() {
            let there = match on {
                Hit::Block { id, minute, .. } => plan.block(id).map(|block| (block.day, minute)),
                Hit::Event { day, minute, .. } | Hit::Open { day, minute, .. } => Some((day, minute)),
                Hit::Day(day) | Hit::Listed { day, .. } if day >= 0 => {
                    if !self.to_day(plan, &mut hand, day) {
                        self.warn(format!("{} has no free time", day_name(plan, day, false)));
                    }
                    self.hand = Some(hand);
                    return self.settle(plan, Act::Shown);
                }
                _ => return Act::Nothing,
            };
            let Some((day, minute)) = there.filter(|(day, _)| *day >= 0) else { return Act::Nothing };
            let at = near(minute);
            if !(day == hand.day && at >= hand.start && at < hand.end) {
                let length = hand.minutes();
                match plan.fit(day, at, length, &hand.left_out(), plan.is_job(hand.task)).filter(|(start, end)| end - start >= 15 && end % 15 == 0) {
                    Some(place) => hand.put(day, place),
                    None => {
                        self.warn("No free time there for it");
                        return Act::Shown;
                    }
                }
            }
            self.hand = Some(hand);
            let act = self.drop_hand(scene);
            return self.settle(plan, act);
        }
        // A preview is decided before anything else changes; it can be walked
        // through, and the days looked at.
        if let Some(mut offer) = self.offer.clone() {
            match on {
                Hit::Proposed(at) => {
                    offer.go_to(at);
                    return self.offered(Ok(offer));
                }
                Hit::Day(day) if day >= 0 && !matches!(offer.of, Of::Day { .. }) => drop(self.view.step(plan, Step::Front(day))),
                _ => drop(self.undecided()),
            }
            return Act::Shown;
        }
        let act = match on {
            Hit::Task(id) => {
                self.picked = None;
                self.selected = Some(id).filter(|_| self.selected != Some(id));
                Act::Shown
            }
            // Earlier days are only looked at.
            Hit::Block { id, .. } => {
                if let Some(block) = plan.block(id).filter(|block| block.gone.is_none() && block.day >= 0) {
                    self.selected = Some(block.task);
                    self.lift(block);
                }
                Act::Shown
            }
            Hit::Event { id, day, compact: false, .. } | Hit::Listed { id, day, compact: false } if day >= 0 => {
                let item = Item::Event(id);
                let again = self.picked == Some(item);
                self.picked = Some(item).filter(|_| !again && plan.event(id).is_some_and(|event| !event.is_zone()));
                Act::Shown
            }
            Hit::Open { free: Some((day, span)), .. } if self.selected.is_some() => self.fill(plan, day, span),
            Hit::Day(day) | Hit::Event { day, compact: true, .. } | Hit::Listed { day, compact: true, .. } | Hit::Open { day, compact: true, .. } if day >= 0 => {
                self.view.step(plan, Step::Front(day));
                Act::Shown
            }
            _ => Act::Nothing,
        };
        self.settle(plan, act)
    }

    /// The selected task gets a block at the start of a free stretch, for as
    /// long as it needs or the stretch allows.
    fn fill(&mut self, plan: &Plan, day: i32, span: Span) -> Act {
        let Some(task) = self.selected.and_then(|id| plan.task(id)) else { return Act::Nothing };
        if plan.fully_planned(task) {
            self.say(format!("All of {} is planned · p moves its block, or drag across the hours to add time", task.name));
            return Act::Shown;
        }
        let (start, end) = plan.seated(span, self.need_of(plan, task), false);
        if end - start < 15 || start % 15 != 0 {
            self.warn("That stretch is too short");
            return Act::Shown;
        }
        self.set_aside(plan, task, day, (start, end))
    }

    fn set_aside(&mut self, plan: &Plan, task: &Task, day: i32, place: Span) -> Act {
        let after = with_block(plan, None, task.id, day, place);
        self.told(format!("Planned: {} · {} {}–{}", task.name, day_name(plan, day, false), clock(place.0), clock(place.1)), plan.block_edits(&after))
    }

    /// Something was dragged and let go of.
    pub fn release(&mut self, scene: &Scene, drag: &Drag) -> Act {
        self.said = None;
        let plan = scene.plan;
        self.hand = None;
        let when = |day: i32, (start, end): Span| format!("{} {}–{}", day_name(plan, day, false), clock(start), clock(end));
        match (&drag.grip, drag.target) {
            (Grip::Block { block, .. }, Some((day, place))) => {
                let after = with_block(plan, Some(block), block.task, day, place);
                let edits = plan.block_edits(&after);
                if edits.is_empty() { Act::Shown } else { self.told(format!("Moved to {}", when(day, place)), edits) }
            }
            (Grip::Block { block, .. }, None) if drag.away => self.told("Back in the list", vec![Edit::Block { from: Some(block.clone()), to: None }]),
            (Grip::Start { block } | Grip::End { block }, Some((day, place))) => {
                let after = with_block(plan, Some(block), block.task, day, place);
                let edits = plan.block_edits(&after);
                if edits.is_empty() { Act::Shown } else { self.told(format!("Now {}, {}", when(day, place), duration(place.1 - place.0)), edits) }
            }
            // Nothing selected: the line opens with the day and the hours, and
            // only the name is left to type.
            (Grip::Open { task: None, .. }, Some((day, (start, end)))) => {
                self.open_line(plan, For::New, format!(" {} {}", plan.day_written(day), hours(start, end)));
                self.line.name_first = true;
                Act::Shown
            }
            (Grip::Task { id } | Grip::Open { task: Some(id), .. }, Some((day, place))) => {
                self.selected = Some(*id);
                match plan.task(*id) {
                    Some(task) => self.set_aside(plan, task, day, place),
                    None => Act::Shown,
                }
            }
            _ => Act::Shown,
        }
    }
}

/// Now, in milliseconds, but later than the last plan that was kept: what a
/// reset is known by.
fn moment(plan: &Plan) -> i64 {
    let now = crate::planner::resolve_on_day(plan.today, plan.now).map_or(0, |now| now.timestamp_millis());
    plan.old_plans.first().map_or(now, |old| now.max(old.id + 1))
}

/// The minute a point stands for, on the nearest quarter.
fn near(minute: f32) -> i32 {
    (minute / 15.0 + 0.5).floor() as i32 * 15
}

/// The free stretches of `day` a block can be put in: the board keeps blocks
/// on whole quarters, so a stretch without one is none.
fn stretches(plan: &Plan, hand: &Hand, day: i32) -> Vec<Span> {
    plan.gaps(day, &hand.left_out(), plan.is_job(hand.task)).into_iter().filter(|(start, end)| quarter_down(*end) - quarter_up(*start) >= 15).collect()
}

/// The blocks of a day that can still be lifted, by when they start.
fn blocks_of(plan: &Plan, day: i32) -> Vec<&Block> {
    let mut blocks: Vec<&Block> = plan.blocks_on(day).filter(|block| block.gone.is_none() && !block.done).collect();
    blocks.sort_by_key(|block| block.start);
    blocks
}

/// The plan with a block of `task` at a place of `day`: `from` moved there, or
/// a new one. Placed by hand it is the user's, one with a block of its task
/// that it touches, and what was said of it before no longer holds unless it
/// only got shorter or longer.
fn with_block(plan: &Plan, from: Option<&Block>, task: u64, day: i32, (start, end): Span) -> Plan {
    let mut after = plan.clone();
    let at = from.and_then(|from| after.blocks.iter().position(|block| block.id == from.id));
    let key = match at {
        Some(at) => {
            let block = &mut after.blocks[at];
            if (block.day, block.start) != (day, start) {
                (block.done, block.kept) = (false, false);
            }
            (block.day, block.start, block.end) = (day, start, end);
            block.id
        }
        None => {
            let key = after.unused_key();
            after.blocks.push(Block::new(key, task, day, start, end));
            key
        }
    };
    after.merge(key, false);
    if let Some(block) = after.blocks.iter_mut().find(|block| block.id == key) {
        block.why = None;
    }
    after
}

// ---------------------------------------------------------------- the mouse

/// What of the board the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// A task in the list.
    Task(u64),
    /// A block's bar or its name; the pointer's minute; and which end it is
    /// on.
    Block { id: u64, minute: f32, end: Option<End> },
    /// An event, on a row that shows it in one line or in more.
    Event { id: EventId, day: i32, minute: f32, compact: bool },
    /// An event outside the hours of a row, which has a line on the day's label
    /// or in the cap after them.
    Listed { id: EventId, day: i32, compact: bool },
    /// The hours of a day with nothing on them, and the free stretch there.
    Open { day: i32, minute: f32, compact: bool, free: Option<(i32, Span)> },
    /// A day's label, or its cell in the weeks.
    Day(i32),
    /// The word for a day's kind.
    Kind(i32),
    /// A block of the preview, by its place in it.
    Proposed(usize),
}

/// An end of a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Start,
    End,
}

/// What a drag holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Grip {
    /// A block, so many points right of its start.
    Block { block: Block, off: f32 },
    /// One of its ends.
    Start { block: Block },
    End { block: Block },
    /// A task from the list.
    Task { id: u64 },
    /// Open time, from a minute of a day on, for the selected task or for
    /// something new.
    Open { day: i32, from: i32, task: Option<u64> },
}

/// A drag that is going on.
#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub grip: Grip,
    /// Where it would land.
    pub target: Option<(i32, Span)>,
    /// Let go of here, a block goes back to the list.
    pub away: bool,
    /// What it says: where it would land, or why it cannot.
    pub says: String,
    /// How wide the bar is, in points, where it lands nowhere.
    pub wide: f32,
}

/// Where the pointer is while something is dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Under {
    /// The hours of a day's row.
    Row { day: i32, compact: bool },
    /// A day's cell in the weeks.
    Cell { day: i32 },
    /// The side column.
    Side,
    Elsewhere,
}

impl Drag {
    /// Whether what it holds is still where it was taken from.
    pub fn holds(&self, plan: &Plan) -> bool {
        match &self.grip {
            Grip::Block { block, .. } | Grip::Start { block } | Grip::End { block } => plan.block(block.id).is_some_and(|now| now.end == block.end),
            Grip::Task { id } => plan.task(*id).is_some(),
            Grip::Open { task, .. } => task.is_none_or(|id| plan.task(id).is_some()),
        }
    }

    /// A drag begins with a press on something that can be dragged.
    pub fn begin(scene: &Scene, on: Hit, selected: Option<u64>, scale: &Scale) -> Option<Drag> {
        let plan = scene.plan;
        let grip = match on {
            Hit::Task(id) => Grip::Task { id },
            Hit::Block { id, minute, end } => {
                let block = plan.block(id).filter(|block| block.gone.is_none() && block.day >= 0)?.clone();
                match end {
                    Some(End::Start) => Grip::Start { block },
                    Some(End::End) => Grip::End { block },
                    None => Grip::Block { off: scale.across(minute) - scale.x(block.start) as f32, block },
                }
            }
            Hit::Open { day, minute, .. } if day >= 0 => Grip::Open { day, from: near(minute).clamp(scale.from, scale.to), task: selected.filter(|id| plan.task(*id).is_some()) },
            _ => return None,
        };
        Some(Drag { grip, target: None, away: false, says: String::new(), wide: 0.0 })
    }

    /// The pointer is at `x` points across the hours, over something.
    pub fn over(&mut self, scene: &Scene, scale: &Scale, x: f32, under: Under) {
        let plan = scene.plan;
        self.away = false;
        self.target = None;
        let minute = |x: f32| near(scale.minute(x));
        let row = |under: Under| if let Under::Row { day, .. } = under { Some(day).filter(|day| *day >= 0) } else { None };
        let says = |day: i32, (start, end): Span| format!("{} {}–{} · {}", day_name(plan, day, false), clock(start), clock(end), duration(end - start));
        match &self.grip {
            Grip::Start { block } | Grip::End { block } => {
                let taken = plan.busy(block.day, &|id| id == block.id, plan.is_job(block.task));
                let place = if matches!(self.grip, Grip::End { .. }) {
                    let until = taken.iter().filter(|span| span.0 >= block.start).map(|span| span.0).fold(minute(x).min(scale.to), i32::min);
                    (block.start, quarter_down(until).max(block.start + 15))
                } else {
                    let from = taken.iter().filter(|span| span.1 <= block.end).map(|span| span.1).fold(minute(x).max(plan.day_start(block.day)), i32::max);
                    (quarter_up(from).min(block.end - 15), block.end)
                };
                self.says = says(block.day, place);
                self.target = Some((block.day, place));
            }
            Grip::Block { .. } | Grip::Task { .. } => {
                let (task, want, off, whole) = match &self.grip {
                    Grip::Block { block, off } => (block.task, block.minutes(), *off, true),
                    Grip::Task { id } => {
                        let left = plan.task(*id).map_or(60, |task| if plan.left(task) > 0 { quarter_up(plan.left(task)) } else if task.estimate.is_some() { 30 } else { 60 });
                        (*id, left, 0.0, false)
                    }
                    _ => return,
                };
                let own = if let Grip::Block { block, .. } = &self.grip { Some(block.id) } else { None };
                let fits = row(under).and_then(|day| {
                    let place = plan.fit(day, minute(x - off), want, &|id| Some(id) == own, plan.is_job(task))?;
                    // A block goes whole or not at all; a task takes what fits.
                    let long = place.1 - place.0;
                    (long >= if whole { want } else { 15 } && place.1 % 15 == 0).then_some((day, place))
                });
                self.wide = (want as f32 / 60.0 * scale.hour()).min(600.0);
                let name = || plan.task(task).map_or(String::new(), |task| task.name.clone());
                self.says = match (fits, under) {
                    (Some((day, place)), _) if place.1 - place.0 < want => format!("{} of {}, rest stays in the list", says(day, place), duration(want)),
                    (Some((day, place)), _) => says(day, place),
                    (None, Under::Side) if whole => "release to unplan".into(),
                    (None, Under::Cell { day }) => format!("hold to open {}", day_name(plan, day, true)),
                    (None, Under::Row { .. }) => "busy here".into(),
                    (None, _) => format!("{} · {}", name(), duration(want)),
                };
                self.away = whole && under == Under::Side;
                self.target = fits;
            }
            Grip::Open { day, from, task } => {
                let at = minute(x).clamp(scale.from, scale.to);
                let (mut start, mut end) = ((*from).min(at), (*from).max(at));
                if let Some(task) = task {
                    let free = plan.gaps(*day, &|_| false, plan.is_job(*task));
                    let span = free.iter().find(|span| span.0 <= *from && span.1 >= *from).or_else(|| free.iter().find(|span| span.0 < end && span.1 > start));
                    (start, end) = span.map_or((start, start), |span| (start.max(quarter_up(span.0)), end.min(quarter_down(span.1))));
                }
                self.wide = 170.0;
                let named = task.and_then(|id| plan.task(id));
                if end - start >= 15 {
                    self.target = Some((*day, (start, end)));
                    self.says = format!("{} · {}", named.map_or("new", |task| task.name.as_str()), says(*day, (start, end)));
                } else {
                    self.says = if named.is_some() { "busy here" } else { "drag across the hours" }.into();
                }
            }
        }
    }

    /// The board as it would be, where the drag changes a block's length: it
    /// is shown at once.
    pub fn draft(&self, plan: &Plan) -> Option<Plan> {
        let (Grip::Start { block } | Grip::End { block }, Some((_, (start, end)))) = (&self.grip, self.target) else { return None };
        let mut draft = plan.clone();
        let own = draft.blocks.iter_mut().find(|other| other.id == block.id)?;
        (own.start, own.end) = (start, end);
        draft.index();
        Some(draft)
    }

    /// The block that is being moved: it fades where it came from.
    pub fn lifted(&self) -> Option<u64> {
        if let Grip::Block { block, .. } = &self.grip { Some(block.id) } else { None }
    }
}

/// What the pointer reads of something on the board: all of it, also where
/// the board has no room to say so.
pub fn told_of(plan: &Plan, offer: Option<&Offer>, on: Hit) -> Option<String> {
    let times = |start: i32, end: i32| format!("{}–{} · {}", clock(start), clock(if end > plan::DAY { end - plan::DAY } else { end }), duration(end - start));
    match on {
        Hit::Block { id, .. } => {
            let block = plan.block(id)?;
            let task = plan.task(block.task);
            let name = block.gone.as_ref().map(|(name, _)| name.as_str()).or(task.map(|task| task.name.as_str())).unwrap_or("finished task");
            Some(with_why(plan, task, block.why, format!("{name} · {}", times(block.start, block.end))))
        }
        Hit::Proposed(at) => {
            let block = offer?.blocks.get(at)?;
            let task = plan.task(block.task)?;
            Some(with_why(plan, Some(task), Some(block.why), format!("{} · {}", task.name, times(block.start, block.end))))
        }
        Hit::Kind(day) => Some(super::offer::kind_said(plan, day)),
        Hit::Event { id, .. } | Hit::Listed { id, .. } => {
            let event = plan.event(id)?;
            let place = if event.place.is_empty() { String::new() } else { format!(" · {}", event.place) };
            let when = if event.all_day {
                if event.days > 1 { format!("{} to {}", day_name(plan, event.day, true), day_name(plan, event.day + event.days - 1, true)) } else { "all day".into() }
            } else {
                times(event.start, event.end)
            };
            let backdrop = if event.backdrop { " · a backdrop: shown, but it does not block time" } else { "" };
            Some(format!("{}{place} · {when}{backdrop}", event.title))
        }
        Hit::Day(day) if day >= 0 => Some(format!("{} · {} · {} free", day_name(plan, day, true), super::count(plan.items_on(day), "item"), duration(plan.free_minutes(day)))),
        _ => None,
    }
}

/// What is said of a block, and why the planner put it there, if it did.
fn with_why(plan: &Plan, task: Option<&Task>, why: Option<Why>, text: String) -> String {
    match task.zip(why) {
        Some((task, why)) => format!("{text} · {}", why_said(plan, task, why)),
        None => text,
    }
}

fn why_said(plan: &Plan, task: &Task, why: Why) -> String {
    let due = |else_: &str| task.due.map_or(else_.to_string(), |due| due_said(plan, due));
    match why {
        Why::Must => format!("needed on this day to make {}", due("it")),
        Why::Pace => format!("a steady step toward {}", due("its horizon")),
        Why::Early => "done early, because this day had room".into(),
        Why::Job => "a job task, inside the job's hours".into(),
        Why::Next => "the most urgent work that fits on this day".into(),
        Why::Moved => "moved here when a day changed its kind".into(),
    }
}

/// When a task is due, said plainly after a block's own time: "tomorrow
/// 21:00".
pub fn due_said(plan: &Plan, (day, minute): (i32, i32)) -> String {
    let when = match day {
        -1 => "yesterday".to_string(),
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        _ => day_name(plan, day, day.abs() > 6),
    };
    if minute >= plan.window().1 { format!("{when} by the end of the day") } else { format!("{when} {}", clock(minute)) }
}

/// Whether a block that ends then is too late for its task. One that is
/// overdue has no deadline left to miss.
pub fn too_late(plan: &Plan, task: &Task, day: i32, end: i32) -> bool {
    !plan.overdue(task) && task.due.is_some_and(|(due, minute)| plan::abs(day, end) > plan::abs(due, minute))
}

#[cfg(test)]
mod tests;

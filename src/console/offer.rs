//! A preview on the main screen (CONSOLE, DOCUMENTATION.md §14.19): blocks that
//! are proposed and wait for Enter. `f` fills the day in front, `g` plans every
//! day anew, and a day that gets another kind shows where the blocks in its way
//! would go.
//!
//! Nothing is written before Enter. What the preview shows is the board with
//! the days as they would be ([`Offer::draft`]) and the proposed blocks over it,
//! so that Esc leaves the board, the days and the step back exactly as they
//! were.

use std::borrow::Cow;

use super::{clock, count, day_name, duration, line::Ink, line::Words, plan};
use crate::plan::edit::Edit;
use crate::plan::planner::{Fill, Nothing, Proposed, Redo, Trip};
use crate::plan::{Block, ByHand, DayType, Event, JOB, OldPlan, Plan, Settings, Task};

/// How many replaced plans are kept.
const KEPT_PLANS: usize = 3;

/// What a preview is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    /// `f`: one day.
    Day { day: i32, fill: Fill },
    /// `g`: every day in view.
    Reset {
        redo: Redo,
        /// What will not make its deadline, and by how much.
        misses: Vec<(u64, i32)>,
        /// A trip it would put work on, and one whose days were left empty.
        trip: Option<Trip>,
        left: Option<String>,
    },
    /// Days that get another kind, and how many blocks find no other place.
    Switch { kind: DayType, days: Vec<i32>, back: usize },
}

/// A preview.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub of: Of,
    pub blocks: Vec<Proposed>,
    /// The blocks that make way, hidden meanwhile, and how long they are.
    pub drops: Vec<u64>,
    pub dropped: i32,
    /// The one under the cursor; and the day that was gone to with it, which is
    /// in front.
    pub at: usize,
    pub front: Option<i32>,
    /// What was selected before.
    pub selected: Option<u64>,
    /// The days that are settled with it.
    pub days: Vec<(i32, ByHand)>,
    /// The board it was worked out on: on another one it means nothing.
    on: Board,
}

/// What of the board a preview depends on.
#[derive(Clone, Debug, PartialEq)]
struct Board {
    tasks: Vec<Task>,
    blocks: Vec<Block>,
    /// Of the days that are planned: further on there are more of them when
    /// the weeks are paged.
    events: Vec<Event>,
    settings: Settings,
}

impl Board {
    fn of(plan: &Plan) -> Board {
        let events = plan.events.iter().filter(|event| event.day < plan.days()).cloned().collect();
        Board { tasks: plan.tasks.clone(), blocks: plan.blocks.clone(), events, settings: plan.settings }
    }
}

/// "an office", "a no-job", as a day is called.
pub(super) fn a_kind(kind: DayType) -> &'static str {
    match kind {
        DayType::Office => "an office",
        DayType::Remote => "a remote",
        DayType::Free => "a no-job",
        DayType::Off => "an off",
    }
}

fn blocks(n: usize) -> String {
    count(n, "block")
}

impl Offer {
    fn new(plan: &Plan, of: Of, proposed: Vec<Proposed>, drops: Vec<u64>, selected: Option<u64>) -> Offer {
        let dropped = drops.iter().filter_map(|id| plan.block(*id)).map(Block::minutes).sum();
        Offer { of, blocks: proposed, drops, dropped, at: 0, front: None, selected, days: Vec::new(), on: Board::of(plan) }
    }

    /// `f` for a day, or why there is nothing to offer.
    pub fn fill(plan: &Plan, day: i32, fill: Fill, selected: Option<u64>) -> Result<Offer, String> {
        let name = day_name(plan, day, false);
        match plan.propose(day, fill) {
            Ok(proposal) => Ok(Offer::new(plan, Of::Day { day, fill: proposal.fill }, proposal.blocks, proposal.drops, selected)),
            Err(Nothing::ShareCarried) => Err(format!("{name} already carries its share for a steady pace, so the proposal stays as it is")),
            Err(Nothing::OffDay) => Err(format!("{name} is an off day, so nothing is planned on it · its label changes that")),
            Err(Nothing::Full) => {
                let job = plan.job_minutes(day);
                let of_it = if job > 0 { format!(", {} of it job", duration(job)) } else { String::new() };
                Err(format!("{name} is already at your daily limit of {}{of_it} · Settings, Workload, raises it", duration(plan.settings.limit)))
            }
            Err(Nothing::NoneFits) => Err(format!("Nothing to propose for {name}: no task that still needs time fits there before its deadline")),
        }
    }

    /// `g`, or why there is nothing to plan.
    pub fn reset(plan: &Plan, redo: Redo, selected: Option<u64>) -> Result<Offer, String> {
        let reset = plan.reset(redo).ok_or("Nothing to plan: every task with time left already has its blocks, or has no estimate")?;
        Ok(Offer::new(plan, Of::Reset { redo, misses: reset.misses, trip: reset.trip, left: None }, reset.blocks, reset.drops, selected))
    }

    /// Days get another kind. The preview, where blocks are in the way; else the
    /// changes at once, and what is said of them.
    pub fn switch(plan: &Plan, days: &[i32], kind: DayType, selected: Option<u64>) -> Result<Offer, Result<(Vec<Edit>, String), String>> {
        let days: Vec<i32> = days.iter().copied().filter(|day| *day >= 0).collect();
        let Some(&first) = days.first() else { return Err(Err("Earlier days cannot be switched".into())) };
        let one = days.len() == 1;
        let name = day_name(plan, first, false);
        if days.iter().all(|day| plan.day_type(*day) == kind && !plan.own_job.contains_key(day)) {
            return Err(Err(if one { format!("{name} is already {} day", a_kind(kind)) } else { format!("Those days are already {}", kind.name().to_lowercase()) }));
        }
        let to: Vec<(i32, ByHand)> = days.iter().map(|day| (*day, ByHand { kind: Some(kind).filter(|kind| *kind != plan.usual_type(*day)), job: None })).collect();
        let after = with_days(plan, &to);
        let now = switched(plan, &days, kind);
        let Some(way) = after.make_way(&days) else {
            let limit = |plan: &Plan| days.iter().map(|day| plan.day_limit(*day)).sum::<i32>();
            let more = limit(&after) - limit(plan);
            let tail = if kind == DayType::Off {
                ", and nothing will be planned there".into()
            } else if more >= 15 {
                format!(" · {} more for tasks, f fills it", duration(more))
            } else if more <= -15 && one {
                format!(" · {} left for tasks", duration((after.day_limit(first) - after.day_load(first, &|_| false)).max(0)))
            } else {
                String::new()
            };
            return Err(Ok((plan.edits_to(&after), now + &tail)));
        };
        let mut drops: Vec<u64> = way.moves.iter().filter_map(|block| block.from).collect();
        drops.extend(&way.back);
        let mut offer = Offer::new(plan, Of::Switch { kind, days, back: way.back.len() }, way.moves, drops, selected);
        offer.days = to;
        Ok(offer)
    }

    /// The board with the days as the preview would settle them.
    pub fn draft(&self, plan: &Plan) -> Option<Plan> {
        (!self.days.is_empty()).then(|| with_days(plan, &self.days))
    }

    /// Whether the board is still the one it was worked out on.
    pub fn holds(&self, plan: &Plan) -> bool {
        self.on == Board::of(plan)
    }

    /// The day in front meanwhile.
    pub fn day(&self) -> Option<i32> {
        match self.of {
            Of::Day { day, .. } => Some(day),
            _ => self.front,
        }
    }

    /// The task of the block under the cursor.
    pub fn task(&self) -> Option<u64> {
        self.blocks.get(self.at).map(|block| block.task)
    }

    /// The cursor goes on, or back.
    pub fn step(&mut self, on: bool) {
        let count = self.blocks.len();
        if count > 0 {
            self.go_to((self.at + if on { 1 } else { count - 1 }) % count);
        }
    }

    pub fn go_to(&mut self, at: usize) {
        if let Some(block) = self.blocks.get(at) {
            (self.at, self.front) = (at, Some(block.day));
        }
    }

    /// The block under the cursor is left out. `false` when nothing is left of
    /// a day's proposal.
    pub fn leave_out(&mut self) -> bool {
        if self.at < self.blocks.len() {
            let left = self.blocks.remove(self.at);
            if let Of::Switch { .. } = self.of {
                // That one stays where it is.
                self.drops.retain(|id| Some(*id) != left.from);
                self.dropped -= left.minutes();
            }
            self.at = self.at.min(self.blocks.len().saturating_sub(1));
        }
        !self.blocks.is_empty() || !matches!(self.of, Of::Day { .. })
    }

    /// What `f` offers next, in turn.
    pub fn next_fill(&self, plan: &Plan) -> Option<Fill> {
        let Of::Day { day, fill } = self.of else { return None };
        Some(match fill {
            Fill::Room if plan.blocks_on(day).any(|block| plan.to_come(block)) => Fill::Replan,
            Fill::Room | Fill::Replan => Fill::Share,
            Fill::Share => Fill::Room,
        })
    }

    /// The same as its key's hint, with how much it is.
    pub fn next_said(&self, plan: &Plan) -> String {
        let Of::Day { day, .. } = self.of else { return String::new() };
        let amount = |minutes: i32| if minutes > 0 { format!(", {}", duration(minutes)) } else { String::new() };
        match self.next_fill(plan) {
            Some(Fill::Replan) => "replan the whole day".into(),
            Some(Fill::Share) => format!("only the steady share{}", amount(plan.load().days.get(day as usize).map_or(0, |of| of.pace))),
            // As much as there is room for: late in the evening that is less
            // than the day's limit.
            _ => format!("fill the day{}", amount((plan.day_limit(day) - plan.day_load(day, &|_| false)).min(plan.free_minutes(day)))),
        }
    }

    /// A trip's days are left empty: they become off days, and the rest is
    /// planned again. `None` where there is no trip in it.
    pub fn leave_trip(&self, plan: &Plan) -> Option<Result<Offer, String>> {
        let Of::Reset { redo, trip: Some(trip), .. } = &self.of else { return None };
        let days: Vec<(i32, ByHand)> = trip.days.iter().map(|day| (*day, ByHand { kind: Some(DayType::Off).filter(|kind| *kind != plan.usual_type(*day)), job: None })).collect();
        Some(self.again(plan, days, *redo, Some(trip.name.clone())))
    }

    /// `g` again: the user's own blocks too, or not. `None` where there is no
    /// reset.
    pub fn other_redo(&self, plan: &Plan) -> Option<Result<Offer, String>> {
        let Of::Reset { redo, left, .. } = &self.of else { return None };
        let redo = if *redo == Redo::Planners { Redo::All } else { Redo::Planners };
        Some(self.again(plan, self.days.clone(), redo, left.clone()))
    }

    /// The whole plan worked out again, with these days settled; what was in
    /// front stays there.
    fn again(&self, plan: &Plan, days: Vec<(i32, ByHand)>, redo: Redo, left_empty: Option<String>) -> Result<Offer, String> {
        let mut offer = Offer::reset(&with_days(plan, &days), redo, self.selected)?;
        if let Of::Reset { left, .. } = &mut offer.of {
            *left = left_empty;
        }
        (offer.days, offer.front, offer.on) = (days, self.front, Board::of(plan));
        Ok(offer)
    }

    /// Enter: the changes that make the board as the preview shows it, and what
    /// is said after them. Each block is looked at once more, and one that no
    /// longer fits is left out. `made` is when, in milliseconds.
    pub fn accept(&self, plan: &Plan, made: i64) -> (Vec<Edit>, String) {
        let mut after = self.draft(plan).unwrap_or_else(|| plan.clone());
        let resets = matches!(self.of, Of::Reset { .. });
        if resets {
            let blocks = self.drops.iter().filter_map(|id| plan.block(*id)).cloned().collect();
            after.old_plans.insert(0, OldPlan { id: made, day: 0, minute: plan.now, blocks });
            after.old_plans.truncate(KEPT_PLANS);
        }
        let lost = after.accept(&self.blocks, &self.drops, matches!(self.of, Of::Day { .. }), resets.then_some(made));
        let there = |block: &&Proposed| after.blocks.iter().any(|of| of.task == block.task && of.day == block.day && of.start <= block.start && of.end >= block.end);
        let (set, minutes) = (self.blocks.len() - lost, self.blocks.iter().filter(there).map(Proposed::minutes).sum::<i32>());
        let fits = |lost: usize| match lost {
            0 => String::new(),
            1 => " · 1 no longer fits".into(),
            _ => format!(" · {lost} no longer fit"),
        };
        let text = match &self.of {
            Of::Day { day, .. } => {
                let done = if self.drops.is_empty() { "Planned" } else { "Replanned" };
                format!("{done} {} on {} · {}{}", blocks(set), day_name(plan, *day, false), duration(minutes), fits(lost))
            }
            Of::Reset { .. } => format!("Plan reset: {} · {}{} · the menu keeps the old plan", blocks(set), duration(minutes), fits(lost)),
            Of::Switch { kind, days, back } => {
                let lost = back + lost;
                format!("{} · {} moved{}", switched(plan, days, *kind), blocks(set), if lost > 0 { format!(" · {lost} went back to the list") } else { String::new() })
            }
        };
        (plan.edits_to(&after), text)
    }

    /// What is said when it is put away.
    pub fn put_away(&self, plan: &Plan) -> String {
        match &self.of {
            Of::Day { .. } => "Proposal discarded".into(),
            Of::Reset { .. } => "Reset discarded: your plan is exactly as it was".into(),
            Of::Switch { days, .. } if days.len() == 1 => format!("{} stays {} day", day_name(plan, days[0], false), a_kind(plan.day_type(days[0]))),
            Of::Switch { .. } => "Those days stay as they were".into(),
        }
    }

    /// The keys that answer it.
    pub fn keys(&self, plan: &Plan) -> Vec<(&'static str, Cow<'static, str>)> {
        let mut keys = Vec::new();
        let mut key = |key, does: &'static str| keys.push((key, Cow::Borrowed(does)));
        match &self.of {
            Of::Day { .. } => {
                key("Enter", "accept all");
                key("Tab", "next one");
                key("Del", "drop this one");
                keys.push(("f", Cow::Owned(self.next_said(plan))));
                keys.push(("Esc", "discard".into()));
            }
            Of::Reset { redo, trip, .. } => {
                key("Enter", "apply the reset");
                key("Tab", "next block");
                key("Del", "drop this one");
                if trip.is_some() {
                    key("a", "leave the trip empty");
                }
                key("g", if *redo == Redo::Planners { "redo your own blocks too" } else { "keep your own blocks" });
                key("Esc", "keep your plan");
            }
            Of::Switch { .. } => {
                key("Enter", "move them");
                key("Tab", "next one");
                key("Del", "leave this one");
                key("Esc", "put everything back");
            }
        }
        keys
    }

    /// The preview in one line, what matters most first.
    pub fn says(&self, plan: &Plan) -> Words {
        let sum = |blocks: &mut dyn Iterator<Item = &Proposed>| duration(blocks.map(Proposed::minutes).sum());
        let here = self.blocks.get(self.at);
        let name = |id: u64| plan.task(id).map_or("", |task| task.name.as_str());
        let when = |block: &Proposed| format!("{} {}", day_name(plan, block.day, false), clock(block.start));
        match &self.of {
            Of::Day { day, .. } => {
                let replaces = if self.drops.is_empty() { String::new() } else { format!(", replaces {} ({})", self.drops.len(), duration(self.dropped)) };
                let cursor = here.map_or(String::new(), |block| format!(" · {}: {} {}", self.at + 1, clock(block.start), name(block.task)));
                let mode = if self.drops.is_empty() { "PROPOSAL" } else { "REPLAN" };
                vec![(Ink::Mode, mode.into()), (Ink::Plain, format!(" {} · {}, {}{replaces}{cursor}", day_name(plan, *day, false), blocks(self.blocks.len()), sum(&mut self.blocks.iter())))]
            }
            // While it is walked through, the block under the cursor matters.
            Of::Reset { .. } if self.front.is_some() && here.is_some() => {
                let block = here.expect("there is one");
                vec![(Ink::Mode, "RESET".into()), (Ink::Plain, format!(" {} of {} · {}–{} {}", self.at + 1, self.blocks.len(), when(block), clock(block.end), name(block.task)))]
            }
            Of::Reset { redo, misses, trip, left } => {
                let mut says = vec![(Ink::Mode, "RESET".into()), (Ink::Plain, format!(" {} · {}", blocks(self.blocks.len()), sum(&mut self.blocks.iter())))];
                if let Some((task, minutes)) = misses.first() {
                    let more = if misses.len() > 1 { format!(" +{}", misses.len() - 1) } else { String::new() };
                    says.extend([(Ink::Plain, " · ".into()), (Ink::Warn, format!("{} {} short{more}", name(*task), duration(*minutes)))]);
                }
                let redoes = |whose: &str| format!("redoes {whose}{}", self.drops.len());
                match (trip, left) {
                    (Some(trip), _) => says.extend([
                        (Ink::Plain, " · ".into()),
                        (Ink::Warn, format!("{} on {}", duration(trip.minutes), trip.name)),
                        (Ink::Plain, ": ".into()),
                        (Ink::Key, "a".into()),
                        (Ink::Plain, format!(" leaves {} empty", if trip.with_work == 1 { "it" } else { "those days" })),
                    ]),
                    (None, Some(left)) => says.push((Ink::Plain, format!(" · {left} stays empty · {}", redoes(if *redo == Redo::Planners { "the planner’s " } else { "all " })))),
                    (None, None) => {
                        let today = sum(&mut self.blocks.iter().filter(|block| block.day == 0));
                        let today = if today == "0m" { "free".into() } else { today };
                        let what = if *redo == Redo::Planners { format!("{}, keeps yours", redoes("the planner’s ")) } else { format!("{}, yours too", redoes("all ")) };
                        says.push((Ink::Plain, format!(" · today {today} · {what}")));
                    }
                }
                says
            }
            Of::Switch { kind, days, back } => {
                let one = days.len() == 1;
                let kind_said = if matches!(kind, DayType::Office | DayType::Remote) && one { format!("{} DAY", kind.name().to_uppercase()) } else { kind.name().to_uppercase() };
                let (mode, first) = if one { (kind_said, day_name(plan, days[0], false)) } else { (format!("{} DAYS {kind_said}", days.len()), String::new()) };
                let mut says = vec![(Ink::Mode, mode), (Ink::Plain, format!(" {first} · moves {} ({})", blocks(self.drops.len()), duration(self.dropped)))];
                if *back > 0 {
                    let text = if *back == 1 { "1 has no room before its deadline, back to the list".to_string() } else { format!("{back} have no room before their deadline, back to the list") };
                    says.extend([(Ink::Plain, " · ".into()), (Ink::Warn, text)]);
                }
                if let Some(block) = here {
                    let number = if self.blocks.len() > 1 && self.front.is_some() { format!("{}: ", self.at + 1) } else { String::new() };
                    says.push((Ink::Plain, format!(" · {number}{} → {}", name(block.task), when(block))));
                }
                says
            }
        }
    }
}

/// "Mon 21 is now an office day", "3 days are now off".
fn switched(plan: &Plan, days: &[i32], kind: DayType) -> String {
    match days {
        [day] => format!("{} is now {} day", day_name(plan, *day, false), a_kind(kind)),
        _ => format!("{} days are now {}", days.len(), kind.name().to_lowercase()),
    }
}

fn with_days(plan: &Plan, days: &[(i32, ByHand)]) -> Plan {
    let mut after = plan.clone();
    for (day, by_hand) in days {
        after.settle(*day, by_hand, JOB);
    }
    after
}

/// What a day is, for its word: "Office day: office 10:00–16:00, home 16:45 ·
/// switched, usually remote".
pub fn kind_said(plan: &Plan, day: i32) -> String {
    let kind = plan.day_type(day);
    let mut text = format!("{}: {}", named(kind), hours_said(plan, kind));
    if plan.switched.contains_key(&day) {
        text += &format!(" · switched, usually {}", plan.usual_type(day).name().to_lowercase());
    }
    if plan.own_job.contains_key(&day) {
        text += " · its job was changed by hand";
    }
    text + " · click to change it"
}

/// "Office day", "No job".
pub fn named(kind: DayType) -> String {
    format!("{}{}", kind.name(), if matches!(kind, DayType::Office | DayType::Remote) { " day" } else { "" })
}

/// The hours of a kind of day, in words.
pub fn hours_said(plan: &Plan, kind: DayType) -> String {
    let settings = &plan.settings;
    match kind {
        DayType::Office => format!("office {}–{}, home {}", clock(settings.office.from), clock(settings.office.to), clock(settings.office.home)),
        DayType::Remote => format!("daily {}, then job until about {}", clock(settings.remote.from), clock((settings.remote.from + settings.remote.len).min(plan::DAY))),
        DayType::Free => "no job, tasks may be planned".into(),
        DayType::Off => "no job, nothing planned".into(),
    }
}

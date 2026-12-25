//! What `p`, `f`, `g`, switching a day and a day that runs late do (CONSOLE,
//! DOCUMENTATION.md §14.19). All of it reads a [`Plan`] and answers with
//! blocks; nothing here changes the board. The user sees the answer first, and
//! only accepting it does.
//!
//! It is the prototype's `act.js`, `plan.js` and `daytype.js` (branch
//! `design/next-screen`), step by step: the handover keeps 91 boards with what
//! the prototype does on each, and every case of them is a test below. The
//! handover's `2-planner.md` says the same in words; where the two differ, the
//! code wins.

use std::collections::HashMap;

use super::{Block, ByHand, DAY, DayType, EventId, Horizon, OldPlan, Plan, Span, Task, Why, abs, job_share, job_take, quarter_down, quarter_up};

/// The most one task gets of a day, unless a deadline needs more.
const PER_TASK: i32 = 180;
/// The most work in a row, and the break after that much.
const IN_A_ROW: i32 = 180;
const LONG_BREAK: i32 = 30;

/// A block that is proposed.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposed {
    pub task: u64,
    pub day: i32,
    pub start: i32,
    pub end: i32,
    pub why: Why,
    /// The block it is now, where one only moves.
    pub from: Option<u64>,
}

impl Proposed {
    pub fn minutes(&self) -> i32 {
        self.end - self.start
    }
}

/// Where `p` puts a block.
#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    pub day: i32,
    pub start: i32,
    pub end: i32,
    /// It is a block that is there already: the task is fully planned, so that
    /// one is lifted.
    pub lifts: Option<u64>,
}

/// What `f` offers for a day; pressing it again goes on to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// The day's room, up to the daily limit.
    Room,
    /// The same after taking back the day's blocks that are still to come.
    Replan,
    /// Only the day's share for a steady pace.
    Share,
}

/// A proposal for one day.
#[derive(Clone, Debug, PartialEq)]
pub struct DayProposal {
    pub day: i32,
    pub fill: Fill,
    pub blocks: Vec<Proposed>,
    /// The blocks a replan takes back.
    pub drops: Vec<u64>,
}

/// Why `f` has nothing to offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nothing {
    /// The day carries its share for a steady pace already.
    ShareCarried,
    OffDay,
    /// It is at the daily limit.
    Full,
    /// No task that still needs time fits there before its deadline.
    NoneFits,
}

/// Which blocks `g` makes anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redo {
    /// Those the planner made.
    Planners,
    /// All still to come, the user's too.
    All,
}

/// A new plan for every day in view.
#[derive(Clone, Debug, PartialEq)]
pub struct Reset {
    pub redo: Redo,
    pub blocks: Vec<Proposed>,
    pub drops: Vec<u64>,
    /// What will not make its deadline, and by how much: the most first.
    pub misses: Vec<(u64, i32)>,
    /// Tasks with a date but no estimate, which cannot be planned.
    pub without_estimate: usize,
    pub trip: Option<Trip>,
}

/// A trip the new plan puts work on: an all-day event of the user's own over
/// two days or more.
#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub name: String,
    /// Its days that are not off, and how many of them have work now.
    pub days: Vec<i32>,
    pub with_work: usize,
    pub minutes: i32,
}

/// What a switched day pushes aside.
#[derive(Clone, Debug, PartialEq)]
pub struct Switched {
    pub moves: Vec<Proposed>,
    /// Blocks that find no place and go back to the list.
    pub back: Vec<u64>,
}

/// Where the blocks of a day that runs late go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Late {
    /// Block, start and end.
    pub put: Vec<(u64, i32, i32)>,
    /// What no longer fits today.
    pub back: Vec<u64>,
    /// How much less than asked the running block grows, since an event
    /// follows.
    pub short: i32,
}

fn none(_: u64) -> bool {
    false
}

fn minutes(spans: &[Span]) -> i32 {
    spans.iter().map(|(start, end)| end - start).sum()
}

/// `span` with `start` to `end` and `breath` around it taken out.
fn without(span: Span, start: i32, end: i32, breath: i32) -> impl Iterator<Item = Span> {
    [(span.0, start - breath), (end + breath, span.1)].into_iter().filter(|(a, b)| b - a >= 15)
}

/// What a task with `left` minutes still needs, in whole quarters. A few
/// minutes left of a bigger task are not worth a block.
fn need(left: i32, estimate: i32) -> i32 {
    if left <= 0 || (left < 15 && left < estimate) { 0 } else { quarter_up(left) }
}

impl Plan {
    /// Whether the planner may move a block: it is not done and has not
    /// started.
    pub fn to_come(&self, block: &Block) -> bool {
        block.day >= 0 && !block.done && block.gone.is_none() && !self.ended(block) && !(block.day == 0 && block.start < self.now)
    }

    /// A block of `want` minutes from `start`: as long as it may be before
    /// something comes, cut at a quarter. `None` where the time is taken,
    /// past, or outside the window.
    pub fn fit(&self, day: i32, start: i32, want: i32, skip: &dyn Fn(u64) -> bool, job: bool) -> Option<Span> {
        let to = self.window().1;
        if start < self.day_start(day) || start >= to {
            return None;
        }
        let mut end = to;
        for (from, until) in self.busy(day, skip, job) {
            if start >= from && start < until {
                return None;
            }
            if from > start {
                end = to.min(from);
                break;
            }
        }
        let whole = start + want;
        let cut = whole.min(end);
        let quarter = quarter_down(cut);
        Some((start, if cut < whole && quarter - start >= 15 { quarter } else { cut }))
    }

    // ------------------------------------------------------------ p: one block

    /// The first free stretch from `day` on that holds a block of `want`
    /// minutes: all of it up to two hours, else half an hour or more. A job
    /// task looks inside the job's hours first. `after` leaves out what
    /// begins earlier on `day`; `only` keeps to that day, its earlier
    /// stretches included.
    pub fn stretch_for(&self, want: i32, day: i32, last: i32, after: i32, only: bool, job: bool) -> Option<(i32, Span)> {
        let length = |span: &Span| quarter_down(span.1) - quarter_up(span.0);
        let choose = |spans: &[Span]| {
            let whole = if want <= 120 { spans.iter().find(|span| length(span) >= want) } else { None };
            whole.or_else(|| spans.iter().find(|span| length(span) >= want.min(30))).copied()
        };
        for d in day..=if only { day } else { last } {
            let mut spans = if job { self.job_gaps(d, &none) } else { Vec::new() };
            spans.extend(self.roomy_gaps(d, &none, false));
            let later: Vec<Span> = spans.iter().copied().filter(|span| d > day || span.0 >= after).collect();
            if let Some(span) = choose(&later).or_else(|| if only { choose(&spans) } else { None }) {
                return Some((d, span));
            }
        }
        None
    }

    /// A block of `want` minutes in a free stretch, on the quarters unless the
    /// stretch is too short for that; at its start, or at its end.
    pub fn seated(&self, span: Span, want: i32, at_end: bool) -> Span {
        let quarters = (quarter_up(span.0), quarter_down(span.1));
        let (from, to) = if quarters.1 - quarters.0 >= 15 { quarters } else { span };
        if at_end { ((to - want).max(from), to) } else { (from, to.min(from + want)) }
    }

    /// `p`: where a block for `task` goes, looking from `day` to `last`.
    pub fn place(&self, task: &Task, day: i32, last: i32) -> Option<Landing> {
        let mut own: Vec<&Block> = self.blocks.iter().filter(|block| block.task == task.id && block.gone.is_none() && !block.done && !self.ended(block)).collect();
        own.sort_by_key(|block| (block.day, block.start));
        let planned = self.fully_planned(task);
        if let (true, Some(block)) = (planned, own.first()) {
            return Some(Landing { day: block.day, start: block.start, end: block.end, lifts: Some(block.id) });
        }
        let want = if planned { task.estimate.unwrap_or(60) } else { Some(self.left(task)).filter(|left| *left > 0).unwrap_or(60) };
        let want = quarter_up(want);
        let (day, span) = self.stretch_for(want, day, last.max(day + 13), 0, false, task.job)?;
        let (start, end) = self.seated(span, want, false);
        Some(Landing { day, start, end, lifts: None })
    }

    // ------------------------------------------------------------ f: a day

    /// The open time after `day` up to a moment, each day counted up to what
    /// it can still take.
    fn capacity_after(&self, day: i32, until: i32) -> i32 {
        (day + 1..self.days())
            .take_while(|d| abs(*d, 0) < until)
            .map(|d| {
                let room = (self.day_limit(d) - self.day_load(d, &none)).max(0);
                let open: i32 = self.gaps(d, &none, false).iter().map(|(start, end)| (end.min(&(until - abs(d, 0))) - start).max(0)).sum();
                room.min(open)
            })
            .sum()
    }

    /// `f`: a proposal for `day`. A replan with nothing to take back is the
    /// steady share.
    pub fn propose(&self, day: i32, fill: Fill) -> Result<DayProposal, Nothing> {
        let drops: Vec<&Block> = if fill == Fill::Replan { self.blocks_on(day).filter(|block| self.to_come(block)).collect() } else { Vec::new() };
        if fill == Fill::Replan && drops.is_empty() {
            return self.propose(day, Fill::Share);
        }
        let ids: Vec<u64> = drops.iter().map(|block| block.id).collect();
        let skip = |id: u64| ids.contains(&id);
        let mut freed: HashMap<u64, i32> = HashMap::new();
        for block in &drops {
            *freed.entry(block.task).or_insert(0) += block.minutes();
        }
        let room = (self.day_limit(day) - self.day_load(day, &skip)).max(0);
        let target = if fill == Fill::Share { self.load().days.get(day as usize).map_or(0, |of| of.pace) } else { room };
        if fill == Fill::Share && target < 15 {
            return Err(Nothing::ShareCarried);
        }
        let blocks = self.fill_day(day, target, &skip, &freed);
        if blocks.is_empty() {
            return Err(if self.day_type(day) == DayType::Off {
                Nothing::OffDay
            } else if target < 15 {
                Nothing::Full
            } else {
                Nothing::NoneFits
            });
        }
        Ok(DayProposal { day, fill, blocks, drops: ids })
    }

    /// `proposeDay`: what goes into `day`, up to `target` minutes of its room.
    fn fill_day(&self, day: i32, target: i32, skip: &dyn Fn(u64) -> bool, freed: &HashMap<u64, i32>) -> Vec<Proposed> {
        const NEVER: i32 = i32::MAX;
        struct Work<'a> {
            task: &'a Task,
            /// What it still needs, and how much of that is laid down.
            need: i32,
            got: i32,
            /// The minute of this day it has to end by.
            end_by: i32,
            /// When it is due; `NEVER` for what can wait for ever.
            due: i32,
            overdue: bool,
        }
        let (window, breath) = (self.window(), self.settings.breath);
        let mut work: Vec<Work> = Vec::new();
        for task in &self.tasks {
            // Without an estimate there is nothing to measure a block by.
            let Some(estimate) = task.estimate.filter(|estimate| *estimate > 0) else { continue };
            let need = need(estimate - self.planned(task) + freed.get(&task.id).copied().unwrap_or(0), estimate);
            let overdue = self.overdue(task);
            let end_by = match task.due {
                Some((due, _)) if !overdue && due < day => continue,
                Some((due, minute)) if !overdue && due == day => minute,
                _ => window.1,
            };
            if need == 0 {
                continue;
            }
            let due = match (task.due, task.horizon) {
                _ if overdue => abs(day, 0),
                (Some((due, minute)), _) => abs(due, minute),
                (None, Horizon::Whenever) => NEVER,
                (None, horizon) => abs(horizon.days(), window.1),
            };
            work.push(Work { task, need, got: 0, end_by, due, overdue });
        }
        // The moment it is due, a day nearer for each step of severity above 3
        // and a day further for each below; then the earlier deadline, then
        // the more important.
        let urgency = |w: &Work| {
            let score = if w.overdue { -1_000_000_000_000 } else { (if w.due == NEVER { 10_000_000_000 } else { i64::from(w.due) }) - i64::from(w.task.weight() - 3) * 1440 };
            (score, w.due, -w.task.weight())
        };

        let mut out: Vec<Proposed> = Vec::new();
        // Lays an amount of a task down in `spans`: a short piece where all of
        // it fits, a long one over stretches of half an hour or more.
        let mut lay = |w: &mut Work, amount: i32, limit: i32, why: Why, spans: &mut Vec<Span>| -> i32 {
            let all = w.need - w.got;
            let (mut need, mut got) = (quarter_down(amount), 0);
            while need >= 15 {
                // No crumbs: under half an hour only if that finishes the task.
                if need < 30 && got + need < all {
                    break;
                }
                let fits: Vec<(i32, i32, usize)> = spans
                    .iter()
                    .enumerate()
                    .map(|(at, (start, end))| (quarter_up(*start), quarter_down((*end).min(w.end_by).min(limit)), at))
                    .filter(|(start, end, _)| end - start >= 15)
                    .collect();
                let whole = if need <= 120 { fits.iter().find(|(start, end, _)| end - start >= need) } else { None };
                let Some(&(start, end, at)) = whole.or_else(|| fits.iter().find(|(start, end, _)| end - start >= need.min(30))) else { break };
                let end = end.min(start + need);
                out.push(Proposed { task: w.task.id, day, start, end, why, from: None });
                let span = spans[at];
                spans.splice(at..=at, without(span, start, end, breath));
                need -= end - start;
                got += end - start;
            }
            w.got += got;
            got
        };

        // Job tasks fill the job's own hours first, a quarter of them left
        // open; that time is not part of the day's room.
        let mut in_job = self.job_gaps(day, skip);
        let mut job_room = job_share(&in_job, DAY);
        let mut turn: Vec<usize> = (0..work.len()).filter(|&at| work[at].task.job).collect();
        turn.sort_by_key(|&at| urgency(&work[at]));
        for &at in &turn {
            if job_room < 15 {
                break;
            }
            let w = &mut work[at];
            let got = lay(w, job_take(w.need, job_room).min(PER_TASK), window.1, Why::Job, &mut in_job);
            w.need -= got;
            w.got = 0;
            job_room -= got;
        }
        // What is left of one and still fits into the job's later hours before
        // it is due waits for them.
        let mut used: HashMap<i32, i32> = HashMap::new();
        let mut later: Vec<usize> = (0..work.len()).filter(|&at| work[at].task.job && !work[at].overdue && work[at].need >= 15).collect();
        later.sort_by_key(|&at| (work[at].due, -work[at].task.weight()));
        for at in later {
            let w = &mut work[at];
            let before = w.need;
            for d in day + 1..self.days() {
                if (w.due != NEVER && abs(d, 0) >= w.due) || w.need < 15 {
                    break;
                }
                let until = if w.due == NEVER { DAY } else { w.due - abs(d, 0) };
                let taken = used.entry(d).or_insert(0);
                let take = job_take(w.need, job_share(&self.job_gaps(d, &none), until) - *taken);
                if take >= w.need.min(30) {
                    *taken += take;
                    w.need -= take;
                }
            }
            // Never a lone quarter outside the job's hours.
            if w.need == 15 && before > 15 {
                w.need = 30;
            }
        }
        work.retain(|w| w.need >= 15);

        let mut free = self.roomy_gaps(day, skip, false);
        let mut room = target;

        // What must happen on this day: for every deadline, the work due by
        // then that no longer fits into the open time after the day.
        let mut dated: Vec<usize> = (0..work.len()).filter(|&at| work[at].due != NEVER).collect();
        dated.sort_by_key(|&at| (!work[at].overdue, work[at].due, -work[at].task.weight()));
        let (mut sum, mut must) = (0, 0);
        for (n, &at) in dated.iter().enumerate() {
            sum += work[at].need;
            if dated.get(n + 1).is_some_and(|&next| work[next].due == work[at].due) {
                continue;
            }
            must = must.max(sum - self.capacity_after(day, work[at].due));
        }
        let mut must = quarter_up(must);
        for &at in &dated {
            if must < 15 || room < 15 {
                break;
            }
            let w = &mut work[at];
            let ask = w.need.min(must.max(30)).min(room);
            room -= lay(w, ask, window.1, Why::Must, &mut free);
            must -= ask;
        }

        // The room that is left, most urgent first; what a task cannot use
        // before its deadline goes to the next one. Only overdue work, or a
        // real deadline by the next night, may use the quiet evening.
        let quiet = self.quiet_from(day);
        let mut turn: Vec<usize> = (0..work.len()).collect();
        turn.sort_by_key(|&at| urgency(&work[at]));
        for at in turn {
            if room < 15 {
                break;
            }
            let w = &mut work[at];
            let want = (w.need - w.got).min(PER_TASK - w.got).min(room);
            if want < 15 {
                continue;
            }
            let soon = w.overdue || (w.task.due.is_some() && w.due <= abs(day + 1, window.1));
            room -= lay(w, want, if soon { window.1 } else { quiet }, Why::Next, &mut free);
        }
        out.sort_by_key(|block| block.start);
        out
    }

    // ------------------------------------------------------------ g: the whole plan

    /// `g`: every day in view planned again. `None` when there is nothing to
    /// plan and nothing to take back.
    pub fn reset(&self, redo: Redo) -> Option<Reset> {
        let reset = Planner::new(self, redo).run();
        (!reset.blocks.is_empty() || !reset.drops.is_empty()).then_some(reset)
    }

    /// The trip `blocks` put work on, if there is one.
    fn trip(&self, blocks: &[Proposed]) -> Option<Trip> {
        let mut days: std::collections::BTreeMap<i32, &str> = std::collections::BTreeMap::new();
        let own = |event: &super::Event| !self.calendars.get(event.calendar).is_some_and(|calendar| calendar.work) && matches!(event.id, EventId::Item(_));
        for event in self.events.iter().filter(|e| e.all_day && e.days >= 2 && own(e) && e.change != Some(super::Change::Cancelled)) {
            for day in event.day.max(0)..(event.day + event.days).min(self.days()) {
                if self.day_type(day) != DayType::Off {
                    days.insert(day, &event.title);
                }
            }
        }
        let on: Vec<&Proposed> = blocks.iter().filter(|block| days.contains_key(&block.day)).collect();
        let first = on.first()?;
        let mut names: Vec<&str> = Vec::new();
        for block in &on {
            if !names.contains(&days[&block.day]) {
                names.push(days[&block.day]);
            }
        }
        let with_work: std::collections::HashSet<i32> = on.iter().map(|block| block.day).collect();
        let name = days[&first.day].to_string();
        Some(Trip {
            name: if names.len() > 1 { format!("{name} +{}", names.len() - 1) } else { name },
            days: days.into_keys().collect(),
            with_work: with_work.len(),
            minutes: on.iter().map(|block| block.minutes()).sum(),
        })
    }

    // ------------------------------------------------------------ switching a day

    /// The plan with `day` made a day of another kind, its job's hours with
    /// it. `calendar` is the job's.
    pub fn with_day(&self, day: i32, kind: DayType, calendar: usize) -> Plan {
        let mut plan = self.clone();
        plan.settle(day, &ByHand { kind: Some(kind), job: None }, calendar);
        plan
    }

    /// The blocks on days whose kind has just changed that have to go
    /// elsewhere: those in the way of the new hours, the user's own too, and
    /// where a day is then over its limit the planner's, the latest first.
    fn pushed_aside(&self, days: &[i32]) -> Vec<&Block> {
        let mut out = Vec::new();
        for &day in days {
            let blocks: Vec<&Block> = self.blocks_on(day).filter(|block| self.to_come(block)).collect();
            let hours: Vec<&super::Event> = self.timed(day).filter(|event| event.job.is_some()).collect();
            let in_the_way = |block: &&&Block| {
                let job = self.is_job(block.task);
                hours.iter().any(|e| !(job && e.job.is_some_and(|piece| piece.work)) && e.start < block.end && e.end > block.start)
            };
            let mut hit: Vec<&Block> = blocks.iter().filter(in_the_way).copied().collect();
            let mut over = self.day_load(day, &none) - hit.iter().map(|block| self.block_load(block)).sum::<i32>() - self.day_limit(day);
            let mut others: Vec<&Block> = blocks.into_iter().filter(|block| !hit.iter().any(|h| h.id == block.id) && block.by_planner && self.block_load(block) > 0).collect();
            others.sort_by_key(|block| -block.start);
            for block in others {
                if over >= 15 {
                    over -= self.block_load(block);
                    hit.push(block);
                }
            }
            out.extend(hit);
        }
        out
    }

    /// Where the blocks go that `days`, whose kind has changed in this plan
    /// already, push aside. `None` when none has to move.
    pub fn make_way(&self, days: &[i32]) -> Option<Switched> {
        let out = self.pushed_aside(days);
        (!out.is_empty()).then(|| self.place_elsewhere(&out))
    }

    /// New places for blocks that have to move: work with a deadline ahead
    /// chooses first, the soonest first, then overdue work, then work with
    /// only a horizon. Each looks on its own day, then on the nearest others,
    /// today last; it keeps its length and ends before its deadline.
    fn place_elsewhere(&self, out: &[&Block]) -> Switched {
        const NEVER: i32 = i32::MAX;
        let (to, breath) = (self.window().1, self.settings.breath);
        let skip = |id: u64| out.iter().any(|block| block.id == id);
        let due_of = |block: &Block| match self.task(block.task) {
            Some(task) if !self.overdue(task) => task.due.map_or(NEVER, |(day, minute)| abs(day, minute)),
            _ => NEVER,
        };
        let turn = |block: &Block| match (due_of(block), self.task(block.task)) {
            (NEVER, Some(task)) if task.due.is_some() => 100_000_000,
            (NEVER, task) => 200_000_000 + task.map_or(Horizon::Whenever, |task| task.horizon).days(),
            (due, _) => due,
        };
        let mut free: HashMap<i32, Vec<Span>> = HashMap::new();
        let mut in_job: HashMap<i32, Vec<Span>> = HashMap::new();
        let mut used: HashMap<i32, i32> = HashMap::new();
        let (mut moves, mut back) = (Vec::new(), Vec::new());
        let mut turns: Vec<&&Block> = out.iter().collect();
        turns.sort_by_key(|block| (turn(block), block.day, block.start));
        for block in turns {
            let (length, due) = (block.minutes(), due_of(block));
            let overdue = self.task(block.task).is_some_and(|task| self.overdue(task));
            let job = self.is_job(block.task);
            let mut days: Vec<i32> = (1..self.days()).filter(|day| *day != block.day).collect();
            days.sort_by_key(|day| ((day - block.day).abs(), -day));
            days.insert(0, block.day);
            if block.day != 0 {
                days.push(0);
            }
            let find = |spans: &[Span], limit: i32| spans.iter().map(|(start, end)| (quarter_up(*start), (*end).min(limit))).find(|(start, end)| end - start >= length);
            let mut found = None;
            for day in days {
                if due != NEVER && abs(day, 0) >= due {
                    continue;
                }
                let by_due = if due != NEVER && due.div_euclid(DAY) == day { due - abs(day, 0) } else { to };
                if job {
                    // The job's own hours first, and without a limit.
                    let spans = in_job.entry(day).or_insert_with(|| self.job_gaps(day, &skip));
                    if let Some((start, _)) = find(spans, by_due) {
                        found = Some((day, start, true));
                        break;
                    }
                }
                if self.day_load(day, &skip) + used.get(&day).copied().unwrap_or(0) + length > self.day_limit(day) {
                    continue;
                }
                let spans = free.entry(day).or_insert_with(|| self.roomy_gaps(day, &skip, false));
                let soon = overdue || (due != NEVER && due <= abs(day + 1, to));
                if let Some((start, _)) = find(spans, by_due.min(if soon { to } else { self.quiet_from(day) })) {
                    found = Some((day, start, false));
                    break;
                }
            }
            let Some((day, start, inside)) = found else {
                back.push(block.id);
                continue;
            };
            let end = start + length;
            let spans = if inside { in_job.get_mut(&day) } else { free.get_mut(&day) };
            if let Some(spans) = spans {
                *spans = spans.iter().flat_map(|&span| if start < span.1 && end > span.0 { without(span, start, end, breath).collect::<Vec<_>>() } else { vec![span] }).collect();
            }
            if !inside {
                *used.entry(day).or_insert(0) += length;
            }
            moves.push(Proposed { task: block.task, day, start, end, why: Why::Moved, from: Some(block.id) });
        }
        moves.sort_by_key(|block| (block.day, block.start));
        Switched { moves, back }
    }

    // ------------------------------------------------------------ accepting

    /// The blocks of `drops` go and `blocks` come, each only if its time is
    /// still free; what cannot is counted. With `merge` a new block becomes
    /// one with a block of the same task that it touches.
    pub fn accept(&mut self, blocks: &[Proposed], drops: &[u64], merge: bool, reset: Option<i64>) -> usize {
        let old: HashMap<u64, Block> = self.blocks.iter().filter(|block| drops.contains(&block.id)).map(|block| (block.id, block.clone())).collect();
        self.blocks.retain(|block| !drops.contains(&block.id));
        self.index();
        let mut lost = 0;
        for new in blocks {
            let fits = self.task(new.task).is_some() && self.fit(new.day, new.start, new.minutes(), &none, self.is_job(new.task)).is_some_and(|(_, end)| end >= new.end);
            if !fits {
                lost += 1;
                continue;
            }
            let key = self.unused_key();
            let mut block = Block::new(key, new.task, new.day, new.start, new.end);
            // A block that only moves stays whose it was.
            let was = new.from.and_then(|from| old.get(&from));
            block.by_planner = was.is_none_or(|was| was.by_planner);
            block.reset = was.map_or(reset, |was| was.reset);
            block.why = Some(new.why);
            self.blocks.push(block);
            self.index();
            if merge {
                self.merge(key, true);
            }
        }
        lost
    }

    /// A block that touches or overlaps another of its task becomes one with
    /// it, but for work that is done or past. It is the planner's only if both
    /// were; one placed by hand is the user's.
    pub fn merge(&mut self, id: u64, by_planner: bool) {
        let Some(at) = self.blocks.iter().position(|block| block.id == id) else { return };
        let mut block = self.blocks[at].clone();
        if !by_planner {
            block.by_planner = false;
        }
        if !block.done && !self.ended(&block) {
            while let Some(other) = self.blocks.iter().position(|o| {
                o.id != id && o.task == block.task && o.gone.is_none() && o.day == block.day && !o.done && !self.ended(o) && o.start <= block.end && o.end >= block.start
            }) {
                let other = self.blocks.remove(other);
                block.start = block.start.min(other.start);
                block.end = block.end.max(other.end);
                block.by_planner &= other.by_planner;
                block.reset = block.reset.filter(|reset| other.reset == Some(*reset));
            }
        }
        if let Some(at) = self.blocks.iter().position(|block| block.id == id) {
            self.blocks[at] = block;
        }
        self.index();
    }

    /// The board as it was before a reset, as far as it can still be so: what
    /// that one and any later one set down goes, unless it is done or running,
    /// and the blocks they took away return where their task is still open and
    /// the time still free. With the kept plans that are left, how many blocks
    /// came back, and how many could not.
    pub fn bring_back(&self, id: i64) -> Option<(Plan, usize, usize)> {
        if !self.old_plans.iter().any(|old| old.id == id) {
            return None;
        }
        let mut plan = self.clone();
        plan.blocks.retain(|block| !(block.reset.is_some_and(|reset| reset >= id) && self.to_come(block)));
        plan.index();
        let (mut back, mut lost) = (0, 0);
        // Also the user's own that a later reset of all took. What a reset had
        // made itself was not there before it.
        let old: Vec<Block> = self.old_plans.iter().filter(|old| old.id >= id).flat_map(|old| &old.blocks).filter(|block| block.reset.is_none_or(|reset| reset < id)).cloned().collect();
        for block in old {
            let there = plan.task(block.task).is_some() && (0..plan.days()).contains(&block.day);
            if !there || plan.fit(block.day, block.start, block.minutes(), &none, plan.is_job(block.task)).is_none_or(|(start, end)| end - start < block.minutes()) {
                lost += 1;
                continue;
            }
            let key = plan.unused_key();
            plan.blocks.push(Block { id: key, ..block });
            plan.index();
            back += 1;
        }
        plan.old_plans.retain(|old: &OldPlan| old.id < id);
        Some((plan, back, lost))
    }

    // ------------------------------------------------------------ r: when the day runs late

    /// `r`: everything still open today moves so that nothing starts before
    /// now. Order and length stay, later blocks move only if they are pushed.
    /// `None` when nothing is behind. Blocks start on whole quarters, for the
    /// board has them so; the prototype went by five minutes here.
    pub fn reflow(&self) -> Option<Late> {
        let mut open: Vec<&Block> = self.blocks_on(0).filter(|block| !block.done && block.gone.is_none()).collect();
        open.sort_by_key(|block| block.start);
        if !open.iter().any(|block| block.start < self.now) {
            return None;
        }
        // Those that have their place already are in the way of the next.
        let mut plan = self.clone();
        plan.blocks.retain(|block| !open.iter().any(|o| o.id == block.id));
        plan.index();
        let mut late = Late::default();
        let mut at = quarter_up(self.now);
        for block in open {
            let (length, from) = (block.minutes(), at.max(block.start));
            let place = plan
                .gaps(0, &none, self.is_job(block.task))
                .into_iter()
                .map(|(start, end)| (quarter_up(start.max(from)), end))
                .find(|(start, end)| end - start >= length);
            match place {
                Some((start, _)) => {
                    late.put.push((block.id, start, start + length));
                    let mut moved = block.clone();
                    (moved.start, moved.end) = (start, start + length);
                    plan.blocks.push(moved);
                    plan.index();
                    at = start + length;
                }
                None => late.back.push(block.id),
            }
        }
        Some(late)
    }

    /// `r` and an amount: the running block ends that much later, as far as
    /// what follows allows, and every later one starts that much later, in
    /// order, in the first stretch that holds it whole.
    pub fn push(&self, by: i32) -> Late {
        let to = self.window().1;
        let mut open: Vec<&Block> = self.blocks_on(0).filter(|block| !block.done && block.gone.is_none() && block.end > self.now).collect();
        open.sort_by_key(|block| block.start);
        // What stays where it is. The job's hours are where a job task's blocks
        // belong; the prototype puts these after the job.
        let stays = |job: bool| {
            let mut fixed: Vec<Span> = self.timed(0).filter(|event| !(job && event.job.is_some_and(|piece| piece.work))).map(|event| (event.start, event.end)).collect();
            fixed.extend(self.running_on(0).filter(|event| event.takes_time()).map(|event| (0, event.end - DAY)));
            fixed.extend(self.blocks_on(0).filter(|block| !open.iter().any(|o| o.id == block.id)).map(|block| (block.start, block.end)));
            fixed.sort_by_key(|span| span.0);
            fixed
        };
        let stays = [stays(false), stays(true)];
        let mut late = Late::default();
        // Each kind keeps its order. What comes behind the job does not take
        // the job's own work along.
        let mut at = [quarter_up(self.now); 2];
        for block in open {
            let kind = usize::from(self.is_job(block.task));
            let mut fixed: Vec<Span> = stays[kind].clone();
            fixed.extend(late.put.iter().map(|(_, start, end)| (*start, *end)));
            fixed.sort_by_key(|span| span.0);
            if block.start <= self.now {
                let end = fixed.iter().filter(|span| span.0 >= block.end).map(|span| span.0).fold((block.end + by).min(to), i32::min);
                let end = quarter_down(end).max(block.end);
                late.short = block.end + by - end;
                late.put.push((block.id, block.start, end));
                at = [end; 2];
                continue;
            }
            let length = block.minutes();
            let mut start = quarter_up(block.start + by).max(at[kind]);
            for (from, until) in fixed {
                if until <= start {
                    continue;
                }
                if from - start >= length {
                    break;
                }
                start = start.max(quarter_up(until));
            }
            if start + length <= to {
                late.put.push((block.id, start, start + length));
                at[kind] = start + length;
            } else {
                late.back.push(block.id);
            }
        }
        late
    }
}

// ---------------------------------------------------------------- the whole plan

/// A task in the whole plan (`J` in the prototype).
struct Goal<'a> {
    task: &'a Task,
    /// What is left of it, before rounding.
    left: i32,
    /// What it still needs, and what it needed when the days began.
    need: i32,
    whole: i32,
    /// A real deadline that is still ahead.
    due: Option<i32>,
    overdue: bool,
    /// When it should be done, with or without a deadline.
    wanted: i32,
    /// The last day before its aim: a fifth of the time early.
    last: i32,
    /// The usable days until then, and how many of them have gone by.
    days: f64,
    gone: i32,
    /// Severity, a star counting as a step.
    weight: i32,
    /// What will not fit before its deadline, whatever is done.
    short: i32,
}

/// The part of a job task that goes into the job's own hours (`W`).
struct InJob {
    goal: usize,
    need: i32,
}

/// `planAll`, taken apart into its steps.
struct Planner<'a> {
    plan: &'a Plan,
    redo: Redo,
    days: i32,
    drops: Vec<&'a Block>,
    goals: Vec<Goal<'a>>,
    /// The goals planned in the days' own time, by their place in `goals`.
    open: Vec<usize>,
    in_job: Vec<InJob>,
    /// Of each day, without the blocks that are made anew: the blocks that
    /// stay, the free stretches, those in the job's hours, and the room.
    kept: Vec<Vec<Span>>,
    free: Vec<Vec<Span>>,
    job_free: Vec<Vec<Span>>,
    room: Vec<i32>,
    /// What an average day takes, for days past the view.
    average: f64,
    out: Vec<Proposed>,
}

impl<'a> Planner<'a> {
    fn new(plan: &'a Plan, redo: Redo) -> Planner<'a> {
        let days = plan.days();
        let drops: Vec<&Block> = plan.blocks.iter().filter(|block| block.day < days && plan.to_come(block) && (redo == Redo::All || block.by_planner)).collect();
        let skip = |id: u64| drops.iter().any(|block| block.id == id);
        let quarters = |spans: Vec<Span>| -> Vec<Span> { spans.into_iter().map(|(start, end)| (quarter_up(start), quarter_down(end))).filter(|(start, end)| end - start >= 15).collect() };
        let (mut kept, mut free, mut job_free, mut room) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for day in 0..days {
            kept.push(plan.blocks_on(day).filter(|block| !skip(block.id)).map(|block| (block.start, block.end)).collect());
            free.push(quarters(plan.roomy_gaps(day, &skip, false)));
            job_free.push(plan.job_gaps(day, &skip));
            room.push((plan.day_limit(day) - plan.day_load(day, &skip)).min(minutes(&free[day as usize])).max(0));
        }
        let average = f64::from(room[1..].iter().sum::<i32>()) / f64::from((days - 1).max(1));
        Planner { plan, redo, days, drops, goals: Vec::new(), open: Vec::new(), in_job: Vec::new(), kept, free, job_free, room, average, out: Vec::new() }
    }

    fn window(&self) -> Span {
        self.plan.window()
    }

    fn usable(&self, day: i32) -> bool {
        day >= 1 && day < self.days && self.room[day as usize] >= 30
    }

    /// What `day` takes before its minute `until`.
    fn before(&self, day: i32, until: i32) -> i32 {
        let open: i32 = self.free[day as usize].iter().map(|(start, end)| (end.min(&until) - start).max(0)).sum();
        self.room[day as usize].min(open)
    }

    /// The open time after `day` up to a moment, counted a tenth short.
    fn after(&self, day: i32, until: i32) -> f64 {
        let last = until.div_euclid(DAY);
        let mut open = f64::from((day + 1..last.min(self.days)).map(|d| self.room[d as usize]).sum::<i32>());
        if last >= self.days {
            open += f64::from((last - self.days.max(day + 1)).max(0)) * self.average;
        } else if last > day {
            open += f64::from(self.before(last, until - abs(last, 0)));
        }
        open * 0.9
    }

    /// The open time from today up to a moment.
    fn until(&self, until: i32) -> f64 {
        let last = until.div_euclid(DAY);
        let mut open = f64::from((0..last.min(self.days)).map(|d| self.room[d as usize]).sum::<i32>());
        if last >= self.days {
            open += f64::from(last - self.days) * self.average;
        } else if last >= 0 {
            open += f64::from(self.before(last, until - abs(last, 0)));
        }
        open
    }

    /// When a goal has to be done where only its deadline counts: overdue
    /// work by tomorrow night, or the end of `day` if that is later.
    fn deadline(&self, goal: usize, day: i32) -> i32 {
        let goal = &self.goals[goal];
        if goal.overdue { abs(day.max(1), self.window().1) } else { goal.due.unwrap_or(i32::MAX) }
    }

    /// A job task may use today's job hours only if it cannot wait until
    /// tomorrow morning.
    fn from_today(&self, goal: usize) -> i32 {
        let goal = &self.goals[goal];
        i32::from(!(goal.overdue || goal.due.unwrap_or(goal.wanted) <= abs(1, self.window().0)))
    }

    /// The order of job tasks for the job's hours: the soonest due first.
    fn job_turn(&self, goal: usize) -> (i32, i32) {
        let goal = &self.goals[goal];
        (goal.due.unwrap_or(goal.wanted), -goal.weight)
    }

    /// How much of `want` still finds free job time before the goal is due,
    /// from day `from` on, beside what `used` says is promised.
    fn promise(&self, goal: usize, want: i32, used: &mut HashMap<i32, i32>, from: i32) -> i32 {
        let due = self.job_turn(goal).0;
        let mut got = 0;
        for day in from..self.days {
            if abs(day, 0) >= due || want - got < 15 {
                break;
            }
            let taken = used.entry(day).or_insert(0);
            let take = job_take(want - got, job_share(&self.job_free[day as usize], due - abs(day, 0)) - *taken);
            if take >= (want - got).min(30) {
                *taken += take;
                got += take;
            }
        }
        got
    }

    /// What is to be planned, when it should be done, and by when it aims to.
    fn gather(&mut self) -> usize {
        let plan = self.plan;
        let (now, window) = (abs(0, plan.now), self.window());
        let mut back: HashMap<u64, i32> = HashMap::new();
        for block in &self.drops {
            *back.entry(block.task).or_insert(0) += block.minutes();
        }
        let usable = (1..self.days).filter(|day| self.usable(*day)).count();
        let share = usable as f64 / f64::from((self.days - 1).max(1));
        let mut without_estimate = 0;
        for task in &plan.tasks {
            let Some(estimate) = task.estimate.filter(|estimate| *estimate > 0) else {
                without_estimate += usize::from(task.due.is_some() || task.horizon != Horizon::Whenever);
                continue;
            };
            let left = estimate - plan.planned(task) + back.get(&task.id).copied().unwrap_or(0);
            let need = need(left, estimate);
            if need == 0 {
                continue;
            }
            let overdue = plan.overdue(task);
            let due = task.due.filter(|_| !overdue).map(|(day, minute)| abs(day, minute));
            let wanted = if overdue { abs(1, window.1) } else { due.unwrap_or_else(|| abs(task.horizon.days(), window.1)) };
            // Done a fifth of the time early, at most a week.
            let aim = f64::from(wanted) - (f64::from(wanted - now) * 0.2).clamp(0.0, 7.0 * 1440.0);
            let day = ((aim - 1.0) / 1440.0).floor();
            // The last day with working time before the aim.
            let last = if aim - day * 1440.0 >= f64::from(window.0 + 30) { day as i32 } else { day as i32 - 1 };
            let mut days = (1..=last.min(self.days - 1)).filter(|day| self.usable(*day)).count() as f64;
            if last >= self.days {
                days += f64::from(last - self.days + 1) * share;
            }
            self.goals.push(Goal { task, left, need, whole: need, due, overdue, wanted, last, days, gone: 0, weight: task.weight() + i32::from(task.star), short: 0 });
        }
        without_estimate
    }

    /// Job tasks: what fits into the job's own hours before it is due goes
    /// there; the rest is planned like any other work.
    fn into_job_hours(&mut self) {
        let mut turn: Vec<usize> = (0..self.goals.len()).filter(|&goal| self.goals[goal].task.job).collect();
        turn.sort_by_key(|&goal| self.job_turn(goal));
        let mut used = HashMap::new();
        for goal in turn {
            let need = self.goals[goal].need;
            let mut got = self.promise(goal, need, &mut used, self.from_today(goal));
            // Never a lone quarter outside the job's hours.
            if need - got == 15 {
                got -= 15;
            }
            if got < 15 {
                continue;
            }
            self.in_job.push(InJob { goal, need: got });
            self.goals[goal].need -= got;
            self.goals[goal].whole = self.goals[goal].need;
        }
        self.open = (0..self.goals.len()).filter(|&goal| self.goals[goal].need >= 15).collect();
    }

    /// More work before a deadline than there is time: the biggest, least
    /// important gives way first, so that one impossible task cannot sink the
    /// others.
    fn give_way(&mut self) {
        let mut dated: Vec<usize> = self.open.iter().copied().filter(|&goal| self.goals[goal].due.is_some() || self.goals[goal].overdue).collect();
        dated.sort_by_key(|&goal| self.deadline(goal, 0));
        let mut sum = 0;
        for (at, &goal) in dated.iter().enumerate() {
            sum += self.goals[goal].need;
            let deadline = self.deadline(goal, 0);
            if dated.get(at + 1).is_some_and(|&next| self.deadline(next, 0) == deadline) {
                continue;
            }
            let mut over = f64::from(sum) - self.until(deadline) * 0.9;
            if over < 15.0 {
                continue;
            }
            let mut by_size: Vec<usize> = dated[..=at].iter().copied().filter(|&goal| self.goals[goal].need >= 15).collect();
            let size = |goal: &usize| f64::from(self.goals[*goal].need) / f64::from(self.goals[*goal].weight);
            by_size.sort_by(|a, b| size(b).total_cmp(&size(a)));
            for goal in by_size {
                if over < 15.0 {
                    break;
                }
                let goal = &mut self.goals[goal];
                let cut = goal.need.min((over / 15.0).ceil() as i32 * 15);
                goal.need -= cut;
                goal.whole = goal.need;
                goal.short += cut;
                over -= f64::from(cut);
                sum -= cut;
            }
        }
    }

    /// Each day's budget: the lightest steady pace that meets every aim, open
    /// time counted from tomorrow, and a tenth over it for the unexpected.
    fn budget(&self) -> Vec<f64> {
        let mut until = vec![0i32];
        for day in 1..self.days as usize {
            until.push(until[day - 1] + self.room[day]);
        }
        let capacity = |day: i32| {
            if day < self.days { f64::from(until[day as usize]) } else { f64::from(until[self.days as usize - 1]) + f64::from(day - self.days + 1) * self.average }
        };
        let mut by_day: std::collections::BTreeMap<i32, i32> = std::collections::BTreeMap::new();
        for &goal in &self.open {
            *by_day.entry(self.goals[goal].last.max(1)).or_insert(0) += self.goals[goal].whole;
        }
        let mut points = vec![(0, 0.0, 0.0)];
        let mut sum = 0;
        for (day, work) in by_day {
            sum += work;
            points.push((day, capacity(day), f64::from(sum)));
        }
        let mut stretches: Vec<(i32, i32, f64)> = Vec::new();
        let (mut at, mut got) = (0, 0.0);
        while at + 1 < points.len() {
            let (mut best, mut steepest) = (at + 1, -1.0);
            for later in at + 1..points.len() {
                let (across, up) = (points[later].1 - points[at].1, points[later].2 - got);
                let slope = if across > 0.0 { up / across } else if up > 0.0 { f64::INFINITY } else { 0.0 };
                if slope >= steepest {
                    (steepest, best) = (slope, later);
                }
            }
            stretches.push((points[at].0, points[best].0, steepest.clamp(0.0, 1.0)));
            got = if steepest > 1.0 { got + points[best].1 - points[at].1 } else { points[best].2 };
            at = best;
        }
        let of = |day: i32| stretches.iter().find(|(from, to, _)| day > *from && day <= *to).map_or(0.0, |(_, _, slope)| (slope * 1.1).min(1.0) * f64::from(self.room[day as usize]));
        (0..self.days).map(|day| if day == 0 { 0.0 } else { of(day) }).collect()
    }

    /// The work in a row that a block starting at `start` would continue, with
    /// only breathers between, and where that ends.
    fn run_before(&self, day: i32, start: i32) -> (i32, i32) {
        let mut spans = self.kept[day as usize].clone();
        spans.extend(self.out.iter().filter(|block| block.day == day).map(|block| (block.start, block.end)));
        let (mut run, mut at, mut end) = (0, start, None);
        while let Some(span) = spans.iter().find(|span| span.1 <= at && at - span.1 <= self.plan.settings.breath + 5) {
            run += span.1 - span.0;
            end.get_or_insert(span.1);
            at = span.0;
        }
        (run, end.unwrap_or(start))
    }

    /// Lays `amount` of a task down on `day`. What must happen may be cut over
    /// several stretches (`split`); a session is one block, shorter if it has
    /// to be, never a crumb, and keeps out of the quiet evening. `need` is what
    /// the task still needs, `short` what it will miss anyway.
    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, day: i32, task: u64, need: i32, short: i32, amount: i32, end_by: i32, split: bool, in_job: bool, why: Why) -> i32 {
        let breath = self.plan.settings.breath;
        let whole = need <= 90 || (!split && amount <= 60);
        let quiet = if split { self.window().1 } else { self.plan.quiet_from(day) };
        let (mut rest, mut got) = (quarter_down(amount.min(need)), 0);
        loop {
            if got > 0 && !split {
                break;
            }
            if rest < 15 || (rest < 30 && got + rest < need + short) {
                break;
            }
            let piece = rest.min(PER_TASK);
            let spans = if in_job { &self.job_free[day as usize] } else { &self.free[day as usize] };
            let fits: Vec<(i32, i32, usize)> = spans
                .iter()
                .enumerate()
                .map(|(at, &(from, to))| {
                    let (run, end) = self.run_before(day, from);
                    let start = if run > 0 && run + piece.min(to - from) > IN_A_ROW { from.max(quarter_up(end + LONG_BREAK)) } else { from };
                    (start, quarter_down(to.min(end_by).min(quiet)), at)
                })
                .filter(|(start, end, _)| end - start >= 15)
                .collect();
            // Whole, as early as it fits; else the longest stretch there is.
            let mut place = fits.iter().find(|(start, end, _)| end - start >= piece).copied();
            if place.is_none() && !whole {
                let mut long: Vec<_> = fits.iter().filter(|(start, end, _)| end - start >= piece.min(if split { 30 } else { 60 })).copied().collect();
                long.sort_by_key(|(start, end, _)| start - end);
                place = long.first().copied();
            }
            let Some((start, to, at)) = place else { break };
            let end = to.min(start + piece);
            self.out.push(Proposed { task, day, start, end, why, from: None });
            let spans = if in_job { &mut self.job_free[day as usize] } else { &mut self.free[day as usize] };
            let span = spans[at];
            let rests = [(span.0, start - breath), (quarter_up(end + breath), span.1)].into_iter().filter(|(a, b)| b - a >= 15);
            spans.splice(at..=at, rests);
            rest -= end - start;
            got += end - start;
        }
        got
    }

    /// Plans every day in turn.
    fn run(mut self) -> Reset {
        let without_estimate = self.gather();
        self.into_job_hours();
        self.give_way();
        let budget = self.budget();
        // The budget so far, and what was planned against it.
        let (mut allowed, mut spent) = (0.0, 0);
        for day in 0..self.days {
            self.job_hours_of(day);
            let active: Vec<usize> = self.open.iter().copied().filter(|&goal| self.goals[goal].need >= 15 && self.goals[goal].due.is_none_or(|due| due > abs(day, 0))).collect();
            if active.is_empty() {
                if self.in_job.iter().any(|part| part.need >= 15) {
                    continue;
                }
                break;
            }
            let usable = self.usable(day);
            for &goal in &active {
                let goal = &mut self.goals[goal];
                goal.gone += i32::from(usable && day <= goal.last);
            }
            let mut today = Today { day, room: self.room[day as usize], total: 0, given: Vec::new() };
            self.what_must(&mut today, &active);
            if day == 0 {
                // Today: only what cannot wait.
                continue;
            }
            allowed += budget[day as usize];
            let mut order: Vec<usize> = active.into_iter().filter(|&goal| self.goals[goal].need >= 15 && !today.given.contains(&goal)).collect();
            let now = abs(0, self.plan.now);
            order.sort_by_key(|&goal| {
                let goal = &self.goals[goal];
                let turn = if goal.overdue { i64::MIN / 2 + i64::from(goal.wanted) } else { i64::from(goal.wanted - now) - i64::from(goal.weight - 3) * 1440 };
                (turn, goal.wanted, -goal.weight)
            });
            // A session for each task behind its line, within the budget; past
            // its aim it goes regardless.
            for &goal in &order {
                if today.room < 15 {
                    break;
                }
                let want = self.session_wanted(goal, day);
                let allow = allowed - f64::from(spent) - f64::from(today.total);
                if want > 0 && (f64::from(want) <= allow + 60.0 || day > self.goals[goal].last) {
                    self.take(&mut today, goal, want, false, Why::Pace);
                }
            }
            // Budget still unused: the most urgent work early.
            for &goal in &order {
                let allow = allowed - f64::from(spent) - f64::from(today.total);
                if today.room < 15 || allow < 30.0 {
                    break;
                }
                if today.given.contains(&goal) || self.goals[goal].need < 15 {
                    continue;
                }
                let session = self.session(goal);
                if f64::from(session) <= allow + 45.0 {
                    self.take(&mut today, goal, session, false, Why::Early);
                }
            }
            spent += today.total;
        }
        let misses = self.misses();
        self.out.sort_by_key(|block| (block.day, block.start));
        Reset {
            redo: self.redo,
            trip: self.plan.trip(&self.out),
            blocks: self.out,
            drops: self.drops.iter().map(|block| block.id).collect(),
            misses,
            without_estimate,
        }
    }

    /// The job's own hours of `day`: job tasks, the soonest due first. What no
    /// longer fits there before it is due joins the other work.
    fn job_hours_of(&mut self, day: i32) {
        let turn = |planner: &Self, keep: &dyn Fn(&InJob) -> bool| -> Vec<usize> {
            let mut turn: Vec<usize> = (0..planner.in_job.len()).filter(|&at| planner.in_job[at].need >= 15 && keep(&planner.in_job[at])).collect();
            turn.sort_by_key(|&at| planner.job_turn(planner.in_job[at].goal));
            turn
        };
        let mut used = HashMap::new();
        for at in turn(self, &|_| true) {
            let InJob { goal, need } = self.in_job[at];
            let can = self.promise(goal, need, &mut used, day.max(self.from_today(goal)));
            let out = if need == 15 && self.goals[goal].need >= 15 { 15 } else { need.min(if need - can == 15 { 30 } else { need - can }) };
            if out >= 15 {
                self.in_job[at].need -= out;
                self.goals[goal].need += out;
                self.goals[goal].whole += out;
                if !self.open.contains(&goal) {
                    self.open.push(goal);
                }
            }
        }
        let mut room = job_share(&self.job_free[day as usize], DAY);
        let waits = |part: &InJob| (day > 0 || self.from_today(part.goal) == 0) && self.goals[part.goal].due.is_none_or(|due| due > abs(day, 0));
        for at in turn(self, &waits) {
            if room < 15 {
                break;
            }
            let InJob { goal, need } = self.in_job[at];
            let end_by = self.end_by(goal, day);
            let got = self.lay(day, self.goals[goal].task.id, need, 0, job_take(need, room).min(PER_TASK), end_by, true, true, Why::Job);
            self.in_job[at].need -= got;
            room -= got;
        }
    }

    /// The minute of `day` a goal's block has to end by.
    fn end_by(&self, goal: usize, day: i32) -> i32 {
        self.goals[goal].due.filter(|due| due.div_euclid(DAY) == day).map_or(self.window().1, |due| due - abs(day, 0))
    }

    /// A small task goes in one go, big work in sessions.
    fn session(&self, goal: usize) -> i32 {
        match self.goals[goal].need {
            need @ ..=75 => need,
            240.. => 120,
            _ => 90,
        }
    }

    /// The session a goal is behind its line by, longer when it is well
    /// behind; 0 while it is not.
    fn session_wanted(&self, goal: usize, day: i32) -> i32 {
        let session = self.session(goal);
        let goal = &self.goals[goal];
        let behind = if goal.days > 0.0 && day <= goal.last {
            f64::from(goal.need) - f64::from(goal.whole) * (1.0 - (f64::from(goal.gone) / goal.days).min(1.0))
        } else {
            f64::from(goal.need)
        };
        if behind >= f64::from(2 * session) {
            session.max(PER_TASK)
        } else if behind >= f64::from(session) * 0.6 {
            session
        } else {
            0
        }
    }

    fn take(&mut self, today: &mut Today, goal: usize, want: i32, split: bool, why: Why) {
        let (need, short, task) = (self.goals[goal].need, self.goals[goal].short, self.goals[goal].task.id);
        let mut want = want.max(30).min(need).min(today.room);
        if want < 15 {
            return;
        }
        // No crumb left over for another day.
        if need - want < 30 && need <= PER_TASK {
            want = need.min(today.room);
        }
        let end_by = self.end_by(goal, today.day);
        let got = self.lay(today.day, task, need, short, want, end_by, split, false, why);
        self.goals[goal].need -= got;
        today.room -= got;
        today.total += got;
        if got > 0 && !today.given.contains(&goal) {
            today.given.push(goal);
        }
    }

    /// What must happen on this day: for each deadline in turn, the work due
    /// by then that will not fit into the open time after it, given to the
    /// work due by then; what can still make it first.
    fn what_must(&mut self, today: &mut Today, active: &[usize]) {
        let day = today.day;
        let first = |planner: &Self, goal: usize| (planner.goals[goal].short > 0, planner.deadline(goal, day), -planner.goals[goal].weight);
        let mut dated: Vec<usize> = active.iter().copied().filter(|&goal| self.goals[goal].due.is_some() || self.goals[goal].overdue).collect();
        dated.sort_by_key(|&goal| (self.deadline(goal, day), -self.goals[goal].weight));
        let mut asked: Vec<(usize, i32)> = Vec::new();
        let (mut sum, mut given) = (0, 0);
        for (at, &goal) in dated.iter().enumerate() {
            sum += self.goals[goal].need;
            let deadline = self.deadline(goal, day);
            if dated.get(at + 1).is_some_and(|&next| self.deadline(next, day) == deadline) {
                continue;
            }
            let mut more = ((f64::from(sum) - self.after(day, deadline) - f64::from(given)) / 15.0).ceil() as i32 * 15;
            let mut turn = dated[..=at].to_vec();
            turn.sort_by_key(|&goal| first(self, goal));
            for goal in turn {
                if more < 15 {
                    break;
                }
                let place = asked.iter().position(|(of, _)| *of == goal);
                let part = (self.goals[goal].need - place.map_or(0, |at| asked[at].1)).min(more);
                if part < 15 {
                    continue;
                }
                match place {
                    Some(at) => asked[at].1 += part,
                    None => asked.push((goal, part)),
                }
                more -= part;
                given += part;
            }
        }
        let mut left = given;
        asked.sort_by_key(|&(goal, _)| first(self, goal));
        for (goal, ask) in asked {
            if today.room < 15 {
                break;
            }
            // A task that must be worked on today may as well get a session.
            let extra = if day >= 1 { (self.session_wanted(goal, day) - ask).max(0) } else { 0 };
            left -= ask;
            let more = extra.min((today.room - ask - left).max(0));
            self.take(today, goal, ask + more, true, Why::Must);
        }
    }

    /// What will not make its deadline in view, and by how much.
    fn misses(&self) -> Vec<(u64, i32)> {
        let mut misses = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for goal in self.open.iter().copied().chain(self.in_job.iter().map(|part| part.goal)) {
            let of = &self.goals[goal];
            if !seen.insert(goal) || !(of.overdue || of.due.is_some_and(|due| due < abs(self.days, 0))) {
                continue;
            }
            let open = if self.open.contains(&goal) && of.need >= 15 { of.need } else { 0 };
            let in_job: i32 = self.in_job.iter().filter(|part| part.goal == goal).map(|part| part.need).sum();
            let missing = of.short + open + in_job;
            if missing >= 15 {
                misses.push((of.task.id, missing.min(of.left)));
            }
        }
        misses.sort_by_key(|(_, minutes)| -minutes);
        misses
    }
}

/// A day while it is planned.
struct Today {
    day: i32,
    /// What it still takes, and what it was given.
    room: i32,
    total: i32,
    /// The goals that got something.
    given: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::super::tests::{boards, plan_of};
    use super::*;
    use serde_json::Value;

    fn int(value: &Value) -> i32 {
        value.as_i64().unwrap() as i32
    }

    /// A board of the file, with the names of its tasks and blocks by our
    /// numbers.
    struct Board {
        id: String,
        plan: Plan,
        tasks: Vec<String>,
        blocks: Vec<String>,
        cases: Vec<Value>,
    }

    impl Board {
        fn all() -> Vec<Board> {
            let names = |list: &Value| list.as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect();
            boards()
                .iter()
                .map(|board| Board { id: board["id"].as_str().unwrap().into(), plan: plan_of(board), tasks: names(&board["tasks"]), blocks: names(&board["blocks"]), cases: board["cases"].as_array().unwrap().clone() })
                .collect()
        }

        fn task(&self, id: u64) -> &str {
            &self.tasks[id as usize - 1]
        }

        fn block(&self, id: u64) -> &str {
            &self.blocks[id as usize - 1]
        }

        fn number(&self, task: &Value) -> u64 {
            self.tasks.iter().position(|name| name == task.as_str().unwrap()).unwrap() as u64 + 1
        }

        /// Blocks as the file writes them.
        fn said(&self, blocks: &[Proposed]) -> Vec<String> {
            let why = |why: Why| match why {
                Why::Must => "must",
                Why::Pace => "pace",
                Why::Early => "early",
                Why::Job => "job",
                Why::Next => "next",
                Why::Moved => "moved",
            };
            blocks.iter().map(|b| format!("{} day {} {}-{} {}", self.task(b.task), b.day, b.start, b.end, why(b.why))).collect()
        }

        fn expected(blocks: &Value) -> Vec<String> {
            blocks.as_array().unwrap().iter().map(|b| format!("{} day {} {}-{} {}", b["task"].as_str().unwrap(), b["d"], b["s"], b["e"], b["why"].as_str().unwrap())).collect()
        }

        fn names(&self, blocks: &[u64]) -> Vec<&str> {
            blocks.iter().map(|id| self.block(*id)).collect()
        }
    }

    fn strings(list: &Value) -> Vec<&str> {
        list.as_array().unwrap().iter().map(|one| one.as_str().unwrap()).collect()
    }

    /// Runs `check` on every case of a kind, and says how many there were.
    fn each(kind: &str, check: impl Fn(&Board, &Value, &Value, &str)) -> usize {
        let mut count = 0;
        for board in Board::all() {
            for case in board.cases.iter().filter(|case| case["do"] == kind) {
                let at = format!("{} {}", board.id, serde_json::json!({ "do": case["do"], "day": case["day"], "task": case["task"], "to": case["to"], "mode": case["mode"] }));
                check(&board, case, &case["expect"], &at);
                count += 1;
            }
        }
        count
    }

    /// `p` puts a block where the prototype does, on all boards.
    #[test]
    fn a_block_lands_where_the_prototype_puts_it() {
        let count = each("place", |board, case, expect, at| {
            let task = board.plan.task(board.number(&case["task"])).unwrap();
            let found = board.plan.place(task, int(&case["day"]), board.plan.days() - 1);
            if expect.get("none").is_some() {
                assert_eq!(found, None, "{at}");
                return;
            }
            let found = found.unwrap_or_else(|| panic!("{at}: no place, the prototype has {expect}"));
            assert_eq!([found.day, found.start, found.end], [int(&expect["d"]), int(&expect["s"]), int(&expect["e"])], "{at}");
            assert_eq!(found.lifts.map(|id| board.block(id)), expect.get("lifts").map(|id| id.as_str().unwrap()), "{at}");
        });
        assert_eq!(count, 191);
    }

    /// `f`: the fill, the replan and the steady share.
    #[test]
    fn a_day_is_filled_as_the_prototype_fills_it() {
        let mut count = 0;
        for (kind, fill) in [("fill", Fill::Room), ("replan", Fill::Replan), ("share", Fill::Share)] {
            count += each(kind, |board, case, expect, at| {
                let found = board.plan.propose(int(&case["day"]), fill);
                if expect.get("none").is_some() {
                    assert!(found.is_err(), "{at}: {found:?}, the prototype has nothing");
                    return;
                }
                let found = found.unwrap_or_else(|nothing| panic!("{at}: {nothing:?}, the prototype has {expect}"));
                assert_eq!(board.said(&found.blocks), Board::expected(&expect["blocks"]), "{at}");
                if fill == Fill::Replan {
                    assert_eq!(board.names(&found.drops), strings(&expect["drops"]), "{at}");
                }
            });
        }
        assert_eq!(count, 149 + 107 + 65 + 26 + 28 + 33);
    }

    /// `g`: the whole plan again, both kinds, the trip left empty too.
    #[test]
    fn the_whole_plan_is_the_prototypes() {
        let count = each("reset", |board, case, expect, at| {
            let redo = if case["mode"] == "all" { Redo::All } else { Redo::Planners };
            let mut plan = board.plan.clone();
            if case.get("leaveTrip").is_some() {
                let trip = plan.reset(redo).and_then(|reset| reset.trip).unwrap_or_else(|| panic!("{at}: a trip"));
                for day in trip.days {
                    plan = plan.with_day(day, DayType::Off, 1);
                }
                let off: Vec<i32> = (0..plan.days()).filter(|day| plan.switched.get(day) == Some(&DayType::Off)).collect();
                assert_eq!(off, expect["offDays"].as_array().unwrap().iter().map(int).collect::<Vec<_>>(), "{at}");
            }
            let reset = plan.reset(redo);
            if expect.get("none").is_some() {
                assert_eq!(reset, None, "{at}");
                return;
            }
            let reset = reset.unwrap_or_else(|| panic!("{at}: nothing, the prototype has {expect}"));
            assert_eq!(board.said(&reset.blocks), Board::expected(&expect["blocks"]), "{at}");
            assert_eq!(board.names(&reset.drops), strings(&expect["drops"]), "{at}");
            let misses: Vec<(&str, i32)> = expect["misses"].as_array().unwrap().iter().map(|miss| (miss["task"].as_str().unwrap(), int(&miss["min"]))).collect();
            assert_eq!(reset.misses.iter().map(|(task, minutes)| (board.task(*task), *minutes)).collect::<Vec<_>>(), misses, "{at}");
            let trip = reset.trip.as_ref().map(|trip| (trip.days.clone(), trip.minutes));
            assert_eq!(trip, expect.get("trip").map(|trip| (trip["days"].as_array().unwrap().iter().map(int).collect(), int(&trip["min"]))), "{at}");
        });
        assert_eq!(count, 105);
    }

    fn kind_of(value: &Value) -> DayType {
        match value.as_str().unwrap() {
            "office" => DayType::Office,
            "remote" => DayType::Remote,
            "free" => DayType::Free,
            _ => DayType::Off,
        }
    }

    /// A switched day pushes aside what is in the way of its new hours, and
    /// that finds the prototype's places.
    #[test]
    fn a_switched_day_moves_what_the_prototype_moves() {
        let count = each("switch", |board, case, expect, at| {
            let (day, to) = (int(&case["day"]), kind_of(&case["to"]));
            let found = if board.plan.day_type(day) == to { None } else { board.plan.with_day(day, to, 1).make_way(&[day]) };
            if expect.get("none").is_some() {
                assert_eq!(found, None, "{at}");
                return;
            }
            let found = found.unwrap_or_else(|| panic!("{at}: nothing moves, the prototype has {expect}"));
            let moves: Vec<String> = expect["moves"].as_array().unwrap().iter().map(|m| format!("{} day {} {}-{}", m["block"].as_str().unwrap(), m["d"], m["s"], m["e"])).collect();
            assert_eq!(found.moves.iter().map(|m| format!("{} day {} {}-{}", board.block(m.from.unwrap()), m.day, m.start, m.end)).collect::<Vec<_>>(), moves, "{at}");
            assert_eq!(board.names(&found.back), strings(&expect["back"]), "{at}");
        });
        assert_eq!(count, 97);
    }

    /// An accepted block becomes one with the block of its task it touches,
    /// and is the user's if that one was.
    #[test]
    fn an_accepted_block_merges_with_its_neighbour() {
        let count = each("accept", |board, case, expect, at| {
            let mut plan = board.plan.clone();
            let proposal = plan.propose(int(&case["day"]), Fill::Room).unwrap();
            assert_eq!(plan.accept(&proposal.blocks, &proposal.drops, true, None), 0, "{at}");
            let mut blocks: Vec<&Block> = plan.blocks.iter().collect();
            blocks.sort_by_key(|block| (block.day, block.start));
            let ours: Vec<String> = blocks.iter().map(|b| format!("{} day {} {}-{} {}", board.task(b.task), b.day, b.start, b.end, if b.by_planner { "planner" } else { "you" })).collect();
            let theirs: Vec<String> = expect["after"].as_array().unwrap().iter().map(|b| format!("{} day {} {}-{} {}", b["task"].as_str().unwrap(), b["d"], b["s"], b["e"], b["by"].as_str().unwrap())).collect();
            assert_eq!(ours, theirs, "{at}");
        });
        assert_eq!(count, 1);
    }

    /// The rules, said on their own and checked on everything the planner does
    /// on all boards (the handover's `check-boards.js`). If the planner is ever
    /// made better, its answers above change; these do not.
    #[test]
    fn what_is_proposed_keeps_the_rules() {
        let mut checked = 0;
        for board in Board::all() {
            let plan = &board.plan;
            let mut check = |blocks: &[Proposed], drops: &[u64], capped: bool, at: &str| {
                let kept = |id: u64| drops.contains(&id);
                for (n, block) in blocks.iter().enumerate() {
                    checked += 1;
                    let task = plan.task(block.task).unwrap();
                    let at = format!("{at}: {} day {} {}-{}", task.name, block.day, block.start, block.end);
                    assert!(block.start % 15 == 0 && block.end % 15 == 0 && block.minutes() >= 15, "{at}: on quarters");
                    let (from, to) = plan.window();
                    assert!(block.start >= from && block.end <= to && block.day >= 0 && !(block.day == 0 && block.start < plan.now), "{at}: in the window, not in the past");
                    let breath = plan.settings.breath;
                    let others = plan.busy(block.day, &kept, task.job).into_iter();
                    let others = others.chain(blocks.iter().enumerate().filter(|(m, other)| *m != n && other.day == block.day).map(|(_, other)| (other.start, other.end)));
                    for (start, end) in others {
                        assert!(end + breath <= block.start || start >= block.end + breath, "{at}: keeps its breathing room from {start}-{end}");
                    }
                    assert!(task.estimate.is_some(), "{at}: has an estimate");
                    if let (Some((day, minute)), false) = (task.due, plan.overdue(task)) {
                        assert!(abs(block.day, block.end) <= abs(day, minute), "{at}: ends before its deadline");
                    }
                    let load = plan.block_load(&Block::new(0, block.task, block.day, block.start, block.end));
                    assert!(load == 0 || plan.day_type(block.day) != DayType::Off, "{at}: not on an off day");
                    if load > 0 && block.end > plan.quiet_from(block.day) && block.why != Why::Must {
                        let soon = task.due.is_some_and(|(day, minute)| abs(day, minute) <= abs(block.day + 2, 0));
                        assert!(plan.overdue(task) || (capped && soon), "{at}: keeps out of the quiet evening");
                    }
                }
                let days: std::collections::HashSet<i32> = blocks.iter().map(|block| block.day).collect();
                for day in days {
                    let load = |block: &Proposed| plan.block_load(&Block::new(0, block.task, block.day, block.start, block.end));
                    let new: i32 = blocks.iter().filter(|block| block.day == day).map(load).sum();
                    assert!(new == 0 || new + plan.day_load(day, &kept) <= plan.day_limit(day), "{at}: day {day} stays under its limit");
                }
            };
            for day in 0..5 {
                for fill in [Fill::Room, Fill::Replan, Fill::Share] {
                    if let Ok(proposal) = plan.propose(day, fill) {
                        check(&proposal.blocks, &proposal.drops, true, &format!("{} f {day} {fill:?}", board.id));
                    }
                }
            }
            for redo in [Redo::Planners, Redo::All] {
                if let Some(reset) = plan.reset(redo) {
                    check(&reset.blocks, &reset.drops, false, &format!("{} g {redo:?}", board.id));
                    for id in &reset.drops {
                        let block = plan.blocks.iter().find(|block| block.id == *id).unwrap();
                        assert!(plan.to_come(block) && (redo == Redo::All || block.by_planner), "{}: {redo:?} takes back only its own", board.id);
                    }
                }
            }
        }
        assert!(checked > 4500, "{checked}");
    }

    fn day_of(now: i32, blocks: Vec<Block>) -> Plan {
        let mut plan = Plan::new(chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), now, super::super::Settings::default());
        plan.calendars = vec![super::super::Calendar { name: "Mine".into(), letters: "ME".into(), colour: [0; 3], work: false }];
        plan.tasks = (1..=4).map(|id| Task::new(id, format!("task {id}"))).collect();
        plan.events = vec![super::super::Event::new(EventId::Item(9), 0, 840, 900, "Lunch", 0)];
        plan.blocks = blocks;
        plan.index();
        plan
    }

    /// `r`: what is behind starts now, on a quarter; what follows moves only
    /// if it is pushed; around an event; and what no longer fits goes back.
    #[test]
    fn what_is_behind_is_reflowed() {
        let block = |id: u64, start: i32, end: i32| Block::new(id, id, 0, start, end);
        let plan = day_of(733, vec![block(1, 690, 750), block(2, 760, 800), block(3, 1005, 1065)]);
        let late = plan.reflow().unwrap();
        assert_eq!(late.put, [(1, 735, 795), (2, 795, 835), (3, 1005, 1065)]);
        assert!(late.back.is_empty());
        // The second no longer fits before lunch.
        let plan = day_of(733, vec![block(1, 690, 750), block(2, 750, 810)]);
        assert_eq!(plan.reflow().unwrap().put, [(1, 735, 795), (2, 900, 960)]);
        let plan = day_of(1335, vec![block(1, 1300, 1360), block(2, 1380, 1440)]);
        let late = plan.reflow().unwrap();
        assert_eq!((late.put, late.back), (vec![(1, 1335, 1395)], vec![2]));
        assert_eq!(day_of(600, vec![block(1, 690, 750)]).reflow(), None, "nothing is behind");
    }

    /// `r` and an amount: the running block grows as far as the next event
    /// allows, and the rest starts that much later.
    #[test]
    fn the_rest_of_today_is_pushed() {
        let block = |id: u64, start: i32, end: i32| Block::new(id, id, 0, start, end);
        let plan = day_of(700, vec![block(1, 660, 720), block(2, 780, 830), block(3, 960, 1020), block(4, 600, 640)]);
        let late = plan.push(30);
        assert_eq!(late.put, [(1, 660, 750), (2, 900, 950), (3, 990, 1050)], "the second goes behind lunch");
        assert_eq!((late.short, late.back.len()), (0, 0), "and what has ended stays");
        let late = plan.push(180);
        assert_eq!(late.put[0], (1, 660, 840));
        assert_eq!(late.short, 60, "lunch is in the way");
        assert_eq!(day_of(700, vec![block(1, 1380, 1440)]).push(15).back, [1]);
    }

    /// A job task's block stays in the job's hours when the day is pushed; the
    /// prototype puts it behind them.
    #[test]
    fn the_job_s_own_work_is_pushed_within_its_hours() {
        let block = |id: u64, start: i32, end: i32| Block::new(id, id, 0, start, end);
        let job = |start: i32, end: i32| {
            let mut job = super::super::Event::new(super::super::EventId::Job(0, 0), 0, start, end, "Job", super::super::JOB);
            job.job = Some(super::super::JobPiece { of: super::super::DayType::Remote, work: true });
            job
        };
        let mut plan = day_of(945, vec![block(1, 960, 1020), block(2, 1140, 1200)]);
        plan.events.push(job(930, 1110));
        plan.tasks.iter_mut().find(|task| task.id == 1).unwrap().job = true;
        plan.index();
        assert_eq!(plan.push(30).put, [(1, 990, 1050), (2, 1170, 1230)]);
        plan.tasks.iter_mut().find(|task| task.id == 1).unwrap().job = false;
        assert_eq!(plan.push(30).put[0], (1, 1110, 1170), "another task's goes behind the job");

        // Another task's block before them goes behind the job, and they stay
        // in it.
        let mut plan = day_of(465, vec![block(1, 495, 540), block(2, 570, 630), block(3, 780, 840)]);
        plan.events.push(job(540, 1020));
        plan.tasks.iter_mut().for_each(|task| task.job = task.id != 1);
        plan.index();
        assert_eq!(plan.push(15).put, [(1, 1020, 1065), (2, 585, 645), (3, 900, 960)], "the last behind lunch, but in the job");
    }

    /// A block by hand against one of its task is one block, and the user's;
    /// never with work that is done or past.
    #[test]
    fn blocks_that_touch_become_one() {
        let block = |id: u64, task: u64, start: i32, end: i32| Block { by_planner: true, ..Block::new(id, task, 1, start, end) };
        let mut done = block(4, 1, 700, 720);
        done.done = true;
        let mut plan = day_of(700, vec![block(1, 1, 600, 660), block(2, 1, 660, 700), block(3, 2, 720, 760), done]);
        plan.merge(1, true);
        assert_eq!(plan.blocks.iter().map(|b| (b.id, b.start, b.end, b.by_planner)).collect::<Vec<_>>(), [(1, 600, 700, true), (3, 720, 760, true), (4, 700, 720, true)]);
        plan.merge(1, false);
        assert!(!plan.blocks[0].by_planner, "touched by hand it is the user's");
    }

    /// A block's start and length in taken, short and free time.
    #[test]
    fn a_block_is_cut_at_what_follows() {
        let plan = day_of(700, vec![Block::new(1, 1, 0, 1010, 1040)]);
        assert_eq!(plan.fit(0, 720, 60, &none, false), Some((720, 780)));
        assert_eq!(plan.fit(0, 800, 60, &none, false), Some((800, 840)), "up to lunch");
        assert_eq!(plan.fit(0, 950, 90, &none, false), Some((950, 1005)), "at the quarter before what follows");
        assert_eq!(plan.fit(0, 1000, 60, &none, false), Some((1000, 1010)), "or up to it, where that leaves too little");
        assert_eq!(plan.fit(0, 950, 90, &|id| id == 1, false), Some((950, 1040)), "as if the block were not there");
        assert_eq!(plan.fit(0, 850, 60, &none, false), None, "lunch");
        assert_eq!(plan.fit(0, 690, 60, &none, false), None, "past");
        assert_eq!(plan.fit(0, 1410, 60, &none, false), Some((1410, 1440)));
        assert_eq!(plan.seated((803, 838), 60, false), (810, 825));
        assert_eq!(plan.seated((803, 815), 60, false), (803, 815), "too short for a quarter");
        assert_eq!(plan.seated((900, 1200), 60, true), (1140, 1200));
    }
}

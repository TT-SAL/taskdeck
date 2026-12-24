//! The day planner's model and geometry.
//!
//! Everything here is pure: no egui, no `TaskApp`. The parts of a planner that
//! are easy to get subtly wrong — mapping time to pixels and back, snapping,
//! clamping a block inside its day, and packing overlapping blocks side by side
//! — live here so they can be unit-tested directly. `ui.rs` owns the drawing and
//! the pointer handling and calls into this.
//!
//! ## The two kinds of time
//!
//! A planner has to distinguish *when something is due* from *when you will do
//! it*. `Active::deadline` answers the first; `Active::sessions` answers the
//! second — a list, because the answer is not always one block. That is why a
//! task can appear several times in a week: a worked-on block per session, plus
//! a due marker on the day it is owed. Events are simpler — an event's
//! `deadline` is when it happens — so they are planned by moving that.

use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone, Timelike};

use crate::tasks::{Active, Recurrence, Session};

/// Minutes in a day; the timeline's full extent.
pub const DAY_MINUTES: i32 = 24 * 60;

/// Everything the planner does snaps to this grid. Fifteen minutes is fine
/// enough to plan a real day and coarse enough that a hand-held drag lands where
/// the user meant.
pub const SNAP_MINUTES: i32 = 15;

/// Shortest block the user can make. Below this the title is unreadable and the
/// resize handle has nothing to grab.
pub const MIN_BLOCK_MINUTES: u32 = 15;

/// Length given to a block created by a click (rather than a drag) — dropping a
/// task from the backlog, or a click that didn't travel far enough to be a drag.
pub const DEFAULT_BLOCK_MINUTES: u32 = 30;

/// What a drag (or double-click) on empty timeline makes, distinguished by
/// which time field it fills in: a `Task` gets a work session (a plan is not a
/// due date, so its
/// deadline is left empty), an `Event` gets its `deadline`, because an event's
/// deadline *is* when it happens, and a `Routine` gets a `Recurrence` — a rule
/// rather than any single time at all.
///
/// There used to be a different third kind, `Deadline`, which dropped a due
/// marker with no session behind it. It existed because a deadline could only
/// be *created*, never attached — with the footer's due editor able to put a
/// deadline on any task, a due time is an attribute you set, not a thing you
/// draw, and the mode went away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreateKind {
    /// Time set aside to work on something. The default: the planner's job.
    #[default]
    Task,
    /// Something that happens at a time.
    Event,
    /// Time that is simply spoken for, every week — sleep, meals, the commute.
    /// See `Active::recurrence` for why this is a third thing rather than a
    /// task you never tick off or an event nobody needs to see.
    Routine,
}

/// Where an item sits on the timeline for a given day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// Occupies a span: a planned block, drawn as a filled rectangle.
    /// `start` is minutes from midnight; `minutes` is its length.
    Block { start: i32, minutes: u32 },
    /// A point in time, drawn as a thin pill: an event with no length yet
    /// (`due == false`), or a task's due time (`due == true`).
    Marker { at: i32, due: bool },
}

impl Placement {
    /// First minute of the day this placement touches.
    pub fn start(&self) -> i32 {
        match *self {
            Self::Block { start, .. } => start,
            Self::Marker { at, .. } => at,
        }
    }

    /// One past the last minute it touches. A marker is given a nominal length
    /// so overlap packing can treat both kinds uniformly.
    pub fn end(&self) -> i32 {
        match *self {
            Self::Block { start, minutes } => start + minutes as i32,
            Self::Marker { at, .. } => at + SNAP_MINUTES,
        }
    }
}

/// Minutes from midnight, if `at` falls on `day`.
fn minutes_into_day(at: DateTime<Local>, day: NaiveDate) -> Option<i32> {
    (at.date_naive() == day).then(|| at.hour() as i32 * 60 + at.minute() as i32)
}

/// One thing an item puts on a day's timeline, with enough identity for the
/// UI's gestures to say *which* thing they grabbed.
///
/// `session` is the index into the task's `sessions` when the placement is a
/// planned work block; `None` for an event's block and for due markers, which
/// are not sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayPlacement {
    pub session: Option<usize>,
    pub placement: Placement,
    /// This piece began the day before: an event that ran past midnight, drawn
    /// here from 00:00 to where it ends (the owner, v2.0.1).
    pub continued: bool,
    /// This piece runs on into the next day: an event cut at 24:00 on its start
    /// day because it ends after midnight.
    pub continues: bool,
}

/// Everything `item` puts on `day`'s timeline — possibly nothing, possibly
/// several things.
///
/// A task legitimately shows up more than once: once per session that lands on
/// this day (two hours of homework split across the morning and the evening is
/// two blocks), plus a due marker on the day it is owed. The marker is shown
/// even when a session shares its day — earlier versions suppressed it, but
/// "worked on Friday morning, due Friday 17:00" is exactly the day where
/// seeing the deadline next to the work matters most.
pub fn placements_for(item: &Active, day: NaiveDate) -> Vec<DayPlacement> {
    placements_of(Placeable::of(item), day)
}

/// Everything about an item that decides where it lands on a day.
///
/// A struct rather than five positional arguments because an archived item
/// needs placing too — the planner draws what a past day was actually spent on
/// (`DOCUMENTATION.md` §17.4) — and it is no longer an `Active`. Taking the
/// parts keeps one copy of the placement rule instead of a second one drifting
/// alongside it in the archive; taking them *named* keeps the call sites from
/// reading `(false, None, None, …)`.
#[derive(Debug, Clone, Copy)]
pub struct Placeable<'a> {
    pub is_event: bool,
    pub deadline: Option<DateTime<Local>>,
    pub duration_minutes: Option<u32>,
    pub sessions: &'a [Session],
    pub recurrence: Option<Recurrence>,
}

impl<'a> Placeable<'a> {
    pub fn of(item: &'a Active) -> Self {
        Self {
            is_event: item.is_event,
            deadline: item.deadline,
            duration_minutes: item.duration_minutes,
            sessions: &item.sessions,
            recurrence: item.recurrence,
        }
    }
}

/// The same, from the parts rather than from an `Active`.
pub fn placements_of(item: Placeable, day: NaiveDate) -> Vec<DayPlacement> {
    let Placeable { is_event, deadline, duration_minutes, sessions, recurrence } = item;
    let mut placements = Vec::new();

    // A routine is checked first and answers alone. It is a rule, so it has no
    // deadline and no sessions to consider — and if a hand-edited save gives it
    // some anyway, the rule is what the user set here and it wins rather than
    // the item appearing twice on its own day.
    if let Some(rule) = recurrence {
        if rule.falls_on(day) {
            placements.push(DayPlacement {
                session: None,
                placement: Placement::Block {
                    start: rule.start_minutes.clamp(0, DAY_MINUTES - 1),
                    minutes: rule.minutes.max(MIN_BLOCK_MINUTES),
                },
                continued: false,
                continues: false,
            });
        }
        return placements;
    }

    if is_event {
        if let Some(at) = deadline.and_then(|deadline| minutes_into_day(deadline, day)) {
            let tail = deadline.zip(duration_minutes).and_then(|(d, m)| event_tail(d, m));
            let placement = match duration_minutes {
                Some(minutes) => {
                    // An event that ends after midnight is cut at 24:00 here and
                    // goes on in the next day's piece.
                    let minutes = minutes.max(MIN_BLOCK_MINUTES);
                    let minutes = if tail.is_some() { (DAY_MINUTES - at) as u32 } else { minutes };
                    Placement::Block { start: at, minutes: minutes.max(MIN_BLOCK_MINUTES) }
                }
                None => Placement::Marker { at, due: false },
            };
            placements.push(DayPlacement {
                session: None,
                placement,
                continued: false,
                continues: tail.is_some(),
            });
        } else if let Some((_, end)) = deadline
            .zip(duration_minutes)
            .and_then(|(d, m)| event_tail(d, m))
            .filter(|(tail_day, _)| *tail_day == day)
        {
            placements.push(DayPlacement {
                session: None,
                placement: Placement::Block { start: 0, minutes: (end as u32).max(MIN_BLOCK_MINUTES) },
                continued: true,
                continues: false,
            });
        }
        return placements;
    }

    for (index, session) in sessions.iter().enumerate() {
        if let Some(start) = minutes_into_day(session.start, day) {
            placements.push(DayPlacement {
                session: Some(index),
                placement: Placement::Block {
                    start,
                    minutes: session.minutes.max(MIN_BLOCK_MINUTES),
                },
                continued: false,
                continues: false,
            });
        }
    }

    if let Some(due) = deadline.and_then(|deadline| minutes_into_day(deadline, day)) {
        placements.push(DayPlacement {
            session: None,
            placement: Placement::Marker { at: due, due: true },
            continued: false,
            continues: false,
        });
    }

    placements
}

/// Where an event that begins at `start` and runs `minutes` goes on after
/// midnight: the day it ends on and its end in minutes into that day, or `None`
/// when it ends by midnight. The end is the start plus the length in local
/// time, so a daylight-saving change in between is counted as the clock shows
/// it. An end exactly at midnight leaves nothing for the next day.
fn event_tail(start: DateTime<Local>, minutes: u32) -> Option<(NaiveDate, i32)> {
    let end = start + Duration::minutes(minutes.max(MIN_BLOCK_MINUTES) as i64);
    let end_minutes = end.hour() as i32 * 60 + end.minute() as i32;
    (end.date_naive() > start.date_naive() && end_minutes > 0).then(|| (end.date_naive(), end_minutes))
}

/// Whether `item` puts anything at all on `day`'s timeline.
///
/// The same question `placements_for` answers in detail, without building the
/// list — used to decide whether a tray card has a block to host its title
/// editor or has to host it itself.
pub fn appears_on(item: &Active, day: NaiveDate) -> bool {
    if let Some(rule) = item.recurrence {
        return rule.falls_on(day);
    }
    if item.is_event {
        return item.deadline.is_some_and(|at| at.date_naive() == day)
            || item
                .deadline
                .zip(item.duration_minutes)
                .and_then(|(at, minutes)| event_tail(at, minutes))
                .is_some_and(|(tail_day, _)| tail_day == day);
    }
    item.sessions.iter().any(|session| session.start.date_naive() == day)
        || item.deadline.is_some_and(|at| at.date_naive() == day)
}

/// Vertical geometry of the timeline: where midnight sits and how tall an hour
/// is. Kept as data so the mapping is testable without a `Ui`.
#[derive(Debug, Clone, Copy)]
pub struct TimelineGeometry {
    /// Screen y of 00:00.
    pub top: f32,
    /// Pixels per hour.
    pub hour_height: f32,
}

impl TimelineGeometry {
    pub fn new(top: f32, hour_height: f32) -> Self {
        Self { top, hour_height: hour_height.max(1.0) }
    }

    /// Screen y for a number of minutes past midnight.
    pub fn y_for(&self, minutes: f32) -> f32 {
        self.top + minutes / 60.0 * self.hour_height
    }

    /// Minutes past midnight for a screen y. Not clamped — callers that need a
    /// legal time run the result through `snap` or `clamp_block`.
    pub fn minutes_at(&self, y: f32) -> f32 {
        (y - self.top) / self.hour_height * 60.0
    }

    /// Full height of a 24-hour timeline.
    pub fn full_height(&self) -> f32 {
        self.hour_height * 24.0
    }
}

/// Round to the nearest snap step and clamp into the day.
pub fn snap(minutes: f32) -> i32 {
    let step = SNAP_MINUTES as f32;
    // Clamped while still a float: `Create` and `MoveBlock` pass a client's
    // `minutes` and `start` through here unchecked, and rounding four billion
    // to an `i32` before multiplying by the step overflowed. NaN falls through
    // the clamp and lands on zero.
    let steps = (minutes / step).round().clamp(0.0, (DAY_MINUTES / SNAP_MINUTES) as f32);
    steps as i32 * SNAP_MINUTES
}

/// Snap and clamp a `(start, length)` pair so the block is at least
/// `MIN_BLOCK_MINUTES` long and lies wholly inside the day. Used by tray drops
/// and move alike, so both agree on what a legal block is. Resizing a block's
/// length in place uses `clamp_length` instead, because lengthening never moves
/// a start (the owner, v2.0.1).
pub fn clamp_block(start: f32, minutes: f32) -> (i32, u32) {
    let length = snap(minutes.max(MIN_BLOCK_MINUTES as f32)).max(MIN_BLOCK_MINUTES as i32);
    // Never let a block run past midnight: pull the start back instead of
    // silently shortening what the user dragged.
    let start = snap(start).clamp(0, DAY_MINUTES - length);
    (start, length as u32)
}

/// Snap and clamp a `(start, length)` pair for a block that is being made
/// longer in place: the start stays where it is and the length is capped so the
/// block ends at midnight at the latest. Lengthening never moves a start, so
/// the length gives way (the owner, v2.0.1). Tasks and routines end by
/// midnight; an event may run past it and uses `event_span`. The start is only kept inside the last legal slot,
/// `DAY_MINUTES - MIN_BLOCK_MINUTES`, so even a start past it leaves room for
/// a minimum block. Moves keep `clamp_block`, which stops a dragged block at
/// the day's end where the user can see it happen.
pub fn clamp_length(start: f32, minutes: f32) -> (i32, u32) {
    let start = snap(start).clamp(0, DAY_MINUTES - MIN_BLOCK_MINUTES as i32);
    let length = snap(minutes.max(MIN_BLOCK_MINUTES as f32))
        .clamp(MIN_BLOCK_MINUTES as i32, DAY_MINUTES - start);
    (start, length as u32)
}

/// Snap and clamp an event's `(start, length)`: the start is kept within the
/// day's last legal slot (`0..=DAY_MINUTES - MIN_BLOCK_MINUTES`) and the length
/// within `MIN_BLOCK_MINUTES..=DAY_MINUTES`, with no cap at midnight: an event
/// may run past it into the next day (the owner, v2.0.1). Tasks and routines
/// keep `clamp_block` and `clamp_length`.
pub fn event_span(start: f32, minutes: f32) -> (i32, u32) {
    let start = snap(start).clamp(0, DAY_MINUTES - MIN_BLOCK_MINUTES as i32);
    let length = snap(minutes.max(MIN_BLOCK_MINUTES as f32))
        .clamp(MIN_BLOCK_MINUTES as i32, DAY_MINUTES);
    (start, length as u32)
}

/// The length that makes an event starting at `start` (minutes into the day)
/// end at `end` (minutes into the day it ends on): an end after the start is the
/// same day, an end at or before it is the next day, and the same time again is
/// a whole day. Never more than a day.
pub fn length_to_end(start: i32, end: i32) -> u32 {
    let (start, end) = (start.clamp(0, DAY_MINUTES), end.clamp(0, DAY_MINUTES));
    let length = if end > start { end - start } else { end + DAY_MINUTES - start };
    (length.max(0) as u32).clamp(MIN_BLOCK_MINUTES, DAY_MINUTES as u32)
}

/// An event's span as text, `22:00–02:00`: the end is shown as a time of day,
/// so a span that crosses midnight reads the way a clock does.
pub fn format_span(start: i32, minutes: u32) -> String {
    let end = start + minutes as i32;
    let end = if end > DAY_MINUTES { end - DAY_MINUTES } else { end };
    format!("{}–{}", format_minutes(start), format_minutes(end))
}

/// An event's end for the footer's "Ends" field: the time of day, then
/// "next day" when it falls after midnight (`02:00 next day`).
pub fn end_label(start: i32, minutes: u32) -> String {
    let end = start + minutes as i32;
    if end > DAY_MINUTES {
        format!("{} next day", format_minutes(end - DAY_MINUTES))
    } else {
        format_minutes(end)
    }
}

/// Build a `(start, length)` from the two ends of a drag, in either direction.
pub fn block_from_drag(anchor_minutes: f32, cursor_minutes: f32) -> (i32, u32) {
    let (from, to) = if cursor_minutes < anchor_minutes {
        (cursor_minutes, anchor_minutes)
    } else {
        (anchor_minutes, cursor_minutes)
    };
    // A range dragged past midnight keeps the start the user pressed on and is
    // cut at midnight, rather than sliding back (the owner, v2.0.1).
    clamp_length(from, to - from)
}

/// Turn minutes-past-midnight on `day` back into a local timestamp.
///
/// Returns `None` only for a time that does not exist locally — the hour a
/// spring-forward DST jump skips. Callers nudge past it rather than fail: see
/// `resolve_on_day`.
fn local_at(day: NaiveDate, minutes: i32) -> Option<DateTime<Local>> {
    let time = day.and_hms_opt(
        (minutes / 60).clamp(0, 23) as u32,
        (minutes % 60) as u32,
        0,
    )?;
    Local.from_local_datetime(&time).earliest()
}

/// Local timestamp for `minutes` past midnight on `day`, stepping over a DST
/// gap the way `utilities::parse_time_input` does so planning on a
/// spring-forward morning doesn't silently fail.
pub fn resolve_on_day(day: NaiveDate, minutes: i32) -> Option<DateTime<Local>> {
    let minutes = minutes.clamp(0, DAY_MINUTES - 1);
    local_at(day, minutes).or_else(|| local_at(day, (minutes + 60).min(DAY_MINUTES - 1)))
}

/// Format minutes past midnight as `HH:MM`.
pub fn format_minutes(minutes: i32) -> String {
    let minutes = minutes.clamp(0, DAY_MINUTES);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Format a length as `1h 30m` / `45m` / `2h`.
pub fn format_duration(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

/// A pointer gesture in progress on the timeline.
///
/// The gesture lives here, next to the maths that interprets it, so the mapping
/// from "where the pointer is" to "where the block lands" can be tested without
/// a window. `ui.rs` only decides *which* gesture a press begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drag {
    /// Pulling a new block out of empty timeline. `anchor` is the minute the
    /// press landed on; the block spans from there to the pointer, in either
    /// direction.
    Create { anchor: i32 },
    /// Moving a block: session `session` of task `id`, or an event's block when
    /// `session` is `None`. `grab_offset` is how far into the block the press
    /// landed, so it doesn't jump to centre itself under the pointer.
    Move { id: u64, session: Option<usize>, grab_offset: i32, minutes: u32 },
    /// Dragging a block's bottom edge; `start` is held fixed. Same addressing
    /// as [`Drag::Move`].
    Resize { id: u64, session: Option<usize>, start: i32 },
    /// Dragging a card out of the tray. On release this *adds* a session — the
    /// task may already have others. Nothing is committed until release.
    FromBacklog { id: u64 },
}

impl Drag {
    /// The existing block this gesture is moving or resizing, if it is one —
    /// `(task id, session index)`. `Create` and `FromBacklog` make a *new*
    /// block, so they address nothing yet.
    pub fn target(&self) -> Option<(u64, Option<usize>)> {
        match *self {
            Self::Move { id, session, .. } | Self::Resize { id, session, .. } => {
                Some((id, session))
            }
            Self::Create { .. } | Self::FromBacklog { .. } => None,
        }
    }
}

/// Where `drag` currently puts its block, as `(start, minutes)`. Which block
/// that is, the drag itself says (`Drag::target`, or a new pending block).
///
/// `default_minutes` is the length to use for a tray card being dropped — the
/// caller resolves it from the item, since the gesture itself doesn't carry
/// one. Both the live preview and the commit-on-release go through this, so
/// what the user sees while dragging is exactly what gets saved.
pub fn preview(drag: &Drag, minutes_at_pointer: f32, default_minutes: u32) -> (i32, u32) {
    match *drag {
        Drag::Create { anchor } => block_from_drag(anchor as f32, minutes_at_pointer),
        Drag::Move { grab_offset, minutes, .. } => {
            clamp_block(minutes_at_pointer - grab_offset as f32, minutes as f32)
        }
        Drag::Resize { start, .. } => {
            clamp_length(start as f32, minutes_at_pointer - start as f32)
        }
        Drag::FromBacklog { .. } => clamp_block(minutes_at_pointer, default_minutes as f32),
    }
}

/// Column assignment for one laid-out placement: which lane it draws in, and how
/// many lanes its cluster of overlapping neighbours needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lane {
    pub column: usize,
    pub columns: usize,
}

/// Lay overlapping placements out side by side.
///
/// Placements are grouped into *clusters* — runs that transitively overlap — and
/// within a cluster each is given the first column free at its start time. Every
/// member of a cluster reports the same `columns`, so they divide the timeline's
/// width evenly and line up, the way a week view does.
///
/// The returned vector is parallel to `placements`; input order is preserved so
/// the caller can zip it back against its own items.
pub fn lay_out(placements: &[Placement]) -> Vec<Lane> {
    let mut order: Vec<usize> = (0..placements.len()).collect();
    // Earliest first; longer first on a tie, so the big block takes column 0 and
    // the short ones stack to its right.
    order.sort_by_key(|&i| (placements[i].start(), -(placements[i].end())));

    let mut lanes = vec![Lane { column: 0, columns: 1 }; placements.len()];

    // One cluster at a time: `column_ends[c]` is when column `c` last became
    // free, and `cluster` collects the indices to backfill `columns` into.
    let mut column_ends: Vec<i32> = Vec::new();
    let mut cluster: Vec<usize> = Vec::new();
    let mut cluster_end = i32::MIN;

    for &i in &order {
        let placement = placements[i];

        // A placement starting at or after every active column's end begins a
        // new cluster: nothing before it can share its rows.
        if placement.start() >= cluster_end && !cluster.is_empty() {
            let columns = column_ends.len().max(1);
            for &member in &cluster {
                lanes[member].columns = columns;
            }
            cluster.clear();
            column_ends.clear();
        }

        let column = column_ends
            .iter()
            .position(|&end| end <= placement.start())
            .unwrap_or_else(|| {
                column_ends.push(i32::MIN);
                column_ends.len() - 1
            });
        column_ends[column] = placement.end();

        lanes[i].column = column;
        cluster.push(i);
        cluster_end = cluster_end.max(placement.end());
    }

    let columns = column_ends.len().max(1);
    for &member in &cluster {
        lanes[member].columns = columns;
    }

    lanes
}

/// What the planner header reports about a day.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DaySummary {
    /// Total minutes covered by blocks, counting overlapping time once.
    pub planned_minutes: i32,
    /// How many blocks are on the day.
    pub blocks: usize,
    /// How many due markers are on the day.
    pub due: usize,
}

/// Summarize a day's placements. Overlapping blocks are unioned rather than
/// summed, so a double-booked hour is reported as one hour of the day spent, not
/// two — "how much of my day is committed" is the useful number.
pub fn summarize(placements: &[Placement]) -> DaySummary {
    let mut spans: Vec<(i32, i32)> = placements
        .iter()
        .filter_map(|p| match *p {
            Placement::Block { start, minutes } => Some((start, start + minutes as i32)),
            Placement::Marker { .. } => None,
        })
        .collect();
    spans.sort_unstable();

    let mut planned_minutes = 0;
    let mut merged: Option<(i32, i32)> = None;
    for (start, end) in spans {
        match merged {
            Some((_, current_end)) if start <= current_end => {
                merged = merged.map(|(s, e)| (s, e.max(end)));
            }
            Some((s, e)) => {
                planned_minutes += e - s;
                merged = Some((start, end));
            }
            None => merged = Some((start, end)),
        }
    }
    if let Some((s, e)) = merged {
        planned_minutes += e - s;
    }

    DaySummary {
        planned_minutes,
        blocks: placements
            .iter()
            .filter(|p| matches!(p, Placement::Block { .. }))
            .count(),
        due: placements
            .iter()
            .filter(|p| matches!(p, Placement::Marker { due: true, .. }))
            .count(),
    }
}

/// The masthead's line for a day — `2h 30m planned · 3 blocks · 1 due · 9h
/// routine · 2h done` — each part only when it has something to say.
///
/// Routines are counted apart from planned work (§18.2): folding nine hours
/// of sleep and meals into "planned" would make every day read as full, and
/// leaving them out makes a day with four free hours claim thirteen. Finished
/// work is counted apart from both, or a finished day would look like a day
/// with everything still ahead of it. One function, because the desktop and
/// the phone both say this and must say it the same way.
pub fn summary_text(planned: DaySummary, routine: DaySummary, done: DaySummary) -> String {
    if planned.blocks == 0 && planned.due == 0 && done.blocks == 0 && routine.blocks == 0 {
        return "nothing on this day".to_string();
    }
    let mut parts = Vec::new();
    if planned.blocks > 0 || (done.blocks == 0 && routine.blocks == 0) {
        parts.push(format!("{} planned", format_duration(planned.planned_minutes.max(0) as u32)));
    }
    if planned.blocks > 0 {
        parts.push(format!("{} block{}", planned.blocks, if planned.blocks == 1 { "" } else { "s" }));
    }
    if planned.due > 0 {
        parts.push(format!("{} due", planned.due));
    }
    if routine.blocks > 0 {
        parts.push(format!("{} routine", format_duration(routine.planned_minutes.max(0) as u32)));
    }
    if done.blocks > 0 {
        parts.push(format!("{} done", format_duration(done.planned_minutes.max(0) as u32)));
    }
    parts.join(" · ")
}

/// Minutes past midnight for "right now", or `None` when `day` isn't today —
/// the caller draws the now-line only when there is one to draw.
pub fn now_marker(day: NaiveDate, now: DateTime<Local>) -> Option<i32> {
    minutes_into_day(now, day)
}

/// How long a block dropped from the tray should run: the task's *unplanned
/// remainder* when it has an estimate, else the default.
///
/// This is what makes an estimate worth setting, twice over. "Physics homework
/// takes two hours" lands a two-hour block rather than a default half-hour to
/// be stretched by hand — and once an hour of it is booked, the next drop
/// lands the remaining hour, so planning a task across days is just dragging
/// the same card until it runs out.
pub fn drop_length_for(item: &Active) -> u32 {
    item.remaining_minutes()
        .filter(|left| *left > 0)
        .unwrap_or(DEFAULT_BLOCK_MINUTES)
        .max(MIN_BLOCK_MINUTES)
}

/// The lengths the duration picker offers. Quarter-hours while the numbers are
/// small, then coarser: nobody plans a five-hour block to the nearest fifteen
/// minutes, and a list you have to scroll is worse than one that rounds.
const DURATION_CHOICES: [u32; 14] = [
    15, 30, 45, 60, 90, 120, 150, 180, 240, 300, 360, 420, 480, 600,
];

/// Durations to offer for an item currently `minutes` long.
///
/// `current` is folded into the list so a length dragged out by hand — 1h 05m,
/// say — is still shown as the selection rather than silently reading as the
/// nearest preset, and picking something else and coming back doesn't quietly
/// round it.
pub fn duration_options(current: Option<u32>) -> Vec<u32> {
    let mut options: Vec<u32> = DURATION_CHOICES.to_vec();
    if let Some(current) = current {
        let current = current.max(MIN_BLOCK_MINUTES);
        if !options.contains(&current) {
            options.push(current);
            options.sort_unstable();
        }
    }
    options
}

/// Durations to offer for a routine that begins at `start`, whose length sets a
/// block at a time of day. Only the lengths that end by midnight are offered,
/// because lengthening never moves the start and a routine may not cross
/// midnight (the owner, v2.0.1). An event may, and is offered every length
/// (`duration_options`). `current` is folded in as
/// in `duration_options`, so a length already past what fits still shows as the
/// selection. A task's estimate is not a block and keeps `duration_options`.
pub fn block_duration_options(current: Option<u32>, start: i32) -> Vec<u32> {
    let room = (DAY_MINUTES - start.clamp(0, DAY_MINUTES)).max(0) as u32;
    let mut options: Vec<u32> = DURATION_CHOICES.iter().copied().filter(|m| *m <= room).collect();
    if let Some(current) = current {
        let current = current.max(MIN_BLOCK_MINUTES);
        if !options.contains(&current) {
            options.push(current);
            options.sort_unstable();
        }
    }
    options
}

/// Which tray section an unplanned task belongs to on the day being planned.
///
/// This is the seam where the old day popup's question ("what is on this day?")
/// turns into the planner's ("when will I do it?"). A task owed today with no
/// time set aside for it is the single most useful thing a day planner can point
/// at, so it gets its own group at the top of the tray rather than being ranked
/// in amongst everything else by score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BacklogGroup {
    /// Owed on or before the day being planned — wants a slot on it.
    Due,
    /// Owed later, or not owed at all.
    Later,
}

/// Group an unplanned task by its deadline relative to `day`.
///
/// "On or before" rather than "on": something that was due on Wednesday and is
/// still unplanned belongs at the top of Friday's tray too. Planning is about
/// what still needs doing, not about which day the deadline happened to fall on.
pub fn backlog_group(deadline: Option<DateTime<Local>>, day: NaiveDate) -> BacklogGroup {
    match deadline {
        Some(deadline) if deadline.date_naive() <= day => BacklogGroup::Due,
        _ => BacklogGroup::Later,
    }
}

/// A human "in 2h 10m" / "3d" hint for a task's deadline, used on backlog cards
/// so the tray conveys urgency without opening anything.
pub fn relative_due(deadline: DateTime<Local>, now: DateTime<Local>) -> String {
    let delta: Duration = deadline - now;
    if delta.num_minutes() < 0 {
        return "overdue".to_string();
    }
    let days = delta.num_days();
    if days >= 1 {
        return format!("{days}d");
    }
    let hours = delta.num_hours();
    if hours >= 1 {
        format!("{hours}h")
    } else {
        format!("{}m", delta.num_minutes().max(0))
    }
}

/* ─────────────────────────────── Reflow ───────────────────────────────
 *
 * The first move of `DOCUMENTATION.md` §20.3. A plan made of clock times is
 * over-specified: dropping a block at 14:00 asserts both "an hour on this
 * today" (usually known) and "that hour is 14:00" (almost never known), and it
 * is the second claim that breaks and takes everything below it with it. Until
 * sessions can float (§20.3, move 2), the cheap answer is a button: when work
 * is booked before the now-line and not ticked off, say how far behind the day
 * is, and offer to slide what is left down past now — in order, around the
 * things that are genuinely fixed.
 */

/// One work block reflow may move. `key` is whatever the caller needs to find
/// the block again — `(task id, session index)` in practice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flowable<K> {
    pub key: K,
    pub start: i32,
    pub minutes: u32,
}

/// Round up to the snap grid, inside the day.
fn snap_up(minutes: i32) -> i32 {
    let step = SNAP_MINUTES;
    ((minutes + step - 1).div_euclid(step) * step).clamp(0, DAY_MINUTES)
}

/// Minutes of booked work already gone by: the part of each block that lies
/// before `now`. This is the masthead's "1h 20m behind" — it answers "how much
/// of what I planned is behind me and not ticked off" — and is zero while
/// everything is still ahead. Pass only work blocks: eight hours of sleep that
/// have passed are not eight hours behind.
///
/// Overlapping time counts once, as `summarize` counts it: two blocks over
/// the same hour are one hour behind, and the figure never exceeds the
/// "planned" figure it sits beside.
pub fn behind_minutes(blocks: &[Placement], now: i32) -> i32 {
    let clipped: Vec<Placement> = blocks
        .iter()
        .filter_map(|placement| match *placement {
            Placement::Block { start, minutes } => {
                let end = now.min(start + minutes as i32);
                (end > start).then_some(Placement::Block { start, minutes: (end - start) as u32 })
            }
            Placement::Marker { .. } => None,
        })
        .collect();
    summarize(&clipped).planned_minutes
}

/// Slide the day's work down past `now`, keeping its order, around `anchors`
/// — the `(start, end)` spans that are genuinely fixed: events and routines.
///
/// Returns a new start for every block, in the order the blocks were given;
/// the caller applies the ones that changed. Blocks keep their length and
/// their **order**: this is a slide, not a re-plan — the report you meant to
/// write first is still first, it just starts now. A block still ahead stays
/// where it was put unless one landing in front of it pushes it on, which is
/// the "my schedule exploded" the button exists for; nothing is ever pulled
/// *earlier*, so on a day with nothing behind, nothing moves.
///
/// Nothing is dropped. A day that runs out of room has its last blocks clamped
/// inside it and left overlapping, which is what an over-booked day should
/// look like (§20.4) rather than something to hide.
pub fn reflow<K: Copy>(blocks: &[Flowable<K>], anchors: &[(i32, i32)], now: i32) -> Vec<(K, i32)> {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|&index| blocks[index].start);

    let mut anchors: Vec<(i32, i32)> = anchors.iter().copied().filter(|(start, end)| end > start).collect();
    anchors.sort_unstable();

    let mut placed: Vec<Option<(K, i32)>> = vec![None; blocks.len()];
    let mut cursor = snap_up(now);
    for &index in &order {
        let length = blocks[index].minutes.max(MIN_BLOCK_MINUTES) as i32;
        // Behind now, or behind the block before it: moved to the cursor.
        // Ahead of both: left where it is.
        let mut start = cursor.max(blocks[index].start);
        // Anchors are sorted by start and `start` only ever grows, so one pass
        // steps past every anchor the block would land in — including one
        // that begins inside the anchor just stepped past.
        for &(anchor_start, anchor_end) in &anchors {
            if start < anchor_end && anchor_start < start + length {
                start = snap_up(anchor_end);
            }
        }
        let start = start.min(DAY_MINUTES - length).max(0);
        placed[index] = Some((blocks[index].key, start));
        cursor = start + length;
    }
    placed.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::Session;
    use chrono::TimeZone;

    fn at(y: i32, m: u32, d: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, m, d, hour, minute, 0).unwrap()
    }

    fn block(start: i32, minutes: u32) -> Placement {
        Placement::Block { start, minutes }
    }

    fn flowable(key: u32, start: i32, minutes: u32) -> Flowable<u32> {
        Flowable { key, start, minutes }
    }

    #[test]
    fn behind_counts_only_the_part_of_a_block_that_has_passed() {
        let blocks = [block(540, 60), block(840, 60), Placement::Marker { at: 600, due: true }];
        assert_eq!(behind_minutes(&blocks, 500), 0);
        assert_eq!(behind_minutes(&blocks, 570), 30);
        assert_eq!(behind_minutes(&blocks, 600), 60);
        assert_eq!(behind_minutes(&blocks, 900), 120);
        assert_eq!(behind_minutes(&[], 900), 0);
        // Overlapping blocks count once, like the planned figure they sit beside.
        assert_eq!(behind_minutes(&[block(540, 60), block(540, 60), block(570, 60)], 720), 90);
    }

    #[test]
    fn summary_text_says_only_what_there_is() {
        let none = DaySummary::default();
        assert_eq!(summary_text(none, none, none), "nothing on this day");
        let planned = DaySummary { planned_minutes: 150, blocks: 3, due: 1 };
        let routine = DaySummary { planned_minutes: 540, blocks: 2, due: 0 };
        let done = DaySummary { planned_minutes: 60, blocks: 1, due: 0 };
        assert_eq!(summary_text(planned, routine, done), "2h 30m planned · 3 blocks · 1 due · 9h routine · 1h done");
        // A day with only routines on it does not claim "0m planned".
        assert_eq!(summary_text(none, routine, none), "9h routine");
        // But a day with a due date and nothing planned says so.
        let due_only = DaySummary { planned_minutes: 0, blocks: 0, due: 2 };
        assert_eq!(summary_text(due_only, none, none), "0m planned · 2 due");
        let one = DaySummary { planned_minutes: 30, blocks: 1, due: 0 };
        assert_eq!(summary_text(one, none, none), "30m planned · 1 block");
    }

    #[test]
    fn reflow_slides_work_past_now_in_order_and_around_anchors() {
        // A and B are behind at 10:20; C is still ahead but gets pushed on by
        // them. The dentist at 12:00–13:00 is an anchor nothing may land in.
        let blocks = [flowable(1, 540, 60), flowable(2, 600, 30), flowable(3, 900, 60)];
        let moved = reflow(&blocks, &[(720, 780)], 620);
        // Now rounds up to the grid (10:30); A starts there, B follows; C at
        // 15:00 is ahead of both and stays exactly where it was put.
        assert_eq!(moved, vec![(1, 630), (2, 690), (3, 900)]);
        // A now that is already on the grid is used as it is.
        let moved = reflow(&blocks, &[(720, 780)], 615);
        assert_eq!(moved, vec![(1, 615), (2, 675), (3, 900)]);
        // Pushed on when the ones in front reach it: B grows to two hours, so
        // it ends at 12:30 inside the dentist... and C moves to after it.
        let long = [flowable(1, 540, 60), flowable(2, 600, 120), flowable(3, 780, 60)];
        assert_eq!(reflow(&long, &[(720, 780)], 620), vec![(1, 630), (2, 780), (3, 900)]);
    }

    #[test]
    fn reflow_moves_nothing_when_nothing_is_behind() {
        // The R key is safe to press on reflex: a day still ahead is left alone.
        let blocks = [flowable(1, 840, 60), flowable(2, 960, 30)];
        assert_eq!(reflow(&blocks, &[(720, 780)], 600), vec![(1, 840), (2, 960)]);
        assert_eq!(reflow(&blocks, &[], 0), vec![(1, 840), (2, 960)]);
    }

    #[test]
    fn reflow_keeps_input_order_in_its_answer_and_steps_over_stacked_anchors() {
        // Given out of time order; answered in the order given.
        let blocks = [flowable(9, 700, 60), flowable(4, 500, 60)];
        // Two overlapping anchors: stepping past the first lands in the
        // second. The second ends off the grid (13:20), so the block that
        // follows it lands on the next grid step (13:30), not at 13:20.
        let moved = reflow(&blocks, &[(600, 720), (700, 800)], 600);
        assert_eq!(moved, vec![(9, 870), (4, 810)]);
    }

    #[test]
    fn reflow_clamps_at_the_end_of_the_day_rather_than_dropping_anything() {
        let blocks = [flowable(1, 1380, 60), flowable(2, 1400, 60)];
        let moved = reflow(&blocks, &[], 1400);
        // Both end up in the last hour, overlapping — an over-booked day looks
        // over-booked.
        assert_eq!(moved, vec![(1, 1380), (2, 1380)]);
    }

    #[test]
    fn reflow_ignores_empty_anchors_and_respects_the_minimum_length() {
        let blocks = [flowable(1, 60, 5)];
        let moved = reflow(&blocks, &[(100, 100)], 90);
        assert_eq!(moved, vec![(1, 90)]);
        assert_eq!(snap_up(0), 0);
        assert_eq!(snap_up(1), 15);
        assert_eq!(snap_up(DAY_MINUTES + 30), DAY_MINUTES);
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 8, 14).unwrap()
    }

    /// A task with `sessions` planned blocks, a `deadline`, and an estimate.
    fn task(sessions: Vec<Session>, deadline: Option<DateTime<Local>>, minutes: Option<u32>) -> Active {
        Active {
            id: 1,
            importance: Some(2),
            time_importance: None,
            name: "t".into(),
            created: at(2026, 8, 1, 9, 0),
            deadline,
            is_event: false,
            sessions,
            planned_start: None,
            duration_minutes: minutes,
            recurrence: None,
        }
    }

    fn session(start: DateTime<Local>, minutes: u32) -> Session {
        Session { start, minutes }
    }

    fn event(deadline: DateTime<Local>, minutes: Option<u32>) -> Active {
        Active {
            id: 2,
            importance: None,
            time_importance: None,
            name: "e".into(),
            created: at(2026, 8, 1, 9, 0),
            deadline: Some(deadline),
            is_event: true,
            sessions: Vec::new(),
            planned_start: None,
            duration_minutes: minutes,
            recurrence: None,
        }
    }

    fn routine(days: u8, start_minutes: i32, minutes: u32) -> Active {
        Active {
            recurrence: Some(Recurrence { days, anchor: day(), start_minutes, minutes }),
            ..task(Vec::new(), None, None)
        }
    }

    #[test]
    fn a_routine_places_a_block_on_every_day_its_rule_names() {
        // `day()` is Friday 14 Aug 2026.
        let friday = day();
        let saturday = friday.succ_opt().unwrap();
        let sleep = routine(crate::tasks::EVERY_DAY, 23 * 60, 8 * 60);

        for on in [friday, saturday] {
            let placed = placements_for(&sleep, on);
            assert_eq!(placed.len(), 1, "one block a day, generated from the rule");
            assert_eq!(
                placed[0].placement,
                Placement::Block { start: 23 * 60, minutes: 8 * 60 }
            );
            // Not a session: there is nothing stored to address, so a gesture
            // aims at the rule itself.
            assert_eq!(placed[0].session, None);
            assert!(appears_on(&sleep, on));
        }

        let weekdays_only = routine(0b0001_1111, 8 * 60, 30);
        assert!(placements_for(&weekdays_only, friday).len() == 1);
        assert!(placements_for(&weekdays_only, saturday).is_empty());
        assert!(!appears_on(&weekdays_only, saturday));
    }

    #[test]
    fn a_routine_ignores_a_deadline_and_sessions_it_should_not_have() {
        // Not a shape the UI makes, but a hand-edited save can. The rule is
        // what the user set here, so it answers alone rather than the item
        // showing up twice on the day it was hand-given.
        let confused = Active {
            recurrence: Some(Recurrence { days: crate::tasks::EVERY_DAY, anchor: day(), start_minutes: 60, minutes: 30 }),
            deadline: Some(at(2026, 8, 14, 9, 0)),
            sessions: vec![session(at(2026, 8, 14, 15, 0), 60)],
            ..task(Vec::new(), None, None)
        };
        let placed = placements_for(&confused, day());
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].placement, Placement::Block { start: 60, minutes: 30 });
    }

    #[test]
    fn a_routine_block_is_never_shorter_than_a_block_can_be() {
        let sliver = routine(crate::tasks::EVERY_DAY, 0, 1);
        assert_eq!(
            placements_for(&sliver, day())[0].placement,
            Placement::Block { start: 0, minutes: MIN_BLOCK_MINUTES }
        );
    }

    #[test]
    fn geometry_round_trips_minutes_through_pixels() {
        let geom = TimelineGeometry::new(100.0, 60.0);
        assert_eq!(geom.y_for(0.0), 100.0);
        assert_eq!(geom.y_for(60.0), 160.0);
        assert_eq!(geom.minutes_at(160.0), 60.0);
        // Round-trip at an arbitrary point.
        let minutes = geom.minutes_at(geom.y_for(487.0));
        assert!((minutes - 487.0).abs() < 0.001, "got {minutes}");
        assert_eq!(geom.full_height(), 1440.0);
    }

    #[test]
    fn snap_rounds_to_the_quarter_hour_and_stays_in_the_day() {
        assert_eq!(snap(0.0), 0);
        assert_eq!(snap(7.0), 0);
        assert_eq!(snap(8.0), 15);
        assert_eq!(snap(22.0), 15);
        assert_eq!(snap(23.0), 30);
        // Out-of-range drags clamp rather than producing an impossible time.
        assert_eq!(snap(-500.0), 0);
        assert_eq!(snap(5000.0), DAY_MINUTES);
    }

    #[test]
    fn snap_survives_a_length_no_clock_could_hold() {
        // `Create` and `MoveBlock` hand a client's `minutes` (any `u32`) and
        // `start` (any `i32`) to `clamp_block` as floats without looking, so
        // this is the one place they are made sane. The old snap rounded the
        // float to an `i32` and only then multiplied by the step, which
        // overflowed at either extreme: a panic in a debug build, wrapped
        // nonsense in release.
        assert_eq!(snap(u32::MAX as f32), DAY_MINUTES);
        assert_eq!(snap(i32::MIN as f32), 0);
        assert_eq!(snap(f32::INFINITY), DAY_MINUTES);
        assert_eq!(snap(f32::NEG_INFINITY), 0);
        assert_eq!(snap(f32::NAN), 0);
        // Together they make a whole-day block at midnight, not a crash.
        assert_eq!(clamp_block(i32::MIN as f32, u32::MAX as f32), (0, DAY_MINUTES as u32));
    }

    #[test]
    fn clamp_block_enforces_a_minimum_and_keeps_blocks_inside_the_day() {
        // A too-short drag becomes the minimum length.
        assert_eq!(clamp_block(600.0, 1.0), (600, MIN_BLOCK_MINUTES));
        // A normal drag snaps both ends independently, each to its nearest step:
        // 604 -> 600 (4 below vs 11 above), 52 -> 45 (7 vs 8).
        assert_eq!(clamp_block(604.0, 52.0), (600, 45));
        // And rounds up when that is nearer: 608 is 8 past 600 but only 7 short
        // of 615.
        assert_eq!(clamp_block(608.0, 52.0), (615, 45));
        // A block that would run past midnight is pulled back, not truncated.
        let (start, minutes) = clamp_block(1430.0, 120.0);
        assert_eq!(minutes, 120);
        assert_eq!(start, DAY_MINUTES - 120);
        assert!(start + minutes as i32 <= DAY_MINUTES);
    }

    #[test]
    fn clamp_length_keeps_the_start_and_caps_the_end_at_midnight() {
        // Lengthening never moves the start; the end stops at midnight.
        assert_eq!(clamp_length(1380.0, 120.0), (1380, 60));
        assert_eq!(clamp_length(1425.0, 15.0), (1425, 15));
        assert_eq!(clamp_length(600.0, 90.0), (600, 90));
        // A start past the last legal one is kept at 23:45, not pulled further.
        assert_eq!(clamp_length(1435.0, 15.0), (1425, 15));
        assert_eq!(clamp_length(5000.0, 120.0), (1425, 15));
        // The minimum length still holds.
        assert_eq!(clamp_length(600.0, 1.0), (600, MIN_BLOCK_MINUTES));
    }

    #[test]
    fn resize_drag_stops_at_midnight_without_moving_the_start() {
        let drag = Drag::Resize { id: 3, session: None, start: 1380 };
        assert_eq!(preview(&drag, (DAY_MINUTES + 300) as f32, 30), (1380, 60));
    }

    #[test]
    fn create_drag_past_midnight_keeps_the_start() {
        let drag = Drag::Create { anchor: 1380 };
        assert_eq!(preview(&drag, (DAY_MINUTES + 300) as f32, 30), (1380, 60));
    }

    #[test]
    fn block_duration_options_end_by_midnight() {
        // From 23:00 only lengths up to an hour fit.
        assert_eq!(block_duration_options(Some(30), 1380), vec![15, 30, 45, 60]);
        // From 10:00 nothing is dropped.
        assert_eq!(block_duration_options(Some(60), 600), duration_options(Some(60)));
        // A current length that no longer fits is still shown, as today.
        assert_eq!(block_duration_options(Some(120), 1380), vec![15, 30, 45, 60, 120]);
    }

    #[test]
    fn block_from_drag_works_in_both_directions() {
        let downward = block_from_drag(540.0, 630.0);
        let upward = block_from_drag(630.0, 540.0);
        assert_eq!(downward, (540, 90));
        assert_eq!(downward, upward, "dragging up should build the same block");
    }

    #[test]
    fn placements_distinguish_planned_work_from_a_due_date() {
        let planned_day = day();
        let due_day = NaiveDate::from_ymd_opt(2026, 8, 16).unwrap();

        // Worked on Friday 09:00 for an hour, due Sunday 17:00.
        let item = task(
            vec![session(at(2026, 8, 14, 9, 0), 60)],
            Some(at(2026, 8, 16, 17, 0)),
            Some(60),
        );

        assert_eq!(
            placements_for(&item, planned_day),
            vec![DayPlacement { session: Some(0), placement: Placement::Block { start: 9 * 60, minutes: 60 }, continued: false, continues: false }],
            "the planned day shows the work block"
        );
        assert_eq!(
            placements_for(&item, due_day),
            vec![DayPlacement { session: None, placement: Placement::Marker { at: 17 * 60, due: true }, continued: false, continues: false }],
            "the due day still shows the deadline"
        );
        assert_eq!(
            placements_for(&item, NaiveDate::from_ymd_opt(2026, 8, 15).unwrap()),
            vec![],
            "an unrelated day shows nothing"
        );
    }

    #[test]
    fn a_task_split_across_a_day_shows_every_session_and_its_deadline() {
        // Two sessions on the same day the task is due: 09:00–10:00,
        // 14:00–15:30, owed at 17:00. All three appear — the due marker is not
        // suppressed by the work blocks, because seeing the deadline next to
        // the work is the point of showing a day whole.
        let item = task(
            vec![
                session(at(2026, 8, 14, 9, 0), 60),
                session(at(2026, 8, 14, 14, 0), 90),
            ],
            Some(at(2026, 8, 14, 17, 0)),
            Some(150),
        );

        let placements = placements_for(&item, day());
        assert_eq!(placements.len(), 3, "{placements:?}");
        assert_eq!(placements[0].session, Some(0));
        assert_eq!(placements[1].session, Some(1));
        assert_eq!(placements[1].placement, Placement::Block { start: 14 * 60, minutes: 90 });
        assert_eq!(
            placements[2],
            DayPlacement { session: None, placement: Placement::Marker { at: 17 * 60, due: true }, continued: false, continues: false }
        );

        // A session on another day stays on that day.
        let elsewhere = NaiveDate::from_ymd_opt(2026, 8, 13).unwrap();
        assert_eq!(placements_for(&item, elsewhere), vec![]);
    }

    #[test]
    fn events_are_blocks_once_they_have_a_length() {
        let without = event(at(2026, 8, 14, 14, 30), None);
        assert_eq!(
            placements_for(&without, day()),
            vec![DayPlacement { session: None, placement: Placement::Marker { at: 14 * 60 + 30, due: false }, continued: false, continues: false }]
        );

        let with = event(at(2026, 8, 14, 14, 30), Some(45));
        assert_eq!(
            placements_for(&with, day()),
            vec![DayPlacement { session: None, placement: Placement::Block { start: 14 * 60 + 30, minutes: 45 }, continued: false, continues: false }]
        );
    }

    fn next_day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 8, 15).unwrap()
    }

    fn piece(start: i32, minutes: u32, continued: bool, continues: bool) -> DayPlacement {
        DayPlacement { session: None, placement: Placement::Block { start, minutes }, continued, continues }
    }

    #[test]
    fn an_event_past_midnight_has_a_piece_on_each_day() {
        // 22:00 for four hours: two hours here, marked as going on, and two
        // hours from 00:00 tomorrow, marked as the continuation.
        let item = event(at(2026, 8, 14, 22, 0), Some(240));
        assert_eq!(placements_for(&item, day()), vec![piece(22 * 60, 120, false, true)]);
        assert_eq!(placements_for(&item, next_day()), vec![piece(0, 120, true, false)]);
        assert_eq!(placements_for(&item, NaiveDate::from_ymd_opt(2026, 8, 16).unwrap()), vec![]);
        assert_eq!(placements_for(&item, NaiveDate::from_ymd_opt(2026, 8, 13).unwrap()), vec![]);
    }

    #[test]
    fn an_event_ending_exactly_at_midnight_has_no_next_day_piece() {
        let item = event(at(2026, 8, 14, 22, 0), Some(120));
        assert_eq!(placements_for(&item, day()), vec![piece(22 * 60, 120, false, false)]);
        assert_eq!(placements_for(&item, next_day()), vec![]);
        assert!(!appears_on(&item, next_day()));
    }

    #[test]
    fn a_day_long_event_from_23_45_fills_the_next_day_up_to_its_end() {
        let item = event(at(2026, 8, 14, 23, 45), Some(1440));
        assert_eq!(placements_for(&item, day()), vec![piece(1425, 15, false, true)]);
        assert_eq!(placements_for(&item, next_day()), vec![piece(0, 1425, true, false)]);
    }

    #[test]
    fn a_short_tail_is_drawn_at_least_a_minimum_block() {
        // Ends at 00:05 tomorrow: five minutes of it, drawn as fifteen.
        let item = event(at(2026, 8, 14, 23, 0), Some(65));
        assert_eq!(placements_for(&item, next_day()), vec![piece(0, MIN_BLOCK_MINUTES, true, false)]);
    }

    #[test]
    fn an_event_on_one_day_is_not_marked_either_way() {
        let item = event(at(2026, 8, 14, 9, 0), Some(60));
        assert_eq!(placements_for(&item, day()), vec![piece(540, 60, false, false)]);
    }

    #[test]
    fn appears_on_the_next_day_for_an_event_that_crosses_midnight() {
        let item = event(at(2026, 8, 14, 22, 0), Some(240));
        assert!(appears_on(&item, day()));
        assert!(appears_on(&item, next_day()));
        assert!(!appears_on(&item, NaiveDate::from_ymd_opt(2026, 8, 16).unwrap()));
    }

    #[test]
    fn event_span_keeps_the_start_and_the_length_with_no_midnight_cap() {
        assert_eq!(event_span(1380.0, 240.0), (1380, 240));
        assert_eq!(event_span(1425.0, 1440.0), (1425, 1440));
        // Snapped, and kept within the legal ranges.
        assert_eq!(event_span(604.0, 52.0), (600, 45));
        assert_eq!(event_span(1439.0, 5000.0), (1425, 1440));
        assert_eq!(event_span(-30.0, 1.0), (0, MIN_BLOCK_MINUTES));
        assert_eq!(event_span(f32::NAN, f32::NAN), (0, MIN_BLOCK_MINUTES));
    }

    #[test]
    fn length_to_end_wraps_to_the_next_day() {
        assert_eq!(length_to_end(22 * 60, 2 * 60), 240);
        assert_eq!(length_to_end(9 * 60, 17 * 60), 480);
        assert_eq!(length_to_end(10 * 60, 10 * 60), 1440);
        assert_eq!(length_to_end(23 * 60, 0), 60);
        assert_eq!(length_to_end(0, DAY_MINUTES), 1440);
        // Never below the minimum block.
        assert_eq!(length_to_end(600, 605), MIN_BLOCK_MINUTES);
    }

    #[test]
    fn format_span_shows_the_end_as_a_time_of_day() {
        assert_eq!(format_span(22 * 60, 240), "22:00–02:00");
        assert_eq!(format_span(9 * 60, 60), "09:00–10:00");
        assert_eq!(format_span(22 * 60, 120), "22:00–24:00");
    }

    #[test]
    fn end_label_says_next_day_after_midnight() {
        assert_eq!(end_label(9 * 60, 480), "17:00");
        assert_eq!(end_label(22 * 60, 240), "02:00 next day");
        assert_eq!(end_label(22 * 60, 120), "24:00");
        assert_eq!(end_label(10 * 60, 1440), "10:00 next day");
    }

    #[test]
    fn an_event_is_offered_every_length_and_a_routine_only_those_that_fit() {
        // From 23:00 an event may run longer than the hour left in the day...
        let event_options = duration_options(Some(60));
        assert!(event_options.contains(&120));
        assert_eq!(event_options, DURATION_CHOICES.to_vec());
        // ...but a routine from 23:00 is still offered only up to an hour.
        let routine_options = block_duration_options(Some(60), 1380);
        assert_eq!(routine_options, vec![15, 30, 45, 60]);
        assert!(!routine_options.contains(&120));
    }

    #[test]
    fn appears_on_agrees_with_placements_for() {
        let day = day();
        let elsewhere = NaiveDate::from_ymd_opt(2026, 8, 20).unwrap();

        // Every shape, checked against the list it summarises: a bare task, one
        // with only a session here, one with only its deadline here, and an
        // event.
        let cases = [
            task(vec![], None, None),
            task(vec![session(at(2026, 8, 14, 9, 0), 60)], None, Some(60)),
            task(vec![], Some(at(2026, 8, 14, 17, 0)), None),
            task(vec![session(at(2026, 8, 20, 9, 0), 60)], Some(at(2026, 8, 14, 17, 0)), Some(60)),
            event(at(2026, 8, 14, 14, 0), Some(45)),
            event(at(2026, 8, 20, 14, 0), Some(45)),
            event(at(2026, 8, 13, 22, 0), Some(240)),
            event(at(2026, 8, 14, 22, 0), Some(240)),
            event(at(2026, 8, 19, 23, 0), Some(120)),
        ];
        for item in &cases {
            for probe in [day, day.succ_opt().unwrap(), elsewhere] {
                assert_eq!(
                    appears_on(item, probe),
                    !placements_for(item, probe).is_empty(),
                    "{} on {probe}", item.name
                );
            }
        }
    }

    #[test]
    fn unplanned_deadlineless_task_has_no_placement() {
        assert_eq!(placements_for(&task(vec![], None, None), day()), vec![]);
    }

    #[test]
    fn create_drag_previews_the_pulled_out_block() {
        // 09:00 anchor, pointer at 10:30.
        assert_eq!(preview(&Drag::Create { anchor: 540 }, 630.0, 30), (540, 90));
        // Pulling upwards builds the same block rather than an inverted one.
        assert_eq!(preview(&Drag::Create { anchor: 630 }, 540.0, 30), (540, 90));
        // A press that barely moves still yields a legal, minimum-length block.
        assert_eq!(preview(&Drag::Create { anchor: 540 }, 542.0, 30), (540, MIN_BLOCK_MINUTES));
        // A create addresses no existing block.
        assert_eq!(Drag::Create { anchor: 540 }.target(), None);
    }

    #[test]
    fn move_drag_keeps_the_grab_point_under_the_pointer() {
        // Grabbed 30 minutes into a 60-minute block; pointer now at 14:00, so
        // the block's start should sit 30 minutes earlier, at 13:30.
        let drag = Drag::Move { id: 7, session: Some(1), grab_offset: 30, minutes: 60 };
        assert_eq!(preview(&drag, 14.0 * 60.0, 30), (13 * 60 + 30, 60));
        // Length is preserved by a move, not recomputed from the pointer.
        let (_, minutes) = preview(&drag, 9.0 * 60.0, 30);
        assert_eq!(minutes, 60);
        // The gesture knows which block it holds: task 7's second session.
        assert_eq!(drag.target(), Some((7, Some(1))));
    }

    #[test]
    fn move_drag_cannot_push_a_block_out_of_the_day() {
        let drag = Drag::Move { id: 7, session: Some(0), grab_offset: 0, minutes: 90 };
        // Dragged past midnight: the block stops flush with the end of the day.
        let (start, minutes) = preview(&drag, (DAY_MINUTES + 300) as f32, 30);
        assert_eq!((start, minutes), (DAY_MINUTES - 90, 90));
        // Dragged above midnight: it stops at 00:00.
        let (start, _) = preview(&drag, -200.0, 30);
        assert_eq!(start, 0);
    }

    #[test]
    fn resize_drag_holds_the_start_and_respects_the_minimum() {
        // `session: None` addresses an event's block.
        let drag = Drag::Resize { id: 3, session: None, start: 600 };
        // Pulled down to 11:45.
        assert_eq!(preview(&drag, 11.0 * 60.0 + 45.0, 30), (600, 105));
        // Pulled up above its own start: collapses to the minimum, and the start
        // does not move.
        assert_eq!(preview(&drag, 300.0, 30), (600, MIN_BLOCK_MINUTES));
        assert_eq!(drag.target(), Some((3, None)));
    }

    #[test]
    fn backlog_drop_uses_the_supplied_length_at_the_pointer() {
        let drag = Drag::FromBacklog { id: 12 };
        assert_eq!(preview(&drag, 9.0 * 60.0 + 7.0, 45), (540, 45));
        // Dropped near midnight, it is pulled back to fit rather than truncated.
        let (start, minutes) = preview(&drag, (DAY_MINUTES - 10) as f32, 60);
        assert_eq!(minutes, 60);
        assert_eq!(start, DAY_MINUTES - 60);
        // A tray drop adds a new session; it addresses no existing block.
        assert_eq!(drag.target(), None);
    }

    #[test]
    fn lay_out_gives_disjoint_blocks_the_full_width() {
        let placements = [
            Placement::Block { start: 540, minutes: 60 },
            Placement::Block { start: 660, minutes: 60 },
        ];
        let lanes = lay_out(&placements);
        assert_eq!(lanes[0], Lane { column: 0, columns: 1 });
        assert_eq!(lanes[1], Lane { column: 0, columns: 1 });
    }

    #[test]
    fn lay_out_splits_overlapping_blocks_into_columns() {
        let placements = [
            Placement::Block { start: 540, minutes: 120 }, // 09:00–11:00
            Placement::Block { start: 600, minutes: 60 },  // 10:00–11:00, overlaps it
            Placement::Block { start: 570, minutes: 30 },  // 09:30–10:00, also overlaps it
        ];
        let lanes = lay_out(&placements);

        // All three are one cluster (the long block ties them together) so they
        // agree on the width...
        assert!(lanes.iter().all(|l| l.columns == 2), "{lanes:?}");
        // ...but only two columns are needed: the two short blocks are back to
        // back, so the second reuses the column the first vacated at 10:00.
        assert_eq!(lanes[0].column, 0, "the long block holds column 0");
        assert_eq!(lanes[1].column, 1);
        assert_eq!(lanes[2].column, 1);
    }

    #[test]
    fn lay_out_uses_a_third_column_only_for_a_real_three_way_overlap() {
        let placements = [
            Placement::Block { start: 540, minutes: 120 }, // 09:00–11:00
            Placement::Block { start: 570, minutes: 90 },  // 09:30–11:00
            Placement::Block { start: 600, minutes: 30 },  // 10:00–10:30
        ];
        let lanes = lay_out(&placements);

        // 10:00–10:30 is genuinely triple-booked, so nothing can share a column.
        assert!(lanes.iter().all(|l| l.columns == 3), "{lanes:?}");
        let mut columns: Vec<usize> = lanes.iter().map(|l| l.column).collect();
        columns.sort_unstable();
        assert_eq!(columns, vec![0, 1, 2], "each block gets its own column");
    }

    #[test]
    fn lay_out_reuses_a_column_once_it_is_free() {
        let placements = [
            Placement::Block { start: 540, minutes: 180 }, // 09:00–12:00
            Placement::Block { start: 540, minutes: 60 },  // 09:00–10:00
            Placement::Block { start: 600, minutes: 60 },  // 10:00–11:00, can reuse column 1
        ];
        let lanes = lay_out(&placements);
        assert_eq!(lanes.iter().map(|l| l.columns).max(), Some(2), "{lanes:?}");
        assert_eq!(lanes[1].column, lanes[2].column, "the freed column is reused");
    }

    #[test]
    fn summarize_counts_overlapping_time_once() {
        let placements = [
            Placement::Block { start: 540, minutes: 120 }, // 09:00–11:00
            Placement::Block { start: 600, minutes: 120 }, // 10:00–12:00
            Placement::Marker { at: 900, due: true },
        ];
        let summary = summarize(&placements);
        // 09:00–12:00 is three hours of the day committed, not four.
        assert_eq!(summary.planned_minutes, 180);
        assert_eq!(summary.blocks, 2);
        assert_eq!(summary.due, 1);
    }

    #[test]
    fn summarize_adds_disjoint_spans() {
        let placements = [
            Placement::Block { start: 540, minutes: 60 },
            Placement::Block { start: 780, minutes: 30 },
        ];
        assert_eq!(summarize(&placements).planned_minutes, 90);
    }

    #[test]
    fn formatting_is_human_readable() {
        assert_eq!(format_minutes(0), "00:00");
        assert_eq!(format_minutes(9 * 60 + 5), "09:05");
        assert_eq!(format_minutes(23 * 60 + 45), "23:45");
        assert_eq!(format_duration(45), "45m");
        assert_eq!(format_duration(60), "1h");
        assert_eq!(format_duration(90), "1h 30m");
    }

    #[test]
    fn resolve_on_day_returns_the_requested_wall_clock_time() {
        // Noon is never inside a DST gap, so this holds in any local timezone.
        let resolved = resolve_on_day(day(), 12 * 60 + 30).expect("noon resolves");
        assert_eq!(resolved.date_naive(), day());
        assert_eq!(resolved.hour(), 12);
        assert_eq!(resolved.minute(), 30);
    }

    #[test]
    fn a_plain_drag_plans() {
        // Planning is the planner's job, so the default create kind is a task.
        assert_eq!(CreateKind::default(), CreateKind::Task);
    }

    #[test]
    fn duration_options_keep_a_hand_dragged_length_selectable() {
        // A preset length adds nothing to the list.
        assert_eq!(duration_options(Some(120)), duration_options(None));
        // An odd length dragged out by hand is folded in, in order, so the
        // picker shows it as the selection instead of the nearest preset.
        let options = duration_options(Some(65));
        assert!(options.contains(&65), "{options:?}");
        assert!(options.windows(2).all(|pair| pair[0] < pair[1]), "{options:?}");
        // Nothing shorter than a legal block is ever offered.
        assert_eq!(duration_options(Some(1)).first(), Some(&MIN_BLOCK_MINUTES));
    }

    #[test]
    fn drop_length_is_the_unplanned_remainder() {
        // "This takes two hours" is a fact about the task, so dropping it on
        // the timeline lands two hours, not the default half-hour.
        let estimated = task(vec![], None, Some(120));
        assert_eq!(drop_length_for(&estimated), 120);

        // Half of it already booked: the next drop is the other half. This is
        // what lets one card be dragged out day after day until it runs out.
        let half_planned = task(vec![session(at(2026, 8, 13, 9, 0), 60)], None, Some(120));
        assert_eq!(drop_length_for(&half_planned), 60);

        // With no estimate, the default.
        assert_eq!(drop_length_for(&task(vec![], None, None)), DEFAULT_BLOCK_MINUTES);
        // A nonsense estimate still yields a legal block.
        assert_eq!(drop_length_for(&task(vec![], None, Some(1))), MIN_BLOCK_MINUTES);
    }

    #[test]
    fn backlog_group_puts_everything_still_owed_at_the_top() {
        let day = day(); // 2026-08-14
        let due_today = at(2026, 8, 14, 17, 0);
        let overdue = at(2026, 8, 12, 9, 0);
        let later = at(2026, 8, 20, 9, 0);

        assert_eq!(backlog_group(Some(due_today), day), BacklogGroup::Due);
        // Still unplanned two days after it was owed: it wants a slot today.
        assert_eq!(backlog_group(Some(overdue), day), BacklogGroup::Due);
        assert_eq!(backlog_group(Some(later), day), BacklogGroup::Later);
        // Nothing owed at all is ordinary backlog, not a call to action.
        assert_eq!(backlog_group(None, day), BacklogGroup::Later);
    }

    #[test]
    fn relative_due_reads_as_a_countdown() {
        let now = at(2026, 8, 14, 12, 0);
        assert_eq!(relative_due(at(2026, 8, 17, 12, 0), now), "3d");
        assert_eq!(relative_due(at(2026, 8, 14, 15, 0), now), "3h");
        assert_eq!(relative_due(at(2026, 8, 14, 12, 30), now), "30m");
        assert_eq!(relative_due(at(2026, 8, 14, 11, 0), now), "overdue");
    }
}

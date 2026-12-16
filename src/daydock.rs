//! The day list of the desktop's trial layouts (v2.0.1, the owner's try of
//! Michael's concepts A and B; DOCUMENTATION.md §14.7): everything one day
//! holds, in time order, for the list painted in the phone's agenda style.
//!
//! Built from the planner's own sources, so the list and the planner never
//! disagree about a day: `planner::placements_for` on every board item, and
//! the subscribed calendars' `Overlay::events_on`, from enabled calendars only
//! and without what this desktop hides of them, as `paint_subscribed` draws
//! them. The month view's hover tip listed only the board's items due that
//! day, so a day of calendar events read as one line (the owner: "that popup
//! only contains one thing"). Routines are kept apart: they fall on most days,
//! and listed with the rest they would be most of every day's list.

use chrono::{DateTime, Local, NaiveDate, Timelike};

use crate::planner::{self, Placement};
use crate::subscriptions::{FeedFilters, Overlay, Subscription};
use crate::tasks::Active;

/// What a row is: its station on the line, and its second line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The board's event: a block, or a point in time.
    Event,
    /// A task's deadline.
    Due,
    /// Time planned for a task.
    Planned,
    /// From a subscribed calendar, with that calendar's colour (RGBA as stored).
    Subscribed([u8; 4]),
}

/// One thing on the day.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Minutes from midnight; 0 for a piece that began the day before.
    pub start: i32,
    /// Where it ends, when it has a length; 1440 for one that runs on past midnight.
    pub end: Option<i32>,
    pub kind: Kind,
    pub name: String,
    /// The second line: what it is and how long, or where (painted in capitals).
    pub detail: String,
    /// The board item's palette slot (`Active::calendar_item_color`); 0 for a feed's.
    pub color_id: usize,
    /// Time that is spoken for: events, planned blocks and a feed's busy events;
    /// not a deadline, not a feed's free time or a course period.
    pub busy: bool,
    /// Began the day before (an event past midnight): drawn "until" its end.
    pub continued: bool,
    /// Runs on into the next day.
    pub continues: bool,
    /// The board item, for a click.
    pub item: Option<u64>,
    /// A third line for the larger day list (Michael's option 2), from fields
    /// that exist: a feed's calendar and description, how much of a task its
    /// blocks plan, or that a due task has no time planned.
    pub third: Option<String>,
}

/// A routine on the day, for the list's one dim line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routine {
    pub name: String,
    pub start: i32,
    pub minutes: u32,
}

/// Everything one day holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    pub date: NaiveDate,
    /// The subscribed calendars' all-day events: name and colour.
    pub all_day: Vec<(String, [u8; 4])>,
    /// In time order.
    pub rows: Vec<Row>,
    /// In time order.
    pub routines: Vec<Routine>,
}

impl Day {
    /// Nothing to list but routines.
    pub fn is_empty(&self) -> bool {
        self.all_day.is_empty() && self.rows.is_empty()
    }
}

/// Everything `date` holds. `now` only words a deadline ("due · in 2d").
pub fn build(
    items: &[Active],
    overlay: &Overlay,
    subscriptions: &[Subscription],
    filters: &FeedFilters,
    date: NaiveDate,
    now: DateTime<Local>,
) -> Day {
    let mut rows = Vec::new();
    let mut routines = Vec::new();
    for item in items {
        for placed in planner::placements_for(item, date) {
            if item.recurrence.is_some() {
                if let Placement::Block { start, minutes } = placed.placement {
                    routines.push(Routine { name: item.name.clone(), start, minutes });
                }
                continue;
            }
            let name = if placed.continued { format!("↳ {}", item.name) } else { item.name.clone() };
            let mut third = None;
            let (start, end, kind, detail) = match placed.placement {
                Placement::Block { start, minutes } if item.is_event => {
                    // An event's real length, also when this piece is cut at
                    // midnight or is the part after it.
                    let length = item.duration_minutes.unwrap_or(minutes);
                    (start, Some(start + minutes as i32), Kind::Event, format!("event · {}", planner::format_duration(length)))
                }
                Placement::Block { start, minutes } => {
                    third = planned_share(item, date, start);
                    (start, Some(start + minutes as i32), Kind::Planned, format!("planned · {}", planner::format_duration(minutes)))
                }
                Placement::Marker { at, due: true } => {
                    let when = item.deadline.map(|deadline| planner::relative_due(deadline, now)).unwrap_or_default();
                    let detail = if when == "overdue" { "due · overdue".to_string() } else { format!("due · in {when}") };
                    if item.sessions.is_empty() {
                        third = Some("no time planned for it yet".to_string());
                    }
                    (at, None, Kind::Due, detail)
                }
                Placement::Marker { at, due: false } => (at, None, Kind::Event, "event".to_string()),
            };
            rows.push(Row {
                start,
                end,
                kind,
                name,
                detail,
                color_id: item.calendar_item_color(),
                busy: kind != Kind::Due,
                continued: placed.continued,
                continues: placed.continues,
                item: Some(item.id),
                third,
            });
        }
    }

    let mut all_day = Vec::new();
    for event in overlay.events_on(date).filter(|event| !filters.hides(event)) {
        let Some(subscription) = subscriptions.iter().find(|s| s.id == event.subscription && s.enabled) else {
            continue;
        };
        if event.all_day {
            all_day.push((event.summary.clone(), subscription.color));
            continue;
        }
        let detail = match (event.free, event.location.trim()) {
            (true, "") => "free".to_string(),
            (true, place) => format!("free · {place}"),
            (false, place) => place.to_string(),
        };
        rows.push(Row {
            start: event.start,
            end: Some(event.end),
            kind: Kind::Subscribed(subscription.color),
            name: format!("◇ {}", event.summary),
            detail,
            color_id: 0,
            busy: event.is_busy(),
            continued: false,
            continues: false,
            item: None,
            third: Some(feed_third(&subscription.name, &event.description)),
        });
    }

    // A piece from the day before first, then by start; at one minute what
    // happens before what is merely due, then by name.
    let order = |kind: &Kind| match kind {
        Kind::Event | Kind::Subscribed(_) => 0,
        Kind::Planned => 1,
        Kind::Due => 2,
    };
    rows.sort_by(|a, b| {
        (!a.continued, a.start, order(&a.kind), &a.name).cmp(&(!b.continued, b.start, order(&b.kind), &b.name))
    });
    routines.sort_by(|a, b| (a.start, &a.name).cmp(&(b.start, &b.name)));
    Day { date, all_day, rows, routines }
}

/// A planned block's third line: which of the task's blocks it is, and how
/// much of the task's length they plan ("block 2 of 3 · all of ~4h planned",
/// "block 1 of 2 · 1h 30m of ~4h planned"; "block 1 of 1" without a length).
fn planned_share(item: &Active, date: NaiveDate, start: i32) -> Option<String> {
    let mut sessions: Vec<_> = item.sessions.iter().collect();
    sessions.sort_by_key(|s| s.start);
    let index = sessions.iter().position(|s| {
        let local = s.start.naive_local();
        local.date() == date && (local.hour() * 60 + local.minute()) as i32 == start
    })?;
    let place = format!("block {} of {}", index + 1, sessions.len());
    let Some(length) = item.duration_minutes else { return Some(place) };
    let planned: u32 = sessions.iter().map(|s| s.minutes).sum();
    let share = if planned >= length {
        format!("all of ~{} planned", planner::format_duration(length))
    } else {
        format!("{} of ~{} planned", planner::format_duration(planned), planner::format_duration(length))
    };
    Some(format!("{place} · {share}"))
}

/// A feed event's third line: its calendar, and the first line of its
/// description when it has one (no list showed the description before).
fn feed_third(calendar: &str, description: &str) -> String {
    match description.lines().map(str::trim).find(|line| !line.is_empty()) {
        Some(line) => format!("{calendar} · {line}"),
        None => calendar.to_string(),
    }
}

/// What comes next from `now`, for the list's headline.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// In `name` until `until`.
    Busy { name: String, until: DateTime<Local> },
    /// Free for `minutes`, then `name` at `at`.
    Free { minutes: i64, name: String, at: DateTime<Local> },
    /// Nothing spoken for in the days given.
    Clear,
}

/// From `days` (in order, today first): what `now` is spent on, or how long it
/// is free and what ends it. Only time spoken for counts (`Row::busy`): a
/// deadline is not an appointment, and neither is a feed's free time.
pub fn next(days: &[Day], now: DateTime<Local>) -> Next {
    let mut first_after: Option<(DateTime<Local>, String)> = None;
    for day in days {
        for row in day.rows.iter().filter(|row| row.busy) {
            let Some(start) = planner::resolve_on_day(day.date, row.start) else { continue };
            let end = row.end.and_then(|end| {
                if end >= planner::DAY_MINUTES {
                    day.date.succ_opt().and_then(|next| planner::resolve_on_day(next, end - planner::DAY_MINUTES))
                } else {
                    planner::resolve_on_day(day.date, end)
                }
            });
            if let Some(end) = end
                && start <= now
                && now < end
            {
                return Next::Busy { name: row.name.clone(), until: end };
            }
            if start > now && first_after.as_ref().is_none_or(|(at, _)| start < *at) {
                first_after = Some((start, row.name.clone()));
            }
        }
        if first_after.is_some() {
            break;
        }
    }
    match first_after {
        Some((at, name)) => Next::Free { minutes: (at - now).num_minutes(), name, at },
        None => Next::Clear,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subscriptions::{FeedFilter, OverlayEvent};
    use crate::tasks::{Recurrence, Session, EVERY_DAY};
    use chrono::TimeZone;

    fn at(d: u32, h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, d, h, m, 0).single().unwrap()
    }

    fn wednesday() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()
    }

    fn item(id: u64, name: &str) -> Active {
        Active {
            id,
            importance: Some(1),
            time_importance: None,
            name: name.into(),
            created: at(1, 9, 0),
            deadline: None,
            is_event: false,
            sessions: Vec::new(),
            planned_start: None,
            duration_minutes: None,
            recurrence: None,
        }
    }

    fn feed_event(subscription: u64, start: i32, end: i32, summary: &str) -> OverlayEvent {
        OverlayEvent {
            subscription,
            day: wednesday(),
            start,
            end,
            all_day: false,
            free: false,
            summary: summary.into(),
            location: "Room 0".into(),
            description: String::new(),
        }
    }

    fn subscription(id: u64, enabled: bool) -> Subscription {
        Subscription { id, name: format!("feed {id}"), url: String::new(), color: [200, 120, 40, 255], enabled }
    }

    /// Michael's option 2: a third line from fields that exist. A feed's
    /// calendar and description; which block of a task this is and how much
    /// of its length the blocks plan; a due task with nothing planned says so.
    #[test]
    fn each_thing_has_a_third_line_from_what_the_board_knows() {
        let mut halves = item(1, "write the report");
        halves.duration_minutes = Some(240);
        halves.sessions = vec![Session { start: at(17, 9, 0), minutes: 60 }, Session { start: at(16, 14, 0), minutes: 30 }];
        let mut whole = item(2, "tidy the shed");
        whole.duration_minutes = Some(60);
        whole.sessions = vec![Session { start: at(16, 10, 0), minutes: 60 }];
        let mut due = item(3, "renew the permit");
        due.deadline = Some(at(16, 17, 0));
        let overlay = Overlay {
            events: vec![
                OverlayEvent { description: "\n  Bring the slides.\nSecond line".into(), ..feed_event(31, 600, 660, "stand-up") },
                feed_event(31, 720, 780, "lunch talk"),
            ],
            ..Overlay::default()
        };
        let day = build(&[halves, whole, due], &overlay, &[subscription(31, true)], &FeedFilters::default(), wednesday(), at(16, 8, 0));
        let third = |name: &str| day.rows.iter().find(|r| r.name.contains(name)).and_then(|r| r.third.clone());
        assert_eq!(third("write the report").as_deref(), Some("block 1 of 2 · 1h 30m of ~4h planned"), "the earlier of two, 90 of 240 minutes");
        assert_eq!(third("tidy the shed").as_deref(), Some("block 1 of 1 · all of ~1h planned"));
        assert_eq!(third("renew the permit").as_deref(), Some("no time planned for it yet"));
        assert_eq!(third("stand-up").as_deref(), Some("feed 31 · Bring the slides."), "the description's first line");
        assert_eq!(third("lunch talk").as_deref(), Some("feed 31"), "no description: the calendar alone");
    }

    /// The owner's case: a day cell showing three things, its tip two. The list
    /// holds all of them, the feed's too, in time order.
    #[test]
    fn a_day_lists_the_board_and_the_feeds_in_time_order() {
        let mut task = item(1, "polish the trophy");
        task.deadline = Some(at(16, 15, 0));
        task.sessions = vec![Session { start: at(16, 8, 0), minutes: 60 }];
        let mut event = item(2, "guild meetup");
        event.is_event = true;
        event.deadline = Some(at(16, 16, 30));
        event.duration_minutes = Some(90);
        let mut sleep = item(3, "sleep");
        sleep.recurrence = Some(Recurrence { days: EVERY_DAY, anchor: wednesday(), start_minutes: 23 * 60, minutes: 8 * 60 });
        let overlay = Overlay {
            events: vec![
                feed_event(31, 600, 660, "stand-up"),
                feed_event(31, 720, 780, "lunch talk"),
                feed_event(32, 900, 960, "from a calendar switched off"),
                OverlayEvent { all_day: true, ..feed_event(31, 0, 1440, "holiday") },
            ],
            ..Overlay::default()
        };
        let mut filters = FeedFilters::default();
        filters.feeds.insert(31, FeedFilter { titles: vec!["Lunch Talk".into()], containing: Vec::new() });

        let day = build(
            &[task, event, sleep],
            &overlay,
            &[subscription(31, true), subscription(32, false)],
            &filters,
            wednesday(),
            at(14, 21, 40),
        );
        let rows: Vec<(i32, &str, &str)> = day.rows.iter().map(|r| (r.start, r.name.as_str(), r.detail.as_str())).collect();
        assert_eq!(
            rows,
            vec![
                (480, "polish the trophy", "planned · 1h"),
                (600, "◇ stand-up", "Room 0"),
                (900, "polish the trophy", "due · in 1d"),
                (990, "guild meetup", "event · 1h 30m"),
            ],
            "the hidden title and the calendar switched off are left out"
        );
        assert_eq!(day.all_day, vec![("holiday".to_string(), [200, 120, 40, 255])]);
        assert_eq!(day.routines, vec![Routine { name: "sleep".into(), start: 23 * 60, minutes: 8 * 60 }]);
        assert_eq!(day.rows[2].kind, Kind::Due);
        assert!(!day.rows[2].busy, "a deadline is not an appointment");
        assert_eq!(day.rows[1].kind, Kind::Subscribed([200, 120, 40, 255]));
    }

    /// An event past midnight is on both days: to 24:00 on the first, and from
    /// 00:00 ("↳", until its end) on the next, first in that day's list.
    #[test]
    fn an_event_past_midnight_is_on_both_days() {
        let mut party = item(5, "party");
        party.is_event = true;
        party.deadline = Some(at(16, 23, 0));
        party.duration_minutes = Some(180);
        let mut early = item(6, "early");
        early.is_event = true;
        early.deadline = Some(at(17, 0, 0));
        let none = Overlay::default();
        let filters = FeedFilters::default();
        let first = build(&[party.clone(), early.clone()], &none, &[], &filters, wednesday(), at(14, 9, 0));
        assert_eq!(first.rows.len(), 1);
        assert_eq!((first.rows[0].start, first.rows[0].end), (23 * 60, Some(1440)));
        assert!(first.rows[0].continues);
        assert_eq!(first.rows[0].detail, "event · 3h", "the event's real length");

        let thursday = wednesday().succ_opt().unwrap();
        let second = build(&[early, party], &none, &[], &filters, thursday, at(14, 9, 0));
        assert_eq!(second.rows[0].name, "↳ party");
        assert!(second.rows[0].continued);
        assert_eq!((second.rows[0].start, second.rows[0].end), (0, Some(120)));
        assert_eq!(second.rows[1].name, "early", "the piece from the day before comes first");
    }

    #[test]
    fn next_is_what_now_is_spent_on_or_how_long_it_is_free() {
        let mut meeting = item(7, "meeting");
        meeting.is_event = true;
        meeting.deadline = Some(at(16, 10, 0));
        meeting.duration_minutes = Some(60);
        let mut due = item(8, "report");
        due.deadline = Some(at(16, 9, 0));
        let overlay = Overlay {
            events: vec![OverlayEvent { free: true, ..feed_event(31, 480, 540, "office hours") }],
            ..Overlay::default()
        };
        let filters = FeedFilters::default();
        let feeds = [subscription(31, true)];
        let today = build(&[meeting, due], &overlay, &feeds, &filters, wednesday(), at(16, 7, 0));
        let empty = build(&[], &Overlay::default(), &[], &filters, wednesday().succ_opt().unwrap(), at(16, 7, 0));

        // Free from 07:00 to the meeting: the deadline at 09:00 and the feed's
        // free time at 08:00 do not end it.
        assert_eq!(next(&[today.clone(), empty.clone()], at(16, 7, 0)), Next::Free { minutes: 180, name: "meeting".into(), at: at(16, 10, 0) });
        assert_eq!(next(&[today.clone(), empty.clone()], at(16, 10, 15)), Next::Busy { name: "meeting".into(), until: at(16, 11, 0) });
        assert_eq!(next(&[today, empty], at(16, 11, 0)), Next::Clear);
    }

    #[test]
    fn free_time_runs_on_into_the_next_days() {
        let mut stand_up = item(9, "stand-up");
        stand_up.is_event = true;
        stand_up.deadline = Some(at(17, 10, 0));
        stand_up.duration_minutes = Some(60);
        let filters = FeedFilters::default();
        let none = Overlay::default();
        let today = build(&[stand_up.clone()], &none, &[], &filters, wednesday(), at(16, 21, 40));
        let tomorrow = build(&[stand_up], &none, &[], &filters, wednesday().succ_opt().unwrap(), at(16, 21, 40));
        assert_eq!(
            next(&[today, tomorrow], at(16, 21, 40)),
            Next::Free { minutes: 12 * 60 + 20, name: "stand-up".into(), at: at(17, 10, 0) }
        );
    }
}

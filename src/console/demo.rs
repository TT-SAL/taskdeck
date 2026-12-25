//! The handover's demo data (`demo-board.json` there and here): the board on
//! its reference pictures, on Friday 18 December 2026 at 13:13. All of it is
//! invented. The tests lay it out and compare it with the pictures'
//! measurements; a debug build shows it with `TASKDECK_DEMO`, to be compared
//! with the pictures themselves. No release build has it.

use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use serde_json::Value;
use std::rc::Rc;

use super::Reading;
use crate::archive::{Archived, Outcome};
use crate::plan::feeds::named;
use crate::plan::sorting::{Becomes, Changed, Entry, FeedEvent, OfCalendar, OfEvent, Role, Sorting, When, Which};
use crate::plan::{Block, Cadence, Calendar, DayType, Event, EventId, Horizon, JOB, Office, Plan, ROUTINES, Remote, Settings, Span, Task, abs};
use crate::tasks::Session;

/// The demo board, and what is on it beside the plan.
pub struct Demo {
    pub plan: Plan,
    pub weather: [Vec<Reading>; 2],
    pub notes: String,
    /// The tasks in the order of the pictures.
    pub ranked: Vec<u64>,
    /// What was finished.
    pub archive: Vec<Archived>,
}

/// The calendars on the pictures: the user's own first, then the routines'
/// and the job's, as on a real board (`ui::console`).
const CALENDARS: [(&str, &str, &str, [u8; 3]); 7] = [
    ("mine", "Mine", "ME", [116, 180, 217]),
    ("routines", "Routines", "RT", [139, 139, 166]),
    ("work", "Work", "WK", [207, 188, 245]),
    ("lectures", "Lectures", "LE", [167, 226, 219]),
    ("uni", "Uni tasks", "UN", [203, 147, 159]),
    ("club", "Game club", "GC", [168, 180, 117]),
    ("holidays", "Holidays", "HO", [165, 172, 178]),
];

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// "08:30" as minutes.
fn minute(value: &Value) -> i32 {
    let (hours, minutes) = text(value).split_once(':').unwrap_or(("0", "0"));
    hours.parse::<i32>().unwrap_or(0) * 60 + minutes.parse::<i32>().unwrap_or(0)
}

fn yes(of: &Value, name: &str) -> bool {
    of.get(name).and_then(Value::as_bool).unwrap_or(false)
}

fn list(of: &Value) -> impl Iterator<Item = &Value> {
    of.as_array().into_iter().flatten()
}

/// A task that was finished, as the archive has it.
fn finished(id: u64, row: &Value) -> Option<Archived> {
    let date: NaiveDate = text(&row["day"]).parse().ok()?;
    let at = |hour| Local.from_local_datetime(&date.and_hms_opt(hour, 0, 0)?).earliest();
    Some(Archived {
        id,
        name: text(&row["name"]).into(),
        created: at(0)?,
        deadline: None,
        is_event: false,
        importance: row["severity"].as_u64().map(|severity| severity as u8 - 1),
        time_importance: None,
        sessions: vec![Session { start: at(9)?, minutes: row["minutesSpent"].as_u64()? as u32 }],
        duration_minutes: row["estimateMinutes"].as_u64().map(|minutes| minutes as u32),
        recurrence: None,
        archived_at: at(20)?,
        outcome: Outcome::Finished,
    })
}

/// An entry of a calendar that waits in the inbox: an event, or a deadline
/// where it has no length. The pictures show each as a bar.
fn entry(plan: &Plan, id: u64, calendar: usize, (day, start, end): (i32, i32, i32), name: &str, note: Option<&str>) -> Entry {
    Entry {
        id,
        by: FeedEvent { calendar: calendar as u64, title: name.into(), day: plan.date(day), start, nth: 0 },
        calendar,
        day,
        start,
        end: end.max(start + 15),
        all_day: false,
        days: 1,
        frames: false,
        place: String::new(),
        named: named(name, ""),
        marked: OfEvent { backdrop: Some(false), ..OfEvent::default() },
        note: note.map(String::from),
        waited: true,
        gone: false,
    }
}

fn kind(value: &Value) -> DayType {
    match text(value) {
        "office" => DayType::Office,
        "remote" => DayType::Remote,
        "off" => DayType::Off,
        _ => DayType::Free,
    }
}

/// The pictures' own order of the tasks: nearer deadlines and higher severity
/// first.
fn ranked(plan: &Plan) -> Vec<u64> {
    let score = |task: &Task| {
        let days = task.due.map_or_else(|| f64::from(task.horizon.days()), |(day, minute)| f64::from(day) + f64::from(minute) / 1440.0);
        days - f64::from(task.weight()) * 1.5
    };
    let mut ranked: Vec<&Task> = plan.tasks.iter().collect();
    ranked.sort_by(|a, b| score(a).total_cmp(&score(b)));
    ranked.iter().map(|task| task.id).collect()
}

impl Demo {
    /// The same after a fetch has changed three things that had been sorted, as
    /// on the picture `change`: an event is moved, one is cancelled, and a
    /// deadline comes sooner.
    pub fn after_a_fetch(mut self) -> Demo {
        let plan = &mut self.plan;
        let (mut entries, mut sorting) = ((*plan.entries).clone(), (*plan.sorting).clone());
        for (id, name) in [(7001, "Brunch at parents"), (7002, "Christmas market"), (7003, "Weekly review")] {
            let (now, was, becomes) = match plan.events.iter().position(|event| event.title == name).map(|at| plan.events.remove(at)) {
                Some(event) if id == 7001 => ((event.day, event.start + 150, event.end + 150), Some((event.day, event.start, event.end)), Becomes::Attend),
                Some(event) => ((event.day, event.start, event.end), None, Becomes::Attend),
                None => {
                    let Some(task) = plan.tasks.iter_mut().find(|task| task.name == name) else { continue };
                    let Some((day, minute)) = task.due else { continue };
                    let now = (day - 1, minute.min(720));
                    (task.due, task.made_of) = (Some(now), Some(EventId::Feed(id)));
                    ((now.0, now.1, now.1 + 15), Some((day, minute, minute + 15)), Becomes::Task)
                }
            };
            let entry = Entry { gone: was.is_none(), ..entry(plan, id, 0, now, name, None) };
            sorting.decide(Which::One(entry.by.clone()), becomes);
            plan.changes.push(Changed { entry: entry.by.clone(), end: entry.end, was: was.map(|(day, start, end)| When(plan.date(day), start, end)) });
            entries.push(entry);
        }
        (plan.entries, plan.sorting) = (Rc::new(entries), Rc::new(sorting));
        plan.sort_out();
        plan.key_blocks();
        self.ranked = ranked(&self.plan);
        self
    }

    /// The demo board as it stands `at` a moment, in a day window; the
    /// pictures' are 13:13 on its first day, and 08 to 24.
    pub fn read(at: Option<NaiveDateTime>, window: Span) -> Demo {
        let demo: Value = serde_json::from_str(include_str!("demo-board.json")).expect("the demo board reads");
        let moment = NaiveDateTime::parse_from_str(text(&demo["now"]), "%Y-%m-%dT%H:%M").expect("its moment reads");
        let moment = at.unwrap_or(moment);
        let today = moment.date();
        let day = |value: &str| NaiveDate::parse_from_str(value, "%Y-%m-%d").map_or(0, |date| (date - today).num_days() as i32);
        let due = |value: &Value| text(value).split_once(' ').map(|(date, time)| (day(date), minute(&Value::from(time))));
        let calendar = |value: &Value| CALENDARS.iter().position(|(key, ..)| *key == text(value)).unwrap_or(0);
        let number = |value: &Value| text(value).trim_start_matches(|c: char| !c.is_ascii_digit()).parse::<u64>().unwrap_or(0);

        let hours = &demo["hours"];
        let office = |name: &str| minute(&hours["office"][name]);
        let week = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(|name| kind(&demo["usualWeek"][name]));
        let settings = Settings {
            window,
            week,
            office: Office { leave: office("leave"), from: office("from"), to: office("to"), home: office("home") },
            remote: Remote { from: minute(&hours["remote"]["from"]), len: hours["remote"]["minutes"].as_i64().unwrap_or(0) as i32 },
            ..Settings::default()
        };
        let mut plan = Plan::new(today, moment.hour() as i32 * 60 + moment.minute() as i32, settings);
        plan.calendars = CALENDARS.iter().map(|(key, name, letters, colour)| Calendar { name: (*name).into(), letters: (*letters).into(), colour: *colour, work: *key == "work" }).collect();
        for (date, of) in demo["switchedDays"].as_object().into_iter().flatten() {
            plan.switched.insert(day(date), kind(of));
        }

        // What is not sorted yet is a calendar's entry; the rest stands there as
        // if it were the user's own, so that all of it can be played with.
        let known = |id: &Value| {
            let waits = list(&demo["events"]).any(|e| e["id"] == *id && yes(e, "notSortedYet"));
            if waits { EventId::Feed(5000 + number(id)) } else { EventId::Item(number(id)) }
        };
        let note = |id: &Value| list(&demo["inbox"]).find(|i| i.get("event") == Some(id)).and_then(|i| i["note"].as_str());
        let mut entries: Vec<Entry> = Vec::new();
        for e in list(&demo["events"]) {
            let all_day = yes(e, "allDay");
            let (start, end) = if all_day { (settings.window.0, settings.window.1) } else { (minute(&e["start"]), minute(&e["end"])) };
            let end = if yes(e, "endsNextDay") { end + abs(1, 0) } else { end };
            if let EventId::Feed(id) = known(&e["id"]) {
                let (day, calendar) = (day(text(&e["day"])), calendar(&e["calendar"]));
                entries.push(entry(&plan, id, calendar, (day, start, end), text(&e["name"]), note(&e["id"])));
                continue;
            }
            let mut event = Event::new(EventId::Item(number(&e["id"])), day(text(&e["day"])), start, end, text(&e["name"]), calendar(&e["calendar"]));
            event.all_day = all_day;
            event.days = e.get("days").and_then(Value::as_i64).unwrap_or(1) as i32;
            event.backdrop = yes(e, "backdrop");
            event.star = yes(e, "star");
            plan.events.push(event);
        }
        for (n, e) in list(&demo["pastEvents"]).enumerate() {
            plan.events.push(Event::new(EventId::Feed(n as u64), day(text(&e["day"])), minute(&e["start"]), minute(&e["end"]), text(&e["name"]), calendar(&e["calendar"])));
        }
        let days = plan.days();
        for (n, r) in list(&demo["routines"]).enumerate() {
            for on in 0..days {
                let mut event = Event::new(EventId::Item(1000 + n as u64), on, minute(&r["start"]), minute(&r["end"]), text(&r["name"]), ROUTINES);
                (event.routine, event.repeats) = (Some(Cadence::Daily), true);
                plan.events.push(event);
            }
        }
        plan.add_job_hours(0..days, JOB);

        let mut ids = std::collections::HashMap::new();
        for (n, t) in list(&demo["tasks"]).enumerate() {
            let mut task = Task::new(n as u64 + 1, text(&t["name"]));
            ids.insert(text(&t["id"]).to_string(), task.id);
            task.severity = t["severity"].as_u64().map(|severity| severity as u8);
            task.estimate = t["estimateMinutes"].as_i64().map(|minutes| minutes as i32);
            task.due = t.get("due").and_then(due);
            task.horizon = match t.get("horizon").map(text) {
                Some("days") => Horizon::Days,
                Some("week") => Horizon::Week,
                Some("whenever") => Horizon::Whenever,
                _ => Horizon::Month,
            };
            task.star = yes(t, "star");
            task.job = t.get("calendar").is_some_and(|of| text(of) == "work");
            task.prepares = t.get("prepFor").map(known);
            plan.tasks.push(task);
        }
        for (n, b) in list(&demo["blocks"]).enumerate() {
            let mut block = Block::new(n as u64 + 1, ids.get(text(&b["task"])).copied().unwrap_or(0), day(text(&b["day"])), minute(&b["start"]), minute(&b["end"]));
            block.by_planner = text(&b["by"]) == "planner";
            plan.blocks.push(block);
        }
        for (n, b) in list(&demo["workedBefore"]).enumerate() {
            let mut block = Block::new(500 + n as u64, 0, day(text(&b["day"])), minute(&b["start"]), minute(&b["end"]));
            block.gone = Some((text(&b["name"]).into(), b["severity"].as_u64().map(|severity| severity as u8)));
            block.done = true;
            plan.blocks.push(block);
        }
        for (n, i) in list(&demo["inbox"]).enumerate() {
            if let Some((day, minute)) = i.get("due").and_then(due) {
                entries.push(entry(&plan, 900 + n as u64, calendar(&i["calendar"]), (day, minute, minute), text(&i["deadline"]), i["note"].as_str()));
            }
        }
        entries.sort_by_key(|entry| (entry.day, entry.start));
        let roles = [Role::Own, Role::Block, Role::Block, Role::Block, Role::Task, Role::Show, Role::Show];
        let of = |(at, role): (usize, Role)| (at as u64, OfCalendar { role, stars: if CALENDARS[at].0 == "lectures" { "exam, tentti".into() } else { String::new() }, ..OfCalendar::default() });
        let sorting = Sorting { calendars: roles.into_iter().enumerate().map(of).collect(), ..Sorting::default() };
        (plan.entries, plan.sorting) = (Rc::new(entries), Rc::new(sorting));
        plan.sort_out();
        plan.key_blocks();

        let readings = |of: &Value| {
            list(of)
                .map(|r| {
                    let sky = ["clear", "cloud", "snow", "rain"].into_iter().find(|sky| *sky == text(&r[2])).unwrap_or("cloud");
                    Reading { hour: r[0].as_i64().unwrap_or(0) as i32, degrees: r[1].as_i64().unwrap_or(0) as i32, sky }
                })
                .collect::<Vec<_>>()
        };
        Demo {
            ranked: ranked(&plan),
            weather: [readings(&demo["weather"]["today"]), readings(&demo["weather"]["tomorrow"])],
            notes: text(&demo["notes"]).into(),
            archive: list(&demo["finished"]).enumerate().filter_map(|(n, row)| finished(n as u64 + 1, row)).collect(),
            plan,
        }
    }
}

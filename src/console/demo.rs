//! The handover's demo data (`demo-board.json` there and here): the board on
//! its reference pictures, on Friday 18 December 2026 at 13:13. All of it is
//! invented. The tests lay it out and compare it with the pictures'
//! measurements; a debug build shows it with `TASKDECK_DEMO`, to be compared
//! with the pictures themselves. No release build has it.

use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use serde_json::Value;

use super::Reading;
use crate::archive::{Archived, Outcome};
use crate::plan::{Arrival, Block, Cadence, Calendar, DayType, Event, EventId, Horizon, JOB, Office, Plan, ROUTINES, Remote, Settings, Span, Task, abs};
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
    /// How many imported things wait to be sorted.
    pub inbox: usize,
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

fn kind(value: &Value) -> DayType {
    match text(value) {
        "office" => DayType::Office,
        "remote" => DayType::Remote,
        "off" => DayType::Off,
        _ => DayType::Free,
    }
}

impl Demo {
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

        for e in list(&demo["events"]) {
            let all_day = yes(e, "allDay");
            let (start, end) = if all_day { (settings.window.0, settings.window.1) } else { (minute(&e["start"]), minute(&e["end"])) };
            let end = if yes(e, "endsNextDay") { end + abs(1, 0) } else { end };
            let mut event = Event::new(EventId::Item(number(&e["id"])), day(text(&e["day"])), start, end, text(&e["name"]), calendar(&e["calendar"]));
            event.all_day = all_day;
            event.days = e.get("days").and_then(Value::as_i64).unwrap_or(1) as i32;
            event.backdrop = yes(e, "backdrop");
            event.star = yes(e, "star");
            event.unsorted = yes(e, "notSortedYet");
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
            task.prepares = t.get("prepFor").map(|of| EventId::Item(number(of)));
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
            if let Some(due) = i.get("due").and_then(due) {
                plan.arrivals.push(Arrival { id: EventId::Feed(900 + n as u64), title: text(&i["deadline"]).into(), calendar: calendar(&i["calendar"]), due });
            }
        }
        plan.key_blocks();

        let readings = |of: &Value| {
            list(of)
                .map(|r| {
                    let sky = ["clear", "cloud", "snow", "rain"].into_iter().find(|sky| *sky == text(&r[2])).unwrap_or("cloud");
                    Reading { hour: r[0].as_i64().unwrap_or(0) as i32, degrees: r[1].as_i64().unwrap_or(0) as i32, sky }
                })
                .collect::<Vec<_>>()
        };
        // The pictures' own order: nearer deadlines and higher severity first.
        let score = |task: &Task| {
            let days = task.due.map_or_else(|| f64::from(task.horizon.days()), |(day, minute)| f64::from(day) + f64::from(minute) / 1440.0);
            days - f64::from(task.weight()) * 1.5
        };
        let mut ranked: Vec<&Task> = plan.tasks.iter().collect();
        ranked.sort_by(|a, b| score(a).total_cmp(&score(b)));
        Demo {
            ranked: ranked.iter().map(|task| task.id).collect(),
            weather: [readings(&demo["weather"]["today"]), readings(&demo["weather"]["tomorrow"])],
            notes: text(&demo["notes"]).into(),
            archive: list(&demo["finished"]).enumerate().filter_map(|(n, row)| finished(n as u64 + 1, row)).collect(),
            inbox: list(&demo["inbox"]).count(),
            plan,
        }
    }
}

//! What `userconfig.toml` says of the days on the main screen (CONSOLE,
//! DOCUMENTATION.md §11 and §14.19): the hours a row shows, the usual kind of
//! each weekday, the job's hours, how much work a day may hold, and the evening
//! and the night.
//!
//! Nobody's week is in here: a file that says nothing has no job on any day.
//! What cannot be meant, like an office that closes before it opens, is the
//! default, each key for itself.

use toml_edit::{Array, Value};

use crate::plan::{DAY, DayType, Night, Office, Remote, Settings};

const KINDS: [(DayType, &str); 4] = [(DayType::Office, "office"), (DayType::Remote, "remote"), (DayType::Free, "free"), (DayType::Off, "off")];

/// The parts of a list as the file's reader hands it over: `["a", "b"]`.
fn list(text: &str) -> Vec<&str> {
    text.trim().trim_matches(['[', ']']).split(',').map(|part| part.trim().trim_matches('"').trim()).filter(|part| !part.is_empty()).collect()
}

/// `09:30`, up to `24:00`, as minutes.
fn time(text: &str) -> Option<i32> {
    let (hours, minutes) = text.split_once(':')?;
    let two = |part: &str| (part.len() <= 2 && part.bytes().all(|b| b.is_ascii_digit())).then(|| part.parse::<i32>().ok()).flatten();
    let (hours, minutes) = (two(hours)?, two(minutes)?);
    (minutes < 60 && hours * 60 + minutes <= DAY).then_some(hours * 60 + minutes)
}

fn times<const N: usize>(text: &str) -> Option<[i32; N]> {
    list(text).into_iter().map(time).collect::<Option<Vec<i32>>>()?.try_into().ok()
}

/// Whole hours, at least six apart, that end by midnight.
fn window(text: &str) -> Option<(i32, i32)> {
    let hours: [i32; 2] = list(text).into_iter().map(|hour| hour.parse::<i32>().ok()).collect::<Option<Vec<i32>>>()?.try_into().ok()?;
    let [from, to] = hours;
    (from >= 0 && to <= 24 && to - from >= 6).then_some((from * 60, to * 60))
}

/// What the file says, key by key; `get` gives a key's value as text.
pub fn read<'a>(get: impl Fn(&str) -> Option<&'a str>) -> Settings {
    let mut settings = Settings::default();
    if let Some(window) = get("day_window").and_then(window) {
        settings.window = window;
    }
    // Also by the name the screen has for it: "no job".
    let kind = |name: &str| KINDS.iter().find(|(kind, other)| name.eq_ignore_ascii_case(other) || name.eq_ignore_ascii_case(kind.name())).map(|(kind, _)| *kind);
    if let Some(week) = get("usual_week").and_then(|text| list(text).into_iter().map(kind).collect::<Option<Vec<_>>>()).and_then(|week| week.try_into().ok()) {
        settings.week = week;
    }
    if let Some([leave, from, to, home]) = get("office_hours").and_then(times::<4>).filter(|[leave, from, to, home]| leave <= from && from < to && to <= home) {
        settings.office = Office { leave, from, to, home };
    }
    if let Some([from, until]) = get("remote_hours").and_then(times::<2>).filter(|[from, until]| until - from >= 15) {
        settings.remote = Remote { from, len: until - from };
    }
    let minutes = |key: &str, least: i32, most: i32| get(key).and_then(|text| text.trim().parse::<i32>().ok()).filter(|minutes| (least..=most).contains(minutes));
    if let Some(limit) = minutes("daily_limit_minutes", 60, DAY) {
        settings.limit = limit;
    }
    if let Some(breath) = minutes("breathing_room_minutes", 0, 60) {
        settings.breath = breath;
    }
    if let Some(quiet) = minutes("quiet_evening_minutes", 0, 480) {
        settings.quiet = quiet;
    }
    if let Some([from, to]) = get("night_hours").and_then(times::<2>).filter(|[from, to]| from != to) {
        (settings.night.from, settings.night.to) = (from, to);
    }
    settings.night.on = get("night").is_none_or(|text| text.trim() != "false");
    settings
}

/// The same for the file: every key and its value.
pub fn written(settings: &Settings) -> [(&'static str, Value); 9] {
    let time = |minute: i32| format!("{:02}:{:02}", minute / 60, minute % 60);
    let times = |minutes: &[i32]| Value::Array(Array::from_iter(minutes.iter().map(|minute| time(*minute))));
    let whole = |minutes: i32| Value::from(i64::from(minutes));
    let Settings { window, limit, breath, quiet, night: Night { on, from, to }, week, office, remote } = settings;
    let named = |kind: &DayType| KINDS.iter().find(|(other, _)| other == kind).map_or("free", |(_, name)| *name);
    [
        ("day_window", Value::Array(Array::from_iter([window.0, window.1].map(|minute| i64::from(minute / 60))))),
        ("usual_week", Value::Array(Array::from_iter(week.iter().map(named)))),
        ("office_hours", times(&[office.leave, office.from, office.to, office.home])),
        ("remote_hours", times(&[remote.from, (remote.from + remote.len).min(DAY)])),
        ("daily_limit_minutes", whole(*limit)),
        ("breathing_room_minutes", whole(*breath)),
        ("quiet_evening_minutes", whole(*quiet)),
        ("night_hours", times(&[*from, *to])),
        ("night", Value::from(*on)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn from(keys: &[(&str, &str)]) -> Settings {
        let keys: HashMap<&str, &str> = keys.iter().copied().collect();
        read(|key| keys.get(key).copied())
    }

    /// Without the keys no day has a job, for nobody's week is in the code.
    #[test]
    fn a_file_that_says_nothing_has_no_job() {
        let settings = from(&[]);
        assert_eq!(settings, Settings::default());
        assert_eq!(settings.week, [DayType::Free; 7]);
    }

    /// Every key is read, and what is written reads as itself.
    #[test]
    fn the_days_are_read_and_written() {
        let settings = from(&[
            ("day_window", "[6, 22]"),
            ("usual_week", "[\"office\", \"remote\", \"Free\", \"off\", \"office\", \"no job\", \"off\"]"),
            ("office_hours", "[\"07:30\", \"8:00\", \"15:45\", \"16:20\"]"),
            ("remote_hours", "[\"09:15\", \"13:00\"]"),
            ("daily_limit_minutes", "360"),
            ("breathing_room_minutes", "0"),
            ("quiet_evening_minutes", "120"),
            ("night_hours", "[\"23:00\", \"06:30\"]"),
            ("night", "false"),
        ]);
        use DayType::{Free, Off, Office as O, Remote as R};
        assert_eq!((settings.window, settings.week), ((360, 1320), [O, R, Free, Off, O, Free, Off]));
        assert_eq!((settings.office, settings.remote), (Office { leave: 450, from: 480, to: 945, home: 980 }, Remote { from: 555, len: 225 }));
        assert_eq!((settings.limit, settings.breath, settings.quiet, settings.night), (360, 0, 120, Night { on: false, from: 1380, to: 390 }));
        // As the file's reader gives a value on.
        let text: Vec<(&str, String)> = written(&settings).into_iter().map(|(key, value)| (key, value.to_string().trim().to_string())).collect();
        assert_eq!(read(|key| text.iter().find(|(other, _)| *other == key).map(|(_, value)| value.as_str())), settings);
    }

    /// What cannot be meant is the default, and only that.
    #[test]
    fn what_makes_no_sense_is_the_default() {
        let usual = Settings::default();
        for (key, wrong) in [
            ("day_window", ["[10, 15]", "[8, 25]", "[22, 6]", "[-1, 20]", "[8]", "[8.5, 20]", "early"]),
            ("usual_week", ["[\"office\"]", "[]", "office", "[1, 2, 3, 4, 5, 6, 7]", "[\"job\", \"free\", \"free\", \"free\", \"free\", \"free\", \"free\"]", "", "["]),
            ("office_hours", ["[\"10:00\", \"09:30\", \"16:00\", \"16:45\"]", "[\"09:30\", \"10:00\", \"10:00\", \"16:45\"]", "[\"09:30\", \"10:00\", \"16:00\"]", "[9, 10, 16, 17]", "[\"09:30\", \"10:00\", \"16:00\", \"25:00\"]", "", "[\"9:75\", \"10:00\", \"16:00\", \"17:00\"]"]),
            ("remote_hours", ["[\"12:00\", \"12:00\"]", "[\"15:00\", \"12:00\"]", "[\"12:00\"]", "12:00", "", "[\"12\", \"15\"]", "[]"]),
            ("daily_limit_minutes", ["0", "59", "1441", "-60", "seven", "", "7.5"]),
            ("quiet_evening_minutes", ["-1", "481", "yes", "", "1.5", "[]", "[180]"]),
            ("night_hours", ["[\"22:00\", \"22:00\"]", "[\"22:00\"]", "", "[]", "22:00", "[22, 7]", "[\"-1:00\", \"07:00\"]"]),
        ] {
            for wrong in wrong {
                let settings = from(&[(key, wrong), ("breathing_room_minutes", "25")]);
                assert_eq!(settings, Settings { breath: 25, ..usual }, "{key} = {wrong}");
            }
        }
    }
}

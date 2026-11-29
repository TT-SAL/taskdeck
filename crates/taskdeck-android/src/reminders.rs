//! The reminder records the shell schedules (bridge.md §15.2), at the path
//! `taskdeck::reminders` that bridge.md §21 gives them. Behind
//! `backend-device`: `taskdeck-core` is a dependency only there (bridge.md
//! §12.4).

use serde_json::Value;
use taskdeck_core::reminders::{Reminder, ReminderKind};
use taskdeck_core::time::{local_day, local_minutes};

/// One reminder as a §15.2 record (bridge.md §15.2): the core's record
/// (`core.md` §14.5), then `at_ms`, `fire_ms`, and `done` and `tomorrow`
/// for `block` and `due`, with `D` and `L` in `zone`.
pub fn record_json(r: &Reminder, zone: &dyn taskdeck_core::time::Zone) -> serde_json::Value {
    let mut v: Value = serde_json::from_slice(&r.to_canonical()).unwrap_or(Value::Null);
    let Some(m) = v.as_object_mut() else { return Value::Null };
    m.insert("at_ms".into(), Value::from(r.at.as_unix_ms()));
    m.insert("fire_ms".into(), Value::from(r.fire_at.as_unix_ms()));
    let next = local_day(r.at, zone).succ_opt();
    let start = local_minutes(r.at, zone);
    match (r.kind, next) {
        (ReminderKind::Block, Some(day)) => {
            m.insert("done".into(), Value::from(format!(r#"{{"op":"complete","id":{}}}"#, r.item)));
            m.insert(
                "tomorrow".into(),
                Value::from(format!(
                    r#"{{"op":"move_block","id":{},"session":{},"day":"{}","start":{},"minutes":{}}}"#,
                    r.item,
                    r.sid.unwrap_or(0),
                    day.format("%Y-%m-%d"),
                    start,
                    r.minutes.unwrap_or(0)
                )),
            );
        }
        (ReminderKind::Due, Some(day)) => {
            m.insert("done".into(), Value::from(format!(r#"{{"op":"complete","id":{}}}"#, r.item)));
            m.insert(
                "tomorrow".into(),
                Value::from(format!(
                    r#"{{"op":"set_deadline","id":{},"deadline":"{}T{:02}:{:02}"}}"#,
                    r.item,
                    day.format("%Y-%m-%d"),
                    start / 60,
                    start % 60
                )),
            );
        }
        _ => {}
    }
    v
}

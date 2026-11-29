//! The data of the page's `sync` and `notices` events (bridge.md §5.4), built
//! from the facade for the shell's watcher. Reached only through the `call`
//! names `sync_data` and `notices_data` (notes p2b-1; `changed_data` is in the call table): the page cannot reach
//! `call` (BRIDGE-ROUTE-003), and no reply or event carries a key, a code, a
//! door or a relay address (BRIDGE-GEN-006): these tables hold none.

use serde_json::{Map, Value, json};

use taskdeck_device::{DeviceStatus, NoticeRecord, NoticeView};
use taskdeck_sync::{PendingMark, SessionState, Status};

use crate::facade_json::mode_word;

fn session_word(s: SessionState) -> &'static str {
    match s {
        SessionState::Offline => "offline",
        SessionState::Connecting => "connecting",
        SessionState::Reconciling => "reconciling",
        SessionState::Live => "live",
        SessionState::Rejoining => "rejoining",
    }
}

/// One `PendingMark` as §5.4's `pending` array holds it; absent members stay absent.
pub(crate) fn pending_json(m: &PendingMark) -> Value {
    let mut o = Map::new();
    o.insert("op".into(), Value::from(m.op));
    if let Some(t) = m.target {
        o.insert("target".into(), Value::from(t));
    }
    if let Some(d) = m.doomed {
        o.insert("doomed".into(), Value::from(d));
    }
    o.insert("acknowledged".into(), Value::from(m.acknowledged));
    Value::Object(o)
}

/// §5.4's sync data. In local-only and key-lost mode the engine is absent:
/// the counts are 0 and the flags false, as the table's "0 when not synced" says.
pub(crate) fn sync_data(status: &DeviceStatus, marks: &[PendingMark]) -> Value {
    let mut o = Map::new();
    o.insert("mode".into(), Value::from(mode_word(status.mode)));
    let engine: Option<&Status> = status.engine.as_ref();
    let synced = status.mode == taskdeck_device::Mode::Synced;
    if let (true, Some(e)) = (synced, engine) {
        o.insert("session".into(), Value::from(session_word(e.session)));
    }
    if let Some(e) = engine {
        for (name, v) in [
            ("last_synced_ms", e.last_synced_ms),
            ("unreachable_since_ms", e.unreachable_since_ms),
            ("paused_until_ms", e.paused_until_ms),
        ] {
            if let Some(v) = v {
                o.insert(name.into(), Value::from(v));
            }
        }
    }
    o.insert("queued".into(), Value::from(engine.map_or(0, |e| e.queued)));
    o.insert("doomed".into(), Value::from(engine.map_or(0, |e| e.doomed)));
    o.insert("halted".into(), Value::from(engine.is_some_and(|e| e.halt.is_some())));
    o.insert("stopped".into(), Value::from(engine.is_some_and(|e| !e.stops.is_empty())));
    let banners = engine.map_or(0, |e| e.banners.iter().filter(|b| !b.acked).count());
    o.insert("banners".into(), Value::from(banners));
    o.insert("pending".into(), Value::Array(marks.iter().map(pending_json).collect()));
    Value::Object(o)
}

/// One undismissed notice as §5.4's `records` array holds it: the record is
/// its canonical bytes of `core.md` §10.7 read back as a JSON object.
pub(crate) fn notice_json(n: &NoticeView) -> Option<Value> {
    let (bytes, kind) = match &n.record {
        NoticeRecord::Notice(r) => (r.to_canonical(), "notice"),
        NoticeRecord::Refusal(r) => (r.to_canonical(), "refusal"),
    };
    let record: Value = serde_json::from_slice(&bytes).ok()?;
    record.is_object().then(|| json!({ "seq": n.seq, "index": n.index, "record": record, "type": kind }))
}

/// §5.4's notices data: `self`, every device's name by its number, and the
/// records not dismissed, in the facade's order.
pub(crate) fn notices_data(status: &DeviceStatus, notices: &[NoticeView]) -> Value {
    let mut o = Map::new();
    let mut devices = Map::new();
    if let Some(e) = &status.engine {
        if let Some(me) = e.devices.iter().find(|d| d.is_self) {
            o.insert("self".into(), Value::from(me.device_no));
        }
        for d in &e.devices {
            devices.insert(d.device_no.to_string(), Value::from(d.name.clone()));
        }
    }
    o.insert("devices".into(), Value::Object(devices));
    let records = notices.iter().filter(|n| !n.dismissed).filter_map(notice_json).collect();
    o.insert("records".into(), Value::Array(records));
    Value::Object(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskdeck_core::apply::RefusalRecord;

    // BRIDGE-EVT-003: one pending mark as §5.4's table, absent members absent.
    #[test]
    fn a_pending_mark_is_5_4s_object() {
        let m = PendingMark {
            entry_id: [7; 16],
            provisional_seq: 9,
            op: "rename",
            target: Some(42),
            doomed: None,
            acknowledged: false,
        };
        assert_eq!(pending_json(&m), json!({"op": "rename", "target": 42, "acknowledged": false}));
        let m = PendingMark { target: None, doomed: Some("core/gone"), acknowledged: true, ..m };
        assert_eq!(pending_json(&m), json!({"op": "rename", "doomed": "core/gone", "acknowledged": true}));
    }

    // BRIDGE-EVT-003: a refusal record as §5.4's `records` entry.
    #[test]
    fn a_refusal_is_its_canonical_record() {
        let n = NoticeView {
            seq: 12,
            index: 0,
            dismissed: false,
            record: NoticeRecord::Refusal(RefusalRecord {
                seq: 12,
                author: 3,
                code: "core/notes_stale".into(),
                op: Some("set_notes".into()),
                target: None,
                base: Some(4),
                current: Some(5),
            }),
        };
        let v = notice_json(&n).expect("a canonical record is a JSON object");
        assert_eq!(v["seq"], 12);
        assert_eq!(v["index"], 0);
        assert_eq!(v["type"], "refusal");
        assert_eq!(v["record"]["code"], "core/notes_stale");
        assert_eq!(v["record"]["author"], 3);
    }
}

//! Facade values as JSON by the one rule of bridge.md §11.4.1
//! (BRIDGE-JNI-006): a struct is an object of its fields in snake case; an
//! `Option` that is `None` is an absent member; a unit variant is its name in
//! snake case; a data variant is `{"<variant>": {…its fields…}}`; `[u8; N]`
//! is lowercase hex; integers are integers; strings are strings. Tuples, which
//! the rule does not name, are arrays (notes j1-5).
//!
//! `DeviceStatus` and `taskdeck_sync::Status` have public fields and no
//! `Serialize`, so the serialiser is written here, one line per type.

use serde_json::{Map, Value};

use taskdeck_device as dev;
use taskdeck_sync as sync;

/// A value as §11.4.1 writes it; `None` is an absent member.
pub(crate) trait ToJson {
    fn to_json(&self) -> Option<Value>;
}

/// `CamelCase` to `snake_case`.
pub(crate) fn snake(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

macro_rules! scalar {
    ($($t:ty),*) => { $( impl ToJson for $t { fn to_json(&self) -> Option<Value> { Some(Value::from(*self)) } } )* };
}
scalar!(bool, u8, u16, u32, u64, i32, i64);

impl ToJson for String {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String(self.clone()))
    }
}
impl ToJson for &'static str {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String((*self).to_string()))
    }
}
impl ToJson for std::path::PathBuf {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String(self.to_string_lossy().into_owned()))
    }
}
impl ToJson for chrono::NaiveDate {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String(self.format("%Y-%m-%d").to_string()))
    }
}
impl<const N: usize> ToJson for [u8; N] {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String(hex(self)))
    }
}
impl<T: ToJson> ToJson for Option<T> {
    fn to_json(&self) -> Option<Value> {
        self.as_ref().and_then(ToJson::to_json)
    }
}
impl<T: ToJson> ToJson for Vec<T> {
    fn to_json(&self) -> Option<Value> {
        Some(Value::Array(self.iter().map(|v| v.to_json().unwrap_or(Value::Null)).collect()))
    }
}
impl<A: ToJson, B: ToJson> ToJson for (A, B) {
    fn to_json(&self) -> Option<Value> {
        Some(Value::Array(vec![self.0.to_json().unwrap_or(Value::Null), self.1.to_json().unwrap_or(Value::Null)]))
    }
}
impl<A: ToJson, B: ToJson, C: ToJson> ToJson for (A, B, C) {
    fn to_json(&self) -> Option<Value> {
        Some(Value::Array(vec![
            self.0.to_json().unwrap_or(Value::Null),
            self.1.to_json().unwrap_or(Value::Null),
            self.2.to_json().unwrap_or(Value::Null),
        ]))
    }
}

/// Inserts each field that is present.
fn fields(pairs: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = Map::new();
    for (k, v) in pairs {
        if let Some(v) = v {
            m.insert(k.to_string(), v);
        }
    }
    Value::Object(m)
}

/// A struct with public fields.
macro_rules! json_struct {
    ($($t:path { $($f:ident),* $(,)? })*) => { $(
        impl ToJson for $t {
            fn to_json(&self) -> Option<Value> {
                Some(fields(vec![$( (stringify!($f), self.$f.to_json()) ),*]))
            }
        }
    )* };
}

/// An enum of unit and struct variants.
macro_rules! json_enum {
    ($($t:ident { $( $v:ident $({ $($f:ident),* })? ),* $(,)? })*) => { $(
        impl ToJson for $t {
            #[allow(unused_variables)]
            fn to_json(&self) -> Option<Value> {
                Some(match self {
                    $( $t::$v $({ $($f),* })? => json_enum!(@body $v $(; $($f),*)?), )*
                })
            }
        }
    )* };
    (@body $v:ident) => { Value::String(snake(stringify!($v))) };
    (@body $v:ident; $($f:ident),*) => {{
        let mut o = Map::new();
        o.insert(snake(stringify!($v)), fields(vec![$( (stringify!($f), $f.to_json()) ),*]));
        Value::Object(o)
    }};
}

use dev::{Mode, PairState, PictureStatus};
use sync::{
    AlarmKind, BannerDetail, BannerKind, Evidence, ForkSource, HaltKind, SessionState, StatusWarning, StopAction,
    StopKind,
};
type SyncDeviceStatus = sync::DeviceStatus;

json_struct! {
    dev::DeviceStatus {
        engine, mode, relay_address, socket_open, requests_today, weather_age_ms, picture, backup, pairing, device_name,
        reminder_leads
    }
    taskdeck_core::reminders::ReminderDefaults { event_lead_minutes, block_lead_minutes, due_lead_minutes }
    dev::BackupStatus { off_reason, destinations, last_nightly_day, last_segment, alarms, pin_needed }
    dev::DestinationStatus { path, last_good_ms, last_attempt_ms, last_error, files, bytes }
    sync::Status {
        session, relay_host, push, last_synced_ms, unreachable_since_ms, paused_until_ms, queued, oldest_queued_ms,
        doomed, queue_large, head, board_seq, fingerprint, clock, halt, stops, alarms, banners, devices, rules, moving,
        ops, notices_unread, refusals_unread, warnings
    }
    sync::Head { seq, chain }
    sync::ClockStatus { skew_ms, warning, blocked, confirmed_until_ms }
    sync::SkipOffer { seq, here }
    sync::HaltView { kind, seq, author, author_name, author_fp, since_ms, code, skip_offer }
    sync::StopView { kind, since_ms, alarm, action }
    sync::DeviceRow { dev, name, key_fp, device_no, status, is_self, last_beat_ms, last_entry_ms, rules, bootstrap_seq }
    sync::Blocker { dev, name, key_fp, last_beat_ms, rules }
    sync::VersionStatus { version, blockers, override_vote }
    sync::RulesStatus { active, versions }
    sync::MovingView { host, home_gen, fence_seq, tries_left, locked_until_ms }
    sync::OpStatus { ticket, kind, stage, started_ms }
    sync::Banner { id, kind, seq, at_ms, author, author_name, author_fp, subject, subject_name, subject_fp, detail, acked }
    sync::AlarmRecord { id, kind, raised_ms, seq, author, code, evidence, resolved }
}

json_enum! {
    Mode { LocalOnly, Synced, KeyLost }
    PictureStatus { None, Ready, Failed { code } }
    PairState { Idle, ShowingCode, ShowSas { digits }, Registering, AskSas, Accepted, Joining, Done, Aborted { code } }
    SessionState { Offline, Connecting, Reconciling, Live, Rejoining }
    HaltKind { Crash { frame_hash }, Rules { version }, Commitment }
    StopKind {
        Evidence, Divergence, ForeignSigner, IdentityClone, Revoked { by_log }, LocalFault { code }, Stranded,
        Rebootstrap { after }, Closed, Rejoin
    }
    StopAction { RestoreTail, ReHome, Adopt, RePair, ReplaceDevice, UseThisCopy, Restart, ConfirmRejoin, Wait }
    SyncDeviceStatus { Current, Revoked }
    StatusWarning { RestoredCopy { entries }, ContinuityUnchecked { from }, BasedOnUnchecked { count } }
    BannerKind {
        DeviceAdded, DeviceRevoked, DeviceReinstated, KeysRotated, HistoryPurged, RecoveryChanged, Moved, Reset,
        Skipped, RulesUpgraded, RulesVote
    }
    BannerDetail {
        None, Purge { before_seq }, Recovery { key_fp }, Moved { host, home_gen }, Reset { target },
        Skipped { target, target_author }, Rules { version }
    }
    AlarmKind {
        RelayBehind, Fork, Counter, Unechoed, Withheld, ForeignSigner, IdentityClone, StateMismatch,
        SnapshotMismatch, ResetMismatch, SkippedFrame, RefusedFrame, RelayProtocol, BlobFailure, RestoredCopy
    }
    ForkSource { Welcome, PageHead, RepeatedEntry, BasedOn }
    Evidence {
        RelayBehind { relay_head, relay_last_ctr, local_head, ack },
        Fork { local_chain, relay_chain, source },
        Counter { ctr, expected },
        Unechoed { ack_frame_hash, ack_chain, log_frame_hash, log_chain },
        Withheld { relay_head, claimed_ctr, cursor, missing_from, missing_to, counters },
        ForeignSigner { ctr },
        IdentityClone { session, ctrs },
        Mismatch { groups },
        Frame { frame_hash },
        Request { request },
        Blob { blob },
        RestoredCopy { entries }
    }
}

/// `open`'s mode word (bridge.md §11.3).
pub(crate) fn mode_word(m: Mode) -> &'static str {
    match m {
        Mode::LocalOnly => "local",
        Mode::Synced => "synced",
        Mode::KeyLost => "key_lost",
    }
}

/// The change counters with every field (bridge.md §11.2, device.md §17.3).
pub(crate) fn changes(c: &dev::Changes) -> Value {
    serde_json::json!({
        "any": c.any, "view": c.view, "status": c.status, "notices": c.notices, "banners": c.banners,
        "overlay": c.overlay, "weather": c.weather, "picture": c.picture, "backup": c.backup,
        "pairing": c.pairing, "ops": c.ops,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn snake_case_as_11_4_1() {
        assert_eq!(snake("LocalOnly"), "local_only");
        assert_eq!(snake("ShowSas"), "show_sas");
        assert_eq!(snake("Idle"), "idle");
    }

    // BRIDGE-JNI-006: one value of each shape.
    #[test]
    fn the_rule_of_11_4_1() {
        assert_eq!(Mode::KeyLost.to_json(), Some(json!("key_lost")));
        assert_eq!(PairState::Aborted { code: "pair/x" }.to_json(), Some(json!({"aborted": {"code": "pair/x"}})));
        assert_eq!(StopKind::Revoked { by_log: true }.to_json(), Some(json!({"revoked": {"by_log": true}})));
        assert_eq!(None::<u64>.to_json(), None);
        assert_eq!([0xab_u8, 0x01].to_json(), Some(json!("ab01")));
        let head = sync::Head { seq: 3, chain: [0x11; 32] };
        assert_eq!(head.to_json(), Some(json!({"seq": 3, "chain": "11".repeat(32)})));
        let b = dev::BackupStatus {
            off_reason: None,
            destinations: Vec::new(),
            last_nightly_day: chrono::NaiveDate::from_ymd_opt(2026, 11, 29),
            last_segment: Some(("seg".into(), 4)),
            alarms: vec!["backup/x"],
            pin_needed: None,
            ..Default::default()
        };
        assert_eq!(
            b.to_json(),
            Some(json!({"destinations": [], "last_nightly_day": "2026-11-29", "last_segment": ["seg", 4], "alarms": ["backup/x"]}))
        );
    }
}

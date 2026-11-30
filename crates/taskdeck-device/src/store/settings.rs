//! The per-device settings record of `device.tdk` (kind 12; device.md §16),
//! in the canonical encoding (`core.md` §4.2) with its defaults (§4.3).
//!
//! The store reads and writes the fields it owns itself: `device_name`,
//! `log_floor` and `floor_chain` (§7.3), `minter` (§8.3) and
//! `history_complete` (§15.7). The other fields of the table are carried
//! verbatim in `other`, checked only by name and by being absent at their
//! default where the table gives one, until the tasks that own them read
//! them (finding f2-4).

use std::collections::BTreeMap;

use serde_json::{Map, Number, Value};
use taskdeck_core::ids::IdMinter;
use zeroize::{Zeroize, Zeroizing};

use super::codec::{RECORD_FORMAT, err, fmt};
use super::rjson::RECORD_RANGE;
use crate::DeviceError;

/// `device.tdk` / `device.json` (device.md §16, §22).
pub const SETTINGS_MAX: usize = 1_048_576;

/// The fields of §16 that the store carries without reading.
const OTHER_FIELDS: &[&str] = &[
    "added_here",
    "backup",
    "look",
    "named",
    "own_place",
    "quarantined",
    "reminders",
    "requests",
    "weather_source",
];

const MAX_INT: u64 = (1 << 53) - 1;

/// A relay token and capability stored for one host (device.md §10.3, §16
/// `tokens`). The token is opaque (SEAL-KEY-015), held zeroizing, and never
/// printed: `Debug` shows its host, generation and `push` only (DEV-NET-005).
#[derive(Clone, PartialEq, Eq)]
pub struct RelayToken {
    pub host: String,
    pub generation: u32,
    /// Absent until the device has learned the relay's capability.
    pub push: Option<bool>,
    pub token: Zeroizing<String>,
}

impl std::fmt::Debug for RelayToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayToken").field("host", &self.host).field("gen", &self.generation).field("push", &self.push).finish_non_exhaustive()
    }
}

/// The backup-read token of `backup.read_token` (device.md §15.4, §16): a
/// role-2 token for one epoch, held zeroizing, never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct ReadToken {
    pub epoch: u32,
    pub token: Zeroizing<String>,
}

impl std::fmt::Debug for ReadToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadToken").field("epoch", &self.epoch).finish_non_exhaustive()
    }
}

/// At most 4 tokens (device.md §16).
const TOKENS_MAX: usize = 4;

/// The record of `device.tdk` (device.md §16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSettings {
    pub device_name: String,
    /// Default 1.
    pub log_floor: u64,
    pub floor_chain: Option<[u8; 32]>,
    pub minter: Option<IdMinter>,
    /// Default `false`.
    pub history_complete: bool,
    /// Default `[]`; ascending by host, distinct.
    pub tokens: Vec<RelayToken>,
    /// `backup.read_token` (§15.4), kept out of `other` so that it is held
    /// zeroizing; the rest of `backup` is in `other`.
    pub read_token: Option<ReadToken>,
    /// `resubmit` (§18.4): a re-pair's resubmit into this identity, until
    /// its report is durable.
    pub resubmit: Option<Resubmit>,
    /// `set_aside` (§18.2, §18.4): the folder the local board was moved
    /// into, until the user has acknowledged it.
    pub set_aside: Option<String>,
    /// `last_synced_ms` (§17.4): the wall clock of the newest confirmed sync.
    pub last_synced_ms: Option<u64>,
    /// `create_source` (§18.1 step 7): what step 10 does, for a pending
    /// create's `resume_create`; removed at the activation.
    pub create_source: Option<CreateSourceKind>,
    /// Every other field of the table, by name, as written.
    pub other: BTreeMap<String, Value>,
}

/// `device.tdk`'s `resubmit` (device.md §16, §18.4): the old identity's
/// directory name, and, once the commands of this directory's `unsent.tdk`
/// were handed to the engine, the outbox's highest `order` just before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resubmit {
    pub from: String,
    pub order: Option<u64>,
}

/// `device.tdk`'s `create_source` (device.md §16, §18.1 step 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateSourceKind {
    Empty,
    ThisFolder,
    Folder,
    CurrentBoard,
}

impl CreateSourceKind {
    fn text(self) -> &'static str {
        match self {
            CreateSourceKind::Empty => "empty",
            CreateSourceKind::ThisFolder => "this_folder",
            CreateSourceKind::Folder => "folder",
            CreateSourceKind::CurrentBoard => "current_board",
        }
    }

    fn parse(t: &str) -> Option<CreateSourceKind> {
        [CreateSourceKind::Empty, CreateSourceKind::ThisFolder, CreateSourceKind::Folder, CreateSourceKind::CurrentBoard]
            .into_iter()
            .find(|k| k.text() == t)
    }
}

/// A folder name written by the device itself: 1 to 96 bytes of `[a-z0-9-]`.
pub(crate) fn dir_name_ok(n: &str) -> bool {
    (1..=96).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl DeviceSettings {
    /// A new identity's settings: the name, `log_floor` 1, no floor chain.
    pub fn new(device_name: &str) -> DeviceSettings {
        DeviceSettings {
            device_name: device_name.to_string(),
            log_floor: 1,
            floor_chain: None,
            minter: None,
            history_complete: false,
            tokens: Vec::new(),
            read_token: None,
            resubmit: None,
            set_aside: None,
            last_synced_ms: None,
            create_source: None,
            other: BTreeMap::new(),
        }
    }

    /// `requests` (§16, §10.8): `(utc_day, count)`, or `None` when absent
    /// or not of the table's form (then the count starts from this process's).
    pub fn requests(&self) -> Option<(u64, u32)> {
        let o = self.other.get("requests")?.as_object()?;
        if o.len() != 2 {
            return None;
        }
        let count = o.get("count")?.as_u64().filter(|c| *c <= 1_000_000)?;
        let day = o.get("day")?.as_u64().filter(|d| *d <= MAX_INT)?;
        Some((day, u32::try_from(count).ok()?))
    }

    /// Replaces `requests` (§16); a count above the table's range is held at it.
    pub fn set_requests(&mut self, day: u64, count: u32) {
        let mut o = Map::new();
        o.insert("count".into(), Value::Number(Number::from(count.min(1_000_000))));
        o.insert("day".into(), Value::Number(Number::from(day.min(MAX_INT))));
        self.other.insert("requests".into(), Value::Object(o));
    }

    fn to_value(&self) -> Result<Value, DeviceError> {
        let mut m = Map::new();
        for (k, v) in &self.other {
            if !OTHER_FIELDS.contains(&k.as_str()) {
                return Err(err(RECORD_RANGE));
            }
            m.insert(k.clone(), v.clone());
        }
        if let Some(t) = &self.read_token {
            if t.epoch == 0 || !(1..=512).contains(&t.token.len()) || !t.token.bytes().all(|b| b.is_ascii_graphic()) {
                return Err(err(RECORD_RANGE));
            }
            let mut o = Map::new();
            o.insert("epoch".into(), Value::Number(Number::from(t.epoch)));
            o.insert("token".into(), Value::String(t.token.to_string()));
            match m.entry("backup") {
                serde_json::map::Entry::Occupied(mut e) => match e.get_mut() {
                    Value::Object(b) => {
                        b.insert("read_token".into(), Value::Object(o));
                    }
                    _ => return Err(err(RECORD_RANGE)),
                },
                serde_json::map::Entry::Vacant(e) => {
                    let mut b = Map::new();
                    b.insert("read_token".into(), Value::Object(o));
                    e.insert(Value::Object(b));
                }
            }
        }
        m.insert("device_name".into(), Value::String(self.device_name.clone()));
        if self.log_floor != 1 {
            if self.log_floor > MAX_INT {
                return Err(err(RECORD_RANGE));
            }
            m.insert("log_floor".into(), Value::Number(Number::from(self.log_floor)));
        }
        if let Some(c) = &self.floor_chain {
            m.insert("floor_chain".into(), Value::String(c.iter().map(|b| format!("{b:02x}")).collect()));
        }
        if self.history_complete {
            m.insert("history_complete".into(), Value::Bool(true));
        }
        if let Some(mi) = &self.minter {
            if mi.next_item > MAX_INT || mi.next_block > MAX_INT {
                return Err(err(RECORD_RANGE));
            }
            let mut o = Map::new();
            o.insert("block".into(), Value::Number(Number::from(mi.next_block)));
            o.insert("device_no".into(), Value::Number(Number::from(mi.device_no)));
            o.insert("item".into(), Value::Number(Number::from(mi.next_item)));
            m.insert("minter".into(), Value::Object(o));
        }
        if let Some(r) = &self.resubmit {
            if !dir_name_ok(&r.from) || r.order.is_some_and(|o| o > MAX_INT) {
                return Err(err(RECORD_RANGE));
            }
            let mut o = Map::new();
            o.insert("from".into(), Value::String(r.from.clone()));
            if let Some(n) = r.order {
                o.insert("order".into(), Value::Number(Number::from(n)));
            }
            m.insert("resubmit".into(), Value::Object(o));
        }
        if let Some(a) = &self.set_aside {
            if !dir_name_ok(a) {
                return Err(err(RECORD_RANGE));
            }
            m.insert("set_aside".into(), Value::String(a.clone()));
        }
        if let Some(t) = self.last_synced_ms {
            if t > MAX_INT {
                return Err(err(RECORD_RANGE));
            }
            m.insert("last_synced_ms".into(), Value::Number(Number::from(t)));
        }
        if let Some(k) = self.create_source {
            m.insert("create_source".into(), Value::String(k.text().into()));
        }
        if !self.tokens.is_empty() {
            if self.tokens.len() > TOKENS_MAX || self.tokens.windows(2).any(|w| w[0].host >= w[1].host) {
                return Err(err(RECORD_RANGE));
            }
            let mut a = Vec::with_capacity(self.tokens.len());
            for t in &self.tokens {
                if !token_ok(&t.host, &t.token) {
                    return Err(err(RECORD_RANGE));
                }
                let mut o = Map::new();
                o.insert("gen".into(), Value::Number(Number::from(t.generation)));
                o.insert("host".into(), Value::String(t.host.clone()));
                if let Some(p) = t.push {
                    o.insert("push".into(), Value::Bool(p));
                }
                o.insert("token".into(), Value::String(t.token.to_string()));
                a.push(Value::Object(o));
            }
            m.insert("tokens".into(), Value::Array(a));
        }
        Ok(Value::Object(m))
    }

    /// The token stored for `host`, if any.
    pub fn token(&self, host: &str) -> Option<&RelayToken> {
        self.tokens.iter().find(|t| t.host == host)
    }

    /// Stores `t`, replacing the token of its host (ascending by host). A
    /// fifth host replaces the first host other than `t`'s (device.md §16:
    /// at most 4).
    pub fn put_token(&mut self, t: RelayToken) {
        self.tokens.retain(|x| x.host != t.host);
        if self.tokens.len() >= TOKENS_MAX {
            self.tokens.remove(0);
        }
        let at = self.tokens.partition_point(|x| x.host < t.host);
        self.tokens.insert(at, t);
    }

    /// The canonical bytes (device.md §16), zeroizing: they may hold tokens.
    pub fn to_bytes(&self) -> Result<Zeroizing<Vec<u8>>, DeviceError> {
        let mut v = self.to_value()?;
        let b = taskdeck_core::canon::encode(&v).map_err(|_| err(RECORD_RANGE));
        wipe_tokens(&mut v);
        let b = Zeroizing::new(b?);
        if b.len() > SETTINGS_MAX { Err(err(RECORD_RANGE)) } else { Ok(b) }
    }

    /// Reads the record: canonical bytes (which also refuses a field written
    /// at its default), the fields the store reads checked against the table,
    /// no field the table lacks; else `device/record_format`.
    pub fn from_bytes(b: &[u8]) -> Result<DeviceSettings, DeviceError> {
        let mut v = taskdeck_core::canon::parse(b, SETTINGS_MAX).map_err(|_| err(RECORD_FORMAT))?;
        let r = Self::from_value(&v);
        wipe_tokens(&mut v);
        r
    }

    fn from_value(v: &Value) -> Result<DeviceSettings, DeviceError> {
        let m = v.as_object().ok_or_else(fmt)?;
        let mut s = DeviceSettings::new("");
        let mut name = None;
        for (k, v) in m {
            match k.as_str() {
                "device_name" => name = Some(v.as_str().ok_or_else(fmt)?.to_string()),
                "log_floor" => {
                    let n = v.as_u64().filter(|n| *n <= MAX_INT && *n != 1).ok_or_else(fmt)?;
                    s.log_floor = n;
                }
                "floor_chain" => {
                    let t = v.as_str().ok_or_else(fmt)?.as_bytes();
                    if t.len() != 64 {
                        return Err(fmt());
                    }
                    let nib = |c: u8| match c {
                        b'0'..=b'9' => Ok(c - b'0'),
                        b'a'..=b'f' => Ok(c - b'a' + 10),
                        _ => Err(fmt()),
                    };
                    let mut c = [0u8; 32];
                    for (i, o) in c.iter_mut().enumerate() {
                        *o = (nib(t[2 * i])? << 4) | nib(t[2 * i + 1])?;
                    }
                    s.floor_chain = Some(c);
                }
                "history_complete" => {
                    if v.as_bool() != Some(true) {
                        return Err(fmt());
                    }
                    s.history_complete = true;
                }
                "minter" => {
                    let o = v.as_object().filter(|o| o.len() == 3).ok_or_else(fmt)?;
                    let get = |k: &str| o.get(k).and_then(Value::as_u64).filter(|n| *n <= MAX_INT).ok_or_else(fmt);
                    let device_no = u16::try_from(get("device_no")?).ok().filter(|n| (1..=8191).contains(n));
                    s.minter = Some(IdMinter {
                        device_no: device_no.ok_or_else(fmt)?,
                        next_item: get("item")?,
                        next_block: get("block")?,
                    });
                }
                "tokens" => {
                    let a = v.as_array().filter(|a| !a.is_empty() && a.len() <= TOKENS_MAX).ok_or_else(fmt)?;
                    for t in a {
                        let o = t.as_object().ok_or_else(fmt)?;
                        let push = match o.get("push") {
                            None => None,
                            Some(p) => Some(p.as_bool().ok_or_else(fmt)?),
                        };
                        if o.len() != 3 + usize::from(push.is_some()) {
                            return Err(fmt());
                        }
                        let generation = o.get("gen").and_then(Value::as_u64).and_then(|g| u32::try_from(g).ok()).ok_or_else(fmt)?;
                        let host = o.get("host").and_then(Value::as_str).ok_or_else(fmt)?.to_string();
                        let token = Zeroizing::new(o.get("token").and_then(Value::as_str).ok_or_else(fmt)?.to_string());
                        if !token_ok(&host, &token) || s.tokens.last().is_some_and(|l| l.host >= host) {
                            return Err(fmt());
                        }
                        s.tokens.push(RelayToken { host, generation, push, token });
                    }
                }
                "backup" => {
                    let mut b = v.as_object().ok_or_else(fmt)?.clone();
                    if let Some(t) = b.remove("read_token") {
                        let o = t.as_object().filter(|o| o.len() == 2).ok_or_else(fmt)?;
                        let epoch = o.get("epoch").and_then(Value::as_u64).and_then(|g| u32::try_from(g).ok()).filter(|e| *e >= 1);
                        let token = Zeroizing::new(o.get("token").and_then(Value::as_str).ok_or_else(fmt)?.to_string());
                        if !(1..=512).contains(&token.len()) || !token.bytes().all(|b| b.is_ascii_graphic()) {
                            return Err(fmt());
                        }
                        s.read_token = Some(ReadToken { epoch: epoch.ok_or_else(fmt)?, token });
                    }
                    if !b.is_empty() {
                        s.other.insert("backup".into(), Value::Object(b));
                    }
                }
                "resubmit" => {
                    let o = v.as_object().ok_or_else(fmt)?;
                    let from = o.get("from").and_then(Value::as_str).filter(|f| dir_name_ok(f)).ok_or_else(fmt)?.to_string();
                    let order = match o.get("order") {
                        None => None,
                        Some(n) => Some(n.as_u64().filter(|n| *n <= MAX_INT).ok_or_else(fmt)?),
                    };
                    if o.len() != 1 + usize::from(order.is_some()) {
                        return Err(fmt());
                    }
                    s.resubmit = Some(Resubmit { from, order });
                }
                "set_aside" => {
                    s.set_aside = Some(v.as_str().filter(|a| dir_name_ok(a)).ok_or_else(fmt)?.to_string());
                }
                "create_source" => {
                    s.create_source = Some(v.as_str().and_then(CreateSourceKind::parse).ok_or_else(fmt)?);
                }
                "last_synced_ms" => {
                    s.last_synced_ms = Some(v.as_u64().filter(|n| *n <= MAX_INT).ok_or_else(fmt)?);
                }
                k if OTHER_FIELDS.contains(&k) => {
                    s.other.insert(k.to_string(), v.clone());
                }
                _ => return Err(fmt()),
            }
        }
        s.device_name = name.ok_or_else(fmt)?;
        Ok(s)
    }
}

/// A host of `seal.md` §5.4 and an ASCII token of 1 to 512 bytes (§16).
fn token_ok(host: &str, token: &str) -> bool {
    taskdeck_seal::relay_origin(host).is_ok() && (1..=512).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_graphic())
}

/// Overwrites the token strings of a settings value before it is dropped.
fn wipe_tokens(v: &mut Value) {
    if let Some(Value::String(s)) = v.get_mut("backup").and_then(|b| b.get_mut("read_token")).and_then(|t| t.get_mut("token")) {
        s.zeroize();
    }
    if let Some(Value::Array(a)) = v.get_mut("tokens") {
        for t in a {
            if let Some(Value::String(s)) = t.get_mut("token") {
                s.zeroize();
            }
        }
    }
}

/// The element-wise maximum of two minters (device.md §8.3).
pub(crate) fn max_minter(a: Option<IdMinter>, b: Option<IdMinter>) -> Option<IdMinter> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(a), Some(b)) => Some(IdMinter {
            device_no: a.device_no.max(b.device_no),
            next_item: a.next_item.max(b.next_item),
            next_block: a.next_block.max(b.next_block),
        }),
    }
}

#[cfg(test)]
mod requests_tests {
    use super::*;

    /// §16 `backup.read_token` (§15.4): kept out of `other`, written inside
    /// `backup` beside its other fields, read back; never printed.
    #[test]
    fn read_token_round_trip() {
        let mut s = DeviceSettings::new("desk");
        s.other.insert("backup".into(), serde_json::json!({"last_nightly_day": "2026-11-30"}));
        s.read_token = Some(ReadToken { epoch: 3, token: Zeroizing::new("rt-secret".into()) });
        let bytes = s.to_bytes().unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.contains(r#""backup":{"last_nightly_day":"2026-11-30","read_token":{"epoch":3,"token":"rt-secret"}}"#), "{text}");
        let back = DeviceSettings::from_bytes(&bytes).unwrap();
        assert_eq!(back, s);
        assert!(!format!("{back:?}").contains("rt-secret"));
        // A token alone makes the object.
        let mut t = DeviceSettings::new("desk");
        t.read_token = Some(ReadToken { epoch: 1, token: Zeroizing::new("x".into()) });
        assert_eq!(DeviceSettings::from_bytes(&t.to_bytes().unwrap()).unwrap(), t);
    }

    /// §16 `resubmit`, `set_aside`, `last_synced_ms` (§18.4, §18.2, §17.4):
    /// written and read back; a shape the table lacks is refused.
    #[test]
    fn resubmit_set_aside_last_synced_round_trip() {
        let mut s = DeviceSettings::new("phone");
        s.resubmit = Some(Resubmit { from: "id-00ff-11ee".into(), order: None });
        s.set_aside = Some("local-20261130-101500".into());
        s.last_synced_ms = Some(1_796_000_000_000);
        let back = DeviceSettings::from_bytes(&s.to_bytes().unwrap()).unwrap();
        assert_eq!(back.resubmit, s.resubmit);
        assert_eq!(back.set_aside, s.set_aside);
        assert_eq!(back.last_synced_ms, s.last_synced_ms);
        s.resubmit = Some(Resubmit { from: "id-00ff-11ee".into(), order: Some(7) });
        let back = DeviceSettings::from_bytes(&s.to_bytes().unwrap()).unwrap();
        assert_eq!(back.resubmit.unwrap().order, Some(7));
        s.set_aside = Some("../up".into());
        assert!(s.to_bytes().is_err(), "a folder name the device does not write");
        for bad in [
            &br#"{"device_name":"p","resubmit":{"from":"a","x":1}}"#[..],
            br#"{"device_name":"p","resubmit":{"order":1}}"#,
            br#"{"device_name":"p","set_aside":"a/b"}"#,
            br#"{"device_name":"p","last_synced_ms":-1}"#,
        ] {
            assert!(DeviceSettings::from_bytes(bad).is_err(), "{}", String::from_utf8_lossy(bad));
        }
    }

    /// §16 `requests`, §10.8: `(utc_day, count)` written and read back in
    /// the record's canonical encoding; a value not of the table's form reads
    /// as absent.
    #[test]
    fn requests_round_trip() {
        let mut s = DeviceSettings::new("desk");
        assert_eq!(s.requests(), None);
        s.set_requests(20_421, 4_200);
        let back = DeviceSettings::from_bytes(&s.to_bytes().unwrap()).unwrap();
        assert_eq!(back.requests(), Some((20_421, 4_200)));
        assert_eq!(back, s);
        s.set_requests(20_422, 2_000_000);
        assert_eq!(s.requests(), Some((20_422, 1_000_000)), "held at the table's range");
        s.other.insert("requests".into(), serde_json::json!({"count": 5, "day": 1, "x": 0}));
        assert_eq!(s.requests(), None);
    }
}

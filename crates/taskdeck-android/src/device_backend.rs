//! The device backend (bridge.md §11.1, §21): the facade behind JNI, the page
//! facade the Rust rows of the route table read (§6), the `call` table (§11.4),
//! the Android key store (§11.5, §12.5) and the reminder records (§15.2).
//! `lib.rs` declares it behind `backend-device` and re-exports every item at
//! the path bridge.md §21 gives it.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use zeroize::Zeroizing;

use taskdeck_core::time::Instant;
use taskdeck_device::{Device, DeviceError, KeyStore, KeyStoreError, WeatherSource};

use crate::envelope::{self, Method, Reply, Request};
use crate::facade_json::{self, ToJson, hex};
use crate::strict::{self, MAX_SAFE, Obj};
use crate::{Backend, BridgeError, OpenConfig, Trust};

// ---------------------------------------------------------------- the clock

/// The device clock in whole milliseconds (bridge.md §6.4.1).
fn now_ms() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    }
}

fn instant(ms: i64) -> Instant {
    // The device clock is within `at_ms`'s range (`seal.md` §10.1); clamped,
    // `from_at_ms` always answers.
    Instant::from_at_ms(ms.clamp(0, 253_402_300_799_999)).expect("an at_ms in range")
}

// ---------------------------------------------------------------- the backend

/// The device backend: the facade and the request-key cache (bridge.md §11.3, §21).
#[derive(Clone)]
pub struct DeviceBackend {
    device: Device,
    page: PageFacade,
    keys: Arc<Mutex<KeyCache>>,
}

impl DeviceBackend {
    /// Opens the facade; the JSON is `open`'s result (bridge.md §11.3).
    pub fn open(config: &OpenConfig) -> Result<(Self, serde_json::Value), BridgeError> {
        let store = Arc::new(AndroidKeyStore::new(config.data_dir.clone()));
        Self::open_with(config, store)
    }

    /// `open` with a given key store (the tests' own, on the host).
    pub(crate) fn open_with(
        config: &OpenConfig,
        key_store: Arc<dyn KeyStore>,
    ) -> Result<(Self, serde_json::Value), BridgeError> {
        let zone = taskdeck_core::time::TableZone::new(config.zone.initial, config.zone.transitions.clone())
            .map_err(|_| BridgeError::code("bridge/zone"))?;
        let options = taskdeck_device::OpenOptions {
            data_dir: config.data_dir.clone(),
            platform: taskdeck_device::Platform::Android { api: config.api },
            key_store,
            zone: taskdeck_device::ZoneSource::Table(zone),
            trust: match config.trust {
                Trust::Platform => taskdeck_device::TrustRoots::Platform,
                Trust::Bundled => taskdeck_device::TrustRoots::Bundled,
            },
            build_id: config.build_id.clone(),
            default_device_name: config.device_name.clone(),
            #[cfg(feature = "test-trust")]
            clock: None,
            #[cfg(feature = "test-trust")]
            files: None,
        };
        let (device, report) = taskdeck_device::Device::open(options).map_err(facade_error)?;
        let warnings: Vec<Value> = report.warnings.iter().map(|w| Value::String(warning_word(w).into())).collect();
        let identity = match &report.identity {
            None => Value::Null,
            Some(i) => json!({
                "board_id": hex(&i.board_id),
                "dev": hex(&i.dev),
                "device_name": i.device_name,
                "relay_address": i.relay_address,
                "key_fp": i.key_fp,
            }),
        };
        let result = json!({
            "ok": true,
            "mode": facade_json::mode_word(report.mode),
            "warnings": warnings,
            "identity": identity,
        });
        let page = PageFacade { device: device.clone() };
        Ok((DeviceBackend { device, page, keys: Arc::new(Mutex::new(KeyCache::default())) }, result))
    }
}

/// An `OpenWarning` variant in snake case (bridge.md §11.3).
fn warning_word(w: &taskdeck_device::OpenWarning) -> &'static str {
    use taskdeck_device::OpenWarning as W;
    match w {
        W::FolderLocked => "folder_locked",
        W::FolderUnlockable => "folder_unlockable",
        W::TornTail { .. } => "torn_tail",
        W::BadTail { .. } => "bad_tail",
        W::Quarantined { .. } => "quarantined",
        W::SetAside { .. } => "set_aside",
        W::PendingCreate => "pending_create",
        W::SubscriptionsFrozen => "subscriptions_frozen",
    }
}

/// A facade error as a bridge error (bridge.md §11.4: its code, its message).
fn facade_error(e: DeviceError) -> BridgeError {
    BridgeError { code: e.code, message: e.message }
}

/// The replies of the last 1,024 verbs that carried a request key, in
/// insertion order (bridge.md §6.3, BRIDGE-VERB-003).
#[derive(Default)]
struct KeyCache {
    order: VecDeque<String>,
    replies: HashMap<String, Reply>,
}

/// The verb replies held by request key (bridge.md §18).
const HELD_REPLIES: usize = 1_024;

impl KeyCache {
    fn get(&self, key: &str) -> Option<Reply> {
        self.replies.get(key).cloned()
    }

    fn hold(&mut self, key: String, reply: Reply) {
        if self.replies.insert(key.clone(), reply).is_none() {
            self.order.push_back(key);
        }
        while self.order.len() > HELD_REPLIES {
            if let Some(old) = self.order.pop_front() {
                self.replies.remove(&old);
            }
        }
    }
}

// ---------------------------------------------------------------- the page facade

/// What the page's routes read from the facade (bridge.md §6, §21): exactly
/// the methods of §6.2 and §6.3, plus `changes` (BRIDGE-ROUTE-003).
#[derive(Clone)]
pub struct PageFacade {
    device: Device,
}

/// What a facade call not built yet answers (notes j1-2): never the call.
fn not_built() -> DeviceError {
    DeviceError { code: "bridge/not_built", status: None, message: None }
}

impl PageFacade {
    /// The `/api/state` body: the snapshot JSON of `core.md` §14.3 (bridge.md §6.4.1, §21).
    pub fn answer_snapshot(&self, from: chrono::NaiveDate, days: u32, now_ms: i64) -> serde_json::Value {
        self.device.view().answer_snapshot(from, days, instant(now_ms))
    }

    /// Today in the device's zone at `now_ms` (bridge.md §6.4.1, §21).
    pub fn today(&self, now_ms: i64) -> chrono::NaiveDate {
        let view = self.device.view();
        taskdeck_core::time::local_day(instant(now_ms), view.zone())
    }

    /// The weather route's body (bridge.md §6.4.2): the report as today,
    /// then `for`, `via` and `here` (with `"at": null`, which the shell fills).
    pub fn weather(&self) -> Option<serde_json::Value> {
        let view = self.device.view();
        let (report, _fetched, source) = view.weather()?;
        let mut body = serde_json::to_value(report).ok()?;
        let here = match self.weather_place().1 {
            Some(home) => json!({ "latitude": hundredths(home.lat), "longitude": hundredths(home.lon), "at": null }),
            None => Value::Null,
        };
        let m = body.as_object_mut()?;
        m.insert("for".into(), Value::from(if source == WeatherSource::Own { "here" } else { "desk" }));
        m.insert("via".into(), Value::from("phone"));
        m.insert("here".into(), here);
        Some(body)
    }

    /// The weather place (bridge.md §6.4.5).
    pub fn weather_place(&self) -> (taskdeck_device::WeatherSource, Option<taskdeck_core::board::Home>) {
        self.device.weather_place()
    }

    /// The id of the picture shown (bridge.md §7.4).
    pub fn picture_id(&self) -> Option<String> {
        self.device.view().picture().map(|p| p.id)
    }

    /// The `look` bytes of the picture shown, when its id is `id` (bridge.md §7.4, §11.2).
    fn picture_bytes(&self, id: &str) -> Option<Arc<Vec<u8>>> {
        self.device.view().picture().filter(|p| p.id == id).map(|p| p.jpeg)
    }

    /// Submits an intent given as JSON (bridge.md §6.3).
    pub fn submit_json(&self, text: &str) -> Result<taskdeck_device::Submitted, taskdeck_device::DeviceError> {
        self.device.submit_json(text)
    }

    /// Sets the look dials (bridge.md §6.4.3). The facade's call is not built
    /// (`device` task 7): answered `bridge/not_built` without calling it.
    pub fn set_look_dials(&self, _blur: u8, _light: u8) -> Result<Option<String>, taskdeck_device::DeviceError> {
        Err(not_built())
    }

    /// Sets the phone's own picture (bridge.md §6.4.4). Not built, as above.
    pub fn set_own_picture(&self, _bytes: Vec<u8>) -> Result<Option<String>, taskdeck_device::DeviceError> {
        Err(not_built())
    }

    /// Clears the phone's own picture (bridge.md §6.4.4). Not built, as above.
    pub fn clear_own_picture(&self) -> Result<Option<String>, taskdeck_device::DeviceError> {
        Err(not_built())
    }

    /// Dismisses a notice (bridge.md §6.4.6).
    pub fn dismiss_notice(&self, seq: u64, index: u32) -> Result<(), taskdeck_device::DeviceError> {
        self.device.dismiss_notice(seq, index)
    }

    /// The pending notes merge (bridge.md §6.4.6).
    pub fn notes_merge(&self) -> Option<taskdeck_device::NotesMerge> {
        self.device.notes_merge()
    }

    /// Resolves the notes merge (bridge.md §6.4.6).
    pub fn resolve_notes(&self, text: String) -> Result<taskdeck_device::Submitted, taskdeck_device::DeviceError> {
        self.device.resolve_notes(text)
    }

    /// Discards the notes draft (bridge.md §6.4.6).
    pub fn discard_notes_draft(&self) -> Result<(), taskdeck_device::DeviceError> {
        self.device.discard_notes_draft()
    }

    /// The change counters (bridge.md §11.2).
    pub fn changes(&self) -> taskdeck_device::Changes {
        self.device.changes()
    }
}

/// An integer in hundredths as a JSON number with at most two decimals,
/// written from the integer exactly (bridge.md §6.4.2: `5237` → `52.37`).
fn hundredths(v: i32) -> Value {
    // Division is correctly rounded, and the shortest form of the nearest
    // double to `v / 100` is the two-decimal text itself.
    Value::from(f64::from(v) / 100.0)
}

// ---------------------------------------------------------------- the routes

const NO_ROUTE: &str = "No such page.";
const VERB_REFUSED: &str = "That is not something this phone can do.";
const BAD_COMMAND: &str = "Could not read the command.";
const NOT_BUILT_PICTURE: &str = "Pictures are not available on this phone yet.";
const BAD_BODY: &str = "Could not read that request.";

/// The 17 verbs of bridge.md §6.3 (BRIDGE-VERB-001).
pub(crate) const VERBS: [&str; 17] = [
    "move_block",
    "set_notes",
    "complete",
    "restore",
    "delete",
    "add_block",
    "remove_block",
    "rename",
    "set_deadline",
    "set_severity",
    "set_horizon",
    "set_estimate",
    "unplan",
    "set_repeat",
    "quick_add",
    "create",
    "reflow",
];

/// A facade error as the page's reply, by the first matching row of
/// bridge.md §6.5 (BRIDGE-ROUTE-007).
pub(crate) fn map_error(e: &DeviceError) -> Reply {
    let code = e.code;
    if let (true, Some(status), Some(message)) = (code.starts_with("core/"), e.status, &e.message) {
        return Reply::error(status, message);
    }
    let (status, message): (u16, String) = match code {
        "engine/not_joined" => (503, "This phone is still joining the board. Try again in a moment.".into()),
        "engine/revoked" => (409, "This phone was removed from the board. Open Devices to pair it again.".into()),
        "engine/clock_unconfirmed" => (409, "The phone's clock looks wrong. Open Devices to confirm it.".into()),
        "engine/trial_panic" => (500, "TaskDeck could not do that: it hit a fault, and nothing was changed.".into()),
        c if c.starts_with("core/") => (409, format!("TaskDeck refused that (`{c}`).")),
        "device/write_failed" => (500, "TaskDeck could not save that. Nothing was changed.".into()),
        "device/needs_sync" => (400, "Pair this phone with the board first; then it can keep a picture of its own.".into()),
        "device/picture_too_large" => (400, "That request is too large.".into()),
        "device/picture_format" | "device/picture_decode" => (400, "That file is not a picture this can read.".into()),
        "device/closed" | "device/wrong_mode" => (503, "TaskDeck's board is not open. Close the app and open it again.".into()),
        "bridge/not_built" => (503, NOT_BUILT_PICTURE.into()),
        c => (500, format!("TaskDeck could not do that (`{c}`).")),
    };
    Reply::error(status, &message)
}

/// The 200 of a verb (bridge.md §6.3, BRIDGE-VERB-002): `ok`, `version`, then
/// `id`, `session` and `moved` exactly when the compile step's reply has them.
fn verb_reply(s: &taskdeck_device::Submitted) -> Reply {
    let mut m = serde_json::Map::new();
    m.insert("ok".into(), Value::Bool(true));
    m.insert("version".into(), Value::from(s.view_version));
    if let Some(id) = s.reply.id {
        m.insert("id".into(), Value::from(id));
    }
    if let Some(session) = s.reply.session {
        m.insert("session".into(), Value::from(session));
    }
    if let Some(moved) = s.reply.moved {
        m.insert("moved".into(), Value::from(moved));
    }
    Reply::ok(Value::Object(m))
}

/// A route body strictly parsed as an object.
fn body_obj(r: &Request) -> Option<Obj> {
    strict::parse(r.body.as_deref()?).and_then(Obj::new)
}

impl DeviceBackend {
    /// Row 1, `GET /api/state` (bridge.md §6.4.1).
    fn state(&self, r: &Request) -> Reply {
        let now = now_ms();
        let from = match envelope::lookup(&r.query, "from") {
            None => self.page.today(now),
            Some(text) => match chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d") {
                Ok(d) if (1970..=9999).contains(&chrono::Datelike::year(&d)) => d,
                _ => return Reply::error(400, &format!("`from` should be a date like 2026-09-04, not `{text}`.")),
            },
        };
        let days = match envelope::lookup(&r.query, "days") {
            None => 1,
            Some(text) => match text.parse::<u32>() {
                Ok(n) => n.clamp(1, 31),
                Err(_) => return Reply::error(400, &format!("`days` should be a number, not `{text}`.")),
            },
        };
        Reply::ok(self.page.answer_snapshot(from, days, now))
    }

    /// Row 2, `GET /api/weather` (bridge.md §6.4.2).
    fn weather(&self) -> Reply {
        match self.page.weather() {
            Some(body) => Reply::ok(body),
            None => Reply::error(503, "No forecast yet. TaskDeck fetches one when it starts and every ten minutes after."),
        }
    }

    /// Row 3, `POST /api/command` (bridge.md §6.3).
    fn command(&self, r: &Request) -> Reply {
        let Some(text) = r.body.as_deref() else { return Reply::error(400, BAD_COMMAND) };
        let Some(Value::Object(m)) = strict::parse(text) else { return Reply::error(400, BAD_COMMAND) };
        match m.get("op") {
            Some(Value::String(op)) if VERBS.contains(&op.as_str()) => {}
            _ => return Reply::error(403, VERB_REFUSED),
        }
        if let Some(key) = &r.request_key {
            let held = self.keys.lock().unwrap_or_else(|p| p.into_inner()).get(key);
            if let Some(reply) = held {
                return reply;
            }
        }
        let reply = match self.page.submit_json(text) {
            Ok(s) => verb_reply(&s),
            Err(e) => map_error(&e),
        };
        if let Some(key) = r.request_key.as_ref().filter(|_| (200..300).contains(&reply.status)) {
            self.keys.lock().unwrap_or_else(|p| p.into_inner()).hold(key.clone(), reply.clone());
        }
        reply
    }

    /// Row 4, `POST /api/look` (bridge.md §6.4.3): the body checked, then the
    /// facade's call, which is not built, answered without calling it.
    fn look(&self, r: &Request) -> Reply {
        let dials = body_obj(r).and_then(|mut o| {
            let blur = o.int("blur", 0, i64::from(u32::MAX))?;
            let light = o.int("light", 0, i64::from(u32::MAX))?;
            Some((blur.min(100) as u8, light.min(100) as u8))
        });
        match dials {
            None => Reply::error(400, "That is not a pair of dials."),
            Some((blur, light)) => match self.page.set_look_dials(blur, light) {
                Ok(id) => Reply::ok(json!({ "ok": true, "id": id, "kept": id.is_some() })),
                Err(e) => map_error(&e),
            },
        }
    }

    /// Row 5, `POST /api/background` (bridge.md §6.4.4): the checks of its
    /// table, then the facade's call, not built, answered without calling it.
    fn background(&self, r: &Request) -> Reply {
        const FORMAT: &str = "That file is not a picture this can read.";
        let result = match (&r.body_b64, r.clear, &r.body) {
            (None, true, None) => self.page.clear_own_picture(),
            (Some(b64), false, None) => {
                match envelope::decoded_len(b64) {
                    Some(n) if (1..=6_291_456).contains(&n) => {}
                    _ => return Reply::error(400, "That request is too large."),
                }
                use base64::Engine as _;
                let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) else {
                    return Reply::error(400, FORMAT);
                };
                if bytes.len() < 3 || bytes[..3] != [0xff, 0xd8, 0xff] {
                    return Reply::error(400, FORMAT);
                }
                self.page.set_own_picture(bytes)
            }
            _ => return Reply::error(400, FORMAT),
        };
        match result {
            Ok(id) => Reply::ok(json!({ "ok": true, "id": id })),
            Err(e) => map_error(&e),
        }
    }

    /// Row 8, `POST /api/notice` (bridge.md §6.4.6).
    fn notice(&self, r: &Request) -> Reply {
        let pair = body_obj(r).and_then(|mut o| {
            let seq = o.int("seq", 0, MAX_SAFE)? as u64;
            let index = o.int("index", 0, MAX_SAFE)?;
            o.done()?;
            Some((seq, index))
        });
        let Some((seq, index)) = pair else { return Reply::error(400, BAD_BODY) };
        // An index past `u32` names no record: not an error (§6.4.6).
        let Ok(index) = u32::try_from(index) else { return Reply::ok(json!({ "ok": true })) };
        match self.page.dismiss_notice(seq, index) {
            Ok(()) => Reply::ok(json!({ "ok": true })),
            Err(e) => map_error(&e),
        }
    }

    /// Row 9, `GET /api/notes_merge` (bridge.md §6.4.6).
    fn notes_merge(&self) -> Reply {
        let merge = match self.page.notes_merge() {
            None => Value::Null,
            Some(m) => json!({ "mine": m.mine, "theirs": m.theirs, "base": m.base_rev, "current": m.current_rev }),
        };
        Reply::ok(json!({ "merge": merge }))
    }

    /// Row 10, `POST /api/notes_resolve` (bridge.md §6.4.6): answered as row 3.
    fn notes_resolve(&self, r: &Request) -> Reply {
        let text = body_obj(r).and_then(|mut o| {
            let t = o.str("text")?;
            o.done()?;
            Some(t)
        });
        let Some(text) = text else { return Reply::error(400, BAD_BODY) };
        match self.page.resolve_notes(text) {
            Ok(s) => verb_reply(&s),
            Err(e) => map_error(&e),
        }
    }

    /// Row 11, `POST /api/notes_discard` (bridge.md §6.4.6).
    fn notes_discard(&self, r: &Request) -> Reply {
        if body_obj(r).and_then(Obj::done).is_none() {
            return Reply::error(400, BAD_BODY);
        }
        match self.page.discard_notes_draft() {
            Ok(()) => Reply::ok(json!({ "ok": true })),
            Err(e) => map_error(&e),
        }
    }
}

// ---------------------------------------------------------------- the call table

fn bad_args() -> BridgeError {
    BridgeError::code("bridge/bad_args")
}

/// The arguments as an object read against its row.
fn args_obj(args: &Value) -> Result<Obj, BridgeError> {
    Obj::new(args.clone()).ok_or_else(bad_args)
}

/// `{}`, exactly.
fn no_args(args: &Value) -> Result<(), BridgeError> {
    args_obj(args)?.done().ok_or_else(bad_args)
}

fn done(o: Obj) -> Result<(), BridgeError> {
    o.done().ok_or_else(bad_args)
}

/// `hex32`: 32 lowercase hex characters (bridge.md §11.4).
fn hex16(s: &str) -> Option<[u8; 16]> {
    if s.len() != 32 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; 16];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn str_len(o: &mut Obj, key: &str, lo: usize, hi: usize) -> Result<String, BridgeError> {
    o.str(key).filter(|s| (lo..=hi).contains(&s.len())).ok_or_else(bad_args)
}

fn int(o: &mut Obj, key: &str, lo: i64, hi: i64) -> Result<i64, BridgeError> {
    o.int(key, lo, hi).ok_or_else(bad_args)
}

/// `null`, the value of the rows that return nothing.
fn unit(r: Result<(), DeviceError>) -> Result<Value, BridgeError> {
    r.map(|()| Value::Null).map_err(facade_error)
}

/// The ops `submit_intent` takes: those of §15.2's `done` and `tomorrow`.
const ACTION_OPS: [&str; 3] = ["complete", "move_block", "set_deadline"];

impl DeviceBackend {
    fn call_table(&self, name: &str, args: &Value) -> Result<Value, BridgeError> {
        let d = &self.device;
        match name {
            "status" => {
                no_args(args)?;
                Ok(d.status().to_json().unwrap_or(Value::Null))
            }
            "set_foreground" => {
                let mut o = args_obj(args)?;
                let visible = o.bool("visible").ok_or_else(bad_args)?;
                done(o)?;
                unit(d.set_foreground(visible))
            }
            "notify_resume" => {
                no_args(args)?;
                unit(d.notify_resume())
            }
            "set_zone" => {
                let mut o = args_obj(args)?;
                let zone = crate::parse_zone(&o.take("zone").ok_or_else(bad_args)?)?;
                done(o)?;
                let table = taskdeck_core::time::TableZone::new(zone.initial, zone.transitions)
                    .map_err(|_| BridgeError::code("bridge/zone"))?;
                unit(d.set_zone(table))
            }
            "background_sync" => {
                let mut o = args_obj(args)?;
                let budget = int(&mut o, "budget_ms", 1, 600_000)? as u32;
                done(o)?;
                let b = d.background_sync(budget).map_err(facade_error)?;
                Ok(json!({ "synced": b.synced, "queued": b.queued, "head": b.head }))
            }
            "reminders" => {
                let mut o = args_obj(args)?;
                let from = int(&mut o, "from_ms", -MAX_SAFE, MAX_SAFE)?;
                let until = int(&mut o, "until_ms", -MAX_SAFE, MAX_SAFE)?;
                done(o)?;
                let (Some(from), Some(until)) = (Instant::from_at_ms(from), Instant::from_at_ms(until)) else {
                    return Err(bad_args());
                };
                let view = d.view();
                let list = view.reminders(from, until);
                Ok(Value::Array(list.iter().map(|r| reminders::record_json(r, view.zone())).collect()))
            }
            "submit_intent" => {
                let mut o = args_obj(args)?;
                let intent = o.str("intent").filter(|s| s.len() <= envelope::MAX_BODY).ok_or_else(bad_args)?;
                done(o)?;
                match strict::parse(&intent) {
                    Some(Value::Object(m)) if m.get("op").and_then(Value::as_str).is_some_and(|op| ACTION_OPS.contains(&op)) => {}
                    _ => return Err(bad_args()),
                }
                let s = d.submit_json(&intent).map_err(facade_error)?;
                Ok(json!({ "ok": true, "version": s.view_version }))
            }
            "set_weather_place" => {
                let mut o = args_obj(args)?;
                let place = match o.str("source").as_deref() {
                    Some("home") => (WeatherSource::Home, None),
                    Some("own") => {
                        let lat = int(&mut o, "lat", -9_000, 9_000)? as i32;
                        let lon = int(&mut o, "lon", -18_000, 18_000)? as i32;
                        (WeatherSource::Own, Some(taskdeck_core::board::Home { lat, lon }))
                    }
                    _ => return Err(bad_args()),
                };
                done(o)?;
                unit(d.set_weather_place(place.0, place.1))
            }
            "set_reminder_leads" => {
                let mut o = args_obj(args)?;
                let event = int(&mut o, "event", 0, 1_440)? as u32;
                let block = int(&mut o, "block", 0, 1_440)? as u32;
                let due = int(&mut o, "due", 0, 1_440)? as u32;
                done(o)?;
                unit(d.set_reminder_leads(taskdeck_core::reminders::ReminderDefaults {
                    event_lead_minutes: event,
                    block_lead_minutes: block,
                    due_lead_minutes: due,
                }))
            }
            "ack_banner" => {
                let mut o = args_obj(args)?;
                let seq = int(&mut o, "seq", 0, MAX_SAFE)? as u64;
                let index = int(&mut o, "index", 0, 255)? as u8;
                done(o)?;
                unit(d.ack_banner((seq, index)))
            }
            "dismiss_alarm" => {
                let mut o = args_obj(args)?;
                let id = int(&mut o, "id", 0, MAX_SAFE)? as u64;
                done(o)?;
                unit(d.dismiss_alarm(id))
            }
            "confirm_clock" => no_args(args).and_then(|()| unit(d.confirm_clock())),
            "confirm_rejoin" => no_args(args).and_then(|()| unit(d.confirm_rejoin())),
            "ack_continuity" => no_args(args).and_then(|()| unit(d.ack_continuity())),
            "ack_restored_copy" => no_args(args).and_then(|()| unit(d.ack_restored_copy())),
            "ack_based_on_unchecked" => no_args(args).and_then(|()| unit(d.ack_based_on_unchecked())),
            "use_this_copy" => no_args(args).and_then(|()| unit(d.use_this_copy())),
            "adopt" => {
                let mut o = args_obj(args)?;
                let dev = o.str("dev").as_deref().and_then(hex16).ok_or_else(bad_args)?;
                let typed = str_len(&mut o, "typed_fp", 0, 256)?;
                done(o)?;
                d.adopt(dev, &typed).map(Value::from).map_err(facade_error)
            }
            "skip" => {
                let mut o = args_obj(args)?;
                let seq = int(&mut o, "seq", 0, MAX_SAFE)? as u64;
                done(o)?;
                d.skip(seq).map(Value::from).map_err(facade_error)
            }
            "revoke" => {
                let mut o = args_obj(args)?;
                let dev = o.str("dev").as_deref().and_then(hex16).ok_or_else(bad_args)?;
                let replace = o.bool("replace").ok_or_else(bad_args)?;
                done(o)?;
                d.revoke(dev, replace).map(Value::from).map_err(facade_error)
            }
            "pair_start" => {
                no_args(args)?;
                let sheet = d.pair_start().map_err(facade_error)?;
                Ok(json!({ "address_display": sheet.address_display, "code_display": sheet.code_display.as_str() }))
            }
            "pair_confirm" => no_args(args).and_then(|()| unit(d.pair_confirm())),
            "pair_cancel" => no_args(args).and_then(|()| unit(d.pair_cancel())),
            "join_sas" => {
                let mut o = args_obj(args)?;
                let digits = o.str("digits").filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit()));
                let digits = Zeroizing::new(digits.ok_or_else(bad_args)?);
                done(o)?;
                unit(d.join_sas(&digits))
            }
            "enter_move_code" => {
                let mut o = args_obj(args)?;
                let text = Zeroizing::new(str_len(&mut o, "text", 1, 64)?);
                done(o)?;
                unit(d.enter_move_code(&text))
            }
            "follow_address" => {
                let mut o = args_obj(args)?;
                let address = str_len(&mut o, "address", 1, 512)?;
                let code = Zeroizing::new(str_len(&mut o, "code", 1, 64)?);
                done(o)?;
                d.follow_address(&address, &code).map(Value::from).map_err(facade_error)
            }
            "wait_op" => {
                let mut o = args_obj(args)?;
                let ticket = int(&mut o, "ticket", 0, MAX_SAFE)? as u64;
                let timeout = int(&mut o, "timeout_ms", 1, 60_000)? as u32;
                done(o)?;
                Ok(match d.wait_op(ticket, timeout) {
                    None => Value::Null,
                    Some(Ok(())) => json!({ "ok": true }),
                    Some(Err(code)) => json!({ "ok": false, "code": code }),
                })
            }
            "ops" => {
                no_args(args)?;
                let list: Vec<Value> = d
                    .ops()
                    .iter()
                    .map(|o| json!({ "ticket": o.ticket, "kind": o.kind, "stage": o.stage, "started_ms": o.started_ms }))
                    .collect();
                Ok(Value::Array(list))
            }
            "identities" => {
                no_args(args)?;
                let list: Vec<Value> = d
                    .identities()
                    .iter()
                    .map(|i| {
                        json!({
                            "board_id": hex(&i.board_id), "dev": hex(&i.dev), "key_store": i.key_store,
                            "created_ms": i.created_ms, "active": i.active,
                        })
                    })
                    .collect();
                Ok(Value::Array(list))
            }
            "forget_identity" => {
                let mut o = args_obj(args)?;
                let board = o.str("board").as_deref().and_then(hex16).ok_or_else(bad_args)?;
                let dev = o.str("dev").as_deref().and_then(hex16).ok_or_else(bad_args)?;
                done(o)?;
                unit(d.forget_identity(board, dev))
            }
            _ => Err(BridgeError::code("bridge/call_unknown")),
        }
    }
}

impl Backend for DeviceBackend {
    fn request(&self, r: &Request) -> Reply {
        // BRIDGE-MSG-012: `body_b64` on any route but the picture's.
        if r.body_b64.is_some() && !(r.method == Method::Post && r.path == "/api/background") {
            return Reply::error(400, envelope::ENVELOPE_MESSAGE);
        }
        // The Rust rows of §6.2 for this flavour, and nothing else (BRIDGE-ROUTE-002).
        match (r.method, r.path.as_str()) {
            (Method::Get, "/api/state") => self.state(r),
            (Method::Get, "/api/weather") => self.weather(),
            (Method::Post, "/api/command") => self.command(r),
            (Method::Post, "/api/look") => self.look(r),
            (Method::Post, "/api/background") => self.background(r),
            (Method::Post, "/api/notice") => self.notice(r),
            (Method::Get, "/api/notes_merge") => self.notes_merge(),
            (Method::Post, "/api/notes_resolve") => self.notes_resolve(r),
            (Method::Post, "/api/notes_discard") => self.notes_discard(r),
            _ => Reply::error(404, NO_ROUTE),
        }
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, BridgeError> {
        self.call_table(name, args)
    }

    fn call_secret(&self, name: &str, args: &Value, code: Zeroizing<String>) -> Result<Value, BridgeError> {
        if name != "join" && name != "re_pair" {
            return Err(BridgeError::code("bridge/call_unknown"));
        }
        let mut o = args_obj(args)?;
        let address = str_len(&mut o, "address", 1, 512)?;
        let device_name = o.str("device_name").filter(|s| crate::device_name_ok(s)).ok_or_else(bad_args)?;
        done(o)?;
        if code.is_empty() || code.len() > 64 {
            return Err(bad_args());
        }
        let r = if name == "join" {
            self.device.join(&address, code, &device_name)
        } else {
            self.device.re_pair(&address, code, &device_name)
        };
        unit(r)
    }

    fn changes(&self) -> Value {
        facade_json::changes(&self.page.changes())
    }

    fn wait_for_change(&self, since_any: u64, timeout_ms: u32) -> Value {
        facade_json::changes(&self.device.wait_for_change(since_any, timeout_ms))
    }

    fn picture(&self, id: &str) -> Option<Arc<Vec<u8>>> {
        self.page.picture_bytes(id)
    }

    fn mode(&self) -> &'static str {
        facade_json::mode_word(self.device.mode())
    }

    fn shutdown(&self) -> Result<(), BridgeError> {
        self.device.shutdown().map_err(facade_error)
    }
}

// ---------------------------------------------------------------- the key store

/// `AD_L = ctx("local-key") ‖ board_id ‖ dev` (device.md §12.1): 54 bytes.
fn ad_l(board: &[u8; 16], dev: &[u8; 16]) -> Vec<u8> {
    let mut ad = Vec::with_capacity(54);
    ad.extend_from_slice(b"taskdeck/v1/local-key\0");
    ad.extend_from_slice(board);
    ad.extend_from_slice(dev);
    ad
}

/// The key vault's three static methods (bridge.md §11.5): each answers the
/// Java `ByteArray` it returned, or `None` when the call failed in JNI (a
/// pending exception, cleared; no vault; a wrong result type).
pub(crate) trait Vault: Send + Sync {
    fn wrap(&self, alias: &str, ad: &[u8], key: &Zeroizing<[u8; 32]>) -> Option<Zeroizing<Vec<u8>>>;
    fn unwrap(&self, alias: &str, ad: &[u8], wrap: &[u8]) -> Option<Zeroizing<Vec<u8>>>;
    fn delete(&self, alias: &str) -> Option<Zeroizing<Vec<u8>>>;
}

/// The key store over the Android Keystore (bridge.md §11.5, §12.5).
pub struct AndroidKeyStore {
    data_dir: PathBuf,
    vault: Arc<dyn Vault>,
}

impl AndroidKeyStore {
    /// The store for `data_dir`, over the `KeyVault` that `JNI_OnLoad` found.
    pub fn new(data_dir: PathBuf) -> AndroidKeyStore {
        AndroidKeyStore { data_dir, vault: Arc::new(crate::jni_entry::JniVault) }
    }

    /// The store over another vault (the host tests' own).
    #[cfg(test)]
    pub(crate) fn with_vault(data_dir: PathBuf, vault: Arc<dyn Vault>) -> AndroidKeyStore {
        AndroidKeyStore { data_dir, vault }
    }

    fn id_dir(&self, board: &[u8; 16], dev: &[u8; 16]) -> PathBuf {
        self.data_dir.join("sync").join(format!("id-{}-{}", hex(board), hex(dev)))
    }
}

/// `taskdeck.ld.<board hex>.<dev hex>` (bridge.md §11.5).
fn alias(board: &[u8; 16], dev: &[u8; 16]) -> String {
    format!("taskdeck.ld.{}.{}", hex(board), hex(dev))
}

/// A status byte (bridge.md §11.5, BRIDGE-KEY-002).
fn status_error(status: u8) -> KeyStoreError {
    match status {
        1 => KeyStoreError::NotFound,
        2 => KeyStoreError::CannotUnwrap,
        3 => KeyStoreError::Unavailable,
        _ => KeyStoreError::Failed,
    }
}

/// The length of `ld.wrap`: `iv[12] ‖ ciphertext[32] ‖ tag[16]` (bridge.md §11.5).
const WRAP_LEN: usize = 60;

/// `fsync` of a directory.
fn sync_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::File::open(dir)?.sync_all()
}

/// Creates `dir` when it is missing, then syncs its parent (bridge.md §11.5).
fn ensure_dir(dir: &Path) -> std::io::Result<()> {
    match std::fs::create_dir(dir) {
        Ok(()) => sync_dir(dir.parent().unwrap_or(Path::new("/"))),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && dir.is_dir() => Ok(()),
        Err(e) => Err(e),
    }
}

impl KeyStore for AndroidKeyStore {
    fn kind(&self) -> u8 {
        3
    }

    fn create(&self, board: &[u8; 16], dev: &[u8; 16], key: &Zeroizing<[u8; 32]>) -> Result<(), KeyStoreError> {
        let out = self.vault.wrap(&alias(board, dev), &ad_l(board, dev), key).ok_or(KeyStoreError::Failed)?;
        match out.first() {
            Some(0) if out.len() == 1 + WRAP_LEN => {}
            Some(0) | None => return Err(KeyStoreError::Failed),
            Some(&s) => return Err(status_error(s)),
        }
        let write = || -> std::io::Result<()> {
            let sync = self.data_dir.join("sync");
            let id = self.id_dir(board, dev);
            ensure_dir(&sync)?;
            ensure_dir(&id)?;
            let tmp = id.join("ld.wrap.tmp");
            {
                use std::io::Write as _;
                let mut f = std::fs::File::create(&tmp)?;
                f.write_all(&out[1..])?;
                f.sync_all()?;
            }
            std::fs::rename(&tmp, id.join("ld.wrap"))?;
            sync_dir(&id)
        };
        write().map_err(|_| KeyStoreError::Failed)
    }

    fn load(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<Zeroizing<[u8; 32]>, KeyStoreError> {
        let wrap = match std::fs::read(self.id_dir(board, dev).join("ld.wrap")) {
            Ok(w) => w,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(KeyStoreError::NotFound),
            Err(_) => return Err(KeyStoreError::Failed),
        };
        if wrap.len() != WRAP_LEN {
            return Err(KeyStoreError::CannotUnwrap);
        }
        let out = self.vault.unwrap(&alias(board, dev), &ad_l(board, dev), &wrap).ok_or(KeyStoreError::Failed)?;
        match out.first() {
            Some(0) if out.len() == 33 => {
                let mut key = Zeroizing::new([0u8; 32]);
                key.copy_from_slice(&out[1..]);
                Ok(key)
            }
            Some(0) | None => Err(KeyStoreError::Failed),
            Some(&s) => Err(status_error(s)),
        }
    }

    fn delete(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError> {
        let out = self.vault.delete(&alias(board, dev)).ok_or(KeyStoreError::Failed)?;
        match out.first() {
            // A missing alias leaves nothing to remove from the Keystore.
            Some(0) | Some(1) if out.len() == 1 => {}
            Some(0) | Some(1) | None => return Err(KeyStoreError::Failed),
            Some(&s) => return Err(status_error(s)),
        }
        let id = self.id_dir(board, dev);
        match std::fs::remove_file(id.join("ld.wrap")) {
            Ok(()) => sync_dir(&id).map_err(|_| KeyStoreError::Failed),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(KeyStoreError::Failed),
        }
    }
}

// ---------------------------------------------------------------- reminders

/// The reminder records the shell schedules (bridge.md §15.2).
// Behind `backend-device`: `taskdeck-core` is a dependency only there (bridge.md §12.4).
pub mod reminders {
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
}

#[cfg(test)]
#[path = "device_backend_tests.rs"]
mod tests;

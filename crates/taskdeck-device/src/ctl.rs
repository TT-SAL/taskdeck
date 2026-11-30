//! `taskdeck-devicectl`'s protocol (device.md §19), in the library so that
//! it shares the strict JSON parser and is tested here; the binary only
//! calls `main`. Built only with `test-trust` (DEV-CTL-001).
//!
//! Commands built: every row of §19.2's table except the recovery-key
//! change, backups, the picture and `fetch_now`, which are
//! answered with their id and `device/ctl_request` until their facade calls
//! exist (a shortcut, `fit.md`); beyond the table, the notes draft's calls,
//! `ops`, `identities` and `forget_identity`.

use std::io::{BufRead, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value, json};
use zeroize::Zeroizing;

use crate::strict_json::{self, hex};
use crate::{
    CreateFlow, CreateRequest, CreateSource, Device, DeviceError, DeviceStatus, FileKeyStore, Mode, OpenOptions,
    PairState, Platform, TestClock, TrustRoots, ZoneSource,
};

/// Lines are at most 16,777,216 bytes (§19.2).
const LINE_MAX: usize = 16_777_216;
const CTL_REQUEST: &str = "device/ctl_request";
/// `--clock manual:<ms>` takes an integer within ±(2^53 − 1) (§19.1).
const MANUAL_MAX: i64 = (1 << 53) - 1;
const MAX_INT: u64 = (1 << 53) - 1;

/// The manual clock of `--clock manual` (§19.1): moved only by `clock`.
/// `advance_ms` moves `wall_ms` and `mono_ms` together; `set_ms` sets
/// `wall_ms` alone, so that a test can put the clock beside the relay's
/// without the device seeing months of monotonic time pass (finding f3-*).
pub struct ManualClock {
    state: Mutex<(i64, u64)>,
}

impl ManualClock {
    pub fn new(wall_ms: i64) -> ManualClock {
        ManualClock { state: Mutex::new((wall_ms, 1)) }
    }

    fn set(&self, wall_ms: i64) -> i64 {
        let mut g = match self.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.0 = wall_ms;
        g.0
    }

    fn advance(&self, ms: u64) -> i64 {
        let mut g = match self.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.0 = g.0.saturating_add(i64::try_from(ms).unwrap_or(i64::MAX));
        g.1 = g.1.saturating_add(ms);
        g.0
    }
}

impl TestClock for ManualClock {
    fn wall_ms(&self) -> i64 {
        self.state.lock().map_or(0, |g| g.0)
    }
    fn mono_ms(&self) -> u64 {
        self.state.lock().map_or(0, |g| g.1)
    }
}

/// The options of `run` (§19.1).
pub struct RunOptions {
    pub data: PathBuf,
    pub keys: PathBuf,
    pub platform: Platform,
    pub name: String,
    pub zone: ZoneSource,
    pub manual: bool,
    /// `--clock manual:<ms>`: where the manual wall clock starts; `None`
    /// starts it at the host's clock when `run` starts (§19.1).
    pub manual_start: Option<i64>,
    pub build_id: String,
    /// The fetchers' test hooks (`--resolve`, `--weather-origin`,
    /// `--ics-panic`; §11.1 item 8).
    pub hooks: crate::TestHooks,
    /// `--abort-at <point>`: the process aborts at that named point.
    pub abort_at: Option<String>,
}

/// Parses the arguments after `run`.
pub fn parse_run(args: &[String]) -> Result<RunOptions, String> {
    let mut o = RunOptions {
        data: PathBuf::new(),
        keys: PathBuf::new(),
        platform: Platform::Linux,
        name: "devicectl".into(),
        zone: ZoneSource::Table(taskdeck_core::time::TableZone { initial: 0, transitions: Vec::new() }),
        manual: true,
        manual_start: None,
        build_id: "devicectl".into(),
        hooks: crate::TestHooks::default(),
        abort_at: None,
    };
    let (mut data, mut keys) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--data" => data = Some(PathBuf::from(val()?)),
            "--keys" => keys = Some(PathBuf::from(val()?)),
            "--name" => o.name = val()?,
            "--build-id" => o.build_id = val()?,
            "--platform" => {
                let v = val()?;
                o.platform = match v.as_str() {
                    "windows" => Platform::Windows,
                    "macos" => Platform::MacOs,
                    "linux" => Platform::Linux,
                    _ => match v.strip_prefix("android:").and_then(|n| n.parse().ok()) {
                        Some(api) => Platform::Android { api },
                        None => return Err(format!("unknown platform {v}")),
                    },
                }
            }
            "--zone" => {
                let v = val()?;
                o.zone = if v == "utc" {
                    ZoneSource::Table(taskdeck_core::time::TableZone { initial: 0, transitions: Vec::new() })
                } else if let Some(s) = v.strip_prefix("fixed:").and_then(|n| n.parse::<i32>().ok()) {
                    let z = taskdeck_core::time::TableZone::new(s, Vec::new()).map_err(|_| format!("bad zone {v}"))?;
                    ZoneSource::Table(z)
                } else {
                    return Err(format!("zone {v} is not built"));
                }
            }
            "--clock" => {
                let v = val()?;
                (o.manual, o.manual_start) = match v.as_str() {
                    "manual" => (true, None),
                    "system" => (false, None),
                    v => match v.strip_prefix("manual:").map(str::parse::<i64>) {
                        Some(Ok(ms)) if (-MANUAL_MAX..=MANUAL_MAX).contains(&ms) => (true, Some(ms)),
                        _ => return Err(format!("unknown clock {v}")),
                    },
                }
            }
            "--resolve" => {
                let v = val()?;
                let (name, ip) = v.split_once('=').ok_or_else(|| format!("bad --resolve {v}"))?;
                let ip = ip.parse().map_err(|_| format!("bad --resolve {v}"))?;
                o.hooks.resolve.push((name.to_ascii_lowercase(), ip));
            }
            "--weather-origin" => o.hooks.weather_origin = Some(val()?),
            "--ics-panic" => o.hooks.panic_url = Some(val()?),
            "--abort-at" => o.abort_at = Some(val()?),
            "--trust-pem" | "--crash-at" => return Err(format!("{a} is not built yet")),
            _ => return Err(format!("unknown option {a}")),
        }
    }
    o.data = data.ok_or("--data is required")?;
    o.keys = keys.ok_or("--keys is required")?;
    Ok(o)
}

/// The output: one JSON object per line, never interleaved.
#[derive(Clone)]
struct Out(Arc<Mutex<std::io::Stdout>>);

impl Out {
    fn line(&self, v: &Value) {
        let mut s = v.to_string();
        s.push('\n');
        if let Ok(mut o) = self.0.lock() {
            let _ = o.write_all(s.as_bytes());
            let _ = o.flush();
        }
    }
}

/// `run` (§19.1): opens the facade, then answers requests until `shutdown`,
/// `kill` or the end of the input. Returns the exit code.
pub fn run(o: RunOptions) -> i32 {
    let host_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let clock = Arc::new(ManualClock::new(o.manual_start.unwrap_or(host_ms)));
    // The fetchers run in devicectl, with its hooks (fit.md x1-4).
    crate::set_test_hooks(o.hooks.clone());
    crate::set_abort_at(o.abort_at.clone());
    let options = OpenOptions {
        data_dir: o.data,
        platform: o.platform,
        key_store: Arc::new(FileKeyStore::new(o.keys)),
        zone: o.zone,
        trust: TrustRoots::Platform,
        build_id: o.build_id,
        default_device_name: o.name,
        clock: o.manual.then(|| clock.clone() as Arc<dyn TestClock>),
        files: None,
    };
    let out = Out(Arc::new(Mutex::new(std::io::stdout())));
    let device = match Device::open(options) {
        Ok((d, _)) => d,
        Err(e) => {
            eprintln!("open failed: {}", e.code);
            out.line(&json!({"event": "exit", "code": 1}));
            return 1;
        }
    };
    // `changed` events after each publish (§19.2).
    let stop = Arc::new(AtomicBool::new(false));
    let events = {
        let (d, out, stop) = (device.clone(), out.clone(), stop.clone());
        std::thread::spawn(move || {
            let mut last = d.changes().any;
            while !stop.load(Ordering::Relaxed) {
                let c = d.wait_for_change(last, 100);
                if c.any > last && !stop.load(Ordering::Relaxed) {
                    last = c.any;
                    out.line(&json!({"event": "changed", "changes": changes_json(&c)}));
                }
            }
        })
    };
    let mut ctl = Ctl { device, clock: o.manual.then_some(clock), flow: None, change: None };
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut buf = Vec::new();
    let code = loop {
        buf.clear();
        match (&mut input).take(LINE_MAX as u64 + 1).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => {
                // The input ended: shut down as `shutdown` would, unanswered.
                let r = ctl.device.shutdown();
                break i32::from(r.is_err());
            }
            Ok(_) => {}
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
        } else if buf.len() > LINE_MAX {
            out.line(&json!({"id": 0, "ok": false, "error": CTL_REQUEST}));
            // Skip the rest of the overlong line.
            let mut rest = Vec::new();
            let _ = input.read_until(b'\n', &mut rest);
            continue;
        }
        match ctl.line(&buf) {
            Step::Answer(v) => out.line(&v),
            Step::Kill => std::process::abort(),
            Step::Exit(v, code) => {
                out.line(&v);
                break code;
            }
        }
    };
    stop.store(true, Ordering::Relaxed);
    let _ = events.join();
    out.line(&json!({"event": "exit", "code": code}));
    code
}

/// What one request line comes to.
pub enum Step {
    Answer(Value),
    Exit(Value, i32),
    Kill,
}

pub struct Ctl {
    pub device: Device,
    clock: Option<Arc<ManualClock>>,
    flow: Option<CreateFlow>,
    /// A recovery-key change (§18.5): `sheet` and `confirm_sheet` act on it
    /// while it is open.
    change: Option<crate::RecoveryChangeFlow>,
}

fn refused(id: u64, code: &str) -> Value {
    json!({"id": id, "ok": false, "error": code})
}

fn device_error(id: u64, e: &DeviceError) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("ok".into(), json!(false));
    m.insert("error".into(), json!(e.code));
    if let Some(s) = e.status {
        m.insert("status".into(), json!(s));
    }
    if let Some(msg) = &e.message {
        m.insert("message".into(), json!(msg));
    }
    Value::Object(m)
}

/// The answer of a result (DEV-CTL-003): its members beside `id` and `ok`.
fn ok(id: u64, result: Map<String, Value>) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("ok".into(), json!(true));
    for (k, v) in result {
        m.insert(k, v);
    }
    Value::Object(m)
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

/// The arguments of one request: each read once, the rest refused.
struct Args(Map<String, Value>);

impl Args {
    fn string(&mut self, k: &str) -> Option<String> {
        match self.0.remove(k)? {
            Value::String(s) => Some(s),
            _ => None,
        }
    }
    fn u53(&mut self, k: &str) -> Option<u64> {
        self.0.remove(k)?.as_u64().filter(|n| *n <= MAX_INT)
    }
    fn i53(&mut self, k: &str) -> Option<i64> {
        self.0.remove(k)?.as_i64().filter(|n| n.unsigned_abs() <= MAX_INT)
    }
    fn value(&mut self, k: &str) -> Option<Value> {
        self.0.remove(k)
    }
    fn done(&self) -> bool {
        self.0.is_empty()
    }
}

/// The commands of §19.2's table this build does not answer yet.
const NOT_BUILT: &[&str] = &[
    "fetch_now",
];

impl Ctl {
    pub fn new(device: Device, clock: Option<Arc<ManualClock>>) -> Ctl {
        Ctl { device, clock, flow: None, change: None }
    }

    /// One request line (§19.2, DEV-CTL-004): a line that is not a strict
    /// JSON object with a valid `id` is answered with id 0; a valid `id`
    /// with an unknown `cmd` or bad arguments with that id; neither calls
    /// anything.
    pub fn line(&mut self, bytes: &[u8]) -> Step {
        let Some(Value::Object(mut m)) = strict_json::parse_bytes(bytes, 64) else {
            return Step::Answer(refused(0, CTL_REQUEST));
        };
        let Some(id) = m.remove("id").and_then(|v| v.as_u64()).filter(|n| *n <= MAX_INT) else {
            return Step::Answer(refused(0, CTL_REQUEST));
        };
        let Some(Value::String(cmd)) = m.remove("cmd") else {
            return Step::Answer(refused(id, CTL_REQUEST));
        };
        self.command(id, &cmd, Args(m))
    }

    fn command(&mut self, id: u64, cmd: &str, mut a: Args) -> Step {
        let bad = || Step::Answer(refused(id, CTL_REQUEST));
        let empty = |a: &Args| a.done();
        let answer = |r: Result<Map<String, Value>, DeviceError>| match r {
            Ok(m) => Step::Answer(ok(id, m)),
            Err(e) => Step::Answer(device_error(id, &e)),
        };
        match cmd {
            "status" if empty(&a) => answer(Ok(obj(status_json(&self.device.status())))),
            "board" if empty(&a) => {
                let v = self.device.view();
                match v.confirmed_state() {
                    Some((bytes, hash)) => {
                        answer(Ok(obj(json!({"canonical": hex(bytes), "state_hash": hex(&hash)}))))
                    }
                    None => answer(Err(crate::derr("device/needs_sync"))),
                }
            }
            "submit" => {
                let Some(intent) = a.value("intent").filter(Value::is_object) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.submit_json(&intent.to_string()).map(|s| obj(submitted_json(&s))))
            }
            "submit_named" => {
                let Some(intent) = a.value("intent").filter(Value::is_object) else { return bad() };
                if !a.done() {
                    return bad();
                }
                let r = taskdeck_core::intent::parse_intent(&intent.to_string())
                    .map_err(|e| DeviceError { code: e.code, status: Some(e.status), message: Some(e.message) })
                    .and_then(|i| self.device.submit_named(i));
                answer(r.map(|s| obj(submitted_json(&s))))
            }
            "release_hold" if empty(&a) => answer(self.device.release_hold().map(|()| Map::new())),
            // The notes draft (§17.6): commands of this build beyond §19.2's
            // table, so that the end-to-end suite can drive the draft
            // (finding f4-12).
            "notes_draft" if empty(&a) => {
                let d = self.device.notes_draft().map(|d| json!({"text": d.text, "base_rev": d.base_rev, "edited_ms": d.edited_ms}));
                answer(Ok(obj(json!({"draft": d}))))
            }
            "notes_merge" if empty(&a) => {
                let m = self.device.notes_merge().map(|m| {
                    json!({"mine": m.mine, "theirs": m.theirs, "base_rev": m.base_rev, "current_rev": m.current_rev})
                });
                answer(Ok(obj(json!({"merge": m}))))
            }
            "set_notes_draft" => {
                let Some(text) = a.string("text") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.set_notes_draft(text).map(|()| Map::new()))
            }
            "flush_notes_draft" if empty(&a) => answer(
                self.device.flush_notes_draft().map(|s| obj(json!({"submitted": s.map(|s| submitted_json(&s))}))),
            ),
            "resolve_notes" => {
                let Some(text) = a.string("text") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.resolve_notes(text).map(|s| obj(submitted_json(&s))))
            }
            "discard_notes_draft" if empty(&a) => answer(self.device.discard_notes_draft().map(|()| Map::new())),
            "snapshot" => {
                let from = a.string("from").and_then(|t| chrono::NaiveDate::parse_from_str(&t, "%Y-%m-%d").ok());
                let days = a.u53("days").and_then(|d| u32::try_from(d).ok());
                let (Some(from), Some(days)) = (from, days) else { return bad() };
                if !a.done() {
                    return bad();
                }
                let now = taskdeck_core::time::Instant::from_at_ms(self.device.inner.clock.wall_ms())
                    .unwrap_or(taskdeck_core::time::Instant::MIN);
                let snapshot = self.device.view().answer_snapshot(from, days, now);
                answer(Ok(obj(json!({"snapshot": snapshot}))))
            }
            "create" => {
                let (Some(relay), Some(secret), Some(source), Some(name)) =
                    (a.string("relay"), a.string("create_secret"), a.value("source"), a.string("name"))
                else {
                    return bad();
                };
                let source = match &source {
                    Value::String(s) if s == "empty" => CreateSource::Empty,
                    Value::String(s) if s == "this" => CreateSource::ThisFolder,
                    Value::Object(o) if o.len() == 1 => match o.get("folder") {
                        Some(Value::String(p)) => CreateSource::Folder(PathBuf::from(p)),
                        _ => return bad(),
                    },
                    _ => return bad(),
                };
                if !a.done() {
                    return bad();
                }
                let request = CreateRequest { relay_host: relay, create_secret: Zeroizing::new(secret), source, device_name: name };
                match self.device.begin_create(request) {
                    Ok(f) => {
                        self.flow = Some(f);
                        answer(Ok(Map::new()))
                    }
                    Err(e) => answer(Err(e)),
                }
            }
            "sheet" if empty(&a) => {
                // Test only: the one place the seed leaves a flow (DEV-CTL-002).
                let s = match (&self.change, &self.flow) {
                    (Some(c), _) => c.sheet(),
                    (None, Some(f)) => f.sheet(),
                    (None, None) => return answer(Err(crate::derr("device/pair_state"))),
                };
                answer(Ok(obj(json!({"sheet": s.seed_groups.as_str(), "address": s.relay_address, "recovery_fp": s.recovery_fp}))))
            }
            "begin_recovery_change" if empty(&a) => match self.device.begin_recovery_change() {
                Ok(c) => {
                    self.change = Some(c);
                    answer(Ok(Map::new()))
                }
                Err(e) => answer(Err(e)),
            },
            "confirm_current_sheet" => {
                let Some(text) = a.string("text").map(Zeroizing::new) else { return bad() };
                if !a.done() {
                    return bad();
                }
                match self.change.as_mut() {
                    Some(c) => answer(c.confirm_current_sheet(&text).map(|()| Map::new())),
                    None => answer(Err(crate::derr("device/pair_state"))),
                }
            }
            "finish_recovery_change" => {
                // As `finish_create`: `clock_step_ms` runs the manual clock
                // while the change waits for this device's classification.
                let step = a.u53("clock_step_ms");
                if !a.done() || step.is_some_and(|s| s == 0 || s > 60_000) {
                    return bad();
                }
                let Some(c) = self.change.take() else { return answer(Err(crate::derr("device/pair_state"))) };
                let runner = match (step, self.clock.clone()) {
                    (Some(step), Some(clock)) => {
                        let stop = Arc::new(AtomicBool::new(false));
                        let flag = Arc::clone(&stop);
                        let h = std::thread::spawn(move || {
                            while !flag.load(Ordering::Relaxed) {
                                clock.advance(step);
                                std::thread::sleep(std::time::Duration::from_millis(20));
                            }
                        });
                        Some((stop, h))
                    }
                    (Some(_), None) => return bad(),
                    _ => None,
                };
                let r = c.finish();
                if let Some((stop, h)) = runner {
                    stop.store(true, Ordering::Relaxed);
                    let _ = h.join();
                }
                answer(r.map(|seq| obj(json!({"seq": seq}))))
            }
            "confirm_sheet" => {
                let Some(text) = a.string("text").map(Zeroizing::new) else { return bad() };
                if !a.done() {
                    return bad();
                }
                match (self.change.as_mut(), self.flow.as_mut()) {
                    (Some(c), _) => answer(c.confirm_sheet(&text).map(|()| Map::new())),
                    (None, Some(f)) => answer(f.confirm_sheet(&text).map(|()| Map::new())),
                    (None, None) => answer(Err(crate::derr("device/pair_state"))),
                }
            }
            "finish_create" => {
                // Beyond §19.2 (finding f7-4): `clock_step_ms` runs the manual
                // clock while the flow waits (by that many ms every 20 ms of
                // real time), so that the close of reset trust (§18.6), which
                // waits on the engine's polls, can end inside one request.
                let step = a.u53("clock_step_ms");
                if !a.done() || step.is_some_and(|s| s == 0 || s > 60_000) {
                    return bad();
                }
                let Some(f) = self.flow.take() else { return answer(Err(crate::derr("device/pair_state"))) };
                let runner = match (step, self.clock.clone()) {
                    (Some(step), Some(clock)) => {
                        let stop = Arc::new(AtomicBool::new(false));
                        let flag = Arc::clone(&stop);
                        let h = std::thread::spawn(move || {
                            while !flag.load(Ordering::Relaxed) {
                                clock.advance(step);
                                std::thread::sleep(std::time::Duration::from_millis(20));
                            }
                        });
                        Some((stop, h))
                    }
                    (Some(_), None) => return bad(),
                    _ => None,
                };
                let r = f.finish();
                if let Some((stop, h)) = runner {
                    stop.store(true, Ordering::Relaxed);
                    let _ = h.join();
                }
                answer(r.map(|c| obj(json!({"address": c.address}))))
            }
            "pair_start" if empty(&a) => answer(self.device.pair_start().map(|s| {
                // Test only: the code leaves the device here (DEV-CTL-002).
                obj(json!({"code": s.code_display.as_str(), "address": s.address_display}))
            })),
            "pair_status" if empty(&a) => answer(Ok(obj(pair_json(&self.device.status().pairing)))),
            "pair_confirm" if empty(&a) => {
                answer(self.device.pair_confirm().map(|()| obj(pair_json(&self.device.status().pairing))))
            }
            "pair_cancel" if empty(&a) => {
                answer(self.device.pair_cancel().map(|()| obj(pair_json(&self.device.status().pairing))))
            }
            "join" => {
                let (Some(address), Some(code), Some(name)) = (a.string("address"), a.string("code"), a.string("name"))
                else {
                    return bad();
                };
                if !a.done() {
                    return bad();
                }
                answer(self.device.join(&address, Zeroizing::new(code), &name).map(|()| Map::new()))
            }
            "join_sas" => {
                let Some(digits) = a.string("digits").map(Zeroizing::new) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.join_sas(&digits).map(|()| Map::new()))
            }
            "wait" => {
                let (Some(since), Some(t)) = (a.u53("since"), a.u53("timeout_ms")) else { return bad() };
                if !a.done() || t > 60_000 {
                    return bad();
                }
                let c = self.device.wait_for_change(since, t as u32);
                answer(Ok(obj(changes_json(&c))))
            }
            "clock" => {
                let Some(clock) = self.clock.clone() else { return bad() };
                let set = a.i53("set_ms");
                let advance = if set.is_none() { a.u53("advance_ms") } else { None };
                if !a.done() {
                    return bad();
                }
                let wall = match (set, advance) {
                    (Some(s), None) => clock.set(s),
                    (None, Some(d)) => clock.advance(d),
                    _ => return bad(),
                };
                answer(Ok(obj(json!({"wall_ms": wall}))))
            }
            "shutdown" if empty(&a) => match self.device.shutdown() {
                Ok(()) => Step::Exit(ok(id, Map::new()), 0),
                Err(e) => Step::Exit(device_error(id, &e), 1),
            },
            // ---- notices, banners, alarms, the halted view (§17.7)
            "notices" if empty(&a) => {
                let v = self.device.view();
                let n: Vec<Value> = v.notices().iter().map(notice_json).collect();
                answer(Ok(obj(json!({"notices": n}))))
            }
            "dismiss_notice" => {
                let (Some(seq), Some(index)) = (a.u53("seq"), a.u53("index").and_then(|i| u32::try_from(i).ok())) else {
                    return bad();
                };
                if !a.done() {
                    return bad();
                }
                answer(self.device.dismiss_notice(seq, index).map(|()| Map::new()))
            }
            "ack_banner" => {
                // A banner's id is `(seq, item)`: `[seq, item]`, as `banner_id`:
                // §19.2's `id` is the request's own (finding f5-*).
                let id = a.value("banner_id").and_then(|v| {
                    let arr = v.as_array()?;
                    let seq = arr.first()?.as_u64().filter(|n| *n <= MAX_INT)?;
                    let item = u8::try_from(arr.get(1)?.as_u64()?).ok()?;
                    (arr.len() == 2).then_some((seq, item))
                });
                let Some(id) = id else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.ack_banner(id).map(|()| Map::new()))
            }
            "dismiss_alarm" => {
                let Some(id) = a.u53("alarm_id") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.dismiss_alarm(id).map(|()| Map::new()))
            }
            "confirm_clock" if empty(&a) => answer(self.device.confirm_clock().map(|()| Map::new())),
            "confirm_rejoin" if empty(&a) => answer(self.device.confirm_rejoin().map(|()| Map::new())),
            "use_this_copy" if empty(&a) => answer(self.device.use_this_copy().map(|()| Map::new())),
            "ack_continuity" if empty(&a) => answer(self.device.ack_continuity().map(|()| Map::new())),
            "ack_restored_copy" if empty(&a) => answer(self.device.ack_restored_copy().map(|()| Map::new())),
            "ack_based_on_unchecked" if empty(&a) => answer(self.device.ack_based_on_unchecked().map(|()| Map::new())),
            "adopt" => {
                let (Some(dev), Some(fp)) = (a.string("dev").and_then(|d| strict_json::hex_exact::<16>(&d)), a.string("fp")) else {
                    return bad();
                };
                if !a.done() {
                    return bad();
                }
                answer(self.device.adopt(dev, &fp).map(ticket))
            }
            "skip" | "restore_to" => {
                let Some(seq) = a.u53("seq") else { return bad() };
                if !a.done() {
                    return bad();
                }
                let r = if cmd == "skip" { self.device.skip(seq) } else { self.device.restore_to(seq) };
                answer(r.map(ticket))
            }
            // ---- operations (§17.8)
            "restore_targets" if empty(&a) => {
                let t: Vec<Value> = self.device.restore_targets().iter().map(|(s, t)| json!([s, t])).collect();
                answer(Ok(obj(json!({"targets": t}))))
            }
            "purge_preview" if empty(&a) => answer(
                self.device.purge_preview().map(|p| obj(json!({"reach_seq": p.reach_seq, "reach_ms": p.reach_ms}))),
            ),
            "purge" if empty(&a) => answer(self.device.purge().map(ticket)),
            "revoke" => {
                let dev = a.string("dev").and_then(|d| strict_json::hex_exact::<16>(&d));
                let replace = match a.value("replace") {
                    Some(Value::Bool(b)) => Some(b),
                    _ => None,
                };
                let (Some(dev), Some(replace)) = (dev, replace) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.revoke(dev, replace).map(ticket))
            }
            "rules_override" => {
                let Some(version) = a.u53("version").and_then(|v| u32::try_from(v).ok()) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.rules_override(version).map(ticket))
            }
            "move_board" => {
                let (Some(host), Some(secret)) = (a.string("host"), a.string("create_secret")) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.move_board(&host, Zeroizing::new(secret)).map(ticket))
            }
            "old_relay_gone" if empty(&a) => answer(self.device.old_relay_gone().map(|()| Map::new())),
            "move_status" if empty(&a) => {
                let m = self.device.move_status();
                // Test only: the move code leaves the device here (as a pairing code does).
                answer(Ok(obj(json!({
                    "code": m.code, "carried_through": m.carried_through, "old_relay_answered": m.old_relay_answered,
                }))))
            }
            "enter_move_code" => {
                let Some(text) = a.string("text") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.enter_move_code(&text).map(|()| Map::new()))
            }
            "follow_address" => {
                let (Some(address), Some(code)) = (a.string("address"), a.string("code")) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.follow_address(&address, &code).map(ticket))
            }
            // Beyond §19.2's table (finding f7-4): `CloseBoard` alone.
            "close_board" => {
                let Some(address) = a.string("address") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.close_board(&address).map(ticket))
            }
            "wait_op" => {
                let (Some(t), Some(timeout)) = (a.u53("ticket"), a.u53("timeout_ms")) else { return bad() };
                if !a.done() || timeout > 60_000 {
                    return bad();
                }
                match self.device.wait_op(t, timeout as u32) {
                    Some(Ok(())) => answer(Ok(obj(json!({"done": true})))),
                    None => answer(Ok(obj(json!({"done": false})))),
                    Some(Err(code)) => answer(Err(crate::derr(code))),
                }
            }
            // Beyond §19.2's table (finding f5-*): the running operations and
            // the identity list of §17.2, and `forget_identity`.
            "ops" if empty(&a) => {
                let o: Vec<Value> = self
                    .device
                    .ops()
                    .iter()
                    .map(|o| json!({"ticket": o.ticket, "kind": o.kind, "stage": o.stage, "started_ms": o.started_ms}))
                    .collect();
                answer(Ok(obj(json!({"ops": o}))))
            }
            "identities" if empty(&a) => {
                let ids: Vec<Value> = self
                    .device
                    .identities()
                    .iter()
                    .map(|i| json!({"board": hex(&i.board_id), "dev": hex(&i.dev), "key_store": i.key_store, "created_ms": i.created_ms, "active": i.active}))
                    .collect();
                answer(Ok(obj(json!({"identities": ids}))))
            }
            "forget_identity" => {
                let board = a.string("board").and_then(|d| strict_json::hex_exact::<16>(&d));
                let dev = a.string("dev").and_then(|d| strict_json::hex_exact::<16>(&d));
                let (Some(board), Some(dev)) = (board, dev) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.forget_identity(board, dev).map(|()| Map::new()))
            }
            // ---- flows (§17.10)
            "resume_create" => {
                let Some(secret) = a.string("create_secret") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.resume_create(Zeroizing::new(secret)).map(|c| obj(json!({"address": c.address}))))
            }
            "abandon_create" if empty(&a) => answer(self.device.abandon_create().map(|()| Map::new())),
            "re_pair" => {
                let (Some(address), Some(code), Some(name)) = (a.string("address"), a.string("code"), a.string("name"))
                else {
                    return bad();
                };
                if !a.done() {
                    return bad();
                }
                answer(self.device.re_pair(&address, Zeroizing::new(code), &name).map(|()| Map::new()))
            }
            "reset_trust" => {
                let (Some(relay), Some(secret), Some(name)) = (a.string("relay"), a.string("create_secret"), a.string("name"))
                else {
                    return bad();
                };
                if !a.done() {
                    return bad();
                }
                let request = CreateRequest {
                    relay_host: relay,
                    create_secret: Zeroizing::new(secret),
                    source: CreateSource::CurrentBoard,
                    device_name: name,
                };
                match self.device.reset_trust(request) {
                    Ok(f) => {
                        self.flow = Some(f);
                        answer(Ok(Map::new()))
                    }
                    Err(e) => answer(Err(e)),
                }
            }
            "export_legacy" => {
                let Some(target) = a.string("target") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.export_legacy(std::path::Path::new(&target)).map(|()| Map::new()))
            }
            // ---- the phone's own picture and the look (§17.12, §19.2)
            "set_own_picture" => {
                let Some(file) = a.string("file") else { return bad() };
                if !a.done() {
                    return bad();
                }
                // The file is read whole, but never more than the call takes
                // plus one byte, so that the facade's own size check answers.
                let bytes = std::fs::File::open(&file).and_then(|f| {
                    use std::io::Read as _;
                    let mut b = Vec::new();
                    f.take(crate::picture::UPLOAD_MAX as u64 + 1).read_to_end(&mut b).map(|_| b)
                });
                let Ok(bytes) = bytes else { return bad() };
                answer(self.device.set_own_picture(bytes).map(|id| obj(json!({"look": id}))))
            }
            "clear_own_picture" if empty(&a) => {
                answer(self.device.clear_own_picture().map(|id| obj(json!({"look": id}))))
            }
            "set_look_dials" => {
                let (Some(blur), Some(light)) = (a.u53("blur"), a.u53("light")) else { return bad() };
                if !a.done() || blur > 100 || light > 100 {
                    return bad();
                }
                answer(self.device.set_look_dials(blur as u8, light as u8).map(|id| obj(json!({"look": id}))))
            }
            "picture" if empty(&a) => {
                let p = self.device.view().picture().map(|p| {
                    json!({
                        "id": p.id,
                        "top": format!("#{:02x}{:02x}{:02x}", p.top[0], p.top[1], p.top[2]),
                        "aspect_milli": p.aspect_milli,
                        "bytes": p.jpeg.len(),
                        "sha256": hex(&<sha2::Sha256 as sha2::Digest>::digest(p.jpeg.as_slice())),
                    })
                });
                answer(Ok(obj(json!({"picture": p}))))
            }
            // ---- platform events (§17.9)
            "set_foreground" => {
                let Some(Value::Bool(visible)) = a.value("visible") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.set_foreground(visible).map(|()| Map::new()))
            }
            "resume" if empty(&a) => answer(self.device.notify_resume().map(|()| Map::new())),
            "ack_set_aside" if empty(&a) => answer(self.device.ack_set_aside().map(|()| Map::new())),
            "set_weather_place" => {
                let source = match a.string("source").as_deref() {
                    Some("home") => crate::WeatherSource::Home,
                    Some("own") => crate::WeatherSource::Own,
                    _ => return bad(),
                };
                let place = match (a.i53("lat"), a.i53("lon")) {
                    (Some(lat), Some(lon)) => match (i32::try_from(lat), i32::try_from(lon)) {
                        (Ok(lat), Ok(lon)) => Some(taskdeck_core::board::Home { lat, lon }),
                        _ => return bad(),
                    },
                    (None, None) => None,
                    _ => return bad(),
                };
                if !a.done() {
                    return bad();
                }
                answer(self.device.set_weather_place(source, place).map(|()| Map::new()))
            }
            "fetch_now" if empty(&a) => answer(self.device.fetch_now().map(|()| Map::new())),
            "overlay" if empty(&a) => {
                let v = self.device.view();
                let overlay = serde_json::to_value(v.overlay()).unwrap_or(Value::Null);
                answer(Ok(obj(json!({"overlay": overlay, "fetched": v.overlay_fetched()}))))
            }
            "weather" if empty(&a) => {
                let v = self.device.view();
                let w = v.weather().map(|(r, fetched_ms, source)| {
                    let source = match source {
                        crate::WeatherSource::Home => "home",
                        crate::WeatherSource::Own => "own",
                    };
                    json!({"fetched_ms": fetched_ms, "source": source, "report": serde_json::to_value(r).unwrap_or(Value::Null)})
                });
                answer(Ok(obj(json!({"weather": w}))))
            }
            "background_sync" => {
                let Some(budget) = a.u53("budget_ms").filter(|b| *b <= 600_000) else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(
                    self.device
                        .background_sync(budget as u32)
                        .map(|o| obj(json!({"synced": o.synced, "queued": o.queued, "head": o.head}))),
                )
            }
            // ---- backups (§17.11, §19.2)
            "backup_now" if empty(&a) => answer(self.device.backup_now().map(|()| Map::new())),
            "backup_status" if empty(&a) => answer(Ok(obj(backup_json(&self.device.backup_status())))),
            "backup_destinations" if empty(&a) => {
                let d: Vec<Value> = self.device.backup_destinations().iter().map(destination_json).collect();
                answer(Ok(obj(json!({"destinations": d}))))
            }
            "pin_fp" => {
                let Some(text) = a.string("text") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.pin_recovery_fingerprint(&text).map(|()| Map::new()))
            }
            "set_destinations" => {
                let Some(Value::Array(list)) = a.value("destinations") else { return bad() };
                if !a.done() {
                    return bad();
                }
                let mut out = Vec::new();
                for d in list {
                    let Value::Object(mut o) = d else { return bad() };
                    let kind = match o.remove("kind") {
                        Some(Value::String(k)) if k == "folder" => crate::DestinationKind::Folder,
                        Some(Value::String(k)) if k == "offline" => crate::DestinationKind::Offline,
                        _ => return bad(),
                    };
                    let (Some(Value::String(path)), Some(Value::String(label))) = (o.remove("path"), o.remove("label")) else {
                        return bad();
                    };
                    if !o.is_empty() {
                        return bad();
                    }
                    out.push(crate::Destination { path: std::path::PathBuf::from(path), kind, label });
                }
                answer(self.device.set_backup_destinations(out).map(|()| Map::new()))
            }
            "delete_backups_before" => {
                let Some(before_ms) = a.i53("before_ms") else { return bad() };
                if !a.done() {
                    return bad();
                }
                answer(self.device.delete_backups_before(before_ms).map(|n| obj(json!({"deleted": n}))))
            }
            "kill" => Step::Kill,
            c if NOT_BUILT.contains(&c) => bad(),
            _ => bad(),
        }
    }
}

fn destination_json(d: &crate::Destination) -> Value {
    let kind = match d.kind {
        crate::DestinationKind::Folder => "folder",
        crate::DestinationKind::Offline => "offline",
    };
    json!({"path": d.path.to_string_lossy(), "kind": kind, "label": d.label})
}

/// `BackupStatus` (§15.6, §17.11) by §6.5's mapping.
fn backup_json(b: &crate::BackupStatus) -> Value {
    let dests: Vec<Value> = b
        .destinations
        .iter()
        .map(|d| {
            json!({
                "path": d.path.to_string_lossy(), "last_good_ms": d.last_good_ms, "last_attempt_ms": d.last_attempt_ms,
                "last_error": d.last_error, "files": d.files, "bytes": d.bytes,
            })
        })
        .collect();
    json!({
        "off_reason": b.off_reason,
        "destinations": dests,
        "last_nightly_day": b.last_nightly_day.map(|d| d.format("%Y-%m-%d").to_string()),
        "last_segment": b.last_segment.as_ref().map(|(m, s)| json!({"month": m, "seq": s})),
        "alarms": b.alarms,
        "pin_needed": b.pin_needed,
        "purge_before_ms": b.purge_before_ms,
        "segment_gap": b.segment_gap.map(|(a, z)| json!([a, z])),
    })
}

fn ticket(t: u64) -> Map<String, Value> {
    obj(json!({"ticket": t}))
}

/// A `NoticeView` (§17.5) by §6.5's mapping, its record as the core's JSON
/// where it has one, else its debug form (a shortcut, finding f5-*).
fn notice_json(n: &crate::NoticeView) -> Value {
    let (kind, record) = match &n.record {
        crate::NoticeRecord::Notice(r) => ("notice", format!("{r:?}")),
        crate::NoticeRecord::Refusal(r) => ("refusal", format!("{r:?}")),
    };
    json!({"seq": n.seq, "index": n.index, "dismissed": n.dismissed, "kind": kind, "record": record})
}

fn changes_json(c: &crate::Changes) -> Value {
    json!({
        "any": c.any, "view": c.view, "status": c.status, "notices": c.notices, "banners": c.banners,
        "overlay": c.overlay, "weather": c.weather, "picture": c.picture, "backup": c.backup,
        "pairing": c.pairing, "ops": c.ops,
    })
}

fn submitted_json(s: &crate::Submitted) -> Value {
    let mut reply = Map::new();
    if let Some(i) = s.reply.id {
        reply.insert("id".into(), json!(i));
    }
    if let Some(i) = s.reply.session {
        reply.insert("session".into(), json!(i));
    }
    if let Some(i) = s.reply.moved {
        reply.insert("moved".into(), json!(i));
    }
    let mut m = Map::new();
    m.insert("reply".into(), Value::Object(reply));
    if let Some(e) = s.entry_id {
        m.insert("entry_id".into(), json!(hex(&e)));
    }
    if let Some(p) = s.provisional_seq {
        m.insert("provisional_seq".into(), json!(p));
    }
    m.insert("view_version".into(), json!(s.view_version));
    Value::Object(m)
}

fn state_name(p: &PairState) -> &'static str {
    match p {
        PairState::Idle => "idle",
        PairState::ShowingCode => "showing_code",
        PairState::ShowSas { .. } => "show_sas",
        PairState::Registering => "registering",
        PairState::AskSas => "ask_sas",
        PairState::Accepted => "accepted",
        PairState::Joining => "joining",
        PairState::Done => "done",
        PairState::Aborted { .. } => "aborted",
    }
}

/// `{"state": …, "sas"?: digits}`, and `reason` for an aborted pairing.
fn pair_json(p: &PairState) -> Value {
    let mut m = Map::new();
    m.insert("state".into(), json!(state_name(p)));
    match p {
        PairState::ShowSas { digits } => {
            m.insert("sas".into(), json!(digits));
        }
        PairState::Aborted { code } => {
            m.insert("reason".into(), json!(code));
        }
        _ => {}
    }
    Value::Object(m)
}

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::LocalOnly => "local_only",
        Mode::Synced => "synced",
        Mode::KeyLost => "key_lost",
    }
}

/// `DeviceStatus` (§17.8) by §6.5's mapping; of the engine's `Status`, the
/// fields the end-to-end tests read (the full mapping is a shortcut, `fit.md`).
fn status_json(s: &DeviceStatus) -> Value {
    let mut m = Map::new();
    if let Some(e) = &s.engine {
        let mut o = Map::new();
        o.insert("session".into(), json!(format!("{:?}", e.session).to_lowercase()));
        o.insert("relay_host".into(), json!(e.relay_host));
        o.insert("push".into(), json!(e.push));
        if let Some(t) = e.last_synced_ms {
            o.insert("last_synced_ms".into(), json!(t));
        }
        if let Some(t) = e.unreachable_since_ms {
            o.insert("unreachable_since_ms".into(), json!(t));
        }
        if let Some(t) = e.paused_until_ms {
            o.insert("paused_until_ms".into(), json!(t));
        }
        o.insert("queued".into(), json!(e.queued));
        o.insert("doomed".into(), json!(e.doomed));
        o.insert("head".into(), json!({"seq": e.head.seq, "chain": hex(&e.head.chain)}));
        o.insert("board_seq".into(), json!(e.board_seq));
        o.insert("fingerprint".into(), json!(e.fingerprint));
        if let Some(h) = &e.halt {
            o.insert("halt".into(), json!({"kind": format!("{:?}", h.kind), "seq": h.seq, "code": h.code}));
        }
        o.insert("stops".into(), json!(e.stops.iter().map(|x| format!("{:?}", x.kind)).collect::<Vec<_>>()));
        o.insert(
            "alarms".into(),
            Value::Array(
                e.alarms
                    .iter()
                    .map(|a| json!({"id": a.id, "kind": format!("{:?}", a.kind), "code": a.code.clone().unwrap_or_default()}))
                    .collect(),
            ),
        );
        o.insert(
            "devices".into(),
            Value::Array(
                e.devices
                    .iter()
                    .map(|d| json!({"dev": hex(&d.dev), "name": d.name, "device_no": d.device_no, "is_self": d.is_self, "last_beat_ms": d.last_beat_ms, "status": format!("{:?}", d.status).to_lowercase()}))
                    .collect(),
            ),
        );
        o.insert(
            "stop_actions".into(),
            json!(e.stops.iter().map(|x| format!("{:?}", x.action)).collect::<Vec<_>>()),
        );
        o.insert(
            "banners".into(),
            Value::Array(
                e.banners
                    .iter()
                    .map(|b| json!({"id": [b.id.0, b.id.1], "kind": format!("{:?}", b.kind), "seq": b.seq, "acked": b.acked}))
                    .collect(),
            ),
        );
        o.insert(
            "ops".into(),
            Value::Array(e.ops.iter().map(|x| json!({"ticket": x.ticket, "kind": x.kind, "stage": x.stage})).collect()),
        );
        o.insert("warnings".into(), json!(e.warnings.iter().map(|w| format!("{w:?}")).collect::<Vec<_>>()));
        if let Some(m) = &e.moving {
            o.insert("moving".into(), json!({"host": m.host, "home_gen": m.home_gen, "fence_seq": m.fence_seq}));
        }
        o.insert("notices_unread".into(), json!(e.notices_unread));
        o.insert("refusals_unread".into(), json!(e.refusals_unread));
        m.insert("engine".into(), Value::Object(o));
    }
    m.insert("mode".into(), json!(mode_name(s.mode)));
    if let Some(a) = &s.relay_address {
        m.insert("relay_address".into(), json!(a));
    }
    m.insert("socket_open".into(), json!(s.socket_open));
    if let Some(a) = s.weather_age_ms {
        m.insert("weather_age_ms".into(), json!(a));
    }
    m.insert("requests_today".into(), json!(s.requests_today));
    m.insert("pairing".into(), pair_json(&s.pairing));
    m.insert("backup".into(), backup_json(&s.backup));
    m.insert("device_name".into(), json!(s.device_name));
    if let Some(a) = &s.set_aside {
        m.insert("set_aside".into(), json!(a));
    }
    let picture = match s.picture {
        crate::PictureStatus::None => "none",
        crate::PictureStatus::Ready => "ready",
        crate::PictureStatus::Failed { code } => code,
    };
    m.insert("picture".into(), json!(picture));
    let l = &s.reminder_leads;
    m.insert(
        "reminder_leads".into(),
        json!({"event": l.event_lead_minutes, "block": l.block_lead_minutes, "due": l.due_lead_minutes}),
    );
    Value::Object(m)
}

/// The binary's `main` (device.md §19.1).
pub fn main() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("run") => match parse_run(&args[1..]) {
            Ok(o) => run(o),
            Err(e) => {
                eprintln!("taskdeck-devicectl: {e}");
                2
            }
        },
        // `import_check(folder)` (§17.12, §18.2): the report and the
        // SHA-256 of the genesis bytes, one JSON line; nothing written.
        Some("import-check") => match args.get(1..) {
            Some([folder]) => match crate::import_check(std::path::Path::new(folder)) {
                Ok(c) => {
                    let r = &c.report;
                    println!(
                        "{}",
                        json!({
                            "ok": true, "genesis_sha256": c.genesis_sha256,
                            "items_task": r.items_task, "items_event": r.items_event, "items_routine": r.items_routine,
                            "blocks": r.blocks, "archive_rows": r.archive_rows, "unreadable_lines": r.unreadable_lines,
                            "subscriptions": r.subscriptions, "notes_scalars": r.notes_scalars,
                            "renumbered": r.renumbered.len(), "warnings": r.warnings.len(),
                        })
                    );
                    0
                }
                Err(e) => {
                    println!("{}", json!({"ok": false, "error": e.code, "message": e.message}));
                    1
                }
            },
            _ => {
                eprintln!("usage: taskdeck-devicectl import-check <folder>");
                2
            }
        },
        _ => {
            eprintln!("usage: taskdeck-devicectl run --data <dir> --keys <dir> [options] | import-check <folder>");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-01-05T12:00:00Z.
    const START_MS: i64 = 1_767_614_400_000;

    fn device(dir: &std::path::Path) -> Ctl {
        let clock = Arc::new(ManualClock::new(START_MS));
        let (d, _) = Device::open(OpenOptions {
            data_dir: dir.join("data"),
            platform: Platform::Linux,
            key_store: Arc::new(FileKeyStore::new(dir.join("keys"))),
            zone: ZoneSource::Table(taskdeck_core::time::TableZone { initial: 0, transitions: Vec::new() }),
            trust: TrustRoots::Platform,
            build_id: "test".into(),
            default_device_name: "desk".into(),
            clock: Some(clock.clone()),
            files: None,
        })
        .expect("opens");
        Ctl::new(d, Some(clock))
    }

    fn answer(c: &mut Ctl, line: &str) -> Value {
        match c.line(line.as_bytes()) {
            Step::Answer(v) | Step::Exit(v, _) => v,
            Step::Kill => panic!("kill"),
        }
    }

    /// DEV-CTL-004: an invalid line is answered with id 0; a valid id with
    /// an unknown `cmd`, missing or mistyped arguments, or an extra member,
    /// with that id; nothing is called.
    #[test]
    fn invalid_requests_are_refused_dev_ctl_004() {
        let t = tempfile::tempdir().expect("tmp");
        let mut c = device(t.path());
        let e = json!({"id": 0, "ok": false, "error": "device/ctl_request"});
        assert_eq!(answer(&mut c, "not json"), e);
        assert_eq!(answer(&mut c, r#"{"id":1,"cmd":"status","cmd":"board"}"#), e, "a duplicate key");
        assert_eq!(answer(&mut c, r#"{"id":1.5,"cmd":"status"}"#), e, "a float id");
        assert_eq!(answer(&mut c, r#"{"id":-1,"cmd":"status"}"#), e);
        assert_eq!(answer(&mut c, r#"{"id":9007199254740992,"cmd":"status"}"#), e, "above 2^53 - 1");
        assert_eq!(answer(&mut c, r#"[1]"#), e);
        assert_eq!(answer(&mut c, r#"{"cmd":"status"}"#), e, "no id");
        let e7 = json!({"id": 7, "ok": false, "error": "device/ctl_request"});
        assert_eq!(answer(&mut c, r#"{"id":7}"#), e7, "no cmd");
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":3}"#), e7);
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"frobnicate"}"#), e7);
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"status","x":1}"#), e7, "an extra member");
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"wait","since":0}"#), e7, "a missing argument");
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"wait","since":"0","timeout_ms":1}"#), e7, "a mistyped one");
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"wait","since":0,"timeout_ms":60001}"#), e7);
        assert_eq!(answer(&mut c, r#"{"id":7,"cmd":"clock"}"#), e7);
        assert!(c.device.shutdown().is_ok());
    }

    /// DEV-CTL-003: a result's members sit beside `id` and `ok`; an empty
    /// result is `{"id", "ok"}` alone; a facade error carries its code.
    #[test]
    fn results_sit_beside_id_and_ok_dev_ctl_003() {
        let t = tempfile::tempdir().expect("tmp");
        let mut c = device(t.path());
        let w = answer(&mut c, r#"{"id":3,"cmd":"wait","since":0,"timeout_ms":0}"#);
        assert_eq!(w["id"], json!(3));
        assert_eq!(w["ok"], json!(true));
        for k in ["any", "view", "status", "notices", "banners", "overlay", "weather", "picture", "backup", "pairing", "ops"] {
            assert!(w[k].is_u64(), "{k} in {w}");
        }
        let c1 = answer(&mut c, r#"{"id":4,"cmd":"clock","advance_ms":1000}"#);
        assert_eq!(c1, json!({"id": 4, "ok": true, "wall_ms": START_MS + 1000}));
        let s = answer(&mut c, r#"{"id":5,"cmd":"status"}"#);
        assert_eq!((s["mode"].as_str(), s["pairing"]["state"].as_str()), (Some("local_only"), Some("idle")));
        let b = answer(&mut c, r#"{"id":6,"cmd":"board"}"#);
        assert_eq!(b, json!({"id": 6, "ok": false, "error": "device/needs_sync"}));
        let j = answer(&mut c, r#"{"id":8,"cmd":"join","address":"relay.example/x","code":"x","name":"n"}"#);
        assert_eq!(j["error"], json!("relay/address"));
        let d = answer(&mut c, r#"{"id":9,"cmd":"shutdown"}"#);
        assert_eq!(d, json!({"id": 9, "ok": true}));
    }

    /// §19.1: `--clock manual` starts at the host's clock, `manual:<ms>` at
    /// `<ms>` within ±(2^53 − 1); anything else is an argument error.
    #[test]
    fn the_manual_clock_starts_at_the_host_or_the_given_ms() {
        let args = |c: &str| -> Vec<String> {
            ["--data", "d", "--keys", "k", "--clock", c].iter().map(|s| s.to_string()).collect()
        };
        let o = parse_run(&args("manual")).expect("manual");
        assert!(o.manual && o.manual_start.is_none());
        let o = parse_run(&args("manual:-5")).expect("manual:-5");
        assert_eq!((o.manual, o.manual_start), (true, Some(-5)));
        let o = parse_run(&args("manual:9007199254740991")).expect("the largest");
        assert_eq!(o.manual_start, Some(9_007_199_254_740_991));
        assert!(parse_run(&args("manual:9007199254740992")).is_err());
        assert!(parse_run(&args("manual:1.5")).is_err());
        assert!(parse_run(&args("manual:")).is_err());
        let o = parse_run(&args("system")).expect("system");
        assert!(!o.manual);
    }

    /// §19.2 `snapshot`: `view().answer_snapshot` of the local-only board.
    #[test]
    fn snapshot_answers_the_page_json() {
        let t = tempfile::tempdir().expect("tmp");
        let mut c = device(t.path());
        let s = answer(&mut c, r#"{"id":2,"cmd":"snapshot","from":"2026-01-05","days":2}"#);
        assert_eq!(s["ok"], json!(true), "{s}");
        assert_eq!(s["snapshot"]["days"].as_array().map(Vec::len), Some(2), "{s}");
        assert_eq!(s["snapshot"]["version"], json!(0));
        let bad = answer(&mut c, r#"{"id":3,"cmd":"snapshot","from":"5 Jan","days":2}"#);
        assert_eq!(bad["error"], json!("device/ctl_request"));
        let q = answer(&mut c, r#"{"id":4,"cmd":"submit_named","intent":{"op":"quick_add","name":"x"}}"#);
        assert_eq!(q["ok"], json!(true), "{q}");
        let r = answer(&mut c, r#"{"id":5,"cmd":"release_hold"}"#);
        assert_eq!(r, json!({"id": 5, "ok": true}));
        let s = answer(&mut c, r#"{"id":6,"cmd":"snapshot","from":"2026-01-05","days":1}"#);
        assert_eq!(s["snapshot"]["version"], json!(1), "{s}");
        assert!(c.device.shutdown().is_ok());
    }

    /// The commands of W3 (§19.2, finding f5-1): their arguments checked,
    /// and in local-only mode the facade's refusals.
    #[test]
    fn operation_commands_in_local_only_mode() {
        let t = tempfile::tempdir().expect("tmp");
        let mut c = device(t.path());
        let dev = "00112233445566778899aabbccddeeff";
        let r = answer(&mut c, &format!(r#"{{"id":1,"cmd":"revoke","dev":"{dev}","replace":false}}"#));
        assert_eq!(r["error"], json!("device/wrong_mode"), "{r}");
        let r = answer(&mut c, r#"{"id":2,"cmd":"revoke","dev":"00","replace":false}"#);
        assert_eq!(r["error"], json!("device/ctl_request"), "a dev of 16 bytes");
        let r = answer(&mut c, r#"{"id":3,"cmd":"ack_banner","banner_id":[5,0]}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"), "{r}");
        let r = answer(&mut c, r#"{"id":4,"cmd":"ack_banner","banner_id":[5,256]}"#);
        assert_eq!(r["error"], json!("device/ctl_request"), "an item index is a u8");
        let r = answer(&mut c, r#"{"id":5,"cmd":"dismiss_alarm","alarm_id":3}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"));
        let r = answer(&mut c, r#"{"id":6,"cmd":"restore_targets"}"#);
        assert_eq!(r, json!({"id": 6, "ok": true, "targets": []}));
        let r = answer(&mut c, r#"{"id":7,"cmd":"wait_op","ticket":9,"timeout_ms":0}"#);
        assert_eq!(r, json!({"id": 7, "ok": true, "done": false}), "an unknown ticket waits to its timeout");
        let r = answer(&mut c, r#"{"id":8,"cmd":"wait_op","ticket":9,"timeout_ms":60001}"#);
        assert_eq!(r["error"], json!("device/ctl_request"));
        let r = answer(&mut c, r#"{"id":9,"cmd":"move_board","host":"relay.example","create_secret":"ab"}"#);
        assert_eq!(r["error"], json!("device/create_secret"));
        let r = answer(&mut c, r#"{"id":10,"cmd":"move_board","host":"ftp://relay.example","create_secret":"ab"}"#);
        assert_eq!(r["error"], json!("device/insecure_url"));
        let r = answer(&mut c, r#"{"id":11,"cmd":"purge_preview"}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"));
        let r = answer(&mut c, r#"{"id":12,"cmd":"ops"}"#);
        assert_eq!(r, json!({"id": 12, "ok": true, "ops": []}));
        let r = answer(&mut c, r#"{"id":13,"cmd":"abandon_create"}"#);
        assert_eq!(r, json!({"id": 13, "ok": true}), "nothing pending: nothing to do");
        let r = answer(&mut c, &format!(r#"{{"id":14,"cmd":"forget_identity","board":"{dev}","dev":"{dev}"}}"#));
        assert_eq!(r, json!({"id": 14, "ok": true}), "an identity that is not there");
        let r = answer(&mut c, r#"{"id":15,"cmd":"set_foreground","visible":false}"#);
        assert_eq!(r, json!({"id": 15, "ok": true}));
        let r = answer(&mut c, r#"{"id":16,"cmd":"resume"}"#);
        assert_eq!(r, json!({"id": 16, "ok": true}));
        let r = answer(&mut c, r#"{"id":17,"cmd":"background_sync","budget_ms":0}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"));
        let r = answer(&mut c, r#"{"id":18,"cmd":"reset_trust","relay":"relay.example","create_secret":"ab","name":"n"}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"), "reset trust needs the synced board (§18.6)");
        let r = answer(&mut c, r#"{"id":19,"cmd":"enter_move_code","text":"x"}"#);
        assert_eq!(r["error"], json!("device/wrong_mode"));
        let r = answer(&mut c, r#"{"id":20,"cmd":"move_status"}"#);
        assert_eq!(r, json!({"id": 20, "ok": true, "code": null, "carried_through": null, "old_relay_answered": null}));
        assert!(c.device.shutdown().is_ok());
    }
}

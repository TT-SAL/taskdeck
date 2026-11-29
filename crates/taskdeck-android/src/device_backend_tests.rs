//! The Rust rows of the route table, the `call` table and the key store,
//! against a real `taskdeck_device::Device` opened in a temporary folder
//! (bridge.md §6, §11.4, §11.5). The key store's vault is the test's own:
//! the real one is Kotlin's, which the instrumented tests drive on a device.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use super::*;
use crate::envelope::parse_request;
use crate::{Backend, OpenConfig, Trust, ZoneJson};

// ---------------------------------------------------------------- a test vault

/// A vault that keeps each alias's key in a map and "wraps" it as the key
/// followed by 28 bytes of SHA-256 of the associated data, so that a wrong
/// associated data does not unwrap. Test only: never a cipher.
#[derive(Default)]
struct TestVault {
    keys: Mutex<HashMap<String, [u8; 32]>>,
    /// A status byte every call answers instead, when set.
    forced: Mutex<Option<Option<u8>>>,
}

fn tag(ad: &[u8]) -> [u8; 28] {
    let d = Sha256::digest(ad);
    let mut t = [0u8; 28];
    t.copy_from_slice(&d[..28]);
    t
}

impl TestVault {
    fn forced(&self) -> Option<Option<Zeroizing<Vec<u8>>>> {
        let f = *self.forced.lock().unwrap();
        f.map(|s| s.map(|b| Zeroizing::new(vec![b])))
    }
}

impl Vault for TestVault {
    fn wrap(&self, alias: &str, ad: &[u8], key: &Zeroizing<[u8; 32]>) -> Option<Zeroizing<Vec<u8>>> {
        if let Some(f) = self.forced() {
            return f;
        }
        self.keys.lock().unwrap().insert(alias.to_string(), **key);
        let mut out = vec![0u8];
        out.extend_from_slice(&key[..]);
        out.extend_from_slice(&tag(ad));
        Some(Zeroizing::new(out))
    }
    fn unwrap(&self, alias: &str, ad: &[u8], wrap: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        if let Some(f) = self.forced() {
            return f;
        }
        let keys = self.keys.lock().unwrap();
        let Some(key) = keys.get(alias) else { return Some(Zeroizing::new(vec![1])) };
        if wrap[32..] != tag(ad) || wrap[..32] != key[..] {
            return Some(Zeroizing::new(vec![2]));
        }
        let mut out = vec![0u8];
        out.extend_from_slice(key);
        Some(Zeroizing::new(out))
    }
    fn delete(&self, alias: &str) -> Option<Zeroizing<Vec<u8>>> {
        if let Some(f) = self.forced() {
            return f;
        }
        let had = self.keys.lock().unwrap().remove(alias).is_some();
        Some(Zeroizing::new(vec![if had { 0 } else { 1 }]))
    }
}

// ---------------------------------------------------------------- the key store

// BRIDGE-KEY-001: the alias, `ld.wrap` and its directory, the three methods.
#[test]
fn the_key_store_keeps_ld_wrap_as_11_5_says() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(TestVault::default());
    let ks = AndroidKeyStore::with_vault(dir.path().to_path_buf(), vault.clone());
    let (board, dev) = ([0xab; 16], [0x01; 16]);
    assert_eq!(ks.kind(), 3);
    assert_eq!(ks.load(&board, &dev), Err(KeyStoreError::NotFound));
    let key = Zeroizing::new([7u8; 32]);
    ks.create(&board, &dev, &key).unwrap();
    let wrap = dir.path().join("sync").join(format!("id-{}-{}", "ab".repeat(16), "01".repeat(16))).join("ld.wrap");
    assert_eq!(std::fs::read(&wrap).unwrap().len(), 60);
    assert!(!wrap.with_file_name("ld.wrap.tmp").exists());
    assert!(vault.keys.lock().unwrap().contains_key(&format!("taskdeck.ld.{}.{}", "ab".repeat(16), "01".repeat(16))));
    assert_eq!(*ks.load(&board, &dev).unwrap(), [7u8; 32]);
    // A wrap of the wrong length does not unwrap.
    std::fs::write(&wrap, [0u8; 59]).unwrap();
    assert_eq!(ks.load(&board, &dev), Err(KeyStoreError::CannotUnwrap));
    // A wrap made for other associated data does not unwrap.
    let mut other = vec![0u8; 32];
    other.extend_from_slice(&tag(b"other"));
    other[..32].copy_from_slice(&[7u8; 32]);
    std::fs::write(&wrap, &other).unwrap();
    assert_eq!(ks.load(&board, &dev), Err(KeyStoreError::CannotUnwrap));
    ks.create(&board, &dev, &key).unwrap();
    ks.delete(&board, &dev).unwrap();
    assert!(!wrap.exists());
    assert_eq!(ks.load(&board, &dev), Err(KeyStoreError::NotFound));
    // A missing `ld.wrap` and a missing alias are not errors.
    ks.delete(&board, &dev).unwrap();
}

// BRIDGE-KEY-002: the status bytes, and a failed JNI call as `Failed`.
#[test]
fn the_status_bytes_map_as_11_5_says() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(TestVault::default());
    let ks = AndroidKeyStore::with_vault(dir.path().to_path_buf(), vault.clone());
    let (board, dev) = ([2; 16], [3; 16]);
    ks.create(&board, &dev, &Zeroizing::new([1; 32])).unwrap();
    for (forced, want) in [
        (Some(1), KeyStoreError::NotFound),
        (Some(2), KeyStoreError::CannotUnwrap),
        (Some(3), KeyStoreError::Unavailable),
        (Some(4), KeyStoreError::Failed),
        (Some(0), KeyStoreError::Failed), // status 0 with no key: the wrong length
        (None, KeyStoreError::Failed),    // a pending exception, cleared
    ] {
        *vault.forced.lock().unwrap() = Some(forced);
        assert_eq!(ks.load(&board, &dev), Err(want), "{forced:?}");
    }
    *vault.forced.lock().unwrap() = Some(Some(3));
    assert_eq!(ks.create(&board, &dev, &Zeroizing::new([1; 32])), Err(KeyStoreError::Unavailable));
    assert_eq!(ks.delete(&board, &dev), Err(KeyStoreError::Unavailable));
}

#[test]
fn ad_l_is_device_md_12_1() {
    let ad = ad_l(&[1; 16], &[2; 16]);
    assert_eq!(ad.len(), 54);
    assert_eq!(&ad[..22], b"taskdeck/v1/local-key\0");
    assert_eq!(&ad[22..38], &[1; 16]);
    assert_eq!(&ad[38..], &[2; 16]);
}

// ---------------------------------------------------------------- a real device

fn config(dir: &std::path::Path) -> OpenConfig {
    OpenConfig {
        data_dir: dir.to_path_buf(),
        api: 36,
        build_id: "test".into(),
        device_name: "Test phone".into(),
        trust: Trust::Platform,
        zone: ZoneJson { initial: 3600, transitions: vec![] },
    }
}

struct Phone {
    _dir: tempfile::TempDir,
    backend: DeviceBackend,
    open: Value,
}

fn phone() -> Phone {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("taskdeck_data");
    std::fs::create_dir(&data).unwrap();
    let ks = Arc::new(AndroidKeyStore::with_vault(data.clone(), Arc::new(TestVault::default())));
    let (backend, open) = DeviceBackend::open_with(&config(&data), ks).expect("the device opens");
    Phone { _dir: dir, backend, open }
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = self.backend.shutdown();
    }
}

fn req(method: &str, path: &str, extra: &str) -> String {
    format!(r#"{{"v":1,"k":"req","id":1,"method":"{method}","path":"{path}"{extra}}}"#)
}

fn body(json: &str) -> String {
    format!(",\"body\":{}", Value::String(json.into()))
}

impl Phone {
    fn send(&self, text: &str) -> Reply {
        let r = parse_request(text).unwrap_or_else(|e| panic!("envelope refused: {e:?}"));
        self.backend.request(&r)
    }
    fn post(&self, path: &str, json: &str) -> Reply {
        self.send(&req("POST", path, &body(json)))
    }
    fn get(&self, path: &str) -> Reply {
        self.send(&req("GET", path, ""))
    }
    fn command(&self, json: &str) -> Reply {
        self.post("/api/command", json)
    }
    fn state(&self) -> String {
        let r = self.get("/api/state?days=7");
        assert_eq!(r.status, 200, "{r:?}");
        r.body.unwrap().to_string()
    }
    fn call(&self, name: &str, args: Value) -> Result<Value, BridgeError> {
        self.backend.call(name, &args)
    }
}

fn error_of(r: &Reply) -> String {
    r.body.as_ref().and_then(|b| b["error"].as_str()).unwrap_or_default().to_string()
}

// bridge.md §11.3: `open`'s result in local-only mode.
#[test]
fn open_answers_11_3() {
    let p = phone();
    assert_eq!(p.open, json!({"ok": true, "mode": "local", "warnings": [], "identity": null}));
    assert_eq!(p.backend.mode(), "local");
}

// The check of milestone M1: an edit through row 3 shows in row 1.
#[test]
fn an_edit_through_command_shows_in_state() {
    let p = phone();
    let r = p.command(r#"{"op":"quick_add","name":"Buy 🍎 apples","deadline":null}"#);
    assert_eq!(r.status, 200, "{r:?}");
    let b = r.body.unwrap();
    assert_eq!(b["ok"], true);
    assert!(b["version"].as_u64().unwrap() >= 1);
    assert!(b.get("id").is_some(), "quick_add's reply has the new id: {b}");
    let state = p.state();
    assert!(state.contains("Buy \u{1f34e} apples"), "{state}");
    // `status` through `call`, serialised by §11.4.1 (BRIDGE-JNI-006).
    let s = p.call("status", json!({})).unwrap();
    assert_eq!(s["mode"], "local_only");
    assert_eq!(s["pairing"], "idle");
    assert_eq!(s["picture"], "none");
    assert_eq!(
        s["reminder_leads"],
        json!({"event_lead_minutes": 10, "block_lead_minutes": 0, "due_lead_minutes": 0}),
        "the leads read back (android s3-2)"
    );
    assert!(s.get("engine").is_none(), "no engine in local-only mode: an absent member");
    assert!(s["backup"].is_object());
}

// BRIDGE-VERB-001, BRIDGE-ROUTE-008: the 17 verbs pass the allow-list; the
// list of §6.6 is refused with 403 and never reaches the facade.
#[test]
fn the_17_verbs_pass_and_section_6_6_is_refused() {
    let p = phone();
    for op in VERBS {
        let r = p.command(&format!(r#"{{"op":"{op}"}}"#));
        assert_ne!(r.status, 403, "{op} is one of the 17: {r:?}");
    }
    let before = p.state();
    for op in [
        "add",
        "forget",
        "forget_archived",
        "add_subscription",
        "remove_subscription",
        "rename_subscription",
        "set_subscription_color",
        "set_subscription_enabled",
        "set_palette",
        "set_home",
        "set_picture",
        "snapshot",
        "feed",
        "board",
        "upgrade_rules",
        "reset",
    ] {
        let r = p.command(&format!(r#"{{"op":"{op}","name":"x","url":"https://example.com/a.ics"}}"#));
        assert_eq!(r.status, 403, "{op}");
        assert_eq!(error_of(&r), "That is not something this phone can do.");
    }
    for bad in [r#"{"name":"x"}"#, r#"{"op":5}"#, r#"{"op":null}"#] {
        assert_eq!(p.command(bad).status, 403, "{bad}");
    }
    for bad in ["[]", "\"quick_add\"", "not json", r#"{"op":"quick_add","op":"add"}"#, r#"{"op":"quick_add","n":1.5}"#] {
        let r = p.command(bad);
        assert_eq!((r.status, error_of(&r).as_str()), (400, "Could not read the command."), "{bad}");
    }
    assert_eq!(p.state(), before, "nothing refused reached the board");
}

// BRIDGE-ROUTE-002, §6.6: every other route is 404 `bridge/no_route`.
#[test]
fn every_other_route_is_no_route() {
    let p = phone();
    for (m, path) in [
        ("GET", "/api/wait"),
        ("GET", "/api/board"),
        ("GET", "/calendar.ics"),
        ("GET", "/manifest.webmanifest"),
        ("GET", "/sw.js"),
        ("GET", "/icon.png"),
        ("GET", "/icon-192.png"),
        ("GET", "/icon-512.png"),
        ("GET", "/api/echo"),
        ("POST", "/api/state"),
        ("GET", "/api/command"),
        ("POST", "/api/place"),
        ("POST", "/api/prefs"),
        ("POST", "/api/screen"),
        ("GET", "/api/state/"),
        ("GET", "/API/state"),
    ] {
        let r = p.send(&req(m, path, ""));
        assert_eq!((r.status, error_of(&r).as_str()), (404, "No such page."), "{m} {path}");
    }
    // BRIDGE-MSG-012: `body_b64` anywhere but the picture's route.
    let r = p.send(&req("POST", "/api/command", ",\"body_b64\":\"AAAA\""));
    assert_eq!(r.status, 400);
}

// BRIDGE-VERB-003: a held key answers with its reply and submits nothing.
#[test]
fn the_request_key_cache_holds_2xx_replies() {
    let p = phone();
    let keyed = |name: &str, key: &str| {
        let b = body(&format!(r#"{{"op":"quick_add","name":"{name}","deadline":null}}"#));
        p.send(&req("POST", "/api/command", &format!("{b},\"headers\":{{\"request_key\":\"{key}\"}}")))
    };
    let first = keyed("Once only", "key-1");
    assert_eq!(first.status, 200);
    let again = keyed("Once only", "key-1");
    assert_eq!(again, first, "the held reply");
    let state: Value = serde_json::from_str(&p.state()).unwrap();
    let named = state["items"].as_array().unwrap().iter().filter(|i| i["name"] == "Once only").count();
    assert_eq!(named, 1, "submitted once: {state}");
    // An error is not held: the same key runs again.
    let gone = |key: &str| {
        let b = body(r#"{"op":"complete","id":987654,"at":"2026-11-22T08:00:00Z"}"#);
        p.send(&req("POST", "/api/command", &format!("{b},\"headers\":{{\"request_key\":\"{key}\"}}")))
    };
    assert_eq!(gone("key-2").status, 410);
    assert_eq!(gone("key-2").status, 410);
    // The cache keeps the last 1,024 keys, in insertion order.
    let mut c = KeyCache::default();
    for i in 0..1_025 {
        c.hold(format!("k{i}"), Reply::ok(json!(i)));
    }
    assert!(c.get("k0").is_none());
    assert_eq!(c.get("k1"), Some(Reply::ok(json!(1))));
    assert_eq!(c.get("k1024"), Some(Reply::ok(json!(1024))));
}

// BRIDGE-ROUTE-007: facade errors by the first matching row of §6.5.
#[test]
fn facade_errors_map_as_6_5() {
    let p = phone();
    let r = p.command(r#"{"op":"complete","id":987654,"at":"2026-11-22T08:00:00Z"}"#);
    assert_eq!((r.status, error_of(&r).as_str()), (410, "That item is no longer on the board."));
    let r = p.command(r#"{"op":"quick_add","name":"   ","deadline":null}"#);
    assert_eq!((r.status, error_of(&r).as_str()), (400, "A task needs a name."));
    let e = |code: &'static str, status: Option<u16>| map_error(&DeviceError { code, status, message: None });
    assert_eq!(e("engine/not_joined", None).status, 503);
    assert_eq!(e("engine/revoked", None).status, 409);
    assert_eq!(e("engine/clock_unconfirmed", None).status, 409);
    assert_eq!(e("engine/trial_panic", None).status, 500);
    let refused = e("core/gone", None);
    assert_eq!((refused.status, error_of(&refused).as_str()), (409, "TaskDeck refused that (`core/gone`)."));
    assert_eq!(e("device/write_failed", None).status, 500);
    assert_eq!(e("device/needs_sync", None).status, 400);
    assert_eq!(e("device/picture_too_large", None).status, 400);
    assert_eq!(e("device/picture_decode", None).status, 400);
    assert_eq!(e("device/closed", None).status, 503);
    assert_eq!(e("device/wrong_mode", None).status, 503);
    let other = e("relay/xyz", None);
    assert_eq!((other.status, error_of(&other).as_str()), (500, "TaskDeck could not do that (`relay/xyz`)."));
}

// bridge.md §6.4.1: the query of `GET /api/state`.
#[test]
fn the_state_query_parses_as_6_4_1() {
    let p = phone();
    let ok = p.get("/api/state?from=2026-11-02&days=3");
    assert_eq!(ok.status, 200);
    let days = ok.body.as_ref().unwrap()["days"].as_array().map(Vec::len);
    assert_eq!(days, Some(3), "{:?}", ok.body);
    let clamped = p.get("/api/state?from=2026-11-02&days=99");
    assert_eq!(clamped.body.unwrap()["days"].as_array().map(Vec::len), Some(31));
    let zero = p.get("/api/state?days=0");
    assert_eq!(zero.body.unwrap()["days"].as_array().map(Vec::len), Some(1));
    let first_wins = p.get("/api/state?days=2&days=5&unknown=1");
    assert_eq!(first_wins.body.unwrap()["days"].as_array().map(Vec::len), Some(2));
    let bad = p.get("/api/state?from=2026-13-01");
    assert_eq!((bad.status, error_of(&bad).as_str()), (400, "`from` should be a date like 2026-09-04, not `2026-13-01`."));
    let early = p.get("/api/state?from=1969-12-31");
    assert_eq!(early.status, 400);
    let bad = p.get("/api/state?days=two");
    assert_eq!((bad.status, error_of(&bad).as_str()), (400, "`days` should be a number, not `two`."));
    let bad = p.get("/api/state?days=-1");
    assert_eq!(bad.status, 400);
}

// Rows 2, 4, 5 and 8 to 11 (bridge.md §6.4.2 to §6.4.6).
#[test]
fn the_other_rust_rows() {
    let p = phone();
    let w = p.get("/api/weather");
    assert_eq!(w.status, 503);
    assert_eq!(error_of(&w), "No forecast yet. TaskDeck fetches one when it starts and every ten minutes after.");
    // Row 4: the body is checked first, then the facade (android j1-2): in
    // local-only mode no picture is shown, so the dials are kept with no id.
    assert_eq!(error_of(&p.post("/api/look", r#"{"blur":1}"#)), "That is not a pair of dials.");
    assert_eq!(p.post("/api/look", r#"{"blur":-1,"light":2}"#).status, 400);
    let look = p.post("/api/look", r#"{"blur":500,"light":2,"other":true}"#);
    assert_eq!(look, Reply::ok(json!({"ok": true, "id": null, "kept": false})));
    let state = p.get("/api/state").body.unwrap();
    assert_eq!(state["dials"], json!({"blur": 100, "light": 2}), "the snapshot's dials follow");
    // Row 5: the checks of §6.4.4, then the facade, which needs synced mode.
    let pic = |extra: &str| p.send(&req("POST", "/api/background", extra));
    assert_eq!(error_of(&pic("")), "That file is not a picture this can read.");
    assert_eq!(error_of(&pic(",\"body_b64\":\"AAAA\"")), "That file is not a picture this can read.");
    assert_eq!(error_of(&pic(",\"body_b64\":\"\"")), "That request is too large.");
    let local = pic(",\"body_b64\":\"/9j/\"");
    assert_eq!(
        (local.status, error_of(&local).as_str()),
        (400, "Pair this phone with the board first; then it can keep a picture of its own."),
        "FF D8 FF passes the checks"
    );
    assert_eq!(pic(",\"headers\":{\"clear\":true}").status, 400);
    assert_eq!(pic(",\"body\":\"{}\",\"headers\":{\"clear\":true}").status, 400);
    // Rows 8 to 11.
    assert_eq!(p.get("/api/notes_merge"), Reply::ok(json!({"merge": null})));
    assert_eq!(p.post("/api/notice", r#"{"seq":1}"#).status, 400);
    assert_eq!(p.post("/api/notice", r#"{"seq":1,"index":4294967296}"#), Reply::ok(json!({"ok": true})));
    let discard = p.post("/api/notes_discard", "{}");
    assert_eq!(discard.status, 200, "{discard:?}");
    assert_eq!(p.post("/api/notes_discard", r#"{"x":1}"#).status, 400);
    assert_eq!(p.post("/api/notes_resolve", r#"{"text":1}"#).status, 400);
    let resolve = p.post("/api/notes_resolve", r#"{"text":"merged"}"#);
    assert_ne!(resolve.status, 404, "{resolve:?}");
}

// BRIDGE-JNI-005: each row's arguments checked before the facade; unknown
// names refused.
#[test]
fn the_call_table_checks_its_arguments() {
    let p = phone();
    let bad = |name: &str, args: Value| {
        let r = p.call(name, args.clone());
        assert_eq!(r.map(|_| ()).map_err(|e| e.code), Err("bridge/bad_args"), "{name} {args}");
    };
    bad("status", json!({"x": 1}));
    bad("status", json!([]));
    bad("set_foreground", json!({"visible": 1}));
    bad("set_zone", json!({}));
    bad("background_sync", json!({"budget_ms": 0}));
    bad("background_sync", json!({"budget_ms": 600001}));
    bad("reminders", json!({"from_ms": 0}));
    bad("submit_intent", json!({"intent": r#"{"op":"quick_add","name":"x"}"#}));
    bad("submit_intent", json!({"intent": "not json"}));
    bad("set_weather_place", json!({"source": "own", "lat": 9001, "lon": 0}));
    bad("set_weather_place", json!({"source": "own", "lat": 0, "lon": -18001}));
    bad("set_weather_place", json!({"source": "home", "lat": 0}));
    bad("set_weather_place", json!({"source": "there"}));
    bad("set_reminder_leads", json!({"event": 1441, "block": 0, "due": 0}));
    bad("ack_banner", json!({"seq": 1, "index": 256}));
    bad("dismiss_alarm", json!({"id": -1}));
    bad("confirm_clock", json!({"now": true}));
    bad("adopt", json!({"dev": "AB".repeat(16), "typed_fp": "x"}));
    bad("revoke", json!({"dev": "ab".repeat(15), "replace": false}));
    bad("revoke", json!({"dev": "ab".repeat(16)}));
    bad("join_sas", json!({"digits": "12345"}));
    bad("join_sas", json!({"digits": "12345a"}));
    bad("enter_move_code", json!({"text": ""}));
    bad("enter_move_code", json!({"text": "x".repeat(65)}));
    bad("follow_address", json!({"address": "", "code": "c"}));
    bad("wait_op", json!({"ticket": 1, "timeout_ms": 0}));
    bad("wait_op", json!({"ticket": 1, "timeout_ms": 60001}));
    bad("forget_identity", json!({"board": "ab".repeat(16)}));
    assert_eq!(p.call("nope", json!({})).map(|_| ()).map_err(|e| e.code), Err("bridge/call_unknown"));
    assert_eq!(p.call("join", json!({})).map(|_| ()).map_err(|e| e.code), Err("bridge/call_unknown"));
    // Good arguments reach the facade.
    assert_eq!(p.call("set_foreground", json!({"visible": true})), Ok(Value::Null));
    assert_eq!(p.call("ops", json!({})), Ok(json!([])));
    assert_eq!(p.call("identities", json!({})), Ok(json!([])));
    assert_eq!(p.call("wait_op", json!({"ticket": 99, "timeout_ms": 1})), Ok(Value::Null));
    let zone = json!({"zone": {"initial": 0, "transitions": [[1000, 3600]]}});
    assert_eq!(p.call("set_zone", zone), Ok(Value::Null));
    assert_eq!(p.call("set_weather_place", json!({"source": "own", "lat": 5237, "lon": -12})), Ok(Value::Null));
    assert_eq!(p.call("set_reminder_leads", json!({"event": 10, "block": 5, "due": 0})), Ok(Value::Null));
    let r = p.call("reminders", json!({"from_ms": 0, "until_ms": 4_102_444_800_000_i64}));
    assert_eq!(r.map(|v| v.is_array()), Ok(true));
    // A facade error crosses with its code (§11.4).
    let e = p.call("background_sync", json!({"budget_ms": 1})).unwrap_err();
    assert_eq!(e.code, "device/wrong_mode");
    // callSecret: its names and its arguments.
    let code = || Zeroizing::new("ABCD-EFGH".to_string());
    let e = p.backend.call_secret("status", &json!({}), code()).unwrap_err();
    assert_eq!(e.code, "bridge/call_unknown");
    let e = p.backend.call_secret("join", &json!({"address": "x"}), code()).unwrap_err();
    assert_eq!(e.code, "bridge/bad_args");
    let e = p.backend.call_secret("join", &json!({"address": "x", "device_name": "P"}), Zeroizing::new(String::new()));
    assert_eq!(e.unwrap_err().code, "bridge/bad_args");
    let e = p.backend.call_secret("join", &json!({"address": "not an address", "device_name": "P"}), code());
    assert_ne!(e.unwrap_err().code, "bridge/bad_args", "well-formed arguments reach the facade");
}

// bridge.md §15.2: the records.
#[test]
fn a_reminder_record_carries_its_actions() {
    use taskdeck_core::reminders::{Reminder, ReminderKind};
    let zone = taskdeck_core::time::TableZone::new(3600, vec![]).unwrap();
    let at = Instant::from_at_ms(1_764_403_200_000).unwrap(); // 2025-11-29T08:00:00Z, 09:00 local
    let fire = Instant::from_at_ms(1_764_402_600_000).unwrap();
    let block = Reminder {
        key: "block:7:3:x".into(),
        kind: ReminderKind::Block,
        item: 7,
        sid: Some(3),
        at,
        fire_at: fire,
        minutes: Some(45),
        name: "Write".into(),
    };
    let v = reminders::record_json(&block, &zone);
    assert_eq!(v["at_ms"], 1_764_403_200_000_i64);
    assert_eq!(v["fire_ms"], 1_764_402_600_000_i64);
    assert_eq!(v["kind"], "block");
    assert_eq!(v["name"], "Write");
    assert_eq!(v["done"], r#"{"op":"complete","id":7}"#);
    assert_eq!(v["tomorrow"], r#"{"op":"move_block","id":7,"session":3,"day":"2025-11-30","start":540,"minutes":45}"#);
    let due = Reminder { kind: ReminderKind::Due, sid: None, minutes: None, ..block.clone() };
    let v = reminders::record_json(&due, &zone);
    assert_eq!(v["tomorrow"], r#"{"op":"set_deadline","id":7,"deadline":"2025-11-30T09:00"}"#);
    let event = Reminder { kind: ReminderKind::Event, ..block.clone() };
    let v = reminders::record_json(&event, &zone);
    assert!(v.get("done").is_none() && v.get("tomorrow").is_none());
}

// The process-wide backend through the entry functions: open, edit, a
// second open answers `already`, close, and the folder opens again with the
// edit (the host's half of the process-death check).
#[test]
fn the_entries_open_edit_close_and_open_again() {
    let _g = crate::entries::tests::lock();
    crate::entries::tests::install(None);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("taskdeck_data");
    std::fs::create_dir(&data).unwrap();
    let open = |c: &OpenConfig| {
        let ks = Arc::new(AndroidKeyStore::with_vault(c.data_dir.clone(), Arc::new(TestVault::default())));
        let (b, v) = DeviceBackend::open_with(c, ks).unwrap();
        crate::entries::tests::install(Some(Arc::new(b)));
        v
    };
    assert_eq!(open(&config(&data))["mode"], "local");
    let again: Value = serde_json::from_str(&crate::entries::open("{}")).unwrap();
    assert_eq!(again, json!({"ok": true, "mode": "local", "already": true}));
    let cmd = req("POST", "/api/command", &body(r#"{"op":"quick_add","name":"Survives a restart","deadline":null}"#));
    let r: Value = serde_json::from_str(&crate::entries::request(&cmd)).unwrap();
    assert_eq!(r["status"], 200, "{r}");
    let changes: Value = serde_json::from_str(&crate::entries::changes()).unwrap();
    assert!(changes["any"].as_u64().unwrap() >= 1);
    for k in ["view", "status", "notices", "banners", "overlay", "weather", "picture", "backup", "pairing", "ops"] {
        assert!(changes[k].is_u64(), "{k}");
    }
    assert_eq!(crate::entries::close(), r#"{"ok":true}"#);
    open(&config(&data));
    let state: Value = serde_json::from_str(&crate::entries::request(&req("GET", "/api/state?days=7", ""))).unwrap();
    assert!(state.to_string().contains("Survives a restart"), "{state}");
    crate::entries::tests::install(None);
}

// BRIDGE-EVT-002, -003 (notes p2b-1): the watcher's three `call` names build §5.4's
// tables; in local-only mode the counts are 0, nothing is pending and no
// device is known. Both take `{}` only.
#[test]
fn the_event_data_of_5_4() {
    let p = phone();
    let s = p.call("sync_data", json!({})).unwrap();
    assert_eq!(
        s,
        json!({"mode": "local", "queued": 0, "doomed": 0, "halted": false, "stopped": false, "banners": 0, "pending": []})
    );
    let n = p.call("notices_data", json!({})).unwrap();
    assert_eq!(n, json!({"devices": {}, "records": []}));
    for name in ["sync_data", "notices_data"] {
        let r = p.call(name, json!({"x": 1}));
        assert_eq!(r.map(|_| ()).map_err(|e| e.code), Err("bridge/bad_args"), "{name}");
    }
    // `changed`'s data is the published version (BRIDGE-EVT-002): the verb's reply names it.
    let before = p.call("changed_data", json!({})).unwrap()["version"].as_u64().unwrap();
    let r = p.command(r#"{"op":"quick_add","name":"x","deadline":null}"#);
    assert_eq!(r.status, 200);
    let after = p.call("changed_data", json!({})).unwrap();
    assert_eq!(after, json!({"version": r.body.unwrap()["version"]}));
    assert!(after["version"].as_u64().unwrap() > before);
    assert!(p.call("changed_data", json!({"x": 1})).is_err());
    // An edit leaves local-only mode's tables as they were.
    assert_eq!(p.call("sync_data", json!({})).unwrap()["pending"], json!([]));
}

//! The entry points as text in, text out (bridge.md §11.2, §11.6): what each
//! JNI function of `jni_entry` answers once its arguments are Rust values.
//! The process-wide backend lives here (§4.3, BRIDGE-PROC-005), and every
//! entry body runs inside [`guard`] (BRIDGE-GEN-003, BRIDGE-JNI-007).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::envelope::{self, Reply};
use crate::{Backend, BridgeError};

/// The open backend of the process (bridge.md §4.3). Held only to clone the
/// handle or to change it; no facade call under it (BRIDGE-PROC-005).
static CORE: Mutex<Option<Arc<dyn Backend>>> = Mutex::new(None);
/// Serialises `open` and `close` (never held by a request or a call).
static OPENING: Mutex<()> = Mutex::new(());

/// The open backend, cloned.
fn core() -> Option<Arc<dyn Backend>> {
    CORE.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

fn set_core(b: Option<Arc<dyn Backend>>) -> Option<Arc<dyn Backend>> {
    std::mem::replace(&mut *CORE.lock().unwrap_or_else(|p| p.into_inner()), b)
}

/// What `request` answers on a caught panic (bridge.md §11.6).
pub(crate) const PANIC_REQUEST: &str = r#"{"status":500,"body":{"error":"TaskDeck hit a fault and did not do that."}}"#;
/// What `picture` answers on a caught panic (bridge.md §11.6).
pub(crate) const PANIC_PICTURE: &str = "";
/// What every other entry point answers on a caught panic (bridge.md §11.6).
pub(crate) const PANIC_OTHER: &str = r#"{"ok":false,"code":"bridge/panic"}"#;
/// A string argument with an unpaired surrogate (BRIDGE-JNI-003), for the
/// entry points answering `{"ok": …}`.
pub(crate) const BAD_TEXT: &str = r#"{"ok":false,"code":"bridge/bad_text","message":"bridge/bad_text"}"#;
/// The same for `request`, whose answer is a reply (notes j1-4).
pub(crate) const BAD_TEXT_REQUEST: &str =
    r#"{"status":400,"body":{"error":"The app sent a request this phone could not read."}}"#;

/// Runs an entry body, answering a caught panic with `on_panic` and nothing
/// of the panic's message (BRIDGE-GEN-003, BRIDGE-JNI-007).
pub(crate) fn guard(on_panic: &str, body: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(s) => s,
        Err(payload) => {
            // Dropping a payload can itself panic; forget it instead.
            std::mem::forget(payload);
            on_panic.to_string()
        }
    }
}

/// A Java string's UTF-16 units decoded strictly: `None` for an unpaired
/// surrogate (BRIDGE-JNI-003).
pub(crate) fn decode_utf16(units: &[u16]) -> Option<String> {
    String::from_utf16(units).ok()
}

/// A Rust string as the UTF-16 units of a Java string; every scalar above
/// U+FFFF becomes its surrogate pair (BRIDGE-JNI-003).
pub(crate) fn encode_utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn error_json(e: &BridgeError) -> String {
    json!({ "ok": false, "code": e.code, "message": e.message.clone().unwrap_or_else(|| e.code.to_string()) }).to_string()
}

fn not_open() -> BridgeError {
    BridgeError { code: "bridge/not_open", message: Some("TaskDeck's board is not open.".into()) }
}

/// `open(config)` (bridge.md §11.2, §11.3). A second `open` while open
/// answers the current mode with `"already": true` and opens nothing.
pub(crate) fn open(config: &str) -> String {
    let _opening = OPENING.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(b) = core() {
        return json!({ "ok": true, "mode": b.mode(), "already": true }).to_string();
    }
    let config = match crate::parse_open_config(config) {
        Ok(c) => c,
        Err(e) => return json!({ "ok": false, "code": e.code, "message": e.message }).to_string(),
    };
    match open_backend(&config) {
        Ok((backend, result)) => {
            set_core(Some(backend));
            result.to_string()
        }
        Err(e) => json!({ "ok": false, "code": e.code, "message": e.message }).to_string(),
    }
}

#[cfg(feature = "backend-device")]
fn open_backend(config: &crate::OpenConfig) -> Result<(Arc<dyn Backend>, Value), BridgeError> {
    let (b, result) = crate::DeviceBackend::open(config)?;
    Ok((Arc::new(b), result))
}

#[cfg(not(feature = "backend-device"))]
fn open_backend(_config: &crate::OpenConfig) -> Result<(Arc<dyn Backend>, Value), BridgeError> {
    Err(BridgeError::code("bridge/not_built"))
}

/// `close()` (bridge.md §11.2; tests only): shuts the backend down.
pub(crate) fn close() -> String {
    let _opening = OPENING.lock().unwrap_or_else(|p| p.into_inner());
    match set_core(None) {
        None => json!({ "ok": true }).to_string(),
        Some(b) => match b.shutdown() {
            Ok(()) => json!({ "ok": true }).to_string(),
            Err(e) => error_json(&e),
        },
    }
}

/// `request(envelope)` (bridge.md §11.2, §6.1 step 4, §6.5).
pub(crate) fn request(text: &str) -> String {
    let request = match envelope::parse_request(text) {
        Ok(r) => r,
        Err(reply) => return envelope::reply_json(&reply),
    };
    let reply = match core() {
        Some(b) => b.request(&request),
        None => Reply::error(503, "TaskDeck's board is not open. Close the app and open it again."),
    };
    envelope::reply_json(&reply)
}

/// The longest `call` arguments read (BRIDGE-GEN-004; notes j1-4).
pub(crate) const MAX_ARGS: usize = 65_536;

fn parse_args(args: &str) -> Result<Value, BridgeError> {
    if args.len() > MAX_ARGS {
        return Err(BridgeError::code("bridge/bad_args"));
    }
    crate::strict::parse(args).ok_or_else(|| BridgeError::code("bridge/bad_args"))
}

fn call_result(r: Result<Value, BridgeError>) -> String {
    match r {
        Ok(value) => json!({ "ok": true, "value": value }).to_string(),
        Err(e) => error_json(&e),
    }
}

/// `call(name, args)` (bridge.md §11.2, §11.4).
pub(crate) fn call(name: &str, args: &str) -> String {
    let r = parse_args(args).and_then(|args| match core() {
        Some(b) => b.call(name, &args),
        None => Err(not_open()),
    });
    call_result(r)
}

/// `callSecret(name, args, secret)` (bridge.md §11.2, BRIDGE-JNI-004): the
/// code's bytes, already copied out of the Java array, as `Zeroizing`.
pub(crate) fn call_secret(name: &str, args: &str, secret: Zeroizing<Vec<u8>>) -> String {
    let code = match std::str::from_utf8(&secret) {
        Ok(s) => Zeroizing::new(s.to_string()),
        Err(_) => return error_json(&BridgeError::code("bridge/bad_args")),
    };
    drop(secret);
    let r = parse_args(args).and_then(|args| match core() {
        Some(b) => b.call_secret(name, &args, code),
        None => Err(not_open()),
    });
    call_result(r)
}

fn not_open_counters() -> String {
    json!({ "ok": false, "code": "bridge/not_open" }).to_string()
}

/// `changes()` (bridge.md §11.2): never waits.
pub(crate) fn changes() -> String {
    match core() {
        Some(b) => b.changes().to_string(),
        None => not_open_counters(),
    }
}

/// `waitForChange(sinceAny, timeoutMs)` (bridge.md §11.2): `timeoutMs` taken
/// into 1 to 60,000; before `open`, sleeps it so that the watcher does not spin.
pub(crate) fn wait_for_change(since_any: i64, timeout_ms: i32) -> String {
    let timeout = timeout_ms.clamp(1, 60_000) as u32;
    let since = u64::try_from(since_any).unwrap_or(0);
    match core() {
        Some(b) => b.wait_for_change(since, timeout).to_string(),
        None => {
            std::thread::sleep(std::time::Duration::from_millis(u64::from(timeout)));
            not_open_counters()
        }
    }
}

/// `picture(id)` (bridge.md §11.2): the base64 of the `look` bytes, or `""`.
pub(crate) fn picture(id: &str) -> String {
    use base64::Engine as _;
    if id.len() != 16 {
        return String::new();
    }
    match core().and_then(|b| b.picture(id)) {
        Some(bytes) => base64::engine::general_purpose::STANDARD.encode(bytes.as_slice()),
        None => String::new(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Tests that install a backend into the process-wide `CORE` take this.
    pub(crate) static CORE_TEST: Mutex<()> = Mutex::new(());

    pub(crate) fn lock() -> std::sync::MutexGuard<'static, ()> {
        CORE_TEST.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn install(b: Option<Arc<dyn Backend>>) {
        let old = set_core(b);
        if let Some(old) = old {
            let _ = old.shutdown();
        }
    }

    /// A backend whose every method panics (BRIDGE-JNI-007).
    struct Panics;

    impl Backend for Panics {
        fn request(&self, _: &envelope::Request) -> Reply {
            panic!("secret board text")
        }
        fn call(&self, _: &str, _: &Value) -> Result<Value, BridgeError> {
            panic!("secret board text")
        }
        fn call_secret(&self, _: &str, _: &Value, _: Zeroizing<String>) -> Result<Value, BridgeError> {
            panic!("secret board text")
        }
        fn changes(&self) -> Value {
            panic!("secret board text")
        }
        fn wait_for_change(&self, _: u64, _: u32) -> Value {
            panic!("secret board text")
        }
        fn picture(&self, _: &str) -> Option<Arc<Vec<u8>>> {
            panic!("secret board text")
        }
        fn mode(&self) -> &'static str {
            panic!("secret board text")
        }
        fn shutdown(&self) -> Result<(), BridgeError> {
            Ok(())
        }
    }

    const GET_STATE: &str = r#"{"v":1,"k":"req","id":1,"method":"GET","path":"/api/state"}"#;

    fn valid_json(s: &str) -> Value {
        serde_json::from_str(s).unwrap_or_else(|_| panic!("not JSON: {s}"))
    }

    // BRIDGE-JNI-002: before `open`, every entry point answers §11.2's last paragraph.
    #[test]
    fn before_open_every_entry_answers_valid_json() {
        let _g = lock();
        install(None);
        let r = valid_json(&request(GET_STATE));
        assert_eq!(r["status"], 503);
        assert!(r["body"]["error"].is_string());
        assert_eq!(valid_json(&call("status", "{}"))["code"], "bridge/not_open");
        assert_eq!(valid_json(&call_secret("join", "{}", Zeroizing::new(b"x".to_vec())))["code"], "bridge/not_open");
        assert_eq!(valid_json(&changes()), json!({"ok": false, "code": "bridge/not_open"}));
        let t = std::time::Instant::now();
        assert_eq!(valid_json(&wait_for_change(0, 30)), json!({"ok": false, "code": "bridge/not_open"}));
        assert!(t.elapsed() >= std::time::Duration::from_millis(30), "it sleeps its timeout");
        assert_eq!(picture("0123456789abcdef"), "");
        assert_eq!(valid_json(&close()), json!({"ok": true}));
        // A bad envelope is still a 400, open or not.
        assert_eq!(valid_json(&request("{"))["status"], 400);
        assert_eq!(valid_json(&call("status", "{"))["code"], "bridge/bad_args");
        let r = valid_json(&open("{}"));
        assert_eq!(r["ok"], false);
        assert_eq!(r["code"], "bridge/bad_args");
    }

    // BRIDGE-GEN-003, BRIDGE-JNI-007: a caught panic is answered as §11.6,
    // without its message, and the backend stays usable.
    #[test]
    fn a_panic_in_an_entry_body_is_answered_as_11_6() {
        let _g = lock();
        install(Some(Arc::new(Panics)));
        let silent = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let r = guard(PANIC_REQUEST, || request(GET_STATE));
        assert_eq!(valid_json(&r), json!({"status": 500, "body": {"error": "TaskDeck hit a fault and did not do that."}}));
        assert_eq!(guard(PANIC_PICTURE, || picture("0123456789abcdef")), "");
        for r in [
            guard(PANIC_OTHER, || call("status", "{}")),
            guard(PANIC_OTHER, || call_secret("join", "{}", Zeroizing::new(Vec::new()))),
            guard(PANIC_OTHER, changes),
            guard(PANIC_OTHER, || wait_for_change(0, 1)),
            guard(PANIC_OTHER, || open("{}")),
        ] {
            assert_eq!(valid_json(&r), json!({"ok": false, "code": "bridge/panic"}));
            assert!(!r.contains("secret"));
        }
        // Still usable: the next call panics again, and is caught again.
        assert_eq!(valid_json(&guard(PANIC_OTHER, changes))["code"], "bridge/panic");
        std::panic::set_hook(silent);
        install(None);
    }

    // BRIDGE-JNI-003: every scalar crosses, an unpaired surrogate is refused.
    #[test]
    fn strings_cross_as_utf16_without_loss() {
        let text = "a\u{e9}\u{4e2d}\u{1f600}\u{10ffff}\u{ffff}z";
        let units = encode_utf16(text);
        assert_eq!(units.len(), 9, "two pairs for the two scalars above U+FFFF");
        assert_eq!(decode_utf16(&units).as_deref(), Some(text));
        assert_eq!(decode_utf16(&[0x61, 0xd83d]), None, "a lone high surrogate");
        assert_eq!(decode_utf16(&[0xde00, 0x61]), None, "a lone low surrogate");
        assert_eq!(decode_utf16(&[0xd83d, 0xd83d, 0xde00]), None, "a high one before a pair");
        for s in [BAD_TEXT, BAD_TEXT_REQUEST, PANIC_OTHER, PANIC_REQUEST] {
            valid_json(s);
        }
    }
}

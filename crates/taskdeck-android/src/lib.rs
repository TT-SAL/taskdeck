//! `taskdeck-android`: `libtaskdeck.so`, the JNI library of the Android app.
//! The bridge envelope, the backend behind it, the Keystore key store and the
//! JNI entry points.
//!
//! Spec: `docs/sync/spec/bridge.md` (§11, §21). Owner: stage `android`
//! (which took in `android-shell`, docs/sync/status/android.md).
//!
//! `unsafe` is denied: only `jni_entry` allows it (BRIDGE-GEN-001), and every
//! block and attribute there carries a `// SAFETY:` comment.
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

// Exactly one backend (bridge.md §11.1, BRIDGE-GEN-011, ruling S32).
#[cfg(all(feature = "backend-echo", feature = "backend-device"))]
compile_error!("choose one backend");
#[cfg(not(any(feature = "backend-echo", feature = "backend-device")))]
compile_error!("choose a backend");

// `sha2` is in the crate's dependency set (bridge.md §12.4) for the SHA-256
// that BRIDGE-GEN-002 allows; nothing here computes one yet.
use sha2 as _;

pub mod envelope;
mod entries;
// The JNI surface: the one module that may hold `unsafe` (BRIDGE-GEN-001).
#[allow(unsafe_code)]
mod jni_entry;
mod strict;
#[cfg(feature = "backend-device")]
mod device_backend;
#[cfg(feature = "backend-device")]
mod facade_json;
#[cfg(feature = "backend-device")]
mod page_events;
#[cfg(feature = "backend-device")]
pub mod reminders;
#[cfg(feature = "backend-device")]
pub use device_backend::{AndroidKeyStore, DeviceBackend, PageFacade};

use serde_json::Value;
use strict::Obj;

/// What answers the page and the shell (bridge.md §6, §11.2, §21).
pub trait Backend: Send + Sync {
    /// Answers a page request: the Rust rows of the route table (bridge.md §6.2).
    fn request(&self, request: &envelope::Request) -> envelope::Reply;
    /// Answers a `call` (bridge.md §11.4).
    fn call(&self, name: &str, args: &serde_json::Value) -> Result<serde_json::Value, BridgeError>;
    /// Answers a `callSecret` (bridge.md §11.2, §11.4).
    fn call_secret(
        &self,
        name: &str,
        args: &serde_json::Value,
        code: zeroize::Zeroizing<String>,
    ) -> Result<serde_json::Value, BridgeError>;
    /// The change counters as JSON (bridge.md §11.2).
    fn changes(&self) -> serde_json::Value;
    /// Waits for a change; the counters as JSON (bridge.md §11.2).
    fn wait_for_change(&self, since_any: u64, timeout_ms: u32) -> serde_json::Value;
    /// The `look` bytes of a picture (bridge.md §11.2, §7.4).
    fn picture(&self, id: &str) -> Option<std::sync::Arc<Vec<u8>>>;
    /// The mode as `open` names it, for a second `open` (bridge.md §11.2,
    /// §11.3). Beyond §21's list: the trait needs it (notes j1-3).
    fn mode(&self) -> &'static str;
    /// Shuts the backend down, for `close` (bridge.md §11.2; tests only).
    /// Beyond §21's list (notes j1-3).
    fn shutdown(&self) -> Result<(), BridgeError>;
}

/// A bridge error: a code of the catalogue (bridge.md §17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeError {
    pub code: &'static str,
    pub message: Option<String>,
}

impl BridgeError {
    /// An error with its code and no message.
    pub(crate) fn code(code: &'static str) -> BridgeError {
        BridgeError { code, message: None }
    }
}

/// The echo backend (bridge.md §6.7). Not built: the stage runs on the
/// device runtime only (docs/sync/status/android.md, decision D1).
#[cfg(feature = "backend-echo")]
#[derive(Clone)]
pub struct EchoBackend {}

/// The configuration of `open` (bridge.md §11.3).
#[derive(Debug)]
pub struct OpenConfig {
    pub data_dir: std::path::PathBuf,
    pub api: u32,
    pub build_id: String,
    pub device_name: String,
    pub trust: Trust,
    pub zone: ZoneJson,
}

/// The trust roots `open` asks for (bridge.md §11.3, §12.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    Platform,
    Bundled,
}

/// A zone as Kotlin builds it (bridge.md §12.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneJson {
    pub initial: i32,
    pub transitions: Vec<(i64, i32)>,
}

/// The longest `open` configuration read (BRIDGE-GEN-004): its fields and a
/// zone of 256 transitions fit with room to spare (notes j1-4).
pub(crate) const MAX_CONFIG: usize = 65_536;
/// The most transitions a zone carries (bridge.md §12.7 step 4, §18).
pub const MAX_TRANSITIONS: usize = 256;
/// The widest zone offset, in seconds (bridge.md §12.7 step 4).
pub const MAX_OFFSET: i64 = 86_399;

fn bad_args() -> BridgeError {
    BridgeError::code("bridge/bad_args")
}

/// Parses `open`'s configuration (bridge.md §11.3); `bridge/bad_args` for a
/// configuration that breaks §11.3, `bridge/zone` for a zone that breaks §12.7.
pub fn parse_open_config(text: &str) -> Result<OpenConfig, BridgeError> {
    if text.len() > MAX_CONFIG {
        return Err(bad_args());
    }
    let mut o = strict::parse(text).and_then(Obj::new).ok_or_else(bad_args)?;
    let data_dir = o.str("data_dir").ok_or_else(bad_args)?;
    if data_dir.is_empty() || data_dir.len() > 4_096 || !data_dir.starts_with('/') {
        return Err(bad_args());
    }
    let api = o.int("api", 26, 1_000).ok_or_else(bad_args)? as u32;
    let build_id = o.str("build_id").filter(|s| !s.is_empty() && s.len() <= 64).ok_or_else(bad_args)?;
    let device_name = o.str("device_name").filter(|s| device_name_ok(s)).ok_or_else(bad_args)?;
    let trust = match o.str("trust").as_deref() {
        Some("platform") => Trust::Platform,
        Some("bundled") => Trust::Bundled,
        _ => return Err(bad_args()),
    };
    let zone = parse_zone(&o.take("zone").ok_or_else(bad_args)?)?;
    o.done().ok_or_else(bad_args)?;
    Ok(OpenConfig { data_dir: data_dir.into(), api, build_id, device_name, trust, zone })
}

/// A device name of `seal.md` §5.5: 1 to 64 bytes, no C0 or C1 control.
pub(crate) fn device_name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && !s.chars().any(|c| matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}'))
}

/// Parses a zone (bridge.md §12.7 step 4): `{"initial": int, "transitions":
/// [[int, int], …]}`, at most 256 transitions, strictly ascending, every
/// offset within −86,399 to 86,399; else `bridge/zone`.
pub fn parse_zone(value: &serde_json::Value) -> Result<ZoneJson, BridgeError> {
    let zone = || BridgeError::code("bridge/zone");
    let mut o = Obj::new(value.clone()).ok_or_else(zone)?;
    let initial = o.int("initial", -MAX_OFFSET, MAX_OFFSET).ok_or_else(zone)? as i32;
    let list = match o.take("transitions") {
        Some(Value::Array(a)) if a.len() <= MAX_TRANSITIONS => a,
        _ => return Err(zone()),
    };
    o.done().ok_or_else(zone)?;
    let mut transitions = Vec::with_capacity(list.len());
    for t in &list {
        let pair = t.as_array().filter(|p| p.len() == 2).ok_or_else(zone)?;
        let at = strict::int_in(&pair[0], i64::MIN, i64::MAX).ok_or_else(zone)?;
        let offset = strict::int_in(&pair[1], -MAX_OFFSET, MAX_OFFSET).ok_or_else(zone)? as i32;
        if transitions.last().is_some_and(|&(prev, _)| prev >= at) {
            return Err(zone());
        }
        transitions.push((at, offset));
    }
    Ok(ZoneJson { initial, transitions })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn config(zone: &str) -> String {
        format!(
            r#"{{"data_dir":"/data/user/0/app.taskdeck.phone/files/taskdeck_data","api":26,"build_id":"0.1.0","device_name":"Pixel 9","trust":"bundled","zone":{zone}}}"#
        )
    }

    const ZONE: &str = r#"{"initial":3600,"transitions":[[1774746000000,7200],[1792890000000,3600]]}"#;

    #[test]
    fn the_shell_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "taskdeck-android");
    }

    // The items of device_backend.rs keep the paths bridge.md §21 gives them.
    #[cfg(feature = "backend-device")]
    #[test]
    fn the_device_items_keep_their_paths() {
        let _ = crate::DeviceBackend::open;
        let _ = crate::PageFacade::changes;
        let _ = <crate::AndroidKeyStore as taskdeck_device::KeyStore>::kind;
        let _ = crate::reminders::record_json;
    }

    // bridge.md §11.3, BRIDGE-GEN-004.
    #[test]
    fn open_config_parses_its_table() {
        let c = parse_open_config(&config(ZONE)).unwrap();
        assert_eq!(c.data_dir, std::path::PathBuf::from("/data/user/0/app.taskdeck.phone/files/taskdeck_data"));
        assert_eq!(c.api, 26);
        assert_eq!(c.build_id, "0.1.0");
        assert_eq!(c.device_name, "Pixel 9");
        assert_eq!(c.trust, Trust::Bundled);
        assert_eq!(c.zone, ZoneJson { initial: 3600, transitions: vec![(1774746000000, 7200), (1792890000000, 3600)] });
        let c = parse_open_config(&config(ZONE).replace("bundled", "platform")).unwrap();
        assert_eq!(c.trust, Trust::Platform);
    }

    #[test]
    fn open_config_refuses_what_11_3_refuses() {
        let bad = |s: String| parse_open_config(&s).map(|_| ()).unwrap_err().code;
        assert_eq!(bad(config(ZONE).replace("\"api\":26", "\"api\":25")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("\"api\":26", "\"api\":26.0")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("\"/data/user", "\"data/user")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("bundled", "system")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("Pixel 9", "")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("Pixel 9", &"n".repeat(65))), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("Pixel 9", "Pixel\\u0007")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("0.1.0", "")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("{\"data_dir\"", "{\"extra\":1,\"data_dir\"")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE).replace("{\"data_dir\"", "{\"api\":27,\"data_dir\"")), "bridge/bad_args");
        assert_eq!(bad(config(ZONE) + " x"), "bridge/bad_args");
        assert_eq!(bad("x".repeat(MAX_CONFIG + 1)), "bridge/bad_args");
        assert_eq!(bad(config(r#"{"initial":0}"#)), "bridge/zone");
    }

    // bridge.md §12.7 step 4, BRIDGE-ZONE-001.
    #[test]
    fn the_zone_is_checked_as_12_7_says() {
        let z = |v: Value| parse_zone(&v).map(|_| ()).map_err(|e| e.code);
        assert_eq!(z(json!({"initial": 0, "transitions": []})), Ok(()));
        assert_eq!(z(json!({"initial": -86399, "transitions": [[0, 86399]]})), Ok(()));
        assert_eq!(z(json!({"initial": 86400, "transitions": []})), Err("bridge/zone"));
        assert_eq!(z(json!({"initial": 0, "transitions": [[5, 0], [5, 3600]]})), Err("bridge/zone"));
        assert_eq!(z(json!({"initial": 0, "transitions": [[6, 0], [5, 3600]]})), Err("bridge/zone"));
        assert_eq!(z(json!({"initial": 0, "transitions": [[5, -86400]]})), Err("bridge/zone"));
        assert_eq!(z(json!({"initial": 0, "transitions": [[5]]})), Err("bridge/zone"));
        assert_eq!(z(json!({"initial": 0, "transitions": [], "x": 1})), Err("bridge/zone"));
        let many: Vec<Value> = (0..257).map(|i| json!([i, 0])).collect();
        assert_eq!(z(json!({"initial": 0, "transitions": many})), Err("bridge/zone"));
        let enough: Vec<Value> = (0..256).map(|i| json!([i, 0])).collect();
        assert_eq!(z(json!({"initial": 0, "transitions": enough})), Ok(()));
    }
}

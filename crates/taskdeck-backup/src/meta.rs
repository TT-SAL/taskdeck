//! The `meta` JSON of a backup (device.md §15.3.1, DEV-BKP-004): canonical
//! encoding (`core.md` §4), at most 1,048,576 bytes. A reader shows it and
//! never uses it for verification: `seal.md` §21.6 verifies from the history
//! and the signatures alone.

use serde_json::{Map, Value};

use crate::BackupError;

/// `meta` at most 1,048,576 bytes (§15.3.1; `seal.md` §21.5).
pub const META_MAX: usize = 1_048_576;
/// `u53`: 0 to 2^53 − 1 (`core.md` §4).
const U53_MAX: u64 = (1 << 53) - 1;

/// Which file a `meta` describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaKind {
    Nightly,
    Segment,
}

/// The fields of §15.3.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupMeta {
    /// The writer's `build_id`, 1 to 64 bytes.
    pub app: String,
    /// The writer's `device_no`, 1 to 8191.
    pub device_no: u16,
    pub home_gen: u64,
    pub kind: MetaKind,
    pub log_floor: u64,
    pub relay_door: [u8; 5],
    /// A `seal.md` §5.4 host, `:port` included, 1 to 255 bytes.
    pub relay_host: String,
    /// `seal.md` §5.5.
    pub writer_name: String,
    pub written_ms: u64,
    /// −86,399 to 86,399; display only.
    pub zone_offset_s: i32,
}

fn bad() -> BackupError {
    BackupError::new("backup/meta")
}

/// A device name of `seal.md` §5.5: 1 to 64 bytes of UTF-8 without
/// U+0000–U+001F and U+007F–U+009F.
pub(crate) fn device_name_ok(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && !s
            .chars()
            .any(|c| matches!(c as u32, 0..=0x1f | 0x7f..=0x9f))
}

fn host_ok(s: &str) -> bool {
    (1..=255).contains(&s.len()) && taskdeck_seal::relay_origin(s).is_ok()
}

fn hex5(door: &[u8; 5]) -> String {
    door.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex5(s: &str) -> Option<[u8; 5]> {
    if s.len() != 10
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let mut out = [0u8; 5];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

impl BackupMeta {
    /// The canonical JSON of §15.3.1; a field outside its constraints is
    /// `backup/meta` and nothing is encoded.
    pub fn to_bytes(&self) -> Result<Vec<u8>, BackupError> {
        if !(1..=64).contains(&self.app.len())
            || !(1..=8191).contains(&self.device_no)
            || self.home_gen > U53_MAX
            || self.log_floor > U53_MAX
            || !host_ok(&self.relay_host)
            || !device_name_ok(&self.writer_name)
            || self.written_ms > U53_MAX
            || !(-86_399..=86_399).contains(&self.zone_offset_s)
        {
            return Err(bad());
        }
        let mut m = Map::new();
        m.insert("app".into(), Value::from(self.app.clone()));
        m.insert("device_no".into(), Value::from(self.device_no));
        m.insert("home_gen".into(), Value::from(self.home_gen));
        let kind = match self.kind {
            MetaKind::Nightly => "nightly",
            MetaKind::Segment => "segment",
        };
        m.insert("kind".into(), Value::from(kind));
        m.insert("log_floor".into(), Value::from(self.log_floor));
        m.insert("relay_door".into(), Value::from(hex5(&self.relay_door)));
        m.insert("relay_host".into(), Value::from(self.relay_host.clone()));
        m.insert("version".into(), Value::from(1));
        m.insert("writer_name".into(), Value::from(self.writer_name.clone()));
        m.insert("written_ms".into(), Value::from(self.written_ms));
        m.insert("zone_offset_s".into(), Value::from(self.zone_offset_s));
        let bytes = taskdeck_core::canon::encode(&Value::Object(m)).map_err(|_| bad())?;
        if bytes.len() > META_MAX {
            return Err(bad());
        }
        Ok(bytes)
    }

    /// Reads a `meta` for display: the canonical parser, then exactly the
    /// fields of §15.3.1 within their constraints, else `backup/meta`.
    /// Informational only (DEV-BKP-004).
    pub fn from_bytes(bytes: &[u8]) -> Result<BackupMeta, BackupError> {
        if bytes.len() > META_MAX {
            return Err(bad());
        }
        let v = taskdeck_core::canon::parse(bytes, META_MAX).map_err(|_| bad())?;
        let Value::Object(mut o) = v else {
            return Err(bad());
        };
        if o.len() != 11 {
            return Err(bad());
        }
        let mut s = |k: &str| match o.remove(k) {
            Some(Value::String(s)) => Ok(s),
            _ => Err(bad()),
        };
        let (app, kind, door, relay_host, writer_name) = (
            s("app")?,
            s("kind")?,
            s("relay_door")?,
            s("relay_host")?,
            s("writer_name")?,
        );
        let mut n = |k: &str| o.remove(k).and_then(|v| v.as_i64()).ok_or_else(bad);
        let (device_no, home_gen, log_floor, version, written_ms, zone) = (
            n("device_no")?,
            n("home_gen")?,
            n("log_floor")?,
            n("version")?,
            n("written_ms")?,
            n("zone_offset_s")?,
        );
        let kind = match kind.as_str() {
            "nightly" => MetaKind::Nightly,
            "segment" => MetaKind::Segment,
            _ => return Err(bad()),
        };
        let u53 = |x: i64| {
            u64::try_from(x)
                .ok()
                .filter(|x| *x <= U53_MAX)
                .ok_or_else(bad)
        };
        if version != 1 {
            return Err(bad());
        }
        let meta = BackupMeta {
            app,
            device_no: u16::try_from(device_no).map_err(|_| bad())?,
            home_gen: u53(home_gen)?,
            kind,
            log_floor: u53(log_floor)?,
            relay_door: unhex5(&door).ok_or_else(bad)?,
            relay_host,
            writer_name,
            written_ms: u53(written_ms)?,
            zone_offset_s: i32::try_from(zone).map_err(|_| bad())?,
        };
        // The same constraints as the writer's.
        meta.to_bytes()?;
        Ok(meta)
    }
}

//! Backups (device.md §15.1 to §15.7): who writes, when, what, where, what
//! is kept, how each file is checked, and what the user sees.
//!
//! The sync thread decides (§15.1's conditions, §15.2's schedule), gathers
//! the confirmed state, the history, the roots, the token and the metadata,
//! and hands them to one `taskdeck-backup` thread, which seals each file
//! (`taskdeck_backup::write`, `taskdeck_seal::write_backup`), writes and
//! checks it in each destination (§15.3.2), applies the retention of §15.6
//! and reads the segment's bases and frames itself (`StoreReader`), so that
//! the sync thread never waits on it (DEV-THREAD-002). Its answer comes back
//! through the sync thread's channel, which then writes `device.tdk`.
//!
//! The file names, the `meta` JSON, the start base and split of a segment,
//! and the retention are `taskdeck-backup`'s (stage `recovery`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use chrono::{Datelike as _, NaiveDate, NaiveDateTime, Timelike as _};
use serde_json::{Map, Number, Value, json};
use taskdeck_backup::meta::{BackupMeta, MetaKind};
use taskdeck_backup::names::{self, BackupName, Date, Month};
use taskdeck_backup::retention::{self, DestinationKind as RKind};
use taskdeck_backup::write::{self as bw, BaseRef, Common, Confirmed};
use taskdeck_seal::{BoardId, Chain, DevId, DeviceKeys, EpochRoot, Head, HistoryRecord, Membership, OsEntropy, RecoveryPublic};
use zeroize::Zeroizing;

use crate::runtime::{Msg, Runtime, err, later};
use crate::store::{DeviceSettings, ReadToken, StoreReader};
use crate::{BackupStatus, DeviceError, Destination, DestinationKind, DestinationStatus, FileLayer};

pub(crate) const NOT_DESKTOP: &str = "device/backup_not_desktop";
pub(crate) const STOPPED: &str = "device/backup_stopped";
pub(crate) const HISTORY_INCOMPLETE: &str = "device/backup_history_incomplete";
pub(crate) const UNPINNED: &str = "device/backup_unpinned";
pub(crate) const NO_DESTINATION: &str = "device/backup_no_destination";
pub(crate) const NO_TOKEN: &str = "device/backup_no_token";
pub(crate) const FAILED: &str = "device/backup_failed";
pub(crate) const STALE: &str = "device/backup_stale";
pub(crate) const DESTINATION_INVALID: &str = "device/destination_invalid";
pub(crate) const FINGERPRINT_MISMATCH: &str = "device/fingerprint_mismatch";

/// §15.2: the first evaluation 300,000 ms after `open`, then every 600,000.
pub(crate) const FIRST_MS: u64 = 300_000;
pub(crate) const EVERY_MS: u64 = 600_000;
/// §15.6: `backup_stale` past 172,800,000 ms without a good nightly file.
pub(crate) const STALE_MS: i64 = 172_800_000;
/// A last nightly instant this far ahead of the clock counts as stale too (s3-2): more than the
/// day a clock moved back may leave (25 hours).
pub(crate) const FUTURE_MS: i64 = 90_000_000;
/// §15.6: at most 4 destinations.
pub(crate) const DESTINATIONS_MAX: usize = 4;

/// The codes a stored status may carry (device.md §21), as `'static`.
const CODES: &[&str] = &[FAILED, DESTINATION_INVALID, "device/write_failed", "device/store_corrupt"];

fn static_code(s: &str) -> &'static str {
    CODES.iter().copied().find(|c| *c == s).unwrap_or(FAILED)
}

const MAX_INT: u64 = (1 << 53) - 1;

// ------------------------------------------------------------ `device.tdk`'s `backup` (§16)

/// The fields of `device.tdk`'s `backup` (§16) other than `read_token`,
/// which `DeviceSettings` holds zeroizing. A field that does not read as
/// the table's is taken as absent and rewritten at the next write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) destinations: Vec<Destination>,
    pub(crate) last_nightly_day: Option<NaiveDate>,
    /// The `written_ms` of the newest nightly file written well to at least
    /// one destination (§15.6 `backup_stale`).
    pub(crate) last_nightly_ms: Option<i64>,
    pub(crate) last_segment: Option<(String, u64)>,
    pub(crate) pin_needed: Option<String>,
    pub(crate) pinned_fp: Option<String>,
    pub(crate) pinned_pk: Option<RecoveryPublic>,
    /// The `before_ms` of the latest `Notify(PurgeBackups)` not yet acted on
    /// (§15.6): the "delete old backups" prompt.
    pub(crate) purge_before_ms: Option<i64>,
    /// One per destination, in the same order.
    pub(crate) status: Vec<DestinationStatus>,
}

fn hex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut o = [0u8; 32];
    for (i, b) in o.iter_mut().enumerate() {
        *b = u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)).then_some(o)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn u53(v: Option<&Value>) -> Option<u64> {
    v.and_then(Value::as_u64).filter(|n| *n <= MAX_INT)
}

fn kind_name(k: DestinationKind) -> &'static str {
    match k {
        DestinationKind::Folder => "folder",
        DestinationKind::Offline => "offline",
    }
}

fn month_ok(m: &str) -> bool {
    m.len() == 7
        && m.as_bytes()[4] == b'-'
        && m[..4].bytes().all(|b| b.is_ascii_digit())
        && m[5..].parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))
}

impl Record {
    pub(crate) fn read(s: &DeviceSettings) -> Record {
        let mut r = Record::default();
        let Some(b) = s.other.get("backup").and_then(Value::as_object) else { return r };
        if let Some(a) = b.get("destinations").and_then(Value::as_array) {
            for d in a.iter().take(DESTINATIONS_MAX) {
                let kind = match d.get("kind").and_then(Value::as_str) {
                    Some("folder") => DestinationKind::Folder,
                    Some("offline") => DestinationKind::Offline,
                    _ => continue,
                };
                let (Some(label), Some(path)) = (d.get("label").and_then(Value::as_str), d.get("path").and_then(Value::as_str)) else {
                    continue;
                };
                r.destinations.push(Destination { path: PathBuf::from(path), kind, label: label.to_string() });
            }
        }
        r.last_nightly_day =
            b.get("last_nightly_day").and_then(Value::as_str).and_then(|t| NaiveDate::parse_from_str(t, "%Y-%m-%d").ok());
        r.last_nightly_ms = u53(b.get("last_nightly_ms")).map(|n| n as i64);
        r.last_segment = b.get("last_segment").and_then(|o| {
            let m = o.get("month")?.as_str().filter(|m| month_ok(m))?;
            Some((m.to_string(), u53(o.get("seq"))?))
        });
        r.pin_needed = b.get("pin_needed").and_then(Value::as_str).map(str::to_string);
        r.pinned_fp = b.get("pinned_recovery_fp").and_then(Value::as_str).map(str::to_string);
        r.pinned_pk = b.get("pinned_recovery_pk").and_then(|o| {
            Some(RecoveryPublic {
                sign_pk: hex32(o.get("sign_pk")?.as_str()?)?,
                hpke_pk: hex32(o.get("hpke_pk")?.as_str()?)?,
            })
        });
        r.purge_before_ms = u53(b.get("purge_before_ms")).map(|n| n as i64);
        if let Some(a) = b.get("status").and_then(Value::as_array) {
            for st in a {
                let Some(path) = st.get("path").and_then(Value::as_str) else { continue };
                let opt = |k: &str| u53(st.get(k)).filter(|n| *n > 0).map(|n| n as i64);
                r.status.push(DestinationStatus {
                    path: PathBuf::from(path),
                    last_good_ms: opt("last_good_ms"),
                    last_attempt_ms: opt("last_attempt_ms"),
                    last_error: st.get("last_error").and_then(Value::as_str).map(static_code),
                    files: u53(st.get("files")).map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX)),
                    bytes: u53(st.get("bytes")).unwrap_or(0),
                });
            }
        }
        r.align_status();
        r
    }

    /// The status entries realigned to the destinations, by path.
    pub(crate) fn align_status(&mut self) {
        let old = std::mem::take(&mut self.status);
        self.status = self
            .destinations
            .iter()
            .map(|d| {
                old.iter().find(|s| s.path == d.path).cloned().unwrap_or_else(|| DestinationStatus {
                    path: d.path.clone(),
                    last_good_ms: None,
                    last_attempt_ms: None,
                    last_error: None,
                    files: 0,
                    bytes: 0,
                })
            })
            .collect();
    }

    /// Writes the record into `settings.other["backup"]` (§16), absent
    /// fields left out; the object is removed when it would be empty.
    pub(crate) fn write(&self, s: &mut DeviceSettings) {
        let mut b = Map::new();
        if !self.destinations.is_empty() {
            let a = self
                .destinations
                .iter()
                .map(|d| json!({"kind": kind_name(d.kind), "label": d.label, "path": d.path.to_string_lossy()}))
                .collect();
            b.insert("destinations".into(), Value::Array(a));
        }
        if let Some(d) = self.last_nightly_day {
            b.insert("last_nightly_day".into(), Value::String(d.format("%Y-%m-%d").to_string()));
        }
        if let Some(ms) = self.last_nightly_ms {
            b.insert("last_nightly_ms".into(), Value::Number(Number::from(ms.max(0))));
        }
        if let Some((m, seq)) = &self.last_segment {
            b.insert("last_segment".into(), json!({"month": m, "seq": seq}));
        }
        if let Some(p) = &self.pin_needed {
            b.insert("pin_needed".into(), Value::String(p.clone()));
        }
        if let Some(p) = &self.pinned_fp {
            b.insert("pinned_recovery_fp".into(), Value::String(p.clone()));
        }
        if let Some(p) = &self.pinned_pk {
            b.insert("pinned_recovery_pk".into(), json!({"hpke_pk": hex(&p.hpke_pk), "sign_pk": hex(&p.sign_pk)}));
        }
        if let Some(ms) = self.purge_before_ms {
            b.insert("purge_before_ms".into(), Value::Number(Number::from(ms.max(0))));
        }
        if !self.status.is_empty() {
            let a = self
                .status
                .iter()
                .map(|st| {
                    let mut o = Map::new();
                    o.insert("bytes".into(), json!(st.bytes.min(MAX_INT)));
                    o.insert("files".into(), json!(st.files));
                    o.insert("last_attempt_ms".into(), json!(st.last_attempt_ms.unwrap_or(0).max(0)));
                    if let Some(e) = st.last_error {
                        o.insert("last_error".into(), json!(e));
                    }
                    o.insert("last_good_ms".into(), json!(st.last_good_ms.unwrap_or(0).max(0)));
                    o.insert("path".into(), json!(st.path.to_string_lossy()));
                    Value::Object(o)
                })
                .collect();
            b.insert("status".into(), Value::Array(a));
        }
        if b.is_empty() {
            s.other.remove("backup");
        } else {
            s.other.insert("backup".into(), Value::Object(b));
        }
    }
}

// ------------------------------------------------------------ the conditions and the schedule (§15.1, §15.2)

/// What §15.1's conditions read, gathered by the sync thread.
pub(crate) struct Conditions<'a> {
    pub(crate) desktop_synced: bool,
    /// Joined, `current`, no halt and no stop.
    pub(crate) current: bool,
    pub(crate) history_complete: bool,
    /// The membership's current recovery key fingerprint.
    pub(crate) current_fp: Option<&'a str>,
    pub(crate) record: &'a Record,
    /// A token for the current epoch is held, or one may still be minted
    /// or used (offline: the last one minted).
    pub(crate) token: bool,
}

/// Whether the pinned fingerprint is the membership's current one and no
/// change waits to be pinned (§15.5, SEAL-BKP-006).
pub(crate) fn pinned(r: &Record, current_fp: Option<&str>) -> bool {
    match (&r.pinned_fp, current_fp, &r.pinned_pk) {
        (Some(p), Some(c), Some(_)) => p == c && r.pin_needed.as_deref().is_none_or(|n| n == p),
        _ => false,
    }
}

/// The first failing condition of §15.1, in order (DEV-BKP-001), or `None`
/// when backups may be written.
pub(crate) fn off_reason(c: &Conditions) -> Option<&'static str> {
    if !c.desktop_synced {
        Some(NOT_DESKTOP)
    } else if !c.current {
        Some(STOPPED)
    } else if !c.history_complete {
        Some(HISTORY_INCOMPLETE)
    } else if !pinned(c.record, c.current_fp) {
        Some(UNPINNED)
    } else if c.record.destinations.is_empty() {
        Some(NO_DESTINATION)
    } else if !c.token {
        Some(NO_TOKEN)
    } else {
        None
    }
}

/// §15.2: nightly is due when `last` is before today and either the local
/// time is 03:00 or later or `last` is before yesterday (or absent). A `last`
/// after today was written while the clock ran ahead: it counts as before
/// today when it is after tomorrow, so the next file brings the day back
/// (security finding s3-2: else no nightly file until that date comes round);
/// tomorrow's (a clock moved back by a day) writes no second file.
pub(crate) fn nightly_due(last: Option<NaiveDate>, local: NaiveDateTime) -> bool {
    let today = local.date();
    match last {
        None => true,
        Some(l) if l > today => today.succ_opt().is_some_and(|tomorrow| l > tomorrow),
        Some(l) if l == today => false,
        Some(l) => local.hour() >= 3 || today.pred_opt().is_none_or(|y| l < y),
    }
}

/// `YYYY-MM` of a UTC instant (§15.2).
pub(crate) fn utc_month(wall_ms: i64) -> Option<String> {
    let t = chrono::DateTime::from_timestamp_millis(wall_ms)?;
    Some(format!("{:04}-{:02}", t.year(), t.month()))
}

/// §15.2, before the bases are read: a segment may be due when the UTC
/// month differs from `last_segment.month` and some base lies above the
/// preferred start base (the base at `last_segment.seq`, else the oldest).
/// The backup thread then picks the start base itself (`segment_start`).
pub(crate) fn segment_may_be_due(last: Option<&(String, u64)>, month: &str, base_seqs: &[u64]) -> bool {
    let Some(newest) = base_seqs.last() else { return false };
    match last {
        Some((m, _)) if m == month => false,
        Some((_, seq)) => *newest > *seq,
        None => base_seqs.len() >= 2,
    }
}

/// The local wall time of `wall_ms` in `zone`, and its offset (seconds).
pub(crate) fn local_time(zone: &dyn taskdeck_core::time::Zone, wall_ms: i64) -> Option<(NaiveDateTime, i32)> {
    let off = zone.offset_at(taskdeck_core::time::Instant::from_at_ms(wall_ms)?);
    let t = chrono::DateTime::from_timestamp_millis(wall_ms.checked_add(i64::from(off) * 1_000)?)?;
    Some((t.naive_utc(), off))
}

/// `pin_recovery_fingerprint(typed)` (§15.5): the typed text normalised as
/// `seal.md` §5.2 against the current fingerprint.
pub(crate) fn fingerprint_matches(typed: &str, current_fp: &str) -> bool {
    match (taskdeck_seal::base32::decode_typed(typed, 10), taskdeck_seal::base32::decode_typed(current_fp, 10)) {
        (Ok(a), Ok(b)) => a.len() == b.len() && a.iter().zip(&b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0,
        _ => false,
    }
}

/// `set_backup_destinations` (§15.6): at most 4, distinct, each absolute,
/// outside the data folder, a writable directory, its label 1 to 64 bytes
/// and its path 1 to 4,096 bytes of UTF-8.
pub(crate) fn check_destinations(list: &[Destination], data_dir: &Path) -> Result<(), DeviceError> {
    let bad = || err(DESTINATION_INVALID);
    if list.len() > DESTINATIONS_MAX {
        return Err(bad());
    }
    let data = std::fs::canonicalize(data_dir).unwrap_or_else(|_| data_dir.to_path_buf());
    let mut seen: Vec<PathBuf> = Vec::new();
    for d in list {
        let Some(text) = d.path.to_str() else { return Err(bad()) };
        if !(1..=64).contains(&d.label.len()) || !(1..=4_096).contains(&text.len()) || !d.path.is_absolute() {
            return Err(bad());
        }
        let meta = std::fs::metadata(&d.path).map_err(|_| bad())?;
        if !meta.is_dir() || meta.permissions().readonly() {
            return Err(bad());
        }
        let real = std::fs::canonicalize(&d.path).map_err(|_| bad())?;
        if real.starts_with(&data) || data.starts_with(&real) || seen.contains(&real) {
            return Err(bad());
        }
        seen.push(real);
    }
    Ok(())
}

// ------------------------------------------------------------ the backup thread's work

/// The confirmed state of a nightly file (§15.3).
pub(crate) struct NightlyIn {
    pub(crate) date: NaiveDate,
    pub(crate) membership: Vec<u8>,
    pub(crate) board: Vec<u8>,
    pub(crate) head: Head,
    pub(crate) state_hash: [u8; 32],
}

/// What the backup thread is handed.
pub(crate) struct WriteJob {
    pub(crate) keys: DeviceKeys,
    pub(crate) board: [u8; 16],
    pub(crate) dev: [u8; 16],
    pub(crate) history: Vec<(u64, Vec<u8>)>,
    pub(crate) roots: Vec<(u32, EpochRoot)>,
    pub(crate) token: Option<Zeroizing<String>>,
    pub(crate) pinned: RecoveryPublic,
    /// Its `kind` is set per file.
    pub(crate) meta: BackupMeta,
    pub(crate) nightly: Option<NightlyIn>,
    /// The UTC month of writing and `last_segment.seq`, when a segment may be due.
    pub(crate) segment: Option<(String, Option<u64>)>,
    pub(crate) reader: StoreReader,
    pub(crate) destinations: Vec<Destination>,
    pub(crate) files: Arc<dyn FileLayer>,
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) known: Known,
}

/// The files of this writer that verified before, by path, with the size and
/// time of change they had: read again only when one of those changed, so that
/// a nightly run does not read every backup again (a cloud folder may have to
/// fetch each). For the life of the process.
pub(crate) type Known = Arc<std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, (u64, std::time::SystemTime, FileId)>>>;

/// What tells one written file from another: the header's type, seq and
/// `written_ms`. A copy of a file under another name has the same.
type FileId = (u8, u64, i64);

/// One destination's outcome of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DestOutcome {
    pub(crate) attempted: bool,
    pub(crate) error: Option<&'static str>,
    pub(crate) files: u32,
    pub(crate) bytes: u64,
}

/// What the backup thread hands back.
#[derive(Debug, Default)]
pub(crate) struct WriteDone {
    pub(crate) dev: [u8; 16],
    pub(crate) written_ms: i64,
    pub(crate) dests: Vec<DestOutcome>,
    /// The nightly file's date, when it was written well somewhere.
    pub(crate) nightly: Option<NaiveDate>,
    /// The new `last_segment`, when a segment was written well somewhere.
    pub(crate) segment: Option<(String, u64)>,
    /// The month and newest base for which no segment was due.
    pub(crate) segment_none: Option<(String, u64)>,
    pub(crate) gap: Option<(u64, u64)>,
}

/// A delete job (`delete_backups_before`, §15.6).
pub(crate) struct DeleteJob {
    pub(crate) dev: [u8; 16],
    pub(crate) before_ms: i64,
    pub(crate) destinations: Vec<Destination>,
    pub(crate) files: Arc<dyn FileLayer>,
}

pub(crate) enum Done {
    Write(Box<WriteDone>),
    Delete { dev: [u8; 16], before_ms: i64, deleted: u32, counts: Vec<(u32, u64)> },
}

fn sha256(b: &[u8]) -> [u8; 32] {
    use sha2::Digest as _;
    sha2::Sha256::digest(b).into()
}

/// §15.3.2: `.<name>.tmp`, sync, rename, sync the directory; then read the
/// whole file back, its SHA-256 against the bytes written, and its header
/// and signature with `verify_backup_file` against this device's signing
/// key (DEV-BKP-003). A failure removes the temporary or final file.
pub(crate) fn write_checked(files: &dyn FileLayer, dir: &Path, name: &str, bytes: &[u8], sign_pk: &[u8; 32]) -> Result<(), &'static str> {
    let tmp = dir.join(format!(".{name}.tmp"));
    let fin = dir.join(name);
    if files.exists(&tmp) {
        let _ = files.remove(&tmp);
    }
    let written = files
        .write_new(&tmp, bytes)
        .and_then(|()| files.sync(&tmp))
        .and_then(|()| files.rename(&tmp, &fin))
        .and_then(|()| files.sync_dir(dir));
    if written.is_err() {
        let _ = files.remove(&tmp);
        if files.exists(&fin) && files.read(&fin).is_ok_and(|b| b != bytes) {
            // The rename went through and the file is not what was written.
            let _ = files.remove(&fin);
        }
        return Err(FAILED);
    }
    let good = files.read(&fin).is_ok_and(|back| {
        back.len() == bytes.len() && sha256(&back) == sha256(bytes) && taskdeck_seal::verify_backup_file(&back, sign_pk).is_ok()
    });
    if !good {
        let _ = files.remove(&fin);
        let _ = files.sync_dir(dir);
        return Err(FAILED);
    }
    Ok(())
}

/// The names in `dir` (UTF-8 only), or `None` when it cannot be listed.
fn names_in(files: &dyn FileLayer, dir: &Path) -> Option<Vec<String>> {
    files.list(dir).ok().map(|v| v.into_iter().filter_map(|n| n.into_string().ok()).collect())
}

/// This writer's files in `dir` and their bytes.
fn count_own(files: &dyn FileLayer, dir: &Path, tag: &str) -> (u32, u64) {
    let Some(names) = names_in(files, dir) else { return (0, 0) };
    let own: Vec<&String> = names.iter().filter(|n| BackupName::parse(n).is_some_and(|b| b.tag() == tag)).collect();
    let bytes = own.iter().map(|n| std::fs::metadata(dir.join(n)).map_or(0, |m| m.len())).sum();
    (u32::try_from(own.len()).unwrap_or(u32::MAX), bytes)
}

/// Whether `d` can take files now: a folder must be a directory (else the
/// destination fails); an offline one is skipped while its path is absent.
fn present(d: &Destination) -> Result<bool, &'static str> {
    match (d.kind, std::fs::metadata(&d.path)) {
        (_, Ok(m)) if m.is_dir() => Ok(true),
        (DestinationKind::Offline, _) => Ok(false),
        (DestinationKind::Folder, _) => Err(DESTINATION_INVALID),
    }
}

fn date_of(d: NaiveDate) -> Option<Date> {
    Date::new(u16::try_from(d.year()).ok()?, d.month() as u8, d.day() as u8)
}

fn month_of(m: &str) -> Option<Month> {
    Month::new(m.get(..4)?.parse().ok()?, m.get(5..)?.parse().ok()?)
}

/// One sealed file ready to write.
struct File {
    name: BackupName,
    bytes: Vec<u8>,
}

/// Runs a write job (§15.2, §15.3, §15.3.2, §15.6) on the backup thread.
pub(crate) fn run_write(job: WriteJob) -> WriteDone {
    let mut done = WriteDone {
        dev: job.dev,
        written_ms: i64::try_from(job.meta.written_ms).unwrap_or(0),
        dests: vec![DestOutcome::default(); job.destinations.len()],
        ..WriteDone::default()
    };
    let dev = DevId(job.dev);
    let tag = names::writer_tag(&dev);
    let sign_pk = job.keys.public().sign_pk;
    let fail_all = |done: &mut WriteDone, code: &'static str| {
        for d in &mut done.dests {
            d.attempted = true;
            d.error.get_or_insert(code);
        }
    };
    let history: Option<Vec<HistoryRecord>> = job.history.iter().map(|(_, b)| HistoryRecord::from_bytes(b).ok()).collect();
    let Some(history) = history else {
        fail_all(&mut done, FAILED);
        return done;
    };
    let mut files: Vec<(File, bool)> = Vec::new(); // (file, is the nightly)
    let mut segment_last: Option<(String, u64, bool)> = None; // month, last seq, the whole plan
    // The nightly file.
    if let Some(n) = &job.nightly {
        let mut meta = job.meta.clone();
        meta.kind = MetaKind::Nightly;
        let common = Common {
            board: BoardId(job.board),
            history: &history,
            roots: &job.roots,
            read_token: job.token.as_deref().map(String::as_str),
            meta: &meta,
            pinned_recovery: job.pinned,
        };
        let state = Confirmed { membership: &n.membership, board: &n.board, head: n.head, state_hash: n.state_hash };
        let sealed = bw::nightly_input(&common, &state)
            .map_err(|_| FAILED)
            .and_then(|input| taskdeck_seal::write_backup(&job.keys, input, &mut OsEntropy).map_err(|_| FAILED));
        match (sealed, date_of(n.date)) {
            (Ok(bytes), Some(date)) => {
                files.push((File { name: BackupName::Nightly { date, seq: n.head.seq, tag: tag.clone() }, bytes }, true))
            }
            _ => fail_all(&mut done, FAILED),
        }
    }
    // The segments.
    if let Some((month, last_seq)) = &job.segment
        && !job.cancel.load(Ordering::Relaxed)
    {
        match build_segments(&job, &history, month, *last_seq, &tag) {
            Ok(SegmentsBuilt::None { newest }) => done.segment_none = Some((month.clone(), newest)),
            Ok(SegmentsBuilt::Files { files: f, gap }) => {
                done.gap = gap;
                for file in f {
                    files.push((file, false));
                }
            }
            Err(code) => fail_all(&mut done, code),
        }
    }
    // Each file to each destination, in order.
    let seg_total = files.iter().filter(|(_, n)| !*n).count();
    let mut seg_good: Vec<u64> = Vec::new();
    for (file, is_nightly) in &files {
        let name = file.name.file_name();
        let mut good_somewhere = false;
        for (i, d) in job.destinations.iter().enumerate() {
            if job.cancel.load(Ordering::Relaxed) {
                break;
            }
            let o = &mut done.dests[i];
            let ok = match present(d) {
                Err(code) => {
                    o.attempted = true;
                    o.error.get_or_insert(code);
                    continue;
                }
                Ok(false) => continue,
                Ok(true) => {
                    if d.kind == DestinationKind::Offline {
                        let here = own_files(&*job.files, &job.known, &d.path, &tag, &sign_pk).unwrap_or_default();
                        if !retention::offline_receives(&file.name, &here) {
                            continue;
                        }
                    }
                    o.attempted = true;
                    write_checked(&*job.files, &d.path, &name, &file.bytes, &sign_pk)
                }
            };
            match ok {
                Ok(()) => good_somewhere = true,
                Err(code) => {
                    o.error.get_or_insert(code);
                }
            }
        }
        if good_somewhere {
            if *is_nightly {
                done.nightly = job.nightly.as_ref().map(|n| n.date);
            } else if let BackupName::Segment { last_seq, .. } = file.name {
                seg_good.push(last_seq);
            }
        }
    }
    if let Some((month, _)) = &job.segment
        && let Some(last) = seg_good.iter().copied().max()
    {
        segment_last = Some((month.clone(), last, seg_good.len() == seg_total));
    }
    if let Some((month, last, whole)) = segment_last {
        done.segment = Some((if whole { month } else { String::new() }, last));
    }
    let tonight = files.iter().find(|(_, nightly)| *nightly).map(|(f, _)| f.name.file_name());
    // Retention in each folder written well (§15.6, DEV-BKP-008), then the
    // offline destinations' missing files from the folders.
    for (i, d) in job.destinations.iter().enumerate() {
        let o = &done.dests[i];
        if d.kind == DestinationKind::Folder && o.attempted && o.error.is_none() {
            prune(&*job.files, &job.known, &d.path, &tag, &sign_pk, tonight.as_deref());
        }
    }
    if !job.cancel.load(Ordering::Relaxed) {
        offline_catch_up(&job, &tag, &sign_pk, &mut done);
    }
    for (i, d) in job.destinations.iter().enumerate() {
        let (n, b) = count_own(&*job.files, &d.path, &tag);
        done.dests[i].files = n;
        done.dests[i].bytes = b;
    }
    done
}

/// What `name` in `dir` holds, when it is a file this device wrote (§15.6,
/// DEV-BKP-017): a regular file no larger than a backup, whose signature
/// verifies under this device's key and whose header says what its name says.
/// The name alone says nothing: the tag is in the name of every file, and
/// whoever can write to the folder can write names.
fn verified_own(files: &dyn FileLayer, known: &Known, dir: &Path, name: &str, sign_pk: &[u8; 32]) -> Option<FileId> {
    let b = BackupName::parse(name)?;
    let path = dir.join(name);
    let m = std::fs::symlink_metadata(&path).ok().filter(|m| m.is_file() && m.len() <= SIZE_MAX)?;
    let changed = m.modified().ok()?;
    let mut known = known.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((len, at, id)) = known.get(&path)
        && (*len, *at) == (m.len(), changed)
    {
        return Some(*id);
    }
    let h = files.read(&path).ok().and_then(|b| taskdeck_seal::verify_backup_file(&b, sign_pk).ok())?;
    // A date in the name is the writer's local one: at most a day from the header's.
    let day = |d: &Date| NaiveDate::from_ymd_opt(d.year.into(), d.month.into(), d.day.into());
    let fits = match &b {
        BackupName::Nightly { date, seq, .. } => {
            let wrote = chrono::DateTime::from_timestamp_millis(h.written_ms).map(|t| t.date_naive());
            let near = day(date).zip(wrote).is_some_and(|(a, b)| (a - b).num_days().abs() <= 1);
            h.file_type == 1 && h.seq == *seq && near
        }
        BackupName::Segment { last_seq, .. } => h.file_type == 2 && h.seq == *last_seq,
    };
    let id = (h.file_type, h.seq, h.written_ms);
    fits.then(|| {
        known.insert(path, (m.len(), changed, id));
        id
    })
}

/// The largest backup file (`seal.md` §21.2).
const SIZE_MAX: u64 = 268_435_456;

/// The names in `dir` of the files this device wrote, each file once however
/// many names it has.
fn own_files(files: &dyn FileLayer, known: &Known, dir: &Path, tag: &str, sign_pk: &[u8; 32]) -> Option<Vec<String>> {
    let mut seen = std::collections::BTreeSet::new();
    let names = names_in(files, dir)?.into_iter().filter(|n| BackupName::parse(n).is_some_and(|b| b.tag() == tag));
    Some(names.filter(|n| verified_own(files, known, dir, n, sign_pk).is_some_and(|id| seen.insert(id))).collect())
}

/// Deletes what the retention of a folder does not keep (§15.6). Only files
/// this device wrote are counted and deleted: names others put there used to
/// take the places of the real files, which were then deleted, tonight's too.
/// `tonight`, the nightly file of this run, stays whatever the dates say: a
/// clock that ran ahead leaves files dated after it.
fn prune(files: &dyn FileLayer, known: &Known, dir: &Path, tag: &str, sign_pk: &[u8; 32], tonight: Option<&str>) {
    let Some(names) = names_in(files, dir) else { return };
    // Nothing is read while the names alone leave nothing to delete.
    if retention::retention(RKind::Folder, tag, &names).delete.is_empty() {
        return;
    }
    let Some(names) = own_files(files, known, dir, tag, sign_pk) else { return };
    let r = retention::retention(RKind::Folder, tag, &names);
    let mut any = false;
    for n in r.delete.iter().filter(|n| Some(n.as_str()) != tonight) {
        any |= files.remove(&dir.join(n)).is_ok();
    }
    if any {
        let _ = files.sync_dir(dir);
    }
}

/// §15.6 `offline`: when its path exists, the earliest nightly file of each
/// month and every segment, copied from the newest good copy in a folder
/// destination (checked again before it is copied).
fn offline_catch_up(job: &WriteJob, tag: &str, sign_pk: &[u8; 32], done: &mut WriteDone) {
    let folders: Vec<&Destination> = job.destinations.iter().filter(|d| d.kind == DestinationKind::Folder).collect();
    for (i, d) in job.destinations.iter().enumerate() {
        if d.kind != DestinationKind::Offline || present(d) != Ok(true) {
            continue;
        }
        let mut candidates: Vec<(BackupName, &Path)> = Vec::new();
        for f in &folders {
            for n in own_files(&*job.files, &job.known, &f.path, tag, sign_pk).unwrap_or_default() {
                if let Some(b) = BackupName::parse(&n)
                    && !candidates.iter().any(|(c, _)| *c == b)
                {
                    candidates.push((b, &f.path));
                }
            }
        }
        candidates.sort_by_key(|(b, _)| match b {
            BackupName::Nightly { date, seq, .. } => (0, (date.year, date.month, date.day), *seq),
            BackupName::Segment { last_seq, .. } => (1, (0, 0, 0), *last_seq),
        });
        for (b, from) in candidates {
            if job.cancel.load(Ordering::Relaxed) {
                return;
            }
            let here = own_files(&*job.files, &job.known, &d.path, tag, sign_pk).unwrap_or_default();
            if !retention::offline_receives(&b, &here) {
                continue;
            }
            let name = b.file_name();
            let Ok(bytes) = job.files.read(&from.join(&name)) else { continue };
            if taskdeck_seal::verify_backup_file(&bytes, sign_pk).is_err() {
                continue;
            }
            let o = &mut done.dests[i];
            o.attempted = true;
            if let Err(code) = write_checked(&*job.files, &d.path, &name, &bytes, sign_pk) {
                o.error.get_or_insert(code);
            }
        }
    }
}

enum SegmentsBuilt {
    None { newest: u64 },
    Files { files: Vec<File>, gap: Option<(u64, u64)> },
}

/// The segments due (§15.2, §15.3, DEV-BKP-005): the bases read, the start
/// base chosen by `segment_start`, the frames read from the log, the plan
/// split at 200 MiB by `plan_segments`, each sealed.
fn build_segments(job: &WriteJob, history: &[HistoryRecord], month: &str, last_seq: Option<u64>, tag: &str) -> Result<SegmentsBuilt, &'static str> {
    let corrupt = "device/store_corrupt";
    let seqs = job.reader.base_seqs();
    let Some(newest) = seqs.last().copied() else { return Ok(SegmentsBuilt::None { newest: 0 }) };
    // Only the bases from the preferred start on are needed (`segment_start`).
    let from = last_seq.unwrap_or(0);
    let mut held: Vec<(u64, Vec<u8>, [u8; 32])> = Vec::new();
    for s in seqs.iter().copied().filter(|s| *s >= from) {
        if job.cancel.load(Ordering::Relaxed) {
            return Err(FAILED);
        }
        // A base that does not open is missing here (§15.2): the next one starts.
        if let Some(c) = job.reader.base(s) {
            held.push((s, c.membership, c.board_chain));
        }
    }
    let bases: Vec<BaseRef> = held.iter().map(|(s, m, c)| BaseRef { seq: *s, membership: m, chain: Chain(*c) }).collect();
    let dev = DevId(job.dev);
    let Some(start) = bw::segment_start(&bases, last_seq, &dev) else { return Ok(SegmentsBuilt::None { newest }) };
    let first = bases[start.base].seq + 1;
    let last = bases.last().map_or(0, |b| b.seq);
    let log = job.reader.log(first, last).ok_or(corrupt)?;
    let lens: std::collections::BTreeMap<u64, u64> = log.iter().map(|r| (r.seq, r.frame.len() as u64)).collect();
    let mut meta = job.meta.clone();
    meta.kind = MetaKind::Segment;
    let common = Common {
        board: BoardId(job.board),
        history,
        roots: &job.roots,
        read_token: job.token.as_deref().map(String::as_str),
        meta: &meta,
        pinned_recovery: job.pinned,
    };
    let plans = bw::plan_segments(&common, &bases, start.base, &dev, &|s| lens.get(&s).copied().unwrap_or(0));
    let m = month_of(month).ok_or(FAILED)?;
    let mut frames: std::collections::VecDeque<Vec<u8>> = log.into_iter().map(|r| r.frame).collect();
    let mut at = first;
    let mut out = Vec::new();
    for p in plans {
        if job.cancel.load(Ordering::Relaxed) {
            return Err(FAILED);
        }
        // The frames before this plan's first seq were another plan's.
        while at < p.first_seq {
            frames.pop_front();
            at += 1;
        }
        let n = (p.last_seq - p.first_seq + 1) as usize;
        let these: Vec<Vec<u8>> = frames.drain(..n.min(frames.len())).collect();
        at = p.last_seq + 1;
        let input = bw::segment_input(&common, &bases[p.base], p.last_seq, these).map_err(|_| FAILED)?;
        let bytes = taskdeck_seal::write_backup(&job.keys, input, &mut OsEntropy).map_err(|_| FAILED)?;
        out.push(File {
            name: BackupName::Segment { month: m, first_seq: p.first_seq, last_seq: p.last_seq, tag: tag.to_string() },
            bytes,
        });
    }
    if out.is_empty() {
        return Ok(SegmentsBuilt::None { newest });
    }
    Ok(SegmentsBuilt::Files { files: out, gap: start.gap })
}

/// The header's `written_ms` (bytes 95 to 103, `seal.md` §21.2) of a file
/// whose first bytes are a backup header; only the header is read.
fn header_written_ms(path: &Path) -> Option<i64> {
    use std::io::Read as _;
    let mut h = [0u8; 103];
    std::fs::File::open(path).ok()?.read_exact(&mut h).ok()?;
    (&h[..4] == b"TDBK").then(|| i64::from_be_bytes(h[95..103].try_into().unwrap_or([0; 8])))
}

/// `delete_backups_before` (§15.6, DEV-BKP-009) on the backup thread: in
/// every destination present, this writer's files whose header
/// `written_ms` is below `before_ms`.
pub(crate) fn run_delete(job: DeleteJob) -> Done {
    let tag = names::writer_tag(&DevId(job.dev));
    let mut deleted = 0u32;
    let mut counts = Vec::new();
    for d in &job.destinations {
        if present(d) == Ok(true)
            && let Some(names) = names_in(&*job.files, &d.path)
        {
            let own: Vec<(String, i64)> = names
                .into_iter()
                .filter(|n| BackupName::parse(n).is_some_and(|b| b.tag() == tag))
                .filter_map(|n| header_written_ms(&d.path.join(&n)).map(|w| (n, w)))
                .collect();
            let gone = retention::delete_before(&tag, &own, job.before_ms);
            for n in &gone {
                if job.files.remove(&d.path.join(n)).is_ok() {
                    deleted += 1;
                }
            }
            if !gone.is_empty() {
                let _ = job.files.sync_dir(&d.path);
            }
        }
        counts.push(count_own(&*job.files, &d.path, &tag));
    }
    Done::Delete { dev: job.dev, before_ms: job.before_ms, deleted, counts }
}

// ------------------------------------------------------------ the runtime's side

/// A backup call of the facade (§17.11).
pub(crate) enum BackupCall {
    SetDestinations { list: Vec<Destination>, reply: Sender<Result<(), DeviceError>> },
    Now { reply: Sender<Result<(), DeviceError>> },
    Pin { typed: String, reply: Sender<Result<(), DeviceError>> },
    DeleteBefore { before_ms: i64, reply: Sender<Result<u32, DeviceError>> },
}

impl BackupCall {
    pub(crate) fn refuse(self, e: DeviceError) {
        match self {
            BackupCall::SetDestinations { reply, .. } | BackupCall::Now { reply } | BackupCall::Pin { reply, .. } => {
                let _ = reply.send(Err(e));
            }
            BackupCall::DeleteBefore { reply, .. } => {
                let _ = reply.send(Err(e));
            }
        }
    }
}

struct Running {
    handle: std::thread::JoinHandle<()>,
    cancel: Arc<AtomicBool>,
    delete_reply: Option<Sender<Result<u32, DeviceError>>>,
}

/// The runtime's backup state (memory only; the durable part is `device.tdk`).
#[derive(Default)]
pub(crate) struct Backups {
    /// The next scheduled evaluation (`mono_ms`).
    next_mono: Option<u64>,
    running: Option<Running>,
    /// A `delete_backups_before` waiting for the running job.
    queued_delete: Option<(i64, Sender<Result<u32, DeviceError>>)>,
    /// The epoch a mint was sent for, while its answer is awaited.
    minting: Option<u32>,
    /// A mint for this epoch failed in this evaluation: the stored token is used.
    mint_failed: Option<u32>,
    /// `(month, newest base)` for which the thread found no segment due.
    segment_none: Option<(String, u64)>,
    gap: Option<(u64, u64)>,
    known: Known,
    /// The status shown, as last computed.
    shown: Option<BackupStatus>,
}

impl Backups {
    /// The schedule starts at `open` (§15.2).
    pub(crate) fn start(&mut self, mono_ms: u64) {
        self.next_mono = Some(mono_ms + FIRST_MS);
    }
}

/// The current membership's recovery key and other fields a backup needs.
struct MemberFacts {
    fp: String,
    recovery: RecoveryPublic,
    epoch: u32,
    current: bool,
}

impl Runtime {
    fn member_facts(&self) -> Option<MemberFacts> {
        let s = self.synced.as_ref()?;
        let m = Membership::from_canonical_bytes(&s.engine.membership_bytes()).ok()?;
        let r = m.current_recovery();
        let dev = DevId(s.dev);
        let current = m.devices().iter().any(|d| d.dev == dev && matches!(d.status, taskdeck_seal::DeviceStatus::Current));
        Some(MemberFacts {
            fp: taskdeck_seal::key_fingerprint(&r.sign_pk, &r.hpke_pk),
            recovery: RecoveryPublic { sign_pk: r.sign_pk, hpke_pk: r.hpke_pk },
            epoch: m.epoch(),
            current,
        })
    }

    fn backup_record(&self) -> Record {
        self.synced.as_ref().map(|s| Record::read(s.store.settings())).unwrap_or_default()
    }

    fn write_record(&mut self, r: &Record) -> Result<(), DeviceError> {
        let s = self.synced.as_mut().ok_or_else(|| err("device/needs_sync"))?;
        let mut settings = s.store.settings().clone();
        r.write(&mut settings);
        s.store.write_settings(settings)?;
        self.dirty.backup = true;
        Ok(())
    }

    /// §15.1's conditions now; `token` is whether condition 6 holds.
    fn conditions_reason(&self, f: Option<&MemberFacts>, r: &Record) -> Option<&'static str> {
        let desktop_synced = self.desktop && self.synced.is_some();
        let (current, history_complete, token) = match self.synced.as_ref() {
            Some(s) => {
                let st = s.engine.status();
                let current = s.engine.device_no().is_some()
                    && st.halt.is_none()
                    && st.stops.is_empty()
                    && f.is_some_and(|f| f.current);
                // A token is held (for an older epoch it is used when a mint
                // for this one fails, offline), or one can still be minted.
                let token = s.store.settings().read_token.is_some()
                    || f.is_none_or(|f| self.backup.mint_failed != Some(f.epoch));
                (current, s.store.settings().history_complete, token)
            }
            None => (false, false, false),
        };
        off_reason(&Conditions { desktop_synced, current, history_complete, current_fp: f.map(|f| f.fp.as_str()), record: r, token })
    }

    /// The status of §15.6 (`backup_status`, `status().backup`).
    pub(crate) fn backup_status_now(&self) -> BackupStatus {
        let r = self.backup_record();
        let f = self.member_facts();
        let off_reason = self.conditions_reason(f.as_ref(), &r);
        let mut alarms = Vec::new();
        if r.status.iter().any(|s| s.last_error.is_some()) {
            alarms.push(FAILED);
        }
        let now = self.clock.wall_ms();
        // §15.6: stale when no good nightly file is recent, and when the last one is more than 25 hours
        // ahead of this clock (written while the clock ran ahead, s3-2), since then nothing proves one.
        if off_reason.is_none() && r.last_nightly_ms.is_none_or(|t| now.saturating_sub(t) > STALE_MS || t.saturating_sub(now) > FUTURE_MS) {
            alarms.push(STALE);
        }
        let pin_needed = match (&f, pinned(&r, f.as_ref().map(|f| f.fp.as_str()))) {
            (Some(f), false) if self.synced.is_some() => Some(r.pin_needed.clone().unwrap_or_else(|| f.fp.clone())),
            _ => None,
        };
        BackupStatus {
            off_reason,
            destinations: r.status.clone(),
            last_nightly_day: r.last_nightly_day,
            last_segment: r.last_segment.clone(),
            alarms,
            pin_needed,
            purge_before_ms: r.purge_before_ms,
            segment_gap: self.backup.gap,
        }
    }

    /// The status to publish: recomputed when the turn changed what it
    /// reads, else the last one.
    pub(crate) fn backup_published(&mut self, recompute: bool) -> BackupStatus {
        if recompute || self.backup.shown.is_none() {
            let s = self.backup_status_now();
            if self.backup.shown.as_ref() != Some(&s) {
                self.dirty.backup = true;
            }
            self.backup.shown = Some(s);
        }
        self.backup.shown.clone().unwrap_or_default()
    }

    pub(crate) fn backup_due(&self) -> bool {
        self.synced.is_some() && self.backup.next_mono.is_some_and(|t| self.clock.mono_ms() >= t)
    }

    pub(crate) fn backup_next_due(&self) -> Option<u64> {
        self.synced.as_ref().and(self.backup.next_mono)
    }

    /// The timer (§15.2): an evaluation, then the next in 600,000 ms.
    pub(crate) fn backup_tick(&mut self) {
        self.backup.next_mono = Some(self.clock.mono_ms() + EVERY_MS);
        self.backup.mint_failed = None;
        self.backup_eval();
    }

    /// Evaluates the schedule (§15.2) and starts what is due.
    pub(crate) fn backup_eval(&mut self) {
        self.dirty.backup = true;
        if self.backup.running.is_some() || !self.desktop {
            return;
        }
        let Some(f) = self.member_facts() else { return };
        let r = self.backup_record();
        let reason = self.conditions_reason(Some(&f), &r);
        // SEAL-BKP-006: the key sealed to is the pinned one, and it is the
        // membership's current one.
        if reason.is_some() || r.pinned_pk != Some(f.recovery) {
            return;
        }
        let Some(s) = self.synced.as_ref() else { return };
        // §15.4, DEV-BKP-006: a token for the current epoch first.
        let stored = s.store.settings().read_token.clone();
        if stored.as_ref().is_none_or(|t| t.epoch != f.epoch) && self.backup.mint_failed != Some(f.epoch) {
            if self.backup.minting.is_none() {
                self.backup.minting = Some(f.epoch);
                self.net.submit(crate::net::Job::MintReadToken { epoch: f.epoch });
            }
            return;
        }
        let Some(token) = stored.map(|t| t.token) else { return };
        let now = self.clock.wall_ms();
        let Some((local, offset)) = local_time(self.zone.zone(), now) else { return };
        let nightly = nightly_due(r.last_nightly_day, local);
        let month = utc_month(now).unwrap_or_default();
        let reader = s.store.reader();
        let base_seqs = reader.base_seqs();
        let newest = base_seqs.last().copied().unwrap_or(0);
        let segment = segment_may_be_due(r.last_segment.as_ref(), &month, &base_seqs)
            && self.backup.segment_none.as_ref() != Some(&(month.clone(), newest));
        let offline_present = r
            .destinations
            .iter()
            .any(|d| d.kind == DestinationKind::Offline && std::fs::metadata(&d.path).is_ok_and(|m| m.is_dir()));
        if !nightly && !segment && !offline_present {
            return;
        }
        let Some(keys) = s.engine.sealer().device_keys() else { return };
        let (c, head) = s.engine.confirmed();
        let sm = crate::adapt::CoreMachine::new();
        use taskdeck_sync::StateMachine as _;
        let membership = s.engine.membership_bytes();
        let nightly = nightly.then(|| NightlyIn {
            date: local.date(),
            board: sm.canonical_bytes(c),
            state_hash: taskdeck_sync::state_hash(1, &sm.board_hash(c), &membership),
            membership: membership.clone(),
            head: Head { seq: head.seq, chain: Chain(head.chain) },
        });
        let relay = s.relay.clone();
        let meta = BackupMeta {
            app: self.build_id().to_string(),
            device_no: s.engine.device_no().unwrap_or(1),
            home_gen: u64::from(crate::adapt::home_gen_of(&membership).unwrap_or(1)),
            kind: MetaKind::Nightly,
            log_floor: s.store.settings().log_floor,
            relay_door: relay.as_ref().map_or([0; 5], |t| t.door),
            relay_host: relay.as_ref().map_or_else(String::new, |t| t.host.clone()),
            writer_name: s.store.settings().device_name.clone(),
            written_ms: u64::try_from(now).unwrap_or(0),
            zone_offset_s: offset,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let job = WriteJob {
            keys,
            board: s.board,
            dev: s.dev,
            history: s.engine.sealer().history(),
            roots: s.engine.sealer().held_roots(),
            token: Some(token),
            pinned: f.recovery,
            meta,
            nightly,
            segment: segment.then(|| (month, r.last_segment.as_ref().map(|l| l.1))),
            reader,
            destinations: r.destinations.clone(),
            files: self.files.clone(),
            cancel: cancel.clone(),
            known: self.backup.known.clone(),
        };
        self.spawn_backup(cancel, None, move || Done::Write(Box::new(run_write(job))));
    }

    fn spawn_backup(&mut self, cancel: Arc<AtomicBool>, delete_reply: Option<Sender<Result<u32, DeviceError>>>, work: impl FnOnce() -> Done + Send + 'static) {
        let Some(tx) = self.sync_sender() else {
            if let Some(r) = delete_reply {
                let _ = r.send(Err(err("device/closed")));
            }
            return;
        };
        let spawned = std::thread::Builder::new().name("taskdeck-backup".into()).spawn(move || {
            let done = crate::unwind::guarded(work)
                .unwrap_or_else(|| Done::Write(Box::new(WriteDone { dests: Vec::new(), ..WriteDone::default() })));
            let _ = tx.send(Msg::Backup(done));
        });
        match spawned {
            Ok(handle) => self.backup.running = Some(Running { handle, cancel, delete_reply }),
            Err(_) => {
                if let Some(r) = delete_reply {
                    let _ = r.send(Err(err(FAILED)));
                }
            }
        }
    }

    /// The backup thread's answer: `device.tdk` updated (§15.2: a file
    /// written well to at least one destination sets `last_nightly_day` or
    /// `last_segment`), the status and alarms.
    pub(crate) fn backup_done(&mut self, done: Done) {
        let running = self.backup.running.take();
        let reply = running.and_then(|r| {
            let _ = r.handle.join();
            r.delete_reply
        });
        self.dirty.backup = true;
        let same = |dev: &[u8; 16], rt: &Runtime| rt.synced.as_ref().is_some_and(|s| s.dev == *dev);
        match done {
            Done::Write(w) => {
                if same(&w.dev, self) {
                    let mut r = self.backup_record();
                    if w.dests.len() == r.status.len() {
                        for (st, o) in r.status.iter_mut().zip(&w.dests) {
                            if o.attempted {
                                st.last_attempt_ms = Some(w.written_ms);
                                st.last_error = o.error;
                                if o.error.is_none() {
                                    st.last_good_ms = Some(w.written_ms);
                                }
                            }
                            st.files = o.files;
                            st.bytes = o.bytes;
                        }
                    }
                    if let Some(d) = w.nightly {
                        r.last_nightly_day = Some(d);
                        r.last_nightly_ms = Some(w.written_ms);
                    }
                    if let Some((m, seq)) = w.segment {
                        let month = if m.is_empty() { r.last_segment.as_ref().map(|l| l.0.clone()) } else { Some(m) };
                        if let Some(month) = month {
                            r.last_segment = Some((month, seq));
                        }
                    }
                    if w.gap.is_some() {
                        self.backup.gap = w.gap;
                    }
                    self.backup.segment_none = w.segment_none;
                    let _ = self.write_record(&r);
                } else if let Some(reply) = reply {
                    let _ = reply.send(Err(err("device/closed")));
                }
            }
            Done::Delete { dev, before_ms, deleted, counts } => {
                let r = if same(&dev, self) {
                    let mut rec = self.backup_record();
                    if rec.purge_before_ms.is_some_and(|b| b <= before_ms) {
                        rec.purge_before_ms = None;
                    }
                    if counts.len() == rec.status.len() {
                        for (st, (n, b)) in rec.status.iter_mut().zip(counts) {
                            st.files = n;
                            st.bytes = b;
                        }
                    }
                    self.write_record(&rec).map(|()| deleted)
                } else {
                    Err(err("device/closed"))
                };
                if let Some(reply) = reply {
                    self.deferred.push(later(reply, r));
                }
            }
        }
        if let Some((before_ms, reply)) = self.backup.queued_delete.take() {
            self.start_delete(before_ms, reply);
        }
    }

    /// The answer to `Job::MintReadToken` (§15.4): stored, durable, before
    /// it is used; then the evaluation goes on.
    pub(crate) fn read_token_back(&mut self, epoch: u32, result: Result<Zeroizing<String>, String>) {
        self.backup.minting = None;
        match result {
            Ok(token) => {
                if let Some(s) = self.synced.as_mut() {
                    let mut settings = s.store.settings().clone();
                    settings.read_token = Some(ReadToken { epoch, token });
                    if s.store.write_settings(settings).is_err() {
                        self.backup.mint_failed = Some(epoch);
                    }
                }
            }
            Err(_) => self.backup.mint_failed = Some(epoch),
        }
        self.backup_eval();
    }

    /// `Notify(RecoveryKeyChanged)` (§15.5): `pin_needed` set; backups stop
    /// until the new fingerprint is pinned on this screen.
    pub(crate) fn recovery_key_changed(&mut self, key_fp: String) {
        let mut r = self.backup_record();
        r.pin_needed = Some(key_fp);
        let _ = self.write_record(&r);
    }

    /// `Notify(PurgeBackups)` (§15.6): the prompt, kept until acted on.
    pub(crate) fn purge_backups(&mut self, before_ms: i64) {
        let mut r = self.backup_record();
        r.purge_before_ms = Some(r.purge_before_ms.map_or(before_ms, |b| b.max(before_ms)));
        let _ = self.write_record(&r);
    }

    fn start_delete(&mut self, before_ms: i64, reply: Sender<Result<u32, DeviceError>>) {
        let Some(s) = self.synced.as_ref() else {
            self.deferred.push(later(reply, Err(err("device/needs_sync"))));
            return;
        };
        let job = DeleteJob {
            dev: s.dev,
            before_ms,
            destinations: Record::read(s.store.settings()).destinations,
            files: self.files.clone(),
        };
        self.spawn_backup(Arc::new(AtomicBool::new(false)), Some(reply), move || run_delete(job));
    }

    pub(crate) fn backup_call(&mut self, c: BackupCall) {
        if !self.desktop {
            c.refuse(err("device/not_on_this_platform"));
            return;
        }
        if self.synced.is_none() {
            c.refuse(err("device/needs_sync"));
            return;
        }
        match c {
            BackupCall::SetDestinations { list, reply } => {
                let r = check_destinations(&list, &self.data_dir).and_then(|()| {
                    let mut rec = self.backup_record();
                    rec.destinations = list;
                    rec.align_status();
                    self.write_record(&rec)
                });
                if r.is_ok() {
                    self.backup_eval();
                }
                self.deferred.push(later(reply, r));
            }
            BackupCall::Now { reply } => {
                self.backup.mint_failed = None;
                self.backup_eval();
                self.deferred.push(later(reply, Ok(())));
            }
            BackupCall::Pin { typed, reply } => {
                let r = match self.member_facts() {
                    Some(f) if fingerprint_matches(&typed, &f.fp) => {
                        let mut rec = self.backup_record();
                        rec.pinned_fp = Some(f.fp.clone());
                        rec.pinned_pk = Some(f.recovery);
                        rec.pin_needed = None;
                        self.write_record(&rec)
                    }
                    Some(_) => Err(err(FINGERPRINT_MISMATCH)),
                    None => Err(err("device/needs_sync")),
                };
                if r.is_ok() {
                    self.backup_eval();
                }
                self.deferred.push(later(reply, r));
            }
            BackupCall::DeleteBefore { before_ms, reply } => {
                if self.backup.running.is_some() {
                    if let Some((_, old)) = self.backup.queued_delete.replace((before_ms, reply)) {
                        let _ = old.send(Err(err("device/closed")));
                    }
                } else {
                    self.start_delete(before_ms, reply);
                }
            }
        }
    }

    /// At shutdown (DEV-THREAD-003): the running job is told to stop and
    /// joined; a waiting delete is answered `device/closed`.
    pub(crate) fn backup_stop(&mut self) {
        if let Some(r) = self.backup.running.take() {
            r.cancel.store(true, Ordering::Relaxed);
            let _ = r.handle.join();
            if let Some(reply) = r.delete_reply {
                let _ = reply.send(Err(err("device/closed")));
            }
        }
        if let Some((_, reply)) = self.backup.queued_delete.take() {
            let _ = reply.send(Err(err("device/closed")));
        }
    }
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;

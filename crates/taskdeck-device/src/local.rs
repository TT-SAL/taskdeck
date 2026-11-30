//! Local-only mode (device.md §9): the core over today's plain files, with
//! no relay, no engine and no sealed file.
//!
//! `open` reads the plain files as `LegacyFolder` and runs
//! `taskdeck_core::legacy::import` with the quarantines and the frozen
//! subscriptions of §9.2; `LocalBoard::submit` compiles with `device_no` 1,
//! applies to a clone under `catch_unwind` and writes the plain files from
//! the change set in today's formats and today's order (§9.3) before the
//! board is replaced.

use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::Serialize;
use taskdeck_core::apply::{ChangeSet, Ctx, apply};
use taskdeck_core::board::{ArchiveKey, ArchiveRow, BoardData, Item, Kind, Outcome, Recurrence, Subscription};
use taskdeck_core::compile::{CompileCtx, Reply, compile};
use taskdeck_core::ids::IdMinter;
use taskdeck_core::intent::Intent;
use taskdeck_core::legacy::{FailureKind, ImportReport, LegacyConfig, LegacyFolder, import};
use taskdeck_core::overlay::Overlay;
use taskdeck_core::time::{Instant, Zone};

use crate::store::DeviceSettings;
use crate::{DeviceError, FileLayer, OpenWarning};

pub(crate) const ITEMS: &str = "read_at_startup.json";
pub(crate) const ARCHIVE: &str = "archived.jsonl";
pub(crate) const NOTES: &str = "notepad_text.json";
pub(crate) const SUBSCRIPTIONS: &str = "subscriptions.json";
pub(crate) const COLORSCHEMES: &str = "colorschemes.json";
pub(crate) const CONFIG: &str = "userconfig.toml";
pub(crate) const OVERLAY: &str = "subscribed_cache.json";
pub(crate) const DEVICE_JSON: &str = "device.json";
pub(crate) const FEEDS: &str = "feeds";

/// Each byte input is at most 256 MiB (`core.md` §15.2, §15.3 step 1).
const INPUT_MAX: u64 = 268_435_456;
/// `userconfig.toml` is read only for two keys; a larger file is not read.
const CONFIG_MAX: u64 = 1_048_576;
/// `device.json` is at most 1,048,576 bytes (§16).
const DEVICE_JSON_MAX: u64 = 1_048_576;
/// The local-only `device_no` (§9.2, DEV-LOCAL-002).
const DEVICE_NO: u16 = 1;

fn err(code: &'static str) -> DeviceError {
    DeviceError { code, status: None, message: None }
}

fn write_failed() -> DeviceError {
    err("device/write_failed")
}

/// The local-only board on the sync thread (§9.1).
pub(crate) struct LocalBoard {
    files: Arc<dyn FileLayer>,
    dir: PathBuf,
    pub(crate) board: BoardData,
    /// Starts at 1 at each `open` (§9.1).
    local_seq: u64,
    minter: IdMinter,
    /// `subscriptions.json` was unreadable at open (§9.2 step 2).
    pub(crate) frozen: bool,
    pub(crate) overlay: Overlay,
    /// `device.json` (§16): the per-device fields that apply here.
    pub(crate) settings: DeviceSettings,
    /// Each valid `feeds/feed-<id>.bin`: its id, URL hash and `fetched_ms`
    /// at open (§13.1.2 step 8).
    pub(crate) feeds: Vec<(u64, [u8; 32], i64)>,
}

/// What `open` read (§9.2).
pub(crate) struct LocalOpened {
    pub(crate) board: LocalBoard,
    pub(crate) report: ImportReport,
    pub(crate) warnings: Vec<OpenWarning>,
}

/// The size of a file, `None` when it is absent.
fn size_of(files: &dyn FileLayer, path: &Path) -> Option<u64> {
    if !files.exists(path) {
        return None;
    }
    // The file layer has no `metadata`; the size check before allocation
    // reads it from the file system (plan §3.4).
    Some(std::fs::metadata(path).map_or(0, |m| m.len()))
}

/// A plain input: `None` when missing, `Err(too_large)` above 256 MiB.
fn read_input(files: &dyn FileLayer, path: &Path) -> Result<Option<Vec<u8>>, DeviceError> {
    match size_of(files, path) {
        None => Ok(None),
        Some(n) if n > INPUT_MAX => Err(unreadable(FailureKind::TooLarge, &[])),
        Some(_) => files.read(path).map(Some).map_err(|_| write_failed_read()),
    }
}

/// A file that exists and cannot be read: the import cannot run.
fn write_failed_read() -> DeviceError {
    unreadable(FailureKind::Invariant, &[])
}

/// `device/legacy_unreadable` for an import's failure (`None`: no report).
pub(crate) fn unreadable_error(kind: Option<FailureKind>, ids: &[u64]) -> DeviceError {
    unreadable(kind.unwrap_or(FailureKind::Invariant), ids)
}

/// `device/legacy_unreadable` with the failure's kind and ids in `message`
/// (finding f4-2: `open` has no report on failure, so the kind and the ids
/// travel in the message; CORE-IMP-003: no text from the board).
fn unreadable(kind: FailureKind, ids: &[u64]) -> DeviceError {
    let name = match kind {
        FailureKind::TooLarge => "too_large",
        FailureKind::ItemsUnreadable => "items_unreadable",
        FailureKind::NotesUnreadable => "notes_unreadable",
        FailureKind::SubscriptionsUnreadable => "subscriptions_unreadable",
        FailureKind::IdRange => "id_range",
        FailureKind::InstantRange => "instant_range",
        FailureKind::FieldRange => "field_range",
        FailureKind::Cap => "cap",
        FailureKind::Invariant => "invariant",
    };
    let ids: Vec<String> = ids.iter().map(u64::to_string).collect();
    let message = if ids.is_empty() { name.to_string() } else { format!("{name}: {}", ids.join(",")) };
    DeviceError { code: "device/legacy_unreadable", status: None, message: Some(message) }
}

/// `LegacyConfig` from `userconfig.toml`, read only (§9.2 step 1,
/// DEV-CREATE-007), as today's desktop reads it (`initialization.rs`
/// `parse_config_text`): as TOML first, so that every shape TOML allows
/// (a multi-line array, a quoted key, an inline table beside it) reads;
/// when the file is not TOML, line by line, today's fallback (fit f4-1).
/// `coordinates` when the key holds two finite numbers (today reads them
/// as `f32`), `selected_colorscheme_id` when it reads as `u32`, clamped to
/// 0 to 200,000. Only top-level keys count, as today's.
pub(crate) fn read_config(files: &dyn FileLayer, dir: &Path) -> LegacyConfig {
    let none = LegacyConfig { coordinates: None, selected_colorscheme_id: None };
    let path = dir.join(CONFIG);
    match size_of(files, &path) {
        Some(n) if n <= CONFIG_MAX => {}
        _ => return none,
    }
    let Ok(bytes) = files.read(&path) else { return none };
    let Ok(text) = std::str::from_utf8(&bytes) else { return none };
    match text.parse::<toml::Table>() {
        Ok(t) => config_from_toml(&t),
        Err(_) => config_from_lines(text),
    }
}

/// The two keys of a parsed `userconfig.toml`, by today's rules: a number
/// as its text parsed again (`f32`, `u32`), so that `3`, `3.0` and `"3"`
/// read as today's `HashMap<String, String>` read them.
fn config_from_toml(t: &toml::Table) -> LegacyConfig {
    fn text(v: &toml::Value) -> Option<String> {
        match v {
            toml::Value::String(s) => Some(s.clone()),
            toml::Value::Integer(i) => Some(i.to_string()),
            toml::Value::Float(f) => Some(f.to_string()),
            toml::Value::Boolean(b) => Some(b.to_string()),
            _ => None,
        }
    }
    let coordinates = match t.get("coordinates") {
        Some(toml::Value::Array(a)) => {
            let nums: Option<Vec<f32>> = a.iter().map(|v| text(v).and_then(|s| s.trim().parse::<f32>().ok())).collect();
            nums.filter(|n| n.len() == 2 && n.iter().all(|x| x.is_finite())).map(|n| [f64::from(n[0]), f64::from(n[1])])
        }
        Some(v) => text(v).and_then(|s| coordinates_text(&s)),
        None => None,
    };
    let selected_colorscheme_id =
        t.get("selected_colorscheme_id").and_then(text).and_then(|s| s.parse::<u32>().ok()).map(|x| x.min(200_000));
    LegacyConfig { coordinates, selected_colorscheme_id }
}

/// `[a, b]` or `a, b` as two finite `f32`.
fn coordinates_text(value: &str) -> Option<[f64; 2]> {
    let inner = value.trim().trim_matches(|c| c == '[' || c == ']');
    let nums: Option<Vec<f32>> = inner.split(',').map(|s| s.trim().parse::<f32>().ok()).collect();
    nums.filter(|n| n.len() == 2 && n.iter().all(|x| x.is_finite())).map(|n| [f64::from(n[0]), f64::from(n[1])])
}

/// Today's fallback for a file that is not TOML: the `key = value` lines
/// before the first `[table]`.
fn config_from_lines(text: &str) -> LegacyConfig {
    let mut config = LegacyConfig { coordinates: None, selected_colorscheme_id: None };
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            break; // a table: the keys after it are not top-level
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = strip_comment(value.trim());
        match key.trim().trim_matches('"') {
            "coordinates" => config.coordinates = coordinates_text(value),
            "selected_colorscheme_id" => {
                config.selected_colorscheme_id = value.trim_matches('"').parse::<u32>().ok().map(|x| x.min(200_000));
            }
            _ => {}
        }
    }
    config
}

/// A value without a trailing `# comment` (outside a string).
fn strip_comment(v: &str) -> &str {
    if v.starts_with('"') || v.starts_with('\'') {
        return v;
    }
    v.split('#').next().unwrap_or("").trim()
}

/// Reads a folder's plain files as `LegacyFolder` (§9.2 step 1, `core.md`
/// §15.2); a file over 256 MiB is `device/legacy_unreadable` (`too_large`).
pub(crate) fn read_folder(files: &dyn FileLayer, dir: &Path) -> Result<LegacyFolder, DeviceError> {
    Ok(LegacyFolder {
        read_at_startup: read_input(files, &dir.join(ITEMS))?,
        archived: read_input(files, &dir.join(ARCHIVE))?,
        notepad: read_input(files, &dir.join(NOTES))?,
        subscriptions: read_input(files, &dir.join(SUBSCRIPTIONS))?,
        colorschemes: read_input(files, &dir.join(COLORSCHEMES))?,
        config: read_config(files, dir),
    })
}

/// `YYYYMMDD-HHMMSS` in the device's zone: today's `quarantine_corrupt_file`
/// stamps with the local time (tasks.rs:711).
fn local_stamp(now_ms: i64, zone: &dyn Zone) -> String {
    let t = Instant::from_at_ms(now_ms).unwrap_or(Instant::MIN);
    local_dt(t, zone).format("%Y%m%d-%H%M%S").to_string()
}

/// An instant as `DateTime<FixedOffset>` with the device zone's offset at
/// it: what today's `DateTime<Local>` holds (§9.3 "Mapping to today's types").
fn local_dt(t: Instant, zone: &dyn Zone) -> DateTime<FixedOffset> {
    use chrono::Offset as _;
    let off = FixedOffset::east_opt(zone.offset_at(t)).unwrap_or_else(|| chrono::Utc.fix());
    t.to_chrono().with_timezone(&off)
}

/// Opens a data folder in local-only mode (§9.2, DEV-LOCAL-004).
pub(crate) fn open(
    files: Arc<dyn FileLayer>,
    dir: &Path,
    now_ms: i64,
    zone: &dyn Zone,
    default_name: &str,
) -> Result<LocalOpened, DeviceError> {
    let mut folder = read_folder(&*files, dir)?;
    let mut warnings = Vec::new();
    let mut frozen = false;
    // Each of the three recoverable failures can occur once: at most four runs.
    let (board, report) = loop {
        let (board, report) = import(&folder);
        let Some(failure) = &report.failure else {
            match board {
                Some(b) => break (b, report),
                None => return Err(unreadable(FailureKind::Invariant, &[])),
            }
        };
        match failure.kind {
            FailureKind::ItemsUnreadable if folder.read_at_startup.is_some() => {
                quarantine(&*files, dir, ITEMS, now_ms, zone, &mut warnings)?;
                folder.read_at_startup = None;
            }
            FailureKind::NotesUnreadable if folder.notepad.is_some() => {
                quarantine(&*files, dir, NOTES, now_ms, zone, &mut warnings)?;
                folder.notepad = None;
            }
            FailureKind::SubscriptionsUnreadable if folder.subscriptions.is_some() => {
                // Left in place (board.rs:597-610); frozen until the next open.
                frozen = true;
                folder.subscriptions = None;
                warnings.push(OpenWarning::SubscriptionsFrozen);
            }
            kind => return Err(unreadable(kind, &failure.ids)),
        }
    };
    let overlay = read_overlay(&*files, dir);
    let settings = read_device_json(&*files, dir, default_name);
    let feeds = read_feed_metas(&*files, dir);
    let board = LocalBoard {
        files,
        dir: dir.to_path_buf(),
        board,
        local_seq: 1,
        minter: IdMinter::new(DEVICE_NO),
        frozen,
        overlay,
        settings,
        feeds,
    };
    Ok(LocalOpened { board, report, warnings })
}

/// Renames a plain file to `<name>.corrupt-<YYYYMMDD-HHMMSS>` (today's
/// `quarantine_corrupt_file`) and reports it, with kind 0: a plain file has
/// no sealed kind (finding f4-3).
fn quarantine(
    files: &dyn FileLayer,
    dir: &Path,
    name: &str,
    now_ms: i64,
    zone: &dyn Zone,
    warnings: &mut Vec<OpenWarning>,
) -> Result<(), DeviceError> {
    let to = dir.join(format!("{name}.corrupt-{}", local_stamp(now_ms, zone)));
    files.rename(&dir.join(name), &to).map_err(|_| write_failed())?;
    files.sync_dir(dir).map_err(|_| write_failed())?;
    warnings.push(OpenWarning::Quarantined { kind: 0, file: name.to_string() });
    Ok(())
}

/// `subscribed_cache.json` as today's `read_overlay` (§9.2 step 3):
/// unreadable means an empty overlay.
fn read_overlay(files: &dyn FileLayer, dir: &Path) -> Overlay {
    let path = dir.join(OVERLAY);
    match size_of(files, &path) {
        Some(n) if n <= INPUT_MAX => {}
        _ => return Overlay::default(),
    }
    files.read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// `device.json` (§16): the record of §16 without `tokens`, `backup` and
/// `minter` (DEV-SET-001). Missing or unreadable: the defaults, with the
/// default device name (decision f4-4).
fn read_device_json(files: &dyn FileLayer, dir: &Path, default_name: &str) -> DeviceSettings {
    let path = dir.join(DEVICE_JSON);
    let fallback = DeviceSettings::new(default_name);
    match size_of(files, &path) {
        Some(n) if n <= DEVICE_JSON_MAX => {}
        _ => return fallback,
    }
    let Some(s) = files.read(&path).ok().and_then(|b| DeviceSettings::from_bytes(&b).ok()) else { return fallback };
    if !s.tokens.is_empty() || s.minter.is_some() || s.read_token.is_some() || s.other.contains_key("backup") {
        return fallback;
    }
    s
}

/// The replace procedure of today's atomic saves: a temporary file,
/// `sync`, `rename`, directory sync.
fn replace(files: &dyn FileLayer, dir: &Path, name: &str, bytes: &[u8]) -> Result<(), DeviceError> {
    crate::store::replace_plain(files, dir, name, bytes)
}

/// `feeds/feed-<id>.bin` (§13.1, §6.4.10's layout, unsealed).
fn feed_file(id: u64) -> String {
    format!("feed-{id}.bin")
}

/// The id, URL hash and `fetched_ms` of every readable feed body file.
fn read_feed_metas(files: &dyn FileLayer, dir: &Path) -> Vec<(u64, [u8; 32], i64)> {
    let feeds = dir.join(FEEDS);
    let Ok(names) = files.list(&feeds) else { return Vec::new() };
    let mut out: Vec<(u64, [u8; 32], i64)> = names
        .into_iter()
        .filter_map(|n| n.into_string().ok())
        .filter_map(|n| {
            let id: u64 = n.strip_prefix("feed-")?.strip_suffix(".bin")?.parse().ok()?;
            let path = feeds.join(&n);
            if size_of(files, &path)? > crate::fetch::ics::BODY_MAX + 4_096 {
                return None;
            }
            let f = crate::fetch::ics::FeedBody::decode(&files.read(&path).ok()?).ok()?;
            (f.sub_id == id).then_some((id, f.url_hash, f.fetched_ms))
        })
        .collect();
    out.sort();
    out
}

impl LocalBoard {
    /// Rewrites `subscribed_cache.json` (compact JSON, §13.1.3).
    pub(crate) fn write_overlay(&mut self) -> Result<(), DeviceError> {
        let b = serde_json::to_vec(&self.overlay).map_err(|_| write_failed())?;
        replace(&*self.files, &self.dir, OVERLAY, &b)
    }

    /// Writes `feeds/feed-<id>.bin` by the replace procedure (§13.1).
    pub(crate) fn write_feed(&mut self, f: &crate::fetch::ics::FeedBody) -> Result<(), DeviceError> {
        let dir = self.dir.join(FEEDS);
        if !self.files.exists(&dir) {
            self.files.create_dir(&dir).map_err(|_| write_failed())?;
            self.files.sync_dir(&self.dir).map_err(|_| write_failed())?;
        }
        replace(&*self.files, &dir, &feed_file(f.sub_id), &f.encode()?)
    }

    /// `feeds/feed-<id>.bin` read back; `None` when absent or unreadable.
    pub(crate) fn read_feed(&self, id: u64) -> Option<crate::fetch::ics::FeedBody> {
        let path = self.dir.join(FEEDS).join(feed_file(id));
        if size_of(&*self.files, &path)? > crate::fetch::ics::BODY_MAX + 4_096 {
            return None;
        }
        crate::fetch::ics::FeedBody::decode(&self.files.read(&path).ok()?).ok().filter(|f| f.sub_id == id)
    }

    /// Removes `feeds/feed-<id>.bin` (§7.5).
    pub(crate) fn remove_feed(&mut self, id: u64) -> Result<(), DeviceError> {
        let dir = self.dir.join(FEEDS);
        let path = dir.join(feed_file(id));
        if self.files.exists(&path) {
            self.files.remove(&path).map_err(|_| write_failed())?;
            self.files.sync_dir(&dir).map_err(|_| write_failed())?;
        }
        Ok(())
    }

    /// The view counter: 0 at open, raised by one per applied command
    /// (§17.5 `version`, decision f4-5).
    pub(crate) fn version(&self) -> u64 {
        self.local_seq - 1
    }

    /// Writes `device.json` (§16) by the replace procedure.
    pub(crate) fn write_settings(&mut self, settings: DeviceSettings) -> Result<(), DeviceError> {
        let mut s = settings;
        s.tokens.clear();
        s.minter = None;
        s.other.remove("backup");
        let b = s.to_bytes()?;
        replace(&*self.files, &self.dir, DEVICE_JSON, &b)?;
        self.settings = s;
        Ok(())
    }

    /// A local-only `submit` (§9.3): compile with `device_no` 1 and the
    /// overlay, apply to a clone under `catch_unwind`, write the plain files
    /// of the change set, then replace the board (DEV-LOCAL-001,
    /// DEV-LOCAL-002, DEV-LOCAL-005). Returns the reply and whether the
    /// board changed.
    pub(crate) fn submit(&mut self, intent: &Intent, zone: &dyn Zone, now_ms: i64) -> Result<(Reply, bool), DeviceError> {
        if matches!(intent, Intent::SetPicture { .. }) {
            return Err(err("device/needs_sync"));
        }
        if self.frozen && is_subscription_intent(intent) {
            return Err(err("device/subscriptions_frozen"));
        }
        let now = Instant::from_at_ms(now_ms).ok_or_else(|| err("device/record_range"))?;
        let mut minter = self.minter;
        let compiled = {
            let cx = CompileCtx { view: &self.board, zone, now, device_no: DEVICE_NO, overlay: &self.overlay };
            compile(intent, &cx, &mut minter)
        }
        .map_err(|e| DeviceError { code: e.code, status: Some(e.status), message: Some(e.message) })?;
        self.minter = minter;
        let Some(command) = compiled.command else { return Ok((compiled.reply, false)) };
        let ctx = Ctx { seq: self.local_seq + 1, device_no: DEVICE_NO, at: now, based_on: self.local_seq };
        let mut clone = self.board.clone();
        let applied = std::panic::catch_unwind(AssertUnwindSafe(|| apply(&mut clone, &command, &ctx)))
            .map_err(|_| err("engine/trial_panic"))?
            .map_err(|r| DeviceError { code: r.code, status: None, message: None })?;
        let mut overlay = self.overlay.clone();
        self.write_changes(&clone, &applied.changes, &mut overlay, zone)?;
        self.board = clone;
        self.overlay = overlay;
        self.local_seq += 1;
        Ok((compiled.reply, true))
    }

    /// The plain-file writes of §9.3 steps 1 to 7, in order.
    fn write_changes(
        &self,
        new: &BoardData,
        changes: &ChangeSet,
        overlay: &mut Overlay,
        zone: &dyn Zone,
    ) -> Result<(), DeviceError> {
        let files = &*self.files;
        let dir = &self.dir;
        // 1. archive_inserted: one line each, appended.
        if !changes.archive_inserted.is_empty() {
            let mut body = Vec::new();
            for key in &changes.archive_inserted {
                let row = inserted_row(&self.board, new, key).ok_or_else(write_failed)?;
                body.extend_from_slice(&row_line(row, zone)?);
                body.push(b'\n');
            }
            append(files, dir, ARCHIVE, &body)?;
        }
        // 2. archive_removed: the whole log rewritten.
        if !changes.archive_removed.is_empty() {
            replace(files, dir, ARCHIVE, &archive_bytes(new, zone)?)?;
        }
        // 3. items
        if !changes.items.is_empty() {
            replace(files, dir, ITEMS, &items_bytes(new, zone)?)?;
        }
        // 4. notes
        if changes.notes {
            replace(files, dir, NOTES, &notes_bytes(&new.notes)?)?;
        }
        // 5. subscriptions, unless frozen
        if !changes.subscriptions.is_empty() && !self.frozen {
            replace(files, dir, SUBSCRIPTIONS, &subscriptions_bytes(&new.subscriptions)?)?;
        }
        // 6. settings: the home place only; a palette writes nothing.
        if changes.settings && new.home != self.board.home {
            write_coordinates(files, dir, new.home.lat, new.home.lon)?;
        }
        // 7. overlay_forget
        if !changes.overlay_forget.is_empty() {
            let before = overlay.clone();
            for id in &changes.overlay_forget {
                overlay.forget(*id);
            }
            if *overlay != before {
                let b = serde_json::to_vec(&*overlay).map_err(|_| write_failed())?;
                replace(files, dir, OVERLAY, &b)?;
            }
        }
        Ok(())
    }
}

/// The subscription intents frozen by an unreadable `subscriptions.json`.
fn is_subscription_intent(intent: &Intent) -> bool {
    matches!(
        intent,
        Intent::AddSubscription { .. }
            | Intent::RemoveSubscription { .. }
            | Intent::RenameSubscription { .. }
            | Intent::SetSubscriptionColor { .. }
            | Intent::SetSubscriptionEnabled { .. }
    )
}

/// The row an apply inserted under `key`: a row of `new` with that key that
/// `old` does not hold (the key is not unique, fixtures/README.md).
fn inserted_row<'a>(old: &BoardData, new: &'a BoardData, key: &ArchiveKey) -> Option<&'a ArchiveRow> {
    let same = |r: &&ArchiveRow| r.id == key.id && r.archived_at == key.archived_at;
    let mut olds: Vec<&ArchiveRow> = old.archive.iter().filter(same).collect();
    let mut last = None;
    for r in new.archive.iter().filter(same) {
        if let Some(i) = olds.iter().position(|o| *o == r) {
            olds.remove(i);
        } else {
            return Some(r);
        }
        last = Some(r);
    }
    last
}

/// `archive::append` (§9.3 step 1): serialise, append, `sync`. A missing
/// log is created (today opens it with `create`).
fn append(files: &dyn FileLayer, dir: &Path, name: &str, body: &[u8]) -> Result<(), DeviceError> {
    let path = dir.join(name);
    if files.exists(&path) {
        files.append(&path, body).map_err(|_| write_failed())?;
        files.sync(&path).map_err(|_| write_failed())
    } else {
        files.write_new(&path, body).map_err(|_| write_failed())?;
        files.sync(&path).map_err(|_| write_failed())?;
        files.sync_dir(dir).map_err(|_| write_failed())
    }
}

/// `coordinates = [lat / 100, lon / 100]` in `userconfig.toml` by a
/// single-key write (today's `write_config_value`): the key's line replaced
/// in place, every other line kept; appended when the key is absent; the
/// file created with the one line when it is missing (decision f4-6).
fn write_coordinates(files: &dyn FileLayer, dir: &Path, lat: i32, lon: i32) -> Result<(), DeviceError> {
    let line = format!("coordinates = [{}, {}]", toml_float(f64::from(lat) / 100.0), toml_float(f64::from(lon) / 100.0));
    let path = dir.join(CONFIG);
    let text = match size_of(files, &path) {
        None => String::new(),
        Some(n) if n <= CONFIG_MAX => {
            let b = files.read(&path).map_err(|_| write_failed())?;
            String::from_utf8(b).map_err(|_| write_failed())?
        }
        Some(_) => return Err(write_failed()),
    };
    let mut out = String::with_capacity(text.len() + line.len() + 1);
    let mut done = false;
    let mut in_table = false;
    // The lines of a multi-line `coordinates` array after its first, dropped
    // with it (the key's whole value is replaced, every other line kept).
    let mut in_value = false;
    for l in text.split_inclusive('\n') {
        let t = l.trim_start();
        if in_value {
            if strip_comment(t).contains(']') {
                in_value = false;
            }
            continue;
        }
        if t.starts_with('[') {
            if !done {
                out.push_str(&line);
                out.push('\n');
                done = true;
            }
            in_table = true;
        }
        let value = t.split_once('=').filter(|(k, _)| !in_table && k.trim().trim_matches('"') == "coordinates").map(|(_, v)| v);
        if let Some(v) = value {
            let v = strip_comment(v.trim());
            in_value = v.starts_with('[') && !v.contains(']');
            if !done {
                out.push_str(&line);
                out.push('\n');
                done = true;
            }
        } else {
            out.push_str(l);
        }
    }
    // A rewrite never turns a file today's desktop reads as TOML into one it
    // reads only line by line (fit f4-1).
    if text.parse::<toml::Table>().is_ok() && out.parse::<toml::Table>().is_err() {
        return Err(write_failed());
    }
    if !done {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&line);
        out.push('\n');
    }
    replace(files, dir, CONFIG, out.as_bytes())
}

/// A float as TOML writes it: always with a fraction or an exponent.
fn toml_float(x: f64) -> String {
    let s = format!("{x}");
    if s.contains(['.', 'e', 'E', 'n', 'i']) { s } else { format!("{s}.0") }
}

// ---------------------------------------------------------------- today's types

/// Today's `Session` (tasks.rs:14).
#[derive(Serialize)]
struct SessionOut {
    start: DateTime<FixedOffset>,
    minutes: u32,
}

/// Today's `Recurrence` (tasks.rs:73).
#[derive(Serialize)]
struct RecurrenceOut {
    days: u8,
    anchor: NaiveDate,
    start_minutes: i32,
    minutes: u32,
}

/// Today's `Active` (tasks.rs:170), field for field and in its order.
#[derive(Serialize)]
struct ActiveOut<'a> {
    id: u64,
    importance: Option<u8>,
    time_importance: Option<u8>,
    name: &'a str,
    created: DateTime<FixedOffset>,
    deadline: Option<DateTime<FixedOffset>>,
    is_event: bool,
    sessions: Vec<SessionOut>,
    planned_start: Option<DateTime<FixedOffset>>,
    duration_minutes: Option<u32>,
    recurrence: Option<RecurrenceOut>,
}

/// Today's `Archived` (archive.rs:115), field for field and in its order.
#[derive(Serialize)]
struct ArchivedOut<'a> {
    id: u64,
    name: &'a str,
    created: DateTime<FixedOffset>,
    deadline: Option<DateTime<FixedOffset>>,
    is_event: bool,
    importance: Option<u8>,
    time_importance: Option<u8>,
    sessions: Vec<SessionOut>,
    duration_minutes: Option<u32>,
    recurrence: Option<RecurrenceOut>,
    inactivated: DateTime<FixedOffset>,
    outcome: &'static str,
}

/// Today's `Subscription` (subscriptions.rs:138).
#[derive(Serialize)]
struct SubscriptionOut<'a> {
    id: u64,
    name: &'a str,
    url: &'a str,
    color: [u8; 4],
    enabled: bool,
}

fn recurrence(r: &Option<Recurrence>) -> Option<RecurrenceOut> {
    r.as_ref().map(|r| RecurrenceOut { days: r.days, anchor: r.anchor, start_minutes: r.start_minutes, minutes: r.minutes })
}

fn active<'a>(item: &'a Item, zone: &dyn Zone) -> ActiveOut<'a> {
    let mut blocks: Vec<_> = item.blocks.iter().collect();
    blocks.sort_by_key(|b| b.sid);
    ActiveOut {
        id: item.id,
        importance: item.importance,
        time_importance: item.time_importance,
        name: &item.name,
        created: local_dt(item.created, zone),
        deadline: item.deadline.map(|d| local_dt(d, zone)),
        is_event: item.kind == Kind::Event,
        sessions: blocks.iter().map(|b| SessionOut { start: local_dt(b.start, zone), minutes: b.minutes }).collect(),
        planned_start: None,
        duration_minutes: item.duration_minutes,
        recurrence: recurrence(&item.recurrence),
    }
}

fn archived<'a>(row: &'a ArchiveRow, zone: &dyn Zone) -> ArchivedOut<'a> {
    let mut blocks: Vec<_> = row.blocks.iter().collect();
    blocks.sort_by_key(|b| b.sid);
    ArchivedOut {
        id: row.id,
        name: &row.name,
        created: local_dt(row.created, zone),
        deadline: row.deadline.map(|d| local_dt(d, zone)),
        is_event: row.kind == Kind::Event,
        importance: row.importance,
        time_importance: row.time_importance,
        sessions: blocks.iter().map(|b| SessionOut { start: local_dt(b.start, zone), minutes: b.minutes }).collect(),
        duration_minutes: row.duration_minutes,
        recurrence: recurrence(&row.recurrence),
        inactivated: local_dt(row.archived_at, zone),
        outcome: match row.outcome {
            Outcome::Finished => "finished",
            Outcome::Dropped => "dropped",
        },
    }
}

/// One archive row as today's compact JSON line, without its `0x0A`.
fn row_line(row: &ArchiveRow, zone: &dyn Zone) -> Result<Vec<u8>, DeviceError> {
    serde_json::to_vec(&archived(row, zone)).map_err(|_| write_failed())
}

/// `read_at_startup.json` (`oversafe_activesave`): a pretty JSON array of
/// today's `Active`, in ascending id.
pub(crate) fn items_bytes(board: &BoardData, zone: &dyn Zone) -> Result<Vec<u8>, DeviceError> {
    let mut items: Vec<&Item> = board.items.iter().collect();
    items.sort_by_key(|i| i.id);
    let out: Vec<ActiveOut<'_>> = items.into_iter().map(|i| active(i, zone)).collect();
    serde_json::to_vec_pretty(&out).map_err(|_| write_failed())
}

/// `archived.jsonl` whole (`ArchiveLog::rewrite`): the unreadable lines
/// first, verbatim, each followed by `0x0A`, then every row oldest first.
pub(crate) fn archive_bytes(board: &BoardData, zone: &dyn Zone) -> Result<Vec<u8>, DeviceError> {
    let mut body = Vec::new();
    for line in &board.unreadable {
        body.extend_from_slice(line);
        body.push(b'\n');
    }
    for row in &board.archive {
        body.extend_from_slice(&row_line(row, zone)?);
        body.push(b'\n');
    }
    Ok(body)
}

/// `notepad_text.json`: a pretty JSON string.
pub(crate) fn notes_bytes(notes: &str) -> Result<Vec<u8>, DeviceError> {
    serde_json::to_vec_pretty(notes).map_err(|_| write_failed())
}

/// `subscriptions.json`: a pretty JSON array of today's `Subscription`.
pub(crate) fn subscriptions_bytes(subs: &[Subscription]) -> Result<Vec<u8>, DeviceError> {
    let out: Vec<SubscriptionOut<'_>> = subs
        .iter()
        .map(|s| SubscriptionOut { id: s.id, name: &s.name, url: &s.url, color: s.color, enabled: s.enabled })
        .collect();
    serde_json::to_vec_pretty(&out).map_err(|_| write_failed())
}

/// Whether a plain file holds data, today's rule (sync.rs:243-290, §18.4):
/// content not empty after trimming White_Space and not `[]` or `""`.
pub(crate) fn holds_data(bytes: &[u8]) -> bool {
    let t = String::from_utf8_lossy(bytes);
    let t = taskdeck_core::compile::trim(&t);
    !(t.is_empty() || t == "[]" || t == "\"\"")
}

/// The set-aside of a join (§18.4, DEV-PAIR-004): when any of the four
/// files holds data, the plain files are moved to `local-<stamp>/` with
/// `subscribed_cache.json`, `device.json` and `feeds/`, every move undone on
/// a failure (`device/set_aside_failed`). Returns the folder's name, or
/// `None` when nothing held data.
pub(crate) fn set_aside(
    files: &dyn FileLayer,
    dir: &Path,
    now_ms: i64,
    zone: &dyn Zone,
) -> Result<Option<String>, DeviceError> {
    let Some(name) = set_aside_name(files, dir, now_ms, zone) else { return Ok(None) };
    move_aside(files, dir, &name, &[])?;
    Ok(Some(name))
}

/// The folder `set_aside` moves the plain files into at `now_ms`, `None`
/// when none of them holds data (§18.4).
pub(crate) fn set_aside_name(files: &dyn FileLayer, dir: &Path, now_ms: i64, zone: &dyn Zone) -> Option<String> {
    let holds = [ITEMS, ARCHIVE, NOTES, SUBSCRIPTIONS].iter().any(|n| {
        let p = dir.join(n);
        match size_of(files, &p) {
            None => false,
            Some(len) if len > INPUT_MAX => true,
            Some(_) => files.read(&p).map_or(true, |b| holds_data(&b)),
        }
    });
    holds.then(|| format!("local-{}", local_stamp(now_ms, zone)))
}

/// The folder `set_aside_pre_sync` moves the plain files into at `now_ms`.
pub(crate) fn pre_sync_name(now_ms: i64, zone: &dyn Zone) -> String {
    format!("pre-sync-{}", local_stamp(now_ms, zone))
}

/// "Create board from this folder" (§18.2, DEV-CREATE-004), after
/// `active.tds` was written: the plain files moved, untouched, into
/// `pre-sync-<YYYYMMDD-HHMMSS>/` (local time), each by one `rename`, then
/// `sync_dir`; `userconfig.toml` and `colorschemes.json` copied there, since
/// the desktop still reads them. On a failure every earlier rename is undone
/// in reverse order (`device/set_aside_failed`). Returns the folder's name.
pub(crate) fn set_aside_pre_sync(
    files: &dyn FileLayer,
    dir: &Path,
    now_ms: i64,
    zone: &dyn Zone,
) -> Result<String, DeviceError> {
    let name = pre_sync_name(now_ms, zone);
    move_aside(files, dir, &name, &[CONFIG, COLORSCHEMES])?;
    Ok(name)
}

/// Moves the plain files of `dir` (those present) into `dir/name/`, copies
/// `copy` there, and syncs both directories; every move is undone on a
/// failure (`device/set_aside_failed`).
fn move_aside(files: &dyn FileLayer, dir: &Path, name: &str, copy: &[&str]) -> Result<(), DeviceError> {
    let to = dir.join(name);
    let failed = || err("device/set_aside_failed");
    files.create_dir(&to).map_err(|_| failed())?;
    let mut moved: Vec<&str> = Vec::new();
    let undo = |moved: &[&str]| {
        for m in moved.iter().rev() {
            let _ = files.rename(&to.join(m), &dir.join(m));
        }
        let _ = files.sync_dir(dir);
    };
    for n in [ITEMS, ARCHIVE, NOTES, SUBSCRIPTIONS, OVERLAY, DEVICE_JSON, FEEDS] {
        if !files.exists(&dir.join(n)) {
            continue;
        }
        if files.rename(&dir.join(n), &to.join(n)).is_err() {
            undo(&moved);
            return Err(failed());
        }
        moved.push(n);
    }
    for n in copy {
        let from = dir.join(n);
        if !files.exists(&from) {
            continue;
        }
        let ok = files.read(&from).and_then(|b| files.write_new(&to.join(n), &b)).and_then(|()| files.sync(&to.join(n)));
        if ok.is_err() {
            undo(&moved);
            return Err(failed());
        }
    }
    files.sync_dir(&to).map_err(|_| failed())?;
    files.sync_dir(dir).map_err(|_| failed())?;
    Ok(())
}

// ---------------------------------------------------------------- export (§18.7)

/// The scheme id "Export legacy" writes the board's palette under (§18.7).
const EXPORT_SCHEME_ID: u32 = 200_000;

/// Today's `ColorScheme` (color.rs:12), field for field and in its order.
#[derive(Serialize)]
struct SchemeOut<'a> {
    name: &'a str,
    colors: [[u8; 4]; 6],
    is_user_configurable: bool,
}

/// `colorschemes.json` of an export (§18.7): one scheme under `"200000"`
/// holding the palette, or `{}` for six `[0,0,0,0]`; pretty JSON as
/// today's `save_colorschemes` writes it.
pub(crate) fn colorschemes_bytes(palette: &[[u8; 4]; 6]) -> Result<Vec<u8>, DeviceError> {
    let mut map = std::collections::BTreeMap::new();
    if palette.iter().any(|c| *c != [0, 0, 0, 0]) {
        map.insert(EXPORT_SCHEME_ID.to_string(), SchemeOut { name: "Board palette", colors: *palette, is_user_configurable: true });
    }
    serde_json::to_vec_pretty(&map).map_err(|_| write_failed())
}

/// `userconfig.toml` of an export (§18.7): `coordinates = [lat / 100,
/// lon / 100]` and `selected_colorscheme_id = 200000`, or 0 when the
/// palette is six `[0,0,0,0]`.
pub(crate) fn export_config_bytes(board: &BoardData) -> Vec<u8> {
    let selected = if board.palette.iter().any(|c| *c != [0, 0, 0, 0]) { EXPORT_SCHEME_ID } else { 0 };
    format!(
        "coordinates = [{}, {}]\nselected_colorscheme_id = {selected}\n",
        toml_float(f64::from(board.home.lat) / 100.0),
        toml_float(f64::from(board.home.lon) / 100.0),
    )
    .into_bytes()
}

/// `target` resolved for the "outside the data folder" check: its nearest
/// existing ancestor made canonical, then the components below it.
fn resolve_target(target: &Path) -> PathBuf {
    let mut base = target.to_path_buf();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(c) = std::fs::canonicalize(&base) {
            let mut out = c;
            for r in rest.iter().rev() {
                out.push(r);
            }
            return out;
        }
        match (base.file_name().map(std::ffi::OsStr::to_os_string), base.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                base = parent.to_path_buf();
            }
            _ => return target.to_path_buf(),
        }
    }
}

/// "Export legacy" (§18.7, DEV-EXPORT-001), on the sync thread: `target`
/// absolute, without `..`, outside the data folder, and a directory that
/// does not exist (created, with its missing parents) or is empty, else
/// `device/export_target`; then the six files of today's build, each by the
/// replace procedure (temporary file, `sync`, `rename`, directory sync),
/// from the given board by the mapping of §9.3; a failed write is
/// `device/write_failed`.
pub(crate) fn export_legacy(
    files: &dyn FileLayer,
    data_dir: &Path,
    target: &Path,
    board: &BoardData,
    zone: &dyn Zone,
) -> Result<(), DeviceError> {
    let bad = || err("device/export_target");
    if !target.is_absolute() || target.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err(bad());
    }
    let data = std::fs::canonicalize(data_dir).unwrap_or_else(|_| data_dir.to_path_buf());
    let resolved = resolve_target(target);
    if resolved.starts_with(&data) || target.starts_with(data_dir) {
        return Err(bad());
    }
    write_legacy_folder(files, target, board, zone)
}

/// The six files of today's build for `board` (§9.3, §18.7) in `target`, a
/// directory that does not exist (created, with its missing parents) or is
/// empty, else `device/export_target`; each file by the replace procedure;
/// a failed write is `device/write_failed`. `export_legacy` after its own
/// checks, and `store::write_legacy_files` (§25), the recovery tool's
/// writer of a restored board (§15.8 step 3).
pub(crate) fn write_legacy_folder(
    files: &dyn FileLayer,
    target: &Path,
    board: &BoardData,
    zone: &dyn Zone,
) -> Result<(), DeviceError> {
    let bad = || err("device/export_target");
    if target.as_os_str().is_empty() {
        return Err(bad());
    }
    if files.exists(target) {
        match files.list(target) {
            Ok(entries) if entries.is_empty() => {}
            _ => return Err(bad()),
        }
    } else {
        let mut missing: Vec<&Path> =
            target.ancestors().take_while(|p| !p.as_os_str().is_empty() && !files.exists(p)).collect();
        missing.reverse();
        for dir in missing {
            files.create_dir(dir).map_err(|_| write_failed())?;
            if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
                files.sync_dir(parent).map_err(|_| write_failed())?;
            }
        }
    }
    let outputs: [(&str, Vec<u8>); 6] = [
        (ITEMS, items_bytes(board, zone)?),
        (ARCHIVE, archive_bytes(board, zone)?),
        (NOTES, notes_bytes(&board.notes)?),
        (SUBSCRIPTIONS, subscriptions_bytes(&board.subscriptions)?),
        (COLORSCHEMES, colorschemes_bytes(&board.palette)?),
        (CONFIG, export_config_bytes(board)),
    ];
    for (name, bytes) in &outputs {
        replace(files, target, name, bytes)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "local_tests.rs"]
mod tests;

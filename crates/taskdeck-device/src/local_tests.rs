//! Local-only mode (device.md §9): the plain files in today's formats, the
//! write order, the quarantines, the frozen subscriptions and
//! `device/legacy_unreadable`; the read queries over the published view
//! (DEV-FACADE-004) and the snapshot JSON against the fixtures.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{Datelike, NaiveDate, Weekday};
use serde_json::{Value, json};
use taskdeck_core::intent::Intent;
use taskdeck_core::legacy::import;
use taskdeck_core::time::{Instant, TableZone, Zone};

use super::*;
use crate::{Device, FileLayer, Mode, OpenOptions, OpenWarning, OsFiles, Platform, TrustRoots, ZoneSource};

// ---------------------------------------------------------------- zones and fixtures

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

fn last_sunday(y: i32, m: u32) -> NaiveDate {
    let mut d = if m == 12 { date(y + 1, 1, 1) } else { date(y, m + 1, 1) }.pred_opt().expect("a date");
    while d.weekday() != Weekday::Sun {
        d = d.pred_opt().expect("a date");
    }
    d
}

fn nth_sunday(y: i32, m: u32, n: u32) -> NaiveDate {
    let mut d = date(y, m, 1);
    while d.weekday() != Weekday::Sun {
        d = d.succ_opt().expect("a date");
    }
    d + chrono::Duration::weeks(i64::from(n - 1))
}

fn utc_ms(d: NaiveDate, hour: u32) -> i64 {
    d.and_hms_opt(hour, 0, 0).expect("a time").and_utc().timestamp_millis()
}

/// `Europe/Berlin` for 2000 to 2100, as `core`'s fixture tests build it.
pub(crate) fn berlin() -> TableZone {
    let mut t = Vec::new();
    for y in 2000..=2100 {
        t.push((utc_ms(last_sunday(y, 3), 1), 7200));
        t.push((utc_ms(last_sunday(y, 10), 1), 3600));
    }
    TableZone::new(3600, t).expect("a valid table")
}

/// `America/New_York` for 2000 to 2100.
pub(crate) fn new_york() -> TableZone {
    let mut t = Vec::new();
    for y in 2000..=2100 {
        t.push((utc_ms(nth_sunday(y, 3, 2), 7), -14_400));
        t.push((utc_ms(nth_sunday(y, 11, 1), 6), -18_000));
    }
    TableZone::new(-18_000, t).expect("a valid table")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// A copy of a fixture folder in a temporary directory: the data folder.
fn copy_of(sub: &str) -> (tempfile::TempDir, PathBuf) {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    std::fs::create_dir_all(&data).expect("mkdir");
    for e in std::fs::read_dir(fixtures().join(sub)).expect("fixture") {
        let e = e.expect("entry");
        std::fs::copy(e.path(), data.join(e.file_name())).expect("copy");
    }
    (t, data)
}

fn read(dir: &Path, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> =
        std::fs::read_dir(dir).expect("dir").map(|e| e.expect("e").file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// 2026-10-20T08:15:00Z, the fixtures' `now`.
const NOW_MS: i64 = 1_792_484_100_000;

fn instant(ms: i64) -> Instant {
    Instant::from_at_ms(ms).expect("in range")
}

fn open_device(data: &Path, zone: TableZone) -> (Device, crate::OpenReport) {
    open_device_on(data, zone, Platform::Linux)
}

fn open_device_on(data: &Path, zone: TableZone, platform: Platform) -> (Device, crate::OpenReport) {
    Device::open(OpenOptions {
        data_dir: data.to_path_buf(),
        platform,
        key_store: Arc::new(NoKeys),
        zone: ZoneSource::Table(zone),
        trust: TrustRoots::Platform,
        build_id: "test".into(),
        default_device_name: "desk".into(),
        #[cfg(feature = "test-trust")]
        clock: Some(Arc::new(FixedClock(Mutex::new((NOW_MS, 1))))),
        #[cfg(feature = "test-trust")]
        files: None,
    })
    .unwrap_or_else(|e| panic!("open: {e:?}"))
}

/// A key store that holds nothing: local-only mode never asks it.
struct NoKeys;

impl crate::KeyStore for NoKeys {
    fn kind(&self) -> u8 {
        200
    }
    fn create(&self, _: &[u8; 16], _: &[u8; 16], _: &zeroize::Zeroizing<[u8; 32]>) -> Result<(), crate::KeyStoreError> {
        Err(crate::KeyStoreError::Failed)
    }
    fn load(&self, _: &[u8; 16], _: &[u8; 16]) -> Result<zeroize::Zeroizing<[u8; 32]>, crate::KeyStoreError> {
        Err(crate::KeyStoreError::NotFound)
    }
    fn delete(&self, _: &[u8; 16], _: &[u8; 16]) -> Result<(), crate::KeyStoreError> {
        Ok(())
    }
}

/// The injected clock of `test-trust` (device.md §11.1 item 5).
#[cfg(feature = "test-trust")]
pub(crate) struct FixedClock(pub(crate) Mutex<(i64, u64)>);

#[cfg(feature = "test-trust")]
impl FixedClock {
    pub(crate) fn advance(&self, ms: u64) {
        if let Ok(mut g) = self.0.lock() {
            g.0 += ms as i64;
            g.1 += ms;
        }
    }
}

#[cfg(feature = "test-trust")]
impl crate::TestClock for FixedClock {
    fn wall_ms(&self) -> i64 {
        self.0.lock().map_or(0, |g| g.0)
    }
    fn mono_ms(&self) -> u64 {
        self.0.lock().map_or(0, |g| g.1)
    }
}

fn intent(text: &str) -> Intent {
    taskdeck_core::intent::parse_intent(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

// ---------------------------------------------------------------- today's formats

/// DEV-LOCAL-003: the writers of §9.3 give, for each board fixture that
/// imports, the bytes today's writers wrote for it (`read_at_startup.json`,
/// `archived.jsonl`, `notepad_text.json`, `subscriptions.json`), in the
/// fixtures' zone.
#[test]
fn the_writers_give_todays_bytes_for_the_board_fixtures_dev_local_003() {
    for board in ["empty", "small", "archive-10k"] {
        let dir = fixtures().join("boards").join(board);
        let folder = read_folder(&OsFiles, &dir).expect("read");
        let (b, report) = import(&folder);
        let b = b.unwrap_or_else(|| panic!("{board}: {:?}", report.failure));
        let zone = berlin();
        assert_eq!(items_bytes(&b, &zone).expect("items"), read(&dir, ITEMS), "{board}: {ITEMS}");
        assert_eq!(notes_bytes(&b.notes).expect("notes"), read(&dir, NOTES), "{board}: {NOTES}");
        if dir.join(ARCHIVE).exists() {
            // Line for line today's bytes; rows that tie on `archived_at`
            // come in the archive order of `core.md` §6.12, not in today's
            // file order (finding f4-11), so the lines are compared as a
            // multiset, and in order where nothing ties (archive-10k).
            let mine = archive_bytes(&b, &zone).expect("archive");
            let theirs = read(&dir, ARCHIVE);
            let lines = |b: &[u8]| {
                let mut v: Vec<Vec<u8>> = b.split(|c| *c == b'\n').map(<[u8]>::to_vec).collect();
                v.sort();
                v
            };
            assert_eq!(lines(&mine), lines(&theirs), "{board}: {ARCHIVE}");
            if board == "archive-10k" {
                assert_eq!(mine, theirs, "{board}: {ARCHIVE} in order");
            }
        }
        if dir.join(SUBSCRIPTIONS).exists() {
            let subs = subscriptions_bytes(&b.subscriptions).expect("subscriptions");
            assert_eq!(subs, read(&dir, SUBSCRIPTIONS), "{board}: {SUBSCRIPTIONS}");
        }
    }
}

/// DEV-LOCAL-003: what the writers produce from the older `main` build's
/// folders (and the shapes main reads) imports again to the same board.
#[test]
fn main_build_folders_round_trip_through_the_writers_dev_local_003() {
    for set in ["legacy-main", "legacy-other"] {
        for e in std::fs::read_dir(fixtures().join(set)).expect("set") {
            let e = e.expect("entry");
            if !e.path().is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let folder = read_folder(&OsFiles, &e.path()).expect("read");
            let (Some(b), _) = import(&folder) else { continue };
            let zone = berlin();
            let mut again = folder.clone();
            again.read_at_startup = Some(items_bytes(&b, &zone).expect("items"));
            again.archived = Some(archive_bytes(&b, &zone).expect("archive"));
            again.notepad = Some(notes_bytes(&b.notes).expect("notes"));
            again.subscriptions = Some(subscriptions_bytes(&b.subscriptions).expect("subs"));
            let (b2, r2) = import(&again);
            let b2 = b2.unwrap_or_else(|| panic!("{set}/{name}: {:?}", r2.failure));
            assert_eq!(b2.to_canonical_bytes(), b.to_canonical_bytes(), "{set}/{name}");
        }
    }
}

/// `read_config`: today's two keys, the clamp, and a table ending the
/// top-level keys (DEV-CREATE-007).
#[test]
fn the_config_reader_takes_coordinates_and_the_scheme() {
    let t = tempfile::tempdir().expect("tmp");
    let w = |text: &str| std::fs::write(t.path().join(CONFIG), text).expect("write");
    w("a = 1\ncoordinates = [-41.25, -132.5]\nselected_colorscheme_id = 100\n");
    let c = read_config(&OsFiles, t.path());
    assert_eq!(c.coordinates, Some([-41.25, -132.5]));
    assert_eq!(c.selected_colorscheme_id, Some(100));
    w("coordinates = [inf, 2]\nselected_colorscheme_id = 900000\n");
    let c = read_config(&OsFiles, t.path());
    assert_eq!((c.coordinates, c.selected_colorscheme_id), (None, Some(200_000)));
    w("[table]\ncoordinates = [1.0, 2.0]\n");
    assert_eq!(read_config(&OsFiles, t.path()).coordinates, None);
}

/// fit f4-1: every fixture's `userconfig.toml` (today's app's and the older
/// `main` build's, which writes the scheme id as a string) gives its home
/// place and its scheme; TOML shapes the old line reader missed read too,
/// and a `coordinates` rewrite keeps the file TOML.
#[test]
fn every_fixture_config_and_every_toml_shape_reads() {
    let mut seen = 0;
    for base in ["legacy-main", "legacy-other", "boards"] {
        for e in std::fs::read_dir(fixtures().join(base)).expect("fixtures") {
            let d = e.expect("entry").path();
            if !d.join(CONFIG).exists() {
                continue;
            }
            let c = read_config(&OsFiles, &d);
            assert_eq!(c.coordinates, Some([-41.25, -132.5]), "{}", d.display());
            let want = if base == "boards" { 100 } else { 1 };
            assert_eq!(c.selected_colorscheme_id, Some(want), "{}", d.display());
            seen += 1;
        }
    }
    assert!(seen >= 14, "every fixture: {seen}");
    let t = tempfile::tempdir().expect("tmp");
    let w = |text: &str| std::fs::write(t.path().join(CONFIG), text).expect("write");
    for text in [
        "coordinates = [\n  52.52,\n  13.41,\n]\nselected_colorscheme_id = 7\n",
        "window = { width = 1280, height = 720 }\ncoordinates = [52.52, 13.41] # home\nselected_colorscheme_id = \"7\"\n",
        "\"coordinates\" = [52.52, 13.41]\n'selected_colorscheme_id' = 7\n[desktop]\nx = 1\n",
        "selected_colorscheme_id = 7\ncoordinates = [52, 13.41]\n",
    ] {
        w(text);
        let c = read_config(&OsFiles, t.path());
        let want = if text.contains("[52, 13.41]") { [52.0, f64::from(13.41_f32)] } else { [f64::from(52.52_f32), f64::from(13.41_f32)] };
        assert_eq!(c.coordinates, Some(want), "{text}");
        assert_eq!(c.selected_colorscheme_id, Some(7), "{text}");
    }
    // The rewrite of a multi-line array replaces the whole value.
    w("a = 1\ncoordinates = [\n  52.52,\n  13.41,\n]\nb = 2\n");
    write_coordinates(&OsFiles, t.path(), 4850, 235).expect("write");
    let text = String::from_utf8(read(t.path(), CONFIG)).expect("utf-8");
    assert_eq!(text, "a = 1\ncoordinates = [48.5, 2.35]\nb = 2\n");
    assert_eq!(read_config(&OsFiles, t.path()).coordinates, Some([48.5, f64::from(2.35_f32)]));
}

// ---------------------------------------------------------------- opening

/// DEV-OPEN-004: a folder with neither plain files nor a board opens as an
/// empty local-only board and writes nothing but `.lock`; the first change
/// writes today's files.
#[test]
fn an_empty_folder_opens_empty_and_writes_nothing_dev_open_004() {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    let (d, report) = open_device(&data, berlin());
    assert_eq!(report.mode, Mode::LocalOnly);
    assert_eq!(d.mode(), Mode::LocalOnly);
    assert!(report.import.is_some());
    assert!(d.view().board().items.is_empty());
    assert_eq!(names(&data), vec![".lock"]);
    let s = d.submit(intent(r#"{"op":"quick_add","name":"first"}"#)).expect("quick_add");
    let id = s.reply.id.expect("an id");
    assert_eq!(id, (1 << 40) + 1, "device_no 1 mints 2^40 + n (§9.2)");
    let items: Value = serde_json::from_slice(&read(&data, ITEMS)).expect("JSON");
    assert_eq!(items[0]["id"], json!(id));
    assert_eq!(items[0]["planned_start"], Value::Null);
    assert_eq!(names(&data), vec![".lock", ITEMS]);
    assert!(d.shutdown().is_ok());
}

/// DEV-LOCAL-004, §9.2 step 2: an unreadable items file and notepad are
/// quarantined and the import runs again without them; an unreadable
/// `subscriptions.json` stays and freezes the subscriptions until the next
/// open: their intents are refused and the file is never written.
#[test]
fn unreadable_files_are_quarantined_or_frozen_dev_local_004() {
    let (_t, data) = copy_of("boards/small");
    std::fs::write(data.join(ITEMS), b"[{not json").expect("w");
    std::fs::write(data.join(NOTES), b"42").expect("w");
    std::fs::write(data.join(SUBSCRIPTIONS), b"{\"no\": 1}").expect("w");
    let (d, report) = open_device(&data, berlin());
    assert_eq!(report.mode, Mode::LocalOnly);
    let q: Vec<&OpenWarning> =
        report.warnings.iter().filter(|w| matches!(w, OpenWarning::Quarantined { .. })).collect();
    assert_eq!(q.len(), 2, "{:?}", report.warnings);
    assert!(report.warnings.contains(&OpenWarning::SubscriptionsFrozen));
    let n = names(&data);
    assert!(n.iter().any(|f| f.starts_with("read_at_startup.json.corrupt-")), "{n:?}");
    assert!(n.iter().any(|f| f.starts_with("notepad_text.json.corrupt-")), "{n:?}");
    assert!(!n.contains(&ITEMS.to_string()) && !n.contains(&NOTES.to_string()));
    assert_eq!(read(&data, SUBSCRIPTIONS), b"{\"no\": 1}");
    let v = d.view();
    assert!(v.board().items.is_empty());
    assert_eq!(v.board().notes, "");
    assert!(!v.board().archive.is_empty(), "the archive was kept");
    let e = d
        .submit(intent(r#"{"op":"add_subscription","name":"x","url":"https://example.invalid/x.ics"}"#))
        .err()
        .expect("refused");
    assert_eq!(e.code, "device/subscriptions_frozen");
    d.submit(intent(r#"{"op":"quick_add","name":"new"}"#)).expect("an item");
    assert_eq!(read(&data, SUBSCRIPTIONS), b"{\"no\": 1}", "never written while frozen");
    assert!(d.shutdown().is_ok());
}

/// DEV-LOCAL-004: any other import failure fails `open` with
/// `device/legacy_unreadable`, the failure's kind and ids, and writes
/// nothing.
#[test]
fn another_import_failure_is_legacy_unreadable_and_writes_nothing_dev_local_004() {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    std::fs::create_dir_all(&data).expect("mkdir");
    // 2^40 exactly: a low part of 0 is `id_range` (core.md §15.3 step 9.4).
    let items = r#"[{"id":1099511627776,"importance":null,"time_importance":null,"name":"x","created":"2026-10-01T08:00:00+02:00","deadline":null,"is_event":false}]"#;
    std::fs::write(data.join(ITEMS), items).expect("w");
    let before = names(&data);
    let e = Device::open(OpenOptions {
        data_dir: data.clone(),
        platform: Platform::Linux,
        key_store: Arc::new(NoKeys),
        zone: ZoneSource::Table(berlin()),
        trust: TrustRoots::Platform,
        build_id: "test".into(),
        default_device_name: "desk".into(),
        #[cfg(feature = "test-trust")]
        clock: None,
        #[cfg(feature = "test-trust")]
        files: None,
    })
    .err()
    .expect("refused");
    assert_eq!(e.code, "device/legacy_unreadable");
    assert_eq!(e.message.as_deref(), Some("id_range: 1099511627776"));
    let mut after = names(&data);
    after.retain(|n| n != ".lock");
    assert_eq!(after, before, "nothing written");
    assert_eq!(read(&data, ITEMS), items.as_bytes());
}

// ---------------------------------------------------------------- writing

/// A file layer that records each call's kind and file name and can fail
/// one name's renames.
struct Recorder {
    calls: Mutex<Vec<String>>,
    fail_rename_of: Option<&'static str>,
}

impl Recorder {
    fn new(fail_rename_of: Option<&'static str>) -> Arc<Recorder> {
        Arc::new(Recorder { calls: Mutex::new(Vec::new()), fail_rename_of })
    }
    fn note(&self, what: &str, p: &Path) {
        let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Ok(mut g) = self.calls.lock() {
            g.push(format!("{what} {n}"));
        }
    }
    fn take(&self) -> Vec<String> {
        self.calls.lock().map(|mut g| std::mem::take(&mut *g)).unwrap_or_default()
    }
}

impl FileLayer for Recorder {
    fn create_dir(&self, p: &Path) -> std::io::Result<()> {
        OsFiles.create_dir(p)
    }
    fn write_new(&self, p: &Path, b: &[u8]) -> std::io::Result<()> {
        self.note("write_new", p);
        OsFiles.write_new(p, b)
    }
    fn append(&self, p: &Path, b: &[u8]) -> std::io::Result<()> {
        self.note("append", p);
        OsFiles.append(p, b)
    }
    fn sync(&self, p: &Path) -> std::io::Result<()> {
        OsFiles.sync(p)
    }
    fn rename(&self, f: &Path, t: &Path) -> std::io::Result<()> {
        let to = t.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if self.fail_rename_of == Some(to.as_str()) {
            return Err(std::io::Error::other("refused"));
        }
        self.note("rename", t);
        OsFiles.rename(f, t)
    }
    fn remove(&self, p: &Path) -> std::io::Result<()> {
        OsFiles.remove(p)
    }
    fn truncate(&self, p: &Path, l: u64) -> std::io::Result<()> {
        OsFiles.truncate(p, l)
    }
    fn sync_dir(&self, d: &Path) -> std::io::Result<()> {
        OsFiles.sync_dir(d)
    }
    fn read(&self, p: &Path) -> std::io::Result<Vec<u8>> {
        OsFiles.read(p)
    }
    fn list(&self, d: &Path) -> std::io::Result<Vec<std::ffi::OsString>> {
        OsFiles.list(d)
    }
    fn exists(&self, p: &Path) -> bool {
        OsFiles.exists(p)
    }
}

fn local_on(data: &Path, files: Arc<Recorder>) -> LocalBoard {
    open(files, data, NOW_MS, &berlin(), "desk").expect("open").board
}

/// DEV-LOCAL-001: the plain files of each change set in §9.3's order, each
/// by today's procedure: a complete appends the row before the items are
/// rewritten; a restore rewrites the log whole before the items; notes,
/// subscriptions (with the overlay after them), the home place.
#[test]
fn the_change_set_is_written_in_todays_order_dev_local_001() {
    let (_t, data) = copy_of("boards/small");
    let rec = Recorder::new(None);
    let mut l = local_on(&data, rec.clone());
    let z = berlin();
    rec.take();
    l.submit(&intent(r#"{"op":"complete","id":1}"#), &z, NOW_MS).expect("complete");
    assert_eq!(rec.take(), ["append archived.jsonl", "write_new read_at_startup.json.tmp", "rename read_at_startup.json"]);
    let key = l.board.archive.iter().find(|r| r.id == 1).map(|r| r.archived_at).expect("row");
    let at = super::local_dt(key, &z).to_rfc3339();
    l.submit(&intent(&format!(r#"{{"op":"restore","id":1,"archived_at":"{at}"}}"#)), &z, NOW_MS).expect("restore");
    assert_eq!(
        rec.take(),
        [
            "write_new archived.jsonl.tmp",
            "rename archived.jsonl",
            "write_new read_at_startup.json.tmp",
            "rename read_at_startup.json"
        ]
    );
    l.submit(&intent(r#"{"op":"set_notes","text":"new\tnotes"}"#), &z, NOW_MS).expect("notes");
    assert_eq!(rec.take(), ["write_new notepad_text.json.tmp", "rename notepad_text.json"]);
    assert_eq!(read(&data, NOTES), b"\"new    notes\"");
    l.submit(&intent(r#"{"op":"remove_subscription","id":31}"#), &z, NOW_MS).expect("remove");
    assert_eq!(
        rec.take(),
        [
            "write_new subscriptions.json.tmp",
            "rename subscriptions.json",
            "write_new subscribed_cache.json.tmp",
            "rename subscribed_cache.json"
        ]
    );
    assert!(l.overlay.events.iter().all(|e| e.subscription != 31));
    let cache: Value = serde_json::from_slice(&read(&data, OVERLAY)).expect("JSON");
    assert!(cache["events"].as_array().expect("events").iter().all(|e| e["subscription"] != json!(31)));
    l.submit(&intent(r#"{"op":"set_home","lat":52.52,"lon":13.405}"#), &z, NOW_MS).expect("home");
    assert_eq!(rec.take(), ["write_new userconfig.toml.tmp", "rename userconfig.toml"]);
    let config = String::from_utf8(read(&data, CONFIG)).expect("UTF-8");
    assert!(config.contains("\ncoordinates = [52.52, 13.41]\n"), "{config}");
    assert!(config.starts_with("start_in_fullscreen = false\n"), "the other lines kept: {config}");
    assert_eq!(read_config(&OsFiles, &data).coordinates, Some([f64::from(52.52f32), f64::from(13.41f32)]));
    // A palette change writes nothing (§9.3 step 6).
    l.submit(&intent(r#"{"op":"set_palette","colors":[[1,2,3,4],[1,2,3,4],[1,2,3,4],[1,2,3,4],[1,2,3,4],[1,2,3,4]]}"#), &z, NOW_MS)
        .expect("palette");
    assert!(rec.take().is_empty());
    let e = l.submit(&Intent::SetPicture { picture: None }, &z, NOW_MS).expect_err("refused");
    assert_eq!(e.code, "device/needs_sync");
    assert_eq!(l.version(), 6, "local_seq raised once per applied command (DEV-LOCAL-002)");
}

/// DEV-LOCAL-005: a failed plain-file write leaves the board unchanged and
/// answers `device/write_failed`; the row appended before it stays and is a
/// row at the next open (§9.3).
#[test]
fn a_failed_write_leaves_the_board_unchanged_dev_local_005() {
    let (_t, data) = copy_of("boards/small");
    let rec = Recorder::new(Some(ITEMS));
    let mut l = local_on(&data, rec);
    let before = l.board.to_canonical_bytes();
    let e = l.submit(&intent(r#"{"op":"complete","id":2}"#), &berlin(), NOW_MS).expect_err("refused");
    assert_eq!(e.code, "device/write_failed");
    assert_eq!(l.board.to_canonical_bytes(), before);
    assert_eq!(l.version(), 0);
    let again = local_on(&data, Recorder::new(None));
    assert!(again.board.item(2).is_some(), "the items file was not replaced");
    assert!(again.board.archive.iter().any(|r| r.id == 2), "the appended row is read again");
}

/// DEV-LOCAL-003 through the facade, over a copy of `small`: intents of
/// each kind the desktop sends, then a reopen; the files on disk are what
/// the writers give for the board before the reopen, and the board read
/// again holds the same items, rows, notes, subscriptions and home place.
#[test]
fn a_local_board_round_trips_through_its_files_dev_local_003() {
    let (_t, data) = copy_of("boards/small");
    let (d, report) = open_device(&data, berlin());
    assert_eq!(report.import.as_ref().map(|r| r.items_task + r.items_event + r.items_routine), Some(22));
    for i in [
        r#"{"op":"add","name":"new task","deadline":"2026-10-28T09:00","importance":2}"#,
        r#"{"op":"create","kind":"event","name":"new event","day":"2026-10-21","start":840,"minutes":30}"#,
        r#"{"op":"create","kind":"task","name":"planned","day":"2026-10-22","start":600,"minutes":60}"#,
        r#"{"op":"complete","id":1}"#,
        r#"{"op":"delete","id":2}"#,
        r#"{"op":"forget","id":4}"#,
        r#"{"op":"set_notes","text":"round trip"}"#,
        r#"{"op":"set_home","lat":-41.25,"lon":-132.5}"#,
        r#"{"op":"add_subscription","name":"Round trip","url":"https://example.invalid/rt.ics"}"#,
    ] {
        d.submit(intent(i)).unwrap_or_else(|e| panic!("{i}: {e:?}"));
    }
    let v = d.view();
    let row = v.board().archive.iter().find(|r| r.id == 2).map(|r| r.archived_at).expect("row 2");
    let at = super::local_dt(row, &berlin()).to_rfc3339();
    d.submit(intent(&format!(r#"{{"op":"restore","id":2,"archived_at":"{at}"}}"#))).expect("restore");
    let v = d.view();
    assert_eq!(v.version(), 10);
    let z = berlin();
    let files_of = |b: &taskdeck_core::board::BoardData| {
        (items_bytes(b, &z).expect("i"), archive_bytes(b, &z).expect("a"), subscriptions_bytes(&b.subscriptions).expect("s"))
    };
    let written = files_of(v.board());
    assert_eq!(written.0, read(&data, ITEMS));
    assert_eq!(written.1, read(&data, ARCHIVE));
    assert_eq!(written.2, read(&data, SUBSCRIPTIONS));
    assert_eq!(read(&data, NOTES), b"\"round trip\"");
    assert!(d.shutdown().is_ok());
    let (d2, _) = open_device(&data, berlin());
    let w = d2.view();
    assert_eq!(files_of(w.board()), written);
    assert_eq!(w.board().notes, "round trip");
    assert_eq!(w.board().home, v.board().home);
    assert_eq!(w.version(), 0, "a fresh counter at each open");
    assert!(d2.shutdown().is_ok());
}

// ---------------------------------------------------------------- read queries

/// DEV-FACADE-004: each query of `Published` returns the core function's
/// result for the published board under the device's zone, for two zones.
#[test]
fn each_read_query_wraps_its_core_function_dev_facade_004() {
    use taskdeck_core::{planner, read, reminders, snapshot};
    for zone in [berlin(), new_york()] {
        let (_t, data) = copy_of("boards/small");
        let (d, _) = open_device(&data, zone.clone());
        let v = d.view();
        let b = v.board();
        let now = instant(NOW_MS);
        let day = date(2026, 10, 20);
        assert_eq!(v.zone().offset_at(now), zone.offset_at(now));
        assert_eq!(v.ranked_ids(now), read::ranked_ids(b, now, &zone));
        assert_eq!(v.shuffle_seed(now), read::shuffle_seed(now, &zone));
        for k in 0..10 {
            let day = day + chrono::Duration::days(k - 3);
            assert_eq!(v.behind_minutes(day, now), read::behind_minutes(b, day, now, &zone));
            assert_eq!(v.next_free_start(day), read::next_free_start(b, day, &zone));
            assert_eq!(format!("{:?}", v.reflow_inputs(day)), format!("{:?}", read::reflow_inputs(b, v.overlay(), day, &zone)));
            for item in &b.items {
                assert_eq!(v.placements_for(item.id, day), planner::placements_for(item, day, &zone));
            }
        }
        assert!(v.placements_for(999_999, day).is_empty());
        assert_eq!(v.archive_newest_first(), read::archive_newest_first(b).collect::<Vec<_>>());
        assert_eq!(v.archive_by_day(date(2026, 10, 1), 31), read::archive_by_day(b, date(2026, 10, 1), 31, &zone));
        let input = snapshot::SnapshotInput {
            board: b,
            overlay: v.overlay(),
            zone: &zone,
            now,
            from: day,
            days: 7,
            version: 0,
            ranked: None,
            look: None,
            dials: snapshot::Dials { blur: 11, light: 39 },
        };
        assert_eq!(v.answer_snapshot(day, 7, now), snapshot::answer_snapshot(&input));
        assert_eq!(
            serde_json::to_value(v.snapshot(day, 7, now, Some(vec![3, 1]))).expect("JSON"),
            serde_json::to_value(snapshot::snapshot(&snapshot::SnapshotInput { ranked: Some(vec![3, 1]), ..input })).expect("JSON")
        );
        let until = instant(NOW_MS + 7 * 86_400_000);
        let defaults = reminders::ReminderDefaults::default();
        assert_eq!(v.reminders(now, until), reminders::reminders(b, now, until, &defaults));
        assert!(!v.overlay().events.is_empty(), "today's cache read as the overlay (§9.2 step 3)");
        assert!(v.weather().is_none() && v.picture().is_none());
        assert!(v.pending_marks().is_empty() && v.notices().is_empty(), "empty in local-only mode");
        assert!(d.shutdown().is_ok());
    }
}

/// The snapshot JSON of the published local board equals the recorded
/// `phone::snapshot` of `small` under both zones, after the transformation
/// of `core.md` §18.5 (as `core`'s own snapshot test compares it).
#[test]
fn the_snapshot_equals_the_fixtures() {
    let mut compared = 0;
    for (dir, zone) in [("europe-berlin", berlin()), ("america-new-york", new_york())] {
        let (_t, data) = copy_of("boards/small");
        let (d, _) = open_device(&data, zone);
        let v = d.view();
        let snaps = fixtures().join("snapshots").join(dir).join("small");
        for e in std::fs::read_dir(&snaps).expect("snapshots") {
            let e = e.expect("entry");
            let name = e.file_name().to_string_lossy().into_owned();
            let (from, days, now) = request(&name);
            let recorded: Value = serde_json::from_slice(&std::fs::read(e.path()).expect("read")).expect("JSON");
            let expected = transform(recorded, v.board());
            assert_eq!(v.answer_snapshot(from, days, now), expected, "{dir}/{name}");
            compared += 1;
        }
        assert!(d.shutdown().is_ok());
    }
    assert_eq!(compared, 16);
}

fn request(name: &str) -> (NaiveDate, u32, Instant) {
    let stem = name.strip_suffix(".json").expect(".json");
    let (from, rest) = stem.split_once('_').expect("from");
    let (days, now) = rest.split_once("d_at-").expect("days");
    let from = NaiveDate::parse_from_str(from, "%Y-%m-%d").expect("from");
    let now = chrono::NaiveDateTime::parse_from_str(now, "%Y%m%dT%H%MZ").expect("now").and_utc();
    (from, days.parse().expect("days"), Instant::from_chrono(now).expect("now"))
}

/// `core.md` §18.5's changes to the recorded JSON: items by id, session
/// indices as sids, `archived_at` as the canonical instant, `notes_base`
/// and the imported palette.
fn transform(mut r: Value, board: &taskdeck_core::board::BoardData) -> Value {
    r["items"].as_array_mut().expect("items").sort_by_key(|v| v["id"].as_u64().expect("id"));
    let sid = |id: u64, index: &Value| -> Value {
        let i = usize::try_from(index.as_u64().expect("index")).expect("usize");
        Value::from(board.item(id).expect("item").blocks[i].sid)
    };
    for day in r["days"].as_array_mut().expect("days") {
        for entry in day["entries"].as_array_mut().expect("entries") {
            if !entry["session"].is_null() {
                let id = entry["id"].as_u64().expect("id");
                entry["session"] = sid(id, &entry["session"]);
            }
        }
    }
    for item in r["items"].as_array_mut().expect("items") {
        let id = item["id"].as_u64().expect("id");
        for s in item["sessions"].as_array_mut().expect("sessions") {
            s["index"] = sid(id, &s["index"]);
        }
    }
    for row in r["done"].as_array_mut().expect("done") {
        let at = chrono::DateTime::parse_from_rfc3339(row["archived_at"].as_str().expect("text")).expect("RFC 3339");
        row["archived_at"] = Value::String(Instant::from_chrono(at.to_utc()).expect("range").to_canonical());
    }
    r["notes_base"] = Value::from(0);
    r["palette"] = serde_json::to_value(board.palette).expect("JSON");
    r
}

// ---------------------------------------------------------------- the rest of the facade

/// `set_waker` (§17.3, DEV-NOTIFY-002): called on the sync thread after a
/// publish, with no lock held (it reads the view and the counters itself).
#[test]
fn the_waker_is_called_after_a_publish_dev_notify_002() {
    let t = tempfile::tempdir().expect("tmp");
    let (d, _) = open_device(&t.path().join("data"), berlin());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (d2, s2) = (d.clone(), seen.clone());
    d.set_waker(Arc::new(move || {
        // Both take the locks the publish held: a waker called under one
        // of them would deadlock here.
        let n = d2.view().board().items.len();
        let any = d2.changes().any;
        if let Ok(mut g) = s2.lock() {
            g.push((n, any, std::thread::current().name().map(str::to_string)));
        }
    }));
    d.submit(intent(r#"{"op":"quick_add","name":"wake"}"#)).expect("submit");
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while seen.lock().map_or(true, |g| g.is_empty()) && std::time::Instant::now() < end {
        std::thread::yield_now();
    }
    let g = seen.lock().expect("lock").clone();
    assert!(g.iter().any(|(n, _, t)| *n == 1 && t.as_deref() == Some("taskdeck-sync")), "{g:?}");
    assert!(d.shutdown().is_ok());
}

/// `submit_named` and `release_hold` in local-only mode (§17.4): nothing
/// to hold; `identities()` from the published view; the Android-only
/// settings calls on a desktop.
#[test]
fn naming_identities_and_platform_gates() {
    let t = tempfile::tempdir().expect("tmp");
    let (d, _) = open_device(&t.path().join("data"), berlin());
    let s = d.submit_named(intent(r#"{"op":"quick_add","name":"named later"}"#)).expect("named");
    assert!(s.reply.id.is_some());
    d.release_hold().expect("release");
    assert!(d.identities().is_empty());
    assert_eq!(d.weather_place(), (crate::WeatherSource::Home, None));
    let e = d.set_reminder_leads(taskdeck_core::reminders::ReminderDefaults::default()).expect_err("refused");
    assert_eq!(e.code, "device/not_on_this_platform");
    assert!(d.shutdown().is_ok());
}

/// §16, §17.12 on Android in local-only mode: `device.json` keeps the
/// weather place and the reminder leads (no `tokens`, `backup`, `minter`,
/// DEV-SET-001), the view shows them, and `reminders` uses the leads.
#[test]
fn local_settings_live_in_device_json_dev_set_001() {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    let (d, _) = open_device_on(&data, berlin(), Platform::Android { api: 34 });
    let home = taskdeck_core::board::Home { lat: 5_252, lon: 1_340 };
    let e = d.set_weather_place(crate::WeatherSource::Own, None).expect_err("refused");
    assert_eq!(e.code, "device/bad_place");
    d.set_weather_place(crate::WeatherSource::Own, Some(home)).expect("own");
    assert_eq!(d.weather_place(), (crate::WeatherSource::Own, Some(home)));
    let leads = taskdeck_core::reminders::ReminderDefaults { event_lead_minutes: 5, block_lead_minutes: 2000, due_lead_minutes: 0 };
    d.set_reminder_leads(leads).expect("leads");
    let j: Value = serde_json::from_slice(&read(&data, DEVICE_JSON)).expect("JSON");
    assert_eq!(
        j,
        json!({"device_name": "desk", "own_place": {"lat": 5252, "lon": 1340},
               "reminders": {"block": 1440, "due": 0, "event": 5}, "weather_source": "own"})
    );
    assert_eq!(d.view().leads.block_lead_minutes, 1440);
    assert!(d.shutdown().is_ok());
    let (d2, _) = open_device_on(&data, berlin(), Platform::Android { api: 34 });
    assert_eq!(d2.weather_place(), (crate::WeatherSource::Own, Some(home)));
    d2.set_weather_place(crate::WeatherSource::Home, Some(home)).expect("home");
    assert_eq!(d2.weather_place(), (crate::WeatherSource::Home, None));
    assert!(d2.shutdown().is_ok());
}

/// §14.3, §16, §17.12 in local-only mode: the dials are stored in
/// `device.json` and shown in the snapshot's `dials`, with no picture
/// (`None`); the own picture needs synced mode (before its bytes are
/// looked at) and Android; the leads read back through the facade and the
/// status (android s3-2).
#[test]
fn look_dials_and_own_picture_in_local_only_mode() {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    let (d, _) = open_device_on(&data, berlin(), Platform::Android { api: 34 });
    assert_eq!(d.set_look_dials(30, 250), Ok(None));
    let j: Value = serde_json::from_slice(&read(&data, DEVICE_JSON)).expect("JSON");
    assert_eq!(j["look"], json!({"blur": 30, "light": 100}));
    assert_eq!((d.view().dials.blur, d.view().dials.light), (30, 100));
    assert!(d.view().picture().is_none());
    assert_eq!(d.set_own_picture(Vec::new()).expect_err("local").code, "device/needs_sync");
    assert_eq!(d.clear_own_picture().expect_err("local").code, "device/needs_sync");
    assert!(matches!(d.status().picture, crate::PictureStatus::None));
    let leads = taskdeck_core::reminders::ReminderDefaults { event_lead_minutes: 15, block_lead_minutes: 5, due_lead_minutes: 60 };
    d.set_reminder_leads(leads).expect("leads");
    assert_eq!(d.reminder_leads(), leads);
    assert_eq!(d.status().reminder_leads, leads);
    assert!(d.shutdown().is_ok());
    let (desk, _) = open_device(&t.path().join("desk"), berlin());
    let e = desk.set_own_picture(vec![0xff, 0xd8, 0xff]).expect_err("desk");
    assert_eq!(e.code, "device/not_on_this_platform");
    assert_eq!(desk.set_look_dials(11, 39), Ok(None));
    assert!(desk.shutdown().is_ok());
}

/// `import_check` (§17.12, DEV-LOCK-004, DEV-CREATE-007): the report and
/// SHA-256 of the genesis bytes, the same at every run; a folder whose
/// `.lock` another handle holds is `device/folder_locked`; nothing written.
#[test]
fn import_check_reports_and_writes_nothing() {
    let (_t, data) = copy_of("boards/small");
    let before = names(&data);
    let a = crate::import_check(&data).expect("check");
    let b = crate::import_check(&data).expect("again");
    assert_eq!(a.genesis_sha256, b.genesis_sha256);
    assert_eq!(a.genesis_sha256.len(), 64);
    assert!(a.report.palette_set && a.report.home_set, "from the folder's own userconfig.toml");
    assert_eq!(names(&data), before, "nothing written");
    let (d, _) = open_device(&data, berlin());
    // Another process's lock is a held `.lock`; a second handle in this
    // process is refused the same way.
    assert_eq!(crate::import_check(&data).err().map(|e| e.code), Some("device/folder_locked"));
    assert!(d.shutdown().is_ok());
    let (_t2, bad) = copy_of("boards/unreadable");
    assert_eq!(crate::import_check(&bad).err().map(|e| e.code), Some("device/legacy_unreadable"));
}

/// §18.4: the plain files that hold data are set aside to `local-<stamp>/`
/// with the cache; a folder whose files hold nothing is left alone.
#[test]
fn a_join_sets_aside_the_plain_files_dev_pair_004() {
    let (_t, data) = copy_of("boards/small");
    let name = set_aside(&OsFiles, &data, NOW_MS, &berlin()).expect("moved").expect("a folder");
    assert_eq!(name, "local-20261020-101500");
    let left = names(&data);
    for f in [ITEMS, ARCHIVE, NOTES, SUBSCRIPTIONS, OVERLAY] {
        assert!(!left.contains(&f.to_string()), "{f} moved: {left:?}");
        assert!(data.join(&name).join(f).exists());
    }
    assert!(left.contains(&CONFIG.to_string()) && left.contains(&COLORSCHEMES.to_string()));
    let (_t2, empty) = copy_of("boards/empty");
    assert_eq!(set_aside(&OsFiles, &empty, NOW_MS, &berlin()).expect("ok"), None);
    assert!(holds_data(b"[{}]") && !holds_data(b" [] \n") && !holds_data(b"\"\"") && !holds_data(b""));
}

/// "Create board from this folder" (§18.2, DEV-CREATE-004): every plain
/// file moved, untouched, into `pre-sync-<stamp>/` (local time), and
/// `userconfig.toml` and `colorschemes.json` copied there and kept in place,
/// so an old build opening the folder finds it complete.
#[test]
fn a_create_from_this_folder_sets_the_plain_files_aside_dev_create_004() {
    let (_t, data) = copy_of("boards/small");
    let before: Vec<(String, Vec<u8>)> = names(&data)
        .into_iter()
        .filter(|n| data.join(n).is_file())
        .map(|n| (n.clone(), std::fs::read(data.join(&n)).expect("read")))
        .collect();
    let name = set_aside_pre_sync(&OsFiles, &data, NOW_MS, &berlin()).expect("moved");
    assert_eq!(name, "pre-sync-20261020-101500");
    let left = names(&data);
    for (f, bytes) in &before {
        assert_eq!(&std::fs::read(data.join(&name).join(f)).expect("set aside"), bytes, "{f} unchanged");
        let kept = f == CONFIG || f == COLORSCHEMES;
        assert_eq!(left.contains(f), kept, "{f}: {left:?}");
    }
    assert!(before.iter().any(|(f, _)| f == ITEMS), "the fixture has plain files");
}

// ---------------------------------------------------------------- the notes draft (local-only)

/// DEV-FACADE-005 in local-only mode: the draft is saved 30,000 ms after
/// its first unflushed change (typing makes one save), on
/// `flush_notes_draft`, and at `shutdown`, each through `notepad_text.json`.
#[cfg(feature = "test-trust")]
#[test]
fn the_local_draft_is_saved_on_its_schedule_dev_facade_005() {
    let t = tempfile::tempdir().expect("tmp");
    let data = t.path().join("data");
    let clock = Arc::new(FixedClock(Mutex::new((NOW_MS, 1))));
    let open = |clock: Arc<FixedClock>| {
        Device::open(OpenOptions {
            data_dir: data.clone(),
            platform: Platform::Linux,
            key_store: Arc::new(NoKeys),
            zone: ZoneSource::Table(berlin()),
            trust: TrustRoots::Platform,
            build_id: "test".into(),
            default_device_name: "desk".into(),
            clock: Some(clock),
            files: None,
        })
        .expect("open")
        .0
    };
    let d = open(clock.clone());
    d.set_notes_draft("one".into()).expect("draft");
    clock.advance(10_000);
    d.set_notes_draft("one two".into()).expect("draft");
    assert_eq!(d.notes_draft().map(|x| x.text), Some("one two".into()));
    clock.advance(19_000);
    let c = d.wait_for_change(d.changes().any, 50);
    let _ = c;
    assert!(!data.join(NOTES).exists(), "not before 30,000 ms");
    clock.advance(1_000);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !data.join(NOTES).exists() && std::time::Instant::now() < end {
        d.wait_for_change(d.changes().any, 20);
    }
    assert_eq!(read(&data, NOTES), b"\"one two\"");
    assert!(d.notes_draft().is_none(), "saved: the draft ends");
    assert_eq!(d.view().board().notes, "one two");
    // A long text is refused as the compile step refuses it.
    let e = d.set_notes_draft("x".repeat(20_001)).expect_err("refused");
    assert_eq!((e.code, e.status), ("core/notes_long", Some(400)));
    // flush_notes_draft saves at once; with nothing unflushed it is None.
    d.set_notes_draft("three".into()).expect("draft");
    assert!(d.flush_notes_draft().expect("flush").is_some());
    assert_eq!(read(&data, NOTES), b"\"three\"");
    assert!(d.flush_notes_draft().expect("flush").is_none());
    assert!(d.notes_merge().is_none(), "no conflict in local-only mode");
    // shutdown saves an unflushed draft.
    d.set_notes_draft("four".into()).expect("draft");
    assert!(d.shutdown().is_ok());
    assert_eq!(read(&data, NOTES), b"\"four\"");
    // discard and resolve.
    let d = open(clock.clone());
    d.set_notes_draft("five".into()).expect("draft");
    d.discard_notes_draft().expect("discard");
    assert!(d.notes_draft().is_none());
    let s = d.resolve_notes("six".into()).expect("resolve");
    assert_eq!(s.view_version, 1);
    assert_eq!(read(&data, NOTES), b"\"six\"");
    assert!(d.notes_draft().is_none());
    assert!(d.shutdown().is_ok());
}

// ---------------------------------------------------------------- export (§18.7)

/// DEV-EXPORT-001: a board with items, archive rows, notes, subscriptions,
/// a palette and a home place, exported into a new folder, imports back
/// (`legacy::import`) to the same items, rows, notes, subscriptions,
/// palette and home place; a relative, non-empty or inside-the-data-folder
/// target is refused with `device/export_target` and nothing is written.
#[test]
fn export_legacy_writes_todays_files_that_import_back_dev_export_001() {
    let (t, data) = copy_of("boards/small");
    let (d, _) = open_device(&data, berlin());
    let palette = [[10, 20, 30, 255], [40, 50, 60, 255], [70, 80, 90, 255], [1, 2, 3, 4], [5, 6, 7, 8], [9, 9, 9, 9]];
    for i in [
        r#"{"op":"add","name":"exported task","deadline":"2026-10-28T09:00","importance":2}"#,
        r#"{"op":"create","kind":"event","name":"exported event","day":"2026-10-21","start":840,"minutes":30}"#,
        r#"{"op":"complete","id":1}"#,
        r#"{"op":"set_notes","text":"exported notes"}"#,
        r#"{"op":"set_home","lat":52.52,"lon":13.4}"#,
        r#"{"op":"add_subscription","name":"Exported","url":"https://example.invalid/x.ics"}"#,
    ] {
        d.submit(intent(i)).unwrap_or_else(|e| panic!("{i}: {e:?}"));
    }
    d.submit(Intent::SetPalette { colors: palette }).expect("palette");
    let v = d.view();
    let b = v.board();
    assert!(!b.items.is_empty() && !b.archive.is_empty() && !b.subscriptions.is_empty());

    // Refused targets.
    let code = |p: &Path| d.export_legacy(p).map_err(|e| e.code);
    assert_eq!(code(Path::new("relative/out")), Err("device/export_target"));
    assert_eq!(code(&data.join("inside")), Err("device/export_target"));
    assert!(!data.join("inside").exists());
    let full = t.path().join("full");
    std::fs::create_dir(&full).expect("mkdir");
    std::fs::write(full.join("x"), b"x").expect("write");
    assert_eq!(code(&full), Err("device/export_target"));
    assert_eq!(names(&full), ["x"]);

    // A new folder, with a missing parent.
    let out = t.path().join("export").join("legacy");
    d.export_legacy(&out).expect("export");
    assert_eq!(
        names(&out),
        ["archived.jsonl", "colorschemes.json", "notepad_text.json", "read_at_startup.json", "subscriptions.json", "userconfig.toml"]
    );
    let folder = read_folder(&OsFiles, &out).expect("read");
    let (back, report) = import(&folder);
    let back = back.unwrap_or_else(|| panic!("{:?}", report.failure));
    let z = berlin();
    assert_eq!(items_bytes(&back, &z).expect("i"), items_bytes(b, &z).expect("i"), "the same items");
    assert_eq!(archive_bytes(&back, &z).expect("a"), archive_bytes(b, &z).expect("a"), "the same rows");
    assert_eq!(back.notes, "exported notes");
    assert_eq!(back.subscriptions, b.subscriptions);
    assert_eq!(back.palette, palette);
    assert_eq!(back.home, b.home);
    assert!(report.palette_set && report.home_set);

    // An empty existing folder is accepted; six zero colours give `{}`.
    d.submit(Intent::SetPalette { colors: [[0; 4]; 6] }).expect("palette");
    let empty = t.path().join("empty");
    std::fs::create_dir(&empty).expect("mkdir");
    d.export_legacy(&empty).expect("export");
    assert_eq!(read(&empty, COLORSCHEMES), b"{}");
    let config = String::from_utf8(read(&empty, CONFIG)).expect("utf-8");
    assert_eq!(config, "coordinates = [52.52, 13.4]\nselected_colorscheme_id = 0\n");
    let (back, _) = import(&read_folder(&OsFiles, &empty).expect("read"));
    assert_eq!(back.expect("imports").palette, [[0; 4]; 6]);
    assert!(d.shutdown().is_ok());
}

/// `store::write_legacy_files` (§25; the recovery tool's writer, §15.8
/// step 3): a board written into a new folder (with a missing parent) is
/// the six files of `export_legacy`, which import back to the same items,
/// rows, notes, subscriptions, palette and home place and pass
/// `import_check`; a non-empty folder is refused with `device/export_target`
/// and left as it was; an empty one is accepted.
#[test]
fn write_legacy_files_writes_a_local_only_folder_that_imports_back() {
    let (t, data) = copy_of("boards/small");
    let (back, report) = import(&read_folder(&OsFiles, &data).expect("read"));
    let board = back.unwrap_or_else(|| panic!("{:?}", report.failure));
    assert!(!board.items.is_empty() && !board.archive.is_empty());
    let z = berlin();

    let out = t.path().join("restored").join("folder");
    crate::store::write_legacy_files(&out, &board, &z).expect("written");
    assert_eq!(
        names(&out),
        ["archived.jsonl", "colorschemes.json", "notepad_text.json", "read_at_startup.json", "subscriptions.json", "userconfig.toml"]
    );
    let (again, _) = import(&read_folder(&OsFiles, &out).expect("read"));
    let again = again.expect("imports");
    assert_eq!(items_bytes(&again, &z).expect("i"), items_bytes(&board, &z).expect("i"), "the same items");
    assert_eq!(archive_bytes(&again, &z).expect("a"), archive_bytes(&board, &z).expect("a"), "the same rows");
    assert_eq!(again.notes, board.notes);
    assert_eq!(again.subscriptions, board.subscriptions);
    assert_eq!(again.palette, board.palette);
    assert_eq!(again.home, board.home);
    let check = crate::import_check(&out).expect("import_check");
    assert_eq!(check.report.archive_rows, report.archive_rows);

    // A folder with a file in it is refused and left alone.
    let full = t.path().join("full");
    std::fs::create_dir(&full).expect("mkdir");
    std::fs::write(full.join("x"), b"x").expect("write");
    let code = crate::store::write_legacy_files(&full, &board, &z).map_err(|e| e.code);
    assert_eq!(code, Err("device/export_target"));
    assert_eq!(names(&full), ["x"]);

    // An empty one is accepted.
    let empty = t.path().join("empty");
    std::fs::create_dir(&empty).expect("mkdir");
    crate::store::write_legacy_files(&empty, &board, &z).expect("written");
    assert_eq!(names(&empty).len(), 6);
}

/// fit f6-9 (§18.1, §18.2): a "Create board from this folder" holds local
/// submits from its import until the flow ends (tests/e2e/genesis.rs drives
/// the flow against a relay); a flow that fails after its import (here: no
/// relay answers the door) lifts the hold at once, so the folder is never
/// left refusing edits.
#[test]
fn a_create_from_this_folder_that_fails_lifts_its_hold() {
    let (_t, data) = copy_of("legacy-main/small");
    let (d, _) = open_device(&data, berlin());
    let palette = Intent::SetPalette { colors: [[0; 4]; 6] };
    let r = d.begin_create(crate::CreateRequest {
        relay_host: "https://relay.invalid".into(),
        create_secret: zeroize::Zeroizing::new("ab".repeat(32)),
        source: crate::CreateSource::ThisFolder,
        device_name: "desk".into(),
    });
    assert!(r.is_err(), "no relay answers");
    d.submit(palette).expect("a submit after the failed flow");
    d.shutdown().expect("shutdown");
}

/// A data folder inside a cloud-synced folder (device.md §5.3) refuses a create at its
/// beginning (§18.1 step 1): before any request to the relay and before the recovery sheet,
/// so that nothing is printed for a board `persist` would refuse at the sheet's end.
#[test]
fn a_create_in_a_cloud_folder_is_refused_before_any_request() {
    let (t, data) = copy_of("legacy-main/small");
    let cloud = t.path().join("OneDrive").join("data");
    std::fs::create_dir_all(&cloud).expect("mkdir");
    for e in std::fs::read_dir(&data).expect("read") {
        let e = e.expect("entry");
        std::fs::copy(e.path(), cloud.join(e.file_name())).expect("copy");
    }
    let (d, _) = open_device(&cloud, berlin());
    for source in [crate::CreateSource::ThisFolder, crate::CreateSource::Empty] {
        let r = d.begin_create(crate::CreateRequest {
            relay_host: "https://relay.invalid".into(),
            create_secret: zeroize::Zeroizing::new("ab".repeat(32)),
            source,
            device_name: "desk".into(),
        });
        assert_eq!(r.err().map(|e| e.code), Some("device/cloud_folder"));
    }
    d.shutdown().expect("shutdown");
}

/// `abandon_create` (and `forget_identity`, by the same procedure) removes the identity's own
/// folder and nothing a link in it, or a link in its place, leads to.
/// spec: DEV-FACADE-013
#[cfg(unix)]
#[test]
fn an_identity_is_removed_never_through_a_link_dev_facade_013() {
    use std::os::unix::fs::symlink;
    let (t, data) = copy_of("legacy-main/small");
    let theirs = t.path().join("theirs");
    std::fs::create_dir_all(&theirs).expect("mkdir");
    std::fs::write(theirs.join("photo.jpg"), b"theirs").expect("writes");
    let (board, dev) = ([7; 16], [8; 16]);
    let dir = crate::store::identity_dir(&data, &board, &dev);
    std::fs::create_dir_all(dir.join("inner")).expect("mkdir");
    std::fs::write(dir.join("inner").join("a"), b"ours").expect("writes");
    symlink(&theirs, dir.join("link")).expect("a link");
    symlink(theirs.join("photo.jpg"), dir.join("file-link")).expect("a link");
    crate::store::write_pending(&OsFiles, &data, &board, &dev).expect("pending.tds");
    let (d, _) = open_device(&data, berlin());
    d.abandon_create().expect("abandoned");
    assert!(!dir.exists() && !d.create_pending());
    assert_eq!(read(&theirs, "photo.jpg"), b"theirs");
    // The folder itself a link: not one the app made, so nothing of it is touched.
    symlink(&theirs, &dir).expect("a link");
    crate::store::write_pending(&OsFiles, &data, &board, &dev).expect("pending.tds");
    assert_eq!(d.abandon_create().err().map(|e| e.code), Some("device/write_failed"));
    assert_eq!(names(&theirs), ["photo.jpg"]);
    d.shutdown().expect("shutdown");
}

/// A create that failed after §18.1 step 7 leaves `pending.tds` (here written
/// as such a run leaves it). From the next `open` on, `create_pending()` says
/// so and `begin_create` is refused with `device/create_pending` before any
/// request, so that a second Create never prints another sheet;
/// `abandon_create` removes it, and a create can begin again (here it then
/// fails at the door: no relay answers).
#[test]
fn a_pending_create_refuses_a_new_create_until_it_is_abandoned() {
    let (_t, data) = copy_of("legacy-main/small");
    std::fs::create_dir_all(data.join("sync")).expect("mkdir");
    crate::store::write_pending(&OsFiles, &data, &[7; 16], &[8; 16]).expect("pending.tds");
    let (d, report) = open_device(&data, berlin());
    assert!(report.warnings.contains(&OpenWarning::PendingCreate));
    assert_eq!(d.mode(), Mode::LocalOnly);
    assert!(d.create_pending());
    let request = |source| crate::CreateRequest {
        relay_host: "https://relay.invalid".into(),
        create_secret: zeroize::Zeroizing::new("ab".repeat(32)),
        source,
        device_name: "desk".into(),
    };
    for source in [crate::CreateSource::ThisFolder, crate::CreateSource::Empty] {
        assert_eq!(d.begin_create(request(source)).err().map(|e| e.code), Some("device/create_pending"));
    }
    let palette = Intent::SetPalette { colors: [[0; 4]; 6] };
    assert_eq!(d.submit(palette.clone()).err().map(|e| e.code), Some("device/create_in_progress"));
    d.abandon_create().expect("abandoned");
    assert!(!d.create_pending());
    assert!(!data.join("sync").join("pending.tds").exists());
    let code = d.begin_create(request(crate::CreateSource::ThisFolder)).err().map(|e| e.code);
    assert_ne!(code, Some("device/create_pending"), "a create begins again");
    assert!(code.is_some(), "no relay answers the door");
    d.submit(palette).expect("a submit after the abandon");
    d.shutdown().expect("shutdown");
}

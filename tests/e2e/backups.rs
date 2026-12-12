//! Backups from any awake desktop (device.md §15.1 to §15.7, plan §6.7
//! task 11) end to end against the standby: a desktop-platform devicectl
//! writes nightly files and segments to a folder and an offline destination,
//! each file passes `taskdeck-recover verify` (which reads it with the
//! recovery sheet, after `verify_backup_file`'s checks), the retention keeps
//! exactly §15.6's set over a run of days, files that are not this writer's
//! are never touched, a paired second desktop pins the fingerprint and
//! writes its own files with its own tag, and the restore drill: the
//! newest nightly file and the segments restored by `taskdeck-recover` into
//! a new folder, which `import-check` opens, with the writing device's
//! state hash.
//!
//! The standby's clock moves with the devices' (`wire::drive`, `align`):
//! the engine's clock guard never trips and the relay's days pass as theirs.

use crate::first_sync::{head, synced, text};
use crate::harness::{Ctl, Sheet, Source, Standby, import_check, recover};
use crate::operations::pair;
use crate::wire::{align, caught_up, drive, try_drive};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DAY: u64 = 86_400_000;

/// Creates a board on `standby` and returns the recovery sheet.
pub(crate) fn create(dev: &mut Ctl, standby: &Standby, name: &str) -> Sheet {
    dev.create(standby.url(), standby.create_secret(), Source::Empty, name);
    let sheet = dev.sheet();
    dev.confirm_sheet(&sheet.sheet);
    let address = dev.finish_create();
    assert_eq!(address, sheet.address);
    sheet
}

pub(crate) fn notes(i: usize) -> Value {
    json!({"op": "set_notes", "text": format!("note {i}")})
}

pub(crate) fn backup(dev: &mut Ctl) -> Value {
    dev.call_ok("backup_status", json!({}))
}

/// The writer tag of a device: the first 4 bytes of its `dev` in hex (§2).
pub(crate) fn tag_of(s: &Value) -> String {
    let dev = s["engine"]["devices"]
        .as_array()
        .and_then(|d| d.iter().find(|r| r["is_self"] == json!(true)))
        .and_then(|r| r["dev"].as_str())
        .expect("this device's row")
        .to_string();
    dev[..8].to_string()
}

fn names(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok()?.file_name().into_string().ok()).collect())
        .unwrap_or_default()
}

pub(crate) fn own(dir: &Path, tag: &str) -> BTreeSet<String> {
    names(dir).into_iter().filter(|n| n.starts_with("TaskDeck-") && n.ends_with(&format!("-{tag}.tdbk"))).collect()
}

pub(crate) fn nightly(set: &BTreeSet<String>) -> Vec<String> {
    set.iter().filter(|n| !n.contains("-seg-")).cloned().collect()
}

fn segments(set: &BTreeSet<String>) -> Vec<String> {
    set.iter().filter(|n| n.contains("-seg-")).cloned().collect()
}

/// `(date, seq)` of a nightly name `TaskDeck-<YYYYMMDD>-<seq>-<tag>.tdbk`.
pub(crate) fn nightly_key(n: &str) -> (String, u64) {
    let p: Vec<&str> = n.trim_end_matches(".tdbk").split('-').collect();
    (p[1].to_string(), p[2].parse().unwrap())
}

/// `(first, last)` of a segment name.
fn segment_key(n: &str) -> (u64, u64) {
    let p: Vec<&str> = n.trim_end_matches(".tdbk").split('-').collect();
    (p[3].parse().unwrap(), p[4].parse().unwrap())
}

/// Runs the backup schedule now and waits until `done` accepts the status.
/// Each round asks `backup_now` again: an evaluation that ran before the
/// device had synced again after a day's clock step writes nothing (§15.1).
/// The first round steps the clocks by 1,000 ms; the later ones by 600,000
/// ms, because a nightly file whose last one is yesterday's is due only from
/// 03:00 local time (§15.2), and the devices' manual clocks start at the
/// host's, so a day's step can end between midnight and 03:00, which 1,000
/// ms steps never leave (TT-SAL/taskdeck#86: twice at 01:27).
pub(crate) fn backup_until(standby: &mut Standby, devs: &mut [&mut Ctl], who: usize, what: &str, mut done: impl FnMut(&Value) -> bool) -> Value {
    let mut last = Value::Null;
    for step_ms in [1_000, 600_000, 600_000, 600_000, 600_000] {
        devs[who].call_ok("backup_now", json!({}));
        let met = try_drive(standby, devs, step_ms, Duration::from_secs(15), |_, s, _| {
            last = s[who]["backup"].clone();
            done(&last)
        });
        if met.is_ok() {
            return last;
        }
    }
    devs[who].call_ok("backup_now", json!({}));
    drive(standby, devs, 600_000, Duration::from_secs(15), what, |_, s, _| {
        last = s[who]["backup"].clone();
        done(&last)
    });
    last
}

/// `taskdeck-recover verify` of every file: each verified with the sheet.
fn verify(sheet: &Sheet, files: &[PathBuf]) {
    let mut args = vec!["verify".to_string(), "--address".into(), sheet.address.clone()];
    args.extend(files.iter().map(|f| f.to_string_lossy().into_owned()));
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = recover(&a, &sheet.sheet);
    assert!(r.ok, "taskdeck-recover verify: {}\n{}", r.stdout, r.stderr);
    assert_eq!(r.stdout.matches(": verified: ").count(), files.len(), "{}", r.stdout);
}

/// §15.1, §15.2, §15.3, §15.5, §15.6 with two desktops (DEV-BKP-001 to
/// DEV-BKP-008): nightly files and segments, verified; foreign files
/// untouched; retention over a run of days; an offline destination; a
/// paired desktop pins and writes its own; the restore drill.
#[test]
fn nightly_files_segments_retention_and_the_restore_drill() {
    // Built before any clock starts: the standby's clock runs on in real
    // time, the devices' manual ones do not (the engine's clock guard).
    crate::harness::recover_bin();
    let mut standby = Standby::start();
    start_at_utc(&mut standby, 22, 0);
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("cloud-folder");
    let usb = dir.path().join("usb-stick");
    std::fs::create_dir_all(&folder).unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    align(&mut standby, &mut [&mut desk]);
    let sheet = create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let tag = tag_of(&desk.status());

    // Without a destination: the fifth condition (DEV-BKP-001).
    let b = backup(&mut desk);
    assert_eq!(b["off_reason"], json!("device/backup_no_destination"), "{b}");
    assert_eq!(b["pin_needed"], Value::Null, "the creating desktop pinned its key (§18.1): {b}");

    // A destination inside the data folder, or relative, is refused.
    let inside = desk.options().data.clone();
    let e = desk.call_err("set_destinations", json!({"destinations": [{"path": inside, "kind": "folder", "label": "x"}]}));
    assert_eq!(e, "device/destination_invalid");
    let e = desk.call_err("set_destinations", json!({"destinations": [{"path": "relative/dir", "kind": "folder", "label": "x"}]}));
    assert_eq!(e, "device/destination_invalid");

    // Files that are not this writer's, which nothing may touch (DEV-BKP-008).
    let foreign = ["notes.txt", "TaskDeck-20200101-5-deadbeef.tdbk", "TaskDeck-202001-seg-2-64-deadbeef.tdbk"];
    for f in foreign {
        std::fs::write(folder.join(f), b"not mine").unwrap();
    }
    // The stick is plugged in while it is set (§15.6: a writable directory
    // when it is set), then taken out.
    std::fs::create_dir_all(&usb).unwrap();
    desk.call_ok(
        "set_destinations",
        json!({"destinations": [
            {"path": folder, "kind": "folder", "label": "Cloud"},
            {"path": usb, "kind": "offline", "label": "USB"},
        ]}),
    );
    let d = desk.call_ok("backup_destinations", json!({}));
    assert_eq!(d["destinations"].as_array().map(Vec::len), Some(2), "{d}");
    std::fs::remove_dir(&usb).unwrap();

    // The first nightly file: written, read back, verified (DEV-BKP-002, DEV-BKP-003).
    let b = backup_until(&mut standby, &mut [&mut desk], 0, "the first nightly file", |b| !b["last_nightly_day"].is_null());
    assert_eq!(b["off_reason"], Value::Null, "{b}");
    assert_eq!(b["alarms"], json!([]), "no alarm after a good write: {b}");
    let first = own(&folder, &tag);
    assert_eq!(nightly(&first).len(), 1, "one nightly file: {first:?}");
    assert!(!usb.exists(), "an absent offline destination is not created");
    assert!(names(&folder).iter().all(|n| !n.ends_with(".tmp")), "no temporary file left: {:?}", names(&folder));
    verify(&sheet, &[folder.join(&nightly(&first)[0])]);

    // Two bases (seq 64, and seq 128 seven days of log clock later): the
    // first segment (§15.2: from the oldest base to the newest).
    submit_settled(&mut standby, &mut desk, notes(0));
    for i in 1..70 {
        desk.submit(notes(i));
    }
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(120), "70 edits", |_, s, b| {
        synced(&s[0], None) && b[0].contains("note 69")
    });
    drive(&mut standby, &mut [&mut desk], 1_800_000, Duration::from_secs(120), "eight days", {
        let mut n = 0;
        move |_, s, _| {
            n += 1;
            n > 8 * 48 && synced(&s[0], None)
        }
    });
    submit_settled(&mut standby, &mut desk, notes(100));
    for i in 101..170 {
        desk.submit(notes(i));
    }
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(120), "70 more edits", |_, s, b| {
        synced(&s[0], None) && b[0].contains("note 169")
    });
    let bases = crate_file_seqs(&desk.options().data, "base-");
    eprintln!("desk bases {bases:?}, head {}", head(&desk.status()));
    assert!(bases.len() >= 2, "two bases: {bases:?}");
    let b = backup_until(&mut standby, &mut [&mut desk], 0, "the first segment", |b| !b["last_segment"].is_null());
    let segs = segments(&own(&folder, &tag));
    assert!(!segs.is_empty(), "a segment: {:?}", own(&folder, &tag));
    let (lo, hi) = segment_key(&segs[0]);
    assert_eq!(b["last_segment"]["seq"], json!(hi), "{b}");
    assert!(bases.contains(&hi), "it ends at a base: {segs:?} {bases:?}");
    assert!(lo >= 2 && lo == bases[0] + 1, "the first starts after the oldest base: {segs:?} {bases:?}");
    verify(&sheet, &segs.iter().map(|s| folder.join(s)).collect::<Vec<_>>());

    // The offline destination appears: it receives the earliest nightly
    // file of each month and every segment, copied from the folder.
    std::fs::create_dir_all(&usb).unwrap();
    pass_day(&mut standby, &mut [&mut desk]);
    backup_until(&mut standby, &mut [&mut desk], 0, "the offline copy", |_| {
        segments(&own(&usb, &tag)) == segments(&own(&folder, &tag))
    });
    let on_usb = own(&usb, &tag);
    assert_eq!(segments(&on_usb), segments(&own(&folder, &tag)), "every segment on the stick: {on_usb:?}");

    // A run of 45 days: one nightly file a day; the folder keeps exactly
    // §15.6's set (the newest 30, the earliest of each of 12 months, the
    // newest 13 segments), the stick deletes nothing (DEV-BKP-008).
    let mut written: BTreeSet<String> = nightly(&own(&folder, &tag)).into_iter().collect();
    for _ in 0..45 {
        let day = backup(&mut desk)["last_nightly_day"].clone();
        pass_day(&mut standby, &mut [&mut desk]);
        backup_until(&mut standby, &mut [&mut desk], 0, "the day's nightly file", |b| b["last_nightly_day"] != day);
        written.extend(nightly(&own(&folder, &tag)));
    }
    // The second segment needs a base 64 entries past the first one's end,
    // which only the days' beats make here, and a base made after a month's
    // segment waits for the next month's (§15.2). A run whose beats fell short
    // (TT-SAL/taskdeck#87: one entry short, at 191), or whose newest base came
    // after the month's segment, passes more days, at most 40, until the
    // newest base has its segment.
    for _ in 0..40 {
        let ends: Vec<u64> = segments(&own(&folder, &tag)).iter().map(|s| segment_key(s).1).collect();
        if ends.len() >= 2 && ends.iter().max().copied() == crate_file_seqs(&desk.options().data, "base-").last().copied() {
            break;
        }
        let day = backup(&mut desk)["last_nightly_day"].clone();
        pass_day(&mut standby, &mut [&mut desk]);
        backup_until(&mut standby, &mut [&mut desk], 0, "the day's nightly file", |b| b["last_nightly_day"] != day);
        written.extend(nightly(&own(&folder, &tag)));
    }
    let kept = own(&folder, &tag);
    // A UTC month later, the next segment from the previous one's last seq
    // to the newest base (§15.2, DEV-BKP-005): consecutive, each verified.
    let mut segs: Vec<(u64, u64)> = segments(&kept).iter().map(|s| segment_key(s)).collect();
    segs.sort_unstable();
    let bases = crate_file_seqs(&desk.options().data, "base-");
    eprintln!("desk bases {bases:?}; segments {segs:?}");
    assert!(segs.len() >= 2, "a second segment after the month boundary: {segs:?}");
    assert!(segs.windows(2).all(|w| w[1].0 == w[0].1 + 1), "consecutive: {segs:?}");
    assert_eq!(segs.last().map(|s| s.1), bases.last().copied(), "to the newest base");
    verify(&sheet, &segments(&kept).iter().map(|s| folder.join(s)).collect::<Vec<_>>());
    let mut all: Vec<(String, u64, String)> = written.iter().map(|n| { let (d, s) = nightly_key(n); (d, s, n.clone()) }).collect();
    all.sort();
    let mut expect: BTreeSet<String> = all.iter().rev().take(30).map(|x| x.2.clone()).collect();
    let months: BTreeSet<String> = all.iter().map(|x| x.0[..6].to_string()).collect();
    for m in months.iter().rev().take(12) {
        expect.insert(all.iter().find(|x| x.0.starts_with(m.as_str())).unwrap().2.clone());
    }
    assert_eq!(nightly(&kept).into_iter().collect::<BTreeSet<_>>(), expect, "the folder keeps §15.6's nightly files");
    assert!(all.len() > 40, "a nightly file each day: {}", all.len());
    let usb_nightly: BTreeSet<String> = nightly(&own(&usb, &tag)).into_iter().collect();
    let firsts: BTreeSet<String> = months.iter().map(|m| all.iter().find(|x| x.0.starts_with(m.as_str())).unwrap().2.clone()).collect();
    assert!(firsts.iter().filter(|f| written.contains(*f)).all(|f| usb_nightly.contains(f) || !kept.contains(f)), "the stick holds the earliest of each month: {usb_nightly:?}");
    for f in foreign {
        assert_eq!(std::fs::read(folder.join(f)).unwrap(), b"not mine", "{f} untouched");
    }

    // A paired desktop: unpinned until its user confirms the fingerprint
    // on its own screen (§15.5, DEV-BKP-007); then its own files.
    let mut laptop = Ctl::start_in(dir.path(), "laptop");
    resettle(&mut standby, &mut [&mut desk]);
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    pair(&mut desk, &mut laptop, "laptop");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the laptop synced", |_, s, b| {
        synced(&s[1], None) && b[0] == b[1]
    });
    laptop.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Cloud"}]}));
    let lb = backup(&mut laptop);
    assert_eq!(lb["off_reason"], json!("device/backup_unpinned"), "{lb}");
    assert_eq!(lb["pin_needed"], json!(sheet.recovery_fp), "the fingerprint to compare: {lb}");
    assert_eq!(laptop.call_err("pin_fp", json!({"text": "0000-0000-0000-0000"})), "device/fingerprint_mismatch");
    // Typed as a person might: lowercase, spaces for hyphens (seal.md §5.2).
    laptop.call_ok("pin_fp", json!({"text": sheet.recovery_fp.to_lowercase().replace('-', " ")}));
    let ltag = tag_of(&laptop.status());
    assert_ne!(ltag, tag);
    let lb = backup_until(&mut standby, &mut [&mut desk, &mut laptop], 1, "the laptop's nightly file", |b| !b["last_nightly_day"].is_null());
    assert_eq!(lb["off_reason"], Value::Null, "{lb}");
    let lfiles = own(&folder, &ltag);
    assert_eq!(nightly(&lfiles).len(), 1, "{lfiles:?}");
    verify(&sheet, &[folder.join(&nightly(&lfiles)[0])]);
    assert_eq!(own(&folder, &tag), kept, "the laptop touched none of the desk's files");

    // The restore drill (§15.8 step 3 offline, plan §6.8): the desk's
    // newest nightly file and its segments into a new folder; import-check
    // opens it; the state hash is the desk's.
    //
    // The drill needs a nightly file at the desk's head. The day's file is
    // written at the first evaluation from 03:00 (§15.2), and each device's
    // beat, due 24 hours after its last (`engine.md` §23.1), moves the head
    // after it unless it comes first; a day's steps keep that order, so
    // retrying a day at a time failed every time once it was wrong (#96 and
    // #101, at the desk's beat at 22:31 and its file at 04:31). So the clocks
    // pass, with no destination, to noon of a day the desk has written no
    // file for; every device settles at the relay's head (each beat due by
    // then composed and read back); then the Cloud folder is given back (the
    // USB stick is gone), which evaluates the schedule, and the nightly file
    // is written at that head.
    desk.call_ok("set_destinations", json!({"destinations": []}));
    let last_day = backup(&mut desk)["last_nightly_day"].as_str().expect("a nightly file was written").to_string();
    let last_day = chrono::NaiveDate::parse_from_str(&last_day, "%Y-%m-%d").unwrap();
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    let now = desk.clock_advance(0);
    let noon = last_day.succ_opt().unwrap().and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp_millis();
    let span = u64::try_from(noon.max(now + 60_000) - now).unwrap();
    let steps = span.div_ceil(DAY / 4);
    let step = span.div_ceil(steps);
    let mut n = 0;
    drive(&mut standby, &mut [&mut desk, &mut laptop], step, Duration::from_secs(60), "noon of the next day", move |_, _, _| {
        n += 1;
        n > steps
    });
    let mut quiet = 0;
    drive(&mut standby, &mut [&mut desk, &mut laptop], 1_000, Duration::from_secs(60), "every device at the relay's head", |r, s, _| {
        quiet = if caught_up(r, s) { quiet + 1 } else { 0 };
        quiet > 3
    });
    desk.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Cloud"}]}));
    desk.call_ok("backup_now", json!({}));
    let at = head(&desk.status());
    let sd = drive(&mut standby, &mut [&mut desk, &mut laptop], 1_000, Duration::from_secs(60), "the desk's nightly file at its head", |_, s, _| {
        nightly(&own(&folder, &tag)).iter().any(|n| nightly_key(n).1 == head(&s[0]))
    });
    let h = head(&sd[0]);
    assert_eq!(h, at, "the head did not move while the file was written");
    let board = desk.board();
    let newest = nightly(&own(&folder, &tag)).into_iter().find(|n| nightly_key(n).1 == h).unwrap();
    let out = dir.path().join("restored");
    let mut args = vec!["restore".to_string(), "--address".into(), sheet.address.clone(), "--out".into(), out.to_string_lossy().into_owned()];
    args.push("--start".into());
    args.push(folder.join(&newest).to_string_lossy().into_owned());
    args.extend(segments(&own(&folder, &tag)).iter().map(|s| folder.join(s).to_string_lossy().into_owned()));
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = recover(&a, &sheet.sheet);
    assert!(r.ok, "restore: {}\n{}", r.stdout, r.stderr);
    assert!(r.stdout.contains(&format!("restored to seq {h} with state hash {}", board.state_hash)), "the desk's state hash: {}\n{}", r.stdout, board.state_hash);
    let c = import_check(&out);
    assert_eq!(c["ok"], json!(true), "{c}");
    // The legacy files hold the board's content, not its revisions (the
    // notes' `notes_rev`): the folder imports to the desk's notes and items.
    let desk_board: Value = serde_json::from_str(&text(&board.canonical)).unwrap();
    let notes = desk_board["notes"].as_str().unwrap_or("");
    assert_eq!(c["notes_scalars"], json!(notes.chars().count()), "the notes: {c}\n{desk_board}");
    let items = desk_board["items"].as_array().map_or(0, Vec::len);
    let imported = ["items_task", "items_event", "items_routine"].iter().map(|k| c[*k].as_u64().unwrap_or(0)).sum::<u64>();
    assert_eq!(imported as usize, items, "the items: {c}");

    // An older nightly file chained through the segments (§15.8: segments
    // after the start): restored to the last segment's seq.
    let oldest = nightly(&own(&folder, &tag)).into_iter().min_by_key(|n| nightly_key(n).1).unwrap();
    let segs = segments(&own(&folder, &tag));
    let last = segs.iter().map(|s| segment_key(s).1).max().unwrap();
    if nightly_key(&oldest).1 < last {
        let out2 = dir.path().join("restored-from-segments");
        let mut args = vec!["restore".to_string(), "--address".into(), sheet.address.clone(), "--out".into(), out2.to_string_lossy().into_owned()];
        args.push("--start".into());
        args.push(folder.join(&oldest).to_string_lossy().into_owned());
        args.extend(segs.iter().map(|s| folder.join(s).to_string_lossy().into_owned()));
        let a: Vec<&str> = args.iter().map(String::as_str).collect();
        let r = recover(&a, &sheet.sheet);
        assert!(r.ok, "restore through segments: {}\n{}", r.stdout, r.stderr);
        assert!(r.stdout.contains(&format!("restored to seq {last} ")), "{}", r.stdout);
        assert_eq!(import_check(&out2)["ok"], json!(true));
    }

    for d in [&mut desk, &mut laptop] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// The clocks aligned with the relay's, then a few short steps until each
/// device is synced again: its engine has measured the relay's time anew,
/// so that a skew measured in the middle of a long step (the relay's clock
/// moved, the device's not yet) no longer blocks composing (`engine.md`
/// §27.2).
pub(crate) fn resettle(standby: &mut Standby, devs: &mut [&mut Ctl]) {
    align(standby, devs);
    drive(standby, devs, 30_000, Duration::from_secs(60), "synced again", |_, s, _| s.iter().all(|x| synced(x, None)));
    drive(standby, devs, 30_000, Duration::from_secs(60), "a fresh measurement", {
        let mut n = 0;
        move |_, s, _| {
            n += 1;
            n > 3 && s.iter().all(|x| synced(x, None))
        }
    });
}

/// `submit` after [`resettle`]. Refused `engine/clock_unconfirmed` (the
/// standby's clock runs on in real time while the devices' manual clocks do
/// not, so after a long run of steps a measurement can still put the relay an
/// hour off: low finding b2-6, seen on TT-SAL/taskdeck#87), the clocks are
/// settled again and the submit repeated, at most five times; any other
/// refusal fails at once.
fn submit_settled(standby: &mut Standby, desk: &mut Ctl, intent: Value) {
    for _ in 0..5 {
        resettle(standby, &mut [&mut *desk]);
        let a = desk.call("submit", json!({"intent": intent.clone()}));
        if a["ok"] == json!(true) {
            return;
        }
        assert_eq!(a["error"], json!("engine/clock_unconfirmed"), "`submit` was refused: {a}");
    }
    resettle(standby, &mut [&mut *desk]);
    desk.submit(intent);
}

/// Moves the standby's clock, before any device starts, to the next `hh:mm`
/// UTC, the devices' zone (`CtlOptions::zone`): the nightly file is due from
/// 03:00 local time and every beat 24 hours after the last, so the hour a run
/// starts at decides which comes first in a day, and a test that started
/// from the host's clock passed or failed by the hour CI ran it.
fn start_at_utc(standby: &mut Standby, hh: i64, mm: i64) {
    let day = DAY as i64;
    let now = standby.now_ms();
    let mut ahead = ((hh * 60 + mm) * 60_000 - now.rem_euclid(day)).rem_euclid(day);
    if ahead < 60_000 {
        ahead += day;
    }
    standby.advance_clock(ahead);
}

/// One day of clock for the relay and the devices, in steps of six hours.
fn pass_day(standby: &mut Standby, devs: &mut [&mut Ctl]) {
    align(standby, devs);
    let mut n = 0;
    drive(standby, devs, DAY / 4, Duration::from_secs(60), "a day", move |_, _, _| {
        n += 1;
        n > 4
    });
}

/// The seqs of the files `<prefix><seq>.<ext>` in a device's identity directory.
fn crate_file_seqs(data: &Path, prefix: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut stack = vec![data.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Some(n) = p.file_name().and_then(|n| n.to_str())
                && let Some(rest) = n.strip_prefix(prefix)
                && let Some(seq) = rest.split('.').next().and_then(|s| s.parse().ok())
            {
                out.push(seq);
            }
        }
    }
    out.sort_unstable();
    out
}

/// The header's `written_ms` of a backup file (`seal.md` §21.2 bytes 95 to 103).
fn written_ms(path: &Path) -> i64 {
    let b = std::fs::read(path).unwrap();
    i64::from_be_bytes(b[95..103].try_into().unwrap())
}

/// S15's backups (§15.6, DEV-BKP-009, DEV-BKP-010): after a purge the
/// prompt shows, nothing is deleted until `delete_backups_before`, which
/// deletes only this writer's files older than the instant by their
/// header; a destination that fails raises `backup_failed` until the next
/// good write there.
#[test]
fn purge_prompt_delete_before_and_the_failure_alarm() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backups");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("TaskDeck-20200101-1-deadbeef.tdbk"), b"another writer's").unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    align(&mut standby, &mut [&mut desk]);
    create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let tag = tag_of(&desk.status());
    desk.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Disk"}]}));
    backup_until(&mut standby, &mut [&mut desk], 0, "a nightly file", |b| !b["last_nightly_day"].is_null());
    submit_settled(&mut standby, &mut desk, notes(0));
    for i in 1..150 {
        desk.submit(notes(i));
    }
    drive(&mut standby, &mut [&mut desk], 3_600_000, Duration::from_secs(120), "150 edits", |_, s, b| {
        synced(&s[0], None) && b[0].contains("note 149")
    });
    for _ in 0..3 {
        let day = backup(&mut desk)["last_nightly_day"].clone();
        pass_day(&mut standby, &mut [&mut desk]);
        backup_until(&mut standby, &mut [&mut desk], 0, "the day's nightly file", |b| b["last_nightly_day"] != day);
    }
    let before = own(&folder, &tag);
    assert!(nightly(&before).len() >= 3, "{before:?}");

    // The purge (engine.md §28.2): the prompt, and nothing deleted.
    let preview = desk.call_ok("purge_preview", json!({}));
    assert!(preview["reach_seq"].as_u64() > Some(2), "{preview}");
    let ticket = desk.call_ok("purge", json!({}))["ticket"].as_u64().expect("a ticket");
    let s = drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(120), "the purge", |_, s, _| {
        !s[0]["backup"]["purge_before_ms"].is_null()
    });
    let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 100}));
    assert_ne!(w["ok"], json!(false), "{w}");
    let before_ms = s[0]["backup"]["purge_before_ms"].as_i64().unwrap();
    assert_eq!(own(&folder, &tag), before, "nothing deleted before the call (SYNC.md §4.7)");
    let older: BTreeSet<String> = before.iter().filter(|n| written_ms(&folder.join(n)) < before_ms).cloned().collect();
    assert!(!older.is_empty(), "files older than the purge: {before:?} {before_ms}");
    let d = desk.call_ok("delete_backups_before", json!({"before_ms": before_ms}));
    assert_eq!(d["deleted"], json!(older.len()), "{d}");
    let after = own(&folder, &tag);
    assert!(after.iter().all(|n| written_ms(&folder.join(n)) >= before_ms), "{after:?}");
    assert_eq!(after.len() + older.len(), before.len());
    assert_eq!(std::fs::read(folder.join("TaskDeck-20200101-1-deadbeef.tdbk")).unwrap(), b"another writer's");
    assert_eq!(backup(&mut desk)["purge_before_ms"], Value::Null, "the prompt is gone");

    // A destination that fails: `backup_failed` until the next good write (DEV-BKP-010).
    let aside = dir.path().join("backups-aside");
    std::fs::rename(&folder, &aside).unwrap();
    let day = backup(&mut desk)["last_nightly_day"].clone();
    pass_day(&mut standby, &mut [&mut desk]);
    let b = backup_until(&mut standby, &mut [&mut desk], 0, "the failure", |b| b["alarms"].as_array().is_some_and(|a| a.contains(&json!("device/backup_failed"))));
    assert_eq!(b["last_nightly_day"], day, "no good file: the day stays");
    assert_eq!(b["destinations"][0]["last_error"], json!("device/destination_invalid"), "{b}");
    std::fs::rename(&aside, &folder).unwrap();
    let b = backup_until(&mut standby, &mut [&mut desk], 0, "the next good write", |b| b["last_nightly_day"] != day);
    assert_eq!(b["alarms"], json!([]), "cleared by the good write: {b}");
    assert_eq!(b["destinations"][0]["last_error"], Value::Null);
    assert_eq!(desk.shutdown(), 0);
}

//! Unit tests of the backups' conditions, schedule, record and checked
//! write (device.md §15.1, §15.2, §15.3.2, §15.5, §15.6, §16).

use super::*;
use chrono::NaiveDate;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn at(d: NaiveDate, h: u32) -> NaiveDateTime {
    d.and_hms_opt(h, 0, 0).unwrap()
}

const FP: &str = "ABCD-EFGH-JKMN-PQRS";

fn pinned_record() -> Record {
    Record {
        destinations: vec![Destination { path: "/b".into(), kind: DestinationKind::Folder, label: "b".into() }],
        pinned_fp: Some(FP.into()),
        pinned_pk: Some(RecoveryPublic { sign_pk: [1; 32], hpke_pk: [2; 32] }),
        ..Record::default()
    }
}

fn all_hold(r: &Record) -> Conditions<'_> {
    Conditions { desktop_synced: true, current: true, history_complete: true, current_fp: Some(FP), record: r, token: true }
}

/// DEV-BKP-001: the first failing condition of §15.1, in their order.
#[test]
fn the_first_failing_condition_dev_bkp_001() {
    let r = pinned_record();
    assert_eq!(off_reason(&all_hold(&r)), None);
    let mut c = all_hold(&r);
    c.token = false;
    assert_eq!(off_reason(&c), Some(NO_TOKEN));
    // Each condition with every later one failing too: the first wins.
    let empty = Record { destinations: Vec::new(), ..pinned_record() };
    let mut c = all_hold(&empty);
    c.token = false;
    assert_eq!(off_reason(&c), Some(NO_DESTINATION));
    c.current_fp = Some("ZZZZ-ZZZZ-ZZZZ-ZZZZ");
    assert_eq!(off_reason(&c), Some(UNPINNED));
    c.history_complete = false;
    assert_eq!(off_reason(&c), Some(HISTORY_INCOMPLETE));
    c.current = false;
    assert_eq!(off_reason(&c), Some(STOPPED));
    c.desktop_synced = false;
    assert_eq!(off_reason(&c), Some(NOT_DESKTOP));
}

/// §15.5, DEV-BKP-007: pinned only while the pinned fingerprint is the
/// membership's current one and no change waits to be pinned.
#[test]
fn pinning_follows_the_recovery_key_dev_bkp_007() {
    let r = pinned_record();
    assert!(pinned(&r, Some(FP)));
    assert!(!pinned(&r, Some("ZZZZ-ZZZZ-ZZZZ-ZZZZ")), "a changed recovery key");
    assert!(!pinned(&r, None));
    let waiting = Record { pin_needed: Some("ZZZZ-ZZZZ-ZZZZ-ZZZZ".into()), ..pinned_record() };
    assert!(!pinned(&waiting, Some(FP)), "Notify(RecoveryKeyChanged) stops backups until the new pin");
    let none = Record { pinned_fp: None, ..pinned_record() };
    assert!(!pinned(&none, Some(FP)), "a paired desktop pins first");
    let no_key = Record { pinned_pk: None, ..pinned_record() };
    assert!(!pinned(&no_key, Some(FP)));
}

/// §15.5: the typed fingerprint normalised as `seal.md` §5.2.
#[test]
fn a_typed_fingerprint_is_normalised() {
    let fp = taskdeck_seal::key_fingerprint(&[7; 32], &[9; 32]);
    assert!(fingerprint_matches(&fp, &fp));
    assert!(fingerprint_matches(&fp.to_lowercase().replace('-', " "), &fp));
    let mut other = fp.clone().into_bytes();
    other[0] = if other[0] == b'A' { b'B' } else { b'A' };
    assert!(!fingerprint_matches(std::str::from_utf8(&other).unwrap(), &fp));
    assert!(!fingerprint_matches("not base32 U", &fp));
    assert!(!fingerprint_matches("", &fp));
}

/// DEV-BKP-002, §15.2: nightly is due when the last nightly day is before
/// today and the local time is 03:00 or later, or the last day is before
/// yesterday (after being off).
#[test]
fn nightly_schedule_dev_bkp_002() {
    let today = day(2026, 11, 30);
    assert!(nightly_due(None, at(today, 0)), "never written: at once");
    assert!(!nightly_due(Some(today), at(today, 23)), "once a day");
    assert!(!nightly_due(Some(day(2026, 11, 29)), at(today, 2)), "yesterday's, before 03:00: not yet");
    assert!(nightly_due(Some(day(2026, 11, 29)), at(today, 3)), "yesterday's, at 03:00");
    assert!(nightly_due(Some(day(2026, 11, 28)), at(today, 0)), "off for a day: at the first chance");
    assert!(nightly_due(Some(day(2027, 6, 18)), at(today, 0)), "written while the clock ran ahead: due now (s3-2)");
    assert!(!nightly_due(Some(day(2026, 12, 1)), at(today, 12)), "a clock moved back writes no second file");
}

/// The local time of the schedule follows the zone (§15.2: local dates).
#[test]
fn local_time_follows_the_zone() {
    let z = taskdeck_core::time::FixedZone(3_600);
    // 2026-11-30T23:30:00Z is 00:30 on 1 December at UTC+1.
    let ms = 1_796_081_400_000;
    let (t, off) = local_time(&z, ms).unwrap();
    assert_eq!((t.date(), t.hour(), off), (day(2026, 12, 1), 0, 3_600));
    assert_eq!(utc_month(ms).as_deref(), Some("2026-11"), "the segment's month is UTC's");
}

/// DEV-BKP-002, §15.2: a segment may be due when the UTC month differs from
/// the last segment's and a base lies above its start.
#[test]
fn segment_schedule_dev_bkp_002() {
    assert_eq!(utc_month(1_796_005_924_713).as_deref(), Some("2026-11"));
    assert_eq!(utc_month(0).as_deref(), Some("1970-01"));
    assert!(!segment_may_be_due(None, "2026-11", &[]), "no base");
    assert!(!segment_may_be_due(None, "2026-11", &[64]), "one base: nothing below the newest");
    assert!(segment_may_be_due(None, "2026-11", &[1, 64]), "the first segment: from the oldest base");
    let last = ("2026-11".to_string(), 64);
    assert!(!segment_may_be_due(Some(&last), "2026-11", &[1, 64, 128]), "one per month");
    assert!(segment_may_be_due(Some(&last), "2026-12", &[1, 64, 128]), "the next month");
    assert!(!segment_may_be_due(Some(&last), "2026-12", &[1, 64]), "no base after the last segment");
}

/// §15.2: the evaluation 300,000 ms after `open`, then every 600,000 ms.
#[test]
fn evaluation_times_dev_bkp_002() {
    let mut b = Backups::default();
    b.start(5_000);
    assert_eq!(b.next_mono, Some(305_000));
    assert_eq!((FIRST_MS, EVERY_MS), (300_000, 600_000));
}

/// §16 `backup`: the record written into `device.tdk` and read back, with
/// its status entries aligned to the destinations by path.
#[test]
fn the_record_round_trips() {
    let mut r = pinned_record();
    r.destinations.push(Destination { path: "/usb".into(), kind: DestinationKind::Offline, label: "USB".into() });
    r.last_nightly_day = Some(day(2026, 11, 30));
    r.last_nightly_ms = Some(1_796_005_924_713);
    r.last_segment = Some(("2026-11".into(), 64));
    r.pin_needed = Some("ZZZZ-ZZZZ-ZZZZ-ZZZZ".into());
    r.purge_before_ms = Some(42);
    r.align_status();
    r.status[0].last_good_ms = Some(7);
    r.status[0].last_attempt_ms = Some(8);
    r.status[0].last_error = Some(FAILED);
    r.status[0].files = 3;
    r.status[0].bytes = 999;
    let mut s = DeviceSettings::new("desk");
    r.write(&mut s);
    let back = DeviceSettings::from_bytes(&s.to_bytes().unwrap()).unwrap();
    assert_eq!(Record::read(&back), r);
    // Destinations changed: the status of a remaining path is kept.
    let mut r2 = r.clone();
    r2.destinations.remove(0);
    r2.align_status();
    assert_eq!(r2.status.len(), 1);
    assert_eq!(r2.status[0].path, PathBuf::from("/usb"));
    // An empty record leaves no `backup` field.
    let mut s = DeviceSettings::new("desk");
    Record::default().write(&mut s);
    assert!(!s.other.contains_key("backup"));
}

/// §15.6 `set_backup_destinations`: absolute, outside the data folder, a
/// writable directory, at most 4, distinct.
#[test]
fn destinations_are_checked() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let a = dir.path().join("a");
    std::fs::create_dir_all(data.join("sync")).unwrap();
    std::fs::create_dir_all(&a).unwrap();
    let d = |p: &Path| Destination { path: p.to_path_buf(), kind: DestinationKind::Folder, label: "x".into() };
    assert!(check_destinations(&[d(&a)], &data).is_ok());
    assert!(check_destinations(&[], &data).is_ok());
    let invalid = |l: &[Destination]| check_destinations(l, &data).map_err(|e| e.code) == Err(DESTINATION_INVALID);
    assert!(invalid(&[d(Path::new("relative"))]));
    assert!(invalid(&[d(&data.join("sync"))]), "inside the data folder");
    assert!(invalid(&[d(&data)]));
    assert!(invalid(&[d(dir.path())]), "the data folder inside it");
    assert!(invalid(&[d(&dir.path().join("missing"))]));
    std::fs::write(dir.path().join("file"), b"x").unwrap();
    assert!(invalid(&[d(&dir.path().join("file"))]), "not a directory");
    assert!(invalid(&[d(&a), d(&a)]), "twice");
    assert!(invalid(&[Destination { label: String::new(), ..d(&a) }]), "an empty label");
    let many: Vec<Destination> = (0..5)
        .map(|i| {
            let p = dir.path().join(format!("m{i}"));
            std::fs::create_dir_all(&p).unwrap();
            d(&p)
        })
        .collect();
    assert!(invalid(&many), "five");
    assert!(check_destinations(&many[..4], &data).is_ok());
}

/// DEV-BKP-003, §15.3.2: a file that does not verify after it was written
/// is removed and the write is not good; no temporary file stays.
#[test]
fn a_file_that_does_not_verify_is_removed_dev_bkp_003() {
    let dir = tempfile::tempdir().unwrap();
    let r = write_checked(&crate::OsFiles, dir.path(), "TaskDeck-20261130-5-00000000.tdbk", b"not a backup", &[0; 32]);
    assert_eq!(r, Err(FAILED));
    let left: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert!(left.is_empty(), "nothing left: {left:?}");
}

/// DEV-BKP-009, §15.6: only this writer's files whose header `written_ms`
/// is below the instant; another writer's and other files untouched.
#[test]
fn delete_before_reads_the_header_dev_bkp_009() {
    let dir = tempfile::tempdir().unwrap();
    let header = |ms: i64| {
        let mut h = vec![0u8; 143];
        h[..4].copy_from_slice(b"TDBK");
        h[95..103].copy_from_slice(&ms.to_be_bytes());
        h
    };
    let dev = [0xab, 0xcd, 0xef, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let tag = names::writer_tag(&DevId(dev));
    // The date in a name is never used: only the header's `written_ms`.
    std::fs::write(dir.path().join(format!("TaskDeck-20300101-9-{tag}.tdbk")), header(100)).unwrap();
    std::fs::write(dir.path().join(format!("TaskDeck-20200101-8-{tag}.tdbk")), header(900)).unwrap();
    std::fs::write(dir.path().join(format!("TaskDeck-202001-seg-2-64-{tag}.tdbk")), header(50)).unwrap();
    std::fs::write(dir.path().join("TaskDeck-20200101-1-deadbeef.tdbk"), header(1)).unwrap();
    std::fs::write(dir.path().join("readme.txt"), b"x").unwrap();
    let job = DeleteJob {
        dev,
        before_ms: 500,
        destinations: vec![Destination { path: dir.path().to_path_buf(), kind: DestinationKind::Offline, label: "x".into() }],
        files: Arc::new(crate::OsFiles),
    };
    let Done::Delete { deleted, counts, .. } = run_delete(job) else { panic!("a delete") };
    assert_eq!(deleted, 2);
    assert_eq!(counts[0].0, 1, "one of this writer's files left");
    let mut left: Vec<String> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, vec!["TaskDeck-20200101-1-deadbeef.tdbk".to_string(), format!("TaskDeck-20200101-8-{tag}.tdbk"), "readme.txt".into()]);
}

// ------------------------------------------------------------ retention over verified files

/// A desktop of a new board that writes its nightly file for a day.
struct Writer {
    board: crate::adapt::seal_sealer::tests::Board,
    known: Known,
    empty: tempfile::TempDir,
}

impl Writer {
    fn new() -> Writer {
        Writer { board: crate::adapt::seal_sealer::tests::new_board(), known: Known::default(), empty: tempfile::tempdir().unwrap() }
    }

    fn tag(&self) -> String {
        names::writer_tag(&self.board.s.device_keys().unwrap().public().dev)
    }

    /// The nightly run of `date`, at noon.
    fn night(&self, date: NaiveDate, destinations: &[Destination]) -> WriteDone {
        let (b, keys) = (&self.board, self.board.s.device_keys().unwrap());
        let meta = BackupMeta {
            app: "test".into(),
            device_no: 1,
            home_gen: 1,
            kind: MetaKind::Nightly,
            log_floor: 1,
            relay_door: [0; 5],
            relay_host: "relay.example".into(),
            writer_name: "Desk".into(),
            written_ms: at(date, 12).and_utc().timestamp_millis() as u64,
            zone_offset_s: 0,
        };
        let nightly = NightlyIn {
            date,
            membership: b.m.bytes().to_vec(),
            board: b"the board".to_vec(),
            head: Head { seq: b.head().seq, chain: Chain(b.head().chain) },
            state_hash: [0; 32],
        };
        run_write(WriteJob {
            board: b.s.board_id(),
            dev: keys.public().dev.0,
            history: b.s.history(),
            roots: b.s.held_roots(),
            token: None,
            pinned: b.recovery.public(),
            meta,
            nightly: Some(nightly),
            segment: None,
            reader: StoreReader::of_empty(self.empty.path()),
            destinations: destinations.to_vec(),
            files: Arc::new(crate::OsFiles),
            cancel: Arc::new(AtomicBool::new(false)),
            known: self.known.clone(),
            keys,
        })
    }

    fn name(&self, date: NaiveDate) -> String {
        format!("TaskDeck-{}-1-{}.tdbk", date.format("%Y%m%d"), self.tag())
    }
}

fn folder(path: &Path, kind: DestinationKind) -> Destination {
    Destination { path: path.to_path_buf(), kind, label: "x".into() }
}

fn nights(from: NaiveDate, n: usize) -> Vec<NaiveDate> {
    from.iter_days().take(n).collect()
}

fn listed(dir: &Path) -> std::collections::BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

/// DEV-BKP-008, DEV-BKP-017: names in the folder that hold no file of this
/// device take no place in the retention and are not touched. Before, 30
/// names of a later date were "the newest 30", and the run deleted every real
/// backup, the one it had just written included.
/// spec: DEV-BKP-017
#[test]
fn names_that_hold_no_file_of_this_device_take_no_place_dev_bkp_017() {
    let (w, dir) = (Writer::new(), tempfile::tempdir().unwrap());
    let dest = [folder(dir.path(), DestinationKind::Folder)];
    let days = nights(day(2026, 11, 2), 5);
    for d in &days[..4] {
        assert_eq!(w.night(*d, &dest).dests[0].error, None);
    }
    let real = std::fs::read(dir.path().join(w.name(days[0]))).unwrap();
    let mut planted: Vec<String> = Vec::new();
    // No backup at all; and a real one, under the names of later days.
    for (i, d) in nights(day(2099, 1, 1), 40).into_iter().enumerate() {
        planted.push(w.name(d));
        std::fs::write(dir.path().join(w.name(d)), if i % 2 == 0 { b"junk".as_slice() } else { &real }).unwrap();
    }
    for last in 100..120 {
        planted.push(format!("TaskDeck-209901-seg-2-{last}-{}.tdbk", w.tag()));
        std::fs::write(dir.path().join(planted.last().unwrap()), &real).unwrap();
    }
    // One of another writer that names this device's tag: the key decides.
    let other = Writer::new();
    let theirs = tempfile::tempdir().unwrap();
    other.night(day(2099, 3, 1), &[folder(theirs.path(), DestinationKind::Folder)]);
    planted.push(w.name(day(2099, 3, 1)));
    std::fs::copy(theirs.path().join(other.name(day(2099, 3, 1))), dir.path().join(planted.last().unwrap())).unwrap();
    let done = w.night(days[4], &dest);
    assert_eq!((done.dests[0].error, done.nightly), (None, Some(days[4])));
    let left = listed(dir.path());
    for n in days.iter().map(|d| w.name(*d)).chain(planted) {
        assert!(left.contains(&n), "{n} stays");
    }
}

/// DEV-BKP-008: of the files this device did write, exactly the table's stay,
/// also beside such names and once the files are known; and the file of this
/// run stays when a clock that ran ahead left 30 later ones.
/// spec: DEV-BKP-008
#[test]
fn the_retention_still_deletes_this_devices_own_files_dev_bkp_008() {
    let (w, dir) = (Writer::new(), tempfile::tempdir().unwrap());
    let dest = [folder(dir.path(), DestinationKind::Folder)];
    let junk = w.name(day(2099, 1, 1));
    std::fs::write(dir.path().join(&junk), b"junk").unwrap();
    let days = nights(day(2026, 10, 20), 45);
    for d in &days {
        assert_eq!(w.night(*d, &dest).dests[0].error, None);
    }
    // The newest 30, and the first of October and of November.
    let mut kept: std::collections::BTreeSet<String> = days[15..].iter().map(|d| w.name(*d)).collect();
    kept.extend([junk, w.name(days[0]), w.name(day(2026, 11, 1))]);
    assert_eq!(listed(dir.path()), kept);
    // The clock was ahead all along; today it is right again.
    let today = day(2026, 11, 3);
    assert_eq!(w.night(today, &dest).dests[0].error, None);
    assert!(listed(dir.path()).contains(&w.name(today)), "tonight's file stays");
}

/// §15.6 `offline`: a name on the stick that holds no backup of this device
/// does not keep the month's backup off it.
/// spec: DEV-BKP-017
#[test]
fn a_name_on_the_stick_keeps_no_backup_off_it_dev_bkp_017() {
    let (w, dir, usb) = (Writer::new(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let planted = w.name(day(2026, 11, 1));
    std::fs::write(usb.path().join(&planted), b"junk").unwrap();
    let dest = [folder(dir.path(), DestinationKind::Folder), folder(usb.path(), DestinationKind::Offline)];
    let done = w.night(day(2026, 11, 5), &dest);
    assert_eq!(done.dests[1].error, None);
    assert_eq!(listed(usb.path()), [planted, w.name(day(2026, 11, 5))].into());
}

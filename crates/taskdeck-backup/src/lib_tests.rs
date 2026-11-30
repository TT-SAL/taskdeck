//! Unit tests of the names, the `meta`, retention and the segment plan
//! (device.md §15.2, §15.3, §15.3.1, §15.6).

use taskdeck_seal::DevId;

use crate::meta::{BackupMeta, MetaKind};
use crate::names::{BackupName, Date, Month, nightly_name, segment_name, writer_tag};
use crate::retention::{DestinationKind, delete_before, offline_receives, retention};

fn dev() -> DevId {
    let mut d = [0u8; 16];
    d[..4].copy_from_slice(&[0x0a, 0xb1, 0xff, 0x02]);
    DevId(d)
}

fn d(y: u16, m: u8, day: u8) -> Date {
    Date::new(y, m, day).expect("a date")
}

/// §15.3 names: written and parsed back; anything this writer would not
/// write is no backup name (DEV-BKP-002, DEV-BKP-008).
#[test]
fn names_are_written_and_parsed_dev_bkp_002() {
    assert_eq!(writer_tag(&dev()), "0ab1ff02");
    let n = nightly_name(d(2026, 3, 9), 4711, &dev());
    assert_eq!(n, "TaskDeck-20260309-4711-0ab1ff02.tdbk");
    let s = segment_name(Month::new(2026, 11).expect("month"), 65, 1024, &dev());
    assert_eq!(s, "TaskDeck-202611-seg-65-1024-0ab1ff02.tdbk");
    assert_eq!(
        BackupName::parse(&n),
        Some(BackupName::Nightly {
            date: d(2026, 3, 9),
            seq: 4711,
            tag: "0ab1ff02".into()
        })
    );
    assert_eq!(
        BackupName::parse(&s).map(|b| b.file_name()),
        Some(s.clone())
    );
    for bad in [
        "TaskDeck-20260230-1-0ab1ff02.tdbk",  // no such day
        "TaskDeck-20260309-01-0ab1ff02.tdbk", // leading zero
        "TaskDeck-20260309-1-0AB1FF02.tdbk",  // upper-case tag
        "TaskDeck-20260309-1-0ab1ff0.tdbk",   // short tag
        "TaskDeck-20260309-1-0ab1ff02.tdbk.tmp",
        ".TaskDeck-20260309-1-0ab1ff02.tdbk.tmp",
        "TaskDeck-202611-seg-0-3-0ab1ff02.tdbk", // first seq 0
        "TaskDeck-202611-seg-9-3-0ab1ff02.tdbk", // first above last
        "TaskDeck-202613-seg-1-3-0ab1ff02.tdbk", // month 13
        "TaskDeck-2026-11-04.tdbk",
        "notes.txt",
    ] {
        assert_eq!(BackupName::parse(bad), None, "{bad}");
    }
}

fn meta(kind: MetaKind) -> BackupMeta {
    BackupMeta {
        app: "taskdeck 1.2.3 (abc)".into(),
        device_no: 3,
        home_gen: 1,
        kind,
        log_floor: 1,
        relay_door: [1, 2, 3, 4, 0xab],
        relay_host: "relay.example.com".into(),
        writer_name: "Desk".into(),
        written_ms: 1_767_225_600_000,
        zone_offset_s: 3600,
    }
}

/// DEV-BKP-004: the `meta` is the canonical JSON of §15.3.1 (keys sorted,
/// no spaces), reads back, and a field outside its constraints is refused.
#[test]
fn meta_is_canonical_json_dev_bkp_004() {
    let m = meta(MetaKind::Nightly);
    let bytes = m.to_bytes().expect("encodes");
    assert_eq!(
        String::from_utf8(bytes.clone()).expect("utf-8"),
        r#"{"app":"taskdeck 1.2.3 (abc)","device_no":3,"home_gen":1,"kind":"nightly","log_floor":1,"relay_door":"01020304ab","relay_host":"relay.example.com","version":1,"writer_name":"Desk","written_ms":1767225600000,"zone_offset_s":3600}"#
    );
    assert_eq!(BackupMeta::from_bytes(&bytes).expect("reads"), m);
    let seg = meta(MetaKind::Segment);
    assert!(
        String::from_utf8(seg.to_bytes().expect("encodes"))
            .expect("utf-8")
            .contains(r#""kind":"segment""#)
    );
    type Change = Box<dyn Fn(&mut BackupMeta)>;
    let cases: Vec<Change> = vec![
        Box::new(|m| m.app = String::new()),
        Box::new(|m| m.app = "x".repeat(65)),
        Box::new(|m| m.device_no = 0),
        Box::new(|m| m.device_no = 8192),
        Box::new(|m| m.relay_host = "https://relay.example.com".into()),
        Box::new(|m| m.relay_host = "relay.example.com:443".into()),
        Box::new(|m| m.writer_name = "a\u{7}b".into()),
        Box::new(|m| m.written_ms = 1 << 53),
        Box::new(|m| m.zone_offset_s = 86_400),
    ];
    for (i, f) in cases.iter().enumerate() {
        let mut m = meta(MetaKind::Nightly);
        f(&mut m);
        assert_eq!(
            m.to_bytes().map_err(|e| e.code),
            Err("backup/meta"),
            "case {i}"
        );
    }
    for bad in [&b"{}"[..], b"not json", br#"{"app":"x","version":2}"#] {
        assert!(BackupMeta::from_bytes(bad).is_err());
    }
    // A non-canonical encoding of the same fields is refused.
    let spaced = String::from_utf8(bytes)
        .expect("utf-8")
        .replacen(":", ": ", 1);
    assert!(BackupMeta::from_bytes(spaced.as_bytes()).is_err());
}

fn nightly(date: Date, seq: u64, tag: &str) -> String {
    BackupName::Nightly {
        date,
        seq,
        tag: tag.into(),
    }
    .file_name()
}

fn segment(last: u64, tag: &str) -> String {
    BackupName::Segment {
        month: Month::new(2026, 1).expect("m"),
        first_seq: last.saturating_sub(9).max(1),
        last_seq: last,
        tag: tag.into(),
    }
    .file_name()
}

/// DEV-BKP-008: a folder keeps the newest 30 nightly files by date then
/// seq, the earliest nightly of each of the 12 most recent months, and the
/// newest 13 segments; deletes every other file of this writer; never names
/// another writer's file or any other file; an offline destination deletes
/// nothing.
#[test]
fn retention_keeps_exactly_the_table_dev_bkp_008() {
    let me = "0ab1ff02";
    let mut names = Vec::new();
    // Two files a day for 400 days from 2025-01-01, seqs rising.
    let mut seq = 100;
    let mut date = d(2025, 1, 1);
    let mut all_nightly = Vec::new();
    for _ in 0..400 {
        for _ in 0..2 {
            seq += 10;
            let n = nightly(date, seq, me);
            all_nightly.push((date, seq, n.clone()));
            names.push(n);
        }
        date = next_day(date);
    }
    for last in (10..=300).step_by(10) {
        names.push(segment(last, me));
    }
    let others = [
        "TaskDeck-20250101-5-ffffffff.tdbk".to_string(),
        "holiday.jpg".to_string(),
        ".TaskDeck-x.tmp".to_string(),
    ];
    names.extend(others.iter().cloned());
    let r = retention(DestinationKind::Folder, me, &names);
    for o in &others {
        assert!(
            !r.keep.contains(o) && !r.delete.contains(o),
            "{o} is never named"
        );
    }
    let mut want: Vec<String> = all_nightly
        .iter()
        .rev()
        .take(30)
        .map(|x| x.2.clone())
        .collect();
    let mut months: Vec<Month> = all_nightly.iter().map(|x| x.0.month()).collect();
    months.dedup();
    for m in months.iter().rev().take(12) {
        want.push(
            all_nightly
                .iter()
                .find(|x| x.0.month() == *m)
                .expect("one")
                .2
                .clone(),
        );
    }
    for last in (180..=300).step_by(10) {
        want.push(segment(last, me));
    }
    want.sort();
    want.dedup();
    let mut kept = r.keep.clone();
    kept.sort();
    assert_eq!(kept, want);
    assert_eq!(r.keep.len() + r.delete.len(), names.len() - others.len());
    // An offline destination deletes nothing.
    let off = retention(DestinationKind::Offline, me, &names);
    assert!(off.delete.is_empty());
    assert_eq!(off.keep.len(), names.len() - others.len());
}

fn next_day(x: Date) -> Date {
    Date::new(x.year, x.month, x.day + 1)
        .or_else(|| Date::new(x.year, x.month + 1, 1))
        .or_else(|| Date::new(x.year + 1, 1, 1))
        .expect("a next day")
}

/// §15.6: an offline destination receives every segment and the earliest
/// nightly file of each month.
#[test]
fn offline_receives_the_earliest_nightly_of_a_month_and_every_segment() {
    let me = "0ab1ff02";
    let present = vec![nightly(d(2026, 3, 2), 50, me), segment(40, me)];
    let p = |n: &str| BackupName::parse(n).expect("parses");
    assert!(
        !offline_receives(&p(&nightly(d(2026, 3, 9), 70, me)), &present),
        "a later nightly of the month"
    );
    assert!(
        offline_receives(&p(&nightly(d(2026, 3, 1), 40, me)), &present),
        "an earlier one"
    );
    assert!(
        offline_receives(&p(&nightly(d(2026, 4, 1), 90, me)), &present),
        "a new month"
    );
    assert!(offline_receives(&p(&segment(60, me)), &present));
    assert!(
        !offline_receives(&p(&segment(40, me)), &present),
        "already there"
    );
    let theirs = vec![nightly(d(2026, 4, 1), 80, "ffffffff")];
    assert!(
        offline_receives(&p(&nightly(d(2026, 4, 2), 90, me)), &theirs),
        "another writer's file does not count"
    );
}

/// DEV-BKP-009: `delete_backups_before` names this writer's files whose
/// header `written_ms` is below the instant, whatever their names' dates.
#[test]
fn delete_before_uses_the_header_written_ms_dev_bkp_009() {
    let me = "0ab1ff02";
    let files = vec![
        (nightly(d(2030, 1, 1), 5, me), 999), // a future date in the name, an old header
        (nightly(d(2020, 1, 1), 6, me), 1000), // an old date, a header at the instant
        (segment(40, me), 10),
        (nightly(d(2020, 1, 1), 7, "ffffffff"), 1),
        ("notes.txt".to_string(), 1),
    ];
    assert_eq!(
        delete_before(me, &files, 1000),
        vec![files[0].0.clone(), files[2].0.clone()]
    );
}

//! Security pass S3 (lose or corrupt the data): a desktop whose clock ran
//! ahead once writes a nightly file under the future date, and from then on
//! no nightly file is due (§15.2: `last_nightly_day` is not before today)
//! and `backup_stale` (DEV-BKP-010) stays silent, because the last nightly
//! instant lies in the future (`now - last_nightly_ms` is negative). The
//! board goes without a new backup until the wall clock catches up with the
//! wrong date, and the status shows nothing.
//!
//! Expected to FAIL on the branch it was written on (hard-s23).

use crate::backups::{backup, backup_until, create, nightly, own, tag_of};
use crate::first_sync::synced;
use crate::harness::{Ctl, Standby};
use crate::wire::{align, drive};
use serde_json::json;
use std::time::{Duration, Instant};

const DAY: u64 = 86_400_000;

#[test]
fn a_clock_ahead_once_stops_nightly_backups_without_an_alarm() {
    crate::harness::recover_bin();
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("cloud-folder");
    std::fs::create_dir_all(&folder).unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    align(&mut standby, &mut [&mut desk]);
    let _sheet = create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let tag = tag_of(&desk.status());
    desk.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Cloud"}]}));
    let b = backup_until(&mut standby, &mut [&mut desk], 0, "the first nightly file", |b| !b["last_nightly_day"].is_null());
    assert_eq!(b["alarms"], json!([]), "{b}");
    let real_day = b["last_nightly_day"].clone();

    // Offline, the desktop's clock runs 200 days ahead (a wrong RTC or zone
    // after a dual boot): one nightly file is written under that date.
    standby.stop();
    let honest = desk.clock_advance(0);
    desk.clock_advance(200 * DAY);
    desk.call_ok("backup_now", json!({}));
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let b = backup(&mut desk);
        if b["last_nightly_day"] != real_day {
            eprintln!("written while ahead: {b}");
            break;
        }
        assert!(Instant::now() < end, "no nightly file while the clock was ahead: {b}");
        desk.clock_advance(1_000);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(nightly(&own(&folder, &tag)).len(), 2, "{:?}", own(&folder, &tag));

    // The clock is put right and the user confirms it; the relay is back.
    desk.clock_set(honest + 60_000);
    let _ = desk.call("confirm_clock", json!({}));
    standby.restart();
    align(&mut standby, &mut [&mut desk]);

    // Five ordinary days with the desktop awake and in sync.
    let mut n = 0;
    drive(&mut standby, &mut [&mut desk], DAY / 4, Duration::from_secs(240), "five days", move |_, s, _| {
        n += 1;
        n > 20 && synced(&s[0], None)
    });
    desk.call_ok("backup_now", json!({}));
    drive(&mut standby, &mut [&mut desk], 1_000, Duration::from_secs(30), "an evaluation", {
        let mut n = 0;
        move |_, _, _| {
            n += 1;
            n > 20
        }
    });
    let b = backup(&mut desk);
    let files = nightly(&own(&folder, &tag));
    eprintln!("after five days: {b}\nfiles {files:?}");
    let alarmed = b["alarms"].as_array().is_some_and(|a| a.iter().any(|x| x == "device/backup_stale"));
    assert!(
        files.len() > 2 || alarmed,
        "five days with no new nightly file and no backup_stale alarm: {b} {files:?}"
    );
}

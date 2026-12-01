//! The recovery tool's online steps and the recovery-key change end to end
//! against the standby (device.md §15.8, §18.5, §10.3 case 4; plan §6.7
//! task 11's second half):
//!
//! - the recovery-key change on one desktop, seen on the other: the banner
//!   `RecoveryChanged`, its backups stopped until it pins the new
//!   fingerprint, then written again;
//! - a backup older than the head topped up to the relay head by
//!   `taskdeck-recover top-up` and restored, its state hash the desk's;
//! - a device revoked by another reinstated by the tool: it logs in,
//!   receives its wraps, reads what it missed, and its edit arrives once;
//! - after a purge, a top-up of the old backup stops with
//!   `device/recovery_token` (the relay's read epoch is above the backup's, H17)
//!   and writes nothing;
//! - the old board fenced after a restore to a new board, its devices
//!   offered re-pair.

use crate::backups::{backup, backup_until, create, nightly, nightly_key, own, resettle, tag_of};
use crate::first_sync::{add, head, synced, text};
use crate::harness::{Ctl, Sheet, Source, Standby, import_check, recover};
use crate::operations::{dev_of, pair};
use crate::wire::{align, drive, drive_on};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// `taskdeck-recover <command> --address <a> <extra…> --start <start> <segments…>`.
fn tool(command: &str, sheet: &Sheet, address: &str, extra: &[String], start: &Path) -> crate::harness::Recovered {
    let mut args = vec![command.to_string(), "--address".into(), address.to_string()];
    args.extend(extra.iter().cloned());
    args.push("--start".into());
    args.push(s(start));
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    recover(&a, &sheet.sheet)
}

/// The desk's newest nightly file in `folder` after a `backup_now`.
fn nightly_now(standby: &mut Standby, devs: &mut [&mut Ctl], folder: &Path, tag: &str) -> PathBuf {
    let before = nightly(&own(folder, tag)).len();
    let day = backup(devs[0])["last_nightly_day"].clone();
    if !day.is_null() {
        // One nightly file a day (§15.2): the next day's.
        align(standby, devs);
        drive(standby, devs, 21_600_000, Duration::from_secs(60), "a day", {
            let mut n = 0;
            move |_, _, _| {
                n += 1;
                n > 4
            }
        });
    }
    backup_until(standby, devs, 0, "a nightly file", |b| b["last_nightly_day"] != day);
    let all = nightly(&own(folder, tag));
    assert!(all.len() > before || day.is_null(), "{all:?}");
    let newest = all.into_iter().max_by_key(|n| nightly_key(n).1).expect("a nightly file");
    folder.join(newest)
}

fn banner(s: &Value, kind: &str) -> bool {
    s["engine"]["banners"].as_array().is_some_and(|b| b.iter().any(|x| x["kind"] == json!(kind)))
}

fn stops(s: &Value) -> Vec<String> {
    s["engine"]["stops"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn revoked(s: &Value) -> bool {
    stops(s).iter().any(|k| k.starts_with("Revoked"))
}

/// §18.5 on the desk, seen on the laptop (DEV-BKP-007, ENG-OPS-005): the
/// current sheet checked, the new one shown and retyped, the `K`-shape
/// entry accepted everywhere, `recovery_register` sent; the laptop shows
/// `RecoveryChanged` and stops its backups until it pins the new
/// fingerprint, then writes files the new sheet verifies.
#[test]
fn recovery_key_change_seen_on_the_other_desktop() {
    crate::harness::recover_bin();
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backups");
    std::fs::create_dir_all(&folder).unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    let mut laptop = Ctl::start_in(dir.path(), "laptop");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    let sheet = create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    pair(&mut desk, &mut laptop, "laptop");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the laptop synced", |_, s, b| {
        synced(&s[1], None) && b[0] == b[1]
    });
    laptop.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Cloud"}]}));
    laptop.call_ok("pin_fp", json!({"text": sheet.recovery_fp}));
    let ltag = tag_of(&laptop.status());
    let lb = backup_until(&mut standby, &mut [&mut laptop, &mut desk], 0, "the laptop's first nightly file", |b| !b["last_nightly_day"].is_null());
    assert_eq!(lb["off_reason"], Value::Null, "{lb}");

    // The current sheet first: a wrong one is refused.
    desk.call_ok("begin_recovery_change", json!({}));
    assert_eq!(desk.call_err("confirm_current_sheet", json!({"text": "0".repeat(56)})).split('/').next(), Some("seal"));
    desk.call_ok("confirm_current_sheet", json!({"text": sheet.sheet}));
    let new = desk.call_ok("sheet", json!({}));
    let new_sheet = new["sheet"].as_str().unwrap().to_string();
    let new_fp = new["recovery_fp"].as_str().unwrap().to_string();
    assert_ne!(new_fp, sheet.recovery_fp);
    assert_eq!(new["address"], json!(sheet.address), "the board's current relay address");
    assert_eq!(desk.call_err("confirm_sheet", json!({"text": sheet.sheet})), "device/sheet_mismatch");
    desk.call_ok("confirm_sheet", json!({"text": new_sheet}));
    let f = desk.call_ok("finish_recovery_change", json!({"clock_step_ms": 1000}));
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    let seq = f["seq"].as_u64().expect("the seq of the accepted entry");
    assert!(seq > 1, "{f}");
    eprintln!("the K-shape entry at seq {seq}");

    // The laptop: the banner, its backups stopped (DEV-BKP-007).
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the change on the laptop", |_, s, _| {
        banner(&s[1], "RecoveryChanged") && head(&s[1]) >= seq
    });
    let lb = backup(&mut laptop);
    assert_eq!(lb["off_reason"], json!("device/backup_unpinned"), "{lb}");
    assert_eq!(lb["pin_needed"], json!(new_fp), "{lb}");
    let before = nightly(&own(&folder, &ltag)).len();
    laptop.call_ok("backup_now", json!({}));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 1_000, Duration::from_secs(20), "no file while unpinned", {
        let mut n = 0;
        move |_, _, _| {
            n += 1;
            n > 5
        }
    });
    assert_eq!(nightly(&own(&folder, &ltag)).len(), before, "nothing written unpinned");
    assert_eq!(laptop.call_err("pin_fp", json!({"text": sheet.recovery_fp})), "device/fingerprint_mismatch", "the old key no longer pins");
    laptop.call_ok("pin_fp", json!({"text": new_fp}));
    // The desk took its own new key with the retyped sheet.
    assert_eq!(backup(&mut desk)["pin_needed"], Value::Null);

    // Writing again, to the new key: the new sheet verifies the file, the old does not.
    let file = nightly_now(&mut standby, &mut [&mut laptop, &mut desk], &folder, &ltag);
    let ok = recover(&["verify", "--address", &sheet.address, &s(&file)], &new_sheet);
    assert!(ok.ok, "the new sheet verifies: {}\n{}", ok.stdout, ok.stderr);
    let old = recover(&["verify", "--address", &sheet.address, &s(&file)], &sheet.sheet);
    assert!(!old.ok, "the old sheet does not: {}", old.stdout);

    // The board goes on with the new key: an edit each way.
    resettle(&mut standby, &mut [&mut desk, &mut laptop]);
    laptop.submit(add("After the new key"));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "an edit after the change", |_, s, b| {
        synced(&s[0], None) && b[0].contains("After the new key") && b[0] == b[1]
    });
    for d in [&mut desk, &mut laptop] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// §15.8 steps 1 to 3 and 6 to 11, and DEV-BKP-013: an old nightly file
/// topped up to the relay head and restored with the desk's state hash; the
/// laptop, revoked by the desk, reinstated by the tool (it logs in at its
/// next `Connect`, receives its wraps, reads what it missed, and its edit
/// arrives once); after a purge the old file's top-up stops with
/// `device/recovery_token` (its epoch is below the relay's read epoch) and writes nothing.
#[test]
fn top_up_reinstate_and_a_truncated_top_up() {
    crate::harness::recover_bin();
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backups");
    std::fs::create_dir_all(&folder).unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    let mut laptop = Ctl::start_in(dir.path(), "laptop");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    let sheet = create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let tag = tag_of(&desk.status());
    desk.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Disk"}]}));
    pair(&mut desk, &mut laptop, "laptop");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the laptop synced", |_, s, b| {
        synced(&s[1], None) && b[0] == b[1]
    });
    let old = nightly_now(&mut standby, &mut [&mut desk, &mut laptop], &folder, &tag);
    let b = nightly_key(&old.file_name().unwrap().to_string_lossy()).1;

    // Edits after the file.
    resettle(&mut standby, &mut [&mut desk, &mut laptop]);
    desk.submit(add("Desk after the backup"));
    laptop.submit(add("Laptop after the backup"));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the edits", |_, s, bd| {
        synced(&s[0], None) && synced(&s[1], None) && bd[0] == bd[1] && bd[0].contains("Laptop after the backup") && bd[0].contains("Desk after the backup")
    });
    let h = head(&desk.status());
    assert!(h > b, "the head {h} is above the file's {b}");

    // Top-up (steps 1 to 3): to the relay head, the desk's state hash.
    let out = dir.path().join("topped-up");
    let r = tool("top-up", &sheet, &sheet.address, &["--out".into(), s(&out)], &old);
    assert!(r.ok, "top-up: {}\n{}", r.stdout, r.stderr);
    let board = desk.board();
    assert!(r.stdout.contains(&format!("topped up from seq {b} to the relay head {h}")), "{}", r.stdout);
    assert!(r.stdout.contains(&format!("restored to seq {h} with state hash {}", board.state_hash)), "the desk's state hash: {}\n{}", r.stdout, board.state_hash);
    assert_eq!(import_check(&out)["ok"], json!(true));

    // The desk revokes the laptop; the desk goes on without it.
    let laptop_dev = dev_of(&desk.status(), "laptop");
    let t = desk.call_ok("revoke", json!({"dev": laptop_dev, "replace": false}))["ticket"].as_u64().unwrap();
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(120), "the revocation", |_, s, _| revoked(&s[1]));
    let w = desk.call("wait_op", json!({"ticket": t, "timeout_ms": 1000}));
    assert_ne!(w["ok"], json!(false), "{w}");
    resettle(&mut standby, &mut [&mut desk]);
    desk.submit(add("Desk while the laptop is out"));
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "the desk's edit", |_, s, b| {
        synced(&s[0], None) && b[0].contains("Desk while the laptop is out")
    });
    assert!(!text(&laptop.board().canonical).contains("Desk while the laptop is out"));
    // A device that is not revoked is not offered (DEV-BKP-014): nothing sent.
    let desk_dev = dev_of(&desk.status(), "desk");
    let r = tool("reinstate", &sheet, &sheet.address, &["--device".into(), desk_dev], &old);
    assert!(!r.ok && r.stderr.contains("device/recovery_reinstate"), "{}\n{}", r.stdout, r.stderr);

    // The tool reinstates the laptop (steps 6 to 10).
    let r = tool("reinstate", &sheet, &sheet.address, &["--device".into(), laptop_dev.clone()], &old);
    assert!(r.ok, "reinstate: {}\n{}", r.stdout, r.stderr);
    assert!(r.stdout.contains(&format!("device {laptop_dev} reinstated")), "{}", r.stdout);

    // The laptop logs in at its next `Connect` (at most once an hour while
    // revoked), receives its wraps and reads what it missed.
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    drive(&mut standby, &mut [&mut desk, &mut laptop], 600_000, Duration::from_secs(120), "the laptop back", |_, s, b| {
        !revoked(&s[1]) && synced(&s[1], None) && b[1].contains("Desk while the laptop is out") && b[0] == b[1]
    });
    resettle(&mut standby, &mut [&mut desk, &mut laptop]);
    laptop.submit(add("Laptop back again"));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "the laptop's edit", |_, s, b| {
        synced(&s[0], None) && synced(&s[1], None) && b[0].contains("Laptop back again") && b[0] == b[1]
    });
    assert_eq!(text(&desk.board().canonical).matches("Laptop back again").count(), 1, "the edit arrives once");

    // A purge, then the old file's top-up, nothing written. The purge named the board's current
    // epoch as the relay's `read_epoch`, which is above the old file's membership epoch (the
    // reinstatement rotated it), so the tool signs no mint for it (H17, review finding L3,
    // `device/recovery_token`); the truncated page of DEV-BKP-013 is the unit test's
    // (`taskdeck-recover` tests/online.rs).
    let ticket = desk.call_ok("purge", json!({}))["ticket"].as_u64().expect("a ticket");
    let mut done = false;
    for _ in 0..60 {
        let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 200}));
        assert_ne!(w["ok"], json!(false), "the purge: {w}");
        if w["done"] == json!(true) {
            done = true;
            break;
        }
        drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(10), "the purge goes on", |_, _, _| true);
        standby.advance_clock(30_000);
    }
    assert!(done, "the purge ended");
    let out2 = dir.path().join("after-the-purge");
    let r = tool("top-up", &sheet, &sheet.address, &["--out".into(), s(&out2)], &old);
    assert!(!r.ok, "{}", r.stdout);
    assert!(r.stderr.contains("device/recovery_token"), "{}", r.stderr);
    assert!(r.stderr.contains("above this backup's"), "{}", r.stderr);
    assert!(!r.stderr.contains("device/recovery_chain"));
    assert!(!out2.exists(), "nothing written");
    // H18 (Q14): the refusal names the relay's read epoch and the override. A value that is not
    // the relay's is refused; the relay's own value gets a token signed (devices were reinstated
    // since the backup was taken).
    let named: u32 = r
        .stderr
        .split("--accept-read-epoch ")
        .nth(1)
        .and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("the refusal names the epoch: {}", r.stderr));
    let with = |n: u32| ["--out".to_string(), s(&out2), "--accept-read-epoch".to_string(), n.to_string()];
    let r = tool("top-up", &sheet, &sheet.address, &with(named + 1), &old);
    assert!(!r.ok && r.stderr.contains("device/recovery_token"), "{}", r.stderr);
    assert!(!out2.exists(), "nothing written");
    let r = tool("top-up", &sheet, &sheet.address, &with(named), &old);
    // The token is minted now; the purge removed the entries after the old file, which ends the
    // top-up with its own code (DEV-BKP-013), and nothing is written.
    assert!(!r.ok && r.stderr.contains("device/recovery_truncated"), "with the relay's epoch: {}", r.stderr);
    assert!(!r.stderr.contains("device/recovery_token"), "{}", r.stderr);
    assert!(!out2.exists(), "nothing written");
    for d in [&mut desk, &mut laptop] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// §15.8 steps 3 to 5: the board restored (topped up) into a folder, a new
/// board made from it on another relay, then the old board fenced to the
/// new one; its devices follow the Fence, are no members there, and are
/// offered re-pair (engine.md §28.7).
#[test]
fn fence_the_old_board_after_a_restore() {
    crate::harness::recover_bin();
    let mut old_relay = Standby::start();
    let mut new_relay = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backups");
    std::fs::create_dir_all(&folder).unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    let mut laptop = Ctl::start_in(dir.path(), "laptop");
    align(&mut old_relay, &mut [&mut desk, &mut laptop]);
    let sheet = create(&mut desk, &old_relay, "desk");
    drive(&mut old_relay, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let tag = tag_of(&desk.status());
    desk.call_ok("set_destinations", json!({"destinations": [{"path": folder, "kind": "folder", "label": "Disk"}]}));
    pair(&mut desk, &mut laptop, "laptop");
    align(&mut old_relay, &mut [&mut desk, &mut laptop]);
    desk.submit(add("On the old board"));
    drive(&mut old_relay, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "synced", |_, s, b| {
        synced(&s[1], None) && b[0] == b[1] && b[0].contains("On the old board")
    });
    let file = nightly_now(&mut old_relay, &mut [&mut desk, &mut laptop], &folder, &tag);

    // The restore, and the new board made from its folder elsewhere.
    let out = dir.path().join("restored");
    let r = tool("top-up", &sheet, &sheet.address, &["--out".into(), s(&out)], &file);
    assert!(r.ok, "top-up: {}\n{}", r.stdout, r.stderr);
    let mut fresh = Ctl::start_in(dir.path(), "fresh");
    let n = old_relay.now_ms() - new_relay.now_ms();
    if n > 0 {
        new_relay.advance_clock(n);
    }
    align(&mut new_relay, &mut [&mut fresh]);
    fresh.create(new_relay.url(), new_relay.create_secret(), Source::Folder(out.clone()), "fresh");
    let new_sheet = fresh.sheet();
    fresh.confirm_sheet(&new_sheet.sheet);
    let new_address = fresh.finish_create();
    drive(&mut new_relay, &mut [&mut fresh], 30_000, Duration::from_secs(60), "the new board", |_, s, b| {
        synced(&s[0], None) && b[0].contains("On the old board")
    });

    // Steps 4 and 5: the Fence on the old relay, naming the new board's.
    let r = tool("fence", &sheet, &sheet.address, &["--new-address".into(), new_address.clone()], &file);
    assert!(r.ok, "fence: {}\n{}", r.stdout, r.stderr);
    assert!(r.stdout.contains("the old board is fenced at seq"), "{}", r.stdout);
    // A second Fence of the same generation is refused by the relay.
    let again = tool("fence", &sheet, &sheet.address, &["--new-address".into(), new_address.clone()], &file);
    assert!(!again.ok, "{}", again.stdout);

    // The old board's devices follow it with the move code and are offered re-pair.
    let code = r.stdout.lines().find_map(|l| l.strip_prefix("move code: ")).expect("the move code").trim().to_string();
    drive_on(&mut [&mut old_relay, &mut new_relay], &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(60), "the Fence seen", |_, s, _| {
        s.iter().all(|x| !x["engine"]["moving"].is_null())
    });
    for d in [&mut desk, &mut laptop] {
        d.call_ok("enter_move_code", json!({"text": code}));
    }
    let st = drive_on(&mut [&mut old_relay, &mut new_relay], &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(180), "re-pair offered", |_, s, _| {
        s.iter().all(|x| stops(x).iter().any(|k| k == "Closed"))
    });
    eprintln!("stops after the Fence: {:?} {:?}", stops(&st[0]), stops(&st[1]));
    for x in &st {
        assert!(x["engine"]["stops"].as_array().is_some_and(|a| !a.is_empty()), "{x}");
    }
    for d in [&mut desk, &mut laptop, &mut fresh] {
        assert_eq!(d.shutdown(), 0);
    }
}

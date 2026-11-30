//! The operations of device.md §17.8 end to end (workflow W3): the first
//! epoch rotation with the real seal. Three devices: the desk creates the
//! board, the laptop and the phone join; the desk revokes the phone; desk
//! and laptop keep syncing on the new epoch; the phone is told it was
//! removed and cannot read what is written after it; desk and laptop are
//! restarted and still converge.

use crate::first_sync::{add, converged, create, head, pairing, restart, settle_both, start, synced, text};
use crate::harness::{Ctl, Standby};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_secs(90);

/// Pairs `new` into the board of `existing` (device.md §18.3).
pub(crate) fn pair(existing: &mut Ctl, new: &mut Ctl, name: &str) {
    let sheet = existing.pair_start();
    new.join(&sheet.address, &sheet.code, name);
    let (se, _) = settle_both(existing, new, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    let digits = se["pairing"]["sas"].as_str().expect("the digits").to_string();
    new.join_sas(&digits);
    existing.pair_confirm();
    settle_both(existing, new, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    assert_eq!(new.status()["mode"], json!("synced"));
}

/// Advances every device's clock by `step_ms` and waits a little, until
/// `done` accepts the statuses and boards (in the order of `devs`).
pub(crate) fn settle_all(devs: &mut [&mut Ctl], step_ms: u64, what: &str, mut done: impl FnMut(&[Value], &[String]) -> bool) -> Vec<Value> {
    let end = Instant::now() + SETTLE;
    loop {
        let mut st = Vec::new();
        let mut boards = Vec::new();
        for d in devs.iter_mut() {
            let s = d.status();
            boards.push(if s["mode"] == json!("synced") { text(&d.board().canonical) } else { String::new() });
            st.push(s);
        }
        if done(&st, &boards) {
            return st;
        }
        if Instant::now() >= end {
            let ctx: Vec<String> = devs.iter().map(|d| d.context()).collect();
            panic!("{what}: not reached in {SETTLE:?}\nlast statuses:\n{st:#?}\n{}", ctx.join("\n"));
        }
        for d in devs.iter_mut() {
            d.clock_advance(step_ms);
            let since = d.wait(0, 0)["any"].as_u64().unwrap_or(0);
            d.wait(since, 50);
        }
    }
}

/// The `dev` (hex) of the device named `name` in a status's device rows.
pub(crate) fn dev_of(s: &Value, name: &str) -> String {
    s["engine"]["devices"]
        .as_array()
        .and_then(|d| d.iter().find(|r| r["name"] == json!(name)))
        .and_then(|r| r["dev"].as_str())
        .unwrap_or_else(|| panic!("no device {name} in {s}"))
        .to_string()
}

fn device_status(s: &Value, name: &str) -> String {
    s["engine"]["devices"]
        .as_array()
        .and_then(|d| d.iter().find(|r| r["name"] == json!(name)))
        .and_then(|r| r["status"].as_str())
        .unwrap_or("")
        .to_string()
}

fn revoked_stop(s: &Value) -> bool {
    s["engine"]["stops"].as_array().is_some_and(|st| st.iter().any(|k| k.as_str().is_some_and(|k| k.starts_with("Revoked"))))
}

/// Waits until `dev`'s process has ended (an `--abort-at` point reached).
fn until_aborted(dev: &mut Ctl, what: &str) {
    let end = Instant::now() + Duration::from_secs(60);
    while dev.is_running() {
        assert!(Instant::now() < end, "{what}: the process did not abort\n{}", dev.context());
        // The manual clock moves, so that the engine's timers run.
        let _ = dev.try_call("clock", json!({"advance_ms": 1_000}), Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// §18.4, DEV-PAIR-005 (L17, "Shortcuts left"): a re-pair's resubmit
/// survives the process dying twice: once between the join and the
/// resubmit, once after the resubmitted records were written and before the
/// report's cleanup. The edit reaches the desk exactly once.
#[test]
fn re_pair_resubmit_survives_a_restart() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    crate::first_sync::settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let mut phone = start(dir.path(), "phone");
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone holds the board", |a, _, b, _| converged(a, b));
    let phone_dev = dev_of(&desk.status(), "phone");
    let ticket = desk.call_ok("revoke", json!({"dev": phone_dev, "replace": true}))["ticket"].as_u64().unwrap();
    settle_both(&mut desk, &mut phone, 30_000, "the revocation", |a, _, b, _| {
        device_status(a, "phone") == "revoked" && revoked_stop(b)
    });
    assert_eq!(desk.call_ok("wait_op", json!({"ticket": ticket, "timeout_ms": 1000}))["done"], json!(true));
    let queued = phone.call("submit", json!({"intent": add("Written once while removed")}));
    assert_eq!(queued["ok"], json!(true), "{queued}");
    assert_eq!(phone.shutdown(), 0);

    // The first process dies once the new identity has joined, before the resubmit.
    phone.restart_with(|o| o.extra_args = vec!["--abort-at".into(), "resubmit_start".into()]);
    let sheet = desk.pair_start();
    phone.call_ok("re_pair", json!({"address": sheet.address, "code": sheet.code, "name": "phone again"}));
    let (se, _) = settle_both(&mut desk, &mut phone, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    phone.join_sas(se["pairing"]["sas"].as_str().unwrap());
    desk.pair_confirm();
    // The desk's side goes on while the phone joins and dies.
    for _ in 0..5 {
        desk.clock_advance(1_000);
    }
    until_aborted(&mut phone, "before the resubmit");

    // The second dies after the resubmitted records are written, before the cleanup.
    phone.restart_with(|o| o.extra_args = vec!["--abort-at".into(), "resubmit_sent".into()]);
    until_aborted(&mut phone, "after the resubmit");

    // The third goes on: the records are in the outbox, nothing is sent twice.
    phone.restart_with(|o| o.extra_args.clear());
    settle_both(&mut desk, &mut phone, 30_000, "the resubmitted edit reaches the desk", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Written once while removed") && bb.contains("Written once while removed")
    });
    let board = text(&desk.board().canonical);
    assert_eq!(board.matches("Written once while removed").count(), 1, "exactly once: {board}");
    let s = phone.status();
    assert_eq!(s["engine"]["queued"], json!(0), "nothing left to send: {s}");
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(phone.shutdown(), 0);
}

/// The required test of W3: revoke with three devices, the first epoch
/// rotation with the real seal (ENG-OPS-002, ENG-OPS-009, relay.md §12.4).
#[test]
fn revoke_with_three_devices() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    crate::first_sync::settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let mut laptop = start(dir.path(), "laptop");
    pair(&mut desk, &mut laptop, "laptop");
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop holds the board", |a, _, b, _| converged(a, b));
    let mut phone = start(dir.path(), "phone");
    pair(&mut desk, &mut phone, "phone");
    settle_all(&mut [&mut desk, &mut laptop, &mut phone], 30_000, "three devices converge", |s, _| {
        converged(&s[0], &s[1]) && converged(&s[0], &s[2]) && s[1]["engine"]["devices"].as_array().map(Vec::len) == Some(3)
    });
    desk.submit(add("Before the revocation"));
    settle_all(&mut [&mut desk, &mut laptop, &mut phone], 30_000, "an edit everywhere", |s, b| {
        converged(&s[0], &s[1]) && converged(&s[0], &s[2]) && b.iter().all(|t| t.contains("Before the revocation"))
    });

    // The desk revokes the phone: `revoke` at the relay, then the rotation.
    let phone_dev = dev_of(&desk.status(), "phone");
    let laptop_dev = dev_of(&desk.status(), "laptop");
    let t = desk.call_ok("revoke", json!({"dev": phone_dev, "replace": false}));
    let ticket = t["ticket"].as_u64().expect("a ticket");
    assert_eq!(desk.call("revoke", json!({"dev": laptop_dev, "replace": false}))["error"], json!("engine/op_busy"));
    let s = desk.status();
    assert_eq!(s["engine"]["ops"][0]["kind"], json!("revoke"), "{s}");
    let mut done = None;
    settle_all(&mut [&mut desk, &mut laptop], 30_000, "the revocation", |s, _| {
        device_status(&s[0], "phone") == "revoked" && device_status(&s[1], "phone") == "revoked" && converged(&s[0], &s[1])
    });
    let end = Instant::now() + SETTLE;
    while done.is_none() && Instant::now() < end {
        let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 200}));
        if w["ok"] == json!(false) {
            panic!("the revoke failed: {w}");
        }
        if w["done"] == json!(true) {
            done = Some(());
        } else {
            desk.clock_advance(30_000);
        }
    }
    assert!(done.is_some(), "the revoke ended");
    assert_eq!(desk.call_ok("ops", json!({}))["ops"], json!([]));
    // ENG-BANNER-001: a banner on every device but the author's; acknowledged.
    let banners = laptop.status()["engine"]["banners"].clone();
    let banner = banners
        .as_array()
        .and_then(|b| b.iter().find(|x| x["kind"] == json!("DeviceRevoked")).cloned())
        .unwrap_or_else(|| panic!("a DeviceRevoked banner on the laptop: {banners}"));
    assert_eq!(banner["acked"], json!(false));
    laptop.call_ok("ack_banner", json!({"banner_id": banner["id"]}));
    let after = laptop.status()["engine"]["banners"].clone();
    assert!(after.as_array().is_some_and(|b| b.iter().filter(|x| x["id"] == banner["id"]).all(|x| x["acked"] == json!(true))), "{after}");

    // Desk and laptop keep syncing on the new epoch, an edit each way.
    desk.submit(add("Desk after the rotation"));
    settle_both(&mut desk, &mut laptop, 30_000, "the desk's edit", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Desk after the rotation") && bb.contains("Desk after the rotation")
    });
    laptop.submit(add("Laptop after the rotation"));
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop's edit", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Laptop after the rotation") && bb.contains("Laptop after the rotation")
    });
    let (bd, bl) = (desk.board(), laptop.board());
    assert_eq!(bd.state_hash, bl.state_hash, "desk and laptop hold one state");

    // The phone is told it was removed, and cannot read what came after.
    let sp = crate::first_sync::settle(&mut phone, 30_000, "the phone's stop", |s, _| revoked_stop(s));
    assert!(head(&sp) < head(&desk.status()), "the phone's head stays below the new entries");
    let phone_board = text(&phone.board().canonical);
    assert!(phone_board.contains("Before the revocation"));
    assert!(!phone_board.contains("after the rotation"), "the phone reads nothing written after its revocation");
    let r = phone.call("submit", json!({"intent": add("From the removed phone")}));
    let p = phone.status();
    assert!(r["ok"] == json!(false) || p["engine"]["queued"].as_u64() > Some(0), "the phone's edit goes nowhere: {r}");

    // Desk and laptop restart and still converge.
    let (wd, wl) = (desk.clock_advance(0), laptop.clock_advance(0));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
    restart(&mut desk, wd);
    restart(&mut laptop, wl);
    assert_eq!(desk.board().state_hash, bd.state_hash, "the desk holds the board after the restart");
    assert_eq!(laptop.board().state_hash, bd.state_hash, "the laptop holds the board after the restart");
    laptop.submit(add("After the restart"));
    settle_both(&mut desk, &mut laptop, 30_000, "after the restart", |a, ba, b, bb| {
        converged(a, b) && ba.contains("After the restart") && bb.contains("After the restart")
    });
    let after = text(&desk.board().canonical);
    assert!(!after.contains("From the removed phone"), "nothing of the removed phone is accepted");
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
    let _ = phone.shutdown();
}

/// `restore_to` (device.md §17.8, `engine.md` §28.1): the desk restores the
/// board to a point between two edits; both devices converge on it.
#[test]
fn restore_to_a_point() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    crate::first_sync::settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let mut laptop = start(dir.path(), "laptop");
    pair(&mut desk, &mut laptop, "laptop");
    desk.submit(add("Kept"));
    let (s, _) = settle_both(&mut desk, &mut laptop, 30_000, "the first edit", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Kept") && bb.contains("Kept")
    });
    let kept_at = head(&s);
    laptop.submit(add("Undone"));
    settle_both(&mut desk, &mut laptop, 30_000, "the second edit", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Undone") && bb.contains("Undone")
    });
    let targets = desk.call_ok("restore_targets", json!({}))["targets"].clone();
    let t = targets
        .as_array()
        .and_then(|ts| ts.iter().filter_map(|x| x[0].as_u64()).filter(|s| *s >= kept_at).min())
        .unwrap_or_else(|| panic!("a restore target at or after seq {kept_at}: {targets}"));
    let ticket = desk.call_ok("restore_to", json!({"seq": t}))["ticket"].as_u64().expect("a ticket");
    let end = Instant::now() + SETTLE;
    loop {
        let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 100}));
        assert_ne!(w["ok"], json!(false), "the restore failed: {w}");
        if w["done"] == json!(true) {
            break;
        }
        assert!(Instant::now() < end, "the restore did not end\n{}", desk.context());
        for c in [&mut desk, &mut laptop] {
            c.clock_advance(30_000);
            let since = c.wait(0, 0)["any"].as_u64().unwrap_or(0);
            c.wait(since, 50);
        }
    }
    settle_both(&mut desk, &mut laptop, 30_000, "the restored state", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Kept") && !ba.contains("Undone") && bb.contains("Kept") && !bb.contains("Undone")
    });
    assert_eq!(desk.board().state_hash, laptop.board().state_hash);
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

/// `re_pair` (device.md §18.4): a revoked phone pairs again as a new device;
/// what it had not sent is resubmitted after the join (DEV-PAIR-005).
#[test]
fn re_pair_after_revoke() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    crate::first_sync::settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let mut phone = start(dir.path(), "phone");
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone holds the board", |a, _, b, _| converged(a, b));
    let phone_dev = dev_of(&desk.status(), "phone");
    let ticket = desk.call_ok("revoke", json!({"dev": phone_dev, "replace": true}))["ticket"].as_u64().unwrap();
    settle_both(&mut desk, &mut phone, 30_000, "the revocation", |a, _, b, _| {
        device_status(a, "phone") == "revoked" && revoked_stop(b)
    });
    assert_eq!(desk.call_ok("wait_op", json!({"ticket": ticket, "timeout_ms": 1000}))["done"], json!(true));
    let queued = phone.call("submit", json!({"intent": add("Written while removed")}));
    let old_identity = phone.call_ok("identities", json!({}))["identities"].clone();

    let sheet = desk.pair_start();
    phone.call_ok("re_pair", json!({"address": sheet.address, "code": sheet.code, "name": "phone again"}));
    let (se, _) = settle_both(&mut desk, &mut phone, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    phone.join_sas(se["pairing"]["sas"].as_str().unwrap());
    desk.pair_confirm();
    settle_both(&mut desk, &mut phone, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    // A revoked engine still queues an edit (engine.md §24.4); it is resubmitted after the join.
    assert_eq!(queued["ok"], json!(true), "{queued}");
    settle_both(&mut desk, &mut phone, 30_000, "the resubmitted edit reaches the desk", |a, ba, b, bb| {
        converged(a, b) && ba.contains("Written while removed") && bb.contains("Written while removed")
    });
    let ids = phone.call_ok("identities", json!({}))["identities"].clone();
    assert_eq!(ids.as_array().map(Vec::len), Some(2), "the old identity stays until forget_identity: {ids}");
    let old = &old_identity[0];
    phone.call_ok("forget_identity", json!({"board": old["board"], "dev": old["dev"]}));
    let ids = phone.call_ok("identities", json!({}))["identities"].clone();
    assert_eq!(ids.as_array().map(Vec::len), Some(1), "{ids}");
    assert_eq!(ids[0]["active"], json!(true));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(phone.shutdown(), 0);
}

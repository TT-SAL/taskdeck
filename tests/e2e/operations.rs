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
fn pair(existing: &mut Ctl, new: &mut Ctl, name: &str) {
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
fn settle_all(devs: &mut [&mut Ctl], step_ms: u64, what: &str, mut done: impl FnMut(&[Value], &[String]) -> bool) -> Vec<Value> {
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
fn dev_of(s: &Value, name: &str) -> String {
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

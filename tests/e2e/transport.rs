//! The transport (device.md §10; milestone M1): the socket on the Worker
//! under `wrangler dev`, a reconnect after an outage of the standby, and a
//! background run of an Android-platform device.

use crate::first_sync::{add, converged, head, pairing, settle, settle_both, start, synced, text};
use crate::harness::{Ctl, CtlOptions, Source, Standby, Worker};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Creates a board on the relay at `url` and returns its address.
fn create_on(dev: &mut Ctl, url: &str, secret: &str, name: &str) -> String {
    dev.create(url, secret, Source::Empty, name);
    let sheet = dev.sheet();
    dev.confirm_sheet(&sheet.sheet);
    dev.finish_create()
}

/// `joiner` pairs with `desk` (device.md §18.3), both settled at the end.
fn pair(desk: &mut Ctl, joiner: &mut Ctl, name: &str) {
    let sheet = desk.pair_start();
    joiner.join(&sheet.address, &sheet.code, name);
    let (sd, _) = settle_both(desk, joiner, 2_000, "the six digits", |a, _, b, _| pairing(a) == "show_sas" && pairing(b) == "ask_sas");
    let digits = sd["pairing"]["sas"].as_str().expect("E shows the digits").to_string();
    joiner.join_sas(&digits);
    desk.pair_confirm();
    settle_both(desk, joiner, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    assert_eq!(joiner.status()["mode"], json!("synced"));
}

/// Waits in real time, the clock standing still, until `done` holds.
fn real_wait(dev: &mut Ctl, limit: Duration, what: &str, mut done: impl FnMut(&Value, &str) -> bool) -> Value {
    let end = Instant::now() + limit;
    let mut since = 0;
    loop {
        let s = dev.status();
        let board = if s["mode"] == json!("synced") { text(&dev.board().canonical) } else { String::new() };
        if done(&s, &board) {
            return s;
        }
        assert!(Instant::now() < end, "{what}: not reached in {limit:?} with the clock standing; last status {s}\n{}", dev.context());
        let c = dev.wait(since, 200);
        since = c["any"].as_u64().unwrap_or(since);
    }
}

fn requests(s: &Value) -> u64 {
    s["requests_today"].as_u64().expect("requests_today")
}

/// §10.5, §10.9, DEV-NET-008, relay.md §11: on the Worker, which pushes, a
/// desk creates a board and a laptop pairs; both hold a socket
/// (`socket_open`), and an edit on each reaches the other by push while the
/// clocks stand still, so no 30,000 ms poll can have carried it.
#[test]
fn socket_push_on_the_worker() {
    let worker = Worker::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create_on(&mut desk, worker.url(), worker.create_secret(), "desk");
    settle(&mut desk, 2_000, "genesis", |s, _| synced(s, None) && s["socket_open"] == json!(true));

    let mut laptop = start(dir.path(), "laptop");
    pair(&mut desk, &mut laptop, "laptop");
    settle_both(&mut desk, &mut laptop, 2_000, "both on a socket at one head", |a, _, b, _| {
        converged(a, b) && a["socket_open"] == json!(true) && b["socket_open"] == json!(true)
    });

    // Pushed to the laptop.
    desk.submit(add("Pushed from the desk"));
    real_wait(&mut laptop, Duration::from_secs(20), "the desk's edit on the laptop", |s, b| {
        synced(s, None) && b.contains("Pushed from the desk")
    });
    // And back.
    laptop.submit(add("Pushed from the laptop"));
    let s = real_wait(&mut desk, Duration::from_secs(20), "the laptop's edit on the desk", |s, b| {
        synced(s, None) && b.contains("Pushed from the laptop")
    });
    assert_eq!(s["socket_open"], json!(true), "still on the socket");
    let s = laptop.status();
    assert_eq!(s["socket_open"], json!(true));
    assert!(requests(&s) > 0 && requests(&s) < 4_000, "the laptop counted its requests: {}", requests(&s));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

/// §10.7, DEV-BACKOFF-001: the standby stops; while it is down the device's
/// attempts back off (one request each, far fewer than one per second of
/// its clock); the standby comes back on the same port, the device
/// reconnects, and the edit made meanwhile reaches the relay. The request
/// count survives a restart (DEV-BUDGET-002: the stored count plus 100).
#[test]
fn reconnect_after_an_outage() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create_on(&mut desk, standby.url(), standby.create_secret(), "desk");
    let s = settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let before = head(&s);
    assert_eq!(s["socket_open"], json!(false), "the standby does not push");

    standby.stop();
    desk.submit(add("Written in the outage"));
    // The next poll fails; then 60 s of the device clock in 1 s steps.
    desk.clock_advance(30_000);
    desk.wait(0, 300);
    let at_start = requests(&desk.status());
    for _ in 0..60 {
        desk.clock_advance(1_000);
        let since = desk.wait(0, 0)["any"].as_u64().unwrap_or(0);
        desk.wait(since, 50);
    }
    let s = desk.status();
    let tried = requests(&s) - at_start;
    assert!(s["engine"]["session"] != json!("live"), "the relay is down: {s}");
    assert!(s["engine"]["queued"].as_u64() >= Some(1), "the edit waits: {s}");
    assert!((1..=30).contains(&tried), "attempts in 60 s of backoff: {tried}");

    standby.restart();
    let s = settle(&mut desk, 2_000, "after the outage", |s, b| synced(s, None) && head(s) > before && b.contains("Written in the outage"));
    let count = requests(&s);
    let rows = standby.query(None, "SELECT seq FROM log ORDER BY seq");
    assert_eq!(rows.len() as u64, head(&s), "the relay holds the edit");

    // DEV-BUDGET-002: written at shutdown, the stored count plus 100 at open.
    let wall = desk.clock_advance(0);
    assert_eq!(desk.shutdown(), 0);
    desk.restart();
    desk.clock_set(wall);
    let again = requests(&desk.status());
    assert!(again >= count + 100, "the count after a restart: {again}, before {count}");
    assert_eq!(desk.shutdown(), 0);
}

/// §10.9, DEV-NET-013, DEV-NET-014, DEV-NET-017: a devicectl started with
/// `--platform android:34` is not in the foreground at `open`, so it holds
/// its `Connect` and sends nothing; `background_sync` lets one `Connect`
/// through over HTTPS and returns synced with nothing queued, at the desk's
/// head; then it holds again.
#[test]
fn background_run_on_android() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create_on(&mut desk, standby.url(), standby.create_secret(), "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    let mut opts = CtlOptions::in_dir(dir.path(), "phone");
    opts.platform = "android:34".into();
    let mut phone = Ctl::start(opts);
    // Paired with the app open, as the phone is (bridge.md §12.7), then left.
    phone.call_ok("set_foreground", json!({"visible": true}));
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone joined", |a, _, b, _| converged(a, b));
    phone.call_ok("set_foreground", json!({"visible": false}));

    desk.submit(add("For the phone"));
    let sd = settle(&mut desk, 30_000, "the desk's edit", |s, b| synced(s, None) && b.contains("For the phone"));

    // Held: no session and no request however the clock moves.
    let held = requests(&phone.status());
    for _ in 0..4 {
        phone.clock_advance(30_000);
        let since = phone.wait(0, 0)["any"].as_u64().unwrap_or(0);
        phone.wait(since, 100);
    }
    let s = phone.status();
    assert_eq!(requests(&s), held, "nothing sent outside the foreground: {s}");
    assert!(s["engine"]["session"] != json!("live"), "no session outside the foreground: {s}");

    // The background run.
    let r = phone
        .try_call("background_sync", json!({"budget_ms": 60_000}), Duration::from_secs(90))
        .unwrap_or_else(|e| panic!("background_sync: {e}"));
    assert_eq!(r["ok"], json!(true), "background_sync: {r}");
    let o = &r;
    assert_eq!(o["synced"], json!(true), "the run synced: {r}");
    assert_eq!(o["queued"], json!(0));
    assert_eq!(o["head"], json!(head(&sd)), "at the desk's head");
    let s = phone.status();
    assert_eq!(s["socket_open"], json!(false), "HTTPS only");
    assert!(text(&phone.board().canonical).contains("For the phone"));

    // Held again after the run.
    let after = requests(&s);
    for _ in 0..3 {
        phone.clock_advance(30_000);
        let since = phone.wait(0, 0)["any"].as_u64().unwrap_or(0);
        phone.wait(since, 100);
    }
    assert_eq!(requests(&phone.status()), after, "held again after the run");

    // Android finding a-1: the time of the job's sync outlives the process;
    // a fresh process, held, shows it until a newer sync.
    let synced_at = s["engine"]["last_synced_ms"].as_i64().expect("the run's sync time");
    assert_eq!(phone.shutdown(), 0);
    phone.restart();
    let s = phone.status();
    assert!(s["engine"]["session"] != json!("live"), "held: {s}");
    assert_eq!(s["engine"]["last_synced_ms"], json!(synced_at), "the last sync kept across the restart: {s}");
    assert_eq!(phone.shutdown(), 0);
    assert_eq!(desk.shutdown(), 0);
}

/// §10.9 (TT-SAL/taskdeck#82, the emulator's locked-phone step): a phone
/// left in the foreground keeps a live session that polls every 30,000 ms,
/// so it still shows the head from before the desk's edit. A background run
/// then returns synced only on a sync confirmed during the run, with the
/// edit on the board and at the desk's head, not on the session's old state.
#[test]
fn background_run_on_a_live_session() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create_on(&mut desk, standby.url(), standby.create_secret(), "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    let mut opts = CtlOptions::in_dir(dir.path(), "phone");
    opts.platform = "android:34".into();
    let mut phone = Ctl::start(opts);
    phone.call_ok("set_foreground", json!({"visible": true}));
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone joined", |a, _, b, _| converged(a, b));
    let before = phone.status();
    assert_eq!(before["engine"]["session"], json!("live"), "the phone is live: {before}");

    desk.submit(add("While the phone looks away"));
    let sd = settle(&mut desk, 30_000, "the desk's edit", |s, b| synced(s, None) && b.contains("While the phone looks away"));
    assert!(head(&sd) > head(&before), "the desk moved the head");
    // A second of the phone's clock: no poll is due, the session stays live on the old head.
    phone.clock_advance(1_000);
    let s = phone.status();
    assert_eq!(s["engine"]["session"], json!("live"), "still live: {s}");
    assert_eq!(head(&s), head(&before), "the phone still shows the old head: {s}");

    let r = phone
        .try_call("background_sync", json!({"budget_ms": 20_000}), Duration::from_secs(40))
        .unwrap_or_else(|e| panic!("background_sync: {e}"));
    assert_eq!(r["ok"], json!(true), "background_sync: {r}");
    assert_eq!(r["synced"], json!(true), "the run synced: {r}");
    assert_eq!(r["head"], json!(head(&sd)), "at the desk's head: {r}");
    assert!(text(&phone.board().canonical).contains("While the phone looks away"), "the edit arrived: {r}");
    assert_eq!(phone.shutdown(), 0);
    assert_eq!(desk.shutdown(), 0);
}

/// §10.9 (TT-SAL/taskdeck#82, the emulator's locked-phone step): a phone
/// left in the foreground keeps a live session that polls every 30,000 ms,
/// so it still shows the head from before the desk's edit. A background run
/// then returns synced only on a sync confirmed during the run, with the
/// edit on the board and at the desk's head, not on the session's old state.
#[test]
fn background_run_on_a_live_session() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create_on(&mut desk, standby.url(), standby.create_secret(), "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    let mut opts = CtlOptions::in_dir(dir.path(), "phone");
    opts.platform = "android:34".into();
    let mut phone = Ctl::start(opts);
    phone.call_ok("set_foreground", json!({"visible": true}));
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone joined", |a, _, b, _| converged(a, b));
    let before = phone.status();
    assert_eq!(before["engine"]["session"], json!("live"), "the phone is live: {before}");

    // The phone's live session polls on its own; the case needs it live on an old head. A desk
    // edit the phone caught by itself before the run proves nothing, so the edit is made again
    // (at most three times) until the phone shows a head older than the desk's.
    let mut sd = json!(null);
    let mut name = String::new();
    let mut stale = false;
    for n in 0..3 {
        name = format!("While the phone looks away {n}");
        desk.submit(add(&name));
        // A named edit waits under the naming hold (engine.md §9.3), which `synced` does not see:
        // end it, then wait for the relay to hold the edit (the desk's head moved).
        desk.call_ok("release_hold", json!({}));
        let old = head(&phone.status());
        let nm = name.clone();
        sd = settle(&mut desk, 30_000, "the desk's edit", |s, b| synced(s, None) && b.contains(&nm) && head(s) > old);
        // A second of the phone's clock: no poll is due, the session stays live on the old head.
        phone.clock_advance(1_000);
        let s = phone.status();
        if s["engine"]["session"] == json!("live") && head(&s) < head(&sd) {
            stale = true;
            break;
        }
    }
    assert!(stale, "the phone never showed an old head while live: its session caught every edit by itself");

    let r = phone
        .try_call("background_sync", json!({"budget_ms": 20_000}), Duration::from_secs(40))
        .unwrap_or_else(|e| panic!("background_sync: {e}"));
    assert_eq!(r["ok"], json!(true), "background_sync: {r}");
    assert_eq!(r["synced"], json!(true), "the run synced: {r}");
    assert_eq!(r["head"], json!(head(&sd)), "at the desk's head: {r}");
    assert!(text(&phone.board().canonical).contains(&name), "the edit arrived: {r}");
    assert_eq!(phone.shutdown(), 0);
    assert_eq!(desk.shutdown(), 0);
}

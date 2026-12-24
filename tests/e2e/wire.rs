//! Workflow W5, the wire check: the relay paths of daily use end to end
//! against the standby (`relay.md` is the contract): the snapshot and
//! compaction duties (`engine.md` §19.2 to §19.4, §20), `purge` (§28.2),
//! the move and `follow_address` (§28.3), and `reset_trust` (device.md
//! §18.6).
//!
//! The standby's clock moves with the devices' (`Standby::advance_clock`):
//! every step of `drive` advances the relay and each device by the same
//! amount, so the engine's clock guard (one hour of skew) never trips and
//! the relay's days (budgets, the 365-day age check) pass as the devices'.

use crate::first_sync::{converged, create, head, pairing, start, synced, text};
use crate::harness::{Ctl, Standby};
use crate::operations::pair;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Brings every device's clock to the relay's, the relay first moved up
/// to the furthest device (no clock goes back).
pub(crate) fn align(standby: &mut Standby, devs: &mut [&mut Ctl]) {
    let ahead = devs.iter_mut().map(|d| d.clock_advance(0)).max().unwrap_or(0);
    let now = standby.now_ms();
    if ahead > now {
        standby.advance_clock(ahead - now);
    }
    // Advanced, not set: a wall clock that moves without `mono_ms` drifts,
    // and past 300,000 ms of drift the engine asks to confirm the clock.
    let now = standby.now_ms();
    for d in devs.iter_mut() {
        let wall = d.clock_advance(0);
        if wall < now {
            d.clock_advance((now - wall) as u64);
        }
    }
}

/// Advances the relay and every device by `step_ms` per round, waiting a
/// little on each, until `done` accepts the statuses and the confirmed
/// boards' texts; fails after `limit` of real time.
pub(crate) fn drive(
    standby: &mut Standby,
    devs: &mut [&mut Ctl],
    step_ms: u64,
    limit: Duration,
    what: &str,
    done: impl FnMut(&Standby, &[Value], &[String]) -> bool,
) -> Vec<Value> {
    drive_on(&mut [standby], devs, step_ms, limit, what, done)
}

/// [`drive`] with more than one relay, every one's clock moved; `done`
/// sees the first.
pub(crate) fn drive_on(
    relays: &mut [&mut Standby],
    devs: &mut [&mut Ctl],
    step_ms: u64,
    limit: Duration,
    what: &str,
    done: impl FnMut(&Standby, &[Value], &[String]) -> bool,
) -> Vec<Value> {
    match try_drive_on(relays, devs, step_ms, limit, done) {
        Ok(st) => st,
        Err(st) => {
            let ctx: Vec<String> = devs.iter().map(|d| d.context()).collect();
            panic!("{what}: not reached in {limit:?}\nlast statuses:\n{st:#?}\n{}", ctx.join("\n"));
        }
    }
}

/// [`drive`] that answers the last statuses as `Err` instead of panicking when
/// `done` is not reached in `limit`.
pub(crate) fn try_drive(
    standby: &mut Standby,
    devs: &mut [&mut Ctl],
    step_ms: u64,
    limit: Duration,
    done: impl FnMut(&Standby, &[Value], &[String]) -> bool,
) -> Result<Vec<Value>, Vec<Value>> {
    try_drive_on(&mut [standby], devs, step_ms, limit, done)
}

/// [`drive_on`] that answers the last statuses as `Err` instead of panicking.
pub(crate) fn try_drive_on(
    relays: &mut [&mut Standby],
    devs: &mut [&mut Ctl],
    step_ms: u64,
    limit: Duration,
    mut done: impl FnMut(&Standby, &[Value], &[String]) -> bool,
) -> Result<Vec<Value>, Vec<Value>> {
    let end = Instant::now() + limit;
    loop {
        let mut st = Vec::new();
        let mut boards = Vec::new();
        for d in devs.iter_mut() {
            let s = d.status();
            boards.push(if s["mode"] == json!("synced") { text(&d.board().canonical) } else { String::new() });
            st.push(s);
        }
        if done(relays[0], &st, &boards) {
            return Ok(st);
        }
        if Instant::now() >= end {
            return Err(st);
        }
        for r in relays.iter_mut() {
            r.advance_clock(step_ms as i64);
        }
        for d in devs.iter_mut() {
            d.clock_advance(step_ms);
            let since = d.wait(0, 0)["any"].as_u64().unwrap_or(0);
            d.wait(since, 50);
        }
    }
}

fn all_converged(s: &[Value]) -> bool {
    s.iter().all(|x| converged(&s[0], x))
}

/// Every device synced at the relay's own head (the device learns a head
/// only from its reads: an acknowledged append is not yet read back).
pub(crate) fn caught_up(r: &Standby, s: &[Value]) -> bool {
    let top = r.query(None, "SELECT max(seq) AS m FROM log").remove(0)["m"].as_u64();
    all_converged(s) && s.iter().all(|x| Some(head(x)) == top)
}

fn notes(i: usize) -> Value {
    json!({"op": "set_notes", "text": format!("note {i}")})
}

/// The relay's blobs of `purpose` (1: snapshot).
fn blobs(standby: &Standby, purpose: u8) -> Vec<Value> {
    standby.query(None, &format!("SELECT id, seq, author, complete FROM blobs WHERE purpose = {purpose} AND complete = 1"))
}

fn relay_board(standby: &Standby) -> Value {
    standby.query(None, "SELECT state, compact_floor, purge_floor, purge_done, home_gen, fence_host FROM board").remove(0)
}

fn alarms(s: &Value) -> Vec<String> {
    s["engine"]["alarms"]
        .as_array()
        .map(|a| a.iter().map(|x| format!("{}:{}", x["kind"].as_str().unwrap_or(""), x["code"].as_str().unwrap_or(""))).collect())
        .unwrap_or_default()
}

/// Two devices on one board, synced, the relay's clock beside theirs.
fn two_devices(dir: &std::path::Path, standby: &mut Standby) -> (Ctl, Ctl) {
    let mut desk = start(dir, "desk");
    let mut laptop = start(dir, "laptop");
    align(standby, &mut [&mut desk, &mut laptop]);
    create(&mut desk, standby, "desk");
    drive(standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    pair(&mut desk, &mut laptop, "laptop");
    align(standby, &mut [&mut desk, &mut laptop]);
    drive(standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(60), "the laptop holds the board", |_, s, _| {
        all_converged(s)
    });
    (desk, laptop)
}

/// Part 1a (`engine.md` §19.2 to §19.5): past the first aligned seq the
/// snapshot duty uploads a snapshot (`relay.md` §10.7 purpose 1) and
/// announces it; the other device checks it; a device that pairs
/// afterwards converges.
#[test]
fn snapshot_duty() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut standby);
    let before = blobs(&standby, 1).len();
    for i in 0..80 {
        desk.submit(notes(i));
    }
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(120), "80 edits", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 79"))
    });
    // The duty: the first writer at once, the next an hour later (rank wait).
    drive(&mut standby, &mut [&mut desk, &mut laptop], 600_000, Duration::from_secs(120), "a snapshot at the relay", |r, s, _| {
        all_converged(s) && blobs(r, 1).len() > before
    });
    let snaps = blobs(&standby, 1);
    assert!(!snaps.is_empty(), "a snapshot blob at the relay: {snaps:?}");
    let s = desk.status();
    assert!(alarms(&s).is_empty(), "no alarm: {:?}", alarms(&s));
    assert!(alarms(&laptop.status()).is_empty(), "no alarm on the laptop: {:?}", alarms(&laptop.status()));

    // A device paired afterwards converges.
    let mut phone = start(dir.path(), "phone");
    align(&mut standby, &mut [&mut desk, &mut laptop, &mut phone]);
    pair(&mut desk, &mut phone, "phone");
    desk.submit(notes(1000));
    drive(&mut standby, &mut [&mut desk, &mut laptop, &mut phone], 30_000, Duration::from_secs(90), "three converge", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 1000"))
    });
    let h = head(&desk.status());
    assert!(h > 80, "{h}");
    for d in [&mut desk, &mut laptop, &mut phone] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// The seqs of the files `<prefix><seq>.<ext>` in a device's identity
/// directory (device.md §6.1: `log-<first seq>.tdl`, `base-<seq>.tdk`).
fn file_seqs(data: &std::path::Path, prefix: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for e in walk(data) {
        let name = e.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if let Some(rest) = name.strip_prefix(prefix)
            && let Some(n) = rest.split('.').next().and_then(|n| n.parse().ok())
            && !name.ends_with(".tmp")
        {
            out.push(n);
        }
    }
    out.sort_unstable();
    out
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

/// Part 2 (`engine.md` §28.2; device.md §17.8; `relay.md` §12.9): the desk
/// previews and runs a purge; the rotation is accepted everywhere, each
/// device writes a base at it and truncates its log and older bases, the
/// relay purges below `p`, and the board still syncs after it.
#[test]
fn purge_history() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut standby);
    for i in 0..300 {
        if i % 2 == 0 { desk.submit(notes(i)) } else { laptop.submit(notes(i)) };
    }
    // Beats carry each device's `based_on` (the purge's reach, §28.2 step 1).
    drive(&mut standby, &mut [&mut desk, &mut laptop], 3_600_000, Duration::from_secs(120), "300 edits", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 29"))
    });
    drive(&mut standby, &mut [&mut desk, &mut laptop], 3_600_000, Duration::from_secs(60), "a day of beats", {
        let mut n = 0;
        move |_, s, _| {
            n += 1;
            n > 26 && all_converged(s)
        }
    });
    let preview = desk.call_ok("purge_preview", json!({}));
    let p = preview["reach_seq"].as_u64().expect("reach_seq");
    assert!(p > 2, "the purge reaches past genesis: {preview}");
    let ticket = desk.call_ok("purge", json!({}))["ticket"].as_u64().expect("a ticket");
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 100}));
        assert_ne!(w["ok"], json!(false), "the purge failed: {w}\n{}", desk.context());
        if w["done"] == json!(true) {
            break;
        }
        assert!(Instant::now() < end, "the purge did not end\n{}", desk.context());
        drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(10), "a step", |_, _, _| true);
        standby.advance_clock(30_000);
        for c in [&mut desk, &mut laptop] {
            c.clock_advance(30_000);
            let since = c.wait(0, 0)["any"].as_u64().unwrap_or(0);
            c.wait(since, 50);
        }
    }
    let s = drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(60), "the purge everywhere", |r, s, _| {
        all_converged(s) && relay_board(r)["purge_floor"].as_u64() >= Some(p)
    });
    let rb = relay_board(&standby);
    let lowest = standby.query(None, "SELECT min(seq) AS m FROM log").remove(0);
    eprintln!("relay {rb}; lowest seq {lowest}; p {p}");
    assert!(lowest["m"].as_u64() >= Some(p), "the relay holds nothing below {p}: {lowest}");
    assert!(alarms(&s[0]).is_empty() && alarms(&s[1]).is_empty(), "no alarm: {:?} {:?}", alarms(&s[0]), alarms(&s[1]));
    for d in [&desk, &laptop] {
        let data = &d.options().data;
        let bases = file_seqs(data, "base-");
        let logs = file_seqs(data, "log-");
        eprintln!("{}: bases {bases:?}; log segments {logs:?}", d.options().name);
        assert!(bases.iter().all(|b| *b >= p), "no base below the purge: {bases:?}");
        assert!(logs.iter().filter(|l| **l < p).count() <= 1, "no log segment wholly below {p}: {logs:?}");
    }
    // The board still syncs, both ways, and after a restart.
    desk.submit(notes(5000));
    laptop.submit(notes(5001));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(60), "edits after the purge", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 5000") || t.contains("note 5001"))
    });
    let mut phone = start(dir.path(), "phone");
    align(&mut standby, &mut [&mut desk, &mut laptop, &mut phone]);
    pair(&mut desk, &mut phone, "phone");
    desk.submit(notes(6000));
    drive(&mut standby, &mut [&mut desk, &mut laptop, &mut phone], 30_000, Duration::from_secs(90), "a device paired after the purge", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 6000"))
    });
    for d in [&mut desk, &mut laptop, &mut phone] {
        assert_eq!(d.shutdown(), 0);
    }
}

fn relay_host(s: &Value) -> &str {
    s["engine"]["relay_host"].as_str().unwrap_or("")
}

/// Waits for operation `ticket` on `devs[0]`, driving every device and relay.
fn wait_op(relays: &mut [&mut Standby], devs: &mut [&mut Ctl], ticket: u64, what: &str) {
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        let w = devs[0].call("wait_op", json!({"ticket": ticket, "timeout_ms": 100}));
        assert_ne!(w["ok"], json!(false), "{what} failed: {w}\n{}", devs[0].context());
        if w["done"] == json!(true) {
            return;
        }
        if Instant::now() >= end {
            let st = devs[0].status();
            panic!("{what} did not end; status {st}\n{}", devs[0].context());
        }
        drive_on(relays, devs, 30_000, Duration::from_secs(10), what, |_, _, _| true);
        for r in relays.iter_mut() {
            r.advance_clock(30_000);
        }
        for c in devs.iter_mut() {
            c.clock_advance(30_000);
            let since = c.wait(0, 0)["any"].as_u64().unwrap_or(0);
            c.wait(since, 50);
        }
    }
}

/// Part 3 (`engine.md` §28.3; `relay.md` §12.6, §12.7): the desk moves the
/// board to a second standby with its own create secret (`door`, `fence`,
/// `seed`, `seed-tail`); the laptop types the move code; the phone, away
/// during the move, follows the address once the old relay is gone; all
/// converge on the new relay, and the old one is fenced.
#[test]
fn move_board() {
    let mut old = Standby::start();
    let mut new = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut old);
    let mut phone = start(dir.path(), "phone");
    align(&mut old, &mut [&mut desk, &mut laptop, &mut phone]);
    pair(&mut desk, &mut phone, "phone");
    for i in 0..100 {
        desk.submit(notes(i));
    }
    // A usable snapshot: the move seeds from one (§28.3 stage 3).
    drive(&mut old, &mut [&mut desk, &mut laptop, &mut phone], 3_600_000, Duration::from_secs(120), "edits and a snapshot", {
        let mut n = 0;
        move |r, s, _| {
            n += 1;
            all_converged(s) && !blobs(r, 1).is_empty() && n > 30
        }
    });
    let gap = old.now_ms() - new.now_ms();
    new.advance_clock(gap);
    let before = text(&desk.board().canonical);

    // The phone is away from here on: its clock and polls stand still.
    let ticket = desk.call_ok("move_board", json!({"host": new.url(), "create_secret": new.create_secret()}))["ticket"]
        .as_u64()
        .expect("a ticket");
    wait_op(&mut [&mut old, &mut new], &mut [&mut desk, &mut laptop], ticket, "the move");
    let m = desk.call_ok("move_status", json!({}));
    let code = m["code"].as_str().unwrap_or_else(|| panic!("a move code: {}", crate::harness::redact(&m))).to_string();
    assert_eq!(m["old_relay_answered"], json!(true), "{}", crate::harness::redact(&m));
    let rb = relay_board(&old);
    assert_eq!(rb["fence_host"], json!(new.host()), "the old relay is fenced to the new: {rb}");
    assert_eq!(relay_host(&desk.status()), new.host(), "the desk is on the new relay");

    // The laptop saw the `Fence`; it types the code.
    let s = drive_on(&mut [&mut old, &mut new], &mut [&mut laptop], 30_000, Duration::from_secs(60), "the laptop's banner", |_, s, _| {
        !s[0]["engine"]["moving"].is_null()
    });
    assert!(s[0]["engine"]["banners"].as_array().is_some_and(|b| b.iter().any(|x| x["kind"] == json!("Moved"))), "{}", s[0]);
    let wrong = laptop.call("enter_move_code", json!({"text": "not the code"}));
    assert_eq!(wrong["ok"], json!(false), "{wrong}");
    laptop.call_ok("enter_move_code", json!({"text": code}));
    desk.submit(notes(500));
    drive_on(&mut [&mut new, &mut old], &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "desk and laptop on the new relay", |_, s, b| {
        all_converged(s) && s.iter().all(|x| relay_host(x) == new_host(x, s)) && b.iter().all(|t| t.contains("note 500"))
    });
    assert_eq!(relay_host(&laptop.status()), new.host());

    // The old relay is gone; the phone follows the address with the code.
    old.stop();
    align(&mut new, &mut [&mut desk, &mut laptop, &mut phone]);
    let address = desk.status()["relay_address"].as_str().expect("the new address").to_string();
    let t = phone.call_ok("follow_address", json!({"address": address, "code": code}))["ticket"].as_u64().expect("a ticket");
    wait_op(&mut [&mut new], &mut [&mut phone, &mut desk, &mut laptop], t, "follow_address");
    laptop.submit(notes(600));
    drive(&mut new, &mut [&mut desk, &mut laptop, &mut phone], 30_000, Duration::from_secs(90), "three on the new relay", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("note 600"))
    });
    assert_eq!(relay_host(&phone.status()), new.host());
    assert!(before.contains("note 99"));
    for d in [&mut desk, &mut laptop, &mut phone] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// `engine.md` §28.3 stage 2, ENG-MOVE-011 (desktop notes b3-4): a move
/// whose old relay is gone waits in stage 2 until the user says so; after
/// `old_relay_gone` it seeds the new relay and ends there, the old relay
/// not having answered.
#[test]
fn move_after_the_old_relay_is_gone() {
    let mut old = Standby::start();
    let mut new = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut old);
    for i in 0..20 {
        desk.submit(notes(i));
    }
    drive(&mut old, &mut [&mut desk, &mut laptop], 3_600_000, Duration::from_secs(120), "edits and a snapshot", {
        let mut n = 0;
        move |r, s, _| {
            n += 1;
            all_converged(s) && !blobs(r, 1).is_empty() && n > 30
        }
    });
    let gap = old.now_ms() - new.now_ms();
    new.advance_clock(gap);
    let before = text(&desk.board().canonical);
    old.stop();
    // The desk has seen its relay stop answering (a move begun while its
    // session still looks live fences through the old relay first: finding
    // O-1 of the report).
    drive_on(&mut [&mut new], &mut [&mut desk], 30_000, Duration::from_secs(60), "the old relay is unreachable", |_, s, _| {
        !matches!(s[0]["engine"]["session"].as_str(), Some("live" | "reconciling"))
    });
    let ticket = desk.call_ok("move_board", json!({"host": new.url(), "create_secret": new.create_secret()}))["ticket"]
        .as_u64()
        .expect("a ticket");
    // It waits: the old relay never answers.
    drive_on(&mut [&mut new], &mut [&mut desk], 30_000, Duration::from_secs(30), "the move waits", {
        let mut n = 0;
        move |_, _, _| {
            n += 1;
            n > 10
        }
    });
    let w = desk.call_ok("wait_op", json!({"ticket": ticket, "timeout_ms": 0}));
    assert_eq!(w["done"], json!(false), "the move waits for the old relay: {w}");
    let ops = desk.call_ok("ops", json!({}));
    assert!(ops.to_string().contains("\"stage\":2") || ops.to_string().contains("\"stage\":1"), "in stage 2 at most: {ops}");
    desk.call_ok("old_relay_gone", json!({}));
    wait_op(&mut [&mut new], &mut [&mut desk], ticket, "the move after old_relay_gone");
    let m = desk.call_ok("move_status", json!({}));
    assert_eq!(m["old_relay_answered"], json!(false), "{}", crate::harness::redact(&m));
    assert_eq!(relay_host(&desk.status()), new.host(), "the desk is on the new relay");
    drive_on(&mut [&mut new], &mut [&mut desk], 30_000, Duration::from_secs(60), "synced on the new relay", |_, s, _| synced(&s[0], None));
    assert_eq!(text(&desk.board().canonical), before, "the board carried over");
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

/// The relay host of the first device: all on one.
fn new_host<'a>(_x: &Value, s: &'a [Value]) -> &'a str {
    relay_host(&s[0])
}


/// Part 4a (`engine.md` §28.7, ENG-OPS-010; fit f6-8): `CloseBoard` alone.
/// The desk closes its board with one `Fence` naming another board's relay
/// and door (`relay.md` §12.6); the operation ends once the `Fence` is in its
/// log, the old relay is fenced, and the laptop of the old board sees it.
#[test]
fn close_board_alone() {
    let mut standby = Standby::start();
    let other = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut standby);
    let mut far = start(dir.path(), "far");
    let target = create(&mut far, &other, "far");
    let ticket = desk.call_ok("close_board", json!({"address": target}))["ticket"].as_u64().expect("a ticket");
    // Without a clock step: the close needs no poll to end (finish_create waits on it, §18.6).
    let w = desk.call("wait_op", json!({"ticket": ticket, "timeout_ms": 5_000}));
    if w["done"] != json!(true) {
        wait_op(&mut [&mut standby], &mut [&mut desk, &mut laptop], ticket, "CloseBoard");
    }
    let rb = relay_board(&standby);
    assert_eq!(rb["fence_host"], json!(other.host()), "the old relay is fenced to the new board's relay: {rb}");
    let s = drive(&mut standby, &mut [&mut laptop], 30_000, Duration::from_secs(60), "the laptop sees the Fence", |_, s, _| {
        !s[0]["engine"]["moving"].is_null()
    });
    assert!(s[0]["engine"]["banners"].as_array().is_some_and(|b| b.iter().any(|x| x["kind"] == json!("Moved"))), "{}", s[0]);
    let m = desk.call_ok("move_status", json!({}));
    assert!(m["code"].is_string(), "the desk shows the move code of the close");
    for d in [&mut desk, &mut laptop, &mut far] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// Part 4b (device.md §18.6, DEV-CREATE-006; `engine.md` §28.7): reset trust
/// whole. The desk starts a new board from its confirmed state on another
/// relay (on the same relay the follower never learns the board was closed:
/// finding f7-5), closes the old board with one `Fence` naming it, and activates the
/// new identity; the laptop of the old board sees the `Fence` and re-pairs
/// into the new board (§18.4); both converge on the carried board.
#[test]
fn reset_trust_whole() {
    let mut standby = Standby::start();
    let mut fresh = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(dir.path(), &mut standby);
    desk.submit(json!({"op": "add", "name": "Carried over"}));
    drive(&mut standby, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(60), "the edit", |r, s, b| {
        caught_up(r, s) && b.iter().all(|t| t.contains("Carried over"))
    });
    let before = desk.board();
    let old_address = desk.status()["relay_address"].as_str().unwrap().to_string();

    let gap = standby.now_ms() - fresh.now_ms();
    fresh.advance_clock(gap);
    desk.call_ok("reset_trust", json!({"relay": fresh.url(), "create_secret": fresh.create_secret(), "name": "desk"}));
    let sheet = desk.sheet();
    desk.confirm_sheet(&sheet.sheet);
    let a = desk.call_ok("finish_create", json!({"clock_step_ms": 2_000}));
    let address = a["address"].as_str().expect("the new address").to_string();
    assert_ne!(address, old_address, "a new board");
    align(&mut standby, &mut [&mut desk, &mut laptop]);
    let gap = standby.now_ms() - fresh.now_ms();
    fresh.advance_clock(gap);
    drive_on(&mut [&mut fresh, &mut standby], &mut [&mut desk], 30_000, Duration::from_secs(60), "the new board", |_, s, _| synced(&s[0], None));
    let after = desk.board();
    assert_eq!(after.canonical, before.canonical, "the confirmed board, unchanged");
    let ids = desk.call_ok("identities", json!({}));
    assert_eq!(ids["identities"].as_array().map(Vec::len), Some(2), "the old identity stays: {ids}");

    // The old board is closed: its relay fenced, the laptop told.
    let s = drive(&mut standby, &mut [&mut laptop], 30_000, Duration::from_secs(60), "the laptop sees the Fence", |_, s, _| {
        !s[0]["engine"]["moving"].is_null()
    });
    assert!(s[0]["engine"]["banners"].as_array().is_some_and(|b| b.iter().any(|x| x["kind"] == json!("Moved"))), "{}", s[0]);

    // The laptop follows the Fence with the close's move code, finds it is
    // not a member there, and re-pairs into the new board.
    let m = desk.call_ok("move_status", json!({}));
    let code = m["code"].as_str().expect("the close's move code (§28.7)").to_string();
    laptop.call_ok("enter_move_code", json!({"text": code}));
    // Its login there is refused (`relay/unauthorized`): the stop `Closed` (§11.9).
    let s = drive_on(&mut [&mut fresh, &mut standby], &mut [&mut laptop], 30_000, Duration::from_secs(60), "the laptop finds the board closed", |_, s, _| {
        s[0]["engine"]["stops"].as_array().is_some_and(|x| x.iter().any(|k| k == "Closed"))
    });
    assert!(s[0]["engine"]["stop_actions"].as_array().is_some_and(|x| x.iter().any(|k| k == "RePair")), "{}", s[0]);
    let sheet = desk.pair_start();
    laptop.call_ok("re_pair", json!({"address": sheet.address, "code": sheet.code, "name": "laptop again"}));
    let (se, _) = crate::first_sync::settle_both(&mut desk, &mut laptop, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    laptop.join_sas(se["pairing"]["sas"].as_str().unwrap());
    desk.pair_confirm();
    crate::first_sync::settle_both(&mut desk, &mut laptop, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    align(&mut fresh, &mut [&mut desk, &mut laptop]);
    laptop.submit(json!({"op": "add", "name": "On the new board"}));
    drive(&mut fresh, &mut [&mut desk, &mut laptop], 30_000, Duration::from_secs(90), "both on the new board", |_, s, b| {
        all_converged(s) && b.iter().all(|t| t.contains("Carried over") && t.contains("On the new board"))
    });
    assert_eq!(desk.status()["relay_address"], json!(address));
    for d in [&mut desk, &mut laptop] {
        assert_eq!(d.shutdown(), 0);
    }
}

/// `engine.md` §29.4 over the real wire: the relay holds a key that no entry
/// names, as a member's own `register` leaves it. The desk asks for the rows,
/// revokes that one, tells its user, and leaves its own alone.
#[test]
fn a_key_the_board_does_not_have_is_removed_at_the_relay() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = Ctl::start_in(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    drive(&mut standby, &mut [&mut desk], 30_000, Duration::from_secs(60), "genesis", |_, s, _| synced(&s[0], None));
    let board = desk.status()["engine"]["board_id"].as_str().map(str::to_owned);
    let board = board.unwrap_or_else(|| standby.query(None, "SELECT board_id FROM board")[0]["board_id"].as_str().unwrap().to_owned());
    standby.stop();
    standby.change(
        &board,
        "INSERT INTO devices (dev, sign_pk, role, state, gen, last_ctr, last_seq, app_day, app_count, added_at, wraps) \
         VALUES (x'6b6b6b6b6b6b6b6b6b6b6b6b6b6b6b6b', x'6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c', 1, 1, 1, 0, 0, 0, 0, 0, NULL)",
    );
    standby.restart();
    let state = |s: &Standby, ghost: bool| -> Vec<i64> {
        let rows = s.query(None, "SELECT dev, role, state FROM devices");
        let mine = |r: &&Value| r["role"] == json!(1) && (r["dev"] == json!("6b".repeat(16))) == ghost;
        rows.iter().filter(mine).map(|r| r["state"].as_i64().unwrap()).collect()
    };
    assert_eq!(state(&standby, true), [1], "the key is taken");
    let told = |st: &Value| st["engine"]["alarms"].as_array().is_some_and(|a| a.iter().any(|x| x["code"] == json!("engine/stray_device")));
    drive(&mut standby, &mut [&mut desk], 1_800_000, Duration::from_secs(90), "the key removed, the user told", |s, st, _| {
        synced(&st[0], None) && state(s, true) == [2] && told(&st[0])
    });
    assert_eq!(state(&standby, false), [1], "the desk's own stays");
}

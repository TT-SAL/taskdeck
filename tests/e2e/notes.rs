//! The notes draft in synced mode (device.md §17.6): two devices with the
//! real core and seal, through the standby. The draft is flushed 30,000 ms
//! after its first unflushed change and kept until its entry is applied
//! (DEV-FACADE-005); a `set_notes` from `submit` becomes the draft
//! (DEV-FACADE-008); a `core/notes_stale` refusal of this device's flush
//! opens the merge and stops the flushes until `resolve_notes`
//! (DEV-FACADE-006); `shutdown` flushes the draft and `draft.tdk` brings it
//! back at the next start. One flush is on its way at a time, and the typing
//! kept meanwhile is saved once it is applied, or written to `draft.tdk`
//! while it waits (DEV-FACADE-012).

use crate::first_sync::{converged, create, pairing, restart, settle, settle_both, start, synced, text};
use crate::harness::{Ctl, Standby};
use serde_json::{Value, json};

fn draft(c: &mut Ctl) -> Value {
    c.call_ok("notes_draft", json!({}))["draft"].clone()
}

fn merge(c: &mut Ctl) -> Value {
    c.call_ok("notes_merge", json!({}))["merge"].clone()
}

fn set_draft(c: &mut Ctl, text: &str) {
    c.call_ok("set_notes_draft", json!({"text": text}));
}

/// `settle` at a pace the relay's clock can follow: one second of the
/// device's clock a step and at least 20 ms of real time between steps, so at
/// most 50 s of it a real second. Its clock never runs an hour ahead of the
/// relay within the minute, where the engine composes nothing (`engine.md`
/// §27.2). `settle` moves it on at every change the device publishes; on CI
/// that spun about a thousand steps a second, and a save to be composed
/// during the settle was held back.
fn settle_paced(dev: &mut Ctl, what: &str, mut done: impl FnMut(&Value, &str) -> bool) -> Value {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let s = dev.status();
        let board = if s["mode"] == json!("synced") { text(&dev.board().canonical) } else { String::new() };
        if done(&s, &board) {
            return s;
        }
        assert!(std::time::Instant::now() < end, "{what}: not reached in 60s; last status {s}\n{}", dev.context());
        std::thread::sleep(std::time::Duration::from_millis(20));
        dev.clock_advance(1_000);
        let since = dev.wait(0, 0)["any"].as_u64().unwrap_or(0);
        dev.wait(since, 100);
    }
}

/// The confirmed board's notes contain `t`.
fn holds(board: &str, t: &str) -> bool {
    board.contains(&format!("\"notes\":\"{t}\""))
}

/// Device A creates a board, device B pairs with it; both converge.
fn two_devices(standby: &Standby, dir: &std::path::Path) -> (Ctl, Ctl) {
    let mut desk = start(dir, "desk");
    create(&mut desk, standby, "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    let mut laptop = start(dir, "laptop");
    let sheet = desk.pair_start();
    laptop.join(&sheet.address, &sheet.code, "laptop");
    let (sd, _) = settle_both(&mut desk, &mut laptop, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    let digits = sd["pairing"]["sas"].as_str().expect("digits").to_string();
    laptop.join_sas(&digits);
    desk.pair_confirm();
    settle_both(&mut desk, &mut laptop, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    settle_both(&mut desk, &mut laptop, 30_000, "both hold the board", |a, _, b, _| converged(a, b));
    (desk, laptop)
}

#[test]
fn the_notes_draft_in_synced_mode() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(&standby, dir.path());

    // DEV-FACADE-005: typing makes one save, 30,000 ms after the first change.
    set_draft(&mut desk, "first");
    desk.clock_advance(10_000);
    set_draft(&mut desk, "first notes");
    assert_eq!(draft(&mut desk)["text"], json!("first notes"));
    assert_eq!(draft(&mut desk)["base_rev"], json!(0));
    desk.clock_advance(19_000);
    let s = desk.status();
    assert_eq!(s["engine"]["queued"], json!(0), "not flushed before 30,000 ms: {s}");
    desk.clock_advance(1_000);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let flushed = |s: &Value| s["engine"]["queued"].as_u64().unwrap_or(0) > 0 || s["engine"]["head"]["seq"].as_u64() > Some(4);
    let mut s = desk.status();
    while !flushed(&s) && std::time::Instant::now() < end {
        let since = desk.wait(0, 0)["any"].as_u64().unwrap_or(0);
        desk.wait(since, 100);
        s = desk.status();
    }
    assert!(flushed(&s), "flushed at 30,000 ms: {s}");
    // The draft stays until its entry is applied; then it ends.
    assert_eq!(draft(&mut desk)["text"], json!("first notes"));
    settle_both(&mut desk, &mut laptop, 30_000, "the first notes on both", |a, ba, b, bb| {
        converged(a, b) && holds(ba, "first notes") && holds(bb, "first notes")
    });
    assert!(draft(&mut desk).is_null(), "applied: the draft ends");

    // DEV-FACADE-008: a `set_notes` from `submit` is the draft until applied.
    desk.submit(json!({"op": "set_notes", "text": "from submit"}));
    let d = draft(&mut desk);
    assert_eq!((d["text"].clone(), d["base_rev"].clone()), (json!("from submit"), json!(1)), "{d}");
    settle_both(&mut desk, &mut laptop, 30_000, "from submit on both", |a, ba, b, bb| {
        converged(a, b) && holds(ba, "from submit") && holds(bb, "from submit")
    });
    assert!(draft(&mut desk).is_null());

    // DEV-FACADE-006: the desk saves first; the laptop, which has not read
    // it, saves against the older base, and its entry is refused with
    // `core/notes_stale`: the merge opens and nothing is sent again.
    set_draft(&mut desk, "desk wins");
    assert!(desk.call_ok("flush_notes_draft", json!({}))["submitted"].is_object());
    settle(&mut desk, 30_000, "the desk's save", |s, b| synced(s, None) && holds(b, "desk wins"));
    set_draft(&mut laptop, "laptop loses");
    assert!(laptop.call_ok("flush_notes_draft", json!({}))["submitted"].is_object());
    let mut m = Value::Null;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while m.is_null() && std::time::Instant::now() < end {
        laptop.clock_advance(30_000);
        desk.clock_advance(30_000);
        let since = laptop.wait(0, 0)["any"].as_u64().unwrap_or(0);
        laptop.wait(since, 100);
        m = merge(&mut laptop);
    }
    assert_eq!(m["mine"], json!("laptop loses"), "{m}\n{}", laptop.context());
    assert_eq!(m["theirs"], json!("desk wins"));
    assert_eq!(m["current_rev"], json!(3));
    assert!(laptop.call_ok("flush_notes_draft", json!({}))["submitted"].is_null(), "no flush while the merge is open");
    let r = laptop.call_ok("resolve_notes", json!({"text": "merged"}));
    assert!(r["provisional_seq"].is_u64(), "{r}");
    settle_both(&mut desk, &mut laptop, 30_000, "the merge on both", |a, ba, b, bb| {
        converged(a, b) && holds(ba, "merged") && holds(bb, "merged")
    });
    assert!(merge(&mut laptop).is_null());
    assert!(draft(&mut laptop).is_null());

    // §17.2: shutdown flushes the draft; draft.tdk brings it back and the
    // entry, durable in the outbox, is applied after the restart.
    set_draft(&mut desk, "at exit");
    let wall = desk.clock_advance(0);
    assert_eq!(desk.shutdown(), 0);
    restart(&mut desk, wall);
    assert_eq!(draft(&mut desk)["text"], json!("at exit"), "draft.tdk read at open");
    settle(&mut desk, 30_000, "the draft at exit", |s, b| synced(s, None) && holds(b, "at exit"));
    assert!(draft(&mut desk).is_null());
    let b = text(&desk.board().canonical);
    assert!(holds(&b, "at exit"));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

/// The owner's notes stopped saving on the 2.0.0 desktop (16 Dec 2026):
/// typing on while a save was on its way left the draft on its first base,
/// so the next save was this device's own `core/notes_stale`. The merge
/// opened against the device's own earlier save, and nothing was saved
/// again. Two saves in a row from one device work (`core.md` §10.5;
/// DEV-FACADE-012).
#[test]
fn typing_on_while_a_save_is_on_its_way_is_saved_too() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    set_draft(&mut desk, "one");
    assert!(desk.call_ok("flush_notes_draft", json!({}))["submitted"].is_object(), "the first save goes out");
    // Typed before the first save is applied; the notepad loses focus again.
    set_draft(&mut desk, "one two");
    let second = desk.call("flush_notes_draft", json!({}));
    assert_eq!(second["ok"], json!(true), "the device's own first save is no conflict: {second}\n{}", desk.context());
    // The second save is composed during the settle: paced (`settle_paced`).
    settle_paced(&mut desk, "both saves applied", |s, b| synced(s, None) && holds(b, "one two"));
    assert!(merge(&mut desk).is_null(), "no merge on the device's own saves");
    assert!(draft(&mut desk).is_null(), "the draft ends once its text is on the board");
    assert_eq!(desk.shutdown(), 0);
}

/// The owner's relay runs on a laptop that is often off. Notes written in
/// two sittings while it is unreachable, and the app closed in between, are
/// all on the board once it is back: no merge, and the newest text is the
/// one kept on disk (DEV-FACADE-005, DEV-FACADE-012).
#[test]
fn notes_written_in_two_sittings_while_the_relay_is_off_arrive_when_it_is_back() {
    let mut standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    create(&mut desk, &standby, "desk");
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    standby.stop();
    set_draft(&mut desk, "monday");
    assert!(desk.call_ok("flush_notes_draft", json!({}))["submitted"].is_object(), "the first save waits for the relay");
    set_draft(&mut desk, "monday tuesday");
    let second = desk.call("flush_notes_draft", json!({}));
    assert_eq!(second["ok"], json!(true), "the device's own waiting save is no conflict: {second}\n{}", desk.context());
    for _ in 0..3 {
        desk.clock_advance(30_000);
        let since = desk.wait(0, 0)["any"].as_u64().unwrap_or(0);
        desk.wait(since, 100);
    }
    assert!(merge(&mut desk).is_null(), "no merge while the relay is off: {}", merge(&mut desk));
    assert_eq!(draft(&mut desk)["text"], json!("monday tuesday"));

    // Closed and opened again before the relay is back: the newest text.
    let wall = desk.clock_advance(0);
    assert_eq!(desk.shutdown(), 0);
    restart(&mut desk, wall);
    assert_eq!(draft(&mut desk)["text"], json!("monday tuesday"), "the newest text is the one on disk");

    standby.restart();
    // The save after the waiting one is composed during the settle: paced
    // (`settle_paced`; in 30 s steps on CI the old save landed and the new one
    // was held back).
    settle_paced(&mut desk, "the relay is back", |s, b| synced(s, None) && holds(b, "monday tuesday"));
    assert!(merge(&mut desk).is_null(), "no merge: {}", merge(&mut desk));
    assert!(draft(&mut desk).is_null(), "the draft ends once its text is on the board");
    assert_eq!(desk.shutdown(), 0);
}

/// While the merge is open the notepad still takes typing; that text is
/// kept on disk, so closing the app does not lose it (DEV-FACADE-005: the
/// draft is kept until its entry is applied or the user discards it;
/// DEV-FACADE-012).
#[test]
fn typing_while_the_merge_is_open_survives_a_restart() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let (mut desk, mut laptop) = two_devices(&standby, dir.path());

    set_draft(&mut desk, "desk wins");
    assert!(desk.call_ok("flush_notes_draft", json!({}))["submitted"].is_object());
    settle(&mut desk, 30_000, "the desk's save", |s, b| synced(s, None) && holds(b, "desk wins"));
    set_draft(&mut laptop, "laptop loses");
    assert!(laptop.call_ok("flush_notes_draft", json!({}))["submitted"].is_object());
    let mut m = Value::Null;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while m.is_null() && std::time::Instant::now() < end {
        laptop.clock_advance(30_000);
        desk.clock_advance(30_000);
        let since = laptop.wait(0, 0)["any"].as_u64().unwrap_or(0);
        laptop.wait(since, 100);
        m = merge(&mut laptop);
    }
    assert_eq!(m["mine"], json!("laptop loses"), "{m}\n{}", laptop.context());

    // Typed on in the notepad while the merge waits, then the app closes.
    set_draft(&mut laptop, "laptop loses, and a line more");
    let wall = laptop.clock_advance(0);
    assert_eq!(laptop.shutdown(), 0);
    restart(&mut laptop, wall);
    let m = merge(&mut laptop);
    assert_eq!(m["mine"], json!("laptop loses, and a line more"), "the typing is on disk: {m}\n{}", laptop.context());
    assert_eq!(m["theirs"], json!("desk wins"));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

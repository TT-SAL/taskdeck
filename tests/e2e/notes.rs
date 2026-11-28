//! The notes draft in synced mode (device.md §17.6): two devices with the
//! real core and seal, through the standby. The draft is flushed 30,000 ms
//! after its first unflushed change and kept until its entry is applied
//! (DEV-FACADE-005); a `set_notes` from `submit` becomes the draft
//! (DEV-FACADE-008); a `core/notes_stale` refusal of this device's flush
//! opens the merge and stops the flushes until `resolve_notes`
//! (DEV-FACADE-006); `shutdown` flushes the draft and `draft.tdk` brings it
//! back at the next start.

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

//! "Create board from this folder" end to end (device.md §18.1, §18.2;
//! `engine.md` V2 S10 in small): a desk whose data folder is a copy of a
//! legacy fixture folder creates a board from it, with the genesis snapshot
//! of the imported board (`seal.md` §20.4) uploaded at the creation; a
//! laptop pairs; both hold the imported items, and the genesis board's
//! SHA-256 is the one `import_check` gives for the same folder.

use std::path::Path;

use crate::first_sync::{converged, pairing, settle, settle_both, synced, text};
use crate::harness::{Ctl, CtlOptions, Source, Standby};
use serde_json::json;
use sha2::Digest as _;

/// The fixture folder whose plain files the desk starts with.
const FIXTURE: &str = "../../fixtures/legacy-main/small";

fn copy_files(from: &Path, to: &Path) {
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_file() {
            std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}

fn unhex(h: &str) -> Vec<u8> {
    (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex")).collect()
}

fn sha256_hex(b: &[u8]) -> String {
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// device.md §18.1 with `source = ThisFolder`, §18.2 (DEV-CREATE-004,
/// DEV-CREATE-005), §17.12 `import_check`.
#[test]
fn a_board_created_from_this_folder_pairs() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let opts = CtlOptions::in_dir(dir.path(), "desk");
    let data = opts.data.clone();
    copy_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE), &data);
    // The dry run: the report and the genesis bytes' SHA-256, the same twice.
    let check = taskdeck_device::import_check(&data).expect("the fixture imports");
    assert_eq!(taskdeck_device::import_check(&data).expect("again").genesis_sha256, check.genesis_sha256);

    let mut desk = Ctl::start(opts);
    assert_eq!(desk.status()["mode"], json!("local_only"));
    desk.create(standby.url(), standby.create_secret(), Source::This, "desk");
    // fit f6-9: the import is taken; an edit now would change the files set
    // aside at the end, in neither board: refused until the flow ends.
    let refused = desk.call("submit", json!({"intent": {"op": "add", "name": "During the create"}}));
    assert_eq!(refused["ok"], json!(false), "{refused}");
    assert_eq!(refused["error"], json!("device/create_in_progress"), "{refused}");
    let sheet = desk.sheet();
    desk.confirm_sheet(&sheet.sheet);
    let address = desk.finish_create();
    assert_eq!(address, sheet.address);
    let s = settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));
    assert_eq!(s["mode"], json!("synced"));

    // The genesis board is the import, byte for byte.
    let genesis = desk.board();
    assert_eq!(sha256_hex(&unhex(&genesis.canonical)), check.genesis_sha256, "the genesis hash is import_check's");
    let board = text(&genesis.canonical);
    assert!(board.contains("Fixture task, severity 0"), "the imported items: {board}");

    // §18.2: the plain files moved into `pre-sync-<stamp>/`, the two the
    // desktop reads copied there and kept.
    let names = |d: &Path| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    };
    let left = names(&data);
    let aside: Vec<&String> = left.iter().filter(|n| n.starts_with("pre-sync-")).collect();
    assert_eq!(aside.len(), 1, "one pre-sync folder: {left:?}");
    let aside = data.join(aside[0]);
    for f in ["read_at_startup.json", "archived.jsonl", "notepad_text.json"] {
        assert!(!left.contains(&f.to_string()), "{f} moved: {left:?}");
        assert!(aside.join(f).exists(), "{f} in the pre-sync folder");
    }
    for f in ["userconfig.toml", "colorschemes.json"] {
        assert!(left.contains(&f.to_string()) && aside.join(f).exists(), "{f} copied");
    }

    // §18.2 (fit f4-14, desktop b4-3): the status names the folder until the
    // user acknowledges it, across a restart; then never again.
    let folder = aside.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(desk.status()["set_aside"], json!(folder), "the status names the folder");
    assert_eq!(desk.shutdown(), 0);
    desk.restart();
    settle(&mut desk, 30_000, "after a restart", |s, _| synced(s, None));
    assert_eq!(desk.status()["set_aside"], json!(folder), "still named after a restart");
    desk.call_ok("ack_set_aside", json!({}));
    assert!(desk.status().get("set_aside").is_none(), "acknowledged");
    assert_eq!(desk.shutdown(), 0);
    desk.restart();
    settle(&mut desk, 30_000, "after a second restart", |s, _| synced(s, None));
    assert!(desk.status().get("set_aside").is_none(), "acknowledged for good");

    // A laptop pairs and holds the same board.
    let mut laptop = crate::first_sync::start(dir.path(), "laptop");
    let ps = desk.pair_start();
    laptop.join(&ps.address, &ps.code, "laptop");
    let (sd, _) = settle_both(&mut desk, &mut laptop, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    let digits = sd["pairing"]["sas"].as_str().expect("the digits").to_string();
    laptop.join_sas(&digits);
    desk.pair_confirm();
    settle_both(&mut desk, &mut laptop, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop holds the board", |a, _, b, _| converged(a, b));
    // The two reads are not one instant: an entry sequenced between them (a
    // beat) can move one device's state hash (TT-SAL/taskdeck#87). Read both
    // again, settled at one head, until they agree; a real divergence never does.
    let (mut bd, mut bl) = (desk.board(), laptop.board());
    for _ in 0..20 {
        if bd.state_hash == bl.state_hash {
            break;
        }
        settle_both(&mut desk, &mut laptop, 1_000, "the laptop holds the board", |a, _, b, _| converged(a, b));
        (bd, bl) = (desk.board(), laptop.board());
    }
    assert_eq!(bl.canonical, genesis.canonical, "the laptop holds the imported board unchanged");
    assert_eq!(bl.state_hash, bd.state_hash);
    assert!(text(&bl.canonical).contains("Fixture task, severity 1"));

    // An edit on the laptop reaches the desk beside the imported items.
    laptop.submit(json!({"op": "add", "name": "From the laptop"}));
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop's edit", |a, ba, b, bb| {
        converged(a, b) && ba.contains("From the laptop") && bb.contains("From the laptop")
    });
    assert!(text(&desk.board().canonical).contains("Fixture task, severity 0"));
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

/// device.md §18.1 steps 7 to 10, §18.2 (fit f6-4): a "Create board from
/// this folder" whose process dies after the genesis upload and before the
/// activation resumes to the end after a restart. The source is the one step
/// 7 recorded, not a guess from the files (here changed meanwhile, as an old
/// TaskDeck could): the plain files are set aside exactly once, and a laptop
/// that pairs holds the same board.
#[test]
fn an_interrupted_create_from_this_folder_resumes() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut opts = CtlOptions::in_dir(dir.path(), "desk");
    opts.extra_args = vec!["--abort-at".into(), "create_uploaded".into()];
    let data = opts.data.clone();
    copy_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE), &data);

    let mut desk = Ctl::start(opts);
    desk.create(standby.url(), standby.create_secret(), Source::This, "desk");
    let sheet = desk.sheet();
    desk.confirm_sheet(&sheet.sheet);
    let r = desk.try_call("finish_create", json!({}), std::time::Duration::from_secs(30));
    assert!(r.is_err() || r.as_ref().is_ok_and(|v| v["ok"] != json!(true)), "the process died before the activation: {r:?}");
    let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while desk.is_running() {
        assert!(std::time::Instant::now() < end, "the process did not abort");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    // Meanwhile an old TaskDeck writes the notes; the folder no longer imports to the genesis board.
    std::fs::write(data.join("notepad_text.json"), b"\"Written by an old TaskDeck\"").unwrap();
    desk.restart_with(|o| o.extra_args.clear());
    let s = desk.status();
    assert_eq!(s["mode"], json!("local_only"), "the old mode until the resume: {s}");
    let refused = desk.call("submit", json!({"intent": {"op": "add", "name": "While pending"}}));
    assert_eq!(refused["error"], json!("device/create_in_progress"), "{refused}");
    let resumed = desk.call_ok("resume_create", json!({"create_secret": standby.create_secret()}));
    assert_eq!(resumed["address"], json!(sheet.address));
    let s = settle(&mut desk, 30_000, "the resumed board", |s, _| synced(s, None));
    let genesis = desk.board();
    assert!(text(&genesis.canonical).contains("Fixture task, severity 0"), "the imported items");

    let names: Vec<String> = std::fs::read_dir(&data).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    let aside: Vec<&String> = names.iter().filter(|n| n.starts_with("pre-sync-")).collect();
    assert_eq!(aside.len(), 1, "set aside exactly once: {names:?}");
    assert_eq!(s["set_aside"], json!(aside[0]), "and named");
    for f in ["read_at_startup.json", "archived.jsonl", "notepad_text.json"] {
        assert!(!names.contains(&f.to_string()), "{f} moved: {names:?}");
    }
    assert_eq!(std::fs::read(data.join(aside[0]).join("notepad_text.json")).unwrap(), b"\"Written by an old TaskDeck\"", "kept untouched");

    let mut laptop = crate::first_sync::start(dir.path(), "laptop");
    let ps = desk.pair_start();
    laptop.join(&ps.address, &ps.code, "laptop");
    let (sd, _) = settle_both(&mut desk, &mut laptop, 2_000, "the six digits", |a, _, b, _| {
        pairing(a) == "show_sas" && pairing(b) == "ask_sas"
    });
    laptop.join_sas(sd["pairing"]["sas"].as_str().expect("the digits"));
    desk.pair_confirm();
    settle_both(&mut desk, &mut laptop, 2_000, "the join", |a, _, b, _| pairing(a) == "done" && pairing(b) == "done");
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop holds the board", |a, _, b, _| converged(a, b));
    // As in the test above: the two reads are not one instant; read both
    // again, settled at one head, until they agree (a real divergence never does).
    let (mut bd, mut bl) = (desk.board(), laptop.board());
    for _ in 0..20 {
        if bd.state_hash == bl.state_hash {
            break;
        }
        settle_both(&mut desk, &mut laptop, 1_000, "the laptop holds the board", |a, _, b, _| converged(a, b));
        (bd, bl) = (desk.board(), laptop.board());
    }
    assert_eq!(bl.canonical, genesis.canonical, "the same board");
    assert_eq!(bl.state_hash, bd.state_hash);
    assert_eq!(desk.shutdown(), 0);
    assert_eq!(laptop.shutdown(), 0);
}

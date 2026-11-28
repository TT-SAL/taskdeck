//! `TaskDeck --import-check <folder>` (SYNC.md §9 step 4, `device.md` §18.2)
//! on every legacy fixture: `fixtures/boards/*`, `fixtures/legacy-main/*`
//! and `fixtures/legacy-other/*`, read from the path and never edited. The
//! binary itself runs, with no window.
//!
//! Each folder passes or fails as expected: `MIGRATION.json` lists the
//! folders of the two older builds and records that today's build opens
//! every one of them, which repairs or ignores what the import refuses; the
//! import's verdicts are `core`'s (`crates/taskdeck-core/tests/import.rs`,
//! `counts_match_today_s_open_of_the_legacy_folders`), so the refusals are
//! named below with their kinds (notes.md b4-2). A passing folder prints
//! the same genesis SHA-256 on a second run; no output holds an item's or
//! a row's name, the notes, or a subscription's name or address
//! (CORE-IMP-003).

use std::path::{Path, PathBuf};
use std::process::Command;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The import's refusals among the fixtures, with the failure's kind as
/// the check prints it; every other folder passes.
const REFUSED: &[(&str, &str)] = &[
    ("boards/dst-edges", "instant_range"),
    ("boards/id-limits", "id_range"),
    ("boards/unreadable", "field_range"),
    ("legacy-main/dst-edges", "instant_range"),
    ("legacy-main/id-limits", "id_range"),
    ("legacy-main/unreadable", "field_range"),
    ("legacy-other/empty", "notes_unreadable"),
];

fn run(folder: &Path) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_TaskDeck"))
        .arg("--import-check")
        .arg(folder)
        .output()
        .expect("TaskDeck runs");
    let text = String::from_utf8(out.stdout).expect("UTF-8 output");
    (out.status.code().expect("an exit code"), text)
}

/// The folders of a set: every subfolder of `fixtures/<set>`.
fn folders(set: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(fixtures().join(set))
        .expect("the set")
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// The board text of a fixture folder: item and row names, the notes (and
/// each of its lines), subscription names and addresses.
fn board_text(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let names = |out: &mut Vec<String>, v: &serde_json::Value| {
        if let Some(n) = v.get("name").and_then(|n| n.as_str()) {
            out.push(n.to_string());
        }
    };
    if let Ok(b) = std::fs::read(dir.join("read_at_startup.json"))
        && let Ok(serde_json::Value::Array(items)) = serde_json::from_slice(&b)
    {
        items.iter().for_each(|v| names(&mut out, v));
    }
    if let Ok(b) = std::fs::read(dir.join("archived.jsonl")) {
        for line in b.split(|c| *c == b'\n') {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(line) {
                names(&mut out, &v);
            }
        }
    }
    if let Ok(b) = std::fs::read(dir.join("subscriptions.json"))
        && let Ok(serde_json::Value::Array(subs)) = serde_json::from_slice(&b)
    {
        for s in &subs {
            names(&mut out, s);
            if let Some(u) = s.get("url").and_then(|u| u.as_str()) {
                out.push(u.to_string());
            }
        }
    }
    if let Ok(b) = std::fs::read(dir.join("notepad_text.json"))
        && let Ok(serde_json::Value::String(notes)) = serde_json::from_slice(&b)
    {
        out.extend(notes.lines().map(str::to_string));
        out.push(notes);
    }
    // Short or numeric strings could match a count or a word of the report
    // by chance; every longer text must be absent.
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| s.chars().count() >= 4 && !s.chars().all(|c| c.is_ascii_digit())).collect()
}

/// CORE-IMP-003, SYNC.md §9 step 4: the check on every legacy fixture.
#[test]
fn the_import_check_on_every_legacy_fixture() {
    let mut seen = 0;
    for set in ["boards", "legacy-main", "legacy-other"] {
        let names = folders(set);
        if set != "boards" {
            // Every folder of the set is one MIGRATION.json lists.
            let listed: serde_json::Value =
                serde_json::from_slice(&std::fs::read(fixtures().join(set).join("MIGRATION.json")).expect("MIGRATION.json"))
                    .expect("JSON");
            let mut boards: Vec<String> =
                listed.as_array().expect("a list").iter().map(|e| e["board"].as_str().expect("board").to_string()).collect();
            boards.sort();
            assert_eq!(boards, names, "{set}: MIGRATION.json lists every folder");
        }
        for name in names {
            let what = format!("{set}/{name}");
            let dir = fixtures().join(set).join(&name);
            let (code, text) = run(&dir);
            let refused = REFUSED.iter().find(|(f, _)| *f == what).map(|(_, kind)| *kind);
            match refused {
                None => {
                    assert_eq!(code, 0, "{what} passes:\n{text}");
                    assert!(text.starts_with("import check passed\n"), "{what}:\n{text}");
                    let hash = text.lines().find_map(|l| l.strip_prefix("genesis sha256: ")).expect("the hash");
                    assert_eq!(hash.len(), 64, "{what}: {hash}");
                    assert!(hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')), "{what}: {hash}");
                    let (code2, again) = run(&dir);
                    assert_eq!((code2, again.as_str()), (0, text.as_str()), "{what}: the report and the hash repeat");
                }
                Some(kind) => {
                    assert_eq!(code, 1, "{what} is refused:\n{text}");
                    assert!(
                        text.starts_with(&format!("import check failed: device/legacy_unreadable ({kind}")),
                        "{what} fails with {kind}:\n{text}"
                    );
                }
            }
            for t in board_text(&dir) {
                assert!(!text.contains(&t), "{what}: the output holds board text {t:?}:\n{text}");
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 6 + 6 + 2, "every legacy fixture is checked");
    // No folder after the flag is a usage error.
    let usage = Command::new(env!("CARGO_BIN_EXE_TaskDeck")).arg("--import-check").output().expect("TaskDeck runs");
    assert_eq!(usage.status.code(), Some(2));
}

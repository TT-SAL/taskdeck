//! The restore drill on a made-up board (SYNC_PLAN.md §6.8 gate; CI's
//! `recovery` job runs it on Linux, Windows and macOS): the `small` fixture
//! board as genesis, three devices, commands, a rotation and a revocation;
//! a nightly file and segments written into a destination folder under the
//! names of device.md §15.3; the `taskdeck-recover` binary checks the typed
//! sheet, verifies the files and restores a local-only data folder, the
//! sheet typed on standard input; the device opens the folder
//! (`import_check`); and the restored state hash is the original's.
//!
//! Every key is a throwaway drawn for the test; the folders are temporary
//! and deleted with it.

mod common;

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use common::busy;
use taskdeck_backup::names::{Date, Month, nightly_name, segment_name};
use taskdeck_core::legacy::{LegacyConfig, LegacyFolder, import};
use taskdeck_recover::hex;

/// Runs the tool with `args`, typing `stdin`; (exit code, stdout, stderr).
fn tool(args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_taskdeck-recover"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the tool starts");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("typed");
    let out = child.wait_with_output().expect("the tool ends");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The seed's characters in any form the output could hold them: the sheet
/// as printed, without its spaces, and each of its 14 groups.
fn holds_seed(text: &str, sheet: &str) -> bool {
    let plain: String = sheet.split_whitespace().collect();
    text.contains(sheet)
        || text.contains(&plain)
        || text.contains(&plain.to_lowercase())
        || text.contains(&plain[..20])
}

/// `coordinates = [lat, lon]` of the folder's `userconfig.toml`.
fn coordinates(dir: &Path) -> Option<[f64; 2]> {
    let text = std::fs::read_to_string(dir.join("userconfig.toml")).ok()?;
    let line = text.lines().find(|l| l.starts_with("coordinates"))?;
    let inner = line.split_once('[')?.1.split_once(']')?.0;
    let (lat, lon) = inner.split_once(',')?;
    Some([lat.trim().parse().ok()?, lon.trim().parse().ok()?])
}

fn read_tree(dir: &Path) -> Vec<u8> {
    let mut all = Vec::new();
    for e in std::fs::read_dir(dir).expect("a folder") {
        let p = e.expect("an entry").path();
        all.extend(std::fs::read(&p).expect("a file"));
    }
    all
}

/// The drill (DEV-BKP-011's offline counterpart: the board id comes from
/// the sheet's relay address alone, RELAY-ADDR-002; SEAL-SHEET-002).
#[test]
fn restore_drill_on_a_made_up_board() {
    let fx = busy();
    let k = fx.seq();
    let (a, x) = (6, k / 2);
    let dest = tempfile::tempdir().expect("a destination");
    let me = fx.dev(0);
    let day = Date::new(2026, 11, 30).expect("a date");
    let month = Month::new(2026, 11).expect("a month");
    let files = [
        (nightly_name(day, a, &me), fx.nightly(0, a)),
        (segment_name(month, a + 1, x, &me), fx.segment(0, a, x)),
        (
            segment_name(month, x + 1, k, &fx.dev(1)),
            fx.segment(1, x, k),
        ),
        (nightly_name(day, k, &me), fx.nightly(0, k)),
    ];
    for (name, bytes) in &files {
        std::fs::write(dest.path().join(name), bytes).expect("written");
    }
    let path = |i: usize| dest.path().join(&files[i].0).to_string_lossy().into_owned();
    let address = fx.address();
    let typed = format!("{}\n", fx.sheet);

    // 1. The retype check: the sheet reads back; the fingerprint and the
    // board id are shown, the seed is not.
    let (c, out, err) = tool(&["check-sheet", "--address", &address], &typed);
    assert_eq!(c, 0, "{out}{err}");
    assert!(out.contains(&fx.rk.public().fingerprint()), "{out}");
    assert!(out.contains(&hex(&fx.board.0)), "{out}");
    assert!(!holds_seed(&out, &fx.sheet) && !holds_seed(&err, &fx.sheet));
    // A typing error is caught by the check characters.
    let mut wrong: Vec<char> = fx.sheet.chars().collect();
    wrong[3] = if wrong[3] == '0' { '1' } else { '0' };
    let wrong: String = wrong.into_iter().collect();
    let (c, _, err) = tool(
        &["check-sheet", "--address", &address],
        &format!("{wrong}\n"),
    );
    assert_eq!(c, 1);
    assert!(err.contains("seal/sheet_check"), "{err}");

    // 2. Verify every file: each verified, with its writer and last control entry.
    let all: Vec<String> = (0..4).map(path).collect();
    let mut args = vec!["verify", "--address", &address];
    args.extend(all.iter().map(String::as_str));
    let (c, out, err) = tool(&args, &typed);
    assert_eq!(c, 0, "{out}{err}");
    assert_eq!(out.matches(": verified: ").count(), 4, "{out}");
    assert!(out.contains("last control entry at seq"), "{out}");
    assert!(!holds_seed(&out, &fx.sheet) && !holds_seed(&err, &fx.sheet));

    // 3. Restore from the older nightly file and the segments.
    let work = tempfile::tempdir().expect("a work folder");
    let restored = work.path().join("TaskDeck restored");
    let restored_s = restored.to_string_lossy().into_owned();
    let (s1, s2) = (path(1), path(2));
    let (c, out, err) = tool(
        &[
            "restore",
            "--address",
            &address,
            "--out",
            &restored_s,
            "--start",
            &path(0),
            &s2,
            &s1,
        ],
        &typed,
    );
    assert_eq!(c, 0, "{out}{err}");
    let want = fx.state_hash_at(k);
    assert!(
        out.contains(&format!(
            "restored to seq {k} with state hash {}",
            hex(&want)
        )),
        "{out}"
    );
    let BackupContent::Nightly {
        state_hash: newest, ..
    } = fx.read(&files[3].1).expect("verifies").content
    else {
        panic!("nightly")
    };
    assert_eq!(newest, want, "the newer nightly file's state hash");
    assert!(!holds_seed(&out, &fx.sheet) && !holds_seed(&err, &fx.sheet));
    assert!(
        !holds_seed(&String::from_utf8_lossy(&read_tree(&restored)), &fx.sheet),
        "the folder holds no seed"
    );

    // 4. The device opens the folder: the dry run of "Create board from this
    // folder" (device.md §18.2), twice the same.
    let check = taskdeck_device::import_check(&restored).expect("import_check");
    assert!(check.report.failure.is_none());
    let again = taskdeck_device::import_check(&restored).expect("import_check");
    assert_eq!(check.genesis_sha256, again.genesis_sha256);
    // The board the folder gives is the original's: the same items, rows,
    // notes, subscriptions and home (DEV-LOCAL-003).
    let read = |f: &str| std::fs::read(restored.join(f)).ok();
    let folder = LegacyFolder {
        read_at_startup: read("read_at_startup.json"),
        archived: read("archived.jsonl"),
        notepad: read("notepad_text.json"),
        subscriptions: read("subscriptions.json"),
        colorschemes: read("colorschemes.json"),
        config: LegacyConfig {
            coordinates: coordinates(&restored),
            selected_colorscheme_id: None,
        },
    };
    let (board, report) = import(&folder);
    let board = board.unwrap_or_else(|| panic!("{:?}", report.failure));
    let names = |b: &taskdeck_core::board::BoardData| {
        let mut v: Vec<(u64, String)> = b.items.iter().map(|i| (i.id, i.name.clone())).collect();
        v.sort();
        v
    };
    assert_eq!(names(&board), names(&fx.state));
    assert_eq!(board.archive.len(), fx.state.archive.len());
    assert_eq!(board.notes, fx.state.notes);
    assert_eq!(board.subscriptions, fx.state.subscriptions);
    assert_eq!(board.home, fx.state.home);
    assert_eq!(board.notes, "the last notes");

    // 5. The output folder must be new or empty: a second restore into it
    // is refused and changes nothing.
    let before = read_tree(&restored);
    let (c, _, err) = tool(
        &[
            "restore",
            "--address",
            &address,
            "--out",
            &restored_s,
            "--start",
            &path(0),
        ],
        &typed,
    );
    assert_eq!(c, 1);
    assert!(err.contains("recovery/output_not_empty"), "{err}");
    assert_eq!(read_tree(&restored), before);

    // 6. The newest nightly file alone restores to the same state hash.
    let alone = work.path().join("alone");
    let (c, out, err) = tool(
        &[
            "restore",
            "--address",
            &address,
            "--out",
            &alone.to_string_lossy(),
            "--start",
            &path(3),
        ],
        &typed,
    );
    assert_eq!(c, 0, "{out}{err}");
    assert!(out.contains(&hex(&want)), "{out}");

    // 7. The address of another board refuses every file.
    let other = common::Fx::new(common::fixture_board("empty")).address();
    let (c, out, _) = tool(&["verify", "--address", &other, &path(0)], &typed);
    assert_eq!(c, 1);
    assert!(out.contains("refused: seal/backup_board"), "{out}");
}

use taskdeck_seal::BackupContent;

/// The tool reads the seed from standard input only: an option that would
/// carry it is unknown, and a line longer than any sheet is refused.
#[test]
fn the_seed_never_comes_from_the_command_line() {
    let fx = busy();
    let address = fx.address();
    let (c, _, err) = tool(
        &["check-sheet", "--address", &address, "--seed", &fx.sheet],
        "",
    );
    assert_eq!(c, 2, "{err}");
    let long = format!("{}\n", "0".repeat(300));
    let (c, _, err) = tool(&["check-sheet", "--address", &address], &long);
    assert_eq!(c, 1);
    assert!(err.contains("seal/sheet_length"), "{err}");
    let (c, _, err) = tool(
        &["check-sheet", "--address", "ftp://relay.example.com/x"],
        &format!("{}\n", fx.sheet),
    );
    assert_eq!(c, 1);
    assert!(err.contains("relay/address"), "{err}");
}

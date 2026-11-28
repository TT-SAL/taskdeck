//! `TaskDeck --import-check <folder>` (SYNC.md §9 step 4, `device.md`
//! §17.12, §18.2): the dry run of "Create board from this folder", with no
//! window. It calls `taskdeck_device::import_check`, which reads the folder
//! and writes nothing, and prints the import report and the SHA-256 of the
//! genesis board's canonical bytes.
//!
//! What it prints is counts, kinds and ids only, never an item's name, the
//! notes, a subscription's name or address, or any other text from the board
//! (CORE-IMP-003). Nor does it print the folder's path.

use std::fmt::Write as _;
use std::path::Path;

use taskdeck_core::legacy::{IdList, ImportReport, ImportWarning};

/// The command-line flag `main` looks for.
pub const FLAG: &str = "--import-check";

/// The process's exit code and what it prints: 0 and the report on
/// success; 1 and the failure's code, kind and ids otherwise.
pub fn run(folder: &Path) -> (i32, String) {
    match taskdeck_device::import_check(folder) {
        Ok(check) => (0, report_text(&check.report, &check.genesis_sha256)),
        Err(e) => {
            // `device/legacy_unreadable` carries the failure's kind and ids in
            // its message (`local::unreadable`): no text from the board.
            let mut out = format!("import check failed: {}", e.code);
            if let Some(m) = &e.message {
                let _ = write!(out, " ({m})");
            }
            out.push('\n');
            (1, out)
        }
    }
}

/// `main`'s entry: the folder after the flag, or a usage line (exit 2).
pub fn run_args(args: &[String]) -> (i32, String) {
    match args {
        [folder] => run(Path::new(folder)),
        _ => (2, format!("usage: TaskDeck {FLAG} <folder>\n")),
    }
}

fn list_name(list: IdList) -> &'static str {
    match list {
        IdList::Items => "items",
        IdList::Archive => "archive",
        IdList::Subscriptions => "subscriptions",
    }
}

fn warning_name(w: ImportWarning) -> &'static str {
    match w {
        ImportWarning::PaletteUnreadable => "palette_unreadable",
        ImportWarning::HomeOutOfRange => "home_out_of_range",
        ImportWarning::NotesOverCap => "notes_over_cap",
    }
}

fn yes_no(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

/// The report of `core.md` §15.4, one line per field, then the hash.
pub fn report_text(r: &ImportReport, genesis_sha256: &str) -> String {
    let mut out = String::from("import check passed\n");
    let _ = writeln!(out, "items: {} tasks, {} events, {} routines", r.items_task, r.items_event, r.items_routine);
    let _ = writeln!(out, "blocks: {}", r.blocks);
    let _ = writeln!(out, "archive rows: {}", r.archive_rows);
    let _ = writeln!(out, "unreadable archive lines: {}", r.unreadable_lines);
    let _ = writeln!(out, "subscriptions: {}", r.subscriptions);
    let _ = writeln!(out, "notes scalars: {}", r.notes_scalars);
    let _ = writeln!(out, "palette set: {}", yes_no(r.palette_set));
    let _ = writeln!(out, "home place set: {}", yes_no(r.home_set));
    let renumbered: Vec<String> =
        r.renumbered.iter().map(|n| format!("{} {} -> {}", list_name(n.list), n.old, n.new)).collect();
    let _ = writeln!(out, "renumbered: {}", if renumbered.is_empty() { "none".into() } else { renumbered.join(", ") });
    let both: Vec<String> = r.live_and_archived.iter().map(u64::to_string).collect();
    let _ = writeln!(out, "live and archived: {}", if both.is_empty() { "none".into() } else { both.join(", ") });
    let warnings: Vec<&str> = r.warnings.iter().map(|w| warning_name(*w)).collect();
    let _ = writeln!(out, "warnings: {}", if warnings.is_empty() { "none".into() } else { warnings.join(", ") });
    let _ = writeln!(out, "genesis sha256: {genesis_sha256}");
    out
}

/// Counts only, for the Create sheet (`device.md` §18.1, §18.2): what the
/// board will start with.
pub fn summary(r: &ImportReport) -> String {
    let mut s = format!(
        "{} tasks, {} events, {} routines, {} archive rows, {} subscriptions",
        r.items_task, r.items_event, r.items_routine, r.archive_rows, r.subscriptions
    );
    if r.unreadable_lines > 0 {
        let _ = write!(s, "; {} unreadable archive lines kept", r.unreadable_lines);
    }
    if !r.renumbered.is_empty() {
        let _ = write!(s, "; {} ids renumbered", r.renumbered.len());
    }
    if !r.live_and_archived.is_empty() {
        let _ = write!(s, "; {} ids both live and archived", r.live_and_archived.len());
    }
    if !r.warnings.is_empty() {
        let w: Vec<&str> = r.warnings.iter().map(|w| warning_name(*w)).collect();
        let _ = write!(s, "; warnings: {}", w.join(", "));
    }
    s
}

#!/usr/bin/env bash
# security s2: the desktop's secret text fields (src/ui.rs) are plain egui
# `TextEdit`s over a `Zeroizing<String>`. This builds a throwaway program, in a
# temporary folder outside the repository, against the egui and zeroize of
# Cargo.lock (offline), that drives the two fields exactly as `ui.rs` builds them:
#
#   the sheet retype field  `TextEdit::multiline(&mut *sheet_typed)`  (ui.rs, recovery_sheet
#                            and recovery_change_sheet: the 56 characters of the seed)
#   the pairing code field  `TextEdit::singleline(&mut *join_code)`   (ui.rs, sync_local_only
#                            and sync_old_identity: the code, SYNC.md §5.3 step 3)
#
# and checks three rules:
#   1. after "Check" clears the field (`mem::replace` with an empty Zeroizing, as ui.rs
#      does) and the sheet closes, no copy of the seed stays in egui's memory
#      (plan §3.4 "secrets zeroized"; SYNC.md §5.5 "wiped after use");
#   2. the seed in the retype field never reaches the clipboard (desktop brief m3 item 7:
#      "the sheet's text never reaches a file, the clipboard or a log");
#   3. the pairing code field takes no clipboard (SYNC.md §5.3 step 3: "typed into a field
#      without suggestions, learning or clipboard").
# It prints one line per rule and exits 1 when any rule is broken.
#
# Usage: CARGO_TARGET_DIR=<dir> bash tests/security/s2/repro-egui-secret-fields.sh
set -euo pipefail
repo="$(cd "$(dirname "$0")/../../.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src"
cp "$repo/Cargo.lock" "$work/Cargo.lock"
cat > "$work/Cargo.toml" <<'TOML'
[package]
name = "s2-egui-secret-fields"
version = "0.0.0"
edition = "2024"
publish = false
[dependencies]
egui = { version = "=0.35.0", default-features = false, features = ["default_fonts"] }
zeroize = "=1.9.2"
[workspace]
TOML
cat > "$work/src/main.rs" <<'RS'
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, OutputCommand, RawInput, TextEdit};
use zeroize::Zeroizing;

// A made-up sheet (not a real seed): 56 characters in 14 groups.
const SEED: &str = "TEST 0000 1111 2222 3333 4444 5555 6666 7777 8888 9999 AAAA BBBB CCCC";
const CODE: &str = "TEST-0000-1111-2222-33";

fn input(t: f64, events: Vec<Event>) -> RawInput {
    RawInput { time: Some(t), events, ..Default::default() }
}

/// One frame of a screen with a label and the field, like ui.rs's sheet.
fn frame(ctx: &Context, t: f64, events: Vec<Event>, field: Option<(&mut String, bool)>, focus: bool) -> (Option<Id>, egui::FullOutput) {
    let mut id = None;
    let mut field = field;
    let out = ctx.run_ui(input(t, events), |ui| {
        ui.label("Type the sheet's groups back to check you have them:");
        if let Some((text, multiline)) = field.as_mut() {
            let te = if *multiline { TextEdit::multiline(&mut **text).desired_width(560.0).desired_rows(3) } else { TextEdit::singleline(&mut **text) };
            let r = ui.add(te);
            if focus {
                r.request_focus();
            }
            id = Some(r.id);
        }
    });
    (id, out)
}

fn copied(out: &egui::FullOutput) -> Vec<String> {
    out.platform_output.commands.iter().filter_map(|c| if let OutputCommand::CopyText(s) = c { Some(s.clone()) } else { None }).collect()
}

fn main() {
    let mut broken = 0;

    // ---- the sheet retype field
    let ctx = Context::default();
    let mut typed = Zeroizing::new(String::new());
    let (id, _) = frame(&ctx, 0.0, vec![], Some((&mut typed, true)), true);
    let id = id.unwrap();
    frame(&ctx, 0.1, vec![], Some((&mut typed, true)), false);
    // The user types the sheet, one character at a time.
    let mut t = 0.2;
    for ch in SEED.chars() {
        frame(&ctx, t, vec![Event::Text(ch.to_string())], Some((&mut typed, true)), false);
        t += 0.15;
    }
    for _ in 0..4 {
        frame(&ctx, t, vec![], Some((&mut typed, true)), false);
        t += 1.0;
    }
    assert_eq!(typed.as_str(), SEED, "the field holds what was typed");

    // Rule 2: the user selects the text (drag or Ctrl+A) and presses Ctrl+C or Ctrl+X.
    let mut st = TextEditState::load(&ctx, id).expect("the field's state");
    st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(SEED.chars().count()))));
    st.store(&ctx, id);
    let (_, out) = frame(&ctx, t, vec![Event::Copy], Some((&mut typed, true)), false);
    t += 0.1;
    if copied(&out).iter().any(|s| s == SEED) {
        println!("BROKEN rule 2: Ctrl+C in the sheet retype field puts the whole seed on the system clipboard (OutputCommand::CopyText)");
        broken += 1;
    } else {
        println!("ok rule 2: the seed did not reach the clipboard");
    }

    // "Check": ui.rs takes the text out with mem::replace and the Zeroizing drop wipes it.
    let taken = std::mem::replace(&mut typed, Zeroizing::new(String::new()));
    drop(taken);
    // The sheet closes: a minute of frames without the field.
    for _ in 0..60 {
        frame(&ctx, t, vec![], None, false);
        t += 1.0;
    }
    // Rule 1: what egui still holds for that widget id.
    let mut kept = Vec::new();
    if let Some(st) = TextEditState::load(&ctx, id) {
        let mut u = st.undoer();
        let mut cur = (CCursorRange::default(), String::new());
        while let Some(prev) = u.undo(&cur) {
            cur = prev.clone();
            kept.push(cur.1.clone());
        }
    }
    if kept.iter().any(|s| s.contains(SEED)) {
        println!("BROKEN rule 1: 60 s after the field was cleared and the sheet closed, egui's memory still holds the whole seed in the field's undo history ({} undo states, not zeroized; Ctrl+Z in a field that reuses the id brings it back)", kept.len());
        broken += 1;
    } else {
        println!("ok rule 1: no copy of the seed in egui's memory");
    }

    // ---- the pairing code field
    let ctx = Context::default();
    let mut code = Zeroizing::new(String::new());
    frame(&ctx, 0.0, vec![], Some((&mut code, false)), true);
    frame(&ctx, 0.1, vec![Event::Paste(CODE.to_string())], Some((&mut code, false)), false);
    if code.as_str() == CODE {
        println!("BROKEN rule 3: the pairing code field accepts a paste of the whole code (SYNC.md §5.3 step 3: no clipboard)");
        broken += 1;
    } else {
        println!("ok rule 3: the pairing code field refused the paste");
    }

    std::process::exit(if broken > 0 { 1 } else { 0 });
}
RS
cd "$work"
cargo run --offline --quiet -j 2 2>&1 | grep -v '^warning' || exit "${PIPESTATUS[0]}"

//! The one text field every secret of Settings → SYNC is typed into: the
//! sheet retype, the current sheet of a recovery-key change, the pairing code,
//! the six digits, the move and follow codes, the create secret (plan §3.4
//! "secrets zeroized"; SYNC.md §5.5 "wiped after use"; SYNC.md §5.3 step 3
//! "typed into a field without suggestions, learning or clipboard").
//!
//! A plain `TextEdit` over the `Zeroizing` buffer would keep undo snapshots of
//! the whole secret in egui's memory for the rest of the run, put it on the
//! system clipboard on Ctrl+C or Ctrl+X, and accept a paste. Here:
//! - each field has a fixed id (from its salt), so its state can be found;
//! - its undo history is cleared at the end of every frame it is drawn;
//! - copy and cut events are dropped while it has the focus, and paste too
//!   except in the create secret (see `PASTE_OK`);
//! - [`sweep`], called once at the end of every frame, removes the egui state
//!   of every secret field that was not drawn in that frame (its sheet or
//!   flow closed).
//!
//! The text itself stays in the caller's `Zeroizing<String>`.

use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, Response, TextEdit, Ui};
use zeroize::Zeroizing;

/// The salts of every secret field, so [`sweep`] can find them.
pub const SALTS: &[&str] = &["sheet_typed", "join_code", "sas", "move_code", "move_secret", "follow_code", "create_secret"];

/// The fields that still take a paste: the create secret (the Relay and Move
/// screens). It comes from the relay's deploy output, already on the clipboard,
/// and its hint says "pasted"; it is a password field, so egui never copies it.
/// Every other secret field (the sheet, the codes, the digits) takes none.
const PASTE_OK: &[&str] = &["create_secret", "move_secret"];

/// The fixed egui id of the secret field with this salt.
pub fn id(salt: &str) -> Id {
    Id::new(("taskdeck-secret-field", salt))
}

fn shown_id() -> Id {
    Id::new("taskdeck-secret-fields-shown")
}

/// Draws the secret field `salt` over `text`. `style` sets its look (width,
/// rows, hint, password); `multiline` picks the kind of field.
pub fn show(ui: &mut Ui, salt: &'static str, text: &mut Zeroizing<String>, multiline: bool, style: impl FnOnce(TextEdit<'_>) -> TextEdit<'_>) -> Response {
    debug_assert!(SALTS.contains(&salt), "a secret field salt missing from SALTS");
    let id = id(salt);
    if ui.memory(|m| m.has_focus(id)) {
        let paste_ok = PASTE_OK.contains(&salt);
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Copy | Event::Cut) && (paste_ok || !matches!(e, Event::Paste(_)))));
    }
    let edit = if multiline { TextEdit::multiline(&mut **text) } else { TextEdit::singleline(&mut **text) };
    let response = ui.add(style(edit.id(id)));
    let ctx = ui.ctx();
    if let Some(mut state) = TextEditState::load(ctx, id) {
        state.clear_undoer();
        state.store(ctx, id);
    }
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<&'static str>>(shown_id()).push(salt));
    response
}

/// Once at the end of every frame: forgets the egui state of every secret
/// field not drawn in this frame.
pub fn sweep(ctx: &Context) {
    let shown: Vec<&'static str> = ctx.data_mut(|d| d.remove_temp(shown_id())).unwrap_or_default();
    ctx.data_mut(|d| {
        for salt in SALTS.iter().filter(|s| !shown.contains(s)) {
            d.remove::<TextEditState>(id(salt));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::text::{CCursor, CCursorRange};
    use egui::{OutputCommand, RawInput};

    // A made-up sheet (not a real seed) and a made-up code.
    const SEED: &str = "TEST 0000 1111 2222 3333 4444 5555 6666 7777 8888 9999 AAAA BBBB CCCC";
    const CODE: &str = "TEST-0000-1111-2222-33";

    /// One frame: a label and, when `field` is given, the secret field; then the sweep.
    fn frame(ctx: &Context, t: f64, events: Vec<Event>, field: Option<(&'static str, &mut Zeroizing<String>, bool)>, focus: bool) -> egui::FullOutput {
        let mut field = field;
        ctx.run_ui(RawInput { time: Some(t), events, ..Default::default() }, |ui| {
            ui.label("Type the sheet's groups back to check you have them:");
            if let Some((salt, text, multiline)) = field.as_mut() {
                let r = show(ui, salt, text, *multiline, |e| e.desired_width(560.0).desired_rows(3));
                if focus {
                    r.request_focus();
                }
            }
            sweep(ui.ctx());
        })
    }

    fn copied(out: &egui::FullOutput) -> Vec<String> {
        out.platform_output.commands.iter().filter_map(|c| if let OutputCommand::CopyText(s) = c { Some(s.clone()) } else { None }).collect()
    }

    fn undo_texts(state: &TextEditState) -> Vec<String> {
        let mut u = state.undoer();
        let mut cur = (CCursorRange::default(), String::new());
        let mut kept = Vec::new();
        while let Some(prev) = u.undo(&cur) {
            cur = prev.clone();
            kept.push(cur.1.clone());
        }
        kept
    }

    #[test]
    fn the_seed_leaves_no_undo_copy_and_never_reaches_the_clipboard() {
        let ctx = Context::default();
        let mut typed = Zeroizing::new(String::new());
        frame(&ctx, 0.0, vec![], Some(("sheet_typed", &mut typed, true)), true);
        frame(&ctx, 0.1, vec![], Some(("sheet_typed", &mut typed, true)), false);
        let mut t = 0.2;
        for ch in SEED.chars() {
            frame(&ctx, t, vec![Event::Text(ch.to_string())], Some(("sheet_typed", &mut typed, true)), false);
            t += 0.15;
        }
        for _ in 0..4 {
            frame(&ctx, t, vec![], Some(("sheet_typed", &mut typed, true)), false);
            t += 1.0;
        }
        assert_eq!(typed.as_str(), SEED, "the field holds what was typed");
        let state = TextEditState::load(&ctx, id("sheet_typed")).expect("the field's state while open");
        assert!(undo_texts(&state).iter().all(|s| !s.contains(SEED)), "no undo copy of the seed while the field is open");

        // Select all, then Ctrl+C and Ctrl+X.
        let mut st = state;
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(SEED.chars().count()))));
        st.store(&ctx, id("sheet_typed"));
        let out = frame(&ctx, t, vec![Event::Copy, Event::Cut], Some(("sheet_typed", &mut typed, true)), false);
        t += 0.1;
        assert!(copied(&out).is_empty(), "nothing reaches the clipboard");
        assert_eq!(typed.as_str(), SEED, "cut was dropped too");

        // "Check" takes the text, the sheet closes.
        drop(std::mem::replace(&mut typed, Zeroizing::new(String::new())));
        frame(&ctx, t, vec![], None, false);
        assert!(TextEditState::load(&ctx, id("sheet_typed")).is_none(), "the field's egui state is gone once the sheet closed");
    }

    #[test]
    fn the_pairing_code_field_takes_no_paste() {
        let ctx = Context::default();
        let mut code = Zeroizing::new(String::new());
        frame(&ctx, 0.0, vec![], Some(("join_code", &mut code, false)), true);
        frame(&ctx, 0.1, vec![Event::Paste(CODE.to_string())], Some(("join_code", &mut code, false)), false);
        assert!(code.is_empty(), "the paste was dropped");
        frame(&ctx, 0.2, vec![Event::Text("A".into())], Some(("join_code", &mut code, false)), false);
        assert_eq!(code.as_str(), "A", "typing still works");
    }
}

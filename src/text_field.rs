//! What every text field of the window is drawn with, the secret ones of
//! Settings → SYNC (`secret_field`) too.
//!
//! egui's cursor counts the glyphs of a field's text, and what a key deletes is
//! counted in characters. epaint 0.35 makes more glyphs than there are
//! characters where letters are written from the right: up to `2n - 1` for a
//! run of `n`. At the end of such a text the cursor stood behind it, Ctrl+Delete
//! there asked for a range that begins after its end, and that ended the app
//! (`panic_abort`). A field drawn without what is here has that fault. Here:
//! - a letter written from the right is laid out by itself, its points with it
//!   ([`sections`]): one after the other from the left, as the cursor goes;
//! - a glyph that is too many even so is not counted ([`counted`]);
//! - any other text is laid out by egui as ever, the same to the pixel.
//!
//! egui's own number fields (`DragValue`, a slider's) take no layouter, and
//! still have the fault.

use std::sync::Arc;

use egui::text::{ByteIndex, LayoutJob, LayoutSection, TextFormat};
use egui::{Color32, Event, FontSelection, Galley, Response, TextBuffer, TextEdit, Ui};

/// A field of one line over `text`, in the style's font and colour. `style`
/// sets the rest of its look: the width, the hint. Not a password: this layouter
/// shows what is typed (`secret_field` has those).
pub fn line(ui: &mut Ui, text: &mut dyn TextBuffer, style: impl FnOnce(TextEdit<'_>) -> TextEdit<'_>) -> Response {
    let (font, colour) = (FontSelection::Default.resolve(ui.style()), ink(ui));
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, _: f32| lay(ui, LayoutJob::simple_singleline(text.as_str().to_owned(), font.clone(), colour));
    ui.add(style(TextEdit::singleline(text)).layouter(&mut layouter))
}

/// A field of several lines over `text`, in `font` and `colour` (`None` is the
/// style's). Its line ends, and those of a paste, become `\n` first: egui takes
/// a `\r` for one in one place and not in another, and a double click behind it
/// selected the wrong words (a debug build ended there). A `&str`, which cannot
/// be written, has to come without.
pub fn lines(ui: &mut Ui, text: &mut dyn TextBuffer, font: FontSelection, colour: Option<Color32>, style: impl FnOnce(TextEdit<'_>) -> TextEdit<'_>) -> Response {
    if text.as_str().contains('\r') {
        let mut plain = text.as_str().to_owned();
        plain_line_ends(&mut plain);
        text.replace_with(&plain);
    }
    ui.input_mut(|input| {
        for event in &mut input.events {
            if let Event::Paste(pasted) = event {
                plain_line_ends(pasted);
            }
        }
    });
    let (font, colour) = (font.resolve(ui.style()), colour.unwrap_or_else(|| ink(ui)));
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| lay(ui, LayoutJob::simple(text.as_str().to_owned(), font.clone(), colour, width));
    ui.add(style(TextEdit::multiline(text).font(font.clone()).text_color(colour)).layouter(&mut layouter))
}

/// Makes every line end of `text` a `\n`. A text without a `\r` is not touched:
/// a paste may be a secret, and is not copied for nothing.
pub fn plain_line_ends(text: &mut String) {
    if text.contains('\r') {
        *text = text.replace("\r\n", "\n").replace('\r', "\n");
    }
}

/// The colour egui gives a field's text by itself.
fn ink(ui: &Ui) -> Color32 {
    let visuals = ui.visuals();
    visuals.override_text_color.unwrap_or_else(|| visuals.widgets.inactive.text_color())
}

/// Lays `job` out as egui does a field's, but counted right.
fn lay(ui: &Ui, mut job: LayoutJob) -> Arc<Galley> {
    job.keep_trailing_whitespace = true; // as egui sets it for a field
    if job.text.contains(from_the_right) {
        job.sections = sections(&job.text, &job.sections[0].format);
    }
    counted(ui.fonts_mut(|fonts| fonts.layout_job(job)))
}

/// `text` in sections: one for each letter that is written from the right, with
/// the marks on it, and one for each stretch between them. Not `append`, which
/// would put them together again.
fn sections(text: &str, format: &TextFormat) -> Vec<LayoutSection> {
    let mut sections: Vec<LayoutSection> = Vec::new();
    // Whether the last section is a letter from the right.
    let mut right = false;
    for (at, c) in text.char_indices() {
        let end = ByteIndex(at + c.len_utf8());
        let joins = if right { is_mark(c) } else { !from_the_right(c) };
        match sections.last_mut() {
            Some(last) if joins => last.byte_range.end = end,
            _ => {
                right = from_the_right(c);
                sections.push(LayoutSection { leading_space: 0.0, byte_range: ByteIndex(at)..end, format: format.clone() });
            }
        }
    }
    sections
}

/// `galley`, each of its lines with no more glyphs than it has characters: the
/// last ones go. That is what the cursor counts; what is drawn is made already,
/// and stays. Some signs become two glyphs: a mark on nothing, which gets a
/// dotted circle to stand on, or the Thai ำ.
fn counted(mut galley: Arc<Galley>) -> Arc<Galley> {
    let mut long = Vec::new();
    let mut lengths = galley.text().split(|c| c == '\n' && galley.job.break_on_newline).map(|line| line.chars().count());
    let mut left = lengths.next().unwrap_or(0);
    for (n, row) in galley.rows.iter().enumerate() {
        if row.glyphs.len() > left {
            long.push((n, left));
        }
        left = if row.ends_with_newline { lengths.next().unwrap_or(0) } else { left.saturating_sub(row.glyphs.len()) };
    }
    for (n, left) in long {
        Arc::make_mut(&mut Arc::make_mut(&mut galley).rows[n].row).glyphs.truncate(left);
    }
    galley
}

/// Whether a letter belongs to a script that is written from the right.
fn from_the_right(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefe}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}

/// Whether a character stands on the letter before it: a vowel point, an accent.
/// One missing here would be drawn on a dotted circle, and still counted right.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' // accents
        | '\u{591}'..='\u{5bd}' | '\u{5bf}' | '\u{5c1}' | '\u{5c2}' | '\u{5c4}' | '\u{5c5}' | '\u{5c7}' | '\u{fb1e}' // Hebrew
        | '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}' | '\u{6df}'..='\u{6e4}' | '\u{6e7}' | '\u{6e8}' | '\u{6ea}'..='\u{6ed}' // Arabic
        | '\u{898}'..='\u{89f}' | '\u{8ca}'..='\u{8e1}' | '\u{8e3}'..='\u{8ff}'
        | '\u{711}' | '\u{730}'..='\u{74a}' | '\u{7a6}'..='\u{7b0}' | '\u{7eb}'..='\u{7f3}' | '\u{7fd}') // Syriac, Thaana, N'Ko
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initialization::{TrialFont, TrialText};
    use egui::epaint::Primitive;
    use egui::text::CCursor;
    use egui::{Context, FontFamily, FontId, FullOutput, Id, Key, Mesh, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};

    const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };

    fn pressed(key: Key, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }

    /// An egui without a window, in the app's fonts and style.
    fn app_context() -> Context {
        let ctx = Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Light);
        crate::ui::set_styles(&ctx);
        // The fonts are there from the second frame on.
        let _ = ctx.run_ui(RawInput::default(), |_| {});
        ctx
    }

    /// Who draws the field: this module, or egui as it comes.
    #[derive(Clone, Copy, PartialEq)]
    enum By {
        Us,
        Egui,
    }

    /// A field in an egui without a window, with the keyboard in it.
    struct Bench {
        ctx: Context,
        by: By,
        several: bool,
        text: String,
        place: Rect,
        time: f64,
    }

    impl Bench {
        fn new(by: By, several: bool, text: &str) -> Bench {
            let mut bench = Bench { ctx: app_context(), by, several, text: text.to_owned(), place: Rect::NOTHING, time: 0.0 };
            bench.frame(vec![]);
            bench.ctx.memory_mut(|memory| memory.request_focus(Id::new("field")));
            bench.frame(vec![]);
            bench
        }

        fn frame(&mut self, events: Vec<Event>) -> FullOutput {
            self.time += 0.05;
            let input = RawInput { time: Some(self.time), events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), ..Default::default() };
            self.ctx.clone().run_ui(input, |ui| {
                let text = &mut self.text;
                let field = match (self.by, self.several) {
                    (By::Us, true) => lines(ui, text, FontSelection::Default, None, |edit| edit.id(Id::new("field")).desired_width(200.0).hint_text("hint")),
                    (By::Us, false) => line(ui, text, |edit| edit.id(Id::new("field")).desired_width(200.0).hint_text("hint")),
                    (By::Egui, true) => ui.add(TextEdit::multiline(text).id(Id::new("field")).desired_width(200.0).hint_text("hint")),
                    (By::Egui, false) => ui.add(TextEdit::singleline(text).id(Id::new("field")).desired_width(200.0).hint_text("hint")),
                };
                self.place = field.rect;
            })
        }

        /// What the graphics card would be given.
        fn drawn(&mut self, events: Vec<Event>) -> Vec<(Rect, Mesh)> {
            let out = self.frame(events);
            let mesh = |primitive| match primitive {
                Primitive::Mesh(mesh) => mesh,
                Primitive::Callback(_) => unreachable!("a field draws none"),
            };
            self.ctx.tessellate(out.shapes, out.pixels_per_point).into_iter().map(|part| (part.clip_rect, mesh(part.primitive))).collect()
        }
    }

    /// End and then Ctrl+Delete behind letters written from the right ended the
    /// app: "start must be <= end, but got CharIndex(19)..CharIndex(10)". The
    /// cursor stands behind the last character now, where the next key writes,
    /// and Ctrl+Backspace takes the last word instead of the whole text.
    #[test]
    fn a_word_is_deleted_behind_letters_from_the_right() {
        for several in [true, false] {
            for text in ["עברית 9-10", "abc עברית", "שָׁלוֹם", "العَرَبِيَّة 10.1.", "น้ำ", "\u{fe0f}x"] {
                let mut bench = Bench::new(By::Us, several, text);
                bench.frame(vec![pressed(Key::End, Modifiers::NONE), pressed(Key::Delete, CTRL), Event::Text("!".into())]);
                assert_eq!(bench.text, format!("{text}!"), "several lines: {several}");
            }
            let mut bench = Bench::new(By::Us, several, "עברית 9-10");
            bench.frame(vec![pressed(Key::End, Modifiers::NONE), pressed(Key::Backspace, CTRL)]);
            assert_eq!(bench.text, "עברית 9-", "several lines: {several}");
        }
    }

    /// The cursor's last place is the end of the text, whatever is written in
    /// it, in both of the app's families, wrapped or not. Each letter of the
    /// scripts from the right is tried alone, in a row and between others.
    #[test]
    fn a_text_has_as_many_glyphs_as_characters() {
        let blocks = [0x590..=0x8ff, 0xfb1d..=0xfdff, 0xfe70..=0xfefe, 0x10800..=0x10fff, 0x1e800..=0x1efff];
        let letters = blocks.into_iter().flatten().filter_map(char::from_u32);
        let mut texts: Vec<String> = letters.flat_map(|c| [format!("{c}{c}"), format!("{c} 9\nא{c}a{c}")]).collect();
        let written = ["", "abc 9-10", "עברית 9-10", "a עברית b", "\u{200f}ab", "שָׁלוֹם", "צה\"ל", "العَرَبِيَّة 10.1.", "ދިވެހި", "ܫܠܳܡܳܐ", "e\u{301}tude", "日本語", "👩\u{200d}👩\u{200d}👧 1h", "हिन्दी", "น้ำ น้ำ\nน้ำ", "நொ ொ", "\u{fe0f} ❤\u{fe0f}", "a\nb\n"];
        texts.extend(written.map(String::from));
        let _ = app_context().run_ui(RawInput::default(), |ui| {
            for text in &texts {
                for family in [FontFamily::Monospace, FontFamily::Proportional] {
                    let font = FontId::new(18.0, family);
                    for job in [LayoutJob::simple(text.clone(), font.clone(), Color32::WHITE, 60.0), LayoutJob::simple_singleline(text.clone(), font.clone(), Color32::WHITE)] {
                        assert_eq!(lay(ui, job).end().index.0, text.chars().count(), "{text:?} in {font:?}");
                    }
                }
            }
        });
    }

    /// A vowel point stays on its letter: alone it would stand on a dotted
    /// circle. What is not written from the right stays together, its kerning
    /// with it, and the job of a long note short.
    #[test]
    fn a_letter_from_the_right_is_laid_out_with_its_points() {
        let cut = |text: &'static str| sections(text, &TextFormat::default()).into_iter().map(|section| &text[section.byte_range.start.0..section.byte_range.end.0]).collect::<Vec<_>>();
        assert_eq!(cut("a b שָׁלוֹם 9-10"), ["a b ", "שָׁ", "ל", "וֹ", "ם", " 9-10"]);
        assert_eq!(cut("יَ\u{301}ֿ"), ["יَ\u{301}ֿ"]);
        assert_eq!(cut("a\u{301} \u{5b8}"), ["a\u{301} ", "\u{5b8}"]);
        let _ = app_context().run_ui(RawInput::default(), |ui| {
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                let job = |text: &str| LayoutJob::simple_singleline(text.into(), FontId::new(18.0, family.clone()), Color32::WHITE);
                let whole = ui.fonts_mut(|fonts| fonts.layout_job(job("שָׁלוֹם")));
                assert_eq!(lay(ui, job("שָׁלוֹם")).size(), whole.size(), "no wider by a dotted circle");
                assert_eq!(lay(ui, job("a עברית 9-10")).rows[0].text(), "a עברית 9-10", "in the order the cursor counts them");
                assert_eq!(lay(ui, job("עברית 9-10")).rows[0].text(), "עברית 9-10", "in the order the cursor counts them");
            }
        });
    }

    /// Text without such letters is egui's own drawing to the pixel, while it
    /// is written, selected and pasted over, too: the same triangles.
    #[test]
    fn any_other_text_is_drawn_as_egui_draws_it() {
        let texts = ["", "abc 9-10", "Größe ÄÖÅ fi -> != ★ …", "one\ntwo\n\nthree  ", "日本語 と 👩\u{200d}👩\u{200d}👧 1h", "e\u{301}tude", "น้ำ", "a long line that has to be wrapped somewhere, more than once, https://www.example.org/abc-def"];
        for several in [true, false] {
            for text in texts {
                let (mut ours, mut theirs) = (Bench::new(By::Us, several, text), Bench::new(By::Egui, several, text));
                let steps = [
                    vec![],
                    vec![pressed(Key::Home, Modifiers::NONE), pressed(Key::ArrowRight, Modifiers::SHIFT)],
                    vec![Event::Text("x".into())],
                    vec![pressed(Key::A, CTRL)],
                    vec![Event::Paste("y\nz".into())],
                ];
                for (n, events) in steps.into_iter().enumerate() {
                    assert!(ours.drawn(events.clone()) == theirs.drawn(events), "{text:?}, step {n}, several lines: {several}");
                    assert_eq!(ours.text, theirs.text);
                }
            }
        }
    }

    /// A lone carriage return, as an old file or another device may bring one,
    /// is a line end like any other: a double click behind it selects the word
    /// under it. Also where it comes with a paste in the same frame.
    #[test]
    fn a_double_click_behind_a_carriage_return_selects_its_word() {
        for (text, paste) in [("one\rtwo three\r\nfour", None), ("one", Some("\rtwo three\r\nfour"))] {
            let mut bench = Bench::new(By::Us, true, text);
            let mut place = Rect::NOTHING;
            let _ = app_context().run_ui(RawInput::default(), |ui| {
                place = lay(ui, LayoutJob::simple("one\ntwo three".into(), FontSelection::Default.resolve(ui.style()), Color32::WHITE, 200.0)).pos_from_cursor(CCursor::new(10));
            });
            // The field's margin, and a point into the letter.
            let at = bench.place.min + vec2(4.0, 2.0) + place.center().to_vec2() + vec2(1.0, 0.0);
            bench.frame(vec![Event::PointerMoved(at)]);
            let mut events: Vec<Event> = paste.into_iter().map(|paste| Event::Paste(paste.into())).collect();
            events.extend([true, false, true, false].map(|pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }));
            bench.frame(events);
            bench.frame(vec![Event::Text("x".into())]);
            assert_eq!(bench.text, "one\ntwo x\nfour", "pasted: {paste:?}");
        }
    }

    /// No field of the window is drawn past this module, and none asks for a
    /// password's dots itself (`secret_field`), which this layouter would not
    /// draw.
    #[test]
    fn every_field_of_the_window_is_drawn_here() {
        for source in [include_str!("ui.rs"), include_str!("ui/trial.rs")] {
            for call in ["TextEdit::singleline(", "TextEdit::multiline(", "text_edit_singleline(", "text_edit_multiline(", "code_editor(", ".password("] {
                assert!(!source.contains(call), "{call} … is for `text_field` or `secret_field`");
            }
        }
    }
}

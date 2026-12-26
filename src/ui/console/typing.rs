//! The typed line's field on CONSOLE, and the keyboard between it and the
//! board. What the words mean is `console::line`'s, and what is done with them
//! `console::desk`'s.
//!
//! What was pressed is gone through in its order, also where several keys fall
//! into one frame: what comes before `n` is the board's, what comes after it is
//! written in the line, and what comes after Enter is the board's again. So a
//! letter meant for a name never does anything to the board, and none meant
//! for the board gets into a name.

use super::*;
use crate::console::desk::{Desk, Press};
use crate::console::line::{For, Line};
use egui::Event;

/// Whoever has the board and its line: the app, or a test's table.
pub(super) trait Keyed {
    fn desk(&mut self) -> &mut Desk;
    /// Does what a key means. `false` where the board refused the change.
    fn pressed(&mut self, key: Press) -> bool;
    /// The words in the line have changed.
    fn written(&mut self, text: String);
    /// Whether what is pressed is written: in the line, or on a page.
    fn writes(&mut self) -> bool {
        self.desk().line.open
    }
}

/// The keyboard between the board and the line.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Keyboard {
    /// The line's own keys, which wait until its field has what was written
    /// before them.
    own: Vec<Press>,
    /// What was pressed after those: for the next frame, when it is clear whose
    /// it is.
    later: Vec<Event>,
}

/// Whether an event comes from the keyboard.
fn from_keyboard(event: &Event) -> bool {
    matches!(event, Event::Key { .. } | Event::Text(_) | Event::Ime(_) | Event::Paste(_) | Event::Copy | Event::Cut)
}

/// The keys that do not write: `None` for the field's. A key that is held down
/// moves on, but does not finish the line again and again.
fn own_key(event: &Event) -> Option<Option<Press>> {
    let Event::Key { key, pressed: true, repeat, modifiers, .. } = event else { return None };
    if modifiers.ctrl || modifiers.command || modifiers.alt {
        return None;
    }
    match (key, modifiers.shift) {
        (Key::Enter, _) => Some(Some(Press::Enter).filter(|_| !repeat)),
        (Key::Escape, _) => Some(Some(Press::Escape).filter(|_| !repeat)),
        // The keyboard stays in the line; on a page it goes on to what is next.
        (Key::Tab, false) => Some(Some(Press::Tab)),
        (Key::Tab, true) => Some(Some(Press::BackTab)),
        (Key::ArrowUp, false) => Some(Some(Press::Up)),
        (Key::ArrowDown, false) => Some(Some(Press::Down)),
        (Key::ArrowUp, true) => Some(Some(Press::Sooner)),
        (Key::ArrowDown, true) => Some(Some(Press::Later)),
        _ => None,
    }
}

/// What was pressed after the key that opened the line, without the letter that
/// it is; and what of the frame is not the keyboard's.
fn after_opening(events: &[Event], at: usize) -> Vec<Event> {
    let mut rest: Vec<Event> = events[..at].iter().filter(|event| !from_keyboard(event)).cloned().collect();
    let mut own_letter = matches!(events[at], Event::Key { .. });
    for event in &events[at + 1..] {
        if own_letter && from_keyboard(event) {
            own_letter = false;
            if matches!(event, Event::Text(_)) {
                continue;
            }
        }
        rest.push(event.clone());
    }
    rest
}

/// The field is another one each time the line is opened, so that nothing leads
/// back to what stood in the last.
fn id_of(line: &Line) -> egui::Id {
    egui::Id::new(("console_line", line.opened))
}

/// The field gives the keyboard back.
pub(super) fn let_go(ctx: &Context, line: &Line) {
    ctx.memory_mut(|memory| memory.surrender_focus(id_of(line)));
}

impl Keyboard {
    /// Before anything is laid out: the keys of this frame go to the board, up
    /// to one that opens the line, or are parted for the field. Neither has
    /// them where a window lies over the board (`covered`) or the notes are
    /// being written (`elsewhere`).
    pub(super) fn keys(&mut self, on: &mut impl Keyed, ctx: &Context, covered: bool, elsewhere: bool) {
        // What the last frame did not come to is first.
        let later = std::mem::take(&mut self.later);
        if covered {
            return;
        }
        // A slow frame may have a click and the key after it. That key is meant
        // for what was clicked, whatever that is, and waits for the next frame:
        // the mouse has its turn after the keys.
        let mut after = Vec::new();
        ctx.input_mut(|i| {
            drop(i.events.splice(0..0, later));
            if let Some(click) = i.events.iter().position(|event| matches!(event, Event::PointerButton { pressed: true, .. })) {
                after = i.events.extract_if(click.., |event| from_keyboard(event)).collect();
            }
        });
        self.go_through(on, ctx, elsewhere);
        if !after.is_empty() {
            self.later.append(&mut after);
            ctx.request_repaint();
        }
    }

    /// The keys that this frame comes to.
    fn go_through(&mut self, on: &mut impl Keyed, ctx: &Context, elsewhere: bool) {
        if !elsewhere {
            // Tab and the arrows are the board's, the line's or a page's; egui
            // would give the next field the keyboard, and that is the notes.
            ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        }
        if on.writes() {
            self.part(ctx);
            return;
        }
        if elsewhere || ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        let mut by = None;
        for (at, event) in events.iter().enumerate() {
            let written_by = by.filter(|_| matches!(event, Event::Text(_)));
            if matches!(event, Event::Key { pressed: true, .. }) {
                by = Some(event);
            }
            let Some(key) = hands::press_of(event, written_by) else { continue };
            on.pressed(key);
            if on.writes() {
                // From here on it is written.
                ctx.input_mut(|i| i.events = after_opening(&events, at));
                self.part(ctx);
                return;
            }
        }
    }

    /// Parts what the keyboard did while the line is open: the field gets what
    /// is written up to the first of the line's own keys; those that follow
    /// each other wait for it, and the rest for the next frame.
    fn part(&mut self, ctx: &Context) {
        let mut field = Vec::new();
        for event in ctx.input_mut(|i| std::mem::take(&mut i.events)) {
            if !from_keyboard(&event) {
                field.push(event);
                continue;
            }
            let ended = matches!(self.own.last(), Some(Press::Enter | Press::Escape));
            if ended || !self.later.is_empty() {
                self.later.push(event);
                continue;
            }
            match own_key(&event) {
                Some(key) => self.own.extend(key),
                None if self.own.is_empty() => field.push(event),
                // A key that is let go writes nothing.
                None if matches!(event, Event::Key { pressed: false, .. }) => {}
                None => self.later.push(event),
            }
        }
        ctx.input_mut(|i| i.events = field);
        if !self.own.is_empty() || !self.later.is_empty() {
            ctx.request_repaint();
        }
    }

    /// The words in the line's box.
    pub(super) fn field(&self, on: &mut impl Keyed, ui: &mut Ui, place: Rect, covered: bool) {
        let line = &on.desk().line;
        let (open, id) = (line.open && !covered, id_of(line));
        if open && !ui.memory(|memory| memory.has_focus(id)) {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(place).layout(Layout::left_to_right(Align::Center)));
        inside.set_clip_rect(place.expand2(vec2(2.0, 0.0)));
        inside.visuals_mut().text_cursor.stroke = Stroke::new(1.0, look::AMBER);
        inside.visuals_mut().selection.bg_fill = look::ink(255, 200, 87, 0.3);
        let colour = if open { Color32::WHITE } else { Color32::from_rgb(244, 248, 252) };
        let mut lines = |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
            look::laid_out(ui, text.as_str(), look::words(15.0), colour, 18.0, f32::INFINITY)
        };
        let mut text = line.text.clone();
        let field = egui::TextEdit::singleline(&mut text)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(Margin::ZERO)
            .desired_width(place.width())
            .clip_text(true)
            .return_key(None)
            .lock_focus(true)
            .cursor_at_end(!line.name_first)
            .layouter(&mut lines);
        let response = inside.add_enabled(!covered, field);
        if covered {
            return;
        }
        if response.changed() {
            // What is said of the words, and the board, are laid out already:
            // they follow in the next frame.
            on.written(text);
            ui.ctx().request_repaint();
        }
        // The mouse opens it, too.
        if response.gained_focus() && !on.desk().enter_line() {
            ui.memory_mut(|memory| memory.surrender_focus(id));
        }
    }

    /// The line's own keys, now that the field has what was written before
    /// them. What the board refuses stays in the line.
    pub(super) fn own(&mut self, on: &mut impl Keyed, ctx: &Context) {
        for key in std::mem::take(&mut self.own) {
            let line = on.desk().line.clone();
            let done = on.pressed(key);
            // The field would keep the keyboard, and with it the next key.
            ctx.memory_mut(|memory| memory.stop_text_input());
            if !done {
                on.desk().line = line;
            }
        }
    }
}

impl TaskApp {
    /// The typed line: its box, how to begin, and the words in it.
    pub(super) fn console_field(&mut self, ui: &mut Ui, pen: &Pen, covered: bool) {
        let line = &self.console.desk.line;
        side::field(pen, line.open && !covered);
        if line.text.is_empty() {
            side::field_hint(pen, match line.purpose {
                _ if !line.open => "n   then type, e.g.  problem set 6 3h by mon 16 !4",
                For::Find => "part of a name",
                For::Push => "how far, like 30",
                For::Worked(_) => "how long, like 20 or 1h",
                _ => "problem set 6 3h by mon 16 !4",
            });
        }
        let [x, y, w, h] = side::FIELD;
        let keyboard = std::mem::take(&mut self.console.keyboard);
        keyboard.field(self, ui, pen.rect(x + side::FIELD_IN, y, w - 2.0 * side::FIELD_IN, h), covered);
        self.console.keyboard = keyboard;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::demo::Demo;
    use crate::console::desk::Act;
    use egui::Modifiers;

    /// The demo board with its line, in an egui without a window. It goes
    /// through a frame as the app does.
    struct Bench {
        ctx: Context,
        plan: Plan,
        order: Vec<u64>,
        desk: Desk,
        /// What was pressed on the board or as the line's own key.
        pressed: Vec<Press>,
        refuses: bool,
        keyboard: Keyboard,
    }

    impl Keyed for Bench {
        fn desk(&mut self) -> &mut Desk {
            &mut self.desk
        }

        fn pressed(&mut self, key: Press) -> bool {
            self.pressed.push(key);
            let scene = Scene { plan: &self.plan, order: &self.order, parts: Parts { kinds: true, quiet: true, follow_up: true } };
            let act = self.desk.press(&scene, key);
            if let (Act::Edit(edits), false) = (act, self.refuses) {
                self.plan.carry_out(&edits);
                return true;
            }
            !self.refuses
        }

        fn written(&mut self, text: String) {
            self.desk.typed(&self.plan, text);
        }
    }

    impl Bench {
        fn new() -> Bench {
            let ctx = Context::default();
            load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Egui);
            let demo = Demo::read(None, (480, 1440));
            let mut bench = Bench { ctx, plan: demo.plan, order: demo.ranked, desk: Desk::default(), pressed: Vec::new(), refuses: false, keyboard: Keyboard::default() };
            // The fonts are there from the second frame on.
            bench.frame(Vec::new());
            bench.frame(Vec::new());
            bench
        }

        fn frame(&mut self, events: Vec<Event>) {
            let (ctx, mut keyboard) = (self.ctx.clone(), std::mem::take(&mut self.keyboard));
            let input = egui::RawInput { events, screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), look::SIZE)), ..Default::default() };
            let _ = ctx.clone().run_ui(input, |ui| {
                keyboard.keys(self, &ctx, false, false);
                let [x, y, w, h] = side::FIELD;
                keyboard.field(self, ui, Rect::from_min_size(pos2(x, y), vec2(w, h)), false);
                keyboard.own(self, &ctx);
            });
            self.keyboard = keyboard;
        }

        /// Until nothing waits any more.
        fn frames(&mut self, events: Vec<Event>) {
            self.frame(events);
            while self.keyboard != Keyboard::default() {
                self.frame(Vec::new());
            }
            self.frame(Vec::new());
        }

        fn has(&self, title: &str) -> bool {
            self.plan.events.iter().any(|event| event.title == title) || self.plan.tasks.iter().any(|task| task.name == title)
        }
    }

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    /// Pressed and let go; without that the next one counts as held down.
    fn stroke(key: Key) -> Vec<Event> {
        [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }).to_vec()
    }

    /// Text as a window reports it: a key together with what it writes, and
    /// then the key let go.
    fn strokes(text: &str) -> Vec<Vec<Event>> {
        let one = |letter: char| {
            let mut stroke = stroke(Key::from_name(&letter.to_uppercase().to_string()).unwrap_or(Key::Space));
            stroke.insert(1, Event::Text(letter.to_string()));
            stroke
        };
        text.chars().map(one).collect()
    }

    fn typed(text: &str) -> Vec<Event> {
        strokes(text).concat()
    }

    /// `n`, a name of letters and signs that all mean something to the board,
    /// Enter, and the next: whether they come one a frame or all at once, each
    /// key does what it was meant for.
    #[test]
    fn typing_never_triggers_a_key_of_the_board() {
        let name = "njkpexbcdfgwroiust * [ ] 123";
        let enter = || vec![stroke(Key::Enter)];
        let all = [strokes(&format!("jn\"{name}\" 45m")), enter(), strokes("nSwim sun 9-10"), enter(), strokes("kk")].concat();
        for at_once in [1, 2, 3, 7, all.len()] {
            let mut bench = Bench::new();
            for some in all.chunks(at_once) {
                bench.frame(some.concat());
            }
            bench.frames(Vec::new());
            assert!(bench.has(name) && bench.has("Swim"), "{at_once} at once");
            assert_eq!(bench.pressed, [Press::Key('j'), Press::Key('n'), Press::Enter, Press::Key('n'), Press::Enter, Press::Key('k'), Press::Key('k')], "{at_once} at once");
            assert!(!bench.desk.line.open && !bench.ctx.egui_wants_keyboard_input());
        }
    }

    /// A click into the line after an item was made begins a new one: nothing
    /// leads back to the words of the last.
    #[test]
    fn a_click_begins_a_new_line() {
        let mut bench = Bench::new();
        let ctrl = |key: Key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers { ctrl: true, command: true, ..Modifiers::NONE } };
        bench.frames([typed("n"), typed("A rather long name of an event tom 9-10"), stroke(Key::Enter)].concat());
        let [x, y, _, h] = side::FIELD;
        let at = pos2(x + 30.0, y + h / 2.0);
        let button = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        bench.frames(vec![Event::PointerMoved(at), button(true), button(false)]);
        assert!(bench.desk.line.open, "the mouse opens it");
        bench.frames([vec![ctrl(Key::Z)], typed("ab")].concat());
        assert_eq!(bench.desk.line.text, "ab");
        // Letters that are written from the right, and a word deleted behind
        // them.
        bench.frames(vec![Event::Paste(" \u{200f}עברית 9-10".into())]);
        bench.frames([stroke(Key::End), vec![ctrl(Key::Delete)], typed("!")].concat());
        assert_eq!(bench.desk.line.text, "ab \u{200f}עברית 9-10!");
    }

    /// A cursor counts as far as the text goes, whatever is written in it: egui
    /// ends the app where one behind it is to delete a word.
    #[test]
    fn a_field_counts_its_letters_right() {
        let bench = Bench::new();
        let _ = bench.ctx.clone().run_ui(Default::default(), |ui| {
            for text in ["", "abc 9-10", "עברית 9-10", "a עברית b", "\u{200f}ab", "العربية 10.1.", "e\u{301}tude", "日本語", "👩‍👩‍👧‍👦 1h", "हिन्दी", "★ ÄÖ", "a\nb\n"] {
                for set in [look::words(15.0), look::set(look::MONO, 12.0)] {
                    let galley = ui.fonts_mut(|fonts| fonts.layout_job(look::lines(text, set, Color32::WHITE, 18.0, 90.0)));
                    assert_eq!(galley.end().index.0, text.chars().count(), "{text:?}");
                }
            }
        });
    }

    /// The arrow keys move the day after the words are in, and typing begins it
    /// anew; Escape leaves nothing behind.
    #[test]
    fn the_lines_own_keys_keep_their_order() {
        let mut bench = Bench::new();
        let shift = Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::SHIFT };
        let mut events = typed("n");
        events.extend(typed("Swim tom 9-10"));
        events.extend([stroke(Key::ArrowDown), stroke(Key::ArrowDown), vec![shift, key(Key::Tab)], stroke(Key::ArrowUp)].concat());
        bench.frames(events);
        assert_eq!((bench.desk.line.text.as_str(), bench.desk.line.moved), ("Swim tom 9-10", (1, 15)));
        assert!(bench.desk.line.open && bench.ctx.egui_wants_keyboard_input(), "Tab does not leave it");
        bench.frames([typed("!"), stroke(Key::Home), typed("A ")].concat());
        assert_eq!((bench.desk.line.text.as_str(), bench.desk.line.moved), ("A Swim tom 9-10!", (0, 0)), "Home and the letters are the field's");
        bench.frames([stroke(Key::Escape), typed("j")].concat());
        assert_eq!((bench.desk.line.open, bench.desk.line.text.as_str(), bench.pressed.last()), (false, "", Some(&Press::Key('j'))));
        // A new line does not know the last: there is no way back into it.
        let back = Event::Key { key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
        bench.frames([typed("nx"), vec![back.clone(), back]].concat());
        assert_eq!(bench.desk.line.text, "");
    }

    /// `/` opens the search by what it writes, wherever it is on a keyboard;
    /// the hours of a drag wait for a name before them.
    #[test]
    fn a_line_opens_where_it_is_to_be_written() {
        let mut bench = Bench::new();
        let seven = Event::Key { key: Key::Num7, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::SHIFT };
        bench.frames([vec![seven, Event::Text("/".into())], typed("exam")].concat());
        assert_eq!((bench.desk.line.purpose, bench.desk.line.text.as_str()), (For::Find, "exam"));
        bench.frames(stroke(Key::Escape));
        bench.desk.line = Line { text: " 20.12 10:00-12:30".into(), open: true, opened: 9, name_first: true, ..Line::default() };
        bench.frames(Vec::new());
        bench.frames(typed("Brunch"));
        assert_eq!(bench.desk.line.text, "Brunch 20.12 10:00-12:30");
    }

    /// A preview is decided first: a click into the line does not take the
    /// keyboard from it.
    #[test]
    fn the_line_stays_shut_over_a_preview() {
        let mut bench = Bench::new();
        let [x, y, w, h] = side::FIELD;
        let pos = pos2(x + w / 2.0, y + h / 2.0);
        let click = |bench: &mut Bench| {
            bench.frame(vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                bench.frames(vec![Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
            }
        };
        bench.frames(typed("g"));
        click(&mut bench);
        assert_eq!((bench.desk.mode(), bench.desk.line.open, bench.ctx.egui_wants_keyboard_input()), (Mode::Offered, false, false));
        assert_eq!(bench.desk.said.as_ref().map(|said| said.text.as_str()), Some("Enter applies the preview, Esc puts it away"));
        bench.frames([typed("nx"), stroke(Key::Tab), stroke(Key::Escape)].concat());
        assert_eq!((bench.desk.mode(), bench.pressed.last()), (Mode::Rest, Some(&Press::Escape)), "the keys are still the preview's");
        click(&mut bench);
        assert!(bench.desk.line.open && bench.ctx.egui_wants_keyboard_input(), "after it the mouse opens the line");
    }

    /// What the board refuses is not lost: it stands in the line as it was.
    #[test]
    fn what_is_refused_stays_in_the_line() {
        let mut bench = Bench::new();
        bench.refuses = true;
        bench.frames([typed("nSwim tom 9-10"), stroke(Key::Enter)].concat());
        assert_eq!((bench.desk.line.open, bench.desk.line.text.as_str(), bench.has("Swim")), (true, "Swim tom 9-10", false));
        bench.refuses = false;
        bench.frames([typed(" *"), stroke(Key::Enter)].concat());
        assert!(bench.has("Swim") && !bench.desk.line.open);
    }
}

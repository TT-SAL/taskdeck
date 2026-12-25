//! What CONSOLE does with the keys and the mouse, and to the board: the
//! window's part of `console::desk`, which says what each of them means.

use super::*;
use crate::board::Command;
use crate::console::desk::{Act, Desk, Drag, Grip, Hit, Press, Scene, Under, told_of};
use crate::console::hit::{hit, under, zone};
use crate::console::write::{Back, Desktop, Stays, Undo, Written};
use crate::console::{Item, ListRow, found_list, scrolled_to};
use crate::plan::edit::Edit;
use typing::{Keyed, let_go};

/// A press of the mouse that is not over yet.
pub(super) struct Grabbed {
    on: Hit,
    /// Where it began, in the stage's points.
    from: (f32, f32),
    pub(super) drag: Option<Drag>,
    /// It was moved, or called off: it is no click any more.
    moved: bool,
    /// The day the pointer rests on, and since when.
    rests: Option<(i32, f64)>,
}

/// Where in the side column and on the strips the mouse finds something.
struct Places<'a> {
    deck: &'a side::Placed,
    /// The task list.
    list: &'a [f32; 4],
    spots: &'a [[f32; 4]],
}

/// How far the pointer moves before a press is a drag, and how long it rests
/// on a small day before that opens.
const DRAG_FROM: f32 = 4.0;
const OPENS_AFTER: f64 = 0.42;

impl Keyed for TaskApp {
    fn desk(&mut self) -> &mut Desk {
        &mut self.console.desk
    }

    fn pressed(&mut self, key: Press) -> bool {
        if self.console.page.is_some() {
            self.console_page_pressed(key);
            return true;
        }
        if self.console.menu.is_some() {
            // The topmost open thing owns the keyboard, and any key puts it
            // away; Escape does nothing else.
            self.console.menu = None;
            if key == Press::Escape {
                return true;
            }
        }
        if let Some(grabbed) = self.console.grabbed.as_mut().filter(|grabbed| grabbed.drag.is_some()) {
            // During a drag there is only Escape, and it only ends that.
            if key == Press::Escape {
                (grabbed.drag, grabbed.moved) = (None, true);
            }
            return true;
        }
        let held = self.console_followed();
        let selected = self.console.desk.returns_to();
        let act = self.console.desk.press(&self.console_scene(&held), key);
        self.console_act(act, selected)
    }

    fn written(&mut self, text: String) {
        let held = self.console_followed();
        self.console.desk.typed(&held.plan, text);
    }

    fn writes(&mut self) -> bool {
        self.console.desk.line.open || self.console_page_writes()
    }
}

impl TaskApp {
    fn console_scene<'a>(&self, held: &'a super::Held) -> Scene<'a> {
        Scene { plan: &held.plan, order: &held.order, parts: held.parts }
    }

    /// The board as the desk has it: read again when it has changed, and then
    /// followed by what is in hand.
    pub(super) fn console_followed(&mut self) -> Rc<super::Held> {
        let before = self.console.held.clone();
        let said = self.console.desk.said.clone();
        let mut held = self.console_held();
        let mut changed = !before.is_some_and(|before| Rc::ptr_eq(&before, &held));
        self.console.unsorted |= changed;
        // Not under a preview, which is of the board as it is, but right after
        // it; nor on the demo board, which no calendar changes.
        if self.console.unsorted && self.console.desk.offer.is_none() && !demo() {
            self.console.unsorted = false;
            if self.console_by_calendars() | self.console_by_rules() {
                held = self.console_held();
                changed = true;
            }
        }
        if changed {
            // What a calendar has done says more than what was let go for it.
            let news = self.console.desk.said.clone().filter(|_| self.console.desk.said != said);
            let scene = self.console_scene(&held);
            self.console.desk.follow(&scene);
            if news.is_some() {
                self.console.desk.said = news;
            }
            // Let go of, what is dragged would be put down a second time.
            if let Some(grabbed) = &mut self.console.grabbed
                && grabbed.drag.as_ref().is_some_and(|drag| !drag.holds(&held.plan))
            {
                (grabbed.drag, grabbed.moved) = (None, true);
                self.console.desk.warn("What was dragged has changed elsewhere and was let go");
            }
            if let Some(tasks) = self.console.twice.take()
                && self.console.desk.mode() == Mode::Rest
            {
                self.console.desk.warn(format!("Planned on another device, too: {tasks} tasks have more time than they need · g makes one plan of it"));
            }
        }
        held
    }

    /// What the calendars have changed of what was sorted holds, what was made
    /// of it goes along, and the inbox has it. `false` where nothing has
    /// changed. This is not the user's doing, so `u` does not take it back.
    fn console_by_calendars(&mut self) -> bool {
        let today = self.date.date_naive();
        let state = (self.board.overlay().digest(), self.board.subscriptions().iter().filter(|subscription| subscription.enabled).map(|subscription| subscription.id).collect(), today);
        // What days it holds is said by every fetch; before the first there is
        // nothing to compare, nor while the list of calendars cannot be read.
        let Some(covers) = self.board.overlay().covers.filter(|_| self.console.looked.as_ref() != Some(&state) && !self.board.subscriptions().is_empty()) else { return false };
        self.console.looked = Some(state);
        let held = self.console_held();
        let (overlay, subscriptions) = (self.board.overlay(), self.board.subscriptions());
        let before = self.console.said.clone();
        let look = Look { plan: &held.plan, marks: &self.console.marks, filters: &self.feed_filters, subscriptions, until: covers.until };
        let now = Said::of(overlay, subscriptions, self.date, &before);
        let read = |calendar| before.was_read(overlay, calendar);
        let noticed = look.notice(&before, &now, read);
        let after = now.after(&before, subscriptions, read);
        let changed = !noticed.moved.is_empty() || !noticed.renamed.is_empty() || noticed.changes != self.console.marks.changes;
        if changed {
            // The marks first: they are what knows the items by the entries.
            self.console.marks.follow(&noticed.moved, &noticed.renamed);
            self.console.marks.changes = noticed.changes;
            self.console.changes += 1;
            self.console_save_marks();
            let held = self.console_held();
            let along = Look { plan: &held.plan, marks: &self.console.marks, filters: &self.feed_filters, subscriptions: self.board.subscriptions(), until: covers.until }.along(&noticed.went);
            if !along.is_empty()
                && let Some(error) = self.console_write(&along).refused
            {
                self.console.desk.warn(format!("A calendar has moved a deadline, but its task could not go along: {}", error.message));
            } else if noticed.count > 0 && self.console.desk.mode() == Mode::Rest {
                let count = self.console_held().plan.inbox.iter().filter(|waiting| waiting.is_change()).count();
                let things = if count == 1 { "1 thing".to_string() } else { format!("{count} things") };
                self.console.desk.say(format!("A calendar update arrived: {things} you had sorted changed · i to look"));
            }
        }
        if after != before
            && self.console_keeps()
            && let Err(error) = after.save(&self.dirs.data)
        {
            self.console.desk.warn(format!("What the calendars said could not be saved: {error}"));
        }
        self.console.said = after;
        changed
    }

    /// What a calendar has brought is handled by the rules that were made for
    /// its kind, and that is said. `u` still takes back what the user did last.
    /// `false` where there is nothing to do.
    fn console_by_rules(&mut self) -> bool {
        if self.console.rules_rest {
            return false;
        }
        let Some((edits, handled)) = self.console_held().plan.follow_rules() else { return false };
        let Written { done, refused, .. } = self.console_write(&edits);
        let says = match refused {
            Some(error) => {
                // Half of it would be made again at the next try. So nothing of
                // it stays, and there is none.
                self.console.rules_rest = true;
                self.console_write(&done.iter().rev().map(Edit::inverse).collect::<Vec<Edit>>());
                format!("Your rules for the inbox rest: {}", error.message)
            }
            None if handled == 1 => "1 new entry of a calendar was handled by your rules".into(),
            None => format!("{handled} new entries of your calendars were handled by your rules"),
        };
        if self.console.desk.mode() == Mode::Rest {
            self.console.desk.say(says);
        }
        true
    }

    // ------------------------------------------------------------ the keys

    /// The keys act on the board, or write in the typed line; nothing answers
    /// while the notes have the keyboard or a window lies over the board.
    pub(super) fn console_keys(&mut self, ctx: &Context, pen: &Pen, covered: bool) {
        let mut keyboard = std::mem::take(&mut self.console.keyboard);
        // What had the keyboard when the frame began: Escape has let go of the
        // notes by now, and was meant for them. Under a page they have nothing.
        let elsewhere = self.notes_focused && self.console.page.is_none();
        let fields = [side::FIELD, side::notes_text()].map(|[x, y, w, h]| pen.rect(x, y, w, h));
        keyboard.keys(self, ctx, &fields, covered, elsewhere);
        self.console.keyboard = keyboard;
    }

    /// The typed line's own keys, after its field.
    pub(super) fn console_line_keys(&mut self, ctx: &Context) {
        let mut keyboard = std::mem::take(&mut self.console.keyboard);
        keyboard.own(self, ctx);
        self.console.keyboard = keyboard;
    }

    // ------------------------------------------------------------ changes

    /// Does what a key or the mouse asked for. `selected` is what was selected
    /// before it. `false` where the board refused a change.
    pub(super) fn console_act(&mut self, act: Act, selected: Option<u64>) -> bool {
        let done = match act {
            Act::Nothing | Act::Shown => true,
            Act::Edit(edits) => self.console_carry_out(&edits, selected),
            Act::Undo => {
                self.console_take_back();
                true
            }
            Act::Page(page) => {
                self.console_open(page);
                true
            }
            Act::Window(window) => {
                self.console_set(plan::Settings { window, ..self.console.settings });
                true
            }
        };
        self.console_followed();
        done
    }

    /// What this desktop has settled about its days is changed, and can be
    /// taken back. `false` where nothing is different.
    pub(super) fn console_set(&mut self, settings: plan::Settings) -> bool {
        let before = self.console.settings;
        if before == settings {
            return false;
        }
        self.console_settle(settings);
        self.console.undo = Some(Undo { back: Back::Settings(before), today: self.date.date_naive(), selected: self.console.desk.returns_to() });
        true
    }

    /// The settings are these, on the screen at once and in their file.
    fn console_settle(&mut self, settings: plan::Settings) {
        let (before, after) = (crate::console::days::written(&self.console.settings), crate::console::days::written(&settings));
        self.console.settings = settings;
        self.console.held = None;
        for ((key, was), (_, value)) in before.into_iter().zip(after) {
            if was.to_string() != value.to_string() {
                self.persist_config_value(key, value);
            }
        }
    }

    fn console_carry_out(&mut self, edits: &[Edit], selected: Option<u64>) -> bool {
        let today = self.date.date_naive();
        let Written { done, refused, .. } = if demo() {
            let edits = self.console_held().plan.numbered(edits);
            self.console.played.extend(edits.iter().cloned());
            self.console.changes += 1;
            Written { done: edits, ..Written::default() }
        } else {
            self.console_write(edits)
        };
        self.console.desk.carried_out(&done);
        // Where nothing was done, the change before it is still the last one.
        if !done.is_empty() {
            self.console.undo = Some(Undo { back: Back::Edits(done.iter().rev().map(Edit::inverse).collect()), today, selected });
        }
        match refused {
            Some(error) => {
                self.console.desk.hand = None;
                self.console.desk.warn(format!("Not changed: {}", error.message));
                false
            }
            None => true,
        }
    }

    /// `u`: the last change is taken back, and only that one.
    fn console_take_back(&mut self) {
        let Some(Undo { back, today, selected }) = self.console.undo.take() else {
            self.console.desk.say("Nothing to take back");
            return;
        };
        let waited = self.console_held().plan.inbox.len();
        let done = match back {
            Back::Settings(settings) => {
                self.console_settle(settings);
                Ok(None)
            }
            Back::Archive { id, archived_at, dropped } => {
                let at = Some(archived_at);
                let command = if dropped { Command::Delete { id, at } } else { Command::Complete { id, at } };
                let done = self.board.apply(command).map(|_| None);
                self.after_board_change(false);
                self.console.changes += 1;
                done.map_err(|error| format!("Not taken back: {}", error.message))
            }
            Back::Edits(mut edits) => {
                let days = (self.date.date_naive() - today).num_days() as i32;
                edits.iter_mut().for_each(|edit| edit.after_midnight(days));
                self.console_carry_back(&edits)
            }
        };
        match done {
            Ok(stays) => {
                self.console.desk.returned(selected);
                match stays {
                    None => {
                        let held = self.console_held();
                        self.console.desk.taken_back(&held.plan, waited);
                    }
                    Some(what) => self.console.desk.warn(format!("Taken back, but {what}")),
                }
            }
            Err(why) => self.console.desk.warn(why),
        }
    }

    /// Carries out the edits that take others back: with what had to stay, or
    /// why it could not be.
    fn console_carry_back(&mut self, edits: &[Edit]) -> Result<Option<String>, String> {
        if demo() {
            let kept = self.console.played.len().saturating_sub(edits.len());
            self.console.played.truncate(kept);
            self.console.changes += 1;
            return Ok(None);
        }
        let held = self.console_held();
        let desktop = Desktop { deck: &mut self.board, marks: &mut self.console.marks, feeds: &held.feeds, today: self.date.date_naive() };
        if !desktop.can(edits) {
            // A whole plan is taken back by the menu, too, and by all that is
            // still as it was.
            let menu = if edits.iter().any(|edit| matches!(edit, Edit::Plans { .. })) { " · the menu can bring back the plan from before" } else { "" };
            return Err(format!("The board has changed since, so this cannot be taken back{menu}"));
        }
        let Written { refused, stays, .. } = self.console_write(edits);
        if let Some(error) = refused {
            return Err(format!("Not taken back: {}", error.message));
        }
        Ok(stays.first().map(|stays| match stays {
            Stays::Length(minutes) => format!("its {} stay: the board cannot clear a length yet", layout::duration(*minutes)),
            Stays::Severity(level) => format!("its severity {level} stays: the board cannot clear one yet"),
            Stays::Quarters(start, end) => format!("the board keeps quarters of an hour: it is {} now", crate::plan::typed::hours(*start, *end)),
        }))
    }

    /// Writes edits to the board and to this desktop's marks.
    fn console_write(&mut self, edits: &[Edit]) -> Written {
        let held = self.console_held();
        let today = self.date.date_naive();
        // A whole plan goes in many steps, and each is on the board at once.
        // The one it replaces is written down before the first of them, so that
        // the menu can bring it back also when the app ends on the way.
        if let Some(plans) = edits.iter().find_map(|edit| if let Edit::Plans { to, .. } = edit { Some(to) } else { None })
            && self.console_keeps()
        {
            let mut marks = self.console.marks.clone();
            marks.keep_plans(plans, today);
            // Where that fails it is said below, when all of them are written.
            let _ = marks.save(&self.dirs.data);
        }
        let written = Desktop { deck: &mut self.board, marks: &mut self.console.marks, feeds: &held.feeds, today }.carry_out(edits);
        self.after_board_change(false);
        self.console.changes += 1;
        self.console_save_marks();
        written
    }

    /// Whether this window writes this desktop's own files: not where they could
    /// not be read, nor where the board could not be opened, which another
    /// window may have.
    fn console_keeps(&self) -> bool {
        !self.console.files_rest && self.board.device().is_some()
    }

    pub(super) fn console_save_marks(&mut self) {
        if !self.console_keeps() {
            return;
        }
        self.console.marks.tidy(&self.board.items, self.date);
        if let Err(error) = self.console.marks.save(&self.dirs.data) {
            self.console.desk.warn(format!("This desktop's marks could not be saved: {error}"));
        }
    }

    // ------------------------------------------------------------ the mouse

    /// The mouse on the board, the list and the cards. `spots` are the places
    /// that answer for themselves: the strips' keys. What the pointer did since
    /// the last frame is gone through in order, so that a press counts where it
    /// was made also when frames are slow.
    pub(super) fn console_mouse(&mut self, ui: &Ui, pen: &Pen, laid: &Laid, deck: &side::Placed, list: &[f32; 4], spots: &[[f32; 4]]) {
        let (events, at, down, time) = ui.input(|i| {
            let ours = |event: &&egui::Event| matches!(event, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::PointerGone);
            (i.events.iter().filter(ours).cloned().collect::<Vec<_>>(), i.pointer.latest_pos(), i.pointer.primary_down(), i.time)
        });
        let place = Places { deck, list, spots };
        for event in events {
            match event {
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, .. } => self.console_pressed(ui, pen, laid, &place, pos),
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, .. } => {
                    self.console_moved(laid, pen.on_stage(pos), time);
                    self.console_released();
                }
                egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed: true, .. } => self.console_asked(ui, pen, laid, &place, pos),
                egui::Event::PointerMoved(pos) => self.console_moved(laid, pen.on_stage(pos), time),
                _ => {}
            }
        }
        if self.console.grabbed.is_some() {
            match at {
                // The system took the pointer away: nothing was meant.
                _ if !down => self.console.grabbed = None,
                // It may rest where it is, and open a day by that.
                Some(at) => self.console_moved(laid, pen.on_stage(at), time),
                // Over the window's edge it is still held.
                None => {}
            }
            ui.ctx().request_repaint();
        } else if let Some(on) = at.and_then(|at| self.console_on(ui, pen, laid, &place, at)) {
            self.console_point(ui, on);
            // A day that would be of another kind is told of as it would be.
            if let Some(text) = told_of(&laid.shown().plan, self.console.desk.offer.as_ref(), on) {
                // All of it, for what the board had no room to say.
                ui.interact(ui.max_rect(), egui::Id::new(("console_told", &text)), egui::Sense::hover()).on_hover_text_at_pointer(text);
            }
        }
    }

    /// What of the board or the list is at a place of the window, where nothing
    /// lies over it.
    fn console_on(&self, ui: &Ui, pen: &Pen, laid: &Laid, place: &Places, at: Pos2) -> Option<Hit> {
        let (x, y) = pen.on_stage(at);
        let inside = |[left, top, w, h]: &[f32; 4]| (*left..left + w).contains(&x) && (*top..top + h).contains(&y);
        if ui.ctx().layer_id_at(at).is_some_and(|layer| layer.order != egui::Order::Background) || place.spots.iter().any(inside) {
            return None;
        }
        if inside(place.list) {
            return self.console_task_at(&laid.held, y - place.list[1]).map(Hit::Task);
        }
        if let Some(day) = board::kind_at(pen, &laid.board, x, y) {
            return Some(Hit::Kind(day));
        }
        hit(&laid.board, &laid.scale, x, y).filter(|_| y >= layout::BOARD_TOP as f32)
    }

    fn console_pressed(&mut self, ui: &Ui, pen: &Pen, laid: &Laid, place: &Places, at: Pos2) {
        let (x, y) = pen.on_stage(at);
        let inside = |[left, top, w, h]: [f32; 4]| (left..left + w).contains(&x) && (top..top + h).contains(&y);
        if inside(side::FIELD) {
            // The field takes the keyboard itself.
            return;
        }
        self.console.desk.said = None;
        if self.console.desk.offer.is_some() {
            // It is decided first: a press does at once what little it may, and
            // no drag begins.
            let on = self.console_on(ui, pen, laid, place, at);
            let apart = place.spots.iter().any(|spot| inside(*spot)) || inside(side::NOTES.plate()) || ui.ctx().layer_id_at(at).is_some_and(|layer| layer.order != egui::Order::Background);
            match on.filter(|on| !matches!(on, Hit::Kind(_))) {
                Some(on) => {
                    let held = self.console_followed();
                    let selected = self.console.desk.returns_to();
                    let act = self.console.desk.click(&self.console_scene(&held), on);
                    self.console_act(act, selected);
                }
                None if apart => {}
                None => drop(self.console.desk.undecided()),
            }
            return;
        }
        if self.console.desk.line.open {
            let held = self.console_followed();
            let found = self.console.desk.found(&self.console_scene(&held));
            // A search ends at the row that is pressed.
            let row = found.filter(|_| inside(*place.list)).and_then(|(found, _)| {
                let rows = found_list(&held.plan, &found, held.load.as_ref());
                Some((row_at(&rows, self.console.found_scroll, y - place.list[1])?, found))
            });
            let_go(ui.ctx(), &self.console.desk.line);
            self.console.desk.leave_line();
            if let Some((at, found)) = row {
                self.console.desk.go_to_found(&held.plan, &found, at);
                return;
            }
        }
        if self.console_card(place.deck, &inside) {
            return;
        }
        if inside(side::SAID) && matches!(self.console.desk.mode(), Mode::Rest | Mode::Picked) {
            let held = self.console_followed();
            let selected = self.console.desk.returns_to();
            let act = self.console.desk.edit_shown(&self.console_scene(&held));
            self.console_act(act, selected);
            return;
        }
        self.console.grabbed = self.console_on(ui, pen, laid, place, at).map(|on| Grabbed { on, from: (x, y), drag: None, moved: false, rests: None });
    }

    /// The pointer has moved, or rests, with something held or not.
    fn console_moved(&mut self, laid: &Laid, (x, y): (f32, f32), time: f64) {
        let Some(mut grabbed) = self.console.grabbed.take() else { return };
        let held = self.console_followed();
        let scene = Scene { plan: &held.plan, order: &held.order, parts: held.parts };
        if !grabbed.moved && (x - grabbed.from.0).hypot(y - grabbed.from.1) >= DRAG_FROM {
            grabbed.moved = true;
            grabbed.drag = Drag::begin(&scene, grabbed.on, self.console.desk.selected, &laid.scale);
            if grabbed.drag.is_some() {
                self.console.desk.hand = None;
                self.console.desk.picked = None;
            }
        }
        if let Some(drag) = &mut grabbed.drag {
            let there = under(&laid.board, &laid.scale, x, y);
            drag.over(&scene, &laid.scale, x - layout::LABEL as f32, there);
            // Resting on a small day opens it.
            let small = match there {
                Under::Row { day, compact: true } | Under::Cell { day } if day >= 0 && !matches!(drag.grip, Grip::Open { .. }) => Some(day),
                _ => None,
            };
            match (small, grabbed.rests) {
                (Some(day), Some((on, since))) if day == on => {
                    if time - since > OPENS_AFTER && self.console.desk.view.front != Some(day) {
                        self.console.desk.view.step(&held.plan, Step::Front(day));
                    }
                }
                (Some(day), _) => grabbed.rests = Some((day, time)),
                (None, _) => grabbed.rests = None,
            }
        }
        self.console.grabbed = Some(grabbed);
    }

    /// The press is over: a drag lands, and what was not moved was a click.
    fn console_released(&mut self) {
        let Some(grabbed) = self.console.grabbed.take() else { return };
        let held = self.console_followed();
        let scene = Scene { plan: &held.plan, order: &held.order, parts: held.parts };
        let selected = self.console.desk.returns_to();
        let act = match (&grabbed.drag, grabbed.moved) {
            (Some(drag), _) => self.console.desk.release(&scene, drag),
            (None, false) => {
                if let Hit::Kind(day) = grabbed.on {
                    self.console.menu = Some(Menu::Day { day, at: grabbed.from.into() });
                    return;
                }
                self.console.desk.click(&scene, grabbed.on)
            }
            (None, true) => Act::Nothing,
        };
        self.console_act(act, selected);
    }

    /// The other button opens the small menu of a block or an event, where it
    /// has one.
    fn console_asked(&mut self, ui: &Ui, pen: &Pen, laid: &Laid, place: &Places, at: Pos2) {
        if self.console.grabbed.is_some() || self.console.desk.hand.is_some() || self.console.desk.undecided() {
            return;
        }
        let (x, y) = pen.on_stage(at);
        let item = match self.console_on(ui, pen, laid, place, at) {
            Some(Hit::Block { id, .. }) => Item::Block(id),
            Some(Hit::Event { id, day, .. } | Hit::Listed { id, day, .. }) if day >= 0 => Item::Event(id),
            // Routines are no items to the other button, but they have a menu.
            Some(Hit::Open { day, .. }) if day >= 0 => match zone(&laid.board, x, y) {
                Some(id) => Item::Event(id),
                None => return,
            },
            _ => return,
        };
        let held = self.console_followed();
        if !Desk::choices(&held.plan, item).is_empty() {
            self.console.menu = Some(Menu::Item { item, at: [x, y] });
        }
    }

    /// The task whose row is `down` points under the list's upper edge.
    fn console_task_at(&self, held: &super::Held, down: f32) -> Option<u64> {
        let row = row_at(&held.tasks, self.console.scroll, down)?;
        if let ListRow::Task(task) = &held.tasks[row] { Some(task.id) } else { None }
    }

    /// A press on one of the cards opens it, or closes it; one on an answer
    /// gives it. `false` where the press was on none.
    fn console_card(&mut self, deck: &side::Placed, inside: &dyn Fn([f32; 4]) -> bool) -> bool {
        let on = |card: Option<(f32, f32)>| card.is_some_and(|(top, tall)| inside([side::SAID[0], top, side::SAID[2], tall]));
        let held = self.console_followed();
        let says = self.console_says(&held);
        let (places, answers, otherwise) = if on(deck.follow_up) {
            (&deck.answers, says.question.map(|question| question.answers), 'c')
        } else if on(deck.inbox) {
            (&deck.sorts, says.card.map(|card| card.answers), 'i')
        } else {
            return false;
        };
        let answer = places.iter().position(|place| inside(*place)).and_then(|at| answers?.get(at).copied());
        let key = match answer {
            Some(("Enter", _)) => Press::Enter,
            Some(("Del", _)) => Press::Remove,
            Some((key, _)) => Press::Key(key.chars().next().unwrap_or(otherwise)),
            None => Press::Key(otherwise),
        };
        let selected = self.console.desk.returns_to();
        // One card is put away before the other opens.
        if key == Press::Key('i') && self.console.desk.inbox.is_none() {
            self.console.desk.asking = None;
        } else if key == Press::Key('c') && self.console.desk.asking.is_none() {
            self.console.desk.inbox = None;
        }
        let act = self.console.desk.press(&self.console_scene(&held), key);
        self.console_act(act, selected);
        true
    }

    /// The pointer's shape says what a press would do.
    fn console_point(&self, ui: &Ui, on: Hit) {
        use egui::CursorIcon;
        let icon = match on {
            Hit::Block { end: Some(_), .. } => CursorIcon::ResizeHorizontal,
            Hit::Block { .. } | Hit::Task(_) => CursorIcon::Grab,
            Hit::Open { free: Some(_), .. } if self.console.desk.selected.is_some() => CursorIcon::Copy,
            Hit::Kind(_) | Hit::Proposed(_) => CursorIcon::PointingHand,
            Hit::Day(day) | Hit::Listed { day, .. } | Hit::Open { day, compact: true, .. } if day >= 0 => CursorIcon::PointingHand,
            _ => return,
        };
        ui.ctx().set_cursor_icon(icon);
    }

    /// What is dragged, over everything else.
    pub(super) fn console_dragged(&self, ui: &Ui, pen: &Pen, laid: &Laid) {
        let Some(drag) = self.console.grabbed.as_ref().and_then(|grabbed| grabbed.drag.as_ref()) else { return };
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let Some((x, y)) = ui.input(|i| i.pointer.latest_pos()).map(|at| pen.on_stage(at)) else { return };
        match (&drag.grip, drag.target) {
            // An end that is pulled shows on the board itself.
            (Grip::Start { .. } | Grip::End { .. }, _) => {}
            (_, Some((_, (start, end)))) => {
                let left = layout::LABEL as f32 + laid.scale.x(start) as f32;
                side::dragged(pen, left, y - 10.0, (laid.scale.x(end) - laid.scale.x(start)) as f32, true, &drag.says);
            }
            (Grip::Block { off, .. }, None) => side::dragged(pen, x - off, y - 10.0, drag.wide, false, &drag.says),
            _ => side::dragged(pen, x, y - 10.0, drag.wide, false, &drag.says),
        }
    }

    /// Scrolls the list so that a task that was just selected is in sight.
    pub(super) fn console_show_selected(&mut self, held: &super::Held, room: f32) {
        let selected = self.console.desk.selected;
        if self.console.shown != selected {
            self.console.shown = selected;
            let row = held.tasks.iter().position(|row| matches!(row, ListRow::Task(task) if Some(task.id) == selected));
            if let Some(row) = row {
                self.console.scroll = scrolled_to(&held.tasks, row, self.console.scroll, room);
            }
        }
    }
}

/// The row of a list that is `down` points under its upper edge.
fn row_at(rows: &[ListRow], scroll: f32, down: f32) -> Option<usize> {
    let mut top = -scroll;
    rows.iter().position(|row| {
        let here = (top..top + row.height()).contains(&down);
        top += row.height();
        here
    })
}

/// What a key means to the board. Letters and digits go by the key, signs by
/// what was typed, for they sit elsewhere on every keyboard, and so do the
/// digits where these need Shift. A key that is held down moves on, but does
/// not change the board again and again. `by` is the key that has written a
/// text.
pub(super) fn press_of(event: &egui::Event, by: Option<&egui::Event>) -> Option<Press> {
    let (key, repeat, modifiers) = match event {
        egui::Event::Text(text) => {
            let held = matches!(by, Some(egui::Event::Key { repeat: true, .. }));
            return match text.as_str() {
                "{" | "[" => Some(Press::Shorter),
                "}" | "]" => Some(Press::Longer),
                _ if held => None,
                "*" => Some(Press::Key('*')),
                "/" => Some(Press::Key('/')),
                "?" => Some(Press::Key('?')),
                digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                    let digit = Press::Key(char::from(digit.as_bytes()[0]));
                    // Unless the key has said so itself.
                    Some(digit).filter(|_| by.and_then(|key| press_of(key, None)) != Some(digit))
                }
                _ => None,
            };
        }
        egui::Event::Key { key, pressed: true, repeat, modifiers, .. } => (*key, *repeat, *modifiers),
        _ => return None,
    };
    if modifiers.ctrl || modifiers.command || modifiers.alt {
        return (key == Key::Z && modifiers.command && !modifiers.alt && !modifiers.shift && !repeat).then_some(Press::Key('u'));
    }
    let shift = modifiers.shift;
    let moves = match key {
        Key::ArrowLeft => Some(if shift { Press::Shorter } else { Press::Left }),
        Key::ArrowRight => Some(if shift { Press::Longer } else { Press::Right }),
        Key::Tab => Some(if shift { Press::BackTab } else { Press::Tab }),
        _ if shift => None,
        Key::ArrowUp => Some(Press::Up),
        Key::ArrowDown => Some(Press::Down),
        Key::PageDown => Some(Press::Further),
        Key::PageUp => Some(Press::Nearer),
        Key::J | Key::K | Key::L | Key::H => key.name().chars().next().map(|letter| Press::Key(letter.to_ascii_lowercase())),
        _ => None,
    };
    if moves.is_some() || repeat {
        return moves;
    }
    match key {
        Key::Escape => Some(Press::Escape),
        Key::Enter | Key::Space => Some(Press::Enter),
        Key::Delete | Key::Backspace => Some(Press::Remove),
        _ => {
            // Letters and digits are called by themselves.
            let mut name = key.name().chars();
            match (name.next(), name.next()) {
                (Some(one), None) if shift => one.is_ascii_alphabetic().then(|| Press::Alone(one.to_ascii_lowercase())),
                (Some(one), None) if one.is_ascii_alphanumeric() => Some(Press::Key(one.to_ascii_lowercase())),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers};

    fn key(key: Key, modifiers: Modifiers, repeat: bool) -> Option<Press> {
        press_of(&Event::Key { key, physical_key: None, pressed: true, repeat, modifiers }, None)
    }

    /// A key means the same on every keyboard, and one that is held down only
    /// moves.
    #[test]
    fn keys_are_read_by_what_they_say() {
        let (none, shift, command) = (Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND);
        assert_eq!([Key::J, Key::Num3, Key::X].map(|k| key(k, none, false)), [Some(Press::Key('j')), Some(Press::Key('3')), Some(Press::Key('x'))]);
        assert_eq!([Key::Space, Key::Enter, Key::Backspace, Key::Delete].map(|k| key(k, none, false)), [Some(Press::Enter), Some(Press::Enter), Some(Press::Remove), Some(Press::Remove)]);
        assert_eq!((key(Key::ArrowRight, shift, false), key(Key::ArrowRight, none, false)), (Some(Press::Longer), Some(Press::Right)));
        assert_eq!((key(Key::Tab, none, false), key(Key::Tab, shift, false)), (Some(Press::Tab), Some(Press::BackTab)));
        assert_eq!(["{", "[", "}", "]", "*", "x", " "].map(|t| press_of(&Event::Text(t.into()), None)), [Some(Press::Shorter), Some(Press::Shorter), Some(Press::Longer), Some(Press::Longer), Some(Press::Key('*')), None, None]);
        assert_eq!(press_of(&Event::Text("?".into()), None), Some(Press::Key('?')), "wherever it is on a keyboard");
        assert_eq!((key(Key::Z, command, false), key(Key::X, command, false), key(Key::J, Modifiers::ALT, false), key(Key::J, shift, false)), (Some(Press::Key('u')), None, None, Some(Press::Alone('j'))));
        assert_eq!((key(Key::A, shift, false), key(Key::Num8, shift, false), key(Key::A, shift, true)), (Some(Press::Alone('a')), None, None), "Shift is for one alone");
        assert_eq!([Key::X, Key::Enter, Key::Delete, Key::Escape, Key::U, Key::P].map(|k| key(k, none, true)), [None; 6], "held down");
        assert_eq!([Key::J, Key::ArrowDown, Key::PageDown].map(|k| key(k, none, true)), [Some(Press::Key('j')), Some(Press::Down), Some(Press::Further)]);
        assert_eq!(key(Key::F4, none, false), None);
        assert_eq!(press_of(&Event::Key { key: Key::J, physical_key: None, pressed: false, repeat: false, modifiers: none }, None), None);
        // A sign knows by its key whether that is held down, and a digit
        // whether the key has said it: a French 4 is written with Shift.
        let written = |text: &str, key: Key, modifiers, repeat| press_of(&Event::Text(text.into()), Some(&Event::Key { key, physical_key: None, pressed: true, repeat, modifiers }));
        assert_eq!(["*", "?", "/", "4"].map(|sign| written(sign, Key::Quote, shift, true)), [None; 4]);
        assert_eq!((written("*", Key::Quote, shift, false), written("}", Key::Num0, none, true)), (Some(Press::Key('*')), Some(Press::Longer)));
        assert_eq!((written("4", Key::Num4, none, false), written("4", Key::Num4, shift, false), written("'", Key::Quote, none, false)), (None, Some(Press::Key('4')), None));
    }
}

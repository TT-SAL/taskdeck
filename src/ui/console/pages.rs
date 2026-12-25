//! CONSOLE's pages in the window: the settings and the archive, each over the
//! whole board (DOCUMENTATION.md §14.19). What they hold and what their keys do
//! is `console::page`'s, how they look `skin::console::page`'s; here a page
//! meets the mouse, the board and the settings' file.

use super::*;
use crate::board::Command;
use crate::console::page::{self, ArchiveRow, Button, Contents, Control, Does, Field, Holds, List, OnPage, Open, Section, Setting};
use crate::console::write::Back;
use crate::skin::console::page as paint;

/// The page in front.
pub(super) struct Opened {
    open: Open,
    /// How far what it holds is scrolled, and what it was last scrolled for:
    /// the control or the row the keys act on.
    scroll: f32,
    shown: Option<usize>,
    /// The field that is being written, once it has the keyboard.
    begun: Option<Field>,
    /// The archive's rows, of this version of the board and this day.
    rows: Option<(u64, NaiveDate, Rc<Vec<ArchiveRow>>)>,
    /// What answers on the page with the settings, as it was last.
    controls: Vec<Control>,
}

impl TaskApp {
    /// Opens a page over the board.
    pub(super) fn console_open(&mut self, page: Page) {
        // A preview is decided before anything else changes.
        if self.console.desk.undecided() {
            return;
        }
        self.console.desk.leave_line();
        self.console.desk.said = None;
        self.console.menu = None;
        self.console.grabbed = None;
        self.console.page = Some(Opened { open: Open::new(page), scroll: 0.0, shown: None, begun: None, rows: None, controls: Vec::new() });
    }

    /// The calendars as the page with the settings has them.
    fn console_calendars(&self, plan: &Plan) -> Vec<OnPage> {
        let of = |at: usize| match at {
            _ if demo() => Ok(at as u64),
            plan::ROUTINES => Err("time that is spoken for, see below"),
            plan::JOB => Err("the hours of your usual week"),
            _ => at.checked_sub(plan::JOB + 1).and_then(|at| self.board.subscriptions().get(at)).map(|subscription| subscription.id).ok_or("what you add yourself"),
        };
        let name = |at: usize, name: &str| if at == plan::JOB && !demo() { "Your job".to_string() } else { name.to_string() };
        let mut calendars: Vec<OnPage> = plan.calendars.iter().enumerate().map(|(at, calendar)| OnPage { at, letters: calendar.letters.clone(), name: name(at, &calendar.name), of: of(at) }).collect();
        // The routines' last: they are no calendar that events come from.
        calendars.sort_by_key(|calendar| calendar.at == plan::ROUTINES);
        calendars
    }

    /// What the page with the settings holds.
    fn console_sections(&mut self) -> ([Vec<Section>; 2], Vec<OnPage>) {
        let held = self.console_held();
        let plan = &held.plan;
        let calendars = self.console_calendars(plan);
        let sections = page::settings(plan.bedtime(0), &calendars, &plan.routines(), &plan.sorting.rules);
        // Another device may have taken a calendar or a routine away.
        if let Some(page) = &mut self.console.page {
            let controls = page::controls(&sections);
            page.open.moved(&page.controls, &controls);
            page.controls = controls;
        }
        (sections, calendars)
    }

    /// The archive's rows as its page shows them.
    fn console_archive_rows(&mut self) -> Rc<Vec<ArchiveRow>> {
        let (version, today) = (self.board.version(), self.date.date_naive());
        let known = self.console.page.as_ref().and_then(|page| page.rows.as_ref()).filter(|(of, day, _)| (*of, *day) == (version, today));
        if let Some((.., rows)) = known {
            return rows.clone();
        }
        let rows = Rc::new(if demo() { page::archive(&demo_archive(), today) } else { page::archive(self.board.archive.entries(), today) });
        if let Some(page) = &mut self.console.page {
            if let Some((.., before)) = &page.rows {
                page.open.follow(before, &rows);
            }
            page.rows = Some((version, today, rows.clone()));
        }
        rows
    }

    /// A key, while a page is open.
    pub(super) fn console_page_pressed(&mut self, key: Press) {
        self.console.desk.said = None;
        let (sections, calendars) = self.console_sections();
        let (controls, rows) = (page::controls(&sections), self.console_archive_rows().len());
        let (settings, sorting) = (self.console.settings, self.console_held().plan.sorting.clone());
        let Some(page) = &mut self.console.page else { return };
        let does = page.open.press(key, &Contents { controls: &controls, holds: Holds { settings: &settings, sorting: &sorting, calendars: &calendars }, rows });
        self.console_page_does(does);
    }

    /// Whether something is being written on the page in front.
    pub(super) fn console_page_writes(&self) -> bool {
        self.console.page.as_ref().is_some_and(|page| page.open.writes.is_some())
    }

    /// What was decided about the calendars is now this. `false` where it could
    /// not be written, which is said.
    pub(super) fn console_sort(&mut self, sorting: crate::plan::sorting::Sorting) -> bool {
        let edit = self.console_held().plan.sorted(sorting);
        let selected = self.console.desk.returns_to();
        self.console.desk.said = None;
        self.console_act(Act::Edit(vec![edit]), selected)
    }

    fn console_page_does(&mut self, does: Does) {
        let selected = self.console.desk.returns_to();
        match does {
            Does::Shown => {}
            Does::Close => self.console.page = None,
            Does::Undo => drop(self.console_act(Act::Undo, selected)),
            Does::Write(field, text) => {
                let (held, settings) = (self.console_held(), self.console.settings);
                let calendars = self.console_calendars(&held.plan);
                match field.write(Holds { settings: &settings, sorting: &held.plan.sorting, calendars: &calendars }, &text) {
                    Ok(sorting) if sorting == *held.plan.sorting => {}
                    Ok(sorting) => drop(self.console_sort(sorting)),
                    Err(why) => self.console.desk.warn(why),
                }
            }
            Does::Set(setting @ Setting::Role(_), value) => {
                if let Some(sorting) = setting.sort(&self.console_held().plan.sorting, value) {
                    self.console_sort(sorting);
                }
            }
            Does::Set(setting, value) => {
                let to = setting.choose(&self.console.settings, value);
                if self.console_set(to)
                    && let Some(text) = setting.says(&to)
                {
                    self.console.desk.said = Some(crate::console::desk::Said { text, undo: true, warns: false, archives: None });
                }
            }
            Does::Push(button) => self.console_push(button),
            Does::PutBack(at) => {
                if let Some(row) = self.console_archive_rows().get(at) {
                    self.console_put_back(row);
                }
            }
            Does::Forget(at) => {
                if let Some(row) = self.console_archive_rows().get(at) {
                    self.console_forget(row);
                }
            }
        }
    }

    fn console_push(&mut self, button: Button) {
        match button {
            Button::EditRoutine(id) | Button::RemoveRoutine(id) => {
                let choice = if button == Button::EditRoutine(id) { Choice::Edit } else { Choice::RemoveEvent };
                if choice == Choice::Edit {
                    // The line is on the board.
                    self.console.page = None;
                }
                self.console_choose(Item::Event(EventId::Item(id)), choice);
                if let Some(page) = &mut self.console.page {
                    // Its button went with it.
                    page.open.at = None;
                }
            }
            Button::RemoveRule(at) => {
                let mut sorting = (*self.console_held().plan.sorting).clone();
                if at < sorting.rules.len() {
                    let rule = sorting.rules.remove(at);
                    if self.console_sort(sorting) {
                        let text = format!("The rule for {} is removed; what it did stays", rule.label);
                        self.console.desk.said = Some(crate::console::desk::Said { text, undo: true, warns: false, archives: None });
                    }
                }
                if let Some(page) = &mut self.console.page {
                    page.open.at = None;
                }
            }
            Button::Others => {
                self.console.page = None;
                self.settings_flag = true;
            }
            Button::Search => {
                self.console.page = None;
                if !self.archive_view.open {
                    self.toggle_archive();
                }
            }
        }
    }

    /// Puts a row of the archive back on the board. This can be taken back; it
    /// is then in the archive as if it had never left it.
    fn console_put_back(&mut self, row: &ArchiveRow) {
        if demo() {
            return;
        }
        let (today, selected) = (self.date.date_naive(), self.console.desk.returns_to());
        let page::ArchiveRow { key, name, dropped, .. } = row;
        match self.board.apply(Command::Restore { id: key.id, archived_at: key.archived_at }) {
            Ok(reply) => {
                let back = Back::Archive { id: reply.id.unwrap_or(key.id), archived_at: key.archived_at, dropped: *dropped };
                self.console.undo = Some(Undo { back, today, selected });
                self.console.desk.said = Some(crate::console::desk::Said { text: format!("Put back: {name}"), undo: true, warns: false, archives: None });
            }
            Err(error) => self.console.desk.warn(format!("Not put back: {}", error.message)),
        }
        self.after_board_change(false);
        self.console.changes += 1;
    }

    /// Forgets a row of the archive for good: the one change that nothing
    /// takes back.
    fn console_forget(&mut self, row: &ArchiveRow) {
        if demo() {
            return;
        }
        match self.board.apply(Command::ForgetArchived { id: row.key.id, archived_at: row.key.archived_at }) {
            Ok(_) => {
                self.console.undo = None;
                self.console.desk.say(format!("Forgotten for good: {}", row.name));
            }
            Err(error) => self.console.desk.warn(format!("Not forgotten: {}", error.message)),
        }
        self.after_board_change(false);
        self.console.changes += 1;
    }

    // ------------------------------------------------------------ in the window

    /// The page in front, over everything on the board; under a window of the
    /// app that is open over it.
    pub(super) fn console_page(&mut self, ui: &Ui, pen: &Pen, under_a_window: bool) {
        let Some(page) = &self.console.page else { return };
        let (which, stage) = (page.open.page, pen.rect(0.0, 0.0, look::SIZE.x, look::SIZE.y));
        let area = egui::Area::new(egui::Id::new("console_page")).order(egui::Order::Middle).fade_in(false).constrain(false).interactable(!under_a_window).fixed_pos(stage.min);
        let does = area
            .show(ui.ctx(), |ui| {
                // Nothing under it answers.
                ui.allocate_rect(stage, egui::Sense::CLICK);
                let pen = pen.on(ui.ctx().layer_painter(ui.layer_id()));
                match which {
                    Page::Settings => self.console_settings_page(ui, &pen, under_a_window),
                    Page::Archive => self.console_archive(ui, &pen, under_a_window),
                }
            })
            .inner;
        if let Some(does) = does {
            self.console.desk.said = None;
            self.console_page_does(does);
            ui.ctx().request_repaint();
        }
    }

    /// What was said of the last change, for a page's strip.
    fn console_page_says(&self) -> Option<(String, bool)> {
        self.console.desk.said.as_ref().map(|said| (said.text.clone(), said.undo && self.console.undo.is_some()))
    }

    fn console_settings_page(&mut self, ui: &mut Ui, pen: &Pen, covered: bool) -> Option<Does> {
        let (sections, calendars) = self.console_sections();
        let held = self.console_held();
        let colours: Vec<Color32> = held.plan.calendars.iter().map(|calendar| Color32::from_rgb(calendar.colour[0], calendar.colour[1], calendar.colour[2])).collect();
        let (settings, said) = (self.console.settings, self.console_page_says());
        let page = self.console.page.as_mut()?;
        let free = !covered && page.open.list.is_none();
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|_| free).map(|at| pen.on_stage(at));
        let holds = Holds { settings: &settings, sorting: &held.plan.sorting, calendars: &calendars };
        let shown = paint::Shown {
            holds,
            colours: &colours,
            at: page.open.at,
            writes: page.open.writes.is_some() && !covered,
            pointer,
            scroll: page.scroll,
            said: said.as_ref().map(|(text, undo)| (text.as_str(), *undo)),
        };
        let placed = paint::settings(pen, &sections, &shown);
        let [_, top, _, tall] = placed.body;

        // Scrolled by the wheel, and to the control the keys have gone to.
        let mut scroll = page.scroll - if free && over(ui, pen, placed.body) { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        if page.shown != page.open.at {
            page.shown = page.open.at;
            if let Some((_, [_, y, _, h])) = page.open.at.and_then(|at| placed.controls.get(at)) {
                scroll += (y + h + 12.0 - top - tall).max(0.0) - (top + 12.0 - y).max(0.0);
            }
        }
        page.scroll = scroll.clamp(0.0, placed.beyond);

        let mut does = None;
        let controls = page::controls(&sections);
        let contents = Contents { controls: &controls, holds, rows: 0 };
        if let (Some((Control::Write(field), at)), false) = (page.open.at.and_then(|at| placed.controls.get(at)), covered)
            && let Some(text) = &mut page.open.writes
        {
            let colour = calendars.iter().find(|calendar| matches!(field, Field::Letters(id) if calendar.of == Ok(*id))).and_then(|calendar| colours.get(calendar.at)).copied().unwrap_or(look::DIM);
            let fresh = page.begun != Some(*field);
            page.begun = Some(*field);
            console_words(ui, pen, (*field, colour), *at, placed.body, text, fresh);
            // A press anywhere else ends it, and what was written holds.
            if ui.input(|i| i.pointer.any_pressed()) && !over(ui, pen, *at) {
                does = Some(page.open.written(&contents));
            }
        } else {
            page.begun = None;
        }
        if free {
            for (n, (control, [x, y, w, h])) in placed.controls.iter().enumerate() {
                if page.open.writes.is_some() && page.open.at == Some(n) {
                    // The field has the mouse itself.
                    continue;
                }
                let place = pen.rect(*x, *y, *w, *h).intersect(pen.rect(placed.body[0], top, placed.body[2], tall));
                if place.is_positive() && ui.interact(place, ui.id().with(("control", n)), egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    // The keys go on from what was clicked.
                    (page.open.at, page.shown) = (Some(n), Some(n));
                    match control {
                        Control::Pick(setting) => page.open.list = Some(List::of(*setting, holds)),
                        Control::Push(button) => does = Some(Does::Push(*button)),
                        Control::Write(field) => page.open.writes = Some(field.value(holds).into()),
                    }
                }
            }
            does = does.or_else(|| hint_clicked(ui, pen, &placed).map(|_| Does::Close));
        } else if let Some(at) = page.open.list.and(page.open.at).and_then(|at| placed.controls.get(at)).filter(|_| !covered) {
            does = console_list(ui, pen, page, at.1, holds);
        }
        does
    }

    fn console_archive(&mut self, ui: &Ui, pen: &Pen, covered: bool) -> Option<Does> {
        let rows = self.console_archive_rows();
        let said = self.console_page_says();
        let synced = self.board.device().is_some_and(|device| device.mode() == taskdeck_device::Mode::Synced);
        let page = self.console.page.as_mut()?;
        page.open.row = page.open.row.min(rows.len().saturating_sub(1));
        let shown = paint::ArchiveShown {
            title: &page::archive_title(&rows),
            estimates: &page::estimates_said(&rows),
            rows: &rows,
            at: page.open.row,
            forgets: page.open.forgets,
            warning: if synced { deck_sync::RETENTION_LINE } else { "" },
            scroll: page.scroll,
            said: said.as_ref().map(|(text, undo)| (text.as_str(), *undo)),
        };
        let placed = paint::archive(pen, &shown);
        let [_, top, _, tall] = placed.body;

        let mut scroll = page.scroll - if !covered && over(ui, pen, placed.body) { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        if page.shown != Some(page.open.row) {
            page.shown = Some(page.open.row);
            let row = paint::ARCHIVE_ROW * page.open.row as f32;
            scroll = scroll.min(row).max(row + paint::ARCHIVE_ROW - tall);
        }
        page.scroll = scroll.clamp(0.0, placed.beyond);
        if covered {
            return None;
        }

        let [x, _, w, _] = placed.body;
        let list = ui.interact(pen.rect(x, top, w, tall), ui.id().with("rows"), egui::Sense::CLICK);
        if let Some(at) = list.interact_pointer_pos().filter(|_| list.clicked()) {
            let row = ((pen.on_stage(at).1 - top + page.scroll) / paint::ARCHIVE_ROW) as usize;
            if row < rows.len() {
                (page.open.row, page.open.forgets, page.shown) = (row, false, Some(row));
                ui.ctx().request_repaint();
            }
        }
        // The keys on the strip answer the mouse as well.
        let key = hint_clicked(ui, pen, &placed)?;
        let holds = Holds { settings: &self.console.settings, sorting: &Default::default(), calendars: &[] };
        Some(page.open.press(key, &Contents { controls: &[], holds, rows: rows.len() }))
    }
}

/// The key on a page's strip that was clicked.
fn hint_clicked(ui: &Ui, pen: &Pen, placed: &paint::Placed) -> Option<Press> {
    let mut clicked = None;
    for (n, (key, [x, y, w, h])) in placed.hints.iter().enumerate() {
        let press = match *key {
            "Esc" => Press::Escape,
            one if one.len() == 1 => Press::Key(one.chars().next()?),
            // Two keys that go on and back: the rows answer for themselves.
            _ => continue,
        };
        if ui.interact(pen.rect(*x, *y, *w, *h), ui.id().with(("hint", n)), egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            clicked = Some(press);
        }
    }
    clicked
}

/// The words that are being written in a field on the page, with `fresh` where
/// that has just begun: all of them are marked then, to be written over.
fn console_words(ui: &mut Ui, pen: &Pen, (field, colour): (Field, Color32), at: [f32; 4], body: [f32; 4], text: &mut String, fresh: bool) {
    let (set, colour, left) = paint::field_type(field, colour);
    // Where the words stand when nobody writes there.
    let down = if matches!(field, Field::Letters(_)) { 2.5 } else { 1.0 };
    let place = pen.rect(at[0] + left, at[1] + down, at[2] - 2.0 * left + 1.0, at[3]);
    let id = egui::Id::new(("console_page_words", field));
    if fresh {
        let mut state = egui::text_edit::TextEditState::default();
        let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
        state.cursor.set_char_range(Some(all));
        state.store(ui.ctx(), id);
    }
    if !ui.memory(|memory| memory.has_focus(id)) {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(place).layout(Layout::left_to_right(Align::Center)));
    inside.set_clip_rect(place.expand2(vec2(1.0, 0.0)).intersect(pen.rect(body[0], body[1], body[2], body[3])));
    inside.visuals_mut().text_cursor.stroke = Stroke::new(1.0, look::AMBER);
    inside.visuals_mut().selection.bg_fill = look::ink(255, 200, 87, 0.3);
    let mut lines = |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
        let job = look::lines(text.as_str(), set, colour, 16.0, f32::INFINITY);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let field = egui::TextEdit::singleline(text)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(Margin::ZERO)
        .desired_width(place.width())
        .clip_text(true)
        .return_key(None)
        .lock_focus(true)
        .char_limit(if matches!(field, Field::Letters(_)) { 2 } else { 200 })
        .layouter(&mut lines);
    inside.add(field);
}

/// The list that a box has opened, over the page.
fn console_list(ui: &Ui, pen: &Pen, page: &mut Opened, of: [f32; 4], holds: Holds) -> Option<Does> {
    let list = page.open.list.as_mut()?;
    let choices = list.setting.choices(holds);
    let place = paint::list_box(of, choices.len());
    let [x, y, w, h] = place;
    let area = egui::Area::new(egui::Id::new("console_page_list")).order(egui::Order::Foreground).fade_in(false).constrain(false).fixed_pos(pen.rect(x, y, w, h).min);
    let clicked = area
        .show(ui.ctx(), |ui| {
            let whole = ui.allocate_rect(pen.rect(x, y, w, h), egui::Sense::CLICK);
            let (turned, moved, at) = ui.input(|i| {
                let by = |event: &egui::Event| if let egui::Event::MouseWheel { delta, .. } = event { Some(delta.y) } else { None };
                (i.events.iter().filter_map(by).sum::<f32>(), i.pointer.is_moving(), i.pointer.latest_pos())
            });
            if turned != 0.0 && whole.contains_pointer() {
                list.scroll(if turned < 0.0 { 3 } else { -3 }, holds);
            }
            let row = at.and_then(|at| paint::list_row(place, pen.on_stage(at))).map(|row| list.first + row).filter(|row| *row < choices.len());
            if let Some(row) = row.filter(|_| moved || turned != 0.0 || whole.clicked()) {
                list.marked = row;
            }
            paint::list(&pen.on(ui.ctx().layer_painter(ui.layer_id())), place, &choices, list, list.setting.value(holds));
            whole.clicked().then_some(row).flatten()
        })
        .inner;
    let setting = list.setting;
    // A press anywhere else puts it away, and does nothing more.
    if clicked.is_some() || (ui.input(|i| i.pointer.any_pressed()) && !over(ui, pen, place)) {
        page.open.list = None;
    }
    clicked.map(|row| Does::Set(setting, choices[row].0))
}

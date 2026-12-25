//! CONSOLE's pages in the window: the settings and the archive, each over the
//! whole board (DOCUMENTATION.md §14.19). What they hold and what their keys do
//! is `console::page`'s, how they look `skin::console::page`'s; here a page
//! meets the mouse, the board and the settings' file.

use super::*;
use crate::board::Command;
use crate::console::page::{self, ArchiveRow, Button, Contents, Control, Does, List, Open, Section};
use crate::console::write::Back;
use crate::skin::console::page as paint;

/// The page in front.
pub(super) struct Opened {
    open: Open,
    /// How far what it holds is scrolled, and what it was last scrolled for:
    /// the control or the row the keys act on.
    scroll: f32,
    shown: Option<usize>,
    /// The archive's rows, of this version of the board and this day.
    rows: Option<(u64, NaiveDate, Rc<Vec<ArchiveRow>>)>,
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
        self.console.page = Some(Opened { open: Open::new(page), scroll: 0.0, shown: None, rows: None });
    }

    /// What the page with the settings holds.
    fn console_sections(&mut self) -> [Vec<Section>; 2] {
        let held = self.console_held();
        let plan = &held.plan;
        let named = |at: usize, name: &str| if at == plan::JOB && !demo() { "Your job".to_string() } else { name.to_string() };
        let mut calendars: Vec<(usize, String, String)> = plan.calendars.iter().enumerate().map(|(at, calendar)| (at, calendar.letters.clone(), named(at, &calendar.name))).collect();
        // The routines' last: they are no calendar that events come from.
        calendars.sort_by_key(|(at, ..)| *at == plan::ROUTINES);
        page::settings(plan.bedtime(0), &calendars, &plan.routines())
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
            page.rows = Some((version, today, rows.clone()));
        }
        rows
    }

    /// A key, while a page is open.
    pub(super) fn console_page_pressed(&mut self, key: Press) {
        self.console.desk.said = None;
        let (controls, rows) = (page::controls(&self.console_sections()), self.console_archive_rows().len());
        let settings = self.console.settings;
        let Some(page) = &mut self.console.page else { return };
        let does = page.open.press(key, &Contents { controls: &controls, settings: &settings, rows });
        self.console_page_does(does);
    }

    fn console_page_does(&mut self, does: Does) {
        let selected = self.console.desk.returns_to();
        match does {
            Does::Shown => {}
            Does::Close => self.console.page = None,
            Does::Undo => drop(self.console_act(Act::Undo, selected)),
            Does::Set(setting, value) => {
                let to = setting.choose(&self.console.settings, value);
                if self.console_set(to)
                    && let Some(text) = setting.says(&to)
                {
                    self.console.desk.said = Some(crate::console::desk::Said { text, undo: true, warns: false });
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
                self.console.desk.said = Some(crate::console::desk::Said { text: format!("Put back: {name}"), undo: true, warns: false });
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
                    Page::Settings => self.console_settings(ui, &pen, under_a_window),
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

    fn console_settings(&mut self, ui: &Ui, pen: &Pen, covered: bool) -> Option<Does> {
        let sections = self.console_sections();
        let held = self.console_held();
        let colours: Vec<Color32> = held.plan.calendars.iter().map(|calendar| Color32::from_rgb(calendar.colour[0], calendar.colour[1], calendar.colour[2])).collect();
        let (settings, said) = (self.console.settings, self.console_page_says());
        let page = self.console.page.as_mut()?;
        let free = !covered && page.open.list.is_none();
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|_| free).map(|at| pen.on_stage(at));
        let shown = paint::Shown { settings: &settings, colours: &colours, at: page.open.at, pointer, scroll: page.scroll, said: said.as_ref().map(|(text, undo)| (text.as_str(), *undo)) };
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
        if free {
            for (n, (control, [x, y, w, h])) in placed.controls.iter().enumerate() {
                let place = pen.rect(*x, *y, *w, *h).intersect(pen.rect(placed.body[0], top, placed.body[2], tall));
                if place.is_positive() && ui.interact(place, ui.id().with(("control", n)), egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    // The keys go on from what was clicked.
                    (page.open.at, page.shown) = (Some(n), Some(n));
                    match control {
                        Control::Pick(setting) => page.open.list = Some(List::of(*setting, &settings)),
                        Control::Push(button) => does = Some(Does::Push(*button)),
                    }
                }
            }
            does = does.or_else(|| hint_clicked(ui, pen, &placed).map(|_| Does::Close));
        } else if let Some(at) = page.open.list.and(page.open.at).and_then(|at| placed.controls.get(at)).filter(|_| !covered) {
            does = console_list(ui, pen, page, at.1, &settings);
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
        let contents = Contents { controls: &[], settings: &self.console.settings, rows: rows.len() };
        Some(page.open.press(key, &contents))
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

/// The list that a box has opened, over the page.
fn console_list(ui: &Ui, pen: &Pen, page: &mut Opened, of: [f32; 4], settings: &plan::Settings) -> Option<Does> {
    let list = page.open.list.as_mut()?;
    let choices = list.setting.choices(settings);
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
                list.scroll(if turned < 0.0 { 3 } else { -3 }, settings);
            }
            let row = at.and_then(|at| paint::list_row(place, pen.on_stage(at))).map(|row| list.first + row).filter(|row| *row < choices.len());
            if let Some(row) = row.filter(|_| moved || turned != 0.0 || whole.clicked()) {
                list.marked = row;
            }
            paint::list(&pen.on(ui.ctx().layer_painter(ui.layer_id())), place, &choices, list, list.setting.value(settings));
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

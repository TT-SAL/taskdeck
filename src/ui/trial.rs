//! The trial layouts of the main screen (v2.0.1: the owner tries Michael's
//! concepts A and B on their own desktop; DOCUMENTATION.md §14.7). F8 switches
//! between them and today's main screen (`TrialLayout`).
//!
//! Both have compact task rows (252 px, 15 px names, an urgency bar and a due
//! chip) and a wider right column (422 px, from what the task column gives up
//! and the layout's spare). A keeps two days of weather and lays the whole
//! hovered day over them, with "Next up" and a shorter note below. B shows the
//! next 24 hours of weather and keeps the day list in the column: today from
//! now at rest, the hovered day while one is hovered. The day list is the
//! phone's agenda: a time column, a line with a station for each thing, the
//! name, and a second line in the thing's colour.
//!
//! The calendar between the columns, its cells and their animation are the
//! same in all three layouts: nothing here is inside `show_calendar`, which
//! only says which day is hovered (`hovered_day`).

use super::*;
use crate::daydock::{self, Day, Kind, Next, Row};
use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, TextFormat};

/// The trial layouts' task column (today's is 300).
const COMPACT_TASKS_WIDTH: f32 = 252.0;
/// Their right column: four weather tiles of `TRIAL_WEATHER_CELL` and three gaps.
const TRIAL_COLUMN_WIDTH: f32 = 422.0;
const TRIAL_WEATHER_CELL: Vec2 = Vec2::new(98.0, 78.0);
/// A forecast slot in a skin's weather window (§14.17): narrower, for the
/// frame, and taller, one centred column.
const WINDOW_WEATHER_CELL: Vec2 = Vec2::new(93.0, 70.0);
/// "Next up" in A.
const NEXT_UP_HEIGHT: f32 = 222.0;
/// The note's card at most: A, B.
const NOTES_HEIGHT_A: f32 = 220.0;
const NOTES_HEIGHT_B: f32 = 160.0;
/// The note's text: Fixedsys's own 16 px grid (today's is 17).
const TRIAL_NOTES_TEXT: f32 = 16.0;
/// What the end of a hovered task row gives its two buttons.
const ROW_BUTTONS_WIDTH: f32 = 64.0;

/// The popup's weather strip: as many days as the forecast holds at most, and
/// its two-hour slots a day.
const STRIP_DAYS: usize = 3;
const STRIP_SLOTS: usize = 12;

/// The day list's inside: padding, the time column, the line, the names.
const PAD: f32 = 14.0;
const TIME_X: f32 = 14.0;
const LINE_X: f32 = 92.0;
const NAME_X: f32 = 106.0;
const ROW_GAP: f32 = 10.0;
/// The list's ground over the photograph, and its edge.
const PANEL_FILL: Color32 = Color32::from_rgba_premultiplied(12, 13, 15, 252);
/// The panes' ground (§14.12): the frost's lightness under "Next up" on the
/// default photograph, the glass the owner likes ("the next up section, the
/// glass style in that is more along the lines of what I really like"). A
/// lighter frost is washed down to it and a darker one lifted, so every pane
/// reads the same; the photograph runs from very light (top right) to very
/// dark (bottom left).
const PANE_GROUND: f32 = 24.0;
/// The most a dark frost is lifted: twice its own light.
const PANE_MAX_GAIN: f32 = 1.0;
/// The panes' corners, "Next up"'s.
const PANE_RADIUS: u8 = 15;

/// The large words' face, PASSE-PARTOUT's Instrument Serif (§14.14).
fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// Its italic, for captions.
fn display_italic(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display-italic".into()))
}

/// The cards' face at another size (PASSE-PARTOUT's Source Serif 4 SmText).
fn small_text(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("cards".into()))
}

/// "Wednesday" from "WEDNESDAY" or "wednesday": a caption's case.
fn title_case(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut chars = lower.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

/// What brings a frost of lightness `mean` (0 to 255, as drawn) to
/// `PANE_GROUND`: a black wash over a lighter one, the frost added to itself
/// over a darker one, at most `PANE_MAX_GAIN`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PaneLevel {
    Wash(u8),
    Gain(f32),
}

/// The ground a frost of lightness `frost` makes as drawn (§14.12): at the
/// photograph's tint `t`, over a shadow of alpha `shadow`, over the
/// photograph at `t` over black, the photograph taken as light as its frost:
/// `t·F + (1 − t)(1 − shadow)·t·F`.
fn frost_ground(frost: f32, t: f32, shadow: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    frost * (t + (1.0 - t) * (1.0 - shadow.clamp(0.0, 1.0)) * t)
}

fn pane_level(mean: f32) -> PaneLevel {
    if mean > PANE_GROUND {
        PaneLevel::Wash(((1.0 - PANE_GROUND / mean) * 255.0).round().clamp(0.0, 255.0) as u8)
    } else {
        PaneLevel::Gain((PANE_GROUND / mean.max(1.0) - 1.0).min(PANE_MAX_GAIN))
    }
}

/// How a compact task row is grounded: a tile of its own (as before), or
/// open on the task pane (§14.12), a hairline over it unless it is the first.
#[derive(Debug, Clone, Copy, PartialEq)]
enum RowGround {
    Tile,
    Pane { first: bool },
    /// PASSE-PARTOUT (§14.14): on the mat, an ivory hairline between rows.
    Mat { first: bool },
    /// BEVEL DELUXE (§14.17): on a window's body, an etched rule between rows.
    Window { first: bool, chrome: &'static crate::skin::Chrome },
    /// LEADLIGHT (§14.18): a light of the list, drawn whole by
    /// `leaded_task_row`.
    Lead,
}
const AMBER: Color32 = Color32::from_rgb(232, 178, 62);
const CORAL: Color32 = Color32::from_rgb(240, 112, 92);

fn space(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("space".into()))
}

/// The names' face: Faculty Glyphic today, or the face being tried (§14.8).
fn reading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("reading".into()))
}

fn anton(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("anton".into()))
}

/// A palette slot's hue at `alpha`: the schemes are washes (alpha 74 to 136),
/// too faint for a 3 px bar or a line of text.
fn hue(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

fn row_hue(palette: &[Color32; 6], row: &Row, alpha: u8) -> Color32 {
    match row.kind {
        Kind::Subscribed([r, g, b, _]) => Color32::from_rgba_unmultiplied(r, g, b, alpha),
        _ => hue(palette[row.color_id.min(5)], alpha),
    }
}

/// When a task is due ("5d", "overdue"), or else how long it takes ("~30m").
fn task_chip(task: &Active, now: DateTime<Local>) -> Option<String> {
    if let Some(deadline) = task.deadline {
        return Some(planner::relative_due(deadline, now));
    }
    task.duration_minutes.map(|minutes| format!("~{}", planner::format_duration(minutes)))
}

/// "today", "tomorrow", or the weekday ("on Fri").
fn day_words(at: DateTime<Local>, now: DateTime<Local>) -> String {
    match (at.date_naive() - now.date_naive()).num_days() {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        _ => format!("on {}", at.format("%a")),
    }
}

/// The chip beside a day's name: "TODAY", "IN 3 DAYS", "2 DAYS AGO".
fn day_tag(day: NaiveDate, today: NaiveDate) -> String {
    match (day - today).num_days() {
        0 => "TODAY".to_string(),
        1 => "TOMORROW".to_string(),
        -1 => "YESTERDAY".to_string(),
        n if n > 1 => format!("IN {n} DAYS"),
        n => format!("{} DAYS AGO", -n),
    }
}

/// Text laid out to `width`, in at most `rows` rows, the last cut with "…".
fn job(text: &str, font: FontId, color: Color32, width: f32, rows: usize, spacing: f32) -> LayoutJob {
    let mut job = LayoutJob::single_section(
        text.to_string(),
        TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() },
    );
    job.wrap = TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
    job
}

/// What a compact task row's buttons answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowAction {
    Complete,
    Delete,
}

/// A task on LEADLIGHT's list (§14.18, Kai's build spec §8): 56 points of
/// glass and a came under it. An opal band in the task's colour, the name on
/// smoked glass in at most two lines, and the chip's cell: a due time on gold
/// glass, overdue on ruby, an estimate on smoke. Hovered, ✓ and ✕ stand in
/// the chip's cell and over the name's end.
fn leaded_task_row(ui: &mut Ui, name: &str, bar: Color32, chip: Option<(String, Color32)>, width: f32) -> Option<RowAction> {
    use crate::skin::leadlight as lead;
    let (rect, _) = ui.allocate_exact_size(vec2(width, lead::TASK_ROW), egui::Sense::hover());
    let hovered = ui.rect_contains_pointer(rect);
    let images = crate::skin::images::current();
    let kit = lead::Kit::new(images.as_deref(), &lead::no_frost);
    let parts = lead::task_row(&kit, ui.painter(), rect, name, bar, chip.as_ref().map(|(chip, _)| chip.as_str()), hovered);
    let mut action = None;
    if hovered {
        let size = Vec2::new(26.0, 26.0);
        let tick = Rect::from_min_size(pos2(parts.right() - 58.0, parts.center().y - 13.0), size);
        let cross = Rect::from_min_size(pos2(parts.right() - 29.0, parts.center().y - 13.0), size);
        let mut button = |at: Rect, text: &str| {
            let layout = Layout::centered_and_justified(egui::Direction::TopDown);
            ui.new_child(egui::UiBuilder::new().max_rect(at).layout(layout))
                .add(Button::new(text).corner_radius(CornerRadius::ZERO))
                .clicked()
        };
        if button(tick, "✓") {
            action = Some(RowAction::Complete);
        }
        if button(cross, "x") {
            action = Some(RowAction::Delete);
        }
    }
    action
}

/// One row of the trial task column: the name in at most two lines of 15 px,
/// an urgency bar, and the chip; hovered, ✓ and ✕ over the row's end. The
/// row is laid out the same hovered or not: the name made room for the
/// buttons while hovered, wrapped anew, and the row changed its height under
/// the pointer (the owner, trying concept A). Hovered, the end of the name
/// under the buttons is cut instead.
fn compact_task_row(
    ui: &mut Ui,
    name: &str,
    bar: Color32,
    chip: Option<(String, Color32)>,
    under: &dyn Fn(&egui::Painter, Rect),
    ground: RowGround,
) -> Option<RowAction> {
    compact_task_row_at(ui, name, bar, chip, under, ground, COMPACT_TASKS_WIDTH - 8.0)
}

/// `compact_task_row`, `width` wide: inside a window, narrower.
fn compact_task_row_at(
    ui: &mut Ui,
    name: &str,
    bar: Color32,
    chip: Option<(String, Color32)>,
    under: &dyn Fn(&egui::Painter, Rect),
    ground: RowGround,
    width: f32,
) -> Option<RowAction> {
    // Painted at a width of its own rather than laid out: a label in this row
    // takes the row's whole width and does not wrap, and the column grew to
    // the longest name.
    if let RowGround::Lead = ground {
        return leaded_task_row(ui, name, bar, chip, width);
    }
    let name_width = width - 18.0 - 40.0;
    let ink = match ground {
        RowGround::Mat { .. } => crate::skin::ivory(240),
        RowGround::Window { .. } | RowGround::Lead => Color32::WHITE,
        RowGround::Tile | RowGround::Pane { .. } => Color32::from_white_alpha(220),
    };
    let name = ui.painter().layout_job(job(name, reading(15.0), ink, name_width, 2, 0.0));
    let height = name.size().y.max(18.0) + 12.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    match ground {
        RowGround::Tile => {
            under(painter, rect);
            painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(70));
            painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_white_alpha(40)), StrokeKind::Inside);
        }
        RowGround::Pane { first } => {
            if !first {
                painter.hline(rect.left() + 12.0..=rect.right() - 6.0, rect.top() - 1.0, Stroke::new(1.0, Color32::from_white_alpha(19)));
            }
            if ui.rect_contains_pointer(rect) {
                painter.rect_filled(rect, CornerRadius::same(8), Color32::from_white_alpha(15));
            }
        }
        RowGround::Mat { first } => {
            if !first {
                painter.hline(rect.left() + 12.0..=rect.right() - 2.0, rect.top() - 1.0, Stroke::new(1.0, crate::skin::ivory(23)));
            }
            if ui.rect_contains_pointer(rect) {
                painter.rect_filled(rect, CornerRadius::same(2), crate::skin::ivory(14));
            }
        }
        RowGround::Window { first, chrome } => {
            if !first {
                painter.hline(rect.left() + 2.0..=rect.right() - 2.0, rect.top() - 1.0, Stroke::new(1.0, chrome.etch_dark));
                painter.hline(rect.left() + 2.0..=rect.right() - 2.0, rect.top(), Stroke::new(1.0, chrome.etch_light));
            }
            if ui.rect_contains_pointer(rect) {
                painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_white_alpha(14));
            }
        }
        RowGround::Lead => {}
    }
    match ground {
        RowGround::Mat { .. } => {
            // A gouache bar, square and a point wider (Ines).
            painter.rect_filled(
                Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 6.0), vec2(4.0, rect.height() - 12.0)),
                CornerRadius::ZERO,
                crate::skin::gouache(bar),
            );
        }
        RowGround::Window { chrome, .. } => {
            // A raised bar in the task's colour: light at its top and left,
            // dark at its bottom and right (Ines).
            let at = Rect::from_min_size(pos2(rect.left() + 3.0, rect.top() + 5.0), vec2(7.0, rect.height() - 10.0));
            painter.rect_filled(at, CornerRadius::ZERO, bar);
            painter.vline(at.left() + 0.5, at.y_range(), Stroke::new(1.0, Color32::from_white_alpha(110)));
            painter.hline(at.x_range(), at.top() + 0.5, Stroke::new(1.0, Color32::from_white_alpha(110)));
            painter.vline(at.right() - 0.5, at.y_range(), Stroke::new(1.0, chrome.etch_dark));
            painter.hline(at.x_range(), at.bottom() - 0.5, Stroke::new(1.0, chrome.etch_dark));
        }
        RowGround::Tile | RowGround::Pane { .. } => {
            painter.rect_filled(
                Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 6.0), vec2(3.0, rect.height() - 12.0)),
                CornerRadius::same(2),
                bar,
            );
        }
        RowGround::Lead => {}
    }
    // The pointer over the row, the buttons included: egui gives the hover to
    // the button under the pointer, so the row's own `hovered()` went false on
    // the buttons, they went, the row was hovered again, and they came back
    // every frame and could not be clicked (the owner).
    let hovered = ui.rect_contains_pointer(rect);
    let mut text = painter.clone();
    if hovered {
        text.set_clip_rect(painter.clip_rect().intersect(Rect::from_min_max(rect.min, pos2(rect.right() - ROW_BUTTONS_WIDTH, rect.bottom()))));
    }
    text.galley(pos2(rect.left() + 14.0, rect.top() + 6.0), name, Color32::WHITE);
    let mut action = None;
    if hovered {
        let size = Vec2::new(26.0, 26.0);
        let tick = Rect::from_min_size(pos2(rect.right() - 60.0, rect.center().y - 13.0), size);
        let cross = Rect::from_min_size(pos2(rect.right() - 30.0, rect.center().y - 13.0), size);
        // In children of their own: `ui.put` advances this column's cursor to
        // below the button, inside the row, and every row under a hovered one
        // moved up.
        let mut button = |at: Rect, text: &str| {
            let layout = Layout::centered_and_justified(egui::Direction::TopDown);
            ui.new_child(egui::UiBuilder::new().max_rect(at).layout(layout))
                .add(Button::new(text).corner_radius(CornerRadius::same(7)))
                .clicked()
        };
        if button(tick, "✓") {
            action = Some(RowAction::Complete);
        }
        if button(cross, "x") {
            action = Some(RowAction::Delete);
        }
    } else if let Some((chip, color)) = chip {
        match ground {
            // On a window a due chip is a raised plate, overdue a red one
            // with white type; an estimate stays bare (Ines).
            RowGround::Window { chrome, .. } if !chip.starts_with('~') => {
                let overdue = chip == "overdue";
                let galley = ui.painter().layout_no_wrap(chip, space(12.0), if overdue { Color32::WHITE } else { chrome.chip_ink });
                let size = galley.size() + vec2(10.0, 4.0);
                let at = pos2(rect.right() - 6.0 - size.x, rect.center().y - size.y / 2.0).round();
                let plate = Rect::from_min_size(at, size.round());
                if let Some(images) = crate::skin::images::current() {
                    ui.painter().add(images.nine(if overdue { &chrome.chip_overdue } else { &chrome.chip }, plate, Color32::WHITE));
                }
                ui.painter().galley(plate.min + vec2(5.0, 2.0), galley, Color32::WHITE);
            }
            _ => {
                ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, chip, space(12.0), color);
            }
        }
    }
    action
}

/// "Next up"'s date, top right; the clock is the top bar's now (the owner:
/// "moving the clock up top to the right").
fn next_up_date(now: DateTime<Local>) -> String {
    now.format("%a %-d %b").to_string().to_uppercase()
}

/// The headline over the line under it: "Free for 12 h 20 min" over "then
/// ◇ stand-up at 10:00 tomorrow", or what now is spent on; to the minute, as
/// the clock is.
fn headline_texts(next: &Next, now: DateTime<Local>) -> (String, String) {
    match next {
        Next::Busy { name, until } => (format!("Now: {name}"), format!("until {}", until.format("%H:%M"))),
        Next::Free { minutes, name, at } => {
            (format!("Free for {}", span_words(*minutes)), format!("then {name} at {} {}", at.format("%H:%M"), day_words(*at, now)))
        }
        Next::Clear => ("Nothing planned".to_string(), "in the days ahead".to_string()),
    }
}

/// "12 h 20 min", "45 min", "3 days".
fn span_words(minutes: i64) -> String {
    let minutes = minutes.max(0);
    if minutes >= 2 * 1440 {
        format!("{} days", minutes / 1440)
    } else if minutes >= 60 {
        match minutes % 60 {
            0 => format!("{} h", minutes / 60),
            m => format!("{} h {m} min", minutes / 60),
        }
    } else {
        format!("{minutes} min")
    }
}

/// The start of the next minute after `now`: when the trial's clock, its
/// count down and its now-lines next read differently. Every start and end
/// of a thing falls on a minute, and so does midnight.
fn next_minute(now: DateTime<Local>) -> DateTime<Local> {
    let this = now.with_second(0).and_then(|t| t.with_nanosecond(0)).unwrap_or(now);
    this + chrono::Duration::minutes(1)
}

/// The day the day list shows (A's popup, B's dock): the day under the
/// pointer; while the pointer crosses a gap between two days (inside `days`,
/// the cells' area), the last one; else none, at once. It used to stay 0.3 s
/// (A) or 1.5 s (B) wherever the pointer went; the owner: "vanish immediately
/// after no longer hovering on a day".
fn shown_day(hovered: Option<NaiveDate>, last: Option<NaiveDate>, pointer: Option<Pos2>, days: Option<Rect>) -> Option<NaiveDate> {
    hovered.or_else(|| last.filter(|_| pointer.zip(days).is_some_and(|(p, area)| area.contains(p))))
}

impl TaskApp {
    /// The task column of the trial layouts: a row a task, its name in at most
    /// two lines of 15 px, an urgency bar in the item's colour, and a chip with
    /// when it is due or how long it takes. Hovered, the chip gives way to ✓
    /// and ✕, as today's cards do.
    pub(super) fn show_tasks_compact(&mut self, ui: &mut egui::Ui) {
        // A window (§14.17) lays its title strip above the rows: in a column
        // of its own, as the main row lays things side by side.
        match self.skin().panels {
            crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => {
                ui.vertical(|ui| self.compact_tasks(ui));
            }
            crate::skin::Panels::Glass | crate::skin::Panels::Mat => self.compact_tasks(ui),
        }
    }

    /// The task column's width: LEADLIGHT's list is its sash (§14.18).
    fn compact_width(&self) -> f32 {
        match self.skin().panels {
            crate::skin::Panels::Sashes(_) => crate::skin::leadlight::TASKS_WIDTH,
            crate::skin::Panels::Glass | crate::skin::Panels::Mat | crate::skin::Panels::Windows(_) => COMPACT_TASKS_WIDTH,
        }
    }

    fn compact_tasks(&mut self, ui: &mut egui::Ui) {
        let now = self.date;
        let width = self.compact_width();
        let palette = self.palette();
        let mut complete = None;
        let mut delete = None;
        // On the panes (§14.12) the column is one pane, painted behind the
        // rows once they are laid out, and it runs to the bottom.
        // On the mat (PASSE-PARTOUT's panels, §14.14) an italic caption and
        // the rows on the mat itself.
        let mat = match self.skin().panels {
            crate::skin::Panels::Mat => true,
            crate::skin::Panels::Glass | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
        };
        // BEVEL DELUXE (§14.17): the column is a window to the bottom, its
        // title the count, the rows on its body; LEADLIGHT's a sash (§14.18).
        let window = self.skin().panels.framed();
        let pane = self.panes().then(|| ui.painter().add(egui::Shape::Noop));
        let window_slot = window.map(|_| ui.painter().add(egui::Shape::Noop));
        let window_top = ui.cursor().top();
        if let Some(frame) = window {
            ui.add_space(frame.margins()[0] + frame.gap());
        }
        let _ground = mat.then(|| crate::glow::OnGround::new(crate::skin::UMBER));
        let mut list = egui::ScrollArea::vertical()
            .id_salt("compact_tasks")
            .scroll_source(egui::scroll_area::ScrollSource::ALL)
            .wheel_scroll_multiplier(vec2(1.0, 1.5))
            .auto_shrink([true, !(self.trial_panes || window.is_some())]);
        // A sash's rows stop at its bottom rail (§14.18).
        if let Some(crate::skin::Framed::Sash(lead)) = window {
            list = list.max_height((ui.available_height() - lead.rail).max(0.0));
        }
        let shown = list.show(ui, |ui| {
                ui.set_width(width);
                // The column is placed in the main screen's row: without this
                // its rows were laid out side by side across the top.
                ui.vertical(|ui| {
                if let Some(crate::skin::Framed::Sash(_)) = window {
                    // A sash's rows meet at their came (§14.18).
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                if mat {
                    // PASSE-PARTOUT: an italic caption over a rule (§14.14).
                    let _ground = crate::glow::OnGround::new(crate::skin::UMBER);
                    let (row, _) = ui.allocate_exact_size(vec2(COMPACT_TASKS_WIDTH - 4.0, 30.0), egui::Sense::hover());
                    crate::glow::text(ui.painter(), pos2(row.left() + 6.0, row.top() + 1.0), Align2::LEFT_TOP, "Tasks", display_italic(21.0), crate::skin::IVORY);
                    ui.painter().text(pos2(row.right() - 6.0, row.top() + 8.0), Align2::RIGHT_TOP, self.list_tasks.len().to_string(), space(12.0), crate::skin::ivory(140));
                    ui.painter().hline(row.left() + 4.0..=row.right() - 2.0, row.bottom() - 2.0, Stroke::new(1.0, crate::skin::ivory(56)));
                    ui.add_space(4.0);
                } else if window.is_none() {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new("TASKS").font(space(11.0)).color(Color32::from_white_alpha(120)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(self.list_tasks.len().to_string()).font(space(11.0)).color(Color32::from_white_alpha(120)),
                        );
                    });
                });
                ui.add_space(4.0);
                }
                let under = |painter: &egui::Painter, rect: Rect| self.under_panel(painter, rect, 8);
                for (n, task) in self.list_tasks.iter().enumerate() {
                    let chip = task_chip(task, now).map(|chip| {
                        let color = match (mat, chip.as_str()) {
                            (_, "overdue") => CORAL,
                            (true, c) if c.starts_with('~') => crate::skin::ivory(128),
                            (true, _) => crate::skin::ivory(209),
                            (false, _) => Color32::from_white_alpha(150),
                        };
                        // On a window an estimate is lilac.
                        let color = window.map_or(color, |frame| frame.soft());
                        (chip, color)
                    });
                    let bar = hue(palette[task.calendar_item_color().min(5)], 235);
                    let ground = if mat {
                        RowGround::Mat { first: n == 0 }
                    } else if let Some(frame) = window {
                        match frame {
                            crate::skin::Framed::Window(chrome) => RowGround::Window { first: n == 0, chrome },
                            crate::skin::Framed::Sash(_) | crate::skin::Framed::Light(_) => RowGround::Lead,
                        }
                    } else if self.trial_panes {
                        RowGround::Pane { first: n == 0 }
                    } else {
                        RowGround::Tile
                    };
                    let action = match window {
                        Some(frame) => {
                            let inset = frame.margins()[1] + frame.inset();
                            ui.horizontal(|ui| {
                                ui.add_space(inset);
                                compact_task_row_at(ui, &task.name, bar, chip, &under, ground, width - 2.0 * inset)
                            })
                            .inner
                        }
                        None => compact_task_row(ui, &task.name, bar, chip, &under, ground),
                    };
                    match action {
                        Some(RowAction::Complete) => complete = Some(task.id),
                        Some(RowAction::Delete) => delete = Some(task.id),
                        None => {}
                    }
                    ui.add_space(window.map_or(1.0, |frame| frame.row_gap()));
                }
                });
            });
        if let Some(slot) = pane {
            let area = shown.inner_rect;
            let rect = Rect::from_min_max(pos2(area.left() - 4.0, area.top() - 4.0), pos2(area.left() + width, area.bottom()));
            ui.painter().set(slot, egui::Shape::Vec(self.pane_glass(rect)));
        }
        if let (Some(slot), Some(frame)) = (window_slot, window) {
            let area = shown.inner_rect;
            let rect = Rect::from_min_max(pos2(area.left() - 1.0, window_top), pos2(area.left() + width + 1.0, area.bottom()));
            let title = format!("Tasks {}", self.list_tasks.len());
            let shapes = frame.shapes(ui.painter(), rect, crate::skin::WindowIcon::Tasks, &title, true);
            ui.painter().set(slot, egui::Shape::Vec(shapes));
        }
        // LEADLIGHT's list (§14.18): its head and frame round the rows, clear
        // glass under the last; none of it lies under a row, so it is painted
        // after them.
        if let Some(crate::skin::Framed::Sash(lead)) = window {
            let area = shown.inner_rect;
            let outer = Rect::from_min_max(pos2(area.left(), window_top), pos2(area.left() + width, area.bottom() + lead.rail));
            let rows_bottom = (area.top() + shown.content_size.y - shown.state.offset.y).min(area.bottom());
            let images = crate::skin::images::current();
            let kit = crate::skin::leadlight::Kit::new(images.as_deref(), &crate::skin::leadlight::no_frost);
            crate::skin::leadlight::list_shapes(&kit, ui.painter(), outer, self.list_tasks.len(), rows_bottom);
        }
        if let Some(id) = complete {
            self.user_wants_to_complete_task_flag = true;
            self.confirm_complete_task = Some(id);
        }
        if let Some(id) = delete {
            self.user_wants_to_delete_task_flag = true;
            self.confirm_delete_task = Some(id);
        }
    }

    /// The day the day list shows this frame (`shown_day`); none while a
    /// dialog is open.
    pub(super) fn held_day(&mut self, ctx: &Context) -> Option<NaiveDate> {
        let day = if self.any_modal_open() {
            None
        } else {
            shown_day(self.hovered_day, self.dock_day, ctx.pointer_hover_pos(), self.days_area)
        };
        self.dock_day = day;
        day
    }

    /// `count` days from `first`, each with everything it holds.
    fn days_from(&self, first: NaiveDate, count: usize) -> Vec<Day> {
        first
            .iter_days()
            .take(count)
            .map(|date| {
                daydock::build(&self.board.items, self.board.overlay(), self.board.subscriptions(), &self.feed_filters, date, self.date)
            })
            .collect()
    }

    /// Concept A's right column as Michael's option 2 has it (the owner's
    /// choice): two days of weather, the note under them, "Next up" at the
    /// bottom. While a day is hovered the whole day is laid over the weather
    /// and the note, painted last so that it lies over them; over the weather
    /// only while the note has the keyboard, which would otherwise be typed
    /// into unseen. "Next up" is never covered.
    pub(super) fn show_right_column_a(&mut self, ui: &mut Ui) {
        let held = self.held_day(&ui.ctx().clone());
        // LEADLIGHT (§14.18): the weather is the calendar's frieze; the
        // column is Next up over the notes, the day laid in place of both.
        if let crate::skin::Weather::Frieze(_) = self.skin().weather {
            return self.show_right_column_leaded(ui, held);
        }
        // A skin's windows (BEVEL DELUXE, §14.17) are see-through and cannot
        // lie one over another: the day is laid in place of the weather and
        // the note, which are laid out but not drawn while it is up.
        let windows = self.skin().panels.framed().is_some();
        ui.vertical(|ui| {
            ui.set_width(TRIAL_COLUMN_WIDTH);
            // A clock plate hangs over the column's top (§14.17).
            if let Some(top) = self.skin().clock.column_top() {
                let gap = top - ui.cursor().top();
                if gap > 0.0 {
                    ui.add_space(gap);
                }
            }
            let instead = windows && held.is_some();
            let weather = if instead {
                ui.scope(|ui| {
                    ui.set_invisible();
                    self.show_two_days_of_weather(ui)
                })
                .inner
            } else {
                self.show_two_days_of_weather(ui)
            };
            // The note takes what "Next up" leaves: `show_notepad` puts 12 above
            // itself, and 12 go between the two.
            let notes = (ui.available_height() - 12.0 - 12.0 - NEXT_UP_HEIGHT - NOTEPAD_BOTTOM_MARGIN).min(NOTES_HEIGHT_A);
            if instead && !self.notes_focused {
                ui.scope(|ui| {
                    ui.set_invisible();
                    self.show_notepad(ui, TRIAL_COLUMN_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0, notes, TRIAL_NOTES_TEXT);
                });
            } else {
                self.show_notepad(ui, TRIAL_COLUMN_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0, notes, TRIAL_NOTES_TEXT);
            }
            ui.add_space(12.0);
            let next_up = self.show_next_up(ui);
            if let Some(day) = held {
                let bottom = if self.notes_focused { weather.bottom() } else { next_up.top() - 12.0 };
                self.paint_popup(ui, Rect::from_min_max(weather.min, pos2(weather.right(), bottom)), day);
            }
        });
    }

    /// LEADLIGHT's right light (§14.18), inside its sash: Next up, a came,
    /// the notes to the bottom. While a day is held it is laid in place of
    /// both, which are laid out but not drawn; while the notes have the
    /// keyboard they stay, and the day takes Next up's place only.
    pub(super) fn show_right_column_leaded(&mut self, ui: &mut Ui, held: Option<NaiveDate>) {
        use crate::skin::leadlight as lead;
        let inside = ui.max_rect();
        let next = Rect::from_min_size(inside.min, vec2(inside.width(), lead::NEXT_UP));
        let notes_top = next.bottom() + lead::BETWEEN;
        let covered = held.is_some() && !self.notes_focused;
        {
            let images = crate::skin::images::current();
            let frost = |r: Rect| self.frost_shape(r, 0);
            let kit = lead::Kit::new(images.as_deref(), &frost);
            let painter = ui.painter();
            if held.is_none() {
                self.paint_next_up_leaded(&kit, painter, next);
            }
            if !covered {
                painter.add(lead::between(&kit, inside, next.bottom()));
                lead::notes_shapes(&kit, painter, Rect::from_min_size(pos2(inside.left(), notes_top), vec2(inside.width(), lead::NOTES_HEAD)), inside.bottom());
            }
        }
        // The notes in their light: `show_notepad` keeps 12 over itself and
        // its bottom margin under.
        let area = Rect::from_min_max(pos2(inside.left(), notes_top - 12.0), pos2(inside.right(), inside.bottom() + NOTEPAD_BOTTOM_MARGIN));
        let [_, side, _] = crate::skin::Framed::Light(&lead::LEAD).margins();
        let width = inside.width() - 2.0 * (side + NOTE_WINDOW_PAD);
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            if covered {
                ui.set_invisible();
            }
            self.show_notepad(ui, width, 4000.0, TRIAL_NOTES_TEXT);
        });
        if let Some(day) = held {
            let bottom = if self.notes_focused { next.bottom() } else { inside.bottom() };
            self.paint_popup_leaded(ui, Rect::from_min_max(inside.min, pos2(inside.right(), bottom)), day);
        }
    }

    /// A thing's glass colour in LEADLIGHT: its slot's, or its feed's own.
    fn leaded_colour(&self, row: &Row) -> Color32 {
        match row.kind {
            Kind::Subscribed([r, g, b, _]) => Color32::from_rgb(r, g, b),
            Kind::Event | Kind::Due | Kind::Planned => self.palette()[row.color_id.min(5)],
        }
    }

    /// LEADLIGHT's Next up at `rect`: what now is spent on, or how long it is
    /// free and what follows, and the next three things, as `show_next_up`.
    fn paint_next_up_leaded(&self, kit: &crate::skin::leadlight::Kit, painter: &egui::Painter, rect: Rect) {
        use crate::skin::leadlight as lead;
        let now = self.date;
        let days = self.days_from(now.date_naive(), 7);
        let (title, under) = headline_texts(&daydock::next(&days, now), now);
        let mut rows: Vec<(String, String, Option<String>, Color32, bool)> = Vec::new();
        'days: for day in &days {
            for row in day.rows.iter().filter(|row| row.busy || row.kind == Kind::Due) {
                let Some(start) = planner::resolve_on_day(day.date, row.start) else { continue };
                let end = row.end.and_then(|end| planner::resolve_on_day(day.date, end.min(planner::DAY_MINUTES - 1)));
                if start < now && end.is_none_or(|end| end <= now) {
                    continue;
                }
                if rows.len() == 3 {
                    break 'days;
                }
                let when = (day.date != now.date_naive()).then(|| day_words(start, now));
                let name = row.name.strip_prefix("◇ ").unwrap_or(&row.name).to_string();
                rows.push((planner::format_minutes(row.start), name, when, self.leaded_colour(row), matches!(row.kind, Kind::Subscribed(_))));
            }
        }
        let rows: Vec<lead::NextRow> = rows
            .iter()
            .map(|(time, name, when, colour, feed)| lead::NextRow { time, name, when: when.as_deref(), colour: *colour, feed: *feed })
            .collect();
        let stamp = now.format("%a %-d %b · %H:%M").to_string();
        lead::next_up(kit, painter, rect, &stamp, &title.replace("◇ ", ""), &under.replace("◇ ", ""), &rows);
    }

    /// LEADLIGHT's popup at `rect` (Kai's build spec §10): the day's number
    /// on a jewel, its weekday, month and tag; what it holds in a line; its
    /// sky when the forecast covers it; the day as a strip of glass; then the
    /// list: each thing's start over its end, its station on the stem, its
    /// name, its detail in its colour, on the held day its note; the routines;
    /// the following days under their heads, to the last row that fits.
    fn paint_popup_leaded(&self, ui: &Ui, rect: Rect, first: NaiveDate) {
        use crate::skin::leadlight as lead;
        let painter = ui.painter_at(rect);
        let images = crate::skin::images::current();
        let frost = |r: Rect| self.frost_shape(r, 0);
        let kit = lead::Kit::new(images.as_deref(), &frost);
        let now = self.date;
        let today = now.date_naive();
        let days = self.days_from(first, 8);
        let Some(day) = days.first() else { return };
        let timed: Vec<&Row> = day.rows.iter().filter(|row| row.kind != Kind::Due).collect();
        let mut parts = vec![match day.rows.len() + day.all_day.len() {
            0 => "nothing planned".to_string(),
            1 => "1 thing".to_string(),
            n => format!("{n} things"),
        }];
        if let (Some(a), Some(b)) = (timed.first(), timed.iter().filter_map(|row| row.end.or(Some(row.start))).max()) {
            parts.push(format!("{} → {}", planner::format_minutes(a.start), planner::format_minutes(b)));
        }
        let due = day.rows.iter().filter(|row| row.kind == Kind::Due).count();
        if due > 0 {
            parts.push(format!("{due} due"));
        }
        let feeds = day.rows.iter().filter(|row| matches!(row.kind, Kind::Subscribed(_))).count() + day.all_day.len();
        if feeds > 0 {
            parts.push(format!("{feeds} from feeds"));
        }
        let (number, weekday, month, tag) = (first.format("%-d").to_string(), first.format("%A").to_string(), first.format("%B %Y").to_string(), day_tag(first, today));
        let status = parts.join("   ·   ");
        let heading = lead::PopupDay { number: &number, weekday: &weekday, month: &month, tag: &tag, today: first == today, status: &status };
        let mut y = lead::popup_heading(&kit, &painter, rect, &heading);
        let forecast = usize::try_from((first - today).num_days()).ok().and_then(|n| self.weather_data_cache.get(n)).filter(|slots| slots.len() >= STRIP_SLOTS);
        if let Some(slots) = forecast {
            let past = if first == today { (now.hour() / 2) as usize } else { 0 };
            y = lead::popup_sky(&kit, &painter, rect, y, slots, past);
        }
        let mut spans = Vec::new();
        for row in &day.rows {
            match (row.kind, row.end) {
                (Kind::Due, _) => spans.push(lead::Span::Due(row.start)),
                (Kind::Subscribed(_), Some(end)) if !row.busy && end - row.start >= 720 => spans.push(lead::Span::Long(row.start, end, self.leaded_colour(row))),
                (_, Some(end)) if row.busy => spans.push(lead::Span::Busy(row.start, end, self.leaded_colour(row))),
                _ => {}
            }
        }
        y = lead::day_strip(&kit, &painter, rect, y, &spans);
        lead::list_ground(&kit, &painter, rect, y);
        let bottom = rect.bottom() - 6.0;
        let mut y = y + 18.0;
        for (n, day) in days.iter().enumerate() {
            // Each thing: its start (or "until"), its end, its name, detail
            // and note, its colour and its station.
            type Line = (String, Option<String>, String, String, Option<String>, Color32, lead::Station);
            let mut lines: Vec<Line> = day
                .all_day
                .iter()
                .map(|(name, [r, g, b, _])| (String::new(), None, name.clone(), "all day".to_string(), None, Color32::from_rgb(*r, *g, *b), lead::Station::Feed))
                .collect();
            for row in &day.rows {
                let start = if row.continued { "until".to_string() } else { planner::format_minutes(row.start) };
                let station = match row.kind {
                    Kind::Planned => lead::Station::Plan,
                    Kind::Subscribed(_) => lead::Station::Feed,
                    Kind::Due => lead::Station::Due,
                    Kind::Event => lead::Station::Event,
                };
                let name = row.name.strip_prefix("◇ ").unwrap_or(&row.name).to_string();
                let note = row.third.clone().filter(|_| n == 0);
                lines.push((start, row.end.map(planner::format_minutes), name, row.detail.clone(), note, self.leaded_colour(row), station));
            }
            let list: Vec<lead::ListRow> = lines
                .iter()
                .map(|(start, end, name, detail, note, colour, station)| lead::ListRow {
                    start,
                    end: end.as_deref(),
                    name,
                    detail,
                    note: note.as_deref(),
                    colour: *colour,
                    station: *station,
                })
                .collect();
            if n > 0 {
                // The next day's head only with its first row under it.
                let first_row = list.first().map_or(0.0, |row| lead::list_row_height(&painter, rect, row) + 11.0);
                if y + 33.0 + first_row > bottom {
                    return;
                }
                let count = match list.len() {
                    0 => "free".to_string(),
                    1 => "1 thing".to_string(),
                    k => format!("{k} things"),
                };
                y += lead::following_head(&kit, &painter, rect, y - 8.0, &day.date.format("%A %-d").to_string(), &count) + 6.0;
            }
            for row in &list {
                let height = lead::list_row_height(&painter, rect, row);
                if y + height > bottom {
                    return;
                }
                lead::list_row(&kit, &painter, rect, y, row);
                y += height + if n == 0 { 13.0 } else { 11.0 };
            }
            if !day.routines.is_empty() {
                let text = day.routines.iter().map(|routine| format!("{} {}", routine.name, planner::format_span(routine.start, routine.minutes))).collect::<Vec<_>>().join("  ·  ");
                if y + 30.0 > bottom {
                    return;
                }
                y += lead::routines(&painter, rect, y, &text);
            }
        }
    }

    /// A's popup over `rect`: the frost of "Next up", a shade darker (a
    /// shadow, an opaque black ground, the frost over it); with the glow off,
    /// today's near-black. Then the day, large.
    fn paint_popup(&self, ui: &Ui, rect: Rect, day: NaiveDate) {
        let painter = ui.painter_at(rect.expand(24.0));
        let mat = match self.skin().panels {
            crate::skin::Panels::Mat => true,
            crate::skin::Panels::Glass | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
        };
        // BEVEL DELUXE (§14.17): the day in a window of its own; LEADLIGHT's
        // in a sash (§14.18).
        if let Some(frame) = self.skin().panels.framed() {
            let title = day.format("%A %-d").to_string();
            painter.extend(frame.shapes(&painter, rect, crate::skin::WindowIcon::Day, &title, true));
            self.paint_day_list(&painter, frame.content(rect, 0.0), day, false, Some(ui));
            return;
        }
        if mat {
            // PASSE-PARTOUT (§14.14): a second, deeper mat laid in, with its
            // own bevel, and the deep shadow under it.
            painter.add(egui::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(153) }.as_shape(rect, CornerRadius::same(2)));
            match &self.mat_texture {
                Some(mat) => {
                    let tile = crate::skin::MAT_TILE as f32;
                    let uv = Rect::from_min_size((rect.min.to_vec2() / tile).to_pos2(), rect.size() / tile);
                    painter.add(egui::epaint::RectShape::filled(rect, CornerRadius::same(2), Color32::WHITE).with_texture(mat.id(), uv));
                }
                None => {
                    painter.rect_filled(rect, CornerRadius::same(2), crate::skin::UMBER);
                }
            }
            painter.rect_filled(rect, CornerRadius::same(2), Color32::from_rgba_unmultiplied(12, 9, 7, 97));
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(2.0, crate::skin::ivory(217)), StrokeKind::Inside);
            painter.rect_stroke(rect.shrink(2.0), CornerRadius::ZERO, Stroke::new(1.0, Color32::from_black_alpha(102)), StrokeKind::Inside);
            let _ground = crate::glow::OnGround::new(crate::skin::UMBER);
            self.paint_day_list(&painter, rect, day, false, Some(ui));
            return;
        }
        painter.add(crate::glow::panel_shadow(self.glow()).as_shape(rect, CornerRadius::same(15)));
        if self.glow() == crate::initialization::TrialGlow::Off {
            painter.rect_filled(rect, CornerRadius::same(15), PANEL_FILL);
        } else {
            painter.rect_filled(rect, CornerRadius::same(15), Color32::BLACK);
            painter.add(self.frost_shape(rect, 15));
            if self.trial_panes {
                painter.add(self.pane_wash_shape(rect, 15));
            }
        }
        painter.rect_stroke(rect, CornerRadius::same(15), Stroke::new(0.8, Color32::from_white_alpha(150)), StrokeKind::Inside);
        self.paint_day_list(&painter, rect, day, false, Some(ui));
    }

    /// When the screen next reads differently, for the app to draw one frame
    /// then while it sleeps: the start of the next minute (the owner: "a
    /// clock that is synced up to the minute"; one frame is about a
    /// millisecond or two). Every layout has the top bar's clock now. CONSOLE
    /// falls asleep at night (§14.19), and may do so between two minutes.
    pub(crate) fn next_change(&self) -> Option<DateTime<Local>> {
        let now = crate::clock::now();
        let minute = next_minute(now);
        Some(self.console_falls_asleep(now).map_or(minute, |at| at.min(minute)))
    }

    /// Concept B's right column: the next 24 hours of weather, the day list
    /// (today from now at rest, the hovered day while one is), the note.
    pub(super) fn show_right_column_b(&mut self, ui: &mut Ui) {
        let held = self.held_day(&ui.ctx().clone());
        ui.vertical(|ui| {
            ui.set_width(TRIAL_COLUMN_WIDTH);
            let _ = self.show_two_days_of_weather(ui);
            ui.add_space(12.0);
            let notes = 12.0 + NOTES_HEIGHT_B + NOTEPAD_BOTTOM_MARGIN;
            let height = (ui.available_height() - notes).max(240.0);
            let (rect, _) = ui.allocate_exact_size(vec2(TRIAL_COLUMN_WIDTH, height), egui::Sense::hover());
            let painter = ui.painter_at(rect.expand(24.0));
            self.under_panel(&painter, rect, 15);
            if !self.trial_panes {
                painter.rect_filled(rect, CornerRadius::same(15), Color32::from_black_alpha(110));
            }
            painter.rect_stroke(rect, CornerRadius::same(15), Stroke::new(0.5, Color32::from_white_alpha(150)), StrokeKind::Inside);
            let today = self.date.date_naive();
            match held {
                Some(day) => self.paint_day_list(&painter, rect, day, false, None),
                None => self.paint_day_list(&painter, rect, today, true, None),
            }
            self.show_notepad(ui, TRIAL_COLUMN_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0, NOTES_HEIGHT_B, TRIAL_NOTES_TEXT);
        });
    }

    /// Two days of weather, today's and tomorrow's, the same in A and B: the
    /// owner found B's rolling next 24 hours "kind of bad and weird". Returns
    /// the area they take, at least 560 px high.
    fn show_two_days_of_weather(&self, ui: &mut Ui) -> Rect {
        let top = ui.cursor().min;
        // On the panes (§14.12) the weather is one pane, its slots open on it.
        let mat = match self.skin().panels {
            crate::skin::Panels::Mat => true,
            crate::skin::Panels::Glass | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
        };
        // BEVEL DELUXE (§14.17): a window, each day under a heading in the
        // title face, the slots one centred column each. (LEADLIGHT's
        // weather is the calendar's frieze, §14.18.)
        let window = match self.skin().panels {
            crate::skin::Panels::Windows(chrome) => Some(chrome),
            crate::skin::Panels::Glass | crate::skin::Panels::Mat | crate::skin::Panels::Sashes(_) => None,
        };
        let pane = self.panes().then(|| ui.painter().add(egui::Shape::Noop));
        let window_slot = window.map(|_| ui.painter().add(egui::Shape::Noop));
        if let Some(chrome) = window {
            ui.add_space(chrome.band + chrome.title + 4.0);
        }
        let _ground = mat.then(|| crate::glow::OnGround::new(crate::skin::UMBER));
        if self.weather_is_broken_flag {
            ui.add_space(WEATHER_DAY_GAP);
            weather_label_over(ui, "WEATHER IS BROKEN", TRIAL_COLUMN_WIDTH);
        } else {
            for (n, label) in [&self.next_three_weekdays.0, &self.next_three_weekdays.1].into_iter().enumerate() {
                if n > 0 {
                    ui.add_space(WEATHER_DAY_GAP);
                }
                if mat {
                    // PASSE-PARTOUT: an italic caption with a rule (§14.14).
                    let (row, _) = ui.allocate_exact_size(vec2(TRIAL_COLUMN_WIDTH, 26.0), egui::Sense::hover());
                    let caption = crate::glow::text(ui.painter(), pos2(row.left() + 6.0, row.top()), Align2::LEFT_TOP, title_case(label), display_italic(22.0), crate::skin::IVORY);
                    ui.painter().hline(caption.right() + 16.0..=row.right() - 8.0, row.top() + 16.0, Stroke::new(1.0, crate::skin::ivory(51)));
                } else if let Some(chrome) = window {
                    let (row, _) = ui.allocate_exact_size(vec2(TRIAL_COLUMN_WIDTH, 24.0), egui::Sense::hover());
                    let (face, size) = chrome.title_face;
                    crate::glow::text(ui.painter(), pos2(row.left() + 12.0, row.top() + 2.0), Align2::LEFT_TOP, label.to_uppercase(), FontId::new(size, FontFamily::Name(face.into())), Color32::WHITE);
                    ui.painter().text(pos2(row.right() - 12.0, row.top() + 2.0), Align2::RIGHT_TOP, if n == 0 { "today" } else { "tomorrow" }, reading(13.0), chrome.soft);
                    ui.painter().hline(row.left() + 10.0..=row.right() - 10.0, row.bottom() - 2.0, Stroke::new(1.0, chrome.etch_dark));
                    ui.painter().hline(row.left() + 10.0..=row.right() - 10.0, row.bottom() - 1.0, Stroke::new(1.0, chrome.etch_light));
                } else {
                    weather_label_over(ui, label, TRIAL_COLUMN_WIDTH);
                }
                ui.add_space(WEATHER_LABEL_GAP);
                if let Some(day) = self.weather_data_cache.get(n) {
                    if window.is_some() {
                        let inset = ((TRIAL_COLUMN_WIDTH - (4.0 * WINDOW_WEATHER_CELL.x + 3.0 * WEATHER_CELL_GAP)) / 2.0).floor();
                        ui.horizontal(|ui| {
                            ui.add_space(inset);
                            self.display_stuff(day, ui, format!("trial_weather_{n}"), n == 0, WINDOW_WEATHER_CELL, true);
                        });
                    } else {
                        self.display_stuff(day, ui, format!("trial_weather_{n}"), n == 0, TRIAL_WEATHER_CELL, self.trial_panes || mat);
                    }
                }
            }
        }
        let area = match window {
            Some(chrome) => {
                ui.add_space(chrome.band + 6.0);
                Rect::from_min_max(top, pos2(top.x + TRIAL_COLUMN_WIDTH, ui.cursor().min.y))
            }
            None => Rect::from_min_max(top, pos2(top.x + TRIAL_COLUMN_WIDTH, ui.cursor().min.y.max(top.y + 560.0))),
        };
        if let Some(slot) = pane {
            ui.painter().set(slot, egui::Shape::Vec(self.pane_glass(area.expand2(vec2(0.0, 4.0)))));
        }
        if let (Some(slot), Some(chrome)) = (window_slot, window) {
            let images = crate::skin::images::current();
            let shapes = crate::skin::window_shapes(ui.painter(), chrome, images.as_deref(), area, crate::skin::WindowIcon::Weather, "Weather", true);
            ui.painter().set(slot, egui::Shape::Vec(shapes));
        }
        area
    }

    /// The ground the frost makes under `rect` as drawn; none before the
    /// photograph is. The frost lies at the photograph's tint `t` (its alpha
    /// too) over the panel's shadow, which lies over the photograph, itself at
    /// `t` over black: `frost_ground` of the frost's own lightness.
    fn frost_lightness(&self, rect: Rect) -> Option<f32> {
        let (levels, (screen, uv, tint)) = (self.frost_levels.as_ref()?, self.backdrop?);
        if screen.width() <= 0.0 || screen.height() <= 0.0 {
            return None;
        }
        let at = |p: Pos2| {
            pos2(
                uv.min.x + (p.x - screen.min.x) / screen.width() * uv.width(),
                uv.min.y + (p.y - screen.min.y) / screen.height() * uv.height(),
            )
        };
        let shadow = f32::from(crate::glow::panel_shadow(self.glow()).color.a()) / 255.0;
        let frost = levels.mean(Rect::from_min_max(at(rect.min), at(rect.max)))?;
        Some(frost_ground(frost, f32::from(tint.a()) / 255.0, shadow))
    }

    /// Over the frost at `rect`, what brings it to the panes' ground
    /// (§14.12, `pane_level`); nothing while the glow, and with it the
    /// frost, is off.
    pub(super) fn pane_wash_shape(&self, rect: Rect, radius: u8) -> egui::Shape {
        if self.glow() == crate::initialization::TrialGlow::Off {
            return egui::Shape::Noop;
        }
        match self.frost_lightness(rect).map(pane_level) {
            Some(PaneLevel::Wash(alpha)) => {
                egui::epaint::RectShape::filled(rect, CornerRadius::same(radius), Color32::from_black_alpha(alpha)).into()
            }
            Some(PaneLevel::Gain(gain)) => self.frost_gain_shape(rect, radius, gain),
            None => egui::Shape::Noop,
        }
    }

    /// One pane at `rect` (§14.12): "Next up"'s glass (its shadow, the frost
    /// and its hairline), the frost washed down to the panes' ground where the
    /// photograph is lighter. With the glow off, the panels' near-black.
    fn pane_glass(&self, rect: Rect) -> Vec<egui::Shape> {
        let radius = CornerRadius::same(PANE_RADIUS);
        let edge = egui::epaint::RectShape::stroke(rect, radius, Stroke::new(0.5, Color32::from_white_alpha(150)), StrokeKind::Inside);
        let mut glass = if self.glow() == crate::initialization::TrialGlow::Off {
            vec![egui::epaint::RectShape::filled(rect, radius, PANEL_FILL).into()]
        } else {
            self.glass_under(rect, PANE_RADIUS)
        };
        glass.push(edge.into());
        glass
    }

    /// A's "Next up": what now is spent on, or how long it is free and what
    /// comes then, and the next three things.
    fn show_next_up(&self, ui: &mut Ui) -> Rect {
        let (rect, _) = ui.allocate_exact_size(vec2(TRIAL_COLUMN_WIDTH, NEXT_UP_HEIGHT), egui::Sense::hover());
        let painter = ui.painter_at(rect.expand(24.0));
        let now = self.date;
        let days = self.days_from(now.date_naive(), 7);
        let mut y = rect.top() + 12.0;
        // PASSE-PARTOUT (§14.14): a window while you are free, its text on a
        // soft scrim with the full halo; the mat while something is on.
        let free = !matches!(daydock::next(&days, now), Next::Busy { .. });
        let mat = match self.skin().panels {
            crate::skin::Panels::Mat => true,
            crate::skin::Panels::Glass | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
        };
        let window = free && self.skin().backdrop.windows();
        let _ground = (mat && !window).then(|| crate::glow::OnGround::new(crate::skin::UMBER));
        if let Some(frame) = self.skin().panels.framed() {
            // BEVEL DELUXE (§14.17): a window, its title NEXT UP; LEADLIGHT's
            // a sash (§14.18).
            painter.extend(frame.shapes(&painter, rect, crate::skin::WindowIcon::NextUp, "Next up", true));
            y = rect.top() + frame.margins()[0] + 8.0 - 24.0;
        } else if mat {
            if window {
                painter.extend(self.photo_window(rect, 2));
                let mut scrim = egui::Mesh::default();
                let (top, bottom) = (Color32::from_rgba_unmultiplied(10, 8, 6, 77), Color32::from_rgba_unmultiplied(10, 8, 6, 133));
                scrim.colored_vertex(rect.left_top(), top);
                scrim.colored_vertex(rect.right_top(), top);
                scrim.colored_vertex(rect.right_bottom(), bottom);
                scrim.colored_vertex(rect.left_bottom(), bottom);
                scrim.add_triangle(0, 1, 2);
                scrim.add_triangle(0, 2, 3);
                painter.add(scrim);
                painter.extend(crate::skin::window_frame(rect, 2));
            }
            crate::glow::text(&painter, pos2(rect.left() + PAD + 2.0, y - 6.0), Align2::LEFT_TOP, "Next up", display_italic(21.0), crate::skin::IVORY);
            painter.text(pos2(rect.right() - PAD, y), Align2::RIGHT_TOP, next_up_date(now), space(11.0), crate::skin::IVORY);
        } else {
            self.under_panel(&painter, rect, 15);
            painter.rect_stroke(rect, CornerRadius::same(15), Stroke::new(0.5, crate::skin::ink(150)), StrokeKind::Inside);
            painter.text(pos2(rect.left() + PAD, y), Align2::LEFT_TOP, "NEXT UP", space(11.0), crate::skin::ink(120));
            painter.text(pos2(rect.right() - PAD, y), Align2::RIGHT_TOP, next_up_date(now), space(11.0), AMBER);
        }
        y += 24.0;
        y = self.paint_headline(&painter, rect, y, &days, now);
        y += 8.0;
        let mut shown = 0;
        'days: for day in &days {
            for row in day.rows.iter().filter(|row| row.busy || row.kind == Kind::Due) {
                let Some(start) = planner::resolve_on_day(day.date, row.start) else { continue };
                let end = row.end.and_then(|end| planner::resolve_on_day(day.date, end.min(planner::DAY_MINUTES - 1)));
                if start < now && end.is_none_or(|end| end <= now) {
                    continue;
                }
                if y + 22.0 > rect.bottom() - 8.0 || shown == 3 {
                    break 'days;
                }
                let color = crate::skin::tint(row_hue(&self.palette(), row, 235));
                painter.text(pos2(rect.left() + PAD, y), Align2::LEFT_TOP, planner::format_minutes(row.start), space(15.0), crate::skin::ink(220));
                paint_station(&painter, pos2(rect.left() + 78.0, y + 9.0), row.kind, color);
                // Which day, when it is not today's.
                let on = day_words(start, now);
                let room = if day.date == now.date_naive() { 0.0 } else { 74.0 };
                if room > 0.0 {
                    painter.text(pos2(rect.right() - PAD, y + 2.0), Align2::RIGHT_TOP, on, space(11.0), crate::skin::ink(130));
                }
                let name = painter.layout_job(job(&row.name, reading(15.0), crate::skin::ink(230), rect.width() - 104.0 - room, 1, 0.0));
                painter.galley(pos2(rect.left() + 92.0, y), name, Color32::WHITE);
                y += 27.0;
                shown += 1;
            }
        }
        rect
    }

    /// The headline over its line under; where the next line goes.
    fn paint_headline(&self, painter: &egui::Painter, rect: Rect, y: f32, days: &[Day], now: DateTime<Local>) -> f32 {
        let (title, under) = headline_texts(&daydock::next(days, now), now);
        // PASSE-PARTOUT's faces (§14.14): the headline in Instrument Serif.
        let faces = crate::skin::current().faces;
        let gallery = match faces {
            crate::skin::Faces::Gallery => true,
            crate::skin::Faces::Trial | crate::skin::Faces::Set(_) => false,
        };
        // A skin's own faces (BEVEL DELUXE, §14.17): Andika Bold, the ring and
        // the line under in the window's accent and lilac.
        let own = match faces {
            crate::skin::Faces::Set(_) => true,
            crate::skin::Faces::Trial | crate::skin::Faces::Gallery => false,
        };
        let (accent, soft) = match crate::skin::current().panels.framed() {
            Some(frame) => (frame.accent(), frame.soft()),
            None => (AMBER, crate::skin::ink(170)),
        };
        let (mark, title_font, under_font) = if own {
            (accent, FontId::new(28.0, FontFamily::Name("heavy".into())), reading(13.0))
        } else if gallery {
            (crate::skin::IVORY, display(38.0), small_text(14.0))
        } else {
            (AMBER, reading(21.0), space(12.0))
        };
        let title_y = if gallery { y - 4.0 } else { y };
        painter.circle_stroke(pos2(rect.left() + PAD + 6.0, y + 14.0), 5.5, Stroke::new(2.0, mark));
        let title = painter.layout_job(job(&title, title_font, crate::skin::ink(240), rect.width() - 2.0 * PAD - 22.0, 1, 0.0));
        let height = title.size().y;
        if gallery {
            crate::glow::galley(painter, pos2(rect.left() + PAD + 22.0, title_y), title, Color32::WHITE);
        } else {
            painter.galley(pos2(rect.left() + PAD + 22.0, title_y), title, Color32::WHITE);
        }
        let under_ink = if own { soft } else { crate::skin::ink(if gallery { 219 } else { 170 }) };
        let under = painter.layout_job(job(&under, under_font, under_ink, rect.width() - 2.0 * PAD - 22.0, 2, 0.0));
        let under_height = under.size().y;
        painter.galley(pos2(rect.left() + PAD + 22.0, y + height + 2.0), under, Color32::WHITE);
        y + height + under_height + 8.0
    }

    /// The day list in `rect`: `first`'s heading and all of it, then the days
    /// after it, to the last whole row that fits. `from_now` (B at rest):
    /// today's headline instead of its summary, and what is over folded into
    /// one line above a now-line. `large` (A's popup, Michael's option 2, with
    /// the `Ui` its weather icons are drawn through): the day's weather strip
    /// under its summary, a third line under each of its rows, and its
    /// routines in up to two rows. The text has the glow's halo.
    fn paint_day_list(&self, painter: &egui::Painter, rect: Rect, first: NaiveDate, from_now: bool, large: Option<&Ui>) {
        use crate::glow::{galley as halo_galley, text as halo_text};
        let now = self.date;
        let today = now.date_naive();
        let palette = &self.active_colorscheme;
        let days = self.days_from(first, 8);
        let left = rect.left();
        let width = rect.width();
        let bottom = rect.bottom() - 10.0;
        let names = rect.right() - PAD - (left + NAME_X);
        let mut y = rect.top() + 12.0;

        // The heading: the day's number large, its name and month beside it.
        // PASSE-PARTOUT (§14.14): Instrument Serif, the name in italic, the
        // tag in vermilion italic rather than a pill.
        let faces = crate::skin::current().faces;
        let gallery = match faces {
            crate::skin::Faces::Gallery => true,
            crate::skin::Faces::Trial | crate::skin::Faces::Set(_) => false,
        };
        // A skin's own faces (BEVEL DELUXE, §14.17): the date in the title
        // face with an offset shadow in the accent, the weekday in Andika
        // Bold, the tag on a title strip.
        let own = match (faces, crate::skin::current().panels) {
            (crate::skin::Faces::Set(_), crate::skin::Panels::Windows(chrome)) => Some(chrome),
            _ => None,
        };
        let (number_font, number_dy, weekday_font, weekday_dy) = if own.is_some() {
            (FontId::new(56.0, FontFamily::Name("title".into())), -6.0, FontId::new(27.0, FontFamily::Name("heavy".into())), 2.0)
        } else if gallery {
            (display(86.0), -22.0, display_italic(38.0), 2.0)
        } else {
            (anton(56.0), -4.0, reading(25.0), 8.0)
        };
        let number = painter.layout_no_wrap(first.format("%-d").to_string(), number_font, crate::skin::ink(245));
        let number_width = number.size().x;
        if let Some(chrome) = own {
            painter.add(egui::Shape::galley_with_override_text_color(pos2(left + PAD + 3.0, y + number_dy + 3.0), number.clone(), chrome.accent));
        }
        halo_galley(painter, pos2(left + PAD, y + number_dy), number, Color32::WHITE);
        halo_text(painter, pos2(left + PAD + number_width + 12.0, y + weekday_dy), Align2::LEFT_TOP, first.format("%A").to_string(), weekday_font, crate::skin::ink(235));
        halo_text(painter, pos2(left + PAD + number_width + 13.0, y + 44.0), Align2::LEFT_TOP, first.format("%B %Y").to_string(), space(12.0), crate::skin::ink(160));
        let tag = day_tag(first, today);
        if gallery {
            let tag = title_case(&tag);
            halo_text(painter, pos2(rect.right() - PAD, y + 2.0), Align2::RIGHT_TOP, tag, display_italic(20.0), crate::skin::VERMILION_LIGHT);
        }
        if let Some(chrome) = own
            && !tag.is_empty()
        {
            let (face, size) = chrome.title_face;
            let galley = painter.layout_no_wrap(tag.to_uppercase(), FontId::new(size, FontFamily::Name(face.into())), Color32::WHITE);
            let at = pos2(rect.right() - PAD - galley.size().x - 16.0, y + 4.0).round();
            let plate = Rect::from_min_size(at, vec2(galley.size().x + 16.0, chrome.title).round());
            if let Some(images) = crate::skin::images::current() {
                painter.add(images.nine(&chrome.title_active, plate, Color32::WHITE));
            }
            painter.galley(pos2(plate.left() + 8.0, (plate.center().y - galley.size().y / 2.0).round()), galley, Color32::WHITE);
        }
        let tag = if gallery || own.is_some() { String::new() } else { tag };
        let tag_galley = painter.layout_no_wrap(tag.clone(), space(11.0), if first == today { Color32::from_rgb(20, 20, 20) } else { crate::skin::ink(170) });
        let tag_galley = if tag.is_empty() { None } else { Some(tag_galley) };
        if let Some(tag_galley) = tag_galley {
            let tag_rect = Rect::from_min_size(pos2(rect.right() - PAD - tag_galley.size().x - 14.0, y + 6.0), tag_galley.size() + vec2(14.0, 6.0));
            if first == today {
                painter.rect_filled(tag_rect, CornerRadius::same(5), AMBER);
            } else {
                painter.rect_stroke(tag_rect, CornerRadius::same(5), Stroke::new(0.8, crate::skin::ink(120)), StrokeKind::Inside);
            }
            painter.galley(tag_rect.min + vec2(7.0, 3.0), tag_galley, Color32::WHITE);
        }
        y += 70.0;

        // Under it: today's headline, or what the day holds.
        let Some(day) = days.first() else { return };
        if from_now {
            y = self.paint_headline(painter, rect, y, &days, now);
        } else {
            let timed: Vec<&Row> = day.rows.iter().filter(|row| row.kind != Kind::Due).collect();
            let mut parts = vec![match day.rows.len() + day.all_day.len() {
                0 => "nothing planned".to_string(),
                1 => "1 thing".to_string(),
                n => format!("{n} things"),
            }];
            if let (Some(a), Some(b)) = (timed.first(), timed.iter().filter_map(|row| row.end.or(Some(row.start))).max()) {
                parts.push(format!("{} → {}", planner::format_minutes(a.start), planner::format_minutes(b)));
            }
            let due = day.rows.iter().filter(|row| row.kind == Kind::Due).count();
            if due > 0 {
                parts.push(format!("{due} due"));
            }
            let feeds = day.rows.iter().filter(|row| matches!(row.kind, Kind::Subscribed(_))).count() + day.all_day.len();
            if feeds > 0 {
                parts.push(format!("{feeds} ◇"));
            }
            halo_text(painter, pos2(left + PAD, y), Align2::LEFT_TOP, parts.join(" · "), space(13.0), crate::skin::ink(185));
            y += 24.0;
        }
        if let Some(ui) = large {
            y = self.paint_day_strip(ui, painter, rect, y, day) + 12.0;
        }
        painter.hline(left + PAD..=rect.right() - PAD, y, Stroke::new(0.6, crate::skin::ink(70)));
        y += 12.0;

        // A row's text: the name in up to two rows, the detail, and in the
        // popup the hovered day's third line; and the height it takes.
        let row_text = |row: &Row, third: bool| {
            let name = painter.layout_job(job(&row.name, reading(16.0), crate::skin::ink(235), names, 2, 0.0));
            let detail = (!row.detail.is_empty())
                .then(|| painter.layout_job(job(&row.detail.to_uppercase(), space(11.0), crate::skin::tint(row_hue(palette, row, 210)), names, 1, 1.0)));
            let third = row
                .third
                .as_ref()
                .filter(|_| third)
                .map(|text| painter.layout_job(job(text, reading(13.0), crate::skin::ink(150), names, 2, 0.0)));
            let height = name.size().y
                + detail.as_ref().map_or(0.0, |d| d.size().y + 2.0)
                + third.as_ref().map_or(0.0, |t| t.size().y + 3.0);
            let height = height.max(if row.end.is_some() { 34.0 } else { 20.0 });
            (name, detail, third, height)
        };

        for (n, day) in days.iter().enumerate() {
            if n > 0 {
                // The next day's heading, in the phone's manner, only when its
                // first row fits under it too (Michael: a heading could be left
                // at the bottom with nothing under it).
                let first_row = day.rows.first().map_or(0.0, |row| row_text(row, false).3 + ROW_GAP);
                if y + 30.0 + first_row > bottom {
                    return;
                }
                y += 6.0;
                let galley = if let Some(chrome) = own {
                    let heading = day.date.format("%A %-d %b").to_string().to_uppercase();
                    let (face, size) = chrome.title_face;
                    painter.layout_job(job(&heading, FontId::new(size, FontFamily::Name(face.into())), Color32::WHITE, width - 2.0 * PAD - 30.0, 1, 0.0))
                } else if gallery {
                    let heading = day.date.format("%A, %-d %b").to_string();
                    painter.layout_job(job(&heading, display_italic(21.0), crate::skin::IVORY, width - 2.0 * PAD - 30.0, 1, 0.0))
                } else {
                    let heading = day.date.format("%A, %-d %b").to_string().to_uppercase();
                    painter.layout_job(job(&heading, space(12.0), crate::skin::ink(150), width - 2.0 * PAD - 30.0, 1, 1.5))
                };
                halo_galley(painter, pos2(left + NAME_X - 22.0, if gallery { y - 6.0 } else { y }), galley, Color32::WHITE);
                let count = day.rows.len() + day.all_day.len();
                halo_text(
                    painter,
                    pos2(rect.right() - PAD, y),
                    Align2::RIGHT_TOP,
                    if count == 0 { "free".to_string() } else { count.to_string() },
                    space(12.0),
                    crate::skin::ink(130),
                );
                y += 24.0;
            }
            // The feeds' all-day events, as chips.
            let mut x = left + NAME_X;
            for (name, [r, g, b, _]) in &day.all_day {
                let galley = painter.layout_job(job(&format!("◇ {name}"), space(12.0), Color32::from_rgb(*r, *g, *b), rect.right() - PAD - x - 12.0, 1, 0.0));
                let chip = Rect::from_min_size(pos2(x, y), galley.size() + vec2(12.0, 6.0));
                if chip.bottom() > bottom {
                    return;
                }
                painter.rect_stroke(chip, CornerRadius::same(6), Stroke::new(0.8, Color32::from_rgba_unmultiplied(*r, *g, *b, 200)), StrokeKind::Inside);
                halo_galley(painter, chip.min + vec2(6.0, 3.0), galley, Color32::WHITE);
                x = chip.right() + 6.0;
                if x > rect.right() - 80.0 {
                    x = left + NAME_X;
                    y = chip.bottom() + 4.0;
                }
            }
            if !day.all_day.is_empty() {
                y += 30.0;
            }

            // Today from now: what is over, in one line, then the now-line.
            let mut rows: Vec<&Row> = day.rows.iter().collect();
            if from_now && day.date == today {
                let minute = (now.hour() * 60 + now.minute()) as i32;
                let (over, ahead): (Vec<&Row>, Vec<&Row>) = rows.into_iter().partition(|row| row.end.unwrap_or(row.start + 1) <= minute);
                if !over.is_empty() {
                    let times: Vec<String> = over.iter().take(3).map(|row| planner::format_minutes(row.start)).collect();
                    halo_text(
                        painter,
                        pos2(left + NAME_X - 22.0, y),
                        Align2::LEFT_TOP,
                        format!("▲ EARLIER TODAY · {} ({})", over.len(), times.join(", ")),
                        space(11.0),
                        crate::skin::ink(120),
                    );
                    y += 22.0;
                }
                halo_text(painter, pos2(left + TIME_X, y), Align2::LEFT_TOP, now.format("%H:%M").to_string(), space(14.0), CORAL);
                painter.circle_filled(pos2(left + LINE_X, y + 8.0), 4.5, CORAL);
                painter.hline(left + LINE_X..=rect.right() - PAD, y + 8.0, Stroke::new(1.2, CORAL));
                y += 26.0;
                rows = ahead;
            }

            for row in rows {
                let color = crate::skin::tint(row_hue(palette, row, 235));
                let (name, detail, third, height) = row_text(row, large.is_some() && n == 0);
                if y + height > bottom {
                    return;
                }
                // The time column: the start over the end, or "until" and the end.
                let (big, small) = if row.continued {
                    ("until".to_string(), row.end.map(planner::format_minutes))
                } else {
                    (planner::format_minutes(row.start), row.end.map(planner::format_minutes))
                };
                halo_text(painter, pos2(left + TIME_X, y), Align2::LEFT_TOP, big, space(17.0), crate::skin::ink(230));
                if let Some(small) = small {
                    halo_text(painter, pos2(left + TIME_X + 8.0, y + 21.0), Align2::LEFT_TOP, small, space(12.0), crate::skin::ink(125));
                }
                // The line, and this thing's station on it.
                let line = match own {
                    // A sunken groove (Ines): dark, its light edge drawn beside it.
                    Some(chrome) => {
                        painter.vline(left + LINE_X + 2.0, y - ROW_GAP + 2.0..=y + height + 2.0, Stroke::new(1.0, chrome.etch_light));
                        Stroke::new(3.0, chrome.body_dark)
                    }
                    None if gallery => Stroke::new(1.5, crate::skin::ivory(107)),
                    None => Stroke::new(2.0, crate::skin::ink(45)),
                };
                painter.vline(left + LINE_X, y - ROW_GAP + 2.0..=y + height + 2.0, line);
                paint_station(painter, pos2(left + LINE_X, y + 10.0), row.kind, color);
                let mut at = y;
                let name_height = name.size().y;
                halo_galley(painter, pos2(left + NAME_X, at), name, Color32::WHITE);
                at += name_height + 2.0;
                if let Some(detail) = detail {
                    let detail_height = detail.size().y;
                    halo_galley(painter, pos2(left + NAME_X, at), detail, Color32::WHITE);
                    at += detail_height + 3.0;
                }
                if let Some(third) = third {
                    halo_galley(painter, pos2(left + NAME_X, at), third, Color32::WHITE);
                }
                y += height + ROW_GAP;
            }

            // The routines, for the day the list is about: one dim line, or in
            // the popup up to two.
            if n == 0 && !day.routines.is_empty() && y + 18.0 <= bottom {
                let text = day
                    .routines
                    .iter()
                    .map(|routine| format!("{} {}", routine.name, planner::format_span(routine.start, routine.minutes)))
                    .collect::<Vec<_>>()
                    .join(" · ");
                let rows = if large.is_some() { 2 } else { 1 };
                let galley = painter.layout_job(job(&format!("↻ {text}"), space(11.0), crate::skin::ink(115), names, rows, 0.0));
                let height = galley.size().y;
                if y + height <= bottom {
                    halo_galley(painter, pos2(left + NAME_X, y), galley, Color32::WHITE);
                    y += height + 8.0;
                }
            }
            if n == 0 && day.is_empty() && !from_now {
                halo_text(painter, pos2(left + NAME_X, y), Align2::LEFT_TOP, "Nothing planned", reading(16.0), crate::skin::ink(150));
                y += 30.0;
            }
        }
    }

    /// The hovered day's weather in the popup, from `top` (Michael's option 2):
    /// twelve two-hour slots (the hour, the sky, the temperature) when the
    /// forecast covers the day, over a ribbon of its 24 hours with the time
    /// spoken for in its colours, a feed's long spans faint under them and a
    /// tick at each deadline; today's past slots dimmed and a coral now-line.
    /// Without a forecast, the ribbon alone under "00 06 12 18". Returns where
    /// it ends.
    fn paint_day_strip(&self, ui: &Ui, painter: &egui::Painter, rect: Rect, top: f32, day: &Day) -> f32 {
        use crate::glow::text as halo_text;
        let now = self.date;
        let today = now.date_naive();
        let palette = &self.active_colorscheme;
        let left = rect.left() + PAD;
        let span = rect.width() - 2.0 * PAD;
        let now_minute = (now.hour() * 60 + now.minute()) as i32;
        let offset = (day.date - today).num_days();
        let forecast = usize::try_from(offset)
            .ok()
            .filter(|n| *n < STRIP_DAYS)
            .and_then(|n| self.weather_data_cache.get(n))
            .filter(|slots| slots.len() >= STRIP_SLOTS);
        let ribbon = match forecast {
            Some(slots) => {
                let pitch = span / STRIP_SLOTS as f32;
                for (i, (time, temp, wmo, is_day)) in slots.iter().take(STRIP_SLOTS).enumerate() {
                    let x = left + pitch * (i as f32 + 0.5);
                    let past = day.date == today && (i as i32 + 1) * 120 <= now_minute;
                    let alpha = |a: u8| if past { a / 2 } else { a };
                    let hour: String = time.chars().take(2).collect();
                    halo_text(painter, pos2(x, top), Align2::CENTER_TOP, hour, space(10.0), crate::skin::ink(alpha(125)));
                    let sky = Rect::from_min_size(pos2(x - 13.0, top + 15.0), Vec2::splat(26.0));
                    let weather_look = crate::skin::current().weather;
                    let pictograms = match weather_look {
                        crate::skin::Weather::Pictograms => true,
                        crate::skin::Weather::Icons | crate::skin::Weather::Sprites(_) | crate::skin::Weather::Frieze(_) => false,
                    };
                    if pictograms {
                        crate::skin::paint_sky(painter, sky, crate::skin::sky(*wmo), *is_day, crate::skin::ivory(alpha(255)), 1.6);
                        halo_text(painter, pos2(x, top + 40.0), Align2::CENTER_TOP, format!("{temp:.0}°"), display(17.0), crate::skin::ivory(alpha(240)));
                    } else if let crate::skin::Weather::Sprites(sprites) = weather_look {
                        // BEVEL DELUXE's small skies (§14.17).
                        let found = crate::skin::Sprites::find(sprites.small, weather::sky_symbol(*wmo, *is_day));
                        match (crate::skin::images::current(), found) {
                            (Some(images), Some((sheet, at))) => {
                                painter.add(images.sprite(&sheet, at, 0, sky, Color32::from_white_alpha(alpha(255))));
                            }
                            _ => egui::Image::new(weather::icon_for_wmo(*wmo, *is_day)).paint_at(ui, sky),
                        }
                        halo_text(painter, pos2(x, top + 41.0), Align2::CENTER_TOP, format!("{temp:.0}°"), FontId::new(15.0, FontFamily::Name("heavy".into())), crate::skin::ink(alpha(235)));
                    } else {
                        egui::Image::new(weather::icon_for_wmo(*wmo, *is_day)).tint(crate::skin::ink(alpha(255))).paint_at(ui, sky);
                        halo_text(painter, pos2(x, top + 41.0), Align2::CENTER_TOP, format!("{temp:.0}°"), space(12.0), crate::skin::ink(alpha(225)));
                    }
                }
                top + 62.0
            }
            None => {
                for (k, label) in ["00", "06", "12", "18"].into_iter().enumerate() {
                    halo_text(painter, pos2(left + span * k as f32 / 4.0, top), Align2::LEFT_TOP, label, space(10.0), crate::skin::ink(125));
                }
                top + 14.0
            }
        };
        let x_of = |minute: i32| left + span * minute.clamp(0, planner::DAY_MINUTES) as f32 / planner::DAY_MINUTES as f32;
        let bar = |from: i32, to: i32| {
            let x = x_of(from);
            Rect::from_min_size(pos2(x, ribbon), vec2((x_of(to) - x).max(3.0), 5.0))
        };
        painter.rect_filled(Rect::from_min_size(pos2(left, ribbon), vec2(span, 5.0)), CornerRadius::same(2), crate::skin::ink(22));
        for row in day.rows.iter().filter(|row| matches!(row.kind, Kind::Subscribed(_)) && !row.busy) {
            if let Some(end) = row.end.filter(|end| end - row.start >= 720) {
                painter.rect_filled(bar(row.start, end), CornerRadius::same(2), crate::skin::tint(row_hue(palette, row, 70)));
            }
        }
        for row in day.rows.iter().filter(|row| row.busy) {
            painter.rect_filled(bar(row.start, row.end.unwrap_or(row.start)), CornerRadius::same(2), crate::skin::tint(row_hue(palette, row, 225)));
        }
        for row in day.rows.iter().filter(|row| row.kind == Kind::Due) {
            painter.rect_filled(Rect::from_min_size(pos2(x_of(row.start) - 1.0, ribbon - 3.0), vec2(2.0, 11.0)), CornerRadius::ZERO, crate::skin::tint(row_hue(palette, row, 235)));
        }
        let end = if forecast.is_some() { top + 67.0 } else { top + 24.0 };
        if day.date == today {
            let x = x_of(now_minute);
            painter.vline(x, top..=end, Stroke::new(1.5, CORAL));
        }
        end
    }
}

/// A row's station on the line: a dot for the board's events and deadlines,
/// a ring in its calendar's colour for a feed's, a square for planned time.
fn paint_station(painter: &egui::Painter, at: Pos2, kind: Kind, color: Color32) {
    match kind {
        Kind::Event | Kind::Due => {
            painter.circle_filled(at, 5.0, color);
        }
        Kind::Subscribed(_) => {
            painter.circle_filled(at, 5.0, PANEL_FILL);
            painter.circle_stroke(at, 4.5, Stroke::new(2.0, color));
        }
        Kind::Planned => {
            painter.rect_filled(Rect::from_center_size(at, Vec2::splat(9.0)), CornerRadius::same(2), color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))),
            ..Default::default()
        }
    }

    /// The owner, trying concept A: hovering a task row changed its size, and
    /// a name on one line went onto two. The row is the same hovered or not.
    #[test]
    fn a_task_row_keeps_its_size_when_hovered() {
        let ctx = egui::Context::default();
        super::super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
        // A name that fills most of the row's line: at most 186 px, over 158.
        let mut name = String::new();
        let _ = ctx.run_ui(screen(), |ui| {
            let width = |text: &str| ui.painter().layout_no_wrap(text.to_string(), reading(15.0), Color32::WHITE).size().x;
            for letters in 1..40 {
                let candidate = format!("Polish the {}", "m".repeat(letters));
                if (159.0..=184.0).contains(&width(&candidate)) {
                    name = candidate;
                    break;
                }
            }
        });
        assert!(!name.is_empty(), "no name of the right width");
        let mut heights = Vec::new();
        for pointer in [pos2(40.0, 12.0), pos2(1200.0, 900.0)] {
            let mut height = 0.0;
            for _ in 0..3 {
                let mut input = screen();
                input.events.push(egui::Event::PointerMoved(pointer));
                let _ = ctx.run_ui(input, |ui| {
                    let top = ui.cursor().top();
                    let _ = compact_task_row(ui, &name, Color32::RED, Some(("~30m".into(), Color32::WHITE)), &|_, _| {}, RowGround::Tile);
                    height = ui.cursor().top() - top;
                });
            }
            heights.push(height);
        }
        assert_eq!(heights[0], heights[1], "hovered {} high, not hovered {} ({name:?})", heights[0], heights[1]);
    }

    /// The panes (§14.12) are brought to "Next up"'s ground both ways: a
    /// lighter frost washed down to it, a darker one lifted by adding it to
    /// itself, at most twice its own light.
    #[test]
    fn a_pane_is_brought_to_next_ups_ground_both_ways() {
        for mean in [30.0, 48.0, 85.0, 200.0] {
            let PaneLevel::Wash(alpha) = pane_level(mean) else { panic!("{mean}: a wash") };
            let ground = mean * (1.0 - f32::from(alpha) / 255.0);
            assert!((ground - PANE_GROUND).abs() < 0.6, "{mean}: {ground}");
        }
        for mean in [14.0, 16.5, 23.0] {
            let PaneLevel::Gain(gain) = pane_level(mean) else { panic!("{mean}: a lift") };
            assert!((mean * (1.0 + gain) - PANE_GROUND).abs() < 0.01, "{mean}: {gain}");
        }
        assert_eq!(pane_level(2.0), PaneLevel::Gain(PANE_MAX_GAIN), "a near-black frost: at most twice its light");
        assert_eq!(pane_level(PANE_GROUND), PaneLevel::Gain(0.0), "at the ground: as it is");
    }

    /// The frost's ground as drawn: at the photograph's tint it is laid over
    /// the panel's shadow over the photograph, so the shadow darkens what
    /// shows through it. Opaque, it is the frost; at the default 30 % under
    /// Strong's shadow, about 0.37 of it, as measured on the screen.
    #[test]
    fn the_frosts_ground_counts_what_shows_through_it() {
        assert!((frost_ground(64.0, 1.0, 0.647) - 64.0).abs() < 0.01);
        assert!((frost_ground(64.0, 0.3, 0.0) - 64.0 * (0.3 + 0.7 * 0.3)).abs() < 0.01, "no shadow: the photograph shows");
        let strong = frost_ground(64.0, 0.3, 165.0 / 255.0);
        assert!((strong / 64.0 - 0.374).abs() < 0.002, "{strong}");
        assert!(frost_ground(64.0, 0.3, 1.0) < strong, "a darker shadow, a darker ground");
    }

    /// On the task pane (§14.12) a row is as tall as on a tile of its own,
    /// hovered or not, and has no fill and no edge of its own: the pane is
    /// its ground.
    #[test]
    fn a_task_row_on_the_pane_is_the_size_of_a_tile_row_and_has_no_ground() {
        let ctx = egui::Context::default();
        super::super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
        let row_black = Color32::from_black_alpha(70);
        let mut heights = Vec::new();
        for ground in [RowGround::Tile, RowGround::Pane { first: false }] {
            for pointer in [pos2(40.0, 12.0), pos2(1200.0, 900.0)] {
                let (mut height, mut black) = (0.0, false);
                for _ in 0..3 {
                    let mut input = screen();
                    input.events.push(egui::Event::PointerMoved(pointer));
                    let out = ctx.run_ui(input, |ui| {
                        let top = ui.cursor().top();
                        let _ = compact_task_row(ui, "Polish the pretend trophy", Color32::RED, Some(("~30m".into(), Color32::WHITE)), &|_, _| {}, ground);
                        height = ui.cursor().top() - top;
                    });
                    black = out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == row_black));
                }
                assert_eq!(black, ground == RowGround::Tile, "{ground:?}: a fill of its own only on a tile");
                heights.push(height);
            }
        }
        assert!(heights.windows(2).all(|w| w[0] == w[1]), "{heights:?}");
    }

    /// The owner: "a clock that is synced up to the minute". Asleep, the app
    /// draws one frame at the start of each minute: the next one after now,
    /// across the hour and midnight.
    #[test]
    fn the_clock_is_drawn_at_the_start_of_every_minute() {
        use chrono::TimeZone;
        let at = |d: u32, h: u32, m: u32, s: u32| Local.with_ymd_and_hms(2026, 12, d, h, m, s).single().unwrap();
        assert_eq!(next_minute(at(16, 9, 30, 42) + chrono::Duration::milliseconds(500)), at(16, 9, 31, 0));
        assert_eq!(next_minute(at(16, 9, 31, 0)), at(16, 9, 32, 0), "on the minute: the next one");
        assert_eq!(next_minute(at(16, 9, 59, 59)), at(16, 10, 0, 0));
        assert_eq!(next_minute(at(16, 23, 59, 30)), at(17, 0, 0, 0), "midnight");
        // The date in "Next up", the clock to the minute at the top.
        assert_eq!(next_up_date(at(16, 9, 31, 0)), "WED 16 DEC");
        assert_eq!(super::super::top_clock_texts(at(16, 9, 31, 0)), ("WED 16 DEC".to_string(), "09:31".to_string()));
    }

    /// The owner: with the pointer on a row's ✓ or ✕ the buttons "start
    /// phasing in and out of existence at high speed" and could not be
    /// clicked. The pointer on ✓, a press and a release complete the task.
    #[test]
    fn a_task_rows_button_stays_under_the_pointer_and_takes_the_click() {
        let ctx = egui::Context::default();
        super::super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
        let row = |input: egui::RawInput| {
            let mut out = (None, Rect::NOTHING);
            let _ = ctx.run_ui(input, |ui| {
                let top = ui.cursor().min;
                let action = compact_task_row(ui, "polish the trophy", Color32::RED, Some(("~30m".into(), Color32::WHITE)), &|_, _| {}, RowGround::Tile);
                out = (action, Rect::from_min_max(top, pos2(top.x + COMPACT_TASKS_WIDTH - 8.0, ui.cursor().top())));
            });
            out
        };
        let (_, rect) = row(screen());
        let tick = pos2(rect.right() - 60.0 + 13.0, rect.top() + 18.0);
        let mut actions = Vec::new();
        for event in [
            Some(egui::Event::PointerMoved(tick)),
            None,
            None,
            None,
            Some(egui::Event::PointerButton { pos: tick, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }),
            Some(egui::Event::PointerButton { pos: tick, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }),
            None,
        ] {
            let mut input = screen();
            input.events.extend(event);
            actions.push(row(input).0);
        }
        assert!(actions.contains(&Some(RowAction::Complete)), "the click on ✓ was lost: {actions:?}");
    }

    /// The owner: the day popup goes "immediately after no longer hovering on
    /// a day". It stays only while the pointer crosses a gap between two days.
    #[test]
    fn the_day_list_follows_the_pointer_at_once() {
        let wed = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let fri = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let days = Some(Rect::from_min_max(pos2(300.0, 60.0), pos2(1440.0, 1060.0)));
        assert_eq!(shown_day(Some(fri), Some(wed), Some(pos2(900.0, 400.0)), days), Some(fri), "the day under the pointer");
        assert_eq!(shown_day(None, Some(fri), Some(pos2(905.0, 400.0)), days), Some(fri), "a gap between two days");
        assert_eq!(shown_day(None, Some(fri), Some(pos2(1600.0, 400.0)), days), None, "off the days: gone at once");
        assert_eq!(shown_day(None, Some(fri), None, days), None, "the pointer left the window");
        assert_eq!(shown_day(None, None, Some(pos2(905.0, 400.0)), days), None);
    }
}

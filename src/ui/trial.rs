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
/// "Next up" in A.
const NEXT_UP_HEIGHT: f32 = 222.0;
/// The note's card at most: A, B.
const NOTES_HEIGHT_A: f32 = 220.0;
const NOTES_HEIGHT_B: f32 = 160.0;
/// The note's text: Fixedsys's own 16 px grid (today's is 17).
const TRIAL_NOTES_TEXT: f32 = 16.0;
/// What the end of a hovered task row gives its two buttons.
const ROW_BUTTONS_WIDTH: f32 = 64.0;

/// The day list's inside: padding, the time column, the line, the names.
const PAD: f32 = 14.0;
const TIME_X: f32 = 14.0;
const LINE_X: f32 = 92.0;
const NAME_X: f32 = 106.0;
const ROW_GAP: f32 = 10.0;
/// The list's ground over the photograph, and its edge.
const PANEL_FILL: Color32 = Color32::from_rgba_premultiplied(12, 13, 15, 252);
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
) -> Option<RowAction> {
    // Painted at a width of its own rather than laid out: a label in this row
    // takes the row's whole width and does not wrap, and the column grew to
    // the longest name.
    let width = COMPACT_TASKS_WIDTH - 8.0;
    let name_width = width - 18.0 - 40.0;
    let name = ui.painter().layout_job(job(name, reading(15.0), Color32::from_white_alpha(220), name_width, 2, 0.0));
    let height = name.size().y.max(18.0) + 12.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    under(painter, rect);
    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(70));
    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_white_alpha(40)), StrokeKind::Inside);
    painter.rect_filled(
        Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 6.0), vec2(3.0, rect.height() - 12.0)),
        CornerRadius::same(2),
        bar,
    );
    let hovered = response.hovered();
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
        ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, chip, space(12.0), color);
    }
    action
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
        let now = self.date;
        let palette = self.active_colorscheme;
        let mut complete = None;
        let mut delete = None;
        egui::ScrollArea::vertical()
            .id_salt("compact_tasks")
            .scroll_source(egui::scroll_area::ScrollSource::ALL)
            .wheel_scroll_multiplier(vec2(1.0, 1.5))
            .show(ui, |ui| {
                ui.set_width(COMPACT_TASKS_WIDTH);
                // The column is placed in the main screen's row: without this
                // its rows were laid out side by side across the top.
                ui.vertical(|ui| {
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
                let under = |painter: &egui::Painter, rect: Rect| self.under_panel(painter, rect, 8);
                for task in &self.list_tasks {
                    let chip = task_chip(task, now).map(|chip| {
                        let color = if chip == "overdue" { CORAL } else { Color32::from_white_alpha(150) };
                        (chip, color)
                    });
                    let bar = hue(palette[task.calendar_item_color().min(5)], 235);
                    match compact_task_row(ui, &task.name, bar, chip, &under) {
                        Some(RowAction::Complete) => complete = Some(task.id),
                        Some(RowAction::Delete) => delete = Some(task.id),
                        None => {}
                    }
                    ui.add_space(1.0);
                }
                });
            });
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
    fn held_day(&mut self, ctx: &Context) -> Option<NaiveDate> {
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

    /// Concept A's right column: two days of weather, with the whole hovered
    /// day laid over them in the same place for every day; "Next up"; the note.
    pub(super) fn show_right_column_a(&mut self, ui: &mut Ui) {
        let held = self.held_day(&ui.ctx().clone());
        ui.vertical(|ui| {
            ui.set_width(TRIAL_COLUMN_WIDTH);
            let weather = self.show_two_days_of_weather(ui);
            if let Some(day) = held {
                let painter = ui.painter_at(weather.expand(24.0));
                self.under_panel(&painter, weather, 15);
                painter.rect_filled(weather, CornerRadius::same(15), PANEL_FILL);
                painter.rect_stroke(weather, CornerRadius::same(15), Stroke::new(0.8, Color32::from_white_alpha(150)), StrokeKind::Inside);
                self.paint_day_list(&painter, weather, day, false);
            }
            ui.add_space(12.0);
            self.show_next_up(ui);
            self.show_notepad(ui, TRIAL_COLUMN_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0, NOTES_HEIGHT_A, TRIAL_NOTES_TEXT);
        });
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
            painter.rect_filled(rect, CornerRadius::same(15), Color32::from_black_alpha(110));
            painter.rect_stroke(rect, CornerRadius::same(15), Stroke::new(0.5, Color32::from_white_alpha(150)), StrokeKind::Inside);
            let today = self.date.date_naive();
            match held {
                Some(day) => self.paint_day_list(&painter, rect, day, false),
                None => self.paint_day_list(&painter, rect, today, true),
            }
            self.show_notepad(ui, TRIAL_COLUMN_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0, NOTES_HEIGHT_B, TRIAL_NOTES_TEXT);
        });
    }

    /// Two days of weather, today's and tomorrow's, the same in A and B: the
    /// owner found B's rolling next 24 hours "kind of bad and weird". Returns
    /// the area they take, at least 560 px high.
    fn show_two_days_of_weather(&self, ui: &mut Ui) -> Rect {
        let top = ui.cursor().min;
        if self.weather_is_broken_flag {
            ui.add_space(WEATHER_DAY_GAP);
            weather_label_over(ui, "WEATHER IS BROKEN", TRIAL_COLUMN_WIDTH);
        } else {
            for (n, label) in [&self.next_three_weekdays.0, &self.next_three_weekdays.1].into_iter().enumerate() {
                if n > 0 {
                    ui.add_space(WEATHER_DAY_GAP);
                }
                weather_label_over(ui, label, TRIAL_COLUMN_WIDTH);
                ui.add_space(WEATHER_LABEL_GAP);
                if let Some(day) = self.weather_data_cache.get(n) {
                    self.display_stuff(day, ui, format!("trial_weather_{n}"), n == 0, TRIAL_WEATHER_CELL);
                }
            }
        }
        Rect::from_min_max(top, pos2(top.x + TRIAL_COLUMN_WIDTH, ui.cursor().min.y.max(top.y + 560.0)))
    }

    /// A's "Next up": what now is spent on, or how long it is free and what
    /// comes then, and the next three things.
    fn show_next_up(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(TRIAL_COLUMN_WIDTH, NEXT_UP_HEIGHT), egui::Sense::hover());
        let painter = ui.painter_at(rect.expand(24.0));
        self.under_panel(&painter, rect, 15);
        painter.rect_stroke(rect, CornerRadius::same(15), Stroke::new(0.5, Color32::from_white_alpha(150)), StrokeKind::Inside);
        let now = self.date;
        let days = self.days_from(now.date_naive(), 7);
        let mut y = rect.top() + 12.0;
        painter.text(pos2(rect.left() + PAD, y), Align2::LEFT_TOP, "NEXT UP", space(11.0), Color32::from_white_alpha(120));
        painter.text(
            pos2(rect.right() - PAD, y),
            Align2::RIGHT_TOP,
            now.format("%a %-d %b · %H:%M").to_string().to_uppercase(),
            space(11.0),
            AMBER,
        );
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
                let color = row_hue(&self.active_colorscheme, row, 235);
                painter.text(pos2(rect.left() + PAD, y), Align2::LEFT_TOP, planner::format_minutes(row.start), space(15.0), Color32::from_white_alpha(220));
                paint_station(&painter, pos2(rect.left() + 78.0, y + 9.0), row.kind, color);
                // Which day, when it is not today's.
                let on = day_words(start, now);
                let room = if day.date == now.date_naive() { 0.0 } else { 74.0 };
                if room > 0.0 {
                    painter.text(pos2(rect.right() - PAD, y + 2.0), Align2::RIGHT_TOP, on, space(11.0), Color32::from_white_alpha(130));
                }
                let name = painter.layout_job(job(&row.name, reading(15.0), Color32::from_white_alpha(230), rect.width() - 104.0 - room, 1, 0.0));
                painter.galley(pos2(rect.left() + 92.0, y), name, Color32::WHITE);
                y += 27.0;
                shown += 1;
            }
        }
    }

    /// "Free for 12 h 20 min" over "then ◇ stand-up at 10:00 tomorrow", or
    /// what now is spent on; where the next line goes.
    fn paint_headline(&self, painter: &egui::Painter, rect: Rect, y: f32, days: &[Day], now: DateTime<Local>) -> f32 {
        let (title, under) = match daydock::next(days, now) {
            Next::Busy { name, until } => (format!("Now: {name}"), format!("until {}", until.format("%H:%M"))),
            Next::Free { minutes, name, at } => {
                (format!("Free for {}", span_words(minutes)), format!("then {name} at {} {}", at.format("%H:%M"), day_words(at, now)))
            }
            Next::Clear => ("Nothing planned".to_string(), "in the days ahead".to_string()),
        };
        painter.circle_stroke(pos2(rect.left() + PAD + 6.0, y + 14.0), 5.5, Stroke::new(2.0, AMBER));
        let title = painter.layout_job(job(&title, reading(21.0), Color32::from_white_alpha(240), rect.width() - 2.0 * PAD - 22.0, 1, 0.0));
        let height = title.size().y;
        painter.galley(pos2(rect.left() + PAD + 22.0, y), title, Color32::WHITE);
        let under = painter.layout_job(job(&under, space(12.0), Color32::from_white_alpha(170), rect.width() - 2.0 * PAD - 22.0, 2, 0.0));
        let under_height = under.size().y;
        painter.galley(pos2(rect.left() + PAD + 22.0, y + height + 2.0), under, Color32::WHITE);
        y + height + under_height + 8.0
    }

    /// The day list in `rect`: `first`'s heading and all of it, then the days
    /// after it, to the last whole row that fits. `from_now` (B at rest):
    /// today's headline instead of its summary, and what is over folded into
    /// one line above a now-line.
    fn paint_day_list(&self, painter: &egui::Painter, rect: Rect, first: NaiveDate, from_now: bool) {
        let now = self.date;
        let today = now.date_naive();
        let palette = &self.active_colorscheme;
        let days = self.days_from(first, 8);
        let left = rect.left();
        let width = rect.width();
        let bottom = rect.bottom() - 10.0;
        let mut y = rect.top() + 12.0;

        // The heading: the day's number large, its name and month beside it.
        let number = painter.layout_no_wrap(first.format("%-d").to_string(), anton(56.0), Color32::from_white_alpha(245));
        let number_width = number.size().x;
        painter.galley(pos2(left + PAD, y - 4.0), number, Color32::WHITE);
        painter.text(pos2(left + PAD + number_width + 12.0, y + 8.0), Align2::LEFT_TOP, first.format("%A").to_string(), reading(25.0), Color32::from_white_alpha(235));
        painter.text(pos2(left + PAD + number_width + 13.0, y + 40.0), Align2::LEFT_TOP, first.format("%B %Y").to_string(), space(12.0), Color32::from_white_alpha(160));
        let tag = day_tag(first, today);
        let tag_galley = painter.layout_no_wrap(tag.clone(), space(11.0), if first == today { Color32::from_rgb(20, 20, 20) } else { Color32::from_white_alpha(170) });
        let tag_rect = Rect::from_min_size(pos2(rect.right() - PAD - tag_galley.size().x - 14.0, y + 6.0), tag_galley.size() + vec2(14.0, 6.0));
        if first == today {
            painter.rect_filled(tag_rect, CornerRadius::same(5), AMBER);
        } else {
            painter.rect_stroke(tag_rect, CornerRadius::same(5), Stroke::new(0.8, Color32::from_white_alpha(120)), StrokeKind::Inside);
        }
        painter.galley(tag_rect.min + vec2(7.0, 3.0), tag_galley, Color32::WHITE);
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
            painter.text(pos2(left + PAD, y), Align2::LEFT_TOP, parts.join(" · "), space(13.0), Color32::from_white_alpha(185));
            y += 24.0;
        }
        painter.hline(left + PAD..=rect.right() - PAD, y, Stroke::new(0.6, Color32::from_white_alpha(70)));
        y += 12.0;

        for (n, day) in days.iter().enumerate() {
            if n > 0 {
                // The next day's heading, in the phone's manner.
                if y + 52.0 > bottom {
                    return;
                }
                y += 6.0;
                let heading = day.date.format("%A, %-d %b").to_string().to_uppercase();
                let galley = painter.layout_job(job(&heading, space(12.0), Color32::from_white_alpha(150), width - 2.0 * PAD - 30.0, 1, 1.5));
                painter.galley(pos2(left + NAME_X - 22.0, y), galley, Color32::WHITE);
                let count = day.rows.len() + day.all_day.len();
                painter.text(
                    pos2(rect.right() - PAD, y),
                    Align2::RIGHT_TOP,
                    if count == 0 { "free".to_string() } else { count.to_string() },
                    space(12.0),
                    Color32::from_white_alpha(130),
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
                painter.galley(chip.min + vec2(6.0, 3.0), galley, Color32::WHITE);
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
                    painter.text(
                        pos2(left + NAME_X - 22.0, y),
                        Align2::LEFT_TOP,
                        format!("▲ EARLIER TODAY · {} ({})", over.len(), times.join(", ")),
                        space(11.0),
                        Color32::from_white_alpha(120),
                    );
                    y += 22.0;
                }
                painter.text(pos2(left + TIME_X, y), Align2::LEFT_TOP, now.format("%H:%M").to_string(), space(14.0), CORAL);
                painter.circle_filled(pos2(left + LINE_X, y + 8.0), 4.5, CORAL);
                painter.hline(left + LINE_X..=rect.right() - PAD, y + 8.0, Stroke::new(1.2, CORAL));
                y += 26.0;
                rows = ahead;
            }

            for row in rows {
                let color = row_hue(palette, row, 235);
                let name = painter.layout_job(job(&row.name, reading(16.0), Color32::from_white_alpha(235), rect.right() - PAD - (left + NAME_X), 2, 0.0));
                let detail = (!row.detail.is_empty()).then(|| {
                    painter.layout_job(job(&row.detail.to_uppercase(), space(11.0), row_hue(palette, row, 210), rect.right() - PAD - (left + NAME_X), 1, 1.0))
                });
                let height = name.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 2.0);
                let height = height.max(if row.end.is_some() { 34.0 } else { 20.0 });
                if y + height > bottom {
                    return;
                }
                // The time column: the start over the end, or "until" and the end.
                let (big, small) = if row.continued {
                    ("until".to_string(), row.end.map(planner::format_minutes))
                } else {
                    (planner::format_minutes(row.start), row.end.map(planner::format_minutes))
                };
                painter.text(pos2(left + TIME_X, y), Align2::LEFT_TOP, big, space(17.0), Color32::from_white_alpha(230));
                if let Some(small) = small {
                    painter.text(pos2(left + TIME_X + 8.0, y + 21.0), Align2::LEFT_TOP, small, space(12.0), Color32::from_white_alpha(125));
                }
                // The line, and this thing's station on it.
                painter.vline(left + LINE_X, y - ROW_GAP + 2.0..=y + height + 2.0, Stroke::new(2.0, Color32::from_white_alpha(45)));
                paint_station(painter, pos2(left + LINE_X, y + 10.0), row.kind, color);
                let name_height = name.size().y;
                painter.galley(pos2(left + NAME_X, y), name, Color32::WHITE);
                if let Some(detail) = detail {
                    painter.galley(pos2(left + NAME_X, y + name_height + 2.0), detail, Color32::WHITE);
                }
                y += height + ROW_GAP;
            }

            // The routines, on one dim line, for the day the list is about.
            if n == 0 && !day.routines.is_empty() && y + 18.0 <= bottom {
                let text = day
                    .routines
                    .iter()
                    .map(|routine| format!("{} {}", routine.name, planner::format_span(routine.start, routine.minutes)))
                    .collect::<Vec<_>>()
                    .join(" · ");
                let galley = painter.layout_job(job(&format!("↻ {text}"), space(11.0), Color32::from_white_alpha(115), rect.right() - PAD - (left + NAME_X), 1, 0.0));
                painter.galley(pos2(left + NAME_X, y), galley, Color32::WHITE);
                y += 24.0;
            }
            if n == 0 && day.is_empty() && !from_now {
                painter.text(pos2(left + NAME_X, y), Align2::LEFT_TOP, "Nothing planned", reading(16.0), Color32::from_white_alpha(150));
                y += 30.0;
            }
        }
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
                    let _ = compact_task_row(ui, &name, Color32::RED, Some(("~30m".into(), Color32::WHITE)), &|_, _| {});
                    height = ui.cursor().top() - top;
                });
            }
            heights.push(height);
        }
        assert_eq!(heights[0], heights[1], "hovered {} high, not hovered {} ({name:?})", heights[0], heights[1]);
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

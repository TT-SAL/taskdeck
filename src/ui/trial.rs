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
/// How long a hovered day stays after the pointer leaves the cells: A across
/// the gaps between cells only, B before it goes back to today.
const HOLD_A: f64 = 0.3;
const HOLD_B: f64 = 1.5;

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
                for task in &self.list_tasks {
                    // Painted at a width of its own rather than laid out: a
                    // label in this row takes the row's whole width and does
                    // not wrap, and the column grew to the longest name.
                    let width = COMPACT_TASKS_WIDTH - 8.0;
                    let hovered_before = ui.rect_contains_pointer(Rect::from_min_size(ui.cursor().min, vec2(width, 30.0)));
                    let name_width = width - 18.0 - if hovered_before { 68.0 } else { 40.0 };
                    let name = ui
                        .painter()
                        .layout_job(job(&task.name, reading(15.0), Color32::from_white_alpha(220), name_width, 2, 0.0));
                    let height = name.size().y.max(18.0) + 12.0;
                    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
                    let painter = ui.painter();
                    self.under_panel(painter, rect, 8);
                    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(70));
                    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_white_alpha(40)), StrokeKind::Inside);
                    painter.rect_filled(
                        Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 6.0), vec2(3.0, rect.height() - 12.0)),
                        CornerRadius::same(2),
                        hue(palette[task.calendar_item_color().min(5)], 235),
                    );
                    painter.galley(pos2(rect.left() + 14.0, rect.top() + 6.0), name, Color32::WHITE);
                    if response.hovered() {
                        let size = Vec2::new(26.0, 26.0);
                        let tick = Rect::from_min_size(pos2(rect.right() - 60.0, rect.center().y - 13.0), size);
                        let cross = Rect::from_min_size(pos2(rect.right() - 30.0, rect.center().y - 13.0), size);
                        if ui.put(tick, Button::new("✓").corner_radius(CornerRadius::same(7))).clicked() {
                            complete = Some(task.id);
                        }
                        if ui.put(cross, Button::new("x").corner_radius(CornerRadius::same(7))).clicked() {
                            delete = Some(task.id);
                        }
                    } else if let Some(chip) = task_chip(task, now) {
                        let color = if chip == "overdue" { CORAL } else { Color32::from_white_alpha(150) };
                        ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, chip, space(12.0), color);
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

    /// The day under the pointer, or the last one for `hold` seconds after it
    /// left the cells (crossing the gaps between them), else `None`.
    fn held_day(&mut self, ctx: &Context, hold: f64) -> Option<NaiveDate> {
        let now = ctx.input(|i| i.time);
        if let Some(day) = self.hovered_day {
            self.dock_day = Some((day, now));
            return Some(day);
        }
        match self.dock_day {
            Some((day, at)) if now - at < hold => {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((hold - (now - at)).max(0.01)));
                Some(day)
            }
            _ => {
                self.dock_day = None;
                None
            }
        }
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
        let held = self.held_day(&ui.ctx().clone(), HOLD_A);
        ui.vertical(|ui| {
            ui.set_width(TRIAL_COLUMN_WIDTH);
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
            let weather = Rect::from_min_max(top, pos2(top.x + TRIAL_COLUMN_WIDTH, ui.cursor().min.y.max(top.y + 560.0)));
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
        let held = self.held_day(&ui.ctx().clone(), HOLD_B);
        ui.vertical(|ui| {
            ui.set_width(TRIAL_COLUMN_WIDTH);
            self.show_next_24_hours(ui);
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

    /// Twelve two-hour slots from now, the one the clock is in first: the
    /// slot at midnight names its day.
    fn show_next_24_hours(&self, ui: &mut Ui) {
        if self.weather_is_broken_flag {
            ui.add_space(WEATHER_DAY_GAP);
            weather_label_over(ui, "WEATHER IS BROKEN", TRIAL_COLUMN_WIDTH);
            return;
        }
        weather_label_over(ui, "Next 24 hours", TRIAL_COLUMN_WIDTH);
        ui.add_space(WEATHER_LABEL_GAP);
        let slot = (self.date.hour() / 2) as usize;
        let slots: Vec<&(String, f64, i32, bool)> = self.weather_data_cache.iter().take(2).flatten().skip(slot).take(12).collect();
        let tomorrow = (self.date + chrono::Duration::days(1)).format("%a").to_string();
        egui::Grid::new("trial_weather_24h")
            .spacing(Vec2::new(WEATHER_CELL_GAP, WEATHER_CELL_GAP))
            .min_col_width(TRIAL_WEATHER_CELL.x)
            .max_col_width(TRIAL_WEATHER_CELL.x)
            .show(ui, |ui| {
                for (i, (time, temp, wmo_code, is_day)) in slots.iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(TRIAL_WEATHER_CELL, egui::Sense::hover());
                    let label = if i > 0 && time.starts_with("00") { tomorrow.as_str() } else { time.as_str() };
                    paint_weather_tile(ui, rect, label, *temp, *wmo_code, *is_day, i == 0);
                    if (i + 1) % 4 == 0 {
                        ui.end_row();
                    }
                }
            });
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

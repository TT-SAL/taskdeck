//! CONSOLE's pages, painted (DOCUMENTATION.md §14.19): the settings and the
//! archive, each a panel over the darkened board. What they say is
//! `console::page`'s; where everything stands is worked out here, from the
//! handover's measures, because it depends on how wide the words are.

use egui::{Color32, Stroke};

use super::board::{PAPER, key_cap, severity};
use super::side::{HEADINGS, Hint};
use super::soft::Halo;
use super::{AMBER, DIM, FAINT, LEGEND, LEGEND_LARGE, MONO, MONO_SEMI, Pen, SIZE, TEXT, Type, ink, set, strong, ticks, words};
use crate::console::page::{ArchiveRow, CHOICES, Control, List, Piece, Row, Section, Setting};
use crate::plan::Settings;

/// The panel's title strip, and what is left free around its contents.
const STRIP: f32 = 26.0;
const TOP: f32 = 18.0;
const SIDE: f32 = 28.0;
/// The settings' panel, and how wide each of its two columns is.
const SETTINGS: [f32; 3] = [170.0, 38.0, 1580.0];
const COLUMN: f32 = 734.0;
const APART: f32 = 56.0;
/// The archive's.
const ARCHIVE: [f32; 3] = [470.0, 82.0, 980.0];
/// No panel reaches further down than this.
const LOWEST: f32 = 1046.0;

const BODY: Type = words(13.0);
const VALUE: Type = set(MONO, 12.0).spaced(-0.12);
/// A box, a button, and how tall a line of words is.
const BOX: f32 = 24.0;
const LINE: f32 = 19.0;
/// Between two sections, and between the parts of one.
const SECTION: f32 = 22.0;
const PART: f32 = 8.0;

/// A panel that was painted: where its controls are, in the order in which Tab
/// goes through them; where its contents show, and how much of them does not;
/// and where the keys on its strip are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub controls: Vec<(Control, [f32; 4])>,
    pub body: [f32; 4],
    pub beyond: f32,
    pub hints: Vec<(&'static str, [f32; 4])>,
}

/// What was said of the last change, and whether it can be taken back.
pub type Said<'a> = Option<(&'a str, bool)>;

/// The panel itself, its strip and what stands on that. Returns
/// where the keys are.
fn panel(pen: &Pen, [x, y, w, h]: [f32; 4], title: &str, keys: &[Hint], said: Said) -> Vec<(&'static str, [f32; 4])> {
    pen.fill(0.0, 0.0, SIZE.x, SIZE.y, ink(3, 5, 8, 0.66));
    pen.fill(x, y, w, h, ink(14, 17, 21, 0.985));
    pen.metal([x, y, w, STRIP]);
    pen.fill(x, y, w, 1.0, ink(255, 255, 255, 0.12));
    pen.fill(x, y + STRIP - 2.0, w, 1.0, ink(0, 0, 0, 0.5));
    super::lamp(pen, x + 18.0, y + 10.5, true);
    let mut end = pen.legend(x + 40.0, y + 17.0, &title.to_uppercase(), LEGEND_LARGE, true);
    pen.soften();
    // From the right end, as wide as they are.
    let wide = |(key, does): &Hint| pen.width(key, set(MONO_SEMI, 10.0)) + 13.0 + pen.width(does, words(11.0)) + 10.0;
    let from = x + w - 39.0 + 10.0 - keys.iter().map(wide).sum::<f32>();
    if let Some((text, undo)) = said {
        let after = if undo { " · u takes it back" } else { "" };
        end = pen.cut(end + 14.0, y + 17.0, from - 12.0 - end - 14.0 - pen.width(after, words(12.0)), text, words(12.0), AMBER, None);
        end = pen.text(end, y + 17.0, after, words(12.0), FAINT);
    }
    ticks(pen, y + 10.0, end + 10.0, from - 40.0);
    let mut at = from;
    let mut places = Vec::new();
    for hint in keys {
        let caps = key_cap(pen, at, y + 7.0, 14.0, 5.0, hint.0);
        pen.text(caps + 3.0, y + 17.0, hint.1, words(11.0), Color32::from_rgb(238, 244, 250));
        places.push((hint.0, [at, y + 3.0, wide(hint) - 10.0, 20.0]));
        at += wide(hint);
    }
    places
}

/// A box that shows a value and opens a list; `on` while the keys act on it.
fn pick(pen: &Pen, [x, y, w, h]: [f32; 4], value: &str, on: bool) {
    pen.fill(x, y, w, h, Color32::from_rgb(9, 12, 16));
    pen.gradient(x + 1.0, y + 1.0, w - 2.0, 4.0, ink(0, 0, 0, 0.5), Color32::TRANSPARENT);
    pen.inner_line(x, y, w, h, 1.0, if on { AMBER } else { ink(205, 216, 228, 0.3) });
    if on {
        pen.ring(x, y, w, h, 1.0, AMBER);
    }
    pen.text(x + 10.0, y + 16.0, value, VALUE, Color32::from_rgb(238, 244, 250));
    let (left, top) = (x + w - 18.0, y + 9.0);
    let points = [(1.0, 1.0), (4.5, 4.5), (8.0, 1.0)].map(|(dx, dy)| pen.rect(left + dx, top + dy, 0.0, 0.0).min);
    pen.painter.add(egui::Shape::line(points.to_vec(), Stroke::new(1.4, Color32::from_rgb(185, 196, 207))));
}

/// How wide a box is for the longest of what it can show.
fn pick_width(setting: Setting, of: &Settings) -> f32 {
    let longest = setting.choices(of).iter().map(|(_, words)| words.chars().count()).max().unwrap_or(0);
    7.0 * longest as f32 + 36.0
}

fn button(pen: &Pen, [x, y, w, h]: [f32; 4], text: &str, over: bool, on: bool) {
    let rgb = Color32::from_rgb;
    pen.ring(x, y, w, h, 1.0, if on { AMBER } else { ink(205, 216, 228, 0.14) });
    let (top, bottom) = if over { (rgb(80, 85, 91), rgb(57, 61, 66)) } else { (rgb(67, 71, 76), rgb(47, 50, 54)) };
    pen.gradient(x, y, w, h, top, bottom);
    pen.inner_line(x, y, w, h, 1.0, if on { AMBER } else { rgb(11, 13, 15) });
    pen.fill(x + 1.0, y + 1.0, w - 2.0, 1.0, ink(255, 255, 255, 0.16));
    pen.text(x + 13.0, y + 16.5, text, strong(12.0), rgb(230, 236, 242));
}

/// How the settings' page is shown: what holds, the calendars' colours, which
/// control the keys act on, where the pointer is, and how far it is scrolled.
pub struct Shown<'a> {
    pub settings: &'a Settings,
    pub colours: &'a [Color32],
    pub at: Option<usize>,
    pub pointer: Option<(f32, f32)>,
    pub scroll: f32,
    pub said: Said<'a>,
}

/// Lays a column's sections under each other, and paints them if `pen` is to.
struct Flow<'a> {
    pen: &'a Pen,
    paints: bool,
    shown: &'a Shown<'a>,
    x: f32,
    y: f32,
    controls: Vec<(Control, [f32; 4])>,
    /// How many controls came before this column.
    before: usize,
}

impl Flow<'_> {
    fn words(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32) -> f32 {
        if self.paints { self.pen.glass(x, baseline, text, set, colour, Halo::Screen) } else { x + self.pen.width(text, set) }
    }

    /// Notes where a control is, and whether the keys act on it and the pointer
    /// is on it.
    fn control(&mut self, control: Control, at: [f32; 4]) -> (bool, bool) {
        let on = self.shown.at == Some(self.before + self.controls.len());
        self.controls.push((control, at));
        (on, self.shown.pointer.is_some_and(|(x, y)| (at[0]..at[0] + at[2]).contains(&x) && (at[1]..at[1] + at[3]).contains(&y)))
    }

    fn box_of(&mut self, setting: Setting, x: f32, y: f32) -> f32 {
        let wide = pick_width(setting, self.shown.settings);
        let at = [x, y, wide, BOX];
        let (on, _) = self.control(Control::Pick(setting), at);
        if self.paints {
            pick(self.pen, at, &setting.words(setting.value(self.shown.settings)), on);
        }
        x + wide
    }

    /// Words and controls after one another, the controls between `y` and
    /// `y` + 24. Returns where they end.
    fn pieces(&mut self, x: f32, y: f32, pieces: &[Piece]) -> f32 {
        let mut x = x;
        for (n, piece) in pieces.iter().enumerate() {
            x = match piece {
                Piece::Words(text) => self.words(x, y + 16.0, text, BODY, TEXT),
                Piece::Strong(text) => self.words(x, y + 16.0, text, strong(13.0), TEXT),
                Piece::Pick(setting) => self.box_of(*setting, x, y),
                Piece::Push(does, text) => {
                    let from = if n > 0 && matches!(pieces[n - 1], Piece::Push(..)) { x + 3.0 } else { x };
                    let at = [from, y, self.pen.width(text, strong(12.0)) + 26.0, BOX];
                    let (on, over) = self.control(Control::Push(*does), at);
                    if self.paints {
                        button(self.pen, at, text, over, on);
                    }
                    from + at[2]
                }
            };
        }
        x
    }

    /// Text that goes on in the next line where the column ends.
    fn about(&mut self, parts: &[(bool, String)], colour: Color32, wide: f32) {
        let (mut x, mut baseline) = (0.0, self.y + 14.0);
        for (bold, text) in parts {
            let set = if *bold { strong(13.0) } else { BODY };
            // What stands on this line, word by word, each with the space
            // before it.
            let (mut from, mut run) = (x, String::new());
            let mut rest = text.as_str();
            while !rest.is_empty() {
                let gap = rest.len() - rest.trim_start().len();
                let end = rest[gap..].find(' ').map_or(rest.len(), |at| gap + at);
                let mut word = &rest[..end];
                rest = &rest[end..];
                if x > 0.0 && x + self.pen.width(word.trim_end(), set) > wide {
                    self.words(self.x + from, baseline, &run, set, colour);
                    run.clear();
                    (x, from, baseline) = (0.0, 0.0, baseline + LINE);
                    word = word.trim_start();
                }
                run += word;
                x += self.pen.width(word, set);
            }
            self.words(self.x + from, baseline, &run, set, colour);
        }
        self.y = baseline + 5.0;
    }

    fn section(&mut self, section: &Section) {
        self.words(self.x, self.y + 16.0, &section.title.to_uppercase(), set(LEGEND, 15.0).spaced(2.4), HEADINGS);
        self.y += 20.0 + 4.0;
        // Lines stand apart; the rows of a table do not.
        let mut below = 0.0;
        let columns: Vec<f32> = columns(self.pen, &section.rows);
        for row in &section.rows {
            let table = matches!(row, Row::Calendar { .. } | Row::Cells(_));
            self.y += below;
            below = if table { 0.0 } else { PART };
            match row {
                Row::About(parts) => self.about(parts, DIM, COLUMN),
                Row::Line(pieces) => {
                    self.pieces(self.x, self.y, pieces);
                    self.y += BOX;
                }
                Row::Week => {
                    for day in 0..7u8 {
                        let x = self.x + 94.0 * f32::from(day);
                        self.words(x, self.y + 18.0, crate::console::WEEKDAYS[usize::from(day)], BODY, DIM);
                        self.box_of(Setting::Weekday(day), x, self.y + 31.0);
                    }
                    self.y += 59.0;
                    below = 4.0;
                }
                Row::Calendar { at, letters, name } => {
                    let colour = self.shown.colours.get(*at).copied().unwrap_or(DIM);
                    self.words(self.x, self.y + 20.5, letters, set(MONO_SEMI, 10.0), colour.lerp_to_gamma(Color32::WHITE, 0.34));
                    self.words(self.x + 30.0, self.y + 20.5, name, strong(13.0), TEXT);
                    if self.paints {
                        let x = self.x + 100.0f32.max(30.0 + columns.first().copied().unwrap_or(0.0));
                        let y = self.y + 5.0;
                        self.pen.fill(x, y, 36.0, 22.0, Color32::from_rgb(9, 12, 16));
                        self.pen.inner_line(x, y, 36.0, 22.0, 1.0, ink(205, 216, 228, 0.3));
                        // Its lower and right edges catch the light.
                        self.pen.fill(x + 2.0, y + 20.0, 33.0, 1.0, ink(254, 255, 255, 0.28));
                        self.pen.fill(x + 34.0, y + 2.0, 1.0, 18.0, ink(254, 255, 255, 0.28));
                        self.pen.fill(x + 3.0, y + 3.0, 30.0, 16.0, colour);
                    }
                    self.y += 32.0;
                }
                Row::Cells(cells) => {
                    let mut x = self.x;
                    for (cell, wide) in cells.iter().zip(&columns) {
                        // Words sit half a point lower beside a button.
                        self.pieces(x, self.y + 4.0, cell);
                        x += wide;
                    }
                    self.y += 32.0;
                }
                Row::Nothing(text) => {
                    self.words(self.x, self.y + 18.0, text, BODY, DIM);
                    self.y += 27.0;
                }
            }
        }
        self.y += SECTION;
    }
}

/// How wide the columns of a section's table are: the widest cell of each, and
/// 16 to the next.
fn columns(pen: &Pen, rows: &[Row]) -> Vec<f32> {
    let mut wide: Vec<f32> = Vec::new();
    let mut take = |at: usize, w: f32| {
        wide.resize(wide.len().max(at + 1), 0.0);
        wide[at] = wide[at].max(w + 16.0);
    };
    let piece = |piece: &Piece| match piece {
        Piece::Words(text) => pen.width(text, BODY),
        Piece::Strong(text) => pen.width(text, strong(13.0)),
        Piece::Push(_, text) => pen.width(text, strong(12.0)) + 29.0,
        Piece::Pick(_) => 0.0,
    };
    for row in rows {
        match row {
            Row::Cells(cells) => cells.iter().enumerate().for_each(|(at, cell)| take(at, cell.iter().map(piece).sum())),
            Row::Calendar { name, .. } => take(0, pen.width(name, strong(13.0))),
            _ => {}
        }
    }
    wide
}

/// The page with the settings.
pub fn settings(pen: &Pen, sections: &[Vec<Section>; 2], shown: &Shown) -> Placed {
    let [x, y, w] = SETTINGS;
    let lay = |pen: &Pen, paints: bool, up: f32| {
        let (mut controls, mut lowest) = (Vec::new(), 0.0f32);
        for (n, column) in sections.iter().enumerate() {
            let left = x + SIDE + n as f32 * (COLUMN + APART);
            let mut flow = Flow { pen, paints, shown, x: left, y: y + STRIP + TOP - up, controls: Vec::new(), before: controls.len() };
            column.iter().for_each(|section| flow.section(section));
            lowest = lowest.max(flow.y - SECTION + up);
            controls.append(&mut flow.controls);
        }
        (controls, lowest)
    };
    let (_, lowest) = lay(pen, false, 0.0);
    let bottom = (lowest + TOP).min(LOWEST);
    let beyond = (lowest + TOP - bottom).max(0.0);
    let hints = panel(pen, [x, y, w, bottom - y], "Settings", &[("Esc", "back to the day")], shown.said);
    let body = [x, y + STRIP, w, bottom - y - STRIP];
    let inside = pen.within(pen.rect(body[0], body[1], body[2], body[3]));
    inside.soften();
    let (controls, _) = lay(&inside, true, shown.scroll.clamp(0.0, beyond));
    Placed { controls, body, beyond, hints }
}

/// How tall a row of a list is.
const CHOICE: f32 = 22.0;

/// Where a list hangs that a box at `of` has opened, with `count` rows: under
/// it, or over it where there is no room.
pub fn list_box([x, y, w, h]: [f32; 4], count: usize) -> [f32; 4] {
    let tall = CHOICE * count.min(CHOICES) as f32 + 6.0;
    let top = if y + h + 2.0 + tall > SIZE.y - 4.0 { (y - 2.0 - tall).max(4.0) } else { y + h + 2.0 };
    [x, top, w.max(64.0), tall]
}

/// The row of an open list at a point, counted among those that show.
pub fn list_row([x, y, w, h]: [f32; 4], (px, py): (f32, f32)) -> Option<usize> {
    let inside = (x..x + w).contains(&px) && (y + 3.0..y + h - 3.0).contains(&py);
    inside.then(|| ((py - y - 3.0) / CHOICE) as usize)
}

/// An open list, with the choice that holds in amber.
pub fn list(pen: &Pen, place: [f32; 4], choices: &[(i32, String)], open: &List, holds: i32) {
    let [x, y, w, h] = place;
    let List { marked, first, .. } = *open;
    pen.soften();
    pen.glow(x, y + 8.0, w, h, 11.0, ink(0, 0, 0, 0.6));
    pen.ring(x, y, w, h, 1.0, ink(200, 212, 224, 0.26));
    pen.fill(x, y, w, h, Color32::from_rgb(20, 24, 29));
    for (n, (value, text)) in choices.iter().enumerate().skip(first).take(CHOICES) {
        let top = y + 3.0 + CHOICE * (n - first) as f32;
        if n == marked {
            pen.fill(x + 2.0, top, w - 4.0, CHOICE, ink(184, 203, 224, 0.18));
        }
        let colour = if *value == holds { AMBER } else { Color32::from_rgb(238, 244, 250) };
        pen.text(x + 10.0, top + 15.0, text, VALUE, colour);
    }
    // How much more there is, above and below.
    let part = CHOICES as f32 / choices.len() as f32;
    if part < 1.0 {
        let (from, tall) = (y + 3.0 + (h - 6.0) * first as f32 / choices.len() as f32, (h - 6.0) * part);
        pen.fill(x + w - 3.0, from, 2.0, tall, ink(205, 216, 228, 0.45));
    }
}

/// How the archive's page is shown: which row the keys act on, whether that one
/// is asked about and what there is to say of that, and how far the rows are
/// scrolled.
pub struct ArchiveShown<'a> {
    pub title: &'a str,
    pub estimates: &'a [(bool, String)],
    pub rows: &'a [ArchiveRow],
    pub at: usize,
    pub forgets: bool,
    pub warning: &'a str,
    pub scroll: f32,
    pub said: Said<'a>,
}

/// A bar of the time spent, whose middle is what was estimated.
fn against(pen: &Pen, x: f32, y: f32, ratio: f32) {
    const WIDE: f32 = 88.0;
    let spent = WIDE * (ratio / 2.0).min(1.0);
    let ends = egui::CornerRadius { nw: 2, sw: 2, ne: if spent >= WIDE { 2 } else { 0 }, se: if spent >= WIDE { 2 } else { 0 } };
    pen.painter.rect_filled(pen.rect(x + 1.0, y + 1.0, spent, 5.0), ends, pen.tint(PAPER));
    pen.fill(x + 45.0, y + 1.0, 1.0, 5.0, AMBER);
    let line = Stroke::new(pen.rect(0.0, 0.0, 1.0, 1.0).width(), pen.tint(ink(203, 215, 223, 0.6)));
    pen.painter.rect_stroke(pen.rect(x, y, 90.0, 7.0), 3, line, egui::StrokeKind::Inside);
}

pub const ARCHIVE_ROW: f32 = 27.0;
const ARCHIVE_KEYS: [Hint; 4] = [("j k", "select"), ("r", "put it back in the list"), ("f", "forget for good"), ("a", "back to the day")];

/// The page with the archive. Its `body` is where the rows are.
pub fn archive(pen: &Pen, shown: &ArchiveShown) -> Placed {
    let [x, y, w] = ARCHIVE;
    let left = x + SIDE;
    let wide = w - 2.0 * SIDE;
    let settings = Settings::default();
    let none = Shown { settings: &settings, colours: &[], at: None, pointer: None, scroll: 0.0, said: None };
    // The heading, the sentence, and the table's own heading.
    let head = |paints: bool| {
        let mut flow = Flow { pen, paints, shown: &none, x: left, y: y + STRIP + TOP, controls: Vec::new(), before: 0 };
        flow.words(left, flow.y + 16.0, &shown.title.to_uppercase(), set(LEGEND, 15.0).spaced(2.4), HEADINGS);
        flow.y += 24.0;
        flow.about(shown.estimates, TEXT, wide);
        flow.y + PART
    };
    let table = head(false);
    let rows = table + ARCHIVE_ROW;
    let all = ARCHIVE_ROW * shown.rows.len() as f32;
    let bottom = (rows + all + SECTION + TOP).min(LOWEST);
    let body = [left, rows, wide, (bottom - rows - TOP).min(all)];
    let beyond = (all - body[3]).max(0.0);
    let hints = panel(pen, [x, y, w, bottom - y], "Archive", &ARCHIVE_KEYS, shown.said);
    head(true);

    let columns = [left + 53.5, left + 478.5, left + 584.5, left + 671.0, left + 735.5];
    for (x, name) in columns.iter().zip(["Task", "Finished", "Estimate", "Spent", "Spent against estimate"]) {
        pen.glass(*x, table + 18.0, name, BODY, DIM, Halo::Screen);
    }
    let list = &pen.within(pen.rect(body[0] - 2.0, body[1], body[2] + 4.0, body[3]));
    let scroll = shown.scroll.clamp(0.0, beyond);
    let first = (scroll / ARCHIVE_ROW) as usize;
    if shown.at < shown.rows.len() {
        let top = rows + ARCHIVE_ROW * shown.at as f32 - scroll;
        list.fill(left, top, wide, ARCHIVE_ROW, ink(255, 178, 56, 0.13));
        list.fill(left, top, 3.0, ARCHIVE_ROW, AMBER);
    }
    list.soften();
    for (n, row) in shown.rows.iter().enumerate().skip(first).take((body[3] / ARCHIVE_ROW) as usize + 2) {
        let top = rows + ARCHIVE_ROW * n as f32 - scroll;
        severity(list, left + 9.0, top + 8.0, 13.0, row.severity);
        let base = top + 18.0;
        // What stands after the name is always in full.
        let (after, ink_of) = if n == shown.at && shown.forgets {
            (" press f again to forget it for good".to_string(), Color32::from_rgb(255, 107, 127))
        } else {
            let kind = row.kind.map_or(String::new(), |kind| format!(" · {kind}"));
            (if row.dropped { format!("{kind} · dropped") } else { kind }, DIM)
        };
        let after_set = if n == shown.at && shown.forgets { strong(13.0) } else { BODY };
        let end = list.cut(columns[0], base, columns[1] - columns[0] - 16.0 - pen.width(&after, after_set), &row.name, BODY, TEXT, Some(Halo::Screen));
        list.glass(end, base, &after, after_set, ink_of, Halo::Screen);
        let cell = |x: f32, text: &str| list.glass(x, base, text, BODY, TEXT, Halo::Screen);
        cell(columns[1], &row.day);
        let length = |minutes: Option<i32>| minutes.filter(|minutes| *minutes > 0).map_or("—".to_string(), crate::console::duration);
        cell(columns[2], &length(row.estimate));
        cell(columns[3], &length(Some(row.spent)));
        if let Some(ratio) = row.ratio() {
            against(list, columns[4], top + 11.0, ratio);
            cell(columns[4] + 96.0, &format!("{:.1}×", (ratio * 10.0).round() / 10.0));
        }
    }
    if shown.rows.is_empty() {
        pen.glass(columns[0], rows + 18.0, "nothing yet", BODY, DIM, Halo::Screen);
    }
    if beyond > 0.0 {
        let part = body[3] / all;
        pen.fill(left + wide + 8.0, rows, 2.0, body[3], ink(205, 216, 228, 0.12));
        pen.fill(left + wide + 8.0, rows + scroll * part, 2.0, body[3] * part, ink(205, 216, 228, 0.5));
    }
    if shown.forgets && !shown.warning.is_empty() {
        // In the panel's foot, as small as it must be there.
        let mut lines = shown.warning.split_inclusive(". ").map(str::trim_end);
        pen.text(left, bottom - TOP - 8.0, lines.next().unwrap_or(""), words(11.0), DIM);
        pen.text(left, bottom - TOP + 7.0, &lines.collect::<Vec<_>>().join(" "), words(11.0), DIM);
    }
    Placed { controls: Vec::new(), body, beyond, hints }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::desk::Page;
    use crate::console::page::{self, Contents, Does, Open};
    use crate::initialization::{TrialFont, TrialText};
    use crate::plan::edit::Routine;
    use crate::skin::console::plates::Plates;
    use std::rc::Rc;

    /// Paints with the app's own fonts, on no window.
    fn painted<T>(paint: impl Fn(&Pen) -> T) -> T {
        let ctx = egui::Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        let (mut last, plates) = (None, Rc::new(Plates::load(&ctx)));
        // The fonts are there from the second frame on.
        for frame in 0..2 {
            let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), SIZE);
            let _ = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                if frame == 0 {
                    return;
                }
                let pen = Pen::new(ui.painter().clone(), screen, 1.0, Rc::default(), plates.clone());
                last = Some(paint(&pen));
                pen.lay_soft();
            });
        }
        last.expect("the second frame was painted")
    }

    fn routine(id: u64) -> Routine {
        Routine { id, name: format!("Routine {id}"), weekdays: 1 << (id % 7), day: 0, start: 600, end: 660 }
    }

    /// Tab goes to what is painted as it is painted, nothing lies over anything
    /// else, and all of it is inside its column; also with so many calendars
    /// and routines that the page has to be scrolled.
    #[test]
    fn the_settings_stand_where_the_keys_expect_them() {
        for (calendars, routines) in [(3, 0), (9, 2), (24, 24)] {
            let names: Vec<(usize, String, String)> = (0..calendars).map(|at| (at, format!("C{at}"), format!("Calendar {at}"))).collect();
            let sections = page::settings(1320, &names, &(0..routines).map(routine).collect::<Vec<_>>());
            let settings = Settings::default();
            let shown = Shown { settings: &settings, colours: &[], at: Some(2), pointer: None, scroll: 0.0, said: Some(("Mon is now usually an office day · g replans the board around it", true)) };
            let placed = painted(|pen| super::settings(pen, &sections, &shown));
            assert_eq!(placed.controls.iter().map(|(control, _)| *control).collect::<Vec<_>>(), page::controls(&sections));
            assert_eq!(placed.beyond > 0.0, calendars == 24);
            assert!(placed.body[1] + placed.body[3] <= LOWEST);
            for (n, (control, [x, y, w, h])) in placed.controls.iter().enumerate() {
                let left = if *x < 960.0 { 198.0 } else { 988.0 };
                assert!(*x >= left && x + w <= left + COLUMN && y + h <= placed.body[1] + placed.body[3] + placed.beyond, "{control:?} at {x}, {y}");
                for (other, [x1, y1, w1, h1]) in &placed.controls[n + 1..] {
                    assert!(x + w <= *x1 || x1 + w1 <= *x || y + h <= *y1 || y1 + h1 <= *y, "{control:?} and {other:?}");
                }
            }
        }
    }

    /// The archive's page is as tall as its rows need, and not taller than the
    /// screen; its keys can be clicked.
    #[test]
    fn the_archive_keeps_to_the_screen() {
        let row = |n: u64| ArchiveRow {
            key: crate::archive::ArchiveKey { id: n, archived_at: chrono::Local::now() },
            name: format!("{n}: a name so long that it would not fit into the column that it has on this page, by far"),
            severity: Some(3),
            dropped: n % 3 == 0,
            kind: (n % 4 == 0).then_some("event"),
            day: "Wed 16 Dec".into(),
            estimate: Some(60),
            spent: 90 * n as i32,
        };
        for (many, tall, beyond) in [(0, 0.0, 0.0), (8, 216.0, 0.0), (90, 824.0, 1606.0)] {
            let rows: Vec<ArchiveRow> = (0..many).map(row).collect();
            let shown = ArchiveShown { title: "8 finished", estimates: &page::estimates_said(&rows), rows: &rows, at: 1, forgets: true, warning: "Text lingers here. And there.", scroll: 0.0, said: None };
            let placed = painted(|pen| super::archive(pen, &shown));
            assert_eq!((placed.body[1], placed.body[3], placed.beyond), (204.0, tall, beyond), "{many} rows");
            assert_eq!(placed.hints.iter().map(|(key, _)| *key).collect::<Vec<_>>(), ["j k", "r", "f", "a"]);
        }
        let (mut open, settings) = (Open::new(Page::Archive), Settings::default());
        assert_eq!(open.press(crate::console::desk::Press::Key('r'), &Contents { controls: &[], settings: &settings, rows: 8 }), Does::PutBack(0));
    }

    /// A list hangs under its box, or over it at the lower edge.
    #[test]
    fn a_list_hangs_where_there_is_room() {
        let [x, y, w, h] = list_box([200.0, 153.0, 71.0, 24.0], 9);
        assert_eq!([x, y, w, h], [200.0, 179.0, 71.0, 204.0]);
        assert_eq!([(210.0, 181.0), (210.0, 183.0), (210.0, 379.0), (210.0, 382.0), (199.0, 200.0)].map(|at| list_row([x, y, w, h], at)), [None, Some(0), Some(8), None, None]);
        let [_, y, _, h] = list_box([200.0, 900.0, 71.0, 24.0], 50);
        assert!(y + h < 900.0 && h == 22.0 * CHOICES as f32 + 6.0);
    }
}

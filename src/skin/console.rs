//! CONSOLE (DOCUMENTATION.md §14.19): the new main screen, a flight console of
//! graphite plates with screens cut into them, the picture behind clear glass.
//! It is a skin so that F4 goes to it and back, and so that loading, freeing
//! and saving work as they do for the others; unlike them it draws a screen of
//! its own (`Skin::own_screen`, `src/ui/console.rs`), so the parts below are
//! the glass's: only the app's windows, which open over it, read them.

use std::sync::Arc;

use egui::epaint::CornerRadius;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

use super::{Backdrop, Cards, Cells, Clock, Faces, Ink, Paint, Panels, Skin, TopBar, V2_GRID, Weather};
use crate::initialization::TrialSkin;

/// CONSOLE's description.
pub static CONSOLE: Skin = Skin {
    id: TrialSkin::Console,
    ink: Ink::White,
    paint: Paint::AsIs,
    backdrop: Backdrop::Photo,
    top_bar: TopBar::Raised,
    clock: Clock::InBar {
        face: "space",
        size: 24.0,
        ink: Color32::from_rgba_premultiplied(240, 240, 240, 240),
        date: Color32::from_rgb(232, 178, 62),
        nudge: 0.0,
    },
    panels: Panels::Glass,
    cards: Cards::Plain,
    cells: Cells::Frames,
    weather: Weather::Icons,
    faces: Faces::Trial,
    glow: None,
    layout: None,
    files: &[],
    grid: V2_GRID,
    palette: None,
    own_screen: true,
};

/// What the screen is drawn for, in points: everything on it has a fixed
/// place, and a window of another size shows it smaller or larger, centred.
pub const SIZE: Vec2 = vec2(1920.0, 1080.0);

/// The zoom that fits the screen in a window of `size` points (at zoom 1),
/// by width and height: nothing is cut off, whatever the window's shape.
pub fn fit(size: Vec2) -> f32 {
    (size.x / SIZE.x).min(size.y / SIZE.y).max(0.1)
}

/// The five faces, by the family's name, the font's own name and its file:
/// Barlow Semi Condensed for words, JetBrains Mono for times and counts,
/// Barlow Condensed for legends in spaced capitals. All under the OFL 1.1.
pub const WORD: &str = "word";
pub const WORD_SEMI: &str = "wordb";
pub const MONO: &str = "mono";
pub const MONO_SEMI: &str = "monob";
pub const LEGEND: &str = "legend";
pub const FACES: [(&str, &str, &[u8]); 5] = [
    (WORD, "barlowscm", include_bytes!("../../fonts/BarlowSemiCondensed-Medium.ttf")),
    (WORD_SEMI, "barlowscsb", include_bytes!("../../fonts/BarlowSemiCondensed-SemiBold.ttf")),
    (MONO, "jetbrainsmonom", include_bytes!("../../fonts/JetBrainsMono-Medium.ttf")),
    (MONO_SEMI, "jetbrainsmonosb", include_bytes!("../../fonts/JetBrainsMono-SemiBold.ttf")),
    (LEGEND, "barlowcsb", include_bytes!("../../fonts/BarlowCondensed-SemiBold.ttf")),
];

/// The stage on the window: `SIZE` points, centred in `window` on whole
/// pixels.
pub fn stage(window: Rect, pixels_per_point: f32) -> Rect {
    let min = window.min + (window.size() - SIZE).max(Vec2::ZERO) / 2.0;
    let on_pixel = |v: f32| (v * pixels_per_point).round() / pixels_per_point;
    Rect::from_min_size(pos2(on_pixel(min.x), on_pixel(min.y)), SIZE)
}

// ---------------------------------------------------------------- colours

/// A colour as the look's tokens give it: sRGB and an opacity from 0 to 1.
pub const fn ink(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, (a * 255.0 + 0.5) as u8)
}

/// Text: normal, dim, faint, and white for what is large.
pub const TEXT: Color32 = Color32::from_rgb(237, 241, 244);
pub const DIM: Color32 = Color32::from_rgb(201, 209, 216);
pub const FAINT: Color32 = Color32::from_rgb(177, 186, 194);
pub const WHITE: Color32 = Color32::from_rgb(254, 255, 255);
/// Amber: now, yours, in hand. As a fill, as text, and as a line of light.
pub const AMBER: Color32 = Color32::from_rgb(255, 200, 87);
pub const AMBER_TEXT: Color32 = Color32::from_rgb(255, 193, 100);
pub const AMBER_LINE: Color32 = Color32::from_rgb(255, 178, 56);
/// The plates' metal, and the lettering etched into it: at rest, lit on the
/// window the keys act on, and the codes at the strips' ends.
pub const METAL: Color32 = Color32::from_rgb(51, 52, 55);
pub const ETCHED: Color32 = Color32::from_rgb(210, 214, 219);
pub const ETCHED_LIT: Color32 = Color32::from_rgb(238, 244, 250);
pub const SCALE: Color32 = Color32::from_rgb(211, 217, 222);
pub const CODE: Color32 = Color32::from_rgb(138, 144, 151);
/// The glass over the picture: the top band, the side column, the notes.
pub const GLASS_TOP: Color32 = ink(8, 10, 14, 0.44);
pub const GLASS_SIDE: Color32 = ink(8, 10, 14, 0.54);
pub const GLASS_NOTES: Color32 = ink(8, 10, 14, 0.62);

// ---------------------------------------------------------------- the pen

/// A face, a size in points and a spacing between letters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub face: &'static str,
    pub size: f32,
    pub spacing: f32,
}

/// `face` at `size`, its letters as the face sets them.
pub const fn set(face: &'static str, size: f32) -> Type {
    Type { face, size, spacing: 0.0 }
}

impl Type {
    /// The same with `spacing` points between letters.
    pub const fn spaced(self, spacing: f32) -> Type {
        Type { spacing, ..self }
    }
}

/// Draws on the stage in its own points, on whole pixels: the look is exact
/// where a point is a pixel, and stays crisp where it is not.
#[derive(Clone)]
pub struct Pen {
    pub painter: Painter,
    stage: Pos2,
    pixels_per_point: f32,
}

impl Pen {
    pub fn new(painter: Painter, stage: Rect, pixels_per_point: f32) -> Pen {
        Pen { painter, stage: stage.min, pixels_per_point }
    }

    /// The same pen, drawing only inside `rect` (a rectangle of the window).
    pub fn within(&self, rect: Rect) -> Pen {
        Pen { painter: self.painter.with_clip_rect(rect.intersect(self.painter.clip_rect())), ..self.clone() }
    }

    fn snap(&self, v: f32) -> f32 {
        (v * self.pixels_per_point + 0.5).floor() / self.pixels_per_point
    }

    /// The place `x`, `y` of the stage in the window, on a whole pixel.
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.stage + vec2(self.snap(x), self.snap(y))
    }

    /// The rectangle at `x`, `y` of the stage, its edges on whole pixels.
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.at(x, y), self.at(x + w, y + h))
    }

    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        self.painter.rect_filled(self.rect(x, y, w, h), CornerRadius::ZERO, colour);
    }

    /// Lines `width` wide just inside the rectangle's edges.
    pub fn inner_line(&self, x: f32, y: f32, w: f32, h: f32, width: f32, colour: Color32) {
        self.fill(x, y, w, width, colour);
        self.fill(x, y + h - width, w, width, colour);
        self.fill(x, y + width, width, h - 2.0 * width, colour);
        self.fill(x + w - width, y + width, width, h - 2.0 * width, colour);
    }

    /// Lines `width` wide just outside the rectangle's edges.
    pub fn ring(&self, x: f32, y: f32, w: f32, h: f32, width: f32, colour: Color32) {
        self.inner_line(x - width, y - width, w + 2.0 * width, h + 2.0 * width, width, colour);
    }

    /// A fill from `top` to `bottom`.
    pub fn gradient(&self, x: f32, y: f32, w: f32, h: f32, top: Color32, bottom: Color32) {
        let rect = self.rect(x, y, w, h);
        let mut mesh = egui::Mesh::default();
        for (at, colour) in [(rect.left_top(), top), (rect.right_top(), top), (rect.right_bottom(), bottom), (rect.left_bottom(), bottom)] {
            mesh.colored_vertex(at, colour);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.painter.add(Shape::mesh(mesh));
    }

    /// `text` laid out on one line, `lead` points in from its left.
    fn lay(&self, text: &str, set: Type, lead: f32) -> Arc<Galley> {
        let font_id = FontId::new(set.size, FontFamily::Name(set.face.into()));
        let mut job = LayoutJob::default();
        job.append(text, lead, TextFormat { font_id, color: Color32::PLACEHOLDER, extra_letter_spacing: set.spacing, ..Default::default() });
        job.wrap.max_width = f32::INFINITY;
        self.painter.layout_job(job)
    }

    /// How wide `text` is, a letter's spacing after its last one included, as
    /// the prototype counts it.
    pub fn width(&self, text: &str, set: Type) -> f32 {
        if text.is_empty() { 0.0 } else { self.lay(text, set, 0.0).size().x + set.spacing }
    }

    /// `text` from `x`, standing on `baseline`; returns where it ends.
    pub fn text(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32) -> f32 {
        if text.is_empty() {
            return x;
        }
        // egui sets a text on a whole pixel and its letters to a quarter of
        // one: what `x` has past a pixel goes before the first letter.
        let pixels = x * self.pixels_per_point;
        let lead = ((pixels - pixels.floor()) * 4.0).round() / 4.0 / self.pixels_per_point;
        let galley = self.lay(text, set, lead);
        let end = x + galley.size().x - lead + set.spacing;
        let down = galley.rows.first().map_or(0.0, |row| row.pos.y + row.row.glyphs.first().map_or(0.0, |glyph| glyph.pos.y));
        let at = pos2(self.stage.x + pixels.floor() / self.pixels_per_point, self.at(0.0, baseline).y - down);
        self.painter.galley(at, galley, colour);
        end
    }

    /// Lettering cut into the metal: its lower edge catches no light.
    pub fn etched(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32, shade: f32) -> f32 {
        self.text(x, baseline + 1.0, text, set, ink(0, 0, 0, shade));
        self.text(x, baseline, text, set, colour)
    }
}

/// How wide words are at `size`, medium or semibold: what `console::Measure`
/// asks for.
pub fn words_width(painter: &Painter, text: &str, size: f32, semibold: bool) -> f32 {
    let font = FontId::new(size, FontFamily::Name(if semibold { WORD_SEMI } else { WORD }.into()));
    painter.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x
}

// ---------------------------------------------------------------- the windows

/// Where a window is: its box in stage points. Its plate reaches 3 past it on
/// every side and meets the neighbours' in a seam; its screen lies 3 inside
/// it, under the title strip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// The title strip's height: 20 on the top band and the side column, 16
    /// on the board, 0 for the clock.
    pub strip: f32,
}

impl Frame {
    pub const fn new(x: f32, y: f32, w: f32, h: f32, strip: f32) -> Frame {
        Frame { x, y, w, h, strip }
    }

    /// The screen: x, y, width, height.
    pub fn screen(&self) -> [f32; 4] {
        [self.x + 3.0, self.y + 3.0 + self.strip, self.w - 6.0, self.h - 6.0 - self.strip]
    }

    /// The plate: x, y, width, height.
    pub fn plate(&self) -> [f32; 4] {
        [self.x - 3.0, self.y - 3.0, self.w + 6.0, self.h + 6.0]
    }
}

/// The window's plate, flat, with its screen cut out of it.
pub fn plate(pen: &Pen, frame: &Frame) {
    let [px, py, pw, ph] = frame.plate();
    let [sx, sy, sw, sh] = frame.screen();
    pen.fill(px, py, pw, sy - py, METAL);
    pen.fill(px, sy + sh, pw, py + ph - sy - sh, METAL);
    pen.fill(px, sy, sx - px, sh, METAL);
    pen.fill(sx + sw, sy, px + pw - sx - sw, sh, METAL);
    // The seam two plates meet in, and the cut around the screen.
    pen.inner_line(px, py, pw, ph, 1.0, ink(0, 0, 0, 0.55));
    pen.ring(sx, sy, sw, sh, 1.0, ink(0, 0, 0, 0.6));
}

/// The lamp of a title strip: a dark slot, or lit on the window the keys act
/// on.
fn lamp(pen: &Pen, x: f32, y: f32, lit: bool) {
    if lit {
        for (grow, a) in [(3.0, 0.10), (2.0, 0.20), (1.0, 0.34)] {
            pen.fill(x - grow, y - grow, 9.0 + 2.0 * grow, 4.0 + 2.0 * grow, ink(170, 215, 255, a));
        }
        pen.fill(x, y, 9.0, 4.0, Color32::from_rgb(230, 244, 255));
    } else {
        pen.fill(x, y + 1.0, 9.0, 4.0, ink(255, 255, 255, 0.07));
        pen.fill(x, y, 9.0, 4.0, Color32::from_rgb(22, 25, 28));
        pen.inner_line(x, y, 9.0, 4.0, 1.0, ink(0, 0, 0, 0.65));
    }
}

/// The legends' type: the top band's and the side column's, and the board's.
pub const LEGEND_LARGE: Type = set(LEGEND, 13.0).spaced(2.34);
pub const LEGEND_SMALL: Type = set(LEGEND, 12.0).spaced(2.16);

/// A strip on the top band or the side column: lamp, legend, a scale of
/// ticks in what is left, and the window's code. `end` is where what stands
/// after the legend ends (the legend itself, or a note beside it), and `keep`
/// the room keys take before the code.
pub fn strip(pen: &Pen, frame: &Frame, legend: &str, code: &str, lit: bool) -> f32 {
    lamp(pen, frame.x + 26.0, frame.y + 10.5, lit);
    let colour = if lit { ETCHED_LIT } else { ETCHED };
    let end = pen.etched(frame.x + 48.0, frame.y + 17.0, &legend.to_uppercase(), LEGEND_LARGE, colour, 0.4);
    let mono = set(MONO, 10.0).spaced(0.72);
    pen.etched(frame.x + frame.w - 20.0 - pen.width(code, mono), frame.y + 16.0, code, mono, CODE, 0.45);
    end
}

/// The engraved scale from `from` to `to`: a short tick every 6 points, a
/// long one every 30.
pub fn ticks(pen: &Pen, y: f32, from: f32, to: f32) {
    let mut n = 0;
    while from + 6.0 * n as f32 + 1.0 <= to {
        let x = from + 6.0 * n as f32;
        if n % 5 == 0 {
            pen.fill(x, y, 1.0, 6.0, ink(0, 0, 0, 0.55));
        }
        pen.fill(x, y + 3.0, 1.0, 3.0, ink(0, 0, 0, 0.45));
        pen.fill(x + 1.0, y + 3.0, 1.0, 3.0, ink(255, 255, 255, 0.07));
        n += 1;
    }
}

/// A strip on the board: lamp and legend; the hours or weekdays go on it with
/// `mark`.
pub fn board_strip(pen: &Pen, frame: &Frame, legend: &str, lit: bool) {
    lamp(pen, frame.x + 25.0, frame.y + 8.5, lit);
    pen.etched(frame.x + 46.0, frame.y + 15.0, &legend.to_uppercase(), LEGEND_SMALL, if lit { ETCHED_LIT } else { ETCHED }, 0.4);
}

/// A mark of a board strip's scale at `x`: a line cut into the metal, and
/// `text` after it.
pub fn mark(pen: &Pen, x: f32, y: f32, text: &str, set: Type, gap: f32, colour: Color32) {
    pen.fill(x, y + 3.0, 1.0, 15.0, ink(0, 0, 0, 0.38));
    pen.etched(x + 1.0 + gap, y + 15.0, text, set, colour, 0.4);
}

/// The hours and the weekdays on the board's strips.
pub const HOURS: Type = set(WORD_SEMI, 11.0);
pub const WEEKDAYS: Type = set(LEGEND, 11.0).spaced(1.76);

// ---------------------------------------------------------------- the clock

/// Which of a digit's seven bars are lit: top, upper right, lower right,
/// bottom, lower left, upper left, middle.
const BARS: [&str; 10] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg"];

/// The clock's digits, `HH:MM`, in bars of light; the unlit bars stay faintly
/// visible, as on a real display. The figure stands 58 high from `x`, `y`.
pub fn clock(pen: &Pen, x: f32, y: f32, time: &str) {
    const ON: Color32 = AMBER_LINE;
    let off = ink(255, 178, 56, 0.07);
    // The figure is drawn 60 units high, its digits leaning 6 degrees.
    let k = 58.0 / 60.0;
    let lean = -(6.0f32.to_radians().tan());
    let place = |p: [f32; 2]| pen.stage + vec2(x + (p[0] + 6.0 + p[1] * lean + 2.0) * k, y + (p[1] + 2.0) * k);
    let mut left = 0.0;
    let mut shapes = Vec::new();
    for c in time.chars() {
        let Some(digit) = c.to_digit(10) else {
            for top in [15.0, 35.0] {
                let dot = [[left + 3.0, top], [left + 9.0, top], [left + 9.0, top + 6.0], [left + 3.0, top + 6.0]];
                shapes.push((dot.map(place).to_vec(), ON));
            }
            left += 14.0;
            continue;
        };
        for (bar, points) in digit_bars(left) {
            let lit = BARS[digit as usize].contains(bar);
            shapes.push((points.map(place).to_vec(), if lit { ON } else { off }));
        }
        left += 36.0;
    }
    for (points, colour) in &shapes {
        if *colour == ON {
            for (width, a) in [(9.0, 0.05), (6.0, 0.07), (3.0, 0.12)] {
                pen.painter.add(Shape::closed_line(points.clone(), Stroke::new(width, ink(255, 150, 36, a))));
            }
        }
    }
    for (points, colour) in shapes {
        pen.painter.add(Shape::convex_polygon(points, colour, Stroke::NONE));
    }
}

/// The seven bars of a digit whose left edge is at `x`, in the figure's
/// units: 30 wide, 56 high, bars 6 thick with a gap between them.
fn digit_bars(x: f32) -> [(char, [[f32; 2]; 6]); 7] {
    const W: f32 = 30.0;
    const H: f32 = 56.0;
    const T: f32 = 6.0;
    const GAP: f32 = 1.1;
    let across = |y: f32| {
        let (a, b) = (x + T / 2.0 + GAP, x + W - T / 2.0 - GAP);
        [[a, y], [a + T / 2.0, y - T / 2.0], [b - T / 2.0, y - T / 2.0], [b, y], [b - T / 2.0, y + T / 2.0], [a + T / 2.0, y + T / 2.0]]
    };
    let down = |c: f32, top: f32, bottom: f32| {
        let (a, b) = (top + GAP, bottom - GAP);
        [[c, a], [c + T / 2.0, a + T / 2.0], [c + T / 2.0, b - T / 2.0], [c, b], [c - T / 2.0, b - T / 2.0], [c - T / 2.0, a + T / 2.0]]
    };
    let (l, r) = (x + T / 2.0, x + W - T / 2.0);
    [
        ('a', across(T / 2.0)),
        ('g', across(H / 2.0)),
        ('d', across(H - T / 2.0)),
        ('f', down(l, T / 2.0, H / 2.0)),
        ('e', down(l, H / 2.0, H - T / 2.0)),
        ('b', down(r, T / 2.0, H / 2.0)),
        ('c', down(r, H / 2.0, H - T / 2.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smaller of the two fits, so that neither side is cut off: a wide
    /// window has room at its sides, a tall one above and below, and a window
    /// with a title bar is a little smaller than the design.
    #[test]
    fn the_screen_fits_by_width_and_height() {
        assert_eq!(fit(vec2(1920.0, 1080.0)), 1.0);
        assert_eq!(fit(vec2(3840.0, 2160.0)), 2.0, "past the design's size, no limit at 100 %");
        assert_eq!(fit(vec2(2560.0, 1080.0)), 1.0, "a wide window: by its height");
        assert_eq!(fit(vec2(1920.0, 1200.0)), 1.0, "a tall one: by its width");
        assert_eq!(fit(vec2(1920.0, 1040.0)), 1040.0 / 1080.0, "and no quarter steps");
    }

    /// Centred, on whole pixels; at the design's size it is the window.
    #[test]
    fn the_stage_is_centred_on_whole_pixels() {
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), SIZE), 1.0), Rect::from_min_size(pos2(0.0, 0.0), SIZE));
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), vec2(2561.0, 1080.0)), 1.0).min, pos2(321.0, 0.0));
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1201.0)), 2.0).min, pos2(0.0, 60.5), "half a point is a pixel at 200 %");
    }
}

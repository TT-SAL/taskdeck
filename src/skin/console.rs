//! CONSOLE (DOCUMENTATION.md §14.19): the new main screen, a flight console of
//! graphite plates with screens cut into them, the picture behind clear glass.
//! It is a skin so that F4 goes to it and back, and so that loading, freeing
//! and saving work as they do for the others; unlike them it draws a screen of
//! its own (`Skin::own_screen`, `src/ui/console.rs`), so the parts below are
//! the glass's: only the app's windows, which open over it, read them.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use egui::epaint::CornerRadius;
use egui::text::{ByteIndex, LayoutJob, LayoutSection, TextFormat};
use egui::{Color32, FontFamily, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

pub mod board;
pub mod page;
pub mod picture;
pub mod plates;
pub mod side;
pub mod soft;

use super::{Backdrop, Cards, Cells, Clock, Faces, Ink, Paint, Panels, Skin, TopBar, V2_GRID, Weather};
use crate::initialization::TrialSkin;
use plates::{Level, Plates};
use soft::{Halo, Soft};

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
    /// Every figure as wide as the others, so that a name does not move when a
    /// time in it does.
    pub even: bool,
}

/// `face` at `size`, its letters as the face sets them.
pub const fn set(face: &'static str, size: f32) -> Type {
    Type { face, size, spacing: 0.0, even: false }
}

/// The face for words, medium and semibold, its figures even.
pub const fn words(size: f32) -> Type {
    Type { even: true, ..set(WORD, size) }
}
pub const fn strong(size: f32) -> Type {
    Type { even: true, ..set(WORD_SEMI, size) }
}

/// How wide the figures 0 to 9 are in the faces for words, and the width they
/// share where they are even: the faces' own tabular figures, which egui
/// cannot ask for. In thousandths of the size.
const FIGURES: [(&str, [i32; 10], i32); 2] = [
    (WORD, [507, 309, 480, 471, 505, 471, 472, 431, 478, 463], 495),
    (WORD_SEMI, [509, 313, 488, 478, 522, 478, 479, 440, 484, 480], 507),
];

/// Adds `text` to `job`, `lead` points in: in one piece, or, for even figures,
/// each of them a piece of its own in the middle of its width. Returns the
/// room to keep after it.
fn append(job: &mut LayoutJob, text: &str, set: Type, lead: f32, format: &TextFormat) -> f32 {
    let Some((_, own, all)) = FIGURES.iter().find(|(face, ..)| set.even && *face == set.face) else {
        job.append(text, lead, format.clone());
        return 0.0;
    };
    let (mut rest, mut lead) = (text, lead);
    while let Some(first) = rest.bytes().next() {
        if first.is_ascii_digit() {
            let side = (all - own[usize::from(first - b'0')]) as f32 / 2000.0 * set.size;
            job.append(&rest[..1], lead + side, format.clone());
            (rest, lead) = (&rest[1..], side);
        } else {
            let end = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
            job.append(&rest[..end], lead, format.clone());
            (rest, lead) = (&rest[end..], 0.0);
        }
    }
    lead
}

/// A sign the faces for words do not have. It comes from DejaVu Sans, whose
/// signs are drawn for a wider face: here is how large each is drawn beside
/// the words, how far in, the room it takes and how far it is raised, all in
/// parts of the words' size. Measured on the handover's pictures.
struct Sign {
    of: char,
    size: f32,
    lead: f32,
    room: f32,
    raise: f32,
}

const fn sign(of: char, size: f32, lead: f32, room: f32, raise: f32) -> Sign {
    Sign { of, size, lead, room, raise }
}

const SIGNS: [Sign; 10] = [
    sign('★', 1.19, -0.02, 0.97, -0.05),
    sign('▲', 1.14, 0.04, 0.98, 0.2),
    sign('■', 0.5, 0.04, 0.51, 0.22),
    sign('✓', 1.4, -0.12, 0.73, -0.06),
    sign('▶', 1.0, 0.0, 0.8, 0.09),
    sign('⇄', 1.0, 0.0, 0.84, 0.05),
    sign('↻', 1.0, 0.0, 0.84, 0.0),
    sign('→', 1.0, 0.0, 0.84, 0.0),
    sign('✕', 1.0, 0.0, 0.84, 0.0),
    sign('▼', 1.0, 0.0, 0.8, 0.09),
];

/// `text` in pieces: its words, and between them the signs.
fn pieces(text: &str) -> impl Iterator<Item = (&str, Option<&'static Sign>)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let of = |c: char| SIGNS.iter().find(|sign| sign.of == c);
        let sign = of(first);
        let end = if sign.is_some() { first.len_utf8() } else { rest.find(|c| of(c).is_some()).unwrap_or(rest.len()) };
        let piece;
        (piece, rest) = rest.split_at(end);
        Some((piece, sign))
    })
}

/// Whether some of `text` has to be drawn as a sign.
fn has_signs(text: &str, set: Type) -> bool {
    !text.is_ascii() && (set.face == WORD || set.face == WORD_SEMI) && text.chars().any(|c| SIGNS.iter().any(|sign| sign.of == c))
}

/// Whether a letter belongs to a script that is written from the right.
fn from_the_right(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefe}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}

/// `text` laid out for a field to edit, in lines `line` points apart. A field
/// counts the letters by what is laid out, and egui 0.35 does not always lay
/// out as many as there are: a lone accent, for one, gets a ring to stand on.
/// A cursor past the end of the text would end the app at the next Ctrl+Left.
/// So the count is checked, and where it is wrong a plainer sign stands in for
/// what was too much; the text itself stays as it is.
pub fn laid_out(ui: &egui::Ui, text: &str, set: Type, colour: Color32, line: f32, width: f32) -> std::sync::Arc<Galley> {
    ui.fonts_mut(|fonts| {
        let want = text.chars().count();
        let first = fonts.layout_job(lines(text, set, colour, line, width));
        if first.end().index.0 == want {
            return first;
        }
        // What has no width of its own goes first, then all but plain letters.
        let bare = |c: char| if c.is_alphanumeric() || c.is_ascii() || from_the_right(c) { c } else { ' ' };
        let plain = |c: char| if c.is_ascii_graphic() || c == '\n' { c } else if c.is_whitespace() { ' ' } else { '?' };
        let mut tries = [text.chars().map(bare).collect::<String>(), text.chars().map(plain).collect()].into_iter().map(|text| fonts.layout_job(lines(&text, set, colour, line, width)));
        tries.find(|galley| galley.end().index.0 == want).unwrap_or(first)
    })
}

/// The job for that. egui lays a run of letters from the right out as more
/// letters than it has; one by one they are counted right.
pub fn lines(text: &str, set: Type, colour: Color32, line: f32, width: f32) -> LayoutJob {
    let format = TextFormat { font_id: FontId::new(set.size, FontFamily::Name(set.face.into())), color: colour, line_height: Some(line), ..Default::default() };
    let mut job = LayoutJob::default();
    if text.is_empty() {
        // One empty section, so that the field is a line high and its caret
        // as tall as a letter.
        job.append("", 0.0, format);
    } else if text.contains(from_the_right) {
        // Not `append`, which would put them together again.
        let piece = |(at, c): (usize, char)| LayoutSection { leading_space: 0.0, byte_range: ByteIndex(at)..ByteIndex(at + c.len_utf8()), format: format.clone() };
        (job.text, job.sections) = (text.into(), text.char_indices().map(piece).collect());
    } else {
        append(&mut job, text, set, 0.0, &format);
    }
    job.wrap.max_width = width;
    job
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
    soft: Rc<RefCell<Soft>>,
    plates: Rc<Plates>,
    /// The windows drawn so far, for the light over them (`cover`).
    windows: Rc<RefCell<Vec<Frame>>>,
    /// The opacity of everything drawn.
    fade: f32,
}

impl Pen {
    /// A pen for one frame; `lay_soft` ends it.
    pub fn new(painter: Painter, stage: Rect, pixels_per_point: f32, soft: Rc<RefCell<Soft>>, plates: Rc<Plates>) -> Pen {
        soft.borrow_mut().begin(pixels_per_point);
        Pen { painter, stage: stage.min, pixels_per_point, soft, plates, windows: Rc::default(), fade: 1.0 }
    }

    /// Lays the shadows, the reflection and the backlight over the screens of
    /// all windows drawn so far, once everything on them is there.
    pub fn cover(&self) {
        for frame in self.windows.take() {
            self.plates.over(self, &frame);
        }
    }

    /// The same pen on another layer: what it draws lies over the board.
    pub fn on(&self, painter: Painter) -> Pen {
        Pen { painter, ..self.clone() }
    }

    /// The same pen, everything it draws at `fade` of its strength.
    pub fn faded(&self, fade: f32) -> Pen {
        Pen { fade: self.fade * fade, ..self.clone() }
    }

    fn tint(&self, colour: Color32) -> Color32 {
        if self.fade >= 1.0 { colour } else { colour.gamma_multiply(self.fade) }
    }

    /// Keeps a place for halos and glows: those asked for until the next call
    /// lie here, over what is painted already and under what comes.
    pub fn soften(&self) {
        self.soft.borrow_mut().open(&self.painter);
    }

    /// Fills the places `soften` kept. Once a frame, when all is painted.
    pub fn lay_soft(&self) {
        self.soft.borrow_mut().finish(self.painter.ctx());
    }

    /// Light around a box, blurred by `sigma` points.
    pub fn glow(&self, x: f32, y: f32, w: f32, h: f32, sigma: f32, colour: Color32) {
        self.soft.borrow_mut().rect(self.rect(x, y, w, h), sigma, self.tint(colour));
    }

    /// The metal of a page's strip.
    pub fn metal(&self, place: [f32; 4]) {
        self.plates.plain(self, place);
    }

    /// Light that a box throws outward, none of it on the box itself: `spread`
    /// wider than it, and blurred by `sigma` points. What is painted next lies
    /// over it.
    pub fn shine(&self, [x, y, w, h]: [f32; 4], spread: f32, sigma: f32, colour: Color32) {
        let far = spread + 3.0 * sigma;
        for [left, top, wide, tall] in [[x - far, y - far, w + 2.0 * far, far], [x - far, y + h, w + 2.0 * far, far], [x - far, y, far, h], [x + w, y, far, h]] {
            let part = self.within(self.rect(left, top, wide, tall));
            part.soften();
            part.glow(x - spread, y - spread, w + 2.0 * spread, h + 2.0 * spread, sigma, colour);
        }
        self.soften();
    }

    /// The same pen, drawing only inside `rect` (a rectangle of the window).
    pub fn within(&self, rect: Rect) -> Pen {
        Pen { painter: self.painter.with_clip_rect(rect.intersect(self.painter.clip_rect())), ..self.clone() }
    }

    /// The nearest whole pixel; a half goes up, and so does what misses it by
    /// the 64ths of a point a page rounds its widths up to.
    fn snap(&self, v: f32) -> f32 {
        (v * self.pixels_per_point + 0.5 + 1.0 / 32.0).floor() / self.pixels_per_point
    }

    /// Where a place of the window is on the stage.
    pub fn on_stage(&self, at: Pos2) -> (f32, f32) {
        (at.x - self.stage.x, at.y - self.stage.y)
    }

    /// The place `x`, `y` of the stage in the window, on a whole pixel.
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.stage + vec2(self.snap(x), self.snap(y))
    }

    /// The rectangle at `x`, `y` of the stage, its edges on whole pixels.
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.at(x, y), self.at(x + w, y + h))
    }

    /// How thick a line so many points wide is: a whole number of pixels, and
    /// the same everywhere. Where a point is not one, in a window that is not
    /// full-screen, the edges of a line of a point would come to lie on one
    /// pixel here and two apart there, and some hours had no line.
    fn thick(&self, width: f32) -> f32 {
        (width * self.pixels_per_point).round().max(1.0) / self.pixels_per_point
    }

    /// A rectangle that is painted: as [`Pen::rect`] has it, but one that is
    /// thin is as thin everywhere.
    fn boxed(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        const THIN: f32 = 4.0;
        let mut rect = self.rect(x, y, w, h);
        if self.fits() {
            return rect;
        }
        if 0.0 < w && w <= THIN {
            rect.max.x = rect.min.x + self.thick(w);
        }
        if 0.0 < h && h <= THIN {
            rect.max.y = rect.min.y + self.thick(h);
        }
        rect
    }

    /// Whether a point is a whole number of pixels.
    fn fits(&self) -> bool {
        (self.pixels_per_point - self.pixels_per_point.round()).abs() < 1e-3
    }

    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        self.fill_rect(self.boxed(x, y, w, h), colour);
    }

    fn fill_rect(&self, rect: Rect, colour: Color32) {
        // egui draws a thin box as a line; a box of a pixel or two is too
        // short to be one, and goes missing.
        if rect.size().max_elem() * self.pixels_per_point < 3.5 && rect.is_positive() {
            let mut mesh = egui::Mesh::default();
            mesh.add_colored_rect(rect, self.tint(colour));
            self.painter.add(Shape::mesh(mesh));
            return;
        }
        self.painter.rect_filled(rect, CornerRadius::ZERO, self.tint(colour));
    }

    /// Lines `width` wide just inside the rectangle's edges.
    pub fn inner_line(&self, x: f32, y: f32, w: f32, h: f32, width: f32, colour: Color32) {
        if !self.fits() {
            let (out, thick) = (self.rect(x, y, w, h), self.thick(width));
            self.frame(out, out.shrink(thick), colour);
            return;
        }
        self.fill(x, y, w, width, colour);
        self.fill(x, y + h - width, w, width, colour);
        self.fill(x, y + width, width, h - 2.0 * width, colour);
        self.fill(x + w - width, y + width, width, h - 2.0 * width, colour);
    }

    /// What of `out` is not in `inside`.
    fn frame(&self, out: Rect, inside: Rect, colour: Color32) {
        for (min, max) in [
            (out.min, pos2(out.max.x, inside.min.y)),
            (pos2(out.min.x, inside.max.y), out.max),
            (pos2(out.min.x, inside.min.y), pos2(inside.min.x, inside.max.y)),
            (pos2(inside.max.x, inside.min.y), pos2(out.max.x, inside.max.y)),
        ] {
            self.fill_rect(Rect::from_min_max(min, max), colour);
        }
    }

    /// Lines `width` wide just outside the rectangle's edges.
    pub fn ring(&self, x: f32, y: f32, w: f32, h: f32, width: f32, colour: Color32) {
        self.inner_line(x - width, y - width, w + 2.0 * width, h + 2.0 * width, width, colour);
    }

    /// Lines `width` wide just outside the rectangle's edges, for a bar that is
    /// painted already: its corners and the lines' are softened by a point.
    pub fn round_line(&self, x: f32, y: f32, w: f32, h: f32, width: f32, colour: Color32) {
        if !self.fits() {
            let inside = self.rect(x, y, w, h);
            self.frame(inside.expand(self.thick(width)), inside, colour);
            return;
        }
        self.fill(x, y - width, w, width, colour);
        self.fill(x, y + h, w, width, colour);
        self.fill(x - width, y, width, h, colour);
        self.fill(x + w, y, width, h, colour);
        let faint = colour.gamma_multiply(0.22);
        for (left, top) in [(true, true), (false, true), (true, false), (false, false)] {
            let at = |grow: f32| (if left { x - grow } else { x + w + grow - 1.0 }, if top { y - grow } else { y + h + grow - 1.0 });
            for (x, y) in [at(0.0), at(1.0)] {
                self.fill(x, y, 1.0, 1.0, faint);
            }
        }
    }

    /// A box with rounded corners.
    pub fn round(&self, x: f32, y: f32, w: f32, h: f32, corner: u8, colour: Color32) {
        self.painter.rect_filled(self.rect(x, y, w, h), CornerRadius::same(corner), self.tint(colour));
    }

    /// A fill from `top` to `bottom`.
    pub fn gradient(&self, x: f32, y: f32, w: f32, h: f32, top: Color32, bottom: Color32) {
        let rect = self.boxed(x, y, w, h);
        let (top, bottom) = (self.tint(top), self.tint(bottom));
        let mut mesh = egui::Mesh::default();
        for (at, colour) in [(rect.left_top(), top), (rect.right_top(), top), (rect.right_bottom(), bottom), (rect.left_bottom(), bottom)] {
            mesh.colored_vertex(at, colour);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.painter.add(Shape::mesh(mesh));
    }

    /// A fill from `left` to `right`.
    pub fn across(&self, x: f32, y: f32, w: f32, h: f32, left: Color32, right: Color32) {
        let rect = self.boxed(x, y, w, h);
        let (left, right) = (self.tint(left), self.tint(right));
        let mut mesh = egui::Mesh::default();
        for (at, colour) in [(rect.left_top(), left), (rect.right_top(), right), (rect.right_bottom(), right), (rect.left_bottom(), left)] {
            mesh.colored_vertex(at, colour);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.painter.add(Shape::mesh(mesh));
    }

    /// Fine lines at 45 degrees, falling from upper right to lower left, one
    /// point wide and `period` apart across them, on a ground: the pattern of
    /// time that is spoken for, has passed, or waits for a word. It starts in
    /// the rectangle's upper left corner. Drawn as plain triangles, whose hard
    /// edges give the same pixels as the stops of a page's gradient.
    #[allow(clippy::too_many_arguments)]
    pub fn hatch(&self, x: f32, y: f32, w: f32, h: f32, period: f32, line: Color32, ground: Color32) {
        self.fill(x, y, w, h, ground);
        let rect = self.rect(x, y, w, h);
        let (line, w, h) = (self.over(line, ground), rect.width(), rect.height());
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // Along the top and the sides a diagonal step is a point times root 2.
        let root = std::f32::consts::SQRT_2;
        let mut mesh = egui::Mesh::default();
        let mut start = 0.0;
        while start < w + h {
            let end = (start + root).min(w + h);
            let upper = |s: f32| pos2(s.min(w), (s - w).max(0.0));
            let lower = |s: f32| pos2((s - h).max(0.0), s.min(h));
            let mut corners = vec![upper(start)];
            if start < w && w < end {
                corners.push(pos2(w, 0.0));
            }
            corners.extend([upper(end), lower(end)]);
            if start < h && h < end {
                corners.push(pos2(0.0, h));
            }
            corners.push(lower(start));
            let first = mesh.vertices.len() as u32;
            for corner in &corners {
                mesh.colored_vertex(rect.min + corner.to_vec2(), line);
            }
            for at in 1..corners.len() as u32 - 1 {
                mesh.add_triangle(first, first + at, first + at + 1);
            }
            start += period * root;
        }
        self.painter.add(Shape::mesh(mesh));
    }

    /// What to lay over `ground` so that both together look like `line`
    /// alone: a hatch's lines are not on its ground, but beside it.
    fn over(&self, line: Color32, ground: Color32) -> Color32 {
        let (line, ground) = (self.tint(line), self.tint(ground));
        if ground.a() == 255 || line.a() <= ground.a() {
            return line;
        }
        // Both are premultiplied: line = top + ground * (1 - top's alpha).
        let part = |v: u8| f32::from(v) / 255.0;
        let alpha = 1.0 - (1.0 - part(line.a())) / (1.0 - part(ground.a()));
        let channel = |l: u8, g: u8| ((part(l) - part(g) * (1.0 - alpha)).clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_premultiplied(channel(line.r(), ground.r()), channel(line.g(), ground.g()), channel(line.b(), ground.b()), (alpha * 255.0).round() as u8)
    }

    /// A dashed line a point wide, from `x`, `y`, `length` points down, or
    /// across: three points on and about two off, fitted so that it ends on a
    /// dash. Where a dash ends within a pixel it covers that pixel in part.
    pub fn dashes(&self, x: f32, y: f32, length: f32, down: bool, colour: Color32) {
        self.wide_dashes(x, y, length, down, 1.0, colour);
    }

    /// The same, `wide` points wide, and its dashes that much longer.
    pub fn wide_dashes(&self, x: f32, y: f32, length: f32, down: bool, wide: f32, colour: Color32) {
        let scale = self.pixels_per_point;
        let rect = if down { self.boxed(x, y, wide, length) } else { self.boxed(x, y, length, wide) };
        let colour = self.tint(colour);
        let mut mesh = egui::Mesh::default();
        for (from, to) in dashes_of(length, wide) {
            // Whole pixels, and what is covered of those at both ends.
            let (from, to) = (from * scale, to * scale);
            let mut at = from.floor();
            while at < to {
                let end = if at >= from { to.floor().max(at + 1.0) } else { at + 1.0 };
                let covered = (to.min(end) - from.max(at)) / (end - at);
                let (a, b) = (at / scale, end / scale);
                let piece = if down {
                    Rect::from_min_max(pos2(rect.left(), rect.top() + a), pos2(rect.right(), rect.top() + b))
                } else {
                    Rect::from_min_max(pos2(rect.left() + a, rect.top()), pos2(rect.left() + b, rect.bottom()))
                };
                if covered > 0.02 {
                    mesh.add_colored_rect(piece, colour.gamma_multiply(covered.min(1.0)));
                }
                at = end;
            }
        }
        self.painter.add(Shape::mesh(mesh));
    }

    /// A small triangle on its base, its top at `x`, `y`.
    pub fn pointer(&self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        let top = self.at(x, y);
        let points = vec![top, top + vec2(w / 2.0, h), top + vec2(-w / 2.0, h)];
        self.painter.add(Shape::convex_polygon(points, self.tint(colour), Stroke::NONE));
    }

    /// How wide `text` is, a letter's spacing after its last one included, as
    /// the prototype counts it.
    pub fn width(&self, text: &str, set: Type) -> f32 {
        width(&self.painter, text, set)
    }

    /// `text` from `x`, standing on `baseline`; returns where it ends.
    pub fn text(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32) -> f32 {
        self.write(x, baseline, text, set, colour, None, f32::INFINITY)
    }

    /// Text of several parts, each with its type, broken into lines that are
    /// `wide`: the line of each piece, where in it that begins, its part, and
    /// its words.
    pub fn broken(&self, parts: &[(&str, Type)], wide: f32) -> Vec<(usize, f32, usize, String)> {
        let (mut pieces, mut line, mut x) = (Vec::new(), 0, 0.0);
        for (part, (text, set)) in parts.iter().enumerate() {
            // What stands on this line, word by word, each with the space before
            // it.
            let (mut from, mut run, mut rest) = (x, String::new(), *text);
            while !rest.is_empty() {
                let gap = rest.len() - rest.trim_start().len();
                let end = rest[gap..].find(' ').map_or(rest.len(), |at| gap + at);
                let mut word = &rest[..end];
                rest = &rest[end..];
                if x > 0.0 && x + self.width(word.trim_end(), *set) > wide {
                    pieces.push((line, from, part, std::mem::take(&mut run)));
                    (x, from, line) = (0.0, 0.0, line + 1);
                    word = word.trim_start();
                }
                run += word;
                x += self.width(word, *set);
            }
            pieces.push((line, from, part, run));
        }
        pieces.retain(|(.., words)| !words.is_empty());
        pieces
    }

    /// The same behind glass, on its dark halo.
    pub fn glass(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32, halo: Halo) -> f32 {
        self.write(x, baseline, text, set, colour, Some(halo), f32::INFINITY)
    }

    /// The same, cut with an ellipsis where it would be wider than `most`.
    #[allow(clippy::too_many_arguments)]
    pub fn cut(&self, x: f32, baseline: f32, most: f32, text: &str, set: Type, colour: Color32, halo: Option<Halo>) -> f32 {
        self.write(x, baseline, text, set, colour, halo, most)
    }

    /// The same, ending at `right`; returns where it starts.
    pub fn glass_to(&self, right: f32, baseline: f32, text: &str, set: Type, colour: Color32, halo: Halo) -> f32 {
        let x = right - self.width(text, set);
        self.glass(x, baseline, text, set, colour, halo);
        x
    }

    #[allow(clippy::too_many_arguments)]
    fn write(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32, halo: Option<Halo>, most: f32) -> f32 {
        if !has_signs(text, set) {
            return self.write_piece(x, baseline, text, set, colour, halo, most);
        }
        let (from, mut x) = (x, x);
        for (piece, sign) in pieces(text) {
            let room = most - (x - from);
            if room <= 0.0 {
                break;
            }
            let Some(sign) = sign else {
                let end = self.write_piece(x, baseline, piece, set, colour, halo, room);
                if most.is_finite() && self.width(piece, set) > room {
                    return end;
                }
                x = end;
                continue;
            };
            let drawn = Type { size: set.size * sign.size, spacing: 0.0, even: false, ..set };
            self.write_piece(x + set.size * sign.lead, baseline - set.size * sign.raise, piece, drawn, colour, halo, f32::INFINITY);
            x += set.size * sign.room + set.spacing;
        }
        x
    }

    /// A piece of text in one face.
    #[allow(clippy::too_many_arguments)]
    fn write_piece(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32, halo: Option<Halo>, most: f32) -> f32 {
        if text.is_empty() {
            return x;
        }
        // egui sets a text on a whole pixel and its letters to a quarter of
        // one: what `x` has past a pixel goes before the first letter.
        let pixels = x * self.pixels_per_point;
        let quarter = ((pixels - pixels.floor()) * 4.0).round();
        let lead = quarter / 4.0 / self.pixels_per_point;
        let (galley, after) = lay(&self.painter, text, set, lead, most + lead);
        let end = x + galley.size().x - lead + after;
        let down = galley.rows.first().map_or(0.0, |row| row.pos.y + row.row.glyphs.first().map_or(0.0, |glyph| glyph.pos.y));
        let at = pos2(self.stage.x + pixels.floor() / self.pixels_per_point, self.at(0.0, baseline).y - down);
        if let Some(halo) = halo {
            use std::hash::{Hash, Hasher};
            let mut key = std::hash::DefaultHasher::new();
            let cut = if most.is_finite() { galley.size().x } else { 0.0 };
            (text, set.face, set.size.to_bits(), set.spacing.to_bits(), set.even, quarter as u32, cut.to_bits()).hash(&mut key);
            // Where egui will put it: on the nearest pixel.
            let snapped = pos2((at.x * self.pixels_per_point).round(), (at.y * self.pixels_per_point).round()) / self.pixels_per_point;
            self.soft.borrow_mut().text(key.finish(), &galley, snapped, halo, Color32::from_white_alpha((self.fade * 255.0).round() as u8));
        }
        self.painter.galley(at, galley, self.tint(colour));
        end
    }

    /// Lettering cut into the metal: its lower edge catches no light.
    pub fn etched(&self, x: f32, baseline: f32, text: &str, set: Type, colour: Color32, shade: f32) -> f32 {
        self.text(x, baseline + 1.0, text, set, ink(0, 0, 0, shade));
        self.text(x, baseline, text, set, colour)
    }

    /// A window's legend, lit from behind on the window the keys act on.
    fn legend(&self, x: f32, baseline: f32, text: &str, set: Type, lit: bool) -> f32 {
        if !lit {
            return self.etched(x, baseline, text, set, ETCHED, 0.4);
        }
        self.text(x, baseline + 1.0, text, set, ink(0, 0, 0, 0.35));
        self.soften();
        self.glass(x, baseline, text, set, ETCHED_LIT, Halo::Lit)
    }
}

/// Where the dashes of a line `length` points long and `thick` wide begin and
/// end. It is how a page draws a dashed border: of the two numbers of dashes
/// that come near to gaps of twice its width, the one that comes nearer.
fn dashes_of(length: f32, thick: f32) -> impl Iterator<Item = (f32, f32)> {
    let (on, off) = (3.0 * thick, 2.0 * thick);
    let few = ((length + off) / (on + off)).floor().max(1.0);
    let gap_with = move |dashes: f32| if dashes > 1.0 { (length - dashes * on) / (dashes - 1.0) } else { f32::INFINITY };
    let (wide, narrow) = (gap_with(few), gap_with(few + 1.0));
    let (dashes, gap) = if narrow <= 0.0 || (wide - off).abs() < (narrow - off).abs() { (few, wide) } else { (few + 1.0, narrow) };
    (0..dashes as i32).map(move |n| if n == 0 { 0.0 } else { n as f32 * (on + gap) }).map(move |from| (from, (from + on).min(length)))
}

/// `text` laid out on one line, `lead` points in from its left, and cut with an
/// ellipsis where it would be wider than `most`; and the room to keep after
/// it.
fn lay(painter: &Painter, text: &str, set: Type, lead: f32, most: f32) -> (Arc<Galley>, f32) {
    let font_id = FontId::new(set.size, FontFamily::Name(set.face.into()));
    let mut job = LayoutJob::default();
    let format = TextFormat { font_id, color: Color32::PLACEHOLDER, extra_letter_spacing: set.spacing, ..Default::default() };
    let after = append(&mut job, text, set, lead, &format);
    job.wrap = egui::text::TextWrapping { max_width: most, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    (painter.layout_job(job), after + set.spacing)
}

/// How wide `text` is as `set`, on one line.
pub fn width(painter: &Painter, text: &str, set: Type) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let of = |text: &str| {
        let (galley, after) = lay(painter, text, set, 0.0, f32::INFINITY);
        galley.size().x + after
    };
    if has_signs(text, set) {
        return pieces(text).map(|(piece, sign)| sign.map_or_else(|| of(piece), |sign| set.size * sign.room + set.spacing)).sum();
    }
    of(text)
}

/// How wide words are at `size`, medium or semibold, as the face sets them:
/// what `console::Measure` asks for.
pub fn words_width(painter: &Painter, text: &str, size: f32, semibold: bool) -> f32 {
    width(painter, text, set(if semibold { WORD_SEMI } else { WORD }, size))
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
    /// How bright its screen is.
    pub level: Level,
}

impl Frame {
    pub const fn new(x: f32, y: f32, w: f32, h: f32, strip: f32) -> Frame {
        Frame { x, y, w, h, strip, level: Level::Normal }
    }

    /// The same, its screen as bright as `level`.
    pub const fn lit(self, level: Level) -> Frame {
        Frame { level, ..self }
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

/// The window's plate with its screen cut out of it (`plates`).
pub fn plate(pen: &Pen, frame: &Frame) {
    pen.plates.under(pen, frame);
    pen.windows.borrow_mut().push(*frame);
}

/// The lamp of a title strip: a dark slot, or lit on the window the keys act
/// on.
fn lamp(pen: &Pen, x: f32, y: f32, lit: bool) {
    if lit {
        pen.soften();
        pen.glow(x, y, 9.0, 4.0, 6.0, ink(150, 200, 255, 0.35));
        pen.glow(x, y, 9.0, 4.0, 2.5, ink(170, 215, 255, 0.8));
        pen.glow(x, y, 9.0, 4.0, 0.5, Color32::WHITE);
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
/// after the legend ends (the legend itself, or a note beside it); `sink` is
/// how much lower than usual the legend sits.
pub fn strip(pen: &Pen, frame: &Frame, legend: &str, code: &str, lit: bool, sink: f32) -> f32 {
    lamp(pen, frame.x + 26.0, frame.y + 10.5, lit);
    let end = pen.legend(frame.x + 48.0, frame.y + 17.0 + sink, &legend.to_uppercase(), LEGEND_LARGE, lit);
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
    pen.legend(frame.x + 46.0, frame.y + 15.0, &legend.to_uppercase(), LEGEND_SMALL, lit);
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
    let place = |p: [f32; 2]| pos2((p[0] + 6.0 + p[1] * lean + 2.0) * k, (p[1] + 2.0) * k);
    let mut left = 0.0;
    let mut figures = Vec::new();
    for c in time.chars() {
        let digit = c.to_digit(10);
        let bars: Vec<([Pos2; 6], bool)> = match digit {
            Some(digit) => digit_bars(0.0).into_iter().map(|(bar, corners)| (corners.map(place), BARS[digit as usize].contains(bar))).collect(),
            // The two dots, as bars whose sides are cut in two.
            None => [15.0, 35.0].map(|top| ([[3.0, top], [6.0, top], [9.0, top], [9.0, top + 6.0], [6.0, top + 6.0], [3.0, top + 6.0]].map(place), true)).to_vec(),
        };
        figures.push((digit.unwrap_or(10), pen.stage + vec2(x + left * k, y), bars));
        left += if digit.is_some() { 36.0 } else { 14.0 };
    }
    pen.soften();
    for (which, at, bars) in &figures {
        pen.soft.borrow_mut().figure(u64::from(*which), *at, || bars.iter().filter(|(_, lit)| *lit).map(|(corners, _)| *corners).collect());
    }
    for (_, at, bars) in figures {
        for (corners, lit) in bars {
            let corners = corners.iter().map(|corner| at + corner.to_vec2()).collect();
            pen.painter.add(Shape::convex_polygon(corners, if lit { ON } else { off }, Stroke::NONE));
        }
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

    /// A dashed line starts and ends on a dash, its gaps near two points; a
    /// very short one takes what is left.
    #[test]
    fn a_dashed_line_ends_on_a_dash() {
        for length in [10.0, 15.0, 94.0, 163.0, 974.0] {
            let dashes: Vec<_> = dashes_of(length, 1.0).collect();
            assert_eq!(dashes[0], (0.0, 3.0));
            assert!((dashes[dashes.len() - 1].1 - length).abs() < 0.01, "{length}: {dashes:?}");
            let near = if length > 20.0 { 1.5..=2.5 } else { 0.4..=4.0 };
            assert!(dashes.windows(2).all(|pair| near.contains(&(pair[1].0 - pair[0].1))), "{length}: {dashes:?}");
        }
        assert_eq!(dashes_of(2.0, 1.0).collect::<Vec<_>>(), [(0.0, 2.0)]);
        assert_eq!(dashes_of(3.0, 1.0).count(), 1);
        assert_eq!(dashes_of(203.0, 2.0).count(), 21, "as on the picture");
    }

    /// A line is as thick wherever it is, also in a window with a title bar or
    /// on another display, where a point is no whole number of pixels: none is
    /// missing, and none is twice as thick as the next. A line around a box
    /// ends where the box does.
    #[test]
    fn a_line_is_as_thick_everywhere() {
        let ctx = egui::Context::default();
        let plates = Rc::new(Plates::load(&ctx));
        for scale in [1.0, 2.0, 1001.0 / 1080.0, 900.0 / 1080.0, 768.0 / 1080.0, 1440.0 / 1080.0, 1.5] {
            let mut drawn: Vec<(f32, Rect)> = Vec::new();
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let screen = Rect::from_min_size(Pos2::ZERO, SIZE);
                let pen = Pen::new(ui.painter().with_clip_rect(Rect::EVERYTHING), screen, scale, Rc::default(), plates.clone());
                for n in 0..400 {
                    let at = n as f32 * 3.25;
                    for width in [1.0, 2.0] {
                        for rect in [pen.boxed(at, 10.0, width, 200.0), pen.boxed(10.0, at, 200.0, width)] {
                            let (thin, plain) = (rect.size().min_elem() * scale, pen.rect(rect.min.x, rect.min.y, 200.0, 200.0));
                            assert!((thin - (width * scale).round().max(1.0)).abs() < 0.01, "{thin} pixels at {at}, {scale} a point");
                            assert!(plain.min.distance(rect.min) < 1.0 / scale, "and where it belongs");
                        }
                    }
                }
                drawn.push((0.0, pen.rect(300.3, 200.7, 77.0, 41.0)));
                pen.inner_line(300.3, 200.7, 77.0, 41.0, 1.0, Color32::WHITE);
            });
            let outer = drawn[0].1;
            let lines: Vec<Rect> = output.shapes.iter().filter_map(|shape| if let Shape::Rect(rect) = &shape.shape { Some(rect.rect) } else { None }).filter(|rect| outer.expand(3.0).contains_rect(*rect)).collect();
            assert_eq!(lines.len(), 4, "{scale}");
            let around = lines.iter().fold(Rect::NOTHING, |all, line| all.union(*line));
            assert!(around.min.distance(outer.min) < 0.01 && around.max.distance(outer.max) < 0.01, "{around:?} is {outer:?}");
            assert!(lines.iter().all(|line| (line.size().min_elem() * scale - scale.round()).abs() < 0.01), "{scale}: {lines:?}");
        }
    }

    /// Centred, on whole pixels; at the design's size it is the window.
    #[test]
    fn the_stage_is_centred_on_whole_pixels() {
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), SIZE), 1.0), Rect::from_min_size(pos2(0.0, 0.0), SIZE));
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), vec2(2561.0, 1080.0)), 1.0).min, pos2(321.0, 0.0));
        assert_eq!(stage(Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1201.0)), 2.0).min, pos2(0.0, 60.5), "half a point is a pixel at 200 %");
    }
}

//! Kai's LEADLIGHT (DOCUMENTATION.md §14.18): TaskDeck as a Prairie School
//! art-glass window, the owner's picture the view through it. Free time is
//! clear glass; each planned thing is a piece of coloured glass held in brass
//! came; the cards, the panels, the keys and the clock are cut from the same
//! glass, held in the same came and lettered in the same faces. Gold is the
//! present, and only the present. The owner: "I actually kind of like
//! leadlight. I want to see it implemented."
//!
//! Its rules, as Kai wrote them first:
//! 1. The view comes first: panels and empty days are clear glass, barely
//!    tinted; nothing is opaque but small pieces (jewels, chips, keys, came).
//! 2. Everything is held by came: brass, lit along its middle, shared by
//!    neighbouring panes, so there are no gaps.
//! 3. Colour is glass lit from behind: the picture diffused under the
//!    glass's colour, a lighter core, edges darkening toward the came.
//! 4. Lettering is painted on glass: cream on darker glass, umber on cream.
//! 5. Gold is the present: today, the current hour, the clock's jewels.
//!
//! Everything is painted in the order of a window: the glass pieces, then
//! the came over them (verticals, then horizontals, then the joints), then
//! the lettering. The numbers are Kai's build spec's, for a screen of 1920
//! by 1080 points, measured from the regions' corners (`Regions`); the parts
//! are Kai's, under `images/skins/leadlight/` with their manifest.
//!
//! Faces: Della Respira (the inscriptions: the clock, the numbers, tracked
//! capitals) and News Cycle (reading), both under the OFL 1.1; the notes stay
//! in Fixedsys, as in every skin (Kai drew them in Courier Prime).

use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, CornerRadius, FontFamily, FontId, Galley, Mesh, Painter, Pos2, Rect, Shape, Vec2, pos2, vec2};

use super::images::{File, Images, Sheet, Slice};
use super::{Backdrop, Cards, Cells, Clock, FaceSet, Faces, Grid, Ink, Paint, Panels, Skin, TopBar, Weather};
use crate::initialization::{TrialGlow, TrialLayout, TrialSkin};

/// Lettering on darker glass.
pub const CREAM: Color32 = Color32::from_rgb(244, 234, 211);
/// Lettering that says less: a date, a count, the minutes.
pub const CREAM_DIM: Color32 = Color32::from_rgba_unmultiplied_const(244, 234, 211, 189);
/// Lettering that says least: what is past, a tag.
pub const CREAM_FAINT: Color32 = Color32::from_rgba_unmultiplied_const(244, 234, 211, 128);
/// Lettering on cream and gold.
pub const UMBER: Color32 = Color32::from_rgb(43, 31, 20);
/// The present: TODAY's ink.
pub const GOLD: Color32 = Color32::from_rgb(235, 199, 119);
/// The next month's numerals, on smoke.
const NEXT_MONTH: Color32 = Color32::from_rgb(232, 220, 192);

/// The glass of the app's six colour slots, from the calmest to the most
/// pressing, and the events': smoke, sage, moss, amber, gold-ruby, cobalt.
pub const PALETTE: [Color32; 6] = [
    Color32::from_rgb(110, 102, 92),
    Color32::from_rgb(74, 126, 100),
    Color32::from_rgb(124, 124, 46),
    Color32::from_rgb(186, 104, 38),
    Color32::from_rgb(172, 38, 54),
    Color32::from_rgb(50, 86, 166),
];

/// LEADLIGHT's measures: a sash's frame and its bottom rail, the came
/// between the calendar's panes, and the task list's head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    pub frame: f32,
    pub rail: f32,
    pub line: f32,
    pub head: f32,
}

pub static LEAD: Lead = Lead { frame: 7.0, rail: 12.0, line: 4.0, head: 38.0 };

/// The faces of the app's own text in LEADLIGHT (its dialogs, its lists):
/// News Cycle, at Kai's 16 for the names (15 here) and 13.5 in the cards (11
/// here). LEADLIGHT's own lettering names its faces at their sizes.
static FACES: FaceSet = FaceSet {
    reading: ("newscycle", include_bytes!("../../fonts/NewsCycle-Regular.ttf"), 16.0 / 15.0),
    cards: ("newscyclesm", include_bytes!("../../fonts/NewsCycle-Regular.ttf"), 13.5 / 11.0),
};

/// Kai's parts, as the manifest names them.
pub static FILES: &[File] = &[
    ("key_normal", include_bytes!("../../images/skins/leadlight/key_normal.png")),
    ("key_hover", include_bytes!("../../images/skins/leadlight/key_hover.png")),
    ("key_pressed", include_bytes!("../../images/skins/leadlight/key_pressed.png")),
    ("key_active", include_bytes!("../../images/skins/leadlight/key_active.png")),
    ("quit_normal", include_bytes!("../../images/skins/leadlight/quit_normal.png")),
    ("quit_hover", include_bytes!("../../images/skins/leadlight/quit_hover.png")),
    ("quit_pressed", include_bytes!("../../images/skins/leadlight/quit_pressed.png")),
    ("jewel_cream", include_bytes!("../../images/skins/leadlight/jewel_cream.png")),
    ("jewel_smoke", include_bytes!("../../images/skins/leadlight/jewel_smoke.png")),
    ("jewel_gold", include_bytes!("../../images/skins/leadlight/jewel_gold.png")),
    ("chip_due", include_bytes!("../../images/skins/leadlight/chip_due.png")),
    ("chip_overdue", include_bytes!("../../images/skins/leadlight/chip_overdue.png")),
    ("plaque_more", include_bytes!("../../images/skins/leadlight/plaque_more.png")),
    ("clock_frame", include_bytes!("../../images/skins/leadlight/clock_frame.png")),
    ("roundel", include_bytes!("../../images/skins/leadlight/roundel.png")),
    ("stations", include_bytes!("../../images/skins/leadlight/stations.png")),
    ("wx28", include_bytes!("../../images/skins/leadlight/wx28.png")),
    ("wx24", include_bytes!("../../images/skins/leadlight/wx24.png")),
    ("joints", include_bytes!("../../images/skins/leadlight/joints.png")),
    ("opal_core", include_bytes!("../../images/skins/leadlight/opal_core.png")),
    ("opal_edge", include_bytes!("../../images/skins/leadlight/opal_edge.png")),
    ("tile_drawn", include_bytes!("../../images/skins/leadlight/tile_drawn.png")),
    ("tile_wisps", include_bytes!("../../images/skins/leadlight/tile_wisps.png")),
    ("tile_reed", include_bytes!("../../images/skins/leadlight/tile_reed.png")),
    ("tile_hammer", include_bytes!("../../images/skins/leadlight/tile_hammer.png")),
];

const fn slice(image: &'static str, insets: [f32; 4]) -> Slice {
    Slice { image, insets }
}

const fn sheet(image: &'static str, cell: [f32; 2]) -> Sheet {
    Sheet { image, cell }
}

/// The honey keys: at rest, hovered, pressed, and the view that is open.
static KEYS: [Slice; 4] = [
    slice("key_normal", [6.0; 4]),
    slice("key_hover", [6.0; 4]),
    slice("key_pressed", [6.0; 4]),
    slice("key_active", [6.0; 4]),
];
/// Quit's ruby: at rest, hovered, pressed.
static QUIT: [Slice; 3] = [slice("quit_normal", [6.0; 4]), slice("quit_hover", [6.0; 4]), slice("quit_pressed", [6.0; 4])];
static JEWEL_CREAM: Slice = slice("jewel_cream", [6.0; 4]);
static JEWEL_SMOKE: Slice = slice("jewel_smoke", [6.0; 4]);
static JEWEL_GOLD: Slice = slice("jewel_gold", [6.0; 4]);
static CHIP_DUE: Slice = slice("chip_due", [6.0; 4]);
static CHIP_OVERDUE: Slice = slice("chip_overdue", [6.0; 4]);
static PLAQUE: Slice = slice("plaque_more", [6.0, 8.0, 6.0, 8.0]);
static CLOCK_FRAME: Slice = slice("clock_frame", [26.0, 26.0, 29.0, 26.0]);
static OPAL_EDGE: Slice = slice("opal_edge", [10.0; 4]);
static ROUNDEL: Sheet = sheet("roundel", [20.0, 20.0]);
static STATIONS: Sheet = sheet("stations", [20.0, 20.0]);
static WX28: Sheet = sheet("wx28", [28.0, 28.0]);
static WX24: Sheet = sheet("wx24", [24.0, 24.0]);
static JOINTS: Sheet = sheet("joints", [12.0, 12.0]);
static OPAL_CORE: Sheet = sheet("opal_core", [64.0, 64.0]);

/// The skies of `wx28` and `wx24`, cell by cell, by the app's names for them
/// (`weather::sky_symbol`).
pub const SKIES: [&str; 28] = [
    "01d", "01n", "02d", "02n", "03d", "03n", "04", "15", "46", "09", "10", "47", "48", "49", "13", "50", "40d", "40n", "05d", "05n", "41d",
    "41n", "44d", "44n", "45d", "45n", "22", "11",
];

/// LEADLIGHT: drawn for layout A, the weather a frieze across the calendar's
/// head, the panes 168 by 180 sharing their came. Its halos are Kai's:
/// the strong ring, always.
pub static LEADLIGHT: Skin = Skin {
    id: TrialSkin::Leadlight,
    ink: Ink::Of(CREAM),
    paint: Paint::AsIs,
    backdrop: Backdrop::Photo,
    top_bar: TopBar::Leaded(&LEAD),
    clock: Clock::Leaded(&LEAD),
    panels: Panels::Sashes(&LEAD),
    cards: Cards::Leaded(&LEAD),
    cells: Cells::Leaded(&LEAD),
    weather: Weather::Frieze(&LEAD),
    faces: Faces::Set(&FACES),
    glow: Some(TrialGlow::Strong),
    layout: Some(TrialLayout::A),
    files: FILES,
    // The calendar steps a cell's width and the gap less 4 (a day's inner
    // margin, 12, given back less egui's item spacing, 8), so Kai's 4-point
    // came between panes is a gap of 8 across; down, the gap is as given.
    grid: Grid { cell: [CELL[0], CELL[1]], gap: [8.0, 4.0] },
    palette: Some(PALETTE),
    own_screen: false,
};

/// A day pane, and the pitch of the calendar's columns and rows.
pub const CELL: [f32; 2] = [168.0, 180.0];
pub const PITCH: [f32; 2] = [172.0, 184.0];

/// The sashes' outer widths, their margin from the screen's edges, and
/// where they start under the transom.
pub const TASKS_WIDTH: f32 = 272.0;
pub const RIGHT_WIDTH: f32 = 396.0;
pub const CALENDAR_WIDTH: f32 = 1214.0;
const EDGE: f32 = 8.0;
const SASH_TOP: f32 = 50.0;
const SASH_BOTTOM: f32 = 6.0;
/// The clock's light, and where the right light starts under it.
pub const CLOCK_SIZE: [f32; 2] = [396.0, 140.0];
const RIGHT_TOP: f32 = 150.0;
/// The transom's frame and its keys' height and came.
pub const TRANSOM_FRAME: f32 = 6.0;
pub const KEY_HEIGHT: f32 = 28.0;
pub const KEY_CAME: f32 = 4.0;

/// Where LEADLIGHT's panels are on `screen`: the transom of keys, the
/// clock's light, and the three sashes, each by its outer edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    pub transom: Rect,
    pub clock: Rect,
    pub tasks: Rect,
    pub calendar: Rect,
    pub right: Rect,
}

impl Regions {
    pub fn of(screen: Rect) -> Regions {
        let clock = Rect::from_min_size(pos2(screen.right() - EDGE - CLOCK_SIZE[0], screen.top() + 4.0), Vec2::from(CLOCK_SIZE));
        let transom = Rect::from_min_max(pos2(screen.left() + EDGE, screen.top() + 4.0), pos2(clock.left() - 16.0, screen.top() + 44.0));
        let tasks = Rect::from_min_max(pos2(screen.left() + EDGE, screen.top() + SASH_TOP), pos2(screen.left() + EDGE + TASKS_WIDTH, screen.bottom() - SASH_BOTTOM));
        let right = Rect::from_min_max(pos2(clock.left(), screen.top() + RIGHT_TOP), pos2(clock.right(), screen.bottom() - SASH_BOTTOM));
        let room = right.left() - tasks.right() - CALENDAR_WIDTH;
        let left = (tasks.right() + (room / 2.0).max(0.0)).round();
        let calendar = Rect::from_min_max(pos2(left, tasks.top()), pos2(left + CALENDAR_WIDTH, tasks.bottom()));
        Regions { transom, clock, tasks, calendar, right }
    }

    /// The left edges of the calendar's six day lines, the came between its
    /// columns, at rest.
    pub fn day_lines(&self) -> [f32; 6] {
        let first = self.calendar.left() + LEAD.frame + CELL[0];
        std::array::from_fn(|i| first + PITCH[0] * i as f32)
    }
}

/// The inside of a sash at `rect`, its outer edge.
pub fn interior(rect: Rect) -> Rect {
    Rect::from_min_max(rect.min + vec2(LEAD.frame, LEAD.frame), pos2(rect.right() - LEAD.frame, rect.bottom() - LEAD.rail))
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn alpha(a: f32) -> u8 {
    (a * 255.0).round().clamp(0.0, 255.0) as u8
}

/// `c` with its alpha `a` (0 to 1).
fn at_alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    rgba(r, g, b, alpha(a))
}

/// `c`·`k`: each channel multiplied by `k`.
fn scaled(c: Color32, k: f32) -> Color32 {
    let s = |v: u8| (f32::from(v) * k).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(s(c.r()), s(c.g()), s(c.b()))
}

/// lift(`c`, `k`): each channel `k` of the way toward white.
pub fn lift(c: Color32, k: f32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let s = |v: u8| (f32::from(v) + (255.0 - f32::from(v)) * k).round().clamp(0.0, 255.0) as u8;
    rgba(s(r), s(g), s(b), a)
}

fn fill(rect: Rect, color: Color32) -> Shape {
    Shape::rect_filled(rect, CornerRadius::ZERO, color)
}

/// A rectangle whose colour runs from `top` to `bottom`.
fn gradient(rect: Rect, top: Color32, bottom: Color32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// A came's metal: brass; gilt for today; lit for the hovered day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Brass,
    Gilt,
    Lit,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// A came's profile across it, as Kai's stops: lit along its middle from
/// above, dark at both edges; down a horizontal came and across a vertical.
fn stops(tone: Tone, horizontal: bool) -> &'static [(f32, Color32)] {
    const BRASS_H: [(f32, Color32); 6] =
        [(0.0, hex(0x1D140A)), (0.22, hex(0x5A4628)), (0.44, hex(0xB39465)), (0.60, hex(0x7B603A)), (0.84, hex(0x3B2D19)), (1.0, hex(0x170F07))];
    const BRASS_V: [(f32, Color32); 5] = [(0.0, hex(0x1D140A)), (0.24, hex(0x5E4A2B)), (0.46, hex(0xA1845A)), (0.64, hex(0x6A5333)), (1.0, hex(0x170F07))];
    const GILT_H: [(f32, Color32); 5] = [(0.0, hex(0x4A3209)), (0.28, hex(0xB8862E)), (0.45, hex(0xFBE2A0)), (0.62, hex(0xD09D40)), (1.0, hex(0x4A3209))];
    const GILT_V: [(f32, Color32); 5] = [(0.0, hex(0x4A3209)), (0.28, hex(0xB8862E)), (0.45, hex(0xF4D690)), (0.62, hex(0xC89538)), (1.0, hex(0x4A3209))];
    const LIT_H: [(f32, Color32); 4] = [(0.0, hex(0x5A4A36)), (0.40, hex(0xF6EAD0)), (0.65, hex(0xCDB98F)), (1.0, hex(0x4A3C2A))];
    const LIT_V: [(f32, Color32); 4] = [(0.0, hex(0x5A4A36)), (0.40, hex(0xF0E2C4)), (0.65, hex(0xC8B48A)), (1.0, hex(0x4A3C2A))];
    match (tone, horizontal) {
        (Tone::Brass, true) => &BRASS_H,
        (Tone::Brass, false) => &BRASS_V,
        (Tone::Gilt, true) => &GILT_H,
        (Tone::Gilt, false) => &GILT_V,
        (Tone::Lit, true) => &LIT_H,
        (Tone::Lit, false) => &LIT_V,
    }
}

/// A day jewel's glass: this month's cream, the next month's smoke, today's gold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jewel {
    Cream,
    Smoke,
    Gold,
}

/// What the glass is made with: Kai's parts, when they are loaded; the
/// app's frost, the photograph diffused at a rect; and how far a calendar
/// row has faded in (1: all the way).
pub struct Kit<'a> {
    pub images: Option<&'a Images>,
    pub frost: &'a dyn Fn(Rect) -> Shape,
    pub fade: f32,
}

/// No frost: for glass that needs none (heads, keys).
pub fn no_frost(_: Rect) -> Shape {
    Shape::Noop
}

impl<'a> Kit<'a> {
    pub fn new(images: Option<&'a Images>, frost: &'a dyn Fn(Rect) -> Shape) -> Kit<'a> {
        Kit { images, frost, fade: 1.0 }
    }

    /// The same, faded to `fade`.
    pub fn faded(&self, fade: f32) -> Kit<'a> {
        Kit { images: self.images, frost: self.frost, fade: fade.clamp(0.0, 1.0) }
    }

    /// `c` as the fade has it.
    fn c(&self, c: Color32) -> Color32 {
        if self.fade >= 1.0 { c } else { c.gamma_multiply(self.fade) }
    }

    fn frosted(&self, rect: Rect) -> Shape {
        match (self.frost)(rect) {
            Shape::Rect(mut r) => {
                r.fill = self.c(r.fill);
                Shape::Rect(r)
            }
            other if self.fade >= 1.0 => other,
            _ => Shape::Noop,
        }
    }

    /// A tile repeated under `rect`, anchored to the screen, shifted by `offset`.
    fn tile(&self, image: &str, rect: Rect, offset: Vec2) -> Shape {
        self.images.map_or(Shape::Noop, |images| images.tile(image, rect, offset, self.c(Color32::WHITE)))
    }

    /// The wisps of an opalescent piece at `rect`: each piece's start at an
    /// offset of its own, so neighbours do not repeat.
    fn wisps(&self, rect: Rect) -> Shape {
        let (x, y) = (rect.left().round() as i64, rect.top().round() as i64);
        let offset = vec2((7 * x + 3 * y).rem_euclid(256) as f32, (5 * y + x).rem_euclid(256) as f32);
        self.tile("tile_wisps", rect, offset)
    }

    /// The light along the top of a piece: the top 40 % of it, warm white
    /// at its edge to nothing.
    fn sheen(&self, rect: Rect) -> Shape {
        let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + rect.height() * 0.4));
        gradient(top, self.c(rgba(255, 236, 200, 15)), Color32::TRANSPARENT)
    }

    /// A nine-slice part over `rect`, as it is.
    pub fn part(&self, slice: &Slice, rect: Rect) -> Shape {
        self.images.map_or(Shape::Noop, |images| images.nine(slice, rect, self.c(Color32::WHITE)))
    }

    /// Clear glass at `a`: a faint warm smoke, the room's light, the drawn
    /// glass's texture, the sheen.
    pub fn clear(&self, rect: Rect, a: f32) -> Vec<Shape> {
        vec![fill(rect, self.c(rgba(30, 20, 10, alpha(a)))), fill(rect, self.c(rgba(255, 214, 150, 9))), self.tile("tile_drawn", rect, Vec2::ZERO), self.sheen(rect)]
    }

    /// Smoked glass at `a`, for lettering.
    pub fn smoke(&self, rect: Rect, a: f32) -> Vec<Shape> {
        vec![fill(rect, self.c(rgba(24, 16, 9, alpha(a)))), self.tile("tile_drawn", rect, Vec2::ZERO), self.sheen(rect)]
    }

    /// Opalescent glass of `colour` at `a`, its core lifted `k` toward white:
    /// the frost under it, the colour running down to 72 % of itself, the
    /// core, the hammered and the wisped textures, the edge darkening toward
    /// the came.
    pub fn opal(&self, rect: Rect, colour: Color32, a: f32, k: f32) -> Vec<Shape> {
        let mut shapes = vec![self.frosted(rect), gradient(rect, self.c(at_alpha(colour, a)), self.c(at_alpha(scaled(colour, 0.72), a)))];
        if let Some(images) = self.images {
            shapes.push(images.sprite(&OPAL_CORE, 0, 0, rect, self.c(lift(colour, k))));
            shapes.push(self.tile("tile_hammer", rect, Vec2::ZERO));
            shapes.push(self.wisps(rect));
            shapes.push(images.nine(&OPAL_EDGE, rect, self.c(scaled(colour, 0.32))));
        }
        shapes
    }

    /// Reeded glass at `a` (a feed's name piece): the frost, a smoke, the reeds.
    pub fn reed(&self, rect: Rect, a: f32) -> Vec<Shape> {
        vec![self.frosted(rect), fill(rect, self.c(rgba(30, 21, 12, alpha(a)))), self.tile("tile_reed", rect, Vec2::ZERO), self.sheen(rect)]
    }

    /// A jewel's glass over `rect`.
    pub fn jewel(&self, rect: Rect, kind: Jewel) -> Vec<Shape> {
        let slice = match kind {
            Jewel::Cream => &JEWEL_CREAM,
            Jewel::Smoke => &JEWEL_SMOKE,
            Jewel::Gold => &JEWEL_GOLD,
        };
        match self.images {
            Some(_) => vec![self.part(slice, rect), self.wisps(rect)],
            None => vec![fill(
                rect,
                self.c(match kind {
                    Jewel::Cream => rgba(232, 220, 192, 240),
                    Jewel::Smoke => rgba(92, 84, 76, 230),
                    Jewel::Gold => rgba(214, 170, 82, 255),
                }),
            )],
        }
    }

    /// The hovered day's clear glass, lit.
    pub fn lit(&self, rect: Rect) -> Vec<Shape> {
        let mut shapes = vec![fill(rect, self.c(rgba(236, 220, 186, 41)))];
        if let Some(images) = self.images {
            shapes.push(images.sprite(&OPAL_CORE, 0, 0, rect, self.c(rgba(255, 240, 205, 57))));
        }
        shapes.push(self.wisps(rect));
        shapes.push(self.sheen(rect));
        shapes
    }

    fn came(&self, rect: Rect, tone: Tone, horizontal: bool) -> Shape {
        let mut mesh = Mesh::default();
        for (i, &(t, c)) in stops(tone, horizontal).iter().enumerate() {
            let c = self.c(c);
            if horizontal {
                let y = rect.top() + t * rect.height();
                mesh.colored_vertex(pos2(rect.left(), y), c);
                mesh.colored_vertex(pos2(rect.right(), y), c);
            } else {
                let x = rect.left() + t * rect.width();
                mesh.colored_vertex(pos2(x, rect.top()), c);
                mesh.colored_vertex(pos2(x, rect.bottom()), c);
            }
            if i > 0 {
                let k = 2 * i as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        Shape::mesh(mesh)
    }

    /// A horizontal came over `x0..x1`, its top edge at `y`, `width` thick.
    pub fn came_h(&self, x0: f32, x1: f32, y: f32, width: f32, tone: Tone) -> Shape {
        self.came(Rect::from_min_max(pos2(x0, y), pos2(x1, y + width)), tone, true)
    }

    /// A vertical came over `y0..y1`, its left edge at `x`, `width` thick.
    pub fn came_v(&self, x: f32, y0: f32, y1: f32, width: f32, tone: Tone) -> Shape {
        self.came(Rect::from_min_max(pos2(x, y0), pos2(x + width, y1)), tone, false)
    }

    /// A box of came `width` thick, its outer edge at `rect`: the sides,
    /// then the top and bottom over them.
    pub fn came_box(&self, rect: Rect, width: f32, tone: Tone) -> Vec<Shape> {
        vec![
            self.came_v(rect.left(), rect.top(), rect.bottom(), width, tone),
            self.came_v(rect.right() - width, rect.top(), rect.bottom(), width, tone),
            self.came_h(rect.left(), rect.right(), rect.top(), width, tone),
            self.came_h(rect.left(), rect.right(), rect.bottom() - width, width, tone),
        ]
    }

    /// A solder joint where came crosses, centred on `at`, `r` across.
    pub fn joint(&self, at: Pos2, r: f32, tone: Tone) -> Shape {
        let column = match tone {
            Tone::Brass => 0,
            Tone::Gilt => 1,
            Tone::Lit => 2,
        };
        self.images.map_or(Shape::Noop, |images| images.sprite(&JOINTS, column, 0, Rect::from_center_size(at, vec2(2.0 * r, 1.72 * r)), self.c(Color32::WHITE)))
    }

    /// The cell of `sheet` at `column` over `rect`, tinted.
    fn sprite(&self, sheet: &Sheet, column: usize, rect: Rect, tint: Color32) -> Shape {
        self.images.map_or(Shape::Noop, |images| images.sprite(sheet, column, 0, rect, self.c(tint)))
    }
}

/// A sash's frame, its outer edge at `rect`: came 7 wide at its top and
/// sides, the bottom rail 12. The sides first, then the rails over them.
pub fn sash_frame(kit: &Kit, rect: Rect) -> Vec<Shape> {
    let rect = Rect::from_min_max(rect.min.round(), rect.max.round());
    vec![
        kit.came_v(rect.left(), rect.top(), rect.bottom(), LEAD.frame, Tone::Brass),
        kit.came_v(rect.right() - LEAD.frame, rect.top(), rect.bottom(), LEAD.frame, Tone::Brass),
        kit.came_h(rect.left(), rect.right(), rect.top(), LEAD.frame, Tone::Brass),
        kit.came_h(rect.left(), rect.right(), rect.bottom() - LEAD.rail, LEAD.rail, Tone::Brass),
    ]
}

// ---- Lettering ----

fn della(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("della".into()))
}

fn news(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("news".into()))
}

fn news_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("newsb".into()))
}

/// The halo behind lettering: Kai's two blurs as the app's strong ring, in
/// a near-black brown; the short one for keys and small heads; none for
/// umber on cream or gold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Halo {
    None,
    Short,
    Full,
}

/// Where a line of lettering is set from `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Left,
    Centre,
    Right,
}

/// `text` laid out in `font` and `color`, `tracking` apart; with `wrap`,
/// wrapped at its width to at most its rows of its pitch, cut with an
/// ellipsis.
fn lay(painter: &Painter, text: &str, font: FontId, color: Color32, tracking: f32, wrap: Option<(f32, usize, f32)>) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    let line_height = wrap.map(|(_, _, pitch)| pitch);
    job.append(text, 0.0, TextFormat { font_id: font, color, extra_letter_spacing: tracking, line_height, ..Default::default() });
    if let Some((width, rows, _)) = wrap {
        job.wrap = TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
    }
    painter.layout_job(job)
}

/// The first baseline of `galley`, from its top.
fn baseline(galley: &Galley) -> f32 {
    galley.rows.first().map_or(0.0, |row| row.pos.y + row.row.glyphs.first().map_or(row.row.size.y * 0.8, |glyph| glyph.pos.y))
}

/// `galley` set from `x` with its first baseline at `b`, its halo behind it.
fn put(painter: &Painter, galley: Arc<Galley>, x: f32, b: f32, set: Set, halo: Halo, fade: f32) -> Rect {
    let width = galley.size().x;
    let left = match set {
        Set::Left => x,
        Set::Centre => x - width / 2.0,
        Set::Right => x - width,
    };
    let at = pos2(left, b - baseline(&galley));
    let ring = |a: u8| rgba(12, 7, 2, (f32::from(a) * fade).round() as u8);
    match halo {
        Halo::None => {}
        Halo::Full => {
            for &(dx, dy, a) in crate::glow::stamps(TrialGlow::Strong) {
                painter.galley_with_override_text_color(at + vec2(dx, dy), galley.clone(), ring(a));
            }
        }
        Halo::Short => {
            const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (D, D), (-D, D), (D, -D), (-D, -D)] {
                painter.galley_with_override_text_color(at + vec2(dx, dy), galley.clone(), ring(60));
            }
            painter.galley_with_override_text_color(at + vec2(0.0, 1.0), galley.clone(), ring(128));
        }
    }
    let rect = Rect::from_min_size(at, galley.size());
    painter.galley(at, galley, Color32::WHITE);
    rect
}

fn faded(c: Color32, fade: f32) -> Color32 {
    if fade >= 1.0 { c } else { c.gamma_multiply(fade) }
}

/// One line of lettering, laid out and set in one go.
#[allow(clippy::too_many_arguments)]
fn letter(painter: &Painter, text: &str, font: FontId, color: Color32, tracking: f32, x: f32, b: f32, set: Set, halo: Halo, fade: f32) -> Rect {
    let galley = lay(painter, text, font, faded(color, fade), tracking, None);
    put(painter, galley, x, b, set, halo, fade)
}

// ---- The transom and its keys ----

/// A key's width for `label`: its tracked capitals and 38 points of glass.
pub fn key_width(painter: &Painter, label: &str) -> f32 {
    (lay(painter, &label.to_uppercase(), della(14.5), CREAM, 2.4, None).size().x + 38.0).round()
}

/// A key at `rect`: honey glass (ruby for Quit) by its state, the frost
/// under it, the wisps over it.
pub fn key_shapes(kit: &Kit, rect: Rect, quit: bool, hovered: bool, pressed: bool, active: bool) -> Vec<Shape> {
    let slice = match (quit, pressed, active, hovered) {
        (true, true, _, _) => &QUIT[2],
        (true, _, _, true) => &QUIT[1],
        (true, ..) => &QUIT[0],
        (false, true, _, _) => &KEYS[2],
        (false, _, true, _) => &KEYS[3],
        (false, _, _, true) => &KEYS[1],
        (false, ..) => &KEYS[0],
    };
    vec![kit.frosted(rect), kit.part(slice, rect), kit.wisps(rect)]
}

/// A key's label: tracked capitals in cream, centred, sunk a point when pressed.
pub fn key_label(painter: &Painter, rect: Rect, label: &str, pressed: bool) {
    let b = rect.top() + 23.5 + if pressed { 1.0 } else { 0.0 };
    letter(painter, &label.to_uppercase(), della(14.5), CREAM, 2.4, rect.center().x + 1.2, b, Set::Centre, Halo::Short, 1.0);
}

/// The transom at `rect` (its outer edge), behind the keys: clear lights
/// from the last key to Quit, standing on the calendar's day lines, a came
/// after each key and before Quit, and the frame.
pub fn transom_shapes(kit: &Kit, rect: Rect, keys: &[Rect], quit: Option<Rect>, day_lines: &[f32]) -> Vec<Shape> {
    let inner = rect.shrink(TRANSOM_FRAME);
    let start = keys.iter().map(|k| k.right() + KEY_CAME).fold(inner.left(), f32::max);
    let end = quit.map_or(inner.right(), |q| q.left() - KEY_CAME);
    let mut shapes = Vec::new();
    if end > start {
        shapes.extend(kit.clear(Rect::from_min_max(pos2(start, inner.top()), pos2(end, inner.bottom())), 0.08));
    }
    let mut bars: Vec<f32> = keys.iter().map(|k| k.right()).collect();
    if let Some(q) = quit {
        bars.push(q.left() - KEY_CAME);
    }
    bars.extend(day_lines.iter().copied().filter(|&x| x > start + 40.0 && x + KEY_CAME < end - 40.0));
    for x in bars {
        shapes.push(kit.came_v(x, inner.top(), inner.bottom(), KEY_CAME, Tone::Brass));
    }
    shapes.extend(kit.came_box(rect, TRANSOM_FRAME, Tone::Brass));
    shapes
}

// ---- The clock ----

/// The clock's light at `rect`: the frame with its band and gold jewels,
/// the time large and right-aligned (so the date stays put), a came, the
/// weekday and the date.
pub fn paint_clock(kit: &Kit, painter: &Painter, rect: Rect, time: &str, weekday: &str, date: &str) {
    let (x, y) = (rect.left(), rect.top());
    match kit.images {
        Some(_) => {
            painter.add(kit.part(&CLOCK_FRAME, rect));
        }
        None => {
            painter.extend(kit.smoke(rect, 0.42));
            painter.extend(kit.came_box(rect, LEAD.frame, Tone::Brass));
        }
    }
    painter.add(kit.came_v(x + 213.0, y + 19.0, y + 118.0, 3.0, Tone::Brass));
    letter(painter, time, della(86.0), CREAM, -1.0, x + 199.0, y + 105.2, Set::Right, Halo::Full, 1.0);
    letter(painter, weekday, della(27.0), CREAM, 0.0, x + 227.0, y + 65.0, Set::Left, Halo::Full, 1.0);
    letter(painter, date, della(17.0), CREAM_DIM, 0.0, x + 228.0, y + 91.2, Set::Left, Halo::Full, 1.0);
}

// ---- Heads ----

/// A head strip at `rect` (smoked glass at `a`): `title` in tracked
/// capitals at its left with its baseline `b` from the top, and the came
/// under it, `line` thick.
fn head(kit: &Kit, painter: &Painter, rect: Rect, a: f32, title: &str, line: f32, b: f32) {
    painter.extend(kit.smoke(rect, a));
    painter.add(kit.came_h(rect.left(), rect.right(), rect.bottom(), line, Tone::Brass));
    letter(painter, &title.to_uppercase(), della(15.0), CREAM, 4.0, rect.left() + 13.0, rect.top() + b, Set::Left, Halo::Short, 1.0);
}

/// The task list's sash at `rect` (its outer edge), under its rows: the
/// frame, its head (TASKS and the count), and clear glass under the last row
/// from `rows_bottom`.
pub fn list_shapes(kit: &Kit, painter: &Painter, rect: Rect, count: usize, rows_bottom: f32) {
    let inside = interior(rect);
    let head_rect = Rect::from_min_size(inside.min, vec2(inside.width(), LEAD.head));
    head(kit, painter, head_rect, 0.34, "Tasks", LEAD.line, 28.1);
    letter(painter, &count.to_string(), della(19.0), CREAM_DIM, 0.0, inside.right() - 14.0, head_rect.top() + 29.4, Set::Right, Halo::Full, 1.0);
    let below = rows_bottom.max(head_rect.bottom() + LEAD.line);
    if below < inside.bottom() {
        painter.extend(kit.clear(Rect::from_min_max(pos2(inside.left(), below), inside.max), 0.08));
    }
    painter.extend(sash_frame(kit, rect));
}

// ---- The task list ----

/// A task row's height on the list: 56 points of glass and the came under it.
pub const TASK_ROW: f32 = 60.0;

/// A task on the list at `rect` (`TASK_ROW` high, the list's width): an
/// opal band in `colour`, a came, the name on smoked glass in at most two
/// lines, a came, and the chip's cell: a due time on cream glass, overdue on
/// ruby, an estimate ("≈ 4h") or nothing on smoke. While `hovered` the cell
/// is left clear for the row's buttons. Returns the glass's rect.
pub fn task_row(kit: &Kit, painter: &Painter, rect: Rect, name: &str, colour: Color32, chip: Option<&str>, hovered: bool) -> Rect {
    let rect = Rect::from_min_size(rect.min.round(), rect.size());
    let glass = Rect::from_min_size(rect.min, vec2(rect.width(), TASK_ROW - LEAD.line));
    let band = Rect::from_min_size(glass.min, vec2(10.0, glass.height()));
    let cell = Rect::from_min_max(pos2(glass.right() - 50.0, glass.top()), glass.max);
    let piece = Rect::from_min_max(pos2(band.right() + 3.0, glass.top()), pos2(cell.left() - 3.0, glass.bottom()));
    painter.extend(kit.opal(band, colour, 0.95, 0.38));
    painter.extend(kit.smoke(piece, 0.34));
    let chip = if hovered { None } else { chip };
    match chip {
        Some("overdue") => {
            painter.add(kit.frosted(cell));
            painter.add(kit.part(&CHIP_OVERDUE, cell));
            painter.add(kit.wisps(cell));
        }
        Some(due) if !due.starts_with('~') => {
            painter.add(kit.part(&CHIP_DUE, cell));
            painter.add(kit.wisps(cell));
        }
        _ => painter.extend(kit.smoke(cell, 0.26)),
    }
    painter.add(kit.came_v(band.right(), glass.top(), glass.bottom(), 3.0, Tone::Brass));
    painter.add(kit.came_v(cell.left() - 3.0, glass.top(), glass.bottom(), 3.0, Tone::Brass));
    painter.add(kit.came_h(rect.left(), rect.right(), glass.bottom(), LEAD.line, Tone::Brass));
    painter.add(kit.joint(pos2(band.right() + 1.5, glass.bottom() + 2.0), 3.2, Tone::Brass));
    painter.add(kit.joint(pos2(cell.left() - 1.5, glass.bottom() + 2.0), 3.2, Tone::Brass));
    // The name: two rows of 19 at most; one row sits in the middle.
    let galley = lay(painter, name, news(16.0), CREAM, 0.0, Some((piece.width() - 20.0, 2, 19.0)));
    let first = if galley.rows.len() > 1 { glass.top() + 26.45 } else { glass.top() + 35.95 };
    put(painter, galley, piece.left() + 10.0, first, Set::Left, Halo::Full, 1.0);
    match chip {
        Some("overdue") => {
            letter(painter, "overdue", news_bold(12.0), CREAM, 0.2, cell.center().x, glass.top() + 36.1, Set::Centre, Halo::None, 1.0);
        }
        Some(estimate) if estimate.starts_with('~') => {
            let words = format!("≈ {}", estimate.trim_start_matches('~'));
            letter(painter, &words, news(15.0), CREAM_DIM, 0.0, cell.center().x, glass.top() + 38.9, Set::Centre, Halo::Full, 1.0);
        }
        Some(due) => {
            letter(painter, due, della(20.0), UMBER, 0.0, cell.center().x, glass.top() + 38.4, Set::Centre, Halo::None, 1.0);
        }
        None => {}
    }
    glass
}

// ---- The calendar ----

/// One day of the weather frieze: its weekday, its word ("today"), and its
/// twelve two-hour slots (the time, the temperature, the forecast's code,
/// whether it is day).
pub struct FriezeDay<'a> {
    pub weekday: &'a str,
    pub word: &'a str,
    pub slots: &'a [(String, f64, i32, bool)],
}

/// The frieze's height, from the calendar's inside top to the weekday band:
/// its head strip and came, its lights, and the came under them.
pub const FRIEZE: f32 = 95.0;

/// The weather frieze across the calendar's head at `rect` (`FRIEZE` high,
/// the calendar's inside width): the head strip with each day's name, a
/// light for each two hours of each day, the hour now on gold glass and the
/// hours gone on darker glass, the leaded sky and the temperature in one
/// column; the came round them. `now` is the slot of today's hour.
pub fn frieze(kit: &Kit, painter: &Painter, rect: Rect, days: &[FriezeDay; 2], now: Option<usize>, broken: bool) {
    let (left, top) = (rect.left(), rect.top());
    let half = (rect.width() - LEAD.line) / 2.0;
    let strip = Rect::from_min_size(rect.min, vec2(rect.width(), 18.0));
    painter.extend(kit.smoke(strip, 0.30));
    let lights = Rect::from_min_max(pos2(left, top + 21.0), pos2(rect.right(), top + 89.0));
    // The lights: x of light i of day n.
    let x_of = |n: usize, i: usize| {
        let start = left + n as f32 * (half + LEAD.line);
        if i == 12 { start + half } else { (start + half / 12.0 * i as f32).round() }
    };
    let mut lettering = Vec::new();
    for (n, day) in days.iter().enumerate() {
        for i in 0..12 {
            let light = Rect::from_min_max(pos2(x_of(n, i), lights.top()), pos2(x_of(n, i + 1), lights.bottom()));
            let is_now = n == 0 && now == Some(i);
            let past = n == 0 && now.is_some_and(|now| i < now);
            if is_now {
                painter.add(kit.part(&JEWEL_GOLD, light));
                painter.add(kit.wisps(light));
            } else if past {
                painter.extend(kit.smoke(light, 0.30));
            } else {
                painter.extend(kit.clear(light, 0.16));
            }
            if let Some(slot) = day.slots.get(i).filter(|_| !broken) {
                lettering.push((light, slot, is_now, past));
            }
        }
    }
    // The came: the slots' lines, the line between the days, the head's
    // line, the line under the frieze.
    for n in 0..2 {
        for i in 1..12 {
            painter.add(kit.came_v(x_of(n, i) - 1.0, lights.top(), lights.bottom(), 2.0, Tone::Brass));
        }
    }
    painter.add(kit.came_v(left + half, strip.top(), lights.bottom(), LEAD.line, Tone::Brass));
    painter.add(kit.came_h(left, rect.right(), strip.bottom(), 3.0, Tone::Brass));
    painter.add(kit.came_h(left, rect.right(), lights.bottom(), 6.0, Tone::Brass));
    for (n, day) in days.iter().enumerate() {
        let x = left + n as f32 * (half + LEAD.line) + 10.0;
        let name = letter(painter, &day.weekday.to_uppercase(), della(12.0), CREAM, 3.0, x, top + 14.9, Set::Left, Halo::Short, 1.0);
        letter(painter, day.word, della(13.0), CREAM_FAINT, 0.0, name.right() + 8.0, top + 14.9, Set::Left, Halo::Short, 1.0);
    }
    if broken {
        letter(painter, "THE WEATHER IS NOT IN", della(14.0), CREAM_DIM, 3.0, lights.center().x, lights.center().y + 5.0, Set::Centre, Halo::Full, 1.0);
        return;
    }
    for (light, (time, temperature, code, is_day), is_now, past) in lettering {
        let x = light.center().x;
        let (hour_ink, degree_ink, halo) = if is_now {
            (UMBER, UMBER, Halo::None)
        } else if past {
            (CREAM_FAINT, CREAM_FAINT, Halo::Full)
        } else {
            (CREAM_DIM, CREAM, Halo::Full)
        };
        letter(painter, time, news(11.5), hour_ink, 0.0, x, light.top() + 17.5, Set::Centre, halo, 1.0);
        let sky = Rect::from_min_size(pos2((x - 14.0).round(), light.top() + 18.0), vec2(28.0, 28.0));
        if let Some(cell) = SKIES.iter().position(|s| *s == crate::weather::sky_symbol(*code, *is_day)) {
            painter.add(kit.sprite(&WX28, cell, sky, if past { Color32::from_white_alpha(140) } else { Color32::WHITE }));
        }
        letter(painter, &format!("{temperature:.0}°"), della(18.0), degree_ink, 0.0, x + 2.0, light.top() + 64.3, Set::Centre, halo, 1.0);
    }
}

/// The weekday band from `top` across the calendar's columns from `left`,
/// down to the line over the first week, which ends at `bottom`: a light of
/// smoked glass for each day, today's gold, the names in tracked capitals.
pub fn weekday_band(kit: &Kit, painter: &Painter, left: f32, top: f32, bottom: f32, today: Option<usize>) {
    const NAMES: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
    let band = bottom - LEAD.line;
    for c in 0..7 {
        let light = Rect::from_min_max(pos2(left + PITCH[0] * c as f32, top), pos2(left + PITCH[0] * c as f32 + CELL[0], band));
        if today == Some(c) {
            painter.add(kit.part(&JEWEL_GOLD, light));
            painter.add(kit.wisps(light));
        } else {
            painter.extend(kit.smoke(light, 0.30));
        }
    }
    for c in 1..7 {
        painter.add(kit.came_v(left + PITCH[0] * c as f32 - LEAD.line, top, band, LEAD.line, Tone::Brass));
    }
    painter.add(kit.came_h(left, left + 7.0 * PITCH[0] - LEAD.line, band, LEAD.line, Tone::Brass));
    for (c, name) in NAMES.iter().enumerate() {
        let x = left + PITCH[0] * c as f32 + CELL[0] / 2.0 + 2.0;
        let (ink, halo) = if today == Some(c) { (UMBER, Halo::None) } else { (CREAM, Halo::Short) };
        letter(painter, name, della(14.0), ink, 4.0, x, band - 4.0, Set::Centre, halo, 1.0);
    }
}

/// A thing on a day, as the day's anatomy shows it.
pub struct DayItem<'a> {
    pub name: &'a str,
    /// "HH:MM", or empty for an undated item.
    pub time: &'a str,
    /// The glass's colour: the slot's, or a feed's own.
    pub colour: Color32,
    /// Whether it came off a subscribed calendar: then its name is on reeded
    /// glass, and the colour only in its time piece.
    pub feed: bool,
}

/// A day pane's content.
pub struct DayView<'a> {
    pub label: &'a str,
    pub date: NaiveDate,
    pub today: NaiveDate,
    pub items: Vec<DayItem<'a>>,
    pub count: usize,
    pub hovered: bool,
}

/// A day at `pane` (168 by 180 at rest): the jewel with its number and the
/// band beside it (TODAY in gold, the month's name on its first day, "+ n
/// more" on a plaque), then up to three cards in fixed slots, so that every
/// card's lines run level across the week, each a time piece and a name
/// piece; clear glass below them. Today's came inside it is gilt; the
/// hovered day's clear glass is lit.
pub fn paint_day(kit: &Kit, painter: &Painter, pane: Rect, day: &DayView) {
    let p = pane.min;
    let today = day.date == day.today;
    let next_month = day.date > day.today && (day.date.year(), day.date.month()) != (day.today.year(), day.today.month());
    let tone = if today { Tone::Gilt } else { Tone::Brass };
    let clear = |rect: Rect, a: f32| if day.hovered { kit.lit(rect) } else { kit.clear(rect, a) };
    let kind = if today {
        Jewel::Gold
    } else if next_month {
        Jewel::Smoke
    } else {
        Jewel::Cream
    };
    let jewel = Rect::from_min_size(p, vec2(30.0, 24.0));
    painter.extend(kit.jewel(jewel, kind));
    let slots = (0..3).take_while(|k| p.y + 27.0 + 50.0 * *k as f32 + 47.0 <= pane.bottom() + 0.5).count();
    let shown: Vec<&DayItem> = day.items.iter().take(slots).collect();
    let field = if today { 0.04 } else { 0.08 };
    if shown.is_empty() {
        // One clear light round the jewel.
        painter.extend(clear(Rect::from_min_max(pos2(p.x + 33.0, p.y), pos2(pane.right(), p.y + 27.0)), field));
        painter.extend(clear(Rect::from_min_max(pos2(p.x, p.y + 27.0), pane.max), field));
        painter.add(kit.came_v(p.x + 30.0, p.y, p.y + 24.0, 3.0, tone));
        painter.add(kit.came_h(p.x, p.x + 33.0, p.y + 24.0, 3.0, tone));
    } else {
        painter.extend(clear(Rect::from_min_max(pos2(p.x + 33.0, p.y), pos2(pane.right(), p.y + 24.0)), field));
        for (k, item) in shown.iter().enumerate() {
            let top = p.y + 27.0 + 50.0 * k as f32;
            let time = Rect::from_min_size(pos2(p.x, top), vec2(30.0, 47.0));
            let name = Rect::from_min_max(pos2(p.x + 33.0, top), pos2(pane.right(), top + 47.0));
            painter.extend(kit.opal(time, scaled(item.colour, if item.feed { 0.90 } else { 0.80 }), 0.92, 0.20));
            if item.feed {
                painter.extend(kit.reed(name, 0.44));
            } else {
                painter.extend(kit.opal(name, item.colour, 0.86, 0.30));
            }
        }
        let last = p.y + 27.0 + 50.0 * shown.len() as f32;
        if last < pane.bottom() {
            painter.extend(clear(Rect::from_min_max(pos2(p.x, last), pane.max), 0.08));
        }
        // The came: the jewel's side and the stem, then the band's line and
        // the cards' lines.
        painter.add(kit.came_v(p.x + 30.0, p.y, last.min(pane.bottom()), 3.0, tone));
        painter.add(kit.came_h(p.x, pane.right(), p.y + 24.0, 3.0, tone));
        for k in 0..shown.len() {
            painter.add(kit.came_h(p.x, pane.right(), p.y + 27.0 + 50.0 * k as f32 + 47.0, 3.0, tone));
        }
    }
    // The lettering.
    let fade = kit.fade;
    let number_ink = if next_month { NEXT_MONTH } else { UMBER };
    letter(painter, day.label, della(19.0), number_ink, 0.0, jewel.center().x, p.y + 20.4, Set::Centre, Halo::None, fade);
    if today {
        letter(painter, "TODAY", della(12.5), GOLD, 3.5, p.x + 42.0, p.y + 17.9, Set::Left, Halo::Short, fade);
    } else if day.date.day() == 1 {
        letter(painter, &day.date.format("%B").to_string().to_uppercase(), della(12.0), CREAM_DIM, 3.0, p.x + 42.0, p.y + 17.4, Set::Left, Halo::Short, fade);
    }
    if day.count > shown.len() && !shown.is_empty() {
        let more = format!("+ {} more", day.count - shown.len());
        let galley = lay(painter, &more, della(14.0), faded(CREAM, fade), 0.0, None);
        let m = galley.size().x.round() + 16.0;
        painter.extend(kit.smoke(Rect::from_min_size(pos2(pane.right() - 5.0 - m, p.y + 3.0), vec2(m, 18.0)), 0.30));
        painter.add(kit.part(&PLAQUE, Rect::from_min_size(pos2(pane.right() - 7.0 - m, p.y + 1.0), vec2(m + 4.0, 22.0))));
        put(painter, galley, pane.right() + 3.0 - m, p.y + 17.0, Set::Left, Halo::Short, fade);
    }
    for (k, item) in shown.iter().enumerate() {
        let top = p.y + 27.0 + 50.0 * k as f32;
        let x = p.x + 15.0;
        match item.time.split_once(':') {
            Some((hour, minutes)) => {
                letter(painter, hour, della(17.0), CREAM, 0.0, x, top + 22.2, Set::Centre, Halo::Short, fade);
                letter(painter, minutes, news(11.0), CREAM_DIM, 0.0, x, top + 37.8, Set::Centre, Halo::Short, fade);
            }
            None => {
                // An all-day feed item: a small square turned on its corner.
                let c = pos2(x, top + 23.5);
                let r = 4.5 * std::f32::consts::SQRT_2;
                let points = vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)];
                painter.add(Shape::convex_polygon(points, faded(rgba(244, 234, 211, 230), fade), egui::Stroke::NONE));
            }
        }
        let name = item.name.strip_prefix("◇ ").unwrap_or(item.name);
        let galley = lay(painter, name, news(13.5), faded(CREAM, fade), 0.0, Some((123.0, 2, 16.0)));
        put(painter, galley, p.x + 40.0, top + 18.9, Set::Left, Halo::Short, fade);
    }
}

/// A day's place on the calendar this frame: its rect, its date, how far
/// its row has faded in, and whether it is today, hovered, or in the last
/// column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneAt {
    pub rect: Rect,
    pub date: NaiveDate,
    pub fade: f32,
    pub today: bool,
    pub hovered: bool,
    pub last_column: bool,
}

/// The came between the calendar's panes, drawn once they are all laid:
/// each pane's line on its right and under it, then the joints where the
/// lines cross; the month's edge where one month gives way to the next; and
/// today's gilt box and the hovered day's lit box, last.
pub fn grid_shapes(kit: &Kit, panes: &[PaneAt]) -> Vec<Shape> {
    let line = LEAD.line;
    let mut shapes = Vec::new();
    for pane in panes.iter().filter(|p| !p.last_column) {
        let r = pane.rect;
        shapes.push(kit.faded(pane.fade).came_v(r.right(), r.top() - line, r.bottom() + line, line, Tone::Brass));
    }
    for pane in panes {
        let r = pane.rect;
        let right = if pane.last_column { r.right() } else { r.right() + line };
        shapes.push(kit.faded(pane.fade).came_h(r.left() - line, right, r.bottom(), line, Tone::Brass));
    }
    for pane in panes.iter().filter(|p| !p.last_column) {
        shapes.push(kit.faded(pane.fade).joint(pos2(pane.rect.right() + line / 2.0, pane.rect.bottom() + line / 2.0), 4.0, Tone::Brass));
    }
    // The month's edge, 6 wide on the line between a month's last days and
    // the next month's first.
    for pane in panes {
        let kit = kit.faded(pane.fade);
        let r = pane.rect;
        let month = (pane.date.year(), pane.date.month());
        let later = |d: Option<NaiveDate>| d.is_some_and(|d| (d.year(), d.month()) != month);
        if !pane.last_column && later(pane.date.succ_opt()) {
            shapes.push(kit.came_v(r.right() - 1.0, r.top() - line - 1.0, r.bottom() + line + 1.0, 6.0, Tone::Brass));
        }
        if later(pane.date.checked_add_days(chrono::Days::new(7))) {
            let right = if pane.last_column { r.right() } else { r.right() + line + 1.0 };
            shapes.push(kit.came_h(r.left() - line - 1.0, right, r.bottom() - 1.0, 6.0, Tone::Brass));
        }
    }
    for pane in panes.iter().filter(|p| p.today || p.hovered) {
        let kit = kit.faded(pane.fade);
        let tone = if pane.hovered { Tone::Lit } else { Tone::Gilt };
        let outer = pane.rect.expand(line);
        shapes.extend(kit.came_box(outer, line, tone));
        if !pane.hovered {
            for corner in [outer.left_top(), outer.right_top(), outer.left_bottom(), outer.right_bottom()] {
                let inward = vec2(if corner.x < outer.center().x { 1.0 } else { -1.0 }, if corner.y < outer.center().y { 1.0 } else { -1.0 });
                shapes.push(kit.joint(corner + inward * (line / 2.0), 4.2, Tone::Gilt));
            }
        }
    }
    shapes
}

// ---- The right light ----

/// Next up's height in the right light (its head, the free piece and three
/// rows), and the came between it and the notes.
pub const NEXT_UP: f32 = 251.0;
pub const BETWEEN: f32 = 7.0;
/// The notes' head.
pub const NOTES_HEAD: f32 = 32.0;

/// One of Next up's rows: its time, its name, its day's word when it is not
/// today's, its colour, and whether it is a feed's.
pub struct NextRow<'a> {
    pub time: &'a str,
    pub name: &'a str,
    pub when: Option<&'a str>,
    pub colour: Color32,
    pub feed: bool,
}

/// Next up at `rect` (the right light's inside width, `NEXT_UP` high): its
/// head with the date and time, the free piece (the roundel, the headline
/// large, what follows under it), and three rows of time, jewel strip and
/// name.
pub fn next_up(kit: &Kit, painter: &Painter, rect: Rect, stamp: &str, title: &str, under: &str, rows: &[NextRow]) {
    let (l, t, w) = (rect.left(), rect.top(), rect.width());
    let head_rect = Rect::from_min_size(rect.min, vec2(w, 32.0));
    head(kit, painter, head_rect, 0.34, "Next up", LEAD.line, 26.1);
    letter(painter, stamp, della(14.0), CREAM_DIM, 0.0, rect.right() - 13.0, t + 24.0, Set::Right, Halo::Full, 1.0);
    let free = Rect::from_min_size(pos2(l, t + 36.0), vec2(w, 94.0));
    painter.extend(kit.clear(free, 0.10));
    painter.add(kit.came_h(l, rect.right(), free.bottom(), LEAD.line, Tone::Brass));
    painter.add(kit.sprite(&ROUNDEL, 0, Rect::from_min_size(pos2(l + 14.0, t + 55.0), vec2(20.0, 20.0)), Color32::WHITE));
    let title_galley = lay(painter, title, della(34.0), CREAM, 0.0, Some((w - 60.0, 1, 40.0)));
    put(painter, title_galley, l + 46.0, t + 82.5, Set::Left, Halo::Full, 1.0);
    // What follows: "then …" over "at …", the second fainter, as Kai set it.
    match under.rsplit_once(" at ") {
        Some((then, at)) => {
            let first = lay(painter, then, news(15.0), CREAM_DIM, 0.0, Some((w - 62.0, 1, 18.0)));
            put(painter, first, l + 47.0, t + 109.9, Set::Left, Halo::Full, 1.0);
            letter(painter, &format!("at {at}"), news(15.0), CREAM_FAINT, 0.0, l + 47.0, t + 127.9, Set::Left, Halo::Full, 1.0);
        }
        None => {
            let galley = lay(painter, under, news(15.0), CREAM_DIM, 0.0, Some((w - 62.0, 2, 18.0)));
            put(painter, galley, l + 47.0, t + 109.9, Set::Left, Halo::Full, 1.0);
        }
    }
    for k in 0..3 {
        let y = t + 134.0 + 40.0 * k as f32;
        let row = Rect::from_min_size(pos2(l, y), vec2(w, 37.0));
        match rows.get(k) {
            Some(thing) => {
                let time = Rect::from_min_size(row.min, vec2(64.0, 37.0));
                let strip = Rect::from_min_size(pos2(l + 67.0, y), vec2(14.0, 37.0));
                let name = Rect::from_min_max(pos2(l + 84.0, y), row.max);
                painter.extend(kit.smoke(time, 0.40));
                painter.extend(kit.opal(strip, thing.colour, 0.94, 0.35));
                if thing.feed {
                    painter.extend(kit.reed(name, 0.44));
                } else {
                    painter.extend(kit.smoke(name, 0.32));
                }
                painter.add(kit.came_v(l + 64.0, y, y + 37.0, 3.0, Tone::Brass));
                painter.add(kit.came_v(l + 81.0, y, y + 37.0, 3.0, Tone::Brass));
                letter(painter, thing.time, della(19.0), CREAM, 0.0, l + 11.0, y + 27.4, Set::Left, Halo::Full, 1.0);
                let room = if thing.when.is_some() { 213.0 } else { w - 106.0 };
                let galley = lay(painter, thing.name, news(15.5), CREAM, 0.0, Some((room, 1, 19.0)));
                put(painter, galley, l + 95.0, y + 25.5, Set::Left, Halo::Full, 1.0);
                if let Some(when) = thing.when {
                    letter(painter, when, della(14.0), CREAM_FAINT, 0.0, rect.right() - 12.0, y + 24.0, Set::Right, Halo::Full, 1.0);
                }
            }
            None => painter.extend(kit.clear(row, 0.10)),
        }
        painter.add(kit.came_h(l, rect.right(), y + 37.0, 3.0, Tone::Brass));
    }
}

/// The came between Next up and the notes at `y`, across `rect`.
pub fn between(kit: &Kit, rect: Rect, y: f32) -> Shape {
    kit.came_h(rect.left(), rect.right(), y, BETWEEN, Tone::Brass)
}

/// The notes' head at `rect` (`NOTES_HEAD` high) and their glass under it to
/// `bottom`.
pub fn notes_shapes(kit: &Kit, painter: &Painter, rect: Rect, bottom: f32) {
    head(kit, painter, rect, 0.34, "Notes", LEAD.line, 26.1);
    painter.extend(kit.smoke(Rect::from_min_max(pos2(rect.left(), rect.bottom() + LEAD.line), pos2(rect.right(), bottom)), 0.38));
}

// ---- The popup ----

/// What the popup's heading says of the day.
pub struct PopupDay<'a> {
    pub number: &'a str,
    pub weekday: &'a str,
    pub month: &'a str,
    pub tag: &'a str,
    pub today: bool,
    pub status: &'a str,
}

/// The popup's heading and status at the top of `rect` (the right light's
/// inside): the day's number on a jewel, its weekday and month on smoke, the
/// tag; the status line. Returns where the sky goes.
pub fn popup_heading(kit: &Kit, painter: &Painter, rect: Rect, day: &PopupDay) -> f32 {
    let (l, t) = (rect.left(), rect.top());
    let jewel = Rect::from_min_size(rect.min, vec2(94.0, 92.0));
    painter.extend(kit.jewel(jewel, if day.today { Jewel::Gold } else { Jewel::Cream }));
    let side = Rect::from_min_max(pos2(l + 98.0, t), pos2(rect.right(), t + 92.0));
    painter.extend(kit.smoke(side, 0.36));
    let status = Rect::from_min_size(pos2(l, t + 96.0), vec2(rect.width(), 28.0));
    painter.extend(kit.smoke(status, 0.30));
    painter.add(kit.came_v(l + 94.0, t, t + 92.0, LEAD.line, Tone::Brass));
    painter.add(kit.came_h(l, rect.right(), t + 92.0, LEAD.line, Tone::Brass));
    painter.add(kit.came_h(l, rect.right(), status.bottom(), 3.0, Tone::Brass));
    letter(painter, day.number, della(68.0), UMBER, 0.0, jewel.center().x, t + 77.9, Set::Centre, Halo::None, 1.0);
    letter(painter, day.weekday, della(38.0), CREAM, 0.0, l + 114.0, t + 48.7, Set::Left, Halo::Full, 1.0);
    letter(painter, day.month, della(18.0), CREAM_DIM, 0.0, l + 115.0, t + 75.3, Set::Left, Halo::Full, 1.0);
    if !day.tag.is_empty() {
        letter(painter, day.tag, della(12.5), CREAM_DIM, 3.0, rect.right() - 14.0, t + 73.4, Set::Right, Halo::Short, 1.0);
    }
    letter(painter, day.status, news(14.0), CREAM_DIM, 0.0, l + 12.0, t + 118.6, Set::Left, Halo::Full, 1.0);
    status.bottom() + 3.0
}

/// The day's sky in the popup, from `top`: twelve lights, each with its
/// hour, its leaded sky and its temperature, the hours gone darker; the came
/// under them. Returns where the day strip goes.
pub fn popup_sky(kit: &Kit, painter: &Painter, rect: Rect, top: f32, slots: &[(String, f64, i32, bool)], past: usize) -> f32 {
    let pitch = rect.width() / 12.0;
    let x_of = |i: usize| if i == 12 { rect.right() } else { (rect.left() + pitch * i as f32).round() };
    for i in 0..12 {
        let light = Rect::from_min_max(pos2(x_of(i), top), pos2(x_of(i + 1), top + 68.0));
        if i < past {
            painter.extend(kit.smoke(light, 0.30));
        } else {
            painter.extend(kit.clear(light, 0.16));
        }
    }
    for i in 1..12 {
        painter.add(kit.came_v(x_of(i) - 1.0, top, top + 68.0, 2.0, Tone::Brass));
    }
    painter.add(kit.came_h(rect.left(), rect.right(), top + 68.0, LEAD.line, Tone::Brass));
    for (i, (time, temperature, code, is_day)) in slots.iter().take(12).enumerate() {
        let x = (x_of(i) + x_of(i + 1)) / 2.0;
        let gone = i < past;
        let hour: String = time.chars().take(2).collect();
        letter(painter, &hour, news(11.0), if gone { CREAM_FAINT } else { CREAM_DIM }, 0.0, x, top + 15.8, Set::Centre, Halo::Full, 1.0);
        let sky = Rect::from_min_size(pos2((x - 12.0).round(), top + 17.0), vec2(24.0, 24.0));
        if let Some(cell) = SKIES.iter().position(|s| *s == crate::weather::sky_symbol(*code, *is_day)) {
            painter.add(kit.sprite(&WX24, cell, sky, if gone { Color32::from_white_alpha(140) } else { Color32::WHITE }));
        }
        letter(painter, &format!("{temperature:.0}°"), della(15.0), if gone { CREAM_FAINT } else { CREAM }, 0.0, x + 1.0, top + 59.1, Set::Centre, Halo::Full, 1.0);
    }
    top + 68.0 + LEAD.line
}

/// A span on the day strip, in minutes from midnight, and its colour.
pub enum Span {
    /// Time spoken for: opal in its colour.
    Busy(i32, i32, Color32),
    /// A feed's long span: reeded glass over it, a band of its colour.
    Long(i32, i32, Color32),
    /// A deadline: a bar of gold.
    Due(i32),
}

/// The day as a strip of glass from `top` (22 high), 24 hours across:
/// ticks every three hours, the long feed spans, the busy spans, the
/// deadlines; the came under it, and the hours 06, 12 and 18 under that.
/// Returns where the list goes.
pub fn day_strip(kit: &Kit, painter: &Painter, rect: Rect, top: f32, spans: &[Span]) -> f32 {
    let strip = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), 22.0));
    let x = |minute: i32| strip.left() + strip.width() * minute.clamp(0, 1440) as f32 / 1440.0;
    painter.extend(kit.smoke(strip, 0.22));
    for h in [3, 6, 9, 12, 15, 18, 21] {
        let tall = if h % 6 == 0 { 7.0 } else { 4.0 };
        let at = x(h * 60).round();
        painter.add(fill(Rect::from_min_max(pos2(at, strip.bottom() - tall), pos2(at + 1.0, strip.bottom())), rgba(244, 234, 211, 45)));
    }
    let mut came = Vec::new();
    let mut ends = |a: f32, b: f32| {
        came.push(kit.came_v(a - 1.0, strip.top(), strip.bottom(), 2.0, Tone::Brass));
        came.push(kit.came_v(b - 1.0, strip.top(), strip.bottom(), 2.0, Tone::Brass));
    };
    for span in spans {
        if let Span::Long(from, to, colour) = span {
            let piece = Rect::from_min_max(pos2(x(*from), strip.top()), pos2(x(*to), strip.bottom()));
            painter.extend(kit.reed(piece, 0.50));
            painter.extend(kit.opal(Rect::from_min_max(pos2(piece.left(), piece.bottom() - 5.0), piece.max), *colour, 0.95, 0.35));
            ends(piece.left(), piece.right());
        }
    }
    for span in spans {
        if let Span::Busy(from, to, colour) = span {
            let (a, b) = (x(*from), x(*to).max(x(*from) + 5.0));
            painter.extend(kit.opal(Rect::from_min_max(pos2(a, strip.top()), pos2(b, strip.bottom())), *colour, 0.95, 0.35));
            ends(a, b);
        }
    }
    for span in spans {
        if let Span::Due(at) = span {
            painter.add(kit.part(&JEWEL_GOLD, Rect::from_min_size(pos2(x(*at) - 2.0, strip.top()), vec2(4.0, strip.height()))));
        }
    }
    painter.extend(came);
    painter.add(kit.came_h(rect.left(), rect.right(), strip.bottom(), 3.0, Tone::Brass));
    for h in [6, 12, 18] {
        letter(painter, &format!("{h:02}"), news(10.5), CREAM_FAINT, 0.0, x(h * 60), strip.bottom() + 15.2, Set::Centre, Halo::Full, 1.0);
    }
    strip.bottom() + 3.0
}

/// The list's glass from `top` to the bottom of `rect`: the time column, the
/// stem, the body.
pub fn list_ground(kit: &Kit, painter: &Painter, rect: Rect, top: f32) {
    let (l, b) = (rect.left(), rect.bottom());
    painter.extend(kit.smoke(Rect::from_min_max(pos2(l, top), pos2(l + 62.0, b)), 0.44));
    painter.extend(kit.smoke(Rect::from_min_max(pos2(l + 65.0, top), pos2(rect.right(), b)), 0.40));
    painter.add(kit.came_v(l + 62.0, top, b, 3.0, Tone::Brass));
}

/// A station on the stem: what kind of thing it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Plan,
    Feed,
    Due,
    Event,
}

/// One thing in the popup's list.
pub struct ListRow<'a> {
    pub start: &'a str,
    pub end: Option<&'a str>,
    pub name: &'a str,
    pub detail: &'a str,
    pub note: Option<&'a str>,
    pub colour: Color32,
    pub station: Station,
}

/// The width of the list's names in `rect`.
fn list_width(rect: Rect) -> f32 {
    rect.right() - (rect.left() + 86.0) - 12.0
}

/// The height a row takes in the list.
pub fn list_row_height(painter: &Painter, rect: Rect, row: &ListRow) -> f32 {
    let width = list_width(rect);
    let name_rows = lay(painter, row.name, news(16.5), CREAM, 0.0, Some((width, 2, 19.0))).rows.len().max(1) as f32;
    let mut height = name_rows * 19.0;
    if !row.detail.is_empty() {
        height += 20.0;
    }
    if let Some(note) = row.note {
        height += lay(painter, note, news(13.5), CREAM, 0.0, Some((width, 2, 16.0))).rows.len() as f32 * 16.0 + 4.0;
    }
    height.max(if row.end.is_some() { 36.0 } else { 22.0 })
}

/// A row of the list at `y` in `rect`: the start over the end in the time
/// column, the station on the stem, the name, the detail in the thing's
/// colour, the note.
pub fn list_row(kit: &Kit, painter: &Painter, rect: Rect, y: f32, row: &ListRow) {
    let l = rect.left();
    let width = list_width(rect);
    letter(painter, row.start, della(18.0), CREAM, 0.0, l + 11.0, y + 18.3, Set::Left, Halo::Full, 1.0);
    if let Some(end) = row.end {
        letter(painter, end, della(14.0), CREAM_FAINT, 0.0, l + 12.0, y + 35.0, Set::Left, Halo::Full, 1.0);
    }
    let column = match row.station {
        Station::Plan => 0,
        Station::Feed => 1,
        Station::Due => 2,
        Station::Event => 3,
    };
    painter.add(kit.sprite(&STATIONS, column, Rect::from_center_size(pos2(l + 63.5, y + 9.0), vec2(20.0, 20.0)), lift(row.colour, 0.12)));
    let name = lay(painter, row.name, news(16.5), CREAM, 0.0, Some((width, 2, 19.0)));
    let name_height = name.rows.len().max(1) as f32 * 19.0;
    put(painter, name, l + 86.0, y + 15.7, Set::Left, Halo::Full, 1.0);
    let mut below = y + name_height;
    if !row.detail.is_empty() {
        letter(painter, &row.detail.to_uppercase(), news(11.5), lift(row.colour, 0.5), 1.5, l + 86.0, below + 14.4, Set::Left, Halo::Full, 1.0);
        below += 20.0;
    }
    if let Some(note) = row.note {
        let galley = lay(painter, note, news(13.5), CREAM_FAINT, 0.0, Some((width, 2, 16.0)));
        put(painter, galley, l + 86.0, below + 12.9, Set::Left, Halo::Full, 1.0);
    }
}

/// The routines' line at `y`, and the room it takes.
pub fn routines(painter: &Painter, rect: Rect, y: f32, text: &str) -> f32 {
    let galley = lay(painter, &format!("↻  {text}"), news(13.0), CREAM_FAINT, 0.0, Some((list_width(rect), 2, 16.0)));
    let height = galley.rows.len() as f32 * 16.0;
    put(painter, galley, rect.left() + 86.0, y + 12.0, Set::Left, Halo::Full, 1.0);
    height + 14.0
}

/// A following day's head at `y` across `rect`: the came over it, smoked
/// glass with the day in tracked capitals and its count, the came under it;
/// the room it takes.
pub fn following_head(kit: &Kit, painter: &Painter, rect: Rect, y: f32, day: &str, count: &str) -> f32 {
    painter.add(kit.came_h(rect.left(), rect.right(), y, LEAD.line, Tone::Brass));
    let head_rect = Rect::from_min_size(pos2(rect.left(), y + LEAD.line), vec2(rect.width(), 26.0));
    painter.extend(kit.smoke(head_rect, 0.42));
    painter.add(kit.came_h(rect.left(), rect.right(), head_rect.bottom(), 3.0, Tone::Brass));
    letter(painter, &day.to_uppercase(), della(13.0), CREAM, 3.0, rect.left() + 13.0, head_rect.top() + 18.5, Set::Left, Halo::Short, 1.0);
    letter(painter, count, della(14.0), CREAM_FAINT, 0.0, rect.right() - 13.0, head_rect.top() + 18.5, Set::Right, Halo::Full, 1.0);
    LEAD.line + 26.0 + 3.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest of the parts, as Kai exported them.
    fn manifest() -> serde_json::Value {
        serde_json::from_str(include_str!("../../images/skins/leadlight/manifest.json")).unwrap()
    }

    fn part(name: &str) -> serde_json::Value {
        manifest()["parts"].as_array().unwrap().iter().find(|p| p["name"] == name).cloned().unwrap_or_else(|| panic!("{name} is not in the manifest"))
    }

    fn numbers(value: &serde_json::Value) -> Vec<f32> {
        value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect()
    }

    /// Every part decodes at the size the manifest gives, and every part of
    /// the manifest is here.
    #[test]
    fn every_part_is_the_manifests() {
        for (name, bytes) in FILES {
            let picture = image::load_from_memory(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            let p = part(name);
            assert_eq!((picture.width() as u64, picture.height() as u64), (p["w"].as_u64().unwrap(), p["h"].as_u64().unwrap()), "{name}");
        }
        assert_eq!(manifest()["parts"].as_array().unwrap().len(), FILES.len(), "a part of the manifest left out");
    }

    /// The nine-slices' insets, the sheets' grids and the skies' order are
    /// the manifest's, and every sky the app names has its pictogram.
    #[test]
    fn every_part_has_the_manifests_measures() {
        let slices = [KEYS[0], KEYS[1], KEYS[2], KEYS[3], QUIT[0], QUIT[1], QUIT[2], JEWEL_CREAM, JEWEL_SMOKE, JEWEL_GOLD, CHIP_DUE, CHIP_OVERDUE, PLAQUE, CLOCK_FRAME, OPAL_EDGE];
        for slice in slices {
            let p = part(slice.image);
            assert_eq!(p["kind"], "9slice", "{}", slice.image);
            assert_eq!(numbers(&p["insets"]), slice.insets, "{}", slice.image);
        }
        for sheet in [ROUNDEL, STATIONS, WX28, WX24, JOINTS, OPAL_CORE] {
            let p = part(sheet.image);
            assert_eq!(p["kind"], "sprite", "{}", sheet.image);
            assert_eq!(numbers(&p["grid"]), sheet.cell, "{}", sheet.image);
        }
        for name in ["tile_drawn", "tile_wisps", "tile_reed", "tile_hammer"] {
            assert_eq!(part(name)["kind"], "tile", "{name}");
            assert!(name.starts_with(crate::skin::images::TILE), "{name}: a tile repeats");
        }
        let manifest = manifest();
        let order = |sheet: &str| -> Vec<&str> { manifest["order"][sheet].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect() };
        for sheet in ["wx28", "wx24"] {
            assert_eq!(order(sheet), SKIES, "{sheet}");
        }
        for code in -1..=100 {
            for day in [true, false] {
                let symbol = crate::weather::sky_symbol(code, day);
                assert!(SKIES.contains(&symbol), "{symbol} (code {code})");
            }
        }
        assert_eq!(order("stations"), ["plan", "feed", "due", "event"]);
    }

    /// The calmest slot is the greyest, the most pressing ruby, events cobalt.
    #[test]
    fn the_glass_ramps_from_calm_to_pressing() {
        let saturation = |c: Color32| {
            let (r, g, b) = (f32::from(c.r()), f32::from(c.g()), f32::from(c.b()));
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            if max == 0.0 { 0.0 } else { (max - min) / max }
        };
        assert!(saturation(PALETTE[0]) < saturation(PALETTE[4]), "the calmest is the greyest");
        assert!(PALETTE[4].r() > PALETTE[4].g() + 100, "the most pressing is ruby");
        assert!(PALETTE[5].b() > PALETTE[5].r() + 80, "events are cobalt");
    }

    /// On the owner's 1920 by 1080, the panels are where Kai's spec puts
    /// them, and the calendar's seven columns fill its sash exactly.
    #[test]
    fn the_panels_are_where_the_spec_puts_them() {
        let r = Regions::of(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0)));
        assert_eq!(r.transom, Rect::from_min_max(pos2(8.0, 4.0), pos2(1500.0, 44.0)));
        assert_eq!(r.clock, Rect::from_min_max(pos2(1516.0, 4.0), pos2(1912.0, 144.0)));
        assert_eq!(r.tasks, Rect::from_min_max(pos2(8.0, 50.0), pos2(280.0, 1074.0)));
        assert_eq!(r.calendar, Rect::from_min_max(pos2(291.0, 50.0), pos2(1505.0, 1074.0)));
        assert_eq!(r.right, Rect::from_min_max(pos2(1516.0, 150.0), pos2(1912.0, 1074.0)));
        assert_eq!(r.day_lines(), [466.0, 638.0, 810.0, 982.0, 1154.0, 1326.0]);
        assert_eq!(7.0 * CELL[0] + 6.0 * LEAD.line, interior(r.calendar).width());
        assert_eq!(PITCH[0], CELL[0] + LEAD.line);
        assert_eq!(LEADLIGHT.grid.gap[0] - 4.0, LEAD.line, "the calendar steps a cell and the gap less 4");
        assert_eq!(16.0 * TASK_ROW, interior(r.tasks).height() - LEAD.head - LEAD.line - 3.0, "sixteen tasks fill the list");
    }

    /// A came is lit along its middle and dark at both edges, across it.
    #[test]
    fn a_came_is_lit_along_its_middle() {
        let kit = Kit::new(None, &no_frost);
        let Shape::Mesh(mesh) = kit.came_h(0.0, 100.0, 10.0, 4.0, Tone::Brass) else { panic!("a mesh") };
        let first = mesh.vertices.first().unwrap();
        let brightest = mesh.vertices.iter().max_by_key(|v| u32::from(v.color.r()) + u32::from(v.color.g())).unwrap();
        assert_eq!(first.pos.y, 10.0);
        assert!(brightest.pos.y > 10.0 && brightest.pos.y < 14.0, "the light is inside the came");
        assert!(u32::from(brightest.color.r()) > 3 * u32::from(first.color.r()), "and much brighter than its edge");
        assert_eq!(mesh.vertices.last().unwrap().pos.y, 14.0);
    }
}

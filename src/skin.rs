//! The skins (v2.0.1, DOCUMENTATION.md §14.14, §14.16): how each part of the
//! screen is drawn, one description a skin (`Skin`), F4 going through them.
//! The owner: "a system where I can easily rotate through all of these ...
//! like a Winamp type thing, like a sort of skin thing".
//!
//! A skin is a list of parts, the parts of the designers' skin sheets: what
//! lies over the photograph, the top bar, the clock, the panels, the cards,
//! the calendar's cells, the weather, the faces, and the ink and the paint
//! they all use. Each part that is drawn more than one way is a material, an
//! enum of its ways, matched in full where it is drawn: a new skin's way of
//! drawing a part is a new variant, and the compiler then lists every place
//! that has to say how it looks.
//!
//! The skins so far: today's glass, and Ines's PASSE-PARTOUT. PASSE-PARTOUT:
//! the wall is a deep umber mat board laid over the photograph, and
//! wherever time is free (an empty day, "Next up" while you are free) a
//! window is cut, with a bevel, and the photograph shows through it crisp.
//! The cards are flat gouache; the bent edge is the paper's core showing at
//! the bend. Type: Instrument Serif for the large words, Source Serif 4 for
//! reading.
//!
//! Like the glow and the neon, the skin is the process's (`glow.rs` says
//! why): the card widgets, built inside the card animation's code, read it.
//! Every helper here gives the glass its own colour unchanged, so a call site
//! that takes one draws the glass as it was.

use std::sync::atomic::{AtomicU8, Ordering};

use egui::epaint::CornerRadius;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::initialization::{TrialGlow, TrialLayout, TrialSkin};

pub mod bevel;
pub mod console;
pub mod images;
pub mod leadlight;

use images::{File, Sheet, Slice};

/// A skin: how each part of the screen is drawn (§14.16).
#[derive(Debug, PartialEq)]
pub struct Skin {
    /// Which skin it is.
    pub id: TrialSkin,
    /// The ink of text and rules (`ink`).
    pub ink: Ink,
    /// How the board's own colours are laid on (`tint`, `lit`).
    pub paint: Paint,
    /// What lies over the photograph (the sheets' part 1).
    pub backdrop: Backdrop,
    /// The top bar and its keys (part 2).
    pub top_bar: TopBar,
    /// The clock and the date at the top right (part 3).
    pub clock: Clock,
    /// The panels: the windows of the tasks, the weather and the notes,
    /// "Next up" and the popup, and the rows on them (parts 4, 5, 8 to 10).
    pub panels: Panels,
    /// The cards, their hour tags and their day numbers (part 6).
    pub cards: Cards,
    /// The calendar's cells (part 6).
    pub cells: Cells,
    /// The forecast's slots (part 7).
    pub weather: Weather,
    /// The faces (part 12).
    pub faces: Faces,
    /// The glow when the skin sets it; `None`, F10's.
    pub glow: Option<TrialGlow>,
    /// The layout when the skin is drawn for one; `None`, F8's.
    pub layout: Option<TrialLayout>,
    /// The skin's pictures (`images`), loaded when it is chosen.
    pub files: &'static [File],
    /// The calendar's cells: their size and the gaps between them (§14.18).
    pub grid: Grid,
    /// The cards' colours for the app's six colour slots (importance 0 to 4,
    /// events), when the skin brings its own; `None`, the owner's colour
    /// scheme's.
    pub palette: Option<[Color32; 6]>,
    /// Whether the skin is a main screen of its own (CONSOLE, §14.19): the
    /// top bar, the task list, the calendar and the right column are not
    /// drawn, and `src/ui/console.rs` draws the whole window instead.
    pub own_screen: bool,
}

/// The calendar's cells: their size, and the gaps between them across and
/// down. The owner, v2.0.1: "If a skin messes up the rectangles then I
/// simply won't use it."
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub cell: [f32; 2],
    pub gap: [f32; 2],
}

/// v2.0.0's cells: 160 by 215, 14 apart across and 10 down.
pub const V2_GRID: Grid = Grid { cell: [160.0, 215.0], gap: [14.0, 10.0] };

/// The ink of text and rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// White at the alpha asked for.
    White,
    /// This colour at the alpha asked for.
    Of(Color32),
}

/// How the board's own colours (the colour schemes') are laid on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// As they are.
    AsIs,
    /// As gouache: opaque, a fifth of the way toward a warm earth (`gouache`).
    Gouache,
}

/// What lies over the photograph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// Nothing: the photograph at its tint.
    Photo,
    /// PASSE-PARTOUT's mat board, with a window cut onto the photograph,
    /// unblurred, wherever time is free.
    Mat,
}

impl Backdrop {
    /// Whether free time is cut as a window onto the photograph, unblurred:
    /// the free days and "Next up" while you are free.
    pub fn windows(self) -> bool {
        match self {
            Backdrop::Photo => false,
            Backdrop::Mat => true,
        }
    }
}

/// The top bar and its keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TopBar {
    /// Raised keys with a gloss and a drop, on the panel's fill (§14.15).
    Raised,
    /// Matte keys of the mat with an ivory hairline, on the mat (§14.14).
    Mat,
    /// Drawn from pictures: a strip, the keys' faces (§14.17).
    Images(&'static Bar),
    /// LEADLIGHT's transom: keys of bevelled honey glass in brass (§14.18).
    Leaded(&'static leadlight::Lead),
}

/// A top bar drawn from pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// The bar itself, the whole width.
    pub strip: Slice,
    /// A key's face: normal, hovered, pressed, and active (its view open).
    pub key: [Slice; 4],
    /// Quit's: normal, hovered, pressed.
    pub quit: [Slice; 3],
    /// The keys' labels, and Quit's.
    pub ink: Color32,
    pub quit_ink: Color32,
    /// A key's height, its padding on a side, the gap between keys, and
    /// where the first key starts (after a grip).
    pub height: f32,
    pub pad: f32,
    pub gap: f32,
    pub lead: f32,
}

/// The clock and the date at the top right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clock {
    /// In the top bar at its right end (§14.15).
    InBar {
        /// The time's face (a family's name) and size.
        face: &'static str,
        size: f32,
        /// The time's ink and the date's.
        ink: Color32,
        date: Color32,
        /// How far down the time sits from the middle of the bar, in points.
        nudge: f32,
    },
    /// On a plate hanging from the top bar at the right (§14.17).
    Plate(&'static Plate),
    /// LEADLIGHT's: a light of its own at the top right, its border band
    /// jewelled at the corners (§14.18).
    Leaded(&'static leadlight::Lead),
}

impl Clock {
    /// Where the right column starts when the clock hangs under the bar.
    pub fn column_top(self) -> Option<f32> {
        match self {
            Clock::InBar { .. } => None,
            Clock::Plate(plate) => Some(plate.column_top),
            Clock::Leaded(_) => None,
        }
    }

    /// The room the clock takes at the bar's right end, when it hangs there.
    pub fn bar_room(self) -> Option<f32> {
        match self {
            Clock::InBar { .. } => None,
            Clock::Plate(plate) => Some(plate.size[0] + plate.right - 8.0 + 6.0),
            // LEADLIGHT places its panels itself (`leadlight::Regions`).
            Clock::Leaded(_) => None,
        }
    }
}

/// A clock plate hanging from the top bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate {
    pub plate: Slice,
    /// Its size, and its gap from the screen's right edge.
    pub size: [f32; 2],
    pub right: f32,
    /// The time: its face, size and ink, its emboss (drawn a point down and
    /// right, under it), and where it sits in the plate.
    pub time: (&'static str, f32),
    pub time_ink: Color32,
    pub emboss: Color32,
    pub time_at: [f32; 2],
    /// The weekday's face and size, and the date's face, size and ink, both
    /// `gap` right of the time.
    pub day: (&'static str, f32),
    pub date: (&'static str, f32),
    pub date_ink: Color32,
    pub gap: f32,
    /// Where the right column starts, from the top of the screen.
    pub column_top: f32,
}

/// The panels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Panels {
    /// Frosted glass over the photograph, with a shadow; F5's panes apply.
    Glass,
    /// The mat itself: nothing laid under the panels, captions in italic
    /// over rules, the notes a wall label, the popup a deeper mat.
    Mat,
    /// Windows: a frame, a title strip with an icon and controls, and a
    /// tinted body the photograph shows through (§14.17).
    Windows(&'static Chrome),
    /// LEADLIGHT's sashes: clear glass in a brass frame with a heavy bottom
    /// rail, its title in tracked capitals (§14.18).
    Sashes(&'static leadlight::Lead),
}

/// The windows' chrome, drawn from pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chrome {
    /// The frame, its centre empty; the title strip, active and not.
    pub frame: Slice,
    pub title_active: Slice,
    pub title_inactive: Slice,
    /// The controls (fold, pin, close; normal, hovered, pressed) and the
    /// windows' icons (`WindowIcon`).
    pub controls: Sheet,
    pub icons: Sheet,
    /// The frame's band and the title strip's height.
    pub band: f32,
    pub title: f32,
    /// The title's face, size, ink and shadow.
    pub title_face: (&'static str, f32),
    pub title_ink: Color32,
    pub title_shadow: Color32,
    /// The body's tint, and its sunken edge: dark at the top and left,
    /// light at the bottom and right.
    pub body: Color32,
    pub body_dark: Color32,
    pub body_light: Color32,
    /// The window's drop shadow.
    pub shadow: egui::Shadow,
    /// Small type and the accent (rings, cursors, the now slot's rim).
    pub soft: Color32,
    pub accent: Color32,
    /// An etched rule: a dark line over a light one.
    pub etch_dark: Color32,
    pub etch_light: Color32,
    /// A task's due chip, the overdue one, and their ink.
    pub chip: Slice,
    pub chip_overdue: Slice,
    pub chip_ink: Color32,
}

/// A panel in a frame with a title: BEVEL DELUXE's windows (§14.17), or
/// LEADLIGHT's sashes (§14.18). The tasks, the notes, Next up and the popup
/// are laid out the same in both: room for the frame and the title above
/// the content, the frame's shapes laid under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Framed {
    Window(&'static Chrome),
    /// LEADLIGHT's task list: a sash with a head (§14.18).
    Sash(&'static leadlight::Lead),
    /// LEADLIGHT's notes: a light with a head, inside the right light's sash.
    Light(&'static leadlight::Lead),
}

impl Panels {
    /// The frame the skin's panels are drawn in, if they are framed.
    pub fn framed(self) -> Option<Framed> {
        match self {
            Panels::Windows(chrome) => Some(Framed::Window(chrome)),
            Panels::Sashes(lead) => Some(Framed::Sash(lead)),
            Panels::Glass | Panels::Mat => None,
        }
    }

    /// The frame of the notes: the panels' own, but LEADLIGHT's notes are a
    /// light inside the right light's sash (§14.18).
    pub fn notes_framed(self) -> Option<Framed> {
        match self {
            Panels::Sashes(lead) => Some(Framed::Light(lead)),
            other => other.framed(),
        }
    }
}

impl Framed {
    /// The room the frame takes above the content (with the title), at its
    /// sides, and below it.
    pub fn margins(self) -> [f32; 3] {
        match self {
            Framed::Window(c) => [c.band + c.title, c.band, c.band],
            Framed::Sash(l) => [l.frame + l.head + l.line, l.frame, l.rail],
            Framed::Light(l) => [leadlight::NOTES_HEAD + l.line + 1.0, 8.0, 0.0],
        }
    }

    /// The room between the title and the first row of a list.
    pub fn gap(self) -> f32 {
        match self {
            Framed::Window(_) => 4.0,
            Framed::Sash(_) | Framed::Light(_) => 0.0,
        }
    }

    /// A list row's inset within the frame's side.
    pub fn inset(self) -> f32 {
        match self {
            Framed::Window(_) => 2.0,
            Framed::Sash(_) | Framed::Light(_) => 0.0,
        }
    }

    /// The room between a list's rows: a sash's rows carry their came.
    pub fn row_gap(self) -> f32 {
        match self {
            Framed::Window(_) => 1.0,
            Framed::Sash(_) | Framed::Light(_) => 0.0,
        }
    }

    /// The title's height, within the top margin.
    pub fn title(self) -> f32 {
        match self {
            Framed::Window(c) => c.title,
            Framed::Sash(l) => l.head,
            Framed::Light(_) => leadlight::NOTES_HEAD,
        }
    }

    /// Where the title strip starts below the frame's top edge.
    pub fn title_top(self) -> f32 {
        match self {
            Framed::Window(c) => c.band,
            Framed::Sash(l) => l.frame,
            Framed::Light(_) => 0.0,
        }
    }

    /// Room kept at the title's right end: a window's controls.
    pub fn title_end(self) -> f32 {
        match self {
            Framed::Window(c) => 3.0 * c.controls.cell[0] + 10.0,
            Framed::Sash(_) | Framed::Light(_) => 10.0,
        }
    }

    /// Small type, and the accent (rings, the cursor).
    pub fn soft(self) -> Color32 {
        match self {
            Framed::Window(c) => c.soft,
            Framed::Sash(_) | Framed::Light(_) => Color32::from_rgba_unmultiplied_const(0xF4, 0xEA, 0xD3, 190),
        }
    }

    /// The writing's ink in the frame (the notes').
    pub fn ink(self) -> Color32 {
        match self {
            Framed::Window(_) => Color32::WHITE,
            Framed::Sash(_) | Framed::Light(_) => leadlight::CREAM,
        }
    }

    pub fn accent(self) -> Color32 {
        match self {
            Framed::Window(c) => c.accent,
            Framed::Sash(_) | Framed::Light(_) => leadlight::GOLD,
        }
    }

    /// The frame's shapes around `rect`, its outer edge: for a place kept
    /// before the content.
    pub fn shapes(self, painter: &Painter, rect: Rect, icon: WindowIcon, title: &str, active: bool) -> Vec<Shape> {
        match self {
            Framed::Window(c) => {
                let images = images::current();
                window_shapes(painter, c, images.as_deref(), rect, icon, title, active)
            }
            // LEADLIGHT's sashes and lights are painted by what they hold,
            // around it (§14.18): the task list's head and frame once its
            // rows are laid, the right light's whole.
            Framed::Sash(_) | Framed::Light(_) => Vec::new(),
        }
    }

    /// Where the content goes inside `rect`, with `pad` points of room.
    pub fn content(self, rect: Rect, pad: f32) -> Rect {
        match self {
            Framed::Window(c) => window_content(c, rect, pad),
            Framed::Sash(_) | Framed::Light(_) => {
                let [top, side, bottom] = self.margins();
                Rect::from_min_max(pos2(rect.left() + side + pad, rect.top() + top + pad), pos2(rect.right() - side - pad, rect.bottom() - bottom - pad))
            }
        }
    }
}

/// The icons of a window's title strip, as `Chrome::icons` holds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowIcon {
    Tasks,
    Weather,
    Notes,
    NextUp,
    Day,
}

/// The cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cards {
    /// The colour schemes' colours as they are; F6's neon applies.
    Plain,
    /// Flat gouache with a folded corner (`card_look`), whatever F6 says.
    Gouache,
    /// Muted, a dark edge and an inner highlight, the fold the paper's
    /// back, whatever F6 says (§14.17).
    Bevel(&'static BevelCards),
    /// LEADLIGHT's day: a jewel and its band, then cards of two pieces in
    /// fixed slots (`leadlight::paint_day`), whatever F6 says (§14.18).
    Leaded(&'static leadlight::Lead),
}

/// BEVEL DELUXE's cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevelCards {
    /// The hour tag and its ink.
    pub tag: Slice,
    pub tag_ink: Color32,
    /// The edge, the inner highlight, and the ink on a light card.
    pub edge: Color32,
    pub highlight: Color32,
    pub dark_ink: Color32,
}

/// The calendar's cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cells {
    /// v2.0.0's frames: corners rounded 14, a black wash that comes in with
    /// the row, a white edge; hovered, a white wash (`cell_shapes`).
    Frames,
    /// Pictures: a well, a hovered cell and today's, faded in with the row.
    Images(&'static CellImages),
    /// LEADLIGHT's panes: clear glass sharing brass came with its
    /// neighbours, today's gilded (`leadlight::pane_shapes`).
    Leaded(&'static leadlight::Lead),
}

/// The cells' pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellImages {
    pub cell: Slice,
    pub hover: Slice,
    pub today: Slice,
}

/// The forecast's slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weather {
    /// The icons, the hour at the top, the temperature at the right.
    Icons,
    /// Line pictograms (`paint_sky`), the temperature large in Instrument Serif.
    Pictograms,
    /// Sprites, each slot one centred column: the hour, the sky, the
    /// temperature (§14.17).
    Sprites(&'static Sprites),
    /// LEADLIGHT's frieze: 24 small lights across the calendar's head, the
    /// sky above the days (§14.18).
    Frieze(&'static leadlight::Lead),
}

/// A forecast drawn from sprite sheets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprites {
    /// The skies, large and small: sheets, each with the skies it holds in
    /// the order of its cells (`weather::sky_symbol`'s names).
    pub large: &'static [(Sheet, &'static [&'static str])],
    pub small: &'static [(Sheet, &'static [&'static str])],
    /// The slot of now.
    pub now: Slice,
    /// The temperature's face and size.
    pub temperature: (&'static str, f32),
}

impl Sprites {
    /// The sheet and the cell of the sky `symbol` among `sheets`, if one
    /// holds it.
    pub fn find(sheets: &[(Sheet, &[&str])], symbol: &str) -> Option<(Sheet, usize)> {
        sheets.iter().find_map(|(sheet, symbols)| symbols.iter().position(|s| *s == symbol).map(|at| (*sheet, at)))
    }
}

/// The faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Faces {
    /// F9's choice, at today's sizes.
    Trial,
    /// PASSE-PARTOUT's: Source Serif 4 for reading, Instrument Serif for
    /// the large words, whatever F9 says.
    Gallery,
    /// The skin's own, whatever F9 says (§14.17).
    Set(&'static FaceSet),
}

/// A skin's own faces: for the names and for the cards, each a name, its
/// file and the scale that brings it to the size the designer set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceSet {
    pub reading: (&'static str, &'static [u8], f32),
    pub cards: (&'static str, &'static [u8], f32),
}

/// Today's glass.
pub static GLASS: Skin = Skin {
    id: TrialSkin::Glass,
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
    own_screen: false,
};

/// Ines's PASSE-PARTOUT (§14.14).
pub static PASSE_PARTOUT: Skin = Skin {
    id: TrialSkin::PassePartout,
    ink: Ink::Of(IVORY),
    paint: Paint::Gouache,
    backdrop: Backdrop::Mat,
    top_bar: TopBar::Mat,
    clock: Clock::InBar { face: "display", size: 32.0, ink: IVORY, date: Color32::from_rgba_unmultiplied_const(241, 232, 216, 190), nudge: 1.0 },
    panels: Panels::Mat,
    cards: Cards::Gouache,
    cells: Cells::Frames,
    weather: Weather::Pictograms,
    faces: Faces::Gallery,
    glow: None,
    layout: None,
    files: &[],
    grid: V2_GRID,
    palette: None,
    own_screen: false,
};

/// The description of `skin`.
pub fn of(skin: TrialSkin) -> &'static Skin {
    match skin {
        TrialSkin::Glass => &GLASS,
        TrialSkin::PassePartout => &PASSE_PARTOUT,
        TrialSkin::BevelDeluxe => &bevel::BEVEL_DELUXE,
        TrialSkin::Leadlight => &leadlight::LEADLIGHT,
        TrialSkin::Console => &console::CONSOLE,
    }
}

/// The skin, as `TrialSkin::ALL`'s index.
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Sets the skin from now on.
pub fn set(skin: TrialSkin) {
    let at = TrialSkin::ALL.iter().position(|s| *s == skin).unwrap_or(0);
    CURRENT.store(at as u8, Ordering::Relaxed);
}

/// The skin's description.
pub fn current() -> &'static Skin {
    of(TrialSkin::ALL[usize::from(CURRENT.load(Ordering::Relaxed)) % TrialSkin::ALL.len()])
}

/// The type, the bevels and the rules.
pub const IVORY: Color32 = Color32::from_rgb(241, 232, 216);
/// The mat board.
pub const UMBER: Color32 = Color32::from_rgb(43, 36, 31);
/// The mat a shade deeper: the top bar, the tags.
pub const DEEP: Color32 = Color32::from_rgb(31, 26, 22);
/// The gallery's red dot: today.
pub const VERMILION: Color32 = Color32::from_rgb(217, 69, 47);
/// "tomorrow" and the like, the vermilion lighter.
pub const VERMILION_LIGHT: Color32 = Color32::from_rgb(240, 138, 114);
/// The notepad's wall label, and its ink.
pub const LABEL: Color32 = Color32::from_rgb(227, 217, 198);
pub const LABEL_INK: Color32 = Color32::from_rgb(91, 78, 67);
/// Dark type on a light card.
pub const CARD_DARK_INK: Color32 = Color32::from_rgb(36, 29, 24);

/// Ivory at `alpha`.
pub fn ivory(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(241, 232, 216, alpha)
}

impl Skin {
    /// Text and rule ink at `alpha`: white is exactly
    /// `Color32::from_white_alpha(alpha)`.
    pub fn ink(&self, alpha: u8) -> Color32 {
        match self.ink {
            Ink::White => Color32::from_white_alpha(alpha),
            Ink::Of(c) => Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha),
        }
    }

    /// A thing's colour as the skin paints it, its alpha kept (a faint span
    /// stays faint).
    pub fn tint(&self, color: Color32) -> Color32 {
        match self.paint {
            Paint::AsIs => color,
            Paint::Gouache => {
                let g = gouache(color);
                Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), color.a())
            }
        }
    }

    /// A thing's colour lit toward ivory, for small type in its colour on
    /// the mat; as it is where the skin paints colours as they are.
    pub fn lit(&self, color: Color32) -> Color32 {
        match self.paint {
            Paint::AsIs => color,
            Paint::Gouache => {
                let g = mix(gouache(color), IVORY, 0.3);
                Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), color.a())
            }
        }
    }

    /// How a card of colour `card` paints in this skin, `neon` whether F6's
    /// neon is on: the gouache wins over the neon.
    pub fn card_paint(&self, card: Color32, neon: bool) -> CardPaint {
        match self.cards {
            Cards::Gouache => CardPaint::Gouache(card_look(card)),
            Cards::Bevel(bevel) => CardPaint::Bevel(bevel_look(card, bevel)),
            // LEADLIGHT draws its days whole (`leadlight::paint_day`): the
            // card widgets are not used.
            Cards::Leaded(_) => CardPaint::Plain,
            Cards::Plain if neon => CardPaint::Neon(crate::neon::neon(card)),
            Cards::Plain => CardPaint::Plain,
        }
    }
}

/// `Skin::ink` of the skin.
pub fn ink(alpha: u8) -> Color32 {
    current().ink(alpha)
}

/// `Skin::tint` of the skin.
pub fn tint(color: Color32) -> Color32 {
    current().tint(color)
}

/// `Skin::lit` of the skin.
pub fn lit(color: Color32) -> Color32 {
    current().lit(color)
}

/// `color` as gouache: opaque, its hue kept, a fifth of the way toward a
/// warm earth, so it sits on umber (Ines: "flat, opaque and slightly
/// earthy"). A palette's translucent slot is taken at its own colour.
pub fn gouache(color: Color32) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let earth = [120.0, 98.0, 80.0];
    let mix = |c: u8, e: f32| (f32::from(c) * 0.78 + e * 0.22).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(mix(r, earth[0]), mix(g, earth[1]), mix(b, earth[2]))
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn luminance(c: Color32) -> f32 {
    0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b())
}

/// What a card paints in PASSE-PARTOUT, from its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardLook {
    /// Opaque gouache.
    pub fill: Color32,
    /// The bent edge: the paper's core showing at the bend.
    pub fold: Color32,
    /// The bend itself, along the fold's diagonal.
    pub bend: Stroke,
    /// A fine dark edge.
    pub edge: Stroke,
    /// The name's ink: ivory, or umber on a light card.
    pub text: Color32,
    /// The ground of the text's halo: the card, or none under dark ink.
    pub ground: Color32,
}

/// A card's look from its colour.
pub fn card_look(card: Color32) -> CardLook {
    let fill = gouache(card);
    let light = luminance(fill) > 150.0;
    CardLook {
        fill,
        fold: mix(fill, IVORY, 0.26),
        bend: Stroke::new(1.2, ivory(230)),
        edge: Stroke::new(1.0, Color32::from_black_alpha(71)),
        text: if light { CARD_DARK_INK } else { Color32::from_rgba_unmultiplied(248, 242, 232, 245) },
        ground: if light { Color32::TRANSPARENT } else { fill },
    }
}

/// Paints a numbered card in PASSE-PARTOUT, in place of its fill and its
/// outline: its outline as it shows (`neon::outline_and_fold`) in gouache,
/// the fold lighter with its bend, and the edge.
pub fn paint_card(card: &Painter, path: &[Pos2], look: &CardLook) {
    let (outline, fold) = crate::neon::outline_and_fold(path);
    card.add(Shape::convex_polygon(outline.clone(), look.fill, Stroke::NONE));
    if let Some(fold) = fold {
        card.add(Shape::convex_polygon(fold.to_vec(), look.fold, Stroke::NONE));
        card.add(Shape::line_segment([fold[0], fold[2]], look.bend));
    }
    card.add(Shape::closed_line(outline, look.edge));
}

/// `paint_card` for the rounded rectangle of a card with no number.
pub fn paint_rect_card(card: &Painter, rect: Rect, radius: CornerRadius, look: &CardLook) {
    card.rect(rect, radius, look.fill, look.edge, StrokeKind::Inside);
}

/// How a card paints, by the skin's cards and on plain cards F6's neon
/// (§14.13): the gouache wins over the neon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CardPaint {
    /// Its colour as it is, with the style's outline.
    Plain,
    /// Dark glass lit from its edges in its colour.
    Neon(crate::neon::Neon),
    /// Gouache with its fold.
    Gouache(CardLook),
    /// BEVEL DELUXE's: muted, a dark edge and an inner highlight.
    Bevel(BevelLook),
}

/// What a card paints in BEVEL DELUXE, from its colour (§14.17).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevelLook {
    /// The card's colour muted, at alpha 0.92.
    pub fill: Color32,
    /// The fold: the paper's back, the hue × 0.68.
    pub fold: Color32,
    /// The dark edge, and the highlight a little inside it.
    pub edge: Stroke,
    pub highlight: Stroke,
    /// The name's ink, and the ground of its halo (none under dark ink).
    pub text: Color32,
    pub ground: Color32,
}

/// A card's look in BEVEL DELUXE: its colour a sixth of the way toward a
/// cool grey (Ines: "the slot colour at α 0.92, muted"), white ink, or a
/// deep plum on a light card.
pub fn bevel_look(card: Color32, bevel: &BevelCards) -> BevelLook {
    let muted = mix(card, Color32::from_rgb(96, 92, 108), 0.16);
    let light = luminance(muted) > 150.0;
    let back = |c: u8| (f32::from(c) * 0.68).round() as u8;
    BevelLook {
        fill: Color32::from_rgba_unmultiplied(muted.r(), muted.g(), muted.b(), 235),
        fold: Color32::from_rgba_unmultiplied(back(muted.r()), back(muted.g()), back(muted.b()), 235),
        edge: Stroke::new(1.0, bevel.edge),
        highlight: Stroke::new(2.0, bevel.highlight),
        text: if light { bevel.dark_ink } else { Color32::WHITE },
        ground: if light { Color32::TRANSPARENT } else { muted },
    }
}

/// `outline`, a convex outline, moved `by` points inward along its edges'
/// normals: the inner highlight's path.
fn inset(outline: &[Pos2], by: f32) -> Vec<Pos2> {
    let n = outline.len();
    if n < 3 {
        return outline.to_vec();
    }
    // Which way is inward: the outline's winding.
    let area: f32 = (0..n).map(|i| outline[i].x * outline[(i + 1) % n].y - outline[(i + 1) % n].x * outline[i].y).sum();
    let side = if area >= 0.0 { 1.0 } else { -1.0 };
    let normal = |a: Pos2, b: Pos2| {
        let d = (b - a).normalized();
        vec2(-d.y, d.x) * side
    };
    (0..n)
        .map(|i| {
            let (prev, here, next) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
            let (n1, n2) = (normal(prev, here), normal(here, next));
            let bisector = (n1 + n2).normalized();
            let cos = bisector.dot(n1).max(0.3);
            here + bisector * (by / cos)
        })
        .collect()
}

/// Paints a numbered card in BEVEL DELUXE: its outline as it shows
/// (`neon::outline_and_fold`), the fold the paper's back, the highlight just
/// inside the edge, then the edge.
pub fn paint_bevel_card(card: &Painter, path: &[Pos2], look: &BevelLook) {
    let (outline, fold) = crate::neon::outline_and_fold(path);
    card.add(Shape::convex_polygon(outline.clone(), look.fill, Stroke::NONE));
    if let Some(fold) = fold {
        card.add(Shape::convex_polygon(fold.to_vec(), look.fold, Stroke::NONE));
    }
    card.add(Shape::closed_line(inset(&outline, 1.5), look.highlight));
    card.add(Shape::closed_line(outline, look.edge));
}

/// `paint_bevel_card` for the rounded rectangle of a card with no number.
pub fn paint_bevel_rect_card(card: &Painter, rect: Rect, radius: CornerRadius, look: &BevelLook) {
    card.rect_filled(rect, radius, look.fill);
    card.rect_stroke(rect.shrink(1.5), radius, look.highlight, StrokeKind::Middle);
    card.rect_stroke(rect, radius, look.edge, StrokeKind::Inside);
}

/// How a card of colour `card` paints now (`Skin::card_paint`).
pub fn card_paint(card: Color32) -> CardPaint {
    current().card_paint(card, crate::neon::is_on())
}

impl CardPaint {
    /// The ground of the card's text halo (§14.9): the card, its glass, or
    /// none under dark ink.
    pub fn ground(&self, card: Color32) -> Color32 {
        match self {
            CardPaint::Plain => card,
            CardPaint::Neon(neon) => neon.body,
            CardPaint::Gouache(look) => look.ground,
            CardPaint::Bevel(look) => look.ground,
        }
    }

    /// The ink of the card's name.
    pub fn name_ink(&self) -> Color32 {
        match self {
            CardPaint::Plain => Color32::from_gray(150),
            CardPaint::Neon(neon) => neon.text,
            CardPaint::Gouache(look) => look.text,
            CardPaint::Bevel(look) => look.text,
        }
    }
}

/// A card's hour tag at `rect`: on plain cards a faint dark pill with a
/// hairline, on gouache a deep mat tag with an ivory hairline.
pub fn paint_tag(painter: &Painter, rect: Rect) {
    match current().cards {
        Cards::Plain => {
            painter.rect_filled(rect, 6.0, Color32::from_black_alpha(40));
            painter.rect_stroke(rect, 6.0, Stroke::new(0.1, Color32::from_white_alpha(120)), StrokeKind::Middle);
        }
        Cards::Gouache => {
            painter.rect_filled(rect, CornerRadius::same(2), DEEP);
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(0.8, ivory(115)), StrokeKind::Inside);
        }
        Cards::Bevel(bevel) => {
            if let Some(images) = images::current() {
                painter.add(images.nine(&bevel.tag, rect, Color32::WHITE));
            }
        }
        Cards::Leaded(_) => {}
    }
}

/// The ink of a card's hour tag.
pub fn tag_ink() -> Color32 {
    match current().cards {
        Cards::Plain => Color32::from_white_alpha(150),
        Cards::Gouache => ivory(217),
        Cards::Bevel(bevel) => bevel.tag_ink,
        Cards::Leaded(_) => leadlight::CREAM,
    }
}

/// A day number's ink: on gouache today's ivory, the others a little
/// dimmer; on BEVEL DELUXE's cards white; else `fallback`, the style's.
pub fn number_ink(today: bool, fallback: Color32) -> Color32 {
    match current().cards {
        Cards::Plain => fallback,
        Cards::Gouache if today => IVORY,
        Cards::Gouache => ivory(215),
        Cards::Bevel(_) => Color32::WHITE,
        Cards::Leaded(_) => leadlight::CREAM,
    }
}

/// A calendar cell's frame at `rect`, as the skin draws it: `fill` is the
/// alpha the card animation gives the cell as its row comes in (5 to 60,
/// `show_calendar`), `hovered` whether the pointer is on it, `today` whether
/// it is today. The frames used to be drawn in the animation's own code; the
/// owner, v2.0.1: "you can stop treating the animation as a holy grail. If a
/// skin messes up the rectangles then I simply won't use it." Pictures fade
/// in with the row as the frames' wash does, from nothing at 5 to whole at
/// 60; without them loaded they draw nothing.
pub fn cell_shapes(cells: Cells, images: Option<&images::Images>, rect: Rect, fill: u8, hovered: bool, today: bool) -> Vec<Shape> {
    use egui::epaint::RectShape;
    match cells {
        Cells::Frames => {
            let corner = CornerRadius::same(14);
            let (wash, edge) = if hovered {
                (Color32::from_white_alpha(fill - 5), Color32::from_white_alpha(fill + 40))
            } else {
                (Color32::from_black_alpha(fill), Color32::from_white_alpha(fill - 5))
            };
            vec![
                RectShape::filled(rect, corner, wash).into(),
                RectShape::stroke(rect, corner, Stroke::new(1.5, edge), StrokeKind::Outside).into(),
            ]
        }
        Cells::Images(pictures) => {
            let Some(images) = images else { return Vec::new() };
            let slice = if hovered {
                &pictures.hover
            } else if today {
                &pictures.today
            } else {
                &pictures.cell
            };
            let faded = ((f32::from(fill.saturating_sub(5)) / 55.0).clamp(0.0, 1.0) * 255.0).round() as u8;
            vec![images.nine(slice, rect, Color32::from_white_alpha(faded))]
        }
        // LEADLIGHT's panes are its days', drawn whole (`leadlight::paint_day`),
        // and its came once all are laid (`leadlight::grid_shapes`).
        Cells::Leaded(_) => Vec::new(),
    }
}

/// `cell_shapes` of the skin, painted.
pub fn paint_cell(painter: &Painter, rect: Rect, fill: u8, hovered: bool, today: bool) {
    let images = images::current();
    painter.extend(cell_shapes(current().cells, images.as_deref(), rect, fill, hovered, today));
}

/// A window's chrome around `rect`, its outer edge (§14.17): the drop
/// shadow, the body's tint and its sunken edge, the frame, the title strip
/// with `icon` and `title`, and the controls. As shapes, for a place kept
/// before the window's content (`Painter::set`), so that they lie under it.
pub fn window_shapes(painter: &Painter, chrome: &Chrome, images: Option<&images::Images>, rect: Rect, icon: WindowIcon, title: &str, active: bool) -> Vec<Shape> {
    let rect = Rect::from_min_max(rect.min.round(), rect.max.round());
    let inner = rect.shrink(chrome.band);
    let strip = Rect::from_min_max(inner.min, egui::pos2(inner.right(), inner.top() + chrome.title));
    let body = Rect::from_min_max(egui::pos2(inner.left(), strip.bottom()), inner.max);
    let mut shapes: Vec<Shape> = vec![chrome.shadow.as_shape(rect, CornerRadius::ZERO).into()];
    shapes.push(Shape::rect_filled(body, CornerRadius::ZERO, chrome.body));
    let (dark, light) = (Stroke::new(1.0, chrome.body_dark), Stroke::new(1.0, chrome.body_light));
    shapes.push(Shape::line_segment([body.left_top() + vec2(0.5, 0.5), body.right_top() + vec2(-0.5, 0.5)], dark));
    shapes.push(Shape::line_segment([body.left_top() + vec2(0.5, 0.5), body.left_bottom() + vec2(0.5, -0.5)], dark));
    shapes.push(Shape::line_segment([body.left_bottom() + vec2(0.5, -0.5), body.right_bottom() + vec2(-0.5, -0.5)], light));
    shapes.push(Shape::line_segment([body.right_top() + vec2(-0.5, 0.5), body.right_bottom() + vec2(-0.5, -0.5)], light));
    let Some(images) = images else { return shapes };
    shapes.push(images.nine(&chrome.frame, rect, Color32::WHITE));
    shapes.push(images.nine(if active { &chrome.title_active } else { &chrome.title_inactive }, strip, Color32::WHITE));
    let icon_at = Rect::from_min_size(egui::pos2(strip.left() + 3.0, strip.center().y - chrome.icons.cell[1] / 2.0), Vec2::from(chrome.icons.cell));
    shapes.push(images.sprite(&chrome.icons, icon as usize, 0, icon_at, Color32::WHITE));
    let font = egui::FontId::new(chrome.title_face.1, egui::FontFamily::Name(chrome.title_face.0.into()));
    let galley = painter.layout_no_wrap(title.to_uppercase(), font, chrome.title_ink);
    let at = egui::pos2(strip.left() + 22.0, (strip.center().y - galley.size().y / 2.0).round());
    shapes.push(Shape::galley_with_override_text_color(at + vec2(1.0, 1.0), galley.clone(), chrome.title_shadow));
    shapes.push(Shape::galley(at, galley, chrome.title_ink));
    let cell = Vec2::from(chrome.controls.cell);
    for k in 0..3 {
        let x = strip.right() - 2.0 - (3 - k) as f32 * cell.x - (2 - k) as f32 * 2.0;
        let at = Rect::from_min_size(egui::pos2(x, strip.center().y - cell.y / 2.0), cell);
        shapes.push(images.sprite(&chrome.controls, k, 0, at, Color32::WHITE));
    }
    shapes
}

/// Where a window's content goes inside `rect`, its outer edge: inside the
/// frame and under the title strip, with `pad` points of room.
pub fn window_content(chrome: &Chrome, rect: Rect, pad: f32) -> Rect {
    Rect::from_min_max(
        egui::pos2(rect.left() + chrome.band + pad, rect.top() + chrome.band + chrome.title + pad),
        egui::pos2(rect.right() - chrome.band - pad, rect.bottom() - chrome.band - pad),
    )
}

/// The mat's board fibre, a tile of `MAT_TILE` pixels, made once: umber with
/// a faint grain and fibres along it. Mirrored as it repeats, so it has no
/// seams.
pub const MAT_TILE: usize = 256;

pub fn mat_pixels() -> Vec<Color32> {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 33) as u32
    };
    let mut shade = vec![0.0f32; MAT_TILE * MAT_TILE];
    // A faint grain.
    for v in &mut shade {
        *v = (next() % 1000) as f32 / 1000.0 * 2.4 - 1.2;
    }
    // Fibres: short light and dark strokes along the board.
    for _ in 0..900 {
        let (x, y) = ((next() as usize) % MAT_TILE, (next() as usize) % MAT_TILE);
        let length = 6 + (next() % 26) as usize;
        let lift = if next() % 2 == 0 { 1.6 } else { -1.4 };
        let drift = (next() % 3) as i32 - 1;
        for k in 0..length {
            let yy = (y as i32 + drift * (k as i32) / 9).rem_euclid(MAT_TILE as i32) as usize;
            shade[yy * MAT_TILE + (x + k) % MAT_TILE] += lift;
        }
    }
    shade
        .into_iter()
        .map(|d| {
            let c = |base: u8| (f32::from(base) + d).round().clamp(0.0, 255.0) as u8;
            Color32::from_rgb(c(UMBER.r()), c(UMBER.g()), c(UMBER.b()))
        })
        .collect()
}

/// A window's frame: the cut's shadow falling inward, then a 2-point ivory
/// bevel with a dark line inside it. Over the photograph at `rect`.
pub fn window_frame(rect: Rect, radius: u8) -> Vec<Shape> {
    use egui::epaint::RectShape;
    let r = CornerRadius::same(radius);
    let inner = |k: f32| CornerRadius::same(radius.saturating_sub(k as u8));
    vec![
        RectShape::stroke(rect.shrink(3.0), inner(3.0), Stroke::new(2.0, Color32::from_black_alpha(80)), StrokeKind::Inside).into(),
        RectShape::stroke(rect.shrink(5.0), inner(5.0), Stroke::new(2.0, Color32::from_black_alpha(38)), StrokeKind::Inside).into(),
        RectShape::stroke(rect.shrink(7.0), inner(7.0), Stroke::new(2.0, Color32::from_black_alpha(16)), StrokeKind::Inside).into(),
        RectShape::stroke(rect, r, Stroke::new(2.0, Color32::from_rgba_unmultiplied(236, 226, 207, 235)), StrokeKind::Inside).into(),
        RectShape::stroke(rect.shrink(2.0), inner(2.0), Stroke::new(1.0, Color32::from_black_alpha(90)), StrokeKind::Inside).into(),
    ]
}

/// The weather's kinds of sky, for the pictograms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Few,
    Overcast,
    Fog,
    Rain,
    Snow,
    Thunder,
}

/// The sky of a WMO weather code.
pub fn sky(wmo: i32) -> Sky {
    match wmo {
        0 => Sky::Clear,
        1 | 2 => Sky::Few,
        3 => Sky::Overcast,
        45 | 48 => Sky::Fog,
        71..=77 | 85 | 86 => Sky::Snow,
        95..=99 => Sky::Thunder,
        51..=67 | 80..=82 => Sky::Rain,
        _ => Sky::Overcast,
    }
}

/// Ines's cloud in a 48-point box: a flat base, a small bump on the right,
/// a large one, a small one on the left. As open strokes, one a part: a
/// closed outline meets itself at sharp corners, and egui's mitred joins
/// shot out of them as long lines across the screen.
fn cloud(at: Pos2, scale: f32) -> Vec<Vec<Pos2>> {
    let p = |x: f32, y: f32| at + vec2(x, y) * scale;
    let arc = |c: (f32, f32), r: f32, from: f32, to: f32| {
        (0..=10)
            .map(|i| {
                let a = (from + (to - from) * i as f32 / 10.0).to_radians();
                p(c.0 + r * a.cos(), c.1 + r * a.sin())
            })
            .collect::<Vec<Pos2>>()
    };
    vec![
        vec![p(15.0, 34.0), p(34.0, 34.0)],
        arc((34.5, 27.5), 6.5, 90.0, -85.0),
        arc((25.6, 24.2), 10.0, -18.0, -158.0),
        arc((15.6, 27.2), 7.0, -95.0, -265.0),
    ]
}

/// An original line pictogram of `sky` (by day or by night) in `rect`, in
/// `color`: Ines's sun, moon, cloud and rain, drawn rather than pictured.
pub fn paint_sky(painter: &Painter, rect: Rect, sky: Sky, day: bool, color: Color32, width: f32) {
    let s = rect.width().min(rect.height()) / 48.0;
    let at = rect.min;
    let p = |x: f32, y: f32| at + vec2(x, y) * s;
    let stroke = Stroke::new(width, color);
    let back = Stroke::new(width, color.gamma_multiply(0.55));
    let sun = |c: Pos2, r: f32| {
        painter.circle_stroke(c, r * s, stroke);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let d = Vec2::angled(a);
            painter.line_segment([c + d * (r + 3.2) * s, c + d * (r + 7.2) * s], stroke);
        }
    };
    let moon = |c: Pos2, r: f32| {
        // The lit edge's long arc and the inner arc, each open (`cloud`).
        let outer: Vec<Pos2> = (0..=20).map(|i| c + Vec2::angled((60.0 + 240.0 * i as f32 / 20.0).to_radians()) * r * s).collect();
        let inner_centre = c + vec2(r * 0.42, -r * 0.30) * s;
        let inner: Vec<Pos2> = (0..=14).map(|i| inner_centre + Vec2::angled((300.0 - 240.0 * i as f32 / 14.0).to_radians()) * r * 0.78 * s).collect();
        painter.add(Shape::line(outer, stroke));
        painter.add(Shape::line(inner, stroke));
    };
    let outline = |parts: Vec<Vec<Pos2>>, stroke: Stroke| {
        for part in parts {
            painter.add(Shape::line(part, stroke));
        }
    };
    match sky {
        Sky::Clear if day => sun(p(24.0, 24.0), 8.5),
        Sky::Clear => moon(p(24.0, 24.0), 11.0),
        Sky::Few => {
            if day {
                sun(p(17.0, 17.0), 6.2);
            } else {
                moon(p(15.0, 15.0), 8.0);
            }
            outline(cloud(at + vec2(4.0, 6.0) * s, 0.9 * s), stroke);
        }
        Sky::Overcast | Sky::Fog => {
            outline(cloud(at + vec2(6.0, -3.0) * s, 0.75 * s), back);
            outline(cloud(at + vec2(0.0, 3.0) * s, s), stroke);
            if sky == Sky::Fog {
                for y in [41.0, 45.0] {
                    painter.line_segment([p(12.0, y), p(36.0, y)], stroke);
                }
            }
        }
        Sky::Rain | Sky::Snow | Sky::Thunder => {
            outline(cloud(at + vec2(0.0, -4.0) * s, s), stroke);
            match sky {
                Sky::Rain => {
                    for x in [19.0, 25.5, 32.0] {
                        painter.line_segment([p(x, 37.0), p(x - 2.6, 43.5)], stroke);
                    }
                }
                Sky::Snow => {
                    for x in [18.0, 25.0, 32.0] {
                        painter.circle_filled(p(x, 40.0), width * 0.9, color);
                    }
                }
                _ => {
                    painter.add(Shape::line(vec![p(26.0, 34.0), p(21.0, 41.0), p(26.0, 41.0), p(21.5, 47.0)], stroke));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The calendar's cells were the card animation's numbers until LEADLIGHT
    /// brought cells of its own (§14.18): the glass, PASSE-PARTOUT and BEVEL
    /// DELUXE keep v2.0.0's, as the owner tuned them, and only LEADLIGHT has
    /// others. Change these only on the owner's word.
    #[test]
    fn the_glass_keeps_the_owners_grid() {
        assert_eq!(V2_GRID, Grid { cell: [160.0, 215.0], gap: [14.0, 10.0] });
        for skin in TrialSkin::ALL {
            let grid = of(skin).grid;
            match skin {
                TrialSkin::Leadlight => assert_ne!(grid, V2_GRID, "LEADLIGHT's panes are its own"),
                TrialSkin::Glass | TrialSkin::PassePartout | TrialSkin::BevelDeluxe | TrialSkin::Console => assert_eq!(grid, V2_GRID, "{skin:?}"),
            }
        }
    }

    /// The glass's helpers give its colours unchanged; PASSE-PARTOUT's, ivory
    /// and gouache, exactly as they did before skins were descriptions.
    #[test]
    fn each_skin_inks_and_paints_as_before() {
        let red = Color32::from_rgba_unmultiplied(200, 60, 60, 110);
        for alpha in 0..=255 {
            assert_eq!(GLASS.ink(alpha), Color32::from_white_alpha(alpha));
            assert_eq!(PASSE_PARTOUT.ink(alpha), ivory(alpha));
        }
        assert_eq!(GLASS.tint(red), red);
        assert_eq!(GLASS.lit(red), red);
        let g = gouache(red);
        assert_eq!(PASSE_PARTOUT.tint(red), Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), 110), "gouache, the alpha kept");
        // The skin is the process's: read here without setting it.
        if current().id == TrialSkin::Glass {
            assert_eq!(ink(150), Color32::from_white_alpha(150));
            assert_eq!(number_ink(true, Color32::WHITE), Color32::WHITE);
        }
    }

    /// Every skin F4 goes through has its own description, and the two so
    /// far hold what their code drew before: the glass's clock in Space Mono
    /// 24, PASSE-PARTOUT's in Instrument Serif 32 with the date in ivory.
    #[test]
    fn every_skin_has_a_description_of_its_own() {
        for skin in TrialSkin::ALL {
            assert_eq!(of(skin).id, skin);
        }
        assert_ne!(GLASS, PASSE_PARTOUT);
        let Clock::InBar { face, size, ink, .. } = GLASS.clock else { panic!("the glass's clock is in the bar") };
        assert_eq!((face, size, ink), ("space", 24.0, Color32::from_white_alpha(240)));
        let Clock::InBar { face, size, date, nudge, .. } = PASSE_PARTOUT.clock else { panic!("PASSE-PARTOUT's clock is in the bar") };
        assert_eq!((face, size, date, nudge), ("display", 32.0, ivory(190), 1.0));
        // BEVEL DELUXE is drawn for layout A, its clock on a plate, its
        // pictures loaded with it; the two before it have none.
        assert_eq!(bevel::BEVEL_DELUXE.layout, Some(TrialLayout::A));
        assert!(matches!(bevel::BEVEL_DELUXE.clock, Clock::Plate(_)));
        assert!(!bevel::BEVEL_DELUXE.files.is_empty());
        assert!(GLASS.files.is_empty() && PASSE_PARTOUT.files.is_empty());
        assert_eq!((GLASS.layout, PASSE_PARTOUT.layout), (None, None), "they follow F8");
        // Only CONSOLE is a screen of its own; the others share today's.
        for skin in TrialSkin::ALL {
            assert_eq!(of(skin).own_screen, skin == TrialSkin::Console, "{skin:?}");
        }
    }

    /// A card paints by its skin: on plain cards F6's neon applies, gouache
    /// wins over it.
    #[test]
    fn the_gouache_wins_over_the_neon() {
        let blue = Color32::from_rgba_unmultiplied(70, 110, 220, 140);
        assert_eq!(GLASS.card_paint(blue, false), CardPaint::Plain);
        assert!(matches!(GLASS.card_paint(blue, true), CardPaint::Neon(_)));
        assert_eq!(PASSE_PARTOUT.card_paint(blue, true), CardPaint::Gouache(card_look(blue)));
        assert_eq!(CardPaint::Plain.ground(blue), blue, "the plain card's halo is a shade of it");
        assert_eq!(CardPaint::Plain.name_ink(), Color32::from_gray(150));
    }

    /// The cells are the skin's now, and the frames are v2.0.0's to the
    /// colour: a black wash that comes in with the row (5 to 60) and a white
    /// edge 1.5 wide outside it, corners rounded 14; hovered, a white wash.
    #[test]
    fn the_frames_are_v2_0_0s() {
        use egui::epaint::RectShape;
        let rect = Rect::from_min_size(egui::pos2(10.0, 20.0), vec2(160.0, 215.0));
        let corner = CornerRadius::same(14);
        let at = |fill: u8, hovered: bool| cell_shapes(Cells::Frames, None, rect, fill, hovered, false);
        assert_eq!(
            at(60, false),
            [
                Shape::from(RectShape::filled(rect, corner, Color32::from_black_alpha(60))),
                Shape::from(RectShape::stroke(rect, corner, Stroke::new(1.5, Color32::from_white_alpha(55)), StrokeKind::Outside)),
            ]
        );
        assert_eq!(
            at(60, true),
            [
                Shape::from(RectShape::filled(rect, corner, Color32::from_white_alpha(55))),
                Shape::from(RectShape::stroke(rect, corner, Stroke::new(1.5, Color32::from_white_alpha(100)), StrokeKind::Outside)),
            ]
        );
        assert_eq!(cell_shapes(Cells::Frames, None, rect, 60, false, true), at(60, false), "today is no different");
        assert_eq!(at(5, false)[1], Shape::from(RectShape::stroke(rect, corner, Stroke::new(1.5, Color32::TRANSPARENT), StrokeKind::Outside)), "a row coming in: no edge yet");
        assert_eq!(GLASS.cells, Cells::Frames);
        assert_eq!(PASSE_PARTOUT.cells, Cells::Frames);
    }

    /// BEVEL DELUXE's cells are its pictures, faded in with the row as the
    /// frames' wash is (from nothing at 5 to whole at 60), the hovered and
    /// today's their own; without the pictures loaded, nothing.
    #[test]
    fn picture_cells_fade_in_with_the_row() {
        let ctx = egui::Context::default();
        let images = images::Images::load(&ctx, bevel::FILES);
        let Cells::Images(pictures) = bevel::BEVEL_DELUXE.cells else { panic!("BEVEL DELUXE's cells are pictures") };
        let rect = Rect::from_min_size(egui::pos2(10.0, 20.0), vec2(160.0, 215.0));
        let tint = |fill: u8| match cell_shapes(Cells::Images(pictures), Some(&images), rect, fill, false, false).as_slice() {
            [Shape::Mesh(mesh)] => mesh.vertices[0].color,
            other => panic!("one mesh, not {other:?}"),
        };
        assert_eq!(tint(5), Color32::TRANSPARENT, "a row coming in");
        assert_eq!(tint(60), Color32::WHITE, "a row in");
        assert!(tint(33).a() > 100 && tint(33).a() < 160, "half way: {:?}", tint(33));
        let texture = |hovered: bool, today: bool| match cell_shapes(Cells::Images(pictures), Some(&images), rect, 60, hovered, today).as_slice() {
            [Shape::Mesh(mesh)] => mesh.texture_id,
            other => panic!("one mesh, not {other:?}"),
        };
        assert_ne!(texture(false, false), texture(false, true), "today has its own");
        assert_ne!(texture(false, false), texture(true, false), "so has the hovered cell");
        assert_eq!(texture(true, true), texture(true, false), "hovered wins over today");
        assert!(cell_shapes(Cells::Images(pictures), None, rect, 60, false, false).is_empty());
    }

    /// A BEVEL DELUXE card is its colour muted, nearly opaque; its fold the
    /// paper's back, darker; a dark edge with a light highlight inside it;
    /// white ink, or a deep plum on a light card with no halo under it.
    #[test]
    fn a_bevel_card_is_muted_with_an_edge_and_a_highlight() {
        let Cards::Bevel(cards) = bevel::BEVEL_DELUXE.cards else { panic!("BEVEL DELUXE's cards") };
        let red = bevel_look(Color32::from_rgb(200, 60, 60), cards);
        assert_eq!(red.fill.a(), 235);
        assert!(red.fill.r() > red.fill.g() + 50, "still red: {:?}", red.fill);
        assert!(red.fill.r() < 200, "muted: {:?}", red.fill);
        assert!(luminance(red.fold) < luminance(red.fill), "the fold is darker");
        assert_eq!((red.edge.width, red.highlight.width), (1.0, 2.0));
        assert_eq!(red.text, Color32::WHITE);
        let yellow = bevel_look(Color32::from_rgb(245, 225, 90), cards);
        assert_eq!(yellow.text, cards.dark_ink);
        assert_eq!(yellow.ground, Color32::TRANSPARENT);
        assert!(matches!(bevel::BEVEL_DELUXE.card_paint(Color32::RED, true), CardPaint::Bevel(_)), "whatever F6 says");
        // The highlight runs just inside the edge.
        let square = [egui::pos2(0.0, 0.0), egui::pos2(10.0, 0.0), egui::pos2(10.0, 10.0), egui::pos2(0.0, 10.0)];
        let inner = inset(&square, 1.5);
        for (p, q) in inner.iter().zip(square) {
            assert!((p.x - q.x).abs() <= 1.51 && (p.y - q.y).abs() <= 1.51 && (p.x - 5.0).abs() < (q.x - 5.0).abs(), "{p:?} inside {q:?}");
        }
    }

    /// Gouache is opaque and keeps the hue; a light card takes dark ink and
    /// no halo, a dark one ivory over a shade of itself; the fold is lighter.
    #[test]
    fn a_card_is_opaque_gouache_with_a_lighter_fold() {
        let red = card_look(Color32::from_rgba_unmultiplied(200, 60, 60, 110));
        assert_eq!(red.fill.a(), 255);
        assert!(red.fill.r() > red.fill.g() + 60 && red.fill.r() > red.fill.b() + 60, "{:?}", red.fill);
        assert!(luminance(red.fold) > luminance(red.fill));
        assert_ne!(red.text, CARD_DARK_INK);
        assert_eq!(red.ground, red.fill);
        let yellow = card_look(Color32::from_rgba_unmultiplied(230, 200, 70, 136));
        assert_eq!(yellow.text, CARD_DARK_INK, "dark ink on a light card");
        assert_eq!(yellow.ground, Color32::TRANSPARENT, "and no halo under it");
    }

    /// Every WMO code has a sky, and the families land where they should.
    #[test]
    fn every_weather_code_has_a_sky() {
        assert_eq!(sky(0), Sky::Clear);
        assert_eq!(sky(2), Sky::Few);
        assert_eq!(sky(3), Sky::Overcast);
        assert_eq!(sky(45), Sky::Fog);
        assert_eq!(sky(61), Sky::Rain);
        assert_eq!(sky(81), Sky::Rain);
        assert_eq!(sky(73), Sky::Snow);
        assert_eq!(sky(95), Sky::Thunder);
        assert_eq!(sky(-1), Sky::Overcast, "an unknown code: clouds");
    }

    /// The mat is umber within a few steps, every pixel.
    #[test]
    fn the_mat_is_umber_with_a_faint_fibre() {
        let pixels = mat_pixels();
        assert_eq!(pixels.len(), MAT_TILE * MAT_TILE);
        let near = |a: u8, b: u8| (i32::from(a) - i32::from(b)).abs() <= 8;
        assert!(pixels.iter().all(|p| near(p.r(), UMBER.r()) && near(p.g(), UMBER.g()) && near(p.b(), UMBER.b())));
        assert!(pixels.iter().any(|p| *p != UMBER), "not flat");
    }
}

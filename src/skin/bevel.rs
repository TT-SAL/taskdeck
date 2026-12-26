//! Ines's BEVEL DELUXE (DOCUMENTATION.md §14.17): the classic two-pixel bevel
//! window, grown up. Lilac-silver frames with a resize grip, plum-to-orchid
//! title strips with a pixel title and an icon, square bevel controls, a
//! toolbar grip on the top bar, an etched clock plate hanging from it, and
//! sunken wells for the days; everything boxy and crisp, nothing shiny. The
//! owner, of the round it grew from: "very well put together ... the visual
//! language, everything, it fits together nicely".
//!
//! Its pictures are Ines's, exported for the app with their insets
//! (`images/skins/bevel-deluxe/manifest.json`); its faces Silkscreen (titles, the
//! clock) and Andika (reading), both under the OFL 1.1.

use egui::{Color32, Shadow};

use super::images::{File, Sheet, Slice};
use super::{Backdrop, Bar, BevelCards, CellImages, Cards, Cells, Chrome, Clock, FaceSet, Faces, Ink, Paint, Panels, Plate, Skin, Sprites, TopBar, Weather};
use crate::initialization::{TrialLayout, TrialSkin};

/// The pictures, as the manifest names them.
pub static FILES: &[File] = &[
    ("frame", include_bytes!("../../images/skins/bevel-deluxe/frame.png")),
    ("title_active", include_bytes!("../../images/skins/bevel-deluxe/title_active.png")),
    ("title_inactive", include_bytes!("../../images/skins/bevel-deluxe/title_inactive.png")),
    ("controls", include_bytes!("../../images/skins/bevel-deluxe/controls.png")),
    ("winicons", include_bytes!("../../images/skins/bevel-deluxe/winicons.png")),
    ("button_normal", include_bytes!("../../images/skins/bevel-deluxe/button_normal.png")),
    ("button_hover", include_bytes!("../../images/skins/bevel-deluxe/button_hover.png")),
    ("button_pressed", include_bytes!("../../images/skins/bevel-deluxe/button_pressed.png")),
    ("button_active", include_bytes!("../../images/skins/bevel-deluxe/button_active.png")),
    ("quit_normal", include_bytes!("../../images/skins/bevel-deluxe/quit_normal.png")),
    ("quit_hover", include_bytes!("../../images/skins/bevel-deluxe/quit_hover.png")),
    ("quit_pressed", include_bytes!("../../images/skins/bevel-deluxe/quit_pressed.png")),
    ("strip", include_bytes!("../../images/skins/bevel-deluxe/strip.png")),
    ("clockplate", include_bytes!("../../images/skins/bevel-deluxe/clockplate.png")),
    ("cell", include_bytes!("../../images/skins/bevel-deluxe/cell.png")),
    ("cell_hover", include_bytes!("../../images/skins/bevel-deluxe/cell_hover.png")),
    ("cell_today", include_bytes!("../../images/skins/bevel-deluxe/cell_today.png")),
    ("tag", include_bytes!("../../images/skins/bevel-deluxe/tag.png")),
    ("chip", include_bytes!("../../images/skins/bevel-deluxe/chip.png")),
    ("chip_overdue", include_bytes!("../../images/skins/bevel-deluxe/chip_overdue.png")),
    ("nowslot", include_bytes!("../../images/skins/bevel-deluxe/nowslot.png")),
    ("wx38", include_bytes!("../../images/skins/bevel-deluxe/wx38.png")),
    ("wx26", include_bytes!("../../images/skins/bevel-deluxe/wx26.png")),
    ("wx38-more", include_bytes!("../../images/skins/bevel-deluxe/wx38-more.png")),
    ("wx26-more", include_bytes!("../../images/skins/bevel-deluxe/wx26-more.png")),
];

/// The keys' labels, the clock's ink and the hour tags' ink: a deep plum.
pub const PLUM_INK: Color32 = Color32::from_rgb(0x21, 0x18, 0x2E);
/// The accent: orchid (rings, the cursor, the now slot's rim).
pub const ORCHID: Color32 = Color32::from_rgb(0xB2, 0x7B, 0xB5);
/// Small type on the windows: lilac.
pub const LILAC: Color32 = Color32::from_rgb(200, 190, 222);

const fn slice(image: &'static str, insets: [f32; 4]) -> Slice {
    Slice { image, insets }
}

static BAR: Bar = Bar {
    strip: slice("strip", [4.0, 4.0, 4.0, 14.0]),
    key: [
        slice("button_normal", [4.0; 4]),
        slice("button_hover", [4.0; 4]),
        slice("button_pressed", [4.0; 4]),
        slice("button_active", [4.0; 4]),
    ],
    quit: [slice("quit_normal", [4.0; 4]), slice("quit_hover", [4.0; 4]), slice("quit_pressed", [4.0; 4])],
    ink: PLUM_INK,
    quit_ink: Color32::from_rgb(0x8A, 0x1F, 0x3A),
    height: 20.0,
    pad: 9.0,
    gap: 4.0,
    lead: 18.0,
};

static PLATE: Plate = Plate {
    plate: slice("clockplate", [8.0, 10.0, 10.0, 10.0]),
    size: [422.0, 64.0],
    right: 13.0,
    time: ("title", 40.0),
    time_ink: Color32::from_rgb(0x2A, 0x1F, 0x3A),
    emboss: Color32::from_rgba_premultiplied(200, 200, 200, 200),
    time_at: [16.0, 12.0],
    day: ("title", 16.0),
    date: ("heavy", 15.0),
    date_ink: Color32::from_rgb(0x3A, 0x2E, 0x4A),
    gap: 22.0,
    column_top: 72.0,
};

static CHROME: Chrome = Chrome {
    frame: slice("frame", [6.0, 16.0, 16.0, 6.0]),
    title_active: slice("title_active", [0.0, 8.0, 0.0, 8.0]),
    title_inactive: slice("title_inactive", [0.0, 8.0, 0.0, 8.0]),
    controls: Sheet { image: "controls", cell: [18.0, 16.0] },
    icons: Sheet { image: "winicons", cell: [16.0, 16.0] },
    band: 5.0,
    title: 20.0,
    title_face: ("title", 16.0),
    title_ink: Color32::WHITE,
    title_shadow: Color32::from_rgba_unmultiplied_const(20, 10, 30, 153),
    body: Color32::from_rgba_unmultiplied_const(150, 138, 180, 51),
    body_dark: Color32::from_rgba_unmultiplied_const(20, 10, 30, 179),
    body_light: Color32::from_rgba_unmultiplied_const(255, 255, 255, 89),
    shadow: Shadow { offset: [0, 3], blur: 10, spread: 0, color: Color32::from_black_alpha(102) },
    soft: LILAC,
    accent: ORCHID,
    etch_dark: Color32::from_rgba_unmultiplied_const(20, 10, 30, 115),
    etch_light: Color32::from_rgba_unmultiplied_const(255, 255, 255, 41),
    chip: slice("chip", [4.0; 4]),
    chip_overdue: slice("chip_overdue", [4.0; 4]),
    chip_ink: PLUM_INK,
};

static CARDS: BevelCards = BevelCards {
    tag: slice("tag", [3.0; 4]),
    tag_ink: PLUM_INK,
    edge: Color32::from_rgba_unmultiplied_const(20, 10, 30, 179),
    highlight: Color32::from_rgba_unmultiplied_const(255, 255, 255, 71),
    dark_ink: Color32::from_rgb(0x1E, 0x17, 0x28),
};

static CELLS: CellImages = CellImages {
    cell: slice("cell", [4.0; 4]),
    hover: slice("cell_hover", [4.0; 4]),
    today: slice("cell_today", [5.0; 4]),
};

/// The skies of the first sheets, and of the twenty Ines drew after.
const FIRST: &[&str] = &["01d", "01n", "02d", "02n", "03d", "04", "46", "03n"];
const MORE: &[&str] = &["15", "09", "10", "47", "48", "49", "13", "50", "40d", "40n", "05d", "05n", "41d", "41n", "44d", "44n", "45d", "45n", "22", "11"];

static SPRITES: Sprites = Sprites {
    large: &[(Sheet { image: "wx38", cell: [38.0, 38.0] }, FIRST), (Sheet { image: "wx38-more", cell: [38.0, 38.0] }, MORE)],
    small: &[(Sheet { image: "wx26", cell: [26.0, 26.0] }, FIRST), (Sheet { image: "wx26-more", cell: [26.0, 26.0] }, MORE)],
    now: slice("nowslot", [6.0; 4]),
    temperature: ("heavy", 19.0),
};

static FACES: FaceSet = FaceSet {
    // Andika at Ines's 16 for the names (15 here) and 12.5 in the cards (11).
    reading: ("andika", include_bytes!("../../fonts/Andika-Regular.ttf"), 16.0 / 15.0),
    cards: ("andikasm", include_bytes!("../../fonts/Andika-Regular.ttf"), 12.5 / 11.0),
};

/// BEVEL DELUXE: drawn for layout A, the clock on its plate.
pub static BEVEL_DELUXE: Skin = Skin {
    id: TrialSkin::BevelDeluxe,
    ink: Ink::White,
    paint: Paint::AsIs,
    backdrop: Backdrop::Photo,
    top_bar: TopBar::Images(&BAR),
    clock: Clock::Plate(&PLATE),
    panels: Panels::Windows(&CHROME),
    cards: Cards::Bevel(&CARDS),
    cells: Cells::Images(&CELLS),
    weather: Weather::Sprites(&SPRITES),
    faces: Faces::Set(&FACES),
    glow: None,
    layout: Some(TrialLayout::A),
    files: FILES,
    grid: super::V2_GRID,
    palette: None,
    own_screen: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest of the pictures, as Ines exported them.
    fn manifest() -> Vec<serde_json::Value> {
        let manifest: serde_json::Value = serde_json::from_str(include_str!("../../images/skins/bevel-deluxe/manifest.json")).unwrap();
        manifest["parts"].as_array().unwrap().clone()
    }

    fn part(name: &str) -> serde_json::Value {
        manifest().into_iter().find(|p| p["name"] == name).unwrap_or_else(|| panic!("{name} is not in the manifest"))
    }

    fn numbers(value: &serde_json::Value) -> Vec<f32> {
        value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect()
    }

    /// Every picture decodes, at the size the manifest gives, and every part
    /// of the manifest is here.
    #[test]
    fn every_picture_is_the_manifests() {
        for (name, bytes) in FILES {
            let picture = image::load_from_memory(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            let p = part(name);
            assert_eq!((picture.width() as u64, picture.height() as u64), (p["w"].as_u64().unwrap(), p["h"].as_u64().unwrap()), "{name}");
        }
        assert_eq!(manifest().len(), FILES.len(), "a part of the manifest left out");
    }

    /// The nine-slices' insets and the sheets' grids are the manifest's.
    #[test]
    fn every_part_has_the_manifests_insets() {
        let slices = [
            BAR.strip, BAR.key[0], BAR.key[1], BAR.key[2], BAR.key[3], BAR.quit[0], BAR.quit[1], BAR.quit[2], PLATE.plate, CHROME.frame,
            CHROME.title_active, CHROME.title_inactive, CHROME.chip, CHROME.chip_overdue, CARDS.tag, CELLS.cell, CELLS.hover,
            CELLS.today, SPRITES.now,
        ];
        for slice in slices {
            let p = part(slice.image);
            assert_eq!(p["kind"], "9slice", "{}", slice.image);
            assert_eq!(numbers(&p["insets"]), slice.insets, "{}", slice.image);
        }
        let skies = SPRITES.large.iter().chain(SPRITES.small).map(|(sheet, _)| *sheet);
        for sheet in [CHROME.controls, CHROME.icons].into_iter().chain(skies) {
            let p = part(sheet.image);
            assert_eq!(p["kind"], "sprite", "{}", sheet.image);
            assert_eq!(numbers(&p["grid"]), sheet.cell, "{}", sheet.image);
        }
    }

    /// Every sky the app shows has its sprite, large and small, by the app's
    /// names for them (`weather::sky_symbol`), in the order the manifest
    /// gives the sheets' cells.
    #[test]
    fn every_sky_has_its_sprite() {
        for code in -1..=100 {
            for day in [true, false] {
                let symbol = crate::weather::sky_symbol(code, day);
                assert!(Sprites::find(SPRITES.large, symbol).is_some(), "{symbol} (code {code}) large");
                assert!(Sprites::find(SPRITES.small, symbol).is_some(), "{symbol} (code {code}) small");
            }
        }
        let manifest: serde_json::Value = serde_json::from_str(include_str!("../../images/skins/bevel-deluxe/manifest.json")).unwrap();
        for (sheet, symbols) in SPRITES.large.iter().chain(SPRITES.small) {
            let order: Vec<&str> = manifest["order"][sheet.image].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            assert_eq!(order, *symbols, "{}", sheet.image);
        }
        assert_eq!(Sprites::find(SPRITES.large, "01n").map(|(sheet, at)| (sheet.image, at)), Some(("wx38", 1)));
        assert_eq!(Sprites::find(SPRITES.small, "22").map(|(sheet, at)| (sheet.image, at)), Some(("wx26-more", 18)));
    }
}

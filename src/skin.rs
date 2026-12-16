//! The skins (v2.0.1, DOCUMENTATION.md §14.14): today's glass, or Ines's
//! PASSE-PARTOUT. F4 switches. The owner: "I like it so much that I'd like
//! to see it implemented ... I want to sort of get a feel for it in the app."
//!
//! PASSE-PARTOUT: the wall is a deep umber mat board laid over the
//! photograph, and wherever time is free (an empty day, "Next up" while you
//! are free) a window is cut, with a bevel, and the photograph shows through
//! it crisp. The cards are flat gouache; the bent edge is the paper's core
//! showing at the bend. Type: Instrument Serif for the large words, Source
//! Serif 4 for reading.
//!
//! Like the glow and the neon, the switch is the process's (`glow.rs` says
//! why): the card widgets read it. Every helper here gives today's colour
//! when the skin is off, so a call site that takes one draws today's look
//! unchanged.

use std::sync::atomic::{AtomicBool, Ordering};

use egui::epaint::CornerRadius;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

static PASSE: AtomicBool = AtomicBool::new(false);

/// Sets whether PASSE-PARTOUT is on from now on.
pub fn set_passe(on: bool) {
    PASSE.store(on, Ordering::Relaxed);
}

/// Whether PASSE-PARTOUT is on.
pub fn is_passe() -> bool {
    PASSE.load(Ordering::Relaxed)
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

/// Text and rule ink at `alpha`: ivory in PASSE-PARTOUT, else exactly
/// `Color32::from_white_alpha(alpha)`.
pub fn ink(alpha: u8) -> Color32 {
    if is_passe() { ivory(alpha) } else { Color32::from_white_alpha(alpha) }
}

/// A thing's colour as gouache in PASSE-PARTOUT, its alpha kept (a faint
/// span stays faint), else as it is.
pub fn tint(color: Color32) -> Color32 {
    if !is_passe() {
        return color;
    }
    let g = gouache(color);
    Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), color.a())
}

/// A thing's colour lit toward ivory, for small type in its colour on the mat.
pub fn lit(color: Color32) -> Color32 {
    if !is_passe() {
        return color;
    }
    let g = mix(gouache(color), IVORY, 0.3);
    Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), color.a())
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

/// A card's hour tag: a deep mat tag with an ivory hairline.
pub fn paint_tag(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, CornerRadius::same(2), DEEP);
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(0.8, ivory(115)), StrokeKind::Inside);
}

/// The ink of a card's hour tag.
pub fn tag_ink() -> Color32 {
    if is_passe() { ivory(217) } else { Color32::from_white_alpha(150) }
}

/// A day number's ink: today's ivory, the others a little dimmer; else
/// `fallback`, the style's.
pub fn number_ink(today: bool, fallback: Color32) -> Color32 {
    if !is_passe() {
        fallback
    } else if today {
        IVORY
    } else {
        ivory(215)
    }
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

    /// Off, every helper gives today's colour; on, ivory and gouache.
    #[test]
    fn off_the_helpers_give_todays_colours() {
        // The switch is the process's: read here without setting it.
        if !is_passe() {
            assert_eq!(ink(150), Color32::from_white_alpha(150));
            let red = Color32::from_rgba_unmultiplied(200, 60, 60, 110);
            assert_eq!(tint(red), red);
            assert_eq!(number_ink(true, Color32::WHITE), Color32::WHITE);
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

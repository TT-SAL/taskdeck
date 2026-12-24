//! The neon cards (v2.0.1, DOCUMENTATION.md §14.13): Michael's edge-lit cards
//! as the owner asked for them: "I think Michael's neon mockup looked good
//! ... But the neon needs to be maybe punchier, or like deeper, darker, and
//! more spread out than in his example." F6 switches them on and off.
//!
//! Each card is dark glass lit from its edges in its own colour, and its light
//! spills onto the cell around it. Only what each card's paint calls draw
//! changes: the same path, the same outline as it shows (the owner's "bent
//! edge" included, its fold lit), the same text. The cards' animation, sizes
//! and places are the pinned code's and are not touched. Like the glow, the
//! switch is the process's (`glow.rs` says why).
//!
//! Light is added rather than laid over: a premultiplied colour whose alpha is
//! 0 adds itself to what is under it, as light does, so the glow brightens the
//! dark body and the cell without greying them.

use std::sync::atomic::{AtomicBool, Ordering};

use egui::epaint::{CornerRadius, Shadow, TextShape};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

static ON: AtomicBool = AtomicBool::new(false);

/// Sets whether the cards are neon from now on.
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// Whether the cards are neon.
pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// The glass of a card's body before its colour: near black.
const GLASS: [f32; 3] = [6.0, 7.0, 9.0];
/// How much of the card's colour the body takes: Michael's 16 %, darker.
const BODY_TINT: f32 = 0.07;
/// The body's opacity: Michael's 204, deeper.
const BODY_ALPHA: u8 = 236;
/// The light the body's fill adds.
const LIT: f32 = 0.07;
/// The fold's light: the bent edge is the brightest part of the card.
const FOLD: f32 = 0.40;
/// The light around the card, on the cell: Michael's mockup blurred 4.5;
/// "more spread out".
const BLOOM_BLUR: u8 = 40;
const BLOOM_SPREAD: u8 = 4;
const BLOOM: f32 = 0.75;
/// The inner glow, widest and faintest first: Michael's 9, 5 and 2.4 points
/// at 35, 70 and 200 of 255; "punchier", and in six steps, since three
/// showed as bands. The lights add up toward the edge.
const INNER: [(f32, f32); 6] = [(18.0, 0.10), (13.0, 0.14), (9.0, 0.20), (6.0, 0.30), (3.5, 0.50), (2.0, 0.80)];
/// The edge: the colour this far toward white, opaque.
const EDGE_WIDTH: f32 = 1.6;
const EDGE_WHITE: f32 = 0.35;
/// The day number's glow: rings of stamps in the card's colour.
const NUMBER_GLOW: [(f32, f32); 2] = [(2.0, 0.55), (4.2, 0.28)];

/// What a card paints in neon, from its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neon {
    /// The colour at full strength: the card's hue, its brightest channel 255.
    pub hue: Color32,
    /// The dark glass of the body.
    pub body: Color32,
    /// The light the body's fill adds over it.
    pub lit: Color32,
    /// The fold's light.
    pub fold: Color32,
    /// The light around the card, on the cell.
    pub bloom: Shadow,
    /// The inner glow along the outline, widest first.
    pub inner: [Stroke; 6],
    /// The edge.
    pub edge: Stroke,
    /// The name's ink.
    pub text: Color32,
}

/// `color` at full strength: its brightest channel 255, its hue kept. A
/// colour with no hue (grey) becomes white.
fn full(color: Color32) -> [f32; 3] {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let top = f32::from(r.max(g).max(b));
    if top < 1.0 {
        return [255.0; 3];
    }
    [f32::from(r) * 255.0 / top, f32::from(g) * 255.0 / top, f32::from(b) * 255.0 / top]
}

/// Light of `rgb` at `strength`: added, not laid over.
fn light(rgb: [f32; 3], strength: f32) -> Color32 {
    let c = |v: f32| (v * strength).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_premultiplied(c(rgb[0]), c(rgb[1]), c(rgb[2]), 0)
}

/// A card's neon from its colour (its palette slot's, any alpha).
pub fn neon(card: Color32) -> Neon {
    let hue = full(card);
    let mix = |a: f32, b: f32, t: f32| (a + (b - a) * t).round().clamp(0.0, 255.0) as u8;
    let body = Color32::from_rgba_unmultiplied(
        mix(GLASS[0], hue[0], BODY_TINT),
        mix(GLASS[1], hue[1], BODY_TINT),
        mix(GLASS[2], hue[2], BODY_TINT),
        BODY_ALPHA,
    );
    let edge = Color32::from_rgb(mix(hue[0], 255.0, EDGE_WHITE), mix(hue[1], 255.0, EDGE_WHITE), mix(hue[2], 255.0, EDGE_WHITE));
    Neon {
        hue: Color32::from_rgb(hue[0] as u8, hue[1] as u8, hue[2] as u8),
        body,
        lit: light(hue, LIT),
        fold: light(hue, FOLD),
        bloom: Shadow { offset: [0, 0], blur: BLOOM_BLUR, spread: BLOOM_SPREAD, color: light(hue, BLOOM) },
        inner: INNER.map(|(width, strength)| Stroke::new(width, light(hue, strength))),
        edge: Stroke::new(EDGE_WIDTH, edge),
        text: Color32::from_white_alpha(240),
    }
}

/// A numbered card's outline as it shows, and its fold. The plain card fills
/// its path as a convex polygon though the path has a notch for the day
/// number: the fill covers the notch's far half, so the card shows the
/// diagonal from the notch's foot to its top, the owner's "bent edge", and
/// that half is the folded corner. A numbered card's path is closed (its last
/// point is its first), and its point before the last is the notch's inner
/// corner: without that corner the path is the outline as it shows, and the
/// corner with its two neighbours is the fold. Any other path is its own
/// outline, with no fold.
pub fn outline_and_fold(path: &[Pos2]) -> (Vec<Pos2>, Option<[Pos2; 3]>) {
    let n = path.len();
    if n < 5 || path.first() != path.last() {
        return (path.to_vec(), None);
    }
    let fold = [path[n - 3], path[n - 2], path[n - 1]];
    let mut outline = path[..n - 1].to_vec();
    outline.remove(n - 2);
    (outline, Some(fold))
}

/// Paints a numbered card's shape in neon, in place of its fill and its
/// outline: the light around it on `spill` (a painter that reaches the cell),
/// then on `card` (the card's own, clipped to it) the dark body and its
/// light, the lit fold, the inner glow and the edge, along the outline as it
/// shows (`outline_and_fold`).
pub fn paint_card(spill: &Painter, card: &Painter, rect: Rect, path: &[Pos2], neon: &Neon) {
    let (outline, fold) = outline_and_fold(path);
    spill.add(neon.bloom.as_shape(rect, CornerRadius::same(8)));
    card.add(Shape::convex_polygon(outline.clone(), neon.body, Stroke::NONE));
    card.add(Shape::convex_polygon(outline.clone(), neon.lit, Stroke::NONE));
    if let Some(fold) = fold {
        card.add(Shape::convex_polygon(fold.to_vec(), neon.fold, Stroke::NONE));
    }
    for stroke in neon.inner {
        card.add(Shape::closed_line(outline.clone(), stroke));
    }
    card.add(Shape::closed_line(outline, neon.edge));
}

/// `paint_card` for the rounded rectangle of a card with no number (the
/// second of a day's three).
pub fn paint_rect_card(spill: &Painter, card: &Painter, rect: Rect, radius: CornerRadius, neon: &Neon) {
    use egui::StrokeKind;
    spill.add(neon.bloom.as_shape(rect, radius));
    card.rect_filled(rect, radius, neon.body);
    card.rect_filled(rect, radius, neon.lit);
    for stroke in neon.inner {
        card.rect_stroke(rect, radius, stroke, StrokeKind::Middle);
    }
    card.rect_stroke(rect, radius, neon.edge, StrokeKind::Inside);
}

/// The day number's glow in the card's colour, under its usual halo and
/// text (`glow::text_shape`).
pub fn number_glow(painter: &Painter, shape: &TextShape, neon: &Neon) {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let hue = full(neon.hue);
    for (reach, strength) in NUMBER_GLOW {
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (D, D), (D, -D), (-D, D), (-D, -D)] {
            let mut copy = shape.clone();
            copy.pos += Vec2::new(dx * reach, dy * reach);
            copy.override_text_color = Some(light(hue, strength / 4.0));
            painter.add(copy);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every palette colour gives a dark body, a light that only adds, a
    /// bloom wider than Michael's, and an opaque edge brighter than the hue.
    #[test]
    fn a_neon_card_is_dark_glass_lit_in_its_own_colour() {
        for card in [
            Color32::from_rgba_unmultiplied(120, 180, 90, 110),
            Color32::from_rgba_unmultiplied(150, 60, 200, 74),
            Color32::from_rgba_unmultiplied(200, 120, 40, 136),
            Color32::from_rgba_unmultiplied(70, 90, 200, 96),
            Color32::from_rgba_unmultiplied(128, 128, 128, 100),
        ] {
            let n = neon(card);
            let [r, g, b, a] = n.body.to_srgba_unmultiplied();
            assert!(r.max(g).max(b) < 40 && a == BODY_ALPHA, "{card:?}: a dark body, {:?}", n.body);
            assert_eq!(n.lit.a(), 0, "the body's light only adds");
            assert!(n.fold.a() == 0 && n.fold.r().max(n.fold.g()).max(n.fold.b()) > n.lit.r().max(n.lit.g()).max(n.lit.b()) * 3, "a lit fold");
            assert_eq!(n.bloom.color.a(), 0, "the bloom only adds");
            assert!(n.bloom.blur > 9 && n.bloom.spread > 0, "spread wider than Michael's");
            assert!(n.inner.iter().all(|s| s.color.a() == 0), "the inner glow only adds");
            assert!(n.inner.windows(2).all(|w| w[0].width > w[1].width), "widest first");
            assert_eq!(n.edge.color.a(), 255, "an opaque edge");
            let brightest = |c: Color32| c.r().max(c.g()).max(c.b());
            assert_eq!(brightest(n.hue), 255, "the hue at full strength");
            assert!(n.edge.color.r() >= n.hue.r() && n.edge.color.g() >= n.hue.g() && n.edge.color.b() >= n.hue.b());
        }
        // The hue is the card's: green stays green.
        let green = neon(Color32::from_rgba_unmultiplied(60, 160, 60, 110)).hue;
        assert!(green.g() == 255 && green.r() < 120 && green.b() < 120, "{green:?}");
    }

    /// A day card's path, as `DayHeader` builds it: the outline as it shows
    /// leaves the notch's inner corner out and runs the diagonal from the
    /// notch's foot to its top (the bent edge); the fold is that corner with
    /// its neighbours. A path that is not closed has no fold.
    #[test]
    fn the_outline_runs_the_bent_edge_and_the_fold_is_the_notch_corner() {
        let (left, top, right, bottom) = (0.0, 0.0, 136.0, 60.0);
        let (nx, ny) = (28.0, 24.0);
        let p = |x: f32, y: f32| Pos2::new(x, y);
        let path = vec![p(nx, top), p(right - 8.0, top), p(right, top + 8.0), p(right, bottom), p(left, bottom), p(left, ny), p(nx, ny), p(nx, top)];
        let (outline, fold) = outline_and_fold(&path);
        assert_eq!(outline, vec![p(nx, top), p(right - 8.0, top), p(right, top + 8.0), p(right, bottom), p(left, bottom), p(left, ny)]);
        assert_eq!(fold, Some([p(left, ny), p(nx, ny), p(nx, top)]));
        // The outline is convex: every turn is the same way round.
        let turns: Vec<f32> = (0..outline.len())
            .map(|i| {
                let (a, b, c) = (outline[i], outline[(i + 1) % outline.len()], outline[(i + 2) % outline.len()]);
                (b - a).x * (c - b).y - (b - a).y * (c - b).x
            })
            .collect();
        assert!(turns.iter().all(|&t| t >= 0.0) || turns.iter().all(|&t| t <= 0.0), "{turns:?}");
        let open = &path[..path.len() - 1];
        assert_eq!(outline_and_fold(open), (open.to_vec(), None));
    }
}

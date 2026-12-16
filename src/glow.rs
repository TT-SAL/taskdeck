//! The glow trial (v2.0.1, DOCUMENTATION.md §14.9). The owner asked for "the
//! gaussation trick with the text and components to make them pop better", and
//! for it on the calendar cards' day numbers, which "depending on the color of
//! the task or event ... might be poorly legible". F10 switches Off, Soft and
//! Strong: a soft dark halo behind text, a soft shadow behind panels, and the
//! panels' ground a more blurred copy of the photograph (`ui.rs`).
//!
//! egui cannot blur text, so the halo is the text drawn a few times around
//! itself, dark and faint, before the text: the way the phone page draws its
//! halo. Off, every function here draws exactly what the plain call draws.
//!
//! The level is the process's rather than passed down: the cards are drawn by
//! widgets called from inside the pinned card-animation code of `ui.rs`, whose
//! calls must not change; the widgets read it here.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use egui::epaint::TextShape;
use egui::{Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Shadow, Vec2};

use crate::initialization::TrialGlow;

static LEVEL: AtomicU8 = AtomicU8::new(0);

/// Sets the level for every frame from now on.
pub fn set(glow: TrialGlow) {
    LEVEL.store(
        match glow {
            TrialGlow::Off => 0,
            TrialGlow::Soft => 1,
            TrialGlow::Strong => 2,
            TrialGlow::Medium => 3,
        },
        Ordering::Relaxed,
    );
}

/// The level now.
pub fn level() -> TrialGlow {
    match LEVEL.load(Ordering::Relaxed) {
        1 => TrialGlow::Soft,
        2 => TrialGlow::Strong,
        3 => TrialGlow::Medium,
        _ => TrialGlow::Off,
    }
}

/// The halo at `glow`: where each dark copy of the text goes, and how dark it
/// is (black's alpha). Soft is one ring at 1.2 points; Strong adds a second at
/// 2.6, fainter, so the halo fades out as a blur does. Medium, the owner's
/// "somewhere between strong and soft, but much closer to strong", is Strong's
/// two rings a little lighter.
pub fn stamps(glow: TrialGlow) -> &'static [(f32, f32, u8)] {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const SOFT: [(f32, f32, u8); 8] = [
        (1.2, 0.0, 70),
        (-1.2, 0.0, 70),
        (0.0, 1.2, 70),
        (0.0, -1.2, 70),
        (1.2 * D, 1.2 * D, 70),
        (-1.2 * D, 1.2 * D, 70),
        (1.2 * D, -1.2 * D, 70),
        (-1.2 * D, -1.2 * D, 70),
    ];
    const STRONG: [(f32, f32, u8); 16] = [
        (1.3, 0.0, 85),
        (-1.3, 0.0, 85),
        (0.0, 1.3, 85),
        (0.0, -1.3, 85),
        (1.3 * D, 1.3 * D, 85),
        (-1.3 * D, 1.3 * D, 85),
        (1.3 * D, -1.3 * D, 85),
        (-1.3 * D, -1.3 * D, 85),
        (2.6, 0.0, 40),
        (-2.6, 0.0, 40),
        (0.0, 2.6, 40),
        (0.0, -2.6, 40),
        (2.6 * D, 2.6 * D, 40),
        (-2.6 * D, 2.6 * D, 40),
        (2.6 * D, -2.6 * D, 40),
        (-2.6 * D, -2.6 * D, 40),
    ];
    const MEDIUM: [(f32, f32, u8); 16] = [
        (1.3, 0.0, 78),
        (-1.3, 0.0, 78),
        (0.0, 1.3, 78),
        (0.0, -1.3, 78),
        (1.3 * D, 1.3 * D, 78),
        (-1.3 * D, 1.3 * D, 78),
        (1.3 * D, -1.3 * D, 78),
        (-1.3 * D, -1.3 * D, 78),
        (2.6, 0.0, 30),
        (-2.6, 0.0, 30),
        (0.0, 2.6, 30),
        (0.0, -2.6, 30),
        (2.6 * D, 2.6 * D, 30),
        (-2.6 * D, 2.6 * D, 30),
        (2.6 * D, -2.6 * D, 30),
        (-2.6 * D, -2.6 * D, 30),
    ];
    match glow {
        TrialGlow::Off => &[],
        TrialGlow::Soft => &SOFT,
        TrialGlow::Medium => &MEDIUM,
        TrialGlow::Strong => &STRONG,
    }
}

thread_local! {
    /// The card being drawn, if any: its halo is a shade of it (`OnGround`).
    static GROUND: Cell<Option<Color32>> = const { Cell::new(None) };
}

/// While alive, the halo is drawn on `ground` (a card's colour).
pub struct OnGround(Option<Color32>);

impl OnGround {
    pub fn new(ground: Color32) -> Self {
        Self(GROUND.with(|g| g.replace(Some(ground))))
    }
}

impl Drop for OnGround {
    fn drop(&mut self) {
        GROUND.with(|g| g.set(self.0));
    }
}

/// How much of a halo stamp's darkness a card keeps, and how deep the card's
/// shade is (its colour times this).
const CARD_HALO: f32 = 0.72;
const CARD_SHADE: f32 = 0.28;

/// The colour of a halo stamp of `alpha`: black on the photograph; on a card,
/// a deep shade of the card's own colour, fainter (the owner: "the black
/// behind the text on the cards looks too intensely black on strong"); none
/// on a clear ground (PASSE-PARTOUT's dark ink on a light card, §14.14).
pub fn halo(alpha: u8) -> Color32 {
    match GROUND.with(Cell::get) {
        None => Color32::from_black_alpha(alpha),
        Some(ground) if ground.a() == 0 => Color32::TRANSPARENT,
        Some(ground) => {
            let [r, g, b, _] = ground.to_srgba_unmultiplied();
            let shade = |c: u8| (f32::from(c) * CARD_SHADE).round() as u8;
            Color32::from_rgba_unmultiplied(shade(r), shade(g), shade(b), (f32::from(alpha) * CARD_HALO).round() as u8)
        }
    }
}

static STEADY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets whether the cards are painted steady (`steady`) from now on.
pub fn set_steady(on: bool) {
    STEADY.store(on, Ordering::Relaxed);
}

/// Whether the cards are painted steady.
pub fn is_steady() -> bool {
    STEADY.load(Ordering::Relaxed)
}

/// Where a card widget paints: steady (the owner's trial, F7), its rect moved
/// to the nearest whole pixel, its size kept so no text wraps anew; as before,
/// where the layout puts it. egui puts text and plain rectangles on whole
/// pixels and draws paths where they fall: while a card moves by less than a
/// pixel a frame (the end of a scroll, the rows coming to rest) its text,
/// halo and cell outline jumped a pixel at a time while its shape glided
/// under them, the jitter the owner saw. Steady, they move as one.
pub fn steady(rect: Rect, pixels_per_point: f32) -> Rect {
    use egui::emath::GuiRounding as _;
    if is_steady() {
        Rect::from_min_size(rect.min.round_to_pixels(pixels_per_point), rect.size())
    } else {
        rect
    }
}

/// `Painter::text`, with the halo behind it. The same layout and the same
/// returned rect as `Painter::text`.
pub fn text(painter: &Painter, pos: Pos2, anchor: Align2, text: impl ToString, font: FontId, color: Color32) -> Rect {
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    let rect = anchor.anchor_size(pos, galley.size());
    if !galley.is_empty() {
        self::galley(painter, rect.min, galley, color);
    }
    rect
}

/// `Painter::galley`, with the halo behind it.
pub fn galley(painter: &Painter, pos: Pos2, galley: Arc<Galley>, fallback: Color32) {
    for &(dx, dy, alpha) in stamps(level()) {
        let color = halo(alpha);
        if color != Color32::TRANSPARENT {
            painter.galley_with_override_text_color(pos + Vec2::new(dx, dy), galley.clone(), color);
        }
    }
    painter.galley(pos, galley, fallback);
}

/// A `TextShape` (the cards' turned numbers), with the halo behind it.
pub fn text_shape(painter: &Painter, shape: TextShape) {
    for &(dx, dy, alpha) in stamps(level()) {
        let color = halo(alpha);
        if color == Color32::TRANSPARENT {
            continue;
        }
        let mut copy = shape.clone();
        copy.pos += Vec2::new(dx, dy);
        copy.override_text_color = Some(color);
        painter.add(copy);
    }
    painter.add(shape);
}

/// The soft shadow under a panel at `glow`: none when it is off.
pub fn panel_shadow(glow: TrialGlow) -> Shadow {
    match glow {
        TrialGlow::Off => Shadow::NONE,
        TrialGlow::Soft => Shadow { offset: [0, 2], blur: 12, spread: 0, color: Color32::from_black_alpha(110) },
        TrialGlow::Medium => Shadow { offset: [0, 3], blur: 18, spread: 1, color: Color32::from_black_alpha(150) },
        TrialGlow::Strong => Shadow { offset: [0, 3], blur: 20, spread: 1, color: Color32::from_black_alpha(165) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_draws_no_halo_and_the_levels_grow() {
        assert!(stamps(TrialGlow::Off).is_empty(), "off: exactly the plain call");
        assert_eq!(stamps(TrialGlow::Soft).len(), 8);
        assert_eq!(stamps(TrialGlow::Strong).len(), 16);
        assert_eq!(stamps(TrialGlow::Medium).len(), 16);
        // Medium is between, near Strong: each of its stamps a little lighter.
        for (m, s) in stamps(TrialGlow::Medium).iter().zip(stamps(TrialGlow::Strong)) {
            assert!(m.2 < s.2 && u32::from(m.2) * 10 > u32::from(s.2) * 7, "{m:?} against {s:?}");
        }
        assert!(panel_shadow(TrialGlow::Medium).blur > panel_shadow(TrialGlow::Soft).blur);
        assert_eq!(panel_shadow(TrialGlow::Off), Shadow::NONE);
        assert!(panel_shadow(TrialGlow::Strong).blur > panel_shadow(TrialGlow::Soft).blur);
        // Every stamp is a ring around the text, never on it.
        for glow in [TrialGlow::Soft, TrialGlow::Medium, TrialGlow::Strong] {
            for &(dx, dy, alpha) in stamps(glow) {
                let reach = (dx * dx + dy * dy).sqrt();
                assert!((1.0..3.0).contains(&reach) && alpha > 0, "{glow:?}: {dx} {dy} {alpha}");
            }
        }
    }

    /// The owner: "the black behind the text on the cards looks too intensely
    /// black on strong". On a card the halo is a deep shade of the card's own
    /// colour, and fainter; off a card it is black as before.
    #[test]
    fn the_halo_on_a_card_is_a_shade_of_the_card_and_fainter() {
        let plain = halo(85);
        assert_eq!(plain, Color32::from_black_alpha(85));
        let green = Color32::from_rgba_unmultiplied(90, 200, 120, 110);
        let on_card = {
            let _ground = OnGround::new(green);
            halo(85)
        };
        let [r, g, b, a] = on_card.to_srgba_unmultiplied();
        assert!(g > r && g > b && g > 0, "a shade of green: {r} {g} {b}");
        assert!(g < 80, "deep: {g}");
        assert!(a < 85, "fainter than on the photograph: {a}");
        assert_eq!(halo(85), plain, "the ground ends with its guard");
    }

    #[test]
    fn the_level_is_set_and_read() {
        for glow in [TrialGlow::Soft, TrialGlow::Medium, TrialGlow::Strong, TrialGlow::Off] {
            set(glow);
            assert_eq!(level(), glow);
        }
    }
}

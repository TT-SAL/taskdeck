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
        },
        Ordering::Relaxed,
    );
}

/// The level now.
pub fn level() -> TrialGlow {
    match LEVEL.load(Ordering::Relaxed) {
        1 => TrialGlow::Soft,
        2 => TrialGlow::Strong,
        _ => TrialGlow::Off,
    }
}

/// The halo at `glow`: where each dark copy of the text goes, and how dark it
/// is (black's alpha). Soft is one ring at 1.2 points; Strong adds a second at
/// 2.6, fainter, so the halo fades out as a blur does.
pub fn stamps(glow: TrialGlow) -> &'static [(f32, f32, u8)] {
    const D: f32 = 0.7071;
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
    match glow {
        TrialGlow::Off => &[],
        TrialGlow::Soft => &SOFT,
        TrialGlow::Strong => &STRONG,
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
        painter.galley_with_override_text_color(pos + Vec2::new(dx, dy), galley.clone(), Color32::from_black_alpha(alpha));
    }
    painter.galley(pos, galley, fallback);
}

/// A `TextShape` (the cards' turned numbers), with the halo behind it.
pub fn text_shape(painter: &Painter, shape: TextShape) {
    for &(dx, dy, alpha) in stamps(level()) {
        let mut copy = shape.clone();
        copy.pos += Vec2::new(dx, dy);
        copy.override_text_color = Some(Color32::from_black_alpha(alpha));
        painter.add(copy);
    }
    painter.add(shape);
}

/// The soft shadow under a panel at `glow`: none when it is off.
pub fn panel_shadow(glow: TrialGlow) -> Shadow {
    match glow {
        TrialGlow::Off => Shadow::NONE,
        TrialGlow::Soft => Shadow { offset: [0, 2], blur: 12, spread: 0, color: Color32::from_black_alpha(110) },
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
        assert_eq!(panel_shadow(TrialGlow::Off), Shadow::NONE);
        assert!(panel_shadow(TrialGlow::Strong).blur > panel_shadow(TrialGlow::Soft).blur);
        // Every stamp is a ring around the text, never on it.
        for glow in [TrialGlow::Soft, TrialGlow::Strong] {
            for &(dx, dy, alpha) in stamps(glow) {
                let reach = (dx * dx + dy * dy).sqrt();
                assert!((1.0..3.0).contains(&reach) && alpha > 0, "{glow:?}: {dx} {dy} {alpha}");
            }
        }
    }

    #[test]
    fn the_level_is_set_and_read() {
        for glow in [TrialGlow::Soft, TrialGlow::Strong, TrialGlow::Off] {
            set(glow);
            assert_eq!(level(), glow);
        }
    }
}

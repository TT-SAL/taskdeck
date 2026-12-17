//! A skin's pictures (DOCUMENTATION.md §14.16, §14.17): its parts as the
//! designers export them, nine-slices and sprite sheets, loaded once as
//! textures when the skin is chosen and drawn as meshes, as skins of the
//! 2000s were.
//!
//! A nine-slice is a picture whose corners keep their size, whose edges
//! stretch along themselves and whose middle stretches both ways: nine quads.
//! A sprite sheet is a picture cut in a grid; one quad draws one cell.
//!
//! Like the skin, the pictures are the process's: the card widgets, built
//! inside the card animation's code, draw the cards' hour tags from them.

use std::sync::{Arc, RwLock};

use egui::{Color32, Mesh, Rect, Shape, TextureHandle, TextureId, Vec2, pos2, vec2};

/// A picture of a skin: its name and its PNG.
pub type File = (&'static str, &'static [u8]);

/// A picture whose name starts so is a tile: it repeats, anchored to the
/// screen (LEADLIGHT's glass, §14.18).
pub const TILE: &str = "tile_";

/// A nine-slice of the picture `image`: `insets` are its top, right, bottom
/// and left, in pixels, as the designers' manifests give them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    pub image: &'static str,
    pub insets: [f32; 4],
}

/// A sprite sheet: the picture `image` cut in a grid of `cell`-sized cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub image: &'static str,
    pub cell: [f32; 2],
}

/// A skin's pictures, as textures.
pub struct Images {
    textures: Vec<(&'static str, TextureHandle)>,
}

impl Images {
    /// Decodes `files` and hands them to egui. A picture that does not
    /// decode is left out (its parts then draw nothing); the skins' own
    /// pictures all decode (`bevel::tests`).
    pub fn load(ctx: &egui::Context, files: &[File]) -> Images {
        let textures = files
            .iter()
            .filter_map(|(name, bytes)| {
                let picture = image::load_from_memory(bytes).ok()?.to_rgba8();
                let size = [picture.width() as usize, picture.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, picture.as_flat_samples().as_slice());
                let options = if name.starts_with(TILE) { egui::TextureOptions::LINEAR_REPEAT } else { egui::TextureOptions::LINEAR };
                Some((*name, ctx.load_texture(format!("skin {name}"), pixels, options)))
            })
            .collect();
        Images { textures }
    }

    /// The texture of `name` and its size in pixels.
    fn texture(&self, name: &str) -> Option<(TextureId, Vec2)> {
        self.textures.iter().find(|(n, _)| *n == name).map(|(_, t)| (t.id(), t.size_vec2()))
    }

    /// `slice` stretched over `rect`, its colours multiplied by `tint`
    /// (white: as it is; white at an alpha: faded).
    pub fn nine(&self, slice: &Slice, rect: Rect, tint: Color32) -> Shape {
        let Some((texture, size)) = self.texture(slice.image) else { return Shape::Noop };
        let mut mesh = Mesh::with_texture(texture);
        for (at, uv) in nine_quads(size, slice.insets, rect) {
            mesh.add_rect_with_uv(at, uv, tint);
        }
        Shape::mesh(mesh)
    }

    /// The tile `image` under `rect`, anchored to the screen: the picture's
    /// pixel at a point is the same whatever piece of glass shows it, so
    /// neighbouring pieces continue one sheet. `offset` shifts it.
    pub fn tile(&self, image: &str, rect: Rect, offset: Vec2, tint: Color32) -> Shape {
        let Some((texture, size)) = self.texture(image) else { return Shape::Noop };
        let mut mesh = Mesh::with_texture(texture);
        mesh.add_rect_with_uv(rect, tile_uv(size, rect, offset), tint);
        Shape::mesh(mesh)
    }

    /// The cell at `column`, `row` of `sheet`, drawn over `rect`.
    pub fn sprite(&self, sheet: &Sheet, column: usize, row: usize, rect: Rect, tint: Color32) -> Shape {
        let Some((texture, size)) = self.texture(sheet.image) else { return Shape::Noop };
        let mut mesh = Mesh::with_texture(texture);
        mesh.add_rect_with_uv(snap(rect), sprite_uv(size, sheet.cell, column, row), tint);
        Shape::mesh(mesh)
    }
}

/// `rect` on whole pixels: the pictures are drawn 1:1 (Ines: "at whole-pixel
/// positions").
fn snap(rect: Rect) -> Rect {
    Rect::from_min_max(rect.min.round(), rect.max.round())
}

/// The UV rectangle of a tile `size` big under `rect`, shifted by `offset`.
pub fn tile_uv(size: Vec2, rect: Rect, offset: Vec2) -> Rect {
    Rect::from_min_max(pos2((rect.left() + offset.x) / size.x, (rect.top() + offset.y) / size.y), pos2((rect.right() + offset.x) / size.x, (rect.bottom() + offset.y) / size.y))
}

/// The UV rectangle of a sprite sheet's cell.
pub fn sprite_uv(size: Vec2, cell: [f32; 2], column: usize, row: usize) -> Rect {
    let min = pos2(column as f32 * cell[0] / size.x, row as f32 * cell[1] / size.y);
    Rect::from_min_size(min, vec2(cell[0] / size.x, cell[1] / size.y))
}

/// The quads of a nine-slice of a picture `size` big with `insets` (top,
/// right, bottom, left), drawn over `rect`: each quad's place and its UV
/// rectangle, the empty ones left out. A rect smaller than the corners
/// shrinks them in proportion, so they never cross.
pub fn nine_quads(size: Vec2, insets: [f32; 4], rect: Rect) -> Vec<(Rect, Rect)> {
    let rect = snap(rect);
    let [top, right, bottom, left] = insets;
    let fit = |a: f32, b: f32, room: f32| if a + b > room && a + b > 0.0 { (a * room / (a + b), b * room / (a + b)) } else { (a, b) };
    let (l, r) = fit(left, right, rect.width());
    let (t, b) = fit(top, bottom, rect.height());
    let xs = [rect.left(), rect.left() + l, rect.right() - r, rect.right()];
    let ys = [rect.top(), rect.top() + t, rect.bottom() - b, rect.bottom()];
    let us = [0.0, left / size.x, 1.0 - right / size.x, 1.0];
    let vs = [0.0, top / size.y, 1.0 - bottom / size.y, 1.0];
    let mut quads = Vec::with_capacity(9);
    for j in 0..3 {
        for i in 0..3 {
            let at = Rect::from_min_max(pos2(xs[i], ys[j]), pos2(xs[i + 1], ys[j + 1]));
            if at.width() <= 0.0 || at.height() <= 0.0 {
                continue;
            }
            quads.push((at, Rect::from_min_max(pos2(us[i], vs[j]), pos2(us[i + 1], vs[j + 1]))));
        }
    }
    quads
}

/// The pictures of the skin, while it has any.
static CURRENT: RwLock<Option<Arc<Images>>> = RwLock::new(None);

/// Sets the skin's pictures from now on (`None`: it has none).
pub fn set(images: Option<Arc<Images>>) {
    if let Ok(mut current) = CURRENT.write() {
        *current = images;
    }
}

/// The skin's pictures, if it has any and they are loaded.
pub fn current() -> Option<Arc<Images>> {
    CURRENT.read().ok().and_then(|current| current.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tile is anchored to the screen: two pieces side by side continue
    /// one sheet, and it repeats past its edge.
    #[test]
    fn a_tile_continues_across_pieces() {
        let size = vec2(256.0, 256.0);
        let a = tile_uv(size, Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 50.0)), Vec2::ZERO);
        let b = tile_uv(size, Rect::from_min_max(pos2(100.0, 0.0), pos2(300.0, 50.0)), Vec2::ZERO);
        assert_eq!(a.right(), b.left(), "the second piece starts where the first ends");
        assert!(b.right() > 1.0, "and runs on past the picture's edge, repeating");
        let shifted = tile_uv(size, Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 50.0)), vec2(128.0, 0.0));
        assert_eq!(shifted.left(), 0.5);
    }

    /// A nine-slice keeps its corners 1:1, stretches its edges along
    /// themselves only, and reads its middle from the picture's middle.
    #[test]
    fn a_nine_slice_keeps_its_corners() {
        let size = vec2(40.0, 40.0);
        let rect = Rect::from_min_size(pos2(100.0, 50.0), vec2(300.0, 200.0));
        let quads = nine_quads(size, [6.0, 16.0, 16.0, 6.0], rect);
        assert_eq!(quads.len(), 9);
        let (top_left, top_left_uv) = quads[0];
        assert_eq!(top_left, Rect::from_min_size(pos2(100.0, 50.0), vec2(6.0, 6.0)), "the corner keeps its size");
        assert_eq!(top_left_uv, Rect::from_min_max(pos2(0.0, 0.0), pos2(6.0 / 40.0, 6.0 / 40.0)));
        let (bottom_right, bottom_right_uv) = quads[8];
        assert_eq!(bottom_right, Rect::from_min_max(pos2(384.0, 234.0), pos2(400.0, 250.0)), "the grip's corner, 16 by 16");
        assert_eq!(bottom_right_uv.max, pos2(1.0, 1.0));
        let (top_edge, _) = quads[1];
        assert_eq!((top_edge.width(), top_edge.height()), (300.0 - 6.0 - 16.0, 6.0), "the top edge stretches along only");
        let (middle, middle_uv) = quads[4];
        assert_eq!(middle, Rect::from_min_max(pos2(106.0, 56.0), pos2(384.0, 234.0)));
        assert_eq!(middle_uv, Rect::from_min_max(pos2(6.0 / 40.0, 6.0 / 40.0), pos2(24.0 / 40.0, 24.0 / 40.0)));
    }

    /// Too small for its corners, a nine-slice shrinks them in proportion;
    /// a strip with no top or bottom inset has three quads.
    #[test]
    fn a_small_nine_slice_shrinks_its_corners() {
        let quads = nine_quads(vec2(48.0, 20.0), [4.0, 4.0, 4.0, 4.0], Rect::from_min_size(pos2(0.0, 0.0), vec2(6.0, 20.0)));
        assert!(quads.iter().all(|(at, _)| at.width() > 0.0));
        assert_eq!(quads.iter().map(|(at, _)| at.width()).take(2).collect::<Vec<_>>(), [3.0, 3.0], "the two corners share the width");
        let strip = nine_quads(vec2(64.0, 20.0), [0.0, 8.0, 0.0, 8.0], Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 20.0)));
        assert_eq!(strip.len(), 3, "left, middle, right");
    }

    /// A sprite is its cell of the sheet.
    #[test]
    fn a_sprite_is_its_cell() {
        let uv = sprite_uv(vec2(54.0, 48.0), [18.0, 16.0], 2, 1);
        assert_eq!(uv, Rect::from_min_max(pos2(36.0 / 54.0, 16.0 / 48.0), pos2(1.0, 32.0 / 48.0)));
    }
}

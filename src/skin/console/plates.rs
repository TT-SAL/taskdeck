//! CONSOLE's plates (DOCUMENTATION.md §14.19): brushed graphite with screens
//! cut into it, under one light from the upper left, and what that light and
//! the room do in the screens' glass. All of it is baked into small grey masks
//! by whoever designed it, white with the mask as opacity: tinted black they
//! shade, and tinted with a colour that has no opacity they add light, for
//! egui blends premultiplied colours.
//!
//! The metal is worked out once into a picture as large as the stage, since a
//! texture cannot repeat here; each plate shows its own piece of it.

use egui::{Color32, ColorImage, Context, Mesh, Rect, Shape, TextureHandle, TextureOptions, pos2};

use super::{Frame, METAL, Pen, SIZE, ink};

/// How bright a window's screen is: what matters most gives most light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    /// The clock, whose digits light its edge in amber.
    Clock,
    /// Next up and today.
    Primary,
    #[default]
    Normal,
    /// Notes and the weeks ahead.
    Quiet,
}

impl Level {
    /// The light the screen throws on the cut around it.
    fn spill(self) -> Color32 {
        match self {
            Level::Clock => light([255, 168, 58], 0.6),
            Level::Primary => light([210, 232, 255], 0.26),
            Level::Normal => light([205, 228, 255], 0.15),
            Level::Quiet => light([200, 222, 250], 0.09),
        }
    }

    fn backlit(self) -> bool {
        matches!(self, Level::Clock | Level::Primary)
    }
}

/// A colour that is added to what is there.
fn light([r, g, b]: [u8; 3], strength: f32) -> Color32 {
    let part = |v: u8| (f32::from(v) * strength + 0.5) as u8;
    Color32::from_rgba_premultiplied(part(r), part(g), part(b), 0)
}

/// The masks, by what they are for and the height of the title strip.
const FILES: [(&str, &[u8]); 13] = [
    ("shade 0", include_bytes!("../../../images/skins/console/plate-shade-t0.png")),
    ("shade 16", include_bytes!("../../../images/skins/console/plate-shade-t16.png")),
    ("shade 20", include_bytes!("../../../images/skins/console/plate-shade-t20.png")),
    ("light 0", include_bytes!("../../../images/skins/console/plate-light-t0.png")),
    ("light 16", include_bytes!("../../../images/skins/console/plate-light-t16.png")),
    ("light 20", include_bytes!("../../../images/skins/console/plate-light-t20.png")),
    ("spill 0", include_bytes!("../../../images/skins/console/spill-t0.png")),
    ("spill 16", include_bytes!("../../../images/skins/console/spill-t16.png")),
    ("spill 20", include_bytes!("../../../images/skins/console/spill-t20.png")),
    ("recess 0", include_bytes!("../../../images/skins/console/recess-t0.png")),
    ("recess 16", include_bytes!("../../../images/skins/console/recess-t16.png")),
    ("recess 20", include_bytes!("../../../images/skins/console/recess-t20.png")),
    ("corners", include_bytes!("../../../images/skins/console/corners.png")),
];
const GRAIN: &[u8] = include_bytes!("../../../images/skins/console/grain.png");
const SHEEN: &[u8] = include_bytes!("../../../images/skins/console/sheen.png");
const REFLECT: &[u8] = include_bytes!("../../../images/skins/console/reflect.png");

/// The insets of a mask: top, right, bottom, left.
fn insets(name: &str) -> [f32; 4] {
    match name.split_once(' ') {
        Some(("recess", _)) => [24.0; 4],
        Some((_, "20")) => [28.0, 20.0, 8.0, 20.0],
        Some((_, "16")) => [24.0, 20.0, 8.0, 20.0],
        Some(_) => [8.0; 4],
        None => [48.0; 4],
    }
}

/// A mask on the page.
struct Mask {
    name: &'static str,
    /// Where, in pixels: x, y, width, height.
    at: [usize; 4],
    insets: [f32; 4],
    /// Its middle pixel is clear. It would be stretched over all of a window,
    /// and so it is left out: together that was nearly four screens of nothing
    /// in every frame.
    hollow: bool,
}

/// One page that holds all masks, so that all of them are one draw call.
const PAGE: usize = 256;

pub struct Plates {
    metal: TextureHandle,
    reflect: TextureHandle,
    masks: TextureHandle,
    /// A tile of the brushed metal without the ceiling's light on it: for the
    /// strip of a page, which lies in front of the plates.
    plain: TextureHandle,
    places: Vec<Mask>,
}

/// A picture's pixels, width and height. The app's own files all decode.
fn pixels(file: &[u8]) -> image::RgbaImage {
    image::load_from_memory(file).map(|picture| picture.to_rgba8()).unwrap_or_default()
}

fn picture(from: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([from.width() as usize, from.height() as usize], from.as_raw())
}

/// The masks side by side on one page, a point apart.
fn page() -> (ColorImage, Vec<Mask>) {
    let mut page = ColorImage::filled([PAGE, PAGE], Color32::TRANSPARENT);
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut places = Vec::new();
    for (name, file) in FILES {
        let mask = picture(&pixels(file));
        let [w, h] = mask.size;
        if x + w > PAGE {
            (x, y, row) = (0, y + row + 1, 0);
        }
        for (line, from) in mask.pixels.chunks_exact(w.max(1)).enumerate() {
            let at = (y + line) * PAGE + x;
            page.pixels[at..at + w].copy_from_slice(from);
        }
        let insets = insets(name);
        let middle = page.pixels[(y + insets[0] as usize) * PAGE + x + insets[3] as usize];
        places.push(Mask { name, at: [x, y, w, h], insets, hollow: middle == Color32::TRANSPARENT });
        x += w + 1;
        row = row.max(h);
    }
    (page, places)
}

/// The plates' colour under each strength of the brushing (soft light).
fn brushed() -> Vec<[f32; 3]> {
    let soft = |c: f32, g: f32| {
        if g <= 0.5 {
            c - (1.0 - 2.0 * g) * c * (1.0 - c)
        } else {
            let curve = if c <= 0.25 { ((16.0 * c - 12.0) * c + 4.0) * c } else { c.sqrt() };
            c + (2.0 * g - 1.0) * (curve - c)
        }
    };
    (0..=255u8).map(|g| [METAL.r(), METAL.g(), METAL.b()].map(|c| soft(f32::from(c) / 255.0, f32::from(g) / 255.0))).collect()
}

/// The metal of the whole stage: the plates' colour with the brushing in it,
/// and the broad sheen the ceiling light puts on that (screen).
fn metal(size: [usize; 2]) -> ColorImage {
    let (grain, sheen, brushed) = (pixels(GRAIN), pixels(SHEEN), brushed());
    let [w, h] = size;
    let (across, down) = (sheen.width() as usize, sheen.height() as usize);
    let light: Vec<f32> = sheen.pixels().map(|p| f32::from(p[3]) / 255.0 * f32::from(p[0]) / 255.0).collect();
    // Where a pixel lies between the sheen's, and how far.
    let between = |at: usize, of: usize, whole: usize| {
        let place = ((at as f32 + 0.5) * of as f32 / whole as f32 - 0.5).clamp(0.0, of as f32 - 1.001);
        (place as usize, place.fract())
    };
    let columns: Vec<(usize, f32)> = (0..w).map(|x| between(x, across, w)).collect();
    let mut out = Vec::with_capacity(w * h);
    let mut line = vec![0.0f32; across];
    for y in 0..h {
        let (row, part) = between(y, down, h);
        for (x, value) in line.iter_mut().enumerate() {
            *value = light[row * across + x] * (1.0 - part) + light[(row + 1).min(down - 1) * across + x] * part;
        }
        for (x, (at, part)) in columns.iter().enumerate() {
            let sheen = line[*at] * (1.0 - part) + line[(at + 1).min(across - 1)] * part;
            let grain = grain.get_pixel(x as u32 % grain.width(), y as u32 % grain.height())[0];
            let [r, g, b] = brushed[usize::from(grain)].map(|v| ((1.0 - (1.0 - v) * (1.0 - sheen)) * 255.0 + 0.5) as u8);
            out.push(Color32::from_rgb(r, g, b));
        }
    }
    ColorImage::new([w, h], out)
}

/// The nine quads of a mask `size` big with `insets`, over a box `w` by `h`:
/// each quad's place in the box and in the mask, from its left, top, right and
/// bottom. The middle row and column are a single pixel, taken at its centre
/// on both sides, so that its neighbours do not bleed into what is stretched.
fn nine(size: [f32; 2], insets: [f32; 4], w: f32, h: f32) -> Vec<([f32; 4], [f32; 4])> {
    let [top, right, bottom, left] = insets;
    // A box smaller than the corners shows them smaller, in proportion.
    let fit = (w / (left + right)).min(h / (top + bottom)).min(1.0);
    let cuts = |from: f32, to: f32, whole: f32, of: f32| {
        let middle = from + 0.5;
        [(0.0, from * fit, 0.0, from), (from * fit, whole - to * fit, middle, middle), (whole - to * fit, whole, of - to, of)]
    };
    let mut quads = Vec::with_capacity(9);
    for (y0, y1, v0, v1) in cuts(top, bottom, h, size[1]) {
        for (x0, x1, u0, u1) in cuts(left, right, w, size[0]) {
            if x1 > x0 && y1 > y0 {
                quads.push(([x0, y0, x1, y1], [u0, v0, u1, v1]));
            }
        }
    }
    quads
}

impl Plates {
    /// Works the metal out and hands the pictures to egui.
    pub fn load(ctx: &Context) -> Plates {
        let (page, places) = page();
        let texture = |name: &str, picture: ColorImage| ctx.load_texture(format!("console {name}"), picture, TextureOptions::LINEAR);
        let mut plain = pixels(GRAIN);
        let brushed = brushed();
        for pixel in plain.pixels_mut() {
            let [r, g, b] = brushed[usize::from(pixel[0])].map(|v| (v * 255.0 + 0.5) as u8);
            *pixel = image::Rgba([r, g, b, 255]);
        }
        Plates {
            plain: texture("plain metal", picture(&plain)),
            metal: texture("metal", metal([SIZE.x as usize, SIZE.y as usize])),
            reflect: texture("reflection", picture(&pixels(REFLECT))),
            masks: texture("masks", page),
            places,
        }
    }

    /// The mask `name` over a box of the stage.
    fn mask(&self, pen: &Pen, name: &str, [x, y, w, h]: [f32; 4], tint: Color32) {
        let Some(Mask { at: [mx, my, mw, mh], insets, hollow, .. }) = self.places.iter().find(|mask| mask.name == name) else { return };
        let mut mesh = Mesh::with_texture(self.masks.id());
        for ([x0, y0, x1, y1], [u0, v0, u1, v1]) in nine([*mw as f32, *mh as f32], *insets, w, h) {
            if *hollow && u0 == u1 && v0 == v1 {
                continue;
            }
            let uv = |u: f32, v: f32| pos2((*mx as f32 + u) / PAGE as f32, (*my as f32 + v) / PAGE as f32);
            mesh.add_rect_with_uv(pen.rect(x + x0, y + y0, x1 - x0, y1 - y0), Rect::from_min_max(uv(u0, v0), uv(u1, v1)), tint);
        }
        pen.painter.add(Shape::mesh(mesh));
    }

    /// The metal of a page's strip.
    pub fn plain(&self, pen: &Pen, [x, y, w, h]: [f32; 4]) {
        let tile = self.plain.size_vec2();
        let mut mesh = Mesh::with_texture(self.plain.id());
        let mut from = 0.0;
        while from < w && tile.x > 0.0 {
            let wide = tile.x.min(w - from);
            mesh.add_rect_with_uv(pen.rect(x + from, y, wide, h), Rect::from_min_max(pos2(0.0, 0.0), pos2(wide / tile.x, h / tile.y)), Color32::WHITE);
            from += wide;
        }
        pen.painter.add(Shape::mesh(mesh));
    }

    /// A window's plate with the hole for its screen, and the light on it.
    pub fn under(&self, pen: &Pen, frame: &Frame) {
        let [px, py, pw, ph] = frame.plate();
        let [sx, sy, sw, sh] = frame.screen();
        let mut mesh = Mesh::with_texture(self.metal.id());
        for [x, y, w, h] in [[px, py, pw, sy - py], [px, sy + sh, pw, py + ph - sy - sh], [px, sy, sx - px, sh], [sx + sw, sy, px + pw - sx - sw, sh]] {
            if w > 0.0 && h > 0.0 {
                let uv = Rect::from_min_max(pos2(x / SIZE.x, y / SIZE.y), pos2((x + w) / SIZE.x, (y + h) / SIZE.y));
                mesh.add_rect_with_uv(pen.rect(x, y, w, h), uv, Color32::WHITE);
            }
        }
        pen.painter.add(Shape::mesh(mesh));
        let strip = frame.strip as i32;
        for (name, tint) in [("shade", Color32::BLACK), ("light", light([255; 3], 1.0)), ("spill", frame.level.spill())] {
            self.mask(pen, &format!("{name} {strip}"), frame.plate(), tint);
        }
    }

    /// What lies over a window's screen and all it shows: the shadow in its
    /// recess, darker corners, the room in its glass, and its own backlight.
    pub fn over(&self, pen: &Pen, frame: &Frame) {
        let [x, y, w, h] = frame.screen();
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.mask(pen, &format!("recess {}", frame.strip as i32), frame.screen(), ink(2, 3, 6, 0.9));
        self.mask(pen, "corners", frame.screen(), Color32::BLACK);
        let mut mesh = Mesh::with_texture(self.reflect.id());
        let uv = Rect::from_min_max(pos2(x / SIZE.x, y / SIZE.y), pos2((x + w) / SIZE.x, (y + h) / SIZE.y));
        mesh.add_rect_with_uv(pen.rect(x, y, w, h), uv, light([222, 236, 255], 0.07));
        pen.painter.add(Shape::mesh(mesh));
        if frame.level.backlit() {
            let mut mesh = Mesh::default();
            mesh.add_colored_rect(pen.rect(x, y, w, h), light([190, 215, 250], 0.028));
            pen.painter.add(Shape::mesh(mesh));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mask is there, fits its insets around a single middle pixel, and
    /// has its place on the page.
    #[test]
    fn the_masks_are_nine_slices_with_a_middle_of_one_pixel() {
        let (page, places) = page();
        assert_eq!(places.len(), FILES.len());
        for Mask { name, at: [x, y, w, h], insets: [top, right, bottom, left], hollow } in &places {
            assert_eq!([*w as f32, *h as f32], [left + 1.0 + right, top + 1.0 + bottom], "{name}");
            assert_eq!(*hollow, *name != "corners", "{name}: only the corners darken the middle, too");
            assert!(x + w <= PAGE && y + h <= PAGE, "{name} is on the page");
            let some = (0..*h).any(|row| page.pixels[(y + row) * PAGE + x..][..*w].iter().any(|p| p.a() > 0));
            assert!(some, "{name} is not empty");
        }
        for (at, Mask { name, at: [x, y, w, h], .. }) in places.iter().enumerate() {
            for Mask { name: other, at: [x2, y2, w2, h2], .. } in &places[at + 1..] {
                assert!(x + w < *x2 || x2 + w2 < *x || y + h < *y2 || y2 + h2 < *y, "{name} and {other} keep apart");
            }
        }
    }

    /// Corners keep their size; what is stretched reads the middle pixel's
    /// centre on both sides; a box smaller than the corners shrinks them.
    #[test]
    fn a_stretched_middle_reads_one_pixel() {
        let quads = nine([41.0, 37.0], [28.0, 20.0, 8.0, 20.0], 300.0, 200.0);
        assert_eq!(quads.len(), 9);
        assert_eq!(quads[0], ([0.0, 0.0, 20.0, 28.0], [0.0, 0.0, 20.0, 28.0]));
        assert_eq!(quads[1], ([20.0, 0.0, 280.0, 28.0], [20.5, 0.0, 20.5, 28.0]));
        assert_eq!(quads[4], ([20.0, 28.0, 280.0, 192.0], [20.5, 28.5, 20.5, 28.5]));
        assert_eq!(quads[8], ([280.0, 192.0, 300.0, 200.0], [21.0, 29.0, 41.0, 37.0]));
        // A window rolled up to its strip: 28 high, the corners ask for 32.
        let small = nine([41.0, 33.0], [24.0, 20.0, 8.0, 20.0], 1454.0, 28.0);
        assert_eq!(small[0].0, [0.0, 0.0, 17.5, 21.0]);
        assert!(small.iter().all(|(at, _)| at[3] <= 28.0 && at[2] <= 1454.0));
    }

    /// The metal is a little uneven, near the plates' own colour, and lightest
    /// where the ceiling light falls.
    #[test]
    fn the_metal_is_brushed_graphite() {
        let metal = metal([480, 270]);
        let mean = |rows: std::ops::Range<usize>| {
            let of: Vec<u32> = rows.flat_map(|y| metal.pixels[y * 480..][..480].iter().map(|p| u32::from(p.g()))).collect();
            of.iter().sum::<u32>() as f32 / of.len() as f32
        };
        let (top, bottom) = (mean(0..40), mean(230..270));
        assert!((45.0..100.0).contains(&bottom) && top > bottom, "{top} at the top, {bottom} at the bottom");
        assert!(metal.pixels.windows(2).any(|pair| pair[0] != pair[1]), "it has a grain");
        assert!(metal.pixels.iter().all(|p| p.a() == 255));
    }

    /// Light has no opacity: what is under it stays.
    #[test]
    fn light_is_added() {
        assert_eq!(light([255; 3], 1.0), Color32::from_rgba_premultiplied(255, 255, 255, 0));
        assert_eq!(Level::Primary.spill().to_array(), [55, 60, 66, 0]);
        assert!(Level::Clock.backlit() && Level::Primary.backlit() && !Level::Normal.backlit() && !Level::Quiet.backlit());
    }
}

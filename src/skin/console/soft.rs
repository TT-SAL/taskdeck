//! Soft light and shade, which egui cannot draw (DOCUMENTATION.md §14.19): the
//! tight dark halo that keeps CONSOLE's lettering readable on the brightest
//! part of the picture, and the blurred boxes under bars, pins and lamps.
//!
//! Each is worked out once, exactly as the prototype's browser blurs it, and
//! kept in textures of its own; from then on it is one quad. Drawing a text's
//! copies around it, as `glow.rs` does, would be some twenty times the
//! lettering's own cost every frame, and never quite a blur.
//!
//! What is asked for during a frame goes into *layers*, each a place kept
//! among the frame's shapes ([`Soft::open`]). [`Soft::finish`] works out what
//! is new, from the letters egui has just put into its atlas, and fills the
//! places.

use std::collections::HashMap;
use std::sync::Arc;

use egui::layers::ShapeIdx;
use egui::{Color32, ColorImage, Context, Galley, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, pos2, vec2};

/// The halo of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Halo {
    /// Behind lettering on glass.
    Screen,
    /// On the clock, Next up and today, whose light blooms a little more.
    Primary,
    /// The faint white light of a landmark's line.
    Star,
    /// The lit legend of the window the keys act on.
    Lit,
    /// The time on the now line's flag.
    Flag,
    /// An amber title that asks for something.
    Lamp,
}

/// One blur of a halo: its radius as CSS counts it (twice the Gaussian's
/// sigma), its colour, and how strong it is.
type Blur = (f32, [f32; 3], f32);

const SHADE: [f32; 3] = [2.0, 4.0, 8.0];

impl Halo {
    /// Its blurs, from the lowest up: the faint cool bloom, then the shade,
    /// tighter and darker toward the letters.
    fn blurs(self) -> &'static [Blur] {
        const DEEP: Blur = (7.0, SHADE, 0.5);
        const TIGHT: Blur = (3.0, SHADE, 0.85);
        const EDGE: Blur = (1.0, SHADE, 0.98);
        match self {
            Halo::Screen => &[(12.0, [200.0, 226.0, 255.0], 0.07), DEEP, TIGHT, EDGE],
            Halo::Primary => &[(14.0, [205.0, 228.0, 255.0], 0.16), DEEP, TIGHT, EDGE],
            Halo::Star => &[(5.0, [255.0; 3], 0.3)],
            Halo::Lit => &[(5.0, [190.0, 225.0, 255.0], 0.45)],
            Halo::Flag => &[(4.0, [255.0, 160.0, 40.0], 0.5)],
            Halo::Lamp => &[(7.0, [255.0, 170.0, 50.0], 0.45)],
        }
    }

    /// How far it reaches past the letters, in points.
    fn reach(self) -> f32 {
        self.blurs()[0].0 + 1.0
    }
}

/// A page of the store, in pixels each way.
const PAGE: usize = 2048;

/// How many pages there may be: some three times what a full board needs at once
/// (a clock's screen has other words every minute), and more the more pixels
/// there are to a point.
fn most_pages(pixels_per_point: f32) -> usize {
    ((1.5 * pixels_per_point * pixels_per_point).ceil() as usize).max(3)
}

struct Page {
    texture: TextureHandle,
    /// Where the next picture goes: rows of pictures, one under another.
    x: usize,
    y: usize,
    row: usize,
}

/// A picture in the store.
#[derive(Clone, Copy)]
struct Spot {
    page: usize,
    min: [usize; 2],
    size: [usize; 2],
    /// From the text's place to the picture's corner, in pixels.
    offset: [i32; 2],
    /// Of a box: how wide its soft edge is, which is not stretched.
    edge: usize,
}

/// A lit figure that has no glow yet: the corners of its bars, in points from
/// its place.
struct Figure {
    key: u64,
    bars: Vec<[Pos2; 6]>,
}

/// The light of the clock's figures: a wide warm haze, and over it a tight
/// glow. Gaussians' sigmas in points.
const FIGURE_LIGHT: [(f32, [f32; 3], f32); 2] = [(11.0, [255.0, 140.0, 24.0], 0.26), (2.0, [255.0, 176.0, 56.0], 0.6)];

/// A text that has no halo yet.
struct Wanted {
    key: u64,
    galley: Arc<Galley>,
    halo: Halo,
}

/// One use of a picture: whole at a place, or a box stretched over one.
enum Use {
    At(Pos2),
    Over(Rect),
}

struct Layer {
    painter: Painter,
    place: ShapeIdx,
    uses: Vec<(u64, Use, Color32)>,
}

/// The store, and what this frame has asked of it.
#[derive(Default)]
pub struct Soft {
    pages: Vec<Page>,
    /// Where each picture is: nowhere if it has nothing to show, as a blank
    /// has, and in several parts if it is wider than a page, as a long name on
    /// a display with four pixels to a point.
    spots: HashMap<u64, Vec<Spot>>,
    layers: Vec<Layer>,
    wanted: Vec<Wanted>,
    boxes: Vec<(u64, [usize; 2], f32)>,
    figures: Vec<Figure>,
    pixels_per_point: f32,
    /// How many pages the first frame of the store has needed; none before it.
    first: Option<usize>,
    /// The next frame begins with an empty store.
    worn: bool,
}

impl Soft {
    /// Keeps a place among the frame's shapes: what is asked for until the
    /// next one lies there, under everything painted after it.
    pub fn open(&mut self, painter: &Painter) {
        let place = painter.add(Shape::Noop);
        self.layers.push(Layer { painter: painter.clone(), place, uses: Vec::new() });
    }

    /// The halo of `galley`, painted at `at`. `key` names the text, its face,
    /// its size and its place within a pixel.
    pub fn text(&mut self, key: u64, galley: &Arc<Galley>, at: Pos2, halo: Halo, tint: Color32) {
        let Some(layer) = self.layers.last_mut() else { return };
        let key = key ^ (halo as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        layer.uses.push((key, Use::At(at), tint));
        if !self.spots.contains_key(&key) && !self.wanted.iter().any(|wanted| wanted.key == key) {
            self.wanted.push(Wanted { key, galley: galley.clone(), halo });
        }
    }

    /// A box at `rect` (on whole pixels) in `colour`, blurred by `sigma`
    /// points.
    pub fn rect(&mut self, rect: Rect, sigma: f32, colour: Color32) {
        let (ppp, Some(layer)) = (self.pixels_per_point, self.layers.last_mut()) else { return };
        if ppp <= 0.0 || !rect.is_positive() {
            return;
        }
        // Past a few sigmas the middle is even: wider boxes stretch it.
        let most = (6.0 * sigma * ppp).ceil() as usize + 1;
        let size = [rect.width(), rect.height()].map(|side| ((side * ppp).round() as usize).min(most));
        let key = [size[0] as u64, size[1] as u64, (sigma * 64.0) as u64].iter().fold(0xB0C5, |key: u64, part| key.wrapping_mul(0x1_0000_01B3) ^ part);
        layer.uses.push((key, Use::Over(rect), colour));
        if !self.spots.contains_key(&key) && !self.boxes.iter().any(|(other, ..)| *other == key) {
            self.boxes.push((key, size, sigma * ppp));
        }
    }

    /// The light of a figure at `at`, whose lit bars have these corners; `key`
    /// names the figure.
    pub fn figure(&mut self, key: u64, at: Pos2, bars: impl FnOnce() -> Vec<[Pos2; 6]>) {
        let Some(layer) = self.layers.last_mut() else { return };
        let key = 0xF1_6B4E ^ key.wrapping_mul(0x1_0000_01B3);
        layer.uses.push((key, Use::At(at), Color32::WHITE));
        if !self.spots.contains_key(&key) && !self.figures.iter().any(|figure| figure.key == key) {
            self.figures.push(Figure { key, bars: bars() });
        }
    }

    /// Begins a frame: at another scale everything is worked out anew, and so
    /// it is once the store has come to its last page.
    pub fn begin(&mut self, pixels_per_point: f32) {
        if self.worn || (self.pixels_per_point - pixels_per_point).abs() > 1e-4 {
            self.clear();
        }
        self.pixels_per_point = pixels_per_point;
        self.layers.clear();
        self.wanted.clear();
        self.boxes.clear();
        self.figures.clear();
    }

    /// Lets everything go.
    pub fn clear(&mut self) {
        *self = Soft { pixels_per_point: self.pixels_per_point, ..Soft::default() };
    }

    /// Works out what is new and fills the frame's places.
    pub fn finish(&mut self, ctx: &Context) {
        let mut left_out = Vec::new();
        for (key, size, sigma) in std::mem::take(&mut self.boxes) {
            let (picture, edge) = soft_box(size, sigma);
            left_out.extend(self.keep(ctx, key, Some((picture, [-(edge as i32); 2])), edge));
        }
        for Figure { key, bars } in std::mem::take(&mut self.figures) {
            let light = figure_light(&bars, self.pixels_per_point);
            left_out.extend(self.keep(ctx, key, light, 0));
        }
        let wanted = std::mem::take(&mut self.wanted);
        if !wanted.is_empty() {
            let atlas = ctx.fonts(|fonts| fonts.image());
            let ppp = self.pixels_per_point;
            for (wanted, made) in wanted.iter().zip(all_halos(&wanted, &atlas, ppp)) {
                left_out.extend(self.keep(ctx, wanted.key, made, 0));
            }
        }
        let most = most_pages(self.pixels_per_point);
        if let Some(first) = self.first {
            // Before it is full it starts over: a screen that rests draws its next
            // frame in a minute, and until then a text would have no halo.
            self.worn = !left_out.is_empty() || (self.pages.len() == most && first < most);
            if !left_out.is_empty() {
                ctx.request_repaint();
            }
        } else if !self.spots.is_empty() {
            // Were one frame alone too much, the rest would go without, and not
            // be worked out again in every frame.
            self.first = Some(self.pages.len());
            self.spots.extend(left_out.into_iter().map(|key| (key, Vec::new())));
        }
        let ppp = self.pixels_per_point.max(0.1);
        for layer in std::mem::take(&mut self.layers) {
            let mut meshes: Vec<Mesh> = self.pages.iter().map(|page| Mesh::with_texture(page.texture.id())).collect();
            let shown = layer.uses.iter().flat_map(|(key, used, tint)| self.spots.get(key).into_iter().flatten().map(move |spot| (spot, used, tint)));
            for (spot, used, tint) in shown {
                let mesh = &mut meshes[spot.page];
                let uv = |x: f32, y: f32| pos2(x / PAGE as f32, y / PAGE as f32);
                let [left, top] = spot.min.map(|v| v as f32);
                let [w, h] = spot.size.map(|v| v as f32);
                match used {
                    Use::At(at) => {
                        let min = *at + vec2(spot.offset[0] as f32, spot.offset[1] as f32) / ppp;
                        mesh.add_rect_with_uv(Rect::from_min_size(min, vec2(w, h) / ppp), Rect::from_min_max(uv(left, top), uv(left + w, top + h)), *tint);
                    }
                    Use::Over(rect) => {
                        // Its edges as they are, its middle pixel stretched.
                        let reach = spot.edge as f32;
                        let outer = rect.expand(reach / ppp);
                        let cut = |lo: f32, hi: f32, from: f32, size: f32| {
                            let half = ((size - 1.0) / 2.0).floor();
                            let middle = from + half + 0.5;
                            let side = half.min((hi - lo) * ppp / 2.0) / ppp;
                            [(lo, lo + side, from, from + half), (lo + side, hi - side, middle, middle), (hi - side, hi, from + size - half, from + size)]
                        };
                        for (y0, y1, v0, v1) in cut(outer.top(), outer.bottom(), top, h) {
                            for (x0, x1, u0, u1) in cut(outer.left(), outer.right(), left, w) {
                                if x1 > x0 && y1 > y0 {
                                    mesh.add_rect_with_uv(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)), Rect::from_min_max(uv(u0, v0), uv(u1, v1)), *tint);
                                }
                            }
                        }
                    }
                }
            }
            let shapes: Vec<Shape> = meshes.into_iter().filter(|mesh| !mesh.is_empty()).map(Shape::mesh).collect();
            if !shapes.is_empty() {
                layer.painter.set(layer.place, Shape::Vec(shapes));
            }
        }
    }

    /// Puts a picture into the store, from the text's place on so far away; or
    /// that there is none. Gives the key back where there is no room for it.
    fn keep(&mut self, ctx: &Context, key: u64, picture: Option<(ColorImage, [i32; 2])>, edge: usize) -> Option<u64> {
        let mut spots = Vec::new();
        if let Some((picture, offset)) = picture.filter(|(picture, _)| picture.size[1] <= PAGE) {
            let [wide, h] = picture.size;
            for from in (0..wide).step_by(PAGE) {
                let size = [(wide - from).min(PAGE), h];
                let Some((page, min)) = self.place(ctx, size) else { return Some(key) };
                let part = picture.region_by_pixels([from, 0], size);
                self.pages[page].texture.set_partial(min, part, TextureOptions::NEAREST);
                spots.push(Spot { page, min, size, offset: [offset[0] + from as i32, offset[1]], edge });
            }
        }
        self.spots.insert(key, spots);
        None
    }

    /// Room for a picture of this size: its page, and where on that. None where
    /// every page is full.
    fn place(&mut self, ctx: &Context, [w, h]: [usize; 2]) -> Option<(usize, [usize; 2])> {
        loop {
            if let Some(page) = self.pages.last_mut() {
                if page.x + w > PAGE {
                    (page.x, page.y, page.row) = (0, page.y + page.row, 0);
                }
                if page.y + h <= PAGE {
                    let min = [page.x, page.y];
                    page.x += w;
                    page.row = page.row.max(h);
                    return Some((self.pages.len() - 1, min));
                }
            }
            if self.pages.len() == most_pages(self.pixels_per_point) {
                return None;
            }
            let blank = ColorImage::filled([PAGE, PAGE], Color32::TRANSPARENT);
            let texture = ctx.load_texture(format!("console soft {}", self.pages.len()), blank, TextureOptions::NEAREST);
            self.pages.push(Page { texture, x: 0, y: 0, row: 0 });
        }
    }

    /// How many pictures are kept, for a test.
    #[cfg(test)]
    fn kept(&self) -> usize {
        self.spots.values().filter(|spots| !spots.is_empty()).count()
    }
}

/// The halos of `wanted`, worked out side by side: a screen full of names is
/// some three hundred of them the first time.
fn all_halos(wanted: &[Wanted], atlas: &ColorImage, ppp: f32) -> Vec<Option<(ColorImage, [i32; 2])>> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(wanted.len().div_ceil(8));
    let share = wanted.len().div_ceil(workers.max(1));
    std::thread::scope(|scope| {
        let parts: Vec<_> = wanted.chunks(share).map(|part| scope.spawn(move || part.iter().map(|one| halo_of(&one.galley, atlas, one.halo, ppp)).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
    })
}

/// A plane of coverage, 0 to 1.
struct Plane {
    w: usize,
    h: usize,
    of: Vec<f32>,
}

/// The letters of `galley` as egui rasterised them: where the plane's corner
/// is from the galley's place, in pixels, with `margin` around the ink.
fn letters(galley: &Galley, atlas: &ColorImage, ppp: f32, margin: i32) -> Option<(Plane, [i32; 2])> {
    // Each letter is a quad: where it goes, and where it is in the atlas.
    let mut quads: Vec<([i32; 2], [i32; 2], [i32; 2])> = Vec::new();
    for row in &galley.rows {
        for quad in row.row.visuals.mesh.vertices.chunks_exact(4) {
            let (a, b) = (&quad[0], &quad[3]);
            let at = (row.pos.to_vec2() + a.pos.to_vec2()) * ppp;
            let size = [b.uv.x - a.uv.x, b.uv.y - a.uv.y].map(|v| v.round() as i32);
            if size[0] > 0 && size[1] > 0 {
                quads.push(([at.x, at.y].map(|v| v.round() as i32), [a.uv.x, a.uv.y].map(|v| v.round() as i32), size));
            }
        }
    }
    let least = |axis: usize| quads.iter().map(|(at, ..)| at[axis]).min();
    let most = |axis: usize| quads.iter().map(|(at, _, size)| at[axis] + size[axis]).max();
    let min = [least(0)? - margin, least(1)? - margin];
    let (w, h) = ((most(0)? + margin - min[0]) as usize, (most(1)? + margin - min[1]) as usize);
    let mut of = vec![0.0f32; w * h];
    for (at, from, size) in quads {
        for y in 0..size[1] {
            let row = (at[1] - min[1] + y) as usize * w + (at[0] - min[0]) as usize;
            let line = (from[1] + y) as usize * atlas.size[0] + from[0] as usize;
            for x in 0..size[0] as usize {
                // The atlas holds 2c - c² of a letter's coverage c, egui's
                // curve for light text; the blur wants c itself.
                let alpha = f32::from(atlas.pixels.get(line + x).map_or(0, |p| p.a())) / 255.0;
                let of = &mut of[row + x];
                *of = (*of + 1.0 - (1.0 - alpha).sqrt()).min(1.0);
            }
        }
    }
    Some((Plane { w, h, of }, min))
}

/// A Gaussian's weights, from its middle outward.
fn weights(sigma: f32) -> Vec<f32> {
    let reach = (sigma * 2.6).ceil().max(1.0) as usize;
    let mut half: Vec<f32> = (0..=reach).map(|i| (-(i as f32 * i as f32) / (2.0 * sigma * sigma)).exp()).collect();
    let sum = half[0] + 2.0 * half[1..].iter().sum::<f32>();
    half.iter_mut().for_each(|w| *w /= sum);
    half
}

/// `plane` blurred by a Gaussian of `sigma` pixels; nothing lies around it.
fn blurred(plane: &Plane, sigma: f32) -> Vec<f32> {
    let (w, h, weights) = (plane.w, plane.h, weights(sigma));
    let mut across = vec![0.0f32; w * h];
    for (from, to) in plane.of.chunks_exact(w).zip(across.chunks_exact_mut(w)) {
        for (x, value) in from.iter().enumerate().filter(|(_, value)| **value > 0.0) {
            to[x] += value * weights[0];
            for (d, weight) in weights.iter().enumerate().skip(1) {
                if x >= d {
                    to[x - d] += value * weight;
                }
                if x + d < w {
                    to[x + d] += value * weight;
                }
            }
        }
    }
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        let to = &mut out[y * w..(y + 1) * w];
        let mut add = |row: usize, weight: f32| {
            for (to, from) in to.iter_mut().zip(&across[row * w..(row + 1) * w]) {
                *to += from * weight;
            }
        };
        add(y, weights[0]);
        for (d, weight) in weights.iter().enumerate().skip(1) {
            if y >= d {
                add(y - d, *weight);
            }
            if y + d < h {
                add(y + d, *weight);
            }
        }
    }
    out
}

/// The halo of a text, and where its corner is from the text's place.
fn halo_of(galley: &Galley, atlas: &ColorImage, halo: Halo, ppp: f32) -> Option<(ColorImage, [i32; 2])> {
    let (plane, min) = letters(galley, atlas, ppp, (halo.reach() * ppp).ceil() as i32)?;
    let blurs: Vec<_> = halo.blurs().iter().map(|(radius, of, strength)| (radius / 2.0, *of, *strength)).collect();
    Some((soft_colours(&plane, &blurs, ppp), min))
}

/// The light of a figure's lit bars, and where its corner is from its place.
fn figure_light(bars: &[[Pos2; 6]], ppp: f32) -> Option<(ColorImage, [i32; 2])> {
    let margin = (FIGURE_LIGHT[0].0 * 2.6 * ppp).ceil() as i32;
    let corners = || bars.iter().flatten().map(|p| [p.x * ppp, p.y * ppp]);
    let least = |axis: usize| corners().map(|p| p[axis]).reduce(f32::min);
    let most = |axis: usize| corners().map(|p| p[axis]).reduce(f32::max);
    let min = [least(0)?.floor() as i32 - margin, least(1)?.floor() as i32 - margin];
    let (w, h) = ((most(0)?.ceil() as i32 + margin - min[0]) as usize, (most(1)?.ceil() as i32 + margin - min[1]) as usize);
    let mut plane = Plane { w, h, of: vec![0.0; w * h] };
    for bar in bars {
        let bar = bar.map(|p| [p.x * ppp - min[0] as f32, p.y * ppp - min[1] as f32]);
        // How far inside the bar's nearest side a point is: the bars are
        // convex, so that is how much of a pixel they cover, near enough.
        let turn: f32 = (0..6).map(|n| bar[n][0] * bar[(n + 1) % 6][1] - bar[(n + 1) % 6][0] * bar[n][1]).sum();
        for y in 0..h {
            for x in 0..w {
                let inside = (0..6)
                    .map(|n| {
                        let ([ax, ay], [bx, by]) = (bar[n], bar[(n + 1) % 6]);
                        let (dx, dy) = (bx - ax, by - ay);
                        let length = dx.hypot(dy).max(1e-6);
                        ((x as f32 + 0.5 - ax) * -dy + (y as f32 + 0.5 - ay) * dx) / length * turn.signum()
                    })
                    .fold(f32::INFINITY, f32::min);
                let of = &mut plane.of[y * w + x];
                *of = of.max((inside + 0.5).clamp(0.0, 1.0));
            }
        }
    }
    Some((soft_colours(&plane, &FIGURE_LIGHT, ppp), min))
}

/// `plane` blurred once for each of `blurs` (a Gaussian's sigma in points, a
/// colour and its strength), each laid over the one before.
fn soft_colours(plane: &Plane, blurs: &[(f32, [f32; 3], f32)], ppp: f32) -> ColorImage {
    let mut colour = vec![[0.0f32; 4]; plane.w * plane.h];
    for (sigma, of, strength) in blurs {
        for (under, blur) in colour.iter_mut().zip(blurred(plane, sigma * ppp)) {
            let alpha = blur * strength;
            for (channel, of) in under.iter_mut().zip([of[0], of[1], of[2], 255.0]) {
                *channel = of * alpha + *channel * (1.0 - alpha);
            }
        }
    }
    let byte = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u8;
    let pixels = colour.into_iter().map(|[r, g, b, a]| Color32::from_rgba_premultiplied(byte(r), byte(g), byte(b), byte(a))).collect();
    ColorImage::new([plane.w, plane.h], pixels)
}

/// A white box of `size` pixels blurred by `sigma`, and how far its edge
/// reaches past it. The blur of a box is the product of its sides'.
fn soft_box(size: [usize; 2], sigma: f32) -> (ColorImage, usize) {
    let edge = (3.0 * sigma).ceil() as usize;
    let side = |length: usize| -> Vec<f32> {
        let step = |x: f32| 0.5 * (1.0 + erf(x / (sigma * std::f32::consts::SQRT_2)));
        (0..length + 2 * edge).map(|at| at as f32 + 0.5 - edge as f32).map(|x| step(x) - step(x - length as f32)).collect()
    };
    let (across, down) = (side(size[0]), side(size[1]));
    let pixels = down.iter().flat_map(|y| across.iter().map(move |x| Color32::from_white_alpha((x * y * 255.0 + 0.5) as u8))).collect();
    (ColorImage::new([across.len(), down.len()], pixels), edge)
}

/// The error function, to a few parts in ten million (Abramowitz and Stegun,
/// 7.1.26).
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let poly = t * (0.254_829_6 + t * (-0.284_496_74 + t * (1.421_413_7 + t * (-1.453_152 + t * 1.061_405_4))));
    (1.0 - poly * (-x * x).exp()).copysign(x)
}

/// The place of a point on whole pixels, for a box handed to [`Soft::rect`].
pub fn snapped(rect: Rect, ppp: f32) -> Rect {
    let snap = |v: Pos2| pos2((v.x * ppp).round() / ppp, (v.y * ppp).round() / ppp);
    Rect::from_min_max(snap(rect.min), snap(rect.max))
}

/// A box grown by `by` on every side.
pub fn grown(rect: Rect, by: f32) -> Rect {
    rect.expand2(Vec2::splat(by))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initialization::{TrialFont, TrialText};
    use egui::{FontFamily, FontId};

    /// A blur keeps the sum of what it blurs, and is even on both sides.
    #[test]
    fn a_blur_spreads_and_keeps_its_sum() {
        let mut plane = Plane { w: 41, h: 41, of: vec![0.0; 41 * 41] };
        plane.of[20 * 41 + 20] = 1.0;
        for sigma in [0.5, 1.5, 3.5, 6.0] {
            let out = blurred(&plane, sigma);
            assert!((out.iter().sum::<f32>() - 1.0).abs() < 0.02, "{sigma}: {}", out.iter().sum::<f32>());
            assert_eq!((out[20 * 41 + 17], out[17 * 41 + 20]), (out[20 * 41 + 23], out[23 * 41 + 20]));
            assert!(out[20 * 41 + 20] >= out[20 * 41 + 21]);
        }
        assert!((erf(0.5) - 0.520_5).abs() < 1e-4 && (erf(-1.0) + 0.842_7).abs() < 1e-4);
    }

    /// A box's soft edge passes half its strength at the box's edge, and its
    /// middle is whole when the box is wide enough.
    #[test]
    fn a_soft_box_is_half_as_strong_at_its_edge() {
        let (picture, edge) = soft_box([31, 31], 2.5);
        assert_eq!((edge, picture.size), (8, [47, 47]));
        let at = |x: usize, y: usize| picture.pixels[y * 47 + x].a();
        assert_eq!(at(23, 23), 255);
        let (outside, inside) = (at(edge - 1, 23), at(edge, 23));
        assert!((107..=108).contains(&outside) || (105..=112).contains(&outside), "{outside}");
        assert_eq!(u32::from(outside) + u32::from(inside), 255, "half on either side of the edge");
        assert!(at(0, 23) < 3 && at(0, 0) == 0);
    }

    /// A figure's light is strongest on its bars, reaches past them and is
    /// gone at its picture's rim.
    #[test]
    fn a_lit_figure_glows() {
        let bar = [[4.0, 0.0], [26.0, 0.0], [29.0, 3.0], [26.0, 6.0], [4.0, 6.0], [1.0, 3.0]].map(|[x, y]| pos2(x, y));
        for bar in [bar, [bar[5], bar[4], bar[3], bar[2], bar[1], bar[0]]] {
            let (picture, [x, y]) = figure_light(&[bar], 1.0).unwrap();
            let at = |px: i32, py: i32| picture.pixels[(py - y) as usize * picture.size[0] + (px - x) as usize];
            assert!(at(15, 3).a() > at(15, 8).a() && at(15, 8).a() > at(15, 14).a() && at(15, 14).a() > 0, "{:?}", at(15, 3));
            assert!(at(15, 3).r() > at(15, 3).b(), "it is amber");
            assert!(picture.pixels[..picture.size[0]].iter().all(|p| p.a() <= 1));
        }
        assert!(figure_light(&[], 1.0).is_none());
    }

    /// A text is blurred once: asked for in two frames it is one picture, dark
    /// behind the letters and nothing at its rim; at another scale it is made
    /// anew.
    #[test]
    fn a_text_is_blurred_once() {
        let ctx = Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        let mut soft = Soft::default();
        let mut frame = |key: u64, ppp: f32| {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                soft.begin(ppp);
                soft.open(ui.painter());
                let galley = ui.painter().layout_no_wrap("Lunch".into(), FontId::new(15.0, FontFamily::Name(super::super::WORD.into())), Color32::WHITE);
                soft.text(key, &galley, pos2(10.0, 10.0), Halo::Screen, Color32::WHITE);
                soft.rect(Rect::from_min_size(pos2(3.0, 3.0), vec2(80.0, 4.0)), 2.5, Color32::RED);
                soft.finish(ui.ctx());
            });
            soft.kept()
        };
        frame(1, 1.0);
        assert_eq!(frame(1, 1.0), 2, "a text and a box");
        assert_eq!(frame(1, 1.0), 2);
        assert_eq!(frame(2, 1.0), 3, "another text");
        assert_eq!(frame(2, 1.25), 2, "another scale: from the start");

        let mut picture = None;
        for _ in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                let galley = ui.painter().layout_no_wrap("Lunch".into(), FontId::new(15.0, FontFamily::Name(super::super::WORD.into())), Color32::WHITE);
                picture = halo_of(&galley, &ctx.fonts(|fonts| fonts.image()), Halo::Screen, 1.0);
            });
        }
        let (picture, offset) = picture.unwrap();
        assert!(offset[0] <= -12 && offset[1] <= -8, "{offset:?}");
        let darkest = picture.pixels.iter().max_by_key(|p| p.a()).unwrap();
        assert!(darkest.a() > 230 && darkest.r() < 20, "{darkest:?}: nearly black behind a stem");
        assert!(picture.pixels[..picture.size[0]].iter().all(|p| p.a() <= 2), "and nothing at its rim");
    }

    /// What has nothing to show, a blank between two signs, is worked out once,
    /// and not again in every frame.
    #[test]
    fn a_blank_is_known_as_one() {
        let ctx = Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        let mut soft = Soft::default();
        let mut asked = Vec::new();
        for _ in 0..3 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                soft.begin(1.0);
                soft.open(ui.painter());
                let galley = ui.painter().layout_no_wrap(" ".into(), FontId::new(15.0, FontFamily::Name(super::super::WORD.into())), Color32::WHITE);
                soft.text(1, &galley, pos2(10.0, 10.0), Halo::Screen, Color32::WHITE);
                asked.push(soft.wanted.len());
                soft.finish(ui.ctx());
            });
        }
        assert_eq!((asked, soft.kept()), (vec![1, 0, 0], 0));
    }

    /// A name wider than a page has its whole halo, in parts that lie side by
    /// side.
    #[test]
    fn a_wide_picture_is_kept_in_parts() {
        let ctx = Context::default();
        let mut soft = Soft::default();
        let picture = |wide: usize| Some((ColorImage::filled([wide, 60], Color32::RED), [-20, -14]));
        soft.begin(4.0);
        assert_eq!(soft.keep(&ctx, 1, picture(2 * PAGE + 100), 0), None);
        let parts: Vec<_> = soft.spots[&1].iter().map(|spot| (spot.offset, spot.size)).collect();
        assert_eq!(parts, [([-20, -14], [PAGE, 60]), ([PAGE as i32 - 20, -14], [PAGE, 60]), ([2 * PAGE as i32 - 20, -14], [100, 60])]);
        let mut places: Vec<_> = soft.spots[&1].iter().map(|spot| (spot.page, spot.min)).collect();
        places.dedup();
        assert_eq!(places.len(), 3);
        assert_eq!(soft.keep(&ctx, 2, None, 0), None);
        assert_eq!((soft.kept(), soft.spots.len()), (1, 2));
    }

    /// The store starts over before it is full, so that nothing ever stands
    /// without its light or shade: a resting screen draws its next frame in a
    /// minute.
    #[test]
    fn the_store_starts_over_in_time() {
        let ctx = Context::default();
        let mut soft = Soft::default();
        let (mut starts, mut pages) = (0, 0);
        for n in 0..40 {
            let before = soft.spots.len();
            let _ = ctx.run_ui(egui::RawInput { max_texture_side: Some(8192), ..Default::default() }, |ui| {
                soft.begin(1.0);
                soft.open(ui.painter());
                // One that is always there, and another one in every frame.
                for side in [200.0, 300.0 + n as f32] {
                    soft.rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(side, side)), 60.0, Color32::RED);
                }
                let uses: Vec<u64> = soft.layers.iter().flat_map(|layer| &layer.uses).map(|(key, ..)| *key).collect();
                soft.finish(ui.ctx());
                assert!(uses.iter().all(|key| soft.spots.get(key).is_some_and(|spots| !spots.is_empty())), "frame {n}: each has its picture");
            });
            starts += usize::from(soft.spots.len() < before);
            pages = pages.max(soft.pages.len());
        }
        assert!(starts >= 2 && pages <= most_pages(1.0), "{starts} starts, {pages} pages");
        assert_eq!((most_pages(1.0), most_pages(2.0), most_pages(4.0)), (3, 6, 24));
    }

    /// One frame that asks for more than there is goes without the rest, and
    /// does not begin again and again.
    #[test]
    fn a_frame_that_is_too_much_is_worked_out_once() {
        let ctx = Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        let mut soft = Soft::default();
        let mut worked = Vec::new();
        for _ in 0..3 {
            let _ = ctx.run_ui(egui::RawInput { max_texture_side: Some(8192), ..Default::default() }, |ui| {
                soft.begin(1.0);
                soft.open(ui.painter());
                for n in 0..60u64 {
                    let side = 400.0 + n as f32;
                    soft.rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(side, side)), 200.0, Color32::RED);
                }
                worked.push(soft.boxes.len());
                soft.finish(ui.ctx());
            });
        }
        assert_eq!(worked, [60, 0, 0]);
        assert!(soft.kept() < 60 && soft.pages.len() == most_pages(1.0), "{} of 60", soft.kept());
    }
}

//! The picture behind CONSOLE's glass (DOCUMENTATION.md §14.19): whichever the
//! user picked, graded once when it is loaded, so that it sits in the
//! console's light, and then drawn as it is. The steps are the handover's, on
//! linear colour values: fitted over the stage, seen through a lens that is
//! out of focus, cooled and paled a little, its highlights rolled off, its
//! shadows lifted, as bright as before, and with a fine grain, so that smooth
//! areas do not band. The corners darken toward the edge.
//!
//! It is worked out at half the stage's size, which the lens leaves nothing
//! of to see, and enlarged at the end.

use egui::{Color32, ColorImage};

use super::SIZE;

/// How far out of focus the lens is, in points of the stage, and how strong
/// the grain, in steps of 255.
pub const LENS: f32 = 8.0;
pub const GRAIN: f32 = 1.6;

const W: usize = SIZE.x as usize;
const H: usize = SIZE.y as usize;
/// How much larger than the stage the picture is fitted, on every side.
const PAST: f32 = 14.0;

type Rgb = [f32; 3];

/// A picture in linear colour.
struct Linear {
    w: usize,
    h: usize,
    of: Vec<Rgb>,
}

/// When the picture is looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Day,
    /// Darker and paler.
    Night,
    /// While the screen sleeps: hardly there, and further out of focus.
    Asleep,
}

/// The picture for one of them, as `grade` makes it.
pub fn look(width: usize, height: usize, rgba: &[u8], look: Look) -> ColorImage {
    let (lens, colour, light) = match look {
        Look::Day => return grade(width, height, rgba, LENS, GRAIN),
        Look::Night => (LENS, 0.81, 0.6875),
        Look::Asleep => (2.0 * LENS, 0.476, 0.3),
    };
    let mut picture = grade(width, height, rgba, lens, GRAIN);
    dim(&mut picture, colour, light);
    picture
}

/// Paler, so that `colour` of its colour is left, and then darker: on display
/// values and with the weights a browser's filters have, for the numbers are
/// the prototype's.
fn dim(picture: &mut ColorImage, colour: f32, light: f32) {
    const WEIGHTS: [f32; 3] = [0.213, 0.715, 0.072];
    for pixel in &mut picture.pixels {
        let [r, g, b, _] = pixel.to_array().map(f32::from);
        let grey = WEIGHTS[0] * r + WEIGHTS[1] * g + WEIGHTS[2] * b;
        let [r, g, b] = [r, g, b].map(|v| ((grey + (v - grey) * colour).clamp(0.0, 255.0) * light + 0.5) as u8);
        *pixel = Color32::from_rgb(r, g, b);
    }
}

/// `picture` (its width, height and RGBA bytes) as it lies behind the glass.
pub fn grade(width: usize, height: usize, rgba: &[u8], lens: f32, grain: f32) -> ColorImage {
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return ColorImage::filled([W, H], Color32::BLACK);
    }
    // Every other point, with a margin for the lens to look into.
    let margin = (lens / 2.0).ceil() as usize + 2;
    let small = fitted(width, height, rgba, W / 2 + 2 * margin, H / 2 + 2 * margin, margin);
    let mut seen = through_lens(&small, lens / 2.0, margin);
    tone(&mut seen.of);
    enlarged(&seen, grain)
}

fn luminance([r, g, b]: Rgb) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The picture over the stage (cover, centred, a little above the middle), at
/// half its size and `margin` pixels past it: each pixel is the mean of what
/// it covers. Beyond the picture's edge its edge goes on.
fn fitted(width: usize, height: usize, rgba: &[u8], w: usize, h: usize, margin: usize) -> Linear {
    let (over_w, over_h) = (SIZE.x + 2.0 * PAST, SIZE.y + 2.0 * PAST);
    let scale = (over_w / width as f32).max(over_h / height as f32);
    let left = (over_w - width as f32 * scale) * 0.5;
    let top = (over_h - height as f32 * scale) * 0.42;
    // Of the picture's pixels, those under a pixel of the result, and how much
    // each counts.
    let under = |count: usize, from: f32, most: usize| -> Vec<(usize, Vec<f32>)> {
        let reach = (1.0 / scale).max(0.5);
        (0..count)
            .map(|at| {
                let middle = ((at as f32 - margin as f32) * 2.0 + 1.0 + PAST - from) / scale;
                let (lo, hi) = (middle - reach, middle + reach);
                let first = lo.floor();
                let weights: Vec<f32> = (0..(hi.ceil() - first) as usize).map(|n| (hi.min(first + n as f32 + 1.0) - lo.max(first + n as f32)).max(0.0) / (hi - lo)).collect();
                // Past an edge the edge itself counts.
                let last = most as f32 - 1.0;
                let mut held = vec![0.0; weights.len()];
                let start = first.clamp(0.0, last);
                for (n, weight) in weights.iter().enumerate() {
                    held[((first + n as f32).clamp(0.0, last) - start) as usize] += weight;
                }
                held.truncate(held.iter().rposition(|w| *w > 0.0).map_or(1, |n| n + 1));
                (start as usize, held)
            })
            .collect()
    };
    let (columns, rows) = (under(w, left, width), under(h, top, height));
    let linear: Vec<f32> = (0..=255u8).map(|v| to_linear(f32::from(v) / 255.0)).collect();
    let row_of = |y: usize| -> Vec<Rgb> {
        let line = &rgba[y * width * 4..][..width * 4];
        let at = |(start, weights): &(usize, Vec<f32>)| {
            let mut sum = [0.0f32; 3];
            for (pixel, weight) in line[start * 4..].chunks_exact(4).zip(weights) {
                sum[0] += linear[usize::from(pixel[0])] * weight;
                sum[1] += linear[usize::from(pixel[1])] * weight;
                sum[2] += linear[usize::from(pixel[2])] * weight;
            }
            sum
        };
        columns.iter().map(at).collect()
    };
    let of = side_by_side(h, w, |y, out: &mut [Rgb]| {
        let (start, weights) = &rows[y];
        for (n, weight) in weights.iter().enumerate() {
            for (out, from) in out.iter_mut().zip(row_of(start + n)) {
                for c in 0..3 {
                    out[c] += from[c] * weight;
                }
            }
        }
    });
    Linear { w, h, of }
}

/// Rows of a picture worked out on several threads: `row` fills the row it is
/// asked for, which starts at zero.
fn side_by_side(rows: usize, width: usize, row: impl Fn(usize, &mut [Rgb]) + Sync) -> Vec<Rgb> {
    let mut out = vec![[0.0f32; 3]; rows * width];
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let share = rows.div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        for (part, lines) in out.chunks_mut(share * width).enumerate() {
            let row = &row;
            scope.spawn(move || {
                for (n, line) in lines.chunks_mut(width).enumerate() {
                    row(part * share + n, line);
                }
            });
        }
    });
    out
}

/// Out of focus: every point spreads over a round disc of `radius` pixels
/// whose rim is soft. The margin is cut off.
fn through_lens(from: &Linear, radius: f32, margin: usize) -> Linear {
    let reach = radius.ceil() as i32 + 1;
    let mut disc: Vec<(i32, i32, f32)> = Vec::new();
    for y in -reach..=reach {
        for x in -reach..=reach {
            let mut part = 0.0f32;
            for v in 0..8 {
                for u in 0..8 {
                    let place = |at: i32, of: i32| at as f32 + (of as f32 + 0.5) / 8.0 - 0.5;
                    let rim = ((place(x, u).hypot(place(y, v)) / radius - 0.55) / 0.45).clamp(0.0, 1.0);
                    part += 0.5 + 0.5 * (std::f32::consts::PI * rim).cos();
                }
            }
            if part > 1e-6 {
                disc.push((x, y, part));
            }
        }
    }
    let whole: f32 = disc.iter().map(|(.., part)| part).sum();
    let (w, h) = (from.w - 2 * margin, from.h - 2 * margin);
    let of = side_by_side(h, w, |y, out| {
        for (dx, dy, part) in &disc {
            let part = part / whole;
            let row = (y + margin) as i32 + dy;
            let start = row as usize * from.w + (margin as i32 + dx) as usize;
            for (out, from) in out.iter_mut().zip(&from.of[start..start + w]) {
                out[0] += from[0] * part;
                out[1] += from[1] * part;
                out[2] += from[2] * part;
            }
        }
    });
    Linear { w, h, of }
}

/// Cooler and paler, highlights rolled off, shadows lifted, and as bright on
/// the whole as before.
fn tone(of: &mut [Rgb]) {
    let (mut before, mut after) = (0.0f64, 0.0f64);
    for pixel in of.iter_mut() {
        before += f64::from(luminance(*pixel));
        let cooled = [pixel[0] * 0.95, pixel[1] * 0.99, pixel[2] * 1.07];
        let grey = luminance(cooled);
        let paled = cooled.map(|v| grey + (v - grey) * 0.8);
        let bright = luminance(paled);
        let rolled = (1.0 + bright / 2.2) / (1.0 + bright);
        let shadow = (1.0 - bright / 0.18).clamp(0.0, 1.0);
        let lifted = [paled[0] * rolled + 0.004 * shadow, paled[1] * rolled + 0.006 * shadow, paled[2] * rolled + 0.011 * shadow];
        after += f64::from(luminance(lifted));
        *pixel = lifted;
    }
    let gain = if after > 0.0 { (before / after) as f32 } else { 1.0 };
    for pixel in of {
        *pixel = pixel.map(|v| v * gain);
    }
}

fn to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.max(0.0).powf(1.0 / 2.4) - 0.055 }
}

/// How dark the corners are at a point of the stage: nothing inside 58 % of an
/// ellipse a little above the middle, 30 % at its rim.
fn vignette(x: usize, y: usize) -> f32 {
    let across = (x as f32 + 0.5 - SIZE.x * 0.5) / (SIZE.x * 1.25);
    let down = (y as f32 + 0.5 - SIZE.y * 0.46) / (SIZE.y * 0.95);
    ((across.hypot(down) - 0.58) / 0.42).clamp(0.0, 1.0) * 0.3
}

/// Back to the stage's size and to display colours, with the grain and the
/// darker corners.
fn enlarged(from: &Linear, grain: f32) -> ColorImage {
    // Display colours by their linear value's square root, which spreads the
    // shadows where they change fastest.
    const STEPS: usize = 4096;
    let table: Vec<f32> = (0..=STEPS + 1).map(|at| to_srgb((at as f32 / STEPS as f32).powi(2)) * 255.0).collect();
    let display = |v: f32| {
        let at = v.clamp(0.0, 1.0).sqrt() * STEPS as f32;
        let low = at as usize;
        table[low] + (table[low + 1] - table[low]) * (at - low as f32)
    };
    let noise = Noise::new();
    let place = |at: usize, of: usize| {
        let place = ((at as f32 + 0.5) / 2.0 - 0.5).clamp(0.0, of as f32 - 1.001);
        (place as usize, place.fract())
    };
    let columns: Vec<(usize, f32)> = (0..W).map(|x| place(x, from.w)).collect();
    let rows = side_by_side(H, W, |y, out| {
        let (row, down) = place(y, from.h);
        let (above, below) = (&from.of[row * from.w..][..from.w], &from.of[(row + 1).min(from.h - 1) * from.w..][..from.w]);
        for (x, (out, (at, across))) in out.iter_mut().zip(&columns).enumerate() {
            let next = (at + 1).min(from.w - 1);
            let speck = noise.at(x, y) * grain;
            let dark = vignette(x, y);
            for c in 0..3 {
                let up = above[*at][c] * (1.0 - across) + above[next][c] * across;
                let low = below[*at][c] * (1.0 - across) + below[next][c] * across;
                let value = (display(up * (1.0 - down) + low * down) + speck).round().clamp(0.0, 255.0);
                out[c] = value * (1.0 - dark) + [4.0, 6.0, 10.0][c] * dark;
            }
        }
    });
    let byte = |v: f32| (v + 0.5) as u8;
    ColorImage::new([W, H], rows.into_iter().map(|[r, g, b]| Color32::from_rgb(byte(r), byte(g), byte(b))).collect())
}

/// Normal noise that is the same every time: a few thousand values, met in an
/// order that does not repeat on the stage.
struct Noise {
    values: Vec<f32>,
}

impl Noise {
    const MANY: usize = 1 << 14;

    fn new() -> Noise {
        let mut seed = 61u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed as f32 / 4_294_967_296.0
        };
        let values = (0..Self::MANY).map(|_| (-2.0 * (next() + 1e-12).ln()).sqrt() * (2.0 * std::f32::consts::PI * next()).cos()).collect();
        Noise { values }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        let mut mixed = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
        mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0xC2B2_AE3D);
        self.values[(mixed >> 18) as usize % Self::MANY]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn even(width: usize, height: usize, colour: [u8; 3]) -> Vec<u8> {
        [colour[0], colour[1], colour[2], 255].repeat(width * height)
    }

    fn mean(of: &ColorImage) -> [f32; 3] {
        let mut sum = [0.0f64; 3];
        for p in &of.pixels {
            for (sum, v) in sum.iter_mut().zip([p.r(), p.g(), p.b()]) {
                *sum += f64::from(v);
            }
        }
        sum.map(|v| (v / of.pixels.len() as f64) as f32)
    }

    /// The night takes brightness and colour, the sleep more of both, as a
    /// browser's filters do.
    #[test]
    fn the_night_is_darker_and_paler() {
        let mut picture = ColorImage::filled([2, 1], Color32::from_rgb(200, 100, 50));
        picture.pixels[1] = Color32::from_rgb(120, 120, 120);
        dim(&mut picture, 0.5, 0.5);
        // The grey of the first is 0.213 · 200 + 0.715 · 100 + 0.072 · 50 = 117.7.
        assert_eq!(picture.pixels, [Color32::from_rgb(79, 54, 42), Color32::from_rgb(60, 60, 60)]);
        let photo = even(64, 36, [90, 120, 160]);
        let [day, night, asleep] = [Look::Day, Look::Night, Look::Asleep].map(|at| mean(&look(64, 36, &photo, at)));
        let part = |of: [f32; 3]| of[1] / day[1];
        assert!((part(night) - 0.69).abs() < 0.03 && (part(asleep) - 0.3).abs() < 0.03, "{day:?} {night:?} {asleep:?}");
    }

    /// A grey picture stays as bright as it was and turns a little blue; what
    /// is not a picture is black.
    #[test]
    fn a_grey_picture_is_cooled_and_keeps_its_brightness() {
        let graded = grade(64, 36, &even(64, 36, [128; 3]), LENS, 0.0);
        assert_eq!(graded.size, [1920, 1080]);
        let middle = graded.pixels[540 * 1920 + 960];
        assert!(middle.b() > middle.r() && middle.b() - middle.r() < 16, "{middle:?}");
        let bright = luminance([middle.r(), middle.g(), middle.b()].map(|v| to_linear(f32::from(v) / 255.0)));
        assert!((bright - to_linear(128.0 / 255.0)).abs() < 0.004, "{bright}");
        let corner = graded.pixels[1920 * 1079];
        assert!(corner.g() < middle.g() && corner.g() > middle.g() - 20, "the corners are a little darker: {corner:?}");
        assert!(grade(0, 0, &[], LENS, 0.0).pixels.iter().all(|p| *p == Color32::BLACK));
    }

    /// Whatever its shape, the picture covers the stage, and its middle stays
    /// in the middle across.
    #[test]
    fn a_picture_of_any_shape_covers_the_stage() {
        for (w, h) in [(40, 400), (400, 40), (3, 2), (1, 1), (2500, 1400)] {
            // Left half black, right half white.
            let picture: Vec<u8> = (0..w * h).flat_map(|at| if at % w < w / 2 { [0, 0, 0, 255] } else { [255; 4] }).collect();
            let graded = grade(w, h, &picture, LENS, 0.0);
            if w > 3 {
                let at = |x: usize| graded.pixels[540 * 1920 + x].g();
                assert!(at(700) < 40 && at(1220) > 150, "{w} by {h}: {} and {}", at(700), at(1220));
            }
        }
    }

    /// The lens blurs: a hard edge becomes a ramp about as wide as its disc.
    #[test]
    fn a_hard_edge_is_out_of_focus() {
        let (w, h) = (1948, 1108);
        let picture: Vec<u8> = (0..w * h).flat_map(|at| if at % w < w / 2 { [10, 10, 10, 255] } else { [200, 200, 200, 255] }).collect();
        let near = grade(w, h, &picture, LENS, 0.0);
        let far = grade(w, h, &picture, 2.0 * LENS, 0.0);
        let ramp = |of: &ColorImage| {
            let line: Vec<u8> = (900..1020).map(|x| of.pixels[540 * 1920 + x].g()).collect();
            let (low, high) = (line[0], line[line.len() - 1]);
            line.iter().filter(|v| **v > low + 8 && **v < high - 8).count()
        };
        assert!((6..=16).contains(&ramp(&near)), "{}", ramp(&near));
        assert!(ramp(&far) > ramp(&near) + 4, "asleep it is twice as far out: {} and {}", ramp(&far), ramp(&near));
    }

    /// The grain is even: no brighter on the whole than what the plain picture
    /// loses or gains by rounding, and strong enough to be there.
    #[test]
    fn the_grain_is_fine_and_even() {
        let (plain, grained) = (grade(16, 9, &even(16, 9, [90; 3]), LENS, 0.0), grade(16, 9, &even(16, 9, [90; 3]), LENS, GRAIN));
        for (a, b) in mean(&plain).iter().zip(mean(&grained)) {
            assert!((a - b).abs() < 0.55, "{a} and {b}");
        }
        let off = |at: usize| i32::from(grained.pixels[at].g()) - i32::from(plain.pixels[at].g());
        assert!((0..4000).map(off).any(|d| d >= 3) && (0..4000).map(off).any(|d| d <= -3));
        assert!((0..4000).map(off).all(|d| d.abs() <= 8));
    }
}

//! The phone's own picture and the look (device.md §14.3, DEV-PIC-005; the
//! look of §14.2 steps 6 to 8, which §14.3 uses): the checks before any
//! decoding, the decode under limits inside `catch_unwind`, the crop and
//! resize, the clean copy, today's blur and tone map, and the record of
//! `own-picture.tdk` (§6.4.14).
//!
//! The functions that decode run on the `taskdeck-picture` thread only
//! (DEV-THREAD-002); the record's codec runs on the sync thread.

use std::sync::Arc;

use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader, Limits, RgbImage};
use sha2::{Digest as _, Sha256};

use std::sync::mpsc::Sender;

use crate::DeviceError;
use crate::runtime::{Msg, Runtime, SettingsChange, err, later};
use crate::store::codec::{Cur, fmt};

/// The most bytes `set_own_picture` takes (§14.3 step 1; today's
/// `MAX_UPLOAD_BYTES`).
pub(crate) const UPLOAD_MAX: usize = 6_291_456;
/// The most bytes of a stored `clean` or `look` (§6.4.11).
pub(crate) const STORED_MAX: usize = 4_194_304;
/// The picture's size (§14.1 step 4; today's `BACKGROUND_WIDE` and
/// `BACKGROUND_TALL`).
pub(crate) const WIDE: u32 = 720;
pub(crate) const TALL: u32 = 1560;
/// The clean copy's JPEG quality (§14.2 step 6).
const CLEAN_QUALITY: u8 = 90;
/// The look's JPEG quality (§14.2 step 7; today's `BACKGROUND_QUALITY`).
const LOOK_QUALITY: u8 = 55;
/// The dials' defaults (§16; today's `BACKGROUND_BLUR_DEFAULT` and
/// `BACKGROUND_LIGHT_DEFAULT`).
pub(crate) const DEFAULT_DIALS: (u8, u8) = (11, 39);

const PICTURE_FORMAT: &str = "device/picture_format";
const PICTURE_DECODE: &str = "device/picture_decode";
const PICTURE_TOO_LARGE: &str = "device/picture_too_large";

/// A picture as `own-picture.tdk` holds it (§6.4.14), with its look's id
/// (§14.2 step 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stored {
    pub(crate) clean: Arc<Vec<u8>>,
    pub(crate) blur: u8,
    pub(crate) light: u8,
    pub(crate) look: Arc<Vec<u8>>,
    pub(crate) top: [u8; 3],
    pub(crate) id: String,
}

/// The checks of §14.3 step 1 on the bytes, before anything else reads
/// them: 1 to 6,291,456 bytes, then the JPEG magic `FF D8 FF`.
pub(crate) fn check_upload(bytes: &[u8]) -> Result<(), DeviceError> {
    if bytes.is_empty() || bytes.len() > UPLOAD_MAX {
        return Err(crate::derr(PICTURE_TOO_LARGE));
    }
    if !bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Err(crate::derr(PICTURE_FORMAT));
    }
    Ok(())
}

/// The id of a look: the lowercase hex of the first 8 bytes of its SHA-256
/// (§14.2 step 8).
pub(crate) fn look_id(look: &[u8]) -> String {
    Sha256::digest(look)[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// Runs a decoding step inside `catch_unwind` (§14.3 step 2, V1-14): a
/// panic is `device/picture_decode`, as a failure is.
pub(crate) fn guarded<T>(f: impl FnOnce() -> Result<T, &'static str>) -> Result<T, &'static str> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Err(PICTURE_DECODE))
}

/// A JPEG decoded with `ImageFormat::Jpeg` only (never a guessed format)
/// under `limits`.
fn decode_jpeg(bytes: &[u8], limits: Limits) -> Result<DynamicImage, &'static str> {
    let mut reader = ImageReader::with_format(std::io::Cursor::new(bytes), ImageFormat::Jpeg);
    reader.limits(limits);
    reader.decode().map_err(|_| PICTURE_DECODE)
}

/// The limits of an upload (§14.1 step 3; today's, phone.rs:1530-1533).
fn upload_limits() -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(20_000);
    l.max_image_height = Some(20_000);
    l.max_alloc = Some(160_000_000);
    l
}

/// The limits of a stored clean copy and of the look's own round trip
/// (§14.2 step 5): a 720 × 1560 picture is well inside them.
fn stored_limits() -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(4_096);
    l.max_image_height = Some(4_096);
    l.max_alloc = Some(67_108_864);
    l
}

/// A baseline JPEG of an RGB picture at `quality`, with no metadata.
fn encode_jpeg(px: &RgbImage, quality: u8) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
        .encode(px.as_raw(), px.width(), px.height(), image::ExtendedColorType::Rgb8)
        .map_err(|_| PICTURE_DECODE)?;
    Ok(out)
}

/// §14.3 steps 2 to 4: the upload decoded as JPEG under §14.1 step 3's
/// limits, centre-cropped to 720 : 1560, resized with Lanczos3, encoded at
/// quality 90 (the clean copy), and its look made with the dials. The
/// caller has run `check_upload`.
pub(crate) fn make_own(bytes: &[u8], blur: u8, light: u8) -> Result<Stored, &'static str> {
    let clean = guarded(|| {
        let source = decode_jpeg(bytes, upload_limits())?;
        encode_jpeg(&crop_resize(&source), CLEAN_QUALITY)
    })?;
    if clean.len() > STORED_MAX {
        return Err(PICTURE_DECODE);
    }
    remake(Arc::new(clean), blur, light)
}

/// §14.2 step 7 from a stored clean copy: the look with these dials.
pub(crate) fn remake(clean: Arc<Vec<u8>>, blur: u8, light: u8) -> Result<Stored, &'static str> {
    let (look, top) = guarded(|| {
        let px = decode_jpeg(&clean, stored_limits())?.into_rgb8();
        make_look(px, blur.min(100), light.min(100))
    })?;
    if look.len() > STORED_MAX {
        return Err(PICTURE_DECODE);
    }
    let id = look_id(&look);
    Ok(Stored { clean, blur: blur.min(100), light: light.min(100), look: Arc::new(look), top, id })
}

/// Today's crop and resize (phone.rs:1538-1550): from the centre to the
/// aspect 720 : 1560, then exactly 720 × 1560 with Lanczos3.
fn crop_resize(source: &DynamicImage) -> RgbImage {
    let (w, h) = (source.width(), source.height());
    let want = WIDE as f32 / TALL as f32;
    let (cw, ch) = if (w as f32 / h as f32) > want {
        (((h as f32) * want).round() as u32, h)
    } else {
        (w, ((w as f32) / want).round() as u32)
    };
    let cropped = source.crop_imm(w.saturating_sub(cw) / 2, h.saturating_sub(ch) / 2, cw.max(1), ch.max(1));
    cropped.resize_exact(WIDE, TALL, FilterType::Lanczos3).into_rgb8()
}

fn to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(v: f32) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// The 99.9th percentile of a list of luminances.
fn peak(mut l: Vec<f32>) -> f32 {
    l.sort_by(f32::total_cmp);
    l.get((l.len() as f32 * 0.999) as usize).copied().unwrap_or(1.0)
}

/// Today's look (phone.rs:1551-1638): the blur, a fraction of the width
/// (`blur × 0.0002 × width`, none below a sigma of 0.1); the highlight
/// roll-off in linear light and one darkening scale solved so that the
/// 99.9th percentile of relative luminance stays at or under
/// `max(light / 300, 0.01)`, checked against what the encoder made and
/// corrected up to four passes; JPEG at quality 55; and `top`, the average
/// colour of the top eighth.
fn make_look(px: RgbImage, blur: u8, light: u8) -> Result<(Vec<u8>, [u8; 3]), &'static str> {
    let sigma = WIDE as f32 * f32::from(blur) * 0.0002;
    let px = if sigma >= 0.1 { image::imageops::blur(&px, sigma) } else { px };
    let shaped: Vec<[f32; 3]> = px
        .pixels()
        .map(|p| {
            let mut out = [0f32; 3];
            for (c, o) in out.iter_mut().enumerate() {
                let lin = to_linear(p[c]);
                *o = lin / (1.0 + 4.0 * lin);
            }
            out
        })
        .collect();
    let brightest = peak(shaped.iter().map(|c| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).collect());
    let ceiling = (f32::from(light) / 300.0).max(0.01);
    let mut scale = (ceiling / brightest.max(1e-6)).min(1.0);
    let mut bytes = Vec::new();
    let mut buf = px;
    for _ in 0..4 {
        for (pixel, want) in buf.pixels_mut().zip(shaped.iter()) {
            for c in 0..3 {
                pixel[c] = to_srgb(want[c] * scale);
            }
        }
        bytes = encode_jpeg(&buf, LOOK_QUALITY)?;
        let back = decode_jpeg(&bytes, stored_limits())?.into_rgb8();
        let got = peak(
            back.pixels()
                .map(|p| 0.2126 * to_linear(p[0]) + 0.7152 * to_linear(p[1]) + 0.0722 * to_linear(p[2]))
                .collect(),
        );
        if got <= ceiling {
            break;
        }
        scale *= (ceiling / got) * 0.99;
    }
    let mut sum = [0u64; 3];
    let mut counted = 0u64;
    for (_, y, pixel) in buf.enumerate_pixels() {
        if y < TALL / 8 {
            for c in 0..3 {
                sum[c] += u64::from(pixel[c]);
            }
            counted += 1;
        }
    }
    let avg = |c: usize| sum[c].checked_div(counted).unwrap_or(0) as u8;
    Ok((bytes, [avg(0), avg(1), avg(2)]))
}

// ---------------------------------------------------------------- kind 19

/// The plaintext of `own-picture.tdk` (§6.4.14): §6.4.11's layout with
/// `blob`, `epoch`, `parts`, `sha256` and `size` all zero bytes.
pub(crate) fn encode(p: &Stored) -> Result<Vec<u8>, DeviceError> {
    if p.clean.len() > STORED_MAX || p.look.len() > STORED_MAX || p.blur > 100 || p.light > 100 {
        return Err(fmt());
    }
    let mut out = Vec::with_capacity(77 + p.clean.len() + p.look.len());
    out.extend_from_slice(&[0u8; 64]);
    out.extend_from_slice(&(p.clean.len() as u32).to_be_bytes());
    out.extend_from_slice(&p.clean);
    out.push(p.blur);
    out.push(p.light);
    out.extend_from_slice(&(p.look.len() as u32).to_be_bytes());
    out.extend_from_slice(&p.look);
    out.extend_from_slice(&p.top);
    Ok(out)
}

/// `own-picture.tdk`'s plaintext read back (§6.4.14); anything else is
/// `device/record_format` (DEV-STORE-005).
pub(crate) fn decode(bytes: &[u8]) -> Result<Stored, DeviceError> {
    let mut c = Cur(bytes);
    if c.take(64)?.iter().any(|b| *b != 0) {
        return Err(fmt());
    }
    let clean = c.vb32(STORED_MAX)?.to_vec();
    let blur = c.u8()?;
    let light = c.u8()?;
    let look = c.vb32(STORED_MAX)?.to_vec();
    let top = c.arr::<3>()?;
    c.end()?;
    if blur > 100 || light > 100 || look.is_empty() || clean.is_empty() {
        return Err(fmt());
    }
    let id = look_id(&look);
    Ok(Stored { clean: Arc::new(clean), blur, light, look: Arc::new(look), top, id })
}

// ---------------------------------------------------------------- on the sync thread

/// The reply of a picture call: the id of the look now shown (§17.12).
pub(crate) type PictureReply = Sender<Result<Option<String>, DeviceError>>;

/// `set_own_picture`, `clear_own_picture`, `set_look_dials` (§17.12), run
/// one at a time in the order they came, so that each sees the picture and
/// the dials the one before it left.
pub(crate) enum PictureCall {
    SetOwn { bytes: Vec<u8>, reply: PictureReply },
    ClearOwn { reply: PictureReply },
    Dials { blur: u8, light: u8, reply: PictureReply },
}

impl PictureCall {
    pub(crate) fn refuse(self, e: DeviceError) {
        let (PictureCall::SetOwn { reply, .. } | PictureCall::ClearOwn { reply } | PictureCall::Dials { reply, .. }) = self;
        let _ = reply.send(Err(e));
    }
}

/// What the picture thread hands back to the sync thread.
pub(crate) struct PictureDone {
    result: Result<Stored, &'static str>,
}

/// The one picture job running on a `taskdeck-picture` thread.
pub(crate) struct PictureJob {
    reply: PictureReply,
    /// A re-made look after `set_look_dials`: a failure keeps the look shown.
    dials: bool,
    /// The identity the job was started for (its `dev`).
    dev: [u8; 16],
    handle: std::thread::JoinHandle<()>,
}

/// The dials of `device.tdk`'s `look` (§16), the defaults when absent.
fn dials_of(s: &crate::store::DeviceSettings) -> (u8, u8) {
    let get = |k: &str| {
        s.other.get("look").and_then(|l| l.get(k)).and_then(serde_json::Value::as_u64).filter(|n| *n <= 100)
    };
    match (get("blur"), get("light")) {
        (Some(b), Some(l)) => (b as u8, l as u8),
        _ => DEFAULT_DIALS,
    }
}

impl Runtime {
    /// A picture call: queued behind the running one (§17.12).
    pub(crate) fn picture_call(&mut self, c: PictureCall) {
        self.picture_queue.push_back(c);
        self.picture_next();
    }

    /// Starts the queued calls until one needs the picture thread.
    fn picture_next(&mut self) {
        while self.picture_job.is_none() {
            let Some(c) = self.picture_queue.pop_front() else { return };
            match c {
                PictureCall::SetOwn { bytes, reply } => {
                    let Some(s) = self.synced.as_ref() else {
                        self.deferred.push(later(reply, Err(err("device/needs_sync"))));
                        continue;
                    };
                    let (blur, light) = dials_of(s.store.settings());
                    self.spawn_picture(reply, false, move || make_own(&bytes, blur, light));
                }
                PictureCall::ClearOwn { reply } => {
                    let r = match self.synced.as_mut() {
                        None => Err(err("device/needs_sync")),
                        Some(s) => s.store.remove_own_picture().map(|()| {
                            s.own_picture = None;
                            None
                        }),
                    };
                    if r.is_ok() {
                        self.dirty.picture = true;
                    }
                    self.deferred.push(later(reply, r));
                }
                PictureCall::Dials { blur, light, reply } => {
                    let (blur, light) = (blur.min(100), light.min(100));
                    if let Err(e) = self.change_settings(SettingsChange::Look(blur, light)) {
                        self.deferred.push(later(reply, Err(e)));
                        continue;
                    }
                    match self.synced.as_ref().and_then(|s| s.own_picture.as_ref()) {
                        Some(p) if (p.blur, p.light) != (blur, light) => {
                            let clean = p.clean.clone();
                            self.spawn_picture(reply, true, move || remake(clean, blur, light));
                        }
                        shown => {
                            let id = shown.map(|p| p.id.clone());
                            self.deferred.push(later(reply, Ok(id)));
                        }
                    }
                }
            }
        }
    }

    /// Runs `work` on a new `taskdeck-picture` thread (§4.2: on demand); its
    /// result comes back through the sync thread's channel.
    fn spawn_picture(
        &mut self,
        reply: PictureReply,
        dials: bool,
        work: impl FnOnce() -> Result<Stored, &'static str> + Send + 'static,
    ) {
        let (Some(tx), Some(dev)) = (self.sync_sender(), self.synced.as_ref().map(|s| s.dev)) else {
            self.deferred.push(later(reply, Err(err("device/closed"))));
            return;
        };
        let spawned = std::thread::Builder::new().name("taskdeck-picture".into()).spawn(move || {
            let result = guarded(work);
            let _ = tx.send(Msg::Picture(PictureDone { result }));
        });
        match spawned {
            Ok(handle) => self.picture_job = Some(PictureJob { reply, dials, dev, handle }),
            Err(_) => self.deferred.push(later(reply, Err(err(PICTURE_DECODE)))),
        }
    }

    /// The picture thread's result (§14.3 step 5): `own-picture.tdk`
    /// written, the view published with it, then the reply.
    pub(crate) fn picture_done(&mut self, done: PictureDone) {
        let Some(job) = self.picture_job.take() else { return };
        let _ = job.handle.join();
        let shown = |rt: &Runtime| rt.synced.as_ref().and_then(|s| s.own_picture.as_ref()).map(|p| p.id.clone());
        let r = match (done.result, self.synced.as_mut()) {
            (Ok(p), Some(s)) if s.dev == job.dev => match s.store.write_own_picture(&p) {
                Ok(()) => {
                    let id = p.id.clone();
                    s.own_picture = Some(p);
                    self.dirty.picture = true;
                    Ok(Some(id))
                }
                Err(e) => Err(e),
            },
            // The identity changed while the picture was being made.
            (Ok(_), _) => if job.dials { Ok(shown(self)) } else { Err(err("device/needs_sync")) },
            // A re-made look that failed keeps the look shown (§14.2).
            (Err(_), _) if job.dials => Ok(shown(self)),
            (Err(code), _) => Err(err(code)),
        };
        self.deferred.push(later(job.reply, r));
        self.picture_next();
    }

    /// At shutdown (DEV-THREAD-003): the running picture thread joined;
    /// queued calls answered `device/closed`.
    pub(crate) fn picture_stop(&mut self) {
        if let Some(job) = self.picture_job.take() {
            let _ = job.handle.join();
            let _ = job.reply.send(Err(err("device/closed")));
        }
        for c in self.picture_queue.drain(..) {
            c.refuse(err("device/closed"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG of `w` × `h` with a gradient, made with the `image` crate.
    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let px = RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 200]));
        encode_jpeg(&px, 90).expect("encode")
    }

    /// DEV-PIC-005: the size is checked first, then the magic.
    #[test]
    fn dev_pic_005_size_and_magic_before_decoding() {
        assert_eq!(check_upload(&[]).unwrap_err().code, PICTURE_TOO_LARGE);
        assert_eq!(check_upload(&vec![0xff; UPLOAD_MAX + 1]).unwrap_err().code, PICTURE_TOO_LARGE);
        let mut png = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
        png.extend_from_slice(&[0; 32]);
        assert_eq!(check_upload(&png).unwrap_err().code, PICTURE_FORMAT);
        assert_eq!(check_upload(&[0xff, 0xd8]).unwrap_err().code, PICTURE_FORMAT);
        assert!(check_upload(&[0xff, 0xd8, 0xff]).is_ok());
        assert!(check_upload(&jpeg(16, 16)).is_ok());
    }

    /// DEV-PIC-005: a PNG behind a JPEG magic, and a truncated JPEG, are
    /// `device/picture_decode`: only `ImageFormat::Jpeg` decodes.
    #[test]
    fn dev_pic_005_png_and_truncated_jpeg_refused() {
        let mut png = Vec::new();
        let px = RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3]));
        image::ImageEncoder::write_image(
            image::codecs::png::PngEncoder::new(&mut png),
            px.as_raw(),
            8,
            8,
            image::ExtendedColorType::Rgb8,
        )
        .expect("png");
        assert_eq!(make_own(&png, 11, 39).unwrap_err(), PICTURE_DECODE);
        let mut fake = vec![0xff, 0xd8, 0xff];
        fake.extend_from_slice(&png);
        assert_eq!(make_own(&fake, 11, 39).unwrap_err(), PICTURE_DECODE);
        // Cut before its scan (`FF DA`): no picture data at all. (One cut
        // inside the scan decodes, the rest filled in: fit.md p1-4.)
        let j = jpeg(64, 64);
        let sos = j.windows(2).position(|w| w == [0xff, 0xda]).expect("a scan");
        for cut in [3, 20, sos] {
            assert_eq!(make_own(&j[..cut], 11, 39).unwrap_err(), PICTURE_DECODE, "cut at {cut}");
        }
    }

    /// §14.3 step 2: a panic inside the decoding step is caught and is
    /// `device/picture_decode`.
    #[test]
    fn a_decoder_panic_is_caught() {
        let r: Result<(), _> = guarded(|| panic!("a decoder fault"));
        assert_eq!(r.unwrap_err(), PICTURE_DECODE);
    }

    /// §14.2 steps 6 to 8: the clean copy and the look are 720 × 1560
    /// JPEGs, the look at quality 55 (smaller than the clean copy at 90),
    /// its id the hex of SHA-256's first 8 bytes; the same dials make the
    /// same look again from the clean copy, other dials another.
    #[test]
    fn the_look_dimensions_quality_and_id() {
        let p = make_own(&jpeg(1000, 800), 11, 39).expect("made");
        for b in [&p.clean, &p.look] {
            assert!(b.starts_with(&[0xff, 0xd8, 0xff]));
            let d = decode_jpeg(b, stored_limits()).expect("decodes");
            assert_eq!((d.width(), d.height()), (WIDE, TALL));
        }
        assert!(p.look.len() < p.clean.len(), "quality 55 below 90");
        assert_eq!(p.id.len(), 16);
        assert_eq!(p.id, look_id(&p.look));
        let again = remake(p.clean.clone(), 11, 39).expect("again");
        assert_eq!(again.id, p.id);
        let other = remake(p.clean.clone(), 0, 100).expect("other");
        assert_ne!(other.id, p.id);
        assert_eq!((other.blur, other.light), (0, 100));
    }

    /// §6.4.14: the record round-trips; a non-zero reference or a dial
    /// above 100 is `device/record_format`.
    #[test]
    fn own_picture_record_round_trip() {
        let p = make_own(&jpeg(100, 100), 20, 30).expect("made");
        let b = encode(&p).expect("encode");
        assert_eq!(b.len(), 77 + p.clean.len() + p.look.len());
        assert_eq!(decode(&b).expect("decode"), p);
        let mut bad = b.clone();
        bad[3] = 1;
        assert!(decode(&bad).is_err());
        let mut bad = b.clone();
        bad[68 + p.clean.len()] = 101;
        assert!(decode(&bad).is_err());
        assert!(decode(&b[..b.len() - 1]).is_err());
    }
}

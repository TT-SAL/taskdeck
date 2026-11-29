//! The phone's own picture and the look (device.md §14.3, §17.12,
//! DEV-PIC-005; milestone M2): a devicectl started with `--platform
//! android:34` pairs with a desk, sets a picture of its own, shows its look
//! in `picture` and the snapshot, keeps it across a restart, re-makes it
//! with other dials and clears it; the relay never sees it.

use crate::first_sync::{converged, restart, settle, settle_both, start, synced};
use crate::harness::{Ctl, CtlOptions, Source, Standby};
use crate::operations::pair;
use serde_json::{Value, json};

/// A JPEG of 1200 × 900 with a gradient, made with the `image` crate.
fn a_jpeg() -> Vec<u8> {
    let px = image::RgbImage::from_fn(1200, 900, |x, y| image::Rgb([(x / 5) as u8, (y / 4) as u8, 180]));
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
        .encode(px.as_raw(), 1200, 900, image::ExtendedColorType::Rgb8)
        .expect("a JPEG");
    out
}

/// The look's id as `picture` shows it, `None` when no picture is shown.
fn shown(dev: &mut Ctl) -> Option<String> {
    let p = dev.call_ok("picture", json!({}));
    p["picture"]["id"].as_str().map(str::to_string)
}

/// The snapshot's `look` and `dials` (§17.5).
fn snapshot_look(dev: &mut Ctl) -> (Value, Value) {
    let s = dev.call_ok("snapshot", json!({"from": "2026-11-29", "days": 1}));
    (s["snapshot"]["look"].clone(), s["snapshot"]["dials"].clone())
}

/// The relay's blobs: their count, and how many are of purpose 4 (the
/// shared picture's).
fn blobs(standby: &Standby) -> (u64, u64) {
    let n = |sql: &str| standby.query(None, sql).remove(0)["n"].as_u64().unwrap_or(0);
    (n("SELECT count(*) AS n FROM blobs"), n("SELECT count(*) AS n FROM blobs WHERE purpose = 4"))
}

#[test]
fn own_picture_on_the_phone() {
    let standby = Standby::start();
    let dir = tempfile::tempdir().unwrap();
    let mut desk = start(dir.path(), "desk");
    desk.create(standby.url(), standby.create_secret(), Source::Empty, "desk");
    let sheet = desk.sheet();
    desk.confirm_sheet(&sheet.sheet);
    desk.finish_create();
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    let mut opts = CtlOptions::in_dir(dir.path(), "phone");
    opts.platform = "android:34".into();
    let mut phone = Ctl::start(opts);
    // Before pairing: local-only, so the call is refused before its bytes are read.
    let file = dir.path().join("own.jpg");
    std::fs::write(&file, a_jpeg()).unwrap();
    let path = file.to_str().unwrap().to_string();
    assert_eq!(phone.call_err("set_own_picture", json!({"file": path})), "device/needs_sync");
    phone.call_ok("set_foreground", json!({"visible": true}));
    pair(&mut desk, &mut phone, "phone");
    settle_both(&mut desk, &mut phone, 30_000, "the phone joined", |a, _, b, _| converged(a, b));
    let before = blobs(&standby);
    assert_eq!(shown(&mut phone), None);

    // A PNG is refused by its first bytes; then the JPEG.
    let png = dir.path().join("own.png");
    std::fs::write(&png, [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0]).unwrap();
    assert_eq!(phone.call_err("set_own_picture", json!({"file": png.to_str().unwrap()})), "device/picture_format");
    let r = phone.call_ok("set_own_picture", json!({"file": path}));
    let id = r["look"].as_str().expect("the look's id").to_string();
    assert_eq!(id.len(), 16, "{r}");
    let p = phone.call_ok("picture", json!({}));
    assert_eq!(p["picture"]["id"], json!(id), "{p}");
    assert_eq!(p["picture"]["aspect_milli"], json!(462));
    assert!(p["picture"]["bytes"].as_u64().unwrap_or(0) > 1_000, "{p}");
    let (look, dials) = snapshot_look(&mut phone);
    assert_eq!(look["id"], json!(id), "the snapshot's look: {look}");
    assert_eq!(dials, json!({"blur": 11, "light": 39}));
    assert_eq!(phone.status()["picture"], json!("ready"));

    // Kept across a restart.
    let wall = phone.clock_advance(0);
    assert_eq!(phone.shutdown(), 0);
    restart(&mut phone, wall);
    assert_eq!(shown(&mut phone), Some(id.clone()), "after the restart");

    // Other dials: a new look, stored and shown.
    let r = phone.call_ok("set_look_dials", json!({"blur": 0, "light": 80}));
    let id2 = r["look"].as_str().expect("the new look's id").to_string();
    assert_ne!(id2, id);
    assert_eq!(shown(&mut phone), Some(id2.clone()));
    let (look, dials) = snapshot_look(&mut phone);
    assert_eq!(look["id"], json!(id2));
    assert_eq!(dials, json!({"blur": 0, "light": 80}));

    // Cleared: none, and none after a restart.
    let r = phone.call_ok("clear_own_picture", json!({}));
    assert_eq!(r["look"], Value::Null, "{r}");
    assert_eq!(shown(&mut phone), None);
    assert!(snapshot_look(&mut phone).0.is_null());
    let wall = phone.clock_advance(0);
    assert_eq!(phone.shutdown(), 0);
    restart(&mut phone, wall);
    assert_eq!(shown(&mut phone), None);
    // The dials stay.
    assert_eq!(snapshot_look(&mut phone).1, json!({"blur": 0, "light": 80}));

    // DEV-PIC-005: never uploaded, never on the board.
    assert_eq!(blobs(&standby), before, "the relay saw no blob upload");
    assert_eq!(before.1, 0);
    assert_eq!(shown(&mut desk), None);
    assert!(snapshot_look(&mut desk).0.is_null());
    assert_eq!(phone.shutdown(), 0);
    assert_eq!(desk.shutdown(), 0);
}

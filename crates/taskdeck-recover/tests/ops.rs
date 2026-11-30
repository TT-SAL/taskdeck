//! The offline halves of the recovery signer's operations (device.md §15.8
//! steps 4 to 9), as round trips: each frame the tool seals is classified by
//! `seal`'s receipt checks from the membership the restore verified, as
//! every device of the board classifies it, so its signatures, AEAD data and
//! wraps carry the contexts every receiver rebuilds (SEAL-CTX-001); each wrap
//! is made by `seal`'s `wrap_root` (SEAL-WRAP-001) and opens with the
//! recipient's key, with the `info` and `aad` the recipient rebuilds, to the
//! root its commitment names (SEAL-WRAP-002).

mod common;

use common::{Fx, busy};
use taskdeck_backup::restore::{Restore, Restored};
use taskdeck_recover::ops::{self, NOT_CURRENT, REINSTATE};
use taskdeck_seal::{
    Class, CtlItem, DeviceStatus, Fence, OsEntropy, Recipient, RecoverySeed, frame_header,
    unwrap_root,
};

fn restored(fx: &Fx, start: u64) -> Restored {
    let v = fx.read(&fx.nightly(0, start)).expect("verifies");
    let k = fx.seq();
    let segs = if start < k {
        vec![fx.read(&fx.segment(0, start, k)).expect("verifies")]
    } else {
        vec![]
    };
    Restore::new(v, segs)
        .expect("chains")
        .replay(&fx.typed_keys())
        .expect("replays")
}

/// Steps 4 and 5: the `Fence` entry by the recovery identity, under the
/// current epoch's root (checked against its commitment, SEAL-KEY-011,
/// SEAL-KEY-012), is accepted by the board's receipt checks; a sheet that is
/// not the board's current recovery key seals nothing.
#[test]
fn the_fence_entry_is_accepted_by_the_board() {
    let mut fx = busy();
    let r = restored(&fx, 5);
    assert_eq!(r.head, fx.head());
    let keys = fx.typed_keys();
    let ctr = ops::next_recovery_ctr(&r);
    assert_eq!(
        ctr, 2,
        "the genesis was the recovery identity's first frame"
    );
    let f = ops::fence_frame(
        &r,
        &keys,
        "relay-new.example.com",
        [9; 5],
        2,
        ctr,
        fx.now,
        r.head,
        &mut OsEntropy,
    )
    .expect("sealed");
    let h = frame_header(&f).expect("a frame");
    assert_eq!((h.dev, h.ctr, h.board), (fx.rdev(), ctr, fx.board));
    let receipt = fx.classify(&f, None);
    assert!(matches!(receipt.class, Class::Accept), "{:?}", receipt.code);
    let items = receipt
        .opened
        .as_ref()
        .and_then(|o| o.items.clone())
        .expect("items");
    assert_eq!(
        items,
        vec![CtlItem::Fence(Fence {
            host: "relay-new.example.com".into(),
            door: [9; 5],
            home_gen: 2
        })]
    );
    fx.commit(f, receipt, None);
    // Another sheet.
    let other = RecoverySeed::generate(&mut OsEntropy).expect("seed").keys();
    let e = ops::fence_frame(
        &r,
        &other,
        "relay-new.example.com",
        [9; 5],
        2,
        ctr,
        fx.now,
        r.head,
        &mut OsEntropy,
    );
    assert_eq!(e.err().map(|e| e.code), Some(NOT_CURRENT));
}

/// Steps 6, 7 and 9 (DEV-BKP-014, DEV-BKP-015): the revoked laptop is
/// offered, a current device is not; the missed roots from `first_epoch` to
/// `E` are wrapped to the laptop's key, each opening to the root of its
/// commitment, whether the restore holds the root or unwraps it from the
/// verified history; the reinstating entry is accepted, makes the laptop
/// current and rotates to `E + 1` with a wrap the laptop opens.
#[test]
fn reinstating_a_revoked_device_round_trips_dev_bkp_014_dev_bkp_015() {
    let mut fx = busy();
    let laptop = 2;
    let mut r = restored(&fx, fx.seq());
    let keys = fx.typed_keys();
    let dev = fx.dev(laptop);
    assert_eq!(
        ops::reinstate_offer(&r, fx.dev(1)).err().map(|e| e.code),
        Some(REINSTATE),
        "a current device"
    );
    let offer = ops::reinstate_offer(&r, dev).expect("offered");
    assert_eq!(offer.epoch, fx.m.epoch());
    assert_eq!(
        offer.first_epoch,
        fx.m.epoch(),
        "revoked by the last rotation"
    );
    let check = |wraps: &[[u8; 96]]| {
        assert_eq!(wraps.len() as u32, offer.epoch - offer.first_epoch + 1);
        for (i, w) in wraps.iter().enumerate() {
            let e = offer.first_epoch + i as u32;
            let c = fx.roots[&e].commitment(&fx.board, e);
            let root = unwrap_root(w, &fx.board, e, &c, &Recipient::Device(&fx.devs[laptop]))
                .expect("opens");
            assert_eq!(*root.to_bytes(), *fx.roots[&e].to_bytes());
        }
    };
    check(&ops::missed_wraps(&r, &keys, &offer, &mut OsEntropy).expect("wraps"));
    // Without the root in the restore: unwrapped from the history's rotation.
    r.roots.remove(&offer.epoch);
    check(&ops::missed_wraps(&r, &keys, &offer, &mut OsEntropy).expect("wraps from the history"));
    let r = restored(&fx, fx.seq());
    let ctr = ops::next_recovery_ctr(&r);
    let (f, root) =
        ops::reinstating_frame(&r, &keys, &offer, ctr, fx.now, &mut OsEntropy).expect("sealed");
    let receipt = fx.classify(&f, None);
    assert!(matches!(receipt.class, Class::Accept), "{:?}", receipt.code);
    let m = &receipt.membership;
    assert_eq!(m.epoch(), offer.epoch + 1);
    let d = m
        .devices()
        .iter()
        .find(|d| d.dev == dev)
        .expect("the laptop");
    assert!(matches!(d.status, DeviceStatus::Current));
    let items = receipt
        .opened
        .as_ref()
        .and_then(|o| o.items.clone())
        .expect("items");
    let CtlItem::EpochRotated(er) = &items[1] else {
        panic!("a rotation")
    };
    let w = er
        .wraps
        .iter()
        .find(|w| w[..16] == dev.0)
        .expect("a wrap to the laptop");
    let opened = unwrap_root(
        w,
        &fx.board,
        er.epoch,
        &er.commit,
        &Recipient::Device(&fx.devs[laptop]),
    )
    .expect("opens");
    assert_eq!(*opened.to_bytes(), *root.to_bytes());
    fx.commit(f, receipt, Some((offer.epoch + 1, root)));
    // The laptop writes again, under the new epoch.
    fx.cmd(laptop, r#"{"op":"add","name":"back again"}"#);
    // Now current: no longer offered.
    let r = restored(&fx, fx.seq());
    assert_eq!(
        ops::reinstate_offer(&r, dev).err().map(|e| e.code),
        Some(REINSTATE)
    );
}

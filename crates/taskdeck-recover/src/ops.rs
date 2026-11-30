//! The offline halves of the recovery signer's operations (device.md §15.8):
//! the frames and wraps the online steps send, built from a verified,
//! replayed backup (`taskdeck_backup::restore::Restored`) and the sheet's
//! recovery keys, every root checked against its commitment before it is
//! used or wrapped.
//!
//! - step 4 and 5: the `Fence` entry naming the new board's relay;
//! - step 6: whether a device may be offered for reinstatement;
//! - step 7: the missed roots, wrapped to the device being reinstated;
//! - step 9: the reinstating entry (`DeviceReinstated`, then the rotation).
//!
//! The online steps around them (reading the log, `fence`, `reinstate`,
//! `append`, `revoke`, the re-seal on `gap`) are the device's
//! `recovery_online::RecoveryLink` and its caller's.

use taskdeck_backup::restore::{ControlEntry, Restored};
use taskdeck_seal::{
    BoardId, CtlItem, DevId, DeviceStatus, Entropy, EpochRoot, EpochRotated, Fence, Head, KeyKind,
    Kind, Plain, Recipient, RecoveryKeys, Signer, ctl_payload, derive_epoch_key, new_entry_id,
    seal_frame, unwrap_root, wrap_root,
};

use crate::ToolError;

/// `device/recovery_reinstate` (device.md §15.8 steps 6 and 7).
pub const REINSTATE: &str = "device/recovery_reinstate";
/// The sheet's key is not the board's current recovery key.
pub const NOT_CURRENT: &str = "recovery/not_current_recovery";
/// No root for the epoch an entry is sealed under.
pub const NO_ROOT: &str = "seal/missing_root";

/// A device may hold at most 16 current devices (seal.md §23).
const DEVICES_MAX: usize = 16;
/// A reinstatement sends at most 256 wraps (device.md §15.8 step 6).
const WRAPS_MAX: u32 = 256;

/// Equality of two commitments without an early exit.
fn eq32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn recovery_signer<'a>(r: &Restored, keys: &'a RecoveryKeys) -> Result<Signer<'a>, ToolError> {
    let p = keys.public();
    let cur = r.membership.current_recovery();
    if cur.dev != p.dev(&r.board_id) || cur.sign_pk != p.sign_pk || cur.hpke_pk != p.hpke_pk {
        return Err(ToolError::new(
            NOT_CURRENT,
            "the sheet's key is not the board's current recovery key",
        ));
    }
    Ok(Signer::Recovery(keys, r.board_id))
}

/// The root of epoch `e` from the restore, checked against `c_e` as the
/// control entries record it (SEAL-KEY-011, SEAL-KEY-013).
fn root_of(r: &Restored, e: u32) -> Result<EpochRoot, ToolError> {
    let root = r
        .roots
        .get(&e)
        .ok_or_else(|| ToolError::new(NO_ROOT, format!("no root of epoch {e}")))?;
    let c = r
        .commitments
        .get(&e)
        .ok_or_else(|| ToolError::new(NO_ROOT, format!("no commitment of epoch {e}")))?;
    if !eq32(&root.commitment(&r.board_id, e), c) {
        return Err(ToolError::new(
            "seal/commitment",
            format!("the root of epoch {e} does not match its commitment"),
        ));
    }
    Ok(EpochRoot::from_bytes(*root.to_bytes()))
}

/// The next counter of the recovery identity (device.md §15.8 steps 4 and
/// 9): one above the highest it saw, and above the membership's record.
pub fn next_recovery_ctr(r: &Restored) -> u64 {
    r.recovery_ctr.max(r.membership.current_recovery().last_ctr) + 1
}

/// One `ctl` frame by the recovery identity under the current epoch `E`,
/// with `K_entry,E` (SEAL-KEY-012), based on `based_on`.
fn seal_ctl(
    r: &Restored,
    keys: &RecoveryKeys,
    items: &[CtlItem],
    ctr: u64,
    at_ms: i64,
    based_on: Head,
    rng: &mut dyn Entropy,
) -> Result<Vec<u8>, ToolError> {
    let signer = recovery_signer(r, keys)?;
    let e = r.membership.epoch();
    let root = root_of(r, e)?;
    let key = derive_epoch_key(&root, &r.board_id, e, KeyKind::Entry);
    let se = |x: taskdeck_seal::SealError| ToolError::new(x.code(), "sealing the entry");
    let entry_id = new_entry_id(rng).map_err(se)?;
    let payload = ctl_payload(items, &signer, &r.board_id, ctr, &entry_id, at_ms).map_err(se)?;
    let plain = Plain {
        entry_id,
        kind: Kind::Ctl,
        at_ms,
        based_on,
        payload,
    };
    seal_frame(&signer, &r.board_id, ctr, e, &key, &plain, rng).map_err(se)
}

/// Steps 4 and 5: the `ctl` entry with one `Fence { host, door, home_gen }`
/// naming the new board's relay, authored by the recovery identity, under
/// the current epoch and its root (checked against its commitment), based
/// on `based_on` (the old board's head as read), with counter `ctr`
/// (`next_recovery_ctr`, or `last_ctr + 1` from a `409` answer).
#[allow(clippy::too_many_arguments)]
pub fn fence_frame(
    r: &Restored,
    keys: &RecoveryKeys,
    host: &str,
    door: [u8; 5],
    home_gen: u32,
    ctr: u64,
    at_ms: i64,
    based_on: Head,
    rng: &mut dyn Entropy,
) -> Result<Vec<u8>, ToolError> {
    let item = CtlItem::Fence(Fence {
        host: host.to_string(),
        door,
        home_gen,
    });
    seal_ctl(r, keys, &[item], ctr, at_ms, based_on, rng)
}

/// What step 6 offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReinstateOffer {
    pub dev: DevId,
    /// The `epoch` of the `EpochRotated` item of the revoking entry.
    pub first_epoch: u32,
    /// `E = M_h.epoch`.
    pub epoch: u32,
}

fn control_at(r: &Restored, seq: u64) -> Option<&ControlEntry> {
    r.control.iter().find(|c| c.seq == seq)
}

/// Step 6 (DEV-BKP-014): `dev` may be offered only when `M_h` records it as
/// revoked by a device (not a recovery identity), its revoking entry is at
/// or above `M_h`'s purge seq, `M_h` has fewer than 16 current devices, and
/// `n = E − first_epoch + 1` is at most 256; otherwise
/// `device/recovery_reinstate`, and nothing is sent.
pub fn reinstate_offer(r: &Restored, dev: DevId) -> Result<ReinstateOffer, ToolError> {
    let no = |why: &str| ToolError::new(REINSTATE, why.to_string());
    let m = &r.membership;
    let d = m
        .devices()
        .iter()
        .find(|d| d.dev == dev)
        .ok_or_else(|| no("no such device"))?;
    if !matches!(d.status, DeviceStatus::Revoked) {
        return Err(no("the device is not revoked"));
    }
    if !m.devices().iter().any(|x| x.dev == d.status_by) {
        return Err(no("a recovery identity revoked it: it pairs again"));
    }
    if d.status_seq < r.purge_seq {
        return Err(no("its revocation is below the purge"));
    }
    if m.devices()
        .iter()
        .filter(|x| matches!(x.status, DeviceStatus::Current))
        .count()
        >= DEVICES_MAX
    {
        return Err(no("the board has 16 current devices"));
    }
    let entry = control_at(r, d.status_seq)
        .ok_or_else(|| no("the revoking entry is not in the verified history"))?;
    let first_epoch = entry
        .items
        .iter()
        .find_map(|i| match i {
            CtlItem::EpochRotated(er) => Some(er.epoch),
            _ => None,
        })
        .ok_or_else(|| no("the revoking entry has no rotation"))?;
    let epoch = m.epoch();
    if first_epoch > epoch || epoch - first_epoch + 1 > WRAPS_MAX {
        return Err(no("more than 256 epochs to wrap"));
    }
    Ok(ReinstateOffer {
        dev,
        first_epoch,
        epoch,
    })
}

/// The root of epoch `e` for step 7: the restore's, or else the wrap to
/// `dev_R` in the `EpochRotated { e }` item of the verified control entries
/// unwrapped with the recovery key (seal.md §7, SEAL-WRAP-002), checked
/// against `c_e`.
fn missed_root(r: &Restored, keys: &RecoveryKeys, e: u32) -> Result<EpochRoot, ToolError> {
    if r.roots.contains_key(&e) {
        return root_of(r, e);
    }
    let board: BoardId = r.board_id;
    let rdev = keys.public().dev(&board);
    let er: &EpochRotated = r
        .control
        .iter()
        .flat_map(|c| c.items.iter())
        .find_map(|i| match i {
            CtlItem::EpochRotated(er) if er.epoch == e => Some(er),
            _ => None,
        })
        .ok_or_else(|| ToolError::new(REINSTATE, format!("no rotation to epoch {e} is known")))?;
    let w = er.wraps.iter().find(|w| w[..16] == rdev.0).ok_or_else(|| {
        ToolError::new(
            REINSTATE,
            format!("the rotation to epoch {e} is wrapped only to an earlier recovery key"),
        )
    })?;
    let c = r
        .commitments
        .get(&e)
        .ok_or_else(|| ToolError::new(NO_ROOT, format!("no commitment of epoch {e}")))?;
    unwrap_root(w, &board, e, c, &Recipient::Recovery(keys, board))
        .map_err(|x| ToolError::new(x.code(), format!("the wrap of epoch {e} does not open")))
}

/// Step 7 (DEV-BKP-015): for each epoch from `first_epoch` to `E`, in order,
/// `R_e` checked against `c_e`, wrapped to `dev` with its `hpke_pk` in `M_h`
/// (SEAL-WRAP-001). The `n` wraps, in epoch order.
pub fn missed_wraps(
    r: &Restored,
    keys: &RecoveryKeys,
    offer: &ReinstateOffer,
    rng: &mut dyn Entropy,
) -> Result<Vec<[u8; 96]>, ToolError> {
    let d = r
        .membership
        .devices()
        .iter()
        .find(|d| d.dev == offer.dev)
        .ok_or_else(|| ToolError::new(REINSTATE, "no such device"))?;
    let mut wraps = Vec::with_capacity((offer.epoch - offer.first_epoch + 1) as usize);
    for e in offer.first_epoch..=offer.epoch {
        let root = missed_root(r, keys, e)?;
        let c = r
            .commitments
            .get(&e)
            .ok_or_else(|| ToolError::new(NO_ROOT, format!("no commitment of epoch {e}")))?;
        if !eq32(&root.commitment(&r.board_id, e), c) {
            return Err(ToolError::new("seal/commitment", format!("epoch {e}")));
        }
        let w = wrap_root(&root, &r.board_id, e, c, d.dev, &d.hpke_pk, rng)
            .map_err(|x| ToolError::new(x.code(), "wrapping a root"))?;
        wraps.push(w);
    }
    Ok(wraps)
}

/// Step 9: the reinstating entry, sealed under `E` with `K_entry,E` by the
/// recovery identity, based on the head `h` of the restore: the items
/// `DeviceReinstated { dev }`, then `EpochRotated { E + 1, c_{E+1}, wraps }`
/// with a wrap of a new root `R_{E+1}` (SEAL-GEN-005) to every device
/// current after the reinstatement (`dev` included) and to the current
/// recovery key, ascending by recipient id. Returns the frame and the new
/// root, which the caller keeps until the entry is accepted or refused.
pub fn reinstating_frame(
    r: &Restored,
    keys: &RecoveryKeys,
    offer: &ReinstateOffer,
    ctr: u64,
    at_ms: i64,
    rng: &mut dyn Entropy,
) -> Result<(Vec<u8>, EpochRoot), ToolError> {
    let e = r.membership.epoch() + 1;
    let root = EpochRoot::generate(rng).map_err(|x| ToolError::new(x.code(), "drawing a root"))?;
    let commit = root.commitment(&r.board_id, e);
    let mut recipients: Vec<(DevId, [u8; 32])> = r
        .membership
        .devices()
        .iter()
        .filter(|d| matches!(d.status, DeviceStatus::Current) || d.dev == offer.dev)
        .map(|d| (d.dev, d.hpke_pk))
        .collect();
    let cur = r.membership.current_recovery();
    recipients.push((cur.dev, cur.hpke_pk));
    recipients.sort();
    let mut wraps = Vec::with_capacity(recipients.len());
    for (id, pk) in &recipients {
        wraps.push(
            wrap_root(&root, &r.board_id, e, &commit, *id, pk, rng)
                .map_err(|x| ToolError::new(x.code(), "wrapping"))?,
        );
    }
    let items = [
        CtlItem::DeviceReinstated(offer.dev),
        CtlItem::EpochRotated(EpochRotated {
            epoch: e,
            commit,
            wraps,
            purge_before: None,
        }),
    ];
    let frame = seal_ctl(r, keys, &items, ctr, at_ms, r.head, rng)?;
    Ok((frame, root))
}

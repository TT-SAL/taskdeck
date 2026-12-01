//! The online steps of the recovery tool (device.md §15.8), over
//! `taskdeck_device::recovery_online::RecoveryLink`: the relay host, board
//! id and door from the sheet's relay address only (DEV-BKP-011), every
//! admin request signed by the recovery identity.
//!
//! - the top-up of a verified backup to the relay head (steps 1 to 3): the
//!   chain recomputed for every entry read (DEV-BKP-012), a `truncated`
//!   page stopping with `device/recovery_truncated` (DEV-BKP-013);
//! - fencing the old board once the new one exists (steps 4 and 5, one
//!   re-seal on `gap` or `conflict`);
//! - reinstating a revoked device (steps 6 to 11, DEV-BKP-014 to 016).
//!
//! The offline halves (the sealed entries, the wraps) are `crate::ops`.

use taskdeck_backup::restore::{Restore, Restored};
use taskdeck_device::DeviceError;
use taskdeck_device::recovery_online::{AppendAnswer, FenceAnswer, RecoveryLink};
use taskdeck_seal::{Chain, DevId, Head, OsEntropy, RecoveryKeys, chain_step};

use crate::{ToolError, hex, ops};

/// One page of the relay's log as the steps read it (relay.md §10.5).
pub struct PageView {
    pub head: Head,
    pub relay_now: i64,
    pub floor: u64,
    pub truncated: bool,
    /// `(seq, frame)`, ascending.
    pub entries: Vec<(u64, Vec<u8>)>,
}

/// What the steps send: `RecoveryLink`'s calls (device.md §15.8, §25).
pub trait Relay {
    /// `epoch_cap`: the highest read epoch the tool signs a mint for, and `accept_read_epoch`:
    /// the one value above it that the user accepted (device.md §15.8 step 1).
    fn read_token(&mut self, backup_token: Option<&str>, epoch_cap: u32, accept_read_epoch: Option<u32>) -> Result<(), DeviceError>;
    fn read_after(&mut self, after: u64) -> Result<PageView, DeviceError>;
    fn fence(&mut self, frame: Vec<u8>, host: &str, door: [u8; 5], home_gen: u32) -> Result<FenceAnswer, DeviceError>;
    fn reinstate(&mut self, dev: [u8; 16], first_epoch: u32, wraps: Vec<[u8; 96]>) -> Result<(), DeviceError>;
    fn append(&mut self, frame: Vec<u8>) -> Result<AppendAnswer, DeviceError>;
    fn revoke(&mut self, dev: [u8; 16]) -> Result<(), DeviceError>;
}

impl Relay for RecoveryLink<'_> {
    fn read_token(&mut self, backup_token: Option<&str>, epoch_cap: u32, accept_read_epoch: Option<u32>) -> Result<(), DeviceError> {
        RecoveryLink::read_token(self, backup_token, epoch_cap, accept_read_epoch)
    }
    fn read_after(&mut self, after: u64) -> Result<PageView, DeviceError> {
        let p = RecoveryLink::read_after(self, after)?;
        Ok(PageView {
            head: Head { seq: p.head.seq, chain: Chain(p.head.chain) },
            relay_now: p.relay_now,
            floor: p.floor,
            truncated: p.truncated,
            entries: p.entries.into_iter().map(|e| (e.seq, e.frame)).collect(),
        })
    }
    fn fence(&mut self, frame: Vec<u8>, host: &str, door: [u8; 5], home_gen: u32) -> Result<FenceAnswer, DeviceError> {
        RecoveryLink::fence(self, frame, host, door, home_gen)
    }
    fn reinstate(&mut self, dev: [u8; 16], first_epoch: u32, wraps: Vec<[u8; 96]>) -> Result<(), DeviceError> {
        RecoveryLink::reinstate(self, dev, first_epoch, wraps)
    }
    fn append(&mut self, frame: Vec<u8>) -> Result<AppendAnswer, DeviceError> {
        RecoveryLink::append(self, frame)
    }
    fn revoke(&mut self, dev: [u8; 16]) -> Result<(), DeviceError> {
        RecoveryLink::revoke(self, dev)
    }
}

/// §15.8 step 2: a page after the backup's head is `truncated`.
pub const TRUNCATED: &str = "device/recovery_truncated";
/// §15.8 step 2: the chain breaks, or the head chain differs.
pub const CHAIN: &str = "device/recovery_chain";

/// What the relay's pages gave after a head: the frames in seq order, the
/// relay head they reach, and the relay's clock of the last page.
pub struct ReadToHead {
    pub frames: Vec<(u64, Vec<u8>)>,
    pub head: Head,
    pub relay_now: i64,
}

fn dev_err(e: DeviceError) -> ToolError {
    let mut m = String::from("the relay's answer");
    if let Some(s) = e.status {
        m = format!("HTTP {s}");
    }
    if let Some(x) = e.message {
        m = format!("{m}: {x}");
    }
    ToolError::new(e.code, m)
}

fn restore_err(e: taskdeck_backup::restore::RestoreError) -> ToolError {
    ToolError::new(e.code, e.to_string())
}

/// Step 2: the pages after `from` to the relay head, with the read token
/// the link holds. The chain from `from` is recomputed for every entry; an
/// entry that is not the next seq, or a head chain that differs from the
/// recomputed one, is `device/recovery_chain` (DEV-BKP-012); a page with
/// `truncated` set is `device/recovery_truncated`, naming its `floor`
/// (DEV-BKP-013). Nothing is handed on before the whole read checks out.
pub fn read_to_head(link: &mut dyn Relay, from: Head) -> Result<ReadToHead, ToolError> {
    let mut frames = Vec::new();
    let mut cur = from;
    loop {
        let page = link.read_after(cur.seq).map_err(dev_err)?;
        if page.truncated {
            return Err(ToolError::new(
                TRUNCATED,
                format!(
                    "entries after seq {} were removed (the relay's floor is {}): restore the backup as it is, or pick a newer backup",
                    from.seq, page.floor
                ),
            ));
        }
        let had = page.entries.len();
        for (seq, frame) in page.entries {
            if seq != cur.seq + 1 {
                return Err(ToolError::new(CHAIN, format!("seq {seq} follows {}", cur.seq)));
            }
            let chain = chain_step(&cur.chain, seq, &frame);
            cur = Head { seq, chain };
            frames.push((seq, frame));
        }
        let head = page.head;
        if cur.seq == head.seq {
            if cur.chain != head.chain {
                return Err(ToolError::new(CHAIN, format!("the relay's chain at seq {} differs", head.seq)));
            }
            return Ok(ReadToHead { frames, head, relay_now: page.relay_now });
        }
        if cur.seq > head.seq || had == 0 {
            return Err(ToolError::new(CHAIN, format!("the relay's head {} and the entries read to {} disagree", head.seq, cur.seq)));
        }
    }
}

/// Steps 1 and 2 on a restore: the read token (the backup's or minted for
/// `dev_R`), then the frames after the restore's head pushed into it (the
/// replay of step 3 is the caller's). Returns the relay's clock.
///
/// `accept_read_epoch` is `--accept-read-epoch`: a read epoch above the restore's that the user
/// read in an earlier refusal and accepts (device.md §15.8 step 1).
pub fn top_up(link: &mut dyn Relay, restore: &mut Restore, accept_read_epoch: Option<u32>) -> Result<i64, ToolError> {
    // The restore's own epoch: nothing of the log is read yet.
    link.read_token(restore.read_token(), restore.membership_epoch(), accept_read_epoch).map_err(dev_err)?;
    read_more(link, restore)
}

/// Step 2 again (steps 5, 10 and 11): the frames after the restore's
/// head, with the token the link holds.
pub fn read_more(link: &mut dyn Relay, restore: &mut Restore) -> Result<i64, ToolError> {
    let r = read_to_head(link, restore.head())?;
    let reached = restore.push_frames(r.frames).map_err(restore_err)?;
    if reached != r.head {
        return Err(ToolError::new(CHAIN, "the frames do not reach the relay head"));
    }
    Ok(r.relay_now)
}

/// What a fencing did.
pub struct Fenced {
    pub seq: u64,
    pub home_gen: u32,
    /// The move code of the Fence (`taskdeck_seal::move_code`, engine.md
    /// §28.3, §28.7): the old board's devices follow the Fence only with it.
    pub move_code: String,
}

/// Steps 4 and 5: once the backup is topped up to the old board's head
/// (`restore`, the link with its read token), the `Fence` entry naming the
/// new board's relay (`host`, `door`), with `home_gen` one above the
/// membership's, `ctr` one above the recovery identity's highest and
/// `based_on` the head, sent with `fence`; on `409 relay/gap` or
/// `relay/conflict` the log is read again and the entry re-sealed once with
/// `ctr = last_ctr + 1`. A second refusal is the relay's code.
pub fn fence(
    link: &mut dyn Relay,
    restore: &mut Restore,
    keys: &RecoveryKeys,
    host: &str,
    door: [u8; 5],
    relay_now: i64,
) -> Result<Fenced, ToolError> {
    let r = restore.replay(keys).map_err(restore_err)?;
    let home_gen = taskdeck_device::recovery_online::home_gen(&r.membership_bytes)
        .ok_or_else(|| ToolError::new("recovery/local_fault", "the membership's home_gen"))?
        .checked_add(1)
        .ok_or_else(|| ToolError::new("recovery/local_fault", "home_gen"))?;
    let board = r.board_id;
    let done = |seq: u64, frame: &[u8]| Fenced {
        seq,
        home_gen,
        move_code: taskdeck_seal::move_code(&board, seq, &taskdeck_seal::frame_hash(frame)),
    };
    let frame = ops::fence_frame(&r, keys, host, door, home_gen, ops::next_recovery_ctr(&r), relay_now, r.head, &mut OsEntropy)?;
    match link.fence(frame.clone(), host, door, home_gen).map_err(dev_err)? {
        FenceAnswer::Fenced { seq, .. } => Ok(done(seq, &frame)),
        FenceAnswer::Counter { last_ctr, .. } => {
            let now = read_more(link, restore)?;
            let r = restore.replay(keys).map_err(restore_err)?;
            let frame = ops::fence_frame(&r, keys, host, door, home_gen, last_ctr + 1, now, r.head, &mut OsEntropy)?;
            match link.fence(frame.clone(), host, door, home_gen).map_err(dev_err)? {
                FenceAnswer::Fenced { seq, .. } => Ok(done(seq, &frame)),
                FenceAnswer::Counter { .. } => Err(ToolError::new("relay/gap", "the Fence was refused twice")),
            }
        }
    }
}

/// The membership epoch of a replayed restore: what the log read so far
/// shows, the cap of a read token minted after it (device.md §15.8 step 10).
fn replayed_epoch(r: &Restored) -> u32 {
    taskdeck_seal::Membership::from_canonical_bytes(&r.membership_bytes).map_or(0, |m| m.epoch())
}

/// How a reinstatement ended.
pub struct Reinstated {
    /// The seq of the accepted reinstating entry.
    pub seq: u64,
    /// The undos sent before it (0 or 1).
    pub undone: u32,
}

/// One pass of steps 6 to 10 from the restore at the relay head `h`:
/// `Ok(Some(seq))` accepted; `Ok(None)` the reinstating entry was not
/// sequenced or was refused, after `reinstate` returned the device to
/// current (step 11 follows); `Err` ended before anything changed, or
/// with the relay's code.
fn attempt(link: &mut dyn Relay, restore: &mut Restore, keys: &RecoveryKeys, dev: DevId, relay_now: i64) -> Result<Option<u64>, ToolError> {
    let r: Restored = restore.replay(keys).map_err(restore_err)?;
    // 6. The offer (DEV-BKP-014): nothing is sent otherwise.
    let offer = ops::reinstate_offer(&r, dev)?;
    // 7. The missed roots, each checked against its commitment (DEV-BKP-015).
    let wraps = ops::missed_wraps(&r, keys, &offer, &mut OsEntropy)?;
    // 8. `reinstate` before the entry.
    link.reinstate(dev.0, offer.first_epoch, wraps).map_err(dev_err)?;
    // 9. The reinstating entry, one re-seal on `gap`.
    let mut ctr = ops::next_recovery_ctr(&r);
    let mut sequenced = None;
    for round in 0..2 {
        let (frame, _root) = ops::reinstating_frame(&r, keys, &offer, ctr, relay_now, &mut OsEntropy)?;
        match link.append(frame) {
            Ok(AppendAnswer::Stored { seq, .. }) => {
                sequenced = Some(seq);
                break;
            }
            Ok(AppendAnswer::Gap { last_ctr, .. }) if round == 0 => ctr = last_ctr + 1,
            Ok(_) | Err(_) => break,
        }
    }
    let Some(s) = sequenced else { return Ok(None) };
    // 10. A new read token (`reinstate` revoked them all), the entries
    // after `h` classified from `M_h` with the replay.
    link.read_token(None, replayed_epoch(&r), None).map_err(dev_err)?;
    read_more(link, restore)?;
    let r2 = restore.replay(keys).map_err(restore_err)?;
    let accepted = r2.control.iter().any(|c| c.seq == s && c.items.iter().any(|i| matches!(i, taskdeck_seal::CtlItem::DeviceReinstated(d) if *d == dev)));
    Ok(accepted.then_some(s))
}

/// Steps 6 to 11 for `dev` on a restore topped up to the relay head (the
/// link holding a read token). After the first undo (`revoke` alone) the
/// tool reads to the head and starts again once; after a second undo, or
/// when `revoke` is refused, it ends with `device/recovery_reinstate`
/// (DEV-BKP-016).
pub fn reinstate(link: &mut dyn Relay, restore: &mut Restore, keys: &RecoveryKeys, dev: DevId, relay_now: i64) -> Result<Reinstated, ToolError> {
    let mut now = relay_now;
    for undone in 0..2 {
        if let Some(seq) = attempt(link, restore, keys, dev, now)? {
            return Ok(Reinstated { seq, undone });
        }
        // 11. The undo.
        link.revoke(dev.0).map_err(|e| {
            ToolError::new(ops::REINSTATE, format!("the undo's revoke was refused: {}", e.code))
        })?;
        if undone == 1 {
            break;
        }
        let replayed = restore.replay(keys).map_err(restore_err)?;
        link.read_token(None, replayed_epoch(&replayed), None).map_err(dev_err)?;
        now = read_more(link, restore)?;
    }
    Err(ToolError::new(ops::REINSTATE, format!("device {} was not reinstated: undone twice", hex(&dev.0))))
}

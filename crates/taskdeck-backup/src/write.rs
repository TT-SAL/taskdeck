//! The writer's side (device.md §15.2, §15.3, DEV-BKP-002, DEV-BKP-005):
//! `seal`'s `BackupInput` for a nightly file and for a segment, built from a
//! device's confirmed state, its history records, its bases and log frames,
//! its roots, its read token and its metadata; the start base of a segment
//! and the split of a segment at 200 MiB.
//!
//! The device's backup thread calls these and then
//! `taskdeck_seal::write_backup`; scheduling, destinations and the check of
//! a written file (§15.3.2) are the device's.

use taskdeck_seal::{
    BackupContent, BackupInput, BoardId, Chain, DevId, DeviceStatus, EpochRoot, Head,
    HistoryRecord, Membership, RecoveryPublic,
};

use crate::BackupError;
use crate::meta::{BackupMeta, MetaKind};

/// A segment is split so that no file is larger than 209,715,200 bytes
/// (200 MiB, device.md §15.3).
pub const SEGMENT_SPLIT: u64 = 209_715_200;

/// What every file of one writer at one time carries (device.md §15.3).
pub struct Common<'a> {
    pub board: BoardId,
    /// Every history record of `history.tdk`, ascending by seq; each file
    /// takes the prefix its kind needs.
    pub history: &'a [HistoryRecord],
    /// Every root `identity.tdk` holds; `write_backup` keeps those whose
    /// commitment the file's membership records (`seal.md` §21.5).
    pub roots: &'a [(u32, EpochRoot)],
    /// The backup-read token of §15.4; `None` only for the test backup of a
    /// board being created (`device.md` §18.1 step 6).
    pub read_token: Option<&'a str>,
    /// The `meta` of §15.3.1; its `written_ms` is the header's.
    pub meta: &'a BackupMeta,
    /// The recovery public key pinned on this device (§15.5, SEAL-BKP-006).
    pub pinned_recovery: RecoveryPublic,
}

/// The confirmed state at `B` (`Engine::confirmed`, `Engine::membership_bytes`).
pub struct Confirmed<'a> {
    /// `M_B`, canonical.
    pub membership: &'a [u8],
    /// The canonical board bytes at `B`.
    pub board: &'a [u8],
    /// `(B, C_B)`.
    pub head: Head,
    /// `taskdeck_sync::state_hash` of the board and `M_B`, `hash_version` 1.
    pub state_hash: [u8; 32],
}

/// A base of the device's store (engine.md §7.9, §18.2): its seq, its
/// membership and its `board_chain`.
pub struct BaseRef<'a> {
    pub seq: u64,
    pub membership: &'a [u8],
    pub chain: Chain,
}

fn err(code: &'static str) -> BackupError {
    BackupError::new(code)
}

fn copy_roots(roots: &[(u32, EpochRoot)]) -> Vec<(u32, EpochRoot)> {
    roots
        .iter()
        .map(|(e, r)| (*e, EpochRoot::from_bytes(*r.to_bytes())))
        .collect()
}

/// The records with seq at most `seq`: a prefix of the ascending history.
pub fn history_through(history: &[HistoryRecord], seq: u64) -> &[HistoryRecord] {
    &history[..history.partition_point(|r| r.seq() <= seq)]
}

fn written_ms(meta: &BackupMeta) -> Result<i64, BackupError> {
    i64::try_from(meta.written_ms).map_err(|_| err("backup/meta"))
}

/// The input of a nightly file (§15.3): `seq = B`, the history to `B`,
/// `Nightly { M_B, board, (B, C_B), 1, state_hash }`, every root, the token
/// and `meta`. A `meta` of another kind, or one that does not encode, is
/// `backup/meta`.
pub fn nightly_input<'a>(
    c: &Common<'a>,
    state: &Confirmed,
) -> Result<BackupInput<'a>, BackupError> {
    if c.meta.kind != MetaKind::Nightly {
        return Err(err("backup/meta"));
    }
    let seq = state.head.seq;
    Ok(BackupInput {
        board: c.board,
        seq,
        written_ms: written_ms(c.meta)?,
        history: history_through(c.history, seq),
        content: BackupContent::Nightly {
            membership: state.membership.to_vec(),
            board: state.board.to_vec(),
            head: state.head,
            hash_version: 1,
            state_hash: state.state_hash,
        },
        roots: copy_roots(c.roots),
        read_token: c.read_token.map(str::to_string),
        meta: c.meta.to_bytes()?,
        pinned_recovery: c.pinned_recovery,
    })
}

/// The input of the segment that starts after `base` and ends at
/// `last_seq` (§15.3, DEV-BKP-005): its `membership` and `chain_before` are
/// the base's, its history the records to the base's seq, and `frames` the
/// consecutive log frames from `base.seq + 1` to `last_seq`. A count of
/// frames other than that is `backup/segment_frames`.
pub fn segment_input<'a>(
    c: &Common<'a>,
    base: &BaseRef,
    last_seq: u64,
    frames: Vec<Vec<u8>>,
) -> Result<BackupInput<'a>, BackupError> {
    if c.meta.kind != MetaKind::Segment {
        return Err(err("backup/meta"));
    }
    let first_seq = base
        .seq
        .checked_add(1)
        .ok_or_else(|| err("backup/segment_frames"))?;
    if last_seq < first_seq || frames.len() as u64 != last_seq - base.seq {
        return Err(err("backup/segment_frames"));
    }
    Ok(BackupInput {
        board: c.board,
        seq: last_seq,
        written_ms: written_ms(c.meta)?,
        history: history_through(c.history, base.seq),
        content: BackupContent::Segment {
            membership: base.membership.to_vec(),
            first_seq,
            chain_before: base.chain,
            frames,
        },
        roots: copy_roots(c.roots),
        read_token: c.read_token.map(str::to_string),
        meta: c.meta.to_bytes()?,
        pinned_recovery: c.pinned_recovery,
    })
}

/// Whether a membership lists `writer` as a current device.
pub fn lists_current(membership: &[u8], writer: &DevId) -> bool {
    Membership::from_canonical_bytes(membership).is_ok_and(|m| {
        m.devices()
            .iter()
            .any(|d| d.dev == *writer && matches!(d.status, DeviceStatus::Current))
    })
}

/// Where a segment starts (device.md §15.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentStart {
    /// The index in the given bases of the start base `x`.
    pub base: usize,
    /// The seqs skipped before `x`, inclusive, when the preferred start
    /// base was missing or did not list the writer as current: the status
    /// records them as a gap.
    pub gap: Option<(u64, u64)>,
}

/// The start base of a segment (§15.2): the base at `last_segment_seq`
/// (for a writer's first segment, `None`, its oldest base); when that base
/// is missing or its membership does not list `writer` as current, the
/// oldest later base whose membership does. `None` when no such base lies
/// below the newest base (nothing is due). `bases` ascending by seq.
pub fn segment_start(
    bases: &[BaseRef],
    last_segment_seq: Option<u64>,
    writer: &DevId,
) -> Option<SegmentStart> {
    let newest = bases.last()?.seq;
    let preferred = match last_segment_seq {
        Some(s) => s,
        None => bases.first()?.seq,
    };
    let at = bases.iter().position(|b| b.seq == preferred);
    let (index, gap) = match at {
        Some(i) if lists_current(bases[i].membership, writer) => (i, None),
        _ => {
            let i = bases
                .iter()
                .position(|b| b.seq > preferred && lists_current(b.membership, writer))?;
            (i, Some((preferred + 1, bases[i].seq)))
        }
    };
    (bases[index].seq < newest).then_some(SegmentStart { base: index, gap })
}

/// One segment of a plan: the base it starts after (an index into the given
/// bases) and its last seq.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentPlan {
    pub base: usize,
    pub first_seq: u64,
    pub last_seq: u64,
}

/// An upper bound of a segment file's size (`seal.md` §21.2, §21.5): the
/// payload's bytes before compression, the stored blocks' 5 bytes per
/// 65,535, the HPKE tag and the 207 bytes of header and signature.
pub fn segment_size_bound(c: &Common, base: &BaseRef, frame_bytes: u64, frame_count: u64) -> u64 {
    let history: u64 = history_through(c.history, base.seq)
        .iter()
        .map(|r| r.to_bytes().len() as u64)
        .sum();
    let meta = 300 + c.meta.app.len() + c.meta.relay_host.len() + c.meta.writer_name.len();
    let payload = 13
        + history
        + 4
        + base.membership.len() as u64
        + 8
        + 32
        + 4
        + frame_bytes
        + 4 * frame_count
        + 2
        + 36 * c.roots.len() as u64
        + 2
        + c.read_token.map_or(0, |t| t.len() as u64)
        + 4
        + meta as u64;
    payload + payload / 65_535 * 5 + 64 + 16 + 207
}

/// The segments from the start base `start` to the newest base (§15.3): one
/// segment, or, when that file could be larger than `SEGMENT_SPLIT`,
/// consecutive segments split at bases, each as long as fits. A segment
/// ends at a base so that the next starts from one, its membership and
/// chain taken from that base (DEV-BKP-005); a base whose membership does
/// not list `writer` as current is no split point. When even the nearest
/// split point does not fit, the segment ends there and the file may be
/// larger (`write_backup` refuses one over 256 MiB). `frame_len(s)` is the
/// length of the log frame at `s`.
pub fn plan_segments(
    c: &Common,
    bases: &[BaseRef],
    start: usize,
    writer: &DevId,
    frame_len: &dyn Fn(u64) -> u64,
) -> Vec<SegmentPlan> {
    let mut plans = Vec::new();
    let Some(last) = bases.len().checked_sub(1) else {
        return plans;
    };
    let mut cur = start;
    while cur < last {
        let from = bases[cur].seq;
        let mut best: Option<usize> = None;
        let (mut bytes, mut count, mut s) = (0u64, 0u64, from);
        for (j, b) in bases.iter().enumerate().skip(cur + 1) {
            while s < b.seq {
                s += 1;
                bytes += frame_len(s);
                count += 1;
            }
            let splittable = j == last || lists_current(b.membership, writer);
            if !splittable {
                continue;
            }
            if segment_size_bound(c, &bases[cur], bytes, count) <= SEGMENT_SPLIT || best.is_none() {
                best = Some(j);
            } else {
                break;
            }
        }
        let Some(end) = best else { break };
        plans.push(SegmentPlan {
            base: cur,
            first_seq: from + 1,
            last_seq: bases[end].seq,
        });
        cur = end;
    }
    plans
}

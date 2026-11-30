//! The reader's side: a restore (seal.md §21.6; device.md §15.8 step 3).
//!
//! A verified nightly file (`taskdeck_seal::read_backup` with the sheet's
//! board id and recovery keys) gives the state at its head `b`. Segments
//! continue it: each segment's frames are chained from its `chain_before`
//! and must meet the chain already known (the nightly file's head chain, or
//! an earlier segment's) at a seq they share, which is the comparison that
//! `seal.md` §21.6 step 11 leaves to the caller (DEV-BKP-012). The frames
//! after `b` are then replayed as every device applies them: classification
//! (`taskdeck_seal::classify`) from `M_b`, with the file's roots and the
//! roots the recovery key unwraps from later rotations' wraps (seal.md §7),
//! then `core`'s apply for accepted commands (engine.md §12.4, §13.1,
//! §14.1, §17.3, §28.1), ending in a board, `M_K` and the state hash
//! (engine.md §18.3, ENG-HASH-001).
//!
//! Nothing in a file is trusted over another for its seq or its date:
//! every file is verified on its own, a segment is used only where its
//! chain meets one already known, and `summary` shows the writer,
//! `written_ms` and the seq of the last control entry of each file
//! (seal.md §21.6, the paragraph after the projection).

use std::collections::{BTreeMap, BTreeSet};

use sha2::Digest as _;
use taskdeck_core::apply::{self as capply, SUPPORTED_RULES};
use taskdeck_core::board::BoardData;
use taskdeck_core::command::parse_command;
use taskdeck_core::time::Instant;
use taskdeck_seal::{
    BackupContent, BoardId, Chain, Class, CtlItem, DevId, DevicePublic, EpochRoot, Halt, Head,
    Kind, Membership, ReceiptInput, Recipient, RecoveryKeys, VerifiedBackup, chain_step, classify,
    frame_header, unwrap_root,
};

use crate::meta::BackupMeta;

/// Why a restore stopped, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreError {
    pub code: &'static str,
    /// The seq of the entry or file where it stopped, when there is one.
    pub seq: Option<u64>,
    /// The code `seal` gave, for `recovery/tamper` and the like.
    pub detail: Option<&'static str>,
}

impl RestoreError {
    fn at(code: &'static str, seq: u64) -> RestoreError {
        RestoreError {
            code,
            seq: Some(seq),
            detail: None,
        }
    }
    fn with(code: &'static str, seq: u64, detail: &'static str) -> RestoreError {
        RestoreError {
            code,
            seq: Some(seq),
            detail: Some(detail),
        }
    }
}

impl std::fmt::Display for RestoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code)?;
        if let Some(s) = self.seq {
            write!(f, " at seq {s}")?;
        }
        if let Some(d) = self.detail {
            write!(f, " ({d})")?;
        }
        Ok(())
    }
}

/// The start file is a segment: a restore starts from a nightly file.
pub const NOT_NIGHTLY: &str = "recovery/not_nightly";
/// A segment does not continue the chain of the files before it: its chain
/// differs at a seq it shares with them, or it shares none (DEV-BKP-012).
pub const SEGMENT_CHAIN: &str = "recovery/segment_chain";
/// A frame after the start is impossible on an honest relay (`Tamper`).
pub const TAMPER: &str = "recovery/tamper";
/// A Skip or `ResetTo` reaches before the start file: an older nightly file
/// is needed (engine.md §19.9).
pub const OLDER_BACKUP: &str = "recovery/older_backup";
/// An entry activates a rules version this build lacks (seal.md §14.5).
pub const UNKNOWN_RULES: &str = "recovery/unknown_rules";
/// A `ResetTo` whose state hash differs from the replay's (engine.md §28.1).
pub const RESET_MISMATCH: &str = "recovery/reset_mismatch";
/// The board or `core` failed where no honest log fails it.
pub const LOCAL_FAULT: &str = "recovery/local_fault";
/// Frames handed to `push_frames` that do not continue the head.
pub const NOT_NEXT: &str = "recovery/not_next";

/// What the recovery tool shows of one verified file (seal.md §21.6): the
/// writer, its name as the verified history records it, `written_ms`, the
/// header's seq, and the seq of the last control entry, which is all the
/// file proves its writer saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSummary {
    /// 1 nightly, 2 segment.
    pub file_type: u8,
    pub writer: DevicePublic,
    /// The writer's device name in the verified projection.
    pub writer_name: Option<String>,
    /// The writer's own claim, for display only.
    pub written_ms: i64,
    /// Nightly: the head seq; segment: the last seq it holds.
    pub seq: u64,
    /// A segment's first seq.
    pub first_seq: Option<u64>,
    /// The seq of the last control entry of the verified history.
    pub last_control_seq: u64,
    /// The `meta` (device.md §15.3.1), informational only (DEV-BKP-004).
    pub meta: Option<BackupMeta>,
}

/// The summary of a verified file.
pub fn summary(v: &VerifiedBackup) -> FileSummary {
    let writer_name = v
        .projection
        .devices()
        .iter()
        .find(|d| d.dev == v.writer.dev)
        .map(|d| d.name.clone());
    let first_seq = match &v.content {
        BackupContent::Segment { first_seq, .. } => Some(*first_seq),
        BackupContent::Nightly { .. } => None,
    };
    FileSummary {
        file_type: v.file_type,
        writer: v.writer,
        writer_name,
        written_ms: v.written_ms,
        seq: v.seq,
        first_seq,
        last_control_seq: v.history.last().map_or(0, |r| r.seq()),
        meta: BackupMeta::from_bytes(&v.meta).ok(),
    }
}

/// An accepted control entry: from a verified history, or replayed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlEntry {
    pub seq: u64,
    pub dev: DevId,
    pub ctr: u64,
    pub items: Vec<CtlItem>,
}

/// A restore before its replay: the start state and the verified frames
/// after it, chained.
pub struct Restore {
    board_id: BoardId,
    start_head: Head,
    start_board: Vec<u8>,
    start_membership: Vec<u8>,
    start_state_hash: [u8; 32],
    roots: BTreeMap<u32, EpochRoot>,
    history: Vec<ControlEntry>,
    read_token: Option<String>,
    /// The frames from `start_head.seq + 1`, consecutive.
    frames: Vec<Vec<u8>>,
    /// `C_s` from `start_head.seq`: `chains[i]` is `C_{b+i}`.
    chains: Vec<Chain>,
    /// Frames at or below `b` that segments hold (Skip targets).
    below: BTreeMap<u64, Vec<u8>>,
    /// Segments that hold nothing after `b` and were not used.
    unused: Vec<FileSummary>,
}

fn copy_root(r: &EpochRoot) -> EpochRoot {
    EpochRoot::from_bytes(*r.to_bytes())
}

/// The control entries of a verified history, with their items.
fn history_entries(v: &VerifiedBackup) -> Result<Vec<ControlEntry>, RestoreError> {
    v.history
        .iter()
        .map(|r| {
            let items = r
                .items()
                .map_err(|e| RestoreError::with(LOCAL_FAULT, r.seq(), e.code()))?;
            Ok(ControlEntry {
                seq: r.seq(),
                dev: r.dev(),
                ctr: r.ctr(),
                items,
            })
        })
        .collect()
}

impl Restore {
    /// A nightly file and any segments, each already verified by
    /// `read_backup` with the sheet's board id and recovery keys. The
    /// segments are chained from the nightly file's head chain in order of
    /// their first seq; one whose chain differs at a shared seq, or that
    /// meets no known chain and holds frames after the nightly file's head,
    /// stops the restore with `recovery/segment_chain`. Segments that hold
    /// nothing after the head are listed in `unused`.
    pub fn new(
        start: VerifiedBackup,
        segments: Vec<VerifiedBackup>,
    ) -> Result<Restore, RestoreError> {
        let history = history_entries(&start)?;
        let start_summary_seq = start.seq;
        let BackupContent::Nightly {
            membership,
            board,
            head,
            state_hash,
            ..
        } = start.content
        else {
            return Err(RestoreError::at(NOT_NIGHTLY, start_summary_seq));
        };
        let board_id = start.projection.board();
        let roots: BTreeMap<u32, EpochRoot> = start
            .roots
            .iter()
            .map(|(e, r)| (*e, copy_root(r)))
            .collect();
        let b = head.seq;
        let mut known: BTreeMap<u64, Chain> = BTreeMap::from([(b, head.chain)]);
        let mut frames: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
        // The segments' own chains, from their `chain_before`.
        struct Seg {
            summary: FileSummary,
            first: u64,
            chains: Vec<Chain>,
            frames: Vec<Vec<u8>>,
        }
        let mut pending: Vec<Seg> = Vec::new();
        for v in segments {
            let summary = summary(&v);
            let BackupContent::Segment {
                first_seq,
                chain_before,
                frames: fs,
                ..
            } = v.content
            else {
                return Err(RestoreError::at(SEGMENT_CHAIN, v.seq));
            };
            let mut chains = Vec::with_capacity(fs.len() + 1);
            chains.push(chain_before);
            for (i, f) in fs.iter().enumerate() {
                let prev = chains[i];
                chains.push(chain_step(&prev, first_seq + i as u64, f));
            }
            pending.push(Seg {
                summary,
                first: first_seq,
                chains,
                frames: fs,
            });
        }
        pending.sort_by_key(|s| (s.first, s.summary.seq));
        let mut unused = Vec::new();
        loop {
            let mut progress = false;
            let mut rest = Vec::new();
            for seg in pending {
                let base = seg.first - 1;
                let mut met = false;
                for (i, c) in seg.chains.iter().enumerate() {
                    if let Some(k) = known.get(&(base + i as u64)) {
                        if k != c {
                            return Err(RestoreError::at(SEGMENT_CHAIN, base + i as u64));
                        }
                        met = true;
                    }
                }
                if !met {
                    rest.push(seg);
                    continue;
                }
                progress = true;
                for (i, c) in seg.chains.iter().enumerate() {
                    known.insert(base + i as u64, *c);
                }
                for (i, f) in seg.frames.into_iter().enumerate() {
                    frames.entry(seg.first + i as u64).or_insert(f);
                }
            }
            pending = rest;
            if !progress || pending.is_empty() {
                break;
            }
        }
        for seg in pending {
            if seg.summary.seq > b {
                return Err(RestoreError::at(SEGMENT_CHAIN, seg.first));
            }
            unused.push(seg.summary);
        }
        let (below, after): (BTreeMap<u64, Vec<u8>>, BTreeMap<u64, Vec<u8>>) =
            frames.into_iter().partition(|(s, _)| *s <= b);
        let mut out_frames = Vec::with_capacity(after.len());
        let mut chains = vec![head.chain];
        for (s, f) in after {
            // Connected segments cover a consecutive range from `b`.
            if s != b + 1 + out_frames.len() as u64 {
                break;
            }
            chains.push(
                *known
                    .get(&s)
                    .ok_or_else(|| RestoreError::at(SEGMENT_CHAIN, s))?,
            );
            out_frames.push(f);
        }
        Ok(Restore {
            board_id,
            start_head: head,
            start_board: board,
            start_membership: membership,
            start_state_hash: state_hash,
            roots,
            history,
            read_token: start.read_token,
            frames: out_frames,
            chains,
            below,
            unused,
        })
    }

    /// The board id the files are of (the sheet's: `read_backup` checked it).
    pub fn board_id(&self) -> BoardId {
        self.board_id
    }

    /// The start file's head `(b, C_b)`.
    pub fn start_head(&self) -> Head {
        self.start_head
    }

    /// The start file's state hash.
    pub fn start_state_hash(&self) -> [u8; 32] {
        self.start_state_hash
    }

    /// The head of the verified frames: `(K, C_K)`.
    pub fn head(&self) -> Head {
        let k = self.start_head.seq + self.frames.len() as u64;
        Head {
            seq: k,
            chain: *self.chains.last().unwrap_or(&self.start_head.chain),
        }
    }

    /// The membership epoch of the start file, which the sheet's keys verified
    /// (0 if its membership cannot be read, which no verified file has): the
    /// highest read epoch the recovery tool will sign a token for before it has
    /// read the log (device.md §15.8 step 1, H17).
    pub fn membership_epoch(&self) -> u32 {
        taskdeck_seal::Membership::from_canonical_bytes(&self.start_membership).map_or(0, |m| m.epoch())
    }

    /// The start file's backup-read token (device.md §15.8 step 1).
    pub fn read_token(&self) -> Option<&str> {
        self.read_token.as_deref()
    }

    /// Segments that held nothing after the start and were not used.
    pub fn unused(&self) -> &[FileSummary] {
        &self.unused
    }

    /// More frames after the head, in seq order from `head().seq + 1`, each
    /// chained from the head (device.md §15.8 step 2: a top-up's pages; the
    /// caller compares the result with the relay's chain values). A frame
    /// at another seq is `recovery/not_next` and nothing is added.
    pub fn push_frames(&mut self, frames: Vec<(u64, Vec<u8>)>) -> Result<Head, RestoreError> {
        let mut head = self.head();
        let mut chains = Vec::with_capacity(frames.len());
        for (s, f) in &frames {
            if *s != head.seq + 1 {
                return Err(RestoreError::at(NOT_NEXT, *s));
            }
            head = Head {
                seq: *s,
                chain: chain_step(&head.chain, *s, f),
            };
            chains.push(head.chain);
        }
        self.chains.extend(chains);
        self.frames.extend(frames.into_iter().map(|(_, f)| f));
        Ok(head)
    }

    /// Replays the frames after the start (module doc) with the sheet's
    /// recovery keys, which open the later rotations' wraps.
    pub fn replay(&self, recovery: &RecoveryKeys) -> Result<Restored, RestoreError> {
        let first = self.classify_all(recovery, &BTreeSet::new())?;
        // A `ResetTo` compares with `M_t`: classify again, keeping those.
        let steps = if first.resets.is_empty() {
            first
        } else {
            let keep: BTreeSet<u64> = first.resets.iter().copied().collect();
            self.classify_all(recovery, &keep)?
        };
        let k = self.start_head.seq + self.frames.len() as u64;
        let board = self.board_at(&steps, k)?;
        let membership_bytes = steps.membership.to_canonical_bytes();
        let state_hash = state_hash_of(&board, &membership_bytes);
        Ok(Restored {
            board_id: self.board_id,
            board,
            membership: steps.membership,
            membership_bytes,
            head: self.head(),
            state_hash,
            roots: steps.roots,
            commitments: steps.commitments,
            control: steps.control,
            recovery_ctr: steps.recovery_ctr,
            purge_seq: steps.purge_seq,
        })
    }

    fn classify_all(
        &self,
        recovery: &RecoveryKeys,
        keep: &BTreeSet<u64>,
    ) -> Result<Steps, RestoreError> {
        let b = self.start_head.seq;
        let board = self.board_id;
        let rdev = recovery.public().dev(&board);
        let mut m = Membership::from_canonical_bytes(&self.start_membership)
            .map_err(|e| RestoreError::with(LOCAL_FAULT, b, e.code()))?;
        let mut roots: BTreeMap<u32, EpochRoot> =
            self.roots.iter().map(|(e, r)| (*e, copy_root(r))).collect();
        let mut commitments = BTreeMap::new();
        let mut control = self.history.clone();
        let mut recovery_ctr = 0u64;
        let mut purge_seq = 0u64;
        for c in &control {
            note_items(&c.items, &mut commitments, &mut purge_seq);
            if c.dev == rdev {
                recovery_ctr = recovery_ctr.max(c.ctr);
            }
        }
        let mut kept = BTreeMap::new();
        if keep.contains(&b) {
            kept.insert(b, self.start_membership.clone());
        }
        let mut actions = Vec::with_capacity(self.frames.len());
        let mut skips: BTreeMap<u64, u64> = BTreeMap::new();
        let mut resets = Vec::new();
        for (i, f) in self.frames.iter().enumerate() {
            let s = b + 1 + i as u64;
            let receipt = {
                let rs = &roots;
                let root_of = move |e: u32| rs.get(&e);
                let chains = &self.chains;
                let chain_at = move |x: u64| {
                    x.checked_sub(b)
                        .and_then(|j| chains.get(j as usize))
                        .copied()
                };
                let frames = &self.frames;
                let below = &self.below;
                let target = move |t: u64| -> Option<&[u8]> {
                    if t <= b {
                        below.get(&t).map(Vec::as_slice)
                    } else {
                        frames.get((t - b - 1) as usize).map(Vec::as_slice)
                    }
                };
                let input = ReceiptInput {
                    seq: s,
                    frame: f,
                    prev_chain: self.chains[i],
                    membership: &m,
                    roots: &root_of,
                    chain_at: &chain_at,
                    retained_from: b,
                    own: None,
                    supported_rules: SUPPORTED_RULES,
                    genesis: None,
                    skip_targets: &target,
                };
                classify(&input).map_err(|e| RestoreError::with(e.code(), s, e.code()))?
            };
            if receipt.chain != self.chains[i + 1] {
                return Err(RestoreError::at(SEGMENT_CHAIN, s));
            }
            let header = frame_header(f).ok();
            if let Some(h) = header
                && h.dev == rdev
            {
                recovery_ctr = recovery_ctr.max(h.ctr);
            }
            let mut action = Action::Nothing;
            match receipt.class {
                Class::Skip | Class::Refuse => {}
                Class::Tamper => {
                    return Err(RestoreError::with(
                        TAMPER,
                        s,
                        receipt.code.unwrap_or("seal/tamper"),
                    ));
                }
                Class::NeedFrames(_) => return Err(RestoreError::at(OLDER_BACKUP, s)),
                Class::Accept => {
                    if let Some(Halt::UnknownRules(_)) = receipt.halt {
                        return Err(RestoreError::at(UNKNOWN_RULES, s));
                    }
                    let opened = receipt
                        .opened
                        .as_ref()
                        .ok_or_else(|| RestoreError::at(LOCAL_FAULT, s))?;
                    match opened.kind {
                        Kind::Cmd => {
                            let dev = header.ok_or_else(|| RestoreError::at(LOCAL_FAULT, s))?.dev;
                            let device_no = m
                                .device_no(&dev)
                                .ok_or_else(|| RestoreError::at(LOCAL_FAULT, s))?;
                            action = Action::Cmd {
                                payload: opened.payload.clone(),
                                device_no,
                                at_ms: opened.at_ms,
                                based_on: opened.based_on.seq,
                            };
                        }
                        Kind::Ctl => {
                            let items = opened.items.clone().unwrap_or_default();
                            note_items(&items, &mut commitments, &mut purge_seq);
                            for item in &items {
                                match item {
                                    CtlItem::EpochRotated(er) => {
                                        // The wrap to the sheet's recovery identity, if
                                        // the rotation has one (seal.md §7, SEAL-WRAP-002).
                                        if let Some(w) = er.wraps.iter().find(|w| w[..16] == rdev.0)
                                        {
                                            let r = unwrap_root(
                                                w,
                                                &board,
                                                er.epoch,
                                                &er.commit,
                                                &Recipient::Recovery(recovery, board),
                                            )
                                            .map_err(|e| {
                                                RestoreError::with(e.code(), s, e.code())
                                            })?;
                                            roots.insert(er.epoch, r);
                                        }
                                    }
                                    CtlItem::Skip(si) => {
                                        skips.insert(si.seq, s);
                                    }
                                    CtlItem::ResetTo(rt) => resets.push(rt.seq),
                                    _ => {}
                                }
                            }
                            let dev = header.ok_or_else(|| RestoreError::at(LOCAL_FAULT, s))?.dev;
                            let ctr = header.map_or(0, |h| h.ctr);
                            let upgrade = (receipt.membership.rules() > m.rules())
                                .then(|| receipt.membership.rules());
                            control.push(ControlEntry {
                                seq: s,
                                dev,
                                ctr,
                                items: items.clone(),
                            });
                            action = Action::Ctl { items, upgrade };
                        }
                        _ => {}
                    }
                }
            }
            actions.push(action);
            m = receipt.membership;
            if keep.contains(&s) {
                kept.insert(s, m.to_canonical_bytes());
            }
        }
        Ok(Steps {
            actions,
            skips,
            resets,
            membership: m,
            roots,
            commitments,
            control,
            recovery_ctr,
            purge_seq,
            kept,
        })
    }

    /// The board after the entry at `target` (`b ≤ target ≤ K`), every
    /// target of a Skip in the final skip set excluded (engine.md §12.4
    /// step 1, §17.3, ENG-SKIP-002).
    fn board_at(&self, steps: &Steps, target: u64) -> Result<BoardData, RestoreError> {
        let b = self.start_head.seq;
        let mut board = BoardData::from_canonical_bytes(&self.start_board)
            .map_err(|e| RestoreError::with(LOCAL_FAULT, b, e.code))?;
        for (i, action) in steps.actions.iter().enumerate() {
            let s = b + 1 + i as u64;
            if s > target {
                break;
            }
            match action {
                Action::Nothing => {}
                Action::Cmd {
                    payload,
                    device_no,
                    at_ms,
                    based_on,
                } => {
                    if steps.skips.contains_key(&s) {
                        continue;
                    }
                    // A parse failure or an apply refusal leaves the board as it
                    // was (engine.md §13.1, ENG-CLASS-004, ENG-CLASS-005).
                    let (Ok(c), Some(at)) = (parse_command(payload), Instant::from_at_ms(*at_ms))
                    else {
                        continue;
                    };
                    let cx = capply::Ctx {
                        seq: s,
                        device_no: *device_no,
                        at,
                        based_on: *based_on,
                    };
                    let _ = capply::apply(&mut board, &c, &cx);
                }
                Action::Ctl { items, upgrade } => {
                    for item in items {
                        if let CtlItem::ResetTo(rt) = item {
                            board = self.reset(steps, &board, s, rt)?;
                        }
                    }
                    if let Some(v) = upgrade {
                        capply::upgrade_rules(&mut board, *v)
                            .map_err(|e| RestoreError::with(LOCAL_FAULT, s, e.code))?;
                    }
                }
            }
        }
        Ok(board)
    }

    /// A `ResetTo { t }` at `r` (engine.md §28.1): the state at `t` by
    /// replay, compared with the entry's state hash unless a Skip accepted
    /// after `r` changed a seq at or below `t` (then the engine applies it
    /// during a replay, without the comparison); then `core`'s reset.
    fn reset(
        &self,
        steps: &Steps,
        current: &BoardData,
        r: u64,
        rt: &taskdeck_seal::ResetTo,
    ) -> Result<BoardData, RestoreError> {
        let b = self.start_head.seq;
        let t = rt.seq;
        if t < b || t >= r {
            return Err(RestoreError::at(OLDER_BACKUP, r));
        }
        let at_t = self.board_at(steps, t)?;
        let replayed = steps
            .skips
            .iter()
            .any(|(target, skip_seq)| *target <= t && *skip_seq > r);
        if !replayed {
            let m_t = steps
                .kept
                .get(&t)
                .ok_or_else(|| RestoreError::at(LOCAL_FAULT, r))?;
            if rt.hash_version != 1 || state_hash_of(&at_t, m_t) != rt.state_hash {
                return Err(RestoreError::at(RESET_MISMATCH, r));
            }
        }
        capply::reset(&at_t, current).map_err(|e| RestoreError::with(LOCAL_FAULT, r, e.code))
    }
}

/// The state hash of engine.md §18.3, `hash_version` 1 (ENG-HASH-001).
pub fn state_hash_of(board: &BoardData, membership: &[u8]) -> [u8; 32] {
    let board_hash: [u8; 32] = sha2::Sha256::digest(board.to_canonical_bytes()).into();
    taskdeck_seal::state_hash(1, &board_hash, membership)
}

/// Commitments and the purge floor that control items record.
fn note_items(items: &[CtlItem], commitments: &mut BTreeMap<u32, [u8; 32]>, purge_seq: &mut u64) {
    for item in items {
        match item {
            CtlItem::Genesis(g) => {
                commitments.insert(g.epoch, g.commit);
            }
            CtlItem::EpochRotated(er) => {
                commitments.insert(er.epoch, er.commit);
                if let Some(p) = er.purge_before {
                    *purge_seq = (*purge_seq).max(p);
                }
            }
            _ => {}
        }
    }
}

enum Action {
    Nothing,
    Cmd {
        payload: Vec<u8>,
        device_no: u16,
        at_ms: i64,
        based_on: u64,
    },
    Ctl {
        items: Vec<CtlItem>,
        upgrade: Option<u32>,
    },
}

struct Steps {
    actions: Vec<Action>,
    /// Skip target → the seq of the Skip that names it.
    skips: BTreeMap<u64, u64>,
    resets: Vec<u64>,
    membership: Membership,
    roots: BTreeMap<u32, EpochRoot>,
    commitments: BTreeMap<u32, [u8; 32]>,
    control: Vec<ControlEntry>,
    recovery_ctr: u64,
    purge_seq: u64,
    kept: BTreeMap<u64, Vec<u8>>,
}

/// The result of a replay: the board, `M_K` and the state hash at the head
/// `K`, with what the recovery signer's offline operations need (the
/// roots, the commitments, the control entries, the recovery identity's
/// counter and the purge floor; `crate::ops`).
pub struct Restored {
    pub board_id: BoardId,
    pub board: BoardData,
    pub membership: Membership,
    /// `M_K`, canonical.
    pub membership_bytes: Vec<u8>,
    /// `(K, C_K)`.
    pub head: Head,
    /// engine.md §18.3 at `K`.
    pub state_hash: [u8; 32],
    /// Every root known: the files' and those unwrapped with the recovery key.
    pub roots: BTreeMap<u32, EpochRoot>,
    /// `c_e` of every epoch the control entries name.
    pub commitments: BTreeMap<u32, [u8; 32]>,
    /// Every accepted control entry known, ascending by seq.
    pub control: Vec<ControlEntry>,
    /// The highest counter of a frame by the sheet's recovery identity
    /// seen in the history or the frames (0 when none).
    pub recovery_ctr: u64,
    /// The highest `purge_before` of an accepted rotation (0 when none).
    pub purge_seq: u64,
}

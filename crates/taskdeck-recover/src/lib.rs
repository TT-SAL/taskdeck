//! `taskdeck-recover`: the offline recovery tool's library. Reads a backup
//! with the recovery sheet, checks a typed sheet, restores a local-only data
//! folder, and holds the offline halves of the recovery signer's operations
//! that the online steps send (device.md §15.8 steps 4, 5, 7 and 9).
//!
//! Spec: `docs/sync/spec/seal.md` §12, §13.12, §18 and §21, and
//! `docs/sync/spec/device.md` §15.8. Owner: stage `recovery`, then `device`
//! (SYNC_PLAN.md §4, §6.8).
//!
//! The seed is read from the terminal or standard input (`read_seed`), never
//! from the command line or a file this tool writes; it lives in
//! `Zeroizing` buffers and in `seal`'s `RecoverySeed` and `RecoveryKeys`,
//! which erase themselves; nothing this crate prints or writes holds it.
#![forbid(unsafe_code)]

pub mod address;
pub mod online;
pub mod ops;
pub mod sheet;
pub mod weigh;

use std::path::Path;

use taskdeck_backup::restore::{FileSummary, Restore, Restored, summary};
use taskdeck_core::time::FixedZone;
use taskdeck_seal::{BoardId, RecoveryKeys, VerifiedBackup, read_backup};

/// A refusal of the tool, with the code of the step that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolError {
    pub code: &'static str,
    pub message: String,
}

impl ToolError {
    pub fn new(code: &'static str, message: impl Into<String>) -> ToolError {
        ToolError {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

/// The largest file the tool reads: a backup is at most 256 MiB
/// (`seal.md` §21.2), checked before the file is read into memory.
pub const FILE_MAX: u64 = 268_435_456;

/// Reads one backup file, refusing one larger than `FILE_MAX` before
/// allocating (`seal/backup_size`, SEAL-GEN-008).
pub fn read_file(path: &Path) -> Result<Vec<u8>, ToolError> {
    let io =
        |e: std::io::Error| ToolError::new("recovery/read", format!("{}: {e}", path.display()));
    let len = std::fs::metadata(path).map_err(io)?.len();
    if len > FILE_MAX {
        return Err(ToolError::new(
            "seal/backup_size",
            format!("{}: {len} bytes", path.display()),
        ));
    }
    std::fs::read(path).map_err(io)
}

/// Verifies one file with the sheet's board id and recovery keys: every step
/// of `seal.md` §21.6, in order, the first failure being the error
/// (SEAL-BKP-003, SEAL-BKP-004).
pub fn verify(
    bytes: &[u8],
    board: &BoardId,
    recovery: &RecoveryKeys,
) -> Result<VerifiedBackup, ToolError> {
    read_backup(bytes, board, recovery).map_err(|e| ToolError::new(e.code(), "the file is refused"))
}

/// One line per verified file: what the tool shows so that the user, not
/// the file, decides which to trust (`seal.md` §21.6: the writer,
/// `written_ms` and the seq of the last control entry).
pub fn describe(s: &FileSummary) -> String {
    let kind = if s.file_type == 1 {
        "nightly"
    } else {
        "segment"
    };
    let seqs = match s.first_seq {
        Some(f) => format!("seqs {f} to {}", s.seq),
        None => format!("head seq {}", s.seq),
    };
    format!(
        "{kind}, {seqs}; writer {} \"{}\" (key {}); written_ms {} (the writer's clock); last control entry at seq {}",
        hex(&s.writer.dev.0),
        s.writer_name.as_deref().unwrap_or("?"),
        s.writer.fingerprint(),
        s.written_ms,
        s.last_control_seq
    )
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// What a restore wrote.
pub struct RestoreReport {
    pub start: FileSummary,
    pub segments: Vec<FileSummary>,
    pub unused: Vec<FileSummary>,
    pub restored: Restored,
}

/// The output folder must be new or empty (device.md §15.8 step 3).
pub fn check_output(out: &Path) -> Result<(), ToolError> {
    match std::fs::read_dir(out) {
        Ok(mut entries) => match entries.next() {
            None => Ok(()),
            Some(_) => Err(ToolError::new(
                "recovery/output_not_empty",
                format!("{} is not empty", out.display()),
            )),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(ToolError::new(
            "recovery/output",
            format!("{}: {e}", out.display()),
        )),
    }
}

/// The files of a restore, verified and chained, before the replay.
pub struct Prepared {
    pub start: FileSummary,
    pub segments: Vec<FileSummary>,
    pub restore: Restore,
}

/// Verifies the nightly file `start` and the segments with the sheet and
/// chains them (`taskdeck_backup::restore::Restore::new`).
pub fn prepare(
    start: &[u8],
    segments: &[Vec<u8>],
    board: &BoardId,
    recovery: &RecoveryKeys,
) -> Result<Prepared, ToolError> {
    let start = verify(start, board, recovery)?;
    if start.file_type != 1 {
        return Err(ToolError::new(
            taskdeck_backup::restore::NOT_NIGHTLY,
            "the start file is a segment",
        ));
    }
    let start_summary = summary(&start);
    let mut segs = Vec::with_capacity(segments.len());
    let mut seg_summaries = Vec::with_capacity(segments.len());
    for bytes in segments {
        let v = verify(bytes, board, recovery)?;
        if v.file_type != 2 {
            return Err(ToolError::new(
                "recovery/not_segment",
                "a file after the start is a nightly file",
            ));
        }
        seg_summaries.push(summary(&v));
        segs.push(v);
    }
    let restore = Restore::new(start, segs).map_err(|e| ToolError::new(e.code, e.to_string()))?;
    Ok(Prepared {
        start: start_summary,
        segments: seg_summaries,
        restore,
    })
}

/// The replay of a prepared restore written into `out` (new or empty) as
/// a local-only data folder (device.md §15.8 step 3).
pub fn replay_to_folder(
    out: &Path,
    p: Prepared,
    recovery: &RecoveryKeys,
) -> Result<RestoreReport, ToolError> {
    check_output(out)?;
    let unused = p.restore.unused().to_vec();
    let restored = p
        .restore
        .replay(recovery)
        .map_err(|e| ToolError::new(e.code, e.to_string()))?;
    taskdeck_device::store::write_legacy_files(out, &restored.board, &FixedZone(0))
        .map_err(|e| ToolError::new(e.code, format!("writing {}", out.display())))?;
    Ok(RestoreReport {
        start: p.start,
        segments: p.segments,
        unused,
        restored,
    })
}

/// A restore (device.md §15.8 step 3): the nightly file `start` and the
/// segments, each verified with the sheet, chained and replayed
/// (`taskdeck_backup::restore`), then written into `out` (new or empty) as
/// a local-only data folder in today's files (`store::write_legacy_files`),
/// which a desktop opens and turns into a new board with "Create board from
/// this folder" (§18.2). The files' times are written in UTC: each carries
/// its offset, so the instants are the same in any zone.
pub fn restore_to_folder(
    out: &Path,
    start: &[u8],
    segments: &[Vec<u8>],
    board: &BoardId,
    recovery: &RecoveryKeys,
) -> Result<RestoreReport, ToolError> {
    check_output(out)?;
    let start = verify(start, board, recovery)?;
    if start.file_type != 1 {
        return Err(ToolError::new(
            taskdeck_backup::restore::NOT_NIGHTLY,
            "the start file is a segment",
        ));
    }
    let start_summary = summary(&start);
    let mut segs = Vec::with_capacity(segments.len());
    let mut seg_summaries = Vec::with_capacity(segments.len());
    for bytes in segments {
        let v = verify(bytes, board, recovery)?;
        if v.file_type != 2 {
            return Err(ToolError::new(
                "recovery/not_segment",
                "a file after the start is a nightly file",
            ));
        }
        seg_summaries.push(summary(&v));
        segs.push(v);
    }
    let r = Restore::new(start, segs).map_err(|e| ToolError::new(e.code, e.to_string()))?;
    let unused = r.unused().to_vec();
    let restored = r
        .replay(recovery)
        .map_err(|e| ToolError::new(e.code, e.to_string()))?;
    taskdeck_device::store::write_legacy_files(out, &restored.board, &FixedZone(0))
        .map_err(|e| ToolError::new(e.code, format!("writing {}", out.display())))?;
    Ok(RestoreReport {
        start: start_summary,
        segments: seg_summaries,
        unused,
        restored,
    })
}

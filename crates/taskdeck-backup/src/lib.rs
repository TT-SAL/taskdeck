//! `taskdeck-backup`: backups and segments over a device's state and log,
//! and their restore.
//!
//! Spec: `docs/sync/spec/seal.md` §21 (the format, written and read by
//! `taskdeck-seal`) and `docs/sync/spec/device.md` §15 (what is written,
//! under which names, what is kept). Owner: stage `recovery`, then `device`
//! (SYNC_PLAN.md §4, §6.8).
//!
//! - `write`: `seal`'s `BackupInput` for a nightly file and for a segment
//!   (§15.2, §15.3, DEV-BKP-005), the start base and the 200 MiB split;
//! - `names`: the file names of §15.3 and their parsing;
//! - `meta`: the `meta` JSON of §15.3.1 (DEV-BKP-004);
//! - `retention`: what a destination keeps and deletes (§15.6, DEV-BKP-008,
//!   DEV-BKP-009);
//! - `restore`: a verified nightly file and segments chained and replayed to
//!   a board and a state hash (`seal.md` §21.6, `device.md` §15.8 step 3).
//!
//! The crate depends on `core` and `seal` only (device.md §4.1): the device
//! hands it plain bytes and `seal`'s types.
#![forbid(unsafe_code)]

pub mod meta;
pub mod names;
pub mod restore;
pub mod retention;
pub mod write;

// `flate2` and `serde` are declared for this crate (device.md §4.1) and used
// by none of its modules: `seal` compresses and inflates the payload.
use flate2 as _;
use serde as _;

/// A refusal of this crate's own: `backup/meta` (a `meta` outside §15.3.1),
/// `backup/segment_frames` (a segment's frames that are not its seqs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupError {
    pub code: &'static str,
}

impl BackupError {
    pub(crate) fn new(code: &'static str) -> BackupError {
        BackupError { code }
    }
}

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code)
    }
}

#[cfg(test)]
mod lib_tests;

//! Retention (device.md §15.6, DEV-BKP-008) and the deletion after a purge
//! (DEV-BKP-009), as pure functions over a destination's file names and the
//! headers' `written_ms`. The caller lists the destination, reads each of its
//! own files' header (`taskdeck_seal::verify_backup_file`, or bytes 95 to 103
//! of `seal.md` §21.2), and deletes what these functions name.
//!
//! Only names this writer writes (its tag, `names::BackupName::parse`) are
//! ever named: a file of another writer, or any other file, is never kept
//! or deleted here because it is never considered (DEV-BKP-008).

use std::collections::BTreeSet;

use crate::names::{BackupName, Month};

/// A destination's kind (device.md §15.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinationKind {
    /// A folder (a synced folder, a second disk): every file, pruned.
    Folder,
    /// A USB stick and the like: the earliest nightly of each month and
    /// every segment; nothing is deleted.
    Offline,
}

/// Nightly files kept by date then seq (§15.6).
pub const KEEP_NIGHTLY: usize = 30;
/// Months whose earliest nightly file is kept (§15.6, "monthly").
pub const KEEP_MONTHS: usize = 12;
/// Segments kept by last seq (§15.6).
pub const KEEP_SEGMENTS: usize = 13;

/// What retention keeps and deletes of this writer's files in one
/// destination, each list in the order of the input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Retention {
    pub keep: Vec<String>,
    pub delete: Vec<String>,
}

/// The retention of §15.6 over the file names of one destination: of the
/// names that parse as this writer's (`tag`), a `Folder` keeps the newest
/// 30 nightly files by date then seq, the earliest nightly file of each of
/// the 12 most recent months that have one, and the newest 13 segments by
/// last seq, and deletes every other; an `Offline` destination deletes
/// nothing. Names of other writers and other files are in neither list.
pub fn retention(kind: DestinationKind, tag: &str, names: &[String]) -> Retention {
    let own: Vec<(&String, BackupName)> = names
        .iter()
        .filter_map(|n| {
            BackupName::parse(n)
                .filter(|b| b.tag() == tag)
                .map(|b| (n, b))
        })
        .collect();
    if kind == DestinationKind::Offline {
        return Retention {
            keep: own.iter().map(|(n, _)| (*n).clone()).collect(),
            delete: Vec::new(),
        };
    }
    let mut nightly: Vec<(crate::names::Date, u64, &String)> = Vec::new();
    let mut segments: Vec<(u64, u64, &String)> = Vec::new();
    for (n, b) in &own {
        match b {
            BackupName::Nightly { date, seq, .. } => nightly.push((*date, *seq, n)),
            BackupName::Segment {
                first_seq,
                last_seq,
                ..
            } => segments.push((*last_seq, *first_seq, n)),
        }
    }
    let mut kept: BTreeSet<&String> = BTreeSet::new();
    // The newest 30 nightly files, by date then seq (then name, for a total order).
    nightly.sort();
    for (_, _, n) in nightly.iter().rev().take(KEEP_NIGHTLY) {
        kept.insert(n);
    }
    // The earliest nightly file of each of the 12 most recent months that have one.
    let months: BTreeSet<Month> = nightly.iter().map(|(d, _, _)| d.month()).collect();
    for m in months.iter().rev().take(KEEP_MONTHS) {
        if let Some((_, _, n)) = nightly.iter().find(|(d, _, _)| d.month() == *m) {
            kept.insert(n);
        }
    }
    // The newest 13 segments by last seq.
    segments.sort();
    for (_, _, n) in segments.iter().rev().take(KEEP_SEGMENTS) {
        kept.insert(n);
    }
    let mut r = Retention::default();
    for (n, _) in &own {
        if kept.contains(n) {
            r.keep.push((*n).clone());
        } else {
            r.delete.push((*n).clone());
        }
    }
    r
}

/// Whether an `Offline` destination receives a file it does not yet hold
/// (§15.6: "the earliest nightly file of each month and every segment"):
/// a segment always; a nightly file when no nightly file of this writer of
/// the same month with an earlier or equal date and seq is present.
pub fn offline_receives(new: &BackupName, present: &[String]) -> bool {
    let present: Vec<BackupName> = present
        .iter()
        .filter_map(|n| BackupName::parse(n))
        .filter(|b| b.tag() == new.tag())
        .collect();
    if present.contains(new) {
        return false;
    }
    match new {
        BackupName::Segment { .. } => true,
        BackupName::Nightly { date, seq, .. } => !present.iter().any(|b| match b {
            BackupName::Nightly {
                date: d, seq: s, ..
            } => d.month() == date.month() && (d, s) <= (date, seq),
            BackupName::Segment { .. } => false,
        }),
    }
}

/// `delete_backups_before(before_ms)` (§15.6, DEV-BKP-009): of the given
/// `(name, written_ms)` pairs, the names of this writer's files whose
/// header `written_ms` is below `before_ms`, in the order of the input.
/// The date in a name is never used: only the header's `written_ms`.
pub fn delete_before(tag: &str, files: &[(String, i64)], before_ms: i64) -> Vec<String> {
    files
        .iter()
        .filter(|(n, w)| *w < before_ms && BackupName::parse(n).is_some_and(|b| b.tag() == tag))
        .map(|(n, _)| n.clone())
        .collect()
}

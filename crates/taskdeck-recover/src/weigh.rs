//! What several verified backups say together, and which one to start from
//! (device.md §15.8 `verify`, DEV-BKP-018).
//!
//! `verify` proves who wrote a file and that the control entries in it are the
//! board's. It cannot prove that the writer was still on the board when it
//! wrote, and the head seq in a file is the writer's word: a device that was
//! revoked keeps its keys, and can write a file with any head seq and any
//! board. Only the other files can tell. A file with head seq `B` holds every
//! control entry up to `B`, so two files that differ about the entries both
//! must hold cannot both be true; and the longest history says who was revoked.

use taskdeck_backup::restore::{FileSummary, summary};
use taskdeck_seal::{BackupContent, DevId, DeviceStatus, VerifiedBackup};

use crate::hex;

/// What one verified file says about the board's devices.
pub struct Witness {
    path: String,
    file: FileSummary,
    /// The control entries it proves: each one's seq and record, ascending.
    entries: Vec<(u64, Vec<u8>)>,
    /// It holds every control entry up to this seq.
    whole_to: u64,
    /// The devices its history gives.
    devices: Vec<Device>,
}

struct Device {
    dev: DevId,
    name: String,
    /// For a revoked one, the seq of the revoking entry and its author.
    revoked: Option<(u64, DevId)>,
}

impl Witness {
    pub fn new(path: String, v: &VerifiedBackup) -> Witness {
        let entries: Vec<(u64, Vec<u8>)> = v.history.iter().map(|r| (r.seq(), r.to_bytes())).collect();
        let head = match &v.content {
            BackupContent::Nightly { head, .. } => head.seq,
            BackupContent::Segment { first_seq, .. } => first_seq.saturating_sub(1),
        };
        let device = |d: &taskdeck_seal::DeviceRecord| Device {
            dev: d.dev,
            name: d.name.clone(),
            revoked: matches!(d.status, DeviceStatus::Revoked).then_some((d.status_seq, d.status_by)),
        };
        Witness {
            path,
            file: summary(v),
            whole_to: entries.last().map_or(head, |e| e.0.max(head)),
            devices: v.projection.devices().iter().map(device).collect(),
            entries,
        }
    }

    fn agrees(&self, other: &Witness) -> bool {
        let to = self.whole_to.min(other.whole_to);
        let up_to = |w: &'_ Witness| w.entries.partition_point(|e| e.0 <= to);
        self.entries[..up_to(self)] == other.entries[..up_to(other)]
    }

    fn name(&self, dev: &DevId) -> String {
        let name = self.devices.iter().find(|d| d.dev == *dev).map_or("the recovery sheet", |d| d.name.as_str());
        format!("\"{name}\" ({})", hex(&dev.0))
    }
}

/// What the files say together.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Advice {
    /// The lines `verify` prints after the files' own.
    pub lines: Vec<String>,
    /// The nightly file to start from.
    pub start: Option<String>,
    /// The files tell more than one history: none is advised.
    pub differ: bool,
}

/// Compares the verified files of one board (DEV-BKP-018).
pub fn weigh(files: &[Witness]) -> Advice {
    let mut stories: Vec<Vec<&Witness>> = Vec::new();
    for f in files {
        match stories.iter_mut().find(|s| s.iter().all(|w| w.agrees(f))) {
            Some(s) => s.push(f),
            None => stories.push(vec![f]),
        }
    }
    let mut a = Advice { differ: stories.len() > 1, ..Advice::default() };
    if a.differ {
        a.lines.push(format!(
            "STOP: these files tell {} different histories of the board's devices, and at most one is true. \
             Do not choose by the highest seq.",
            stories.len()
        ));
    }
    for (i, story) in stories.iter().enumerate() {
        let Some(newest) = story.iter().max_by_key(|w| w.entries.len()) else { continue };
        if a.differ {
            tell(&mut a.lines, i + 1, story, newest);
        } else {
            advise(&mut a, story, newest);
        }
    }
    if a.differ {
        a.lines.push(
            "The true history is the one that revokes the devices you did revoke. Take the other files out, and verify again."
                .into(),
        );
    }
    a
}

/// One of several histories: its files, and whom it says was revoked.
fn tell(lines: &mut Vec<String>, n: usize, story: &[&Witness], newest: &Witness) {
    lines.push(format!("history {n}, to the control entry at seq {}:", newest.file.last_control_seq));
    let mut nobody = true;
    for d in &newest.devices {
        if let Some((seq, by)) = &d.revoked {
            nobody = false;
            lines.push(format!("  {} was revoked at seq {seq} by {}", newest.name(&d.dev), newest.name(by)));
        }
    }
    if nobody {
        lines.push("  no device is revoked".into());
    }
    for w in story {
        lines.push(format!("  {}: written by {}", w.path, w.name(&w.file.writer.dev)));
    }
}

/// One history: the newest nightly file whose writer it still has as a device.
fn advise(a: &mut Advice, story: &[&Witness], newest: &Witness) {
    let gone = |w: &Witness| newest.devices.iter().find(|d| d.dev == w.file.writer.dev).and_then(|d| d.revoked);
    for w in story {
        if let Some((seq, _)) = gone(w) {
            let writer = newest.name(&w.file.writer.dev);
            a.lines.push(format!("{}: not for a start: its writer {writer} was revoked at seq {seq}", w.path));
        }
    }
    let fit = |w: &&&Witness| gone(w).is_none();
    let start = story.iter().filter(fit).filter(|w| w.file.file_type == 1).max_by_key(|w| (w.file.seq, w.file.written_ms));
    let Some(start) = start else {
        a.lines.push("no nightly file here is fit for a start".into());
        return;
    };
    a.start = Some(start.path.clone());
    let writer = start.name(&start.file.writer.dev);
    a.lines.push(format!("start from: {}: head seq {}, written by {writer}", start.path, start.file.seq));
    for w in story.iter().filter(fit).filter(|w| w.file.file_type != 1 && w.file.seq > start.file.seq) {
        a.lines.push(format!("  adds to it: {}", w.path));
    }
    a.lines.push(format!("  STOP if you lost or revoked {writer}: no file here records that"));
}

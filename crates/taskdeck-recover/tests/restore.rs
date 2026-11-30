//! Every backup kind restores to an identical state hash (SYNC_PLAN.md §6.8
//! gate; seal.md §21.6; device.md §15.2, §15.3, §15.8 step 3): a nightly file
//! alone, an older nightly file with the segments up to a newer one,
//! segments that overlap the nightly file, a Skip and a `ResetTo` inside the
//! segments; the start base and the 200 MiB split of a segment.

mod common;

use common::{Fx, busy};
use taskdeck_backup::restore::{
    OLDER_BACKUP, RESET_MISMATCH, Restore, SEGMENT_CHAIN, state_hash_of, summary,
};
use taskdeck_backup::write::{BaseRef, Common, SEGMENT_SPLIT, plan_segments, segment_start};
use taskdeck_core::apply as capply;
use taskdeck_seal::{BackupContent, CtlItem, Kind, ResetTo, SkipItem, frame_hash};

fn restore(
    fx: &Fx,
    start: &[u8],
    segments: &[Vec<u8>],
) -> Result<taskdeck_backup::restore::Restored, &'static str> {
    let keys = fx.typed_keys();
    let v = fx.read(start).expect("the start verifies");
    let segs = segments
        .iter()
        .map(|s| fx.read(s).expect("a segment verifies"))
        .collect();
    Restore::new(v, segs)
        .map_err(|e| e.code)?
        .replay(&keys)
        .map_err(|e| e.code)
}

/// A nightly file restores to its own state hash and board, at the genesis,
/// in the middle and at the head (SEAL-BKP-001, SEAL-BKP-002, ENG-HASH-001).
#[test]
fn a_nightly_file_restores_to_its_own_state_hash_seal_bkp_001() {
    let fx = busy();
    let k = fx.seq();
    for s in [1, 7, k / 2, k] {
        let file = fx.nightly(0, s);
        let v = fx.read(&file).expect("verifies");
        let BackupContent::Nightly { state_hash, .. } = &v.content else {
            panic!("a nightly file")
        };
        assert_eq!(*state_hash, fx.state_hash_at(s), "the file's hash at {s}");
        let r = restore(&fx, &file, &[]).expect("restores");
        assert_eq!(r.head.seq, s);
        assert_eq!(r.head.chain, fx.chains[s as usize]);
        assert_eq!(r.state_hash, fx.state_hash_at(s), "seq {s}");
        assert_eq!(r.board, fx.at[s as usize].board);
        assert_eq!(r.membership_bytes, fx.at[s as usize].membership);
        assert_eq!(state_hash_of(&r.board, &r.membership_bytes), r.state_hash);
    }
}

/// An older nightly file plus the segments up to a newer one restores to
/// the newer one's state hash; a segment that starts before the nightly
/// file's head, and one wholly before it, are used or set aside by their
/// chains, not their seqs (DEV-BKP-012, seal.md §21.6 step 11).
#[test]
fn an_older_nightly_and_segments_restore_to_the_newer_one_dev_bkp_012() {
    let fx = busy();
    let k = fx.seq();
    let (a, x) = (5, k / 2);
    let old = fx.nightly(0, a);
    let newer = fx.nightly(1, k);
    let BackupContent::Nightly {
        state_hash: want, ..
    } = fx.read(&newer).expect("verifies").content
    else {
        panic!("nightly")
    };
    assert_eq!(want, fx.state_hash_at(k));
    // Two consecutive segments.
    let segs = vec![fx.segment(0, a, x), fx.segment(1, x, k)];
    let r = restore(&fx, &old, &segs).expect("restores");
    assert_eq!((r.head.seq, r.state_hash), (k, want));
    assert_eq!(r.board, fx.state);
    // Given in the other order, the same.
    let rev: Vec<Vec<u8>> = segs.iter().rev().cloned().collect();
    assert_eq!(restore(&fx, &old, &rev).expect("restores").state_hash, want);
    // A segment that starts below the nightly file's head, and one wholly
    // below it (not needed, listed as unused).
    let segs = [
        fx.segment(0, 1, 2),
        fx.segment(1, 3, x),
        fx.segment(0, x, k),
    ];
    let v = fx.read(&old).expect("verifies");
    let rs = Restore::new(
        v,
        segs.iter().map(|s| fx.read(s).expect("verifies")).collect(),
    )
    .expect("chains");
    assert_eq!(rs.unused().len(), 1);
    assert_eq!(rs.head().seq, k);
    assert_eq!(
        rs.replay(&fx.typed_keys()).expect("replays").state_hash,
        want
    );
    // Only the first segment: the state at its end.
    assert_eq!(
        restore(&fx, &old, &[fx.segment(0, a, x)])
            .expect("restores")
            .state_hash,
        fx.state_hash_at(x)
    );
}

/// A segment whose chain does not meet the files before it, or differs at a
/// seq it shares with them, stops the restore with `recovery/segment_chain`
/// (DEV-BKP-012: the chain is recomputed for every entry).
#[test]
fn a_segment_that_does_not_continue_the_chain_is_refused_dev_bkp_012() {
    let fx = busy();
    let k = fx.seq();
    let old = fx.nightly(0, 10);
    // A gap: the segment starts after the nightly file's head.
    assert_eq!(
        restore(&fx, &old, &[fx.segment(0, 12, k)]).err(),
        Some(SEGMENT_CHAIN)
    );
    // The same seqs, written from a base at 8 but with the frames of 9 and
    // 10 swapped: its chain at 10 differs from the nightly file's.
    let meta = fx.meta(taskdeck_backup::meta::MetaKind::Segment);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &fx.history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: fx.rk.public(),
    };
    let base = BaseRef {
        seq: 8,
        membership: &fx.at[8].membership,
        chain: fx.chains[8],
    };
    let mut frames = fx.frames[8..k as usize].to_vec();
    frames.swap(0, 1);
    let input = taskdeck_backup::write::segment_input(&c, &base, k, frames).expect("input");
    let bad = taskdeck_seal::write_backup(&fx.devs[0], input, &mut taskdeck_seal::OsEntropy)
        .expect("written");
    assert_eq!(restore(&fx, &old, &[bad]).err(), Some(SEGMENT_CHAIN));
}

/// A Skip inside the segments: its target is not applied (engine.md §12.4
/// step 1, §17.3, ENG-SKIP-002); a Skip whose target lies before the start
/// file needs an older backup.
#[test]
fn a_skipped_command_is_not_applied() {
    let mut fx = busy();
    let phone = 1;
    let start = fx.seq();
    fx.cmd(phone, r#"{"op":"add","name":"the poison pill"}"#);
    let t = fx.seq();
    fx.cmd(0, r#"{"op":"add","name":"after the pill"}"#);
    let item = CtlItem::Skip(SkipItem {
        seq: t,
        frame_hash: frame_hash(&fx.frames[t as usize - 1]),
    });
    fx.ctl(0, vec![item]);
    fx.cmd(0, r#"{"op":"add","name":"after the skip"}"#);
    let k = fx.seq();
    let r = restore(&fx, &fx.nightly(0, start), &[fx.segment(0, start, k)]).expect("restores");
    let names: Vec<&str> = r.board.items.iter().map(|i| i.name.as_str()).collect();
    assert!(!names.contains(&"the poison pill"), "the target is skipped");
    assert!(names.contains(&"after the pill") && names.contains(&"after the skip"));
    assert_eq!(
        r.board.items.len() + 1,
        fx.state.items.len(),
        "the builder's fold applied the target"
    );
    // From a nightly file after the target, the Skip's target frame is not
    // held: an older backup is needed.
    let r = restore(&fx, &fx.nightly(0, t), &[fx.segment(0, t, k)]);
    assert_eq!(r.err(), Some(OLDER_BACKUP));
}

/// A `ResetTo` inside the segments: the board becomes `core`'s reset of the
/// state at the target, after the replay to it gave the entry's state hash
/// (engine.md §28.1); a `ResetTo` whose hash differs stops the restore.
#[test]
fn a_reset_to_inside_the_segments_is_applied() {
    let mut fx = busy();
    let start = fx.seq();
    fx.cmd(0, r#"{"op":"add","name":"kept by the reset"}"#);
    let t = fx.seq();
    fx.cmd(0, r#"{"op":"add","name":"undone by the reset"}"#);
    fx.cmd(1, r#"{"op":"set_notes","text":"undone notes"}"#);
    let before = fx.state.clone();
    let item = CtlItem::ResetTo(ResetTo {
        seq: t,
        state_hash: fx.state_hash_at(t),
        hash_version: 1,
    });
    fx.ctl(0, vec![item]);
    let k = fx.seq();
    let want = capply::reset(&fx.at[t as usize].board, &before).expect("core resets");
    let r = restore(&fx, &fx.nightly(0, start), &[fx.segment(0, start, k)]).expect("restores");
    assert_eq!(r.board, want);
    let names: Vec<&str> = r.board.items.iter().map(|i| i.name.as_str()).collect();
    assert!(names.contains(&"kept by the reset") && !names.contains(&"undone by the reset"));
    // A wrong state hash in the entry.
    let item = CtlItem::ResetTo(ResetTo {
        seq: t,
        state_hash: [9; 32],
        hash_version: 1,
    });
    fx.ctl(0, vec![item]);
    let k = fx.seq();
    let r = restore(&fx, &fx.nightly(0, start), &[fx.segment(0, start, k)]);
    assert_eq!(r.err(), Some(RESET_MISMATCH));
}

/// Frames of other kinds and refused frames change no board: a beat-kind
/// frame with a payload that is no beat is refused and the state is the
/// builder's (engine.md §13.1).
#[test]
fn refused_frames_leave_the_board_unchanged() {
    let mut fx = busy();
    let start = fx.seq();
    let f = fx.raw(0, Kind::Beat, b"not a beat".to_vec());
    let r = fx.classify(&f, None);
    assert!(matches!(r.class, taskdeck_seal::Class::Refuse));
    fx.commit(f, r, None);
    fx.cmd(1, r#"{"op":"add","name":"after the refused frame"}"#);
    let k = fx.seq();
    let r = restore(&fx, &fx.nightly(0, start), &[fx.segment(1, start, k)]).expect("restores");
    assert_eq!(r.state_hash, fx.state_hash_at(k));
}

/// Each file shows its writer, `written_ms` and the seq of its last control
/// entry (seal.md §21.6), and its `meta` reads back (DEV-BKP-004).
#[test]
fn each_file_shows_its_writer_and_last_control_entry_dev_bkp_004() {
    let fx = busy();
    let k = fx.seq();
    let v = fx.read(&fx.nightly(1, k)).expect("verifies");
    let s = summary(&v);
    assert_eq!(s.writer.dev, fx.dev(1));
    assert_eq!(s.writer_name.as_deref(), Some("Phone"));
    assert_eq!(
        s.last_control_seq,
        fx.history.last().expect("a record").seq()
    );
    assert_eq!(s.meta.expect("meta").writer_name, "Desk");
    assert_eq!(s.seq, k);
}

/// The start base of a segment (device.md §15.2, DEV-BKP-005): the base at
/// the last segment's seq while its membership lists the writer as current;
/// else the oldest later base that does, with the skipped seqs as a gap; a
/// segment of a revoked writer cannot start after its revocation.
#[test]
fn segment_start_follows_the_bases_dev_bkp_005() {
    let fx = busy();
    let laptop = fx.dev(2);
    let added = fx
        .history
        .iter()
        .find(|r| {
            r.items()
                .expect("items")
                .iter()
                .any(|i| matches!(i, CtlItem::DeviceAdded(d) if d.dev == laptop))
        })
        .expect("added")
        .seq();
    let revoked = fx
        .history
        .iter()
        .rev()
        .find(|r| {
            r.items()
                .expect("items")
                .iter()
                .any(|i| matches!(i, CtlItem::DeviceRevoked(_)))
        })
        .expect("revoked")
        .seq();
    let seqs = [1, added, added + 4, revoked - 1, revoked, fx.seq()];
    let bases: Vec<BaseRef> = seqs
        .iter()
        .map(|s| BaseRef {
            seq: *s,
            membership: &fx.at[*s as usize].membership,
            chain: fx.chains[*s as usize],
        })
        .collect();
    let s = segment_start(&bases, None, &laptop).expect("due");
    assert_eq!(
        (bases[s.base].seq, s.gap),
        (added, Some((2, added))),
        "its oldest base does not list it"
    );
    let s = segment_start(&bases, Some(added + 4), &laptop).expect("due");
    assert_eq!((bases[s.base].seq, s.gap), (added + 4, None));
    let s = segment_start(&bases, Some(added + 2), &laptop).expect("due");
    assert_eq!(
        (bases[s.base].seq, s.gap),
        (added + 4, Some((added + 3, added + 4))),
        "a missing base"
    );
    assert_eq!(
        segment_start(&bases, Some(revoked), &laptop),
        None,
        "revoked there"
    );
    let s = segment_start(&bases, None, &fx.dev(0)).expect("due");
    assert_eq!((bases[s.base].seq, s.gap), (1, None));
}

/// The 200 MiB split (device.md §15.3): consecutive segments, each ending at
/// a base whose membership lists the writer, as long as fits; one base
/// interval too large for a file still makes one segment.
#[test]
fn segments_split_at_bases_below_200_mib() {
    let fx = busy();
    let meta = fx.meta(taskdeck_backup::meta::MetaKind::Segment);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &fx.history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: fx.rk.public(),
    };
    let me = fx.dev(0);
    let seqs: Vec<u64> = (0..)
        .map(|i| 1 + 4 * i)
        .take_while(|s| *s <= fx.seq())
        .collect();
    let bases: Vec<BaseRef> = seqs
        .iter()
        .map(|s| BaseRef {
            seq: *s,
            membership: &fx.at[*s as usize].membership,
            chain: fx.chains[*s as usize],
        })
        .collect();
    // Small frames: one segment.
    let small = |_: u64| 1_000u64;
    let p = plan_segments(&c, &bases, 0, &me, &small);
    assert_eq!(p.len(), 1);
    assert_eq!(
        (p[0].first_seq, p[0].last_seq),
        (2, *seqs.last().expect("a base"))
    );
    // 30 MiB a frame: 120 MiB between bases, so each segment holds one interval.
    let big = |_: u64| 30 * 1_048_576u64;
    let p = plan_segments(&c, &bases, 0, &me, &big);
    assert_eq!(p.len(), bases.len() - 1);
    for (i, s) in p.iter().enumerate() {
        assert_eq!(
            (s.first_seq, s.last_seq),
            (bases[i].seq + 1, bases[i + 1].seq)
        );
    }
    // 12 MiB a frame: 48 MiB an interval, four intervals a segment.
    let mid = |_: u64| 12 * 1_048_576u64;
    let p = plan_segments(&c, &bases, 0, &me, &mid);
    for s in &p {
        let bytes: u64 = (s.first_seq..=s.last_seq).map(mid).sum();
        assert!(bytes <= SEGMENT_SPLIT, "{s:?}");
    }
    assert!(
        p.windows(2).all(|w| w[0].last_seq + 1 == w[1].first_seq),
        "consecutive"
    );
    assert_eq!(p.first().expect("one").last_seq, bases[4].seq);
    // 300 MiB a frame: one interval per segment, even over the split size.
    let huge = |_: u64| 300 * 1_048_576u64;
    assert_eq!(
        plan_segments(&c, &bases, 0, &me, &huge).len(),
        bases.len() - 1
    );
}

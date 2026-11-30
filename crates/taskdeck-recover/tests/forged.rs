//! Forged, truncated and re-signed backups are refused (SYNC_PLAN.md §6.8
//! gate), each at the step of seal.md §21.6 that the spec names
//! (SEAL-BKP-003), through the tool's own `verify` with the keys of the typed
//! sheet; a backup of another board or for another recovery key is refused
//! (SEAL-BKP-004); a forged segment stops a restore before anything is
//! written; a file of a revoked writer is shown for what it proves.

mod common;

use common::{Fx, busy, fixture_board};
use taskdeck_backup::meta::MetaKind;
use taskdeck_backup::restore::summary;
use taskdeck_backup::write::{Common, Confirmed, history_through, nightly_input};
use taskdeck_seal::{BackupContent, Head, HistoryRecord, OsEntropy, RecoverySeed, write_backup};

fn code(fx: &Fx, file: &[u8]) -> &'static str {
    match taskdeck_recover::verify(file, &fx.board, &fx.typed_keys()) {
        Ok(_) => "accepted",
        Err(e) => e.code,
    }
}

/// Truncated and padded files: steps 1 and 2 (SEAL-BKP-003, SEAL-GEN-008).
#[test]
fn truncated_files_are_refused_at_steps_1_and_2_seal_bkp_003() {
    let fx = busy();
    let file = fx.nightly(0, fx.seq());
    assert_eq!(code(&fx, &file), "accepted");
    assert_eq!(code(&fx, &file[..222]), "seal/backup_size");
    assert_eq!(code(&fx, &[]), "seal/backup_size");
    assert_eq!(
        code(&fx, &file[..file.len() - 1]),
        "seal/backup_header",
        "ct_len no longer matches"
    );
    assert_eq!(code(&fx, &file[..file.len() / 2]), "seal/backup_header");
    let mut longer = file.clone();
    longer.push(0);
    assert_eq!(code(&fx, &longer), "seal/backup_header");
    let mut magic = file.clone();
    magic[0] ^= 1;
    assert_eq!(code(&fx, &magic), "seal/backup_header");
}

/// A byte changed anywhere the signature covers, or in the signature:
/// step 5 (SEAL-SIG-006, SEAL-GEN-010: a strict verification), before any
/// byte of `ct` is opened or parsed (SEAL-GEN-009).
#[test]
fn a_changed_byte_fails_the_signature_at_step_5_seal_sig_006() {
    let fx = busy();
    let file = fx.nightly(0, fx.seq());
    for at in [
        87,
        95,
        103,
        130,
        143,
        143 + 100,
        file.len() - 65,
        file.len() - 1,
        file.len() - 33,
    ] {
        let mut f = file.clone();
        f[at] ^= 0x40;
        assert_eq!(code(&fx, &f), "seal/backup_signature", "byte {at}");
    }
    // The writer's key in the header replaced by another member's: the
    // signature no longer verifies under it.
    let other = fx.devs[1].public().sign_pk;
    let mut f = file.clone();
    f[39..71].copy_from_slice(&other);
    assert_eq!(code(&fx, &f), "seal/backup_signature");
}

/// A file of another board (step 3) and one sealed for another recovery key
/// (step 4) are refused; the board id and the keys come from the sheet,
/// never from the file (SEAL-BKP-004).
#[test]
fn another_board_or_another_recovery_key_is_refused_seal_bkp_004() {
    let fx = busy();
    let other = Fx::new(fixture_board("empty"));
    let theirs = other.nightly(0, 1);
    assert_eq!(
        code(&fx, &theirs),
        "seal/backup_board",
        "a file of another board"
    );
    // Our file, read with the keys of another sheet.
    let file = fx.nightly(0, fx.seq());
    let stranger = RecoverySeed::generate(&mut OsEntropy).expect("seed").keys();
    let r = taskdeck_recover::verify(&file, &fx.board, &stranger).map_err(|e| e.code);
    assert_eq!(r.err(), Some("seal/backup_recipient"));
    // The right sheet with the address of another board.
    let r = taskdeck_recover::verify(&file, &other.board, &fx.typed_keys()).map_err(|e| e.code);
    assert_eq!(r.err(), Some("seal/backup_board"));
}

/// Files a member signed over forged contents: a history record whose
/// signature fails is refused at step 9 (SEAL-BKP-008, SEAL-KIND-004), a
/// board that does not give the state hash at step 11 (SEAL-BKP-005: the
/// rest is parsed only after the history and the writer passed).
#[test]
fn re_signed_forgeries_are_refused_at_steps_9_and_11_seal_bkp_008() {
    let fx = busy();
    let s = fx.seq();
    let meta = fx.meta(MetaKind::Nightly);
    let roots = fx.roots_vec();
    let a = &fx.at[s as usize];
    let board = a.board.to_canonical_bytes();
    let head = Head {
        seq: s,
        chain: fx.chains[s as usize],
    };
    let write = |history: &[HistoryRecord], board: &[u8]| {
        let c = Common {
            board: fx.board,
            history,
            roots: &roots,
            read_token: Some("t"),
            meta: &meta,
            pinned_recovery: fx.rk.public(),
        };
        let st = Confirmed {
            membership: &a.membership,
            board,
            head,
            state_hash: fx.state_hash_at(s),
        };
        write_backup(
            &fx.devs[0],
            nightly_input(&c, &st).expect("input"),
            &mut OsEntropy,
        )
        .expect("the writer writes it")
    };
    assert_eq!(code(&fx, &write(&fx.history, &board)), "accepted");
    // A record's inner signature changed.
    let mut history: Vec<HistoryRecord> = fx.history.iter().map(common::dup).collect();
    let i = history.len() / 2;
    let mut bytes = history[i].to_bytes();
    let n = bytes.len();
    bytes[n - 1] ^= 1;
    history[i] = HistoryRecord::from_bytes(&bytes).expect("still one record");
    assert_eq!(code(&fx, &write(&history, &board)), "seal/backup_history");
    // The board of an earlier seq under the head's state hash.
    let earlier = fx.at[(s - 3) as usize].board.to_canonical_bytes();
    assert_ne!(earlier, board);
    assert_eq!(
        code(&fx, &write(&fx.history, &earlier)),
        "seal/backup_payload"
    );
    assert_eq!(history_through(&fx.history, s).len(), fx.history.len());
}

/// A segment whose frames a member replaced passes `seal`'s checks (its
/// chain is recomputed from its own `chain_before`), and the restore refuses
/// it where its chain meets the nightly file's; the output folder is left
/// unwritten (DEV-BKP-012).
#[test]
fn a_forged_segment_stops_the_restore_before_anything_is_written() {
    let fx = busy();
    let k = fx.seq();
    let start = fx.nightly(0, 10);
    let meta = fx.meta(MetaKind::Segment);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &fx.history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: fx.rk.public(),
    };
    let base = taskdeck_backup::write::BaseRef {
        seq: 6,
        membership: &fx.at[6].membership,
        chain: fx.chains[6],
    };
    let mut frames = fx.frames[6..k as usize].to_vec();
    frames.remove(5);
    frames.insert(2, fx.frames[11].clone());
    let input = taskdeck_backup::write::segment_input(&c, &base, k, frames).expect("input");
    let forged = write_backup(&fx.devs[0], input, &mut OsEntropy).expect("written");
    assert_eq!(code(&fx, &forged), "accepted", "seal cannot see it");
    let dir = tempfile::tempdir().expect("tmp");
    let out = dir.path().join("restored");
    let r =
        taskdeck_recover::restore_to_folder(&out, &start, &[forged], &fx.board, &fx.typed_keys());
    assert_eq!(r.err().map(|e| e.code), Some("recovery/segment_chain"));
    assert!(!out.exists(), "nothing written");
}

/// A device revoked at seq `k` can still write a file that verifies, with
/// its history cut before `k` (seal.md §21.6, after the projection): the
/// tool shows its writer and the seq of its last control entry, below the
/// revocation, so the user sees what the file proves, and it restores only
/// to its own state.
#[test]
fn a_revoked_writers_file_shows_what_it_proves() {
    let fx = busy();
    let laptop = 2;
    let revoked = fx
        .history
        .iter()
        .rev()
        .find(|r| {
            r.dev() == fx.dev(0)
                && r.items()
                    .expect("items")
                    .iter()
                    .any(|i| matches!(i, taskdeck_seal::CtlItem::DeviceRevoked(_)))
        })
        .expect("the revocation")
        .seq();
    let s = revoked - 1;
    let file = fx.nightly(laptop, s);
    let v = fx.read(&file).expect("it verifies");
    let sm = summary(&v);
    assert_eq!(sm.writer.dev, fx.dev(laptop));
    assert!(sm.last_control_seq < revoked);
    let BackupContent::Nightly { state_hash, .. } = v.content else {
        panic!("nightly")
    };
    assert_eq!(state_hash, fx.state_hash_at(s));
    // After the revocation it cannot write one: seal refuses a writer that
    // is no current device of the membership it is given.
    let meta = fx.meta(MetaKind::Nightly);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &fx.history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: fx.rk.public(),
    };
    let k = fx.seq();
    let board = fx.at[k as usize].board.to_canonical_bytes();
    let st = Confirmed {
        membership: &fx.at[k as usize].membership,
        board: &board,
        head: Head {
            seq: k,
            chain: fx.chains[k as usize],
        },
        state_hash: fx.state_hash_at(k),
    };
    let r = write_backup(
        &fx.devs[laptop],
        nightly_input(&c, &st).expect("input"),
        &mut OsEntropy,
    );
    assert_eq!(r.err().map(|e| e.code()), Some("seal/backup_writer"));
}

/// A history whose Genesis item names another salt, signed by the board's
/// own recovery key, does not give the sheet's board id: rejected at step 9
/// with `seal/backup_history` (SEAL-KEY-017; SEAL-KEY-005: the board id is
/// `H(ctx("board") ‖ rsign_pk ‖ salt)[0..16]`).
#[test]
fn a_genesis_of_another_salt_is_refused_seal_key_017() {
    let fx = busy();
    assert_eq!(taskdeck_seal::board_id(&fx.rk.public().sign_pk, &fx.salt), fx.board, "SEAL-KEY-005");
    let items = fx.history[0].items().expect("items");
    let taskdeck_seal::CtlItem::Genesis(mut g) = items[0].clone() else { panic!("the genesis") };
    g.salt[0] ^= 1;
    let items = vec![taskdeck_seal::CtlItem::Genesis(g)];
    let entry_id = taskdeck_seal::new_entry_id(&mut OsEntropy).expect("id");
    let signer = taskdeck_seal::Signer::Recovery(&fx.rk, fx.board);
    let payload = taskdeck_seal::ctl_payload(&items, &signer, &fx.board, 1, &entry_id, common::T0).expect("payload");
    let opened = taskdeck_seal::Opened {
        entry_id,
        kind: taskdeck_seal::Kind::Ctl,
        at_ms: common::T0,
        based_on: Head { seq: 0, chain: fx.chains[0] },
        payload,
        items: None,
        beat: None,
        snap: None,
    };
    let mut history: Vec<HistoryRecord> = fx.history.iter().map(common::dup).collect();
    history[0] = HistoryRecord::from_accepted(1, &fx.frames[0], &opened).expect("a record");
    let s = fx.seq();
    let meta = fx.meta(MetaKind::Nightly);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: fx.rk.public(),
    };
    let board = fx.at[s as usize].board.to_canonical_bytes();
    let st = Confirmed {
        membership: &fx.at[s as usize].membership,
        board: &board,
        head: Head { seq: s, chain: fx.chains[s as usize] },
        state_hash: fx.state_hash_at(s),
    };
    let file = write_backup(&fx.devs[0], nightly_input(&c, &st).expect("input"), &mut OsEntropy).expect("written");
    assert_eq!(code(&fx, &file), "seal/backup_history");
}

/// A writer seals only to the recovery key pinned on it: a pinned key that
/// is not the membership's current one writes nothing (SEAL-BKP-006).
#[test]
fn a_writer_with_another_pinned_key_writes_nothing_seal_bkp_006() {
    let fx = busy();
    let s = fx.seq();
    let other = RecoverySeed::generate(&mut OsEntropy).expect("seed").keys();
    let meta = fx.meta(MetaKind::Nightly);
    let roots = fx.roots_vec();
    let c = Common {
        board: fx.board,
        history: &fx.history,
        roots: &roots,
        read_token: Some("t"),
        meta: &meta,
        pinned_recovery: other.public(),
    };
    let board = fx.at[s as usize].board.to_canonical_bytes();
    let st = Confirmed {
        membership: &fx.at[s as usize].membership,
        board: &board,
        head: Head { seq: s, chain: fx.chains[s as usize] },
        state_hash: fx.state_hash_at(s),
    };
    let r = write_backup(&fx.devs[0], nightly_input(&c, &st).expect("input"), &mut OsEntropy);
    assert_eq!(r.err().map(|e| e.code()), Some("seal/backup_unpinned"));
}

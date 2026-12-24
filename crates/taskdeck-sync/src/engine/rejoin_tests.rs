//! A rejoin goes forward (§19.7, ENG-BOOT-009, ENG-BOOT-010). A relay decides when a device is
//! asked to rejoin and which snapshots it is shown, so what it is shown is held against what
//! the device already has. The rejoin that goes well is in `relay_tests`.

use super::duty::vouched;
use super::kit_tests::Node;
use super::rkit_tests::{Net, board, pair};
use crate::{
    AlarmKind, BlobMeta, BlobOk, BlobRequest, DeviceStatus, Effect, Event, Head, Operation, Page, REJOIN_HISTORY,
    Sealer, SealedBlob, SessionState, SnapInfo, SnapRecord, SnapshotMaterial, StopKind, UserAction, Verdict, state_hash,
};

const DAY: u64 = 86_400_000;

/// The page that makes a device offer a rejoin: the log after its head is gone, says the relay.
fn gone(n: &mut Node, floor: u64) {
    let head = Head { seq: n.e.status().head.seq.max(floor), chain: [9; 32] };
    n.fx.clear();
    n.feed(Event::Page {
        req: None,
        page: Page { head, relay_now: n.wall, floor, purge_floor: 0, more: false, truncated: true, fenced: false, entries: vec![] },
    });
}

/// Confirms the rejoin and answers its blob requests from `shown` alone. The seqs of the
/// snapshots the device fetched.
fn confirm(n: &mut Node, shown: &[(BlobMeta, Vec<u8>)]) -> Vec<u64> {
    let mut fetched = Vec::new();
    n.feed(Event::User(UserAction::ConfirmRejoin));
    for _ in 0..50 {
        let Some(fx) = n.fx.pop_front() else { return fetched };
        if let Effect::Blob { req, op } = fx {
            let result = match op {
                BlobRequest::List => Ok(BlobOk::List(shown.iter().map(|s| s.0.clone()).collect())),
                BlobRequest::Fetch { id, .. } => {
                    fetched.extend(shown.iter().filter(|s| s.0.id == id).map(|s| s.0.seq));
                    Ok(BlobOk::Parts(shown.iter().filter(|s| s.0.id == id).map(|s| s.1.clone()).collect()))
                }
                _ => continue,
            };
            n.feed(Event::BlobResult { req, result });
        }
    }
    fetched
}

fn meta(blob: &SealedBlob, seq: u64, author: [u8; 16]) -> BlobMeta {
    BlobMeta {
        id: blob.id,
        purpose: 1,
        seq,
        author,
        size: blob.bytes.len() as u64,
        parts: blob.parts,
        sha256: blob.sha256,
        complete: true,
    }
}

/// A snapshot at `seq` of `n`'s board bytes and `membership`, sealed by `n` under the epoch of `n`'s own `M_K`.
fn sealed(n: &mut Node, seq: u64, membership: &[u8]) -> (BlobMeta, Vec<u8>) {
    let under = n.e.mk.clone().expect("a membership");
    sealed_under(n, seq, membership, &under)
}

/// The same, under the epoch of `under`.
fn sealed_under(n: &mut Node, seq: u64, membership: &[u8], under: &crate::fake::FakeMembership) -> (BlobMeta, Vec<u8>) {
    let board = n.board_bytes();
    let hash = {
        let st = crate::StateMachine::load(&n.e.sm, &board).expect("loads");
        crate::StateMachine::board_hash(&n.e.sm, &st)
    };
    let material = SnapshotMaterial {
        seq,
        chain: [7; 32],
        hash_version: 1,
        state_hash: state_hash(1, &hash, membership),
        board,
        membership: membership.to_vec(),
    };
    let blob = n.e.sealer.seal_snapshot(under, &material).expect("sealed");
    (meta(&blob, seq, n.dev()), blob.bytes.clone())
}

fn membership(n: &Node) -> Vec<u8> {
    n.e.sealer().membership_bytes(n.e.mk.as_ref().expect("a membership"))
}

/// Nothing of the device's own was given up: its log, board and membership are the ones it had.
fn stayed(n: &Node, before: &(Head, Vec<u8>, Vec<u8>)) {
    let st = n.e.status();
    assert_eq!((st.head, n.board_bytes(), membership(n)), *before);
    assert!(st.stops.iter().any(|s| s.kind == StopKind::Stranded), "{:?}", st.stops);
}

fn held(n: &Node) -> (Head, Vec<u8>, Vec<u8>) {
    (n.e.status().head, n.board_bytes(), membership(n))
}

fn three(seed: u64) -> (Net, Node, Node, Node) {
    let (mut net, mut a) = board(seed);
    let mut b = pair(&mut net, &mut a, seed + 1, "Laptop", 1);
    let mut c = pair(&mut net, &mut a, seed + 2, "Phone", 2);
    net.settle(&mut [&mut a, &mut b, &mut c]);
    (net, a, b, c)
}

/// A relay that names a floor above a caught-up device's head, and then shows it only a genuine,
/// acknowledged snapshot from before that head, used to put the device back on it: its log cut,
/// its later edits and counters gone, and no alarm.
// spec: ENG-BOOT-009
#[test]
fn a_rejoin_never_takes_a_device_back_behind_its_own_log() {
    let (mut net, mut a, mut b, mut c) = three(191);
    let mut k = 0u64;
    while net.log_len() < 70 {
        k += 1;
        a.set(k, (k % 50) as u8, k as i64);
        net.settle(&mut [&mut a, &mut b, &mut c]);
    }
    for _ in 0..3 {
        for n in [&mut a, &mut b, &mut c] {
            n.advance(DAY);
        }
        net.settle(&mut [&mut a, &mut b, &mut c]);
    }
    let rec = a.e.registry.snapshots.iter().find(|r| r.info.seq == 64).expect("the snapshot at 64").clone();
    let old = (
        BlobMeta {
            id: rec.info.blob,
            purpose: 1,
            seq: 64,
            author: rec.author,
            size: rec.info.size,
            parts: rec.info.parts,
            sha256: rec.info.sha256,
            complete: true,
        },
        vec![],
    );
    let before = held(&c);
    assert!(before.0.seq > 70);
    gone(&mut c, before.0.seq + 2);
    assert_eq!(c.e.status().session, SessionState::Rejoining);
    // The relay lowers its floor again once the device waits for its user.
    c.feed(Event::Page {
        req: None,
        page: Page { head: before.0, relay_now: c.wall, floor: 1, purge_floor: 0, more: false, truncated: false, fenced: false, entries: vec![] },
    });
    assert_eq!(confirm(&mut c, &[old]), Vec::<u64>::new(), "it is not even fetched");
    stayed(&c, &before);
    assert!(c.store.truncations.is_empty() || c.store.truncations.iter().all(|t| *t <= 64), "{:?}", c.store.truncations);
}

/// A device revoked by an entry this device holds could seal a snapshot of the membership from
/// before its revocation, under the root it still has. Taking it put the revoked device back in
/// on the device that rejoined.
// spec: ENG-BOOT-009
#[test]
fn a_rejoin_does_not_undo_a_revocation_the_device_has_applied() {
    let (mut net, mut a, mut b, mut c) = three(201);
    let (with_c, c_dev) = (membership(&c), c.dev());
    a.feed(Event::Op { ticket: 9, op: Operation::Revoke { dev: c_dev, replace: false } });
    net.settle(&mut [&mut a, &mut b]);
    let status = |n: &Node| n.e.status().devices.iter().find(|d| d.dev == c_dev).map(|d| d.status);
    assert_eq!((status(&a), status(&b)), (Some(DeviceStatus::Revoked), Some(DeviceStatus::Revoked)));
    let before = held(&b);
    let s = 64 * (before.0.seq / 64 + 2);

    // Sealed by the revoked device, under the epoch before the rotation that revoked it.
    let by_c = sealed(&mut c, s, &with_c);
    // The same history cut short, sealed under the current epoch: the epoch alone does not decide.
    let by_a = sealed(&mut a, s + 64, &with_c);
    // The history as it is, the revocation in it: only the epoch it is sealed under says who had
    // the root, and so who could have written the board in it.
    let (now, old) = (membership(&a), c.e.mk.clone().expect("a membership"));
    let whole = sealed_under(&mut a, s + 128, &now, &old);
    for (forged, writer) in [(by_c, c_dev), (by_a, a.dev()), (whole, a.dev())] {
        gone(&mut b, s + 1);
        b.e.boot.own = None;
        b.e.meta.stops.clear();
        b.e.sess.state = SessionState::Reconciling;
        gone(&mut b, s + 1);
        confirm(&mut b, &[forged]);
        stayed(&b, &before);
        assert_eq!(status(&b), Some(DeviceStatus::Revoked));
        let named = |x: &&crate::AlarmRecord| x.kind == AlarmKind::BlobFailure && x.code.as_deref() == Some(REJOIN_HISTORY);
        assert!(b.e.status().alarms.iter().filter(named).any(|x| x.author == Some(writer)));
        b.e.meta.alarms.clear();
    }
}

/// A snapshot with every control entry of the board, but from before edits of this device: taking
/// it put the device's own counter back, and its next edits went out under counters it had used.
// spec: ENG-BOOT-009
#[test]
fn a_rejoin_takes_back_no_counter() {
    let (mut net, mut a, mut b, mut c) = three(221);
    let earlier = membership(&a);
    b.set(1, 1, 1);
    net.settle(&mut [&mut a, &mut b, &mut c]);
    let before = held(&b);
    let s = 64 * (before.0.seq / 64 + 2);
    let stale = sealed(&mut a, s, &earlier);
    gone(&mut b, s + 1);
    assert_eq!(confirm(&mut b, &[stale]), [s], "fetched, opened and refused");
    stayed(&b, &before);
}

/// The end of a rejoin asks the board's record of the snapshot, not the device's own verdict.
// spec: ENG-BOOT-010
#[test]
fn a_rejoin_whose_snapshot_nobody_else_vouched_for_goes_on_looking() {
    let (mut net, mut a, mut b, mut c) = three(231);
    let mut k = 0u64;
    while net.log_len() < 70 {
        k += 1;
        a.set(k, (k % 50) as u8, k as i64);
        net.settle(&mut [&mut a, &mut b, &mut c]);
    }
    for _ in 0..3 {
        for n in [&mut a, &mut b, &mut c] {
            n.advance(DAY);
        }
        net.settle(&mut [&mut a, &mut b, &mut c]);
    }
    let rec = c.e.registry.snapshots.iter().find(|r| r.info.seq == 64).expect("the snapshot at 64").clone();
    let mut others: Vec<Node> = [a, b, c].into_iter().filter(|n| n.dev() != rec.author).collect();
    let (mut c, third) = (others.pop().expect("a device that rejoins"), others[0].dev());
    for (acked, session) in [(false, SessionState::Rejoining), (true, c.e.status().session)] {
        let r = c.e.registry.snapshots.iter_mut().find(|r| r.info.seq == 64).expect("the snapshot at 64");
        *r = rec.clone();
        r.own = Some(Verdict::Ack);
        r.verdicts.retain(|v| acked || v.0 != third);
        let was = c.e.sess.state;
        c.e.boot.confirmed = true;
        c.e.boot.cur = Some(super::boot::Candidate {
            meta: BlobMeta {
                id: rec.info.blob,
                purpose: 1,
                seq: 64,
                author: rec.author,
                size: rec.info.size,
                parts: rec.info.parts,
                sha256: rec.info.sha256,
                complete: true,
            },
            hash: rec.info.hash,
            hash_version: rec.info.hash_version,
            inflated: rec.info.inflated,
            epoch: rec.info.epoch,
            announced: Some(rec.entry_seq),
        });
        c.e.rejoin_at_head();
        assert_eq!((c.e.sess.state, c.e.boot.confirmed), (session, !acked), "acknowledged by a third device: {acked}");
        c.e.sess.state = was;
    }
}

/// The rejoining device took its state from the snapshot, so its own verdict says nothing about
/// it; and a board of two has nobody else to ask.
// spec: ENG-BOOT-010
#[test]
fn a_rejoin_ends_only_on_a_snapshot_a_third_device_vouches_for() {
    let (net, a, b, c) = three(211);
    drop(net);
    let (writer, own, third) = (a.dev(), b.dev(), c.dev());
    let devices = a.e.vk.devices.clone();
    let two: Vec<_> = devices.iter().filter(|d| d.dev != third).cloned().collect();
    let info = SnapInfo { seq: 64, hash: [0; 32], hash_version: 1, blob: [1; 16], sha256: [2; 32], size: 67, parts: 1, inflated: 1, epoch: 1 };
    let rec = |own_v, verdicts: &[(crate::Dev, Verdict)]| SnapRecord {
        entry_seq: 65,
        author: writer,
        info: info.clone(),
        own: own_v,
        verdicts: verdicts.iter().map(|(d, v)| (*d, *v, 66)).collect(),
        entry_clock: 0,
    };
    let (ack, no) = (Verdict::Ack, Verdict::Mismatch);
    assert!(vouched(&rec(Some(ack), &[(third, ack)]), &own, &devices));
    assert!(!vouched(&rec(Some(ack), &[]), &own, &devices), "its own verdict alone");
    assert!(!vouched(&rec(Some(ack), &[(writer, ack), (own, ack)]), &own, &devices), "the writer's and its own");
    assert!(!vouched(&rec(Some(ack), &[(third, no)]), &own, &devices));
    assert!(!vouched(&rec(Some(no), &[(third, ack)]), &own, &devices));
    assert!(vouched(&rec(Some(ack), &[]), &own, &two), "nobody else is there to ask");
    assert!(!vouched(&rec(Some(no), &[]), &own, &two));
}

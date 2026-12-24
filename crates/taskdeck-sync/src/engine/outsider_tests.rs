//! Regressions for the second outsider review (stage `hardening`, H17-S): each test
//! replays an attack by a relay (or by anyone holding a relay-facing position) against
//! the engine over the tests' hub, and shows that the engine no longer does what the
//! attack needs.

use super::kit_tests::{Hub, Node, creator, join};
use super::rkit_tests::{board, pair};
use crate::model::Sealer as _;
use crate::toy::ToyCommand;
use crate::{
    AlarmKind, AppendResult, DeviceStatus, Effect, Event, Head, Operation, Page, PageEntry, RelayRefusal, StopKind,
    Welcome,
};

/// What a lying relay tells one device about itself: the head, counter and seq it had
/// before it stored that device's last batch.
#[derive(Clone, Copy)]
struct Lie {
    head: Head,
    last_ctr: u64,
    last_seq: u64,
}

/// Serves `n` as the hub does, except that while `lie` is set its welcomes and pages
/// show the relay as it was before the lie began. When `trap` is set, the first batch of
/// two or more frames is stored as sent (the other devices get it), and `n` hears
/// `conflict` with seq 0 for the first frame and `skipped` for the rest; the lie then
/// holds until `n`'s next append, which is answered honestly.
fn serve_lying(hub: &mut Hub, n: &mut Node, trap: &mut bool, lie: &mut Option<Lie>) {
    serve_lying_with(hub, n, trap, lie, None);
}

/// As `serve_lying`, except that with `replay` the trapped frame is answered `conflict`
/// with that seq and frame (a genuine earlier frame of `n`'s own) instead of seq 0.
fn serve_lying_with(hub: &mut Hub, n: &mut Node, trap: &mut bool, lie: &mut Option<Lie>, replay: Option<(u64, Vec<u8>)>) {
    for _ in 0..10_000 {
        let Some(fx) = n.fx.pop_front() else { return };
        let welcome = |hub: &Hub, n: &Node, lie: &Option<Lie>| match lie {
            Some(l) => Welcome {
                head: l.head,
                last_ctr: Some(l.last_ctr),
                last_seq: Some(l.last_seq),
                relay_now: n.wall,
                floor: 1,
                purge_floor: 0,
                fenced: false,
                fence: None,
                appends_left: None,
                push: false,
            },
            None => hub.welcome(n),
        };
        match fx {
            Effect::Connect { .. } => n.feed(Event::Connected { push: false }),
            Effect::Hello => {
                let w = welcome(hub, n, lie);
                n.feed(Event::Welcome(w));
            }
            Effect::Read { req, after, limit } => {
                let page = match lie {
                    Some(l) => {
                        let entries: Vec<PageEntry> = hub
                            .log
                            .iter()
                            .filter(|(s, _)| *s > after && *s <= l.head.seq)
                            .take(limit as usize)
                            .map(|(s, f)| PageEntry { seq: *s, at: 0, frame: f.clone() })
                            .collect();
                        Page {
                            head: l.head,
                            relay_now: n.wall,
                            floor: 1,
                            purge_floor: 0,
                            more: false,
                            truncated: false,
                            fenced: false,
                            entries,
                        }
                    }
                    None => hub.page(n, after, limit),
                };
                n.feed(Event::Page { req: Some(req), page });
            }
            Effect::Append { req, frames } => {
                if *trap && frames.len() >= 2 {
                    *trap = false;
                    let head = hub.head(n.e.sealer());
                    let (last_ctr, last_seq) = hub.ctrs.get(&n.dev()).copied().unwrap_or((0, 0));
                    let honest = hub.append(n.e.sealer(), frames);
                    assert!(honest.iter().all(|r| matches!(r, AppendResult::New { .. })), "{honest:?}");
                    *lie = Some(Lie { head, last_ctr, last_seq });
                    let first = match &replay {
                        Some((seq, frame)) => AppendResult::Conflict { seq: *seq, frame: frame.clone() },
                        None => AppendResult::Conflict { seq: 0, frame: Vec::new() },
                    };
                    let mut results = vec![first];
                    results.resize(honest.len(), AppendResult::Skipped);
                    n.feed(Event::AppendResults { req, results });
                } else {
                    *lie = None;
                    let results = hub.append(n.e.sealer(), frames);
                    n.feed(Event::AppendResults { req, results });
                }
            }
            _ => {}
        }
    }
    panic!("the node did not settle");
}

/// H1 (the report's sequence): x at counter c and y at c + 1 go in one batch; the relay
/// stores both and serves them to the other device, answers x with `conflict` seq 0 and y
/// with `skipped`, and welcomes the sender with the head and counter from before the
/// batch, so that its reconcile ends at once. The engine used to re-seal x under c + 2,
/// and the other device applied x twice. Now the claim is refuted by the device's own
/// reconcile (its log never reached counter c): an alarm, x keeps its frame, and the
/// honest resend settles both records once.
// spec: ENG-RECON-010 ENG-RECON-006 ENG-HALT-001
#[test]
fn a_seq_zero_conflict_the_log_contradicts_seals_nothing_again() {
    let (mut a, f1) = creator(171);
    let mut hub = Hub::with_genesis(&a, &f1);
    let mut b = join(&mut hub, &mut a, 172, "Laptop");
    a.set(1, 1, 10);
    hub.settle(&mut [&mut a, &mut b]);
    assert_eq!(b.e.confirmed().0.keys[&1].0, 10);

    // x and y are queued while A is offline, so that they are sealed into one batch.
    a.feed(Event::Disconnected { unreachable: false, paused_until_ms: None });
    a.enqueue(2, ToyCommand::Add { key: 1, delta: 1 }); // x
    a.set(3, 2, 5); // y
    a.tick(60_000);
    let x_id = a.e.outbox[0].r.entry_id;
    let (mut trap, mut lie) = (true, None);
    serve_lying(&mut hub, &mut a, &mut trap, &mut lie);
    assert!(!trap, "the batch of x and y was sent");
    let stored = hub.log.len();
    // The new reconcile the conflict asks for (a millisecond later): the welcome still lies.
    a.tick(1);
    serve_lying(&mut hub, &mut a, &mut trap, &mut lie);

    // The claim is refuted at once: x keeps its frame and its counter.
    let x = &a.e.outbox[a.e.rec_index(&x_id).expect("x is still queued")].r;
    assert!(x.ctr.is_some(), "x keeps its counter");
    assert!(x.frame.is_some(), "x keeps its frame");
    assert!(
        a.e.meta.alarms.iter().any(|al| al.kind == AlarmKind::RelayProtocol && al.code.as_deref() == Some("relay/conflict")),
        "the contradicted claim raises relay_protocol"
    );
    assert_eq!(a.e.meta.conflicts, 0, "a claim counts toward no identity_clone");
    // Nothing was sent again before the next welcome the session asks for on its own.
    assert_eq!(hub.log.len(), stored);

    // B, served honestly, applies x and y once.
    hub.settle(&mut [&mut b]);
    // A's next poll: the relay still lies, then answers the resend honestly.
    for _ in 0..4 {
        a.tick(30_000);
        serve_lying(&mut hub, &mut a, &mut trap, &mut lie);
    }
    hub.settle(&mut [&mut a, &mut b]);
    assert_eq!(hub.log.len(), stored, "no frame was sealed again");
    for n in [&a, &b] {
        assert_eq!(n.e.confirmed().0.keys[&1].0, 11, "x applied exactly once");
        assert_eq!(n.e.confirmed().0.keys[&2].0, 5);
        assert!(n.e.meta.stops.iter().all(|s| s.kind != StopKind::IdentityClone && s.kind != StopKind::ForeignSigner));
    }
    assert!(a.e.status().halt.is_none());
    assert_eq!(a.e.status().queued, 0);
}

/// H1, a replayed own frame (the H17 reviewer's case): the relay answers x's conflict with a
/// genuine earlier frame of the sender's own, at another counter. It opens as the device's
/// own, so the engine used to take it for a copy's frame at x's counter: `restored_copy`, x
/// re-sealed at once (the other device applied it twice), and three such replays stopped
/// the device with `identity_clone`. A frame counts only when it opens as the device's own
/// at x's counter; any other is a claim, settled from the device's own log.
// spec: ENG-RECON-006 ENG-RECON-010 ENG-HALT-001
#[test]
fn a_replayed_own_frame_at_another_counter_seals_nothing_again() {
    let (mut a, f1) = creator(175);
    let mut hub = Hub::with_genesis(&a, &f1);
    let mut b = join(&mut hub, &mut a, 176, "Laptop");
    a.set(1, 1, 10);
    hub.settle(&mut [&mut a, &mut b]);
    assert_eq!(b.e.confirmed().0.keys[&1].0, 10);
    let me = a.dev();

    let mut stored = 0;
    for round in 0..3u64 {
        // The latest frame of A's own the relay holds: a genuine one, at a lower counter.
        let (rseq, rframe) = hub
            .log
            .iter()
            .rev()
            .find(|(_, f)| a.e.sealer().frame_author(f).is_ok_and(|(d, _)| d == me))
            .cloned()
            .expect("an own frame in the log");
        a.feed(Event::Disconnected { unreachable: false, paused_until_ms: None });
        a.enqueue(10 + 2 * round, ToyCommand::Add { key: 1, delta: 1 }); // x
        a.set(11 + 2 * round, 2, 5 + round as i64); // y
        a.tick(60_000);
        let x_id = a.e.outbox.iter().find(|r| r.r.ack.is_none()).expect("x is queued").r.entry_id;
        let (mut trap, mut lie) = (true, None);
        serve_lying_with(&mut hub, &mut a, &mut trap, &mut lie, Some((rseq, rframe)));
        assert!(!trap, "the batch of x and y was sent");
        stored = hub.log.len();
        a.tick(1);
        serve_lying(&mut hub, &mut a, &mut trap, &mut lie);

        if let Some(i) = a.e.rec_index(&x_id) {
            let x = &a.e.outbox[i].r;
            assert!(x.frame.is_some() || x.ack.is_some(), "round {round}: x is not cleared for re-sealing");
        }
        assert!(a.e.meta.alarms.iter().all(|al| al.kind != AlarmKind::RestoredCopy), "no restored_copy on a replay");
        assert_eq!(a.e.meta.conflicts, 0, "a replay counts toward no identity_clone");
        for _ in 0..4 {
            a.tick(30_000);
            serve_lying(&mut hub, &mut a, &mut trap, &mut lie);
        }
        hub.settle(&mut [&mut a, &mut b]);
        assert_eq!(hub.log.len(), stored, "round {round}: no frame was sealed again");
        for n in [&a, &b] {
            assert_eq!(n.e.confirmed().0.keys[&1].0, 11 + round as i64, "round {round}: x applied exactly once");
        }
    }
    assert!(
        a.e.meta.alarms.iter().any(|al| al.kind == AlarmKind::RelayProtocol && al.code.as_deref() == Some("relay/conflict")),
        "the replay raises relay_protocol"
    );
    for n in [&a, &b] {
        assert!(n.e.meta.stops.iter().all(|s| s.kind != StopKind::IdentityClone && s.kind != StopKind::ForeignSigner));
    }
    assert!(a.e.status().halt.is_none());
    assert_eq!(a.e.status().queued, 0);
    assert_eq!(hub.log.len(), stored);
}

/// H1, the cases a seq-0 claim may still lead to (ENG-RECON-010): when the device's own
/// log has passed the record's counter without its frame (another frame holds it, or a
/// rejoin passed over it), the record is sealed again; when the log holds the record's
/// frame at or above the relay's own floor, the claim was false: an alarm, nothing sealed.
// spec: ENG-RECON-010
#[test]
fn a_seq_zero_claim_is_settled_by_the_devices_own_log() {
    let (mut a, f1) = creator(173);
    let mut hub = Hub::with_genesis(&a, &f1);
    a.set(1, 1, 10);
    a.set(2, 2, 20);
    hub.settle(&mut [&mut a]);
    let last = a.e.me().map(|d| d.last_ctr).unwrap();
    assert!(last >= 2);

    // x is sealed and its append is lost.
    a.set(3, 3, 30);
    let Some(Effect::Append { .. }) = a.fx.pop_front() else { panic!("x was sent") };
    let x_id = a.e.outbox[0].r.entry_id;
    assert!(a.e.outbox[0].r.frame.is_some());

    // The log has passed x's counter without x's frame (as after a rejoin over it).
    a.e.outbox[0].r.ctr = Some(last);
    a.e.send.claims.push((x_id, last, true));
    a.e.settle_claims();
    let x = &a.e.outbox[a.e.rec_index(&x_id).unwrap()].r;
    assert!(x.frame.is_none() && x.ctr.is_none(), "cleared for re-sealing");
    assert!(a.e.meta.alarms.iter().all(|al| al.kind != AlarmKind::RelayProtocol));

    // The log holds the record's frame at a seq at or above the relay's floor: a false claim.
    a.e.outbox[0].r.ctr = Some(last);
    a.e.outbox[0].r.frame = Some(vec![1; 700]);
    a.e.outbox[0].r.seen = Some(a.e.l);
    a.e.send.claims.push((x_id, last, true));
    a.e.settle_claims();
    let x = &a.e.outbox[a.e.rec_index(&x_id).unwrap()].r;
    assert_eq!(x.ctr, Some(last), "a record the log holds is never sealed again");
    assert!(a.e.meta.alarms.iter().any(|al| al.kind == AlarmKind::RelayProtocol && al.code.as_deref() == Some("relay/conflict")));
    assert!(a.e.meta.stops.is_empty(), "no stop on the relay's word");
}

fn revoked_claim() -> Event<ToyCommand> {
    Event::RelayRefused {
        req: None,
        refusal: RelayRefusal { status: 403, code: "relay/revoked".into(), until: None, head: None, index: None },
    }
}

fn status_of(n: &Node, of: &Node) -> DeviceStatus {
    n.e.status().devices.iter().find(|d| d.dev == of.dev()).expect("a row").status
}

fn wraps_alarm(n: &Node) -> bool {
    n.e.meta.alarms.iter().any(|a| a.kind == AlarmKind::RelayProtocol && a.code.as_deref() == Some("seal/commitment"))
}

/// M2: a relay's revocation claim (`403 relay/revoked`) and login wraps that do not open
/// used to halt a device with `Commitment` for good (it survives a restart). The device
/// that joined at epoch 3 is handed a wrap of epoch 1; a device the log revoked is handed
/// a wrap of its missed epoch that does not open. Neither halts now: the first is not
/// revoked in its log, so the wraps are not used; the second raises `relay_protocol` and
/// ignores them.
// spec: ENG-EPOCH-006 ENG-EPOCH-005 ENG-HALT-001
#[test]
fn relay_wraps_that_do_not_open_never_halt() {
    let (mut net, mut a) = board(181);
    let mut b = pair(&mut net, &mut a, 182, "Laptop", 1);
    let mut c = pair(&mut net, &mut a, 183, "Phone", 2);
    net.settle(&mut [&mut a, &mut b, &mut c]);
    // Two revocations: epochs 2 and 3.
    a.feed(Event::Op { ticket: 3, op: Operation::Revoke { dev: b.dev(), replace: false } });
    net.settle(&mut [&mut a, &mut b, &mut c]);
    a.feed(Event::Op { ticket: 4, op: Operation::Revoke { dev: c.dev(), replace: false } });
    net.settle(&mut [&mut a, &mut b, &mut c]);
    assert_eq!(a.e.vk.epoch, 3);
    // D joins at epoch 3: it holds the roots of epochs 3 and 2, not 1.
    let mut d = pair(&mut net, &mut a, 184, "Tablet", 5);
    net.settle(&mut [&mut a, &mut d]);

    // The relay calls D revoked, then its login answer carries a wrap of epoch 1.
    d.feed(revoked_claim());
    assert!(d.e.revoked());
    d.feed(Event::MissedRoots { first_epoch: 1, wraps: vec![[0; 96]] });
    assert!(d.e.status().halt.is_none(), "the relay's word does not halt D");
    d.restart(185);
    assert!(d.e.status().halt.is_none());
    d.feed(Event::MissedRoots { first_epoch: 2, wraps: vec![[0; 96]; 2] });
    assert!(d.e.status().halt.is_none());

    // B, revoked at epoch 2, is made current at the relay with wraps that do not open (a
    // relay that put its own bytes where the recovery tool's wraps were). B logs in, holds
    // them, classifies the revoking rotation, whose missed wrap does not open: the old code
    // halted there with `Commitment`; now the wrap is dropped and B pauses, revoked by its log.
    let dev_r = a.e.vk.recovery_dev;
    let reinstate = crate::sim::relay::AdminOp::Reinstate { dev: b.dev(), first_epoch: 2, wraps: vec![[7; 96]; 2] };
    let done = net.relay().op(a.wall, &crate::sim::relay::Cred::Door, &dev_r, &reinstate);
    assert!(done.result.is_ok(), "{:?}", done.result.err());
    b.feed(Event::Disconnected { unreachable: false, paused_until_ms: None });
    for _ in 0..3 {
        b.tick(3_600_000);
        net.serve(&mut b);
    }
    assert!(b.e.status().halt.is_none(), "a relay's wrap that does not open never halts");
    assert_eq!(status_of(&b, &b), DeviceStatus::Revoked, "B classified its revocation and paused");
    b.restart(186);
    assert!(b.e.status().halt.is_none());
    // At B's next login the same wraps open nothing either: the relay's fault, no halt.
    b.feed(Event::MissedRoots { first_epoch: 2, wraps: vec![[7; 96]; 2] });
    assert!(b.e.status().halt.is_none());
    assert!(wraps_alarm(&b));
    assert!(wraps_alarm(&d), "a wrap of an epoch before D's is the relay's fault");
}

/// M3: the relay acknowledges x, then answers `403 relay/revoked` before the device has read
/// x back; the user exports the unsent edits to re-pair. The export used to carry x, so the
/// new identity queued it again and x applied twice. Now only y, never acknowledged, is
/// exported, and the acknowledgement the log cannot confirm is the evidence `relay_behind`.
// spec: ENG-EPOCH-007 ENG-SESS-005
#[test]
fn an_acknowledged_edit_is_never_exported_for_resubmit() {
    use crate::{Notification, StateMachine, UserAction};
    let (mut a, f1) = creator(191);
    let mut hub = Hub::with_genesis(&a, &f1);
    let mut b = join(&mut hub, &mut a, 192, "Laptop");
    a.set(1, 1, 10);
    hub.settle(&mut [&mut a, &mut b]);

    // x: stored and acknowledged; the read that would bring it back is refused.
    a.enqueue(2, ToyCommand::Add { key: 1, delta: 1 });
    let Some(Effect::Append { req, frames }) = a.fx.pop_front() else { panic!("x was sent") };
    let results = hub.append(a.e.sealer(), frames);
    a.feed(Event::AppendResults { req, results });
    assert!(a.e.outbox[0].r.ack.is_some());
    a.fx.clear();
    a.feed(Event::Disconnected { unreachable: false, paused_until_ms: None });
    // y: queued offline, never sent.
    a.set(3, 2, 5);
    a.feed(revoked_claim());
    assert!(a.e.revoked());
    assert!(
        a.e.meta.alarms.iter().any(|x| x.kind == AlarmKind::RelayBehind && x.code.as_deref() == Some("relay/revoked")),
        "an acknowledgement the log cannot confirm is evidence"
    );

    a.feed(Event::User(UserAction::ExportUnsent));
    let commands = a
        .notes
        .iter()
        .find_map(|n| match n {
            Notification::Unsent { commands, .. } => Some(commands.clone()),
            _ => None,
        })
        .expect("the export");
    let toy = crate::toy::ToyMachine::new(false);
    assert_eq!(commands, vec![toy.encode(&ToyCommand::Set { key: 2, value: 5 })], "only y is exported");

    // B applies x once from the log.
    hub.settle(&mut [&mut b]);
    assert_eq!(b.e.confirmed().0.keys[&1].0, 11);
}

/// A `conflict` that carries the very frame just sent, at a seq the log already holds, used to be
/// taken as the acknowledgement: the relay had stored nothing, and the edit was never sent again,
/// with nothing queued and no alarm.
// spec: ENG-RECON-011 ENG-RECON-010
#[test]
fn a_conflict_that_echoes_the_frame_at_a_seq_the_log_holds_is_no_acknowledgement() {
    let (mut a, f1) = creator(1);
    let mut hub = Hub::with_genesis(&a, &f1);
    hub.settle(&mut [&mut a]);
    a.set(1, 1, 11);
    hub.settle(&mut [&mut a]);
    let len = hub.log.len();
    a.set(2, 2, 22);
    let mut lied = false;
    for _ in 0..50 {
        let Some(fx) = a.fx.pop_front() else { break };
        match fx {
            Effect::Append { req, frames } => {
                lied = true;
                let results = vec![AppendResult::Conflict { seq: 1, frame: frames[0].clone() }];
                a.feed(Event::AppendResults { req, results });
                let rec = a.e.outbox.iter().find(|r| r.r.kind == crate::Kind::Cmd).expect("still in the outbox");
                assert!(rec.r.ack.is_none() && rec.r.frame.is_some(), "neither acknowledged nor given up");
                assert_eq!(a.e.status().queued, 1);
                break;
            }
            Effect::Hello => {
                let w = hub.welcome(&a);
                a.feed(Event::Welcome(w));
            }
            Effect::Read { req, after, limit } => {
                let page = hub.page(&a, after, limit);
                a.feed(Event::Page { req: Some(req), page });
            }
            _ => {}
        }
    }
    assert!(lied);
    // The relay is honest again: the edit is sent as it was, and stored once.
    for _ in 0..5 {
        hub.settle(&mut [&mut a]);
        a.tick(600_000);
    }
    hub.settle(&mut [&mut a]);
    assert_eq!(hub.log.len(), len + 1);
    assert_eq!(a.e.confirmed().0.keys[&2].0, 22);
    let st = a.e.status();
    assert_eq!((st.queued, st.stops.len()), (0, 0));
    let lie = |x: &&crate::AlarmRecord| x.kind == AlarmKind::RelayProtocol && x.code.as_deref() == Some("relay/conflict");
    assert_eq!(st.alarms.iter().filter(lie).count(), 1, "and the relay's answer is on record");
}

/// A Skip that names a frame the log never had, from a member, used to stop every device for good:
/// each looked for a frame that does not exist, and none could revoke the member.
// spec: ENG-SKIP-008
#[test]
fn a_skip_that_names_a_frame_the_log_does_not_have_is_refused_and_stops_nobody() {
    let (mut a, f1) = creator(1);
    let mut hub = Hub::with_genesis(&a, &f1);
    let mut b = join(&mut hub, &mut a, 2, "Laptop");
    let mut c = join(&mut hub, &mut a, 3, "Phone");
    a.set(1, 1, 1);
    hub.settle(&mut [&mut a, &mut b, &mut c]);
    let held = hub.log.len() as u64;
    a.set(2, 2, 2);
    hub.settle(&mut [&mut a, &mut b, &mut c]);
    let mut lie = |hub: &mut Hub, target: u64| {
        let intent = crate::CtlIntent::Skip { targets: vec![(target, [0x66; 32])] };
        c.e.enqueue_own(crate::Kind::Ctl, crate::Body::Ctl(intent), crate::Via::Append, None).expect("an entry id");
        let out = std::mem::take(&mut c.e.out);
        c.absorb(out);
        c.feed(Event::Tick);
        hub.serve(&mut c);
        c.dev()
    };
    // About an entry the others hold; then about one they get in the same page as the Skip.
    lie(&mut hub, held);
    hub.settle(&mut [&mut a, &mut b]);
    a.set(3, 3, 3);
    hub.serve(&mut a);
    let same_page = hub.log.len() as u64;
    let c_dev = lie(&mut hub, same_page);
    for _ in 0..6 {
        for n in [&mut a, &mut b] {
            n.tick(30_000);
            hub.serve(n);
        }
    }
    for n in [&a, &b] {
        let st = n.e.status();
        assert_eq!((st.head.seq, st.stops.len()), (hub.log.len() as u64, 0), "{:?}", st.stops);
        let keys = n.e.confirmed().0.keys.clone();
        assert_eq!((keys[&1].0, keys[&3].0), (1, 3), "neither target is skipped");
    }
    assert_eq!(a.board_bytes(), b.board_bytes());
    // The member that did it can be revoked: the request goes out (this hub answers no admin request).
    a.feed(Event::Op { ticket: 60, op: Operation::Revoke { dev: c_dev, replace: false } });
    let revokes = |fx: &Effect| matches!(fx, Effect::Admin { op: crate::AdminRequest::Revoke { dev }, .. } if *dev == c_dev);
    assert!(a.fx.iter().any(revokes), "refused: {:?}", super::flow_tests::op_result(&a, 60));
}

/// A relay caught in a fork then refuses 256 times, each time with another code. The alarm of the
/// fork went out of the full list, unresolved, and its stop stayed without it: the user saw no
/// reason for it, and not even the move away from that relay ended it.
// spec: ENG-EVID-008 ENG-EVID-005
#[test]
fn a_full_alarm_list_keeps_the_alarm_a_stop_names() {
    use crate::{RelayRefusal, RelayTarget, StopKind};
    let (mut a, f1) = creator(1);
    let mut hub = Hub::with_genesis(&a, &f1);
    a.set(1, 1, 1);
    hub.settle(&mut [&mut a]);
    let mut w = hub.welcome(&a);
    w.head.chain = [0x99; 32];
    a.feed(Event::Welcome(w));
    let evidence = |n: &Node| n.e.status().stops.iter().any(|s| s.kind == StopKind::Evidence);
    let fork = |n: &Node| n.e.status().alarms.iter().any(|x| x.kind == AlarmKind::Fork && !x.resolved);
    assert!(evidence(&a) && fork(&a));
    for i in 0..300 {
        let refusal = RelayRefusal { status: 503, code: format!("relay/x{i}"), until: None, head: None, index: None };
        a.feed(Event::RelayRefused { req: None, refusal });
    }
    assert_eq!(a.e.status().alarms.len(), 256);
    assert!(evidence(&a) && fork(&a), "the stop still says why");
    a.e.switch_relay(RelayTarget { host: "new.relay.test".into(), door: [9; 5], home_gen: 2 });
    assert!(!evidence(&a), "a move away from the relay ends it");
    a.feed(Event::Tick);
    a.restart(5);
    assert!(!evidence(&a), "after a restart too");
}

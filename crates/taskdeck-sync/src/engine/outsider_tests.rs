//! Regressions for the second outsider review (stage `hardening`, H17-S): each test
//! replays an attack by a relay (or by anyone holding a relay-facing position) against
//! the engine over the tests' hub, and shows that the engine no longer does what the
//! attack needs.

use super::kit_tests::{Hub, Node, creator, join};
use crate::toy::ToyCommand;
use crate::{AlarmKind, AppendResult, Effect, Event, Head, Page, PageEntry, StopKind, Welcome};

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
                    let mut results = vec![AppendResult::Conflict { seq: 0, frame: Vec::new() }];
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

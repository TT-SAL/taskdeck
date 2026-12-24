//! The relay's device rows against the board's devices (§29.4, ENG-ROWS-001 to ENG-ROWS-003).

use super::kit_tests::Node;
use super::rkit_tests::{Net, board, pair};
use super::rows::strays;
use crate::sim::relay::{AdminOp, Cred};
use crate::{
    AdminOk, AdminRequest, AlarmKind, Dev, DeviceStatus, Effect, Event, Head, Operation, RelayRefusal, RelayRow, STRAY_DEVICE,
};

const MIN: u64 = 60_000;
const DAY: u64 = 86_400_000;

fn three(seed: u64) -> (Net, Node, Node, Node) {
    let (mut net, mut a) = board(seed);
    let mut b = pair(&mut net, &mut a, seed + 1, "Laptop", 1);
    let mut c = pair(&mut net, &mut a, seed + 2, "Phone", 2);
    net.settle(&mut [&mut a, &mut b, &mut c]);
    (net, a, b, c)
}

/// The devices whose key the relay takes now, as a member asks for them.
fn current(net: &mut Net, by: &Node) -> Vec<Dev> {
    let cred = net.cred(&super::kit_tests::relay().host, &by.dev());
    let list = net.relay().device_list(&cred).result.expect("a member may ask");
    list.devices.expect("the rows").iter().map(|r| r.dev).collect()
}

fn alarms(n: &Node) -> usize {
    let of = |a: &&crate::AlarmRecord| a.kind == AlarmKind::RelayProtocol && a.code.as_deref() == Some(STRAY_DEVICE);
    n.e.status().alarms.iter().filter(of).count()
}

fn later(net: &mut Net, nodes: &mut [&mut Node], ms: u64) {
    for n in nodes.iter_mut() {
        n.advance(ms);
    }
    net.settle(nodes);
}

/// A member registers a second key of its own, naming an entry that says nothing of it, and is
/// then found out and revoked. The key stayed: it read the log, and could revoke the others.
// spec: ENG-ROWS-001 ENG-ROWS-002
#[test]
fn a_key_that_no_entry_names_goes_with_the_member_that_registered_it() {
    let (mut net, mut a, mut b, c) = three(301);
    let ghost: Dev = [0x6b; 16];
    let hash = net.relay().log()[&1].hash;
    let (now, cred) = (c.wall, net.cred(&super::kit_tests::relay().host, &c.dev()));
    let op = AdminRequest::RegisterSeq { seq: 1, dev: ghost, sign_pk: [0x6c; 32], frame_hash: hash };
    assert!(net.relay().admin(now, &cred, &c.dev(), &op).result.is_ok(), "the relay cannot tell");
    assert!(current(&mut net, &a).contains(&ghost));

    a.feed(Event::Op { ticket: 9, op: Operation::Revoke { dev: c.dev(), replace: false } });
    net.settle(&mut [&mut a, &mut b]);
    assert_eq!(current(&mut net, &a).len(), 2, "the two honest devices");
    assert!(!current(&mut net, &a).contains(&ghost));
    assert!(alarms(&a) + alarms(&b) >= 1, "the user is told");
    // Nothing is left to do, and nobody honest was touched.
    let revoked = |net: &Net| net.admins.iter().filter(|x| matches!(x.1, AdminRequest::Revoke { .. })).count();
    let before = revoked(&net);
    later(&mut net, &mut [&mut a, &mut b], 2 * DAY);
    assert_eq!(revoked(&net), before);
}

/// A row the log says is revoked stays ten minutes: the recovery tool makes it current before it
/// appends the entry that says so. Then it goes, as a member's own false "I revoked it" does.
// spec: ENG-ROWS-002
#[test]
fn a_revoked_devices_row_goes_unless_an_entry_takes_it_back_in_time() {
    let (mut net, mut a, mut b, c) = three(311);
    a.feed(Event::Op { ticket: 9, op: Operation::Revoke { dev: c.dev(), replace: false } });
    net.settle(&mut [&mut a, &mut b]);
    later(&mut net, &mut [&mut a, &mut b], 2 * MIN);
    assert!(!current(&mut net, &a).contains(&c.dev()));
    let rec = a.e.vk.recovery[0].dev_r;
    let op = AdminOp::Reinstate { dev: c.dev(), first_epoch: 2, wraps: vec![[0; 96]] };
    assert!(net.relay().op(a.wall, &Cred::Door, &rec, &op).result.is_ok());
    // The next look sees it, and leaves it.
    a.e.rows_after_revocation();
    b.e.rows_after_revocation();
    later(&mut net, &mut [&mut a, &mut b], MIN);
    later(&mut net, &mut [&mut a, &mut b], 5 * MIN);
    assert!(current(&mut net, &a).contains(&c.dev()), "the recovery tool may be at work");
    assert_eq!(alarms(&a) + alarms(&b), 0);
    later(&mut net, &mut [&mut a, &mut b], 6 * MIN);
    assert!(!current(&mut net, &a).contains(&c.dev()));
    assert!(alarms(&a) + alarms(&b) >= 1);
}

/// A board on which nothing is wrong: one look a day from each device, and no more.
// spec: ENG-ROWS-001
#[test]
fn a_board_in_order_costs_one_look_a_day() {
    let (mut net, mut a, mut b, mut c) = three(321);
    later(&mut net, &mut [&mut a, &mut b, &mut c], 2 * MIN);
    let looks = |net: &Net| net.admins.iter().filter(|x| x.1 == AdminRequest::Devices).count();
    let first = looks(&net);
    assert_eq!(first, 3, "each device, once");
    for _ in 0..24 {
        later(&mut net, &mut [&mut a, &mut b, &mut c], DAY / 24);
    }
    assert!((6..=9).contains(&looks(&net)), "{}", looks(&net));
    assert_eq!(alarms(&a) + alarms(&b) + alarms(&c), 0);
    assert!(!net.admins.iter().any(|x| matches!(x.1, AdminRequest::Revoke { .. })));
}

/// Lets the node work, the relay answering everything but the rows; those `answer` gives.
fn alone(net: &mut Net, n: &mut Node, ms: u64, mut answer: impl FnMut(&AdminRequest) -> Option<Result<AdminOk, RelayRefusal>>) {
    let end = n.mono + ms;
    while n.mono < end {
        n.tick(30_000);
        while let Some(fx) = n.fx.pop_front() {
            if let Effect::Admin { req, op } = &fx
                && let Some(result) = answer(op)
            {
                n.feed(Event::AdminResult { req: *req, result });
                continue;
            }
            net.answer(n, fx);
        }
    }
}

fn nothing() -> AdminOk {
    AdminOk {
        seq: None,
        chain: None,
        token: false,
        deleted: None,
        floor: None,
        more: None,
        purge_floor: None,
        done: None,
        head: None,
        door: None,
        devices: None,
    }
}

/// A relay deployed before the route has no such page: asked again the next day, and no alarm.
// spec: ENG-ROWS-003
#[test]
fn a_relay_without_the_route_is_asked_once_a_day() {
    let (mut net, mut a) = board(331);
    net.settle(&mut [&mut a]);
    a.e.rows_after_revocation();
    let mut asked = 0;
    alone(&mut net, &mut a, DAY / 2, |op| {
        (*op == AdminRequest::Devices).then(|| {
            asked += 1;
            Err(RelayRefusal { status: 404, code: "relay/not_found".into(), until: None, head: None, index: None })
        })
    });
    assert_eq!(asked, 1);
    assert_eq!(alarms(&a), 0);
}

/// A relay that makes rows up costs a bounded number of requests, and does not push the alarms
/// of a day out of the list.
// spec: ENG-ROWS-003
#[test]
fn a_relay_that_makes_rows_up_does_not_flood_the_device() {
    let (mut net, mut a) = board(341);
    net.settle(&mut [&mut a]);
    a.e.rows_after_revocation();
    let (mut made, mut revoked) = (0u64, 0u32);
    let head = a.e.status().head;
    alone(&mut net, &mut a, DAY / 2, |op| match op {
        AdminRequest::Devices => {
            let rows = (0..1_000).map(|_| {
                made += 1;
                let mut dev = [0xee; 16];
                dev[..8].copy_from_slice(&made.to_be_bytes());
                RelayRow { dev, sign_pk: [1; 32] }
            });
            Some(Ok(AdminOk { head: Some(head), devices: Some(rows.collect()), ..nothing() }))
        }
        AdminRequest::Revoke { .. } => {
            revoked += 1;
            Some(Ok(nothing()))
        }
        _ => None,
    });
    assert!((1..=256).contains(&revoked), "{revoked}");
    assert!((1..=16).contains(&alarms(&a)), "{}", alarms(&a));
}

/// An answer about a log this device has not read to its end decides nothing.
// spec: ENG-ROWS-002
#[test]
fn an_answer_ahead_of_the_devices_log_decides_nothing() {
    let (mut net, mut a) = board(351);
    net.settle(&mut [&mut a]);
    a.e.rows_after_revocation();
    let ahead = Head { seq: a.e.status().head.seq + 1, chain: [3; 32] };
    let mut asked = 0;
    alone(&mut net, &mut a, 10 * MIN, |op| match op {
        AdminRequest::Devices => {
            asked += 1;
            let devices = Some(vec![RelayRow { dev: [5; 16], sign_pk: [5; 32] }]);
            Some(Ok(AdminOk { head: Some(ahead), devices, ..nothing() }))
        }
        AdminRequest::Revoke { .. } => panic!("the row may stand for a device whose entry comes next"),
        _ => None,
    });
    assert!(asked >= 2, "asked again soon: {asked}");
}

// spec: ENG-ROWS-002
#[test]
fn a_row_with_another_key_than_the_boards_is_unknown() {
    let (_, a, b, c) = three(361);
    let view = a.e.vk.clone();
    let row = |d: &Dev| {
        let v = view.devices.iter().find(|x| x.dev == *d).expect("a device");
        RelayRow { dev: v.dev, sign_pk: v.sign_pk }
    };
    let (rb, rc) = (row(&b.dev()), row(&c.dev()));
    assert_eq!(strays(&[row(&a.dev()), rb, rc], &view, &a.dev()), (vec![], vec![]));
    let other = RelayRow { sign_pk: [9; 32], ..rb };
    assert_eq!(strays(&[other, rc], &view, &a.dev()), (vec![b.dev()], vec![]));
    // The device's own row is never its to judge.
    let own = RelayRow { sign_pk: [9; 32], ..row(&a.dev()) };
    assert_eq!(strays(&[own], &view, &a.dev()), (vec![], vec![]));
    let mut gone = view.clone();
    gone.devices.iter_mut().find(|d| d.dev == c.dev()).expect("a device").status = DeviceStatus::Revoked;
    assert_eq!(strays(&[rb, rc], &gone, &a.dev()), (vec![], vec![c.dev()]));
}

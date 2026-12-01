//! Repairs (§21.3): restore tail. A device with `RelayBehind` evidence whose
//! log extends the relay's chain sends the relay what it holds, at the
//! original seqs (ENG-EVID-004, ENG-EVID-007).
//!
//! Rules: `evid.tail` is the restore in progress. Frames come from the durable
//! log (`ReadLog`), at most 64 frames and 1,048,576 bytes a request; a request
//! ends with the first control entry it contains, and the repairs that entry
//! needs at the relay (`RegisterSeq`, `Revoke`, `Fence`
//! without a frame, `Purge`) go out before the next request. The evidence is
//! resolved only by a welcome whose head is the log head with this device's
//! chain, or is beyond it (ENG-EVID-005).

use std::collections::VecDeque;

use super::{Engine, Want, lim};
use crate::{
    AdminOk, AdminRequest, AlarmKind, DeviceStatus, Effect, Evidence, ForkSource, Head, LocalReadResult,
    RelayRefusal, Sealer, SessionState, StateMachine,
};

pub(crate) struct Tail {
    /// The next seq to restore.
    pub next: u64,
    pub busy: bool,
    /// The repairs the control entry just restored needs, in item order.
    pub repairs: VecDeque<AdminRequest>,
    /// The last seq of the request in flight.
    pub sending_to: u64,
    /// The control entry at the relay's head whose repairs go out again before the next request
    /// (0: none): this device cannot know whether they succeeded (§21.3 step 1).
    pub fix: u64,
    /// The request in flight, kept so that a `429` can send it again unchanged (a restore request
    /// carries up to 1 MiB; a repair is small); dropped once it is answered `Ok`.
    pub inflight: Option<(bool, AdminRequest)>,
    /// A request refused with `429`, sent again once `wait_until` has passed (`true`: a restore request).
    pub retry: Option<(bool, AdminRequest)>,
    /// Nothing goes to the relay before this wall time (a refusal's `until`, read on this clock).
    pub wait_until: Option<i64>,
    /// The `429` refusals in a row: each doubles the least wait.
    pub early: u32,
}

impl<SM: StateMachine, S: Sealer> Engine<SM, S> {
    /// A welcome arrived under evidence (§11.2 "only its step 1"): the repair looks at the relay's head.
    pub(crate) fn repair_on_welcome(&mut self, head: Head, last_ctr: u64, last_seq: u64) {
        if !self.has_unresolved(AlarmKind::RelayBehind) {
            return;
        }
        // §21.3 step 5, "every acknowledgement echoes": one at a seq the log holds has that seq's
        // chain there; one above the log head is checked by the page that brings it (ENG-ECHO-001).
        let acks_echo = self
            .outbox
            .iter()
            .filter_map(|r| r.r.ack)
            .all(|(s, c)| if s <= self.l { self.chain_at(s) == Some(c) } else { s <= head.seq });
        // The relay must also hold every counter of this device that the log holds (§11.3 step 1).
        let counters = last_ctr >= self.me().map_or(0, |d| d.last_ctr);
        // And the relay shows the seq it says holds this device's last frame (§11.2 step 3).
        let shown = last_seq <= head.seq;
        if head.seq >= self.l && acks_echo && counters && shown && self.chain_at(self.l).is_some() {
            if head.seq > self.l || self.chain_at(self.l) == Some(head.chain) {
                // §21.3 step 5: the relay holds the log head again. Beyond it, the pages that
                // follow are checked against this device's chain like any others.
                self.evid.tail = None;
                self.sess.relay_head = Some(head);
                self.resolve_evidence(|k| k == AlarmKind::RelayBehind);
            }
            return;
        }
        // The relay is a prefix of this device's log: a plain rollback, restored by whoever is awake.
        let prefix = head.seq < self.l && self.chain_at(head.seq) == Some(head.chain);
        let may = self.current_member() && !self.halted() && self.meta.stops.iter().all(|s| s.kind == crate::StopKind::Evidence);
        if prefix && may {
            let fix = self.fix_at(head.seq);
            match self.evid.tail.as_mut() {
                Some(t) if t.busy => {}
                Some(t) if t.next == head.seq + 1 => {}
                Some(t) => {
                    // The refused request is dropped, and with it its count of `429`s in a row; the
                    // relay's budget still holds the restore until `wait_until`.
                    t.next = head.seq + 1;
                    t.repairs.clear();
                    t.retry = None;
                    t.early = 0;
                    t.fix = fix;
                }
                None => {
                    self.evid.tail =
                        Some(Tail {
                        next: head.seq + 1,
                        busy: false,
                        repairs: VecDeque::new(),
                        sending_to: 0,
                        fix,
                        inflight: None,
                        retry: None,
                        wait_until: None,
                        early: 0,
                    })
                }
            }
        }
    }

    /// Looked at on every call: the next repair, the next request, or the hello that confirms.
    pub(crate) fn repair_step(&mut self) {
        if self.dead || self.sess.state == SessionState::Offline {
            return;
        }
        let Some(t) = self.evid.tail.as_mut() else { return };
        if t.busy {
            return;
        }
        if t.wait_until.is_some_and(|w| self.wall < w) {
            // A `429`: the relay's budget lasts until then (§21.3 step 4).
            return;
        }
        t.wait_until = None;
        if let Some((restore, op)) = t.retry.take() {
            t.busy = true;
            t.inflight = Some((restore, op.clone()));
            let req = self.want(if restore { Want::RestoreCall } else { Want::Repair });
            self.fx(Effect::Admin { req, op });
            return;
        }
        if let Some(op) = t.repairs.pop_front() {
            t.busy = true;
            t.inflight = Some((false, op.clone()));
            let req = self.want(Want::Repair);
            self.fx(Effect::Admin { req, op });
            return;
        }
        if t.fix > 0 {
            // The frame of that entry, for the repairs that name its hash.
            let s = t.fix;
            t.busy = true;
            let req = self.want(Want::RestoreChunk);
            self.fx(Effect::ReadLog { req, from: s, to: s });
            return;
        }
        if t.next > self.l {
            // Everything is restored: a hello shows the relay's head, and the welcome resolves.
            self.evid.tail = None;
            self.say_hello();
            return;
        }
        // At most 64 seqs, ending with the first control entry (ENG-EVID-004).
        let from = t.next;
        let mut to = self.l.min(from + 63);
        if let Some(c) = self.vk.ctl_seqs.iter().copied().find(|c| *c >= from && *c <= to) {
            to = c;
        }
        t.busy = true;
        let req = self.want(Want::RestoreChunk);
        self.fx(Effect::ReadLog { req, from, to });
    }

    /// The frames of a restore-tail request arrived from the log (ENG-EVID-007).
    pub(crate) fn restore_chunk(&mut self, result: LocalReadResult) {
        let Some(t) = self.evid.tail.as_mut() else { return };
        if t.fix > 0 {
            let s = t.fix;
            let repairs = match result {
                LocalReadResult::Records(v) if v.first().is_some_and(|r| r.seq == s) => {
                    let hash = self.sealer.frame_hash(&v[0].frame);
                    self.repairs_for(s, hash, false)
                }
                // A log that no longer holds the entry: what it would repair is not known here.
                _ => VecDeque::new(),
            };
            if let Some(t) = self.evid.tail.as_mut() {
                (t.fix, t.busy, t.repairs) = (0, false, repairs);
            }
            return;
        }
        let records = match result {
            LocalReadResult::Records(v) if v.first().is_some_and(|r| r.seq == t.next) => v,
            _ => {
                // `Missing`: nothing is sent.
                self.evid.tail = None;
                self.fault("engine/local_fault");
                return;
            }
        };
        let first = t.next;
        let mut frames = Vec::new();
        let mut bytes = 0usize;
        let mut last = first;
        let mut last_hash = [0u8; 32];
        for r in records {
            if !frames.is_empty() && bytes + r.frame.len() > lim::PAGE_BYTES {
                break;
            }
            bytes += r.frame.len();
            last = r.seq;
            last_hash = self.sealer.frame_hash(&r.frame);
            frames.push(r.frame);
        }
        let Some(chain_before) = self.chain_at(first - 1) else {
            self.evid.tail = None;
            self.fault("engine/local_fault");
            return;
        };
        let repairs = if self.vk.ctl_seqs.contains(&last) { self.repairs_for(last, last_hash, true) } else { VecDeque::new() };
        if let Some(t) = self.evid.tail.as_mut() {
            t.sending_to = last;
            t.repairs = repairs;
        }
        let op = AdminRequest::RestoreTail { first_seq: first, chain_before, frames };
        if let Some(t) = self.evid.tail.as_mut() {
            t.inflight = Some((true, op.clone()));
        }
        let req = self.want(Want::RestoreCall);
        self.fx(Effect::Admin { req, op });
    }

    /// A control entry at the relay's head `s`, where a restore goes on: the device that restored
    /// it may have lost its repairs (a lost answer, a restart), and the next request is sent only
    /// after they have succeeded (§21.3 step 1). The relay answers a repair it already has as done
    /// (`relay.md` §12.3 "Repeat", §12.4 `relay/target`, §12.6 `relay/home_gen`).
    fn fix_at(&self, s: u64) -> u64 {
        if s > 1 && self.vk.ctl_seqs.contains(&s) { s } else { 0 }
    }

    /// §21.3 step 2: what the relay needs for the accepted control entry at `s`, from `M_K`.
    /// `restored`: this device's request restored it (a `DeviceReinstated` is reported then).
    fn repairs_for(&mut self, s: u64, frame_hash: [u8; 32], restored: bool) -> VecDeque<AdminRequest> {
        let mut out = VecDeque::new();
        let v = self.vk.clone();
        for d in &v.devices {
            if d.added_seq == s && s > 1 {
                out.push_back(AdminRequest::RegisterSeq { seq: s, dev: d.dev, sign_pk: d.sign_pk, frame_hash });
            }
        }
        for r in &v.recovery {
            if r.since_seq == s && s > 1 && restored {
                // ENG-OPS-005: `recovery_register` needs the signature of the recovery identity
                // the relay holds (relay.md §12.12), which no device holds: nothing is sent. The
                // relay keeps its old recovery identity until the sheet's owner registers the new
                // one or the board is moved (§28.3).
                self.alarm(
                    AlarmKind::RelayProtocol,
                    Some(s),
                    None,
                    Some("engine/restore_incomplete"),
                    Evidence::Request { request: "admin/recovery_register".to_owned() },
                );
            }
        }
        for d in &v.devices {
            if d.status_seq != s || d.added_seq == s {
                continue;
            }
            match d.status {
                DeviceStatus::Revoked if d.dev != self.own => out.push_back(AdminRequest::Revoke { dev: d.dev }),
                DeviceStatus::Revoked => {}
                DeviceStatus::Current if !restored => {}
                DeviceStatus::Current => {
                    // A `DeviceReinstated` needs the recovery identity's signature.
                    self.alarm(
                        AlarmKind::RelayProtocol,
                        Some(s),
                        None,
                        Some("engine/restore_incomplete"),
                        Evidence::Request { request: "admin/reinstate".to_owned() },
                    );
                }
            }
        }
        if v.home_seq == s && s > 1 {
            out.push_back(AdminRequest::Fence {
                host: v.home_host.clone(),
                door: v.home_door,
                home_gen: v.home_gen,
                frame: None,
            });
        }
        if v.epoch_seq == s && v.purge_seq > 0 && self.pipe.shred.is_some_and(|x| x.0 == v.epoch) {
            out.push_back(AdminRequest::Purge { before_seq: v.purge_seq, epoch: v.epoch });
            self.meta.duties.purge = Some((v.purge_seq, v.epoch));
            self.touch_meta();
        }
        out
    }

    /// The answer of a `RestoreTail` (§21.3 steps 3 and 4).
    pub(crate) fn restore_result(&mut self, result: Result<AdminOk, RelayRefusal>) {
        let Some(t) = self.evid.tail.as_mut() else { return };
        t.busy = false;
        match result {
            Ok(_) => (t.next, t.early, t.inflight) = (t.sending_to + 1, 0, None),
            Err(r) if r.status == 409 && r.code == "relay/not_next" => {
                t.repairs.clear();
                match r.head {
                    Some(h) if h.seq <= self.l && self.chain_at(h.seq) == Some(h.chain) => {
                        let fix = self.fix_at(h.seq);
                        if let Some(t) = self.evid.tail.as_mut() {
                            (t.next, t.fix) = (h.seq + 1, fix);
                        }
                    }
                    Some(h) if h.seq > self.l => {
                        // Another device restored further: the welcome decides.
                        self.evid.tail = None;
                        self.say_hello();
                    }
                    Some(h) => {
                        self.evid.tail = None;
                        let local = self.chain_at(h.seq).unwrap_or([0; 32]);
                        self.raise_evidence(
                            AlarmKind::Fork,
                            Some(h.seq),
                            None,
                            None,
                            Evidence::Fork { local_chain: local, relay_chain: h.chain, source: ForkSource::Welcome },
                        );
                    }
                    None => self.evid.tail = None,
                }
            }
            Err(r) if r.status == 429 => self.tail_wait(r.until),
            Err(r) if r.status == 409 && r.code == "relay/chain_mismatch" => {
                let at = t.next.saturating_sub(1);
                self.evid.tail = None;
                let local = self.chain_at(at).unwrap_or([0; 32]);
                self.raise_evidence(
                    AlarmKind::Fork,
                    Some(at),
                    None,
                    Some("relay/chain_mismatch"),
                    Evidence::Fork { local_chain: local, relay_chain: [0; 32], source: ForkSource::Welcome },
                );
            }
            Err(r) => {
                self.evid.tail = None;
                self.alarm(
                    AlarmKind::RelayProtocol,
                    None,
                    None,
                    Some(&r.code),
                    Evidence::Request { request: "admin/restore_tail".to_owned() },
                );
            }
        }
    }

    /// The answer of one repair call: an already repaired row (`relay/target`) counts as done.
    pub(crate) fn repair_result(&mut self, result: Result<AdminOk, RelayRefusal>) {
        if let Some(t) = self.evid.tail.as_mut() {
            t.busy = false;
            if result.is_ok() {
                t.inflight = None;
            }
        }
        if let Err(r) = result {
            if r.status == 429 {
                // The restore goes on after `until`, with this repair again.
                self.tail_wait(r.until);
                return;
            }
            let done = r.status == 409 && matches!(r.code.as_str(), "relay/target" | "relay/conflict" | "relay/home_gen");
            if !done {
                self.alarm(
                    AlarmKind::RelayProtocol,
                    None,
                    None,
                    Some(&r.code),
                    Evidence::Request { request: "admin/repair".to_owned() },
                );
            }
        }
    }

    /// A `429` (`relay/budget`): the restore stays, no alarm is raised, and the request in flight
    /// goes out again, unchanged, once `until` has passed. `until` is a time of the relay's clock:
    /// it is read here with the measured skew (§27.1), and never later than the relay's next
    /// 00:00 UTC plus a minute, when the budget resets (RELAY-BUDGET-007). Whatever `until` says,
    /// the request waits at least a minute, doubling for each `429` in a row, up to an hour: a
    /// relay that names a time a second away gets no more requests than one that names a time
    /// already past (a legitimate `until` is the relay's next midnight). A restart in the meantime loses only the wait: the next welcome starts the restore again
    /// (§21.3 step 1). `relay_now`, and so the skew, and `until` are the relay's word, any `i64`:
    /// every sum saturates, and the wait never exceeds a day and a minute of this device's clock.
    fn tail_wait(&mut self, until: Option<i64>) {
        let skew = self.clock().0.unwrap_or(0);
        let reset = super::sess::next_utc_midnight(self.wall.saturating_sub(skew))
            .saturating_add(skew)
            .saturating_add(60_000)
            .min(self.wall.saturating_add(lim::DAY + 60_000));
        let at = until.map_or(reset, |u| u.saturating_add(skew).min(reset));
        if let Some(t) = self.evid.tail.as_mut() {
            t.retry = t.inflight.take();
            let backoff = self.wall.saturating_add((60_000i64 << t.early.min(6)).min(3_600_000));
            t.wait_until = Some(at.max(backoff));
            t.early = t.early.saturating_add(1);
        }
    }

    /// A repair call got no answer: the restore starts again from the next welcome.
    pub(crate) fn repair_lost(&mut self) {
        self.evid.tail = None;
    }
}

//! The model runtime (engine.md §31.4): processes, the persist queue, local
//! reads, ticks, sessions, the network and the model relays' answers.

use super::*;

/// What a delivered event tells the invariants before the engine handles it.
pub(super) struct Contra {
    what: String,
    l: u64,
}

impl World<'_> {
    pub(super) fn step(&mut self, ev: Ev) {
        match ev {
            Ev::ToRelay { id, proc, conn, sel, call } => self.at_relay(id, proc, conn, sel, call),
            Ev::Down { id, proc, conn, msg, from } => self.down(id, proc, conn, msg, from),
            Ev::PersistDone { id, proc, crash } => self.persist_done(id, proc, crash),
            Ev::Local { id, proc, ev } => {
                if self.proc_is(id, proc) {
                    let s = &self.idents[id].store;
                    let (req, result) = match ev {
                        LocalAsk::Log { req, from, to } => {
                            let recs: Vec<_> = (from..=to).filter_map(|q| s.log.get(&q).cloned()).collect();
                            if from <= to && recs.len() as u64 == to - from + 1 {
                                (req, LocalReadResult::Records(recs))
                            } else {
                                (req, LocalReadResult::Missing { code: "device/log_missing" })
                            }
                        }
                        LocalAsk::Base { req, seq } => match s.bases.get(&seq) {
                            Some(c) => (req, LocalReadResult::Base(c.clone())),
                            None => (req, LocalReadResult::Missing { code: "device/base_missing" }),
                        },
                    };
                    self.deliver(id, Event::LocalRead { req, result });
                }
            }
            Ev::Tick { id, proc, tgen } => {
                if self.idents[id].proc.as_ref().is_some_and(|p| p.no == proc && p.tick_gen == tgen) {
                    self.deliver(id, Event::Tick);
                }
            }
            Ev::Connect { id, proc, tgen } => self.connect_now(id, proc, tgen),
            Ev::Timeout { id, proc, conn, key } => self.timeout(id, proc, conn, key),
            Ev::Start { id } => self.start_proc(id),
            Ev::Exit { id, proc } => {
                if self.proc_is(id, proc) {
                    self.stop_proc(id);
                    // Woken again before the old process exited: a new one starts.
                    if self.machines[self.idents[id].machine].awake && self.machines[self.idents[id].machine].ident == id {
                        self.idents[id].skip_backoff = true;
                        self.start_proc(id);
                    }
                }
            }
            Ev::User { id, proc, ev } => {
                if self.proc_is(id, proc) {
                    self.deliver(id, ev);
                }
            }
            other => self.step_load(other),
        }
    }

    pub(super) fn proc_is(&self, id: usize, proc: u32) -> bool {
        self.idents[id].proc.as_ref().is_some_and(|p| p.no == proc)
    }

    pub(super) fn proc_no(&self, id: usize) -> Option<u32> {
        self.idents[id].proc.as_ref().map(|p| p.no)
    }

    // ---------- processes

    pub(super) fn start_proc(&mut self, id: usize) {
        let m = self.idents[id].machine;
        if self.idents[id].retired || self.idents[id].proc.is_some() || !self.machines[m].awake {
            return;
        }
        let rules = self.rules_of(id);
        let fake = match self.idents[id].first.take() {
            Some(f) => f,
            None => {
                let reseed = self.idents[id].rng.next();
                let st = &self.idents[id].store;
                match FakeSealer::restore(&st.identity, st.history.clone(), reseed, &rules) {
                    Ok(f) => f,
                    Err(e) => {
                        // The process cannot start, so the device cannot settle (§31.7 invariant 6).
                        let line = self.trace.line(self.t, "check", &[("inv", V::I(6)), ("ok", V::I(0)), ("detail", V::S(e.code))]);
                        self.violations.push(Violation { invariant: 6, line, detail: format!("dev {id}: restore failed: {}", e.code) });
                        return;
                    }
                }
            }
        };
        let mut session = [0u8; 16];
        let a = self.idents[id].rng.next().to_be_bytes();
        let b = self.idents[id].rng.next().to_be_bytes();
        session[..8].copy_from_slice(&a);
        session[8..].copy_from_slice(&b);
        let engine = Engine::new(CountedToy(ToyMachine::new(rules.len() > 1)), fake, Config {});
        let ident = &mut self.idents[id];
        ident.unloaded = false;
        // The prompts a new process shows are new: the simulated user answers
        // them again (an answer sent to the old process died with it).
        ident.asked.clear();
        // Alarm ids continue from the durable `Meta`: one raised after the last
        // durable write may be raised again under the same id (ENG-PERSIST-004).
        ident.max_alarm = ident.store.meta.as_ref().and_then(|m| m.alarms.iter().map(|a| a.id).max()).unwrap_or(0);
        // The outbox as the new process will load it: the durable one.
        ident.live = ident.store.live_outbox().into_iter().map(|r| (r.entry_id, r)).collect();
        if let Some((roots, pending)) = identity_keys(&ident.store.identity) {
            ident.last_roots = roots;
            ident.last_pending = pending;
        }
        ident.nproc += 1;
        let no = ident.nproc;
        // The board seq the process loads: its checkpoint's, or a join's snapshot's.
        let b_from = ident.store.checkpoint.as_ref().map(|c| c.board_seq).unwrap_or(match &ident.store.bootstrap {
            Some(Bootstrap::Join { material, .. }) => material.seq,
            _ => 0,
        });
        ident.proc = Some(Proc {
            no,
            engine,
            start_t: self.t,
            session,
            queue: VecDeque::new(),
            writing: false,
            tick_gen: 0,
            connect_gen: 0,
            conn: None,
            conn_no: 0,
            connecting: false,
            target: None,
            outstanding: BTreeMap::new(),
            exiting: false,
            hello_no: 0,
            reads_open: BTreeSet::new(),
            b_from,
            owe: None,
        });
        self.stats.starts += 1;
        self.trace.line(self.t, "start", &[("dev", V::I(id as i128)), ("attempt", V::I(i128::from(no)))]);
        let build = format!("sim-{}", self.idents[id].build);
        let loaded = self.idents[id].store.loaded(&build, session);
        self.deliver(id, Event::Start(loaded));
    }

    pub(super) fn rules_of(&self, id: usize) -> Vec<u32> {
        let i = &self.idents[id];
        if i.rules2 || i.build > 1 { vec![1, 2] } else { vec![1] }
    }

    /// The process ends: a crash, a kill after `Shutdown`, a retirement.
    pub(super) fn stop_proc(&mut self, id: usize) {
        self.owe_end(id);
        let Some(p) = self.idents[id].proc.take() else { return };
        self.discard_unapplied(id, p.no);
        for (e, r) in p.engine.sealer().roots() {
            self.roots.insert((e, r));
        }
        if let Some(c) = &p.conn
            && let Some(s) = c.socket {
                self.relay(c.sel).socket_close(s);
            }
        self.idents[id].last_status = Some(p.engine.status());
    }

    fn crash(&mut self, id: usize, at: CrashAt) {
        let name = match at {
            CrashAt::Before => "before",
            CrashAt::During => "during",
            CrashAt::After => "after",
        };
        self.stats.crashes += 1;
        *self.stats.faults.entry("crash").or_default() += 1;
        self.trace.line(self.t, "crash", &[("dev", V::I(id as i128)), ("at", V::S(name))]);
        self.stop_proc(id);
        let delay = 1_000 + self.fault.below(30_000);
        self.at(self.t + delay, Ev::Start { id });
    }

    // ---------- delivering an event

    pub(super) fn deliver(&mut self, id: usize, ev: Event<ToyCommand>) {
        let m = self.idents[id].machine;
        let wall = self.wall(m);
        let contra = self.contradiction(id, &ev);
        let Some(p) = self.idents[id].proc.as_mut() else { return };
        // The relay head the engine is shown (`Conn::shown`): a welcome's, or
        // a page's that it reads (a push or the first answer to its read,
        // ENG-EFFECT-002, while its session reads: under a stop of §21 the
        // engine reads nothing and looks again with a Hello, §12.2).
        let shown = match &ev {
            Event::Welcome(w) => Some(w.head),
            Event::Page { req, page }
                if req.is_none_or(|r| p.reads_open.contains(&r))
                    && matches!(p.engine.status().session, SessionState::Live | SessionState::Reconciling | SessionState::Rejoining) =>
            {
                Some(page.head)
            }
            _ => None,
        };
        if let (Some(h), Some(c)) = (shown, p.conn.as_mut()) {
            c.shown = Some(h);
        }
        if let Event::Page { req: Some(r), .. } = &ev {
            p.reads_open.remove(r);
        }

        let mono = self.t - p.start_t + 1;
        let name = ev_name(&ev);
        *self.stats.events.entry(name).or_default() += 1;
        let (seq, n): (Option<u64>, Option<u64>) = match &ev {
            Event::Page { page, .. } => (Some(page.head.seq), Some(page.entries.len() as u64)),
            Event::Welcome(w) => (Some(w.head.seq), None),
            Event::AppendResults { results, .. } => (None, Some(results.len() as u64)),
            Event::LocalRead { result: LocalReadResult::Records(r), .. } => (None, Some(r.len() as u64)),
            Event::Start(l) => (Some(l.checkpoint.as_ref().map_or(0, |c| c.board_seq)), Some(l.tail.len() as u64)),
            Event::Persisted { id } => (None, Some(*id)),
            _ => (None, None),
        };
        let mut f: Vec<(&str, V<'_>)> = vec![("dev", V::I(id as i128)), ("ev", V::S(name))];
        if let Some(s) = seq {
            f.push(("seq", V::I(i128::from(s))));
        }
        if let Some(x) = n {
            f.push(("n", V::I(i128::from(x))));
        }
        let line = self.trace.line(self.t, "in", &f);
        let is_rejoin = matches!(ev, Event::User(UserAction::ConfirmRejoin));
        self.cur_forget = match &ev {
            Event::Enqueue { ticket, command: ToyCommand::Forget { id: item }, .. } => Some((id, *ticket, *item)),
            _ => None,
        };
        let effects = p.engine.handle(Input { wall_ms: wall, mono_ms: mono, event: ev });
        // An evidence stop in force after the event, with its alarm (raised now
        // or still open from before), covers the contradiction: the device
        // applies nothing while it holds (§21.2).
        let in_evidence_stop = contra.is_some() && p.engine.status().stops.iter().any(|s| s.alarm.is_some());
        self.idents[id].calls += 1;
        if is_rejoin {
            // §19.7: the confirmation explains the rejoin's own deletions that follow it.
            self.idents[id].rejoin = Some((BTreeMap::new(), false));
        }
        if let Some(c) = contra.filter(|_| !in_evidence_stop) {
            let ident = &mut self.idents[id];
            if ident.expect_alarm.is_none() && !ident.alarms.iter().any(|a| a.3 >= self.contra_since) {
                ident.expect_alarm = Some((line, c.what, c.l));
            }
        }
        let mut effects = effects.into_iter();
        while let Some(e) = effects.next() {
            self.effect(id, e);
            if self.idents[id].proc.is_none() {
                // A crash cut this call: the effects after this one were
                // never performed (task D5).
                if effects.next().is_some() {
                    let call = self.idents[id].calls;
                    self.idents[id].cut_calls.insert(call);
                }
                break;
            }
        }
        self.cur_forget = None;
        self.check_pair_drops(id, false);
        if self.idents[id].proc.is_some() {
            self.sample(id);
            self.owe_from(id);
        }
    }

    /// §31.7 (task D6): "a dropped seq ... that a restore tail could have
    /// brought back, is not removed". The restore tails a device sent are
    /// `restore_tails`; this records the ones it owed and did not send.
    /// After a call, a process in session with the home relay (relay 0, never
    /// moved: the one a rollback rolls back) owes it a restore tail from the
    /// relay's head + 1 when the relay's head is below its durable log head on
    /// its chain (§21.3: the relay is a prefix of its log, a plain rollback,
    /// "as any device does that holds more than the relay"; ENG-EVID-004),
    /// no restore tail of its is on its way (one sent and not answered), and
    /// it is not halted (§16.4: a halted device takes no restore tail). Task
    /// H22: the debt opens only from a head its engine was shown
    /// (`Conn::shown`): a device that a stop of §21 has reading nothing learns
    /// the relay's head from its Hello's welcome, not from a pushed page
    /// (§12.2). The debt runs from then until the process sends a restore
    /// tail, its session or the process ends, or the run ends (`owe_end`).
    /// Until it falls due it is judged again (`owe_recheck`), so that one that
    /// falls due carries the relay's head and the device's durable log then.
    pub(super) fn owe_from(&mut self, id: usize) {
        if self.moved {
            return;
        }
        if self.idents[id].proc.as_ref().is_some_and(|p| p.owe.is_some()) {
            self.owe_recheck(id);
            return;
        }
        let Some(x) = self.owes_now(id, true) else { return };
        let t = self.t;
        if let Some(p) = self.idents[id].proc.as_mut() {
            p.owe = Some((t, x));
        }
    }

    /// The restore tail identity `id`'s process owes the home relay now, as
    /// it would meet the relay (`owe_from`'s condition), if it owes one;
    /// `open`: a debt that opens now, from a head its engine was shown.
    fn owes_now(&self, id: usize, open: bool) -> Option<RestoreTry> {
        if !self.may_owe(id) {
            return None;
        }
        let ident = &self.idents[id];
        let p = ident.proc.as_ref()?;
        let (Some(h), Some((l, _))) = (self.relays[0].head(), ident.store.head()) else { return None };
        if h.seq >= l || ident.store.chain_at(h.seq) != Some(h.chain) {
            return None;
        }
        if open && p.conn.as_ref().and_then(|c| c.shown) != Some(h) {
            return None;
        }
        Some(RestoreTry {
            sel: Sel::Main(0),
            line: self.trace.lines(),
            first_seq: h.seq + 1,
            frames: Vec::new(),
            answer: Answer::Owed,
            head: Some(h),
            holds: ident.store.run_head(),
        })
    }

    /// `owe_from`'s condition apart from the relay's state: identity `id`'s
    /// process is in a welcomed session with the home relay, no restore tail
    /// of its is on its way, and it is not halted (§16.4).
    fn may_owe(&self, id: usize) -> bool {
        let ident = &self.idents[id];
        let Some(p) = ident.proc.as_ref() else { return false };
        p.conn.as_ref().is_some_and(|c| c.sel == Sel::Main(0) && c.welcomed_t.is_some())
            && !p.outstanding.keys().any(|k| self.restore_sent.contains_key(&(id, p.no, *k)))
            && !ident.store.meta.as_ref().is_some_and(|m| m.halt.is_some())
    }

    /// Whether the home relay's frame at the first seq of open debt `x` (the
    /// one above the head it was recorded with) is one the relay made up
    /// (`World::made_up`): no device's entry took that seq, so the race does
    /// not end the debt (`owe_recheck`).
    fn made_up_above(&self, x: &RestoreTry) -> bool {
        x.head.and_then(|h| self.relays[0].log().get(&(h.seq + 1))).is_some_and(|r| self.made_up.contains_key(&r.hash))
    }

    /// An open debt before it falls due, judged again after each of the
    /// device's calls and each change of the home relay's head (task H22):
    /// owed "when it fell due" is judged "by the relay's state when it fell
    /// due" (`World::owed`). One whose condition no longer holds lapses (the
    /// relay took another device's entry at its head, the race, or reached
    /// the device's log head; `owe_from` may open a new one later); one that
    /// still holds takes the relay's head and the device's durable log now.
    /// Not when the relay's frame at the debt's first seq is one it made up
    /// (`made_up_above`): that is no device's entry, so not the race, and the
    /// debt keeps the head and the log it last held (a restore tail sent
    /// before that frame came could have brought the seq back, §31.7; the
    /// reviewer's mutation of an engine that never sends one, gate seed
    /// 2026120100000000105). A debt that has fallen due keeps what it held
    /// then.
    pub(super) fn owe_recheck(&mut self, id: usize) {
        let Some(t0) = self.idents[id].proc.as_ref().and_then(|p| p.owe.as_ref()).map(|(t0, _)| *t0) else { return };
        if self.moved || self.t >= t0 + RESTORE_DUE {
            return;
        }
        let now = self.owes_now(id, false);
        let keep = now.is_none()
            && self.may_owe(id)
            && self.idents[id].proc.as_ref().and_then(|p| p.owe.as_ref()).is_some_and(|(_, x)| self.made_up_above(x));
        let Some(p) = self.idents[id].proc.as_mut() else { return };
        match (now, p.owe.as_mut()) {
            (None, _) if keep => {}
            (None, _) => p.owe = None,
            (Some(y), Some((_, x))) if (y.head, y.holds) != (x.head, x.holds) => *x = y,
            _ => {}
        }
    }

    /// The debt `owe_from` opened ends now: a restore tail sent, a session or
    /// process ended, the run's end. Owed when it ran `RESTORE_DUE` or longer.
    pub(super) fn owe_end(&mut self, id: usize) {
        let Some((t0, x)) = self.idents[id].proc.as_mut().and_then(|p| p.owe.take()) else { return };
        if self.t >= t0 + RESTORE_DUE {
            self.owed.push(x);
        }
    }

    /// Ruling 2 of the D2 brief (§28.4 step 3): a pairing's `DeviceAdded`
    /// dropped unsent is explained only by a `Notify(PairFailed)` for that
    /// device from the same identity in the same or the next call. At the end
    /// of each call, drops older than the previous call that are still
    /// unexplained are violations of invariant 5; `all` reports every one.
    ///
    /// Task D5: a drop counts only once the write that carries it is applied
    /// (one still in the persist queue is judged when it is; one a crash or
    /// an exit cut off deletes nothing, `discard_unapplied`), and the rule is
    /// not asked of a call whose effects a crash cut off before the runtime
    /// performed them (its `PairFailed` may be among those never performed),
    /// nor when the next call was cut so (task D6: its `PairFailed` may be due
    /// there).
    pub(super) fn check_pair_drops(&mut self, id: usize, all: bool) {
        let ident = &mut self.idents[id];
        let calls = ident.calls;
        let failed = ident.pair_failed.clone();
        let cut = ident.cut_calls.clone();
        let mut bad = Vec::new();
        ident.pair_drops.retain(|(dev, call, line, key)| {
            if failed.iter().any(|(d, c)| d == dev && *c >= *call && *c <= call + 1) || cut.contains(call) || cut.contains(&(call + 1)) {
                return false;
            }
            if all || calls > call + 1 {
                bad.push((*dev, *line, *key));
                return false;
            }
            true
        });
        ident.pair_failed.retain(|(_, c)| c + 1 >= calls);
        for (dev, line, key) in bad {
            let detail = format!("dev {id}: outbox Drop of the Register record of {} with no PairFailed in the same or the next call", hex(&dev));
            let v = Staged::Violation(Violation { invariant: 5, line, detail });
            match key {
                Some(k) if self.unapplied.contains(&k) => self.staged.push((k, v)),
                _ => self.commit(v),
            }
        }
    }

    /// What a deletion tells invariant 5, once the write being noted (if
    /// any) is applied to durable storage (task D5).
    pub(super) fn stage(&mut self, s: Staged) {
        match self.cur_write {
            Some(k) if self.unapplied.contains(&k) => self.staged.push((k, s)),
            _ => self.commit(s),
        }
    }

    pub(super) fn commit(&mut self, s: Staged) {
        match s {
            Staged::Deletion(d) => self.deletions.push(d),
            Staged::Violation(v) => self.violations.push(v),
            Staged::Cancelled(e) => {
                self.cancelled.insert(e);
            }
            Staged::Alarm(id, kind, line, aid) => {
                let held = self.idents[id].store.held_frames();
                self.idents[id].evidence.push(EvidenceAlarm { line, kind, held, id: aid, resolved: None });
            }
            Staged::Unresolved(id, live, line) => {
                for e in self.idents[id].evidence.iter_mut().filter(|e| e.resolved.is_none() && !live.contains(&e.id)) {
                    e.resolved = Some(line);
                }
            }
            Staged::SnapDuty(id, duty, line) => {
                let d = &mut self.idents[id].snap_duty;
                if d.last().is_none_or(|(_, v)| *v != duty) {
                    d.push((line, duty));
                }
            }
        }
    }

    /// The write `k` was applied to durable storage: what it deletes counts.
    pub(super) fn wrote(&mut self, k: WriteKey) {
        if !self.unapplied.remove(&k) {
            return;
        }
        let (now, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.staged).into_iter().partition(|(x, _)| *x == k);
        self.staged = keep;
        for (_, s) in now {
            self.commit(s);
        }
    }

    /// The process `proc` of `id` ended: its writes not applied never will
    /// be, and delete nothing (ENG-PERSIST-004; task D5).
    pub(super) fn discard_unapplied(&mut self, id: usize, proc: u32) {
        let gone: BTreeSet<WriteKey> = self.unapplied.iter().filter(|k| k.0 == id && k.1 == proc).copied().collect();
        if gone.is_empty() {
            return;
        }
        self.unapplied.retain(|k| !gone.contains(k));
        self.staged.retain(|(k, _)| !gone.contains(k));
        self.idents[id].pair_drops.retain(|d| !d.3.is_some_and(|k| gone.contains(&k)));
    }

    /// Records the confirmed state when `B` moved (invariant 4).
    fn sample(&mut self, id: usize) {
        let Some(p) = self.idents[id].proc.as_ref() else { return };
        // `confirmed` panics while no replica is loaded (a refused `Start`).
        let e = &p.engine;
        let Ok((bh, head)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (st, head) = e.confirmed();
            (ToyMachine::new(true).board_hash(st), head)
        })) else {
            if !self.idents[id].unloaded {
                self.idents[id].unloaded = true;
                // The process cannot go on without a replica: it ends here.
                self.idents[id].proc = None;
                let line = self.trace.line(self.t, "check", &[("inv", V::I(6)), ("ok", V::I(0)), ("detail", V::S("no replica loaded after Start"))]);
                self.violations.push(Violation { invariant: 6, line, detail: format!("dev {id}: the engine loaded no replica at Start") });
            }
            return;
        };
        // Invariant 4 (task D6): how the board moved within this process, with
        // its class head then (`K` is the last persisted seq, §12.3 step 9).
        let k = self.idents[id].store.head().unwrap_or((0, [0; 32]));
        let line = self.trace.lines();
        let ident = &mut self.idents[id];
        if let Some(p) = ident.proc.as_mut()
            && p.b_from != head.seq
        {
            ident.crossings.push(Crossing { from: p.b_from, to: head.seq, to_chain: head.chain, k: k.0, k_chain: k.1, line });
            p.b_from = head.seq;
        }
        if (head.seq, head.chain) == ident.last_b {
            return;
        }
        let line = self.trace.lines();
        let ident = &mut self.idents[id];
        ident.last_b = (head.seq, head.chain);
        ident.samples.push((head.seq, head.chain, bh, line));
        if let Some((l, what, at_l)) = &ident.expect_alarm
            && head.seq > *at_l {
                let detail = format!("dev {id}: applied seq {} after {what} without an alarm", head.seq);
                self.violations.push(Violation { invariant: 4, line: *l, detail });
                ident.expect_alarm = None;
            }
    }

    /// Whether a welcome or page contradicts what the device holds (invariant 4).
    pub(super) fn contradiction(&self, id: usize, ev: &Event<ToyCommand>) -> Option<Contra> {
        let s = &self.idents[id].store;
        let (l, _) = s.head()?;
        // ENG-EFFECT-002: the engine ignores an answer whose request id it
        // did not issue or already received (a duplicated answer to a read
        // delivered after the first copy), so such a page is no relay head
        // the device saw and owes no alarm of §21.1 (task D5). A push (no
        // request id) and the first answer to a read count.
        if let Event::Page { req: Some(r), .. } = ev
            && !self.idents[id].proc.as_ref().is_some_and(|p| p.reads_open.contains(r))
        {
            return None;
        }
        let (head, entries): (Head, &[crate::PageEntry]) = match ev {
            Event::Welcome(w) => (w.head, &[]),
            Event::Page { page, .. } if !page.truncated => (page.head, &page.entries),
            _ => return None,
        };
        if head.seq < l {
            return Some(Contra { what: format!("a relay head {} below its log head {l}", head.seq), l });
        }
        if let Some(c) = s.chain_at(head.seq)
            && c != head.chain {
                return Some(Contra { what: format!("a relay chain at {} that differs from its log", head.seq), l });
            }
        for e in entries {
            if let Some(r) = s.log.get(&e.seq)
                && r.frame != e.frame {
                    return Some(Contra { what: format!("a page entry at {} that differs from its log", e.seq), l });
                }
        }
        None
    }

    // ---------- effects

    fn effect(&mut self, id: usize, e: Effect) {
        let name = fx_name(&e);
        *self.stats.effects.entry(name).or_default() += 1;
        let (fid, n, frames): (Option<u64>, Option<u64>, Vec<Hash32>) = match &e {
            Effect::Persist { id, ops } => (Some(*id), Some(ops.len() as u64), Vec::new()),
            Effect::ReadLog { req, from, to } => (Some(*req), Some(to.saturating_sub(*from) + 1), Vec::new()),
            Effect::ReadBase { req, .. } | Effect::Read { req, .. } => (Some(*req), None, Vec::new()),
            Effect::Append { req, frames } => (Some(*req), Some(frames.len() as u64), frames.iter().map(|f| h(f)).collect()),
            Effect::Admin { req, op } => {
                let fr: Vec<Hash32> = match op {
                    AdminRequest::Register { frame, .. } => vec![h(frame)],
                    AdminRequest::Fence { frame: Some(f), .. } => vec![h(f)],
                    AdminRequest::SeedTail { frames, .. } | AdminRequest::RestoreTail { frames, .. } => frames.iter().map(|f| h(f)).collect(),
                    _ => Vec::new(),
                };
                (Some(*req), Some(fr.len() as u64), fr)
            }
            Effect::Blob { req, .. } => (Some(*req), None, Vec::new()),
            Effect::ScheduleTick { at_mono_ms } => (Some(*at_mono_ms), None, Vec::new()),
            _ => (None, None, Vec::new()),
        };
        let note = if let Effect::Notify(nt) = &e { Some(note_name(nt)) } else { None };
        let mut f: Vec<(&str, V<'_>)> = vec![("dev", V::I(id as i128)), ("fx", V::S(note.unwrap_or(name)))];
        if let Some(x) = fid {
            f.push(("id", V::I(i128::from(x))));
        }
        if let Some(x) = n {
            f.push(("n", V::I(i128::from(x))));
        }
        if !frames.is_empty() {
            f.push(("frames", V::Hexes(&frames)));
        }
        let line = self.trace.line(self.t, "out", &f);
        if let Some(nn) = note {
            *self.stats.notifications.entry(nn).or_default() += 1;
        }
        match e {
            Effect::Persist { id: pid, ops } => {
                let key = (id, self.proc_no(id).unwrap_or(0), pid);
                self.unapplied.insert(key);
                self.cur_write = Some(key);
                self.note_persist(id, &ops, line);
                self.cur_write = None;
                let p = self.idents[id].proc.as_mut().expect("running");
                let hist = ops
                    .iter()
                    .any(|o| matches!(o, PersistOp::WriteIdentity(_) | PersistOp::WriteCheckpoint(_) | PersistOp::WriteBase(_)))
                    .then(|| p.engine.sealer().history());
                p.queue.push_back((pid, ops, hist));
                if !p.writing {
                    self.start_write(id);
                }
            }
            Effect::ReadLog { req, from, to } => {
                let proc = self.proc_no(id).unwrap_or(0);
                self.at(self.t + 1, Ev::Local { id, proc, ev: LocalAsk::Log { req, from, to } });
            }
            Effect::ReadBase { req, seq } => {
                let proc = self.proc_no(id).unwrap_or(0);
                self.at(self.t + 1, Ev::Local { id, proc, ev: LocalAsk::Base { req, seq } });
            }
            Effect::Connect { relay } => {
                let sel = self.sel_of_host(id, &relay.host);
                let ident = &mut self.idents[id];
                let k = ident.failures;
                let wait = if k == 0 || ident.skip_backoff {
                    0
                } else {
                    let hi = 60_000u64.min(1_000u64 << (k - 1).min(6));
                    1_000 + ident.rng.below(hi - 1_000 + 1)
                };
                ident.skip_backoff = false;
                let p = ident.proc.as_mut().expect("running");
                p.target = sel;
                p.connect_gen += 1;
                p.connecting = true;
                let (proc, tgen) = (p.no, p.connect_gen);
                self.at(self.t + wait, Ev::Connect { id, proc, tgen });
            }
            Effect::Disconnect => self.close_conn(id, false),
            Effect::Hello => {
                let p = self.idents[id].proc.as_mut().expect("running");
                p.hello_no += 1;
                let key = KEY_HELLO | p.hello_no;
                p.outstanding.insert(key, (self.t, "hello"));
                self.send_up(id, Call::Hello, key, 0);
            }
            Effect::Read { req, after, limit } => {
                if let Some(p) = self.idents[id].proc.as_mut() {
                    p.reads_open.insert(req);
                }
                self.outstanding(id, req, "read");
                self.send_up(id, Call::Read { req, after, limit }, req, 0);
            }
            Effect::Append { req, frames } => {
                self.settle_append(id, &frames, line);
                self.idents[id].sent.extend(frames.iter().map(|f| h(f)));
                self.outstanding(id, req, "append");
                let bytes: usize = frames.iter().map(Vec::len).sum();
                self.send_up(id, Call::Append { req, frames }, req, bytes);
            }
            Effect::Admin { req, op } => {
                self.outstanding(id, req, "admin");
                self.send_up(id, Call::Admin { req, op }, req, 0);
            }
            Effect::Blob { req, op } => {
                self.outstanding(id, req, "blob");
                let bytes = if let BlobRequest::Upload { blob, .. } = &op { blob.bytes.len() } else { 0 };
                self.send_up(id, Call::Blob { req, op }, req, bytes);
            }
            Effect::ScheduleTick { at_mono_ms } => {
                let p = self.idents[id].proc.as_mut().expect("running");
                p.tick_gen += 1;
                let mono = self.t - p.start_t + 1;
                if at_mono_ms <= mono + 1 {
                    self.stats.ticks_due_now += 1;
                }
                // A tick comes at the time asked (§31.4, ruling 7 of the D2
                // brief: at or after it), or now when that time has passed.
                let at = (p.start_t + at_mono_ms).saturating_sub(1).max(self.t);
                let (proc, tgen) = (p.no, p.tick_gen);
                self.at(at, Ev::Tick { id, proc, tgen });
            }
            Effect::Notify(nt) => self.on_notify(id, nt, line),
        }
    }

    /// §31.7 invariant 6: in the last 1,800,000 ms of the run no device emits
    /// an `Append` other than of beats and duty entries (§29.3: beats,
    /// snapshots' `snap` entries, the rules-upgrade proposal). A frame the
    /// simulator never saw put in an outbox counts as no duty entry.
    pub(super) fn settle_append(&mut self, id: usize, frames: &[Vec<u8>], line: u64) {
        if self.t + SETTLE_QUIET <= self.t_end {
            return;
        }
        for f in frames {
            let what = match self.frames.get(&h(f)) {
                Some((_, _, true)) => continue,
                Some((eid, kind, false)) => format!("entry {} of kind {kind:?}", hex(eid)),
                None => "a frame no outbox record carried".to_owned(),
            };
            let detail = format!("dev {id}: an Append of {what} at {} ms, in the last {SETTLE_QUIET} ms of the run", self.t);
            self.violations.push(Violation { invariant: 6, line, detail });
            return;
        }
    }

    fn outstanding(&mut self, id: usize, req: u64, what: &'static str) {
        if let Some(p) = self.idents[id].proc.as_mut() {
            p.outstanding.insert(req, (self.t, what));
        }
    }

    // ---------- persistence (ENG-PERSIST-001, ENG-PERSIST-004)

    fn start_write(&mut self, id: usize) {
        let crash_ppm = if self.faults_on { self.cfg.faults.crash_ppm.min(20_000) } else { 0 };
        let crash = (crash_ppm > 0 && self.fault.chance(crash_ppm)).then(|| match self.fault.below(3) {
            0 => CrashAt::Before,
            1 => CrashAt::During,
            _ => CrashAt::After,
        });
        let ident = &mut self.idents[id];
        let lat = 1 + ident.rng.below(20);
        let p = ident.proc.as_mut().expect("running");
        if p.queue.is_empty() {
            return;
        }
        p.writing = true;
        let proc = p.no;
        if let Some(CrashAt::Before) = crash {
            self.crash(id, CrashAt::Before);
            return;
        }
        self.at(self.t + lat, Ev::PersistDone { id, proc, crash });
    }

    fn persist_done(&mut self, id: usize, proc: u32, crash: Option<CrashAt>) {
        if !self.proc_is(id, proc) {
            return;
        }
        let ident = &mut self.idents[id];
        let p = ident.proc.as_mut().expect("running");
        let Some((pid, ops, hist)) = p.queue.pop_front() else { return };
        p.writing = false;
        let key = (id, proc, pid);
        let applied = match crash {
            Some(CrashAt::During) => {
                let applied = self.fault.chance(500_000);
                if applied {
                    self.idents[id].store.apply(&ops, hist.as_ref());
                    self.wrote(key);
                }
                self.crash(id, CrashAt::During);
                applied
            }
            Some(_) => {
                ident.store.apply(&ops, hist.as_ref());
                self.wrote(key);
                self.crash(id, CrashAt::After);
                true
            }
            None => {
                ident.store.apply(&ops, hist.as_ref());
                self.wrote(key);
                self.deliver(id, Event::Persisted { id: pid });
                if let Some(p) = self.idents[id].proc.as_ref()
                    && !p.writing && !p.queue.is_empty() {
                        self.start_write(id);
                    }
                true
            }
        };
        // A crash halt made durable (§16.2): an invariant-4 violation of this
        // identity between the halt's seq and the Skip of it names the spec
        // question it turns on (ENG-HALT-004 against §31.7 invariant 4).
        let ident = &mut self.idents[id];
        if applied
            && let Some(h) = ident.store.meta.as_ref().and_then(|m| m.halt.as_ref())
            && matches!(h.kind, crate::HaltKind::Crash { .. })
        {
            ident.crash_halts.insert(h.seq);
        }
    }

    /// What a `Persist` tells the invariants (2, 3, 5, alarms).
    pub(super) fn note_persist(&mut self, id: usize, ops: &[PersistOp], line: u64) {
        let bh = self.idents[id].proc.as_ref().and_then(|p| board_head(&p.engine));
        let b = bh.map_or(0, |h| h.seq);
        // The chain at `B`: which log the device followed there, where the
        // check reads what explains a deletion judged at `B` (task D8).
        let b_chain = bh.map(|h| h.chain);
        // The highest seq this write makes durable: a pending root is dropped in
        // the write that logs its own rotation (ENG-SEALER-009), while the
        // engine's durable head is still below that seq.
        let written = ops
            .iter()
            .filter_map(|o| if let PersistOp::AppendLog(rs) = o { rs.iter().map(|r| r.seq).max() } else { None })
            .max()
            .map_or(b, |s| s.max(b));
        // Task D7: how far its log reached (an `AppendLog`, or a checkpoint
        // that sets the log past the seqs it never held, §19.7, §19.8).
        let reach = ops.iter().filter_map(|o| match o {
            PersistOp::AppendLog(rs) => rs.iter().map(|r| r.seq).max(),
            PersistOp::WriteCheckpoint(c) => Some(c.board_seq),
            _ => None,
        });
        let ident = &mut self.idents[id];
        ident.log_reach = reach.fold(ident.log_reach, u64::max);
        // Task D7: a frame a relay made up, taken into its log (invariant 4:
        // none above a `Fence` that fenced the relay showing it, ENG-RECV-007).
        for o in ops {
            if let PersistOp::AppendLog(rs) = o {
                for r in rs {
                    let fh = h(&r.frame);
                    if self.made_up.contains_key(&fh) {
                        self.idents[id].took.push((r.seq, fh, line));
                    }
                }
            }
        }
        for op in ops {
            match op {
                PersistOp::Outbox(xs) => {
                    for x in xs {
                        match x {
                            OutboxOp::Put(r) => self.note_put(id, r),
                            OutboxOp::Drop(eid) => self.explain_drop(id, eid, b, line),
                        }
                    }
                }
                PersistOp::RewriteOutbox(recs) => {
                    let keep: BTreeSet<[u8; 16]> = recs.iter().map(|r| r.entry_id).collect();
                    let gone: Vec<[u8; 16]> = self.idents[id].live.keys().filter(|k| !keep.contains(*k)).copied().collect();
                    for g in gone {
                        self.explain_drop(id, &g, b, line);
                    }
                    self.idents[id].live.clear();
                    for r in recs {
                        self.note_put(id, r);
                    }
                }
                PersistOp::WriteMeta(meta) => {
                    let mut evidence = Vec::new();
                    for a in &meta.alarms {
                        if a.id > self.idents[id].max_alarm {
                            self.idents[id].max_alarm = a.id;
                            let k = alarm_name(a.kind);
                            *self.stats.alarms.entry(k).or_default() += 1;
                            let mut f: Vec<(&str, V<'_>)> = vec![("dev", V::I(id as i128)), ("kind", V::S(k))];
                            if let Some(s) = a.seq {
                                f.push(("seq", V::I(i128::from(s))));
                            }
                            let l = self.trace.line(self.t, "alarm", &f);
                            let t = self.t;
                            let ident = &mut self.idents[id];
                            ident.alarms.push((a.id, a.kind, a.seq, t));
                            ident.alarm_lines.push(l);
                            ident.expect_alarm = None;
                            if check::is_evidence(a.kind) {
                                evidence.push((a.kind, l, a.id));
                            }
                        }
                    }
                    for (kind, l, aid) in evidence {
                        self.stage(Staged::Alarm(id, kind, l, aid));
                    }
                    // The owner's answer to Q4 (H16): when each evidence
                    // alarm stops being unresolved, once this write is
                    // applied (after the raises above, so that an alarm a
                    // write raises resolved is resolved at once).
                    let live: BTreeSet<u64> = meta.alarms.iter().filter(|a| !a.resolved).map(|a| a.id).collect();
                    self.stage(Staged::Unresolved(id, live, line));
                    // Task D9: the snapshot duty, once this write is applied.
                    self.stage(Staged::SnapDuty(id, meta.duties.snapshot, line));
                }
                PersistOp::WriteCheckpoint(c) => {
                    if let Some((cks, _)) = self.idents[id].rejoin.as_mut() {
                        cks.insert(c.board_seq, c.board_chain);
                    }
                }
                PersistOp::TruncateLogBelow(p, fc) => {
                    let ctx = self.join_floor(id, *p) || self.rejoin_truncation(id, *p, *fc);
                    self.stage(Staged::Deletion((id, Deletion::Truncate(*p, ctx, b_chain), b, line)));
                }
                PersistOp::DeleteBases(seqs) => {
                    // The rejoin's own base deletion: one, between the confirmation and its truncation.
                    let ctx = match self.idents[id].rejoin.as_mut() {
                        Some((_, used)) if !*used => {
                            *used = true;
                            true
                        }
                        _ => false,
                    };
                    self.stage(Staged::Deletion((id, Deletion::Bases(seqs.clone(), ctx, b_chain), b, line)));
                }
                PersistOp::WriteIdentity(bytes) => {
                    if let Some((roots, pending)) = identity_keys(bytes) {
                        let ident = &mut self.idents[id];
                        let lost: Vec<u32> = ident.last_roots.difference(&roots).copied().collect();
                        let gone: Vec<[u8; 16]> = ident.last_pending.difference(&pending).copied().collect();
                        ident.last_roots = roots;
                        ident.last_pending = pending;
                        if !lost.is_empty() {
                            self.stage(Staged::Deletion((id, Deletion::Roots(lost, b_chain), b, line)));
                        }
                        if !gone.is_empty() {
                            let logged = ops.iter().find_map(|o| match o {
                                PersistOp::AppendLog(rs) => rs.iter().find(|r| r.seq == written).map(|r| r.chain),
                                _ => None,
                            });
                            let chain = logged.or_else(|| self.idents[id].store.chain_at(written));
                            self.stage(Staged::Deletion((id, Deletion::Pending(gone, chain), written, line)));
                        }
                    }
                    if let Some(p) = self.idents[id].proc.as_ref() {
                        for (e, r) in p.engine.sealer().roots() {
                            self.roots.insert((e, r));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The rejoin's own truncation (§19.7 step 4): `TruncateLogBelow(S + 1,
    /// Some(C_S))` after a `ConfirmRejoin`, with `S` and `C_S` those of a
    /// checkpoint written since the confirmation. It ends the rejoin's excuse.
    fn rejoin_truncation(&mut self, id: usize, p: u64, fc: Option<Hash32>) -> bool {
        let i = &mut self.idents[id];
        let Some((cks, _)) = &i.rejoin else { return false };
        let ok = fc.is_some() && p > 0 && cks.get(&(p - 1)).copied() == fc;
        if ok {
            i.rejoin = None;
        }
        ok
    }

    /// A truncation to the floor of a join (§19.8: the log is empty, its floor `h + 1`).
    fn join_floor(&self, id: usize, p: u64) -> bool {
        let i = &self.idents[id];
        i.joined_at > 0 && p <= i.joined_at + 1
    }

    fn note_put(&mut self, id: usize, r: &OutboxRecord) {
        // A put of a record already dropped as a cancelled hold would bring it back.
        self.cancelled.remove(&r.entry_id);
        self.staged.retain(|(_, s)| !matches!(s, Staged::Cancelled(e) if *e == r.entry_id));
        self.first_put.entry(r.entry_id).or_insert(self.t);
        if let Some(ticket) = r.op {
            self.entry_ops.insert(r.entry_id, (id, ticket));
        }
        if let Some(fr) = &r.frame {
            let duty = matches!(
                (&r.kind, &r.body),
                (Kind::Beat | Kind::Snap, _) | (Kind::Ctl, Body::Ctl(CtlIntent::RulesUpgrade { mode: crate::UpgradeMode::Normal, .. }))
            );
            self.frames.insert(h(fr), (r.entry_id, r.kind, duty));
        }
        if let Body::Snap(info) = &r.body {
            self.snap_seqs.insert(r.entry_id, info.seq);
        }
        self.idents[id].live.insert(r.entry_id, r.clone());
    }

    /// Invariant 5 for an outbox `Drop`: the entry reached the board head; or
    /// a hold was cancelled: the held, unsent `Create` of the item that the
    /// `Forget` being enqueued names (`Coalesce::CancelBoth`, §9.3); or a
    /// pairing's unsent `DeviceAdded`, explained by a `PairFailed` for it in
    /// the same or the next call (ruling 2 of the D2 brief, §28.4 step 3). A
    /// rejoin keeps every outbox record (ENG-BOOT-008) and explains no drop.
    pub(super) fn explain_drop(&mut self, id: usize, eid: &[u8; 16], b: u64, line: u64) {
        let Some(r) = self.idents[id].live.remove(eid) else { return };
        let st = &self.idents[id].store;
        let in_log = |fh: &Hash32| st.by_hash.get(fh).is_some_and(|s| *s <= b);
        let reached = r.seen.or(r.ack.map(|a| a.0)).is_some_and(|s| s <= b)
            || r.frame.as_ref().is_some_and(|f| in_log(&h(f)))
            || r.frame_hash.as_ref().is_some_and(in_log);
        let cancelled_hold = !reached
            && r.hold
            && r.frame.is_none()
            && r.ack.is_none()
            && match (&r.body, self.cur_forget) {
                (Body::Cmd(payload), Some((fid, _, item))) if fid == id => {
                    matches!(ToyMachine::new(true).parse(payload), Ok(ToyCommand::Create { id: c, .. }) if c == item)
                }
                _ => false,
            };
        if cancelled_hold {
            self.stage(Staged::Cancelled(*eid));
        }
        if !reached
            && let crate::Via::Register { dev, .. } = r.via
        {
            let call = self.idents[id].calls;
            let key = self.cur_write.filter(|k| self.unapplied.contains(k));
            self.idents[id].pair_drops.push((dev, call, line, key));
            return;
        }
        // §19.4 step 5, ENG-SNAP-004: a `snap` record no `Append` carried,
        // dropped unsent because the epoch moved past its blob's. Judged at
        // the end against the log the device followed (task D5).
        if !reached
            && r.kind == Kind::Snap
            && let Body::Snap(info) = &r.body
        {
            let sent = &self.idents[id].sent;
            let unsent = r.ack.is_none()
                && r.seen.is_none()
                && !r.frame.as_ref().is_some_and(|f| sent.contains(&h(f)))
                && !r.frame_hash.as_ref().is_some_and(|fh| sent.contains(fh));
            if unsent {
                let chain = self.idents[id].store.chain_at(b);
                self.stage(Staged::Deletion((id, Deletion::Snap(*eid, info.epoch, chain), b, line)));
                return;
            }
        }
        if !(reached || cancelled_hold) {
            let detail = format!(
                "dev {id}: outbox Drop of {} (kind {:?}, seen {:?}, ack {:?}) with B = {b}",
                hex(eid),
                r.kind,
                r.seen,
                r.ack.map(|a| a.0)
            );
            self.stage(Staged::Violation(Violation { invariant: 5, line, detail }));
        }
    }

    // ---------- sessions

    fn connect_now(&mut self, id: usize, proc: u32, tgen: u64) {
        let Some(p) = self.idents[id].proc.as_mut() else { return };
        if p.no != proc || p.connect_gen != tgen || !p.connecting {
            return;
        }
        let Some(sel) = p.target else {
            p.connecting = false;
            self.idents[id].failures += 1;
            self.deliver(id, Event::Disconnected { unreachable: true, paused_until_ms: None });
            return;
        };
        p.conn_no += 1;
        p.conn = Some(Conn { no: p.conn_no, sel, socket: None, welcomed_t: None, sock_t: 0, shown: None });
        let key = KEY_CONNECT | p.conn_no;
        self.send_up(id, Call::Login, key, 0);
    }

    /// Ends the current session: closes the socket at the relay; answers still
    /// in flight are discarded (`device.md` §10.5 `Disconnect`).
    pub(super) fn close_conn(&mut self, id: usize, failure: bool) {
        self.owe_end(id);
        let t = self.t;
        let ident = &mut self.idents[id];
        let Some(p) = ident.proc.as_mut() else { return };
        p.connecting = false;
        p.outstanding.clear();
        let Some(c) = p.conn.take() else { return };
        p.conn_no += 1;
        if c.welcomed_t.is_some_and(|w| t >= w + 60_000) {
            ident.failures = 0;
        }
        if failure {
            ident.failures += 1;
        }
        if let Some(s) = c.socket {
            self.relay(c.sel).socket_close(s);
        }
    }

    fn timeout(&mut self, id: usize, proc: u32, conn: u64, key: u64) {
        let Some(p) = self.idents[id].proc.as_ref() else { return };
        let connect = key & KEY_CONNECT != 0 && key & KEY_HELLO == 0;
        // A request (HTTPS) outlives the session number it was sent under
        // until a disconnect clears it; a connect attempt does not.
        if p.no != proc || (connect && p.conn_no != conn) {
            return;
        }
        let live = if connect {
            p.connecting && p.conn.as_ref().is_some_and(|c| c.welcomed_t.is_none())
        } else {
            p.outstanding.contains_key(&key)
        };
        if !live {
            return;
        }
        self.close_conn(id, true);
        self.deliver(id, Event::Disconnected { unreachable: true, paused_until_ms: None });
    }

    // ---------- the network

    fn net_delay(&mut self) -> u64 {
        let d = if self.faults_on { u64::from(self.cfg.faults.delay_ms.min(5_000)) } else { 0 };
        LATENCY + if d > 0 { self.net.below(d + 1) } else { 0 }
    }

    fn lost(&mut self, id: usize) -> bool {
        let p = if self.faults_on { self.cfg.faults.loss_ppm.min(200_000) } else { 0 };
        if p > 0 && self.net.chance(p) {
            self.fault_line("loss", ("dev", id as i128), &[]);
            return true;
        }
        false
    }

    fn dup(&mut self, id: usize) -> bool {
        let p = if self.faults_on { self.cfg.faults.dup_ppm.min(50_000) } else { 0 };
        if p > 0 && self.net.chance(p) {
            self.fault_line("duplication", ("dev", id as i128), &[]);
            return true;
        }
        false
    }

    /// A restore tail device `id` sends to `sel` now, not yet answered: the
    /// relay's head and the device's durable log now (task D6, §31.7).
    fn restore_try(&mut self, id: usize, sel: Sel, first_seq: u64, frames: &[Vec<u8>]) -> RestoreTry {
        let head = self.relay(sel).head();
        let holds = self.idents[id].store.run_head();
        let line = self.trace.lines();
        RestoreTry { sel, line, first_seq, frames: frames.iter().map(|f| h(f)).collect(), answer: Answer::Unanswered, head, holds }
    }

    pub(super) fn send_up(&mut self, id: usize, call: Call, key: u64, bytes: usize) {
        let Some(p) = self.idents[id].proc.as_ref() else { return };
        let (proc, conn) = (p.no, p.conn_no);
        let host_sel = match &call {
            Call::Admin { op: AdminRequest::Door { host } | AdminRequest::Seed { host, .. } | AdminRequest::SeedTail { host, .. }, .. } => {
                Some(self.sel_of_host(id, host))
            }
            _ => None,
        };
        let sel = match host_sel {
            Some(s) => s,
            None => p.conn.as_ref().map(|c| c.sel).or(p.target),
        };
        let timeout = TIMEOUT + (bytes as u64 * 1_000).div_ceil(65_536);
        self.at(self.t + timeout, Ev::Timeout { id, proc, conn, key });
        let Some(sel) = sel else { return };
        if let Call::Admin { op: AdminRequest::RestoreTail { first_seq, frames, .. }, .. } = &call {
            #[cfg(test)]
            if self.drop_restore_tails.as_ref().is_some_and(|f| f(id, *first_seq)) {
                return;
            }
            let x = self.restore_try(id, sel, *first_seq, frames);
            self.restore_sent.insert((id, proc, key), self.restore_tails.len());
            self.restore_tails.push(x);
            // It pays what this process owed (`owe_from`), late or not.
            self.owe_end(id);
        }
        if self.lost(id) {
            return;
        }
        let d = self.net_delay();
        if self.dup(id) {
            let d2 = self.net_delay();
            self.at(self.t + d2, Ev::ToRelay { id, proc, conn, sel, call: call.clone() });
        }
        self.at(self.t + d, Ev::ToRelay { id, proc, conn, sel, call });
    }

    /// Sends a message down to a device; socket messages keep their order.
    /// `from` is the relay state that produced it, now.
    fn send_down(&mut self, id: usize, proc: u32, conn: u64, msg: Down, socket: bool, from: Sel) {
        if self.lost(id) {
            return;
        }
        let from = (from, self.trace.lines());
        let copies = if self.dup(id) { 2 } else { 1 };
        for _ in 0..copies {
            let mut at = self.t + self.net_delay();
            if socket
                && let Some(c) = self.idents[id].proc.as_mut().and_then(|p| p.conn.as_mut()).filter(|c| c.no == conn) {
                    at = at.max(c.sock_t + 1);
                    c.sock_t = at;
                }
            self.at(at, Ev::Down { id, proc, conn, msg: msg.clone(), from });
        }
    }

    /// §31.7 invariant 2, last outcome (task D7): an event that a relay state
    /// of the reference log produced (a relay, not a fork's copy) reaches the
    /// engine: the identity met that relay state then (`met_reference`). The
    /// runtime's own `Disconnected` is no message of a relay.
    fn note_met(&mut self, id: usize, from: (Sel, u64), ev: &Event<ToyCommand>) {
        if matches!(from.0, Sel::Main(_)) && !matches!(ev, Event::Disconnected { .. }) {
            let m = &mut self.idents[id].met_reference;
            *m = (*m).max(from.1);
        }
    }

    pub(super) fn down(&mut self, id: usize, proc: u32, conn: u64, msg: Down, from: (Sel, u64)) {
        let Some(p) = self.idents[id].proc.as_mut() else { return };
        // An answer to a request still outstanding is delivered even when it
        // was sent before the current session began (a request emitted while
        // connecting); a disconnect clears the outstanding requests (§10.5).
        let answer_live = matches!(&msg, Down::Answer(key, _) if p.outstanding.contains_key(key));
        if p.no != proc || (p.conn_no != conn && !answer_live) {
            return;
        }
        match msg {
            Down::Events(evs) => {
                if !p.connecting {
                    return;
                }
                p.connecting = false;
                let failed = evs.iter().any(|e| matches!(e, Event::Disconnected { .. }));
                if failed {
                    p.conn = None;
                    p.conn_no += 1;
                    self.idents[id].failures += 1;
                } else if let Some(c) = p.conn.as_mut() {
                    c.welcomed_t = Some(self.t);
                }
                for e in evs {
                    if !self.proc_is(id, proc) {
                        return;
                    }
                    self.note_met(id, from, &e);
                    self.deliver(id, e);
                }
            }
            Down::Answer(key, ev) => {
                let first = p.outstanding.remove(&key).is_some();
                if first
                    && let Some(acks) = self.pending_acks.remove(&(id, proc, key)) {
                        for (eid, ref_branch) in acks {
                            let line = self.trace.lines() + 1;
                            self.acked.push((eid, id, line, ref_branch));
                        }
                    }
                if let Event::Disconnected { unreachable, .. } = ev {
                    self.close_conn(id, unreachable);
                }
                self.note_met(id, from, &ev);
                self.deliver(id, ev);
            }
            Down::Sock(m) => {
                // The runtime opens its socket from the login's answer: until
                // that answer has arrived (it may be lost, or still on its
                // way) it holds no socket, and nothing the relay pushes on
                // the one it opened reaches the engine (§31.4; `device.md`
                // §10.5).
                if !p.conn.as_ref().is_some_and(|c| c.welcomed_t.is_some()) {
                    return;
                }
                let ev = match m {
                    SockMsg::Push(page) => Event::Page { req: None, page },
                    SockMsg::Second(s) => Event::Second { session: s },
                    SockMsg::Displaced(s) => Event::Displaced { session: s },
                    SockMsg::State { .. } => Event::RelayRefused { req: None, refusal: refusal(403, "relay/fenced") },
                    SockMsg::Close(code) => {
                        if let Some(c) = p.conn.as_mut() {
                            c.socket = None;
                        }
                        if code == 4001 || code == 4002 {
                            return;
                        }
                        let unreachable = !(code == 4003 || code == 4004);
                        self.close_conn(id, unreachable);
                        Event::Disconnected { unreachable, paused_until_ms: None }
                    }
                    SockMsg::Welcome(_) | SockMsg::Result { .. } | SockMsg::Page { .. } | SockMsg::Error { .. } => return,
                };
                self.note_met(id, from, &ev);
                self.deliver(id, ev);
            }
        }
    }

    // ---------- the relays

    fn cred(&self, id: usize, sel: Sel) -> Cred {
        let r = match sel {
            Sel::Main(r) => r,
            Sel::Fork => 0,
        };
        let i = &self.idents[id];
        Cred::Token { dev: i.dev, generation: i.tokens.get(&r).copied().unwrap_or(0) }
    }

    /// Whether the relay would answer `relay/token_stale` to this credential (§8.2).
    fn token_stale(&mut self, sel: Sel, cred: &Cred) -> bool {
        let Cred::Token { dev, generation } = cred else { return false };
        self.relay(sel).devices().get(dev).is_some_and(|d| d.role == 1 && d.state == 1 && d.generation != *generation)
    }

    fn sel_index(sel: Sel) -> usize {
        match sel {
            Sel::Main(r) => r,
            Sel::Fork => 0,
        }
    }

    /// Routes socket messages the relay sent to the sockets' devices.
    pub(super) fn route(&mut self, sel: Sel, outs: Vec<Out>) {
        for o in outs {
            let found = self.idents.iter().position(|i| {
                i.proc.as_ref().and_then(|p| p.conn.as_ref()).is_some_and(|c| c.sel == sel && c.socket == Some(o.socket))
            });
            let Some(id) = found else { continue };
            let mut msg = o.msg;
            if let SockMsg::Push(page) = &mut msg
                && !self.withhold(id, page) {
                    continue;
                }
            let p = self.idents[id].proc.as_ref().expect("running");
            let (proc, conn) = (p.no, p.conn_no);
            self.send_down(id, proc, conn, Down::Sock(msg), true, sel);
        }
    }

    /// Withholding (§31.6): entries above the seq are not served to the
    /// device while the others progress. The relay shows it a stale view: the
    /// head at that seq, no entry above it (an empty page with a head above
    /// the device's log is not evidence by §12.3, and the engine would read
    /// again at once; see task D's report). Returns false when nothing is left
    /// of a push.
    fn withhold(&self, id: usize, page: &mut Page) -> bool {
        let Some(head) = self.withheld_head(id) else { return true };
        page.entries.retain(|e| e.seq <= head.seq);
        page.head = head;
        page.more = page.entries.last().is_some_and(|e| e.seq < head.seq);
        !page.entries.is_empty()
    }

    fn withheld_head(&self, id: usize) -> Option<Head> {
        let (wid, w) = self.withheld?;
        if wid != id {
            return None;
        }
        let r = self.archive.get((w as usize).checked_sub(1)?)?;
        Some(Head { seq: r.seq, chain: r.chain })
    }

    pub(super) fn at_relay(&mut self, id: usize, proc: u32, conn: u64, sel: Sel, call: Call) {
        if sel == Sel::Fork && self.fork.is_none() {
            return;
        }
        let now = self.sel_now(sel);
        let mut cred = self.cred(id, sel);
        let dev = self.idents[id].dev;
        let before = self.relay(sel).head();
        // §11.9: the runtime handles `relay/token_stale` itself: it logs in
        // again and sends the request with the new token; the engine sees
        // neither. (A refused login reaches the engine as `RelayRefused { req:
        // None }` then `Disconnected`, below.)
        let by_token = !matches!(call, Call::Login | Call::Admin { op: AdminRequest::Door { .. } | AdminRequest::Seed { .. }, .. });
        if by_token && self.token_stale(sel, &cred) {
            let reply = self.relay(sel).login(now, &cred, &dev);
            self.route(sel, reply.out);
            if let Ok(login) = reply.result {
                self.idents[id].tokens.insert(Self::sel_index(sel), login.generation);
                cred = Cred::Token { dev, generation: login.generation };
                self.stats.token_renewals += 1;
            }
        }
        match call {
            Call::Login => {
                let reply = self.relay(sel).login(now, &cred, &dev);
                self.route(sel, reply.out);
                let evs = match reply.result {
                    Ok(login) => {
                        self.idents[id].tokens.insert(Self::sel_index(sel), login.generation);
                        let cred = Cred::Token { dev, generation: login.generation };
                        match self.relay(sel).socket_open(now, &cred) {
                            Ok((sid, evicted)) => {
                                self.route(sel, evicted);
                                let session = self.idents[id].proc.as_ref().filter(|p| p.no == proc).map(|p| p.session);
                                let Some(session) = session else {
                                    self.relay(sel).socket_close(sid);
                                    return;
                                };
                                let outs = self.relay(sel).socket_hello(now, sid, session, 0);
                                let mut welcome = None;
                                let mut rest = Vec::new();
                                for o in outs {
                                    match o.msg {
                                        SockMsg::Welcome(mut w) if o.socket == sid => {
                                            if let Some(hd) = self.withheld_head(id) {
                                                w.head = hd;
                                            }
                                            welcome = Some(w)
                                        }
                                        _ => rest.push(o),
                                    }
                                }
                                if let Some(c) = self.idents[id].proc.as_mut().and_then(|p| p.conn.as_mut()).filter(|c| c.no == conn) {
                                    c.socket = Some(sid);
                                } else {
                                    self.relay(sel).socket_close(sid);
                                }
                                self.route(sel, rest);
                                let mut evs = Vec::new();
                                if let Some((first_epoch, wraps)) = login.wraps.filter(|w| !w.1.is_empty()) {
                                    evs.push(Event::MissedRoots { first_epoch, wraps });
                                }
                                evs.push(Event::Connected { push: true });
                                match welcome {
                                    Some(w) => evs.push(Event::Welcome(w)),
                                    None => evs.push(Event::Disconnected { unreachable: false, paused_until_ms: None }),
                                }
                                evs
                            }
                            Err(r) => vec![
                                Event::RelayRefused { req: None, refusal: r },
                                Event::Disconnected { unreachable: false, paused_until_ms: None },
                            ],
                        }
                    }
                    Err(r) => vec![
                        Event::RelayRefused { req: None, refusal: r },
                        Event::Disconnected { unreachable: false, paused_until_ms: None },
                    ],
                };
                self.send_down(id, proc, conn, Down::Events(evs), true, sel);
            }
            Call::Hello => {
                let reply = self.relay(sel).hello(now, &cred);
                let key = self.idents[id].proc.as_ref().map_or(0, |p| KEY_HELLO | p.hello_no);
                let ev = match reply.result {
                    Ok(mut w) => {
                        if let Some(hd) = self.withheld_head(id) {
                            w.head = hd;
                        }
                        Event::Welcome(w)
                    }
                    Err(r) => whole(None, r),
                };
                self.send_down(id, proc, conn, Down::Answer(key, ev), false, sel);
            }
            Call::Read { req, after, limit } => {
                let reply = self.relay(sel).read(now, &cred, after, limit);
                let ev = match reply.result {
                    Ok(mut page) => {
                        self.withhold(id, &mut page);
                        Event::Page { req: Some(req), page }
                    }
                    Err(r) => whole(Some(req), r),
                };
                self.send_down(id, proc, conn, Down::Answer(req, ev), false, sel);
            }
            Call::Append { req, frames } => {
                let reply = self.relay(sel).append(now, &cred, &frames);
                self.route(sel, reply.out);
                let ev = match reply.result {
                    Ok(results) => {
                        let mut acks = Vec::new();
                        for (f, r) in frames.iter().zip(&results) {
                            if let AppendResult::New { seq, .. } | AppendResult::Dup { seq, .. } = r
                                && let Some((eid, _, _)) = self.frames.get(&h(f)) {
                                    acks.push((*eid, sel == Sel::Main(self.home)));
                                    let line = self.trace.lines();
                                    self.acks.push(AckFact { eid: *eid, ident: id, sel, seq: *seq, frame: h(f), line });
                                }
                        }
                        if !acks.is_empty() {
                            self.pending_acks.insert((id, proc, req), acks);
                        }
                        Event::AppendResults { req, results }
                    }
                    Err(r) => whole(Some(req), r),
                };
                self.send_down(id, proc, conn, Down::Answer(req, ev), false, sel);
            }
            Call::Admin { req, op } => {
                let (cred, ridx) = match &op {
                    AdminRequest::Door { .. } | AdminRequest::Seed { .. } => (Cred::Create, Self::sel_index(sel)),
                    _ => (cred, Self::sel_index(sel)),
                };
                let reply = self.relay(sel).admin(now, &cred, &dev, &op);
                self.route(sel, reply.out);
                if reply.result.is_ok() {
                    match &op {
                        AdminRequest::Register { dev: d, .. } => {
                            if let Some(g) = reply.token_gen {
                                self.reg_tokens.insert(*d, (ridx, g));
                            }
                        }
                        AdminRequest::Seed { first_seq, last_seq, .. } => {
                            if let Some(g) = reply.token_gen {
                                self.idents[id].tokens.insert(ridx, g);
                            }
                            if ridx != self.home {
                                self.seeding = Some((ridx, *first_seq, *last_seq));
                            }
                        }
                        _ => {}
                    }
                }
                let registers = match &op {
                    AdminRequest::Register { dev: d, .. } => Some(*d),
                    _ => None,
                };
                let carried = match &op {
                    AdminRequest::Register { frame, .. } => Some(frame.clone()),
                    AdminRequest::Fence { frame: Some(f), .. } => Some(f.clone()),
                    _ => None,
                };
                if let (Some(f), Ok(ok)) = (carried, &reply.result)
                    && let Some(seq) = ok.seq
                        && let Some((eid, _, _)) = self.frames.get(&h(&f)) {
                            let eid = *eid;
                            if let Some(d) = registers {
                                self.registered.insert(eid, d);
                            }
                            self.pending_acks.insert((id, proc, req), vec![(eid, sel == Sel::Main(self.home))]);
                            let line = self.trace.lines();
                            self.acks.push(AckFact { eid, ident: id, sel, seq, frame: h(&f), line });
                        }
                // `relay.md` §12.9: how the relay first answered each restore
                // tail, and its head then (task D6). A second copy of one
                // request (`duplication`) is no other restore tail.
                if let AdminRequest::RestoreTail { first_seq, frames, .. } = &op {
                    let answer = match &reply.result {
                        Ok(_) => Answer::Stored,
                        Err(r) => Answer::Refused(r.code.clone(), r.index),
                    };
                    let fh: Vec<Hash32> = frames.iter().map(|f| h(f)).collect();
                    let sent = self.restore_sent.get(&(id, proc, req)).copied();
                    let i = match sent.filter(|i| self.restore_tails[*i].first_seq == *first_seq && self.restore_tails[*i].frames == fh) {
                        Some(i) => i,
                        None => {
                            let x = self.restore_try(id, sel, *first_seq, frames);
                            self.restore_sent.insert((id, proc, req), self.restore_tails.len());
                            self.restore_tails.push(x);
                            self.restore_tails.len() - 1
                        }
                    };
                    let line = self.trace.lines();
                    let x = &mut self.restore_tails[i];
                    if x.answer == Answer::Unanswered {
                        (x.answer, x.line, x.head) = (answer, line, before);
                    }
                }
                let ev = match reply.result {
                    Ok(ok) => Event::AdminResult { req, result: Ok(ok) },
                    Err(r) if is_whole_admin(&r) => Event::RelayRefused { req: Some(req), refusal: r },
                    Err(r) => Event::AdminResult { req, result: Err(r) },
                };
                self.send_down(id, proc, conn, Down::Answer(req, ev), false, sel);
            }
            Call::Blob { req, op } => {
                let reply = self.relay(sel).blob(now, &cred, &op);
                self.route(sel, reply.out);
                let ev = match reply.result {
                    Ok(ok) => Event::BlobResult { req, result: Ok(ok) },
                    Err(r) if is_whole_admin(&r) => Event::RelayRefused { req: Some(req), refusal: r },
                    Err(r) => Event::BlobResult { req, result: Err(r) },
                };
                self.send_down(id, proc, conn, Down::Answer(req, ev), false, sel);
            }
        }
        if self.relay(sel).head() != before {
            self.relay_line(sel, "store");
        }
        // The board's home moves once the new relay holds the whole seeded tail.
        if let Some((r, first, last)) = self.seeding
            && sel == Sel::Main(r) && self.relays[r].head().is_some_and(|h| h.seq >= last) {
                self.seeding = None;
                self.rehome(r, first);
            }
    }

    /// The board's home moves to relay `r` once it is seeded (§28.3 stage 3):
    /// the reference log continues there from `first_seq`.
    fn rehome(&mut self, r: usize, first_seq: u64) {
        let old: Vec<LogRow> = self.archive.iter().filter(|x| x.seq >= first_seq).cloned().collect();
        if !old.is_empty() {
            let line = self.trace.lines();
            self.branches.push(BranchLog { rows: self.archive.clone(), why: "the old relay after a move", line, removed_from: first_seq });
        }
        self.archive.truncate(first_seq.saturating_sub(1) as usize);
        self.home = r;
        self.moved = true;
        self.sync_archive();
    }
}

/// A whole-request refusal of `Hello`, `Read` or `Append` (`device.md` §10.6).
fn whole(req: Option<u64>, r: RelayRefusal) -> Event<ToyCommand> {
    if r.status == 408 || r.status == 503 {
        Event::Disconnected { unreachable: true, paused_until_ms: None }
    } else {
        Event::RelayRefused { req, refusal: r }
    }
}

/// The refusals of an `Admin` or `Blob` that come as `RelayRefused` (`device.md` §10.6).
fn is_whole_admin(r: &RelayRefusal) -> bool {
    matches!(r.code.as_str(), "relay/fenced" | "relay/revoked" | "relay/no_board" | "relay/seeding")
}

/// The confirmed head, or `None` while the engine holds no replica
/// (`Engine::confirmed` panics then).
pub(crate) fn board_head(e: &Eng) -> Option<Head> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| e.confirmed().1)).ok()
}

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

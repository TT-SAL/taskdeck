//! Operations, user actions and platform events on the sync thread
//! (device.md §17.7 to §17.9, `engine.md` §28, §30.4): each call becomes the
//! engine input its row names, answered after the turn's publish.
//!
//! An operation's answer is its ticket, or the refusal the engine gave in
//! the same `handle` call (`engine/op_busy`, `engine/revoke_target`, ...);
//! its later `OpDone` is kept in `Shared::ops_done` for `wait_op`.

use std::sync::mpsc::Sender;
use std::sync::Arc;

use taskdeck_sync::{Event, Operation, StateMachine, UserAction};
use zeroize::Zeroizing;

use crate::net::Job;
use crate::runtime::{DeviceZone, Runtime, err, later};
use crate::{CoreMachine, DeviceError};

/// A platform event (device.md §17.9).
pub(crate) enum PlatformEvent {
    Foreground(bool),
    Resume,
    /// A background run starts or ends (§10.9).
    Background(bool),
    /// devicectl's `fetch_now` (§19.2): both fetchers at once.
    #[cfg(feature = "test-trust")]
    FetchNow,
    Zone(taskdeck_core::time::TableZone),
}

/// What a move holds while it runs (device.md §17.8 `move_board`).
pub(crate) struct MoveSecret {
    pub(crate) host: String,
    pub(crate) secret: Zeroizing<String>,
}

/// The re-pair of §18.4 in progress: the old identity's unsent commands,
/// resubmitted once the new engine has joined.
pub(crate) struct RePair {
    pub(crate) commands: Vec<Vec<u8>>,
    pub(crate) from_device_no: u16,
    /// The old identity's, as `unsent.tdk` holds it (kept, not used).
    pub(crate) origin_state: Vec<u8>,
    pub(crate) old_dir: std::path::PathBuf,
    pub(crate) sent: bool,
    /// `device.tdk`'s `resubmit.order` (§16, §18.4), once handed to the engine.
    pub(crate) order: Option<u64>,
}

/// The facade's names of the engine's operation kinds (§17.8 `OpView`).
pub(crate) fn op_kind(kind: &str) -> &'static str {
    const KINDS: &[&str] =
        &["restore_to", "purge", "move", "follow_address", "revoke", "skip", "rules_override", "close_board", "adopt"];
    KINDS.iter().find(|k| **k == kind).copied().unwrap_or("other")
}

impl Runtime {
    /// `Op(..)` (§17.7, §17.8): the ticket, or the engine's refusal of the
    /// same `handle` call. A move's create secret goes to the transport
    /// first and is wiped when the move ends.
    pub(crate) fn op_call(&mut self, op: Operation, secret: Option<MoveSecret>, reply: Sender<Result<u64, DeviceError>>) {
        if self.synced.is_none() {
            self.deferred.push(later(reply, Err(err("device/wrong_mode"))));
            return;
        }
        let ticket = self.ticket();
        let restore = matches!(op, Operation::RestoreTo { .. });
        if let Some(m) = secret {
            self.move_ticket = Some(ticket);
            self.net.submit(Job::MoveSecret(Some((m.host, m.secret))));
        }
        self.feed(Event::Op { ticket, op });
        let done = self.shared.op_result(ticket);
        let r = match done {
            Some(Err(code)) => {
                // ENG-RESET-001's refusal, under the facade's code (§17.8).
                let code = if restore && code == "engine/restore_target" { "device/restore_target" } else { code };
                Err(err(code))
            }
            _ => Ok(ticket),
        };
        self.deferred.push(later(reply, r));
    }

    /// `OpDone` (§30.3): kept for `wait_op`; a move's create secret wiped.
    pub(crate) fn op_done(&mut self, ticket: u64, result: Result<(), &'static str>) {
        self.shared.put_op_result(ticket, result);
        if self.move_ticket == Some(ticket) {
            self.move_ticket = None;
            self.net.submit(Job::MoveSecret(None));
        }
        self.dirty.ops = true;
        self.dirty.status = true;
    }

    /// `User(..)` (§17.7): a `MoveCode` is answered by the
    /// `MoveCodeResult` of the same `handle` call (ENG-MOVE-008).
    pub(crate) fn user_call(&mut self, action: UserAction, reply: Sender<Result<(), DeviceError>>) {
        if self.synced.is_none() {
            self.deferred.push(later(reply, Err(err("device/wrong_mode"))));
            return;
        }
        let code = matches!(action, UserAction::MoveCode { .. });
        self.move_code_result = None;
        self.feed(Event::User(action));
        let r = if code {
            match self.move_code_result.take() {
                Some(Ok(())) => Ok(()),
                Some(Err(c)) => Err(err(c)),
                None => Err(err("engine/move_no_fence")),
            }
        } else {
            Ok(())
        };
        self.dirty.status = true;
        self.dirty.notices = true;
        self.dirty.banners = true;
        self.deferred.push(later(reply, r));
    }

    /// The platform events of §17.9.
    pub(crate) fn platform_call(&mut self, event: PlatformEvent, reply: Sender<Result<(), DeviceError>>) {
        match event {
            PlatformEvent::Foreground(visible) => {
                // §10.9: on `true` the next `Connect` goes through and skips
                // the backoff (`notify_resume`); on `false` on Android the
                // transport closes the socket and holds every `Connect`.
                let was = self.foreground;
                self.foreground = visible;
                self.net.submit(Job::Foreground(visible));
                if visible && !was {
                    self.resume();
                }
            }
            PlatformEvent::Resume => self.resume(),
            PlatformEvent::Background(on) => {
                self.background_run = on;
                self.net.submit(Job::Background(on));
                if on && self.synced.is_some() {
                    self.tick_now();
                }
            }
            #[cfg(feature = "test-trust")]
            PlatformEvent::FetchNow => self.fetch_now(),
            PlatformEvent::Zone(z) => {
                self.zone = Arc::new(DeviceZone::Table(z));
                self.dirty.view = true;
                self.dirty.overlay = true;
            }
        }
        self.deferred.push(later(reply, Ok(())));
    }

    /// `notify_resume` (§10.7): the next `Connect` skips the retry delay
    /// once, and the engine looks at its timers now.
    fn resume(&mut self) {
        self.net.submit(Job::Resume);
        if self.synced.is_some() {
            self.tick_now();
        }
    }

    /// §18.4: once the new engine has joined, the old identity's unsent
    /// commands are resubmitted with the new identity's minter, and the
    /// facade's minter becomes what the rebind leaves (`core.md` §7.5).
    pub(crate) fn check_resubmit(&mut self) {
        self.check_repair_abort();
        let Some(rp) = self.repair.as_ref() else { return };
        if rp.sent {
            return;
        }
        let Some(s) = self.synced.as_mut() else { return };
        let Some(device_no) = s.engine.device_no() else { return };
        // Exactly once across a restart (§18.4): `resubmit.order` is made
        // durable before the commands go to the engine, whose records of
        // them are written as one (`coalesce`). A record above that order
        // after a restart means they are in the outbox: only the cleanup is
        // left. None means none reached it: they go again.
        let now = s.store.outbox_order_max();
        crate::crash_point("resubmit_start");
        match rp.order {
            Some(o) if now > o => return self.resubmit_done(),
            Some(_) => {}
            None => {
                let mut settings = s.store.settings().clone();
                let Some(r) = settings.resubmit.as_mut() else { return };
                r.order = Some(now);
                if s.store.write_settings(settings).is_err() {
                    return;
                }
            }
        }
        let mut commands = Vec::with_capacity(rp.commands.len());
        for c in &rp.commands {
            match taskdeck_core::command::parse_command(c) {
                Ok(c) => commands.push(c),
                Err(_) => continue,
            }
        }
        let minter = match s.minter {
            Some(m) if m.device_no == device_no => m,
            _ => taskdeck_core::ids::IdMinter::new(device_no),
        };
        let origin_state = CoreMachine::origin_state(&minter);
        let from = rp.from_device_no;
        // The rebind the engine makes, made here too, for the minter after it.
        let after = CoreMachine::new().rebind(&commands, from, device_no, s.engine.view(), &origin_state);
        if let Ok((_, origin_after)) = &after
            && let Some(m) = CoreMachine::minter(origin_after)
        {
            s.minter = Some(m);
        }
        if let Some(rp) = self.repair.as_mut() {
            rp.sent = true;
            rp.order = Some(now);
        }
        let ticket = self.ticket();
        self.repair_ticket = Some(ticket);
        self.coalesce = true;
        self.feed(Event::Resubmit { ticket, commands, from_device_no: from, origin_state });
        self.coalesce = false;
        crate::crash_point("resubmit_sent");
    }

    /// `ResubmitReport` (§18.4): `unsent.tdk` of the old identity removed.
    pub(crate) fn resubmit_report(&mut self, ticket: u64) {
        if self.repair_ticket != Some(ticket) {
            return;
        }
        self.repair_ticket = None;
        self.resubmit_done();
    }

    /// The resubmit is in the outbox (§18.4): `unsent.tdk` of the old
    /// identity removed, then this identity's copy, then `resubmit`.
    pub(crate) fn resubmit_done(&mut self) {
        if let Some(rp) = self.repair.take() {
            let p = rp.old_dir.join(crate::store::UNSENT_TDK);
            if self.files.exists(&p) {
                let _ = self.files.remove(&p);
                let _ = self.files.sync_dir(&rp.old_dir);
            }
        }
        if let Some(s) = self.synced.as_mut()
            && s.store.remove_unsent().is_ok()
            && s.store.settings().resubmit.is_some()
        {
            let mut settings = s.store.settings().clone();
            settings.resubmit = None;
            let _ = s.store.write_settings(settings);
        }
        self.dirty.status = true;
    }

    /// At the start of synced mode (§18.4): a resubmit `device.tdk` names
    /// and this directory's `unsent.tdk` holds is resumed; a `resubmit`
    /// whose `unsent.tdk` is gone was done.
    pub(crate) fn resume_resubmit(&mut self) {
        let Some(s) = self.synced.as_mut() else { return };
        let Some(m) = s.store.settings().resubmit.clone() else { return };
        let Some(u) = s.store.unsent().cloned() else {
            let mut settings = s.store.settings().clone();
            settings.resubmit = None;
            let _ = s.store.write_settings(settings);
            return;
        };
        let old_dir = s.store.dir().parent().map_or_else(|| s.store.dir().to_path_buf(), |p| p.join(&m.from));
        self.repair = Some(RePair {
            commands: u.commands,
            from_device_no: u.from_device_no,
            origin_state: u.origin_state,
            old_dir,
            sent: false,
            order: m.order,
        });
        self.repair_ticket = None;
    }
}

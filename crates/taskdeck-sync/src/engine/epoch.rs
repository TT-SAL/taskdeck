//! A revoked device and its reinstatement (§24.4).
//!
//! Rules: `StopKind::Revoked { by_log }` is the revoked state. `by_log = false`
//! is the relay's claim alone: it deletes nothing and clears itself when the
//! relay answers again or the log says otherwise.

use super::Engine;
use crate::{AlarmKind, DeviceStatus, Evidence, PersistOp, Sealer, StateMachine, StopKind};

#[derive(Default)]
pub(crate) struct Epochs {
    /// The classification reached the relay's head since the missed roots arrived.
    pub recheck: bool,
}

impl<SM: StateMachine, S: Sealer> Engine<SM, S> {
    /// §24.4 cases 1 and 2 (ENG-EPOCH-002).
    pub(crate) fn set_revoked(&mut self, by_log: bool) {
        if self.has_stop(|k| matches!(k, StopKind::Revoked { by_log: true })) {
            return;
        }
        if by_log {
            self.end_stops(|s| matches!(s.kind, StopKind::Revoked { .. }));
        }
        self.add_stop(StopKind::Revoked { by_log }, None);
    }

    /// §11.9, §24.4 case 2: `403 relay/revoked`. The relay's claim alone; while it holds, this
    /// device reads nothing, so an own entry a relay acknowledged that the log does not hold yet
    /// can no longer be confirmed: the evidence `relay_behind` first, as for `401` (§11.9), so
    /// that its loss is never silent; it resolves at the next welcome whose relay holds it.
    pub(crate) fn relay_revoked(&mut self) {
        let ack = self.outbox.iter().filter(|r| r.r.seen.is_none()).filter_map(|r| r.r.ack).max_by_key(|a| a.0);
        if ack.is_some() && !self.has_unresolved(AlarmKind::RelayBehind) {
            let local_head = self.log_head();
            let relay_head = self.sess.relay_head.unwrap_or(local_head);
            self.raise_evidence(
                AlarmKind::RelayBehind,
                None,
                None,
                Some("relay/revoked"),
                Evidence::RelayBehind { relay_head, relay_last_ctr: None, local_head, ack },
            );
        }
        self.set_revoked(false);
    }

    pub(crate) fn clear_revoked(&mut self) {
        self.end_stops(|s| matches!(s.kind, StopKind::Revoked { .. }));
        self.sess.paused_root = false;
    }

    /// The relay answered a welcome: a revocation only the relay claimed is over
    /// when the log holds this device as current.
    pub(crate) fn relay_answered(&mut self) {
        if self.has_stop(|k| matches!(k, StopKind::Revoked { by_log: false }))
            && self.me().is_some_and(|d| d.status == DeviceStatus::Current)
        {
            self.clear_revoked();
        }
    }

    /// The classification reached the relay's head: a device its membership
    /// still records as revoked is revoked again, by the log (§24.4).
    pub(crate) fn revoked_recheck(&mut self) {
        if self.me().is_some_and(|d| d.status == DeviceStatus::Revoked) && !self.revoked() {
            self.set_revoked(true);
        }
    }

    /// `MissedRoots` (ruling S24, ENG-EPOCH-005, ENG-EPOCH-006). The wraps come from the
    /// relay's row, outside the log, and are held while this device is revoked by either
    /// source: a reinstated device receives them at the login that follows its reinstatement,
    /// before it has classified the revoking rotation, so its revoked state is then the relay's
    /// alone (§24.4). Nothing the relay hands over here can halt the device (ENG-HALT-001): a
    /// first epoch below 2 or below `M_K`'s epoch (one the device holds, or one before it
    /// joined), or a wrap that does not open, is the relay's fault: `relay_protocol`, and the
    /// wraps are not kept.
    pub(crate) fn on_missed_roots(&mut self, first_epoch: u32, wraps: Vec<[u8; 96]>) {
        if wraps.is_empty() || wraps.len() > 256 || first_epoch == 0 {
            self.protocol("missed_roots");
            return;
        }
        if !self.revoked() {
            return; // the relay returns the wraps until the next revoke
        }
        // The first wrap is of the epoch the revoking entry's rotation set up (`seal.md` §16.2):
        // at least 2; `M_K`'s epoch once that rotation is classified, above it before.
        if first_epoch < 2 || first_epoch < self.vk.epoch {
            self.wraps_refused(first_epoch);
            return;
        }
        let Some(m) = self.mk.as_ref() else { return };
        match self.sealer.take_missed_wraps(m, first_epoch, &wraps) {
            Ok(true) => {
                // D4: the identity first; then classification goes on from the paused seq.
                let id = self.sealer.export_identity();
                self.send.identity_pid = self.persist(vec![PersistOp::WriteIdentity(id)]);
                self.clear_revoked();
                self.epochs.recheck = true;
            }
            Ok(false) => {}
            Err(e) if e.code == "seal/commitment" => self.wraps_refused(first_epoch),
            Err(_) => self.fault("engine/local_fault"),
        }
    }

    /// A relay's wraps that this device will not use (ENG-EPOCH-006): `relay_protocol`.
    fn wraps_refused(&mut self, first_epoch: u32) {
        self.alarm(
            AlarmKind::RelayProtocol,
            None,
            None,
            Some("seal/commitment"),
            Evidence::Request { request: format!("login wraps from epoch {first_epoch}") },
        );
    }
}

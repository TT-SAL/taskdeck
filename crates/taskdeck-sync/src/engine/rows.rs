//! The relay's device rows against the board's devices (§29.4).
//!
//! The relay cannot read an entry, so it cannot tell whether one names the key
//! a member registers with it (relay.md §12.2). A member could register a
//! second key of its own that no entry names: no screen showed it, and once
//! the member was revoked it still read the log, revoked devices and fenced
//! the board at the relay. An honest device therefore asks the relay which
//! rows it takes, holds them against `M_K`, and revokes the ones the board
//! does not have.

use super::{Engine, Want, lim};
use crate::{
    AdminOk, AdminRequest, AlarmKind, Dev, DeviceStatus, Effect, Evidence, MembershipView, RelayRefusal, RelayRow, STRAY_DEVICE,
    Sealer, StateMachine,
};

/// The first look after a `Start`: a background run has ended by then.
const FIRST_MS: u64 = 60_000;
/// Between looks while rows are being removed.
const AGAIN_MS: u64 = 60_000;
/// How long a row may stay current after the log revoked its device. The
/// recovery tool makes a row current before it appends the reinstating entry
/// (device.md §15.8 steps 8 and 9), and a restore brings an entry back before
/// its repair (§21.3).
const LINGER_MS: u64 = 600_000;
/// Rows removed in a day at most: an honest relay keeps 256 rows for a board's
/// life (relay.md §12.3), so one that shows more makes them up.
const REMOVED_MAX: u32 = 256;
/// Alarms about them in a day at most: the relay fills no log of alarms.
const ALARMS_MAX: u32 = 16;

#[derive(Default)]
pub(crate) struct Rows {
    /// When the rows are asked for next (`mono_ms`); `None` before the first chance.
    pub due: Option<u64>,
    pub busy: bool,
    /// Rows to revoke, one request at a time.
    pub strays: Vec<Dev>,
    /// Rows of devices the log revoked, and since when they were seen current.
    pub lingering: Vec<(Dev, u64)>,
    /// Rows removed in the day that began at this `mono_ms`.
    pub removed: (u64, u32),
}

/// The rows that no device of the board stands for: `(unknown, revoked)`. A
/// row with another key than the board has for its device is unknown.
pub(crate) fn strays(rows: &[RelayRow], view: &MembershipView, own: &Dev) -> (Vec<Dev>, Vec<Dev>) {
    let (mut unknown, mut revoked) = (Vec::new(), Vec::new());
    for r in rows.iter().filter(|r| r.dev != *own) {
        match view.devices.iter().find(|d| d.dev == r.dev && d.sign_pk == r.sign_pk).map(|d| d.status) {
            Some(DeviceStatus::Current) => {}
            Some(DeviceStatus::Revoked) => revoked.push(r.dev),
            None => unknown.push(r.dev),
        }
    }
    (unknown, revoked)
}

impl<SM: StateMachine, S: Sealer> Engine<SM, S> {
    /// An entry revoked a device: the rows are looked at next (ENG-ROWS-001).
    pub(crate) fn rows_after_revocation(&mut self) {
        self.rows.due = Some(self.mono);
    }

    /// Is a request about the rows waiting to go out?
    pub(crate) fn rows_pending(&self) -> bool {
        !self.rows.busy && (!self.rows.strays.is_empty() || self.rows.due.is_some_and(|t| t <= self.mono))
    }

    /// The duty (§29.4), called while the device is eligible.
    pub(crate) fn rows_step(&mut self) {
        if self.rows.due.is_none() {
            self.rows.due = Some(self.mono.saturating_add(FIRST_MS));
        }
        if !self.rows_pending() {
            return;
        }
        if self.mono.saturating_sub(self.rows.removed.0) >= lim::DAY as u64 {
            self.rows.removed = (self.mono, 0);
        }
        self.rows.busy = true;
        let op = match self.rows.strays.pop() {
            Some(dev) => {
                // The board may have taken the device since the relay's answer.
                if self.vk.devices.iter().any(|d| d.dev == dev && d.status == DeviceStatus::Current) {
                    self.rows.busy = false;
                    return;
                }
                self.rows.removed.1 += 1;
                if self.rows.removed.1 <= ALARMS_MAX {
                    let named: String = dev.iter().map(|b| format!("{b:02x}")).collect();
                    self.alarm(
                        AlarmKind::RelayProtocol,
                        None,
                        None,
                        Some(STRAY_DEVICE),
                        Evidence::Request { request: format!("admin/revoke {named}") },
                    );
                }
                AdminRequest::Revoke { dev }
            }
            None => AdminRequest::Devices,
        };
        let req = self.want(Want::Rows);
        self.fx(Effect::Admin { req, op });
    }

    /// The answer of `Devices` or of a `Revoke` of this duty.
    pub(crate) fn rows_result(&mut self, result: Result<AdminOk, RelayRefusal>) {
        self.rows.busy = false;
        let after = |ms: u64| Some(self.mono.saturating_add(ms));
        let (rows, head) = match result {
            Ok(AdminOk { devices: Some(rows), head: Some(head), .. }) => (rows, head),
            // A `Revoke` done, or not needed any more (`relay/target`): the rows are looked at
            // again, for the one this one may have registered.
            Ok(_) => {
                self.rows.due = after(AGAIN_MS);
                return;
            }
            Err(r) if r.code == "relay/target" => {
                self.rows.due = after(AGAIN_MS);
                return;
            }
            // A relay deployed before the route (`relay/not_found`), a spent budget, or no
            // answer that parses: tomorrow. The rows of the day are no integrity evidence.
            Err(_) => {
                self.rows.strays.clear();
                self.rows.due = after(lim::DAY as u64);
                return;
            }
        };
        if head.seq > self.k || !self.eligible() {
            // The relay may know a device whose entry this one has not classified yet.
            self.rows.due = after(AGAIN_MS);
            return;
        }
        let (unknown, revoked) = strays(&rows, &self.vk, &self.own);
        let since = |d: &Dev| self.rows.lingering.iter().find(|l| l.0 == *d).map_or(self.mono, |l| l.1);
        let seen: Vec<(Dev, u64)> = revoked.iter().map(|d| (*d, since(d))).collect();
        let (over, lingering): (Vec<_>, Vec<_>) =
            seen.into_iter().partition(|(_, t)| self.mono.saturating_sub(*t) >= LINGER_MS);
        let next = lingering.iter().map(|(_, t)| t.saturating_add(LINGER_MS)).min();
        let left = REMOVED_MAX.saturating_sub(self.rows.removed.1) as usize;
        self.rows.strays = unknown.into_iter().chain(over.into_iter().map(|(d, _)| d)).take(left).collect();
        self.rows.lingering = lingering;
        self.rows.due = next.or(after(lim::DAY as u64));
    }

    /// No answer came: asked again once the session is back.
    pub(crate) fn rows_lost(&mut self) {
        self.rows.busy = false;
        self.rows.strays.clear();
        self.rows.due = Some(self.mono.saturating_add(AGAIN_MS));
    }
}

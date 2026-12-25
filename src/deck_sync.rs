//! Settings → SYNC without a window (stage `desktop`, plan §6.9 task 2):
//! every SYNC action the screens take, as functions the headless tests call
//! too (decision D2).
//!
//! Calls `device.md` §17 marks **long** (`begin_create`, `CreateFlow::finish`,
//! `pair_start`, `wait_op`) run on a worker thread of [`SyncFlows`]; each
//! sends its [`Done`] back and wakes the event loop. **Short** and **read**
//! calls run on the caller's thread. Calls marked "auth" run device
//! authentication first (DEV-FACADE-003), through the [`Verifier`] the app
//! was given, on the worker thread.
//!
//! Secrets (the create secret, the code typed on the joining device, the
//! retyped sheet) arrive here in `Zeroizing` and are dropped when the call
//! that needs them returns; none is logged or written to a file.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use taskdeck_core::apply::{Notice, RefusalRecord, SkipReason};
use taskdeck_device::{
    CreateFlow, CreateRequest, CreateSource, CreatedBoard, Device, DeviceError, Mode, NoticeRecord, NoticeView, PairSheet,
    PendingKind,
};
use zeroize::Zeroizing;

pub use taskdeck_device::PairState;

/// Wakes the event loop from a worker thread.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// The code of a refused device authentication (the desktop's own).
pub const AUTH_REFUSED: &str = "desktop/auth_refused";
/// The code when this build has no way to authenticate the user.
pub const AUTH_UNAVAILABLE: &str = "desktop/auth_unavailable";
/// The code of an operation that did not end in the time the flow waits.
pub const OP_TIMEOUT: &str = "desktop/op_timeout";

/// How long a flow waits for an operation (`wait_op`, at most 60 s a call).
const OP_WAIT: Duration = Duration::from_secs(15 * 60);

/* ─────────────────────────── device authentication ─────────────────────────── */

/// Device authentication before every call `device.md` §17 marks "auth"
/// (DEV-FACADE-003): Windows Hello, Touch ID with its password fallback.
/// Called on a worker thread; it may block until the user answers.
pub trait Verifier: Send + Sync {
    /// `Ok` once the user authenticated for `reason`; else the error to show.
    fn verify(&self, reason: &str) -> Result<(), DeviceError>;
}

/// Approves every request: the headless tests, and Linux builds with
/// `test-trust`, where the screen asks for a confirmation first.
pub struct Approve;

impl Verifier for Approve {
    fn verify(&self, _reason: &str) -> Result<(), DeviceError> {
        Ok(())
    }
}

/// No authentication is available: every request is refused. Linux release
/// builds (no key store, so no membership change happens there).
pub struct NoVerifier;

impl Verifier for NoVerifier {
    fn verify(&self, _reason: &str) -> Result<(), DeviceError> {
        Err(error(AUTH_UNAVAILABLE, "This system offers no device authentication to TaskDeck."))
    }
}

/// The verifier of this system.
pub fn platform_verifier() -> Arc<dyn Verifier> {
    #[cfg(windows)]
    {
        Arc::new(crate::platform_auth::WindowsHello)
    }
    #[cfg(target_os = "macos")]
    {
        Arc::new(crate::platform_auth::TouchId)
    }
    #[cfg(all(not(windows), not(target_os = "macos"), feature = "test-trust"))]
    {
        Arc::new(Approve)
    }
    #[cfg(all(not(windows), not(target_os = "macos"), not(feature = "test-trust")))]
    {
        Arc::new(NoVerifier)
    }
}

/// Whether the screen must ask "Are you sure?" itself before an "auth" call,
/// because the verifier does not ask the user (Linux with `test-trust`).
pub fn screen_confirms() -> bool {
    cfg!(all(not(windows), not(target_os = "macos")))
}

pub(crate) fn error(code: &'static str, message: &str) -> DeviceError {
    DeviceError { code, status: None, message: Some(message.to_string()) }
}

/* ─────────────────────────────── the flows ─────────────────────────────── */

/// What a worker thread of [`SyncFlows`] finished.
pub enum Done {
    /// `begin_create` answered: the flow holds the recovery sheet.
    CreateBegun(Result<CreateFlow, DeviceError>),
    /// `CreateFlow::finish` answered: the facade runs in synced mode.
    Created(Result<CreatedBoard, DeviceError>),
    /// "Finish creating" or "Finish the new board" (`resume_create`,
    /// `device.md` §18.1, §18.6) answered, for what waited: the facade runs
    /// in synced mode, on the board of the sheet printed before.
    CreateResumed(Unfinished, Result<CreatedBoard, DeviceError>),
    /// "Abandon" (`abandon_create`) answered, for what waited: nothing
    /// waits any more.
    CreateAbandoned(Unfinished, Result<(), DeviceError>),
    /// `pair_start` answered: the code sheet to show (capture excluded).
    PairShown(Result<PairSheet, DeviceError>),
    /// A revoke (or replace) ended: `wait_op`'s result, or why it did not start.
    Revoked { dev: [u8; 16], replace: bool, result: Result<(), DeviceError> },
    /// `forget_identity` answered.
    Forgotten(Result<(), DeviceError>),
    /// "Export legacy" (`device.md` §18.7) answered, for the folder typed.
    Exported { target: std::path::PathBuf, result: Result<(), DeviceError> },
    /// `reset_trust` answered: the flow holds the new board's recovery sheet
    /// (§18.6); it ends with [`SyncFlows::finish_create`] like a create.
    ResetBegun(Result<CreateFlow, DeviceError>),
    /// An operation of part two ended (`wait_op`'s result), or why it did
    /// not start; `UseThisCopy` is the short call after authentication.
    OpEnded { op: SyncOp, result: Result<(), DeviceError> },
    /// A backup row's call ended (`device.md` §17.11): the line to show.
    Backup { act: BackupAct, result: Result<String, DeviceError> },
    /// `begin_recovery_change` answered (`device.md` §18.5): the flow holds
    /// the new recovery sheet, shown once the current one is typed.
    ChangeBegun(Result<taskdeck_device::RecoveryChangeFlow, DeviceError>),
    /// `RecoveryChangeFlow::finish` answered: the seq of the accepted entry.
    KeyChanged(Result<u64, DeviceError>),
}

/// The backup rows' "auth" calls (`device.md` §17.11, DEV-FACADE-003).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupAct {
    Destinations,
    Pin,
    DeleteOld,
}

impl BackupAct {
    fn reason(self) -> &'static str {
        match self {
            BackupAct::Destinations => "change where backups are written",
            BackupAct::Pin => "confirm the recovery key for backups",
            BackupAct::DeleteOld => "delete old backups",
        }
    }

    /// The start of the line when it failed.
    pub fn failed_line(self) -> &'static str {
        match self {
            BackupAct::Destinations => "The backup folders were not changed",
            BackupAct::Pin => "The recovery key was not confirmed",
            BackupAct::DeleteOld => "Old backups were not deleted",
        }
    }
}

/// The operations of Settings → SYNC, part two (`device.md` §17.7, §17.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncOp {
    Adopt,
    Skip,
    UseThisCopy,
    Restore { seq: u64 },
    Purge,
    Move,
    Follow,
}

impl SyncOp {
    /// What the SYNC section says while it runs, and the reason the system's
    /// authentication prompt gives.
    pub fn doing(self) -> &'static str {
        match self {
            SyncOp::Adopt => "Adopting the other device's state…",
            SyncOp::Skip => "Skipping the entry…",
            SyncOp::UseThisCopy => "Keeping this copy…",
            SyncOp::Restore { .. } => "Restoring the board…",
            SyncOp::Purge => "Purging old history…",
            SyncOp::Move => "Moving the board…",
            SyncOp::Follow => "Following the moved board…",
        }
    }

    fn reason(self) -> &'static str {
        match self {
            SyncOp::Adopt => "adopt another device's state",
            SyncOp::Skip => "skip an entry of the board",
            SyncOp::UseThisCopy => "keep this device's copy of the board",
            SyncOp::Restore { .. } => "restore the board to an earlier point",
            SyncOp::Purge => "purge the board's old history",
            SyncOp::Move => "move the board to another relay",
            SyncOp::Follow => "follow the board to its new relay",
        }
    }

    /// The line when it ended well.
    pub fn done_line(self) -> &'static str {
        match self {
            SyncOp::Adopt => "The other device's state was adopted.",
            SyncOp::Skip => "The entry was skipped.",
            SyncOp::UseThisCopy => "This copy is kept.",
            SyncOp::Restore { .. } => "The board was restored to the point chosen.",
            SyncOp::Purge => "Old history was purged.",
            SyncOp::Move => "The board was moved.",
            SyncOp::Follow => "This device follows the board on its new relay.",
        }
    }

    /// The start of the line when it failed.
    pub fn failed_line(self) -> &'static str {
        match self {
            SyncOp::Adopt => "The state was not adopted",
            SyncOp::Skip => "The entry was not skipped",
            SyncOp::UseThisCopy => "This copy was not kept",
            SyncOp::Restore { .. } => "The board was not restored",
            SyncOp::Purge => "History was not purged",
            SyncOp::Move => "The board was not moved",
            SyncOp::Follow => "The moved board was not followed",
        }
    }
}

impl std::fmt::Debug for Done {
    /// Never prints a sheet or a code.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = |r: Result<(), &DeviceError>| r.err().map(|e| e.code);
        match self {
            Done::CreateBegun(r) => write!(f, "CreateBegun({:?})", code(r.as_ref().map(|_| ()))),
            Done::Created(r) => write!(f, "Created({:?})", code(r.as_ref().map(|_| ()))),
            Done::CreateResumed(k, r) => write!(f, "CreateResumed({k:?}, {:?})", code(r.as_ref().map(|_| ()))),
            Done::CreateAbandoned(k, r) => write!(f, "CreateAbandoned({k:?}, {:?})", code(r.as_ref().copied())),
            Done::PairShown(r) => write!(f, "PairShown({:?})", code(r.as_ref().map(|_| ()))),
            Done::Revoked { replace, result, .. } => write!(f, "Revoked(replace {replace}, {:?})", code(result.as_ref().copied())),
            Done::Forgotten(r) => write!(f, "Forgotten({:?})", code(r.as_ref().copied())),
            Done::Exported { result, .. } => write!(f, "Exported({:?})", code(result.as_ref().copied())),
            Done::ResetBegun(r) => write!(f, "ResetBegun({:?})", code(r.as_ref().map(|_| ()))),
            Done::OpEnded { op, result } => write!(f, "OpEnded({op:?}, {:?})", code(result.as_ref().copied())),
            Done::Backup { act, result } => write!(f, "Backup({act:?}, {:?})", code(result.as_ref().map(|_| ()))),
            Done::ChangeBegun(r) => write!(f, "ChangeBegun({:?})", code(r.as_ref().map(|_| ()))),
            Done::KeyChanged(r) => write!(f, "KeyChanged({:?})", r.as_ref().map_err(|e| e.code)),
        }
    }
}

/// The SYNC section's worker threads and what they sent back.
pub struct SyncFlows {
    tx: Sender<Done>,
    rx: Mutex<Receiver<Done>>,
    wake: Wake,
    verifier: Arc<dyn Verifier>,
}

impl SyncFlows {
    pub fn new(verifier: Arc<dyn Verifier>, wake: Wake) -> SyncFlows {
        let (tx, rx) = channel();
        SyncFlows { tx, rx: Mutex::new(rx), wake, verifier }
    }

    fn spawn(&self, job: impl FnOnce() -> Done + Send + 'static) {
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        let spawned = std::thread::Builder::new().name("taskdeck-sync-flow".into()).spawn(move || {
            let done = job();
            let _ = tx.send(done);
            wake();
        });
        if spawned.is_err() {
            // No thread: nothing ran. The screen hears nothing back and its
            // button can be pressed again.
            (self.wake)();
        }
    }

    /// What the workers finished since the last call (the UI thread's poll).
    pub fn take(&self) -> Vec<Done> {
        match self.rx.lock() {
            Ok(rx) => rx.try_iter().collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Waits up to `timeout` for the next result (the headless tests).
    pub fn wait(&self, timeout: Duration) -> Option<Done> {
        self.rx.lock().ok()?.recv_timeout(timeout).ok()
    }

    /// "Create a board" (`device.md` §18.1 steps 1 to 4): device
    /// authentication, then `begin_create`, from this folder's plain files
    /// when `from_this_folder` ("Create board from this folder", §18.2: the
    /// default when [`folder_holds_board`]), else with an empty board.
    /// [`Done::CreateBegun`] carries the flow; its `import_report` is what
    /// the screen shows before the sheet ([`import_summary`]).
    pub fn begin_create(
        &self,
        device: &Device,
        relay_host: &str,
        create_secret: Zeroizing<String>,
        device_name: &str,
        from_this_folder: bool,
    ) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        let request = CreateRequest {
            relay_host: relay_host.trim().to_string(),
            create_secret: Zeroizing::new(create_secret.trim().to_string()),
            source: if from_this_folder { CreateSource::ThisFolder } else { CreateSource::Empty },
            device_name: crate::deck::device_name_from(device_name),
        };
        drop(create_secret);
        self.spawn(move || {
            let begun = verifier.verify("create a board").and_then(|()| device.begin_create(request));
            Done::CreateBegun(begun)
        });
    }

    /// The sheet was retyped and checked: `finish` (§18.1 steps 7 to 10).
    pub fn finish_create(&self, flow: CreateFlow) {
        self.spawn(move || Done::Created(flow.finish()));
    }

    /// "Finish creating" or "Finish the new board" for what waits
    /// ([`unfinished`]): the create secret is taken out of its field (which
    /// is left empty, so a next try types it again), then device
    /// authentication and `resume_create` (§18.1 steps 8 to 10; for a reset,
    /// §18.6's close of the current board before step 10; the sheet printed
    /// before stays the board's). [`Done::CreateResumed`] carries the result.
    pub fn resume_create(&self, device: &Device, kind: Unfinished, field: &mut Zeroizing<String>) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        let secret = Zeroizing::new(field.trim().to_string());
        *field = Zeroizing::new(String::new());
        self.spawn(move || Done::CreateResumed(kind, verifier.verify(kind.finish_reason()).and_then(|()| device.resume_create(secret))));
    }

    /// "Abandon" for what waits: device authentication, then
    /// `abandon_create` (the pending identity, its key and `pending.tds`
    /// removed; this folder's plain files were never moved, and the current
    /// board of a reset is left as it is).
    pub fn abandon_create(&self, device: &Device, kind: Unfinished) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::CreateAbandoned(kind, verifier.verify(kind.abandon_reason()).and_then(|()| device.abandon_create())));
    }

    /// "Pair a device" (§18.3): device authentication, then `pair_start`.
    pub fn pair_start(&self, device: &Device) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::PairShown(verifier.verify("pair a new device").and_then(|()| device.pair_start())));
    }

    /// "Revoke" or "Replace" (§17.8): device authentication, `revoke(dev,
    /// replace)`, then `wait_op` until the operation ends.
    pub fn revoke(&self, device: &Device, dev: [u8; 16], replace: bool) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        let reason = if replace { "replace a device" } else { "revoke a device" };
        self.spawn(move || {
            let result = verifier
                .verify(reason)
                .and_then(|()| device.revoke(dev, replace))
                .and_then(|ticket| wait_for_op(&device, ticket));
            Done::Revoked { dev, replace, result }
        });
    }

    /// "Export legacy" (§18.7): `export_legacy` (long) on a worker thread
    /// into the folder typed, which must be absolute and new or empty.
    pub fn export_legacy(&self, device: &Device, target: &str) {
        let device = device.clone();
        let target = std::path::PathBuf::from(target.trim());
        self.spawn(move || {
            let result = device.export_legacy(&target);
            Done::Exported { target, result }
        });
    }

    /// "Add a folder" / "Remove" (§15.6, §17.11): device authentication,
    /// then `set_backup_destinations` with the whole new list.
    pub fn set_backup_destinations(&self, device: &Device, list: Vec<taskdeck_device::Destination>) {
        self.backup(device, BackupAct::Destinations, move |d| {
            d.set_backup_destinations(list).map(|()| "The backup folders were saved.".to_string())
        });
    }

    /// "Confirm" of the recovery fingerprint (§15.5, DEV-BKP-007): the text
    /// the user typed from the printed sheet, or the fingerprint shown here
    /// when the user compared it with the sheet and pressed "It matches".
    pub fn pin_recovery_fingerprint(&self, device: &Device, typed: &str) {
        let typed = typed.trim().to_string();
        self.backup(device, BackupAct::Pin, move |d| {
            d.pin_recovery_fingerprint(&typed).map(|()| "The recovery key is confirmed: backups go on.".to_string())
        });
    }

    /// "Delete old backups" after a purge (§15.6, DEV-BKP-009): long, on the
    /// worker thread.
    pub fn delete_backups_before(&self, device: &Device, before_ms: i64) {
        self.backup(device, BackupAct::DeleteOld, move |d| {
            d.delete_backups_before(before_ms).map(|n| format!("{n} old backup files were deleted."))
        });
    }

    fn backup(&self, device: &Device, act: BackupAct, call: impl FnOnce(&Device) -> Result<String, DeviceError> + Send + 'static) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::Backup { act, result: verifier.verify(act.reason()).and_then(|()| call(&device)) });
    }

    /// "Forget the old identity" (§17.2), after device authentication.
    pub fn forget_identity(&self, device: &Device, board: [u8; 16], dev: [u8; 16]) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::Forgotten(verifier.verify("forget the old identity").and_then(|()| device.forget_identity(board, dev))));
    }
}

impl SyncFlows {
    /// Runs `start` after device authentication when `auth`, then `wait_op`
    /// on its ticket; [`Done::OpEnded`] carries the result.
    fn op(&self, device: &Device, op: SyncOp, auth: bool, start: impl FnOnce(&Device) -> Result<u64, DeviceError> + Send + 'static) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || {
            let checked = if auth { verifier.verify(op.reason()) } else { Ok(()) };
            let result = checked.and_then(|()| start(&device)).and_then(|ticket| wait_for_op(&device, ticket));
            Done::OpEnded { op, result }
        });
    }

    /// "Adopt this state" (§17.7, `engine.md` §22.3): the device chosen by the
    /// key fingerprint the user read on its own screen and typed here.
    pub fn adopt(&self, device: &Device, dev: [u8; 16], typed_fp: &str) {
        let typed = typed_fp.trim().to_string();
        self.op(device, SyncOp::Adopt, true, move |d| d.adopt(dev, &typed));
    }

    /// "Skip this entry" in the halted view (§17.7).
    pub fn skip(&self, device: &Device, seq: u64) {
        self.op(device, SyncOp::Skip, true, move |d| d.skip(seq));
    }

    /// "Use this copy" in the halted view (§17.7): auth, then the short call.
    pub fn use_this_copy(&self, device: &Device) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || {
            let result = verifier.verify(SyncOp::UseThisCopy.reason()).and_then(|()| device.use_this_copy());
            Done::OpEnded { op: SyncOp::UseThisCopy, result }
        });
    }

    /// "Restore to this point" (§17.8, `engine.md` §28.1): one of
    /// `restore_targets()`.
    pub fn restore_to(&self, device: &Device, seq: u64) {
        self.op(device, SyncOp::Restore { seq }, true, move |d| d.restore_to(seq));
    }

    /// "Purge history" (§17.8, `engine.md` §28.2), after the dialog with
    /// [`RETENTION_LINE`] and [`purge_line`].
    pub fn purge(&self, device: &Device) {
        self.op(device, SyncOp::Purge, true, |d| d.purge());
    }

    /// "Move board" (§17.8, `engine.md` §28.3): the new relay's host and its
    /// create secret; the facade holds the secret for the operation and wipes
    /// it at the end, the text field's copy is dropped here.
    pub fn move_board(&self, device: &Device, host: &str, create_secret: Zeroizing<String>) {
        let host = host.trim().to_string();
        let secret = Zeroizing::new(create_secret.trim().to_string());
        drop(create_secret);
        self.op(device, SyncOp::Move, true, move |d| d.move_board(&host, secret));
    }

    /// "Follow the board" for a device that was away when it moved
    /// (§17.8): the new address and the move code typed.
    pub fn follow_address(&self, device: &Device, address: &str, code: Zeroizing<String>) {
        let address = address.trim().to_string();
        let code = Zeroizing::new(code.trim().to_string());
        self.op(device, SyncOp::Follow, false, move |d| d.follow_address(&address, &code));
    }

    /// "Reset trust" (§18.6): authentication, then `reset_trust` with the
    /// current board; [`Done::ResetBegun`] carries the flow and its sheet.
    pub fn reset_trust(&self, device: &Device, relay_host: &str, create_secret: Zeroizing<String>, device_name: &str) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        let request = CreateRequest {
            relay_host: relay_host.trim().to_string(),
            create_secret: Zeroizing::new(create_secret.trim().to_string()),
            source: CreateSource::CurrentBoard,
            device_name: crate::deck::device_name_from(device_name),
        };
        drop(create_secret);
        self.spawn(move || Done::ResetBegun(verifier.verify("reset the board's trust").and_then(|()| device.reset_trust(request))));
    }

    /// "Change the recovery key" (§18.5): device authentication (Windows
    /// Hello, Touch ID), then `begin_recovery_change`.
    pub fn begin_recovery_change(&self, device: &Device) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::ChangeBegun(verifier.verify("change the recovery key").and_then(|()| device.begin_recovery_change())));
    }

    /// Both sheets checked: `finish` (long: the append, this device's
    /// classification, `recovery_register`).
    pub fn finish_recovery_change(&self, flow: taskdeck_device::RecoveryChangeFlow) {
        self.spawn(move || Done::KeyChanged(flow.finish()));
    }
}

/// The current recovery sheet as typed (§18.5): `device/sheet_mismatch`
/// when it is not the board's current recovery key.
pub fn confirm_current_sheet(flow: &mut taskdeck_device::RecoveryChangeFlow, typed: Zeroizing<String>) -> Result<(), DeviceError> {
    flow.confirm_current_sheet(&typed)
}

/// The new recovery sheet retyped (§18.5, as §18.1 step 6).
pub fn confirm_new_sheet(flow: &mut taskdeck_device::RecoveryChangeFlow, typed: Zeroizing<String>) -> Result<(), DeviceError> {
    flow.confirm_sheet(&typed)
}

/// What the SYNC section says once the recovery key changed.
pub fn key_changed_line(seq: u64) -> String {
    format!(
        "The recovery key was changed (entry {seq}). Keep the new sheet and destroy the old one. Every other desktop that writes backups asks to confirm the new fingerprint."
    )
}

/// `wait_op` until the operation ends, or [`OP_TIMEOUT`].
fn wait_for_op(device: &Device, ticket: u64) -> Result<(), DeviceError> {
    let end = Instant::now() + OP_WAIT;
    while Instant::now() < end {
        match device.wait_op(ticket, 1_000) {
            Some(Ok(())) => return Ok(()),
            Some(Err(code)) => return Err(DeviceError { code, status: None, message: None }),
            None if device.mode() != Mode::Synced => return Err(DeviceError { code: "device/wrong_mode", status: None, message: None }),
            None => {}
        }
    }
    Err(DeviceError { code: OP_TIMEOUT, status: None, message: None })
}

/* ─────────────────────── the short calls of the screens ─────────────────────── */

/// The retyped sheet (§18.1 step 6). The typed text is dropped on return.
pub fn confirm_sheet(flow: &mut CreateFlow, typed: Zeroizing<String>) -> Result<(), DeviceError> {
    flow.confirm_sheet(&typed)
}

/// "Join a board" (§18.3): the address, the code typed (the host part may be
/// pasted), this device's name; progress shows in `status().pairing`.
pub fn join(device: &Device, address: &str, code: Zeroizing<String>, device_name: &str) -> Result<(), DeviceError> {
    let code = Zeroizing::new(code.trim().to_string());
    refuse_address_as_code(&code)?;
    device.join(address.trim(), code, &crate::deck::device_name_from(device_name))
}

/// "Pair this machine again" (§18.4), for a revoked, halted or stranded
/// identity; its unsent edits are resubmitted after the join. In key-lost
/// mode nothing of the old identity can be read (its outbox neither), and
/// `re_pair` needs it running (`device/wrong_mode`): there it is a `join`
/// as a new device (§18.3, which key-lost mode allows), as the runbook's
/// lost-device section C pairs a replacement.
pub fn re_pair(device: &Device, address: &str, code: Zeroizing<String>, device_name: &str) -> Result<(), DeviceError> {
    let code = Zeroizing::new(code.trim().to_string());
    refuse_address_as_code(&code)?;
    let name = crate::deck::device_name_from(device_name);
    if device.mode() == Mode::KeyLost {
        return device.join(address.trim(), code, &name);
    }
    device.re_pair(address.trim(), code, &name)
}

/// What the "Pair again" row says beside its form: in key-lost mode the
/// old identity cannot be read, so [`re_pair`] joins as a new device and
/// carries none of its unsent changes.
pub fn pair_again_note(mode: Mode) -> &'static str {
    if mode == Mode::KeyLost {
        "the address and code another device shows; this computer joins as a new device, and changes it had not sent are not carried"
    } else {
        "the address and code another device shows; unsent changes are sent after"
    }
}

/// The code when the text typed into Code has the address's shape.
pub const CODE_IS_ADDRESS: &str = "desktop/code_is_address";

/// The address's second half typed into Code (rehearsal r-5): `B` of
/// relay.md §5.4 is 34 base32 characters, the code 18 (seal.md §17.2), so a
/// Code of 34 letters and digits once its hyphens and spaces are dropped (a
/// `host/` before them too) gets its own words, not the code's check error.
fn refuse_address_as_code(code: &str) -> Result<(), DeviceError> {
    if code_has_address_shape(code) {
        return Err(error(CODE_IS_ADDRESS, "That is the second half of the address. The code is the shorter line, under “Code”."));
    }
    Ok(())
}

/// Whether `code` reads as relay.md §5.4's `B` (34 base32 characters).
pub fn code_has_address_shape(code: &str) -> bool {
    let tail = code.rsplit('/').next().unwrap_or(code);
    let mut n = 0usize;
    for c in tail.chars() {
        match c {
            '-' | ' ' => {}
            c if c.is_ascii_alphanumeric() => n += 1,
            _ => return false,
        }
    }
    n == 34
}

/// The six digits the other device shows, typed in.
pub fn join_sas(device: &Device, digits: Zeroizing<String>) -> Result<(), DeviceError> {
    device.join_sas(&digits)
}

/// "The new device accepted the digits".
pub fn pair_confirm(device: &Device) -> Result<(), DeviceError> {
    device.pair_confirm()
}

/// Cancel, on either device.
pub fn pair_cancel(device: &Device) -> Result<(), DeviceError> {
    device.pair_cancel()
}

/// "OK" on a banner.
pub fn ack_banner(device: &Device, id: (u64, u8)) -> Result<(), DeviceError> {
    device.ack_banner(id)
}

/// "Dismiss" on a notice or refusal record.
pub fn dismiss_notice(device: &Device, notice: &NoticeView) -> Result<(), DeviceError> {
    device.dismiss_notice(notice.seq, notice.index)
}

/// "Confirm the clock".
pub fn confirm_clock(device: &Device) -> Result<(), DeviceError> {
    device.confirm_clock()
}

/// "Rebuild" (DEV-FACADE-011).
pub fn confirm_rejoin(device: &Device) -> Result<(), DeviceError> {
    device.confirm_rejoin()
}

/// "Dismiss" on an alarm (ignored by the engine for a stopping alarm).
pub fn dismiss_alarm(device: &Device, id: u64) -> Result<(), DeviceError> {
    device.dismiss_alarm(id)
}

/// "OK" on the restored-copy warning (`engine.md` §11.3 step 3).
pub fn ack_restored_copy(device: &Device) -> Result<(), DeviceError> {
    device.ack_restored_copy()
}

/// "OK" on the continuity warning (`engine.md` §19.7 step 7).
pub fn ack_continuity(device: &Device) -> Result<(), DeviceError> {
    device.ack_continuity()
}

/// "OK" on the based-on-unchecked warning (`engine.md` §13.1).
pub fn ack_based_on_unchecked(device: &Device) -> Result<(), DeviceError> {
    device.ack_based_on_unchecked()
}

/// The move code typed on a device that saw the board's `Fence`.
pub fn enter_move_code(device: &Device, code: Zeroizing<String>) -> Result<(), DeviceError> {
    device.enter_move_code(code.trim())
}

/// Whether "Create board from this folder" is the default source of Create
/// (`device.md` §18.2): local-only mode and the folder's board holds
/// anything (items, archive rows or lines, notes or subscriptions).
pub fn folder_holds_board(device: &Device) -> bool {
    let view = device.view();
    let b = view.board();
    device.mode() == Mode::LocalOnly
        && !(b.items.is_empty()
            && b.archive.is_empty()
            && b.unreadable.is_empty()
            && b.notes.is_empty()
            && b.subscriptions.is_empty())
}

/// What waits in `sync/pending.tds` (`device.md` §18.1, §18.6): a create or
/// a Reset trust whose `create` failed after its sheet was printed, in this
/// run or an earlier one. The SYNC section shows its row in place of what
/// would print another sheet (Create and Join in local-only mode, Reset trust
/// in synced mode, Pair again in key-lost mode), and the facade refuses a
/// new one (`device/create_pending`). Which buttons it offers follows what
/// waits (`Device::pending_kind`) and the mode, since that is what the
/// facade can finish there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfinished {
    /// A create, outside synced mode. "Finish creating" and "Abandon".
    Create,
    /// A Reset trust in synced mode, beside the board it replaces, which it
    /// closes once the new board is on its relay. "Finish the new board"
    /// and "Abandon".
    Reset,
    /// A Reset trust in synced mode whose close of the current board has
    /// begun: the close runs, or the current board is closed and points to
    /// the new one. "Finish the new board" only: abandoning the new board
    /// then would leave the current board closed towards a board nobody holds.
    Closing,
    /// Key-lost mode, a Reset trust: it cannot be finished without this
    /// computer's key (a reset must close the board it replaces first).
    /// "Abandon" only.
    KeyLost,
    /// What cannot be finished in this mode: a Reset trust once the board
    /// it replaces is no longer here (local-only mode, after a key-lost
    /// Forget), or a create while this computer syncs a board. "Abandon" only.
    Stranded,
}

/// What waits, as the SYNC section of this mode offers it, or `None`.
pub fn unfinished(device: &Device) -> Option<Unfinished> {
    if !device.create_pending() {
        return None;
    }
    let mode = device.mode();
    let closing = || device.status().engine.as_ref().is_some_and(reset_closing);
    Some(match (device.pending_kind(), mode) {
        (Some(PendingKind::Reset), Mode::KeyLost) => Unfinished::KeyLost,
        (Some(PendingKind::Reset), Mode::LocalOnly) | (Some(PendingKind::Create), Mode::Synced) => Unfinished::Stranded,
        (Some(PendingKind::Create), _) => Unfinished::Create,
        // A reset, or what could not be read, as the mode offers it.
        (_, Mode::Synced) if closing() => Unfinished::Closing,
        _ => Unfinished::of_mode(mode),
    })
}

/// Whether the board a waiting Reset trust replaces is being closed or is
/// closed: its `close_board` operation runs, or its accepted Fence points
/// elsewhere (`engine.md` §28.3). Edits are refused meanwhile.
pub fn reset_closing(engine: &taskdeck_sync::Status) -> bool {
    engine.moving.is_some() || engine.ops.iter().any(|o| o.kind == "close_board")
}

/// Whether a create waits in local-only mode: the SYNC section shows
/// "Finish creating" and "Abandon" in place of Create and Join.
pub fn create_pending(device: &Device) -> bool {
    unfinished(device) == Some(Unfinished::Create)
}

/// The code a Finish gets when the current board changed after a reset's
/// sheet was printed (`device.md` §18.6).
pub const RESET_OUTDATED: &str = "device/reset_outdated";

impl Unfinished {
    /// What a waiting create or reset is in `mode` when what it is cannot
    /// be read.
    pub fn of_mode(mode: Mode) -> Unfinished {
        match mode {
            Mode::LocalOnly => Unfinished::Create,
            Mode::Synced => Unfinished::Reset,
            Mode::KeyLost => Unfinished::KeyLost,
        }
    }

    /// Whether it is a Reset trust beside the board it replaces (its words
    /// speak of the new board and the current one).
    pub fn is_reset(self) -> bool {
        matches!(self, Unfinished::Reset | Unfinished::Closing)
    }

    /// The row's title.
    pub fn title(self) -> &'static str {
        if self.is_reset() { "Unfinished reset" } else { "Unfinished board" }
    }

    /// What happened, under the title.
    pub fn line(self) -> &'static str {
        match self {
            Unfinished::Create => {
                "A board was started here, but the relay did not confirm it. Its recovery sheet is printed. \
                 This folder's files were not moved, and the board cannot be edited until you finish or abandon it."
            }
            Unfinished::Reset => {
                "Reset trust started a new board here, but its relay did not confirm it. Its recovery sheet is printed. \
                 The current board is not closed: this computer still syncs it."
            }
            Unfinished::Closing => {
                "Reset trust started a new board here, and the current board's close has begun: it points, or will point, \
                 to the new board. The board cannot be edited until the new board is finished here."
            }
            Unfinished::KeyLost => {
                "A new board was started here but never finished, and this computer's key is gone, so it cannot be finished here."
            }
            Unfinished::Stranded => {
                "A board was started here earlier but never finished, and it cannot be finished in this mode: a Reset trust \
                 only while this computer syncs the board it replaces, a create only while it syncs none."
            }
        }
    }

    /// The Finish button's words, or `None` when this mode cannot finish it.
    pub fn finish_button(self) -> Option<&'static str> {
        match self {
            Unfinished::Create => Some("Finish creating"),
            Unfinished::Reset | Unfinished::Closing => Some("Finish the new board"),
            Unfinished::KeyLost | Unfinished::Stranded => None,
        }
    }

    /// Whether the row offers "Abandon".
    pub fn abandon_offered(self) -> bool {
        self != Unfinished::Closing
    }

    /// What Finish does, beside its button.
    pub fn finish_note(self) -> &'static str {
        match self {
            Unfinished::Create | Unfinished::KeyLost | Unfinished::Stranded => {
                "type the create secret again: the board is sent to the relay, and the sheet you printed is its sheet"
            }
            Unfinished::Reset => {
                "type the new relay's create secret again: the new board is sent to it, as the current board was when the sheet \
                 was printed; the current board is then closed and every other device pairs again; the sheet you printed is the \
                 new board's"
            }
            Unfinished::Closing => {
                "type the new relay's create secret again: the new board is sent to it if it is not there yet, the current \
                 board's close is waited for (no second one is sent), then this computer syncs the new board; the sheet you \
                 printed is the new board's"
            }
        }
    }

    /// What Abandon does, beside its button.
    pub fn abandon_note(self) -> &'static str {
        match self {
            Unfinished::Create => {
                "the unfinished board is deleted from this computer; the sheet printed for it then belongs to no board: shred both copies"
            }
            Unfinished::Reset | Unfinished::Closing => {
                "the new board is deleted from this computer; the current board stays as it is and this computer goes on syncing it; \
                 the sheet printed for the new board then belongs to no board: shred both copies"
            }
            Unfinished::KeyLost | Unfinished::Stranded => {
                "the unfinished board is deleted from this computer; the sheet printed for it then belongs to no board: shred both \
                 copies; nothing else changes"
            }
        }
    }

    /// The question before Finish (Linux test builds, [`screen_confirms`]).
    pub fn finish_question(self) -> &'static str {
        if self.is_reset() {
            "Finish the new board on its relay with this create secret? The current board is then closed, and every other device must pair again."
        } else {
            "Finish creating the board on its relay with this create secret?"
        }
    }

    /// The question before Abandon.
    pub fn abandon_question(self) -> &'static str {
        match self {
            Unfinished::Create => {
                "Abandon the unfinished board? Its recovery sheet then belongs to no board: shred both copies. This folder's files stay as they are."
            }
            Unfinished::Reset | Unfinished::Closing => {
                "Abandon the new board? The current board stays as it is. The new board's recovery sheet then belongs to no board: shred both copies."
            }
            Unfinished::KeyLost | Unfinished::Stranded => {
                "Abandon the unfinished board? Its recovery sheet then belongs to no board: shred both copies."
            }
        }
    }

    /// The reason the system's authentication prompt gives for Finish.
    fn finish_reason(self) -> &'static str {
        if self.is_reset() { "finish the new board" } else { "finish creating the board" }
    }

    /// The reason the system's authentication prompt gives for Abandon.
    fn abandon_reason(self) -> &'static str {
        if self.is_reset() { "abandon the new board" } else { "abandon the unfinished board" }
    }

    /// The startup message (`OpenWarning::PendingCreate`): only the buttons
    /// the SYNC section shows for it.
    pub fn open_warning(self) -> &'static str {
        match self {
            Unfinished::Create => "A board created here earlier was never finished. Settings, SYNC: Finish creating it, or Abandon it.",
            Unfinished::Reset => {
                "A Reset trust started here earlier was never finished: its new board is not on its relay, and this computer \
                 still syncs the current board. Settings, SYNC: Finish the new board, or Abandon it."
            }
            Unfinished::Closing => {
                "A Reset trust started here earlier was never finished, and the current board's close has begun. \
                 Settings, SYNC: Finish the new board."
            }
            Unfinished::KeyLost => {
                "A board started here earlier was never finished, and this computer's key is gone, so it cannot be finished here. \
                 Settings, SYNC: Abandon it."
            }
            Unfinished::Stranded => {
                "A board started here earlier was never finished, and it cannot be finished in this mode. Settings, SYNC: Abandon it."
            }
        }
    }

    /// The line once Abandon ended well.
    pub fn abandoned_line(self) -> &'static str {
        match self {
            Unfinished::Create => ABANDONED_LINE,
            Unfinished::Reset | Unfinished::Closing => {
                "The new board was abandoned. Shred both copies of its recovery sheet: they belong to no board. \
                 The current board is as it was, and this computer goes on syncing it. You can reset trust again."
            }
            Unfinished::KeyLost | Unfinished::Stranded => {
                "The unfinished board was abandoned. Shred both copies of its recovery sheet: they belong to no board."
            }
        }
    }
}

/// The section's line once "Finish creating" or "Finish the new board"
/// answered ([`Done::CreateResumed`]).
pub fn resumed_line(kind: Unfinished, result: &Result<CreatedBoard, DeviceError>) -> String {
    match (kind, result) {
        (k, Ok(created)) if k.is_reset() => {
            format!("Trust was reset: the new board is at {}. Pair the other devices with it again.", created.address)
        }
        (_, Ok(created)) => format!("The board was created at {}. This computer now syncs it.", created.address),
        // §18.6: once the close has begun the device no longer checks the
        // board, so this answer means the row's state moved under it; there
        // is no Abandon to send the user to.
        (Unfinished::Closing, Err(e)) if e.code == RESET_OUTDATED => format!(
            "Not finished: the current board changed, and its close has begun, so the new board cannot be abandoned now. \
             Do not edit the board. Stop and ask before anything else ({RESET_OUTDATED})."
        ),
        (_, Err(e)) if e.code == RESET_OUTDATED => format!(
            "Not finished: the current board changed after the new board's sheet was printed, so the new board would miss \
             that change. Abandon the new board, then Reset trust again: a new sheet is printed ({RESET_OUTDATED})."
        ),
        (_, Err(e)) if e.code == "device/wrong_mode" => "Not finished: this unfinished board can be finished only in the mode it \
             was started in (a Reset trust only while this computer syncs the board it replaces). Abandon it \
             (device/wrong_mode)."
            .to_string(),
        (k, Err(e)) if k.is_reset() => error_line("Trust was not reset", e),
        (_, Err(e)) => error_line("The board was not created", e),
    }
}

/// The section's line when "Create the new board" of a Reset trust
/// (`CreateFlow::finish`) failed; `waits` when the new board then waits in
/// `pending.tds` (the failure came after step 7).
pub fn reset_failed_line(e: &DeviceError, waits: bool) -> String {
    match (e.code, waits) {
        (RESET_OUTDATED, false) => format!(
            "Trust was not reset: the current board changed after the sheet was printed, so the new board would miss that \
             change. Nothing was sent. Shred both copies of that sheet, then Reset trust again: a new sheet is printed \
             ({RESET_OUTDATED})."
        ),
        (RESET_OUTDATED, true) => resumed_line(Unfinished::Reset, &Err(e.clone())),
        _ => error_line("Trust was not reset", e),
    }
}

/// The section's line once "Abandon" answered ([`Done::CreateAbandoned`]).
pub fn abandoned_line(kind: Unfinished, result: &Result<(), DeviceError>) -> String {
    match result {
        Ok(()) => kind.abandoned_line().to_string(),
        Err(e) if kind.is_reset() => error_line("The new board was not abandoned", e),
        Err(e) => error_line("The unfinished board was not abandoned", e),
    }
}

/// The section's line when Create (`device/create_pending`: what waits is
/// offered instead) or another refusal stopped it before the sheet.
pub fn create_refused_line(e: &DeviceError) -> String {
    if e.code == "device/create_pending" { CREATE_PENDING_LINE.to_string() } else { error_line("The board was not created", e) }
}

/// The same for Reset trust.
pub fn reset_refused_line(e: &DeviceError) -> String {
    if e.code == "device/create_pending" { RESET_PENDING_LINE.to_string() } else { error_line("Trust was not reset", e) }
}

/// A follow by address to a relay that starts above this device's log (ENG-MOVE-015).
const MOVE_BEHIND_LINE: &str = "this device was away too long to check the move by itself. Pair it with the board again.";

/// A facade error as the SYNC section says it.
pub fn error_line(what: &str, e: &DeviceError) -> String {
    match &e.message {
        Some(m) => format!("{what}: {m} ({})", e.code),
        None if e.code == "engine/move_behind" => format!("{what}: {MOVE_BEHIND_LINE} ({})", e.code),
        None => format!("{what} ({}).", e.code),
    }
}

/// The line once "Abandon" ended well for a create.
pub const ABANDONED_LINE: &str = "The unfinished board was abandoned. Shred both copies of its recovery sheet: they belong to no board. \
    This folder's files were not moved. You can create a board again.";
/// The line when Create meets a create that waits (`device/create_pending`).
pub const CREATE_PENDING_LINE: &str =
    "Not started: a board created here earlier is not finished. Use Finish creating or Abandon below; no new sheet is printed.";
/// The line when Reset trust meets a reset that waits (`device/create_pending`).
pub const RESET_PENDING_LINE: &str =
    "Not started: a Reset trust begun here earlier is not finished. Use Finish the new board or Abandon above; no new sheet is printed.";

/// What the Create sheet shows of a flow's import report before the
/// recovery sheet: counts only (CORE-IMP-003), or `None` for an empty board.
pub fn import_summary(flow: &CreateFlow) -> Option<String> {
    flow.import_report().map(crate::import_check::summary)
}

/// Where a join or a "Create board from this folder" kept the local board
/// (`device.md` §18.2, §18.4; SYNC.md §9 step 6): the facade names the
/// folder (`status().set_aside`) until the user acknowledges it, and the
/// SYNC section shows its path until then.
pub fn set_aside_line(status: &taskdeck_device::DeviceStatus, data_dir: &std::path::Path) -> Option<String> {
    let folder = status.set_aside.as_ref()?;
    Some(format!(
        "This folder's own files were moved aside, untouched, into {}; an old TaskDeck can open that folder.",
        data_dir.join(folder).display()
    ))
}

/// A move waits in its stage 2 for the relay it leaves, which does not
/// answer (`engine.md` §28.3, ENG-MOVE-011): only the user can say it is
/// gone for good (notes.md b3-4).
pub fn move_waits_for_old_relay(ops: &[taskdeck_device::OpView], engine: &taskdeck_sync::Status) -> bool {
    let answers = matches!(engine.session, taskdeck_sync::SessionState::Live | taskdeck_sync::SessionState::Reconciling);
    !answers && ops.iter().any(|o| o.kind == "move" && o.stage <= 2)
}

/// "The old relay is gone" (`device.md` §17.8): the waiting move goes on.
pub fn old_relay_gone(device: &Device) -> Result<(), DeviceError> {
    device.old_relay_gone()
}

/// The user has seen where the local board was kept (`device.md` §18.2).
pub fn ack_set_aside(device: &Device) -> Result<(), DeviceError> {
    device.ack_set_aside()
}

/* ──────────────────────────── what the screens show ──────────────────────────── */

/// A device id as lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The pairing state in the words of the SYNC section.
pub fn pairing_line(state: &PairState) -> String {
    match state {
        PairState::Idle => String::new(),
        PairState::ShowingCode => "Type this address and code on the new device.".into(),
        PairState::ShowSas { digits } => format!("The new device asks for these digits: {}", spaced(digits)),
        PairState::Registering => "Adding the new device…".into(),
        PairState::AskSas => "Type the six digits the other device shows.".into(),
        PairState::Accepted => "Accepted, confirm on the other device.".into(),
        PairState::Joining => "Joining the board…".into(),
        PairState::Done => "Done.".into(),
        PairState::Aborted { code } => format!("The pairing stopped ({code})."),
    }
}

/// Whether the SYNC section offers a new pairing ("Pair a device", the Join
/// form, "Pair this machine again") for `state`: when none is live. A pairing
/// that ended stays `Done` or `Aborted` until the next `pair_start` or `join`
/// (device.md §18.3), and both accept a new attempt then, so an ended one
/// offers the same as `Idle` (rehearsal r-4). Cancel shows only when this is
/// false, so it never does nothing.
pub fn pairing_offers_new(state: &PairState) -> bool {
    matches!(state, PairState::Idle | PairState::Done | PairState::Aborted { .. })
}

/// The last pairing's line, kept as a note under what is offered next.
pub fn ended_pairing_note(state: &PairState) -> Option<String> {
    match state {
        PairState::Done => Some("The last pairing finished.".into()),
        PairState::Aborted { .. } => Some(pairing_line(state)),
        _ => None,
    }
}

fn spaced(digits: &str) -> String {
    if digits.len() == 6 { format!("{} {}", &digits[..3], &digits[3..]) } else { digits.to_string() }
}

/// "Last seen" from a device row's last beat and last entry (V2-10: a time,
/// never an alarm), relative to `now_ms`.
pub fn last_seen(last_beat_ms: i64, last_entry_ms: Option<i64>, now_ms: i64) -> String {
    let at = last_entry_ms.map_or(last_beat_ms, |e| e.max(last_beat_ms));
    if at <= 0 {
        return "never seen".into();
    }
    format!("last seen {}", ago(now_ms - at))
}

/// A time span back from now in plain words.
pub fn ago(ms: i64) -> String {
    let s = ms.max(0) / 1_000;
    match s {
        0..=59 => "just now".into(),
        60..=3_599 => format!("{} min ago", s / 60),
        3_600..=86_399 => format!("{} h ago", s / 3_600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// The name of device number `n` (`dev(n)` of `bridge.md` A-04).
fn dev_name(devices: &[taskdeck_sync::DeviceRow], n: u16) -> String {
    devices.iter().find(|d| d.device_no == n).map_or_else(|| format!("device {n}"), |d| d.name.clone())
}

/// `reason(code)` of `bridge.md` A-04, with "this device's" for "this phone's".
fn reason(code: &str) -> String {
    match code {
        "core/gone" => "it was deleted on another device".into(),
        "core/kind" => "the item changed kind on another device".into(),
        "core/cap" => "the board is full".into(),
        "core/rules" => "this device's TaskDeck is newer than the board allows".into(),
        "core/id_taken" => "a restored block clashed with another".into(),
        "engine/skipped" => "it was skipped by a repair".into(),
        "engine/reseal_limit" => "it could not be re-sent after a key change".into(),
        other => format!("it was refused ({other})"),
    }
}

/// `describe({op, id: target})` of the phone page's script.
fn describe(op: Option<&str>, target: Option<u64>, name: &dyn Fn(u64) -> Option<String>) -> String {
    let who = match target {
        Some(id) => name(id).map_or_else(|| format!("#{id}"), |n| format!("“{n}”")),
        None => "it".into(),
    };
    match op.unwrap_or("") {
        "create" | "quick_add" | "add" => "add an item".into(),
        "rename" => format!("rename {who}"),
        "complete" => format!("finish {who}"),
        "delete" => format!("delete {who}"),
        "move_block" => format!("move a block of {who}"),
        "add_block" => format!("book a block for {who}"),
        "remove_block" => format!("remove a block of {who}"),
        "unplan" => format!("unplan {who}"),
        "set_estimate" => format!("change the length of {who}"),
        "set_deadline" => format!("change the due date of {who}"),
        "set_severity" => format!("change the severity of {who}"),
        "set_horizon" => format!("change the horizon of {who}"),
        "set_repeat" => format!("change the weekdays of {who}"),
        "reflow" => "reflow a day".into(),
        "set_notes" => "save the notes".into(),
        "restore" => format!("put back {who}"),
        "" => "a change".into(),
        other => other.to_string(),
    }
}

/// The line of a notice or refusal record (DEV-FACADE-010: `bridge.md`
/// A-04, with "This device's" for "This phone's"). `name` gives an item's
/// name on the board; `devices` are `status().engine.devices`.
pub fn notice_line(record: &NoticeRecord, devices: &[taskdeck_sync::DeviceRow], name: &dyn Fn(u64) -> Option<String>) -> String {
    let me = devices.iter().find(|d| d.is_self).map(|d| d.device_no);
    let item = |id: u64| name(id).map_or_else(|| format!("#{id}"), |n| format!("“{n}”"));
    match record {
        NoticeRecord::Refusal(RefusalRecord { op, code, .. }) if op.as_deref() == Some("set_notes") && code == "core/notes_stale" => {
            "Your notes were changed on another device first — open Notes to merge".into()
        }
        NoticeRecord::Refusal(RefusalRecord { op, target, code, .. }) => {
            format!("A change made here could not be applied: {} — {}", describe(op.as_deref(), *target, name), reason(code))
        }
        NoticeRecord::Notice(Notice::Overwrite { author, other, item: id, .. }) if Some(*author) == me => {
            format!("This device's change to {} replaced a change made on {}", item(*id), dev_name(devices, *other))
        }
        NoticeRecord::Notice(Notice::Overwrite { author, other, item: id, .. }) if Some(*other) == me => {
            format!("Your change to {} was replaced by one from {}", item(*id), dev_name(devices, *author))
        }
        NoticeRecord::Notice(Notice::Skipped { item: id, reason: SkipReason::Changed, other: Some((other, _)), .. }) => {
            format!("Reflow left a block of {} alone: it was changed on {}", item(*id), dev_name(devices, *other))
        }
        NoticeRecord::Notice(Notice::Skipped { item: id, reason: SkipReason::Gone, .. }) => {
            format!("Reflow left a block of {} alone: it was gone", item(*id))
        }
        NoticeRecord::Notice(Notice::Overwrite { author, item: id, .. }) | NoticeRecord::Notice(Notice::Skipped { author, item: id, .. }) => {
            format!("A change to {} crossed one from {}", item(*id), dev_name(devices, *author))
        }
    }
}

/// The notices not yet dismissed.
pub fn open_notices(notices: &[NoticeView]) -> impl Iterator<Item = &NoticeView> {
    notices.iter().filter(|n| !n.dismissed)
}

/// The text of a membership banner (`status().engine.banners`); a device
/// added reads as SYNC.md §5.3 step 6.
pub fn banner_line(banner: &taskdeck_sync::Banner) -> String {
    use taskdeck_sync::{BannerDetail, BannerKind};
    let subject = banner.subject_name.as_deref().unwrap_or("a device");
    let fp = banner.subject_fp.as_deref().unwrap_or("?");
    let by = &banner.author_name;
    match (banner.kind, &banner.detail) {
        (BannerKind::DeviceAdded, _) => format!("New device '{subject}', key {fp}, added by '{by}'. Not you? Revoke"),
        (BannerKind::DeviceRevoked, _) => format!("Device '{subject}' (key {fp}) was revoked by '{by}'."),
        (BannerKind::DeviceReinstated, _) => format!("Device '{subject}' (key {fp}) was reinstated by '{by}'."),
        (BannerKind::KeysRotated, _) => format!("The board's keys were rotated by '{by}'."),
        (BannerKind::HistoryPurged, _) => format!("Old history was purged by '{by}'."),
        (BannerKind::RecoveryChanged, BannerDetail::Recovery { key_fp }) => {
            format!("The recovery key was changed by '{by}' (new key {key_fp}).")
        }
        (BannerKind::RecoveryChanged, _) => format!("The recovery key was changed by '{by}'."),
        (BannerKind::Moved, BannerDetail::Moved { host, .. }) => format!("The board was moved to {host} by '{by}'."),
        (BannerKind::Moved, _) => format!("The board was moved by '{by}'."),
        (BannerKind::Reset, _) => format!("The board was reset to an earlier point by '{by}'."),
        (BannerKind::Skipped, _) => format!("A change was skipped by a repair on '{by}'."),
        (BannerKind::RulesUpgraded, BannerDetail::Rules { version }) => format!("The board's rules were upgraded to version {version}."),
        (BannerKind::RulesUpgraded, _) => "The board's rules were upgraded.".into(),
        (BannerKind::RulesVote, _) => format!("'{by}' voted to override the rules upgrade."),
    }
}

/// The sync line: session state, last synced, unreachable since, queued and
/// doomed counts, the head.
pub fn sync_line(status: &taskdeck_sync::Status, now_ms: i64) -> String {
    use taskdeck_sync::SessionState;
    let mut parts = vec![match status.session {
        SessionState::Offline => "offline".to_string(),
        SessionState::Connecting => "connecting".to_string(),
        SessionState::Reconciling => "catching up".to_string(),
        SessionState::Live => "in sync".to_string(),
        SessionState::Rejoining => "rejoining".to_string(),
    }];
    if let Some(at) = status.last_synced_ms {
        parts.push(format!("last synced {}", ago(now_ms - at)));
    }
    if let Some(at) = status.unreachable_since_ms {
        parts.push(format!("relay unreachable since {}", ago(now_ms - at)));
    }
    if status.queued > 0 {
        parts.push(format!("{} change{} waiting", status.queued, if status.queued == 1 { "" } else { "s" }));
    }
    if status.doomed > 0 {
        parts.push(format!("{} will be refused", status.doomed));
    }
    parts.push(format!("head {}", status.head.seq));
    parts.join(" · ")
}

/// The stop of kind `Rejoin` (DEV-FACADE-011).
pub fn rejoin_pending(status: &taskdeck_sync::Status) -> bool {
    status.stops.iter().any(|s| matches!(s.kind, taskdeck_sync::StopKind::Rejoin))
}

/// The line DEV-FACADE-011 gives beside "Rebuild".
pub const REJOIN_LINE: &str = "This device was away longer than the relay keeps its history. Rebuild it from the newest checked snapshot? Changes not yet sent stay queued and are sent after the rebuild.";

/// Whether this device has stopped for good as a member (revoked, or a stop
/// whose action is pairing again or replacing the device).
pub fn stopped_for_good(status: &taskdeck_sync::Status) -> bool {
    use taskdeck_sync::{StopAction, StopKind};
    status.stops.iter().any(|s| {
        matches!(s.kind, StopKind::Revoked { .. } | StopKind::Closed | StopKind::Stranded)
            || matches!(s.action, StopAction::RePair | StopAction::ReplaceDevice)
    })
}

/// What blocks each newer rules version, by device name (ENG-RULES-001).
pub fn rules_blockers(status: &taskdeck_sync::Status) -> Vec<String> {
    status
        .rules
        .versions
        .iter()
        .filter(|v| !v.blockers.is_empty())
        .map(|v| {
            let names: Vec<&str> = v.blockers.iter().map(|b| b.name.as_str()).collect();
            format!("Rules version {} waits for: {}", v.version, names.join(", "))
        })
        .collect()
}

/// The clock prompt's line while the clock guard warns or blocks.
pub fn clock_line(status: &taskdeck_sync::Status) -> Option<String> {
    let c = &status.clock;
    if !(c.warning || c.blocked) {
        return None;
    }
    let skew = c.skew_ms.map(|s| format!(" (off by about {} min)", s.abs() / 60_000)).unwrap_or_default();
    Some(if c.blocked {
        format!("This computer's clock disagrees with the relay's{skew}; changes wait until it is confirmed.")
    } else {
        format!("This computer's clock looks wrong{skew}.")
    })
}

/* ─────────────────────────────── part two ─────────────────────────────── */

/// SYNC.md §4.7 (V2-13, V3-7): where deleted text lingers, for the purge
/// dialog and the archive's Forget dialog.
pub const RETENTION_LINE: &str = "Deleted text lingers in the relay log (365 days, plus 30 days of point-in-time recovery), snapshots, device logs and bases (400 days) and backups. Purge history removes it from all of them.";

/// A time of the log as local time, at the edge (`device.md` §9.3).
pub fn local_time(ms: i64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_millis_opt(ms).single() {
        Some(t) => t.format("%Y-%m-%d %H:%M").to_string(),
        None => format!("{ms} ms"),
    }
}

/// The restore targets as the list shows them, newest first: `(seq, line)`.
pub fn restore_list(targets: &[(u64, i64)]) -> Vec<(u64, String)> {
    let mut list: Vec<(u64, String)> = targets.iter().map(|(seq, ms)| (*seq, format!("{} (entry {seq})", local_time(*ms)))).collect();
    list.reverse();
    list
}

/// The purge dialog's line: what the purge reaches (ENG-PURGE-004).
pub fn purge_line(preview: &taskdeck_device::PurgePreview) -> String {
    format!(
        "History up to {} (entry {}) is deleted on the relay, on every device and in their logs, and the board's keys are rotated.",
        local_time(preview.reach_ms),
        preview.reach_seq
    )
}

fn short_hex(bytes: &[u8]) -> String {
    hex(&bytes[..bytes.len().min(4)])
}

/// A device's name by its id, or its id's first bytes.
pub fn name_of(devices: &[taskdeck_sync::DeviceRow], dev: &[u8; 16]) -> String {
    devices.iter().find(|d| &d.dev == dev).map_or_else(|| format!("device {}", short_hex(dev)), |d| d.name.clone())
}

/// The halted view's line: frozen since, the entry's author (`device.md` §17.7).
pub fn halt_line(halt: &taskdeck_sync::HaltView) -> String {
    use taskdeck_sync::HaltKind;
    let why = match &halt.kind {
        HaltKind::Crash { .. } => "this device's TaskDeck could not apply it".to_string(),
        HaltKind::Rules { version } => format!("it needs rules version {version}, newer than this device's TaskDeck"),
        HaltKind::Commitment => "it does not match the state it commits to".to_string(),
    };
    format!(
        "The board is frozen since {} at entry {}, written by '{}' (key {}): {why} ({}).",
        local_time(halt.since_ms),
        halt.seq,
        halt.author_name,
        halt.author_fp,
        halt.code
    )
}

/// What a stop offers, as a button or a line.
pub fn stop_action_line(action: taskdeck_sync::StopAction) -> &'static str {
    use taskdeck_sync::StopAction;
    match action {
        StopAction::RestoreTail => "This device repairs the relay from its own log.",
        StopAction::ReHome => "Move the board to another relay.",
        StopAction::Adopt => "Adopt the state of a device you trust, by its key fingerprint.",
        StopAction::RePair => "Pair this machine again.",
        StopAction::ReplaceDevice => "Replace this device.",
        StopAction::UseThisCopy => "Use this copy, or skip the entry.",
        StopAction::Restart => "Restart TaskDeck.",
        StopAction::ConfirmRejoin => "Rebuild this device from the newest checked snapshot.",
        StopAction::Wait => "Wait; it clears by itself.",
    }
}

/// What stopped, in a few words.
fn stopped(kind: &taskdeck_sync::StopKind) -> String {
    use taskdeck_sync::StopKind;
    match kind {
        StopKind::Evidence => "Sync stopped on evidence against the relay".to_string(),
        StopKind::Divergence => "This device's state differs from the other devices'".to_string(),
        StopKind::ForeignSigner => "The relay holds an entry signed by a key that is not on the board".to_string(),
        StopKind::IdentityClone => "Another copy of this device is writing to the board".to_string(),
        StopKind::Revoked { .. } => "This device was revoked".to_string(),
        StopKind::LocalFault { code } => format!("This device met a fault of its own ({code})"),
        StopKind::Stranded => "This device can no longer reach the board".to_string(),
        StopKind::Rebootstrap { after } => format!("This device must rebuild after entry {after}"),
        StopKind::Closed => "The board was closed".to_string(),
        StopKind::Rejoin => "This device was away too long".to_string(),
    }
}

/// A stop's line: what stopped and since when.
pub fn stop_line(stop: &taskdeck_sync::StopView) -> String {
    format!("{}, since {}. {}", stopped(&stop.kind), local_time(stop.since_ms), stop_action_line(stop.action))
}

/// What the sync waits for the user to do, if anything: in a few words, for a
/// screen that has one line for it, and the whole of it. What clears by itself
/// needs nobody. A frozen board has a line of its own over any screen.
pub fn needs_you(status: &taskdeck_sync::Status) -> Option<(String, String)> {
    use taskdeck_sync::StopAction;
    let by_itself = |stop: &taskdeck_sync::StopView| matches!(stop.action, StopAction::Wait | StopAction::RestoreTail);
    if let Some(stop) = status.stops.iter().find(|stop| !by_itself(stop)) {
        return Some((stopped(&stop.kind), stop_line(stop)));
    }
    if let Some(line) = clock_line(status) {
        return Some(("This computer's clock does not agree with the relay's".into(), line));
    }
    let cleared = |id: u64| status.stops.iter().any(|stop| stop.alarm == Some(id));
    let alarm = status.alarms.iter().find(|alarm| !alarm.resolved && !cleared(alarm.id))?;
    Some((alarmed(alarm).into(), alarm_line(alarm, &status.devices)))
}

/// Whether an alarm is about a device that is not on the board. That is not the
/// relay's doing: a device of the board gave it the key (`engine.md` §29.4).
fn is_stray(alarm: &taskdeck_sync::AlarmRecord) -> bool {
    alarm.kind == taskdeck_sync::AlarmKind::RelayProtocol && alarm.code.as_deref() == Some(taskdeck_sync::STRAY_DEVICE)
}

/// What an alarm is about, in a few words.
fn alarmed(alarm: &taskdeck_sync::AlarmRecord) -> &'static str {
    use taskdeck_sync::AlarmKind;
    if is_stray(alarm) {
        return "A device that is not on this board could still reach the relay";
    }
    match alarm.kind {
        AlarmKind::RelayBehind => "The relay is behind what this device saw",
        AlarmKind::Fork => "The relay showed two different histories",
        AlarmKind::Counter => "A device's counter went backwards",
        AlarmKind::Unechoed => "The relay changed an entry it had confirmed",
        AlarmKind::Withheld => "The relay withheld entries",
        AlarmKind::ForeignSigner => "An entry is signed by a key that is not on the board",
        AlarmKind::IdentityClone => "Two copies of one device are writing",
        AlarmKind::StateMismatch => "Devices disagree on the board's state",
        AlarmKind::SnapshotMismatch => "A snapshot does not match the log",
        AlarmKind::ResetMismatch => "A restore does not match the log",
        AlarmKind::SkippedFrame => "An entry could not be read and was skipped",
        AlarmKind::RefusedFrame => "An entry was refused",
        AlarmKind::RelayProtocol => "The relay broke the protocol",
        AlarmKind::BlobFailure => "A snapshot or picture could not be read",
        AlarmKind::RestoredCopy => "This device runs from a restored copy",
    }
}

/// An alarm's line with its evidence (`engine.md` §21.1).
pub fn alarm_line(alarm: &taskdeck_sync::AlarmRecord, devices: &[taskdeck_sync::DeviceRow]) -> String {
    let mut line = format!("{} ({}).", alarmed(alarm), local_time(alarm.raised_ms));
    if is_stray(alarm) {
        return format!(
            "{line} Its access was removed. \
             Only a device on the board could have let it in: if one was lost or revoked lately, that was it; if not, \
             check every device in the list. {}",
            evidence_line(&alarm.evidence, devices)
        );
    }
    if let Some(seq) = alarm.seq {
        line.push_str(&format!(" Entry {seq}."));
    }
    if let Some(author) = &alarm.author {
        line.push_str(&format!(" Written by '{}'.", name_of(devices, author)));
    }
    if let Some(code) = &alarm.code {
        line.push_str(&format!(" Code {code}."));
    }
    let evidence = evidence_line(&alarm.evidence, devices);
    if !evidence.is_empty() {
        line.push(' ');
        line.push_str(&evidence);
    }
    line
}

/// The evidence of an alarm in a line (`engine.md` §21.1).
pub fn evidence_line(evidence: &taskdeck_sync::Evidence, devices: &[taskdeck_sync::DeviceRow]) -> String {
    use taskdeck_sync::Evidence;
    match evidence {
        Evidence::RelayBehind { relay_head, local_head, .. } => {
            format!("Relay head {}, this device's {}.", relay_head.seq, local_head.seq)
        }
        Evidence::Fork { local_chain, relay_chain, source } => {
            format!("Chain here {}, at the relay {} (seen in {source:?}).", short_hex(local_chain), short_hex(relay_chain))
        }
        Evidence::Counter { ctr, expected } => format!("Counter {ctr}, expected {expected}."),
        Evidence::Unechoed { ack_chain, log_chain, .. } => {
            format!("Confirmed chain {}, chain in the log {}.", short_hex(ack_chain), short_hex(log_chain))
        }
        Evidence::Withheld { missing_from, missing_to, relay_head, .. } => {
            format!("Entries {missing_from} to {missing_to} missing; relay head {relay_head}.")
        }
        Evidence::ForeignSigner { ctr } => format!("Counter {ctr}."),
        Evidence::IdentityClone { ctrs, .. } => format!("Counters seen twice: {ctrs:?}."),
        Evidence::Mismatch { groups } => groups
            .iter()
            .map(|(hash, devs)| {
                let names: Vec<String> = devs.iter().map(|d| name_of(devices, d)).collect();
                format!("State {}: {}.", short_hex(hash), names.join(", "))
            })
            .collect::<Vec<_>>()
            .join(" "),
        Evidence::Frame { frame_hash: Some(h) } => format!("Entry hash {}.", short_hex(h)),
        Evidence::Frame { frame_hash: None } => String::new(),
        Evidence::Request { request } => format!("Request {request}."),
        Evidence::Blob { blob } => format!("Blob {}.", short_hex(blob)),
        Evidence::RestoredCopy { entries } => format!("{entries} entries were not on the relay."),
    }
}

/// The devices one may adopt the state of: every current device but this one
/// (`engine.md` §22.3; the fingerprint typed is checked by the engine).
pub fn adopt_candidates(status: &taskdeck_sync::Status) -> Vec<&taskdeck_sync::DeviceRow> {
    status.devices.iter().filter(|d| !d.is_self && d.status == taskdeck_sync::DeviceStatus::Current).collect()
}

/// Whether a stop offers adoption.
pub fn offers_adopt(status: &taskdeck_sync::Status) -> bool {
    status.stops.iter().any(|s| s.action == taskdeck_sync::StopAction::Adopt)
}

/// The lines of the warnings shown until acknowledged.
pub fn warning_line(warning: &taskdeck_sync::StatusWarning) -> String {
    use taskdeck_sync::StatusWarning;
    match warning {
        StatusWarning::RestoredCopy { entries } => {
            format!("This device runs from a restored copy: {entries} of its entries were not on the relay and were sent again.")
        }
        StatusWarning::ContinuityUnchecked { from } => format!("The board's history from entry {from} could not be checked against this device's."),
        StatusWarning::BasedOnUnchecked { count } => format!("{count} changes were based on a state that was not checked."),
    }
}

/// The move code line on the device that moved the board.
pub fn move_code_line(status: &taskdeck_device::MoveStatus) -> Option<String> {
    let code = status.code.as_ref()?;
    let mut line = format!("Type this move code on the other devices: {code}");
    if status.old_relay_answered == Some(false)
        && let Some(l) = status.carried_through
    {
        line.push_str(&format!(" (the old relay did not answer: entries after {l} were not carried over)"));
    }
    Some(line)
}

/* ─────────────────────────────── backups ─────────────────────────────── */

/// "Back up now" (`device.md` §17.11): short, evaluates the schedule.
pub fn backup_now(device: &Device) -> Result<(), DeviceError> {
    device.backup_now()
}

/// Why backups are off, as the Backups row says it (`device.md` §15.1).
pub fn backup_reason_line(code: &str) -> &'static str {
    match code {
        "device/backup_not_desktop" => "Backups are written by the desktops only.",
        "device/backup_stopped" => "Backups are paused while this device is stopped or not current.",
        "device/backup_history_incomplete" => "This device lacks the board's history from the start; another desktop writes backups.",
        "device/backup_unpinned" => "Confirm the recovery key from the printed sheet to start backups here.",
        "device/backup_no_destination" => "Add a folder to write backups to.",
        "device/backup_no_token" => "Backups start once this device has been online.",
        _ => "Backups are off.",
    }
}

/// The overall line of the Backups row.
pub fn backup_line(b: &taskdeck_device::BackupStatus) -> String {
    match b.off_reason {
        Some(code) => backup_reason_line(code).to_string(),
        None => match b.last_nightly_day {
            Some(d) => format!("On: the last nightly backup is of {}.", d.format("%Y-%m-%d")),
            None => "On: the first backup is written in a few minutes.".to_string(),
        },
    }
}

/// The alarms of the Backups row, shown on this desktop until resolved.
pub fn backup_alarm_lines(b: &taskdeck_device::BackupStatus) -> Vec<&'static str> {
    b.alarms
        .iter()
        .map(|a| match *a {
            "device/backup_failed" => "The latest backup to a folder failed: check that folder.",
            "device/backup_stale" => "No good nightly backup for 48 hours: check the backup folders.",
            _ => "A backup alarm is raised.",
        })
        .collect()
}

/// One destination's line: its label, kind, files and last good write.
pub fn destination_line(d: &taskdeck_device::Destination, s: Option<&taskdeck_device::DestinationStatus>, now_ms: i64) -> String {
    let kind = match d.kind {
        taskdeck_device::DestinationKind::Folder => "folder",
        taskdeck_device::DestinationKind::Offline => "removable drive",
    };
    let mut line = format!("{} ({kind}, {})", d.label, d.path.display());
    if let Some(s) = s {
        line.push_str(&format!(": {} files, {:.1} MB", s.files, s.bytes as f64 / 1_000_000.0));
        match (s.last_good_ms, s.last_error) {
            (_, Some(e)) => line.push_str(&format!("; the last attempt failed ({e})")),
            (Some(t), None) => line.push_str(&format!("; last written {}", ago(now_ms.saturating_sub(t)))),
            (None, None) => line.push_str("; nothing written yet"),
        }
    }
    line
}

/// The purge's "delete old backups" prompt (`device.md` §15.6).
pub fn purge_backups_line(before_ms: i64) -> String {
    format!(
        "History was purged. Backups written before {} still hold it: delete them from the backup folders?",
        local_time(before_ms)
    )
}

/// A new destination from what the row's fields hold: the path trimmed, the
/// label the folder's name when none is typed.
pub fn new_destination(path: &str, label: &str, removable: bool) -> Option<taskdeck_device::Destination> {
    let path = std::path::PathBuf::from(path.trim());
    if path.as_os_str().is_empty() {
        return None;
    }
    let label = match label.trim() {
        "" => path.file_name().map_or_else(|| "Backups".to_string(), |n| n.to_string_lossy().into_owned()),
        l => l.to_string(),
    };
    let label: String = label.chars().take(32).collect();
    let kind = if removable { taskdeck_device::DestinationKind::Offline } else { taskdeck_device::DestinationKind::Folder };
    Some(taskdeck_device::Destination { path, kind, label })
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskdeck_sync::{DeviceRow, DeviceStatus};

    fn row(no: u16, name: &str, me: bool) -> DeviceRow {
        DeviceRow {
            dev: [no as u8; 16],
            name: name.into(),
            key_fp: "ab12".into(),
            device_no: no,
            status: DeviceStatus::Current,
            is_self: me,
            last_beat_ms: 0,
            last_entry_ms: None,
            rules: Vec::new(),
            bootstrap_seq: 0,
        }
    }

    /// DEV-FACADE-010: the lines of A-04, with "This device's".
    #[test]
    fn notice_lines_follow_a_04_dev_facade_010() {
        let devices = [row(1, "desk", true), row(2, "laptop", false)];
        let name = |id: u64| (id == 7).then(|| "Plants".to_string());
        let mine = NoticeRecord::Notice(Notice::Overwrite { seq: 9, author: 1, other: 2, other_seq: 8, item: 7, sid: None, group: taskdeck_core::apply::Group::Item });
        assert_eq!(notice_line(&mine, &devices, &name), "This device's change to “Plants” replaced a change made on laptop");
        let theirs = NoticeRecord::Notice(Notice::Overwrite { seq: 9, author: 2, other: 1, other_seq: 8, item: 8, sid: None, group: taskdeck_core::apply::Group::Item });
        assert_eq!(notice_line(&theirs, &devices, &name), "Your change to #8 was replaced by one from laptop");
        let stale = NoticeRecord::Refusal(RefusalRecord { seq: 3, author: 1, code: "core/notes_stale".into(), op: Some("set_notes".into()), target: None, base: None, current: None });
        assert_eq!(notice_line(&stale, &devices, &name), "Your notes were changed on another device first — open Notes to merge");
        let gone = NoticeRecord::Refusal(RefusalRecord { seq: 3, author: 1, code: "core/gone".into(), op: Some("rename".into()), target: Some(7), base: None, current: None });
        assert_eq!(notice_line(&gone, &devices, &name), "A change made here could not be applied: rename “Plants” — it was deleted on another device");
        let skipped = NoticeRecord::Notice(Notice::Skipped { seq: 4, author: 3, item: 7, sid: 1, reason: SkipReason::Gone, other: None });
        assert_eq!(notice_line(&skipped, &devices, &name), "Reflow left a block of “Plants” alone: it was gone");
    }

    /// r-4: an ended pairing offers a new one, a live one only Cancel.
    #[test]
    fn an_ended_pairing_offers_a_new_one() {
        for state in [PairState::Idle, PairState::Done, PairState::Aborted { code: "pair/expired" }] {
            assert!(pairing_offers_new(&state), "{state:?}");
        }
        let live = [
            PairState::ShowingCode,
            PairState::ShowSas { digits: "123456".into() },
            PairState::Registering,
            PairState::AskSas,
            PairState::Accepted,
            PairState::Joining,
        ];
        for state in live {
            assert!(!pairing_offers_new(&state), "{state:?}");
            assert_eq!(ended_pairing_note(&state), None);
        }
        assert_eq!(ended_pairing_note(&PairState::Idle), None);
        assert_eq!(ended_pairing_note(&PairState::Aborted { code: "pair/expired" }).as_deref(), Some("The pairing stopped (pair/expired)."));
    }

    /// r-5: the address's second half typed into Code is named as such.
    #[test]
    fn the_address_typed_as_a_code_is_named() {
        let b = "ABCD-EFGH-JKMN-PQRS-TVWX-YZ01-2345-6789-AB";
        assert!(code_has_address_shape(b));
        assert!(code_has_address_shape(&b.replace('-', "")));
        assert!(code_has_address_shape(&format!("relay.example.org/{b}")));
        assert!(!code_has_address_shape("ABCD-EFGH-JKMN-PQRS-TV"), "a code's own shape");
        assert!(!code_has_address_shape(""));
        let e = refuse_address_as_code(b).expect_err("refused");
        assert_eq!(e.code, CODE_IS_ADDRESS);
        assert!(e.message.as_deref().is_some_and(|m| m.starts_with("That is the second half of the address")));
        assert!(refuse_address_as_code("ABCD-EFGH-JKMN-PQRS-TV").is_ok());
    }

    /// The Backups row's lines (`device.md` §15.1, §15.6).
    #[test]
    fn backup_lines() {
        let mut b = taskdeck_device::BackupStatus { off_reason: Some("device/backup_unpinned"), ..Default::default() };
        assert!(backup_line(&b).contains("Confirm the recovery key"));
        b.off_reason = None;
        assert!(backup_line(&b).contains("first backup"));
        b.last_nightly_day = chrono::NaiveDate::from_ymd_opt(2026, 11, 30);
        assert_eq!(backup_line(&b), "On: the last nightly backup is of 2026-11-30.");
        b.alarms = vec!["device/backup_failed", "device/backup_stale"];
        assert_eq!(backup_alarm_lines(&b).len(), 2);
        let d = new_destination("  /mnt/backup/TaskDeck ", "", true).unwrap();
        assert_eq!((d.label.as_str(), d.kind), ("TaskDeck", taskdeck_device::DestinationKind::Offline));
        assert!(new_destination("  ", "x", false).is_none());
        let st = taskdeck_device::DestinationStatus {
            path: d.path.clone(),
            last_good_ms: Some(0),
            last_attempt_ms: Some(0),
            last_error: None,
            files: 3,
            bytes: 2_500_000,
        };
        assert_eq!(destination_line(&d, Some(&st), 120_000), "TaskDeck (removable drive, /mnt/backup/TaskDeck): 3 files, 2.5 MB; last written 2 min ago");
        let failed = taskdeck_device::DestinationStatus { last_error: Some("device/backup_failed"), ..st };
        assert!(destination_line(&d, Some(&failed), 0).ends_with("the last attempt failed (device/backup_failed)"));
    }

    /// A follow that cannot succeed says what to do, not only its code (`engine.md` ENG-MOVE-015).
    #[test]
    fn a_follow_by_a_device_too_far_behind_says_to_pair_again() {
        let e = |code| DeviceError { code, status: None, message: None };
        let line = error_line("The address was not followed", &e("engine/move_behind"));
        assert!(line.contains("Pair it with the board again") && line.contains("(engine/move_behind)"), "{line}");
        assert_eq!(error_line("X", &e("engine/move_no_fence")), "X (engine/move_no_fence).");
    }

    /// A screen with one line for the sync says what waits for the user, the
    /// gravest first, and keeps quiet about what clears by itself.
    #[test]
    fn what_the_sync_needs_is_said() {
        use taskdeck_sync::{StopAction, StopKind};
        let mut status = taskdeck_sync::Status {
            session: taskdeck_sync::SessionState::Offline,
            relay_host: "relay.example".into(),
            push: true,
            last_synced_ms: None,
            unreachable_since_ms: None,
            paused_until_ms: None,
            queued: 0,
            oldest_queued_ms: None,
            doomed: 0,
            queue_large: false,
            head: taskdeck_sync::Head { seq: 1, chain: [0; 32] },
            board_seq: 1,
            fingerprint: String::new(),
            clock: taskdeck_sync::ClockStatus { skew_ms: None, warning: false, blocked: false, confirmed_until_ms: None },
            halt: None,
            stops: Vec::new(),
            alarms: Vec::new(),
            banners: Vec::new(),
            devices: Vec::new(),
            rules: taskdeck_sync::RulesStatus { active: 1, versions: Vec::new() },
            moving: None,
            ops: Vec::new(),
            notices_unread: 0,
            refusals_unread: 0,
            warnings: Vec::new(),
        };
        let words = |status: &taskdeck_sync::Status| needs_you(status).map(|(words, _)| words);
        assert_eq!(needs_you(&status), None);
        status.alarms.push(taskdeck_sync::AlarmRecord {
            id: 7,
            kind: taskdeck_sync::AlarmKind::RelayBehind,
            raised_ms: 1_800_000_000_000,
            seq: None,
            author: None,
            code: None,
            evidence: taskdeck_sync::Evidence::Request { request: "x".into() },
            resolved: false,
        });
        assert_eq!(words(&status).as_deref(), Some("The relay is behind what this device saw"));
        // This device mends that by itself.
        let stop = |kind, alarm, action| taskdeck_sync::StopView { kind, since_ms: 1_800_000_000_000, alarm, action };
        status.stops.push(stop(StopKind::Evidence, Some(7), StopAction::RestoreTail));
        assert_eq!(needs_you(&status), None);
        status.clock = taskdeck_sync::ClockStatus { skew_ms: Some(600_000), warning: true, blocked: true, confirmed_until_ms: None };
        assert_eq!(words(&status).as_deref(), Some("This computer's clock does not agree with the relay's"));
        status.stops.push(stop(StopKind::Revoked { by_log: true }, None, StopAction::RePair));
        let (words, line) = needs_you(&status).unwrap();
        assert_eq!(words, "This device was revoked");
        assert!(line.starts_with("This device was revoked, since ") && line.ends_with("Pair this machine again."), "{line}");
    }

    /// `engine.md` §29.4: the relay did what it was asked; the line says so, and what to do.
    #[test]
    fn a_stray_device_is_not_the_relays_fault() {
        let alarm = |code: &str| taskdeck_sync::AlarmRecord {
            id: 1,
            kind: taskdeck_sync::AlarmKind::RelayProtocol,
            raised_ms: 1_800_000_000_000,
            seq: None,
            author: None,
            code: Some(code.into()),
            evidence: taskdeck_sync::Evidence::Request { request: "admin/revoke 6b6b".into() },
            resolved: false,
        };
        let line = alarm_line(&alarm(taskdeck_sync::STRAY_DEVICE), &[]);
        assert!(line.starts_with("A device that is not on this board could still reach the relay"), "{line}");
        assert!(line.contains("access was removed") && line.contains("6b6b") && !line.contains("broke the protocol"), "{line}");
        assert!(alarm_line(&alarm("relay/target"), &[]).contains("The relay broke the protocol"));
    }

    #[test]
    fn last_seen_is_a_time_not_an_alarm() {
        assert_eq!(last_seen(1_000, Some(61_000), 121_000), "last seen 1 min ago");
        assert_eq!(last_seen(0, None, 5), "never seen");
        assert_eq!(ago(3 * 86_400_000), "3 days ago");
    }
}

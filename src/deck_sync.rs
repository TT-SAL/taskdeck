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
    /// `pair_start` answered: the code sheet to show (capture excluded).
    PairShown(Result<PairSheet, DeviceError>),
    /// A revoke (or replace) ended: `wait_op`'s result, or why it did not start.
    Revoked { dev: [u8; 16], replace: bool, result: Result<(), DeviceError> },
    /// `forget_identity` answered.
    Forgotten(Result<(), DeviceError>),
}

impl std::fmt::Debug for Done {
    /// Never prints a sheet or a code.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = |r: Result<(), &DeviceError>| r.err().map(|e| e.code);
        match self {
            Done::CreateBegun(r) => write!(f, "CreateBegun({:?})", code(r.as_ref().map(|_| ()))),
            Done::Created(r) => write!(f, "Created({:?})", code(r.as_ref().map(|_| ()))),
            Done::PairShown(r) => write!(f, "PairShown({:?})", code(r.as_ref().map(|_| ()))),
            Done::Revoked { replace, result, .. } => write!(f, "Revoked(replace {replace}, {:?})", code(result.as_ref().copied())),
            Done::Forgotten(r) => write!(f, "Forgotten({:?})", code(r.as_ref().copied())),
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
    /// authentication, then `begin_create` with an empty board (task 4 adds
    /// "from this folder"). [`Done::CreateBegun`] carries the flow.
    pub fn begin_create(&self, device: &Device, relay_host: &str, create_secret: Zeroizing<String>, device_name: &str) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        let request = CreateRequest {
            relay_host: relay_host.trim().to_string(),
            create_secret: Zeroizing::new(create_secret.trim().to_string()),
            source: CreateSource::Empty,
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

    /// "Forget the old identity" (§17.2), after device authentication.
    pub fn forget_identity(&self, device: &Device, board: [u8; 16], dev: [u8; 16]) {
        let (device, verifier) = (device.clone(), self.verifier.clone());
        self.spawn(move || Done::Forgotten(verifier.verify("forget the old identity").and_then(|()| device.forget_identity(board, dev))));
    }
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
    device.join(address.trim(), code, &crate::deck::device_name_from(device_name))
}

/// "Pair this machine again" (§18.4), for a revoked, halted or stranded
/// identity; its unsent edits are resubmitted after the join.
pub fn re_pair(device: &Device, address: &str, code: Zeroizing<String>, device_name: &str) -> Result<(), DeviceError> {
    let code = Zeroizing::new(code.trim().to_string());
    device.re_pair(address.trim(), code, &crate::deck::device_name_from(device_name))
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

/// The folder a join set the plain files aside in (`local-<stamp>`,
/// `device.md` §18.4): the facade does not report its name after a join
/// (notes.md b2-3), so the newest such folder in the data folder.
pub fn set_aside_folder(data_dir: &std::path::Path) -> Option<String> {
    let mut found: Vec<String> = std::fs::read_dir(data_dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("local-"))
        .collect();
    found.sort();
    found.pop()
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

/// `describe({op, id: target})` (phone.html's `describe`).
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

    #[test]
    fn last_seen_is_a_time_not_an_alarm() {
        assert_eq!(last_seen(1_000, Some(61_000), 121_000), "last seen 1 min ago");
        assert_eq!(last_seen(0, None, 5), "never seen");
        assert_eq!(ago(3 * 86_400_000), "3 days ago");
    }
}

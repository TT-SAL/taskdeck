//! The notes draft and its merge (device.md §17.6), on the sync thread; and
//! the parts of the published view that come from `device.tdk` and the
//! engine's notices (§16, §17.5).
//!
//! The notepad edits a draft, not `board.notes`. A draft is flushed 30,000 ms
//! after its first unflushed change, on `flush_notes_draft` and at
//! `shutdown` (DEV-FACADE-005). In synced mode the flush is a `set_notes`
//! through `submit`, which writes `draft.tdk` before the `Enqueue`
//! (DEV-FACADE-008); the draft stays until that entry is applied to the
//! confirmed state, and a `core/notes_stale` refusal of it opens the merge
//! view and stops the flushes until `resolve_notes` or
//! `discard_notes_draft` (DEV-FACADE-006). One flush is on its way at a time:
//! typing kept meanwhile goes on from the revision that flush makes once it
//! is applied, and is saved then (`core.md` §10.5); a second `set_notes` on
//! the draft's first base would be this device's own `core/notes_stale`.
//! While a flush is on its way or the merge is open, the schedule writes
//! `draft.tdk` instead, so the typing survives a restart. In local-only mode
//! the flush is a local `set_notes`, which writes `notepad_text.json`
//! (§9.3); there is no conflict and no `draft.tdk`.

use std::sync::mpsc::Sender;

use serde_json::Value;
use taskdeck_core::apply::{Notice, RefusalRecord};
use taskdeck_core::board::{BoardData, Home};
use taskdeck_core::compile::{CompileCtx, compile, detab};
use taskdeck_core::ids::IdMinter;
use taskdeck_core::intent::Intent;
use taskdeck_core::overlay::Overlay;
use taskdeck_core::reminders::ReminderDefaults;
use taskdeck_core::snapshot::Dials;
use taskdeck_core::time::Instant;
use taskdeck_sync::{NoticeEntry, NoticeKind};

use crate::runtime::{Responder, Runtime, err, later, responder};
use crate::store::{DeviceSettings, StoredDraft};
use crate::{DeviceError, Draft, NoticeRecord, NoticeView, NotesMerge, Published, Submitted, WeatherSource};

/// A draft is flushed this long after its first unflushed change (§17.6).
pub(crate) const FLUSH_MS: u64 = 30_000;

/// The notes draft on the sync thread (§17.6).
pub(crate) struct DraftState {
    text: String,
    base_rev: u64,
    edited_ms: i64,
    /// The monotonic time of the first change since the last flush; `None`
    /// when the draft has no unflushed change.
    unflushed_since: Option<u64>,
    /// Synced mode: the draft's last flush, until its entry is applied or
    /// refused.
    inflight: Option<Inflight>,
    /// The newest refusal of this device's `set_notes` was
    /// `core/notes_stale`: the merge view is open (DEV-FACADE-006).
    stale: bool,
}

/// A flushed draft's entry (synced mode).
struct Inflight {
    /// The `submit`'s ticket, until `Enqueued` names the entry.
    ticket: u64,
    entry_id: Option<[u8; 16]>,
    /// The confirmed seq when it was flushed: a refusal of the entry has a
    /// larger seq.
    floor: u64,
    /// The text the entry saves: once it is applied, a draft that differs
    /// from it holds typing still to save.
    text: String,
}

/// The draft calls of §17.6 that go to the sync thread.
pub(crate) enum DraftCall {
    Set { text: String, reply: Sender<Result<(), DeviceError>> },
    Flush { reply: Sender<Result<Option<Submitted>, DeviceError>> },
    Resolve { text: String, reply: Sender<Result<Submitted, DeviceError>> },
    Discard { reply: Sender<Result<(), DeviceError>> },
}

impl DraftCall {
    pub(crate) fn refuse(self, e: DeviceError) {
        match self {
            DraftCall::Set { reply, .. } | DraftCall::Discard { reply } => {
                let _ = reply.send(Err(e));
            }
            DraftCall::Flush { reply } => {
                let _ = reply.send(Err(e));
            }
            DraftCall::Resolve { reply, .. } => {
                let _ = reply.send(Err(e));
            }
        }
    }
}

/// The published draft and merge (§17.6): the merge while the draft is
/// stale, against the published board's notes.
pub(crate) fn published(d: Option<&DraftState>, board: &BoardData) -> (Option<Draft>, Option<NotesMerge>) {
    let Some(d) = d else { return (None, None) };
    let draft = Draft { text: d.text.clone(), base_rev: d.base_rev, edited_ms: d.edited_ms };
    let merge = d.stale.then(|| NotesMerge {
        mine: d.text.clone(),
        theirs: board.notes.clone(),
        base_rev: d.base_rev,
        current_rev: board.notes_rev,
    });
    (Some(draft), merge)
}

/// `Engine::notices()` as the facade shows them (§17.5): each entry's
/// `seq`, `index` and `dismissed` unchanged, its record decoded by its kind
/// (`core.md` §10.7). A record that does not decode is left out (the engine
/// checked it when it stored it).
pub(crate) fn notice_views(entries: &[NoticeEntry]) -> Vec<NoticeView> {
    entries
        .iter()
        .filter_map(|e| {
            let record = match e.kind {
                NoticeKind::Notice => NoticeRecord::Notice(Notice::from_canonical(&e.record).ok()?),
                NoticeKind::Refusal => NoticeRecord::Refusal(RefusalRecord::from_canonical(&e.record).ok()?),
            };
            Some(NoticeView { seq: e.seq, index: e.index, dismissed: e.dismissed, record })
        })
        .collect()
}

/// The view's fields from `device.tdk` or `device.json` (§16): `look`,
/// `reminders`, `weather_source` and `own_place`.
pub(crate) fn settings_into(p: &mut Published, s: &DeviceSettings) {
    let int = |v: &Value, k: &str| v.get(k).and_then(Value::as_u64);
    if let Some(look) = s.other.get("look") {
        let blur = int(look, "blur").and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= 100);
        let light = int(look, "light").and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= 100);
        if let (Some(blur), Some(light)) = (blur, light) {
            p.dials = Dials { blur, light };
        }
    }
    if let Some(r) = s.other.get("reminders") {
        let lead = |k: &str| int(r, k).and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= 1_440);
        if let (Some(event), Some(block), Some(due)) = (lead("event"), lead("block"), lead("due")) {
            p.leads = ReminderDefaults { event_lead_minutes: event, block_lead_minutes: block, due_lead_minutes: due };
        }
    }
    let own = s.other.get("own_place").and_then(|o| {
        let lat = o.get("lat").and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok())?;
        let lon = o.get("lon").and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok())?;
        Some(Home { lat, lon })
    });
    p.weather_place = match s.other.get("weather_source").and_then(Value::as_str) {
        Some("own") => (WeatherSource::Own, own),
        _ => (WeatherSource::Home, None),
    };
}

impl Runtime {
    /// The board the draft is against: the pending view (synced) or the
    /// local board.
    fn notes_board(&self) -> Option<&BoardData> {
        match (&self.synced, &self.plain) {
            (Some(s), _) => Some(s.engine.view()),
            (None, Some(p)) => Some(&p.board),
            _ => None,
        }
    }

    /// Writes `draft.tdk` in synced mode (§6.4.13); nothing in local-only mode.
    fn write_draft_file(&mut self) -> Result<(), DeviceError> {
        let Some(d) = &self.draft else { return Ok(()) };
        let stored = StoredDraft { base_rev: d.base_rev, edited_ms: d.edited_ms, text: d.text.clone() };
        match self.synced.as_mut() {
            Some(s) => s.store.write_draft(&stored),
            None => Ok(()),
        }
    }

    /// Ends the draft: its entry was applied, or the user discarded it.
    fn end_draft(&mut self) {
        self.draft = None;
        if let Some(s) = self.synced.as_mut() {
            // A failed remove leaves `draft.tdk`; the next open finds its
            // text applied and removes it then.
            let _ = s.store.remove_draft();
        }
        self.dirty.view = true;
    }

    /// The draft of `draft.tdk` at a synced open (§17.6; decision f4-8): a
    /// text the confirmed notes already hold is removed; one with a pending
    /// `set_notes` waits for it, and what it holds beyond that entry's text is
    /// saved once the entry is applied; one started from the confirmed
    /// notes' revision is unflushed; one the notes moved on from opens the
    /// merge (DEV-FACADE-006). The base decides, not an old refusal among
    /// the notices: a refusal long since resolved opened the merge again on
    /// every start.
    pub(crate) fn restore_draft(&mut self, stored: Option<StoredDraft>) {
        let Some(stored) = stored else { return };
        let mono = self.clock.mono_ms();
        let Some(s) = self.synced.as_ref() else { return };
        let (confirmed, head) = s.engine.confirmed();
        if confirmed.notes == stored.text {
            self.draft = Some(DraftState::flushed(stored, None));
            self.end_draft();
            return;
        }
        let pending = s.engine.pending().into_iter().rev().find(|m| m.op == "set_notes").map(|m| m.entry_id);
        let floor = head.seq;
        let current = confirmed.notes_rev;
        // The pending view holds the newest pending `set_notes`'s text.
        let waiting = s.engine.view().notes.clone();
        let mut d = DraftState::flushed(stored, None);
        match pending {
            Some(e) => d.inflight = Some(Inflight { ticket: 0, entry_id: Some(e), floor, text: waiting }),
            None if d.base_rev == current => d.unflushed_since = Some(mono),
            None => d.stale = true,
        }
        self.draft = Some(d);
        self.dirty.view = true;
    }

    /// Whether the draft holds text the board it is against lacks (not
    /// flushed, refused, or the merge open): a reset trust's step 10 would
    /// leave it behind (§18.6).
    pub(crate) fn notes_unsent(&self) -> bool {
        match (self.draft.as_ref(), self.notes_board()) {
            (Some(d), Some(b)) => d.text != b.notes,
            _ => false,
        }
    }

    /// When the draft's flush is due, in monotonic ms: a save, or while the
    /// draft is held (`draft_held`) a write of `draft.tdk`.
    pub(crate) fn draft_next_due(&self) -> Option<u64> {
        let d = self.draft.as_ref()?;
        d.unflushed_since.map(|t| t.saturating_add(FLUSH_MS))
    }

    pub(crate) fn draft_due(&self) -> bool {
        self.draft_next_due().is_some_and(|t| self.clock.mono_ms() >= t)
    }

    /// The 30,000 ms flush (DEV-FACADE-005); while the draft is held, the
    /// write of `draft.tdk` in its place.
    pub(crate) fn flush_due_draft(&mut self) {
        if self.draft_held() {
            let _ = self.keep_draft();
        } else {
            self.flush(Box::new(|_| {}));
        }
    }

    /// Flushes the draft at `shutdown` (§17.2), when it has an unflushed
    /// change; a held draft is written to `draft.tdk` instead. A flush that
    /// was applied and not yet followed is followed first, so the draft
    /// written is the one that goes on from it.
    pub(crate) fn flush_draft_at_exit(&mut self) {
        self.check_draft();
        if self.draft.as_ref().is_some_and(|d| d.unflushed_since.is_some()) {
            self.flush_due_draft();
        }
    }

    /// Nothing may go out now: the merge is open (DEV-FACADE-006), or this
    /// device's last flush is on its way, and a second `set_notes` on the
    /// draft's base would be its own `core/notes_stale` (`core.md` §10.5).
    fn draft_held(&self) -> bool {
        self.draft.as_ref().is_some_and(|d| d.stale || d.inflight.is_some())
    }

    /// A held draft's typing, made durable in `draft.tdk` (DEV-FACADE-005):
    /// it survives a restart. In synced mode only; a failed write is tried
    /// again on the schedule.
    fn keep_draft(&mut self) -> Result<(), DeviceError> {
        let mono = self.clock.mono_ms();
        let r = self.write_draft_file();
        if let Some(d) = self.draft.as_mut() {
            d.unflushed_since = if r.is_ok() { None } else { Some(mono) };
        }
        r
    }

    /// Submits the draft: `set_notes { text, base: base_rev }` in synced
    /// mode; in local-only mode, where there is no conflict, against the
    /// board's current `notes_rev` (decision f4-9). Returns `false` when
    /// there was nothing to flush.
    fn flush(&mut self, reply: Responder) -> bool {
        let local_rev = self.plain.as_ref().map(|p| p.board.notes_rev);
        let closing = crate::create::reset_closing(self);
        let mono = self.clock.mono_ms();
        let Some(d) = self.draft.as_mut() else { return false };
        if d.stale || d.inflight.is_some() {
            return false;
        }
        if closing {
            // §18.6: the `set_notes` would be refused (`submit`): the text
            // stays unflushed, tried again on the schedule, and the refusal
            // is answered rather than lost with the draft.
            d.unflushed_since = Some(mono);
            let e = err("device/create_in_progress");
            self.deferred.push(Box::new(move || reply(Err(e))));
            return true;
        }
        d.unflushed_since = None;
        let text = d.text.clone();
        let base = local_rev.or(Some(d.base_rev));
        self.submit(&Intent::SetNotes { text, base }, false, true, reply);
        true
    }

    /// DEV-FACADE-008: a compiled `set_notes` becomes the draft, written to
    /// `draft.tdk` before its `Enqueue`, flushed by this submit.
    pub(crate) fn draft_from_submit(&mut self, text: &str, base: u64, wall: i64, ticket: u64) -> Result<(), DeviceError> {
        let floor = self.synced.as_ref().map_or(0, |s| s.engine.confirmed().1.seq);
        let stored = StoredDraft { base_rev: base, edited_ms: wall, text: text.to_string() };
        self.draft = Some(DraftState::flushed(stored, Some(Inflight { ticket, entry_id: None, floor, text: text.to_string() })));
        self.dirty.view = true;
        let r = self.write_draft_file();
        // No `Enqueue` follows a failed write: the draft is not on its way,
        // and is flushed again on the schedule (it would otherwise wait for
        // an entry that never comes, `draft_held`).
        if r.is_err() {
            let mono = self.clock.mono_ms();
            if let Some(d) = self.draft.as_mut() {
                d.inflight = None;
                d.unflushed_since = Some(mono);
            }
        }
        r
    }

    /// `Enqueued` for a draft's flush: its entry id.
    pub(crate) fn draft_enqueued(&mut self, ticket: u64, entry_id: [u8; 16]) {
        if let Some(inf) = self.draft.as_mut().and_then(|d| d.inflight.as_mut())
            && inf.ticket == ticket
            && inf.entry_id.is_none()
        {
            inf.entry_id = Some(entry_id);
        }
    }

    /// `EnqueueRefused` for a draft's flush: the draft stays, unflushed, and
    /// is flushed again on the schedule.
    pub(crate) fn draft_refused(&mut self, ticket: u64) {
        let mono = self.clock.mono_ms();
        if let Some(d) = self.draft.as_mut()
            && d.inflight.as_ref().is_some_and(|i| i.ticket == ticket && i.entry_id.is_none())
        {
            d.inflight = None;
            d.unflushed_since = d.unflushed_since.or(Some(mono));
        }
    }

    /// A flush refused at compile with `core/notes_stale` (`core.md` §13.4):
    /// the merge opens and `draft.tdk` is written (§17.6).
    pub(crate) fn draft_stale(&mut self) {
        if let Some(d) = self.draft.as_mut() {
            d.stale = true;
            d.unflushed_since = None;
            d.inflight = None;
            self.dirty.view = true;
            let _ = self.write_draft_file();
        }
    }

    /// A local-only flush ended: on success the draft is saved and ends,
    /// unless it changed meanwhile; on failure it stays and is flushed again
    /// on the schedule.
    pub(crate) fn draft_local_done(&mut self, ok: bool) {
        let mono = self.clock.mono_ms();
        let Some(d) = self.draft.as_mut() else { return };
        if ok {
            if d.unflushed_since.is_none() {
                self.end_draft();
            }
        } else {
            d.unflushed_since = d.unflushed_since.or(Some(mono));
        }
    }

    /// Follows a flushed draft's entry (synced mode), once per turn: a
    /// refusal of this device's `set_notes` after the flush ends the flight
    /// (`core/notes_stale` opens the merge, DEV-FACADE-006); an entry no
    /// longer pending and not refused was applied, and the draft ends unless
    /// it changed since (DEV-FACADE-005).
    pub(crate) fn check_draft(&mut self) {
        let Some(s) = self.synced.as_ref() else { return };
        let Some(d) = self.draft.as_ref() else { return };
        let Some(Inflight { entry_id: Some(entry), floor, .. }) = d.inflight else { return };
        let refusal = newest_own_notes_refusal(&s.engine.notices(), s.engine.device_no(), floor);
        let pending = s.engine.pending().iter().any(|m| m.entry_id == entry);
        match refusal {
            Some(r) => {
                let stale = r.code == "core/notes_stale";
                if let Some(d) = self.draft.as_mut() {
                    d.inflight = None;
                    if stale {
                        d.stale = true;
                        d.unflushed_since = None;
                    }
                }
                self.dirty.view = true;
                let _ = self.write_draft_file();
            }
            None if !pending => self.draft_landed(),
            None => {}
        }
    }

    /// The draft's flush was applied. With nothing typed since, the draft
    /// ends (DEV-FACADE-005). When this device's text is still the board's
    /// newest, the typing kept since goes on from the revision that flush
    /// made, and is saved next (`core.md` §10.5: two `set_notes` from one
    /// device in a row work). When another device saved after it, that
    /// typing meets their notes in the merge (DEV-FACADE-006).
    fn draft_landed(&mut self) {
        let mono = self.clock.mono_ms();
        let board = self.notes_board().map(|b| (b.notes.clone(), b.notes_rev));
        let Some(d) = self.draft.as_mut() else { return };
        let Some(flown) = d.inflight.take() else { return };
        if d.text == flown.text {
            self.end_draft();
            return;
        }
        match board {
            Some((notes, rev)) if notes == flown.text => {
                d.base_rev = rev;
                // Held since that flush: due now (its typing is older than
                // the schedule's 30,000 ms, DEV-FACADE-005).
                if d.unflushed_since.is_none() {
                    d.unflushed_since = Some(mono.saturating_sub(FLUSH_MS));
                }
            }
            _ => {
                d.stale = true;
                d.unflushed_since = None;
                let _ = self.write_draft_file();
            }
        }
        self.dirty.view = true;
    }

    /// The draft calls of §17.6.
    pub(crate) fn draft_call(&mut self, c: DraftCall) {
        match c {
            DraftCall::Set { text, reply } => {
                let r = self.set_draft(text);
                self.deferred.push(later(reply, r));
            }
            DraftCall::Flush { reply } => {
                let unflushed = self.draft.as_ref().is_some_and(|d| d.unflushed_since.is_some());
                if unflushed && self.draft_held() {
                    let r = self.keep_draft().map(|()| None);
                    self.deferred.push(later(reply, r));
                    return;
                }
                let forward = reply.clone();
                let sent = unflushed
                    && self.flush(Box::new(move |r| {
                        let _ = forward.send(r.map(Some));
                    }));
                if !sent {
                    self.deferred.push(later(reply, Ok(None)));
                }
            }
            DraftCall::Resolve { text, reply } => {
                let Some(board) = self.notes_board() else {
                    let _ = reply.send(Err(err("device/wrong_mode")));
                    return;
                };
                // §18.6: refused before the draft becomes `text`, which the
                // refused `submit` would otherwise leave unsaved.
                if crate::create::reset_closing(self) {
                    let _ = reply.send(Err(err("device/create_in_progress")));
                    return;
                }
                let base = Some(board.notes_rev);
                // The draft becomes the resolved text; the submit flushes it.
                self.local_draft_text(text.clone());
                self.submit(&Intent::SetNotes { text, base }, false, true, responder(reply));
            }
            DraftCall::Discard { reply } => {
                if self.draft.is_some() {
                    self.end_draft();
                }
                self.deferred.push(later(reply, Ok(())));
            }
        }
    }

    /// The draft as `text`, flushed by the submit that follows.
    fn local_draft_text(&mut self, text: String) {
        let wall = self.clock.wall_ms();
        let base_rev = self.notes_board().map_or(0, |b| b.notes_rev);
        self.draft = Some(DraftState::flushed(StoredDraft { base_rev, edited_ms: wall, text }, None));
    }

    /// `set_notes_draft` (§17.6): replaces the draft, starting it at the
    /// current `notes_rev` when there was none; `core/notes_long` (after
    /// detab) as the compile step answers it.
    fn set_draft(&mut self, text: String) -> Result<(), DeviceError> {
        // §18.6: while a reset trust closes the board, a draft could not be
        // flushed onto either board, and step 10 starts without it.
        if crate::create::reset_closing(self) {
            return Err(err("device/create_in_progress"));
        }
        let wall = self.clock.wall_ms();
        let mono = self.clock.mono_ms();
        let device_no = self.synced.as_ref().and_then(|s| s.engine.device_no()).unwrap_or(1);
        let Some(board) = self.notes_board() else { return Err(err("device/wrong_mode")) };
        let rev = board.notes_rev;
        check_notes_long(board, &text, device_no, wall)?;
        match self.draft.as_mut() {
            Some(d) => {
                if d.text != text {
                    d.text = text;
                    d.edited_ms = wall;
                    d.unflushed_since = d.unflushed_since.or(Some(mono));
                }
            }
            None => {
                let mut d = DraftState::flushed(StoredDraft { base_rev: rev, edited_ms: wall, text }, None);
                d.unflushed_since = Some(mono);
                self.draft = Some(d);
            }
        }
        self.dirty.view = true;
        Ok(())
    }
}

impl DraftState {
    fn flushed(d: StoredDraft, inflight: Option<Inflight>) -> DraftState {
        DraftState {
            text: d.text,
            base_rev: d.base_rev,
            edited_ms: d.edited_ms,
            unflushed_since: None,
            inflight,
            stale: false,
        }
    }
}

/// The newest refusal of `device_no`'s `set_notes` with a seq above
/// `floor`, from the engine's notices.
fn newest_own_notes_refusal(entries: &[NoticeEntry], device_no: Option<u16>, floor: u64) -> Option<RefusalRecord> {
    let me = device_no?;
    entries
        .iter()
        .rev()
        .filter(|e| e.kind == NoticeKind::Refusal && e.seq > floor)
        .filter_map(|e| RefusalRecord::from_canonical(&e.record).ok())
        .find(|r| r.author == me && r.op.as_deref() == Some("set_notes"))
}

/// `core/notes_long` for a draft text, from the compile step itself (so the
/// code, status and message are the core's): `set_notes` compiled against
/// the board; any other answer is not this call's to give.
fn check_notes_long(board: &BoardData, text: &str, device_no: u16, wall: i64) -> Result<(), DeviceError> {
    // Cheap first: the cap counts scalars after detab (`core.md` §13.4).
    if detab(text).chars().count() <= 20_000 {
        return Ok(());
    }
    let now = Instant::from_at_ms(wall).unwrap_or(Instant::MIN);
    let overlay = Overlay::default();
    let zone = taskdeck_core::time::FixedZone(0);
    let cx = CompileCtx { view: board, zone: &zone, now, device_no, overlay: &overlay };
    let mut minter = IdMinter::new(device_no);
    match compile(&Intent::SetNotes { text: text.to_string(), base: None }, &cx, &mut minter) {
        Err(e) if e.code == "core/notes_long" => {
            Err(DeviceError { code: e.code, status: Some(e.status), message: Some(e.message) })
        }
        _ => Ok(()),
    }
}

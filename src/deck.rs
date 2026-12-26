//! The board on the device runtime: everything the desktop does with its data
//! that needs no window (stage `desktop`, decisions D1 and D2).
//!
//! The data folder is opened through [`taskdeck_device::Device`]; in
//! local-only mode the facade keeps the board in today's plain files and
//! writes them itself, in today's formats and order (`device.md` §9). Every
//! change goes through [`Deck::apply`], which maps today's [`Command`] to a
//! core [`Intent`] and calls `Device::submit`.
//!
//! The UI reads a **display mirror**: a [`Board`] of today's display types
//! rebuilt from `Device::view()` whenever the view's version moves. The
//! mirror is the UI's own copy, so ordering it is the UI's display order and
//! never reorders replicated data (CORE-READ-006). No `&mut Board` leaves this
//! module, and its `data_dir` is not the data folder, so `Board::apply`, the
//! saves, `adopt_temporaries` and `seed_version` cannot reach the folder from
//! the UI: the only writers there are the facade and, for the files the
//! facade does not own (the colour schemes, the calendars cache, the window
//! settings), the desktop as today.
//!
//! Times convert to local at this edge: the core's `Instant` becomes
//! `DateTime<Local>` here and nowhere else (`device.md` §9.3, "Mapping to
//! today's types").

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Local, Utc};
use taskdeck_core::board as core_board;
use taskdeck_core::intent::{Intent, WireTime};
use taskdeck_core::time::Instant;
use taskdeck_device::{Changes, Device, DeviceError, IdentityInfo, KeyStore, Mode, OpenOptions, OpenWarning, Published};

use crate::archive::{Archived, Outcome};
use crate::board::{Board, BoardError, Command, Kind, Reply};
use crate::subscriptions::{self, Overlay, Subscription};
use crate::tasks::{Active, Recurrence, Session};

/// The name of the data folder's `build_id` (1 to 64 bytes, `device.md` §17.2).
pub fn build_id() -> String {
    format!("TaskDeck-desktop/{}", env!("CARGO_PKG_VERSION"))
}

/* ─────────────────────────────── opening ─────────────────────────────── */

/// The key store of this platform (`device.md` §12.2). Local-only mode never
/// calls it (`store::open_folder` asks the store only for an active identity).
#[cfg(feature = "test-trust")]
pub fn key_store(data_dir: &Path) -> Arc<dyn KeyStore> {
    // Beside the data folder, never inside it (device.md §12.6).
    let name = data_dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "taskdeck_data".into());
    Arc::new(taskdeck_device::FileKeyStore::new(data_dir.with_file_name(format!("{name}.testkeys"))))
}

/// Release builds: the platform's store (`DpapiKeyStore` on Windows,
/// `KeychainKeyStore` on macOS, `taskdeck_device::platform_key_store()`);
/// `NoKeyStore` only where there is none (Linux, `device.md` §12.2).
#[cfg(not(feature = "test-trust"))]
pub fn key_store(_data_dir: &Path) -> Arc<dyn KeyStore> {
    release_key_store()
}

/// The store a release build hands the facade (`device.md` §12.2).
pub fn release_key_store() -> Arc<dyn KeyStore> {
    taskdeck_device::platform_key_store().unwrap_or_else(|| Arc::new(NoKeyStore))
}

/// Whether this build can keep a device's keys, so create and join can be
/// offered: `test-trust` builds (the `FileKeyStore`) and release builds
/// where the platform has a store (Windows, macOS). With `NoKeyStore` the
/// facade accepts `begin_create` and fails only at `finish`
/// (`device/keystore_unavailable`: notes.md b2-1).
pub fn keys_kept() -> bool {
    cfg!(feature = "test-trust") || release_keys_kept()
}

/// Whether a release build of this system keeps keys (`device.md` §12.2).
pub fn release_keys_kept() -> bool {
    taskdeck_device::platform_key_store().is_some()
}

/// Linux release builds have no key store (`device.md` §12.2): every call
/// answers `Unavailable`, so creating or joining a board is refused and
/// local-only mode works as today.
pub struct NoKeyStore;

impl KeyStore for NoKeyStore {
    fn kind(&self) -> u8 {
        0
    }
    fn create(&self, _: &[u8; 16], _: &[u8; 16], _: &zeroize::Zeroizing<[u8; 32]>) -> Result<(), taskdeck_device::KeyStoreError> {
        Err(taskdeck_device::KeyStoreError::Unavailable)
    }
    fn load(&self, _: &[u8; 16], _: &[u8; 16]) -> Result<zeroize::Zeroizing<[u8; 32]>, taskdeck_device::KeyStoreError> {
        Err(taskdeck_device::KeyStoreError::Unavailable)
    }
    fn delete(&self, _: &[u8; 16], _: &[u8; 16]) -> Result<(), taskdeck_device::KeyStoreError> {
        Err(taskdeck_device::KeyStoreError::Unavailable)
    }
}

fn platform() -> taskdeck_device::Platform {
    if cfg!(windows) {
        taskdeck_device::Platform::Windows
    } else if cfg!(target_os = "macos") {
        taskdeck_device::Platform::MacOs
    } else {
        taskdeck_device::Platform::Linux
    }
}

/// The name a desktop starts with: a plain one, not the machine's own. Pairing
/// sends the joining device's name to the relay unencrypted (`seal.md` §17.3),
/// and a computer's name is often a person's (H17, review finding L9).
pub fn default_device_name() -> String {
    device_name_from("Desktop")
}

/// `raw` made a valid device name: control characters dropped, trimmed, cut
/// to 64 bytes on a character boundary; "TaskDeck desktop" when nothing is left.
pub fn device_name_from(raw: &str) -> String {
    let cleaned: String = raw.chars().filter(|c| !c.is_control()).collect();
    let mut name = String::new();
    for c in cleaned.trim().chars() {
        if name.len() + c.len_utf8() > 64 {
            break;
        }
        name.push(c);
    }
    let name = name.trim().to_string();
    if name.is_empty() { "TaskDeck desktop".to_string() } else { name }
}

/// The options the desktop opens its data folder with (`device.md` §17.2).
pub fn options(data_dir: &Path) -> OpenOptions {
    OpenOptions {
        data_dir: data_dir.to_path_buf(),
        platform: platform(),
        key_store: key_store(data_dir),
        zone: taskdeck_device::ZoneSource::System,
        trust: taskdeck_device::TrustRoots::Platform,
        build_id: build_id(),
        default_device_name: default_device_name(),
        #[cfg(feature = "test-trust")]
        clock: None,
        #[cfg(feature = "test-trust")]
        files: None,
    }
}

/// Today's second-instance warning (`paths::DataClaim::warning`).
const FOLDER_LOCKED: &str = "Another TaskDeck is already using this taskdeck_data folder.\n\n\
     Both copies keep their own picture of your tasks and write all of it \
     when anything changes, so whichever one saves last will replace what \
     the other did. Close one of them.";

/// What a failed `open` leaves: an empty board that refuses edits.
fn refused_message(error: &DeviceError) -> String {
    match error.code {
        "device/legacy_unreadable" => format!(
            "The board in this folder could not be read ({}), so nothing was changed and nothing will be written. \
             Repair the items named there in the previous TaskDeck build, then start this one again.",
            error.message.as_deref().unwrap_or("unknown")
        ),
        "device/folder_in_use" => "This data folder is already open in this TaskDeck.".to_string(),
        code => format!(
            "The data folder could not be opened ({code}{}), so this window shows an empty board and changes are refused.",
            error.message.as_deref().map(|m| format!(": {m}")).unwrap_or_default()
        ),
    }
}

/// The startup message for an `open` warning, in the words today's
/// `Board::open` and `paths::claim_data_dir` used; a create or reset that
/// waits (`pending`) names only the buttons the SYNC section shows for it.
fn warning_message(warning: &OpenWarning, pending: crate::deck_sync::Unfinished) -> String {
    match warning {
        OpenWarning::FolderLocked => FOLDER_LOCKED.to_string(),
        OpenWarning::FolderUnlockable => {
            "The data folder could not be locked, so another TaskDeck may be using it too.".to_string()
        }
        OpenWarning::Quarantined { file, .. } => {
            format!("{file} was unreadable.\nIt was moved aside (to {file}.corrupt-<date>) and the app started from defaults.")
        }
        OpenWarning::SubscriptionsFrozen => format!(
            "{} could not be read. Nothing was moved; the subscribed calendars are off until it is fixed.",
            subscriptions::SUBSCRIPTIONS_FILE
        ),
        OpenWarning::TornTail { kind } | OpenWarning::BadTail { kind } => {
            format!("A file of the sync store (kind {kind}) ended in a partial record; the part before it was kept.")
        }
        OpenWarning::SetAside { folder } => format!("A set of files was set aside in {folder}."),
        OpenWarning::PendingCreate => pending.open_warning().to_string(),
    }
}

/* ─────────────────────────────── the deck ─────────────────────────────── */

/// The open data folder and the UI's display mirror of it.
pub struct Deck {
    device: Option<Device>,
    /// Today's display types, rebuilt from the view. Private: no `&mut`
    /// leaves this module.
    mirror: Board,
    /// Each mirrored item's block sids, in the order of `Active::sessions`
    /// (ascending sid): a session index of today's commands is a position here.
    sids: HashMap<u64, Vec<u64>>,
    /// The view version last mirrored.
    seen_view: Option<u64>,
    /// The archive fingerprint last mirrored.
    archive_print: Option<u64>,
    /// Why edits are refused (a failed `open`).
    refused: Option<String>,
    /// What the refreshes since the last `take_changes` changed.
    pending: Refreshed,
    /// The mirror adopted a new overlay since `take_overlay_change`.
    overlay_moved: bool,
    /// The change counters and mode last looked at (the SYNC section's).
    seen_changes: Changes,
    seen_mode: Option<Mode>,
    /// The identity `open` reported (`OpenReport.identity`).
    identity: Option<IdentityInfo>,
    /// The `open` warnings, kept for the SYNC section (a set-aside folder).
    warnings: Vec<OpenWarning>,
    data_dir: PathBuf,
    /// `notify_resume` on a network change or a wake (rehearsal r-6).
    resume_watch: Option<crate::resume_watch::Watch>,
}

/// What a mirror refresh changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Refreshed {
    /// The mirror was rebuilt.
    pub board: bool,
    /// Its archive changed.
    pub archive: bool,
    /// Its list of subscribed calendars changed.
    pub subscriptions: bool,
    /// The sync status, pairing, notices, banners, operations or the mode
    /// moved: the SYNC section redraws.
    pub sync: bool,
}

impl std::ops::BitOrAssign for Refreshed {
    fn bitor_assign(&mut self, other: Refreshed) {
        self.board |= other.board;
        self.archive |= other.archive;
        self.subscriptions |= other.subscriptions;
        self.sync |= other.sync;
    }
}

impl std::ops::Deref for Deck {
    type Target = Board;
    fn deref(&self) -> &Board {
        &self.mirror
    }
}

impl Deck {
    /// Opens `options.data_dir` (`device.md` §17.2) and builds the mirror.
    /// The strings are the startup messages for the error window. A failed
    /// open writes nothing and gives an empty board that refuses edits.
    pub fn open(options: OpenOptions) -> (Deck, Vec<String>) {
        let data_dir = options.data_dir.clone();
        // The overlay is the facade's (D5): taken from its view in `refresh`.
        let overlay = Overlay::default();
        let mut mirror = Board::from_parts(Vec::new(), String::new(), PathBuf::new());
        // The phone watches this version; it starts at the clock so a restart
        // never hands out a number a page already holds (as today's board did).
        mirror.seed_version(clock_version());
        mirror.replace(Vec::new(), Some(Vec::new()), String::new(), Vec::new(), overlay);
        let mut deck = Deck { device: None, mirror, sids: HashMap::new(), seen_view: None, archive_print: None, refused: None, pending: Refreshed::default(), overlay_moved: false, seen_changes: Changes::default(), seen_mode: None, identity: None, warnings: Vec::new(), data_dir, resume_watch: None };
        let mut messages = Vec::new();
        match Device::open(options) {
            Ok((device, report)) => {
                let pending = crate::deck_sync::unfinished(&device)
                    .unwrap_or_else(|| crate::deck_sync::Unfinished::of_mode(report.mode));
                messages.extend(report.warnings.iter().map(|w| warning_message(w, pending)));
                deck.warnings = report.warnings.clone();
                deck.identity = report.identity;
                if let Some(import) = &report.import
                    && import.unreadable_lines > 0
                {
                    messages.push(format!(
                        "{} line(s) of archived.jsonl could not be read; they are kept as they are.",
                        import.unreadable_lines
                    ));
                }
                deck.resume_watch = Some(crate::resume_watch::start(&device));
                deck.device = Some(device);
                deck.refresh();
            }
            Err(error) => {
                let message = refused_message(&error);
                messages.push(message.clone());
                deck.refused = Some(message);
            }
        }
        (deck, messages)
    }

    /// The facade, when the folder opened.
    pub fn device(&self) -> Option<&Device> {
        self.device.as_ref()
    }

    /// The identity `open` reported (`OpenReport.identity`): the old one
    /// in `KeyLost` mode or after a stop for good.
    pub fn identity(&self) -> Option<&IdentityInfo> {
        self.identity.as_ref()
    }

    /// The warnings `open` reported.
    pub fn open_warnings(&self) -> &[OpenWarning] {
        &self.warnings
    }

    /// The data folder.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// The mirror (also reachable through `Deref`).
    pub fn board(&self) -> &Board {
        &self.mirror
    }

    /// The mirror's items, for the UI to put in its display order. Changing
    /// what is in them is not a change to the board: the next refresh puts
    /// the view's back.
    pub fn items_mut(&mut self) -> &mut Vec<Active> {
        &mut self.mirror.items
    }

    /// Moves the mirror's version without a change, for a watcher that should
    /// redraw (the colour scheme the phone paints in).
    pub fn touch(&mut self) {
        self.mirror.touch();
    }

    /// The board's palette (`BoardData.palette`), or `None` without a board.
    pub fn palette(&self) -> Option<[[u8; 4]; 6]> {
        self.device.as_ref().map(|d| d.view().board().palette)
    }

    /// The board's home place as today's `[lat, lon]` in degrees.
    pub fn home(&self) -> Option<[f32; 2]> {
        self.device.as_ref().map(|d| {
            let home = d.view().board().home;
            [home.lat as f32 / 100.0, home.lon as f32 / 100.0]
        })
    }

    /// Rebuilds the mirror when the view's version moved (or at the first
    /// call), and adopts the facade's overlay when it moved (D5: the device
    /// runtime fetches the calendars, `device.md` §13.1).
    pub fn refresh(&mut self) -> Refreshed {
        let Some(device) = &self.device else { return Refreshed::default() };
        let (changes, mode) = (device.changes(), device.mode());
        let seen = self.seen_changes;
        if changes.overlay != seen.overlay || self.seen_view.is_none() {
            let fresh = overlay_from(device.view().overlay());
            if self.mirror.adopt_overlay(fresh) {
                self.overlay_moved = true;
            }
        }
        let sync = self.seen_mode != Some(mode)
            || (changes.status, changes.pairing, changes.notices, changes.banners, changes.ops)
                != (seen.status, seen.pairing, seen.notices, seen.banners, seen.ops);
        self.seen_changes = changes;
        self.seen_mode = Some(mode);
        self.pending.sync |= sync;
        let view = device.view();
        if self.seen_view == Some(view.version()) {
            return Refreshed { sync, ..Refreshed::default() };
        }
        self.seen_view = Some(view.version());
        let before = self.mirror.subscriptions().to_vec();
        let archive = self.rebuild(&view);
        let refreshed = Refreshed { board: true, archive, subscriptions: before != self.mirror.subscriptions(), sync };
        self.pending |= refreshed;
        refreshed
    }

    /// Refreshes, and answers what changed since the last call (the screen's
    /// follow-ups run on this).
    pub fn take_changes(&mut self) -> Refreshed {
        self.refresh();
        std::mem::take(&mut self.pending)
    }

    fn rebuild(&mut self, view: &Published) -> bool {
        let data = view.board();
        let mut sids = HashMap::with_capacity(data.items.len());
        let items: Vec<Active> = data
            .items
            .iter()
            .map(|item| {
                let (active, item_sids) = active_from(item);
                sids.insert(item.id, item_sids);
                active
            })
            .collect();
        let print = archive_print(&data.archive);
        let archive = (self.archive_print != Some(print)).then(|| data.archive.iter().map(archived_from).collect());
        let archive_changed = archive.is_some();
        self.archive_print = Some(print);
        let subscriptions = data.subscriptions.iter().map(subscription_from).collect();
        let overlay = self.mirror.overlay().clone();
        self.mirror.replace(items, archive, data.notes.clone(), subscriptions, overlay);
        self.sids = sids;
        archive_changed
    }

    /* ─────────────────────────── changing it ─────────────────────────── */

    fn device_or_refused(&self) -> Result<&Device, BoardError> {
        self.device.as_ref().ok_or_else(|| BoardError {
            status: 503,
            message: self.refused.clone().unwrap_or_else(|| "The board is not open.".to_string()),
        })
    }

    /// Carries out one of today's commands through `Device::submit` and
    /// rebuilds the mirror (the view holds the change when `submit` returns).
    pub fn apply(&mut self, command: Command) -> Result<Reply, BoardError> {
        self.apply_with(command, false)
    }

    /// `apply` with the naming hold (`submit_named`): a create the screen
    /// follows with the name the user is about to type. `release_hold` ends it.
    pub fn apply_named(&mut self, command: Command) -> Result<Reply, BoardError> {
        self.apply_with(command, true)
    }

    /// Ends the naming hold of `apply_named`.
    pub fn release_hold(&self) {
        if let Some(device) = &self.device {
            let _ = device.release_hold();
        }
    }

    fn apply_with(&mut self, command: Command, named: bool) -> Result<Reply, BoardError> {
        let item = command.item_id();
        let removed_subscription = match command {
            Command::RemoveSubscription { id } => Some(id),
            _ => None,
        };
        let intent = intent_from(command, &self.sids)?;
        let device = self.device_or_refused()?;
        let submitted = if named { device.submit_named(intent) } else { device.submit(intent) };
        let submitted = submitted.map_err(|e| board_error(&e))?;
        self.refresh();
        if let Some(id) = removed_subscription {
            // Its events go now rather than at the next fetch (as today's
            // board did); the facade forgot them in the cache file itself.
            let mut overlay = self.mirror.overlay().clone();
            overlay.forget(id);
            self.mirror.adopt_overlay(overlay);
        }
        let reply = submitted.reply;
        let session = reply.session.and_then(|sid| {
            let owner = reply.id.or(item)?;
            self.sids.get(&owner)?.iter().position(|s| *s == sid)
        });
        Ok(Reply { id: reply.id, session, moved: reply.moved.map(|m| m as usize) })
    }

    /// Chooses the board's palette (`SetPalette`).
    pub fn set_palette(&mut self, colors: [[u8; 4]; 6]) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        device.submit(Intent::SetPalette { colors }).map_err(|e| board_error(&e))?;
        self.refresh();
        Ok(())
    }

    /// The colour scheme `scheme_id` was chosen (or its colours edited): its
    /// six colours become the board's palette, and the selection is kept in
    /// `userconfig.toml` as today. In local-only mode the facade writes
    /// nothing for a palette and the next `open` reads it back from
    /// `selected_colorscheme_id` and `colorschemes.json` (`device.md` §9.3
    /// step 6), so both stay the desktop's to write.
    pub fn select_palette(&mut self, scheme_id: u32, colors: Option<[[u8; 4]; 6]>) -> Result<(), BoardError> {
        let config = self.data_dir.join("userconfig.toml");
        crate::initialization::write_config_value(&config, "selected_colorscheme_id", i64::from(scheme_id))
            .map_err(|e| BoardError::failed(format!("Could not save setting \"selected_colorscheme_id\":\n{e}")))?;
        match colors {
            Some(colors) if self.palette() != Some(colors) => self.set_palette(colors),
            _ => Ok(()),
        }
    }

    /// Sets the board's home place (`SetHome`); the facade writes
    /// `coordinates` in `userconfig.toml` (`device.md` §9.3 step 6).
    pub fn set_home(&mut self, coordinates: [f32; 2]) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        let intent = Intent::SetHome { lat: f64::from(coordinates[0]), lon: f64::from(coordinates[1]) };
        device.submit(intent).map_err(|e| board_error(&e))?;
        self.refresh();
        Ok(())
    }

    /// Whether the overlay the mirror shows moved since the last call (the
    /// facade wrote `subscribed_cache.json` or `overlay.tdk` itself, D5).
    pub fn take_overlay_change(&mut self) -> bool {
        self.refresh();
        std::mem::take(&mut self.overlay_moved)
    }

    /// The weather counter of the facade (`Changes::weather`, §17.3).
    pub fn weather_version(&self) -> u64 {
        self.device.as_ref().map_or(0, |d| d.changes().weather)
    }

    /// The forecast column's grid from the facade's report (`device.md`
    /// §13.2, `Published::weather`); empty with no report.
    pub fn weather_grid(&self) -> Vec<Vec<crate::weather::WeatherData>> {
        let Some(device) = &self.device else { return Vec::new() };
        let view = device.view();
        view.weather().map(|(report, _, _)| crate::weather::grid(report)).unwrap_or_default()
    }

    /// The forecast as the facade published it, each hour with its date: the
    /// new main screen reads today and tomorrow from it (§14.19), which the
    /// grid above, 24 hours by day, cannot tell apart after midnight.
    pub fn with_weather<R>(&self, read: impl FnOnce(&taskdeck_core::weather::Report) -> R) -> Option<R> {
        let view = self.device.as_ref()?.view();
        view.weather().map(|(report, _, _)| read(report))
    }

    /* ─────────────────────────── the notepad ─────────────────────────── */

    /// What the notepad shows: the draft when there is one, else the board's
    /// notes (`device.md` §17.6).
    pub fn notes_text(&self) -> String {
        match self.device.as_ref().and_then(Device::notes_draft) {
            Some(draft) => draft.text,
            None => self.mirror.notes.clone(),
        }
    }

    /// Whether a draft holds text not yet on the board.
    pub fn notes_unsaved(&self) -> bool {
        self.device
            .as_ref()
            .and_then(Device::notes_draft)
            .is_some_and(|draft| draft.text != self.mirror.notes)
    }

    /// The notepad was edited: the draft becomes `text`.
    pub fn set_notes_draft(&mut self, text: String) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        device.set_notes_draft(text).map_err(|e| board_error(&e))
    }

    /// The notepad lost focus: the draft is saved now.
    pub fn flush_notes_draft(&mut self) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        device.flush_notes_draft().map_err(|e| board_error(&e))?;
        self.refresh();
        Ok(())
    }

    /// Whether a notes merge waits (`device.md` §17.6): the notepad's own
    /// text is not saved until it is resolved in Settings → SYNC.
    pub fn notes_merge_open(&self) -> bool {
        self.device.as_ref().is_some_and(|d| d.view().notes_merge_open())
    }

    /// The notes merge to resolve (`device.md` §17.6), while there is one.
    pub fn notes_merge(&self) -> Option<taskdeck_device::NotesMerge> {
        self.device.as_ref().and_then(Device::notes_merge)
    }

    /// The merge view's "Save": the merged text goes on the board.
    pub fn resolve_notes(&mut self, text: String) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        device.resolve_notes(text).map_err(|e| board_error(&e))?;
        self.refresh();
        Ok(())
    }

    /// The merge view's "Discard mine": the draft goes, the board's notes stay.
    pub fn discard_notes_draft(&mut self) -> Result<(), BoardError> {
        let device = self.device_or_refused()?;
        device.discard_notes_draft().map_err(|e| board_error(&e))?;
        self.refresh();
        Ok(())
    }

    /* ─────────────────────────── closing ─────────────────────────── */

    /// Stops the runtime (`device.md` §17.2): the notes draft is flushed, the
    /// threads joined. Every exit path calls it; a second call does nothing.
    pub fn shutdown(&mut self) -> Result<(), String> {
        self.resume_watch = None;
        match self.device.take() {
            Some(device) => device.shutdown().map_err(|e| board_error(&e).message),
            None => Ok(()),
        }
    }
}

/// A version number no client has seen before: milliseconds on the clock.
fn clock_version() -> u64 {
    Utc::now().timestamp_millis().max(0) as u64
}

/* ─────────────────────────────── the mappings ─────────────────────────────── */

/// An instant as the UI's local time.
pub fn local_from(t: Instant) -> DateTime<Local> {
    t.to_chrono().with_timezone(&Local)
}

/// A local time as an instant (`None` outside the core's range).
pub fn instant_from(t: DateTime<Local>) -> Option<Instant> {
    Instant::from_chrono(t.with_timezone(&Utc))
}

/// A local time as an exact wire time.
fn wire(t: DateTime<Local>) -> WireTime {
    WireTime::Exact(t.fixed_offset())
}

fn recurrence_from(r: &core_board::Recurrence) -> Recurrence {
    Recurrence { days: r.days, anchor: r.anchor, start_minutes: r.start_minutes, minutes: r.minutes }
}

/// A core item as today's `Active`, with its block sids in session order.
pub fn active_from(item: &core_board::Item) -> (Active, Vec<u64>) {
    let mut blocks: Vec<&core_board::Block> = item.blocks.iter().collect();
    blocks.sort_by_key(|b| b.sid);
    let sids = blocks.iter().map(|b| b.sid).collect();
    let sessions = blocks.iter().map(|b| Session { start: local_from(b.start), minutes: b.minutes }).collect();
    let active = Active {
        id: item.id,
        importance: item.importance,
        time_importance: item.time_importance,
        name: item.name.clone(),
        created: local_from(item.created),
        deadline: item.deadline.map(local_from),
        is_event: item.kind == core_board::Kind::Event,
        sessions,
        planned_start: None,
        duration_minutes: item.duration_minutes,
        recurrence: item.recurrence.as_ref().map(recurrence_from),
    };
    (active, sids)
}

/// A core archive row as today's `Archived`.
pub fn archived_from(row: &core_board::ArchiveRow) -> Archived {
    let mut blocks: Vec<&core_board::RowBlock> = row.blocks.iter().collect();
    blocks.sort_by_key(|b| b.sid);
    Archived {
        id: row.id,
        name: row.name.clone(),
        created: local_from(row.created),
        deadline: row.deadline.map(local_from),
        is_event: row.kind == core_board::Kind::Event,
        importance: row.importance,
        time_importance: row.time_importance,
        sessions: blocks.iter().map(|b| Session { start: local_from(b.start), minutes: b.minutes }).collect(),
        duration_minutes: row.duration_minutes,
        recurrence: row.recurrence.as_ref().map(recurrence_from),
        archived_at: local_from(row.archived_at),
        outcome: match row.outcome {
            core_board::Outcome::Finished => Outcome::Finished,
            core_board::Outcome::Dropped => Outcome::Dropped,
        },
    }
}

fn subscription_from(s: &core_board::Subscription) -> Subscription {
    Subscription { id: s.id, name: s.name.clone(), url: s.url.clone(), color: s.color, enabled: s.enabled }
}

/// A cheap fingerprint of the archive: its keys and outcomes in order. The
/// archive is rebuilt only when this moves (10,000 rows on `archive-10k`).
fn archive_print(rows: &[core_board::ArchiveRow]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    rows.len().hash(&mut h);
    for row in rows {
        row.id.hash(&mut h);
        row.archived_at.as_unix_ms().hash(&mut h);
        row.archived_at.to_chrono().timestamp_subsec_nanos().hash(&mut h);
        (row.outcome == core_board::Outcome::Finished).hash(&mut h);
    }
    h.finish()
}

/// The sid of session `index` of item `id`.
pub fn sid_of(sids: &HashMap<u64, Vec<u64>>, id: u64, index: usize) -> Result<u64, BoardError> {
    sids.get(&id)
        .and_then(|list| list.get(index).copied())
        .ok_or_else(|| BoardError::gone("That block is no longer on the board."))
}

fn kind_from(kind: Kind) -> core_board::Kind {
    match kind {
        Kind::Task => core_board::Kind::Task,
        Kind::Event => core_board::Kind::Event,
        Kind::Routine => core_board::Kind::Routine,
    }
}

/// Today's command as the core intent (`core.md` §12.3: field for field the
/// same, but a session index becomes the block's sid).
pub fn intent_from(command: Command, sids: &HashMap<u64, Vec<u64>>) -> Result<Intent, BoardError> {
    Ok(match command {
        Command::Snapshot { .. } | Command::Feed | Command::Board => {
            return Err(BoardError::bad_request("That is a query, not a command."));
        }
        Command::Add { name, deadline, importance, is_event, time_importance } => {
            Intent::Add { name, deadline: deadline.map(wire), importance, is_event, time_importance }
        }
        Command::QuickAdd { name, deadline } => Intent::QuickAdd { name, deadline: deadline.map(wire) },
        Command::Rename { id, name } => Intent::Rename { id, name },
        Command::Complete { id, at } => Intent::Complete { id, at: at.map(wire) },
        Command::Delete { id, at } => Intent::Delete { id, at: at.map(wire) },
        Command::Forget { id } => Intent::Forget { id },
        Command::MoveBlock { id, session, day, start, minutes } => {
            let session = session.map(|index| sid_of(sids, id, index)).transpose()?;
            Intent::MoveBlock { id, session, day, start, minutes }
        }
        Command::AddBlock { id, day, start, minutes } => Intent::AddBlock { id, day, start, minutes },
        Command::RemoveBlock { id, session } => Intent::RemoveBlock { id, session: sid_of(sids, id, session)? },
        Command::Unplan { id } => Intent::Unplan { id },
        Command::SetEstimate { id, minutes } => Intent::SetEstimate { id, minutes },
        Command::SetDeadline { id, deadline } => Intent::SetDeadline { id, deadline: deadline.map(wire) },
        Command::SetSeverity { id, level } => Intent::SetSeverity { id, level },
        Command::SetHorizon { id, level } => Intent::SetHorizon { id, level },
        Command::SetRepeat { id, days, day } => Intent::SetRepeat { id, days, day },
        Command::Create { kind, name, day, start, minutes } => Intent::Create { kind: kind_from(kind), name, day, start, minutes },
        Command::Reflow { day, from } => Intent::Reflow { day, from },
        Command::SetNotes { text } => Intent::SetNotes { text, base: None },
        Command::Restore { id, archived_at } => Intent::Restore { id, archived_at: archived_at.fixed_offset() },
        Command::ForgetArchived { id, archived_at } => Intent::ForgetArchived { id, archived_at: archived_at.fixed_offset() },
        Command::AddSubscription { name, url, color } => Intent::AddSubscription { name, url, color },
        Command::RemoveSubscription { id } => Intent::RemoveSubscription { id },
        Command::RenameSubscription { id, name } => Intent::RenameSubscription { id, name },
        Command::SetSubscriptionColor { id, color } => Intent::SetSubscriptionColor { id, color },
        Command::SetSubscriptionEnabled { id, enabled } => Intent::SetSubscriptionEnabled { id, enabled },
    })
}

/// A facade error as today's `BoardError`: a compile refusal keeps its status
/// and message (today's texts, `core.md` §16); the rest get a status by code.
pub fn board_error(error: &DeviceError) -> BoardError {
    let status = error.status.unwrap_or(match error.code {
        "core/gone" => 410,
        "device/write_failed" | "device/shutdown_timeout" | "engine/trial_panic" => 500,
        "device/closed" | "device/legacy_unreadable" => 503,
        "device/needs_sync" | "device/wrong_mode" | "device/not_on_this_platform" => 400,
        "device/create_in_progress" => 409,
        code if code.starts_with("core/") => 409,
        _ => 500,
    });
    let message = match (error.status, &error.message) {
        (Some(_), Some(message)) => message.clone(),
        _ => match error.code {
            "core/gone" => "That item is no longer on the board.".to_string(),
            "device/write_failed" => "Saving error: the change could not be written to the data folder.".to_string(),
            "device/subscriptions_frozen" => format!(
                "{} could not be read, so the subscribed calendars cannot be changed until it is fixed.",
                subscriptions::SUBSCRIPTIONS_FILE
            ),
            "device/needs_sync" => "That needs a synced board.".to_string(),
            // fit f6-9: this folder's files are what the create sets aside;
            // §18.6: a Reset trust is closing the board, and an edit would
            // be on neither board.
            "device/create_in_progress" => "Not changed: a new board is being created here, from this folder or by Reset \
                trust while it closes the current board. Finish or cancel it in the SYNC section first (an unfinished one: \
                Finish there, or Abandon)."
                .to_string(),
            code => match &error.message {
                Some(message) => format!("That change could not be made ({code}): {message}"),
                None => format!("That change could not be made ({code})."),
            },
        },
    };
    BoardError { status, message }
}

/// The facade's overlay as today's display type: the two have the same
/// serde form (today's `subscribed_cache.json`, `core.md` §14.6), so the
/// conversion goes through it; one that does not convert is empty.
fn overlay_from(o: &taskdeck_core::overlay::Overlay) -> Overlay {
    serde_json::to_value(o).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn an_instant_converts_to_local_and_back() {
        let t = Instant::from_parts(1_767_225_600, 123_456_789).expect("in range");
        let local = local_from(t);
        assert_eq!(instant_from(local), Some(t));
        let typed = Local.with_ymd_and_hms(2026, 3, 29, 14, 30, 0).single().expect("a local time");
        let back = local_from(instant_from(typed).expect("in range"));
        assert_eq!(back, typed);
    }

    #[test]
    fn a_session_index_maps_to_a_sid_and_back() {
        let at = Instant::from_parts(1_767_225_600, 0).expect("in range");
        let stamp = core_board::Stamp { seq: 1, device_no: 1 };
        let block = |sid, minutes| core_board::Block { sid, start: at, minutes, stamp };
        let mut item = core_board::Item {
            id: 7,
            kind: core_board::Kind::Task,
            name: "report".into(),
            created: at,
            deadline: None,
            importance: None,
            time_importance: Some(1),
            duration_minutes: Some(90),
            recurrence: None,
            // Out of order on purpose: sessions are in ascending sid.
            blocks: vec![block(40, 30), block(12, 60)],
            stamps: core_board::ItemStamps { estimate: stamp, levels: stamp, name: stamp, repeat: stamp, time: stamp },
        };
        let (active, item_sids) = active_from(&item);
        assert_eq!(item_sids, vec![12, 40]);
        assert_eq!(active.sessions.iter().map(|s| s.minutes).collect::<Vec<_>>(), vec![60, 30]);
        let sids = HashMap::from([(7, item_sids.clone())]);
        assert_eq!(sid_of(&sids, 7, 1).ok(), Some(40));
        assert_eq!(sid_of(&sids, 7, 2).map_err(|e| e.status), Err(410));
        let intent = intent_from(Command::RemoveBlock { id: 7, session: 0 }, &sids).ok();
        assert_eq!(intent, Some(Intent::RemoveBlock { id: 7, session: 12 }));
        assert_eq!(item_sids.iter().position(|s| *s == 40), Some(1));
        item.blocks.clear();
        assert!(active_from(&item).1.is_empty());
    }

    /// H21-B review: the startup message for a create or reset that waits
    /// names only the buttons the SYNC section of the open mode shows (a
    /// synced or key-lost section has no "Finish creating").
    #[test]
    fn a_waiting_create_names_only_the_buttons_its_mode_shows() {
        use crate::deck_sync::Unfinished;
        for kind in [Unfinished::Create, Unfinished::Reset, Unfinished::Closing, Unfinished::KeyLost, Unfinished::Stranded] {
            let line = warning_message(&OpenWarning::PendingCreate, kind);
            assert_eq!(line.contains("Abandon"), kind.abandon_offered(), "{kind:?}: {line}");
            match kind.finish_button() {
                Some(finish) => assert!(line.contains(finish), "{kind:?}: {line}"),
                None => assert!(!line.contains("Finish"), "{kind:?}: {line}"),
            }
            if kind != Unfinished::Create {
                assert!(!line.contains("Finish creating"), "{kind:?}: {line}");
            }
        }
        assert_eq!(Unfinished::of_mode(Mode::Synced).finish_button(), Some("Finish the new board"));
        // H21-B, third review: the variant of what waits, not of the mode
        // alone, so a waiting reset in local-only mode offers no Finish.
        assert_eq!(Unfinished::Stranded.finish_button(), None);
        assert!(!Unfinished::Closing.abandon_offered(), "a closing reset is only finished");
    }

    /// H21-B, fourth review: no line sends the user to a button the row
    /// does not show. `device/reset_outdated` on a closing reset said
    /// "Abandon the new board", which that row does not offer; the key-lost
    /// "Pair again" row said unsent changes are sent after, which a join
    /// does not do.
    #[test]
    fn a_finish_line_names_only_what_the_row_offers() {
        use crate::deck_sync::{self, RESET_OUTDATED, Unfinished};
        let outdated = Err(DeviceError { code: RESET_OUTDATED, status: None, message: None });
        for kind in [Unfinished::Reset, Unfinished::Closing] {
            let line = deck_sync::resumed_line(kind, &outdated);
            assert!(line.contains(RESET_OUTDATED), "{kind:?}: {line}");
            assert_eq!(line.contains("Abandon the new board"), kind.abandon_offered(), "{kind:?}: {line}");
        }
        assert!(deck_sync::resumed_line(Unfinished::Closing, &outdated).contains("Stop and ask"));
        assert!(deck_sync::pair_again_note(Mode::Synced).contains("unsent changes are sent after"));
        let key_lost = deck_sync::pair_again_note(Mode::KeyLost);
        assert!(!key_lost.contains("sent after") && key_lost.contains("new device"), "{key_lost}");
    }

    #[test]
    fn a_device_error_maps_to_a_board_error_status() {
        let compile = DeviceError { code: "core/item_gone", status: Some(410), message: Some("That item is no longer on the board.".into()) };
        assert_eq!(board_error(&compile), BoardError { status: 410, message: "That item is no longer on the board.".into() });
        let write = DeviceError { code: "device/write_failed", status: None, message: None };
        assert_eq!(board_error(&write).status, 500);
        let refusal = DeviceError { code: "core/id_taken", status: None, message: None };
        assert_eq!(board_error(&refusal).status, 409);
        assert!(board_error(&refusal).is_rejection());
        let frozen = DeviceError { code: "device/subscriptions_frozen", status: None, message: None };
        assert!(board_error(&frozen).message.contains(subscriptions::SUBSCRIPTIONS_FILE));
        let creating = DeviceError { code: "device/create_in_progress", status: None, message: None };
        assert_eq!(board_error(&creating).status, 409);
        assert!(board_error(&creating).message.contains("being created here"), "the desktop says why");
        assert!(board_error(&creating).message.contains("Reset trust"), "and names the reset too");
    }

    #[test]
    fn a_device_name_is_valid_by_seal_5_5() {
        assert_eq!(device_name_from("  kitchen-pc\n"), "kitchen-pc");
        assert_eq!(device_name_from("\u{7}"), "TaskDeck desktop");
        let long = "é".repeat(40);
        let name = device_name_from(&long);
        assert!(name.len() <= 64 && !name.is_empty());
        assert!(build_id().len() <= 64);
    }

    /// H17 (review finding L9): the desktop's default device name is a plain word, not the
    /// computer's name, which is read nowhere.
    #[test]
    fn the_default_device_name_is_not_the_computers() {
        assert_eq!(default_device_name(), "Desktop");
        assert_eq!(options(std::path::Path::new("x")).default_device_name, "Desktop");
    }

    /// A release build hands the facade the platform's key store where there
    /// is one, and offers create and join exactly there (`device.md` §12.2;
    /// notes.md b2-1). Without `test-trust` this checks `key_store` itself.
    #[test]
    fn a_release_build_keeps_keys_in_the_platform_store() {
        let platform = taskdeck_device::platform_key_store();
        let want = platform.as_ref().map_or(0, |k| k.kind());
        assert_eq!(release_key_store().kind(), want);
        assert_eq!(release_keys_kept(), platform.is_some());
        assert_eq!(cfg!(any(windows, target_os = "macos")), platform.is_some());
        #[cfg(not(feature = "test-trust"))]
        {
            let dir = std::env::temp_dir().join("taskdeck_data");
            assert_eq!(key_store(&dir).kind(), want);
            assert_eq!(keys_kept(), platform.is_some());
        }
        #[cfg(feature = "test-trust")]
        assert!(keys_kept());
    }
}

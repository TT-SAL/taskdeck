//! The runtime (device.md §4.2 to §4.4, §8): the thread `taskdeck-sync`, its
//! loop and its three queues, the engine's effects performed, ticks, the
//! published view and the change counters.
//!
//! The sync thread owns the engine and the store (DEV-THREAD-001) and does
//! no network I/O (DEV-THREAD-002): relay requests go to the thread
//! `taskdeck-https` (`net`), whose answers come back on the sync thread's
//! one channel as event-queue inputs.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use taskdeck_core::command::LogCommand;
use taskdeck_core::compile::{CompileCtx, compile};
use taskdeck_core::ids::IdMinter;
use taskdeck_core::intent::Intent;
use taskdeck_core::overlay::Overlay;
use taskdeck_core::time::{Instant, Zone};
use taskdeck_sync::{Config, Effect, Engine, Event, Input, Notification, PersistOp, RelayTarget, StateMachine, Status};
use zeroize::Zeroizing;

use crate::net::{self, Back, Job, NetConfig};
use crate::pairing::{PairNet, Pairing};
use crate::store::{self, IdentityStore, Opened, RelayToken};
use crate::{
    Changes, CoreMachine, DeviceError, FileLayer, KeyStore, Mode, Published, SealSealer, StoredIdentity,
    Submitted,
};

pub(crate) type Eng = Engine<CoreMachine, SealSealer>;

/// The zone the device compiles with (device.md §16, §17.2).
pub(crate) enum DeviceZone {
    Table(taskdeck_core::time::TableZone),
    Local(taskdeck_core::time::ChronoZone<chrono::Local>),
}

impl DeviceZone {
    pub(crate) fn zone(&self) -> &dyn Zone {
        match self {
            DeviceZone::Table(z) => z,
            DeviceZone::Local(z) => z,
        }
    }
}

/// The device clock (device.md §8.1, §11.1 item 5): `wall_ms` the wall
/// clock, `mono_ms` the monotonic time since `open`; with `test-trust`, the
/// injected clock of `OpenOptions`.
#[derive(Clone)]
pub(crate) struct Clock {
    #[cfg(feature = "test-trust")]
    test: Option<Arc<dyn crate::TestClock>>,
    start: std::time::Instant,
}

impl Clock {
    #[cfg(feature = "test-trust")]
    pub(crate) fn new(test: Option<Arc<dyn crate::TestClock>>) -> Clock {
        Clock { test, start: std::time::Instant::now() }
    }

    #[cfg(not(feature = "test-trust"))]
    pub(crate) fn new() -> Clock {
        Clock { start: std::time::Instant::now() }
    }

    pub(crate) fn wall_ms(&self) -> i64 {
        #[cfg(feature = "test-trust")]
        if let Some(t) = &self.test {
            return t.wall_ms();
        }
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
    }

    pub(crate) fn mono_ms(&self) -> u64 {
        #[cfg(feature = "test-trust")]
        if let Some(t) = &self.test {
            return t.mono_ms();
        }
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Whether the clock is injected: it moves without waking the thread,
    /// so the loop looks at it every few milliseconds.
    pub(crate) fn injected(&self) -> bool {
        #[cfg(feature = "test-trust")]
        if self.test.is_some() {
            return true;
        }
        false
    }
}

/// The waker of `set_waker` (device.md §17.3).
pub(crate) type Waker = Arc<dyn Fn() + Send + Sync>;

/// What the facade and the sync thread share (device.md §4.4, §17.3).
pub(crate) struct Shared {
    pub(crate) published: Mutex<Arc<Published>>,
    pub(crate) changes: Mutex<Changes>,
    pub(crate) changed: Condvar,
    pub(crate) waker: Mutex<Option<Waker>>,
    /// The `OpDone` results by ticket, for `wait_op` (§17.8). Written
    /// before the turn's publish, which notifies `changed` under `changes`.
    pub(crate) ops_done: Mutex<BTreeMap<u64, Result<(), &'static str>>>,
}

impl Shared {
    pub(crate) fn view(&self) -> Arc<Published> {
        match self.published.lock() {
            Ok(g) => g.clone(),
            Err(p) => p.into_inner().clone(),
        }
    }

    pub(crate) fn changes(&self) -> Changes {
        match self.changes.lock() {
            Ok(g) => *g,
            Err(p) => *p.into_inner(),
        }
    }

    pub(crate) fn op_result(&self, ticket: u64) -> Option<Result<(), &'static str>> {
        match self.ops_done.lock() {
            Ok(g) => g.get(&ticket).copied(),
            Err(p) => p.into_inner().get(&ticket).copied(),
        }
    }

    pub(crate) fn put_op_result(&self, ticket: u64, r: Result<(), &'static str>) {
        match self.ops_done.lock() {
            Ok(mut g) => {
                g.insert(ticket, r);
            }
            Err(p) => {
                p.into_inner().insert(ticket, r);
            }
        }
    }

    /// The waker, cloned out of its lock so that it is called with no lock
    /// held (DEV-NOTIFY-002).
    fn waker(&self) -> Option<Waker> {
        match self.waker.lock() {
            Ok(g) => g.clone(),
            Err(p) => p.into_inner().clone(),
        }
    }
}

/// The lazily started thread `taskdeck-https` (device.md §4.2), which starts
/// `taskdeck-net` at the first socket; and what both share (`Link`: the
/// request budget, the backoff, the socket's state), which lives from `open`
/// so that requests sent before an identity exists are counted (§10.8).
pub(crate) struct Net {
    inner: Mutex<NetInner>,
    link: Arc<crate::net::Link>,
}

struct NetInner {
    tx: Option<Sender<Job>>,
    join: Option<std::thread::JoinHandle<()>>,
    /// The sync thread's channel, for the pairing machine's replies.
    to_sync: Option<Sender<Msg>>,
    clock: Clock,
    trust: Option<crate::TrustRoots>,
    desktop: bool,
}

impl Net {
    pub(crate) fn new(to_sync: Sender<Msg>, clock: Clock, trust: crate::TrustRoots, desktop: bool) -> Net {
        let to_link = to_sync.clone();
        let sink: net::Sink = Box::new(move |b| to_link.send(Msg::Net(b)).is_ok());
        Net {
            inner: Mutex::new(NetInner { tx: None, join: None, to_sync: Some(to_sync), clock, trust: Some(trust), desktop }),
            link: Arc::new(crate::net::Link::new(sink)),
        }
    }

    pub(crate) fn link(&self) -> &crate::net::Link {
        &self.link
    }

    /// Queues a job, starting the thread at the first one.
    pub(crate) fn submit(&self, job: Job) -> bool {
        let Ok(mut g) = self.inner.lock() else { return false };
        if g.tx.is_none() {
            let Some(trust) = g.trust.take() else { return false };
            let (tx, rx) = std::sync::mpsc::channel();
            let start = net::Start {
                rx,
                me: tx.clone(),
                link: self.link.clone(),
                clock: g.clock.clone(),
                tls: crate::net::tls::Tls::new(&trust).map(|t| t.config),
                desktop: g.desktop,
            };
            let join = std::thread::Builder::new().name("taskdeck-https".into()).spawn(move || net::run(start));
            match join {
                Ok(j) => {
                    g.tx = Some(tx);
                    g.join = Some(j);
                }
                Err(_) => return false,
            }
        }
        g.tx.as_ref().is_some_and(|tx| tx.send(job).is_ok())
    }

    /// Stops the threads and joins them (DEV-THREAD-003).
    pub(crate) fn stop(&self) {
        let join = match self.inner.lock() {
            Ok(mut g) => {
                if let Some(tx) = g.tx.take() {
                    let _ = tx.send(Job::Stop);
                }
                g.to_sync = None;
                g.join.take()
            }
            Err(_) => None,
        };
        if let Some(j) = join {
            let _ = j.join();
        }
    }
}

impl Drop for Net {
    /// The https thread holds its own queue's sender (for `taskdeck-net`),
    /// so it is told to stop rather than left to see the queue close.
    fn drop(&mut self) {
        if let Ok(mut g) = self.inner.lock()
            && let Some(tx) = g.tx.take()
        {
            let _ = tx.send(Job::Stop);
        }
    }
}

/// A facade request (device.md §4.5): a one-shot reply channel each.
pub(crate) enum Call {
    Submit { intent: Box<Intent>, hold: bool, reply: Sender<Result<Submitted, DeviceError>> },
    ReleaseHold { reply: Sender<Result<(), DeviceError>> },
    /// The notes draft (§17.6).
    Draft(crate::draft::DraftCall),
    /// `set_weather_place`, `set_reminder_leads` (§16, §17.12).
    Settings { change: SettingsChange, reply: Sender<Result<(), DeviceError>> },
    Shutdown { reply: Sender<Result<(), DeviceError>> },
    /// §18.1 step 7: the inactive identity directory.
    CreatePersist { new: Box<crate::create::Persist>, reply: Sender<Result<(), DeviceError>> },
    /// §18.1 step 2 for a folder source: the import's canonical bytes.
    GenesisBoard {
        source: crate::create::SourceArg,
        reply: Sender<Result<(Vec<u8>, taskdeck_core::legacy::ImportReport), DeviceError>>,
    },
    /// §18.7: the given (pending) board written as today's files.
    ExportLegacy {
        board: std::sync::Arc<taskdeck_core::board::BoardData>,
        target: std::path::PathBuf,
        reply: Sender<Result<(), DeviceError>>,
    },
    /// §18.1 step 9: the token durable in the pending identity.
    CreateToken { token: RelayToken, reply: Sender<Result<(), DeviceError>> },
    /// §18.1 steps 9 and 10: the token, the activation, the set-aside of
    /// §18.2 when `set_aside`, the reopen.
    CreateActivate { token: RelayToken, set_aside: bool, reply: Sender<Result<(), DeviceError>> },
    /// A create flow from this folder ended in this process (§18.1, fit f6-9).
    CreateFlowEnded,
    /// §18.6: a reset trust's close of the old board, checked and sent in
    /// one turn (`create::reset_close`).
    ResetClose { host: String, door: [u8; 5], genesis: Vec<u8>, reply: Sender<Result<crate::create::ResetClose, DeviceError>> },
    Pair(crate::pairing::PairCall),
    /// An operation (§17.7, §17.8): its ticket, or the engine's refusal.
    Op { op: taskdeck_sync::Operation, secret: Option<crate::ops::MoveSecret>, reply: Sender<Result<u64, DeviceError>> },
    /// A user action (§17.7).
    User { action: taskdeck_sync::UserAction, reply: Sender<Result<(), DeviceError>> },
    /// A platform event (§17.9).
    Platform { event: crate::ops::PlatformEvent, reply: Sender<Result<(), DeviceError>> },
    /// The identity flows (§17.2, §18.1, §18.4).
    Identity(crate::flows::IdentityCall),
    /// `set_own_picture`, `clear_own_picture`, `set_look_dials` (§17.12).
    Picture(crate::picture::PictureCall),
    /// The backup calls (§17.11).
    Backup(crate::backup::BackupCall),
    /// The recovery-key change's requests (§18.5).
    Recovery(crate::recovery_change::RecoveryCall),
}

/// A change of the per-device settings (§16).
pub(crate) enum SettingsChange {
    WeatherPlace(crate::WeatherSource, Option<taskdeck_core::board::Home>),
    ReminderLeads(taskdeck_core::reminders::ReminderDefaults),
    /// `set_look_dials` (§14.2, §16): `look`, each dial at most 100.
    Look(u8, u8),
    /// `ack_set_aside` (§18.2, §18.4): `set_aside` removed.
    AckSetAside,
}

/// Where a submit's answer goes.
pub(crate) type Responder = Box<dyn FnOnce(Result<Submitted, DeviceError>) + Send>;

/// A responder that sends on a channel.
pub(crate) fn responder(tx: Sender<Result<Submitted, DeviceError>>) -> Responder {
    Box::new(move |r| {
        let _ = tx.send(r);
    })
}

/// One input of the sync thread's channel.
pub(crate) enum Msg {
    Call(Call),
    Net(Back),
    Pair(PairNet),
    /// A `taskdeck-picture` thread's result (§14.3).
    Picture(crate::picture::PictureDone),
    /// A `taskdeck-calendars` or `taskdeck-weather` result (§13).
    Fetch(crate::fetchers::FetchDone),
    /// The backup thread's answer (§15).
    Backup(crate::backup::Done),
}

/// An answer the engine owes a waiting `submit`.
struct Waiting {
    reply: Responder,
    compiled: taskdeck_core::compile::Reply,
    /// An `add_subscription`: its id goes to `added_here` (§13.1.3).
    adds: bool,
}

/// Synced mode: the engine and its store.
pub(crate) struct Synced {
    pub(crate) engine: Eng,
    pub(crate) store: IdentityStore,
    pub(crate) minter: Option<IdMinter>,
    pub(crate) board: [u8; 16],
    pub(crate) dev: [u8; 16],
    /// The relay target of the latest `Connect`, else of `Loaded`.
    pub(crate) relay: Option<RelayTarget>,
    waiting: BTreeMap<u64, Waiting>,
    /// `own-picture.tdk` as last written (§14.3).
    pub(crate) own_picture: Option<crate::picture::Stored>,
    /// The overlay, as `overlay.tdk` holds it (§13.1).
    pub(crate) overlay: Overlay,
}

/// What the loop changed since the last publish.
#[derive(Default)]
pub(crate) struct Dirty {
    pub(crate) view: bool,
    pub(crate) status: bool,
    pub(crate) notices: bool,
    pub(crate) banners: bool,
    pub(crate) pairing: bool,
    pub(crate) overlay: bool,
    pub(crate) weather: bool,
    pub(crate) ops: bool,
    pub(crate) picture: bool,
    pub(crate) backup: bool,
}

/// How the sync thread starts.
pub(crate) struct Start {
    pub(crate) shared: Arc<Shared>,
    pub(crate) rx: Receiver<Msg>,
    pub(crate) net: Arc<Net>,
    pub(crate) clock: Clock,
    pub(crate) files: Arc<dyn FileLayer>,
    pub(crate) data_dir: PathBuf,
    pub(crate) key_store: Arc<dyn KeyStore>,
    pub(crate) build_id: String,
    pub(crate) zone: Arc<DeviceZone>,
    pub(crate) default_name: String,
    pub(crate) desktop: bool,
    pub(crate) opened: Option<Box<Opened>>,
    pub(crate) mode: Mode,
    pub(crate) identities: Vec<StoredIdentity>,
    pub(crate) lock: store::Lock,
    pub(crate) cloud: bool,
    /// The fetchers' configuration (§13).
    pub(crate) fetch: crate::fetch::Config,
}

pub(crate) struct Runtime {
    pub(crate) shared: Arc<Shared>,
    rx: Receiver<Msg>,
    pub(crate) net: Arc<Net>,
    pub(crate) clock: Clock,
    pub(crate) files: Arc<dyn FileLayer>,
    pub(crate) data_dir: PathBuf,
    pub(crate) key_store: Arc<dyn KeyStore>,
    build_id: String,
    pub(crate) zone: Arc<DeviceZone>,
    pub(crate) default_name: String,
    pub(crate) desktop: bool,
    local: VecDeque<Event<LogCommand>>,
    calls: VecDeque<Call>,
    events: VecDeque<Msg>,
    pub(crate) synced: Option<Box<Synced>>,
    /// Local-only mode: the board over the plain files (§9).
    pub(crate) plain: Option<Box<crate::local::LocalBoard>>,
    /// The notes draft (§17.6).
    pub(crate) draft: Option<crate::draft::DraftState>,
    pub(crate) pending_create: Option<IdentityStore>,
    /// Whether `sync/pending.tds` exists (§18.1): a create waits for
    /// `resume_create` or `abandon_create`; published as `create_pending()`.
    pub(crate) create_pending: bool,
    /// What `pending.tds` names (`pending_kind()`), with the identity it
    /// was read for.
    pub(crate) pending_kind: Option<crate::PendingKind>,
    pending_of: Option<([u8; 16], [u8; 16])>,
    pub(crate) pair: Pairing,
    pub(crate) mode: Mode,
    pub(crate) identities: Vec<StoredIdentity>,
    conn: u64,
    tick_at: Option<u64>,
    exiting: Option<(Sender<Result<(), DeviceError>>, std::time::Instant)>,
    exit: bool,
    pub(crate) dirty: Dirty,
    last_vv: u64,
    last_status: Option<Status>,
    next_ticket: u64,
    /// The relay address shown (§17.8), once known.
    pub(crate) relay_address: Option<String>,
    /// Replies sent after the turn's publish, so that a caller that reads
    /// the view after its call returned sees what the call changed.
    pub(crate) deferred: Vec<Deferred>,
    /// The data folder's lock, held for the runtime's life (§5.2).
    pub(crate) lock: store::Lock,
    pub(crate) cloud: bool,
    /// The running move whose create secret the transport holds (§17.8).
    pub(crate) move_ticket: Option<u64>,
    /// The latest `Notify(MoveCode)` and `Notify(MoveReport)` (§17.8 `move_status`).
    pub(crate) move_code: Option<String>,
    pub(crate) move_report: Option<(u64, bool)>,
    /// The `MoveCodeResult` of the current `handle` call (ENG-MOVE-008).
    pub(crate) move_code_result: Option<Result<(), &'static str>>,
    /// §17.9: `true` on desktops at `open`, `false` on Android (DEV-NET-017).
    pub(crate) foreground: bool,
    /// A re-pair's unsent commands, until resubmitted (§18.4).
    pub(crate) repair: Option<crate::ops::RePair>,
    pub(crate) repair_ticket: Option<u64>,
    /// The next `handle` call's writes are made as one (§18.4: a
    /// resubmit's records durable together or not at all).
    pub(crate) coalesce: bool,
    /// A create from this folder took its import and has not ended: local
    /// submits are refused (`device/create_in_progress`, fit f6-9).
    pub(crate) create_hold: bool,
    /// The picture calls waiting behind the running one (§17.12).
    pub(crate) picture_queue: VecDeque<crate::picture::PictureCall>,
    pub(crate) picture_job: Option<crate::picture::PictureJob>,
    /// The fetchers (§13).
    pub(crate) fetch: crate::fetchers::Fetchers,
    /// §17.9: a background run is going on (Android).
    pub(crate) background_run: bool,
    /// The backup schedule and its thread (§15).
    pub(crate) backup: crate::backup::Backups,
}

/// How long `shutdown` waits for the engine's `ReadyToExit` (§17.2: the
/// call returns within 10,000 ms).
const EXIT_WAIT: Duration = Duration::from_millis(8_000);

/// A reply waiting for the end of the turn.
pub(crate) type Deferred = Box<dyn FnOnce() + Send>;

/// A reply to send after the turn's publish.
pub(crate) fn later<T: Send + 'static>(tx: Sender<T>, v: T) -> Deferred {
    Box::new(move || {
        let _ = tx.send(v);
    })
}

pub(crate) fn err(code: &'static str) -> DeviceError {
    DeviceError { code, status: None, message: None }
}

/// What the sync thread reports to `open` (§17.2): the local-only import
/// report and the warnings of local-only loading.
pub(crate) struct Init {
    pub(crate) import: Option<taskdeck_core::legacy::ImportReport>,
    pub(crate) warnings: Vec<crate::OpenWarning>,
}

impl Runtime {
    /// Builds the runtime and, in synced mode, the engine; then hands
    /// `Start` to it (§8.1). In local-only mode it loads the plain files
    /// (§9.2).
    pub(crate) fn new(s: Start) -> Result<(Runtime, Init), DeviceError> {
        let mut rt = Runtime {
            shared: s.shared,
            rx: s.rx,
            net: s.net,
            clock: s.clock,
            files: s.files,
            data_dir: s.data_dir,
            key_store: s.key_store,
            build_id: s.build_id,
            zone: s.zone,
            default_name: s.default_name,
            desktop: s.desktop,
            local: VecDeque::new(),
            calls: VecDeque::new(),
            events: VecDeque::new(),
            synced: None,
            plain: None,
            draft: None,
            pending_create: None,
            create_pending: false,
            pending_kind: None,
            pending_of: None,
            pair: Pairing::Idle,
            mode: s.mode,
            identities: s.identities,
            conn: 0,
            tick_at: None,
            exiting: None,
            exit: false,
            dirty: Dirty { view: true, status: true, ..Dirty::default() },
            last_vv: 0,
            last_status: None,
            next_ticket: 1,
            relay_address: None,
            lock: s.lock,
            cloud: s.cloud,
            deferred: Vec::new(),
            move_ticket: None,
            move_code: None,
            move_report: None,
            move_code_result: None,
            foreground: s.desktop,
            repair: None,
            repair_ticket: None,
            coalesce: false,
            create_hold: false,
            picture_queue: VecDeque::new(),
            picture_job: None,
            fetch: crate::fetchers::Fetchers::new(s.fetch),
            background_run: false,
            backup: crate::backup::Backups::default(),
        };
        // §15.2: the first evaluation 300,000 ms after `open`.
        let mono = rt.clock.mono_ms();
        rt.backup.start(mono);
        let mut init = Init { import: None, warnings: Vec::new() };
        if let Some(o) = s.opened {
            rt.start_synced(*o)?;
        } else if rt.mode == Mode::LocalOnly {
            let now = rt.clock.wall_ms();
            let l = crate::local::open(rt.files.clone(), &rt.data_dir, now, rt.zone.zone(), &rt.default_name)?;
            rt.fetch.load(&l.board.feeds, None);
            rt.plain = Some(Box::new(l.board));
            init.import = Some(l.report);
            init.warnings = l.warnings;
            rt.dirty.overlay = true;
        }
        rt.refresh_create_pending();
        rt.publish();
        Ok((rt, init))
    }

    /// Reads whether `sync/pending.tds` exists (§18.1), after a call that
    /// may write or remove it; a change raises `Changes.status`. An
    /// unreadable one counts as pending, as `submit_local` counts it.
    pub(crate) fn refresh_create_pending(&mut self) {
        let named = store::read_pending(&*self.files, &self.data_dir);
        let now = named.as_ref().map_or(true, |p| p.is_some());
        if now != self.create_pending {
            self.create_pending = now;
            self.dirty.status = true;
        }
        // `pending_kind()`: step 7's `create_source`, read once per pending
        // identity (again while it could not be read).
        let unreadable = Some(crate::PendingKind::Unreadable);
        let kind = match named {
            Ok(None) => None,
            Err(_) => unreadable,
            Ok(Some(name)) if self.pending_of == Some(name) && self.pending_kind != unreadable => self.pending_kind,
            Ok(Some((board, dev))) => {
                let source = match self.pending_create.as_ref() {
                    Some(held) => Some(held.settings().create_source),
                    None => self.key_store.load(&board, &dev).ok().and_then(|l_d| {
                        let dir = store::identity_dir(&self.data_dir, &board, &dev);
                        IdentityStore::read_settings(self.files.clone(), &dir, board, dev, &l_d).ok().map(|s| s.create_source)
                    }),
                };
                self.pending_of = Some((board, dev));
                match source {
                    Some(Some(store::CreateSourceKind::CurrentBoard)) => Some(crate::PendingKind::Reset),
                    Some(Some(_)) => Some(crate::PendingKind::Create),
                    _ => unreadable,
                }
            }
        };
        if kind != self.pending_kind {
            self.pending_kind = kind;
            self.dirty.status = true;
        }
    }

    pub(crate) fn ticket(&mut self) -> u64 {
        let t = self.next_ticket;
        self.next_ticket += 1;
        t
    }

    /// Synced mode from an opened identity directory (device.md §5.4 step 6,
    /// §18.1 step 10, §18.3): the sealer from `identity.tdk` and
    /// `history.tdk`, a new engine, the transport configured, `Start`.
    pub(crate) fn start_synced(&mut self, mut opened: Opened) -> Result<(), DeviceError> {
        // §18.1 step 10: the identity is active, so nothing of its create waits.
        if opened.store.settings().create_source.is_some() {
            let mut settings = opened.store.settings().clone();
            settings.create_source = None;
            opened.store.write_settings(settings)?;
        }
        let sealer = opened.sealer()?;
        let keys = sealer.device_keys().ok_or_else(|| err("device/store_corrupt"))?;
        let board = sealer.board_id();
        let dev = keys.public().dev.0;
        let relay = match (&opened.loaded.meta, &opened.loaded.bootstrap) {
            (Some(m), _) => Some(m.relay.clone()),
            (None, Some(taskdeck_sync::Bootstrap::Genesis { relay, .. } | taskdeck_sync::Bootstrap::Join { relay, .. })) => {
                Some(relay.clone())
            }
            (None, None) => None,
        };
        let tokens = opened.store.settings().tokens.clone();
        let session = opened.loaded.session;
        // DEV-BUDGET-002: today's stored count plus 100.
        self.net.link().budget().load(opened.store.settings().requests(), self.clock.wall_ms());
        let minter = opened.store.minter();
        let Opened { store, loaded, draft, own_picture, overlay, weather, feeds, .. } = opened;
        self.fetch.load(&feeds, weather);
        let overlay = overlay.unwrap_or_default();
        let engine = Engine::new(CoreMachine::new(), sealer, Config {});
        self.relay_address =
            relay.as_ref().map(|r| crate::net::wire::address_text(&r.host, &board, &r.door));
        self.synced =
            Some(Box::new(Synced { engine, store, minter, board, dev, relay, waiting: BTreeMap::new(), own_picture, overlay }));
        self.dirty.weather = true;
        self.dirty.picture = true;
        self.mode = Mode::Synced;
        self.conn += 1;
        self.tick_at = None;
        self.net.submit(Job::Configure(Some(Box::new(NetConfig { board, dev, keys, tokens, session }))));
        self.identities = store::identities(&*self.files, &self.data_dir);
        self.dirty.view = true;
        self.dirty.status = true;
        self.dirty.overlay = true;
        self.plain = None;
        self.draft = None;
        self.feed(Event::Start(loaded));
        self.restore_draft(draft);
        self.resume_resubmit();
        // Tickets are unique across restarts: an operation or a pairing
        // record the engine resumes keeps the ticket it was given
        // (ENG-OPS-003), so new tickets start above it and above the clock.
        let wall = u64::try_from(self.clock.wall_ms()).unwrap_or(0).min((1 << 53) - (1 << 32));
        let resumed = self.synced.as_ref().map_or(0, |s| s.engine.status().ops.iter().map(|o| o.ticket).max().unwrap_or(0));
        self.next_ticket = self.next_ticket.max(wall).max(resumed + 1);
        Ok(())
    }

    /// The loop of §4.3 until `shutdown` ends it.
    pub(crate) fn run(mut self) {
        while !self.exit {
            self.turn();
        }
    }

    fn drain(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            self.queue(m);
        }
    }

    fn queue(&mut self, m: Msg) {
        match m {
            Msg::Call(c) => self.calls.push_back(c),
            other => self.events.push_back(other),
        }
    }

    /// One loop turn (§4.3): one input by the priority local, call, event
    /// (DEV-THREAD-004, DEV-THREAD-005); its effects; one publish.
    fn turn(&mut self) {
        self.drain();
        if let Some(ev) = self.local.pop_front() {
            self.feed(ev);
        } else if let Some(c) = self.calls.pop_front() {
            self.call(c);
        } else if let Some(m) = self.events.pop_front() {
            self.event(m);
        } else if self.tick_due() {
            self.tick_at = None;
            self.feed(Event::Tick);
        } else if self.pairing_due() {
            self.pairing_tick();
        } else if self.draft_due() {
            self.flush_due_draft();
        } else if self.fetch_due() {
        } else if self.backup_due() {
            self.backup_tick();
        } else {
            self.wait();
            return;
        }
        self.check_exit();
        self.pair_progress();
        self.check_draft();
        self.check_resubmit();
        self.follow_board();
        let published = self.publish();
        for reply in self.deferred.drain(..) {
            reply();
        }
        // DEV-NOTIFY-002: after the publish, with no lock held, once per turn.
        if published && let Some(w) = self.shared.waker() {
            w();
        }
    }

    /// The engine's next tick now (§17.9 `notify_resume`).
    pub(crate) fn tick_now(&mut self) {
        self.tick_at = Some(self.clock.mono_ms());
    }

    fn tick_due(&self) -> bool {
        self.synced.is_some() && self.tick_at.is_some_and(|t| self.clock.mono_ms() >= t)
    }

    /// Waits on the channel until the next deadline: the tick, a pairing
    /// timer, or the end of a shutdown. An injected clock is looked at every
    /// 10 ms (DEV-RUN-002 asks for at most 50 ms).
    fn wait(&mut self) {
        let now = self.clock.mono_ms();
        let mut until: Option<u64> = self.tick_at;
        if let Some(p) = self.pair.next_due() {
            until = Some(until.map_or(p, |t| t.min(p)));
        }
        if let Some(p) = self.draft_next_due() {
            until = Some(until.map_or(p, |t| t.min(p)));
        }
        if let Some(p) = self.fetch_next_due() {
            until = Some(until.map_or(p, |t| t.min(p)));
        }
        if let Some(p) = self.backup_next_due() {
            until = Some(until.map_or(p, |t| t.min(p)));
        }
        let mut d = until.map_or(Duration::from_millis(1_000), |t| Duration::from_millis(t.saturating_sub(now).min(1_000)));
        if self.clock.injected() || self.exiting.is_some() {
            d = d.min(Duration::from_millis(10));
        }
        match self.rx.recv_timeout(d) {
            Ok(m) => self.queue(m),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                // Every facade handle is gone: stop as `shutdown` would.
                if self.exiting.is_none() {
                    self.begin_exit(None);
                }
            }
        }
        self.check_exit();
    }

    // ------------------------------------------------------------ the engine

    pub(crate) fn feed(&mut self, event: Event<LogCommand>) {
        let Some(s) = self.synced.as_mut() else { return };
        let input = Input { wall_ms: self.clock.wall_ms(), mono_ms: self.clock.mono_ms(), event };
        let fx = s.engine.handle(input);
        self.perform(fx);
    }

    /// Writes `ops` and answers each of `ids` (§8.2).
    fn persist(&mut self, ids: &[u64], ops: &[PersistOp]) {
        let Some(s) = self.synced.as_mut() else { return };
        let history = s.engine.sealer().history();
        // The relay address follows `Meta.relay` once it is durable: a move
        // (`engine.md` §28.3 stage 5) or a followed move code changes it
        // (finding f7-2).
        let meta_relay = ops.iter().rev().find_map(|o| match o {
            PersistOp::WriteMeta(m) => Some(m.relay.clone()),
            _ => None,
        });
        match s.store.persist(ops, &history) {
            Ok(()) => {
                if let Some(r) = meta_relay {
                    let board = s.board;
                    self.relay_address = Some(crate::net::wire::address_text(&r.host, &board, &r.door));
                    s.relay = Some(r);
                    self.dirty.status = true;
                }
                for id in ids {
                    self.local.push_back(Event::Persisted { id: *id });
                }
            }
            Err(_) => {
                for id in ids {
                    self.local.push_back(Event::PersistFailed { id: *id });
                }
            }
        }
    }

    /// The effects of one `handle` call (§8.2), in emission order. Under
    /// `coalesce`, every write of the call is made at the first one's place,
    /// as one, adjacent outbox operations in one append (§18.4).
    fn perform(&mut self, mut effects: Vec<Effect>) {
        if std::mem::take(&mut self.coalesce) {
            let mut ids = Vec::new();
            let mut all: Vec<PersistOp> = Vec::new();
            let mut first = None;
            let mut rest = Vec::with_capacity(effects.len());
            for fx in effects {
                match fx {
                    Effect::Persist { id, ops } => {
                        first.get_or_insert(rest.len());
                        ids.push(id);
                        for op in ops {
                            match (all.last_mut(), op) {
                                (Some(PersistOp::Outbox(a)), PersistOp::Outbox(b)) => a.extend(b),
                                (_, op) => all.push(op),
                            }
                        }
                    }
                    other => rest.push(other),
                }
            }
            if let Some(at) = first {
                let after = rest.split_off(at);
                self.perform(rest);
                self.persist(&ids, &all);
                self.perform(after);
                return;
            }
            effects = rest;
        }
        for fx in effects {
            let Some(s) = self.synced.as_mut() else { return };
            match fx {
                Effect::Persist { id, ops } => self.persist(&[id], &ops),
                Effect::ReadLog { req, from, to } => {
                    let result = s.store.read_log(from, to);
                    self.local.push_back(Event::LocalRead { req, result });
                }
                Effect::ReadBase { req, seq } => {
                    let (result, _quarantined) = s.store.read_base(seq, self.clock.wall_ms());
                    self.local.push_back(Event::LocalRead { req, result });
                }
                Effect::Connect { relay } => {
                    self.conn += 1;
                    s.relay = Some(relay.clone());
                    let conn = self.conn;
                    // §10.3 case 4: a revoked engine's `Connect` logs in.
                    let revoked = s.engine.status().stops.iter().any(|x| matches!(x.kind, taskdeck_sync::StopKind::Revoked { .. }));
                    self.net.submit(Job::Revoked(revoked));
                    self.net.submit(Job::Effect { conn, effect: Effect::Connect { relay } });
                }
                Effect::Disconnect => {
                    // The socket closes; answers of requests already sent
                    // are discarded (§10.5).
                    let conn = self.conn;
                    self.net.submit(Job::Effect { conn, effect: Effect::Disconnect });
                    self.conn += 1;
                }
                e @ (Effect::Hello | Effect::Read { .. } | Effect::Append { .. } | Effect::Admin { .. } | Effect::Blob { .. }) => {
                    let conn = self.conn;
                    self.net.submit(Job::Effect { conn, effect: e });
                }
                Effect::ScheduleTick { at_mono_ms } => self.tick_at = Some(at_mono_ms),
                Effect::Notify(n) => self.notify(n),
            }
        }
    }

    /// §8.4.
    fn notify(&mut self, n: Notification) {
        match n {
            Notification::Enqueued { ticket, entry_id, provisional_seq } => {
                if let Some(e) = entry_id {
                    self.draft_enqueued(ticket, e);
                }
                let Some(s) = self.synced.as_mut() else { return };
                if let Some(w) = s.waiting.remove(&ticket) {
                    let view_version = s.engine.view_version();
                    let added = if w.adds { w.compiled.id } else { None };
                    let r = Ok(Submitted { reply: w.compiled, entry_id, provisional_seq, view_version });
                    let f = w.reply;
                    self.deferred.push(Box::new(move || f(r)));
                    if let Some(id) = added {
                        self.added_here(id);
                    }
                }
            }
            Notification::EnqueueRefused { ticket, code } => {
                self.draft_refused(ticket);
                if let Some(w) = self.synced.as_mut().and_then(|s| s.waiting.remove(&ticket)) {
                    let f = w.reply;
                    self.deferred.push(Box::new(move || f(Err(err(code)))));
                }
            }
            Notification::ViewChanged { .. } => self.dirty.view = true,
            Notification::StatusChanged | Notification::AlarmRaised { .. } | Notification::ReplaceReady { .. } => {
                self.dirty.status = true
            }
            Notification::OpProgress { .. } => {
                self.dirty.ops = true;
                self.dirty.status = true;
            }
            Notification::OpDone { ticket, result } => self.op_done(ticket, result),
            Notification::MoveCode { text } => {
                self.move_code = Some(text);
                self.dirty.status = true;
            }
            Notification::MoveReport { carried_through, old_relay_answered } => {
                self.move_report = Some((carried_through, old_relay_answered));
                self.dirty.status = true;
            }
            Notification::MoveCodeResult { result } => self.move_code_result = Some(result),
            Notification::Unsent { commands, from_device_no, origin_state } => {
                self.unsent(commands, from_device_no, origin_state);
            }
            Notification::ResubmitReport { ticket, .. } => self.resubmit_report(ticket),
            Notification::NoticesAdded { .. } => self.dirty.notices = true,
            Notification::BannersChanged => self.dirty.banners = true,
            Notification::PairRegistered { ticket, head, snapshot, added_seq } => {
                self.pair_registered(ticket, head, snapshot, added_seq);
            }
            Notification::PairFailed { ticket, code } => self.pair_failed(ticket, code),
            // The shared picture was removed by the owner (plan §3.5, device.md
            // §8.4): a re-upload changes nothing and shows nothing.
            Notification::ReuploadPicture { .. } => {}
            Notification::RecoveryKeyChanged { key_fp } => self.recovery_key_changed(key_fp),
            Notification::PurgeBackups { before_ms } => self.purge_backups(before_ms),
            Notification::ReadyToExit
                if self.exiting.is_some() => {
                    self.exit_now(Ok(()));
                }
            _ => {}
        }
    }

    // ------------------------------------------------------------ inputs

    fn event(&mut self, m: Msg) {
        match m {
            Msg::Net(Back::Event { conn, event }) => {
                if conn == self.conn {
                    self.feed(*event);
                }
            }
            Msg::Net(Back::StoreToken { token, ack }) => {
                let ok = match self.synced.as_mut() {
                    Some(s) => {
                        let mut settings = s.store.settings().clone();
                        settings.put_token(token);
                        s.store.write_settings(settings).is_ok()
                    }
                    None => false,
                };
                let _ = ack.send(ok);
            }
            Msg::Net(Back::RegisterToken { dev, token }) => self.pair.register_token(dev, token),
            Msg::Net(Back::Requests { day, count }) => self.write_requests(Some((day, count))),
            Msg::Net(Back::Slot { tid }) => self.pair.slot_notice(tid),
            Msg::Net(Back::ReadToken { epoch, result }) => self.read_token_back(epoch, result),
            Msg::Backup(done) => self.backup_done(done),
            Msg::Pair(p) => self.pair_net(p),
            Msg::Picture(done) => self.picture_done(done),
            Msg::Fetch(done) => self.fetch_done(done),
            Msg::Call(c) => self.call(c),
        }
    }

    fn call(&mut self, c: Call) {
        if self.exiting.is_some() {
            refuse(c, err("device/closed"));
            return;
        }
        match c {
            Call::Submit { intent, hold, reply } => self.submit(&intent, hold, false, responder(reply)),
            Call::ReleaseHold { reply } => {
                if self.synced.is_some() {
                    self.feed(Event::ReleaseHold);
                }
                self.deferred.push(later(reply, Ok(())));
            }
            Call::Draft(d) => self.draft_call(d),
            Call::Settings { change, reply } => {
                let r = self.change_settings(change);
                self.deferred.push(later(reply, r));
            }
            Call::Shutdown { reply } => self.begin_exit(Some(reply)),
            Call::CreatePersist { new, reply } => {
                let r = crate::create::persist(self, *new);
                self.refresh_create_pending();
                self.deferred.push(later(reply, r));
            }
            Call::GenesisBoard { source, reply } => {
                let r = crate::create::genesis_board(self, &source);
                if r.is_ok() && matches!(source, crate::create::SourceArg::ThisFolder) {
                    self.create_hold = true;
                }
                self.deferred.push(later(reply, r));
            }
            Call::ExportLegacy { board, target, reply } => {
                let r = crate::local::export_legacy(&*self.files, &self.data_dir, &target, &board, self.zone.zone());
                self.deferred.push(later(reply, r));
            }
            Call::CreateToken { token, reply } => {
                let r = crate::create::save_token(self, token);
                self.deferred.push(later(reply, r));
            }
            Call::CreateFlowEnded => self.create_hold = false,
            Call::ResetClose { host, door, genesis, reply } => {
                let r = crate::create::reset_close(self, &host, door, &genesis);
                self.deferred.push(later(reply, r));
            }
            Call::CreateActivate { token, set_aside, reply } => {
                let r = crate::create::activate(self, token, set_aside);
                self.refresh_create_pending();
                self.deferred.push(later(reply, r));
            }
            Call::Pair(p) => self.pair_call(p),
            Call::Op { op, secret, reply } => self.op_call(op, secret, reply),
            Call::User { action, reply } => self.user_call(action, reply),
            Call::Platform { event, reply } => self.platform_call(event, reply),
            Call::Identity(c) => self.identity_call(c),
            Call::Picture(c) => self.picture_call(c),
            Call::Backup(c) => self.backup_call(c),
            Call::Recovery(c) => self.recovery_call(c),
        }
    }

    /// `submit` (§17.4): in synced mode compile against the engine's
    /// pending view with the device zone, clock and minter, and `Enqueue` in
    /// the same turn (DEV-FACADE-001), the reply waiting for `Enqueued`; a
    /// `set_notes` becomes the notes draft first (DEV-FACADE-008). In
    /// local-only mode §9.3. `from_draft` marks a flush of the draft.
    pub(crate) fn submit(&mut self, intent: &Intent, hold: bool, from_draft: bool, reply: Responder) {
        if self.plain.is_some() {
            self.submit_local(intent, from_draft, reply);
            return;
        }
        // §18.6: while a pending reset closes the board it replaces, an edit
        // would go behind the `Fence`, onto neither board: refused.
        if crate::create::reset_closing(self) {
            let e = err("device/create_in_progress");
            self.deferred.push(Box::new(move || reply(Err(e))));
            return;
        }
        let ticket = self.ticket();
        match self.compile_synced(intent, hold, from_draft, ticket) {
            Ok(Some(enqueue)) => {
                if let Some(s) = self.synced.as_mut() {
                    let adds = matches!(intent, Intent::AddSubscription { .. });
                    s.waiting.insert(ticket, Waiting { reply, compiled: enqueue.1, adds });
                }
                self.feed(enqueue.0);
            }
            Ok(None) => {}
            Err(r) => self.deferred.push(Box::new(move || reply(r))),
        }
    }

    /// The synced half of `submit`: the `Enqueue` and the compiled reply,
    /// or the answer to give at once (`Err`: a refusal, or a success with no
    /// command).
    #[allow(clippy::type_complexity)]
    fn compile_synced(
        &mut self,
        intent: &Intent,
        hold: bool,
        from_draft: bool,
        ticket: u64,
    ) -> Result<Option<(Event<LogCommand>, taskdeck_core::compile::Reply)>, Result<Submitted, DeviceError>> {
        let wall = self.clock.wall_ms();
        let s = self.synced.as_mut().ok_or(Err(err("device/wrong_mode")))?;
        let device_no = s.engine.device_no().ok_or(Err(err("engine/not_joined")))?;
        let now = Instant::from_at_ms(wall).ok_or(Err(err("device/record_range")))?;
        let mut minter = match s.minter {
            Some(m) if m.device_no == device_no => m,
            _ => IdMinter::new(device_no),
        };
        let compiled = {
            let overlay = &s.overlay;
            let cx = CompileCtx { view: s.engine.view(), zone: self.zone.zone(), now, device_no, overlay };
            compile(intent, &cx, &mut minter)
        };
        let compiled = match compiled {
            Ok(c) => c,
            Err(e) => {
                if from_draft && e.code == "core/notes_stale" {
                    self.draft_stale();
                }
                return Err(Err(DeviceError { code: e.code, status: Some(e.status), message: Some(e.message) }));
            }
        };
        let Some(command) = compiled.command else {
            let view_version = s.engine.view_version();
            return Err(Ok(Submitted { reply: compiled.reply, entry_id: None, provisional_seq: None, view_version }));
        };
        if let LogCommand::SetNotes { text, base } = &command {
            // DEV-FACADE-008: the draft, durable, before the Enqueue.
            self.draft_from_submit(text, *base, wall, ticket).map_err(Err)?;
        }
        let s = self.synced.as_mut().ok_or(Err(err("device/wrong_mode")))?;
        s.minter = Some(minter);
        let origin_state = CoreMachine::origin_state(&minter);
        Ok(Some((Event::Enqueue { ticket, command, at_ms: wall, origin_state, hold }, compiled.reply)))
    }

    /// `submit` in local-only mode (§9.3): the reply after the writes.
    fn submit_local(&mut self, intent: &Intent, from_draft: bool, reply: Responder) {
        // fit f6-9: what a create from this folder sets aside at its end is
        // the import it took; an edit made meanwhile would be in neither the
        // new board nor shown. Refused until the flow ends or is abandoned,
        // and while an interrupted create waits for `resume_create`.
        if self.create_hold || store::read_pending(&*self.files, &self.data_dir).map_or(true, |p| p.is_some()) {
            let e = err("device/create_in_progress");
            self.deferred.push(Box::new(move || reply(Err(e))));
            return;
        }
        let wall = self.clock.wall_ms();
        let Some(p) = self.plain.as_mut() else { return };
        let overlay_before = p.overlay.digest();
        let status_before = p.overlay.status.len();
        let r = p.submit(intent, self.zone.zone(), wall);
        let view_version = p.version();
        if matches!(r, Ok((_, true))) {
            self.dirty.view = true;
            if p.overlay.digest() != overlay_before || p.overlay.status.len() != status_before {
                self.dirty.overlay = true;
            }
        }
        if from_draft {
            self.draft_local_done(r.is_ok());
        }
        if let (Ok((reply, true)), Intent::AddSubscription { .. }) = (&r, intent)
            && let Some(id) = reply.id
        {
            self.added_here(id);
        }
        let r = r.map(|(reply, _)| Submitted { reply, entry_id: None, provisional_seq: None, view_version });
        self.deferred.push(Box::new(move || reply(r)));
    }

    /// `set_weather_place`, `set_reminder_leads` (§16, §17.12): `device.tdk`
    /// in synced mode, `device.json` in local-only mode.
    pub(crate) fn change_settings(&mut self, change: SettingsChange) -> Result<(), DeviceError> {
        use serde_json::{Value, json};
        let mut settings = match (&self.synced, &self.plain) {
            (Some(s), _) => s.store.settings().clone(),
            (None, Some(p)) => p.settings.clone(),
            _ => return Err(err("device/wrong_mode")),
        };
        match change {
            SettingsChange::WeatherPlace(crate::WeatherSource::Home, _) => {
                settings.other.remove("weather_source");
                settings.other.remove("own_place");
            }
            SettingsChange::WeatherPlace(crate::WeatherSource::Own, place) => {
                let place = place
                    .filter(|h| (-9_000..=9_000).contains(&h.lat) && (-18_000..=18_000).contains(&h.lon))
                    .ok_or_else(|| err("device/bad_place"))?;
                settings.other.insert("weather_source".into(), Value::String("own".into()));
                settings.other.insert("own_place".into(), json!({"lat": place.lat, "lon": place.lon}));
            }
            SettingsChange::Look(blur, light) => {
                let (blur, light) = (blur.min(100), light.min(100));
                if (blur, light) == crate::picture::DEFAULT_DIALS {
                    settings.other.remove("look");
                } else {
                    settings.other.insert("look".into(), json!({"blur": blur, "light": light}));
                }
            }
            SettingsChange::AckSetAside => {
                if settings.set_aside.is_none() {
                    return Ok(());
                }
                settings.set_aside = None;
            }
            SettingsChange::ReminderLeads(l) => {
                let clamp = |m: u32| m.min(1_440);
                let (event, block, due) = (clamp(l.event_lead_minutes), clamp(l.block_lead_minutes), clamp(l.due_lead_minutes));
                if (event, block, due) == (10, 0, 0) {
                    settings.other.remove("reminders");
                } else {
                    settings.other.insert("reminders".into(), json!({"block": block, "due": due, "event": event}));
                }
            }
        }
        match (self.synced.as_mut(), self.plain.as_mut()) {
            (Some(s), _) => s.store.write_settings(settings)?,
            (None, Some(p)) => p.write_settings(settings)?,
            _ => return Err(err("device/wrong_mode")),
        }
        self.dirty.view = true;
        Ok(())
    }

    // ------------------------------------------------------------ shutdown (§17.2)

    fn begin_exit(&mut self, reply: Option<Sender<Result<(), DeviceError>>>) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let reply = reply.unwrap_or(tx);
        self.exiting = Some((reply, std::time::Instant::now()));
        self.pair.cancel_all();
        // §10.8: the request count is written at `shutdown`.
        self.write_requests(None);
        // §17.2: the notes draft is flushed before the engine's shutdown.
        self.flush_draft_at_exit();
        if self.synced.is_some() {
            // Behind the flush's `Persisted`, which the local queue holds.
            self.local.push_back(Event::Shutdown);
        } else {
            self.exit_now(Ok(()));
        }
    }

    /// Writes the request count `(utc_day, count)` (or today's, when
    /// `None`) to `device.tdk` (§10.8). Before an identity exists the count
    /// stays in memory (fit.md t1-1).
    fn write_requests(&mut self, at: Option<(i64, u32)>) {
        let (day, count) = match at {
            Some(a) => a,
            None => self.net.link().budget().snapshot(self.clock.wall_ms()),
        };
        let Some(s) = self.synced.as_mut() else { return };
        let Ok(day) = u64::try_from(day) else { return };
        if s.store.settings().requests() == Some((day, count)) {
            return;
        }
        let mut settings = s.store.settings().clone();
        settings.set_requests(day, count);
        let _ = s.store.write_settings(settings);
    }

    /// Local events the engine has not had yet (its replay at `Start`).
    pub(crate) fn local_busy(&self) -> bool {
        !self.local.is_empty()
    }

    pub(crate) fn exiting(&self) -> bool {
        self.exiting.is_some()
    }

    fn check_exit(&mut self) {
        if let Some((_, since)) = &self.exiting
            && since.elapsed() >= EXIT_WAIT && self.local.is_empty() {
                self.exit_now(Err(err("device/shutdown_timeout")));
            }
    }

    fn exit_now(&mut self, r: Result<(), DeviceError>) {
        // The local queue holds the `Persisted` of the final writes: they are
        // durable already; nothing more is handed to the engine.
        if let Some((reply, _)) = self.exiting.take() {
            self.exit = true;
            self.picture_stop();
            self.fetch_stop();
            self.backup_stop();
            self.publish();
            let _ = reply.send(r);
        }
    }

    // ------------------------------------------------------------ the published view (§4.4)

    pub(crate) fn mark_pairing(&mut self) {
        self.dirty.pairing = true;
    }

    pub(crate) fn mark_mode(&mut self) {
        self.dirty.view = true;
        self.dirty.status = true;
    }

    /// The time of the last sync outlives the process (android finding a-1):
    /// the engine keeps `last_synced_ms` in its session only, so the device
    /// keeps it in `device.tdk` (written when it moved by a minute or more,
    /// so that a 30,000 ms poll does not write each time) and serves the
    /// stored one in `status()` until the engine has a newer one.
    fn keep_last_synced(&mut self, status: &mut Option<taskdeck_sync::Status>) {
        const STEP_MS: i64 = 60_000;
        let (Some(s), Some(st)) = (self.synced.as_mut(), status.as_mut()) else { return };
        let stored = s.store.settings().last_synced_ms.and_then(|t| i64::try_from(t).ok());
        match (st.last_synced_ms, stored) {
            (Some(t), stored) if stored.is_none_or(|k| t >= k.saturating_add(STEP_MS)) => {
                if let Ok(v) = u64::try_from(t) {
                    let mut settings = s.store.settings().clone();
                    settings.last_synced_ms = Some(v);
                    let _ = s.store.write_settings(settings);
                }
            }
            (None, Some(k)) => st.last_synced_ms = Some(k),
            _ => {}
        }
    }

    /// Publishes a new view when the turn changed what it shows, and raises
    /// the counters (DEV-THREAD-007, DEV-NOTIFY-001). Returns whether it
    /// published.
    pub(crate) fn publish(&mut self) -> bool {
        let mut status = self.synced.as_ref().map(|s| s.engine.status());
        self.keep_last_synced(&mut status);
        if let Some(s) = self.synced.as_ref()
            && s.engine.view_version() != self.last_vv {
                self.dirty.view = true;
            }
        if status != self.last_status {
            self.dirty.status = true;
        }
        // The backup status reads the engine's status, the membership and
        // `device.tdk`: recomputed when any of them may have changed.
        let recompute = self.dirty.backup || self.dirty.status;
        let backup = self.backup_published(recompute);
        let d = std::mem::take(&mut self.dirty);
        if !(d.view || d.status || d.notices || d.banners || d.pairing || d.overlay || d.weather || d.ops || d.picture || d.backup) {
            return false;
        }
        let sm = CoreMachine::new();
        let old = self.shared.view();
        let mut p = Published::empty(self.mode, self.zone.clone());
        match (self.synced.as_ref(), self.plain.as_ref()) {
            (Some(s), _) => {
                let (c, _) = s.engine.confirmed();
                let bytes = sm.canonical_bytes(c);
                let hash = taskdeck_sync::state_hash(1, &sm.board_hash(c), &s.engine.membership_bytes());
                p.board = if d.view || old.version != s.engine.view_version() || old.mode != Mode::Synced {
                    Arc::new(s.engine.view().clone())
                } else {
                    old.board.clone()
                };
                p.version = s.engine.view_version();
                p.confirmed = Some((bytes, hash));
                p.pending = s.engine.pending();
                p.notices = if d.notices || old.mode != Mode::Synced || d.view {
                    crate::draft::notice_views(&s.engine.notices())
                } else {
                    old.notices.clone()
                };
                crate::draft::settings_into(&mut p, s.store.settings());
                p.device_name = s.store.settings().device_name.clone();
                p.set_aside.clone_from(&s.store.settings().set_aside);
                p.picture.clone_from(&s.own_picture);
                p.overlay = if d.overlay || old.mode != Mode::Synced { Arc::new(s.overlay.clone()) } else { old.overlay.clone() };
                p.purge_preview = s.engine.purge_preview();
                p.restore_targets = s.engine.restore_targets();
            }
            (None, Some(l)) => {
                p.board = if d.view || old.mode != Mode::LocalOnly { Arc::new(l.board.clone()) } else { old.board.clone() };
                p.version = l.version();
                p.overlay = if d.overlay || old.mode != Mode::LocalOnly { Arc::new(l.overlay.clone()) } else { old.overlay.clone() };
                crate::draft::settings_into(&mut p, &l.settings);
                p.device_name = l.settings.device_name.clone();
            }
            (None, None) => {
                p.device_name = self.default_name.clone();
            }
        }
        if let Some(b) = self.synced.as_ref().map(|s| s.engine.view()).or(self.plain.as_ref().map(|l| &l.board)) {
            p.overlay_fetched = self
                .fetch
                .last_good
                .iter()
                .filter(|(id, _)| b.subscriptions.iter().any(|s| s.id == **id))
                .map(|(id, ms)| (*id, *ms))
                .collect();
            p.weather.clone_from(&self.fetch.weather);
        }
        if self.pending_create.is_some() && self.synced.is_none() {
            p.device_name = self.default_name.clone();
        }
        p.create_pending = self.create_pending;
        p.pending_kind = self.pending_kind;
        self.last_vv = p.version;
        self.last_status.clone_from(&status);
        p.status = status;
        p.pairing = self.pair.state();
        p.relay_address = self.relay_address.clone();
        p.identities = self.identities.clone();
        p.move_code.clone_from(&self.move_code);
        p.move_report = self.move_report;
        p.backup = backup;
        p.backup_destinations = self.synced.as_ref().map(|s| crate::backup::Record::read(s.store.settings()).destinations).unwrap_or_default();
        (p.draft, p.merge) = crate::draft::published(self.draft.as_ref(), &p.board);
        match self.shared.published.lock() {
            Ok(mut g) => *g = Arc::new(p),
            Err(poisoned) => *poisoned.into_inner() = Arc::new(p),
        }
        let mut c = match self.shared.changes.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        c.any += 1;
        if d.view {
            c.view += 1;
        }
        if d.status {
            c.status += 1;
        }
        if d.notices {
            c.notices += 1;
        }
        if d.banners {
            c.banners += 1;
        }
        if d.pairing {
            c.pairing += 1;
        }
        if d.overlay {
            c.overlay += 1;
        }
        if d.weather {
            c.weather += 1;
        }
        if d.ops {
            c.ops += 1;
        }
        if d.picture {
            c.picture += 1;
        }
        if d.backup {
            c.backup += 1;
        }
        drop(c);
        self.shared.changed.notify_all();
        true
    }

    pub(crate) fn wall_ms(&self) -> i64 {
        self.clock.wall_ms()
    }

    pub(crate) fn mono_ms(&self) -> u64 {
        self.clock.mono_ms()
    }

    pub(crate) fn sync_sender(&self) -> Option<Sender<Msg>> {
        self.net.inner.lock().ok().and_then(|g| g.to_sync.clone())
    }

    pub(crate) fn build_id(&self) -> &str {
        &self.build_id
    }
}

/// Answers a call refused before it ran.
fn refuse(c: Call, e: DeviceError) {
    match c {
        Call::Submit { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::ReleaseHold { reply } | Call::Settings { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::Draft(d) => d.refuse(e),
        Call::Shutdown { reply }
        | Call::CreatePersist { reply, .. }
        | Call::CreateToken { reply, .. }
        | Call::CreateActivate { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::GenesisBoard { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::CreateFlowEnded => {}
        Call::ResetClose { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::ExportLegacy { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::Pair(p) => p.refuse(e),
        Call::Op { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::User { reply, .. } | Call::Platform { reply, .. } => {
            let _ = reply.send(Err(e));
        }
        Call::Identity(c) => c.refuse(e),
        Call::Picture(c) => c.refuse(e),
        Call::Backup(c) => c.refuse(e),
        Call::Recovery(c) => c.refuse(e),
    }
}

/// The waiting caller's side of a call (§4.5): sends it, blocks for the reply.
pub(crate) fn ask<T>(tx: &Mutex<Option<Sender<Msg>>>, make: impl FnOnce(Sender<T>) -> Call) -> Result<T, DeviceError> {
    let (reply, wait) = std::sync::mpsc::channel();
    let sent = match tx.lock() {
        Ok(g) => g.as_ref().is_some_and(|t| t.send(Msg::Call(make(reply))).is_ok()),
        Err(_) => false,
    };
    if !sent {
        return Err(err("device/closed"));
    }
    wait.recv().map_err(|_| err("device/closed"))
}

/// Zeroizing helper for tokens handed over as strings.
pub(crate) fn token_string(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_string())
}

/// `pairing_due` and `pairing_tick` live in `pairing`.
impl Runtime {
    fn pairing_due(&self) -> bool {
        self.pair.next_due().is_some_and(|t| self.clock.mono_ms() >= t)
    }
}

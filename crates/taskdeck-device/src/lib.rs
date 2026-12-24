//! `taskdeck-device`: the device runtime. The sealed store, the transport, the
//! key stores, the fetchers, blobs, backup scheduling, the facade, and the
//! adapters that implement `taskdeck_sync::StateMachine` over `taskdeck-core`
//! and `taskdeck_sync::Sealer` over `taskdeck-seal` (decision D6).
//!
//! Spec: `docs/sync/spec/device.md`. Owner: stage `device` (SYNC_PLAN.md §4).
//! Created as a shell by stage `foundation`; the skeleton types come from the
//! spec's Public API (§25). Every body is `unimplemented!()` until stage
//! `device` fills it: `grep -rn 'unimplemented!()' crates/taskdeck-device`
//! lists what is left.
//!
//! `unsafe` is denied: the device stage allows it in `platform::windows` alone
//! (DEV-GEN-001): `MoveFileExW` and DPAPI, each block with its `// SAFETY:`.
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
// Skeleton (task 4): the bodies are `unimplemented!()`, so the parameters the
// spec names and the private fields of the opaque types are not read yet.
// The owning stage removes this.
#![allow(unused_variables, dead_code)]

// Declared for the stage that fills this crate: each dependency is named once
// so that it is resolved and compiled now, and a wrong feature set fails today
// rather than in wave 1.
use base64 as _;
use flate2 as _;
use serde_json as _;
use subtle as _;
use taskdeck_core as _;
use taskdeck_seal as _;
use taskdeck_sync as _;
use url as _;
use zeroize as _;
const _: () = {
    #[allow(dead_code)] // never built: it only proves the derives compile
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Declared(chrono::DateTime<chrono::FixedOffset>);
    // `clock`: the device reads the clock and the local zone.
    let _ = chrono::Local::now;
    let _ = <sha2::Sha256 as sha2::Digest>::new;
    // `jpeg` and `png`.
    let _ = image::ImageFormat::Jpeg;
    let _ = image::codecs::jpeg::JpegEncoder::<Vec<u8>>::new_with_quality;
    let _ = image::codecs::png::PngDecoder::<std::io::Cursor<Vec<u8>>>::new;
    // The ring provider, and TLS 1.2 next to 1.3.
    let _ = rustls::crypto::ring::default_provider;
    let _ = &rustls::version::TLS12;
    #[cfg(not(target_os = "android"))]
    let _ = rustls_platform_verifier::Verifier::new;
    // ureq over rustls, with the platform verifier off Android.
    #[cfg(not(target_os = "android"))]
    let _ = ureq::tls::RootCerts::PlatformVerifier;
    let _ = ureq::tls::TlsProvider::Rustls;
    // The client handshake over the device's own rustls stream.
    let _ = tungstenite::client::client::<
        rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>,
        tungstenite::handshake::client::Request,
    >;
};
#[cfg(windows)]
const _: () = {
    let _ = windows::Win32::Security::Cryptography::CryptProtectData::<windows::core::PCWSTR>;
    let _ = windows::Win32::Security::Cryptography::CryptUnprotectData;
    let _ = windows::Win32::Foundation::LocalFree;
    let _ = windows::Win32::Storage::FileSystem::MoveFileExW::<windows::core::PCWSTR, windows::core::PCWSTR>;
};
#[cfg(target_os = "macos")]
const _: () = {
    let _ = security_framework::passwords::get_generic_password;
};

mod backup;
mod create;
mod draft;
mod local;
/// `taskdeck-devicectl`'s protocol (device.md §19); test-only.
#[cfg(feature = "test-trust")]
#[doc(hidden)]
pub mod ctl;
mod fetch;
mod fetchers;
mod flows;
mod net;
mod ops;
mod pairing;
mod picture;
mod platform;
pub mod recovery_online;
mod recovery_change;
mod release_key;
mod runtime;
pub mod store;
mod strict_json;
pub mod unwind;

// ---------- opening (§5, §17.2)

/// The facade: one open data folder (device.md §17.2, §4.5).
#[derive(Clone)]
pub struct Device {
    inner: std::sync::Arc<Inner>,
}

/// What a `Device` shares between its clones (device.md §4.5).
pub(crate) struct Inner {
    pub(crate) shared: std::sync::Arc<runtime::Shared>,
    /// The sync thread's channel; `None` once shut down.
    pub(crate) tx: std::sync::Mutex<Option<std::sync::mpsc::Sender<runtime::Msg>>>,
    sync: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
    pub(crate) net: std::sync::Arc<runtime::Net>,
    pub(crate) clock: runtime::Clock,
    /// devicectl's `linux` counts as a desktop (device.md §19.1).
    pub(crate) desktop: bool,
    /// The data folder is a cloud-synced one (device.md §5.3): no board is made in it.
    pub(crate) cloud: bool,
    android_api: Option<u32>,
    /// The canonical data folder held in this process (DEV-THREAD-009).
    folder: std::path::PathBuf,
}

/// The data folders open in this process (DEV-THREAD-009).
static OPEN_FOLDERS: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

fn derr(code: &'static str) -> DeviceError {
    DeviceError { code, status: None, message: None }
}

/// The platform the facade runs on (device.md §17.2).
pub enum Platform {
    Windows,
    MacOs,
    Linux,
    Android { api: u32 },
}

/// Where the local zone comes from (device.md §17.2).
pub enum ZoneSource {
    System,
    Table(taskdeck_core::time::TableZone),
}

/// The TLS trust roots (device.md §10.1, §11.1 item 2).
pub enum TrustRoots {
    Platform,
    Bundled,
    #[cfg(feature = "test-trust")]
    Extra(Vec<u8>),
}

/// The arguments of `Device::open` (device.md §17.2).
pub struct OpenOptions {
    pub data_dir: std::path::PathBuf,
    pub platform: Platform,
    pub key_store: std::sync::Arc<dyn KeyStore>,
    pub zone: ZoneSource,
    pub trust: TrustRoots,
    pub build_id: String,
    pub default_device_name: String,
    #[cfg(feature = "test-trust")]
    pub clock: Option<std::sync::Arc<dyn TestClock>>,
    #[cfg(feature = "test-trust")]
    pub files: Option<std::sync::Arc<dyn FileLayer>>,
}

/// The mode of an open data folder (device.md §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    LocalOnly,
    Synced,
    KeyLost,
}

/// What waits in `sync/pending.tds` (device.md §17.10, §18.1, §18.6), as
/// step 7 recorded it in the pending identity's `device.tdk`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingKind {
    /// A create (`Empty`, `ThisFolder`, `Folder`): `resume_create` finishes
    /// it outside synced mode only.
    Create,
    /// A reset trust (`CurrentBoard`): `resume_create` finishes it in synced
    /// mode only, beside the board it replaces.
    Reset,
    /// `pending.tds` or the pending identity cannot be read (its key, its
    /// `device.tdk`): what it is is not known.
    Unreadable,
}

/// The active identity as the facade reports it (device.md §17.2).
pub struct IdentityInfo {
    pub board_id: [u8; 16],
    pub dev: [u8; 16],
    pub device_name: String,
    pub relay_address: Option<String>,
    pub key_fp: Option<String>,
}

/// An identity recorded in `store.tds` (device.md §17.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredIdentity {
    pub board_id: [u8; 16],
    pub dev: [u8; 16],
    pub key_store: u8,
    pub created_ms: i64,
    pub active: bool,
}

/// A warning `open` reports (device.md §17.2, §7.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenWarning {
    FolderLocked,
    FolderUnlockable,
    TornTail { kind: u8 },
    BadTail { kind: u8 },
    Quarantined { kind: u8, file: String },
    SetAside { folder: String },
    PendingCreate,
    /// Local-only mode: `subscriptions.json` was unreadable; the
    /// subscription intents are refused until the next `open` (§9.2 step 2;
    /// finding f4-3).
    SubscriptionsFrozen,
}

/// What `open` found (device.md §17.2).
pub struct OpenReport {
    pub mode: Mode,
    pub warnings: Vec<OpenWarning>,
    pub import: Option<taskdeck_core::legacy::ImportReport>,
    pub identity: Option<IdentityInfo>,
}

/// A facade error: a code of the catalogue (device.md §21, §17.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceError {
    pub code: &'static str,
    pub status: Option<u16>,
    pub message: Option<String>,
}

impl Device {
    /// Opens a data folder (device.md §17.2, §5.4): the lock, the cloud
    /// check, the folder read; the sync thread started with the engine's
    /// `Start` in synced mode, or with nothing in local-only and `KeyLost`
    /// mode (the local-only board itself is not built yet).
    pub fn open(options: OpenOptions) -> Result<(Device, OpenReport), DeviceError> {
        #[cfg(feature = "test-trust")]
        std::hint::black_box(TEST_TRUST_MARKER);
        let OpenOptions { data_dir, platform, key_store, zone, trust, build_id, default_device_name, .. } = options;
        #[cfg(feature = "test-trust")]
        let (test_clock, test_files) = (options.clock, options.files);
        let (desktop, android_api) = match platform {
            Platform::Android { api } => (false, Some(api)),
            _ => (true, None),
        };
        let lock = store::take_lock(&data_dir);
        let folder = std::fs::canonicalize(&data_dir).unwrap_or_else(|_| data_dir.clone());
        {
            let mut open = OPEN_FOLDERS.lock().map_err(|_| derr("device/folder_in_use"))?;
            if open.contains(&folder) {
                return Err(derr("device/folder_in_use"));
            }
            open.push(folder.clone());
        }
        let release = |f: &std::path::Path| {
            if let Ok(mut open) = OPEN_FOLDERS.lock() {
                open.retain(|x| x != f);
            }
        };
        let cloud = desktop && store::is_cloud_folder(&data_dir);
        #[cfg(feature = "test-trust")]
        let files: std::sync::Arc<dyn FileLayer> = test_files.unwrap_or_else(|| std::sync::Arc::new(OsFiles));
        #[cfg(not(feature = "test-trust"))]
        let files: std::sync::Arc<dyn FileLayer> = std::sync::Arc::new(OsFiles);
        #[cfg(feature = "test-trust")]
        let clock = runtime::Clock::new(test_clock);
        #[cfg(not(feature = "test-trust"))]
        let clock = runtime::Clock::new();
        let state = match store::open_folder(files.clone(), &data_dir, &lock, cloud, &*key_store, &build_id, clock.wall_ms()) {
            Ok(s) => s,
            Err(e) => {
                release(&folder);
                return Err(e);
            }
        };
        let mut warnings = Vec::new();
        let (mode, opened, identity) = match state {
            store::FolderState::LocalOnly { pending_create } => {
                if pending_create {
                    warnings.push(OpenWarning::PendingCreate);
                }
                (Mode::LocalOnly, None, None)
            }
            store::FolderState::KeyLost { descriptor, .. } => {
                let info = IdentityInfo {
                    board_id: descriptor.board_id,
                    dev: descriptor.dev,
                    device_name: String::new(),
                    relay_address: None,
                    key_fp: None,
                };
                (Mode::KeyLost, None, Some(info))
            }
            store::FolderState::Synced(o) => {
                warnings.extend(o.warnings.iter().cloned());
                let relay = o.loaded.meta.as_ref().map(|m| m.relay.clone()).or_else(|| match &o.loaded.bootstrap {
                    Some(taskdeck_sync::Bootstrap::Genesis { relay, .. } | taskdeck_sync::Bootstrap::Join { relay, .. }) => {
                        Some(relay.clone())
                    }
                    None => None,
                });
                let d = store::read_store_descriptor(&*files, o.store.dir());
                let (board_id, dev) = d.map(|d| (d.board_id, d.dev)).unwrap_or(([0; 16], [0; 16]));
                let info = IdentityInfo {
                    board_id,
                    dev,
                    device_name: o.store.settings().device_name.clone(),
                    relay_address: relay.map(|r| net::wire::address_text(&r.host, &board_id, &r.door)),
                    key_fp: None,
                };
                (Mode::Synced, Some(o), Some(info))
            }
        };
        // §5.4, §18.1: a create or reset trust that waits in `pending.tds`
        // is reported in every mode (local-only mode reported it above); an
        // unreadable one counts as waiting, as `create_pending()` counts it.
        if mode != Mode::LocalOnly && !matches!(store::read_pending(&*files, &data_dir), Ok(None)) {
            warnings.push(OpenWarning::PendingCreate);
        }
        if let Some(w) = lock.warning() {
            warnings.push(w);
        }
        let zone = std::sync::Arc::new(match zone {
            ZoneSource::System => runtime::DeviceZone::Local(taskdeck_core::time::ChronoZone(chrono::Local)),
            ZoneSource::Table(t) => runtime::DeviceZone::Table(t),
        });
        let (tx, rx) = std::sync::mpsc::channel();
        let fetch = fetch::Config::new(&trust);
        let net = std::sync::Arc::new(runtime::Net::new(tx.clone(), clock.clone(), trust, desktop));
        let shared = std::sync::Arc::new(runtime::Shared {
            published: std::sync::Mutex::new(std::sync::Arc::new(Published::empty(mode, zone.clone()))),
            changes: std::sync::Mutex::new(Changes::default()),
            changed: std::sync::Condvar::new(),
            waker: std::sync::Mutex::new(None),
            ops_done: std::sync::Mutex::new(std::collections::BTreeMap::new()),
        });
        let identities = store::identities(&*files, &data_dir);
        let start = runtime::Start {
            shared: shared.clone(),
            rx,
            net: net.clone(),
            clock: clock.clone(),
            files,
            data_dir,
            key_store,
            build_id,
            zone,
            default_name: default_device_name,
            desktop,
            opened,
            mode,
            identities,
            lock,
            cloud,
            fetch,
        };
        let (init_tx, init_rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new().name("taskdeck-sync".into()).spawn(move || match runtime::Runtime::new(start) {
            Ok((rt, init)) => {
                let _ = init_tx.send(Ok(init));
                rt.run();
            }
            Err(e) => {
                let _ = init_tx.send(Err(e));
            }
        });
        let join = match spawned {
            Ok(j) => j,
            Err(_) => {
                release(&folder);
                return Err(derr("device/write_failed"));
            }
        };
        let init = match init_rx.recv() {
            Ok(Ok(init)) => init,
            Ok(Err(e)) => {
                let _ = join.join();
                net.stop();
                release(&folder);
                return Err(e);
            }
            Err(_) => {
                let _ = join.join();
                net.stop();
                release(&folder);
                return Err(derr("device/store_corrupt"));
            }
        };
        warnings.extend(init.warnings);
        let inner = Inner {
            shared,
            tx: std::sync::Mutex::new(Some(tx)),
            sync: std::sync::Mutex::new(Some(join)),
            net,
            clock,
            desktop,
            cloud,
            android_api,
            folder,
        };
        let device = Device { inner: std::sync::Arc::new(inner) };
        Ok((device, OpenReport { mode, warnings, import: init.import, identity }))
    }

    /// The current mode (device.md §17.2).
    pub fn mode(&self) -> Mode {
        self.inner.shared.view().mode
    }

    /// Stops the runtime (device.md §17.2): the engine's `Shutdown` until
    /// `ReadyToExit`, then every thread joined (DEV-THREAD-003).
    pub fn shutdown(&self) -> Result<(), DeviceError> {
        let r = runtime::ask(&self.inner.tx, |reply| runtime::Call::Shutdown { reply })?;
        if let Ok(mut g) = self.inner.tx.lock() {
            *g = None;
        }
        let join = self.inner.sync.lock().ok().and_then(|mut g| g.take());
        if let Some(j) = join {
            let _ = j.join();
        }
        self.inner.net.stop();
        if let Ok(mut open) = OPEN_FOLDERS.lock() {
            open.retain(|x| *x != self.inner.folder);
        }
        r
    }

    /// A desktop-only call (DEV-FACADE-007).
    fn desktop_only(&self) -> Result<(), DeviceError> {
        if self.inner.desktop { Ok(()) } else { Err(derr("device/not_on_this_platform")) }
    }

    /// `Op(..)` on the sync thread: the ticket, or the engine's refusal.
    fn op(&self, op: taskdeck_sync::Operation, secret: Option<ops::MoveSecret>) -> Result<u64, DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Op { op, secret, reply })?
    }

    /// `User(..)` on the sync thread.
    fn user(&self, action: taskdeck_sync::UserAction) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::User { action, reply })?
    }

    /// A platform event on the sync thread (§17.9).
    fn platform(&self, event: ops::PlatformEvent) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Platform { event, reply })?
    }

    /// The pairing calls are offered on desktops and from Android API 30
    /// (DEV-FACADE-007).
    fn api30(&self) -> Result<(), DeviceError> {
        match self.inner.android_api {
            Some(api) if api < 30 => Err(derr("device/needs_api30")),
            _ => Ok(()),
        }
    }

    /// Removes an inactive identity (device.md §17.2).
    pub fn forget_identity(&self, board: [u8; 16], dev: [u8; 16]) -> Result<(), DeviceError> {
        self.api30()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Identity(flows::IdentityCall::Forget { board, dev, reply }))?
    }

    /// The identities of `store.tds` (device.md §17.2), from the published
    /// view.
    pub fn identities(&self) -> Vec<StoredIdentity> {
        self.view().identities.clone()
    }

    // ---------- change notification (§17.3)

    /// Sets the waker the runtime calls on a change (device.md §17.3): on
    /// the sync thread, after a publish, at most once per loop turn, with no
    /// lock held (DEV-NOTIFY-002).
    pub fn set_waker(&self, waker: std::sync::Arc<dyn Fn() + Send + Sync>) {
        match self.inner.shared.waker.lock() {
            Ok(mut g) => *g = Some(waker),
            Err(p) => *p.into_inner() = Some(waker),
        }
    }

    /// The change counters (device.md §17.3).
    pub fn changes(&self) -> Changes {
        self.inner.shared.changes()
    }

    /// Waits until `any` passes `since_any` or the timeout, at most
    /// 60,000 ms (device.md §17.3, DEV-NOTIFY-003).
    pub fn wait_for_change(&self, since_any: u64, timeout_ms: u32) -> Changes {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(u64::from(timeout_ms.min(60_000)));
        let shared = &self.inner.shared;
        let mut g = match shared.changes.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        loop {
            if g.any > since_any {
                return *g;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return *g;
            }
            g = match shared.changed.wait_timeout(g, left) {
                Ok((g, _)) => g,
                Err(p) => p.into_inner().0,
            };
        }
    }

    // ---------- intents (§17.4)

    /// Submits an intent (device.md §17.4): compiled on the sync thread
    /// against the pending view, enqueued in the same turn (DEV-FACADE-001),
    /// answered after the engine's `Enqueued` (DEV-FACADE-002).
    pub fn submit(&self, intent: taskdeck_core::intent::Intent) -> Result<Submitted, DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Submit { intent: Box::new(intent), hold: false, reply })?
    }

    /// Submits a create the screen will follow with the name the user is
    /// typing (device.md §17.4): `Enqueue.hold = true` (`engine.md` §9.3). In
    /// local-only mode there is nothing to hold: it is `submit`.
    pub fn submit_named(&self, intent: taskdeck_core::intent::Intent) -> Result<Submitted, DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Submit { intent: Box::new(intent), hold: true, reply })?
    }

    /// Releases the naming hold (device.md §17.4): `ReleaseHold`.
    pub fn release_hold(&self) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::ReleaseHold { reply })?
    }

    /// Submits an intent given as JSON (device.md §17.4): `parse_intent`
    /// (`core.md` §12.2), then `submit`.
    pub fn submit_json(&self, text: &str) -> Result<Submitted, DeviceError> {
        let intent = taskdeck_core::intent::parse_intent(text)
            .map_err(|e| DeviceError { code: e.code, status: Some(e.status), message: Some(e.message) })?;
        self.submit(intent)
    }

    // ---------- reads (§17.5)

    /// The published view (device.md §17.5, §4.4, DEV-THREAD-006).
    pub fn view(&self) -> std::sync::Arc<Published> {
        self.inner.shared.view()
    }

    /// The device status (device.md §17.8), from the published view, the
    /// socket's state and today's request count (§10.8), the weather's age
    /// (§13.1.3, DEV-WX-003), the backup status (§15.6).
    pub fn status(&self) -> DeviceStatus {
        let p = self.view();
        let link = self.inner.net.link();
        DeviceStatus {
            engine: p.status.clone(),
            mode: p.mode,
            relay_address: p.relay_address.clone(),
            socket_open: link.socket_open(),
            requests_today: link.budget().today(self.inner.clock.wall_ms()),
            weather_age_ms: p.weather.as_ref().map(|w| self.inner.clock.wall_ms().saturating_sub(w.fetched_ms)),
            picture: if p.picture.is_some() { PictureStatus::Ready } else { PictureStatus::None },
            backup: p.backup.clone(),
            pairing: p.pairing.clone(),
            device_name: p.device_name.clone(),
            reminder_leads: p.leads,
            set_aside: p.set_aside.clone(),
        }
    }

    /// The user has seen where their local board was kept (device.md §18.2,
    /// §18.4): `status().set_aside` is `None` from now on, across restarts.
    pub fn ack_set_aside(&self) -> Result<(), DeviceError> {
        let change = runtime::SettingsChange::AckSetAside;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Settings { change, reply })?
    }

    // ---------- notes (§17.6)

    /// The notes draft (device.md §17.6), from the published view.
    pub fn notes_draft(&self) -> Option<Draft> {
        self.view().draft.clone()
    }

    /// Replaces the notes draft, starting it at the current `notes_rev` when
    /// there was none (device.md §17.6); `core/notes_long` after detab.
    pub fn set_notes_draft(&self, text: String) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Draft(draft::DraftCall::Set { text, reply }))?
    }

    /// Submits the notes draft now (device.md §17.6): `set_notes { text,
    /// base: base_rev }`. `None` when there is no unflushed change, or while
    /// the merge is open (DEV-FACADE-006).
    pub fn flush_notes_draft(&self) -> Result<Option<Submitted>, DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Draft(draft::DraftCall::Flush { reply }))?
    }

    /// The pending notes merge (device.md §17.6), from the published view:
    /// present while the newest refusal of this device's `set_notes` is
    /// `core/notes_stale` and the draft is unsaved.
    pub fn notes_merge(&self) -> Option<NotesMerge> {
        self.view().merge.clone()
    }

    /// Resolves the notes merge (device.md §17.6): `set_notes { text, base:
    /// current notes_rev }`, and the draft replaced.
    pub fn resolve_notes(&self, text: String) -> Result<Submitted, DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Draft(draft::DraftCall::Resolve { text, reply }))?
    }

    /// Discards the notes draft (device.md §17.6); `draft.tdk` is removed.
    pub fn discard_notes_draft(&self) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Draft(draft::DraftCall::Discard { reply }))?
    }

    // ---------- notices, banners, alarms, halted view (§17.7)

    /// Dismisses a notice (device.md §17.7).
    pub fn dismiss_notice(&self, seq: u64, index: u32) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::DismissNotice { seq, index })
    }

    /// Acknowledges a banner (device.md §17.7).
    pub fn ack_banner(&self, id: (u64, u8)) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::AckBanner { id })
    }

    /// Dismisses an alarm (device.md §17.7).
    pub fn dismiss_alarm(&self, id: u64) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::DismissAlarm { id })
    }

    /// Confirms the clock (device.md §17.7).
    pub fn confirm_clock(&self) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::ConfirmClock)
    }

    /// Confirms a rejoin (device.md §17.7).
    pub fn confirm_rejoin(&self) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::ConfirmRejoin)
    }

    /// Acknowledges a continuity warning (device.md §17.7).
    pub fn ack_continuity(&self) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::AckContinuity)
    }

    /// Acknowledges a restored copy (device.md §17.7).
    pub fn ack_restored_copy(&self) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::AckRestoredCopy)
    }

    /// Acknowledges a base that was not checked (device.md §17.7).
    pub fn ack_based_on_unchecked(&self) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::AckBasedOnUnchecked)
    }

    /// Keeps this copy in the halted view (device.md §17.7).
    pub fn use_this_copy(&self) -> Result<(), DeviceError> {
        self.api30()?;
        self.user(taskdeck_sync::UserAction::UseThisCopy)
    }

    /// Adopts a device; the result is a ticket (device.md §17.7).
    pub fn adopt(&self, dev: [u8; 16], typed_fp: &str) -> Result<u64, DeviceError> {
        self.api30()?;
        self.op(taskdeck_sync::Operation::Adopt { dev, typed_fp: typed_fp.to_string() }, None)
    }

    /// Skips an entry; the result is a ticket (device.md §17.7).
    pub fn skip(&self, seq: u64) -> Result<u64, DeviceError> {
        self.api30()?;
        self.op(taskdeck_sync::Operation::Skip { seq }, None)
    }

    // ---------- devices and operations (§17.8)

    /// Revokes a device; the result is a ticket (device.md §17.8).
    pub fn revoke(&self, dev: [u8; 16], replace: bool) -> Result<u64, DeviceError> {
        self.api30()?;
        self.op(taskdeck_sync::Operation::Revoke { dev, replace }, None)
    }

    /// The restore targets `(seq, ms)` (device.md §17.8).
    pub fn restore_targets(&self) -> Vec<(u64, i64)> {
        if !self.inner.desktop {
            return Vec::new();
        }
        self.view().restore_targets.clone()
    }

    /// Restores to a target; the result is a ticket (device.md §17.8).
    pub fn restore_to(&self, seq: u64) -> Result<u64, DeviceError> {
        self.desktop_only()?;
        self.op(taskdeck_sync::Operation::RestoreTo { seq }, None)
    }

    /// What a purge would reach (device.md §17.8).
    pub fn purge_preview(&self) -> Result<PurgePreview, DeviceError> {
        self.desktop_only()?;
        let v = self.view();
        if v.mode != Mode::Synced {
            return Err(derr("device/wrong_mode"));
        }
        v.purge_preview.map(|(reach_seq, reach_ms)| PurgePreview { reach_seq, reach_ms }).map_err(derr)
    }

    /// Purges; the result is a ticket (device.md §17.8).
    pub fn purge(&self) -> Result<u64, DeviceError> {
        self.desktop_only()?;
        self.op(taskdeck_sync::Operation::Purge, None)
    }

    /// Overrides the rules version; the result is a ticket (device.md §17.8).
    pub fn rules_override(&self, version: u32) -> Result<u64, DeviceError> {
        self.desktop_only()?;
        self.op(taskdeck_sync::Operation::RulesOverride { version }, None)
    }

    /// The user says the relay the board is moving away from is gone
    /// (device.md §17.8, `engine.md` §28.3 stage 2, ENG-MOVE-011): a move
    /// waiting in stage 2 for that relay goes on without it; nothing
    /// otherwise.
    pub fn old_relay_gone(&self) -> Result<(), DeviceError> {
        self.desktop_only()?;
        self.user(taskdeck_sync::UserAction::OldRelayGone)
    }

    /// Moves the board to another relay; the result is a ticket (device.md §17.8).
    pub fn move_board(&self, host: &str, create_secret: zeroize::Zeroizing<String>) -> Result<u64, DeviceError> {
        self.desktop_only()?;
        let host = create::relay_host(host).map_err(|e| if e.code == "device/insecure_url" { e } else { derr("relay/address") })?;
        if create_secret.len() != 64 || !create_secret.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(derr("device/create_secret"));
        }
        let secret = ops::MoveSecret { host: host.clone(), secret: create_secret };
        self.op(taskdeck_sync::Operation::Move { host }, Some(secret))
    }

    /// The state of a move (device.md §17.8).
    pub fn move_status(&self) -> MoveStatus {
        let v = self.view();
        MoveStatus {
            code: v.move_code.clone(),
            carried_through: v.move_report.map(|r| r.0),
            old_relay_answered: v.move_report.map(|r| r.1),
        }
    }

    /// Enters a move code (device.md §17.8).
    pub fn enter_move_code(&self, text: &str) -> Result<(), DeviceError> {
        self.user(taskdeck_sync::UserAction::MoveCode { text: text.to_string() })
    }

    /// Follows a moved board; the result is a ticket (device.md §17.8).
    pub fn follow_address(&self, address: &str, code: &str) -> Result<u64, DeviceError> {
        let (host, board, door) = net::wire::parse_address(address).map_err(derr)?;
        let v = self.view();
        let own = v.identities.iter().find(|i| i.active).map(|i| i.board_id);
        if v.mode == Mode::Synced && own.is_some_and(|b| b != board) {
            return Err(derr("relay/address"));
        }
        self.op(taskdeck_sync::Operation::FollowAddress { host, door, code: code.to_string() }, None)
    }

    /// Test only (feature `test-trust`): `Op(CloseBoard)` alone, naming the
    /// relay and door of `address` (`engine.md` §28.7), as reset trust sends
    /// it between steps 9 and 10 of §18.1; the result is a ticket. The end-to-
    /// end suite drives the close without the flow around it (finding f7-4).
    #[cfg(feature = "test-trust")]
    pub fn close_board(&self, address: &str) -> Result<u64, DeviceError> {
        let (host, _board, door) = net::wire::parse_address(address).map_err(derr)?;
        self.op(taskdeck_sync::Operation::CloseBoard { host, door }, None)
    }

    /// Waits for an operation (device.md §17.8).
    pub fn wait_op(&self, ticket: u64, timeout_ms: u32) -> Option<Result<(), &'static str>> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(u64::from(timeout_ms.min(60_000)));
        let shared = &self.inner.shared;
        let mut g = match shared.changes.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        loop {
            // Read under `changes`: the sync thread writes the result before
            // the publish that notifies `changed` under that lock.
            if let Some(r) = shared.op_result(ticket) {
                return Some(r);
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return None;
            }
            g = match shared.changed.wait_timeout(g, left) {
                Ok((g, _)) => g,
                Err(p) => p.into_inner().0,
            };
        }
    }

    /// The running operations (device.md §17.8).
    pub fn ops(&self) -> Vec<OpView> {
        let v = self.view();
        let Some(st) = v.status.as_ref() else { return Vec::new() };
        st.ops
            .iter()
            .map(|o| OpView { ticket: o.ticket, kind: ops::op_kind(&o.kind), stage: o.stage, started_ms: o.started_ms })
            .collect()
    }

    // ---------- platform (§17.9)

    /// Reports whether the UI is visible (device.md §17.9).
    pub fn set_foreground(&self, visible: bool) -> Result<(), DeviceError> {
        self.platform(ops::PlatformEvent::Foreground(visible))
    }

    /// devicectl's `fetch_now` (device.md §19.2): the calendars and weather
    /// threads fetch at once.
    #[cfg(feature = "test-trust")]
    pub(crate) fn fetch_now(&self) -> Result<(), DeviceError> {
        self.platform(ops::PlatformEvent::FetchNow)
    }

    /// Reports a resume (device.md §17.9).
    pub fn notify_resume(&self) -> Result<(), DeviceError> {
        self.platform(ops::PlatformEvent::Resume)
    }

    /// Syncs within a budget (device.md §17.9, §10.9): a background run lets
    /// one `Connect` through over HTTPS only, and returns when the engine is
    /// `Live` with nothing queued after a sync confirmed during the run, or
    /// when `budget_ms` (at most 600,000) has passed (DEV-NET-014); then
    /// `Connect` is held again.
    pub fn background_sync(&self, budget_ms: u32) -> Result<BackgroundOutcome, DeviceError> {
        let budget = std::time::Duration::from_millis(u64::from(budget_ms.min(600_000)));
        let deadline = std::time::Instant::now() + budget;
        self.platform(ops::PlatformEvent::Background(true))?;
        let r = self.background_wait(deadline);
        let end = self.platform(ops::PlatformEvent::Background(false));
        let o = r?;
        end?;
        Ok(o)
    }

    fn background_wait(&self, deadline: std::time::Instant) -> Result<BackgroundOutcome, DeviceError> {
        // TT-SAL/taskdeck#82: synced only on a sync confirmed during this run
        // (a welcome or a page that showed the relay's head at or below `L`),
        // never on a session's state from before it.
        let start = self.inner.clock.wall_ms();
        self.notify_resume()?;
        let outcome = |s: &Option<taskdeck_sync::Status>| match s {
            Some(st) => BackgroundOutcome {
                synced: st.session == taskdeck_sync::SessionState::Live
                    && st.queued == 0
                    && st.board_seq == st.head.seq
                    && st.last_synced_ms.is_some_and(|t| t >= start),
                queued: st.queued,
                head: st.head.seq,
            },
            None => BackgroundOutcome { synced: false, queued: 0, head: 0 },
        };
        loop {
            let since = self.changes().any;
            let v = self.view();
            if v.mode != Mode::Synced {
                return Err(derr("device/wrong_mode"));
            }
            let o = outcome(&v.status);
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if o.synced || left.is_zero() {
                return Ok(o);
            }
            self.wait_for_change(since, u32::try_from(left.as_millis()).unwrap_or(u32::MAX).min(1_000));
        }
    }

    /// Replaces the zone (device.md §17.9).
    pub fn set_zone(&self, zone: taskdeck_core::time::TableZone) -> Result<(), DeviceError> {
        self.platform(ops::PlatformEvent::Zone(zone))
    }

    // ---------- flows (§17.10, §18)

    /// Begins creating a board (device.md §17.10, §18.1 steps 1 to 4).
    pub fn begin_create(&self, request: CreateRequest) -> Result<CreateFlow, DeviceError> {
        let flow = create::begin(&self.inner, request)?;
        Ok(CreateFlow { flow: Some(Box::new(flow)) })
    }

    /// Whether a create waits for `resume_create` or `abandon_create`:
    /// `sync/pending.tds` exists, from a create whose `finish` failed after
    /// step 7 or a run that ended there (device.md §17.10, §18.1). While it
    /// does, `begin_create` from local-only mode is refused with
    /// `device/create_pending`.
    pub fn create_pending(&self) -> bool {
        self.view().create_pending
    }

    /// What waits when `create_pending()` is true: a create or a reset
    /// trust, which decides the mode `resume_create` can finish it in
    /// (device.md §17.10, §18.1, §18.6); `None` when nothing waits.
    pub fn pending_kind(&self) -> Option<PendingKind> {
        self.view().pending_kind
    }

    /// Resumes a pending create or reset trust (device.md §17.10, §18.1,
    /// §18.6): a reset only in synced mode, beside the board it replaces,
    /// while that board is still the one its genesis carries, and it closes
    /// that board before step 10, as `finish` does: checked again in the
    /// sync thread's turn that sends the `CloseBoard`, and a close an earlier
    /// try left running or ended is waited for or taken as done, with no
    /// check of the board (it may have changed since the close began).
    pub fn resume_create(&self, create_secret: zeroize::Zeroizing<String>) -> Result<CreatedBoard, DeviceError> {
        if !self.inner.desktop {
            return Err(derr("device/not_on_this_platform"));
        }
        if create_secret.len() != 64 || !create_secret.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(derr("device/create_secret"));
        }
        let r = runtime::ask(&self.inner.tx, |reply| runtime::Call::Identity(flows::IdentityCall::ResumePrepare { reply }))??;
        if let Some(genesis) = &r.reset_from
            && !r.close_begun
        {
            // §18.6: the new board starts from the confirmed board as it was
            // when the sheet was drawn. A board changed since (confirmed, or
            // an edit of this device not yet confirmed, or a notes draft not
            // on the board) would lose that change once the old board is
            // closed: refused before any request (and again before the close,
            // `close_for_reset`). Once an earlier try's close has begun, the
            // old board is closing or closed towards the new one, and another
            // device's entry taken in ahead of its `Fence` changes the
            // confirmed board: no refusal then, the close decides.
            if !create::reset_unchanged(&self.view(), genesis) {
                return Err(derr("device/reset_outdated"));
            }
        }
        let token = create::post_create(&self.inner, &r.host, &r.board, &r.door, &create_secret, &r.body)?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::CreateToken { token: token.clone(), reply })??;
        if let Some((bytes, reference)) = &r.genesis {
            create::upload_genesis(&self.inner, &r.host, &r.board, &token.token, bytes, reference)?;
        }
        if let Some(genesis) = &r.reset_from {
            create::close_for_reset(&self.inner, &r.host, r.door, genesis)?;
        }
        let set_aside = r.set_aside;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::CreateActivate { token, set_aside, reply })??;
        Ok(CreatedBoard { address: net::wire::address_text(&r.host, &r.board, &r.door) })
    }

    /// Abandons a pending create (device.md §17.10, §18.1).
    pub fn abandon_create(&self) -> Result<(), DeviceError> {
        if !self.inner.desktop {
            return Err(derr("device/not_on_this_platform"));
        }
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Identity(flows::IdentityCall::Abandon { reply }))?
    }

    /// Resets trust (device.md §17.10, §18.6).
    pub fn reset_trust(&self, request: CreateRequest) -> Result<CreateFlow, DeviceError> {
        if !self.inner.desktop {
            return Err(derr("device/not_on_this_platform"));
        }
        let request = CreateRequest { source: CreateSource::CurrentBoard, ..request };
        let flow = create::begin(&self.inner, request)?;
        Ok(CreateFlow { flow: Some(Box::new(flow)) })
    }

    /// Starts pairing a new device (device.md §17.10, §18.3); returns once
    /// the relay holds the ticket.
    pub fn pair_start(&self) -> Result<PairSheet, DeviceError> {
        self.api30()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Pair(pairing::PairCall::Start { reply }))?
    }

    /// Confirms the pairing: the user saw the new device accept the digits
    /// (device.md §17.10, §18.3; `UserConfirmed` only here, SEAL-PAIR-008).
    pub fn pair_confirm(&self) -> Result<(), DeviceError> {
        self.api30()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Pair(pairing::PairCall::Confirm { reply }))?
    }

    /// Cancels the pairing (device.md §17.10, §18.3).
    pub fn pair_cancel(&self) -> Result<(), DeviceError> {
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Pair(pairing::PairCall::Cancel { reply }))?
    }

    /// Joins a board (device.md §17.10, §18.3): the address (RELAY-ADDR-002)
    /// and the code's check characters (SEAL-CODE-002, DEV-PAIR-003) are
    /// checked before any request; progress shows in `status().pairing`.
    pub fn join(&self, address: &str, code: zeroize::Zeroizing<String>, device_name: &str) -> Result<(), DeviceError> {
        let (host, board, door) = net::wire::parse_address(address).map_err(derr)?;
        taskdeck_seal::pair::parse_code(&code).map_err(|e| derr(e.code()))?;
        let name = device_name.to_string();
        runtime::ask(&self.inner.tx, |reply| {
            runtime::Call::Pair(pairing::PairCall::Join { host, board, door, code, name, reply })
        })?
    }

    /// Enters the SAS digits while joining (device.md §17.10, §18.3).
    pub fn join_sas(&self, digits: &str) -> Result<(), DeviceError> {
        let digits = zeroize::Zeroizing::new(digits.to_string());
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Pair(pairing::PairCall::Sas { digits, reply }))?
    }

    /// Pairs this device again (device.md §17.10, §18.4).
    pub fn re_pair(&self, address: &str, code: zeroize::Zeroizing<String>, device_name: &str) -> Result<(), DeviceError> {
        let (host, board, door) = net::wire::parse_address(address).map_err(derr)?;
        taskdeck_seal::pair::parse_code(&code).map_err(|e| derr(e.code()))?;
        let name = device_name.to_string();
        runtime::ask(&self.inner.tx, |reply| {
            runtime::Call::Identity(flows::IdentityCall::RePair { host, board, door, code, name, reply })
        })?
    }

    /// Begins the recovery-key change (device.md §17.10, §18.5): desktops
    /// only, after the shell's own authentication; `engine/op_busy` while
    /// an operation runs.
    pub fn begin_recovery_change(&self) -> Result<RecoveryChangeFlow, DeviceError> {
        self.desktop_only()?;
        let flow = recovery_change::begin(&self.inner)?;
        Ok(RecoveryChangeFlow { flow: Some(Box::new(flow)) })
    }

    // ---------- backups (§17.11)

    /// The backup destinations (device.md §17.11, §15.6), from the
    /// published view; empty off a desktop and in local-only mode.
    pub fn backup_destinations(&self) -> Vec<Destination> {
        self.view().backup_destinations.clone()
    }

    /// Replaces the backup destinations (device.md §17.11, §15.6): at most
    /// 4, each absolute, outside the data folder and a writable directory
    /// (`device/destination_invalid`); the schedule is then evaluated.
    pub fn set_backup_destinations(&self, list: Vec<Destination>) -> Result<(), DeviceError> {
        self.desktop_only()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Backup(backup::BackupCall::SetDestinations { list, reply }))?
    }

    /// The backup status (device.md §17.11, §15.6), from the published view.
    pub fn backup_status(&self) -> BackupStatus {
        self.view().backup.clone()
    }

    /// Evaluates the backup schedule now, starting what is due on the
    /// backup thread (device.md §17.11, §15.2); returns before it is written.
    pub fn backup_now(&self) -> Result<(), DeviceError> {
        self.desktop_only()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Backup(backup::BackupCall::Now { reply }))?
    }

    /// Pins the recovery fingerprint (device.md §17.11, §15.5,
    /// DEV-BKP-007): the typed text, normalised as `seal.md` §5.2, must be
    /// the membership's current recovery key fingerprint
    /// (`device/fingerprint_mismatch`).
    pub fn pin_recovery_fingerprint(&self, typed: &str) -> Result<(), DeviceError> {
        self.desktop_only()?;
        let typed = typed.to_string();
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Backup(backup::BackupCall::Pin { typed, reply }))?
    }

    /// Deletes this writer's backups whose header `written_ms` is below
    /// `before_ms`, in every destination present (device.md §17.11, §15.6,
    /// DEV-BKP-009); the number deleted. Long: on the backup thread.
    pub fn delete_backups_before(&self, before_ms: i64) -> Result<u32, DeviceError> {
        self.desktop_only()?;
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Backup(backup::BackupCall::DeleteBefore { before_ms, reply }))?
    }

    // ---------- picture, settings, export (§17.12)

    /// Sets the look dials (device.md §17.12, §14.2, §16): each at most 100,
    /// stored in `device.tdk` (`device.json` in local-only mode); the look
    /// shown re-made from its clean copy on the picture thread and its file
    /// rewritten. Returns, after the publish, the id of the look now shown,
    /// `None` when no picture is shown. Long: at most a few seconds.
    pub fn set_look_dials(&self, blur: u8, light: u8) -> Result<Option<String>, DeviceError> {
        let call = |reply| runtime::Call::Picture(picture::PictureCall::Dials { blur, light, reply });
        runtime::ask(&self.inner.tx, call)?
    }

    /// Sets the phone's own picture (device.md §17.12, §14.3, DEV-PIC-005);
    /// Android, synced mode. The size and the JPEG magic are checked first;
    /// the picture is decoded under limits inside `catch_unwind` on the
    /// `taskdeck-picture` thread, re-encoded, its look made with the dials,
    /// and `own-picture.tdk` written. Returns the look's id after the
    /// publish. Long: the caller keeps it off its UI thread.
    pub fn set_own_picture(&self, bytes: Vec<u8>) -> Result<Option<String>, DeviceError> {
        self.android_only()?;
        if self.view().mode != Mode::Synced {
            return Err(derr("device/needs_sync"));
        }
        picture::check_upload(&bytes)?;
        let call = |reply| runtime::Call::Picture(picture::PictureCall::SetOwn { bytes, reply });
        runtime::ask(&self.inner.tx, call)?
    }

    /// Clears the phone's own picture (device.md §17.12, §14.3); Android,
    /// synced mode. Returns `None` after the publish: there is no shared
    /// picture to show instead (plan §3.5).
    pub fn clear_own_picture(&self) -> Result<Option<String>, DeviceError> {
        self.android_only()?;
        let call = |reply| runtime::Call::Picture(picture::PictureCall::ClearOwn { reply });
        runtime::ask(&self.inner.tx, call)?
    }

    /// The weather place (device.md §17.12, §16): `weather_source` and
    /// `own_place` of `device.tdk` (or `device.json`), from the published view.
    pub fn weather_place(&self) -> (WeatherSource, Option<taskdeck_core::board::Home>) {
        self.view().weather_place
    }

    /// Sets the weather place (device.md §17.12, §16); Android only. The
    /// weather thread fetches for the new place at once (§13.2).
    pub fn set_weather_place(
        &self,
        source: WeatherSource,
        own_place: Option<taskdeck_core::board::Home>,
    ) -> Result<(), DeviceError> {
        self.android_only()?;
        let change = runtime::SettingsChange::WeatherPlace(source, own_place);
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Settings { change, reply })?
    }

    /// The reminder leads (device.md §17.12, §16): `device.tdk`'s (or
    /// `device.json`'s) `reminders`, from the published view; the defaults
    /// when unset. Also `status().reminder_leads`.
    pub fn reminder_leads(&self) -> taskdeck_core::reminders::ReminderDefaults {
        self.view().leads
    }

    /// Sets the reminder leads (device.md §17.12, §16); Android only. Each
    /// lead above 1,440 minutes is stored as 1,440 (`core.md` §14.5).
    pub fn set_reminder_leads(&self, leads: taskdeck_core::reminders::ReminderDefaults) -> Result<(), DeviceError> {
        self.android_only()?;
        let change = runtime::SettingsChange::ReminderLeads(leads);
        runtime::ask(&self.inner.tx, |reply| runtime::Call::Settings { change, reply })?
    }

    /// A call offered on Android only (device.md §17.1).
    fn android_only(&self) -> Result<(), DeviceError> {
        if self.inner.android_api.is_some() { Ok(()) } else { Err(derr("device/not_on_this_platform")) }
    }

    /// Writes the pending view as today's files into `target` (device.md
    /// §17.12, §18.7, DEV-EXPORT-001), on the sync thread; desktops, in
    /// local-only and synced mode. Long: the caller keeps it off its UI
    /// thread.
    pub fn export_legacy(&self, target: &std::path::Path) -> Result<(), DeviceError> {
        if !self.inner.desktop {
            return Err(derr("device/not_on_this_platform"));
        }
        let view = self.view();
        if view.mode == Mode::KeyLost {
            return Err(derr("device/wrong_mode"));
        }
        let board = view.board.clone();
        drop(view);
        let target = target.to_path_buf();
        runtime::ask(&self.inner.tx, |reply| runtime::Call::ExportLegacy { board, target, reply })?
    }
}

/// Checks a folder for import (device.md §17.12, §18.2): the source's
/// `.lock` free (DEV-LOCK-004), its plain files read with its own
/// `userconfig.toml` (DEV-CREATE-007), `legacy::import`, and SHA-256 of the
/// genesis board's canonical bytes. Writes nothing.
pub fn import_check(folder: &std::path::Path) -> Result<ImportCheck, DeviceError> {
    if store::lock_held_elsewhere(folder) {
        return Err(derr("device/folder_locked"));
    }
    let files = OsFiles;
    let legacy = local::read_folder(&files, folder)?;
    let (board, report) = taskdeck_core::legacy::import(&legacy);
    let Some(board) = board else {
        let f = report.failure.as_ref();
        return Err(local::unreadable_error(f.map(|f| f.kind), f.map_or(&[][..], |f| &f.ids[..])));
    };
    use sha2::Digest as _;
    let bytes = board.to_canonical_bytes();
    let digest = sha2::Sha256::digest(&bytes);
    let genesis_sha256 = digest.iter().map(|b| format!("{b:02x}")).collect();
    Ok(ImportCheck { report, genesis_sha256 })
}

/// The result of `import_check` (device.md §17.10).
pub struct ImportCheck {
    pub report: taskdeck_core::legacy::ImportReport,
    pub genesis_sha256: String,
}

// ---------- change counters, results, views (§17.3 to §17.8)

/// The change counters (device.md §17.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub any: u64,
    pub view: u64,
    pub status: u64,
    pub notices: u64,
    pub banners: u64,
    pub overlay: u64,
    pub weather: u64,
    pub picture: u64,
    pub backup: u64,
    pub pairing: u64,
    pub ops: u64,
}

/// The result of a submitted intent (device.md §17.4).
pub struct Submitted {
    pub reply: taskdeck_core::compile::Reply,
    pub entry_id: Option<[u8; 16]>,
    pub provisional_seq: Option<u64>,
    pub view_version: u64,
}

/// A published view (device.md §4.4, §17.5).
pub struct Published {
    pub(crate) board: std::sync::Arc<taskdeck_core::board::BoardData>,
    pub(crate) version: u64,
    pub(crate) status: Option<taskdeck_sync::Status>,
    pub(crate) mode: Mode,
    /// The confirmed board's canonical bytes and its state hash with the
    /// current membership (hash version 1), in synced mode.
    pub(crate) confirmed: Option<(Vec<u8>, [u8; 32])>,
    pub(crate) pairing: PairState,
    pub(crate) relay_address: Option<String>,
    pub(crate) device_name: String,
    pub(crate) identities: Vec<StoredIdentity>,
    /// Whether `sync/pending.tds` exists: a create waits for
    /// `resume_create` or `abandon_create` (§17.10, §18.1).
    pub(crate) create_pending: bool,
    /// What waits there, when `create_pending` (§17.10 `pending_kind()`).
    pub(crate) pending_kind: Option<PendingKind>,
    /// The device's current zone (§16, §17.5).
    pub(crate) zone: std::sync::Arc<runtime::DeviceZone>,
    /// The per-device overlay: today's cache in local-only mode, the sealed
    /// store's in synced mode (§17.5).
    pub(crate) overlay: std::sync::Arc<taskdeck_core::overlay::Overlay>,
    pub(crate) overlay_fetched: Vec<(u64, i64)>,
    /// The last weather report and its place (§13.2).
    pub(crate) weather: Option<fetch::weather::Stored>,
    pub(crate) pending: Vec<taskdeck_sync::PendingMark>,
    pub(crate) notices: Vec<NoticeView>,
    /// `device.tdk`'s `look` (§16), the snapshot's dials.
    pub(crate) dials: taskdeck_core::snapshot::Dials,
    /// `device.tdk`'s `reminders` (§16).
    pub(crate) leads: taskdeck_core::reminders::ReminderDefaults,
    /// `device.tdk`'s `set_aside` (§16, §18.2, §18.4).
    pub(crate) set_aside: Option<String>,
    /// `device.tdk`'s `weather_source` and `own_place` (§16).
    pub(crate) weather_place: (WeatherSource, Option<taskdeck_core::board::Home>),
    pub(crate) draft: Option<Draft>,
    pub(crate) merge: Option<NotesMerge>,
    /// `own-picture.tdk`'s picture (§14.3), in synced mode.
    pub(crate) picture: Option<picture::Stored>,
    /// `Engine::purge_preview()` (§17.8).
    pub(crate) purge_preview: Result<(u64, i64), &'static str>,
    /// `Engine::restore_targets()` (§17.8).
    pub(crate) restore_targets: Vec<(u64, i64)>,
    /// The latest `Notify(MoveCode)` and `Notify(MoveReport)` (§17.8).
    pub(crate) move_code: Option<String>,
    pub(crate) move_report: Option<(u64, bool)>,
    /// The backup status and destinations (§15.6, §17.11).
    pub(crate) backup: BackupStatus,
    pub(crate) backup_destinations: Vec<Destination>,
}

impl Published {
    pub(crate) fn empty(mode: Mode, zone: std::sync::Arc<runtime::DeviceZone>) -> Published {
        Published {
            board: std::sync::Arc::new(taskdeck_core::board::BoardData::empty()),
            version: 0,
            status: None,
            mode,
            confirmed: None,
            pairing: PairState::Idle,
            relay_address: None,
            device_name: String::new(),
            identities: Vec::new(),
            create_pending: false,
            pending_kind: None,
            zone,
            overlay: std::sync::Arc::new(taskdeck_core::overlay::Overlay::default()),
            overlay_fetched: Vec::new(),
            weather: None,
            pending: Vec::new(),
            notices: Vec::new(),
            dials: taskdeck_core::snapshot::Dials { blur: 11, light: 39 },
            leads: taskdeck_core::reminders::ReminderDefaults::default(),
            set_aside: None,
            weather_place: (WeatherSource::Home, None),
            draft: None,
            merge: None,
            picture: None,
            purge_preview: Err("device/wrong_mode"),
            restore_targets: Vec::new(),
            move_code: None,
            move_report: None,
            backup: BackupStatus::default(),
            backup_destinations: Vec::new(),
        }
    }

    /// The confirmed board's canonical bytes and the state hash of it and
    /// the current membership, in synced mode (devicectl's `board`, §19.2).
    pub fn confirmed_state(&self) -> Option<(&[u8], [u8; 32])> {
        self.confirmed.as_ref().map(|(b, h)| (&b[..], *h))
    }

    /// The board (device.md §17.5): the engine's pending view in synced
    /// mode, the local board in local-only mode.
    pub fn board(&self) -> &taskdeck_core::board::BoardData {
        &self.board
    }

    /// The view's version (device.md §17.5): `view_version` (synced) or the
    /// local-only counter.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The zone the view was built with (device.md §17.5).
    pub fn zone(&self) -> &dyn taskdeck_core::time::Zone {
        self.zone.zone()
    }

    /// The ranked item ids (device.md §17.5): `read::ranked_ids`.
    pub fn ranked_ids(&self, now: taskdeck_core::time::Instant) -> Vec<u64> {
        taskdeck_core::read::ranked_ids(&self.board, now, self.zone())
    }

    /// The shuffle seed (device.md §17.5): `read::shuffle_seed`.
    pub fn shuffle_seed(&self, now: taskdeck_core::time::Instant) -> u64 {
        taskdeck_core::read::shuffle_seed(now, self.zone())
    }

    /// The minutes behind on a day (device.md §17.5): `read::behind_minutes`.
    pub fn behind_minutes(&self, day: chrono::NaiveDate, now: taskdeck_core::time::Instant) -> i32 {
        taskdeck_core::read::behind_minutes(&self.board, day, now, self.zone())
    }

    /// The next free start on a day (device.md §17.5): `read::next_free_start`.
    pub fn next_free_start(&self, day: chrono::NaiveDate) -> i32 {
        taskdeck_core::read::next_free_start(&self.board, day, self.zone())
    }

    /// The inputs of a reflow on a day (device.md §17.5):
    /// `read::reflow_inputs` with this view's overlay.
    #[allow(clippy::type_complexity)] // the spec's signature (device.md §25)
    pub fn reflow_inputs(
        &self,
        day: chrono::NaiveDate,
    ) -> (Vec<taskdeck_core::planner::Flowable<(u64, u64)>>, Vec<(i32, i32)>) {
        taskdeck_core::read::reflow_inputs(&self.board, &self.overlay, day, self.zone())
    }

    /// An item's placements on a day; empty when it is not live (device.md
    /// §17.5): `planner::placements_for`.
    pub fn placements_for(&self, item: u64, day: chrono::NaiveDate) -> Vec<taskdeck_core::planner::DayPlacement> {
        match self.board.item(item) {
            Some(i) => taskdeck_core::planner::placements_for(i, day, self.zone()),
            None => Vec::new(),
        }
    }

    /// The archive, newest first (device.md §17.5): `read::archive_newest_first`.
    pub fn archive_newest_first(&self) -> Vec<&taskdeck_core::board::ArchiveRow> {
        taskdeck_core::read::archive_newest_first(&self.board).collect()
    }

    /// The archive by day (device.md §17.5): `read::archive_by_day`.
    #[allow(clippy::type_complexity)] // the spec's signature (device.md §25)
    pub fn archive_by_day(
        &self,
        from: chrono::NaiveDate,
        days: u32,
    ) -> Vec<Vec<(&taskdeck_core::board::ArchiveRow, &taskdeck_core::board::RowBlock)>> {
        taskdeck_core::read::archive_by_day(&self.board, from, days, self.zone())
    }

    /// The snapshot's input over this view (device.md §17.5): its overlay,
    /// `version`, `look` (none while there is no picture) and `dials`.
    fn snapshot_input(
        &self,
        from: chrono::NaiveDate,
        days: u32,
        now: taskdeck_core::time::Instant,
        ranked: Option<Vec<u64>>,
    ) -> taskdeck_core::snapshot::SnapshotInput<'_, dyn taskdeck_core::time::Zone + '_> {
        let look = self.picture().map(|p| taskdeck_core::snapshot::Look {
            id: p.id,
            aspect: 720.0 / 1560.0,
            top: format!("#{:02x}{:02x}{:02x}", p.top[0], p.top[1], p.top[2]),
        });
        taskdeck_core::snapshot::SnapshotInput {
            board: &self.board,
            overlay: &self.overlay,
            zone: self.zone(),
            now,
            from,
            days,
            version: self.version,
            ranked,
            look,
            dials: taskdeck_core::snapshot::Dials { blur: self.dials.blur, light: self.dials.light },
        }
    }

    /// A snapshot of days (device.md §17.5): `snapshot::snapshot`.
    pub fn snapshot(
        &self,
        from: chrono::NaiveDate,
        days: u32,
        now: taskdeck_core::time::Instant,
        ranked: Option<Vec<u64>>,
    ) -> taskdeck_core::snapshot::Snapshot {
        taskdeck_core::snapshot::snapshot(&self.snapshot_input(from, days, now, ranked))
    }

    /// A snapshot as the page's answer JSON (device.md §17.5):
    /// `snapshot::answer_snapshot`.
    pub fn answer_snapshot(
        &self,
        from: chrono::NaiveDate,
        days: u32,
        now: taskdeck_core::time::Instant,
    ) -> serde_json::Value {
        taskdeck_core::snapshot::answer_snapshot(&self.snapshot_input(from, days, now, None))
    }

    /// The reminders in a window (device.md §17.5): `reminders::reminders`
    /// with the leads of `device.tdk`.
    pub fn reminders(
        &self,
        from: taskdeck_core::time::Instant,
        until: taskdeck_core::time::Instant,
    ) -> Vec<taskdeck_core::reminders::Reminder> {
        taskdeck_core::reminders::reminders(&self.board, from, until, &self.leads)
    }

    /// The overlay (device.md §17.5).
    pub fn overlay(&self) -> &taskdeck_core::overlay::Overlay {
        &self.overlay
    }

    /// The weather: the report, when it was fetched and its place (device.md
    /// §17.5, §13.2); `None` until a round succeeded.
    pub fn weather(&self) -> Option<(&taskdeck_core::weather::Report, i64, WeatherSource)> {
        self.weather.as_ref().map(|w| (&*w.report, w.fetched_ms, w.source))
    }

    /// Each subscription's last good fetch, ascending id (device.md §25, §13.1.2 step 8).
    pub fn overlay_fetched(&self) -> &[(u64, i64)] {
        &self.overlay_fetched
    }

    /// The picture shown (device.md §17.5, §14.3): the phone's own
    /// picture's look while it has one, else none (the shared picture was
    /// removed, plan §3.5).
    pub fn picture(&self) -> Option<PictureView> {
        self.picture.as_ref().map(|p| PictureView {
            id: p.id.clone(),
            jpeg: p.look.clone(),
            top: p.top,
            aspect_milli: (picture::WIDE * 1000 + picture::TALL / 2) / picture::TALL,
        })
    }

    /// The pending marks (device.md §17.5): `Engine::pending()`; empty in
    /// local-only mode.
    pub fn pending_marks(&self) -> &[taskdeck_sync::PendingMark] {
        &self.pending
    }

    /// The notices (device.md §17.5, §17.7): `Engine::notices()`, decoded;
    /// empty in local-only mode.
    pub fn notices(&self) -> &[NoticeView] {
        &self.notices
    }

    /// Whether the notes merge is open (device.md §17.6), without copying
    /// its two texts: the notepad asks on every frame.
    pub fn notes_merge_open(&self) -> bool {
        self.merge.is_some()
    }
}

/// A picture ready to show (device.md §17.5, §14.2).
pub struct PictureView {
    pub id: String,
    pub jpeg: std::sync::Arc<Vec<u8>>,
    pub top: [u8; 3],
    pub aspect_milli: u32,
}

/// A notice as the facade shows it, engine.md's `NoticeEntry` (device.md §17.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeView {
    pub seq: u64,
    pub index: u32,
    pub dismissed: bool,
    pub record: NoticeRecord,
}

/// A notice or a refusal (device.md §17.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoticeRecord {
    Notice(taskdeck_core::apply::Notice),
    Refusal(taskdeck_core::apply::RefusalRecord),
}

/// The device status (device.md §17.8).
pub struct DeviceStatus {
    pub engine: Option<taskdeck_sync::Status>,
    pub mode: Mode,
    pub relay_address: Option<String>,
    pub socket_open: bool,
    pub requests_today: u32,
    pub weather_age_ms: Option<i64>,
    pub picture: PictureStatus,
    pub backup: BackupStatus,
    pub pairing: PairState,
    pub device_name: String,
    /// `device.tdk`'s (or `device.json`'s) `reminders` (§16): the leads
    /// `set_reminder_leads` stored, the defaults when unset.
    pub reminder_leads: taskdeck_core::reminders::ReminderDefaults,
    /// The folder of the data folder that a join or a "Create board from
    /// this folder" moved the local board into (`local-<stamp>` or
    /// `pre-sync-<stamp>`), until `ack_set_aside` (§18.2, §18.4).
    pub set_aside: Option<String>,
}

/// The state of the shared picture (device.md §17.8, §14.2).
pub enum PictureStatus {
    None,
    Ready,
    Failed { code: &'static str },
}

/// The notes draft (device.md §17.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub text: String,
    pub base_rev: u64,
    pub edited_ms: i64,
}

/// A notes merge to resolve (device.md §17.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotesMerge {
    pub mine: String,
    pub theirs: String,
    pub base_rev: u64,
    pub current_rev: u64,
}

/// What a purge would reach (device.md §17.8).
pub struct PurgePreview {
    pub reach_seq: u64,
    pub reach_ms: i64,
}

/// The state of a move (device.md §17.8).
pub struct MoveStatus {
    pub code: Option<String>,
    pub carried_through: Option<u64>,
    pub old_relay_answered: Option<bool>,
}

/// A running operation (device.md §17.8).
pub struct OpView {
    pub ticket: u64,
    pub kind: &'static str,
    pub stage: u8,
    pub started_ms: i64,
}

/// The result of a background sync (device.md §17.9).
pub struct BackgroundOutcome {
    pub synced: bool,
    pub queued: u32,
    pub head: u64,
}

/// The place the weather is for (device.md §16, §13.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherSource {
    Home,
    Own,
}

// ---------- flows (§18)

/// What a new board starts from (device.md §18.1, §18.2).
pub enum CreateSource {
    Empty,
    ThisFolder,
    Folder(std::path::PathBuf),
    CurrentBoard,
}

/// The arguments of a create or a trust reset (device.md §18.1, §18.6).
pub struct CreateRequest {
    pub relay_host: String,
    pub create_secret: zeroize::Zeroizing<String>,
    pub source: CreateSource,
    pub device_name: String,
}

/// A board being created; holds the seed, keys and genesis (device.md §18.1).
/// Every secret inside erases itself on drop (DEV-SHEET-001).
#[derive(zeroize::ZeroizeOnDrop)]
pub struct CreateFlow {
    #[zeroize(skip)]
    flow: Option<Box<create::Flow>>,
}

impl CreateFlow {
    /// The recovery sheet (device.md §18.1).
    pub fn sheet(&self) -> SheetData {
        match &self.flow {
            Some(f) => f.sheet(),
            None => SheetData {
                seed_groups: zeroize::Zeroizing::new(String::new()),
                relay_address: String::new(),
                recovery_fp: String::new(),
                release_fp: release_key::fingerprint(),
                date: chrono::NaiveDate::default(),
            },
        }
    }

    /// The import report of the source (device.md §18.1, §18.2).
    /// `None` for a source that is not a folder (`Empty`, `CurrentBoard`).
    pub fn import_report(&self) -> Option<&taskdeck_core::legacy::ImportReport> {
        self.flow.as_ref().and_then(|f| f.import_report())
    }

    /// Checks the typed sheet (device.md §18.1 step 6).
    pub fn confirm_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        self.flow.as_mut().ok_or_else(|| derr("device/closed"))?.confirm_sheet(typed)
    }

    /// Creates the board (device.md §18.1 steps 7 to 10); the facade then
    /// runs in synced mode.
    pub fn finish(mut self) -> Result<CreatedBoard, DeviceError> {
        let f = self.flow.take().ok_or_else(|| derr("device/closed"))?;
        f.finish()
    }
}

/// What the recovery sheet shows (device.md §18.1, §18.5).
pub struct SheetData {
    pub seed_groups: zeroize::Zeroizing<String>,
    pub relay_address: String,
    pub recovery_fp: String,
    pub release_fp: String,
    pub date: chrono::NaiveDate,
}

/// A created board (device.md §18.1).
pub struct CreatedBoard {
    pub address: String,
}

/// A recovery-key change in progress (device.md §18.5): the current and
/// the new seed live inside it, in types that erase themselves, and are
/// gone when `finish` returns or the flow is dropped (DEV-SHEET-001).
pub struct RecoveryChangeFlow {
    flow: Option<Box<recovery_change::Flow>>,
}

impl RecoveryChangeFlow {
    fn flow(&self) -> Result<&recovery_change::Flow, DeviceError> {
        self.flow.as_deref().ok_or_else(|| derr("device/pair_state"))
    }

    /// The current sheet as typed: its keys must be the membership's
    /// current recovery record's (`device/sheet_mismatch`, device.md §18.5).
    pub fn confirm_current_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        self.flow.as_deref_mut().ok_or_else(|| derr("device/pair_state"))?.confirm_current_sheet(typed)
    }

    /// The new recovery sheet (device.md §18.5).
    pub fn sheet(&self) -> SheetData {
        match self.flow() {
            Ok(f) => f.sheet(),
            Err(_) => SheetData {
                seed_groups: zeroize::Zeroizing::new(String::new()),
                relay_address: String::new(),
                recovery_fp: String::new(),
                release_fp: release_key::fingerprint(),
                date: chrono::NaiveDate::default(),
            },
        }
    }

    /// Checks the retyped new sheet, then the test backup (device.md §18.5).
    pub fn confirm_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        self.flow.as_deref_mut().ok_or_else(|| derr("device/pair_state"))?.confirm_sheet(typed)
    }

    /// Seals and appends the `K`-shape entry, then `recovery_register` once
    /// this device accepted it; the seq of the accepted entry (device.md
    /// §18.5). Both seeds are erased when it returns.
    pub fn finish(mut self) -> Result<u64, DeviceError> {
        let f = self.flow.take().ok_or_else(|| derr("device/pair_state"))?;
        f.finish()
    }
}

/// What the pairing device shows (device.md §18.3).
pub struct PairSheet {
    pub address_display: String,
    pub code_display: zeroize::Zeroizing<String>,
}

/// The state of a pairing (device.md §18.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairState {
    Idle,
    ShowingCode,
    ShowSas { digits: String },
    Registering,
    AskSas,
    Accepted,
    Joining,
    Done,
    Aborted { code: &'static str },
}

// ---------- backups (§15)

/// The kind of a backup destination (device.md §15.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationKind {
    Folder,
    Offline,
}

/// A backup destination (device.md §15.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub path: std::path::PathBuf,
    pub kind: DestinationKind,
    pub label: String,
}

/// The status of one destination (device.md §15.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestinationStatus {
    pub path: std::path::PathBuf,
    pub last_good_ms: Option<i64>,
    pub last_attempt_ms: Option<i64>,
    pub last_error: Option<&'static str>,
    pub files: u32,
    pub bytes: u64,
}

/// The backup status (device.md §15.6).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupStatus {
    pub off_reason: Option<&'static str>,
    pub destinations: Vec<DestinationStatus>,
    pub last_nightly_day: Option<chrono::NaiveDate>,
    pub last_segment: Option<(String, u64)>,
    pub alarms: Vec<&'static str>,
    pub pin_needed: Option<String>,
    /// The `before_ms` of a `Notify(PurgeBackups)` not yet acted on: the
    /// "delete old backups" prompt (§15.6), until `delete_backups_before`.
    pub purge_before_ms: Option<i64>,
    /// The seqs a segment skipped (§15.2: its start base was missing or did
    /// not list this device as current), from the latest that did.
    pub segment_gap: Option<(u64, u64)>,
}

// ---------- key stores (§12)

/// A store of storage keys `L_d` (device.md §12.1).
pub trait KeyStore: Send + Sync {
    /// The store's kind number (device.md §12.2).
    fn kind(&self) -> u8;
    /// Stores a key (device.md §12.1).
    fn create(&self, board: &[u8; 16], dev: &[u8; 16], key: &zeroize::Zeroizing<[u8; 32]>) -> Result<(), KeyStoreError>;
    /// Loads a key (device.md §12.1).
    fn load(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<zeroize::Zeroizing<[u8; 32]>, KeyStoreError>;
    /// Deletes a key (device.md §12.1).
    fn delete(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError>;
}

/// A key store failure (device.md §12.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStoreError {
    NotFound,
    CannotUnwrap,
    Unavailable,
    Failed,
}

/// The DPAPI key store (device.md §12.3, DEV-KEY-003): `L_d` protected with
/// `CryptProtectData` in user scope, `AD_L` as optional entropy, no UI, the
/// blob in `%LOCALAPPDATA%\TaskDeck\keys\<board hex>-<dev hex>.ldk`.
#[cfg(windows)]
pub struct DpapiKeyStore;

#[cfg(windows)]
impl KeyStore for DpapiKeyStore {
    fn kind(&self) -> u8 {
        1
    }
    fn create(&self, board: &[u8; 16], dev: &[u8; 16], key: &zeroize::Zeroizing<[u8; 32]>) -> Result<(), KeyStoreError> {
        platform::dpapi::create(&platform::dpapi::keys_dir()?, board, dev, key, &platform::ad_l(board, dev))
    }
    fn load(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<zeroize::Zeroizing<[u8; 32]>, KeyStoreError> {
        platform::dpapi::load(&platform::dpapi::keys_dir()?, board, dev, &platform::ad_l(board, dev))
    }
    fn delete(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError> {
        platform::dpapi::delete(&platform::dpapi::keys_dir()?, board, dev)
    }
}

/// The login Keychain key store (device.md §12.4, DEV-KEY-004): a generic
/// password item of the default keychain, service `TaskDeck storage key`,
/// account `<board hex>.<dev hex>`, data `L_d`.
#[cfg(target_os = "macos")]
pub struct KeychainKeyStore;

#[cfg(target_os = "macos")]
impl KeyStore for KeychainKeyStore {
    fn kind(&self) -> u8 {
        2
    }
    fn create(&self, board: &[u8; 16], dev: &[u8; 16], key: &zeroize::Zeroizing<[u8; 32]>) -> Result<(), KeyStoreError> {
        platform::keychain::create(&platform::keychain::default_keychain()?, board, dev, key)
    }
    fn load(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<zeroize::Zeroizing<[u8; 32]>, KeyStoreError> {
        platform::keychain::load(&platform::keychain::default_keychain()?, board, dev)
    }
    fn delete(&self, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), KeyStoreError> {
        platform::keychain::delete(&platform::keychain::default_keychain()?, board, dev)
    }
}

/// The key store of this platform (device.md §12.2): `DpapiKeyStore` on
/// Windows, `KeychainKeyStore` on macOS; `None` elsewhere (Linux release
/// builds have none; Android's is `taskdeck-android`'s, §12.5).
#[cfg(windows)]
pub fn platform_key_store() -> Option<std::sync::Arc<dyn KeyStore>> {
    Some(std::sync::Arc::new(DpapiKeyStore))
}

/// The key store of this platform (device.md §12.2): `KeychainKeyStore`.
#[cfg(target_os = "macos")]
pub fn platform_key_store() -> Option<std::sync::Arc<dyn KeyStore>> {
    Some(std::sync::Arc::new(KeychainKeyStore))
}

/// The key store of this platform (device.md §12.2): none here.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn platform_key_store() -> Option<std::sync::Arc<dyn KeyStore>> {
    None
}

// The test key stores `FileKeyStore` and `MemoryKeyStore` (device.md §12.6,
// §11.1 item 4) live in `keystore`.
#[cfg(feature = "test-trust")]
pub mod keystore;
#[cfg(feature = "test-trust")]
pub use keystore::{FileKeyStore, MemoryKeyStore};

// AndroidKeyStore lives in taskdeck-android (device.md §12.5) and implements KeyStore there (bridge.md §21).

// ---------- the store and its file layer (§6, §7)

/// The file system calls of the store, its write boundaries (device.md §7.1).
pub trait FileLayer: Send + Sync {
    /// Creates a directory (device.md §7.1).
    fn create_dir(&self, path: &std::path::Path) -> std::io::Result<()>;
    /// Creates or truncates a file and writes all of `bytes` (device.md §7.1).
    fn write_new(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()>;
    /// Appends to a file (device.md §7.1).
    fn append(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()>;
    /// Syncs a file (device.md §7.1).
    fn sync(&self, path: &std::path::Path) -> std::io::Result<()>;
    /// Renames a file (device.md §7.1).
    fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()>;
    /// Removes a file (device.md §7.1).
    fn remove(&self, path: &std::path::Path) -> std::io::Result<()>;
    /// Truncates a file to `len` (device.md §7.1).
    fn truncate(&self, path: &std::path::Path, len: u64) -> std::io::Result<()>;
    /// Syncs a directory (device.md §7.1).
    fn sync_dir(&self, dir: &std::path::Path) -> std::io::Result<()>;
    /// Reads a file (device.md §7.1).
    fn read(&self, path: &std::path::Path) -> std::io::Result<Vec<u8>>;
    /// Lists a directory (device.md §7.1).
    fn list(&self, dir: &std::path::Path) -> std::io::Result<Vec<std::ffi::OsString>>;
    /// Whether a path exists (device.md §7.1).
    fn exists(&self, path: &std::path::Path) -> bool;
}

/// The real file layer (device.md §7.1).
pub struct OsFiles;

// `impl FileLayer for OsFiles` is in `store::os_files` (device.md §7.1).

/// The file layer of the crash tests (device.md §7.6, §11.1 item 5).
#[cfg(feature = "test-trust")]
pub struct CrashFiles {
    pub inner: OsFiles,
    pub crash_at: u64,
}

#[cfg(feature = "test-trust")]
impl FileLayer for CrashFiles {
    fn create_dir(&self, path: &std::path::Path) -> std::io::Result<()> {
        unimplemented!()
    }
    fn write_new(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
        unimplemented!()
    }
    fn append(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
        unimplemented!()
    }
    fn sync(&self, path: &std::path::Path) -> std::io::Result<()> {
        unimplemented!()
    }
    fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
        unimplemented!()
    }
    fn remove(&self, path: &std::path::Path) -> std::io::Result<()> {
        unimplemented!()
    }
    fn truncate(&self, path: &std::path::Path, len: u64) -> std::io::Result<()> {
        unimplemented!()
    }
    fn sync_dir(&self, dir: &std::path::Path) -> std::io::Result<()> {
        unimplemented!()
    }
    fn read(&self, path: &std::path::Path) -> std::io::Result<Vec<u8>> {
        unimplemented!()
    }
    fn list(&self, dir: &std::path::Path) -> std::io::Result<Vec<std::ffi::OsString>> {
        unimplemented!()
    }
    fn exists(&self, path: &std::path::Path) -> bool {
        unimplemented!()
    }
}

// ---------- adapters (decision D6, §4.1)

/// `CoreMachine` (`taskdeck_sync::StateMachine` over `taskdeck-core`) and
/// `SealSealer` (`taskdeck_sync::Sealer` over `taskdeck-seal`), device.md §25.
pub mod adapt;
pub use adapt::{CoreMachine, SealSealer};

// ---------- test-only (§11)

/// The fetchers' test hooks (device.md §11.1 item 8).
#[cfg(feature = "test-trust")]
pub use fetch::{TestHooks, set_test_hooks};
/// devicectl's `--abort-at <point>`: the process aborts when it reaches
/// that named point, as a power cut would stop it there.
#[cfg(feature = "test-trust")]
static ABORT_AT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Sets the point of `--abort-at` for this process.
#[cfg(feature = "test-trust")]
pub fn set_abort_at(point: Option<String>) {
    if let Ok(mut g) = ABORT_AT.lock() {
        *g = point;
    }
}

/// Aborts the process at `point` when `--abort-at` names it (test-trust
/// builds only; nothing otherwise).
#[inline]
pub(crate) fn crash_point(point: &str) {
    #[cfg(feature = "test-trust")]
    if ABORT_AT.lock().is_ok_and(|g| g.as_deref() == Some(point)) {
        std::process::abort();
    }
    #[cfg(not(feature = "test-trust"))]
    let _ = point;
}

/// The marker every build with `test-trust` contains (device.md §11.1 item 7, DEV-TRUST-002).
#[cfg(feature = "test-trust")]
pub const TEST_TRUST_MARKER: &str = "taskdeck-test-trust-enabled-6f1c2a";

/// The injectable clock (device.md §11.1 item 5).
#[cfg(feature = "test-trust")]
pub trait TestClock: Send + Sync {
    /// The wall clock in milliseconds (device.md §11.1 item 5).
    fn wall_ms(&self) -> i64;
    /// The monotonic clock in milliseconds (device.md §11.1 item 5).
    fn mono_ms(&self) -> u64;
}

#[cfg(test)]
mod tests {
    use getrandom as _;
    use tempfile as _;

    #[test]
    fn the_shell_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "taskdeck-device");
    }

    /// Pins the signature of `Published::overlay_fetched` (device.md §25, DEV-ICS-011);
    /// it compiles only while the method exists as written. Nothing is called.
    #[test]
    fn overlay_fetched_has_the_spec_signature() {
        let _: for<'a> fn(&'a super::Published) -> &'a [(u64, i64)] =
            super::Published::overlay_fetched;
    }
}

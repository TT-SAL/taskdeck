//! The identity flows on the sync thread (device.md §17.2 `forget_identity`,
//! §18.1 `resume_create` and `abandon_create`, §18.4 `re_pair`).

use std::path::Path;
use std::sync::mpsc::Sender;

use taskdeck_sync::{Bootstrap, Event, UserAction};
use zeroize::Zeroizing;

use crate::net::Job;
use crate::runtime::{Runtime, err, later};
use crate::store::{self, IdentityStore};
use crate::{DeviceError, KeyStoreError, Mode};

/// What `resume_create` needs for §18.1 step 8, read from the pending
/// identity directory.
pub(crate) struct Resume {
    pub(crate) host: String,
    pub(crate) board: [u8; 16],
    pub(crate) door: [u8; 5],
    pub(crate) body: Vec<u8>,
    /// `genesis.tdb` and the `snapshot` object of the Genesis item, whose
    /// SHA-256 they matched, for an imported board.
    pub(crate) genesis: Option<(Vec<u8>, taskdeck_seal::GenesisSnapshot)>,
    /// Whether step 10 sets the plain files aside (§18.2): this folder's
    /// plain files import to the genesis board, which is not empty.
    pub(crate) set_aside: bool,
    /// A reset trust (`CurrentBoard`, §18.6): the genesis board, the
    /// confirmed board at the time its sheet was drawn. Its resume closes
    /// the old board before step 10, and only while that board is unchanged.
    pub(crate) reset_from: Option<Vec<u8>>,
    /// A reset trust whose close of the old board an earlier try began
    /// (`create::close_begun`): the board may have changed since, and only
    /// the close's own outcome decides (§18.6).
    pub(crate) close_begun: bool,
}

pub(crate) enum IdentityCall {
    Forget { board: [u8; 16], dev: [u8; 16], reply: Sender<Result<(), DeviceError>> },
    Abandon { reply: Sender<Result<(), DeviceError>> },
    ResumePrepare { reply: Sender<Result<Resume, DeviceError>> },
    RePair {
        host: String,
        board: [u8; 16],
        door: [u8; 5],
        code: Zeroizing<String>,
        name: String,
        reply: Sender<Result<(), DeviceError>>,
    },
}

impl IdentityCall {
    pub(crate) fn refuse(self, e: DeviceError) {
        match self {
            IdentityCall::Forget { reply, .. } | IdentityCall::Abandon { reply } | IdentityCall::RePair { reply, .. } => {
                let _ = reply.send(Err(e));
            }
            IdentityCall::ResumePrepare { reply } => {
                let _ = reply.send(Err(e));
            }
        }
    }
}

const WRITE_FAILED: &str = "device/write_failed";

/// Removes an identity directory: every file, `store.tds` last, then the
/// directory, then `sync_dir` of `sync/` (§17.2 `forget_identity`). The
/// file layer has no directory calls beyond `create_dir`, so the
/// directories themselves are removed through `std::fs` (finding f5-*).
///
/// Never through a link (DEV-FACADE-013): a link in the directory is removed
/// itself, what it leads to is not this device's; and a directory that is a
/// link is not one this crate made.
fn remove_identity_dir(rt: &Runtime, dir: &Path) -> Result<(), DeviceError> {
    // The kind of the entry itself, whatever a link leads to.
    let is_dir = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.is_dir());
    match is_dir(dir) {
        Ok(true) => {}
        Ok(false) => return Err(err(WRITE_FAILED)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(err(WRITE_FAILED)),
    }
    fn files_in(rt: &Runtime, dir: &Path) -> Result<(), DeviceError> {
        let names = rt.files.list(dir).map_err(|_| err(WRITE_FAILED))?;
        for n in names {
            let p = dir.join(&n);
            if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
                files_in(rt, &p)?;
                std::fs::remove_dir(&p).map_err(|_| err(WRITE_FAILED))?;
            } else if n != store::STORE_TDS_NAME {
                // A link to a directory is removed as a directory on Windows.
                rt.files.remove(&p).or_else(|_| std::fs::remove_dir(&p)).map_err(|_| err(WRITE_FAILED))?;
            }
        }
        Ok(())
    }
    files_in(rt, dir)?;
    let tds = dir.join(store::STORE_TDS_NAME);
    if rt.files.exists(&tds) {
        rt.files.remove(&tds).map_err(|_| err(WRITE_FAILED))?;
    }
    std::fs::remove_dir(dir).map_err(|_| err(WRITE_FAILED))?;
    rt.files.sync_dir(&store::sync_dir(&rt.data_dir)).map_err(|_| err(WRITE_FAILED))
}

/// Removes a file of `sync/` and syncs the directory (the remove procedure).
fn remove_sync_file(rt: &Runtime, name: &str) -> Result<(), DeviceError> {
    let sync = store::sync_dir(&rt.data_dir);
    let p = sync.join(name);
    if rt.files.exists(&p) {
        rt.files.remove(&p).map_err(|_| err(WRITE_FAILED))?;
        rt.files.sync_dir(&sync).map_err(|_| err(WRITE_FAILED))?;
    }
    Ok(())
}

fn key_delete(rt: &Runtime, board: &[u8; 16], dev: &[u8; 16]) -> Result<(), DeviceError> {
    match rt.key_store.delete(board, dev) {
        Ok(()) | Err(KeyStoreError::NotFound) => Ok(()),
        Err(_) => Err(err("device/keystore_failed")),
    }
}

impl Runtime {
    pub(crate) fn identity_call(&mut self, c: IdentityCall) {
        match c {
            IdentityCall::Forget { board, dev, reply } => {
                let r = self.forget(board, dev);
                self.deferred.push(later(reply, r));
            }
            IdentityCall::Abandon { reply } => {
                let r = self.abandon_create();
                self.deferred.push(later(reply, r));
            }
            IdentityCall::ResumePrepare { reply } => {
                let r = self.resume_prepare();
                self.deferred.push(later(reply, r));
            }
            IdentityCall::RePair { host, board, door, code, name, reply } => self.re_pair(host, board, door, code, name, reply),
        }
        // `forget_identity` and `abandon_create` may remove `pending.tds`.
        self.refresh_create_pending();
    }

    /// `forget_identity` (§17.2): the key-store entry, then the directory;
    /// the active identity only in `KeyLost` mode, `active.tds` first, after
    /// which the facade continues in local-only mode (DEV-FACADE-009).
    fn forget(&mut self, board: [u8; 16], dev: [u8; 16]) -> Result<(), DeviceError> {
        let active = store::read_active(&*self.files, &self.data_dir)?;
        let is_active = active == Some((board, dev));
        if is_active && self.mode != Mode::KeyLost {
            return Err(err("device/identity_active"));
        }
        if is_active {
            remove_sync_file(self, store::ACTIVE_TDS_NAME)?;
        }
        key_delete(self, &board, &dev)?;
        remove_identity_dir(self, &store::identity_dir(&self.data_dir, &board, &dev))?;
        if store::read_pending(&*self.files, &self.data_dir)? == Some((board, dev)) {
            remove_sync_file(self, store::PENDING_TDS_NAME)?;
        }
        self.identities = store::identities(&*self.files, &self.data_dir);
        if is_active {
            self.mode = Mode::LocalOnly;
            let now = self.wall_ms();
            let l = crate::local::open(self.files.clone(), &self.data_dir, now, self.zone.zone(), &self.default_name)?;
            self.plain = Some(Box::new(l.board));
            self.dirty.overlay = true;
            self.mark_mode();
        }
        self.dirty.status = true;
        Ok(())
    }

    /// `abandon_create` (§18.1): the pending identity directory, its
    /// key-store entry and `pending.tds` removed.
    fn abandon_create(&mut self) -> Result<(), DeviceError> {
        let Some((board, dev)) = store::read_pending(&*self.files, &self.data_dir)? else {
            self.pending_create = None;
            return Ok(());
        };
        self.pending_create = None;
        key_delete(self, &board, &dev)?;
        remove_identity_dir(self, &store::identity_dir(&self.data_dir, &board, &dev))?;
        remove_sync_file(self, store::PENDING_TDS_NAME)?;
        self.identities = store::identities(&*self.files, &self.data_dir);
        self.dirty.status = true;
        Ok(())
    }

    /// `resume_create` (§18.1), its sync-thread half: the pending identity
    /// directory opened and held as the create in progress, and what step 8
    /// sends, from its `bootstrap.tdk` and the anchor of its `identity.tdk`.
    fn resume_prepare(&mut self) -> Result<Resume, DeviceError> {
        let Some((board, dev)) = store::read_pending(&*self.files, &self.data_dir)? else {
            return Err(err("device/create_failed"));
        };
        let dir = store::identity_dir(&self.data_dir, &board, &dev);
        let l_d = self.key_store.load(&board, &dev).map_err(|e| match e {
            KeyStoreError::Unavailable => err("device/keystore_unavailable"),
            _ => err("device/keystore_failed"),
        })?;
        let opened = IdentityStore::open(self.files.clone(), &dir, board, dev, &l_d, self.build_id(), self.wall_ms())?;
        let (host, door, frame_1, genesis_board) = match &opened.loaded.bootstrap {
            Some(Bootstrap::Genesis { board: bytes, frame_1, relay }) => (relay.host.clone(), relay.door, frame_1.clone(), bytes.clone()),
            _ => return Err(err("device/create_failed")),
        };
        let sealer = opened.sealer()?;
        // §18.1: the sealed genesis snapshot is `genesis.tdb`, whose SHA-256
        // must be the one the Genesis item names; both or neither exist.
        let genesis = match (sealer.genesis_snapshot_ref(&frame_1), opened.store.read_genesis_blob()?) {
            (None, None) => None,
            (Some(r), Some(bytes)) => {
                use sha2::Digest as _;
                let got: [u8; 32] = sha2::Sha256::digest(&bytes).into();
                if !bool::from(subtle::ConstantTimeEq::ct_eq(&got[..], &r.sha256[..])) || bytes.len() as u64 != r.size {
                    return Err(err("device/create_failed"));
                }
                Some((bytes, r))
            }
            _ => return Err(err("device/create_failed")),
        };
        // fit f6-4: step 7 recorded the source. A create from this folder
        // sets the plain files aside at its end, as `finish` would have. A
        // reset trust (`CurrentBoard`, §18.6) resumes only in synced mode,
        // beside the board it replaces, which it must close before step 10;
        // every other create only outside synced mode, as it began.
        let (set_aside, reset) = match opened.store.settings().create_source {
            Some(store::CreateSourceKind::ThisFolder) => (true, false),
            Some(store::CreateSourceKind::CurrentBoard) => (false, true),
            Some(_) => (false, false),
            None => return Err(err("device/create_failed")),
        };
        if reset != self.synced.is_some() {
            return Err(err("device/wrong_mode"));
        }
        let (rsign_pk, salt) = sealer.anchor_public().ok_or_else(|| err("device/create_failed"))?;
        let keys = sealer.device_keys().ok_or_else(|| err("device/create_failed"))?;
        let pk = keys.public();
        let body = crate::create::create_body(&rsign_pk, &salt, &pk.dev.0, &pk.sign_pk, &frame_1);
        let close_begun = reset && crate::create::close_begun(self, &host, door).is_some();
        self.pending_create = Some(opened.store);
        Ok(Resume { host, board, door, body, genesis, set_aside, reset_from: reset.then_some(genesis_board), close_begun })
    }

    /// `re_pair` (§18.4): `User(ExportUnsent)` (whose `Unsent` is written
    /// to `unsent.tdk` of the old identity directory in the same `handle`
    /// call), the old engine set down, then the join as `join` makes it.
    fn re_pair(
        &mut self,
        host: String,
        board: [u8; 16],
        door: [u8; 5],
        code: Zeroizing<String>,
        name: String,
        reply: Sender<Result<(), DeviceError>>,
    ) {
        let Some(s) = self.synced.as_ref() else {
            self.deferred.push(later(reply, Err(err("device/wrong_mode"))));
            return;
        };
        let st = s.engine.status();
        if st.halt.is_none() && st.stops.is_empty() {
            // Only a revoked, halted, stranded or closed identity re-pairs.
            self.deferred.push(later(reply, Err(err("engine/not_eligible"))));
            return;
        }
        self.repair = None;
        self.feed(Event::User(UserAction::ExportUnsent));
        if self.repair.is_none() {
            self.deferred.push(later(reply, Err(err(WRITE_FAILED))));
            return;
        }
        // The old engine stops here; its state is durable (§7.6).
        self.synced = None;
        self.net.submit(Job::Configure(None));
        self.mode = Mode::LocalOnly;
        self.relay_address = None;
        self.mark_mode();
        self.join(host, board, door, code, name, reply);
    }

    /// `Notify(Unsent)` (§18.4): made durable in `unsent.tdk` of the old
    /// identity directory before the join starts (DEV-PAIR-005).
    pub(crate) fn unsent(&mut self, commands: Vec<Vec<u8>>, from_device_no: u16, origin_state: Vec<u8>) {
        let Some(s) = self.synced.as_mut() else { return };
        if s.store.write_unsent(from_device_no, &origin_state, &commands).is_err() {
            return;
        }
        let old_dir = s.store.dir().to_path_buf();
        self.repair = Some(crate::ops::RePair { commands, from_device_no, origin_state, old_dir, sent: false, order: None });
    }

    /// A re-pair whose join ended without joining goes back to the old
    /// identity, which is still the active one.
    pub(crate) fn check_repair_abort(&mut self) {
        if self.repair.as_ref().is_some_and(|r| !r.sent)
            && self.synced.is_none()
            && matches!(self.pair.state(), crate::PairState::Aborted { .. })
        {
            self.repair = None;
            let _ = self.reopen();
        }
    }
}

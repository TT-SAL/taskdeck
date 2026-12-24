//! Creating a board (device.md §18.1) and persisting a join (§18.3): the
//! keys and the genesis frame drawn at `begin_create`, the sheet and its
//! retyping with the test backup, the inactive identity directory, the
//! relay's `create`, the token, the activation and the reopen in synced
//! mode; and, for a joining device, its identity directory from the
//! pairing machine's `Joined`.
//!
//! Every source is built: `Empty`, `ThisFolder` and `Folder(path)` (the
//! plain files imported with `legacy::import`, §18.2), `CurrentBoard` (reset
//! trust, §18.6). A genesis board that is not `BoardData::empty()` gets its
//! genesis snapshot (seal.md §20.4, fit f1-5), kept in `genesis.tdb` and
//! uploaded with the board's first token (purpose 3).

use std::sync::Arc;
use std::time::Duration;

use subtle::ConstantTimeEq;
use taskdeck_core::board::BoardData;
use taskdeck_core::ids::IdMinter;
use taskdeck_seal::pair::Bundle;
use taskdeck_seal::{
    BackupContent, BackupInput, BoardId, DeviceKeys, Entropy, EpochRoot, GenesisAnchor, HistoryRecord, Membership,
    OsEntropy, ReceiptInput, RecoveryPublic, RecoverySeed, SnapshotBody,
};
use taskdeck_sync::{Bootstrap, RelayTarget, SnapshotMaterial, StateMachine};
use zeroize::Zeroizing;

use crate::adapt::{GenesisBlob, GenesisInput, SealSealer};
use crate::net::{Auth, Fail, Job, Method, Req, Resp, wire};
use crate::runtime::{Call, Runtime, ask, err};
use crate::store::{self, DeviceSettings, FolderState, NewIdentity, RelayToken, StoreDescriptor};
use crate::strict_json::{Obj, hex};
use crate::{CoreMachine, CreateRequest, CreateSource, CreatedBoard, DeviceError, Mode, SheetData};

/// What a create flow holds between its calls (device.md §18.1): every
/// secret in a type that erases itself on drop (DEV-SHEET-001).
pub(crate) struct Flow {
    pub(crate) inner: Arc<crate::Inner>,
    host: String,
    create_secret: Zeroizing<String>,
    seed: RecoverySeed,
    salt: [u8; 16],
    /// A copy of the device keys the sealer took: the test backup's writer.
    keys: DeviceKeys,
    root1: EpochRoot,
    l_d: Zeroizing<[u8; 32]>,
    board: [u8; 16],
    dev: [u8; 16],
    door: [u8; 5],
    genesis: Vec<u8>,
    frame_1: Vec<u8>,
    identity: Zeroizing<Vec<u8>>,
    name: String,
    at_ms: i64,
    confirmed: bool,
    recovery: RecoveryPublic,
    /// The sealed genesis snapshot, for a genesis board that is not empty.
    genesis_blob: Option<GenesisBlob>,
    source: Kind,
    _hold: Option<CreateHold>,
    /// The import report of a folder source (§18.1 step 2).
    report: Option<taskdeck_core::legacy::ImportReport>,
}

/// Which of §18.1's sources a flow creates from: what step 10 does after
/// the activation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Empty,
    ThisFolder,
    Folder,
    CurrentBoard,
}

/// Held by a flow from this folder from its import on: its drop, finished
/// or not, lifts the hold on local submits (fit f6-9); a pending create
/// keeps its own (`pending.tds`).
pub(crate) struct CreateHold(Arc<crate::Inner>);

impl Drop for CreateHold {
    fn drop(&mut self) {
        if let Ok(g) = self.0.tx.lock()
            && let Some(t) = g.as_ref()
        {
            let _ = t.send(crate::runtime::Msg::Call(Call::CreateFlowEnded));
        }
    }
}

/// The source of step 2 that the sync thread reads (`Call::GenesisBoard`).
pub(crate) enum SourceArg {
    ThisFolder,
    Folder(std::path::PathBuf),
}

/// The inactive identity directory of §18.1 step 7.
pub(crate) struct Persist {
    board: [u8; 16],
    dev: [u8; 16],
    created_ms: i64,
    identity: Zeroizing<Vec<u8>>,
    settings: DeviceSettings,
    bootstrap: Bootstrap,
    l_d: Zeroizing<[u8; 32]>,
    genesis_blob: Option<Vec<u8>>,
    /// Reset trust: the old identity stays active and synced until step 10.
    beside_synced: bool,
}

fn se(e: taskdeck_seal::SealError) -> DeviceError {
    err(e.code())
}

fn copy_keys(k: &DeviceKeys) -> Result<DeviceKeys, DeviceError> {
    DeviceKeys::from_identity_bytes(&k.to_identity_bytes()).map_err(se)
}

/// A request through `taskdeck-https`, waited for on the caller's thread.
pub(crate) fn net_call(inner: &crate::Inner, req: Req) -> Result<Resp, Fail> {
    let (tx, rx) = std::sync::mpsc::channel();
    let reply = Box::new(move |r: Result<Resp, Fail>| {
        let _ = tx.send(r);
    });
    if !inner.net.submit(Job::Raw { req, reply }) {
        return Err(Fail::Unreachable);
    }
    rx.recv_timeout(Duration::from_secs(60)).unwrap_or(Err(Fail::Unreachable))
}

/// A refusal answer as the facade's error (its code and HTTP status).
pub(crate) fn relay_error(r: &Result<Resp, Fail>) -> DeviceError {
    match r {
        Err(Fail::Insecure) => err("device/insecure_url"),
        Err(Fail::Unreachable) => err("device/create_failed"),
        Ok(resp) => match wire::parse_refusal(resp.status, &resp.body) {
            Some(rf) => DeviceError { code: relay_code(&rf.code), status: Some(rf.status), message: None },
            None => DeviceError { code: "device/create_failed", status: Some(resp.status), message: None },
        },
    }
}

/// The codes `create` and `door` can answer (relay.md §10.2, §10.9, §19).
fn relay_code(c: &str) -> &'static str {
    const KNOWN: &[&str] = &[
        "relay/create_disabled",
        "relay/unauthorized",
        "relay/exists",
        "relay/bad_genesis",
        "relay/bad_body",
        "relay/not_found",
    ];
    KNOWN.iter().find(|k| **k == c).copied().unwrap_or("device/create_failed")
}

/// The relay host of a `CreateRequest` (§18.1 step 1): `https://` may lead;
/// with `test-trust`, `http://` may lead a loopback host (§11.1 item 1);
/// then relay.md §5.4 step 4 and seal.md §5.4.
pub(crate) fn relay_host(text: &str) -> Result<String, DeviceError> {
    let t = text.trim();
    let t = match t.get(..8) {
        Some(p) if p.eq_ignore_ascii_case("https://") => &t[8..],
        _ => {
            #[cfg(feature = "test-trust")]
            if let Some(rest) = t.get(..7).filter(|p| p.eq_ignore_ascii_case("http://")).map(|_| &t[7..]) {
                let h = wire::normalise_host(rest.trim_end_matches('/')).map_err(err)?;
                return if wire::is_loopback(&h) { Ok(h) } else { Err(err("device/insecure_url")) };
            }
            if t.contains("://") {
                return Err(err("device/insecure_url"));
            }
            t
        }
    };
    wire::normalise_host(t.trim_end_matches('/')).map_err(err)
}

/// `begin_create` (§18.1 steps 1 to 4).
pub(crate) fn begin(inner: &Arc<crate::Inner>, request: CreateRequest) -> Result<Flow, DeviceError> {
    // 1.
    if !inner.desktop {
        return Err(err("device/not_on_this_platform"));
    }
    // A cloud-synced folder is refused here, before any request and before the
    // sheet, so that nothing is printed for a board `persist` would refuse (§5.3).
    if inner.cloud {
        return Err(err("device/cloud_folder"));
    }
    // `CurrentBoard` needs the synced board (§18.6); the others start from
    // local-only or key-lost mode.
    let kind = match &request.source {
        CreateSource::Empty => Kind::Empty,
        CreateSource::ThisFolder => Kind::ThisFolder,
        CreateSource::Folder(_) => Kind::Folder,
        CreateSource::CurrentBoard => Kind::CurrentBoard,
    };
    let view = inner.shared.view();
    if (view.mode == Mode::Synced) != (kind == Kind::CurrentBoard) {
        return Err(err("device/wrong_mode"));
    }
    // A create or reset trust that failed after step 7 waits in
    // `pending.tds` for `resume_create` or `abandon_create`; a new one would
    // print another sheet, for a board `persist` refuses or that orphans the
    // first (§18.1, §18.6).
    if view.create_pending {
        return Err(err("device/create_pending"));
    }
    let host = relay_host(&request.relay_host)?;
    let secret = request.create_secret;
    if secret.len() != 64 || !secret.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(err("device/create_secret"));
    }
    // 2. The genesis board: the canonical bytes of the empty board, of the
    // source's import (`legacy::import`, read on the sync thread with the
    // device's file layer), or the engine's confirmed board unchanged.
    let sm = CoreMachine::new();
    let empty = sm.canonical_bytes(&BoardData::empty());
    let mut hold = None;
    let (genesis, report) = match request.source {
        CreateSource::Empty => (empty.clone(), None),
        CreateSource::ThisFolder => {
            let (b, r) = ask(&inner.tx, |reply| Call::GenesisBoard { source: SourceArg::ThisFolder, reply })??;
            hold = Some(CreateHold(inner.clone()));
            (b, Some(r))
        }
        CreateSource::Folder(p) => {
            let (b, r) = ask(&inner.tx, |reply| Call::GenesisBoard { source: SourceArg::Folder(p), reply })??;
            (b, Some(r))
        }
        CreateSource::CurrentBoard => match view.confirmed_state() {
            Some((bytes, _)) => (bytes.to_vec(), None),
            None => return Err(err("device/wrong_mode")),
        },
    };
    drop(view);
    // seq 1 fixes rules version 1 (seal.md §12.2), and the engine refuses a
    // genesis board of another (`engine/bad_genesis`, ENG-BOOT-004): refused
    // here, before any request (fit f6-2).
    let board_data = BoardData::from_canonical_bytes(&genesis).map_err(|_| err("engine/bad_genesis"))?;
    if board_data.rules != 1 {
        return Err(err("engine/bad_genesis"));
    }
    let snapshot_board = (genesis != empty).then_some(genesis.as_slice());
    // 3. Keys first, then the door.
    let seed = RecoverySeed::generate(&mut OsEntropy).map_err(se)?;
    let recovery = seed.keys();
    let mut salt = [0u8; 16];
    OsEntropy.fill(&mut salt).map_err(se)?;
    let keys = DeviceKeys::generate(&mut OsEntropy).map_err(se)?;
    let mut l_d = Zeroizing::new([0u8; 32]);
    OsEntropy.fill(&mut l_d[..]).map_err(se)?;
    let root1 = EpochRoot::generate(&mut OsEntropy).map_err(se)?;
    let rp = recovery.public();
    let board = taskdeck_seal::board_id(&rp.sign_pk, &salt);
    let dev = keys.public().dev.0;
    let req = Req {
        method: Method::Get,
        host: host.clone(),
        path: format!("/v1/b/{}/door", hex(&board.0)),
        auth: Auth::Create(secret.clone()),
        proof: None,
        body: None,
        limit: wire::JSON_MAX,
    };
    let r = net_call(inner, req);
    let door = match &r {
        Ok(resp) if resp.status == 200 => wire::json_obj(&resp.body)
            .and_then(|mut o: Obj| {
                let d: [u8; 5] = o.hex("door")?;
                o.finish()?;
                Some(d)
            })
            .ok_or_else(|| err("device/bad_answer"))?,
        _ => return Err(relay_error(&r)),
    };
    // 4. Seq 1.
    let at_ms = inner.clock.wall_ms();
    let writer = copy_keys(&keys)?;
    let (sealer, frame_1, genesis_blob) = SealSealer::create(GenesisInput {
        recovery: &recovery,
        salt,
        keys,
        root1: EpochRoot::from_bytes(*root1.to_bytes()),
        device_name: &request.device_name,
        at_ms,
        board_hash: sm.board_hash(&board_data),
        board: snapshot_board,
    })
    .map_err(|e| err(e.code))?;
    let identity = taskdeck_sync::Sealer::export_identity(&sealer);
    drop(sealer);
    Ok(Flow {
        inner: inner.clone(),
        host,
        create_secret: secret,
        seed,
        salt,
        keys: writer,
        root1,
        l_d,
        board: board.0,
        dev,
        door,
        genesis,
        frame_1,
        identity,
        name: request.device_name,
        at_ms,
        confirmed: false,
        recovery: rp,
        genesis_blob,
        source: kind,
        _hold: hold,
        report,
    })
}

/// §18.1 step 2 for a folder source, on the sync thread: the source's
/// `.lock` free (DEV-LOCK-004; this data folder's is the facade's own), its
/// plain files read with its own `userconfig.toml` (DEV-CREATE-007), and
/// `legacy::import` (`core.md` §15); a failure is `device/legacy_unreadable`
/// with the report's kind and ids. The genesis board's canonical bytes.
pub(crate) fn genesis_board(
    rt: &Runtime,
    source: &SourceArg,
) -> Result<(Vec<u8>, taskdeck_core::legacy::ImportReport), DeviceError> {
    let dir = match source {
        SourceArg::ThisFolder => rt.data_dir.clone(),
        SourceArg::Folder(p) => {
            if store::lock_held_elsewhere(p) {
                return Err(err("device/folder_locked"));
            }
            p.clone()
        }
    };
    import_with_report(&*rt.files, &dir)
}

/// The canonical bytes of `legacy::import` of a folder's plain files.
pub(crate) fn import_bytes(files: &dyn crate::FileLayer, dir: &std::path::Path) -> Result<Vec<u8>, DeviceError> {
    import_with_report(files, dir).map(|(b, _)| b)
}

/// `import_bytes` with the import's report (`core.md` §15.4).
pub(crate) fn import_with_report(
    files: &dyn crate::FileLayer,
    dir: &std::path::Path,
) -> Result<(Vec<u8>, taskdeck_core::legacy::ImportReport), DeviceError> {
    let legacy = crate::local::read_folder(files, dir)?;
    let (board, report) = taskdeck_core::legacy::import(&legacy);
    match board {
        Some(b) => Ok((b.to_canonical_bytes(), report)),
        None => {
            let f = report.failure.as_ref();
            Err(crate::local::unreadable_error(f.map(|f| f.kind), f.map_or(&[][..], |f| &f.ids[..])))
        }
    }
}

/// §18.1 step 9 for an imported board: `blob-begin` (purpose 3, `seq = 1`,
/// the `blob`, `size` and `sha256` the Genesis item names) with the board's
/// first token, then every part. A repeated begin is answered as the first
/// (relay.md §10.7 "Repeat") and a part already stored with the same bytes
/// is answered 200, so a retry or a `resume_create` sends the whole blob
/// again (fit f6-3). `device/create_failed` for an answer that does not fit.
pub(crate) fn upload_genesis(
    inner: &crate::Inner,
    host: &str,
    board: &[u8; 16],
    token: &Zeroizing<String>,
    blob: &[u8],
    r: &taskdeck_seal::GenesisSnapshot,
) -> Result<(), DeviceError> {
    let mut body = Vec::with_capacity(65);
    body.extend_from_slice(&r.blob.0);
    body.push(3);
    body.extend_from_slice(&1u64.to_be_bytes());
    body.extend_from_slice(&(blob.len() as u64).to_be_bytes());
    body.extend_from_slice(&r.sha256);
    let base = format!("/v1/b/{}/blobs", hex(board));
    let send = |method: Method, path: String, body: Vec<u8>| -> Result<Resp, DeviceError> {
        let mut answer = Err(Fail::Unreachable);
        for attempt in 0..3 {
            if attempt > 0 {
                // Full jitter, as a `Connect` after `attempt` failures (§10.7).
                std::thread::sleep(Duration::from_millis(inner.net.link().retry_wait(attempt)));
            }
            let req = Req {
                method,
                host: host.to_string(),
                path: path.clone(),
                auth: Auth::Token(token.clone()),
                proof: None,
                body: Some(body.clone()),
                limit: wire::JSON_MAX,
            };
            answer = net_call(inner, req);
            if !matches!(answer, Err(Fail::Unreachable)) {
                break;
            }
        }
        match answer {
            Ok(resp) if resp.status == 200 => Ok(resp),
            other => Err(relay_error(&other)),
        }
    };
    let chunks: Vec<&[u8]> = blob.chunks(wire::PART_MAX).collect();
    let resp = send(Method::Post, base.clone(), body)?;
    let parts = wire::json_obj(&resp.body).and_then(|mut o: Obj| {
        let id: [u8; 16] = o.hex("id")?;
        let p = o.u53("parts")?;
        o.finish()?;
        (id == r.blob.0).then_some(p)
    });
    if parts != Some(chunks.len() as u64) || u64::from(r.parts) != chunks.len() as u64 {
        return Err(err("device/create_failed"));
    }
    for (i, c) in chunks.iter().enumerate() {
        let resp = send(Method::Put, format!("{base}/{}/{i}", hex(&r.blob.0)), c.to_vec())?;
        wire::json_obj(&resp.body)
            .and_then(|mut o: Obj| {
                o.u53("received")?;
                o.boolean("complete")?;
                o.finish()
            })
            .ok_or_else(|| err("device/create_failed"))?;
    }
    Ok(())
}

/// §18.6: whether a reset's genesis board is still both the confirmed board
/// and the pending view of a published view, with no notes draft holding
/// text the pending view lacks (`device/reset_outdated` else): step 10
/// starts the new identity without the old one's draft.
pub(crate) fn reset_unchanged(v: &crate::Published, genesis: &[u8]) -> bool {
    let board = v.board();
    v.confirmed_state().is_some_and(|(b, _)| b == genesis)
        && board.to_canonical_bytes() == genesis
        && v.draft.as_ref().is_none_or(|d| d.text == board.notes)
}

/// What the sync thread found for a reset's close (`Call::ResetClose`).
pub(crate) enum ResetClose {
    /// The old board's accepted `Fence` already names the new board: the
    /// close of an earlier try ended after that try stopped waiting.
    Closed,
    /// The `CloseBoard` to wait for: sent now, or still running from an
    /// earlier try.
    Wait(u64),
}

fn close_failed(message: &str) -> DeviceError {
    DeviceError { code: "device/close_failed", status: None, message: Some(message.to_string()) }
}

/// §18.6: the old board's close before step 10, for `finish` and
/// `resume_create` of a reset trust. In one turn of the sync thread
/// (`reset_close`): the outcome of a close an earlier try left, else the
/// check that the board is still the genesis board (`device/reset_outdated`,
/// nothing sent) and `Op(CloseBoard { host, door })` naming the new board's
/// relay and door; this device's edits are refused from then on until step
/// 10 (`device/create_in_progress`, `reset_closing`), so that none falls
/// behind the `Fence`. The close is waited for at most 600,000 ms of the
/// device's clock; anything but `Ok` is `device/close_failed`
/// (DEV-CREATE-006), its message saying whether the close was refused (the
/// board stays open) or may still end.
pub(crate) fn close_for_reset(inner: &crate::Inner, host: &str, door: [u8; 5], genesis: &[u8]) -> Result<(), DeviceError> {
    let (host, genesis) = (host.to_string(), genesis.to_vec());
    let ticket = match ask(&inner.tx, |reply| Call::ResetClose { host, door, genesis, reply })?? {
        ResetClose::Closed => return Ok(()),
        ResetClose::Wait(t) => t,
    };
    let end = inner.clock.mono_ms().saturating_add(600_000);
    loop {
        match inner.shared.op_result(ticket) {
            Some(Ok(())) => return Ok(()),
            Some(Err(code)) => {
                return Err(close_failed(&format!(
                    "the current board was not closed ({code}): it stays open, and this computer still syncs it"
                )));
            }
            None if inner.clock.mono_ms() >= end => {
                return Err(close_failed(
                    "the current board's close did not end within 10 minutes and may still end; \
                     the next try waits for it and sends no second close",
                ));
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// `Call::ResetClose` on the sync thread (§18.6): see `close_for_reset`.
pub(crate) fn reset_close(rt: &mut Runtime, host: &str, door: [u8; 5], genesis: &[u8]) -> Result<ResetClose, DeviceError> {
    if let Some(begun) = close_begun(rt, host, door) {
        return Ok(begun);
    }
    let Some(s) = rt.synced.as_ref() else { return Err(err("device/wrong_mode")) };
    let sm = CoreMachine::new();
    if sm.canonical_bytes(s.engine.confirmed().0) != genesis || sm.canonical_bytes(s.engine.view()) != genesis || rt.notes_unsent() {
        return Err(err("device/reset_outdated"));
    }
    let ticket = rt.ticket();
    rt.feed(taskdeck_sync::Event::Op { ticket, op: taskdeck_sync::Operation::CloseBoard { host: host.to_string(), door } });
    rt.dirty.ops = true;
    rt.dirty.status = true;
    match rt.shared.op_result(ticket) {
        Some(Err(code)) => Err(close_failed(&format!(
            "the current board was not closed, its close could not start ({code}): it stays open, and this computer still syncs it"
        ))),
        _ => Ok(ResetClose::Wait(ticket)),
    }
}

/// §18.6: the close of the old board towards `host` and `door` that an
/// earlier try began, if one did: its accepted `Fence` already names them
/// (the membership's home), or a `CloseBoard` still runs (operations are
/// exclusive, so a second one would only be refused with `engine/op_busy`).
/// Once it has begun the board may change (another device's entry taken in
/// ahead of the `Fence`) and no check of it applies any more: the new board
/// can only be finished.
pub(crate) fn close_begun(rt: &Runtime, host: &str, door: [u8; 5]) -> Option<ResetClose> {
    let s = rt.synced.as_ref()?;
    let st = s.engine.status();
    let m = s.engine.membership();
    if st.moving.is_some() && m.home_host == host && m.home_door == door {
        return Some(ResetClose::Closed);
    }
    st.ops.iter().find(|o| o.kind == "close_board").map(|o| ResetClose::Wait(o.ticket))
}

/// §18.6: whether this device's edits (a `submit`, a notes draft and its
/// flush) wait while a pending reset trust closes the board it replaces:
/// its `CloseBoard` runs, or its `Fence` was accepted and step 10 has not
/// followed. An edit then would go behind the `Fence`, onto neither board.
/// A pending identity that cannot be read (its key store unavailable at a
/// restart after the close, say) counts as such a reset.
pub(crate) fn reset_closing(rt: &Runtime) -> bool {
    if !matches!(rt.pending_kind, Some(crate::PendingKind::Reset | crate::PendingKind::Unreadable)) {
        return false;
    }
    let Some(s) = rt.synced.as_ref() else { return false };
    let st = s.engine.status();
    st.moving.is_some() || st.ops.iter().any(|o| o.kind == "close_board")
}

impl Flow {
    /// §18.1, §18.2: the import report of a folder source.
    pub(crate) fn import_report(&self) -> Option<&taskdeck_core::legacy::ImportReport> {
        self.report.as_ref()
    }

    /// §17.10 `CreateFlow::sheet`.
    pub(crate) fn sheet(&self) -> SheetData {
        let date = chrono::DateTime::from_timestamp_millis(self.at_ms).map_or_else(
            || chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or_default(),
            |d| d.date_naive(),
        );
        SheetData {
            seed_groups: self.seed.to_sheet(),
            relay_address: wire::address_text(&self.host, &self.board, &self.door),
            recovery_fp: taskdeck_seal::key_fingerprint(&self.recovery.sign_pk, &self.recovery.hpke_pk),
            release_fp: crate::release_key::fingerprint(),
            date,
        }
    }

    /// §18.1 step 6: the typed sheet decodes to the held seed (constant
    /// time), then the test backup opens with the retyped seed's keys.
    pub(crate) fn confirm_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        let retyped = RecoverySeed::from_sheet(typed).map_err(se)?;
        let a = self.seed.to_sheet();
        let b = retyped.to_sheet();
        if !bool::from(a.as_bytes().ct_eq(b.as_bytes())) {
            return Err(err("device/sheet_mismatch"));
        }
        self.test_backup(&retyped).map_err(|_| err("device/sheet_test_failed"))?;
        self.confirmed = true;
        Ok(())
    }

    /// A nightly backup of the genesis state written in memory to the
    /// recovery key with no read token, and read back (§18.1 step 6, V1-17).
    fn test_backup(&self, retyped: &RecoverySeed) -> Result<(), DeviceError> {
        let board = BoardId(self.board);
        let zero = crate::adapt::membership_zero().ok_or_else(|| err("device/sheet_test_failed"))?;
        let m0 = Membership::from_canonical_bytes(&zero).map_err(se)?;
        let root1 = EpochRoot::from_bytes(*self.root1.to_bytes());
        let anchor = GenesisAnchor { rsign_pk: self.recovery.sign_pk, salt: self.salt, root1: EpochRoot::from_bytes(*self.root1.to_bytes()) };
        let roots = |e: u32| (e == 1).then_some(&root1);
        let chain_at = |_: u64| None;
        let none = |_: u64| -> Option<&[u8]> { None };
        let input = ReceiptInput {
            seq: 1,
            frame: &self.frame_1,
            prev_chain: taskdeck_seal::chain_zero(&board),
            membership: &m0,
            roots: &roots,
            chain_at: &chain_at,
            retained_from: 1,
            own: None,
            supported_rules: &[1],
            genesis: Some(&anchor),
            skip_targets: &none,
        };
        let r = taskdeck_seal::classify(&input).map_err(se)?;
        let opened = match (&r.class, &r.opened) {
            (taskdeck_seal::Class::Accept, Some(o)) => o,
            _ => return Err(err("device/sheet_test_failed")),
        };
        let history = [HistoryRecord::from_accepted(1, &self.frame_1, opened).map_err(se)?];
        let m1 = r.membership.to_canonical_bytes();
        let sm = CoreMachine::new();
        let board_hash = {
            use sha2::Digest;
            let h: [u8; 32] = sha2::Sha256::digest(&self.genesis).into();
            h
        };
        let _ = sm;
        let content = BackupContent::Nightly {
            membership: m1.clone(),
            board: self.genesis.clone(),
            head: taskdeck_seal::Head { seq: 1, chain: r.chain },
            hash_version: 1,
            state_hash: taskdeck_sync::state_hash(1, &board_hash, &m1),
        };
        let file = taskdeck_seal::write_backup(
            &self.keys,
            BackupInput {
                board,
                seq: 1,
                written_ms: self.at_ms,
                history: &history,
                content,
                roots: vec![(1, EpochRoot::from_bytes(*self.root1.to_bytes()))],
                read_token: None,
                meta: b"{}".to_vec(),
                pinned_recovery: RecoveryPublic { sign_pk: self.recovery.sign_pk, hpke_pk: self.recovery.hpke_pk },
            },
            &mut OsEntropy,
        )
        .map_err(se)?;
        taskdeck_seal::read_backup(&file, &board, &retyped.keys()).map_err(se)?;
        Ok(())
    }

    /// §18.1 steps 7 to 10.
    pub(crate) fn finish(self) -> Result<CreatedBoard, DeviceError> {
        if !self.confirmed {
            // DEV-CREATE-002: nothing is sent before the sheet was retyped.
            return Err(err("device/sheet_mismatch"));
        }
        let inner = self.inner.clone();
        // §18.6: an edit made since the sheet was drawn (confirmed or not)
        // would not be on the new board once the old one is closed: refused
        // here, before anything is kept or sent, and again before the close.
        if self.source == Kind::CurrentBoard && !reset_unchanged(&inner.shared.view(), &self.genesis) {
            return Err(err("device/reset_outdated"));
        }
        // 7.
        let mut settings = DeviceSettings::new(&self.name);
        settings.history_complete = true;
        settings.minter = Some(IdMinter::new(1));
        // fit f6-4: the source is durable with the pending identity, so that
        // `resume_create` ends the create as this flow would have.
        settings.create_source = Some(match self.source {
            Kind::Empty => store::CreateSourceKind::Empty,
            Kind::ThisFolder => store::CreateSourceKind::ThisFolder,
            Kind::Folder => store::CreateSourceKind::Folder,
            Kind::CurrentBoard => store::CreateSourceKind::CurrentBoard,
        });
        settings.other.insert(
            "backup".into(),
            serde_json::json!({
                "pinned_recovery_fp": taskdeck_seal::key_fingerprint(&self.recovery.sign_pk, &self.recovery.hpke_pk),
                "pinned_recovery_pk": { "hpke_pk": hex(&self.recovery.hpke_pk), "sign_pk": hex(&self.recovery.sign_pk) },
            }),
        );
        let relay = RelayTarget { host: self.host.clone(), door: self.door, home_gen: 1 };
        let persist = Persist {
            board: self.board,
            dev: self.dev,
            created_ms: self.at_ms,
            identity: self.identity.clone(),
            settings,
            bootstrap: Bootstrap::Genesis { board: self.genesis.clone(), frame_1: self.frame_1.clone(), relay },
            l_d: self.l_d.clone(),
            genesis_blob: self.genesis_blob.as_ref().map(|b| b.bytes.clone()),
            beside_synced: self.source == Kind::CurrentBoard,
        };
        ask(&inner.tx, |reply| Call::CreatePersist { new: Box::new(persist), reply })??;
        // 8. `create`, retried when no answer came (the relay's Repeat).
        let pk = self.keys.public();
        let body = create_body(&self.recovery.sign_pk, &self.salt, &pk.dev.0, &pk.sign_pk, &self.frame_1);
        let token = post_create(&inner, &self.host, &self.board, &self.door, &self.create_secret, &body)?;
        // 9. The token durable, then the genesis snapshot uploaded with it.
        ask(&inner.tx, |reply| Call::CreateToken { token: token.clone(), reply })??;
        if let Some(b) = &self.genesis_blob {
            upload_genesis(&inner, &self.host, &self.board, &token.token, &b.bytes, &b.reference)?;
        }
        // §18.6: the old board closed, pointing at the new one, before step 10.
        if self.source == Kind::CurrentBoard {
            close_for_reset(&inner, &self.host, self.door, &self.genesis)?;
        }
        crate::crash_point("create_uploaded");
        // 10.
        let set_aside = self.source == Kind::ThisFolder;
        ask(&inner.tx, |reply| Call::CreateActivate { token, set_aside, reply })??;
        Ok(CreatedBoard { address: wire::address_text(&self.host, &self.board, &self.door) })
    }
}

/// §18.1 step 8: `POST …/create` with the create secret, retried when no
/// answer came (the relay's Repeat answers the same create with a new
/// token); the token of its answer.
pub(crate) fn post_create(
    inner: &crate::Inner,
    host: &str,
    board: &[u8; 16],
    door: &[u8; 5],
    secret: &Zeroizing<String>,
    body: &[u8],
) -> Result<RelayToken, DeviceError> {
    let mut answer = Err(Fail::Unreachable);
    for attempt in 0..3 {
        if attempt > 0 {
            // Full jitter, as a `Connect` after `attempt` failures (§10.7).
            std::thread::sleep(Duration::from_millis(inner.net.link().retry_wait(attempt)));
        }
        let req = Req {
            method: Method::Post,
            host: host.to_string(),
            path: format!("/v1/b/{}/create", hex(board)),
            auth: Auth::Create(secret.clone()),
            proof: None,
            body: Some(body.to_vec()),
            limit: wire::JSON_MAX,
        };
        answer = net_call(inner, req);
        if !matches!(answer, Err(Fail::Unreachable)) {
            break;
        }
    }
    let token = match &answer {
        Ok(resp) if resp.status == 200 => wire::json_obj(&resp.body)
            .and_then(|mut o| {
                let seq = o.u53("seq")?;
                let _chain: [u8; 32] = o.hex("chain")?;
                let token = Zeroizing::new(o.string("token")?);
                let d: [u8; 5] = o.hex("door")?;
                o.finish()?;
                (seq == 1 && d == *door && wire::is_token(&token)).then_some(token)
            })
            .ok_or_else(|| err("device/create_failed"))?,
        _ => return Err(relay_error(&answer)),
    };
    Ok(RelayToken { host: host.to_string(), generation: 1, push: None, token })
}

/// The body of `create` (relay.md §10.2): `rsign_pk ‖ salt ‖ dev ‖ sign_pk ‖
/// u32 len ‖ frame_1`.
pub(crate) fn create_body(rsign_pk: &[u8; 32], salt: &[u8; 16], dev: &[u8; 16], sign_pk: &[u8; 32], frame_1: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(100 + frame_1.len());
    body.extend_from_slice(rsign_pk);
    body.extend_from_slice(salt);
    body.extend_from_slice(dev);
    body.extend_from_slice(sign_pk);
    body.extend_from_slice(&(frame_1.len() as u32).to_be_bytes());
    body.extend_from_slice(frame_1);
    body
}

/// §18.1 step 7, on the sync thread.
pub(crate) fn persist(rt: &mut Runtime, p: Persist) -> Result<(), DeviceError> {
    if rt.synced.is_some() != p.beside_synced || rt.pending_create.is_some() {
        return Err(err("device/wrong_mode"));
    }
    rt.lock_ok()?;
    let descriptor = StoreDescriptor { board_id: p.board, dev: p.dev, key_store: rt.key_store.kind(), created_ms: p.created_ms };
    let new = NewIdentity {
        descriptor,
        identity: &p.identity,
        settings: p.settings,
        bootstrap: &p.bootstrap,
        genesis_blob: p.genesis_blob.as_deref(),
        history: &[],
    };
    let store = store::create_identity(rt.files.clone(), &rt.data_dir, &*rt.key_store, &p.l_d, new)?;
    rt.pending_create = Some(store);
    Ok(())
}

/// §18.1 step 9, on the sync thread: the token written into `device.tdk`
/// of the pending identity before the genesis snapshot is uploaded with it.
pub(crate) fn save_token(rt: &mut Runtime, token: RelayToken) -> Result<(), DeviceError> {
    let Some(store) = rt.pending_create.as_mut() else { return Err(err("device/wrong_mode")) };
    let mut settings = store.settings().clone();
    settings.put_token(token);
    store.write_settings(settings)
}

/// §18.1 steps 9 and 10, on the sync thread: the token durable, then
/// `active.tds`; for `ThisFolder` the plain files set aside into
/// `pre-sync-<stamp>/` (§18.2, DEV-CREATE-004); then the reopen in synced
/// mode (DEV-CREATE-003). A failed set-aside is undone and reported as
/// `device/set_aside_failed` after the reopen: the board is created and
/// active (§18.2).
pub(crate) fn activate(rt: &mut Runtime, token: RelayToken, set_aside: bool) -> Result<(), DeviceError> {
    let Some(mut store) = rt.pending_create.take() else { return Err(err("device/wrong_mode")) };
    let now = rt.wall_ms();
    let mut settings = store.settings().clone();
    settings.put_token(token);
    // `create_source` stays until the identity is active (`start_synced`
    // clears it): cut here, the create still waits and can be finished.
    // The folder's name is durable with the identity, so that the user is
    // told it until they acknowledge it (§18.2, `ack_set_aside`).
    if set_aside {
        settings.set_aside = Some(crate::local::pre_sync_name(now, rt.zone.zone()));
    }
    store.write_settings(settings)?;
    let d = store::read_store_descriptor(&*rt.files, store.dir())?;
    drop(store);
    store::activate(&*rt.files, &rt.data_dir, &d.board_id, &d.dev)?;
    let aside = if set_aside {
        crate::local::set_aside_pre_sync(&*rt.files, &rt.data_dir, now, rt.zone.zone()).map(|_| ())
    } else {
        Ok(())
    };
    rt.reopen()?;
    if aside.is_err() {
        // Every move was undone: no folder to name.
        let _ = rt.change_settings(crate::runtime::SettingsChange::AckSetAside);
    }
    aside
}

/// Persisting a join (§18.3), on the sync thread, after the machine's
/// `Joined`: `L_d`, the identity directory with `history.tdk` before
/// `bootstrap.tdk` (DEV-PAIR-006), `active.tds`, and the reopen with
/// `Bootstrap::Join`; before `active.tds`, the plain files that hold data
/// are set aside (§18.4, DEV-PAIR-004).
pub(crate) fn persist_join(
    rt: &mut Runtime,
    device_no: u16,
    keys: DeviceKeys,
    bundle: Bundle,
    snapshot: SnapshotBody,
    name: &str,
) -> Result<(), DeviceError> {
    rt.lock_ok()?;
    let board = bundle.board_id.0;
    let dev = keys.public().dev.0;
    let identity = SealSealer::join_identity(board, &keys, &bundle.roots, &snapshot.membership).map_err(|e| err(e.code))?;
    drop(keys);
    let mut l_d = Zeroizing::new([0u8; 32]);
    OsEntropy.fill(&mut l_d[..]).map_err(se)?;
    let mut settings = DeviceSettings::new(name);
    settings.history_complete = true;
    settings.minter = Some(IdMinter::new(device_no));
    settings.put_token(RelayToken { host: bundle.host.clone(), generation: 1, push: None, token: Zeroizing::new(bundle.token.clone()) });
    let history: Vec<(u64, Vec<u8>)> = snapshot.history.iter().map(|h| (h.seq(), h.to_bytes())).collect();
    let home_gen = crate::adapt::home_gen_of(&snapshot.membership).ok_or_else(|| err("seal/bundle_invalid"))?;
    let bootstrap = Bootstrap::Join {
        material: SnapshotMaterial {
            seq: snapshot.seq,
            chain: snapshot.chain.0,
            hash_version: snapshot.hash_version,
            state_hash: snapshot.state_hash,
            board: snapshot.board.clone(),
            membership: snapshot.membership.clone(),
        },
        added_seq: bundle.added_seq,
        relay: RelayTarget { host: bundle.host.clone(), door: bundle.door, home_gen },
    };
    // §18.4: a re-pair's unsent commands go into the new directory too,
    // with `resubmit` naming the old one, before it is made active: the
    // resubmit resumes at `open` after a restart (DEV-PAIR-005).
    let repair = rt.repair.as_ref().filter(|r| !r.sent);
    if let Some(rp) = repair {
        let from = rp.old_dir.file_name().and_then(|n| n.to_str()).ok_or_else(|| err("device/write_failed"))?;
        settings.resubmit = Some(crate::store::Resubmit { from: from.to_string(), order: None });
    }
    // §18.4: the folder the plain files go to, named in `device.tdk` until
    // the user acknowledges it (`ack_set_aside`).
    let now = rt.wall_ms();
    settings.set_aside = crate::local::set_aside_name(&*rt.files, &rt.data_dir, now, rt.zone.zone());
    let descriptor = StoreDescriptor { board_id: board, dev, key_store: rt.key_store.kind(), created_ms: now };
    let new = NewIdentity { descriptor, identity: &identity, settings, bootstrap: &bootstrap, genesis_blob: None, history: &history };
    let mut store = store::create_identity(rt.files.clone(), &rt.data_dir, &*rt.key_store, &l_d, new)?;
    if let Some(rp) = repair {
        store.write_unsent(rp.from_device_no, &rp.origin_state, &rp.commands)?;
    }
    drop(store);
    // §18.4: a local board is never overwritten; a failed move leaves the
    // new directory inactive (ignored by `open`) and the join not activated.
    crate::local::set_aside(&*rt.files, &rt.data_dir, now, rt.zone.zone())?;
    store::activate(&*rt.files, &rt.data_dir, &board, &dev)?;
    rt.reopen()
}

impl Runtime {
    /// Reads the active identity again and starts synced mode (§5.4, §18.1
    /// step 10, §18.3), raising `status` and `view` (DEV-FACADE-009).
    pub(crate) fn reopen(&mut self) -> Result<(), DeviceError> {
        let now = self.wall_ms();
        let state = store::open_folder(
            self.files.clone(),
            &self.data_dir,
            &self.lock,
            self.cloud,
            &*self.key_store,
            self.build_id(),
            now,
        )?;
        match state {
            FolderState::Synced(o) => {
                self.start_synced(*o)?;
                self.mark_mode();
                Ok(())
            }
            _ => Err(err("device/store_corrupt")),
        }
    }

    fn lock_ok(&self) -> Result<(), DeviceError> {
        match self.lock.refusal() {
            Some(e) => Err(e),
            None if self.cloud => Err(err("device/cloud_folder")),
            None => Ok(()),
        }
    }
}

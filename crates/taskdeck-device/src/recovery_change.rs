//! The recovery-key change of a desktop (device.md §18.5, engine.md §26.1,
//! seal.md §13.11): the current sheet typed and checked against the
//! membership's current recovery record (`device/sheet_mismatch`), a new
//! seed shown and retyped (with a test backup sealed to the new key), then
//! the `K`-shape entry sealed by the current recovery identity and appended
//! with the door (`RecoveryLink`, one re-seal on `gap`), and, once this
//! device has classified it `Accept`, `recovery_register` for it. Both seeds
//! live only in this flow, in types that erase themselves, and are gone
//! when it returns or is dropped (DEV-SHEET-001).
//!
//! The sync thread hands the flow what it needs (`RecoveryCall`); the flow
//! seals and sends on the caller's thread, through the device's own
//! transport, so that the sync thread never waits on the network
//! (DEV-THREAD-002).

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use subtle::ConstantTimeEq as _;
use taskdeck_seal::{
    BoardId, CtlItem, DevId, EpochRoot, EpochRotated, Head, KeyKind, Kind, OsEntropy, Plain, RecoveryKeyChange,
    RecoveryKeys, RecoveryPublic, RecoverySeed, Signer, ctl_payload, derive_epoch_key, new_entry_id, seal_frame,
    wrap_root,
};

use crate::net::wire;
use crate::recovery_online::{AppendAnswer, RecoveryLink};
use crate::runtime::{Call, Runtime, ask, err};
use crate::{DeviceError, SheetData};

/// What the sync thread hands the flow (§18.5).
pub(crate) struct Context {
    board: [u8; 16],
    host: String,
    door: [u8; 5],
    epoch: u32,
    root: EpochRoot,
    head: Head,
    recovery: RecoveryPublic,
    recovery_last_ctr: u64,
    /// The current devices: their ids and `hpke_pk`.
    devices: Vec<(DevId, [u8; 32])>,
}

/// The sync thread's side of the flow.
pub(crate) enum RecoveryCall {
    /// The board's relay target, the epoch and its root, the head, the
    /// current recovery record and the current devices; `engine/op_busy`
    /// while an operation runs.
    Context { reply: Sender<Result<Box<Context>, DeviceError>> },
    /// Whether this device has classified the entry at `seq` yet, and if so
    /// whether it installed `new_dev` as the current recovery identity.
    Classified { seq: u64, new_dev: [u8; 16], reply: Sender<Result<Option<bool>, DeviceError>> },
}

impl RecoveryCall {
    pub(crate) fn refuse(self, e: DeviceError) {
        match self {
            RecoveryCall::Context { reply } => {
                let _ = reply.send(Err(e));
            }
            RecoveryCall::Classified { reply, .. } => {
                let _ = reply.send(Err(e));
            }
        }
    }
}

/// The entry was refused by this device's classification (a lost rotation
/// race, seal.md §13.8): no `recovery_register` is sent (ENG-OPS-005).
pub(crate) const REFUSED: &str = "device/recovery_change_refused";
/// The entry was not classified within the wait.
const NOT_CLASSIFIED: &str = "device/recovery_change_timeout";

fn se(e: taskdeck_seal::SealError) -> DeviceError {
    err(e.code())
}

impl Runtime {
    pub(crate) fn recovery_call(&mut self, c: RecoveryCall) {
        match c {
            RecoveryCall::Context { reply } => {
                let _ = reply.send(self.recovery_context().map(Box::new));
            }
            RecoveryCall::Classified { seq, new_dev, reply } => {
                let r = self.synced.as_ref().ok_or_else(|| err("engine/not_eligible")).and_then(|s| {
                    let (_, head) = s.engine.confirmed();
                    if head.seq < seq {
                        return Ok(None);
                    }
                    let m = taskdeck_seal::Membership::from_canonical_bytes(&s.engine.membership_bytes()).map_err(se)?;
                    Ok(Some(m.current_recovery().dev.0 == new_dev))
                });
                let _ = reply.send(r);
            }
        }
    }

    fn recovery_context(&self) -> Result<Context, DeviceError> {
        let s = self.synced.as_ref().ok_or_else(|| err("engine/not_eligible"))?;
        let status = s.engine.status();
        if !status.ops.is_empty() {
            return Err(err("engine/op_busy"));
        }
        let m = taskdeck_seal::Membership::from_canonical_bytes(&s.engine.membership_bytes()).map_err(se)?;
        let me = DevId(s.dev);
        if !m.devices().iter().any(|d| d.dev == me && matches!(d.status, taskdeck_seal::DeviceStatus::Current)) {
            return Err(err("engine/not_eligible"));
        }
        let epoch = m.epoch();
        let root = s
            .engine
            .sealer()
            .held_roots()
            .into_iter()
            .find(|(e, _)| *e == epoch)
            .map(|(_, r)| r)
            .ok_or_else(|| err("seal/missing_root"))?;
        let (host, door) = match (&s.relay, self.relay_address.as_deref()) {
            (Some(r), _) => (r.host.clone(), r.door),
            (None, Some(a)) => {
                let (h, _, d) = wire::parse_address(a).map_err(err)?;
                (h, d)
            }
            (None, None) => return Err(err("device/relay_unreachable")),
        };
        let (_, head) = s.engine.confirmed();
        let r = m.current_recovery();
        Ok(Context {
            board: s.board,
            host,
            door,
            epoch,
            root,
            head: Head { seq: head.seq, chain: taskdeck_seal::Chain(head.chain) },
            recovery: RecoveryPublic { sign_pk: r.sign_pk, hpke_pk: r.hpke_pk },
            recovery_last_ctr: r.last_ctr,
            devices: m
                .devices()
                .iter()
                .filter(|d| matches!(d.status, taskdeck_seal::DeviceStatus::Current))
                .map(|d| (d.dev, d.hpke_pk))
                .collect(),
        })
    }
}

/// A recovery-key change in progress (§18.5).
pub(crate) struct Flow {
    inner: Arc<crate::Inner>,
    ctx: Box<Context>,
    /// The current sheet, once typed and checked.
    current: Option<RecoverySeed>,
    /// The new seed.
    seed: RecoverySeed,
    confirmed: bool,
    at_ms: i64,
}

pub(crate) fn begin(inner: &Arc<crate::Inner>) -> Result<Flow, DeviceError> {
    let ctx = ask(&inner.tx, |reply| Call::Recovery(RecoveryCall::Context { reply }))??;
    let seed = RecoverySeed::generate(&mut OsEntropy).map_err(se)?;
    Ok(Flow { inner: inner.clone(), ctx, current: None, seed, confirmed: false, at_ms: inner.clock.wall_ms() })
}

fn same_key(a: &RecoveryPublic, b: &RecoveryPublic) -> bool {
    let x = [a.sign_pk, a.hpke_pk].concat();
    let y = [b.sign_pk, b.hpke_pk].concat();
    bool::from(x.ct_eq(&y))
}

impl Flow {
    /// §18.5: the current sheet as typed, whose keys must be the
    /// membership's current recovery record's (`device/sheet_mismatch`).
    pub(crate) fn confirm_current_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        let seed = RecoverySeed::from_sheet(typed).map_err(se)?;
        if !same_key(&seed.keys().public(), &self.ctx.recovery) {
            return Err(err("device/sheet_mismatch"));
        }
        self.current = Some(seed);
        Ok(())
    }

    /// §18.5, as §18.1 step 5: the new sheet; its relay address is the
    /// board's current one.
    pub(crate) fn sheet(&self) -> SheetData {
        let p = self.seed.keys().public();
        let date = chrono::DateTime::from_timestamp_millis(self.at_ms).map_or_else(
            || chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or_default(),
            |d| d.date_naive(),
        );
        SheetData {
            seed_groups: self.seed.to_sheet(),
            relay_address: wire::address_text(&self.ctx.host, &self.ctx.board, &self.ctx.door),
            recovery_fp: taskdeck_seal::key_fingerprint(&p.sign_pk, &p.hpke_pk),
            release_fp: crate::release_key::fingerprint(),
            date,
        }
    }

    /// §18.5, as §18.1 step 6: the retyped new sheet decodes to the held
    /// seed (constant time), then the test: a fresh root wrapped to the new
    /// key, as the entry's rotation wraps it, opens with the retyped seed's
    /// keys and gives that root back. (A backup file sealed to the new key
    /// cannot be read before the entry installs it: `read_backup` requires
    /// the key the history makes current, seal.md §21.6 step 10.)
    pub(crate) fn confirm_sheet(&mut self, typed: &str) -> Result<(), DeviceError> {
        let retyped = RecoverySeed::from_sheet(typed).map_err(se)?;
        let a = self.seed.to_sheet();
        let b = retyped.to_sheet();
        if !bool::from(a.as_bytes().ct_eq(b.as_bytes())) {
            return Err(err("device/sheet_mismatch"));
        }
        self.wrap_test(&retyped.keys()).map_err(|_| err("device/sheet_test_failed"))?;
        self.confirmed = true;
        Ok(())
    }

    fn wrap_test(&self, retyped: &RecoveryKeys) -> Result<(), DeviceError> {
        let board = BoardId(self.ctx.board);
        let e = self.ctx.epoch + 1;
        let new = self.seed.keys().public();
        let root = EpochRoot::generate(&mut OsEntropy).map_err(se)?;
        let commit = root.commitment(&board, e);
        let w = wrap_root(&root, &board, e, &commit, new.dev(&board), &new.hpke_pk, &mut OsEntropy).map_err(se)?;
        let back = taskdeck_seal::unwrap_root(&w, &board, e, &commit, &taskdeck_seal::Recipient::Recovery(retyped, board)).map_err(se)?;
        if !bool::from(back.to_bytes()[..].ct_eq(&root.to_bytes()[..])) {
            return Err(err("device/sheet_test_failed"));
        }
        Ok(())
    }

    /// The `K`-shape entry (seal.md §12.1): `RecoveryKeyChange` with the
    /// new public keys, then `EpochRotated` to `E + 1` with a fresh root
    /// wrapped to every current device and to the new recovery key, under
    /// epoch `E` with `K_entry,E`, signed by the current recovery identity.
    fn seal(&self, current: &RecoveryKeys, new: &RecoveryPublic, ctr: u64) -> Result<Vec<u8>, DeviceError> {
        let board = BoardId(self.ctx.board);
        let e = self.ctx.epoch + 1;
        let root = EpochRoot::generate(&mut OsEntropy).map_err(se)?;
        let commit = root.commitment(&board, e);
        let mut recipients: Vec<(DevId, [u8; 32])> = self.ctx.devices.clone();
        recipients.push((new.dev(&board), new.hpke_pk));
        recipients.sort();
        let mut wraps = Vec::with_capacity(recipients.len());
        for (id, pk) in &recipients {
            wraps.push(wrap_root(&root, &board, e, &commit, *id, pk, &mut OsEntropy).map_err(se)?);
        }
        let items = [
            CtlItem::RecoveryKeyChange(RecoveryKeyChange { sign_pk: new.sign_pk, hpke_pk: new.hpke_pk }),
            CtlItem::EpochRotated(EpochRotated { epoch: e, commit, wraps, purge_before: None }),
        ];
        let signer = Signer::Recovery(current, board);
        let key = derive_epoch_key(&self.ctx.root, &board, self.ctx.epoch, KeyKind::Entry);
        let entry_id = new_entry_id(&mut OsEntropy).map_err(se)?;
        let at_ms = self.inner.clock.wall_ms();
        let payload = ctl_payload(&items, &signer, &board, ctr, &entry_id, at_ms).map_err(se)?;
        let plain = Plain { entry_id, kind: Kind::Ctl, at_ms, based_on: self.ctx.head, payload };
        seal_frame(&signer, &board, ctr, self.ctx.epoch, &key, &plain, &mut OsEntropy).map_err(se)
    }

    /// §18.5 `finish`: seal, append with the door (one re-seal on `gap`),
    /// wait for this device's classification, then `recovery_register` for
    /// an accepted entry and none for a refused one (ENG-OPS-005). The seq
    /// of the accepted entry. This desktop's backups take the new key: the
    /// user retyped its sheet on this screen (DEV-BKP-007).
    pub(crate) fn finish(self) -> Result<u64, DeviceError> {
        let Some(current) = self.current.as_ref() else { return Err(err("device/sheet_mismatch")) };
        if !self.confirmed {
            return Err(err("device/sheet_mismatch"));
        }
        let current = current.keys();
        let new_keys = self.seed.keys();
        let new = new_keys.public();
        let board = BoardId(self.ctx.board);
        let new_dev = new.dev(&board).0;
        let mut link = RecoveryLink::over_device(self.inner.clone(), self.ctx.host.clone(), self.ctx.board, self.ctx.door, &current);
        let mut ctr = self.ctx.recovery_last_ctr + 1;
        let mut stored = None;
        for round in 0..2 {
            let frame = self.seal(&current, &new, ctr)?;
            match link.append(frame.clone())? {
                AppendAnswer::Stored { seq, .. } => {
                    stored = Some((seq, frame));
                    break;
                }
                AppendAnswer::Gap { last_ctr, .. } if round == 0 => ctr = last_ctr + 1,
                AppendAnswer::Gap { .. } => return Err(err("relay/gap")),
                AppendAnswer::Conflict { .. } => return Err(err("relay/conflict")),
            }
        }
        let Some((seq, frame)) = stored else { return Err(err("relay/gap")) };
        // This device's classification of the entry (ENG-OPS-005).
        let end = std::time::Instant::now() + Duration::from_millis(600_000);
        let accepted = loop {
            match ask(&self.inner.tx, |reply| Call::Recovery(RecoveryCall::Classified { seq, new_dev, reply }))?? {
                Some(a) => break a,
                None if std::time::Instant::now() >= end => return Err(err(NOT_CLASSIFIED)),
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        };
        if !accepted {
            return Err(err(REFUSED));
        }
        link.recovery_register(seq, new_dev, new.sign_pk, taskdeck_seal::frame_hash(&frame).0)?;
        let fp = taskdeck_seal::key_fingerprint(&new.sign_pk, &new.hpke_pk);
        ask(&self.inner.tx, |reply| Call::Backup(crate::backup::BackupCall::Pin { typed: fp, reply }))??;
        Ok(seq)
    }
}

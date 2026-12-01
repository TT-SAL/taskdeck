//! The recovery tool's online steps (device.md §15.8, §25): one relay, the
//! one the sheet's relay address names (DEV-BKP-011), reached over the
//! device's transport of §10 (the platform verifier or the bundled roots, no
//! proxy, no redirect, the constant `User-Agent`, `http.rs`), with the
//! request budget of §10.8 and the backoff of §10.7 between the tries of a
//! request that may be repeated, and every answer parsed strictly by its
//! layout or JSON table before it is used (DEV-NET-009).
//!
//! The credential is the door wherever no token exists (`admin-nonce`,
//! every admin operation, `append`); reads use a backup-read token, the
//! backup's or one minted for the recovery identity `dev_R` (step 1). Every
//! admin request is signed by the recovery identity (`Signer::Recovery`).
//!
//! The recovery-key change of a desktop (§18.5) appends its entry and sends
//! `recovery_register` through the same code, over the device's own
//! `taskdeck-https` thread (`RecoveryLink::over_device`).

use std::sync::Arc;
use std::time::Duration;

use taskdeck_seal::{AdminOp, BoardId, DevId, FrameHash, OsEntropy, RecoveryKeys, Signer};
use zeroize::Zeroizing;

use crate::net::http::{Auth, Client, Fail, Method, Req, Resp};
use crate::net::link::{self, Admit, Budget};
use crate::net::wire;
use crate::strict_json::hex;
use crate::DeviceError;

/// The relay's answer to a Fence (device.md §15.8 step 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FenceAnswer {
    Fenced { seq: u64, chain: [u8; 32] },
    Counter { last_ctr: u64, last_seq: u64 },
}

/// The relay's answer to an append (device.md §15.8 steps 9 and 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppendAnswer {
    Stored { seq: u64, chain: [u8; 32] },
    Gap { last_ctr: u64, last_seq: u64 },
    Conflict { seq: u64 },
}

/// §15.8 step 1: no read token could be had (a second refusal).
pub const TOKEN: &str = "device/recovery_token";
/// No answer from the relay (§10.6 first row).
pub const UNREACHABLE: &str = "device/relay_unreachable";
const BAD_ANSWER: &str = "device/bad_answer";
const INSECURE: &str = "device/insecure_url";
/// Over the request budget of §10.8 until the next 00:00 UTC.
const BUDGET: &str = "device/budget";

/// The relay's codes (relay.md §19), as the facade's static codes; a code
/// outside the catalogue is `device/bad_answer`.
const RELAY_CODES: &[&str] = &[
    "relay/not_found", "relay/bad_query", "relay/unexpected_body", "relay/length_required",
    "relay/too_large", "relay/bad_body", "relay/bad_upgrade", "relay/unauthorized",
    "relay/forbidden", "relay/create_disabled", "relay/bad_proof", "relay/slow",
    "relay/object_unavailable", "relay/misconfigured", "relay/no_push", "relay/no_board",
    "relay/seeding", "relay/fenced", "relay/exists", "relay/revoked", "relay/token_stale",
    "relay/gen_exhausted", "relay/bad_genesis", "relay/no_nonce", "relay/bad_gen",
    "relay/bad_login_sig", "relay/bad_admin_sig", "relay/not_signer", "relay/bad_args",
    "relay/bad_batch", "relay/bad_frame", "relay/wrong_board", "relay/unknown_author",
    "relay/not_author", "relay/bad_signature", "relay/budget", "relay/conflict", "relay/gap",
    "relay/duplicate_key", "relay/device_cap", "relay/frame_mismatch", "relay/target",
    "relay/last_device", "relay/home_gen", "relay/not_next", "relay/chain_mismatch",
    "relay/no_snapshot", "relay/too_recent", "relay/delete_budget", "relay/stale_epoch",
    "relay/bad_blob", "relay/blob_exists", "relay/blob_quota", "relay/no_blob",
    "relay/blob_incomplete", "relay/part_conflict", "relay/bad_slot", "relay/ticket_exists",
    "relay/ticket_cap", "relay/no_ticket", "relay/tries", "relay/slot_order", "relay/slot_empty",
    "relay/bad_message", "relay/storage_refused", "relay/address",
];

pub(crate) fn relay_code(c: &str) -> &'static str {
    RELAY_CODES.iter().copied().find(|k| *k == c).unwrap_or(BAD_ANSWER)
}

fn e(code: &'static str) -> DeviceError {
    DeviceError { code, status: None, message: None }
}

/// The tries of a request that may be repeated (a read, a nonce, an
/// append, whose repeat answers `dup`): the first and four more, each after
/// the wait of §10.7 for that many failures.
const TRIES: u32 = 5;

/// How the requests go out.
enum Via {
    /// The tool's own client, with its own budget (§10.8).
    Own { client: Client, budget: Budget },
    /// The device's `taskdeck-https` thread (its budget, §18.5).
    Device(Arc<crate::Inner>),
}

/// What a request's answer was.
enum Got {
    /// A 2xx answer of the relay.
    Ok(Resp),
    /// A JSON refusal of the relay, with its extra fields.
    Refused(DeviceError, wire::RefusalExtra),
}

/// The transport to one relay with the door credential (device.md §15.8).
pub struct RecoveryLink<'k> {
    via: Via,
    host: String,
    board: [u8; 16],
    door: [u8; 5],
    keys: &'k RecoveryKeys,
    dev_r: [u8; 16],
    /// The backup-read token of steps 1, 2 and 10.
    token: Option<Zeroizing<String>>,
}

impl<'k> RecoveryLink<'k> {
    /// Opens the link (device.md §15.8): the host, board id and door from
    /// the sheet's relay address only (DEV-BKP-011), the recovery identity
    /// `dev_R` derived from `recovery` and the board id. Nothing is sent.
    pub fn new(address: &str, recovery: &'k RecoveryKeys, trust: super::TrustRoots) -> Result<RecoveryLink<'k>, super::DeviceError> {
        let (host, board, door) = wire::parse_address(address).map_err(e)?;
        crate::net::http::origin_for(&host).map_err(|_| e(INSECURE))?;
        let tls = crate::net::tls::Tls::new(&trust).map(|t| t.config);
        let via = Via::Own { client: Client::new(tls), budget: Budget::default() };
        Ok(Self::with(via, host, board, door, recovery))
    }

    /// The link of a desktop's recovery-key change (§18.5): the board's
    /// current relay target, over the device's own transport.
    pub(crate) fn over_device(inner: Arc<crate::Inner>, host: String, board: [u8; 16], door: [u8; 5], recovery: &'k RecoveryKeys) -> RecoveryLink<'k> {
        Self::with(Via::Device(inner), host, board, door, recovery)
    }

    fn with(via: Via, host: String, board: [u8; 16], door: [u8; 5], keys: &'k RecoveryKeys) -> RecoveryLink<'k> {
        let dev_r = keys.public().dev(&BoardId(board)).0;
        RecoveryLink { via, host, board, door, keys, dev_r, token: None }
    }

    fn base(&self) -> String {
        format!("/v1/b/{}", hex(&self.board))
    }

    fn req(&self, method: Method, path: String, auth: Auth, body: Option<Vec<u8>>, limit: usize) -> Req {
        Req { method, host: self.host.clone(), path, auth, proof: None, body, limit }
    }

    fn door_auth(&self) -> Auth {
        Auth::Door(self.door)
    }

    /// One request; `repeat` allows the tries of §10.7 when no answer came.
    fn send(&mut self, req: &Req, repeat: bool) -> Result<Got, DeviceError> {
        let tries = if repeat { TRIES } else { 1 };
        let mut last = e(UNREACHABLE);
        for k in 0..tries {
            if k > 0
                && let Some((lo, hi)) = link::wait_bounds(k)
            {
                let wait = link::draw(lo, hi, &mut |b| taskdeck_seal::Entropy::fill(&mut OsEntropy, b).is_ok());
                std::thread::sleep(Duration::from_millis(wait));
            }
            let r = match &mut self.via {
                Via::Own { client, budget } => match budget.admit(wall_ms(), false) {
                    Admit::Over { .. } => return Err(e(BUDGET)),
                    Admit::Send { .. } => client.perform(req),
                },
                Via::Device(inner) => crate::create::net_call(inner, clone_req(req)),
            };
            match r {
                Err(Fail::Insecure) => return Err(e(INSECURE)),
                Err(Fail::Unreachable) => last = e(UNREACHABLE),
                // relay.md §14.5: an answer without `X-TD-Relay` is not the relay's.
                Ok(resp) if !resp.relay => last = e(UNREACHABLE),
                Ok(resp) if (200..300).contains(&resp.status) => return Ok(Got::Ok(resp)),
                Ok(resp) if !resp.json => return Err(DeviceError { code: BAD_ANSWER, status: Some(resp.status), message: None }),
                Ok(resp) => {
                    let Some((r, extra)) = wire::parse_refusal_extra(resp.status, &resp.body) else {
                        return Err(DeviceError { code: BAD_ANSWER, status: Some(resp.status), message: None });
                    };
                    match (r.status, r.code.as_str()) {
                        (503, "relay/object_unavailable" | "relay/misconfigured") | (408, "relay/slow") => {
                            last = e(UNREACHABLE);
                        }
                        _ => {
                            let code = relay_code(&r.code);
                            return Ok(Got::Refused(DeviceError { code, status: Some(r.status), message: None }, extra));
                        }
                    }
                }
            }
        }
        Err(last)
    }

    /// `admin-nonce` with the door and `signer = dev_R` (relay.md §12.1).
    fn nonce(&mut self) -> Result<[u8; 32], DeviceError> {
        let req = self.req(Method::Post, format!("{}/admin/nonce", self.base()), self.door_auth(), Some(self.dev_r.to_vec()), wire::JSON_MAX);
        match self.send(&req, true)? {
            Got::Ok(r) => wire::json_obj(&r.body)
                .and_then(|mut o| {
                    let n: [u8; 32] = o.hex("nonce")?;
                    o.u53("expires")?;
                    o.finish()?;
                    Some(n)
                })
                .ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, _) => Err(d),
        }
    }

    /// A fresh nonce, then `op` signed by the recovery key over it, with
    /// `extra` beside the arguments, with the door. Not repeated when no
    /// answer came: the nonce is spent.
    fn admin(&mut self, op: &AdminOp, extra: &[u8]) -> Result<Got, DeviceError> {
        let nonce = self.nonce()?;
        let board = BoardId(self.board);
        let sig = taskdeck_seal::sign_admin(&Signer::Recovery(self.keys, board), op, &board, &nonce).map_err(|x| e(x.code()))?;
        let body = wire::admin_envelope(&self.dev_r, &nonce, &sig, &op.args(), extra);
        let req = self.req(Method::Post, format!("{}/admin/{}", self.base(), op.name()), self.door_auth(), Some(body), wire::JSON_MAX);
        self.send(&req, false)
    }

    /// `mint_read_token { dev: dev_R, epoch }`: the token, or the refusal
    /// with its `read_epoch`.
    #[allow(clippy::type_complexity)]
    fn mint(&mut self, epoch: u32) -> Result<Result<Zeroizing<String>, (DeviceError, Option<u64>)>, DeviceError> {
        let op = AdminOp::MintReadToken { dev: DevId(self.dev_r), epoch };
        match self.admin(&op, &[])? {
            Got::Ok(r) => {
                let t = wire::json_obj(&r.body).and_then(|mut o| {
                    let token = Zeroizing::new(o.string("token")?);
                    o.u53("gen")?;
                    o.finish()?;
                    wire::is_token(&token).then_some(token)
                });
                t.map(Ok).ok_or_else(|| e(BAD_ANSWER))
            }
            Got::Refused(d, x) => Ok(Err((d, x.read_epoch))),
        }
    }

    /// `hello` with `token`: whether the relay takes it.
    fn hello_ok(&mut self, token: &Zeroizing<String>) -> Result<bool, DeviceError> {
        let req = self.req(Method::Get, format!("{}/hello", self.base()), Auth::Token(token.clone()), None, wire::JSON_MAX);
        match self.send(&req, true)? {
            Got::Ok(r) => wire::parse_hello(&r.body).map(|_| true).ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, _) if matches!(d.status, Some(401 | 403)) => Ok(false),
            Got::Refused(d, _) => Err(d),
        }
    }

    /// Gets a read token (device.md §15.8 step 1): the backup's, when the
    /// relay takes it on `hello`; else one minted for `dev_R` at epoch 1,
    /// then once more at the `read_epoch` of a `409 relay/stale_epoch`
    /// refusal, never above it (no device's token is revoked) and never above
    /// `epoch_cap`, the membership epoch of the verified restore: a relay
    /// that names a higher epoch gets nothing signed (H17, review finding
    /// L3), unless the user passed that very epoch back as
    /// `accept_read_epoch` after reading it in the refusal (H18, Q14): the
    /// tool then signs one mint at exactly that epoch and at no other. A
    /// second refusal is `device/recovery_token`.
    pub fn read_token(
        &mut self,
        backup_token: Option<&str>,
        epoch_cap: u32,
        accept_read_epoch: Option<u32>,
    ) -> Result<(), super::DeviceError> {
        self.token = None;
        if let Some(t) = backup_token.filter(|t| !t.is_empty()) {
            if !wire::is_token(t) {
                return Err(e(BAD_ANSWER));
            }
            let t = Zeroizing::new(t.to_string());
            if self.hello_ok(&t)? {
                self.token = Some(t);
                return Ok(());
            }
        }
        let token = mint_for(&mut |epoch| self.mint(epoch), epoch_cap, accept_read_epoch)?;
        self.token = Some(token);
        Ok(())
    }

    /// Reads the entries after `after` (device.md §15.8): one page of at
    /// most 256 entries, with the read token, parsed strictly (relay.md
    /// §10.5). The caller chains the entries and looks at `truncated`.
    pub fn read_after(&mut self, after: u64) -> Result<taskdeck_sync::Page, super::DeviceError> {
        let Some(t) = self.token.clone() else { return Err(e(TOKEN)) };
        let req = self.req(Method::Get, format!("{}/log?after={after}&limit=256", self.base()), Auth::Token(t), None, wire::PAGE_MAX);
        match self.send(&req, true)? {
            Got::Ok(r) => wire::parse_page(&r.body).ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, _) => Err(d),
        }
    }

    /// Sends the Fence (device.md §15.8 step 5): `fence` with the frame,
    /// signed by the recovery key, with the door. `409 relay/gap` or
    /// `relay/conflict` with the counters is `Counter`; any other refusal
    /// is the error.
    pub fn fence(&mut self, frame: Vec<u8>, host: &str, door: [u8; 5], home_gen: u32) -> Result<FenceAnswer, super::DeviceError> {
        let op = AdminOp::Fence { host: host.to_string(), door, home_gen };
        match self.admin(&op, &frame)? {
            Got::Ok(r) => wire::json_obj(&r.body)
                .and_then(|mut o| {
                    let seq = o.u53("seq")?;
                    let chain: [u8; 32] = o.hex("chain")?;
                    o.finish()?;
                    Some(FenceAnswer::Fenced { seq, chain })
                })
                .ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, x) if matches!(d.code, "relay/gap" | "relay/conflict") => match x.counters {
                Some((last_ctr, last_seq)) => Ok(FenceAnswer::Counter { last_ctr, last_seq }),
                None => Err(d),
            },
            Got::Refused(d, _) => Err(d),
        }
    }

    /// Reinstates a device with the door (device.md §15.8 step 8):
    /// `admin-nonce`, then `reinstate` signed by the recovery key with the
    /// `n` wraps in epoch order.
    pub fn reinstate(&mut self, dev: [u8; 16], first_epoch: u32, wraps: Vec<[u8; 96]>) -> Result<(), super::DeviceError> {
        let op = AdminOp::Reinstate { dev: DevId(dev), first_epoch, wraps };
        self.empty_answer(&op, &[])
    }

    /// Appends one frame of `dev_R` with the door (device.md §15.8 step 9;
    /// relay.md §9.3): `new` and `dup` are `Stored`; a refused result is
    /// the error.
    pub fn append(&mut self, frame: Vec<u8>) -> Result<AppendAnswer, super::DeviceError> {
        let body = wire::batch(&[frame]).ok_or_else(|| e("device/frame_size"))?;
        let req = self.req(Method::Post, format!("{}/append", self.base()), self.door_auth(), Some(body), wire::RESULTS_MAX);
        match self.send(&req, true)? {
            Got::Ok(r) => match wire::parse_results(&r.body, 1).and_then(|mut v| v.pop()) {
                Some(taskdeck_sync::AppendResult::New { seq, chain } | taskdeck_sync::AppendResult::Dup { seq, chain }) => {
                    Ok(AppendAnswer::Stored { seq, chain })
                }
                Some(taskdeck_sync::AppendResult::Gap { last_ctr, last_seq }) => Ok(AppendAnswer::Gap { last_ctr, last_seq }),
                Some(taskdeck_sync::AppendResult::Conflict { seq, .. }) => Ok(AppendAnswer::Conflict { seq }),
                Some(taskdeck_sync::AppendResult::Refused { status, code }) => {
                    Err(DeviceError { code: relay_code(&code), status: Some(status), message: None })
                }
                Some(taskdeck_sync::AppendResult::Skipped) | None => Err(e(BAD_ANSWER)),
            },
            Got::Refused(d, _) => Err(d),
        }
    }

    /// Revokes a device with the door (device.md §15.8 step 11).
    pub fn revoke(&mut self, dev: [u8; 16]) -> Result<(), super::DeviceError> {
        self.empty_answer(&AdminOp::Revoke(DevId(dev)), &[])
    }

    /// `recovery_register` in seq mode (relay.md §12.12; device.md §18.5):
    /// the new recovery identity of the `K`-shape entry at `seq`, signed by
    /// the current (old) recovery key, with the door. The answer names that
    /// seq.
    pub(crate) fn recovery_register(&mut self, seq: u64, new_dev: [u8; 16], sign_pk: [u8; 32], frame_hash: [u8; 32]) -> Result<(), DeviceError> {
        let op = AdminOp::RecoveryRegister { dev: DevId(new_dev), sign_pk, frame_hash: FrameHash(frame_hash) };
        match self.admin(&op, &seq.to_be_bytes())? {
            Got::Ok(r) => wire::json_obj(&r.body)
                .and_then(|mut o| {
                    let s = o.u53("seq")?;
                    let _: [u8; 32] = o.hex("chain")?;
                    o.finish()?;
                    (s == seq).then_some(())
                })
                .ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, _) => Err(d),
        }
    }

    fn empty_answer(&mut self, op: &AdminOp, extra: &[u8]) -> Result<(), DeviceError> {
        match self.admin(op, extra)? {
            Got::Ok(r) => wire::json_obj(&r.body).and_then(crate::strict_json::Obj::finish).ok_or_else(|| e(BAD_ANSWER)),
            Got::Refused(d, _) => Err(d),
        }
    }
}

/// The `home_gen` of a membership in its canonical bytes (`seal.md`
/// §13.2): the relay generation a Fence must exceed (§15.8 step 5,
/// `home_gen: current + 1`).
pub fn home_gen(membership: &[u8]) -> Option<u32> {
    crate::adapt::home_gen_of(membership)
}

/// The two mints of step 1 (`mint` signs and sends one `mint_read_token`): at
/// epoch 1, then, on a `relay/stale_epoch` refusal, once at its `read_epoch`
/// when that is no higher than `epoch_cap`. A refusal naming a higher epoch
/// is `device/recovery_token` and nothing is signed for it: a relay could
/// otherwise push the board's `read_epoch` up to 2^32 - 1 through the tool's
/// signature (H17, review finding L3). Its message names the epoch and says
/// when to run again with `--accept-read-epoch`: with `accept` equal to that
/// epoch (and to nothing else) the second mint is signed at it (H18, Q14).
#[allow(clippy::type_complexity)]
fn mint_for(
    mint: &mut dyn FnMut(u32) -> Result<Result<Zeroizing<String>, (DeviceError, Option<u64>)>, DeviceError>,
    epoch_cap: u32,
    accept: Option<u32>,
) -> Result<Zeroizing<String>, DeviceError> {
    let refused = |d: DeviceError| DeviceError { code: TOKEN, status: d.status, message: Some(d.code.to_string()) };
    match mint(1)? {
        Ok(t) => Ok(t),
        Err((d, Some(read_epoch))) if d.code == "relay/stale_epoch" => {
            let epoch = u32::try_from(read_epoch).map_err(|_| e(BAD_ANSWER))?;
            if epoch > epoch_cap && accept != Some(epoch) {
                let given = match accept {
                    Some(n) => format!(" (--accept-read-epoch {n} is not the relay's value)"),
                    None => String::new(),
                };
                return Err(DeviceError {
                    code: TOKEN,
                    status: d.status,
                    message: Some(format!(
                        "the relay's read epoch is {epoch}, above this backup's {epoch_cap}{given}; run again with \
                         --accept-read-epoch {epoch} only if devices were revoked or reinstated, or the board was purged, since the backup was taken"
                    )),
                });
            }
            match mint(epoch)? {
                Ok(t) => Ok(t),
                Err((d, _)) => Err(refused(d)),
            }
        }
        Err((d, _)) => Err(refused(d)),
    }
}

/// The wall clock of the tool's budget day (§10.8).
fn wall_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn clone_req(r: &Req) -> Req {
    let auth = match &r.auth {
        Auth::Token(t) => Auth::Token(t.clone()),
        Auth::Door(d) => Auth::Door(*d),
        Auth::Create(c) => Auth::Create(c.clone()),
        Auth::Stored => Auth::Stored,
    };
    Req { method: r.method, host: r.host.clone(), path: r.path.clone(), auth, proof: r.proof.clone(), body: r.body.clone(), limit: r.limit }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DEV-BKP-011: the host, board and door come from the sheet's relay
    /// address; an address that does not parse is refused before anything
    /// is sent, and `dev_R` is derived from the sheet's keys and the board.
    #[test]
    fn the_link_takes_everything_from_the_address() {
        let seed = taskdeck_seal::RecoverySeed::generate(&mut OsEntropy).unwrap();
        let keys = seed.keys();
        let board = [7u8; 16];
        let door = [1, 2, 3, 4, 5];
        let addr = wire::address_text("relay.example", &board, &door);
        let l = RecoveryLink::new(&addr, &keys, crate::TrustRoots::Bundled).expect("parses");
        assert_eq!((l.host.as_str(), l.board, l.door), ("relay.example", board, door));
        assert_eq!(l.dev_r, keys.public().dev(&BoardId(board)).0);
        assert!(RecoveryLink::new("not an address", &keys, crate::TrustRoots::Bundled).is_err());
    }

    /// H17 (review finding L3): the relay answers the first mint with `relay/stale_epoch` and a
    /// `read_epoch` of 2^32 - 1. The tool signs one mint (epoch 1) and nothing above the restore's
    /// own membership epoch; an epoch within it is minted once, as before.
    #[test]
    fn a_read_epoch_above_the_restores_is_never_signed() {
        let stale = |read_epoch: u64| {
            Err((DeviceError { code: "relay/stale_epoch", status: Some(409), message: None }, Some(read_epoch)))
        };
        let token = || Zeroizing::new("t".to_string());
        // The attack: the relay names the top of the range.
        let mut asked = Vec::new();
        let got = mint_for(
            &mut |epoch| {
                asked.push(epoch);
                Ok(if epoch == 1 { stale(4_294_967_295) } else { Ok(token()) })
            },
            3,
            None,
        );
        assert_eq!(got.err().map(|d| d.code), Some(TOKEN));
        assert_eq!(asked, vec![1], "nothing was signed at the epoch the relay named");
        // One above the cap is refused too; the cap itself and below are minted, once.
        let mut asked = Vec::new();
        assert!(mint_for(&mut |epoch| { asked.push(epoch); Ok(if epoch == 1 { stale(4) } else { Ok(token()) }) }, 3, None).is_err());
        assert_eq!(asked, vec![1]);
        for within in [2u64, 3] {
            let mut asked = Vec::new();
            let got = mint_for(&mut |epoch| { asked.push(epoch); Ok(if epoch == 1 { stale(within) } else { Ok(token()) }) }, 3, None);
            assert!(got.is_ok());
            assert_eq!(asked, vec![1, within as u32]);
        }
        // A second refusal is the same error as before.
        let got = mint_for(&mut |_| Ok(stale(2)), 3, None);
        assert_eq!(got.err().map(|d| d.code), Some(TOKEN));
        // A read_epoch that is not a u32 is a bad answer.
        let got = mint_for(&mut |_| Ok(stale(1 << 40)), u32::MAX, None);
        assert_eq!(got.err().map(|d| d.code), Some(BAD_ANSWER));
    }

    /// H18 (Q14): a backup older than the board's last revocation or reinstatement is topped up
    /// only when the user passes back the epoch the relay named: refused without the flag (the
    /// message names the epoch and the flag), signed at exactly that epoch with it, refused when
    /// the flag differs from the relay's value, above or below it.
    #[test]
    fn an_accepted_read_epoch_is_signed_only_when_it_is_the_relays_value() {
        let stale = |read_epoch: u64| {
            Err((DeviceError { code: "relay/stale_epoch", status: Some(409), message: None }, Some(read_epoch)))
        };
        let token = || Zeroizing::new("t".to_string());
        let run = |accept: Option<u32>, relay_says: u64| {
            let mut asked = Vec::new();
            let got = mint_for(
                &mut |epoch| {
                    asked.push(epoch);
                    Ok(if epoch == 1 { stale(relay_says) } else { Ok(token()) })
                },
                3,
                accept,
            );
            (got, asked)
        };
        // Without the flag: refused, and the message names the value and the flag.
        let (got, asked) = run(None, 7);
        let Err(err) = got else { panic!("refused") };
        assert_eq!((err.code, asked), (TOKEN, vec![1]));
        let m = err.message.expect("a message");
        assert!(m.contains("read epoch is 7") && m.contains("--accept-read-epoch 7") && m.contains("revoked or reinstated, or the board was purged"), "{m}");
        // With the matching flag: signed once, at exactly that epoch.
        let (got, asked) = run(Some(7), 7);
        assert!(got.is_ok());
        assert_eq!(asked, vec![1, 7]);
        // With a flag that differs from the relay's value, above or below it: nothing is signed.
        for other in [6u32, 8, 4_294_967_295] {
            let (got, asked) = run(Some(other), 7);
            assert_eq!(got.err().map(|d| d.code), Some(TOKEN));
            assert_eq!(asked, vec![1], "flag {other}");
        }
        // The flag does not lift the cap for a value the relay did not name.
        let (got, asked) = run(Some(7), 9);
        assert!(got.is_err());
        assert_eq!(asked, vec![1]);
    }

    /// The relay's codes map to themselves; anything else is a bad answer.
    #[test]
    fn relay_codes_are_the_catalogue() {
        assert_eq!(relay_code("relay/gap"), "relay/gap");
        assert_eq!(relay_code("relay/stale_epoch"), "relay/stale_epoch");
        assert_eq!(relay_code("relay/made_up"), BAD_ANSWER);
    }

    /// relay.md §4.2: the counters and `read_epoch` of a refusal are read,
    /// strictly (both counters or neither).
    #[test]
    fn refusal_extras_parse_strictly() {
        let (r, x) = wire::parse_refusal_extra(409, br#"{"error":"relay/gap","last_ctr":4,"last_seq":9}"#).unwrap();
        assert_eq!((r.code.as_str(), x.counters), ("relay/gap", Some((4, 9))));
        let (_, x) = wire::parse_refusal_extra(409, br#"{"error":"relay/stale_epoch","read_epoch":3}"#).unwrap();
        assert_eq!(x.read_epoch, Some(3));
        assert!(wire::parse_refusal_extra(409, br#"{"error":"relay/gap","last_ctr":4}"#).is_none());
    }
}

//! The transport (device.md §10): the thread `taskdeck-https`, which
//! performs relay requests one at a time in the order they were queued
//! (§4.2), and turns the engine's relay effects into exactly the requests of
//! §10.5 and their answers into exactly the events of §10.6 (DEV-NET-007,
//! DEV-NET-011). It does no file I/O: a token it learns is made durable by
//! the sync thread before it is used (DEV-LOGIN-001).
//!
//! It owns the session of each `Connect`: the backoff before acting on it
//! (§10.7, `link.rs`), the hold of a phone in the background (§10.9), the
//! login and `caps`, and the choice between the socket (the thread
//! `taskdeck-net`, `socket.rs`, when the relay pushes and the device is in
//! the foreground, DEV-NET-008) and HTTPS polling. Every request to a relay,
//! of every kind, and every socket message sent pass the one request budget
//! of §10.8 (`Link::admit`).

pub(crate) mod http;
pub(crate) mod link;
pub(crate) mod socket;
pub(crate) mod tls;
pub(crate) mod wire;

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use taskdeck_core::command::LogCommand;
use taskdeck_seal::{AdminOp, BlobId, Chain, CompactArgs, DevId, DeviceKeys, FrameHash, OsEntropy, SeedArgs, SeedEntry, Signer};
use taskdeck_sync::{
    AdminOk, AdminRequest, BlobMeta, BlobOk, BlobRequest, Effect, Event, RelayRefusal, RelayRow, RelayTarget,
};
use zeroize::Zeroizing;

pub(crate) use http::{Auth, Fail, Method, Req, Resp, USER_AGENT};
pub(crate) use link::{Link, next_midnight};

use crate::runtime::Clock;
use crate::store::RelayToken;
use crate::strict_json::{Obj, hex};

/// What the transport needs of the active identity.
pub(crate) struct NetConfig {
    pub(crate) board: [u8; 16],
    pub(crate) dev: [u8; 16],
    pub(crate) keys: DeviceKeys,
    pub(crate) tokens: Vec<RelayToken>,
    /// `Loaded.session`: the session of every socket hello (DEV-NET-006).
    pub(crate) session: [u8; 16],
}

/// A reply to a request that is not an engine effect.
pub(crate) type Reply = Box<dyn FnOnce(Result<Resp, Fail>) + Send>;

/// A job for the thread `taskdeck-https`.
pub(crate) enum Job {
    /// The active identity (after an open, a create or a join); `None` drops
    /// it. The backoff starts again (§10.7: no wait after a reset).
    Configure(Option<Box<NetConfig>>),
    /// An engine effect of connection generation `conn`.
    Effect { conn: u64, effect: Effect },
    /// A request of a flow (create, pairing). `Auth::Stored` takes the token
    /// stored for the request's host, with one login on `token_stale`.
    Raw { req: Req, reply: Reply },
    /// The create secret of a move's new relay (device.md §17.8
    /// `move_board`), held for its `Door` and `Seed`; `None` wipes it.
    MoveSecret(Option<(String, Zeroizing<String>)>),
    /// `notify_resume` (device.md §17.9, §10.7): the next `Connect` skips
    /// the backoff once.
    Resume,
    /// `set_foreground` (§10.9).
    Foreground(bool),
    /// A background run starts (`true`) or ends (§10.9).
    Background(bool),
    /// From `taskdeck-net`: the socket of `conn` was closed with 4003
    /// (`reopen: false`: login, then `Disconnected`), or its upgrade was
    /// refused `token_stale` (`reopen: true`: login, then one more upgrade).
    Relogin { conn: u64, reopen: bool },
    /// `mint_read_token { dev: own, epoch }` (device.md §15.4, relay.md
    /// §12.11): signed by this device, with its token, to the session's
    /// relay; the answer goes back as `Back::ReadToken`.
    MintReadToken { epoch: u32 },
    /// Whether the engine is stopped `Revoked` (engine.md §24.4), sent
    /// before each `Connect`: while it is, every `Connect` logs in, even
    /// with a stored token (device.md §10.3 case 4).
    Revoked(bool),
    /// `shutdown`: the socket thread is stopped and joined, then this one.
    Stop,
}

/// The wraps of a reinstatement in a `login` answer (relay.md §10.3,
/// ruling S24): `first_epoch` and the wraps in epoch order.
pub(crate) type MissedWraps = (u32, Vec<[u8; 96]>);

/// What the transport hands the sync thread.
pub(crate) enum Back {
    /// An event for the engine, of connection generation `conn`.
    Event { conn: u64, event: Box<Event<LogCommand>> },
    /// A token to make durable in `device.tdk` before it is used; the
    /// transport waits for `ack` (DEV-LOGIN-001).
    StoreToken { token: RelayToken, ack: Sender<bool> },
    /// The token of a `register` answer, for the pairing machine (§18.3).
    RegisterToken { dev: [u8; 16], token: Zeroizing<String> },
    /// The request count to write to `device.tdk` (§10.8).
    Requests { day: i64, count: u32 },
    /// The socket's `slot` notice, for the pairing machine (§18.3).
    Slot { tid: [u8; 16] },
    /// The answer to `Job::MintReadToken` (device.md §15.4): the role-2
    /// token, or the refusal's code.
    ReadToken { epoch: u32, result: Result<Zeroizing<String>, String> },
}

/// The sink the network threads send to; `false` when the sync thread is gone.
pub(crate) type Sink = Box<dyn Fn(Back) -> bool + Send + Sync>;

/// How the thread starts.
pub(crate) struct Start {
    pub(crate) rx: Receiver<Job>,
    /// This thread's own queue, for `taskdeck-net`.
    pub(crate) me: Sender<Job>,
    pub(crate) link: Arc<Link>,
    pub(crate) clock: Clock,
    /// The run's TLS configuration (`None`: it could not be built).
    pub(crate) tls: Option<Arc<rustls::ClientConfig>>,
    /// Desktops are in the foreground; Android is not until told (DEV-NET-017).
    pub(crate) desktop: bool,
}

/// A `Connect` waiting for its backoff (§10.7) or, on Android, for the
/// foreground or a background run (§10.9).
struct Pending {
    conn: u64,
    relay: RelayTarget,
    due: u64,
}

/// The thread's body: performs jobs until `Stop` or the channel closes.
pub(crate) fn run(s: Start) {
    let Start { rx, me, link, clock, tls, desktop } = s;
    let mut w = Worker {
        client: http::Client::new(tls.clone()),
        tls,
        cfg: None,
        tokens: BTreeMap::new(),
        link,
        clock,
        me,
        sock: None,
        conn: 0,
        socket_conn: None,
        target: None,
        move_secret: None,
        desktop,
        foreground: desktop,
        bg: None,
        pending: None,
        held: VecDeque::new(),
        reopened: None,
        hello_now: std::cell::Cell::new(false),
        revoked: false,
    };
    loop {
        if w.ready() {
            if let Some(p) = w.pending.take() {
                w.connect(p.conn, &p.relay);
            }
            w.replay();
            continue;
        }
        let job = match w.pending.as_ref() {
            Some(p) if w.allowed() => {
                let d = if w.clock.injected() { 20 } else { p.due.saturating_sub(w.clock.mono_ms()).clamp(1, 1_000) };
                match rx.recv_timeout(Duration::from_millis(d)) {
                    Ok(j) => j,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            _ => match rx.recv() {
                Ok(j) => j,
                Err(_) => break,
            },
        };
        if !w.job(job) {
            break;
        }
    }
    w.stop_socket();
}

/// The outcome of one exchange as §10.6 classifies it before its code.
pub(crate) enum Outcome {
    /// A relay answer with a 2xx status, or a refusal body the caller reads.
    Answer(Resp),
    /// A JSON refusal of the relay (`X-TD-Relay` present).
    Refused(RelayRefusal),
    /// Delivered as `Disconnected { unreachable, paused_until_ms }`.
    Disconnect { unreachable: bool, paused_until_ms: Option<i64> },
    /// `507 relay/storage_refused`: `RelayRefused` with `until` the next 00:00 UTC.
    Paused(RelayRefusal),
    /// The body failed its layout (DEV-NET-009).
    Bad,
    /// A host this build may not reach.
    Insecure,
}

pub(crate) const BAD_ANSWER: &str = "device/bad_answer";
pub(crate) const INSECURE: &str = "device/insecure_url";
pub(crate) const TOKEN_STALE: &str = "relay/token_stale";
/// No create secret is held for the new relay of a move.
const NO_SECRET: &str = "device/create_secret";
/// The new relay of a move did not answer.
const UNREACHABLE: &str = "device/relay_unreachable";

pub(crate) fn refusal(status: u16, code: &str) -> RelayRefusal {
    RelayRefusal { status, code: code.to_string(), until: None, head: None, index: None }
}

/// An answer classified by relay.md §14.5 first (DEV-NET-011).
pub(crate) fn classify(resp: Resp, wall_ms: i64) -> Outcome {
    if !resp.relay {
        if resp.status == 429 {
            return Outcome::Disconnect { unreachable: false, paused_until_ms: Some(next_midnight(wall_ms)) };
        }
        return Outcome::Disconnect { unreachable: true, paused_until_ms: None };
    }
    if (200..300).contains(&resp.status) || !resp.json {
        return Outcome::Answer(resp);
    }
    let Some(mut r) = wire::parse_refusal(resp.status, &resp.body) else { return Outcome::Bad };
    match (r.status, r.code.as_str()) {
        (503, "relay/object_unavailable" | "relay/misconfigured") | (408, "relay/slow") => {
            Outcome::Disconnect { unreachable: true, paused_until_ms: None }
        }
        (507, _) => {
            r.until = Some(next_midnight(wall_ms));
            Outcome::Paused(r)
        }
        _ => Outcome::Refused(r),
    }
}

struct Worker {
    client: http::Client,
    tls: Option<Arc<rustls::ClientConfig>>,
    cfg: Option<Box<NetConfig>>,
    tokens: BTreeMap<String, RelayToken>,
    link: Arc<Link>,
    clock: Clock,
    me: Sender<Job>,
    /// The thread `taskdeck-net`, started at the first socket.
    sock: Option<(Sender<socket::Cmd>, std::thread::JoinHandle<()>)>,
    /// The generation of the latest `Connect`.
    conn: u64,
    /// The generation whose session runs on the socket.
    socket_conn: Option<u64>,
    target: Option<RelayTarget>,
    move_secret: Option<(String, Zeroizing<String>)>,
    desktop: bool,
    foreground: bool,
    /// A background run: the `Connect`s it still lets through (one).
    bg: Option<u8>,
    pending: Option<Pending>,
    /// Effects queued behind a pending `Connect`, in order.
    held: VecDeque<Job>,
    /// The session whose upgrade was already retried after a login.
    reopened: Option<u64>,
    /// A `Hello`'s request is being sent (the budget's one exception).
    hello_now: std::cell::Cell<bool>,
    /// The engine is stopped `Revoked` (`Job::Revoked`, §10.3 case 4).
    revoked: bool,
}

impl Worker {
    fn send(&self, conn: u64, event: Event<LogCommand>) {
        let _ = self.link.send(Back::Event { conn, event: Box::new(event) });
    }

    fn board_path(&self) -> Option<String> {
        self.cfg.as_ref().map(|c| format!("/v1/b/{}", hex(&c.board)))
    }

    /// §10.9: whether a `Connect` may go out now.
    fn allowed(&self) -> bool {
        self.desktop || self.foreground || self.bg.is_some_and(|n| n > 0)
    }

    fn ready(&self) -> bool {
        self.pending.as_ref().is_some_and(|p| self.allowed() && self.clock.mono_ms() >= p.due)
    }

    /// The jobs queued behind a `Connect`, until another one is pending.
    fn replay(&mut self) {
        while self.pending.is_none() {
            let Some(j) = self.held.pop_front() else { break };
            if !self.job(j) {
                break;
            }
        }
    }

    fn job(&mut self, job: Job) -> bool {
        match job {
            Job::Stop => return false,
            Job::Configure(cfg) => {
                self.close_socket();
                self.tokens = cfg.as_ref().map(|c| c.tokens.iter().map(|t| (t.host.clone(), t.clone())).collect()).unwrap_or_default();
                self.cfg = cfg;
                self.pending = None;
                self.held.clear();
                self.conn = 0;
                self.reopened = None;
                self.link.clear_dead();
                self.link.backoff().reset();
            }
            Job::Effect { conn, effect } => {
                if matches!(effect, Effect::Disconnect) && self.pending.as_ref().is_some_and(|p| p.conn == conn) {
                    // A `Connect` the engine took back before it was acted on.
                    self.pending = None;
                    self.link.end(conn, self.clock.mono_ms());
                    return true;
                }
                if self.pending.is_some() {
                    self.held.push_back(Job::Effect { conn, effect });
                    return true;
                }
                if !matches!(effect, Effect::Connect { .. }) && self.link.is_dead(conn) {
                    // The session of this generation ended; its later
                    // requests are not sent (their answers would be
                    // discarded, device.md §10.5 `Disconnect`).
                    return true;
                }
                self.effect(conn, effect);
            }
            Job::Raw { req, reply } => {
                let r = self.raw(req);
                reply(r);
            }
            Job::MintReadToken { epoch } => {
                let result = self.mint_read_token(epoch);
                let _ = self.link.send(Back::ReadToken { epoch, result });
            }
            Job::MoveSecret(s) => self.move_secret = s,
            Job::Resume => match self.pending.as_mut() {
                // The waiting `Connect` goes now: the skip is spent on it.
                Some(p) => p.due = 0,
                None => self.link.backoff().resume(),
            },
            Job::Foreground(v) => {
                self.foreground = v;
                if !v && self.bg.is_none() {
                    self.quiet();
                }
            }
            Job::Background(on) => {
                if on {
                    self.bg = Some(1);
                    self.fresh_session();
                } else if self.bg.take().is_some() {
                    self.quiet();
                }
            }
            Job::Relogin { conn, reopen } => self.relogin(conn, reopen),
            Job::Revoked(v) => self.revoked = v,
        }
        true
    }

    /// §10.9: on Android out of the foreground and outside a background
    /// run, the socket closes and the session ends `Disconnected {
    /// unreachable: false }`; the next `Connect` is held (DEV-NET-013).
    fn quiet(&mut self) {
        if self.desktop || self.foreground || self.conn == 0 || self.pending.is_some() || self.link.is_dead(self.conn) {
            return;
        }
        self.close_socket();
        let conn = self.conn;
        self.link.end(conn, self.clock.mono_ms());
        self.send(conn, Event::Disconnected { unreachable: false, paused_until_ms: None });
    }

    /// §10.9 (TT-SAL/taskdeck#82): a background run syncs on a session of
    /// its own. A session that had its welcome before the run (kept from an
    /// earlier foreground) only polls every 30,000 ms, so the head it shows
    /// is old: it ends `Disconnected { unreachable: false }`, not counted
    /// against the backoff, and the run's `Connect` brings a fresh welcome.
    /// A session still waiting for its welcome is left: that welcome is new.
    fn fresh_session(&mut self) {
        let conn = self.conn;
        if conn == 0 || self.pending.is_some() || self.link.is_dead(conn) || !self.link.backoff().welcomed(conn) {
            return;
        }
        self.close_socket();
        self.link.retire(conn);
        self.send(conn, Event::Disconnected { unreachable: false, paused_until_ms: None });
    }

    /// One exchange through the budget (§10.8), classified by relay.md
    /// §14.5 first (DEV-NET-011). `hello` marks a `Hello`'s request, the one
    /// request let through over the budget every 900,000 ms.
    fn exchange_as(&self, req: &Req, hello: bool) -> Outcome {
        let wall = self.clock.wall_ms();
        if let Err(until) = self.link.admit(wall, hello) {
            return Outcome::Disconnect { unreachable: false, paused_until_ms: Some(until) };
        }
        match self.client.perform(req) {
            Ok(r) => classify(r, self.clock.wall_ms()),
            Err(Fail::Unreachable) => Outcome::Disconnect { unreachable: true, paused_until_ms: None },
            Err(Fail::Insecure) => Outcome::Insecure,
        }
    }

    fn exchange(&self, req: &Req) -> Outcome {
        self.exchange_as(req, self.hello_now.get())
    }

    /// An exchange with the stored token of `host`: a `401 relay/token_stale`
    /// logs in and sends the request once more (§10.3, DEV-LOGIN-002).
    fn with_token(&mut self, host: &str, build: &dyn Fn(Auth) -> Req) -> Result<Outcome, Outcome> {
        let Some(t) = self.tokens.get(host) else {
            return Err(Outcome::Refused(refusal(401, "relay/unauthorized")));
        };
        let out = self.exchange(&build(Auth::Token(t.token.clone())));
        match &out {
            Outcome::Refused(r) if r.code == TOKEN_STALE => {
                let door = None;
                self.login(host, door)?;
                let t = self.tokens.get(host).map(|t| t.token.clone()).unwrap_or_default();
                Ok(self.exchange(&build(Auth::Token(t))))
            }
            _ => Ok(out),
        }
    }

    /// Login (device.md §10.3, relay.md §10.3): `login-nonce` with the stored
    /// token or the door, `sign_login` with the origin of this device's own
    /// target, `login`; a first `no_nonce` or `bad_gen` restarts it once
    /// (DEV-LOGIN-003). The new token is durable before this returns
    /// (DEV-LOGIN-001). The answer's `wraps` (a reinstatement's missed
    /// roots, relay.md §10.3), parsed strictly, go to the engine as
    /// `MissedRoots` right after the login (§10.3, §10.5), and are returned.
    fn login(&mut self, host: &str, door: Option<[u8; 5]>) -> Result<Option<MissedWraps>, Outcome> {
        let Some(cfg) = self.cfg.as_ref() else { return Err(Outcome::Bad) };
        let (board, dev) = (cfg.board, cfg.dev);
        let base = format!("/v1/b/{}", hex(&board));
        let origin = taskdeck_seal::relay_origin(host).map_err(|_| Outcome::Insecure)?;
        for attempt in 0..2 {
            let auth = || match (self.tokens.get(host), door) {
                (Some(t), _) => Some(Auth::Token(t.token.clone())),
                (None, Some(d)) => Some(Auth::Door(d)),
                (None, None) => None,
            };
            let Some(a) = auth() else { return Err(Outcome::Refused(refusal(401, "relay/unauthorized"))) };
            let req = Req {
                method: Method::Post,
                host: host.to_string(),
                path: format!("{base}/login/nonce"),
                auth: a,
                proof: None,
                body: Some(dev.to_vec()),
                limit: wire::JSON_MAX,
            };
            let resp = match self.exchange(&req) {
                Outcome::Answer(r) if r.status == 200 => r,
                Outcome::Answer(_) => return Err(Outcome::Bad),
                other => return Err(other),
            };
            let (nonce, generation) = {
                let mut o = wire::json_obj(&resp.body).ok_or(Outcome::Bad)?;
                let nonce: [u8; 32] = o.hex("nonce").ok_or(Outcome::Bad)?;
                let generation = u32::try_from(o.u53("gen").ok_or(Outcome::Bad)?).map_err(|_| Outcome::Bad)?;
                o.u53("expires").ok_or(Outcome::Bad)?;
                o.finish().ok_or(Outcome::Bad)?;
                (nonce, generation)
            };
            let Some(cfg) = self.cfg.as_ref() else { return Err(Outcome::Bad) };
            let (client_nonce, sig) = taskdeck_seal::sign_login(
                &cfg.keys,
                &origin,
                &taskdeck_seal::BoardId(board),
                generation,
                &nonce,
                &mut OsEntropy,
            )
            .map_err(|_| Outcome::Bad)?;
            let mut body = Vec::with_capacity(148);
            body.extend_from_slice(&dev);
            body.extend_from_slice(&generation.to_be_bytes());
            body.extend_from_slice(&nonce);
            body.extend_from_slice(&client_nonce);
            body.extend_from_slice(&sig);
            let Some(a) = auth() else { return Err(Outcome::Bad) };
            let req = Req {
                method: Method::Post,
                host: host.to_string(),
                path: format!("{base}/login"),
                auth: a,
                proof: None,
                body: Some(body),
                limit: wire::JSON_MAX,
            };
            match self.exchange(&req) {
                Outcome::Answer(r) if r.status == 200 => {
                    let mut o = wire::json_obj(&r.body).ok_or(Outcome::Bad)?;
                    let token = Zeroizing::new(o.string("token").ok_or(Outcome::Bad)?);
                    let gen2 = u32::try_from(o.u53("gen").ok_or(Outcome::Bad)?).map_err(|_| Outcome::Bad)?;
                    let push = o.boolean("push").ok_or(Outcome::Bad)?;
                    let wraps = match o.take("wraps") {
                        None => None,
                        Some(v) => Some(parse_wraps(v).ok_or(Outcome::Bad)?),
                    };
                    o.finish().ok_or(Outcome::Bad)?;
                    if !wire::is_token(&token) || gen2 != generation {
                        return Err(Outcome::Bad);
                    }
                    let t = RelayToken { host: host.to_string(), generation: gen2, push: Some(push), token };
                    self.store_token(t)?;
                    // §10.3: the missed roots go to the engine right after
                    // the login that carried them, before any other input.
                    if let Some((first_epoch, wraps)) = wraps.clone() {
                        self.send(self.conn, Event::MissedRoots { first_epoch, wraps });
                    }
                    return Ok(wraps);
                }
                Outcome::Refused(r) if attempt == 0 && matches!(r.code.as_str(), "relay/no_nonce" | "relay/bad_gen") => {
                    continue;
                }
                Outcome::Answer(_) => return Err(Outcome::Bad),
                other => return Err(other),
            }
        }
        Err(Outcome::Bad)
    }

    /// Hands the token to the sync thread and waits until it is durable.
    fn store_token(&mut self, t: RelayToken) -> Result<(), Outcome> {
        let (ack, wait) = std::sync::mpsc::channel();
        if !self.link.send(Back::StoreToken { token: t.clone(), ack }) {
            return Err(Outcome::Bad);
        }
        match wait.recv_timeout(Duration::from_secs(30)) {
            Ok(true) => {
                self.tokens.insert(t.host.clone(), t);
                Ok(())
            }
            _ => Err(Outcome::Bad),
        }
    }

    // ------------------------------------------------------------ effects (§10.5)

    fn effect(&mut self, conn: u64, effect: Effect) {
        match effect {
            Effect::Connect { relay } => self.on_connect(conn, relay),
            Effect::Disconnect => {
                if conn == self.conn {
                    self.close_socket();
                    if !self.link.is_dead(conn) {
                        self.link.end(conn, self.clock.mono_ms());
                    }
                }
            }
            Effect::Hello => self.hello(conn),
            Effect::Read { req, after, limit } => {
                if self.socket_conn == Some(conn) {
                    self.sock_send(socket::Cmd::Read { conn, req, after, limit });
                } else {
                    self.read(conn, req, after, limit);
                }
            }
            Effect::Append { req, frames } => {
                if self.socket_conn == Some(conn) {
                    match wire::batch(&frames) {
                        Some(batch) => {
                            let n = frames.len();
                            self.sock_send(socket::Cmd::Append { conn, req, batch, n });
                        }
                        None => self.fail(conn, Some(req), Outcome::Bad),
                    }
                } else {
                    self.append(conn, req, frames);
                }
            }
            Effect::Admin { req, op } => {
                // The answer goes to the engine before any socket event that
                // follows it (fit.md t1-2).
                self.link.set_admin_busy(self.socket_conn.is_some());
                self.admin(conn, req, op);
                self.link.set_admin_busy(false);
            }
            Effect::Blob { req, op } => self.blob(conn, req, op),
            _ => {}
        }
    }

    /// The host of the current relay target: the last `Connect`'s.
    fn host(&self) -> Option<String> {
        self.target.as_ref().map(|t| t.host.clone())
    }

    /// Delivers an outcome that is not an answer for a request of `req`.
    fn fail(&mut self, conn: u64, req: Option<u64>, o: Outcome) {
        match o {
            Outcome::Disconnect { unreachable, paused_until_ms } => {
                if self.socket_conn == Some(conn) {
                    self.close_socket();
                }
                self.link.end(conn, self.clock.mono_ms());
                self.send(conn, Event::Disconnected { unreachable, paused_until_ms });
            }
            Outcome::Refused(r) | Outcome::Paused(r) => self.send(conn, Event::RelayRefused { req, refusal: r }),
            Outcome::Bad | Outcome::Answer(_) => {
                self.send(conn, Event::RelayRefused { req, refusal: refusal(0, BAD_ANSWER) })
            }
            Outcome::Insecure => self.send(conn, Event::RelayRefused { req, refusal: refusal(0, INSECURE) }),
        }
    }

    // ------------------------------------------------------------ the session

    /// A `Connect` (§10.5): the previous session's socket closes, and the
    /// `Connect` waits for its backoff (§10.7), and on Android for the
    /// foreground or a background run (§10.9).
    fn on_connect(&mut self, conn: u64, relay: RelayTarget) {
        self.close_socket();
        self.conn = conn;
        let now = self.clock.mono_ms();
        let wait = self.link.connect_wait(conn, now);
        self.pending = Some(Pending { conn, relay, due: now.saturating_add(wait) });
    }

    /// A `Connect` that cannot go on (§10.6): a refusal as `RelayRefused {
    /// req: None }` then `Disconnected { unreachable: false }` (DEV-NET-020);
    /// no answer as its `Disconnected`. Either way a failure (§10.7).
    fn end_connect(&mut self, conn: u64, o: Outcome) {
        self.close_socket();
        self.link.end(conn, self.clock.mono_ms());
        match o {
            Outcome::Disconnect { unreachable, paused_until_ms } => {
                self.send(conn, Event::Disconnected { unreachable, paused_until_ms });
            }
            other => {
                let r = match other {
                    Outcome::Refused(r) | Outcome::Paused(r) => r,
                    Outcome::Insecure => refusal(0, INSECURE),
                    _ => refusal(0, BAD_ANSWER),
                };
                self.send(conn, Event::RelayRefused { req: None, refusal: r });
                self.send(conn, Event::Disconnected { unreachable: false, paused_until_ms: None });
            }
        }
    }

    /// Acting on a `Connect` (§10.5), its wait over: login when no token is
    /// stored for the host (with the target's door), `caps` when the token
    /// has no `push` (DEV-NET-018); then the socket when the relay pushes and
    /// the device is in the foreground (DEV-NET-008), else `Connected {
    /// push: false }` and HTTPS. A background run's `Connect` is HTTPS only
    /// (DEV-NET-014). Over the budget only the one `Hello` goes (§10.8).
    fn connect(&mut self, conn: u64, relay: &RelayTarget) {
        self.target = Some(relay.clone());
        self.reopened = None;
        let background = !self.desktop && !self.foreground;
        if background && let Some(n) = self.bg.as_mut() {
            *n = n.saturating_sub(1);
        }
        let host = relay.host.clone();
        let wall = self.clock.wall_ms();
        let over = {
            let mut b = self.link.budget();
            b.over(wall).then(|| b.hello_open(wall))
        };
        match over {
            Some(true) if self.tokens.get(&host).is_some_and(|t| t.push.is_some()) => {
                return self.send(conn, Event::Connected { push: false });
            }
            Some(_) => {
                return self.end_connect(conn, Outcome::Disconnect { unreachable: false, paused_until_ms: Some(next_midnight(wall)) });
            }
            None => {}
        }
        // §10.3 cases 1 and 4: no token for the host, or the engine is
        // stopped `Revoked` (so that a reinstatement's wraps arrive).
        if (!self.tokens.contains_key(&host) || self.revoked)
            && let Err(o) = self.login(&host, Some(relay.door))
        {
            return self.end_connect(conn, o);
        }
        let needs_caps = self.tokens.get(&host).is_some_and(|t| t.push.is_none());
        if needs_caps {
            let Some(base) = self.board_path() else { return self.end_connect(conn, Outcome::Bad) };
            let h = host.clone();
            let build = move |a: Auth| Req {
                method: Method::Get,
                host: h.clone(),
                path: format!("{base}/caps"),
                auth: a,
                proof: None,
                body: None,
                limit: wire::JSON_MAX,
            };
            let push = match self.with_token(&host, &build) {
                Ok(Outcome::Answer(r)) if r.status == 200 => parse_caps(&r.body),
                Ok(Outcome::Answer(_)) => None,
                Ok(o) | Err(o) => return self.end_connect(conn, o),
            };
            let Some(push) = push else { return self.end_connect(conn, Outcome::Bad) };
            let Some(mut t) = self.tokens.get(&host).cloned() else { return self.end_connect(conn, Outcome::Bad) };
            t.push = Some(push);
            if let Err(o) = self.store_token(t) {
                return self.end_connect(conn, o);
            }
        }
        let push = self.tokens.get(&host).and_then(|t| t.push) == Some(true);
        if push && !background {
            self.open_socket(conn, &host);
        } else {
            self.send(conn, Event::Connected { push: false });
        }
    }

    /// Hands the socket of `conn` to `taskdeck-net` (§10.5 `Connect`).
    fn open_socket(&mut self, conn: u64, host: &str) {
        let (Some(cfg), Some(t)) = (self.cfg.as_ref(), self.tokens.get(host)) else {
            return self.end_connect(conn, Outcome::Bad);
        };
        let open = socket::Open { conn, host: host.to_string(), board: cfg.board, token: t.token.clone(), session: cfg.session };
        self.socket_conn = Some(conn);
        if !self.sock_send(socket::Cmd::Open(Box::new(open))) {
            self.socket_conn = None;
            self.end_connect(conn, Outcome::Disconnect { unreachable: true, paused_until_ms: None });
        }
    }

    /// A command for `taskdeck-net`, started at the first one.
    fn sock_send(&mut self, cmd: socket::Cmd) -> bool {
        if self.sock.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = socket::Ctx {
                link: self.link.clone(),
                clock: self.clock.clone(),
                tls: self.tls.clone(),
                jobs: self.me.clone(),
                held: Default::default(),
            };
            match std::thread::Builder::new().name("taskdeck-net".into()).spawn(move || socket::run(rx, ctx)) {
                Ok(j) => self.sock = Some((tx, j)),
                Err(_) => return false,
            }
        }
        self.sock.as_ref().is_some_and(|(tx, _)| tx.send(cmd).is_ok())
    }

    fn close_socket(&mut self) {
        if let Some(conn) = self.socket_conn.take() {
            self.sock_send(socket::Cmd::Close { conn });
            self.link.set_socket_open(false);
        }
    }

    /// Stops and joins `taskdeck-net` (DEV-THREAD-003).
    fn stop_socket(&mut self) {
        if let Some((tx, j)) = self.sock.take() {
            let _ = tx.send(socket::Cmd::Stop);
            drop(tx);
            let _ = j.join();
        }
    }

    /// §10.3 case 2 on the socket: the close 4003 logs in, then the session
    /// ends `Disconnected { unreachable: false }` (§10.6); an upgrade refused
    /// `token_stale` logs in and is sent once more.
    fn relogin(&mut self, conn: u64, reopen: bool) {
        if conn != self.conn || self.link.is_dead(conn) || self.pending.is_some() {
            return;
        }
        let Some(host) = self.host() else { return };
        let door = self.target.as_ref().map(|t| t.door);
        let login = self.login(&host, door);
        if !reopen {
            self.socket_conn = None;
            self.link.end(conn, self.clock.mono_ms());
            return self.send(conn, Event::Disconnected { unreachable: false, paused_until_ms: None });
        }
        self.socket_conn = None;
        match login.map(|_| ()) {
            Ok(()) if self.reopened != Some(conn) => {
                self.reopened = Some(conn);
                self.open_socket(conn, &host);
            }
            Ok(()) => self.end_connect(conn, Outcome::Refused(refusal(401, TOKEN_STALE))),
            Err(o) => self.end_connect(conn, o),
        }
    }

    fn get_with_token(&mut self, path: String, limit: usize) -> Result<Outcome, Outcome> {
        let Some(host) = self.host() else { return Err(Outcome::Bad) };
        let h = host.clone();
        let build = move |a: Auth| Req { method: Method::Get, host: h.clone(), path: path.clone(), auth: a, proof: None, body: None, limit };
        self.with_token(&host, &build)
    }

    fn post_with_token(&mut self, method: Method, path: String, body: Vec<u8>, limit: usize) -> Result<Outcome, Outcome> {
        let Some(host) = self.host() else { return Err(Outcome::Bad) };
        let h = host.clone();
        let build = move |a: Auth| Req {
            method,
            host: h.clone(),
            path: path.clone(),
            auth: a,
            proof: None,
            body: Some(body.clone()),
            limit,
        };
        self.with_token(&host, &build)
    }

    fn hello(&mut self, conn: u64) {
        let Some(base) = self.board_path() else { return };
        self.hello_now.set(true);
        let out = self.get_with_token(format!("{base}/hello"), wire::JSON_MAX);
        self.hello_now.set(false);
        match out {
            Ok(Outcome::Answer(r)) if r.status == 200 && r.json => match wire::parse_hello(&r.body) {
                Some(w) => {
                    self.link.backoff().welcome(conn, self.clock.mono_ms());
                    self.send(conn, Event::Welcome(w))
                }
                None => self.fail(conn, None, Outcome::Bad),
            },
            Ok(Outcome::Answer(_)) => self.fail(conn, None, Outcome::Bad),
            Ok(o) | Err(o) => self.fail(conn, None, o),
        }
    }

    fn read(&mut self, conn: u64, req: u64, after: u64, limit: u16) {
        let Some(base) = self.board_path() else { return };
        match self.get_with_token(format!("{base}/log?after={after}&limit={limit}"), wire::PAGE_MAX) {
            Ok(Outcome::Answer(r)) if r.status == 200 && !r.json => match wire::parse_page(&r.body) {
                Some(page) => self.send(conn, Event::Page { req: Some(req), page }),
                None => self.fail(conn, Some(req), Outcome::Bad),
            },
            Ok(Outcome::Answer(_)) => self.fail(conn, Some(req), Outcome::Bad),
            Ok(o) | Err(o) => self.fail(conn, Some(req), o),
        }
    }

    fn append(&mut self, conn: u64, req: u64, frames: Vec<Vec<u8>>) {
        let Some(base) = self.board_path() else { return };
        let Some(body) = wire::batch(&frames) else { return self.fail(conn, Some(req), Outcome::Bad) };
        match self.post_with_token(Method::Post, format!("{base}/append"), body, wire::RESULTS_MAX) {
            Ok(Outcome::Answer(r)) if !r.json => match wire::parse_results(&r.body, frames.len()) {
                Some(results) => self.send(conn, Event::AppendResults { req, results }),
                None => self.fail(conn, Some(req), Outcome::Bad),
            },
            Ok(Outcome::Answer(_)) => self.fail(conn, Some(req), Outcome::Bad),
            Ok(o) | Err(o) => self.fail(conn, Some(req), o),
        }
    }

    /// An admin request (§10.5): `admin-nonce` with this device as signer,
    /// then the envelope of relay.md §12.1 signed by this device (seal.md
    /// §16.2). `Door` is the `door` route of relay.md §10.9 and `SeedTail`
    /// the `seed-tail` route of §12.7, neither signed; `Door` and `Seed` go
    /// to the new relay with the create secret the runtime handed over for
    /// the move (`Job::MoveSecret`), `SeedTail` with the token the `seed`
    /// answer gave there. Every other operation goes to the current relay
    /// with this device's token.
    fn admin(&mut self, conn: u64, req: u64, op: AdminRequest) {
        let deliver = |w: &Worker, result: Result<AdminOk, RelayRefusal>| {
            w.send(conn, Event::AdminResult { req, result });
        };
        let Some(base) = self.board_path() else { return };
        // The three unsigned routes.
        match &op {
            AdminRequest::Devices => {
                return match self.get_with_token(format!("{base}/devices"), wire::JSON_MAX) {
                    Ok(Outcome::Answer(r)) if r.status == 200 => {
                        deliver(self, parse_devices(&r.body).ok_or_else(|| refusal(0, BAD_ANSWER)))
                    }
                    Ok(Outcome::Answer(_)) => deliver(self, Err(refusal(0, BAD_ANSWER))),
                    Ok(Outcome::Refused(r) | Outcome::Paused(r)) | Err(Outcome::Refused(r) | Outcome::Paused(r)) => {
                        deliver(self, Err(r))
                    }
                    Ok(o) | Err(o) => self.fail(conn, Some(req), o),
                };
            }
            AdminRequest::Door { host } => {
                let Some(secret) = self.create_secret_for(host) else { return deliver(self, Err(refusal(0, NO_SECRET))) };
                let r = Req {
                    method: Method::Get,
                    host: host.clone(),
                    path: format!("{base}/door"),
                    auth: Auth::Create(secret),
                    proof: None,
                    body: None,
                    limit: wire::JSON_MAX,
                };
                return match self.exchange(&r) {
                    Outcome::Answer(r) if r.status == 200 => {
                        let door = wire::json_obj(&r.body).and_then(|mut o| {
                            let d: [u8; 5] = o.hex("door")?;
                            o.finish()?;
                            Some(d)
                        });
                        match door {
                            Some(d) => deliver(self, Ok(AdminOk { door: Some(d), ..admin_ok() })),
                            None => deliver(self, Err(refusal(0, BAD_ANSWER))),
                        }
                    }
                    Outcome::Answer(_) | Outcome::Bad => deliver(self, Err(refusal(0, BAD_ANSWER))),
                    Outcome::Refused(r) | Outcome::Paused(r) => deliver(self, Err(r)),
                    Outcome::Insecure => deliver(self, Err(refusal(0, INSECURE))),
                    // The new relay is not the session's: its silence does not end the session.
                    Outcome::Disconnect { .. } => deliver(self, Err(refusal(0, UNREACHABLE))),
                };
            }
            AdminRequest::SeedTail { host, first, frames } => {
                let Some(fb) = wire::length_prefixed(frames) else { return deliver(self, Err(refusal(0, BAD_ANSWER))) };
                let mut body = Vec::with_capacity(10 + fb.len());
                body.extend_from_slice(&first.to_be_bytes());
                body.extend_from_slice(&(frames.len() as u16).to_be_bytes());
                body.extend_from_slice(&fb);
                let out = self.post_to(host, None, format!("{base}/seed/tail"), body);
                return match out {
                    Ok(Outcome::Answer(r)) if r.status == 200 => {
                        let head = wire::json_obj(&r.body).and_then(|mut o| {
                            let h = wire::head_of(o.take("head")?)?;
                            matches!(o.string("state")?.as_str(), "seeding" | "open").then_some(())?;
                            o.finish()?;
                            Some(h)
                        });
                        match head {
                            Some(h) => deliver(self, Ok(AdminOk { head: Some(h), ..admin_ok() })),
                            None => deliver(self, Err(refusal(0, BAD_ANSWER))),
                        }
                    }
                    Ok(o) | Err(o) => deliver(self, Err(other_relay(o))),
                };
            }
            _ => {}
        }
        // The signed operations: what is signed and what rides beside it.
        let (aop, extra, register_dev) = match &op {
            AdminRequest::Register { frame, dev, sign_pk } => (
                AdminOp::Register { dev: DevId(*dev), sign_pk: *sign_pk, frame_hash: taskdeck_seal::frame_hash(frame) },
                frame.clone(),
                Some(*dev),
            ),
            AdminRequest::RegisterSeq { seq, dev, sign_pk, frame_hash } => (
                AdminOp::Register { dev: DevId(*dev), sign_pk: *sign_pk, frame_hash: FrameHash(*frame_hash) },
                seq.to_be_bytes().to_vec(),
                Some(*dev),
            ),
            AdminRequest::RecoveryRegisterSeq { seq, dev_r, sign_pk, frame_hash } => (
                AdminOp::RecoveryRegister { dev: DevId(*dev_r), sign_pk: *sign_pk, frame_hash: FrameHash(*frame_hash) },
                seq.to_be_bytes().to_vec(),
                None,
            ),
            AdminRequest::Revoke { dev } => (AdminOp::Revoke(DevId(*dev)), Vec::new(), None),
            AdminRequest::Fence { host, door, home_gen, frame } => (
                AdminOp::Fence { host: host.clone(), door: *door, home_gen: *home_gen },
                frame.clone().unwrap_or_default(),
                None,
            ),
            AdminRequest::Seed { home_gen, first_seq, chain_before, last_seq, chain_last, blob_id, devices, .. } => (
                AdminOp::Seed(SeedArgs {
                    home_gen: *home_gen,
                    first_seq: *first_seq,
                    chain_before: Chain(*chain_before),
                    last_seq: *last_seq,
                    chain_last: Chain(*chain_last),
                    blob_id: BlobId(*blob_id),
                    entries: devices
                        .iter()
                        .map(|d| SeedEntry {
                            dev: DevId(d.dev),
                            sign_pk: d.sign_pk,
                            role: d.role,
                            status: d.status,
                            last_ctr: d.last_ctr,
                        })
                        .collect(),
                }),
                Vec::new(),
                None,
            ),
            AdminRequest::Compact { below_seq, snap_entry_seq, blob_id, keep } => (
                AdminOp::Compact(CompactArgs {
                    below_seq: *below_seq,
                    snap_entry_seq: *snap_entry_seq,
                    blob_id: BlobId(*blob_id),
                    keep_seqs: keep.clone(),
                }),
                Vec::new(),
                None,
            ),
            AdminRequest::RestoreTail { first_seq, chain_before, frames } => {
                let Some(fb) = wire::length_prefixed(frames) else { return deliver(self, Err(refusal(0, BAD_ANSWER))) };
                let mut extra = Vec::with_capacity(32 + fb.len());
                extra.extend_from_slice(chain_before);
                extra.extend_from_slice(&fb);
                let hashes = frames.iter().map(|f| taskdeck_seal::frame_hash(f)).collect();
                (AdminOp::RestoreTail { first_seq: *first_seq, frames: hashes }, extra, None)
            }
            AdminRequest::Purge { before_seq, epoch } => {
                (AdminOp::Purge { before_seq: *before_seq, epoch: *epoch }, Vec::new(), None)
            }
            AdminRequest::Door { .. } | AdminRequest::SeedTail { .. } | AdminRequest::Devices => return,
        };
        // `seed` goes to the new relay with its create secret; the rest to the session's relay.
        let (host, secret) = match &op {
            AdminRequest::Seed { host, .. } => match self.create_secret_for(host) {
                Some(s) => (host.clone(), Some(s)),
                None => return deliver(self, Err(refusal(0, NO_SECRET))),
            },
            _ => match self.host() {
                Some(h) => (h, None),
                None => return,
            },
        };
        let seeding = secret.is_some();
        let Some(cfg) = self.cfg.as_ref() else { return };
        let signer = cfg.dev;
        // The nonce.
        let nonce = match self.post_to(&host, secret.clone(), format!("{base}/admin/nonce"), signer.to_vec()) {
            Ok(Outcome::Answer(r)) if r.status == 200 => {
                let parsed = wire::json_obj(&r.body).and_then(|mut o| {
                    let n: [u8; 32] = o.hex("nonce")?;
                    o.u53("expires")?;
                    o.finish()?;
                    Some(n)
                });
                match parsed {
                    Some(n) => n,
                    None => return deliver(self, Err(refusal(0, BAD_ANSWER))),
                }
            }
            Ok(Outcome::Refused(r) | Outcome::Paused(r)) | Err(Outcome::Refused(r) | Outcome::Paused(r)) => {
                return deliver(self, Err(r))
            }
            Ok(o) | Err(o) if seeding => return deliver(self, Err(other_relay(o))),
            Ok(o) | Err(o) => return self.fail(conn, Some(req), o),
        };
        let Some(cfg) = self.cfg.as_ref() else { return };
        let sig = match taskdeck_seal::sign_admin(&Signer::Device(&cfg.keys), &aop, &taskdeck_seal::BoardId(cfg.board), &nonce) {
            Ok(s) => s,
            Err(e) => return deliver(self, Err(refusal(0, e.code()))),
        };
        let body = wire::admin_envelope(&signer, &nonce, &sig, &aop.args(), &extra);
        let out = self.post_to(&host, secret, format!("{base}/admin/{}", aop.name()), body);
        match out {
            Ok(Outcome::Answer(r)) if r.status == 200 => {
                let ok = match &op {
                    AdminRequest::Register { .. } | AdminRequest::RegisterSeq { .. } => wire::json_obj(&r.body)
                        .and_then(|mut o| {
                            let seq = o.u53("seq")?;
                            let chain: [u8; 32] = o.hex("chain")?;
                            let token = Zeroizing::new(o.string("token")?);
                            o.finish()?;
                            wire::is_token(&token).then_some((seq, chain, token))
                        })
                        .map(|(seq, chain, token)| {
                            if let Some(dev) = register_dev {
                                let _ = self.link.send(Back::RegisterToken { dev, token });
                            }
                            AdminOk { seq: Some(seq), chain: Some(chain), token: true, ..admin_ok() }
                        }),
                    AdminRequest::RecoveryRegisterSeq { .. } => parse_seq_chain(&r.body, false),
                    AdminRequest::Fence { .. } => parse_seq_chain(&r.body, true),
                    AdminRequest::Seed { host, .. } => {
                        let parsed = wire::json_obj(&r.body).and_then(|mut o| {
                            let door: [u8; 5] = o.hex("door")?;
                            let token = Zeroizing::new(o.string("token")?);
                            o.u53("next_seq")?;
                            matches!(o.string("state")?.as_str(), "seeding" | "open").then_some(())?;
                            o.finish()?;
                            wire::is_token(&token).then_some((door, token))
                        });
                        match parsed {
                            // The signer's token on the new relay, durable before it is used
                            // (DEV-LOGIN-001): `seed-tail` and the session there take it.
                            Some((door, token)) => {
                                let t = RelayToken { host: host.clone(), generation: 1, push: None, token };
                                match self.store_token(t) {
                                    Ok(()) => Some(AdminOk { door: Some(door), token: true, ..admin_ok() }),
                                    Err(_) => return deliver(self, Err(refusal(0, "device/write_failed"))),
                                }
                            }
                            None => None,
                        }
                    }
                    AdminRequest::Compact { .. } => wire::json_obj(&r.body).and_then(|mut o| {
                        let deleted = o.u53("deleted")?;
                        let floor = o.u53("floor")?;
                        let more = o.boolean("more")?;
                        o.finish()?;
                        Some(AdminOk { deleted: Some(deleted), floor: Some(floor), more: Some(more), ..admin_ok() })
                    }),
                    AdminRequest::RestoreTail { .. } => wire::json_obj(&r.body).and_then(|mut o| {
                        let head = wire::head_of(o.take("head")?)?;
                        o.finish()?;
                        Some(AdminOk { head: Some(head), ..admin_ok() })
                    }),
                    AdminRequest::Purge { .. } => wire::json_obj(&r.body).and_then(|mut o| {
                        let purge_floor = o.u53("purge_floor")?;
                        let done = o.u53("done")?;
                        o.finish()?;
                        Some(AdminOk { purge_floor: Some(purge_floor), done: Some(done), ..admin_ok() })
                    }),
                    _ => wire::json_obj(&r.body).and_then(Obj::finish).map(|()| admin_ok()),
                };
                match ok {
                    Some(ok) => deliver(self, Ok(ok)),
                    None => deliver(self, Err(refusal(0, BAD_ANSWER))),
                }
            }
            Ok(Outcome::Answer(_)) => deliver(self, Err(refusal(0, BAD_ANSWER))),
            Ok(Outcome::Refused(r) | Outcome::Paused(r)) | Err(Outcome::Refused(r) | Outcome::Paused(r)) => {
                deliver(self, Err(r))
            }
            Ok(o) | Err(o) if seeding => deliver(self, Err(other_relay(o))),
            Ok(o) | Err(o) => self.fail(conn, Some(req), o),
        }
    }

    /// `mint_read_token` (relay.md §12.11, device.md §15.4, DEV-BKP-006):
    /// `admin-nonce` with this device as signer, then the envelope signed
    /// by this device over `dev ‖ epoch`, with this device's stored token
    /// (one login on `token_stale`). The answer `{"token", "gen"}` gives the
    /// role-2 token; it is never this device's role-1 token. A failure is
    /// its code; the session is not touched (a backup is not the session's).
    fn mint_read_token(&mut self, epoch: u32) -> Result<Zeroizing<String>, String> {
        let (Some(base), Some(host)) = (self.board_path(), self.host()) else { return Err(UNREACHABLE.into()) };
        let Some(cfg) = self.cfg.as_ref() else { return Err(UNREACHABLE.into()) };
        let signer = cfg.dev;
        let aop = AdminOp::MintReadToken { dev: DevId(signer), epoch };
        let nonce = match self.post_to(&host, None, format!("{base}/admin/nonce"), signer.to_vec()) {
            Ok(Outcome::Answer(r)) if r.status == 200 => wire::json_obj(&r.body)
                .and_then(|mut o| {
                    let n: [u8; 32] = o.hex("nonce")?;
                    o.u53("expires")?;
                    o.finish()?;
                    Some(n)
                })
                .ok_or_else(|| BAD_ANSWER.to_string())?,
            Ok(o) | Err(o) => return Err(other_relay(o).code),
        };
        let Some(cfg) = self.cfg.as_ref() else { return Err(UNREACHABLE.into()) };
        let sig = taskdeck_seal::sign_admin(&Signer::Device(&cfg.keys), &aop, &taskdeck_seal::BoardId(cfg.board), &nonce)
            .map_err(|e| e.code().to_string())?;
        let body = wire::admin_envelope(&signer, &nonce, &sig, &aop.args(), &[]);
        match self.post_to(&host, None, format!("{base}/admin/{}", aop.name()), body) {
            Ok(Outcome::Answer(r)) if r.status == 200 => wire::json_obj(&r.body)
                .and_then(|mut o| {
                    let token = Zeroizing::new(o.string("token")?);
                    o.u53("gen")?;
                    o.finish()?;
                    wire::is_token(&token).then_some(token)
                })
                .ok_or_else(|| BAD_ANSWER.to_string()),
            Ok(o) | Err(o) => Err(other_relay(o).code),
        }
    }

    /// The create secret held for a move to `host` (device.md §17.8 `move_board`).
    fn create_secret_for(&self, host: &str) -> Option<Zeroizing<String>> {
        self.move_secret.as_ref().filter(|(h, _)| h == host).map(|(_, s)| s.clone())
    }

    /// A `POST` to `host`: with the create secret when one is given, else
    /// with the token stored for `host` (one login on `token_stale`).
    fn post_to(&mut self, host: &str, secret: Option<Zeroizing<String>>, path: String, body: Vec<u8>) -> Result<Outcome, Outcome> {
        let limit = wire::JSON_MAX;
        if let Some(s) = secret {
            let r = Req { method: Method::Post, host: host.to_string(), path, auth: Auth::Create(s), proof: None, body: Some(body), limit };
            return Ok(self.exchange(&r));
        }
        let h = host.to_string();
        let build = move |a: Auth| Req {
            method: Method::Post,
            host: h.clone(),
            path: path.clone(),
            auth: a,
            proof: None,
            body: Some(body.clone()),
            limit,
        };
        self.with_token(host, &build)
    }

    /// A blob request (§10.5).
    fn blob(&mut self, conn: u64, req: u64, op: BlobRequest) {
        let deliver = |w: &Worker, result: Result<BlobOk, RelayRefusal>| {
            w.send(conn, Event::BlobResult { req, result });
        };
        let Some(base) = self.board_path() else { return };
        macro_rules! answer {
            ($e:expr) => {
                match $e {
                    Ok(Outcome::Answer(r)) if r.status == 200 => r,
                    Ok(Outcome::Answer(_)) => return deliver(self, Err(refusal(0, BAD_ANSWER))),
                    Ok(Outcome::Refused(r) | Outcome::Paused(r)) | Err(Outcome::Refused(r) | Outcome::Paused(r)) => {
                        return deliver(self, Err(r))
                    }
                    Ok(o) | Err(o) => return self.fail(conn, Some(req), o),
                }
            };
        }
        match op {
            BlobRequest::Upload { purpose, seq, blob } => {
                let mut body = Vec::with_capacity(65);
                body.extend_from_slice(&blob.id);
                body.push(purpose);
                body.extend_from_slice(&seq.to_be_bytes());
                body.extend_from_slice(&(blob.bytes.len() as u64).to_be_bytes());
                body.extend_from_slice(&blob.sha256);
                let r = answer!(self.post_with_token(Method::Post, format!("{base}/blobs"), body, wire::JSON_MAX));
                let parts = wire::json_obj(&r.body).and_then(|mut o| {
                    let _id: [u8; 16] = o.hex("id")?;
                    let p = o.u53("parts")?;
                    o.finish()?;
                    Some(p)
                });
                let Some(parts) = parts else { return deliver(self, Err(refusal(0, BAD_ANSWER))) };
                let chunks: Vec<&[u8]> = blob.bytes.chunks(wire::PART_MAX).collect();
                if parts != chunks.len() as u64 {
                    return deliver(self, Err(refusal(0, BAD_ANSWER)));
                }
                for (i, c) in chunks.iter().enumerate() {
                    let path = format!("{base}/blobs/{}/{i}", hex(&blob.id));
                    let r = answer!(self.post_with_token(Method::Put, path, c.to_vec(), wire::JSON_MAX));
                    let ok = wire::json_obj(&r.body).and_then(|mut o| {
                        o.u53("received")?;
                        o.boolean("complete")?;
                        o.finish()
                    });
                    if ok.is_none() {
                        return deliver(self, Err(refusal(0, BAD_ANSWER)));
                    }
                }
                deliver(self, Ok(BlobOk::Uploaded));
            }
            BlobRequest::Fetch { id, parts } => {
                let r = answer!(self.get_with_token(format!("{base}/blobs/{}", hex(&id)), wire::JSON_MAX));
                let Some(meta) = parse_blob_meta(&r.body) else { return deliver(self, Err(refusal(0, BAD_ANSWER))) };
                if meta.parts != parts || !meta.complete {
                    return deliver(self, Err(refusal(0, BAD_ANSWER)));
                }
                let mut out = Vec::with_capacity(parts as usize);
                for i in 0..parts {
                    let r = answer!(self.get_with_token(format!("{base}/blobs/{}/{i}", hex(&id)), wire::PART_MAX));
                    out.push(r.body);
                }
                deliver(self, Ok(BlobOk::Parts(out)));
            }
            BlobRequest::Meta { id } => {
                let r = answer!(self.get_with_token(format!("{base}/blobs/{}", hex(&id)), wire::JSON_MAX));
                match parse_blob_meta(&r.body) {
                    Some(m) => deliver(self, Ok(BlobOk::Meta(m))),
                    None => deliver(self, Err(refusal(0, BAD_ANSWER))),
                }
            }
            BlobRequest::List => {
                let r = answer!(self.get_with_token(format!("{base}/blobs"), wire::JSON_MAX));
                let list = wire::json_obj(&r.body).and_then(|mut o| {
                    let v = o.take("blobs")?;
                    o.finish()?;
                    let arr = v.as_array()?;
                    arr.iter()
                        .map(|m| parse_blob_meta(serde_json::to_string(m).ok()?.as_bytes()))
                        .collect::<Option<Vec<_>>>()
                });
                match list {
                    Some(l) => deliver(self, Ok(BlobOk::List(l))),
                    None => deliver(self, Err(refusal(0, BAD_ANSWER))),
                }
            }
        }
    }

    // ------------------------------------------------------------ flows

    /// A request of a flow; `Auth::Stored` takes the stored token of the
    /// request's host, logging in once on `token_stale`.
    fn raw(&mut self, req: Req) -> Result<Resp, Fail> {
        let out = if matches!(req.auth, Auth::Stored) {
            let Req { method, host, path, proof, body, limit, .. } = req;
            let h = host.clone();
            let build = move |a: Auth| Req {
                method,
                host: h.clone(),
                path: path.clone(),
                auth: a,
                proof: proof.clone(),
                body: body.clone(),
                limit,
            };
            match self.with_token(&host, &build) {
                Ok(o) | Err(o) => o,
            }
        } else {
            // Through the budget like every relay request (§10.8).
            if self.link.admit(self.clock.wall_ms(), false).is_err() {
                return Err(Fail::Unreachable);
            }
            return self.client.perform(&req);
        };
        match out {
            Outcome::Answer(r) => Ok(r),
            Outcome::Refused(r) | Outcome::Paused(r) => {
                let body = serde_json::json!({ "error": r.code }).to_string().into_bytes();
                Ok(Resp { status: r.status, relay: true, json: true, body })
            }
            Outcome::Insecure => Err(Fail::Insecure),
            Outcome::Disconnect { .. } | Outcome::Bad => Err(Fail::Unreachable),
        }
    }
}

/// An outcome other than an answer, for a request to a relay that is not
/// the session's (a move's new relay): a refusal, never a disconnect.
fn other_relay(o: Outcome) -> RelayRefusal {
    match o {
        Outcome::Refused(r) | Outcome::Paused(r) => r,
        Outcome::Disconnect { .. } => refusal(0, UNREACHABLE),
        Outcome::Insecure => refusal(0, INSECURE),
        Outcome::Answer(_) | Outcome::Bad => refusal(0, BAD_ANSWER),
    }
}

/// A login answer's `wraps` (relay.md §10.3): `{"first_epoch", "wraps"}`,
/// `first_epoch` at least 1, 1 to 256 wraps of 192 hex characters each.
fn parse_wraps(v: serde_json::Value) -> Option<MissedWraps> {
    let mut o = Obj::new(v)?;
    let first = u32::try_from(o.u53("first_epoch")?).ok().filter(|e| *e >= 1)?;
    let list = match o.take("wraps")? {
        serde_json::Value::Array(a) => a,
        _ => return None,
    };
    o.finish()?;
    if list.is_empty() || list.len() > 256 {
        return None;
    }
    let mut wraps = Vec::with_capacity(list.len());
    for w in list {
        wraps.push(crate::strict_json::hex_exact::<96>(w.as_str()?)?);
    }
    Some((first, wraps))
}

/// `{"seq", "chain"}` (relay.md §12.6, §12.12); `{}` too when `empty_ok`.
fn parse_seq_chain(body: &[u8], empty_ok: bool) -> Option<AdminOk> {
    let mut o = wire::json_obj(body)?;
    if empty_ok && o.is_empty() {
        return Some(admin_ok());
    }
    let seq = o.u53("seq")?;
    let chain: [u8; 32] = o.hex("chain")?;
    o.finish()?;
    Some(AdminOk { seq: Some(seq), chain: Some(chain), ..admin_ok() })
}

fn admin_ok() -> AdminOk {
    AdminOk {
        seq: None,
        chain: None,
        token: false,
        deleted: None,
        floor: None,
        more: None,
        purge_floor: None,
        done: None,
        head: None,
        door: None,
        devices: None,
    }
}

/// The current devices of a board at most (relay.md §12.3).
const ROWS_MAX: usize = 16;

/// `device-list` (relay.md §10.10).
fn parse_devices(body: &[u8]) -> Option<AdminOk> {
    let mut o = wire::json_obj(body)?;
    let head = wire::head_of(o.take("head")?)?;
    let v = o.take("devices")?;
    o.finish()?;
    let rows = v.as_array().filter(|a| a.len() <= ROWS_MAX)?;
    let row = |v: &serde_json::Value| {
        let mut o = wire::json_obj(serde_json::to_string(v).ok()?.as_bytes())?;
        let r = RelayRow { dev: o.hex("dev")?, sign_pk: o.hex("sign_pk")? };
        o.finish()?;
        Some(r)
    };
    let devices = rows.iter().map(row).collect::<Option<Vec<_>>>()?;
    Some(AdminOk { head: Some(head), devices: Some(devices), ..admin_ok() })
}

/// `caps` (relay.md §10.9): `push`, the rest checked.
fn parse_caps(body: &[u8]) -> Option<bool> {
    let mut o = wire::json_obj(body)?;
    (o.u53("v")? == 1).then_some(())?;
    let push = o.boolean("push")?;
    for k in ["max_batch", "max_frame", "page_entries", "page_bytes", "part_bytes"] {
        o.u53(k)?;
    }
    o.finish()?;
    Some(push)
}

/// `blob-meta` (relay.md §10.7).
pub(crate) fn parse_blob_meta(body: &[u8]) -> Option<BlobMeta> {
    let mut o = wire::json_obj(body)?;
    let m = BlobMeta {
        id: o.hex("id")?,
        purpose: u8::try_from(o.u53("purpose")?).ok().filter(|p| (1..=4).contains(p))?,
        seq: o.u53("seq")?,
        author: o.hex("author")?,
        size: o.u53("size")?,
        parts: u32::try_from(o.u53("parts")?).ok()?,
        sha256: o.hex("sha256")?,
        complete: {
            o.u53("received")?;
            o.boolean("complete")?
        },
    };
    o.finish()?;
    // The sizes of relay.md §10.7, which no honest relay leaves: a rejoin and a
    // pairing take them from the relay alone and ask for `parts` parts.
    let fits = (BLOB_MIN..=BLOB_MAX).contains(&m.size) && u64::from(m.parts) == m.size.div_ceil(BLOB_PART);
    fits.then_some(m)
}

/// The bytes of a sealed blob (relay.md §20 `min_blob`, `max_blob`) and of a part.
const BLOB_MIN: u64 = 67;
const BLOB_MAX: u64 = 67_108_864;
const BLOB_PART: u64 = 1_048_576;

#[cfg(test)]
mod tests {
    use super::{parse_blob_meta, parse_devices, parse_wraps};
    use serde_json::json;

    /// The device rows of relay.md §10.10, read strictly and never more than a board can have.
    #[test]
    fn a_device_list_parses_strictly() {
        let row = |n: u8| json!({"dev": format!("{n:02x}").repeat(16), "sign_pk": format!("{n:02x}").repeat(32)});
        let list = |rows: Vec<serde_json::Value>| json!({"head": {"seq": 7, "chain": "ab".repeat(32)}, "devices": rows});
        let read = |v: serde_json::Value| parse_devices(v.to_string().as_bytes());
        let ok = read(list(vec![row(1), row(2)])).expect("a list");
        assert_eq!(ok.head.map(|h| h.seq), Some(7));
        assert_eq!(ok.devices.expect("rows").iter().map(|r| (r.dev[0], r.sign_pk[0])).collect::<Vec<_>>(), [(1, 1), (2, 2)]);
        assert!(read(list(Vec::new())).is_some());
        assert!(read(list((0..16).map(row).collect())).is_some());
        assert!(read(list((0..17).map(row).collect())).is_none(), "more than a board has");
        assert!(read(json!({"devices": []})).is_none(), "no head");
        assert!(read(list(vec![json!({"dev": "01".repeat(16)})])).is_none(), "no key");
        let mut more = row(1);
        more["name"] = json!("x");
        assert!(read(list(vec![more])).is_none(), "a field nobody knows");
        assert!(read(list(vec![json!({"dev": "zz", "sign_pk": "01".repeat(32)})])).is_none());
    }

    /// A blob's sizes are the relay's word alone when a device rejoins or pairs: one that names
    /// more parts than a blob can have is no answer, so nothing is reserved or asked for it.
    // spec: DEV-NET-009
    #[test]
    fn a_blob_the_relay_describes_has_the_sizes_a_blob_can_have() {
        let meta = |size: u64, parts: u64| {
            let m = json!({"id": "11".repeat(16), "purpose": 1, "seq": 64, "author": "22".repeat(16), "size": size,
                "parts": parts, "sha256": "33".repeat(32), "received": parts, "complete": true});
            parse_blob_meta(m.to_string().as_bytes()).map(|m| (m.size, m.parts))
        };
        let mib = 1_048_576;
        for (size, parts) in [(67, 1), (mib, 1), (mib + 1, 2), (64 * mib, 64)] {
            assert_eq!(meta(size, parts), Some((size, parts as u32)));
        }
        for (size, parts) in [(66, 1), (64 * mib + 1, 65), (mib, 2), (mib + 1, 1), (67, 0), (67, u64::from(u32::MAX))] {
            assert_eq!(meta(size, parts), None, "{size} bytes in {parts} parts");
        }
    }

    /// relay.md §10.3: a login's `wraps` parse strictly (device.md §10.3
    /// case 4): `first_epoch` at least 1, 1 to 256 wraps of 192 hex.
    #[test]
    fn login_wraps_parse_strictly() {
        let w = "ab".repeat(96);
        let (first, wraps) = parse_wraps(json!({"first_epoch": 2, "wraps": [w, w]})).expect("parses");
        assert_eq!((first, wraps.len(), wraps[0][0]), (2, 2, 0xab));
        assert!(parse_wraps(json!({"first_epoch": 0, "wraps": [w]})).is_none());
        assert!(parse_wraps(json!({"first_epoch": 2, "wraps": []})).is_none());
        assert!(parse_wraps(json!({"first_epoch": 2, "wraps": ["ab"]})).is_none());
        assert!(parse_wraps(json!({"first_epoch": 2, "wraps": [w], "x": 1})).is_none());
    }
}

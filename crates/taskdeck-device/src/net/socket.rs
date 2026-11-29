//! The thread `taskdeck-net` (device.md §4.2): the socket of `relay.md` §11.
//! The thread `taskdeck-https` decides at a `Connect` that a socket is due
//! (DEV-NET-008) and hands it [`Open`]; this thread builds the device's own
//! TCP and rustls connection (the run's TLS configuration, the one HTTPS uses,
//! DEV-NET-002), runs tungstenite's client handshake on it with exactly the
//! headers of §10.2 (DEV-NET-004; the token only in `Authorization`,
//! DEV-NET-005), says hello (DEV-NET-006), waits for the welcome, and then
//! carries reads and appends, pushes and notices until the socket ends
//! (§10.5, §10.6, §10.10). It does no file I/O. Every message it sends but a
//! protocol ping passes the request budget (§10.8).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use rustls::{ClientConfig, ClientConnection, StreamOwned};
use taskdeck_core::command::LogCommand;
use taskdeck_seal::{Entropy, OsEntropy};
use taskdeck_sync::{Event, Head, Welcome};
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::protocol::{CloseFrame, WebSocketConfig};
use tungstenite::{Bytes, HandshakeError, Message, WebSocket};
use zeroize::Zeroizing;

use super::link::{Link, next_midnight};
use super::wire::{self, Rd};
use super::{Back, Job, Outcome, Resp, USER_AGENT, classify, refusal};
use crate::runtime::Clock;

/// §10.10.
const CONNECT_MS: u64 = 10_000;
const WELCOME_MS: u64 = 20_000;
const PING_MS: u64 = 30_000;
const SILENCE_MS: u64 = 75_000;
/// The read timeout of the open socket (§4.2).
const POLL_MS: u64 = 200;
/// The largest message the relay sends: a page or a result with its header.
const MESSAGE_MAX: usize = 5 + wire::PAGE_MAX;
/// relay.md §11.3: the welcome without its fence part.
const WELCOME_LEN: usize = 93;

/// A socket to open for session `conn`.
pub(crate) struct Open {
    pub(crate) conn: u64,
    pub(crate) host: String,
    pub(crate) board: [u8; 16],
    pub(crate) token: Zeroizing<String>,
    pub(crate) session: [u8; 16],
}

/// A command for this thread.
pub(crate) enum Cmd {
    Open(Box<Open>),
    Read { conn: u64, req: u64, after: u64, limit: u16 },
    Append { conn: u64, req: u64, batch: Vec<u8>, n: usize },
    /// Close the socket of `conn` with 1000, delivering nothing (`Disconnect`,
    /// the background, a newer `Connect`).
    Close { conn: u64 },
    Stop,
}

/// What this thread needs.
pub(crate) struct Ctx {
    pub(crate) link: Arc<Link>,
    pub(crate) clock: Clock,
    pub(crate) tls: Option<Arc<ClientConfig>>,
    /// The https thread's queue: a close with 4003 or a refused upgrade with
    /// `token_stale` is a login there (§10.3, §10.6).
    pub(crate) jobs: Sender<Job>,
    /// Events held while an `Admin` request is out over HTTPS (fit.md t1-2).
    pub(crate) held: std::cell::RefCell<std::collections::VecDeque<Back>>,
}

impl Ctx {
    /// Hands `b` to the sync thread behind the held events, or holds it
    /// while an `Admin` answer is due.
    fn back(&self, b: Back) {
        let mut held = self.held.borrow_mut();
        if self.link.admin_busy() {
            held.push_back(b);
            return;
        }
        while let Some(h) = held.pop_front() {
            self.link.send(h);
        }
        self.link.send(b);
    }

    /// Sends what was held once no `Admin` answer is due.
    fn flush(&self) {
        if self.link.admin_busy() {
            return;
        }
        let mut held = self.held.borrow_mut();
        while let Some(h) = held.pop_front() {
            self.link.send(h);
        }
    }
}

/// The device's own connection under the socket.
pub(crate) enum Stream {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(s) => s,
            Stream::Tls(s) => &s.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf),
            Stream::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(buf),
            Stream::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

/// What a socket request was, by the transport's own request id.
enum Sent {
    Read(u64),
    Append(u64, usize),
}

struct Live {
    conn: u64,
    ws: WebSocket<Stream>,
    last_rx: Instant,
    last_ping: Instant,
    sent: BTreeMap<u32, Sent>,
    next: u32,
}

/// How a socket ended.
enum End {
    /// No event: 4001 (`displaced` came first), 4002 (§10.6).
    Silent,
    /// 4003: a login on the https thread, then `Disconnected { unreachable: false }`.
    Relogin,
    Disconnected { unreachable: bool, paused_until_ms: Option<i64> },
}

/// The thread's body: commands until `Stop` or the channel closes.
pub(crate) fn run(rx: Receiver<Cmd>, ctx: Ctx) {
    let mut live: Option<Live> = None;
    loop {
        ctx.flush();
        let cmd = if live.is_some() {
            match rx.try_recv() {
                Ok(c) => Some(c),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => break,
            }
        } else if !ctx.held.borrow().is_empty() {
            // Held events and no socket: look again shortly.
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(c) => Some(c),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => break,
            }
        };
        if let Some(c) = cmd {
            match c {
                Cmd::Stop => break,
                Cmd::Open(o) => {
                    if let Some(l) = live.take() {
                        close(l);
                    }
                    live = open(&ctx, &o);
                }
                Cmd::Close { conn } => {
                    if live.as_ref().is_some_and(|l| l.conn == conn) {
                        if let Some(l) = live.take() {
                            close(l);
                        }
                        ctx.link.set_socket_open(false);
                    }
                }
                Cmd::Read { conn, req, after, limit } => {
                    if let Some(l) = live.as_mut().filter(|l| l.conn == conn) {
                        let r = take_id(l);
                        let mut m = Vec::with_capacity(15);
                        m.push(0x03);
                        m.extend_from_slice(&r.to_be_bytes());
                        m.extend_from_slice(&after.to_be_bytes());
                        m.extend_from_slice(&limit.to_be_bytes());
                        l.sent.insert(r, Sent::Read(req));
                        if let Err(e) = send(&ctx, l, m) {
                            finish(&ctx, live.take(), e);
                        }
                    }
                }
                Cmd::Append { conn, req, batch, n } => {
                    if let Some(l) = live.as_mut().filter(|l| l.conn == conn) {
                        let r = take_id(l);
                        let mut m = Vec::with_capacity(5 + batch.len());
                        m.push(0x02);
                        m.extend_from_slice(&r.to_be_bytes());
                        m.extend_from_slice(&batch);
                        l.sent.insert(r, Sent::Append(req, n));
                        if let Err(e) = send(&ctx, l, m) {
                            finish(&ctx, live.take(), e);
                        }
                    }
                }
            }
            continue;
        }
        let Some(l) = live.as_mut() else { continue };
        if let Some(e) = step(&ctx, l) {
            finish(&ctx, live.take(), e);
        }
    }
    if let Some(l) = live.take() {
        close(l);
        ctx.link.set_socket_open(false);
    }
}

fn take_id(l: &mut Live) -> u32 {
    let r = l.next;
    l.next = l.next.checked_add(1).unwrap_or(1);
    r
}

fn deliver(ctx: &Ctx, conn: u64, event: Event<LogCommand>) {
    ctx.back(Back::Event { conn, event: Box::new(event) });
}

/// One message through the budget (§10.8).
fn send(ctx: &Ctx, l: &mut Live, m: Vec<u8>) -> Result<(), End> {
    if let Err(until) = ctx.link.admit(ctx.clock.wall_ms(), false) {
        return Err(End::Disconnected { unreachable: false, paused_until_ms: Some(until) });
    }
    l.ws.send(Message::Binary(Bytes::from(m))).map_err(|_| End::Disconnected { unreachable: true, paused_until_ms: None })
}

/// Closes with 1000, best effort, delivering nothing.
fn close(mut l: Live) {
    let _ = l.ws.get_mut().tcp().set_write_timeout(Some(Duration::from_millis(1_000)));
    let _ = l.ws.close(Some(CloseFrame { code: CloseCode::Normal, reason: "".into() }));
    let _ = l.ws.flush();
    let _ = l.ws.get_mut().tcp().shutdown(std::net::Shutdown::Both);
}

/// The end of the live socket, delivered as §10.6 states.
fn finish(ctx: &Ctx, live: Option<Live>, e: End) {
    let Some(l) = live else { return };
    let conn = l.conn;
    close(l);
    ctx.link.set_socket_open(false);
    let mono = ctx.clock.mono_ms();
    match e {
        End::Silent => ctx.link.end(conn, mono),
        End::Relogin => {
            let _ = ctx.jobs.send(Job::Relogin { conn, reopen: false });
        }
        End::Disconnected { unreachable, paused_until_ms } => {
            ctx.link.end(conn, mono);
            deliver(ctx, conn, Event::Disconnected { unreachable, paused_until_ms });
        }
    }
}

/// §10.6: a close by the relay.
fn closed(code: Option<u16>) -> End {
    match code {
        Some(4001 | 4002) => End::Silent,
        Some(4003) => End::Relogin,
        Some(4004 | 1009) => End::Disconnected { unreachable: false, paused_until_ms: None },
        _ => End::Disconnected { unreachable: true, paused_until_ms: None },
    }
}

fn would_block(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(io) if matches!(io.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut))
}

/// One read of the open socket (at most 200 ms), its timers, and what came.
fn step(ctx: &Ctx, l: &mut Live) -> Option<End> {
    match l.ws.read() {
        Ok(m) => {
            l.last_rx = Instant::now();
            match m {
                Message::Binary(b) => {
                    if let Some(e) = message(ctx, l, &b) {
                        return Some(e);
                    }
                }
                Message::Close(f) => return Some(closed(f.map(|f| u16::from(f.code)))),
                Message::Ping(_) | Message::Pong(_) | Message::Text(_) | Message::Frame(_) => {}
            }
        }
        Err(e) if would_block(&e) => {}
        Err(tungstenite::Error::Capacity(_)) => {
            return Some(End::Disconnected { unreachable: false, paused_until_ms: None });
        }
        Err(_) => return Some(End::Disconnected { unreachable: true, paused_until_ms: None }),
    }
    // DEV-NET-016, DEV-NET-015: a protocol ping every 30,000 ms (not counted,
    // §10.8); 75,000 ms of silence is unreachable.
    if l.last_rx.elapsed() >= Duration::from_millis(SILENCE_MS) {
        return Some(End::Disconnected { unreachable: true, paused_until_ms: None });
    }
    if l.last_ping.elapsed() >= Duration::from_millis(PING_MS) {
        l.last_ping = Instant::now();
        if l.ws.send(Message::Ping(Bytes::new())).is_err() {
            return Some(End::Disconnected { unreachable: true, paused_until_ms: None });
        }
    }
    let _ = ctx;
    None
}

/// A relay message on the open socket (relay.md §11.3, §11.4; device.md
/// §10.5): each parsed strictly; one that fails ends the socket.
fn message(ctx: &Ctx, l: &mut Live, b: &[u8]) -> Option<End> {
    let bad = Some(End::Disconnected { unreachable: false, paused_until_ms: None });
    let conn = l.conn;
    let Some((&t, rest)) = b.split_first() else { return bad };
    match t {
        0x82 | 0x83 => {
            let mut r = Rd(rest);
            let Some(id) = r.u32() else { return bad };
            let body = r.0;
            match (t, l.sent.remove(&id)) {
                (0x82, Some(Sent::Append(req, n))) => match wire::parse_results(body, n) {
                    Some(results) => deliver(ctx, conn, Event::AppendResults { req, results }),
                    None => deliver(ctx, conn, Event::RelayRefused { req: Some(req), refusal: refusal(0, super::BAD_ANSWER) }),
                },
                (0x83, Some(Sent::Read(req))) => match wire::parse_page(body) {
                    Some(page) => deliver(ctx, conn, Event::Page { req: Some(req), page }),
                    None => deliver(ctx, conn, Event::RelayRefused { req: Some(req), refusal: refusal(0, super::BAD_ANSWER) }),
                },
                _ => return bad,
            }
        }
        0x84 => match wire::parse_page(rest) {
            Some(page) => deliver(ctx, conn, Event::Page { req: None, page }),
            None => return bad,
        },
        0x85 | 0x86 => {
            let Ok(session) = <[u8; 16]>::try_from(rest) else { return bad };
            let e = if t == 0x85 { Event::Second { session } } else { Event::Displaced { session } };
            deliver(ctx, conn, e);
        }
        0x87 => {
            let mut r = Rd(rest);
            let (Some(tid), Some(0x42), true) = (r.arr::<16>(), r.u8(), r.0.is_empty()) else { return bad };
            ctx.back(Back::Slot { tid });
        }
        0x88 => {
            let mut r = Rd(rest);
            let (Some(id), Some(status)) = (r.u32(), r.u16()) else { return bad };
            let Some(n) = r.u8() else { return bad };
            let Some(code) = r.take(usize::from(n)).and_then(|c| std::str::from_utf8(c).ok()) else { return bad };
            if !r.done() || !wire::is_code(code) {
                return bad;
            }
            let sent = l.sent.remove(&id);
            // A `token_stale` or `revoked` error is followed by the close
            // 4003 (relay.md §11.4), which logs in: the request stays
            // unanswered, as on any end of a session (ENG-SEND-007).
            if code == super::TOKEN_STALE {
                return None;
            }
            let req = match sent {
                Some(Sent::Read(q) | Sent::Append(q, _)) => q,
                // `req = 0`: `bad_message`, followed by the close 4004.
                None => return None,
            };
            let mut rf = refusal(status, code);
            if status == 429 || status == 507 {
                rf.until = Some(next_midnight(ctx.clock.wall_ms()));
            }
            deliver(ctx, conn, Event::RelayRefused { req: Some(req), refusal: rf });
        }
        0x89 => {
            let mut r = Rd(rest);
            let (Some(state), Some(has_fence)) = (r.u8(), r.u8()) else { return bad };
            if !matches!((state, has_fence), (1, 0) | (2, 1)) || (has_fence == 1 && fence_part(&mut r).is_none()) || !r.done() {
                return bad;
            }
            if state == 2 {
                deliver(ctx, conn, Event::RelayRefused { req: None, refusal: refusal(403, "relay/fenced") });
            }
        }
        _ => return bad,
    }
    None
}

/// `vb8(host) ‖ door[5] ‖ u32 home_gen` (relay.md §11.3).
fn fence_part(r: &mut Rd<'_>) -> Option<(String, [u8; 5], u32)> {
    let n = r.u8()?;
    let host = std::str::from_utf8(r.take(usize::from(n))?).ok()?.to_string();
    if host.is_empty() {
        return None;
    }
    let door = r.arr::<5>()?;
    let home_gen = r.u32()?;
    Some((host, door, home_gen))
}

/// The welcome (relay.md §11.3) as a `Welcome` (device.md §10.5).
pub(crate) fn parse_welcome(b: &[u8]) -> Option<Welcome> {
    const MAX_INT: u64 = (1 << 53) - 1;
    let lim = |n: u64| (n <= MAX_INT).then_some(n);
    if b.len() < WELCOME_LEN {
        return None;
    }
    let mut r = Rd(b);
    if r.u8()? != 0x81 {
        return None;
    }
    let head = Head { seq: lim(r.u64()?)?, chain: r.arr()? };
    let last_ctr = lim(r.u64()?)?;
    let last_seq = lim(r.u64()?)?;
    let relay_now = r.i64()?;
    let floor = lim(r.u64()?)?;
    let purge_floor = lim(r.u64()?)?;
    let state = r.u8()?;
    let caps = r.u8()?;
    let appends_left = r.u32()?;
    let _door = r.arr::<5>()?;
    let has_fence = r.u8()?;
    if caps != 1 || appends_left > 3_000 || !matches!((state, has_fence), (1, 0) | (2, 1)) {
        return None;
    }
    let fence = if has_fence == 1 { Some(fence_part(&mut r)?) } else { None };
    if !r.done() {
        return None;
    }
    Some(Welcome {
        head,
        last_ctr: Some(last_ctr),
        last_seq: Some(last_seq),
        relay_now,
        floor,
        purge_floor,
        fenced: state == 2,
        fence,
        appends_left: Some(appends_left),
        push: true,
    })
}

/// The `Connect` ended before a welcome (§10.6): a refused upgrade or a bad
/// welcome as `RelayRefused { req: None }` and `Disconnected { unreachable:
/// false }` (DEV-NET-020); no answer as unreachable.
fn refused(ctx: &Ctx, conn: u64, o: Outcome) {
    ctx.link.set_socket_open(false);
    ctx.link.end(conn, ctx.clock.mono_ms());
    match o {
        Outcome::Disconnect { unreachable, paused_until_ms } => {
            deliver(ctx, conn, Event::Disconnected { unreachable, paused_until_ms });
        }
        other => {
            let r = match other {
                Outcome::Refused(r) | Outcome::Paused(r) => r,
                Outcome::Insecure => refusal(0, super::INSECURE),
                _ => refusal(0, super::BAD_ANSWER),
            };
            deliver(ctx, conn, Event::RelayRefused { req: None, refusal: r });
            deliver(ctx, conn, Event::Disconnected { unreachable: false, paused_until_ms: None });
        }
    }
}

fn unreachable() -> Outcome {
    Outcome::Disconnect { unreachable: true, paused_until_ms: None }
}

/// The URL of the socket: `wss://<host>/v1/b/<board>/socket`, or with
/// `test-trust` `ws://` for a loopback host (§11.1 item 1).
fn socket_url(host: &str, board: &[u8; 16]) -> Option<(String, bool)> {
    let origin = super::http::origin_for(host).ok()?;
    let path = format!("/v1/b/{}/socket", crate::strict_json::hex(board));
    if let Some(rest) = origin.strip_prefix("https://") {
        return Some((format!("wss://{rest}{path}"), true));
    }
    origin.strip_prefix("http://").map(|rest| (format!("ws://{rest}{path}"), false))
}

/// TCP within 10,000 ms to the first address that answers.
fn tcp(host: &str, tls: bool) -> Option<TcpStream> {
    let has_port = host.rsplit_once(':').is_some_and(|(h, p)| !h.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let target = if has_port { host.to_string() } else { format!("{host}:{}", if tls { 443 } else { 80 }) };
    let addrs = target.to_socket_addrs().ok()?;
    for a in addrs {
        if let Ok(s) = TcpStream::connect_timeout(&a, Duration::from_millis(CONNECT_MS)) {
            return Some(s);
        }
    }
    None
}

/// Opens the socket of `o` and waits for its welcome; `None` when it did
/// not open (its events delivered).
fn open(ctx: &Ctx, o: &Open) -> Option<Live> {
    let conn = o.conn;
    let Some((url, secure)) = socket_url(&o.host, &o.board) else {
        refused(ctx, conn, Outcome::Insecure);
        return None;
    };
    // The upgrade is a request to the relay (§10.8).
    if let Err(until) = ctx.link.admit(ctx.clock.wall_ms(), false) {
        refused(ctx, conn, Outcome::Disconnect { unreachable: false, paused_until_ms: Some(until) });
        return None;
    }
    let Some(sock) = tcp(&o.host, secure) else {
        refused(ctx, conn, unreachable());
        return None;
    };
    let limit = Some(Duration::from_millis(CONNECT_MS));
    if sock.set_read_timeout(limit).is_err() || sock.set_write_timeout(limit).is_err() {
        refused(ctx, conn, unreachable());
        return None;
    }
    let _ = sock.set_nodelay(true);
    let stream = if secure {
        let (Some(config), Some(name)) = (ctx.tls.clone(), super::tls::server_name(&o.host)) else {
            refused(ctx, conn, unreachable());
            return None;
        };
        let Ok(mut c) = ClientConnection::new(config, name) else {
            refused(ctx, conn, unreachable());
            return None;
        };
        let mut sock = sock;
        while c.is_handshaking() {
            if c.complete_io(&mut sock).is_err() {
                refused(ctx, conn, unreachable());
                return None;
            }
        }
        Stream::Tls(Box::new(StreamOwned::new(c, sock)))
    } else {
        Stream::Plain(sock)
    };
    let limit = Some(Duration::from_millis(WELCOME_MS));
    if stream.tcp().set_read_timeout(limit).is_err() || stream.tcp().set_write_timeout(limit).is_err() {
        refused(ctx, conn, unreachable());
        return None;
    }
    // Exactly the headers of §10.2: Host and the WebSocket headers from the
    // URL, the agent, the token (DEV-NET-004, DEV-NET-005); the key drawn
    // through OsEntropy (DEV-GEN-003).
    let Ok(mut request) = url.as_str().into_client_request() else {
        refused(ctx, conn, Outcome::Insecure);
        return None;
    };
    let mut key = [0u8; 16];
    if OsEntropy.fill(&mut key).is_err() {
        refused(ctx, conn, unreachable());
        return None;
    }
    let auth = Zeroizing::new(format!("Bearer {}", o.token.as_str()));
    let (Ok(mut auth), Ok(key)) = (
        HeaderValue::from_str(auth.as_str()),
        HeaderValue::from_str(&base64::Engine::encode(&base64::engine::general_purpose::STANDARD, key)),
    ) else {
        refused(ctx, conn, Outcome::Bad);
        return None;
    };
    auth.set_sensitive(true);
    let h = request.headers_mut();
    h.insert("User-Agent", HeaderValue::from_static(USER_AGENT));
    h.insert("Authorization", auth);
    h.insert("Sec-WebSocket-Key", key);
    let config = WebSocketConfig::default().max_message_size(Some(MESSAGE_MAX)).max_frame_size(Some(MESSAGE_MAX));
    let mut ws = match tungstenite::client::client_with_config(request, stream, Some(config)) {
        Ok((ws, _)) => ws,
        Err(HandshakeError::Failure(tungstenite::Error::Http(resp))) => {
            let status = resp.status().as_u16();
            let relay = resp.headers().contains_key("x-td-relay");
            let json = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| v.split(';').next().is_some_and(|t| t.trim().eq_ignore_ascii_case("application/json")));
            let body = resp.body().clone().unwrap_or_default();
            let out = classify(Resp { status, relay, json, body }, ctx.clock.wall_ms());
            // A token the relay calls stale is a login and one more upgrade (§10.3).
            if let Outcome::Refused(r) = &out
                && r.code == super::TOKEN_STALE
            {
                ctx.link.set_socket_open(false);
                let _ = ctx.jobs.send(Job::Relogin { conn, reopen: true });
                return None;
            }
            let out = match out {
                Outcome::Answer(_) => Outcome::Bad,
                o => o,
            };
            refused(ctx, conn, out);
            return None;
        }
        Err(_) => {
            refused(ctx, conn, unreachable());
            return None;
        }
    };
    // hello: `0x01 ‖ session ‖ u32 0` (DEV-NET-006); nothing else before the welcome.
    let mut hello = Vec::with_capacity(21);
    hello.push(0x01);
    hello.extend_from_slice(&o.session);
    hello.extend_from_slice(&0u32.to_be_bytes());
    if let Err(until) = ctx.link.admit(ctx.clock.wall_ms(), false) {
        let _ = ws.close(None);
        refused(ctx, conn, Outcome::Disconnect { unreachable: false, paused_until_ms: Some(until) });
        return None;
    }
    if ws.send(Message::Binary(Bytes::from(hello))).is_err() {
        refused(ctx, conn, unreachable());
        return None;
    }
    let deadline = Instant::now() + Duration::from_millis(WELCOME_MS);
    let welcome = loop {
        if Instant::now() >= deadline {
            refused(ctx, conn, unreachable());
            return None;
        }
        match ws.read() {
            Ok(Message::Binary(b)) => match parse_welcome(&b) {
                Some(w) => break w,
                None => {
                    let _ = ws.close(None);
                    refused(ctx, conn, Outcome::Bad);
                    return None;
                }
            },
            Ok(Message::Close(f)) => {
                let code = f.map(|f| u16::from(f.code));
                ctx.link.set_socket_open(false);
                match closed(code) {
                    End::Silent => ctx.link.end(conn, ctx.clock.mono_ms()),
                    End::Relogin => {
                        let _ = ctx.jobs.send(Job::Relogin { conn, reopen: false });
                    }
                    End::Disconnected { unreachable, paused_until_ms } => {
                        refused(ctx, conn, Outcome::Disconnect { unreachable, paused_until_ms })
                    }
                }
                return None;
            }
            Ok(_) => {}
            Err(e) if would_block(&e) => {}
            Err(_) => {
                refused(ctx, conn, unreachable());
                return None;
            }
        }
    };
    let poll = Some(Duration::from_millis(POLL_MS));
    if ws.get_ref().tcp().set_read_timeout(poll).is_err() {
        refused(ctx, conn, unreachable());
        return None;
    }
    let now = Instant::now();
    ctx.link.set_socket_open(true);
    ctx.link.backoff().welcome(conn, ctx.clock.mono_ms());
    deliver(ctx, conn, Event::Connected { push: true });
    deliver(ctx, conn, Event::Welcome(welcome));
    Some(Live { conn, ws, last_rx: now, last_ping: now, sent: BTreeMap::new(), next: 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn welcome_bytes(state: u8, fence: Option<(&str, [u8; 5], u32)>) -> Vec<u8> {
        let mut b = vec![0x81];
        b.extend_from_slice(&7u64.to_be_bytes());
        b.extend_from_slice(&[9; 32]);
        b.extend_from_slice(&3u64.to_be_bytes());
        b.extend_from_slice(&5u64.to_be_bytes());
        b.extend_from_slice(&1_700_000_000_000i64.to_be_bytes());
        b.extend_from_slice(&1u64.to_be_bytes());
        b.extend_from_slice(&0u64.to_be_bytes());
        b.push(state);
        b.push(1);
        b.extend_from_slice(&2_999u32.to_be_bytes());
        b.extend_from_slice(&[1, 2, 3, 4, 5]);
        match fence {
            None => b.push(0),
            Some((h, d, g)) => {
                b.push(1);
                b.push(h.len() as u8);
                b.extend_from_slice(h.as_bytes());
                b.extend_from_slice(&d);
                b.extend_from_slice(&g.to_be_bytes());
            }
        }
        b
    }

    /// relay.md §11.3: the welcome's layout, strictly (DEV-NET-009).
    #[test]
    fn welcome_layout() {
        let b = welcome_bytes(1, None);
        assert_eq!(b.len(), WELCOME_LEN);
        let w = parse_welcome(&b).expect("a welcome");
        assert_eq!((w.head.seq, w.last_ctr, w.last_seq, w.appends_left), (7, Some(3), Some(5), Some(2_999)));
        assert!(w.push && !w.fenced && w.fence.is_none());
        let f = parse_welcome(&welcome_bytes(2, Some(("new.example", [6; 5], 2)))).expect("a fenced welcome");
        assert_eq!(f.fence, Some(("new.example".to_string(), [6; 5], 2)));
        // Fenced without a fence part, a trailing byte, a bad type: refused.
        let mut x = welcome_bytes(1, None);
        x[WELCOME_LEN - 1] = 1;
        assert!(parse_welcome(&x).is_none());
        let mut x = welcome_bytes(1, None);
        x.push(0);
        assert!(parse_welcome(&x).is_none());
        let mut x = welcome_bytes(1, None);
        x[0] = 0x82;
        assert!(parse_welcome(&x).is_none());
        assert!(parse_welcome(&welcome_bytes(2, None)).is_none());
    }

    /// §10.6: the close codes.
    #[test]
    fn close_codes() {
        assert!(matches!(closed(Some(4001)), End::Silent));
        assert!(matches!(closed(Some(4002)), End::Silent));
        assert!(matches!(closed(Some(4003)), End::Relogin));
        assert!(matches!(closed(Some(4004)), End::Disconnected { unreachable: false, .. }));
        assert!(matches!(closed(Some(1009)), End::Disconnected { unreachable: false, .. }));
        assert!(matches!(closed(Some(1006)), End::Disconnected { unreachable: true, .. }));
        assert!(matches!(closed(None), End::Disconnected { unreachable: true, .. }));
    }

    /// §10.1, DEV-NET-005: the socket URL holds no token; `wss` but for the
    /// loopback hosts of `test-trust`.
    #[test]
    fn socket_urls() {
        let (u, tls) = socket_url("relay.example", &[0xab; 16]).unwrap();
        assert_eq!(u, format!("wss://relay.example/v1/b/{}/socket", "ab".repeat(16)));
        assert!(tls);
        let (u, tls) = socket_url("127.0.0.1:8787", &[0; 16]).unwrap();
        #[cfg(feature = "test-trust")]
        assert!(u.starts_with("ws://127.0.0.1:8787/") && !tls);
        #[cfg(not(feature = "test-trust"))]
        assert!(u.starts_with("wss://127.0.0.1:8787/") && tls);
    }
}

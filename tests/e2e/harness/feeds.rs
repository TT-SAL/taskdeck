//! A small HTTP server on loopback for the fetchers' scenarios (device.md
//! §13; milestone M3): it answers each path with the reply a test set, keeps
//! every request it saw (path, query and headers), and counts connections,
//! so a test can show what the device sent and that a refused fetch never
//! connected. One request per connection, `Connection: close`.

use super::ports::Port;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// What a path answers.
#[derive(Clone, Debug)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// No `Content-Length`: the body ends when the connection closes.
    pub no_length: bool,
    /// A `Content-Length` other than the body's.
    pub claimed_length: Option<u64>,
    /// With an `ETag`: a request whose `If-None-Match` is it answers `304`.
    pub etag: Option<String>,
}

impl Reply {
    pub fn ok(body: impl Into<Vec<u8>>) -> Reply {
        Reply { status: 200, headers: Vec::new(), body: body.into(), no_length: false, claimed_length: None, etag: None }
    }

    pub fn status(status: u16) -> Reply {
        Reply { status, ..Reply::ok(Vec::new()) }
    }

    pub fn redirect(status: u16, location: &str) -> Reply {
        Reply { headers: vec![("Location".into(), location.into())], ..Reply::status(status) }
    }
}

/// One request the server saw.
#[derive(Clone, Debug)]
pub struct Seen {
    pub path: String,
    pub query: String,
    /// Lowercased names.
    pub headers: Vec<(String, String)>,
}

impl Seen {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

type Routes = Arc<Mutex<BTreeMap<String, Reply>>>;

pub struct FeedServer {
    port: u16,
    /// Held while this exists (`ports.rs`).
    _held: Port,
    routes: Routes,
    seen: Arc<Mutex<Vec<Seen>>>,
    conns: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

fn answer(mut s: TcpStream, routes: &Routes, seen: &Mutex<Vec<Seen>>) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let mut r = BufReader::new(match s.try_clone() {
        Ok(c) => c,
        Err(_) => return,
    });
    let mut line = String::new();
    if r.read_line(&mut line).is_err() {
        return;
    }
    let target = line.split_whitespace().nth(1).unwrap_or("/").to_string();
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).is_err() || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.clone(), String::new()),
    };
    let request = Seen { path: path.clone(), query, headers };
    let reply = routes.lock().unwrap().get(&path).cloned().unwrap_or_else(|| Reply::status(404));
    let not_modified = reply.etag.as_deref().is_some_and(|e| request.header("if-none-match") == Some(e));
    seen.lock().unwrap().push(request);
    let (status, body) = if not_modified { (304, Vec::new()) } else { (reply.status, reply.body.clone()) };
    let mut head = format!("HTTP/1.1 {status} X\r\nConnection: close\r\n");
    for (k, v) in &reply.headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    if let Some(e) = &reply.etag {
        head.push_str(&format!("ETag: {e}\r\n"));
    }
    if !reply.no_length && status != 304 {
        head.push_str(&format!("Content-Length: {}\r\n", reply.claimed_length.unwrap_or(body.len() as u64)));
    }
    head.push_str("\r\n");
    let _ = s.write_all(head.as_bytes());
    if status != 304 {
        let _ = s.write_all(&body);
    }
    let _ = s.flush();
    let _ = s.shutdown(std::net::Shutdown::Write);
    // Drain what the client still sends, so that the close is clean.
    let mut sink = [0u8; 1024];
    let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
    while matches!(s.read(&mut sink), Ok(n) if n > 0) {}
}

impl FeedServer {
    pub fn start() -> FeedServer {
        // Never a port another server of the test process holds, such as a
        // stopped relay's (`ports.rs`).
        let (l, held) = loop {
            let l = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
            if let Some(held) = Port::claim(l.local_addr().unwrap().port()) {
                break (l, held);
            }
        };
        let port = held.number();
        l.set_nonblocking(true).unwrap();
        let routes: Routes = Arc::new(Mutex::new(BTreeMap::new()));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let conns = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let join = {
            let (routes, seen, conns, stop) = (routes.clone(), seen.clone(), conns.clone(), stop.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    match l.accept() {
                        Ok((s, _)) => {
                            conns.fetch_add(1, Ordering::Relaxed);
                            let _ = s.set_nonblocking(false);
                            let (routes, seen) = (routes.clone(), seen.clone());
                            std::thread::spawn(move || answer(s, &routes, &seen));
                        }
                        Err(_) => std::thread::sleep(Duration::from_millis(5)),
                    }
                }
            })
        };
        FeedServer { port, _held: held, routes, seen, conns, stop, join: Some(join) }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// `https://127.0.0.1:<port><path>`: with `test-trust` the device reaches
    /// a loopback name over `http` (fit.md x1-1).
    pub fn url(&self, path: &str) -> String {
        format!("https://127.0.0.1:{}{path}", self.port)
    }

    pub fn route(&self, path: &str, reply: Reply) {
        self.routes.lock().unwrap().insert(path.to_string(), reply);
    }

    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    pub fn seen_at(&self, path: &str) -> Vec<Seen> {
        self.seen().into_iter().filter(|s| s.path == path).collect()
    }

    pub fn connections(&self) -> usize {
        self.conns.load(Ordering::Relaxed)
    }
}

impl Drop for FeedServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

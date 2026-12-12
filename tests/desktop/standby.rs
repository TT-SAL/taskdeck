//! The standby relay (`relay/standby.js`) on loopback for the desktop's
//! headless flows. The device harness's `tests/e2e/harness/standby.rs` finds
//! `standby.js` from `taskdeck-device`'s manifest folder (`../../relay`), which
//! is not where it is from the root package, so this is the same launcher
//! with the root's path; Node is found by that harness's `node.rs` (`#[path]`).
//! Its stderr goes to a log printed when the owning test fails.

#[path = "../e2e/harness/node.rs"]
mod node;
#[path = "../e2e/harness/ports.rs"]
mod ports;

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const LAUNCHER: &str = r#"
import { pathToFileURL } from 'node:url';
const { startStandby } = await import(pathToFileURL(process.env.TD_STANDBY_JS).href);
const e = process.env;
const s = await startStandby({ tokenKey: e.TD_TOKEN_KEY, createSecret: e.TD_CREATE_SECRET, origin: e.TD_RELAY_ORIGIN, dataDir: e.TD_DATA_DIR, listen: e.TD_LISTEN });
process.stdout.write(`${s.url}\n`);
process.stdin.on('end', () => s.close().then(() => process.exit(0)));
process.stdin.resume();
"#;

/// Reads a board's row from its database (one file per board, `standby.js`):
/// `fenced <host> <door hex>` once a Fence closed it, else `state <n>`.
const BOARD_READER: &str = r#"
import { DatabaseSync } from 'node:sqlite';
const db = new DatabaseSync(process.env.TD_DB);
const r = db.prepare('SELECT state, fence_host, hex(fence_door) AS door FROM board WHERE one = 1').get();
process.stdout.write(r.state === 2 ? `fenced ${r.fence_host} ${String(r.door).toLowerCase()}` : `state ${r.state}`);
db.close();
"#;

pub struct Standby {
    child: Option<Child>,
    url: String,
    create_secret: String,
    token_key: String,
    log: PathBuf,
    /// Held while this exists, stopped or not, so that no other relay of the
    /// test process starts on it (`ports.rs`).
    _port: ports::Port,
    _root: tempfile::TempDir,
}

/// `n` bytes of lowercase hex, different in every run (a test relay's keys).
fn random_hex(n: usize) -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::with_capacity(n * 2);
    while out.len() < n * 2 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        h.write_usize(out.len());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out.truncate(n * 2);
    out
}

/// Starts `standby.js` on `host` with these keys over `data_dir`; the child
/// once it printed its URL, else what it printed.
fn launch(host: &str, token_key: &str, create_secret: &str, data_dir: &Path, log: &Path) -> Result<Child, String> {
    let node = node::find_node();
    let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("relay/standby.js");
    let stderr = std::fs::OpenOptions::new().create(true).append(true).open(log).expect("the log");
    let mut child = Command::new(&node)
        .args(["--input-type=module", "-e", LAUNCHER])
        .env("TD_STANDBY_JS", &js)
        .env("TD_TOKEN_KEY", token_key)
        .env("TD_CREATE_SECRET", create_secret)
        .env("TD_RELAY_ORIGIN", format!("https://{host}"))
        .env("TD_DATA_DIR", data_dir)
        .env("TD_LISTEN", host)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .expect("node starts");
    let stdout = child.stdout.take().expect("piped");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout.take(4096)).read_line(&mut line);
        let _ = tx.send(line);
    });
    match rx.recv_timeout(Duration::from_secs(20)) {
        Ok(line) if line.trim_end() == format!("http://{host}") => Ok(child),
        other => {
            let _ = child.kill();
            let _ = child.wait();
            Err(format!("{other:?}"))
        }
    }
}

/// Ends the child: its stdin closed (the launcher closes the relay), then
/// killed if it has not exited within 10 s.
fn end(mut child: Child) {
    drop(child.stdin.take());
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end && !matches!(child.try_wait(), Ok(Some(_))) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
}

impl Standby {
    pub fn start() -> Standby {
        let root = tempfile::tempdir().expect("a temporary folder");
        let data_dir = root.path().join("relay-data");
        std::fs::create_dir(&data_dir).expect("the relay's folder");
        let log = root.path().join("standby.stderr.log");
        let (token_key, create_secret) = (random_hex(32), random_hex(32));
        let mut last = String::new();
        for _ in 0..5 {
            // The origin names the port, so the port is reserved first; it
            // is held until this is dropped (`ports.rs`).
            let port = ports::reserve();
            let host = format!("127.0.0.1:{}", port.number());
            match launch(&host, &token_key, &create_secret, &data_dir, &log) {
                Ok(child) => {
                    return Standby { child: Some(child), url: format!("http://{host}"), create_secret, token_key, log, _port: port, _root: root };
                }
                Err(e) => last = e,
            }
        }
        panic!("the standby did not start: {last}\n{}", std::fs::read_to_string(&log).unwrap_or_default());
    }

    /// Stops the relay (a network that is down): requests to its address
    /// are refused until [`Standby::start_again`], as no other relay of the
    /// test process is given its port meanwhile.
    pub fn stop(&mut self) {
        if let Some(child) = self.child.take() {
            end(child);
        }
    }

    /// Starts the relay again on the same address, with the same keys and
    /// the same data (its boards and doors are as before the stop).
    pub fn start_again(&mut self) {
        assert!(self.child.is_none(), "the standby is stopped first");
        let host = self.url.trim_start_matches("http://").to_string();
        let data_dir = self._root.path().join("relay-data");
        let mut last = String::new();
        for _ in 0..20 {
            match launch(&host, &self.token_key, &self.create_secret, &data_dir, &self.log) {
                Ok(child) => {
                    self.child = Some(child);
                    return;
                }
                // The port may still be closing.
                Err(e) => last = e,
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        panic!("the standby did not start again: {last}\n{}", std::fs::read_to_string(&self.log).unwrap_or_default());
    }

    /// `http://127.0.0.1:<port>`, the relay host a create takes.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The create secret (64 hex characters). Never printed.
    pub fn create_secret(&self) -> &str {
        &self.create_secret
    }

    /// The Fence the board `board` holds on this relay, read from its
    /// database: the new relay's host and door (hex) it names, or `None`
    /// while the board is open.
    pub fn fence_of(&self, board: &[u8; 16]) -> Option<(String, String)> {
        let hex: String = board.iter().map(|b| format!("{b:02x}")).collect();
        let db = self._root.path().join("relay-data").join(format!("{hex}.sqlite"));
        assert!(db.is_file(), "the board's database on this relay: {}", db.display());
        let out = Command::new(node::find_node())
            .args(["--input-type=module", "-e", BOARD_READER])
            .env("TD_DB", &db)
            .output()
            .expect("node starts");
        assert!(out.status.success(), "the board's row: {}", String::from_utf8_lossy(&out.stderr));
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let mut words = text.split_whitespace();
        match (words.next(), words.next(), words.next()) {
            (Some("fenced"), Some(host), Some(door)) => Some((host.to_string(), door.to_string())),
            (Some("state"), Some(_), None) => None,
            _ => panic!("the board's row: {text}"),
        }
    }
}

impl Drop for Standby {
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            end(child);
        }
        if std::thread::panicking() {
            eprintln!("--- standby stderr ---\n{}", std::fs::read_to_string(&self.log).unwrap_or_default());
        }
    }
}

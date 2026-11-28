//! The standby relay (`relay/standby.js`) on loopback for the desktop's
//! headless flows. The device harness's `tests/e2e/harness/standby.rs` finds
//! `standby.js` from `taskdeck-device`'s manifest folder (`../../relay`), which
//! is not where it is from the root package, so this is the same launcher
//! with the root's path; Node is found by that harness's `node.rs` (`#[path]`).
//! Its stderr goes to a log printed when the owning test fails.

#[path = "../e2e/harness/node.rs"]
mod node;

use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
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

pub struct Standby {
    child: Option<Child>,
    url: String,
    create_secret: String,
    log: PathBuf,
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

impl Standby {
    pub fn start() -> Standby {
        let node = node::find_node();
        let root = tempfile::tempdir().expect("a temporary folder");
        let data_dir = root.path().join("relay-data");
        std::fs::create_dir(&data_dir).expect("the relay's folder");
        let log = root.path().join("standby.stderr.log");
        let (token_key, create_secret) = (random_hex(32), random_hex(32));
        let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("relay/standby.js");
        let mut last = String::new();
        for _ in 0..5 {
            // The origin names the port, so the port is reserved first.
            let port = TcpListener::bind("127.0.0.1:0").expect("a port").local_addr().expect("its address").port();
            let host = format!("127.0.0.1:{port}");
            let stderr = std::fs::OpenOptions::new().create(true).append(true).open(&log).expect("the log");
            let mut child = Command::new(&node)
                .args(["--input-type=module", "-e", LAUNCHER])
                .env("TD_STANDBY_JS", &js)
                .env("TD_TOKEN_KEY", &token_key)
                .env("TD_CREATE_SECRET", &create_secret)
                .env("TD_RELAY_ORIGIN", format!("https://{host}"))
                .env("TD_DATA_DIR", &data_dir)
                .env("TD_LISTEN", &host)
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
                Ok(line) if line.trim_end() == format!("http://{host}") => {
                    return Standby { child: Some(child), url: line.trim_end().to_string(), create_secret, log, _root: root };
                }
                other => {
                    let _ = child.kill();
                    let _ = child.wait();
                    last = format!("{other:?}");
                }
            }
        }
        panic!("the standby did not start: {last}\n{}", std::fs::read_to_string(&log).unwrap_or_default());
    }

    /// `http://127.0.0.1:<port>`, the relay host a create takes.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The create secret (64 hex characters). Never printed.
    pub fn create_secret(&self) -> &str {
        &self.create_secret
    }
}

impl Drop for Standby {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            let end = Instant::now() + Duration::from_secs(10);
            while Instant::now() < end && !matches!(child.try_wait(), Ok(Some(_))) {
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        if std::thread::panicking() {
            eprintln!("--- standby stderr ---\n{}", std::fs::read_to_string(&self.log).unwrap_or_default());
        }
    }
}

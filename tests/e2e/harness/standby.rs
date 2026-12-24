//! The standby relay (`relay/standby.js`, relay.md §15.2) on loopback, started
//! for one test and stopped when the `Standby` is dropped.
//!
//! A token key and a create secret are made up for the run from the
//! operating system's randomness. The standby serves plain HTTP on
//! `127.0.0.1` (the loopback URLs of device.md §11.1 item 1). Its stderr goes
//! to a log file that is printed when the test that owns it fails.

use super::ports::{self, Port};
use super::{find_node, random_hex};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Printed by the child once `startStandby` has returned, on one line: its URL.
/// The child stays up until its standard input is closed.
const LAUNCHER: &str = r#"
import { pathToFileURL } from 'node:url';
import { readFileSync } from 'node:fs';
const { startStandby } = await import(pathToFileURL(process.env.TD_STANDBY_JS).href);
const e = process.env;
// The relay's clock: the host's, moved by the offset (ms) in TD_CLOCK_FILE.
const now = () => { let off = 0; try { off = Number(readFileSync(e.TD_CLOCK_FILE, 'utf8')) || 0; } catch {} return Date.now() + off; };
const s = await startStandby({ tokenKey: e.TD_TOKEN_KEY, createSecret: e.TD_CREATE_SECRET, origin: e.TD_RELAY_ORIGIN, dataDir: e.TD_DATA_DIR, listen: e.TD_LISTEN, now });
process.stdout.write(`${s.url}\n`);
process.stdin.on('end', () => s.close().then(() => process.exit(0)));
process.stdin.resume();
"#;

const START_TIMEOUT: Duration = Duration::from_secs(20);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);
/// Reads the tables of a board file of the standby (`node:sqlite`, read
/// only), printing each row as JSON with byte strings in lowercase hex.
const QUERY: &str = r#"
import { DatabaseSync } from 'node:sqlite';
const db = new DatabaseSync(process.env.TD_DB, { readOnly: true });
const hex = (v) => v instanceof Uint8Array ? Buffer.from(v).toString('hex') : typeof v === 'bigint' ? Number(v) : v;
const rows = db.prepare(process.env.TD_SQL).all().map((r) => Object.fromEntries(Object.entries(r).map(([k, v]) => [k, hex(v)])));
process.stdout.write(JSON.stringify(rows));
"#;

/// Runs one statement on a board file.
const CHANGE: &str = r#"
import { DatabaseSync } from 'node:sqlite';
new DatabaseSync(process.env.TD_DB).exec(process.env.TD_SQL);
"#;

/// Reserving a port and starting on it can lose the race to another process.
const START_ATTEMPTS: usize = 5;

pub struct Standby {
    child: Option<Child>,
    host: String,
    url: String,
    token_key: String,
    create_secret: String,
    data_dir: PathBuf,
    log: PathBuf,
    clock_file: PathBuf,
    clock_offset: i64,
    standby_js: PathBuf,
    /// Held while this exists, stopped or not, so that no other server of
    /// the test process starts on it (`ports.rs`).
    _port: Port,
    _root: tempfile::TempDir,
}

impl std::fmt::Debug for Standby {
    /// Neither the token key nor the create secret is ever printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Standby").field("host", &self.host).finish_non_exhaustive()
    }
}

impl Standby {
    /// Starts a standby with a data folder, a token key and a create secret of
    /// its own, and returns once it answers on its port.
    pub fn start() -> Standby {
        let node = find_node();
        let root = tempfile::tempdir().expect("a temporary folder");
        let data_dir = root.path().join("relay-data");
        std::fs::create_dir(&data_dir).unwrap();
        let log = root.path().join("standby.stderr.log");
        let clock_file = root.path().join("clock-offset");
        std::fs::write(&clock_file, "0").unwrap();
        let token_key = random_hex(32);
        let create_secret = random_hex(32);
        let standby_js = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../relay/standby.js");
        let standby_js = standby_js.canonicalize().unwrap_or_else(|e| panic!("{}: {e}", standby_js.display()));
        let mut last = String::new();
        for _ in 0..START_ATTEMPTS {
            // The relay origin is what devices sign in their login (relay.md
            // §5.4: `https://` and the host of the address), so it names the
            // port the standby listens on, which port 0 cannot tell the
            // standby before it starts: the port is reserved first (fit.md h-1),
            // and held until this is dropped (`ports.rs`).
            let port = ports::reserve();
            let host = format!("127.0.0.1:{}", port.number());
            let mut child = launch(&node, &standby_js, &token_key, &create_secret, &data_dir, &clock_file, &log, &host);
            match read_url(&mut child) {
                Ok(url) => {
                    assert_eq!(url, format!("http://{host}"), "the standby listens elsewhere than asked");
                    return Standby {
                        child: Some(child),
                        url,
                        host,
                        token_key,
                        create_secret,
                        data_dir,
                        log,
                        clock_file,
                        clock_offset: 0,
                        standby_js,
                        _port: port,
                        _root: root,
                    };
                }
                Err(why) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    last = why;
                }
            }
        }
        panic!("the standby did not start in {START_ATTEMPTS} attempts: {last}\n--- standby stderr ---\n{}", std::fs::read_to_string(&log).unwrap_or_default());
    }

    /// `http://127.0.0.1:<port>`: where the standby listens, the relay target of a device.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// `127.0.0.1:<port>`: the host of a relay address (relay.md §5.4).
    pub fn host(&self) -> &str {
        &self.host
    }

    /// `https://127.0.0.1:<port>`: the relay origin the standby was configured with.
    pub fn origin(&self) -> String {
        format!("https://{}", self.host)
    }

    /// The token key, 64 lowercase hex characters. Never print it.
    pub fn token_key(&self) -> &str {
        &self.token_key
    }

    /// The create secret, 64 lowercase hex characters: what `create` takes.
    /// Never print it.
    pub fn create_secret(&self) -> &str {
        &self.create_secret
    }

    /// The folder of the relay's board files (`<board hex>.sqlite`).
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// The relay's clock (ms since the epoch): the host's, plus what
    /// [`Standby::advance_clock`] added.
    pub fn now_ms(&self) -> i64 {
        let real = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        real + self.clock_offset
    }

    /// Moves the relay's clock forward by `ms` (its `at` columns, its days
    /// of budgets, its age checks). The next request sees it.
    pub fn advance_clock(&mut self, ms: i64) {
        self.clock_offset += ms;
        let tmp = self.clock_file.with_extension("tmp");
        std::fs::write(&tmp, self.clock_offset.to_string()).unwrap();
        std::fs::rename(&tmp, &self.clock_file).unwrap();
    }

    /// Runs `sql` read only on the file of the one board the standby holds
    /// (or of `board`, 32 hex, when given) and returns its rows; byte
    /// strings come back as lowercase hex.
    pub fn query(&self, board: Option<&str>, sql: &str) -> Vec<serde_json::Value> {
        let file = match board {
            Some(b) => self.data_dir.join(format!("{b}.sqlite")),
            None => {
                let mut files: Vec<PathBuf> = std::fs::read_dir(&self.data_dir)
                    .unwrap()
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x == "sqlite"))
                    .collect();
                assert_eq!(files.len(), 1, "the standby holds one board: {files:?}");
                files.pop().unwrap()
            }
        };
        let out = Command::new(find_node())
            .args(["--input-type=module", "--no-warnings", "-e", QUERY])
            .env("TD_DB", &file)
            .env("TD_SQL", sql)
            .output()
            .expect("node");
        assert!(out.status.success(), "query {sql}: {}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice(&out.stdout).expect("the rows as JSON")
    }

    /// Runs `sql` on the file of board `board` (32 hex) while the standby is
    /// stopped: what a request the devices never send would have left there.
    pub fn change(&self, board: &str, sql: &str) {
        assert!(self.child.is_none(), "the standby is running");
        let out = Command::new(find_node())
            .args(["--input-type=module", "--no-warnings", "-e", CHANGE])
            .env("TD_DB", self.data_dir.join(format!("{board}.sqlite")))
            .env("TD_SQL", sql)
            .output()
            .expect("node");
        assert!(out.status.success(), "change {sql}: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// The file the standby's stderr is written to.
    pub fn log_path(&self) -> &Path {
        &self.log
    }

    /// Stops the standby (its standard input closes; it closes its server and
    /// exits) and waits for it, killing it after a timeout.
    pub fn stop(&mut self) {
        let Some(mut child) = self.child.take() else { return };
        drop(child.stdin.take());
        let end = Instant::now() + STOP_TIMEOUT;
        while Instant::now() < end {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Standby {
    /// Starts the standby again after [`Standby::stop`], on the same port
    /// with the same keys and data (an outage ends). The port may be taken
    /// for a moment after the stop: the start is tried for a few seconds.
    pub fn restart(&mut self) {
        assert!(self.child.is_none(), "the standby is running");
        let node = find_node();
        let end = Instant::now() + START_TIMEOUT;
        let mut last = String::new();
        while Instant::now() < end {
            let mut child = launch(&node, &self.standby_js, &self.token_key, &self.create_secret, &self.data_dir, &self.clock_file, &self.log, &self.host);
            match read_url(&mut child) {
                Ok(url) => {
                    assert_eq!(url, self.url, "the standby listens elsewhere than before");
                    self.child = Some(child);
                    return;
                }
                Err(why) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    last = why;
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
        }
        panic!("the standby did not start again on {}: {last}", self.host);
    }
}

impl Drop for Standby {
    fn drop(&mut self) {
        self.stop();
        if std::thread::panicking() {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            eprintln!("--- standby ({}) stderr ---\n{log}--- end of standby stderr ---", self.host);
        }
    }
}

/// Starts the launcher for `host`.
#[allow(clippy::too_many_arguments)]
fn launch(node: &Path, standby_js: &Path, token_key: &str, create_secret: &str, data_dir: &Path, clock_file: &Path, log: &Path, host: &str) -> Child {
    let stderr = std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap();
    Command::new(node)
        .args(["--input-type=module", "-e", LAUNCHER])
        .env("TD_STANDBY_JS", standby_js)
        .env("TD_TOKEN_KEY", token_key)
        .env("TD_CREATE_SECRET", create_secret)
        .env("TD_RELAY_ORIGIN", format!("https://{host}"))
        .env("TD_DATA_DIR", data_dir)
        .env("TD_LISTEN", host)
        .env("TD_CLOCK_FILE", clock_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .unwrap_or_else(|e| panic!("start {}: {e}", node.display()))
}

/// Reads the one line the launcher prints, under a timeout, or says why not.
fn read_url(child: &mut Child) -> Result<String, String> {
    let stdout = child.stdout.take().expect("piped stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let n = BufReader::new(stdout.take(4096)).read_line(&mut line);
        let _ = tx.send(n.map(|_| line));
    });
    match rx.recv_timeout(START_TIMEOUT) {
        Ok(Ok(line)) if line.ends_with('\n') => Ok(line.trim_end().to_string()),
        Ok(Ok(_)) => Err(format!("the standby exited before it listened ({:?})", child.try_wait())),
        Ok(Err(e)) => Err(format!("reading the standby's URL: {e}")),
        Err(_) => Err("the standby did not report its URL in time".into()),
    }
}

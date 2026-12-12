//! The Worker relay (`relay/worker.js`, relay.md §11, §15.1) under the pinned
//! `wrangler dev` (`bash scripts/dev-setup.sh relay` installs it), on
//! loopback, started for one test and stopped when the `Worker` is dropped.
//! It is the relay that pushes: devices hold a socket to it.
//!
//! As `relay/test/run.sh` does: wrangler runs on a copy of the sources in a
//! temporary directory (what it writes never lands in the repository), with a
//! configuration of the harness's own whose vars give `RELAY_ORIGIN` the
//! origin the devices sign their logins with (`https://127.0.0.1:<port>`,
//! device.md §10.3, §11.1 item 1), a token key and a made-up create secret;
//! no account, no deploy, no metrics. Its log is printed when the test that
//! owns it fails. A missing wrangler fails the test: it is never skipped.

use super::ports::{self, Port};
use super::random_hex;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const START_TIMEOUT: Duration = Duration::from_secs(90);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);
const START_ATTEMPTS: usize = 3;

pub struct Worker {
    child: Option<Child>,
    host: String,
    url: String,
    create_secret: String,
    log: PathBuf,
    /// Held while this exists, so that no other server of the test process
    /// starts on it (`ports.rs`).
    _port: Port,
    _root: tempfile::TempDir,
}

impl std::fmt::Debug for Worker {
    /// Neither the token key nor the create secret is ever printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Worker").field("host", &self.host).finish_non_exhaustive()
    }
}

/// The pinned wrangler: `TASKDECK_WRANGLER`, else the export that
/// `scripts/dev-setup.sh relay` wrote to `<tools>/env.sh`.
pub fn find_wrangler() -> PathBuf {
    if let Some(w) = std::env::var_os("TASKDECK_WRANGLER").map(PathBuf::from).filter(|p| p.is_file()) {
        return w;
    }
    let tools = std::env::var_os("TASKDECK_TOOLS_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".taskdeck-tools")));
    let from_env_sh = tools.and_then(|t| std::fs::read_to_string(t.join("env.sh")).ok()).and_then(|text| {
        text.lines().find_map(|l| {
            let v = l.trim().strip_prefix("export TASKDECK_WRANGLER=")?;
            Some(PathBuf::from(v.trim_matches('"')))
        })
    });
    match from_env_sh.filter(|p| p.is_file()) {
        Some(w) => w,
        None => panic!("wrangler is not installed: run `bash scripts/dev-setup.sh relay` (the Worker test is never skipped)"),
    }
}

fn wrangler_toml(token_key: &str, create_secret: &str, origin: &str) -> String {
    format!(
        r#"# The end-to-end suite's Worker: relay/worker.js as shipped, under wrangler dev only.
name = "taskdeck-relay-e2e"
main = "worker.js"
compatibility_date = "2026-11-01"
compatibility_flags = ["nodejs_compat"]
workers_dev = false
preview_urls = false

[observability]
enabled = false

[vars]
TOKEN_KEY = "{token_key}"
CREATE_SECRET = "{create_secret}"
RELAY_ORIGIN = "{origin}"

[[durable_objects.bindings]]
name = "BOARD"
class_name = "Board"

[[migrations]]
tag = "v1"
new_sqlite_classes = ["Board"]
"#
    )
}

impl Worker {
    /// Starts the Worker and returns once it answers on its port.
    pub fn start() -> Worker {
        let wrangler = find_wrangler();
        let root = tempfile::tempdir().expect("a temporary folder");
        let work = root.path().join("relay");
        std::fs::create_dir_all(&work).unwrap();
        let relay = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../relay");
        for f in ["relay-core.js", "worker.js"] {
            std::fs::copy(relay.join(f), work.join(f)).unwrap_or_else(|e| panic!("copy relay/{f}: {e}"));
        }
        let log = root.path().join("wrangler.log");
        let token_key = random_hex(32);
        let create_secret = random_hex(32);
        let mut last = String::new();
        for _ in 0..START_ATTEMPTS {
            let port = ports::reserve();
            let host = format!("127.0.0.1:{}", port.number());
            std::fs::write(work.join("wrangler.toml"), wrangler_toml(&token_key, &create_secret, &format!("https://{host}"))).unwrap();
            let out = std::fs::OpenOptions::new().create(true).append(true).open(&log).unwrap();
            let err = out.try_clone().unwrap();
            let mut child = Command::new(&wrangler)
                .args(["dev", "--config", "wrangler.toml", "--ip", "127.0.0.1", "--port", &port.number().to_string()])
                .args(["--inspector-port", "0", "--show-interactive-dev-session=false"])
                .arg("--persist-to")
                .arg(root.path().join("state"))
                .current_dir(&work)
                .env("WRANGLER_SEND_METRICS", "false")
                .env("CLOUDFLARE_CF_FETCH_ENABLED", "false")
                .env("CI", "true")
                .env("HOME", root.path().join("home"))
                .env("XDG_CONFIG_HOME", root.path().join("config"))
                .stdin(Stdio::null())
                .stdout(out)
                .stderr(err)
                .spawn()
                .unwrap_or_else(|e| panic!("start {}: {e}", wrangler.display()));
            let end = Instant::now() + START_TIMEOUT;
            let mut up = false;
            while Instant::now() < end {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    break;
                }
                if TcpStream::connect(&host).is_ok() {
                    // Any answer of the Worker's own code carries X-TD-Relay.
                    let r = super::http_get(&format!("http://{host}"), "/v1/b/00000000000000000000000000000000/hello", &[]);
                    if r.header("x-td-relay").is_some() {
                        up = true;
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            if up {
                return Worker { child: Some(child), url: format!("http://{host}"), host, create_secret, log, _port: port, _root: root };
            }
            stop_child(&mut child);
            last = std::fs::read_to_string(&log).unwrap_or_default();
        }
        panic!("wrangler dev did not start in {START_ATTEMPTS} attempts\n--- wrangler log ---\n{}", tail(&last, 60));
    }

    /// `http://127.0.0.1:<port>`: the relay target of a device.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// `127.0.0.1:<port>`: the host of a relay address.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The create secret: what `create` takes. Never print it.
    pub fn create_secret(&self) -> &str {
        &self.create_secret
    }
}

fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// SIGTERM (wrangler stops its runtime), then a kill after a timeout.
fn stop_child(child: &mut Child) {
    let _ = Command::new("kill").arg("-TERM").arg(child.id().to_string()).status();
    let end = Instant::now() + STOP_TIMEOUT;
    while Instant::now() < end {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            stop_child(&mut c);
        }
        if std::thread::panicking() {
            // The polls of an empty pairing slot are left out.
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let kept: Vec<&str> = log.lines().filter(|l| !(l.contains("/pair/") && l.contains(" 404 "))).collect();
            eprintln!("--- wrangler ({}) log, empty-slot polls left out ---\n{}\n--- end of wrangler log ---", self.host, tail(&kept.join("\n"), 150));
        }
    }
}

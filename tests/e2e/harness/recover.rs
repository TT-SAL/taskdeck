//! `taskdeck-recover` (device.md §15.8) for the restore drill: the binary of
//! the recovery crate, built on first use beside `taskdeck-devicectl` (the
//! same target directory) with `test-trust`, so that its online steps reach
//! the standby over loopback http (device.md §11.1 item 1), run with the
//! recovery sheet on its standard input, never on its command line.

use super::DEVICECTL;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// The path of `taskdeck-recover`, built once per test process.
pub fn recover_bin() -> PathBuf {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let dir = PathBuf::from(DEVICECTL).parent().expect("the binaries' directory").to_path_buf();
        let status = Command::new(env!("CARGO"))
            .args(["build", "--locked", "-p", "taskdeck-recover", "--features", "test-trust", "--bin", "taskdeck-recover"])
            .stdout(Stdio::null())
            .status()
            .expect("cargo runs");
        assert!(status.success(), "taskdeck-recover builds");
        let bin = dir.join(format!("taskdeck-recover{}", std::env::consts::EXE_SUFFIX));
        assert!(bin.exists(), "taskdeck-recover beside taskdeck-devicectl: {}", bin.display());
        bin
    })
    .clone()
}

/// What one run printed.
#[derive(Debug)]
pub struct Recovered {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs `taskdeck-recover <args>` with `sheet` (the recovery sheet's text)
/// and a newline on its standard input.
pub fn recover(args: &[&str], sheet: &str) -> Recovered {
    let mut child = Command::new(recover_bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("taskdeck-recover starts");
    {
        let mut stdin = child.stdin.take().expect("its stdin");
        let _ = stdin.write_all(sheet.as_bytes());
        let _ = stdin.write_all(b"\n");
    }
    let out = child.wait_with_output().expect("taskdeck-recover ends");
    Recovered {
        ok: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// Runs `taskdeck-devicectl import-check <folder>`: its one JSON line.
pub fn import_check(folder: &std::path::Path) -> serde_json::Value {
    let out = Command::new(DEVICECTL).arg("import-check").arg(folder).output().expect("import-check runs");
    let text = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(text.trim()).unwrap_or_else(|_| panic!("import-check printed {text:?}; stderr {}", String::from_utf8_lossy(&out.stderr)))
}

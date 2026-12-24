//! `taskdeck-recover`: the offline recovery tool (device.md §15.8; seal.md
//! §18, §21). Commands:
//!
//! ```text
//! taskdeck-recover check-sheet --address <relay address>
//! taskdeck-recover verify      --address <relay address> <file>...
//! taskdeck-recover restore     --address <relay address> --out <new or empty folder>
//!                              --start <nightly file> [<segment file>...]
//! taskdeck-recover top-up      --address <relay address> --out <new or empty folder>
//!                              --start <nightly file> [<segment file>...]
//! taskdeck-recover fence       --address <old relay address> --new-address <new relay address>
//!                              --start <nightly file> [<segment file>...]
//! taskdeck-recover reinstate   --address <relay address> --device <dev id hex>
//!                              --start <nightly file> [<segment file>...]
//! ```
//!
//! `top-up`, `fence` and `reinstate` are the online steps of §15.8: they
//! reach the relay the sheet's address names, with its door.
//!
//! The relay address is the one printed on the recovery sheet: the board id
//! and the relay are taken from it, never from a file (SEAL-BKP-004). The
//! sheet's 56 characters are read from the terminal or standard input after
//! a prompt on standard error, never from the command line; nothing printed
//! or written holds them.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use taskdeck_device::recovery_online::RecoveryLink;
use taskdeck_recover::{
    Prepared, ToolError, address, describe, hex, online, prepare, read_file, replay_to_folder,
    restore_to_folder, sheet, verify,
    weigh::{Witness, weigh},
};

const USAGE: &str = "usage:
  taskdeck-recover check-sheet --address <relay address>
  taskdeck-recover verify      --address <relay address> <file>...
  taskdeck-recover restore     --address <relay address> --out <new or empty folder> --start <nightly file> [<segment file>...]
  taskdeck-recover top-up      --address <relay address> --out <new or empty folder> --start <nightly file> [<segment file>...] [--accept-read-epoch <n>]
  taskdeck-recover fence       --address <old relay address> --new-address <new relay address> --start <nightly file> [<segment file>...] [--accept-read-epoch <n>]
  taskdeck-recover reinstate   --address <relay address> --device <dev id hex> --start <nightly file> [<segment file>...] [--accept-read-epoch <n>]
The recovery sheet's 56 characters are read from standard input.
--accept-read-epoch <n>: only after top-up, fence or reinstate refused with the relay's read epoch n,
and only if devices were revoked or reinstated, or the board was purged, since the backup was taken.";

struct Args {
    command: String,
    address: Option<String>,
    out: Option<PathBuf>,
    start: Option<PathBuf>,
    new_address: Option<String>,
    device: Option<String>,
    accept_read_epoch: Option<u32>,
    files: Vec<PathBuf>,
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let command = it.next().ok_or("no command")?;
    let mut a = Args {
        command,
        address: None,
        out: None,
        start: None,
        new_address: None,
        device: None,
        accept_read_epoch: None,
        files: Vec::new(),
    };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--address" => a.address = Some(it.next().ok_or("--address needs a value")?),
            "--out" => a.out = Some(PathBuf::from(it.next().ok_or("--out needs a value")?)),
            "--start" => a.start = Some(PathBuf::from(it.next().ok_or("--start needs a value")?)),
            "--new-address" => a.new_address = Some(it.next().ok_or("--new-address needs a value")?),
            "--device" => a.device = Some(it.next().ok_or("--device needs a value")?),
            "--accept-read-epoch" => {
                let v = it.next().ok_or("--accept-read-epoch needs a value")?;
                a.accept_read_epoch = Some(
                    v.parse::<u32>()
                        .ok()
                        .filter(|n| *n >= 1)
                        .ok_or("--accept-read-epoch needs a number from 1 to 4294967295")?,
                );
            }
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => a.files.push(PathBuf::from(x)),
        }
    }
    if a.accept_read_epoch.is_some() && !matches!(a.command.as_str(), "top-up" | "fence" | "reinstate") {
        return Err("--accept-read-epoch is for top-up, fence and reinstate only".into());
    }
    Ok(a)
}

fn keys() -> Result<taskdeck_seal::RecoveryKeys, ToolError> {
    eprintln!("Type the 56 characters of the recovery sheet (spaces allowed), then Enter:");
    let typed = sheet::read_seed(&mut std::io::stdin().lock())?;
    sheet::keys_from_sheet(&typed)
}

fn run(a: Args) -> Result<(), ToolError> {
    let addr_text = a
        .address
        .as_deref()
        .ok_or_else(|| ToolError::new("recovery/usage", "--address is required"))?;
    let addr = address::parse(addr_text)
        .map_err(|c| ToolError::new(c, "the relay address does not parse"))?;
    match a.command.as_str() {
        "check-sheet" => {
            eprintln!("Type the 56 characters of the recovery sheet (spaces allowed), then Enter:");
            let typed = sheet::read_seed(&mut std::io::stdin().lock())?;
            let c = sheet::check(&typed, &addr)?;
            println!("The sheet reads back: its check characters match.");
            println!("Compare with the printed sheet:");
            println!("  recovery key fingerprint: {}", c.recovery_fp);
            println!("  relay: {}", c.host);
            println!("  board id: {}", c.board_id);
            Ok(())
        }
        "verify" => {
            if a.files.is_empty() {
                return Err(ToolError::new("recovery/usage", "no file"));
            }
            let k = keys()?;
            let mut failed = 0;
            let mut witnesses = Vec::new();
            for f in &a.files {
                let r = read_file(f).and_then(|b| verify(&b, &addr.board, &k));
                match r {
                    Ok(v) => {
                        println!(
                            "{}: verified: {}",
                            f.display(),
                            describe(&taskdeck_backup::restore::summary(&v))
                        );
                        witnesses.push(Witness::new(f.display().to_string(), &v));
                    }
                    Err(e) => {
                        failed += 1;
                        println!("{}: refused: {}", f.display(), e.code);
                    }
                }
            }
            let advice = weigh(&witnesses);
            for line in &advice.lines {
                println!("{line}");
            }
            if advice.differ {
                return Err(ToolError::new(
                    "recovery/histories_differ",
                    "the files contradict each other about the board's devices",
                ));
            }
            if failed > 0 {
                return Err(ToolError::new(
                    "recovery/refused",
                    format!("{failed} file(s) refused"),
                ));
            }
            Ok(())
        }
        "restore" => {
            let out = a
                .out
                .ok_or_else(|| ToolError::new("recovery/usage", "--out is required"))?;
            let start = a
                .start
                .ok_or_else(|| ToolError::new("recovery/usage", "--start is required"))?;
            taskdeck_recover::check_output(&out)?;
            let start_bytes = read_file(&start)?;
            let segs = a
                .files
                .iter()
                .map(|f| read_file(f))
                .collect::<Result<Vec<_>, _>>()?;
            let k = keys()?;
            let r = restore_to_folder(&out, &start_bytes, &segs, &addr.board, &k)?;
            println!("start: {}", describe(&r.start));
            for s in &r.segments {
                println!("segment: {}", describe(s));
            }
            for s in &r.unused {
                println!("not needed (nothing after the start): {}", describe(s));
            }
            println!(
                "restored to seq {} with state hash {}",
                r.restored.head.seq,
                hex(&r.restored.state_hash)
            );
            println!(
                "{} items and {} archive rows written to {}",
                r.restored.board.items.len(),
                r.restored.board.archive.len(),
                out.display()
            );
            println!(
                "Open this folder in TaskDeck on a desktop and choose \"Create board from this folder\"."
            );
            Ok(())
        }
        "top-up" => {
            let out = a
                .out
                .clone()
                .ok_or_else(|| ToolError::new("recovery/usage", "--out is required"))?;
            taskdeck_recover::check_output(&out)?;
            let (k, mut p) = load(&a, &addr)?;
            let mut link = link(addr_text, &k)?;
            let from = p.restore.head().seq;
            online::top_up(&mut link, &mut p.restore, a.accept_read_epoch)?;
            println!("topped up from seq {from} to the relay head {}", p.restore.head().seq);
            let r = replay_to_folder(&out, p, &k)?;
            report(&r, &out);
            Ok(())
        }
        "fence" => {
            let new_text = a
                .new_address
                .as_deref()
                .ok_or_else(|| ToolError::new("recovery/usage", "--new-address is required"))?;
            let new = address::parse(new_text)
                .map_err(|c| ToolError::new(c, "the new relay address does not parse"))?;
            if new.board == addr.board {
                return Err(ToolError::new("recovery/usage", "the new board is the old one"));
            }
            let (k, mut p) = load(&a, &addr)?;
            let mut link = link(addr_text, &k)?;
            let now = online::top_up(&mut link, &mut p.restore, a.accept_read_epoch)?;
            let f = online::fence(&mut link, &mut p.restore, &k, &new.host, new.door, now)?;
            println!(
                "the old board is fenced at seq {} (home_gen {}), pointing at {}",
                f.seq, f.home_gen, new.host
            );
            println!("move code: {}", f.move_code);
            println!(
                "Type this move code on each of the old board's devices: they follow the Fence and are offered to pair again with the new board."
            );
            Ok(())
        }
        "reinstate" => {
            let dev_text = a
                .device
                .as_deref()
                .ok_or_else(|| ToolError::new("recovery/usage", "--device is required"))?;
            let dev = parse_dev(dev_text)?;
            let (k, mut p) = load(&a, &addr)?;
            let mut link = link(addr_text, &k)?;
            let now = online::top_up(&mut link, &mut p.restore, a.accept_read_epoch)?;
            let r = online::reinstate(&mut link, &mut p.restore, &k, dev, now)?;
            println!(
                "device {} reinstated by the entry at seq {} ({} undo before it)",
                hex(&dev.0),
                r.seq,
                r.undone
            );
            println!("It receives the missed roots at its next login.");
            Ok(())
        }
        other => Err(ToolError::new(
            "recovery/usage",
            format!("unknown command {other}"),
        )),
    }
}

/// The files of `--start` and the segments, verified with the sheet read
/// from standard input and chained.
fn load(
    a: &Args,
    addr: &address::Address,
) -> Result<(taskdeck_seal::RecoveryKeys, Prepared), ToolError> {
    let start = a
        .start
        .as_ref()
        .ok_or_else(|| ToolError::new("recovery/usage", "--start is required"))?;
    let start_bytes = read_file(start)?;
    let segs = a
        .files
        .iter()
        .map(|f| read_file(f))
        .collect::<Result<Vec<_>, _>>()?;
    let k = keys()?;
    let p = prepare(&start_bytes, &segs, &addr.board, &k)?;
    println!("start: {}", describe(&p.start));
    for s in &p.segments {
        println!("segment: {}", describe(s));
    }
    Ok((k, p))
}

/// The link to the relay of the sheet's address (DEV-BKP-011), verified
/// with the platform's roots.
fn link<'k>(
    address: &str,
    k: &'k taskdeck_seal::RecoveryKeys,
) -> Result<RecoveryLink<'k>, ToolError> {
    RecoveryLink::new(address, k, taskdeck_device::TrustRoots::Platform)
        .map_err(|e| ToolError::new(e.code, "the relay address"))
}

fn parse_dev(text: &str) -> Result<taskdeck_seal::DevId, ToolError> {
    let t = text.trim();
    let bad = || ToolError::new("recovery/usage", "--device takes the 32 hex characters of a device id");
    if t.len() != 32 {
        return Err(bad());
    }
    let mut d = [0u8; 16];
    for (i, b) in d.iter_mut().enumerate() {
        *b = u8::from_str_radix(t.get(2 * i..2 * i + 2).ok_or_else(bad)?, 16).map_err(|_| bad())?;
    }
    Ok(taskdeck_seal::DevId(d))
}

fn report(r: &taskdeck_recover::RestoreReport, out: &std::path::Path) {
    for s in &r.unused {
        println!("not needed (nothing after the start): {}", describe(s));
    }
    println!(
        "restored to seq {} with state hash {}",
        r.restored.head.seq,
        hex(&r.restored.state_hash)
    );
    println!(
        "{} items and {} archive rows written to {}",
        r.restored.board.items.len(),
        r.restored.board.archive.len(),
        out.display()
    );
    println!(
        "Open this folder in TaskDeck on a desktop and choose \"Create board from this folder\"."
    );
}

fn main() -> ExitCode {
    let a = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("taskdeck-recover: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(a) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("taskdeck-recover: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_args;

    fn args(v: &[&str]) -> Result<super::Args, String> {
        parse_args(v.iter().map(|s| (*s).to_string()))
    }

    /// H18 (Q14): the override is one number from 1 to 4294967295, given once to the online commands.
    #[test]
    fn the_read_epoch_override_is_one_number() {
        assert_eq!(args(&["top-up", "--accept-read-epoch", "7"]).unwrap().accept_read_epoch, Some(7));
        assert_eq!(args(&["top-up"]).unwrap().accept_read_epoch, None);
        for bad in ["0", "-1", "x", "4294967296", ""] {
            assert!(args(&["top-up", "--accept-read-epoch", bad]).is_err(), "{bad}");
        }
        assert!(args(&["top-up", "--accept-read-epoch"]).is_err());
        // Only the online commands take it; elsewhere it is a usage error, not silently ignored.
        for cmd in ["fence", "reinstate"] {
            assert_eq!(args(&[cmd, "--accept-read-epoch", "7"]).unwrap().accept_read_epoch, Some(7));
        }
        for cmd in ["restore", "verify", "check-sheet"] {
            assert!(args(&[cmd, "--accept-read-epoch", "7"]).is_err(), "{cmd}");
            assert!(args(&[cmd]).is_ok(), "{cmd}");
        }
    }
}

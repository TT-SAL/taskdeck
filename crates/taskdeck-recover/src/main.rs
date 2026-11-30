//! `taskdeck-recover`: the offline recovery tool (device.md §15.8; seal.md
//! §18, §21). Commands:
//!
//! ```text
//! taskdeck-recover check-sheet --address <relay address>
//! taskdeck-recover verify      --address <relay address> <file>...
//! taskdeck-recover restore     --address <relay address> --out <new or empty folder>
//!                              --start <nightly file> [<segment file>...]
//! ```
//!
//! The relay address is the one printed on the recovery sheet: the board id
//! and the relay are taken from it, never from a file (SEAL-BKP-004). The
//! sheet's 56 characters are read from the terminal or standard input after
//! a prompt on standard error, never from the command line; nothing printed
//! or written holds them.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use taskdeck_recover::{
    ToolError, address, describe, hex, read_file, restore_to_folder, sheet, verify,
};

const USAGE: &str = "usage:
  taskdeck-recover check-sheet --address <relay address>
  taskdeck-recover verify      --address <relay address> <file>...
  taskdeck-recover restore     --address <relay address> --out <new or empty folder> --start <nightly file> [<segment file>...]
The recovery sheet's 56 characters are read from standard input.";

struct Args {
    command: String,
    address: Option<String>,
    out: Option<PathBuf>,
    start: Option<PathBuf>,
    files: Vec<PathBuf>,
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let command = it.next().ok_or("no command")?;
    let mut a = Args {
        command,
        address: None,
        out: None,
        start: None,
        files: Vec::new(),
    };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--address" => a.address = Some(it.next().ok_or("--address needs a value")?),
            "--out" => a.out = Some(PathBuf::from(it.next().ok_or("--out needs a value")?)),
            "--start" => a.start = Some(PathBuf::from(it.next().ok_or("--start needs a value")?)),
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => a.files.push(PathBuf::from(x)),
        }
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
            for f in &a.files {
                let r = read_file(f).and_then(|b| verify(&b, &addr.board, &k));
                match r {
                    Ok(v) => println!(
                        "{}: verified: {}",
                        f.display(),
                        describe(&taskdeck_backup::restore::summary(&v))
                    ),
                    Err(e) => {
                        failed += 1;
                        println!("{}: refused: {}", f.display(), e.code);
                    }
                }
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
        other => Err(ToolError::new(
            "recovery/usage",
            format!("unknown command {other}"),
        )),
    }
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

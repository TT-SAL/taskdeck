//! The recovery sheet: reading the typed seed (`seal.md` §18.2) and the
//! retype check (§18.2: what the user typed reads back), showing what the
//! user compares with the printed sheet: the recovery fingerprint (§6.8,
//! §18.3) and the board id of the relay address.
//!
//! The seed never reaches the command line or a file the tool writes: it is
//! read from the terminal or standard input into a `Zeroizing` buffer that
//! is never reallocated, decoded by `RecoverySeed::from_sheet` (which erases
//! itself) and dropped. Standard input's own buffer, inside the standard
//! library, is beyond this crate's reach.

use std::io::Read;

use taskdeck_seal::{RecoveryKeys, RecoverySeed};
use zeroize::Zeroizing;

use crate::ToolError;
use crate::address::Address;

/// The longest line read: the 56 characters of a sheet with its 13 group
/// spaces, typed with room for stray spaces and hyphens.
pub const LINE_MAX: usize = 256;

/// Reads one line (up to `\n`, at most `LINE_MAX` bytes) into a buffer
/// allocated once and erased on drop. A longer line is refused without
/// keeping it (`seal/sheet_length`).
pub fn read_seed(input: &mut dyn Read) -> Result<Zeroizing<String>, ToolError> {
    let mut buf = Zeroizing::new(Vec::<u8>::with_capacity(LINE_MAX));
    let mut byte = Zeroizing::new([0u8; 1]);
    loop {
        match input.read(&mut byte[..]) {
            Ok(0) => break,
            Ok(_) => {
                if byte[0] == b'\n' {
                    break;
                }
                if buf.len() == LINE_MAX {
                    return Err(ToolError::new(
                        "seal/sheet_length",
                        "the typed sheet is too long",
                    ));
                }
                buf.push(byte[0]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(ToolError::new("recovery/read", e.to_string())),
        }
    }
    while buf.last() == Some(&b'\r') {
        buf.pop();
    }
    let mut text = Zeroizing::new(String::with_capacity(buf.len()));
    match std::str::from_utf8(&buf) {
        Ok(s) => text.push_str(s),
        Err(_) => {
            return Err(ToolError::new(
                "seal/sheet_char",
                "the typed sheet is not text",
            ));
        }
    }
    Ok(text)
}

/// Decodes a typed sheet by the four steps of `seal.md` §18.2, in order,
/// rejecting at the first failing step with its code (SEAL-SHEET-002), and
/// derives the recovery keys; the seed itself is erased when this returns.
pub fn keys_from_sheet(typed: &str) -> Result<RecoveryKeys, ToolError> {
    let seed = RecoverySeed::from_sheet(typed)
        .map_err(|e| ToolError::new(e.code(), "the typed sheet does not read back"))?;
    Ok(seed.keys())
}

/// What the retype check shows: nothing of the seed, only what the user
/// compares with the printed sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetCheck {
    /// The recovery key fingerprint (`seal.md` §6.8) of the typed seed.
    pub recovery_fp: String,
    /// The board id of the typed relay address, in hex.
    pub board_id: String,
    pub host: String,
    /// `dev_R` of the typed seed on that board, in hex.
    pub recovery_dev: String,
}

/// The retype check of `seal.md` §18.2: the typed sheet reads back (its
/// check characters match), and the fingerprint and board id are shown for
/// the user to compare with the printed sheet.
pub fn check(typed: &str, address: &Address) -> Result<SheetCheck, ToolError> {
    let keys = keys_from_sheet(typed)?;
    let p = keys.public();
    Ok(SheetCheck {
        recovery_fp: p.fingerprint(),
        board_id: crate::hex(&address.board.0),
        host: address.host.clone(),
        recovery_dev: crate::hex(&p.dev(&address.board).0),
    })
}

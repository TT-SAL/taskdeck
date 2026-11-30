//! The relay address on the recovery sheet (relay.md §5.4, RELAY-ADDR-002):
//! the host, the board id and the door the tool trusts, never a backup's
//! own fields (SEAL-BKP-004, V1-13).

use taskdeck_seal::BoardId;

/// `relay/address`: any failing step of relay.md §5.4.
pub const ADDRESS: &str = "relay/address";

/// A parsed relay address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// The host form of `seal.md` §5.4: lowercase, `:443` never written.
    pub host: String,
    pub board: BoardId,
    pub door: [u8; 5],
}

/// Parses a typed or pasted relay address by the six steps of relay.md
/// §5.4, in order, rejecting at the first failing step with
/// `relay/address` (RELAY-ADDR-002).
pub fn parse(text: &str) -> Result<Address, &'static str> {
    // 1. Leading and trailing spaces, tabs and line breaks.
    let t = text.trim_matches(|c| matches!(c, ' ' | '\t' | '\r' | '\n'));
    // 2. `https://` in any letter case; any other scheme is an error.
    let t = match t.get(..8) {
        Some(p) if p.eq_ignore_ascii_case("https://") => &t[8..],
        _ if t.contains("://") => return Err(ADDRESS),
        _ => t,
    };
    // 3. Exactly one `/`.
    let (host, b) = t.split_once('/').ok_or(ADDRESS)?;
    if b.contains('/') {
        return Err(ADDRESS);
    }
    // 4. The host, lowercased, `:443` removed, by seal.md §5.4.
    let mut host = host.to_ascii_lowercase();
    if let Some(h) = host.strip_suffix(":443") {
        host = h.to_string();
    }
    taskdeck_seal::relay_origin(&host).map_err(|_| ADDRESS)?;
    // 5, 6. `B`: 34 alphabet characters, zero padding, 21 bytes.
    let bytes = taskdeck_seal::base32::decode_typed(b, 21).map_err(|_| ADDRESS)?;
    let board: [u8; 16] = bytes
        .get(..16)
        .and_then(|x| x.try_into().ok())
        .ok_or(ADDRESS)?;
    let door: [u8; 5] = bytes
        .get(16..21)
        .and_then(|x| x.try_into().ok())
        .ok_or(ADDRESS)?;
    Ok(Address {
        host,
        board: BoardId(board),
        door,
    })
}

/// The canonical text form of relay.md §5.4: `host "/" B`.
pub fn format(a: &Address) -> String {
    let mut bytes = a.board.0.to_vec();
    bytes.extend_from_slice(&a.door);
    format!("{}/{}", a.host, taskdeck_seal::base32::encode(&bytes))
}

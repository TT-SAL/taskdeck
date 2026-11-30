//! The sheet and the relay address as the tool reads them: the typed seed
//! by the four steps of seal.md §18.2 in order (SEAL-SHEET-002), its text as
//! §18.1 lays it out (SEAL-SHEET-001), the recovery keys derived from it
//! (SEAL-KEY-002, SEAL-KEY-003: the keys a sheet gives open the board's
//! backups), and the relay address by the six steps of relay.md §5.4
//! (RELAY-ADDR-002).

use taskdeck_recover::address::{self, ADDRESS};
use taskdeck_recover::sheet::{LINE_MAX, check, keys_from_sheet, read_seed};
use taskdeck_seal::{BoardId, OsEntropy, RecoverySeed};

fn sheet() -> (String, taskdeck_seal::RecoveryKeys) {
    let seed = RecoverySeed::generate(&mut OsEntropy).expect("a seed");
    (seed.to_sheet().to_string(), seed.keys())
}

/// SEAL-SHEET-001: 14 groups of 4, the last the check; the typed text,
/// spaced, hyphenated, in lower case or with O, I and L for 0 and 1, gives
/// the same keys (SEAL-KEY-002, SEAL-KEY-003).
#[test]
fn a_typed_sheet_reads_back_seal_sheet_001() {
    let (text, keys) = sheet();
    assert_eq!(text.len(), 69);
    assert_eq!(text.split(' ').count(), 14);
    let p = keys.public();
    for typed in [
        text.clone(),
        text.replace(' ', ""),
        text.replace(' ', "-"),
        text.to_lowercase(),
        text.replace('0', "O").replace('1', "l"),
    ] {
        let k = keys_from_sheet(&typed).expect("reads back");
        assert_eq!(k.public().sign_pk, p.sign_pk);
        assert_eq!(k.public().hpke_pk, p.hpke_pk);
    }
}

/// SEAL-SHEET-002: the length first, then the alphabet, then the padding,
/// then the check, each with its code.
#[test]
fn a_typed_sheet_is_refused_at_the_first_failing_step_seal_sheet_002() {
    let (text, _) = sheet();
    let plain: String = text.split(' ').collect();
    let code = |t: &str| keys_from_sheet(t).err().map(|e| e.code);
    assert_eq!(code(&plain[..55]), Some("seal/sheet_length"));
    assert_eq!(
        code(&format!("{}U", &plain[..55])),
        Some("seal/sheet_char"),
        "U is no Crockford character"
    );
    assert_eq!(
        code(&format!("{}U{}", &plain[..54], "Z")),
        Some("seal/sheet_char")
    );
    // Character 52 holds the 4 padding bits in its low bits... the last of
    // the 52: a value with a low bit set breaks the padding.
    let mut chars: Vec<char> = plain.chars().collect();
    let alphabet = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let i = alphabet.find(chars[51]).expect("in the alphabet");
    chars[51] = alphabet.chars().nth(i ^ 1).expect("a character");
    let s: String = chars.iter().collect();
    assert_eq!(code(&s), Some("seal/sheet_padding"));
    let mut chars: Vec<char> = plain.chars().collect();
    let i = alphabet.find(chars[3]).expect("in the alphabet");
    chars[3] = alphabet.chars().nth(i ^ 1).expect("a character");
    let s: String = chars.iter().collect();
    assert_eq!(code(&s), Some("seal/sheet_check"));
}

/// The seed is read from one line of input, `\r\n` or `\n`, at most
/// `LINE_MAX` bytes; the check shows the fingerprint and the board id and
/// no character of the seed.
#[test]
fn the_seed_is_read_from_one_line_and_never_shown() {
    let (text, keys) = sheet();
    let mut input = format!("{text}\r\nrest").into_bytes();
    let typed = read_seed(&mut input.as_slice()).expect("a line");
    assert_eq!(typed.as_str(), text);
    input.clear();
    let long = "0".repeat(LINE_MAX + 1);
    assert_eq!(
        read_seed(&mut long.as_bytes()).err().map(|e| e.code),
        Some("seal/sheet_length")
    );
    assert_eq!(
        read_seed(&mut &b"\xff\xfe\n"[..]).err().map(|e| e.code),
        Some("seal/sheet_char")
    );
    let a = address::Address {
        host: "relay.example.com".into(),
        board: BoardId([7; 16]),
        door: [1, 2, 3, 4, 5],
    };
    let c = check(&text, &a).expect("checks");
    assert_eq!(c.recovery_fp, keys.public().fingerprint());
    assert_eq!(c.board_id, "07".repeat(16));
    let shown = format!("{c:?}");
    let plain: String = text.split(' ').collect();
    assert!(
        !shown.contains(&text) && !shown.contains(&plain[..12]) && !shown.contains(&plain[40..52])
    );
}

/// RELAY-ADDR-002: the six steps of relay.md §5.4, in order.
#[test]
fn the_relay_address_parses_by_its_six_steps_relay_addr_002() {
    let a = address::Address {
        host: "relay.example.com".into(),
        board: BoardId([0xa5; 16]),
        door: [1, 2, 3, 4, 5],
    };
    let text = address::format(&a);
    assert_eq!(address::parse(&text), Ok(a.clone()));
    let b = text.split_once('/').expect("a slash").1.to_string();
    let grouped: String = b
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).expect("ascii"))
        .collect::<Vec<_>>()
        .join("-");
    for ok in [
        format!("  https://relay.example.com/{b}\n"),
        format!("HTTPS://Relay.Example.COM:443/{grouped}"),
        format!("relay.example.com/{}", b.to_lowercase()),
    ] {
        assert_eq!(address::parse(&ok), Ok(a.clone()), "{ok}");
    }
    for bad in [
        format!("http://relay.example.com/{b}"),
        format!("relay.example.com/{b}/x"),
        format!("relay.example.com{b}"),
        format!("relay example.com/{b}"),
        format!("relay.example.com/{}", &b[..33]),
        format!("relay.example.com/{}U", &b[..33]),
    ] {
        assert_eq!(address::parse(&bad), Err(ADDRESS), "{bad}");
    }
}

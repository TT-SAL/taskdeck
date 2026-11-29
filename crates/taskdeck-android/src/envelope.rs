//! The bridge envelope (bridge.md §5.2, §5.3, §21): the `req` that reaches
//! `Native.request`, checked again here (§6.1 step 4), and the text of its
//! answer.

use serde_json::{Map, Value, json};

use crate::strict::{self, Obj};

/// A `req` envelope from the page (bridge.md §5.2).
pub struct Request {
    pub id: u64,
    pub method: Method,
    /// The route path: `path` up to its first `?` (bridge.md §6.1 step 1).
    pub path: String,
    /// The query, parsed as today's `parse_query` (bridge.md §6.1 step 5).
    pub query: Vec<(String, String)>,
    pub body: Option<String>,
    pub body_b64: Option<String>,
    pub request_key: Option<String>,
    pub clear: bool,
}

/// A request's method (bridge.md §5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// A reply to the page (bridge.md §5.3).
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: Option<serde_json::Value>,
}

impl Reply {
    /// A 200 with a body.
    pub(crate) fn ok(body: Value) -> Reply {
        Reply { status: 200, body: Some(body) }
    }

    /// An error reply: `{"error": <message>}` (bridge.md §6.5).
    pub(crate) fn error(status: u16, message: &str) -> Reply {
        Reply { status, body: Some(json!({ "error": message })) }
    }
}

/// The message of every `400 bridge/envelope` (bridge.md §17; notes j1-4).
pub(crate) const ENVELOPE_MESSAGE: &str = "The app sent a request this phone could not read.";

/// A message from the page, in UTF-16 code units (bridge.md §5.2 step 2, §18).
pub const MAX_MESSAGE_UNITS: usize = 8_392_704;
/// A reply or event to the page, in UTF-16 code units (bridge.md §5.3, §18).
pub const MAX_REPLY_UNITS: usize = 16_777_216;
/// `path`, in bytes (§18).
pub const MAX_PATH: usize = 2_048;
/// `body`, in bytes (§18).
pub const MAX_BODY: usize = 84_096;
/// `body_b64`, in characters (§18).
pub const MAX_BODY_B64: usize = 8_388_608;
/// `request_key`, in characters (§18).
pub const MAX_REQUEST_KEY: usize = 128;

fn envelope() -> Reply {
    Reply::error(400, ENVELOPE_MESSAGE)
}

/// Parses a `req` envelope; `Err` is the 400 (bridge.md §5.2 steps 3 and 4).
pub fn parse_request(text: &str) -> Result<Request, Reply> {
    // §5.2 step 2, before parsing (BRIDGE-MSG-005): a UTF-16 code unit is at
    // least one UTF-8 byte, so the byte count bounds the units from above.
    if text.len() > MAX_MESSAGE_UNITS && text.encode_utf16().count() > MAX_MESSAGE_UNITS {
        return Err(envelope());
    }
    // Step 3: strict JSON, an object, `v` = 1.
    let value = strict::parse(text).ok_or_else(envelope)?;
    let mut o = Obj::new(value).ok_or_else(envelope)?;
    if o.int("v", 1, 1).is_none() {
        return Err(envelope());
    }
    // Step 4: the fields of `req`, exactly.
    if o.str("k").as_deref() != Some("req") {
        return Err(envelope());
    }
    let id = o.int("id", 1, strict::MAX_SAFE).ok_or_else(envelope)? as u64;
    let method = match o.str("method").as_deref() {
        Some("GET") => Method::Get,
        Some("POST") => Method::Post,
        _ => return Err(envelope()),
    };
    let full = o.str("path").ok_or_else(envelope)?;
    if full.is_empty() || full.len() > MAX_PATH || !full.starts_with('/') || !full.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return Err(envelope());
    }
    let body = match o.take("body") {
        None => None,
        Some(Value::String(s)) if s.len() <= MAX_BODY => Some(s),
        Some(_) => return Err(envelope()),
    };
    let body_b64 = match o.take("body_b64") {
        None => None,
        Some(Value::String(s)) if s.len() <= MAX_BODY_B64 && is_base64(&s) => Some(s),
        Some(_) => return Err(envelope()),
    };
    let (request_key, clear) = match o.take("headers") {
        None => (None, false),
        Some(h) => {
            let mut h = Obj::new(h).ok_or_else(envelope)?;
            let key = match h.take("request_key") {
                None => None,
                Some(Value::String(s))
                    if !s.is_empty() && s.len() <= MAX_REQUEST_KEY && s.bytes().all(|b| (0x21..=0x7e).contains(&b)) =>
                {
                    Some(s)
                }
                Some(_) => return Err(envelope()),
            };
            let clear = match h.take("clear") {
                None => false,
                Some(Value::Bool(true)) => true,
                Some(_) => return Err(envelope()),
            };
            h.done().ok_or_else(envelope)?;
            (key, clear)
        }
    };
    o.done().ok_or_else(envelope)?;
    if body.is_some() && body_b64.is_some() {
        return Err(envelope());
    }
    if method == Method::Get && (body.is_some() || body_b64.is_some()) {
        return Err(envelope());
    }
    let (path, query) = match full.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (full, Vec::new()),
    };
    Ok(Request { id, method, path, query, body, body_b64, request_key, clear })
}

/// The JSON text of `request`'s result (bridge.md §11.2): `{"status": int,
/// "body": <JSON>}`, the body absent when none; a reply over the limit of
/// §5.3 is replaced by `500 bridge/too_large`.
pub fn reply_json(reply: &Reply) -> String {
    let text = reply_text(reply);
    // The shell wraps it in a `res` of at most ~64 more units (§5.3).
    if text.len() + 64 > MAX_REPLY_UNITS && text.encode_utf16().count() + 64 > MAX_REPLY_UNITS {
        return reply_text(&Reply::error(500, "That answer is too large for the phone."));
    }
    text
}

fn reply_text(reply: &Reply) -> String {
    let mut m = Map::new();
    m.insert("status".into(), Value::from(reply.status));
    if let Some(b) = &reply.body {
        m.insert("body".into(), b.clone());
    }
    Value::Object(m).to_string()
}

/// The decoded length of a `body_b64` from its character count (bridge.md
/// §5.7, BRIDGE-MSG-011); `None` when the count is not that of padded base64.
pub fn decoded_len(body_b64: &str) -> Option<usize> {
    let n = body_b64.len();
    if !n.is_multiple_of(4) {
        return None;
    }
    let pad = body_b64.bytes().rev().take(2).take_while(|&b| b == b'=').count();
    (n / 4 * 3).checked_sub(pad)
}

/// Standard base64 with padding (README §5.4): the alphabet, `=` only as the
/// last one or two characters, a multiple of four characters.
fn is_base64(s: &str) -> bool {
    let b = s.as_bytes();
    if !b.len().is_multiple_of(4) {
        return false;
    }
    let pad = b.iter().rev().take(2).take_while(|&&c| c == b'=').count();
    b[..b.len() - pad].iter().all(|c| c.is_ascii_alphanumeric() || *c == b'+' || *c == b'/')
}

/// Today's `parse_query` (phone.rs:1083-1137; bridge.md §6.1 step 5): split at
/// `&`, each pair at the first `=`, `+` a space, `%XX` decoded, a malformed
/// escape kept literally. Duplicates are kept in order; the first wins at lookup.
pub(crate) fn parse_query(raw: &str) -> Vec<(String, String)> {
    raw.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(key), percent_decode(value))
        })
        .collect()
}

/// The first value of `key` (bridge.md §6.1 step 5: of duplicate keys the first wins).
pub(crate) fn lookup<'a>(query: &'a [(String, String)], key: &str) -> Option<&'a str> {
    query.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(extra: &str) -> String {
        format!(r#"{{"v":1,"k":"req","id":7,"method":"POST","path":"/api/command"{extra}}}"#)
    }

    fn is_envelope(r: Result<Request, Reply>) -> bool {
        matches!(r, Err(Reply { status: 400, .. }))
    }

    // BRIDGE-MSG-004: the checks of §5.2 steps 3 and 4.
    #[test]
    fn a_good_request_parses() {
        let r = parse_request(&req(r#","body":"{}","headers":{"request_key":"k-1","clear":true}"#)).unwrap();
        assert_eq!(r.id, 7);
        assert_eq!(r.method, Method::Post);
        assert_eq!(r.path, "/api/command");
        assert_eq!(r.body.as_deref(), Some("{}"));
        assert_eq!(r.request_key.as_deref(), Some("k-1"));
        assert!(r.clear);
        let g = parse_request(r#"{"v":1,"k":"req","id":1,"method":"GET","path":"/api/state?from=2026-01-02&days=3&from=x"}"#)
            .unwrap();
        assert_eq!(g.path, "/api/state");
        assert_eq!(lookup(&g.query, "from"), Some("2026-01-02"));
        assert_eq!(lookup(&g.query, "days"), Some("3"));
    }

    #[test]
    fn every_check_of_5_2_refuses() {
        assert!(is_envelope(parse_request("not json")));
        assert!(is_envelope(parse_request("[]")));
        assert!(is_envelope(parse_request(&req("").replace(r#""v":1"#, r#""v":2"#))));
        assert!(is_envelope(parse_request(&req("").replace(r#""v":1"#, r#""v":1.0"#))));
        assert!(is_envelope(parse_request(&req(",\"extra\":1"))), "unknown member");
        assert!(is_envelope(parse_request(&req(",\"id\":8"))), "duplicate key");
        assert!(!is_envelope(parse_request(&(req("") + " "))), "whitespace is not data");
        assert!(is_envelope(parse_request(&(req("") + "{}"))), "trailing data");
        assert!(is_envelope(parse_request(&req("").replace(r#""k":"req""#, r#""k":"ready""#))));
        assert!(is_envelope(parse_request(&req("").replace(r#""id":7"#, r#""id":0"#))));
        assert!(is_envelope(parse_request(&req("").replace(r#""id":7"#, r#""id":9007199254740992"#))));
        assert!(is_envelope(parse_request(&req("").replace(r#""id":7"#, r#""id":"7""#))));
        assert!(is_envelope(parse_request(&req("").replace("POST", "HEAD"))));
        assert!(is_envelope(parse_request(&req("").replace("/api/command", "api/command"))));
        assert!(is_envelope(parse_request(&req("").replace("/api/command", "/api/com mand"))));
        assert!(is_envelope(parse_request(&req("").replace("/api/command", &format!("/{}", "a".repeat(2048))))));
        assert!(is_envelope(parse_request(&req(",\"body\":\"a\",\"body_b64\":\"AAAA\""))));
        assert!(is_envelope(parse_request(&req(",\"body_b64\":\"AAA\""))), "not padded base64");
        assert!(is_envelope(parse_request(&req(",\"body_b64\":\"A=AA\""))), "padding inside");
        assert!(is_envelope(parse_request(&req(",\"headers\":{\"clear\":false}"))));
        assert!(is_envelope(parse_request(&req(",\"headers\":{\"request_key\":\"\"}"))));
        assert!(is_envelope(parse_request(&req(",\"headers\":{\"x\":1}"))));
        let long_key = format!(",\"headers\":{{\"request_key\":\"{}\"}}", "k".repeat(129));
        assert!(is_envelope(parse_request(&req(&long_key))));
        let get_body = r#"{"v":1,"k":"req","id":1,"method":"GET","path":"/api/state","body":"{}"}"#;
        assert!(is_envelope(parse_request(get_body)));
    }

    // §18: the limits are checked before parsing (BRIDGE-MSG-005).
    #[test]
    fn the_limits_of_18_hold() {
        let body_ok = format!(",\"body\":\"{}\"", "a".repeat(MAX_BODY));
        assert!(parse_request(&req(&body_ok)).is_ok());
        let body_long = format!(",\"body\":\"{}\"", "a".repeat(MAX_BODY + 1));
        assert!(is_envelope(parse_request(&req(&body_long))));
        let huge = format!(",\"body_b64\":\"{}\"", "A".repeat(MAX_MESSAGE_UNITS));
        assert!(is_envelope(parse_request(&req(&huge))));
        let b64_ok = format!(",\"body_b64\":\"{}\"", "A".repeat(MAX_BODY_B64));
        assert!(parse_request(&req(&b64_ok)).is_ok());
    }

    // BRIDGE-MSG-011.
    #[test]
    fn decoded_len_counts_from_characters() {
        assert_eq!(decoded_len(""), Some(0));
        assert_eq!(decoded_len("AAAA"), Some(3));
        assert_eq!(decoded_len("AAA="), Some(2));
        assert_eq!(decoded_len("AA=="), Some(1));
        assert_eq!(decoded_len("AAA"), None);
        assert_eq!(decoded_len(&"A".repeat(8_388_608)), Some(6_291_456));
    }

    #[test]
    fn reply_json_writes_status_and_body() {
        assert_eq!(reply_json(&Reply { status: 204, body: None }), r#"{"status":204}"#);
        let r = reply_json(&Reply::error(404, "No such page."));
        let v: Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v, json!({"status": 404, "body": {"error": "No such page."}}));
        let big = Reply::ok(Value::String("x".repeat(MAX_REPLY_UNITS)));
        let v: Value = serde_json::from_str(&reply_json(&big)).unwrap();
        assert_eq!(v["status"], 500);
    }

    // bridge.md §6.1 step 5: today's parse_query.
    #[test]
    fn the_query_parses_as_today() {
        let q = parse_query("a=1&b=two+words&c=%41%zz&&d&e=%4");
        assert_eq!(
            q,
            vec![
                ("a".into(), "1".into()),
                ("b".into(), "two words".into()),
                ("c".into(), "A%zz".into()),
                ("d".into(), "".into()),
                ("e".into(), "%4".into()),
            ]
        );
    }
}

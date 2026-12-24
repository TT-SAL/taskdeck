//! One ICS fetch (device.md §13.1.2, DEV-ICS-001 to DEV-ICS-007): the URL
//! parsed with `url`, `https` only; userinfo only as `Authorization: Basic`
//! for its own origin; the address guard on every hop; redirects followed by
//! hand, at most 3; the headers of step 3 and no others; the size and time
//! limits; the parse under `catch_unwind`. The feed body file's layout
//! (§6.4.10) is here too.

use std::time::{Duration, Instant};

use base64::Engine as _;
use sha2::Digest as _;
use taskdeck_core::ics::{Limits, Parsed};
use taskdeck_core::time::Zone;
use url::{Host, Origin, Url};
use zeroize::Zeroizing;

use super::{Code, Config, Get, get};
use crate::store::codec::{Cur, fmt};
use crate::DeviceError;

/// The `User-Agent` of every ICS request (device.md §10.2).
pub(crate) const USER_AGENT: &str = "TaskDeck-Calendar/1";
/// The `Accept` of step 3.
pub(crate) const ACCEPT: &str = "text/calendar, text/plain;q=0.9, */*;q=0.5";
/// A body above this is `device/ics_too_large` (DEV-ICS-004).
pub(crate) const BODY_MAX: u64 = 8_388_608;
/// The whole fetch, redirects included (DEV-ICS-004).
pub(crate) const FETCH_TIME: Duration = Duration::from_millis(20_000);
/// The parse of a fetched body, after the fetch (H17, review finding L5): past
/// this the feed keeps its earlier events and says `device/ics_parse_time`.
pub(crate) const PARSE_TIME: Duration = Duration::from_millis(10_000);
/// At most 3 redirects; a 4th is `device/ics_redirects` (DEV-ICS-001).
pub(crate) const REDIRECTS_MAX: usize = 3;

/// `url_hash = SHA-256(url bytes)` (device.md §6.4.10).
pub(crate) fn url_hash(url: &str) -> [u8; 32] {
    sha2::Sha256::digest(url.as_bytes()).into()
}

/// A feed body file (`feed-<id>.tdk` / `feeds/feed-<id>.bin`, §6.4.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FeedBody {
    pub(crate) sub_id: u64,
    pub(crate) url_hash: [u8; 32],
    pub(crate) etag: String,
    pub(crate) last_modified: String,
    /// The time of its last `200`, device clock.
    pub(crate) fetched_ms: i64,
    pub(crate) body: Vec<u8>,
}

fn visible(s: &str) -> bool {
    s.len() <= 1_024 && s.bytes().all(|b| (0x20..0x7f).contains(&b))
}

impl FeedBody {
    /// `sub_id u64 ‖ url_hash[32] ‖ vb16(etag) ‖ vb16(last_modified) ‖
    /// fetched_ms i64 ‖ vb32(body)` (§6.4.10).
    pub(crate) fn encode(&self) -> Result<Vec<u8>, DeviceError> {
        if !visible(&self.etag) || !visible(&self.last_modified) || self.body.len() as u64 > BODY_MAX {
            return Err(fmt());
        }
        let mut o = Vec::with_capacity(60 + self.etag.len() + self.last_modified.len() + self.body.len());
        o.extend_from_slice(&self.sub_id.to_be_bytes());
        o.extend_from_slice(&self.url_hash);
        for s in [&self.etag, &self.last_modified] {
            o.extend_from_slice(&(s.len() as u16).to_be_bytes());
            o.extend_from_slice(s.as_bytes());
        }
        o.extend_from_slice(&self.fetched_ms.to_be_bytes());
        o.extend_from_slice(&(self.body.len() as u32).to_be_bytes());
        o.extend_from_slice(&self.body);
        Ok(o)
    }

    pub(crate) fn decode(b: &[u8]) -> Result<FeedBody, DeviceError> {
        let mut c = Cur(b);
        let sub_id = c.u64()?;
        let url_hash = c.arr::<32>()?;
        let mut text = || -> Result<String, DeviceError> {
            let n = usize::from(c.u16()?);
            let s = std::str::from_utf8(c.take(n)?).map_err(|_| fmt())?;
            if !visible(s) {
                return Err(fmt());
            }
            Ok(s.to_string())
        };
        let etag = text()?;
        let last_modified = text()?;
        let fetched_ms = c.i64()?;
        let body = c.vb32(BODY_MAX as usize)?.to_vec();
        c.end()?;
        Ok(FeedBody { sub_id, url_hash, etag, last_modified, fetched_ms, body })
    }
}

/// What one fetch came to.
pub(crate) enum Got {
    /// Parsed: from a `200` (`fresh` holds its body and validators) or a
    /// `304` with the cached body (`fresh` is `None`).
    Parsed { parsed: Parsed, fresh: Option<(Option<String>, Option<String>, Vec<u8>)> },
    Failed(Code),
}

/// One hop's target: the URL as written (for origins), the host as
/// written (for the literal check), and whether `test-trust` lets it reach
/// loopback over `http`.
struct Target {
    url: Url,
    literal: bool,
    loopback: bool,
}

/// The host of an absolute URL's text as written: after `://`, before the
/// path, without userinfo and port, lowercased.
fn raw_host(text: &str) -> Option<String> {
    let rest = text.split_once("://")?.1;
    let auth = rest.split(['/', '?', '#', '\\']).next()?;
    let hp = auth.rsplit_once('@').map_or(auth, |(_, h)| h);
    let h = if hp.starts_with('[') {
        hp.split_once(']').map(|(h, _)| format!("{h}]"))?
    } else {
        hp.rsplit_once(':').map_or(hp, |(h, _)| h).to_string()
    };
    Some(h.to_ascii_lowercase())
}

/// Steps 1 and (the literal half of) 2 for a URL: `https` (or, with
/// `test-trust`, a loopback name), a host, its literal status.
fn target(url: Url, raw: Option<String>) -> Result<Target, Code> {
    let host = match url.host() {
        Some(Host::Domain(d)) => d.to_ascii_lowercase(),
        Some(Host::Ipv4(a)) => a.to_string(),
        Some(Host::Ipv6(a)) => format!("[{a}]"),
        None => return Err(Code::Insecure),
    };
    let raw = raw.unwrap_or_else(|| host.clone());
    let literal = super::guard::is_literal(&raw) || !matches!(url.host(), Some(Host::Domain(_)));
    #[cfg(feature = "test-trust")]
    let loopback = super::guard::is_loopback_name(&raw) && super::guard::is_loopback_name(&host);
    #[cfg(not(feature = "test-trust"))]
    let loopback = false;
    match url.scheme() {
        "https" => {}
        "http" if loopback => {}
        _ => return Err(Code::Insecure),
    }
    Ok(Target { url, literal, loopback })
}

/// Step 4: the target a redirect names. The host counts as written where the
/// reference writes one (`https://host/`, `//host/`). A reference that writes
/// none keeps the hop's own; whether it does is asked of the joined URL, not
/// of the text, because a URL parser reads a host in more forms than those
/// two: `/\host/x` and `\\host/x` name one as well.
fn redirected(from: &Target, location: &str) -> Result<Target, Code> {
    let loc = location.trim();
    let next = from.url.join(loc).map_err(|_| Code::Insecure)?;
    if loc.contains("://") {
        return target(next, raw_host(loc));
    }
    if let Some(rest) = loc.strip_prefix("//") {
        return target(next, raw_host(&format!("x://{rest}")));
    }
    let same_host = next.host() == from.url.host();
    let mut n = target(next, None)?;
    if same_host {
        n.literal = from.literal;
        n.loopback = from.loopback;
    }
    Ok(n)
}

impl Target {
    fn host(&self) -> String {
        match self.url.host() {
            Some(Host::Domain(d)) => d.to_ascii_lowercase(),
            Some(Host::Ipv4(a)) => a.to_string(),
            Some(Host::Ipv6(a)) => format!("[{a}]"),
            None => String::new(),
        }
    }

    /// The URL sent: no userinfo, no fragment; with `test-trust` a loopback
    /// target over `http` (fit.md x1-1).
    fn wire(&self) -> Zeroizing<String> {
        let mut u = self.url.clone();
        let _ = u.set_username("");
        let _ = u.set_password(None);
        u.set_fragment(None);
        if self.loopback {
            let _ = u.set_scheme("http");
        }
        Zeroizing::new(u.to_string())
    }
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// Step 1: the URL's userinfo as `Authorization: Basic`, for its origin only.
fn credential(url: &Url) -> Option<(Origin, Zeroizing<String>)> {
    if url.username().is_empty() && url.password().is_none() {
        return None;
    }
    let mut pair = Zeroizing::new(percent_decode(url.username()));
    pair.push(b':');
    pair.extend_from_slice(&percent_decode(url.password().unwrap_or("")));
    let b64 = Zeroizing::new(base64::engine::general_purpose::STANDARD.encode(&pair[..]));
    Some((url.origin(), Zeroizing::new(format!("Basic {}", b64.as_str()))))
}

/// One fetch of `url_text` by the steps of §13.1.2, then the parse of step
/// 7 for the window `from..until` in `zone`. `cached` is the subscription's
/// feed body file, used for the validators and a `304` only when its URL
/// hash is this URL's (DEV-ICS-005).
pub(crate) fn fetch(
    cfg: &Config,
    url_text: &str,
    cached: Option<&FeedBody>,
    from: chrono::NaiveDate,
    until: chrono::NaiveDate,
    zone: &dyn Zone,
    stop: &std::sync::atomic::AtomicBool,
) -> Got {
    fetch_within(cfg, url_text, cached, from, until, zone, stop, PARSE_TIME)
}

/// [`fetch`] with the parse's deadline given.
#[allow(clippy::too_many_arguments)]
fn fetch_within(
    cfg: &Config,
    url_text: &str,
    cached: Option<&FeedBody>,
    from: chrono::NaiveDate,
    until: chrono::NaiveDate,
    zone: &dyn Zone,
    stop: &std::sync::atomic::AtomicBool,
    parse_time: Duration,
) -> Got {
    let deadline = Instant::now() + FETCH_TIME;
    let cached = cached.filter(|c| c.url_hash == url_hash(url_text));
    let (bytes, fresh) = match fetch_body(cfg, url_text, cached, deadline) {
        Err(c) => return Got::Failed(c),
        Ok(Some((etag, lm, b))) => (b, Some((etag, lm))),
        // A `304` with the cached body re-expands it (DEV-ICS-005).
        Ok(None) => match cached {
            Some(c) => (c.body.clone(), None),
            None => return Got::Failed(Code::Status(304)),
        },
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    #[cfg(feature = "test-trust")]
    let boom = cfg.panic_url.as_deref() == Some(url_text);
    let run = || {
        #[cfg(feature = "test-trust")]
        if boom {
            panic!("the test hook's panic");
        }
        parse_body(&text, from, until, zone, stop, parse_time)
    };
    match crate::unwind::guarded(run) {
        Some(Ok(parsed)) => Got::Parsed { parsed, fresh: fresh.map(|(e, l)| (e, l, bytes)) },
        Some(Err(code)) => Got::Failed(code),
        None => Got::Failed(Code::Panic),
    }
}

/// Step 7's parse, under a deadline and the quit flag (H17, review finding L5):
/// both are asked from inside the rule loops, and either one stops the parse
/// as `Code::ParseTime`; a body that is not a calendar is `Code::Parse`.
pub(crate) fn parse_body(
    text: &str,
    from: chrono::NaiveDate,
    until: chrono::NaiveDate,
    zone: &dyn Zone,
    stop: &std::sync::atomic::AtomicBool,
    parse_time: Duration,
) -> Result<Parsed, Code> {
    let parse_deadline = Instant::now() + parse_time;
    let stopped = || stop.load(std::sync::atomic::Ordering::Relaxed) || Instant::now() >= parse_deadline;
    match taskdeck_core::ics::parse_until(text, from, until, Limits::default(), zone, &stopped) {
        Ok(parsed) => Ok(parsed),
        Err(e) if e == taskdeck_core::ics::PARSE_STOPPED => Err(Code::ParseTime),
        Err(_) => Err(Code::Parse),
    }
}

/// Steps 1 to 6: `Some((etag, last_modified, body))` after a `200`, `None`
/// after a `304` (with a cached body).
#[allow(clippy::type_complexity)]
fn fetch_body(
    cfg: &Config,
    url_text: &str,
    cached: Option<&FeedBody>,
    deadline: Instant,
) -> Result<Option<(Option<String>, Option<String>, Vec<u8>)>, Code> {
    let first = Url::parse(url_text).map_err(|_| Code::Insecure)?;
    let cred = credential(&first);
    let mut t = target(first, raw_host(url_text))?;
    let mut redirects = 0;
    loop {
        // Step 2: a new resolution and a new pin for every hop.
        let port = t.url.port_or_known_default().ok_or(Code::Insecure)?;
        let addr = cfg.resolver.pin_checked(&t.host(), port, t.literal, t.loopback, deadline)?;
        if Instant::now() >= deadline {
            return Err(Code::Timeout);
        }
        // Step 3: exactly these headers.
        let mut headers = Vec::new();
        if let Some(c) = cached {
            if !c.etag.is_empty() {
                headers.push(("If-None-Match", Zeroizing::new(c.etag.clone())));
            }
            if !c.last_modified.is_empty() {
                headers.push(("If-Modified-Since", Zeroizing::new(c.last_modified.clone())));
            }
        }
        if let Some((origin, auth)) = &cred
            && *origin == t.url.origin()
        {
            headers.push(("Authorization", auth.clone()));
        }
        let wire = t.wire();
        let g = Get { url: &wire, addr, user_agent: USER_AGENT, accept: Some(ACCEPT), headers, limit: BODY_MAX, deadline };
        let a = get(cfg.tls.as_ref(), &g)?;
        match (a.status, a.location) {
            (301 | 302 | 303 | 307 | 308, Some(loc)) => {
                // Step 4: by hand, checked again by steps 1 and 2.
                redirects += 1;
                if redirects > REDIRECTS_MAX {
                    return Err(Code::Redirects);
                }
                t = redirected(&t, &loc)?;
            }
            (304, _) if cached.is_some() => return Ok(None),
            (200, _) => return Ok(Some((a.etag, a.last_modified, a.body))),
            (n, _) => return Err(Code::Status(n)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// H17 (review finding L5): a parse that outruns its deadline, or meets the quit flag, is
    /// `ParseTime` and returns in about the deadline, however much work the file holds.
    #[test]
    fn a_parse_past_its_deadline_or_the_quit_flag_is_parse_time() {
        use std::sync::atomic::AtomicBool;
        use taskdeck_core::time::FixedZone;
        // 300 events, each a daily rule with a COUNT (which cannot be skipped over): minutes of work.
        let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
        for k in 0..300 {
            text.push_str(&format!(
                "BEGIN:VEVENT\r\nUID:u{k}\r\nSUMMARY:x\r\nDTSTART:16010101T090000\r\nDTEND:16010101T100000\r\nRRULE:FREQ=DAILY;COUNT=9000000\r\nEND:VEVENT\r\n"
            ));
        }
        text.push_str("END:VCALENDAR\r\n");
        let day = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let (from, until) = (day(2026, 1, 1), day(2027, 2, 5));
        let zone = FixedZone(0);
        let quit = AtomicBool::new(false);
        let began = Instant::now();
        assert!(matches!(parse_body(&text, from, until, &zone, &quit, Duration::from_millis(100)), Err(Code::ParseTime)));
        assert!(began.elapsed() < Duration::from_secs(3), "{:?}", began.elapsed());
        // The quit flag stops it without waiting for the deadline.
        let quit = AtomicBool::new(true);
        let began = Instant::now();
        assert!(matches!(parse_body(&text, from, until, &zone, &quit, Duration::from_secs(600)), Err(Code::ParseTime)));
        assert!(began.elapsed() < Duration::from_secs(3), "{:?}", began.elapsed());
        // A small file parses, and a body that is no calendar is `Parse`.
        let small = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:x\r\nDTSTART:20260910T090000Z\r\nDTEND:20260910T100000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let quit = AtomicBool::new(false);
        let got = parse_body(small, from, until, &zone, &quit, Duration::from_secs(10));
        assert_eq!(got.map(|p| p.occurrences.len()).ok(), Some(1));
        assert!(matches!(parse_body("not a calendar", from, until, &zone, &quit, Duration::from_secs(10)), Err(Code::Parse)));
    }

    /// H17 (review finding L5), the report's file: about ten thousand VEVENTs with yearly rules,
    /// BYMONTH and BYMONTHDAY lists and an UNTIL before the window, and a monthly variant. Each
    /// parse must finish, or be stopped by the deadline, within the deadline plus a margin (in a
    /// debug build, as CI runs it). This bounds the total time only: the files finish in about a
    /// quarter of a second, so an ignored deadline would still pass here; the 100 ms test above,
    /// `a_parse_past_its_deadline_or_the_quit_flag_is_parse_time`, is the one that pins it.
    #[test]
    fn ten_thousand_hostile_rules_parse_within_the_deadline() {
        use std::sync::atomic::AtomicBool;
        use taskdeck_core::time::FixedZone;
        let months = "BYMONTH=1,2,3,4,5,6,7,8,9,10,11,12";
        let days: String = (1..=31).map(|d| d.to_string()).collect::<Vec<_>>().join(",");
        let file = |rule: &str| {
            let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
            for k in 0..10_000 {
                text.push_str(&format!(
                    "BEGIN:VEVENT\r\nUID:u{k}\r\nSUMMARY:x\r\nDTSTART:00010101T090000\r\nDTEND:00010101T100000\r\nRRULE:{rule}\r\nEND:VEVENT\r\n"
                ));
            }
            text.push_str("END:VCALENDAR\r\n");
            text
        };
        let day = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let zone = FixedZone(0);
        let quit = AtomicBool::new(false);
        for rule in [
            format!("FREQ=YEARLY;{months};BYMONTHDAY={days};UNTIL=20200101T000000Z"),
            format!("FREQ=MONTHLY;BYMONTHDAY={days};UNTIL=20200101T000000Z"),
            format!("FREQ=YEARLY;{months};BYMONTHDAY={days}"),
            format!("FREQ=MONTHLY;INTERVAL=1;BYMONTHDAY={days}"),
        ] {
            let text = file(&rule);
            let deadline = Duration::from_secs(8);
            let began = Instant::now();
            let got = parse_body(&text, day(2026, 1, 1), day(2027, 2, 5), &zone, &quit, deadline);
            let took = began.elapsed();
            // The parse either finishes or is stopped by the deadline (a loaded runner may be slow),
            // never by anything else; and it ends within the deadline plus a margin of 22 s (H18,
            // N7: not a tight 10 s). An ignored deadline fails here only if the parse is slow too.
            match got {
                Ok(_) => {}
                Err(Code::ParseTime) => assert!(took >= deadline, "{rule}: stopped early, after {took:?}"),
                Err(other) => panic!("{rule}: {other:?}"),
            }
            assert!(took < deadline + Duration::from_secs(22), "{took:?}: {rule}");
        }
    }

    #[test]
    fn feed_body_round_trip() {
        let f = FeedBody {
            sub_id: 7,
            url_hash: url_hash("https://cal.example/a.ics"),
            etag: "\"x\"".into(),
            last_modified: "Sun, 29 Nov 2026 10:00:00 GMT".into(),
            fetched_ms: 1_764_000_000_000,
            body: b"BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n".to_vec(),
        };
        let b = f.encode().unwrap();
        assert_eq!(&b[..8], &7u64.to_be_bytes());
        assert_eq!(FeedBody::decode(&b).unwrap(), f);
        assert!(FeedBody::decode(&b[..b.len() - 1]).is_err());
        let mut bad = f.clone();
        bad.etag = "\u{7f}".into();
        assert!(bad.encode().is_err());
    }

    #[test]
    fn raw_hosts() {
        assert_eq!(raw_host("https://u:p@Cal.Example:8443/x?y").as_deref(), Some("cal.example"));
        assert_eq!(raw_host("https://0x7f.1/x").as_deref(), Some("0x7f.1"));
        assert_eq!(raw_host("https://[::1]:9/x").as_deref(), Some("[::1]"));
    }

    /// Step 4, DEV-ICS-003: a redirect to an IP literal is one in every form a URL parser reads a
    /// host in, and a relative reference keeps the host as it was written.
    #[test]
    fn a_redirect_that_names_another_host_is_checked_as_that_host() {
        let start = |s: &str| target(Url::parse(s).unwrap(), raw_host(s)).unwrap();
        let from = start("https://cal.example/a/b.ics");
        let to = |loc: &str| redirected(&from, loc).map(|t| (t.host(), t.literal));
        for loc in [r"/\8.8.8.8/x", r"\\8.8.8.8/x", r"\/8.8.8.8/x", "//8.8.8.8/x", "https://8.8.8.8/x", " //8.8.8.8/x"] {
            assert_eq!(to(loc), Ok(("8.8.8.8".to_string(), true)), "{loc}");
        }
        for loc in ["/x", "x.ics", "?a=1", "./c/d"] {
            assert_eq!(to(loc), Ok(("cal.example".to_string(), false)), "{loc}");
        }
        assert_eq!(to(r"/\other.example/x"), Ok(("other.example".to_string(), false)));
        // A host written as a number stays a literal through a relative reference.
        assert_eq!(redirected(&start("https://0x7f.1/x"), "/y").map(|t| t.literal), Ok(true));
    }

    /// Step 1, DEV-NET-001: only `https`; userinfo becomes `Basic` for its origin.
    #[test]
    fn step_one() {
        let t = |s: &str| target(Url::parse(s).unwrap(), raw_host(s)).map(|t| (t.literal, t.loopback));
        assert_eq!(t("ftp://cal.example/x").err(), Some(Code::Insecure));
        assert_eq!(t("https://cal.example/x"), Ok((false, false)));
        assert_eq!(t("https://0x7f.1/x"), Ok((true, false)));
        #[cfg(not(feature = "test-trust"))]
        assert_eq!(t("http://127.0.0.1:9/x").err(), Some(Code::Insecure));
        #[cfg(feature = "test-trust")]
        assert_eq!(t("http://127.0.0.1:9/x"), Ok((true, true)));
        assert_eq!(t("http://cal.example/x").err(), Some(Code::Insecure));
        let u = Url::parse("https://me%40x:p%3Aw@cal.example/a").unwrap();
        let (o, h) = credential(&u).unwrap();
        assert_eq!(o, Url::parse("https://cal.example/").unwrap().origin());
        let want = base64::engine::general_purpose::STANDARD.encode(b"me@x:p:w");
        assert_eq!(h.as_str(), format!("Basic {want}"));
        assert!(credential(&Url::parse("https://cal.example/a").unwrap()).is_none());
        let wire = target(u, None).unwrap().wire();
        assert_eq!(wire.as_str(), "https://cal.example/a");
    }

    /// DEV-ICS-003: a literal or private host is refused before a connection.
    #[test]
    fn literal_hosts_are_refused_before_a_connection() {
        let cfg = Config::default();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let z = taskdeck_core::time::TableZone { initial: 0, transitions: Vec::new() };
        for u in ["https://10.0.0.1/a.ics", "https://0x7f.1/a.ics", "https://[fe80::1]/a.ics", "https://a.localhost/x"] {
            match fetch(&cfg, u, None, day, day, &z, &std::sync::atomic::AtomicBool::new(false)) {
                Got::Failed(c) => assert_eq!(c, Code::Address, "{u}"),
                Got::Parsed { .. } => panic!("{u} was fetched"),
            }
        }
        match fetch(&cfg, "http://cal.example/a.ics", None, day, day, &z, &std::sync::atomic::AtomicBool::new(false)) {
            Got::Failed(c) => assert_eq!(c, Code::Insecure),
            Got::Parsed { .. } => panic!("fetched"),
        }
    }
}

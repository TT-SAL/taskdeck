//! The fetchers (device.md §13): ICS feeds on `taskdeck-calendars` and the
//! weather on `taskdeck-weather`. Neither thread touches a file (§4.2,
//! DEV-THREAD-001): the sync thread hands each job what it needs from the
//! store and takes the results back through its input channel
//! (`fetchers.rs`). This module is the network half: the address guard
//! (`guard.rs`), one pinned `GET` (`get`), the ICS fetch of §13.1.2
//! (`ics.rs`) and the weather round of §13.2 (`weather.rs`).
//!
//! Every failure is a [`Code`] whose text is fixed (DEV-ICS-006):
//! subscription URLs are credentials, so no URL, host, header or library
//! message reaches an error, a log, a status or devicectl.

pub(crate) mod guard;
pub(crate) mod ics;
pub(crate) mod weather;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ureq::config::AutoHeaderValue;
use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver as UreqResolver};
use ureq::unversioned::transport::{Connector, NextTimeout, TcpConnector};

/// A failed fetch (device.md §13.1.2's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Code {
    Insecure,
    Address,
    Dns,
    Connect,
    Tls,
    Timeout,
    Redirects,
    Status(u16),
    TooLarge,
    /// The body is structurally not a calendar (`ics::parse`'s `Err`;
    /// fit.md x1-2).
    Parse,
    /// The parse ran past its deadline (`PARSE_TIME`) or the device was
    /// quitting; the feed keeps its earlier events (H17, review finding L5).
    ParseTime,
    Panic,
}

impl Code {
    /// The code of the catalogue (device.md §21).
    pub(crate) fn code(self) -> &'static str {
        match self {
            Code::Insecure => "device/insecure_url",
            Code::Address => "device/ics_address",
            Code::Dns => "device/ics_dns",
            Code::Connect => "device/ics_connect",
            Code::Tls => "device/ics_tls",
            Code::Timeout => "device/ics_timeout",
            Code::Redirects => "device/ics_redirects",
            Code::Status(_) => "device/ics_status",
            Code::TooLarge => "device/ics_too_large",
            Code::Parse => "device/ics_parse",
            Code::ParseTime => "device/ics_parse_time",
            Code::Panic => "device/ics_panic",
        }
    }

    /// The fixed `why` of §13.1.2 (DEV-ICS-006): nothing of the URL, the
    /// host, a header or a library message.
    pub(crate) fn why(self) -> String {
        match self {
            Code::Insecure => "the address is not https".into(),
            Code::Address => "that calendar's address is not allowed".into(),
            Code::Dns => "that calendar's host could not be found".into(),
            Code::Connect => "that calendar could not be reached".into(),
            Code::Tls => "that calendar's certificate was not accepted".into(),
            Code::Timeout => "that calendar took too long to answer".into(),
            Code::Redirects => "that calendar redirected too many times".into(),
            Code::Status(n) => format!("the calendar answered {n}"),
            Code::TooLarge => "that calendar is too large to read".into(),
            Code::Parse => "that calendar's file is not a calendar".into(),
            Code::ParseTime => "that calendar took too long to read; its earlier events are kept".into(),
            Code::Panic => "this calendar could not be read and was set aside".into(),
        }
    }
}

/// What the fetchers of one `open` share: the run's TLS configuration (the
/// relay's, DEV-NET-002), the resolver and the `test-trust` hooks.
#[derive(Clone, Default)]
pub(crate) struct Config {
    /// Whether the fetchers run: always in a release build; with
    /// `test-trust` only once devicectl set the hooks, and never in the
    /// crate's own unit tests, so that no test reaches the network
    /// (fit.md x1-4).
    pub(crate) on: bool,
    pub(crate) tls: Option<Arc<rustls::ClientConfig>>,
    pub(crate) resolver: guard::Resolver,
    /// `test-trust`: the Open-Meteo origin replaced by a loopback
    /// `host:port`, reached over `http` (fit.md x1-4).
    #[cfg(feature = "test-trust")]
    pub(crate) weather_origin: Option<String>,
    /// `test-trust`: the URL whose ICS parse panics (§11.1 item 8).
    #[cfg(feature = "test-trust")]
    pub(crate) panic_url: Option<String>,
}

/// The `test-trust` hooks devicectl sets before `open` (§11.1 item 8):
/// taken into the fetchers' [`Config`] by the next `open`.
#[cfg(feature = "test-trust")]
pub(crate) static TEST_HOOKS: std::sync::Mutex<Option<TestHooks>> = std::sync::Mutex::new(None);

/// The test hooks of the fetchers (device.md §11.1 item 8).
#[cfg(feature = "test-trust")]
#[derive(Clone, Debug, Default)]
pub struct TestHooks {
    /// The test resolver: names and the addresses they resolve to.
    pub resolve: Vec<(String, std::net::IpAddr)>,
    /// A loopback `host:port` that stands in for `api.open-meteo.com`.
    pub weather_origin: Option<String>,
    /// The ICS parse panics for this URL.
    pub panic_url: Option<String>,
}

/// Sets the fetchers' test hooks for the next `open` (device.md §11.1 item 8).
#[cfg(feature = "test-trust")]
pub fn set_test_hooks(h: TestHooks) {
    if let Ok(mut g) = TEST_HOOKS.lock() {
        *g = Some(h);
    }
}

impl Config {
    /// The configuration of one `open`: the TLS of `trust`, and with
    /// `test-trust` the hooks set before it.
    pub(crate) fn new(trust: &crate::TrustRoots) -> Config {
        #[allow(unused_mut)]
        let mut c = Config {
            on: cfg!(not(any(test, feature = "test-trust"))),
            tls: crate::net::tls::Tls::new(trust).map(|t| t.config),
            ..Config::default()
        };
        #[cfg(feature = "test-trust")]
        if let Some(h) = TEST_HOOKS.lock().ok().and_then(|g| g.clone()) {
            c.on = !cfg!(test);
            for (name, ip) in h.resolve {
                c.resolver.map.entry(name.to_ascii_lowercase()).or_default().push(ip);
            }
            c.weather_origin = h.weather_origin;
            c.panic_url = h.panic_url;
        }
        c
    }
}

/// A resolver that answers every name with the one address the guard
/// pinned (§13.1.4): `ureq` never resolves the name itself.
#[derive(Debug)]
struct Pinned(SocketAddr);

impl UreqResolver for Pinned {
    fn resolve(
        &self,
        _uri: &ureq::http::Uri,
        _config: &ureq::config::Config,
        _timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut v = self.empty();
        v.push(self.0);
        Ok(v)
    }
}

/// One request of a fetcher.
pub(crate) struct Get<'a> {
    /// The URL as sent: no userinfo; `http` only with `test-trust` on loopback.
    pub(crate) url: &'a str,
    pub(crate) addr: SocketAddr,
    pub(crate) user_agent: &'static str,
    /// `Accept`, when the request sends one.
    pub(crate) accept: Option<&'static str>,
    /// Further headers (validators, `Authorization`).
    pub(crate) headers: Vec<(&'static str, zeroize::Zeroizing<String>)>,
    /// The largest body read; one byte more is [`Code::TooLarge`].
    pub(crate) limit: u64,
    /// The end of the whole fetch.
    pub(crate) deadline: Instant,
}

/// An answer: the status, the headers a fetcher reads, and the body of a `200`.
pub(crate) struct Answer {
    pub(crate) status: u16,
    pub(crate) location: Option<String>,
    pub(crate) etag: Option<String>,
    pub(crate) last_modified: Option<String>,
    pub(crate) body: Vec<u8>,
}

/// A validator kept only when it is visible ASCII of at most 1,024 bytes
/// (device.md §6.4.10).
fn validator(v: Option<&ureq::http::HeaderValue>) -> Option<String> {
    let s = v?.to_str().ok()?;
    (!s.is_empty() && s.len() <= 1_024 && s.bytes().all(|b| (0x20..0x7f).contains(&b))).then(|| s.to_string())
}

fn classify(e: &ureq::Error) -> Code {
    match e {
        ureq::Error::Timeout(_) => Code::Timeout,
        ureq::Error::Io(io) if matches!(io.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) => {
            Code::Timeout
        }
        ureq::Error::Tls(_) => Code::Tls,
        ureq::Error::HostNotFound => Code::Dns,
        ureq::Error::BodyExceedsLimit(_) => Code::TooLarge,
        _ => Code::Connect,
    }
}

/// One `GET` to the pinned address, redirects off, no proxy, no cookies,
/// no `Referer` (DEV-NET-003, DEV-ICS-002), within the deadline. The body
/// is read only for a `200`: a `Content-Length` above `limit` and a body
/// longer than it are [`Code::TooLarge`].
pub(crate) fn get(tls: Option<&Arc<rustls::ClientConfig>>, g: &Get<'_>) -> Result<Answer, Code> {
    let left = g.deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(Code::Timeout);
    }
    let tls = tls.ok_or(Code::Tls)?;
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .max_redirects(0)
        .user_agent(g.user_agent)
        .accept(g.accept.map_or(AutoHeaderValue::None, |a| AutoHeaderValue::Provided(Arc::new(a.to_string()))))
        .accept_encoding("identity")
        .timeout_global(Some(left))
        .build();
    let connector = ().chain(TcpConnector::default()).chain(crate::net::tls::Connect { config: tls.clone() });
    let agent = ureq::Agent::with_parts(config, connector, Pinned(g.addr));
    let mut b = agent.get(g.url);
    for (k, v) in &g.headers {
        b = b.header(*k, v.as_str());
    }
    let mut resp = b.call().map_err(|e| classify(&e))?;
    let status = resp.status().as_u16();
    let h = resp.headers();
    let location = h.get("location").and_then(|v| v.to_str().ok()).map(str::to_string);
    let etag = validator(h.get("etag"));
    let last_modified = validator(h.get("last-modified"));
    let length = h.get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
    let mut body = Vec::new();
    if status == 200 {
        if length.is_some_and(|n| n > g.limit) {
            return Err(Code::TooLarge);
        }
        body = resp.body_mut().with_config().limit(g.limit).read_to_vec().map_err(|e| classify(&e))?;
    }
    Ok(Answer { status, location, etag, last_modified, body })
}

/// How long a weather request may take (device.md §13.2).
pub(crate) const WEATHER_TIMEOUT: Duration = Duration::from_millis(10_000);

#[cfg(test)]
mod tests {
    use super::*;

    /// DEV-ICS-006: every text is fixed; none names a host, a URL or a header.
    #[test]
    fn the_fixed_texts_dev_ics_006() {
        let all = [
            (Code::Insecure, "device/insecure_url", "the address is not https"),
            (Code::Address, "device/ics_address", "that calendar's address is not allowed"),
            (Code::Dns, "device/ics_dns", "that calendar's host could not be found"),
            (Code::Connect, "device/ics_connect", "that calendar could not be reached"),
            (Code::Tls, "device/ics_tls", "that calendar's certificate was not accepted"),
            (Code::Timeout, "device/ics_timeout", "that calendar took too long to answer"),
            (Code::Redirects, "device/ics_redirects", "that calendar redirected too many times"),
            (Code::Status(503), "device/ics_status", "the calendar answered 503"),
            (Code::TooLarge, "device/ics_too_large", "that calendar is too large to read"),
            (Code::Parse, "device/ics_parse", "that calendar's file is not a calendar"),
            (Code::ParseTime, "device/ics_parse_time", "that calendar took too long to read; its earlier events are kept"),
            (Code::Panic, "device/ics_panic", "this calendar could not be read and was set aside"),
        ];
        for (c, code, why) in all {
            assert_eq!(c.code(), code);
            assert_eq!(c.why(), why);
        }
    }

    #[test]
    fn validators_are_visible_ascii() {
        let hv = |s: &str| ureq::http::HeaderValue::from_str(s).unwrap();
        assert_eq!(validator(Some(&hv("\"abc\""))), Some("\"abc\"".into()));
        assert_eq!(validator(Some(&hv(&"a".repeat(1_025)))), None);
        assert_eq!(validator(None), None);
    }
}

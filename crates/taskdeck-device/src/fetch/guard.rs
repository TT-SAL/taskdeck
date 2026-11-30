//! The address guard of the fetchers (device.md §13.1.4, DEV-ICS-003): an
//! IP-literal host is refused; the host is resolved once with the
//! operating system's resolver (or, with `test-trust`, the test resolver of
//! §11.1 item 8); every address is checked after normalising IPv4-mapped
//! and IPv4-compatible IPv6; one refused address refuses the fetch; the
//! first allowed address is pinned, and the request connects only to it.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Instant;

use super::Code;

/// Most name lookups waiting on the operating system's resolver at once. A
/// lookup cannot be cancelled, so one that outlives its deadline keeps its
/// helper thread until the resolver answers; past this many, a new lookup is
/// refused as `Code::Dns` instead of starting another thread (H17, review
/// finding 28).
const LOOKUPS_MAX: usize = 8;
static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

/// How a host is resolved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Resolver {
    /// `test-trust` only: names the test resolver answers itself (§11.1
    /// item 8); every other name goes to the operating system.
    #[cfg(feature = "test-trust")]
    pub(crate) map: std::collections::BTreeMap<String, Vec<IpAddr>>,
}

/// The three loopback names of §11.1 item 1, which `test-trust` lets reach
/// loopback addresses (item 3).
#[cfg(feature = "test-trust")]
pub(crate) fn is_loopback_name(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "[::1]" | "::1" | "localhost")
}

/// Whether a host (as the `url` crate gives it, without port or brackets
/// for a domain) is an IP literal by §13.1.4: a bracketed IPv6 literal, a
/// last label of decimal digits or `0x`/`0X` and hexadecimal digits, or the
/// names `localhost` and `*.localhost`.
pub(crate) fn is_literal(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    if h.starts_with('[') || h.parse::<IpAddr>().is_ok() {
        return true;
    }
    let h = h.strip_suffix('.').unwrap_or(&h);
    if h == "localhost" || h.ends_with(".localhost") {
        return true;
    }
    let last = h.rsplit('.').next().unwrap_or("");
    if !last.is_empty() && last.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    if let Some(hex) = last.strip_prefix("0x")
        && hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return true;
    }
    false
}

/// An IPv4-mapped (`::ffff:0:0/96`), IPv4-translated (SIIT, `::ffff:0:0:0/96`)
/// or IPv4-compatible (`::/96`, except `::` and `::1`) IPv6 address as its
/// embedded IPv4 address (§13.1.4). The other forms that embed an IPv4
/// address (NAT64 `64:ff9b::/96` and `64:ff9b:1::/48`, 6to4 `2002::/16`,
/// Teredo `2001::/32`) lie wholly in `V6`'s refused ranges, so what they
/// embed is never looked at.
pub(crate) fn normalise(ip: IpAddr) -> IpAddr {
    let IpAddr::V6(v6) = ip else { return ip };
    let s = v6.segments();
    if (s[..5] == [0; 5] && s[5] == 0xffff) || (s[..4] == [0; 4] && s[4] == 0xffff && s[5] == 0) {
        return IpAddr::V4(Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
    }
    if s[..6] == [0; 6] && v6 != Ipv6Addr::UNSPECIFIED && v6 != Ipv6Addr::LOCALHOST {
        return IpAddr::V4(Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
    }
    ip
}

fn in_v4(a: Ipv4Addr, net: [u8; 4], bits: u32) -> bool {
    let mask = if bits == 0 { 0 } else { u32::MAX << (32 - bits) };
    (u32::from(a) & mask) == (u32::from(Ipv4Addr::from(net)) & mask)
}

fn in_v6(a: Ipv6Addr, net: [u16; 8], bits: u32) -> bool {
    let mask = if bits == 0 { 0 } else { u128::MAX << (128 - bits) };
    (u128::from(a) & mask) == (u128::from(Ipv6Addr::from(net)) & mask)
}

/// The refused IPv4 ranges of §13.1.4.
const V4: &[([u8; 4], u32)] = &[
    ([0, 0, 0, 0], 8),
    ([10, 0, 0, 0], 8),
    ([100, 64, 0, 0], 10),
    ([127, 0, 0, 0], 8),
    ([169, 254, 0, 0], 16),
    ([172, 16, 0, 0], 12),
    ([192, 0, 0, 0], 24),
    ([192, 0, 2, 0], 24),
    ([192, 88, 99, 0], 24),
    ([192, 168, 0, 0], 16),
    ([198, 18, 0, 0], 15),
    ([198, 51, 100, 0], 24),
    ([203, 0, 113, 0], 24),
    ([224, 0, 0, 0], 4),
    ([240, 0, 0, 0], 4),
];

/// The refused IPv6 ranges of §13.1.4.
const V6: &[([u16; 8], u32)] = &[
    ([0, 0, 0, 0, 0, 0, 0, 0], 128),
    ([0, 0, 0, 0, 0, 0, 0, 1], 128),
    ([0x64, 0xff9b, 0, 0, 0, 0, 0, 0], 96),
    ([0x64, 0xff9b, 1, 0, 0, 0, 0, 0], 48),
    ([0x100, 0, 0, 0, 0, 0, 0, 0], 64),
    ([0x2001, 0, 0, 0, 0, 0, 0, 0], 23),
    ([0x2001, 0xdb8, 0, 0, 0, 0, 0, 0], 32),
    ([0x2002, 0, 0, 0, 0, 0, 0, 0], 16),
    ([0xfc00, 0, 0, 0, 0, 0, 0, 0], 7),
    ([0xfe80, 0, 0, 0, 0, 0, 0, 0], 10),
    ([0xfec0, 0, 0, 0, 0, 0, 0, 0], 10),
    ([0xff00, 0, 0, 0, 0, 0, 0, 0], 8),
];

/// Whether an address lies in a refused range, after normalising (§13.1.4).
pub(crate) fn refused(ip: IpAddr) -> bool {
    match normalise(ip) {
        IpAddr::V4(a) => V4.iter().any(|(n, b)| in_v4(a, *n, *b)),
        IpAddr::V6(a) => V6.iter().any(|(n, b)| in_v6(a, *n, *b)),
    }
}

fn is_loopback(ip: IpAddr) -> bool {
    match normalise(ip) {
        IpAddr::V4(a) => a.is_loopback(),
        IpAddr::V6(a) => a.is_loopback(),
    }
}

/// `resolve(host, port)` on a helper thread, waited for until `deadline`: the
/// resolver of the operating system has no timeout of its own, and a name
/// server that never answers would hold the fetch (and the quit) for as long
/// as the system's own limit, outside the 20 s of §13.1.2 (H17, review
/// finding 28). A lookup past the deadline is `Code::Timeout`; its thread ends
/// when the resolver returns, and at most [`LOOKUPS_MAX`] are ever out.
fn lookup_by<F>(host: String, port: u16, deadline: Instant, resolve: F) -> Result<Vec<IpAddr>, Code>
where
    F: FnOnce(&String, u16) -> std::io::Result<Vec<IpAddr>> + Send + 'static,
{
    if LOOKUPS.fetch_add(1, Ordering::SeqCst) >= LOOKUPS_MAX {
        LOOKUPS.fetch_sub(1, Ordering::SeqCst);
        return Err(Code::Dns);
    }
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("td-dns".into()).spawn(move || {
        let found = resolve(&host, port);
        LOOKUPS.fetch_sub(1, Ordering::SeqCst);
        let _ = tx.send(found);
    });
    if spawned.is_err() {
        LOOKUPS.fetch_sub(1, Ordering::SeqCst);
        return Err(Code::Dns);
    }
    match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(Ok(found)) if !found.is_empty() => Ok(found),
        Ok(_) => Err(Code::Dns),
        Err(_) => Err(Code::Timeout),
    }
}

impl Resolver {
    /// The addresses of `host`, in resolver order.
    fn lookup(&self, host: &str, port: u16, deadline: Instant) -> Result<Vec<IpAddr>, Code> {
        #[cfg(feature = "test-trust")]
        if let Some(v) = self.map.get(&host.to_ascii_lowercase()) {
            return Ok(v.clone());
        }
        let bare = host.trim_start_matches('[').trim_end_matches(']').to_string();
        lookup_by(bare, port, deadline, |h, p| (h.as_str(), p).to_socket_addrs().map(|i| i.map(|a| a.ip()).collect()))
    }

    /// Steps 1 and 2 of §13.1.2 for one host as written: the literal
    /// check, one resolution, every address checked, the first allowed one
    /// pinned.
    pub(crate) fn pin(&self, host: &str, port: u16, deadline: Instant) -> Result<SocketAddr, Code> {
        #[cfg(feature = "test-trust")]
        let loopback_name = is_loopback_name(host);
        #[cfg(not(feature = "test-trust"))]
        let loopback_name = false;
        self.pin_checked(host, port, is_literal(host), loopback_name, deadline)
    }

    /// [`Resolver::pin`] with the literal check and the loopback name
    /// decided by the caller from the host as written (the `url` crate
    /// normalises `0x7f.1` to `127.0.0.1`, which must stay a literal).
    pub(crate) fn pin_checked(
        &self,
        host: &str,
        port: u16,
        literal: bool,
        loopback_name: bool,
        deadline: Instant,
    ) -> Result<SocketAddr, Code> {
        if literal && !loopback_name {
            return Err(Code::Address);
        }
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        let addrs = match bare.parse::<IpAddr>() {
            Ok(ip) => vec![ip],
            Err(_) => self.lookup(host, port, deadline)?,
        };
        let allowed = |ip: IpAddr| !refused(ip) || (loopback_name && is_loopback(ip));
        if addrs.iter().any(|ip| !allowed(*ip)) {
            return Err(Code::Address);
        }
        addrs.first().map(|ip| SocketAddr::new(*ip, port)).ok_or(Code::Dns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn soon() -> Instant {
        Instant::now() + std::time::Duration::from_secs(20)
    }

    /// H17 (review finding 28): a name server that does not answer holds the fetch only until its
    /// deadline, and the resolver's own thread is left to finish by itself.
    #[test]
    fn a_lookup_that_never_answers_stops_at_the_deadline() {
        let began = Instant::now();
        let got = lookup_by("slow.example".into(), 443, began + std::time::Duration::from_millis(150), |_, _| {
            std::thread::sleep(std::time::Duration::from_secs(2));
            Ok(vec![ip("8.8.8.8")])
        });
        assert_eq!(got, Err(Code::Timeout));
        assert!(began.elapsed() < std::time::Duration::from_secs(1), "{:?}", began.elapsed());
        // An answer in time is passed on, an empty or failed one is `Dns`.
        assert_eq!(lookup_by("fast.example".into(), 443, soon(), |_, _| Ok(vec![ip("8.8.4.4")])), Ok(vec![ip("8.8.4.4")]));
        assert_eq!(lookup_by("none.example".into(), 443, soon(), |_, _| Ok(Vec::new())), Err(Code::Dns));
        assert_eq!(
            lookup_by("bad.example".into(), 443, soon(), |_, _| Err(std::io::Error::other("no"))),
            Err(Code::Dns)
        );
    }

    /// DEV-ICS-003, §13.1.4 "The host": the literal forms.
    #[test]
    fn literal_hosts_dev_ics_003() {
        for h in ["[::1]", "[2001:db8::1]", "127.1", "2130706433", "0x7f.1", "0X7F.0x1", "1.2.3.4", "localhost", "LOCALHOST", "a.localhost", "x.y.localhost.", "10.0.0.1"] {
            assert!(is_literal(h), "{h} is a literal");
        }
        for h in ["example.com", "cal.example.org", "1.example", "0xg.com", "localhost.example", "a1", "x.0xab.com"] {
            assert!(!is_literal(h), "{h} is a name");
        }
    }

    /// §13.1.4: IPv4-mapped and -compatible IPv6 are checked as IPv4.
    #[test]
    fn mapped_and_compatible_are_normalised() {
        assert_eq!(normalise(ip("::ffff:10.0.0.1")), ip("10.0.0.1"));
        assert_eq!(normalise(ip("::10.0.0.1")), ip("10.0.0.1"));
        assert_eq!(normalise(ip("::1")), ip("::1"));
        assert_eq!(normalise(ip("::")), ip("::"));
        assert_eq!(normalise(ip("2606:4700::1")), ip("2606:4700::1"));
        assert!(refused(ip("::ffff:127.0.0.1")));
        assert!(refused(ip("::ffff:192.168.1.1")));
        assert!(refused(ip("::7f00:1")));
        assert!(!refused(ip("::ffff:8.8.8.8")));
    }

    /// H17 (review, unverified low 25): every IPv6 form that embeds an IPv4
    /// address is refused when that address is, and the SIIT form
    /// `::ffff:0:a.b.c.d` is read as the IPv4 address it carries.
    #[test]
    fn every_form_that_embeds_ipv4_is_checked_as_ipv4() {
        assert_eq!(normalise(ip("::ffff:0:10.0.0.1")), ip("10.0.0.1"));
        assert_eq!(normalise(ip("::ffff:0:8.8.8.8")), ip("8.8.8.8"));
        // Not SIIT: a non-zero fifth group or a zero sixth is another address.
        assert_eq!(normalise(ip("::1:ffff:0:8.8.8.8")), ip("::1:ffff:0:808:808"));
        for private in ["10.0.0.1", "127.0.0.1", "169.254.169.254", "192.168.1.1", "100.64.0.1", "172.16.0.1", "0.0.0.0"] {
            let a = |prefix: &str| ip(&format!("{prefix}{private}"));
            // mapped, SIIT, compatible
            for forms in ["::ffff:", "::ffff:0:", "::"] {
                assert!(refused(a(forms)), "{forms}{private} is refused");
            }
        }
        // The forms the table refuses whole, with a public address inside.
        for whole in ["64:ff9b::8.8.8.8", "64:ff9b:1::808:808", "64:ff9b:1:0:0:0:808:808", "2002:808:808::1", "2001:0:808:808::1", "2001:0:4136:e378:8000:63bf:f7f7:f7f7"] {
            assert!(refused(ip(whole)), "{whole} is refused");
        }
        // And a public IPv4 in the forms that are read through stays allowed.
        for public in ["::ffff:8.8.8.8", "::ffff:0:8.8.8.8", "::8.8.8.8"] {
            assert!(!refused(ip(public)), "{public} is allowed");
        }
    }

    /// DEV-ICS-003: every range of §13.1.4's table, at its edges.
    #[test]
    fn the_ranges_dev_ics_003() {
        let refused_v4 = [
            "0.0.0.0", "0.255.255.255", "10.0.0.0", "10.255.255.255", "100.64.0.0", "100.127.255.255", "127.0.0.1",
            "169.254.169.254", "172.16.0.0", "172.31.255.255", "192.0.0.1", "192.0.2.1", "192.88.99.1", "192.168.0.1",
            "198.18.0.0", "198.19.255.255", "198.51.100.7", "203.0.113.9", "224.0.0.1", "239.255.255.255",
            "240.0.0.1", "255.255.255.255",
        ];
        for a in refused_v4 {
            assert!(refused(ip(a)), "{a} is refused");
        }
        let allowed_v4 = ["1.1.1.1", "8.8.8.8", "100.63.255.255", "100.128.0.0", "172.15.255.255", "172.32.0.0", "192.0.1.1", "192.169.0.1", "198.17.255.255", "198.20.0.0", "223.255.255.255"];
        for a in allowed_v4 {
            assert!(!refused(ip(a)), "{a} is allowed");
        }
        let refused_v6 = [
            "::", "::1", "64:ff9b::1.2.3.4", "64:ff9b:1::1", "100::1", "2001::1", "2001:1ff:ffff::1", "2001:db8::1",
            "2002::1", "fc00::1", "fdff::1", "fe80::1", "febf::1", "fec0::1", "feff::1", "ff02::1",
        ];
        for a in refused_v6 {
            assert!(refused(ip(a)), "{a} is refused");
        }
        let allowed_v6 = ["2606:4700::1111", "2a00:1450::1", "2001:200::1", "64:ff9b:2::1", "100:0:0:1::1"];
        for a in allowed_v6 {
            assert!(!refused(ip(a)), "{a} is allowed");
        }
    }

    /// DEV-ICS-003: a literal host is refused before any resolution.
    #[test]
    fn a_literal_is_refused_unresolved() {
        let r = Resolver::default();
        assert_eq!(r.pin("10.0.0.1", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("[fe80::1]", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("a.localhost", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("0x7f.1", 443, soon()), Err(Code::Address));
    }

    /// DEV-ICS-003 with the test resolver: one refused address refuses the
    /// fetch; the first allowed one is pinned; loopback only for the loopback
    /// names (§11.1 items 1, 3, 8).
    #[cfg(feature = "test-trust")]
    #[test]
    fn mixed_answers_are_refused_dev_ics_003() {
        let mut r = Resolver::default();
        r.map.insert("mixed.example".into(), vec![ip("8.8.8.8"), ip("10.1.2.3")]);
        r.map.insert("mapped.example".into(), vec![ip("::ffff:169.254.169.254")]);
        r.map.insert("good.example".into(), vec![ip("8.8.4.4"), ip("1.1.1.1")]);
        r.map.insert("loop.example".into(), vec![ip("127.0.0.1")]);
        assert_eq!(r.pin("mixed.example", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("mapped.example", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("loop.example", 443, soon()), Err(Code::Address));
        assert_eq!(r.pin("good.example", 8443, soon()), Ok(SocketAddr::new(ip("8.8.4.4"), 8443)));
        assert_eq!(r.pin("127.0.0.1", 9, soon()), Ok(SocketAddr::new(ip("127.0.0.1"), 9)));
        assert_eq!(r.pin("[::1]", 9, soon()), Ok(SocketAddr::new(ip("::1"), 9)));
    }
}

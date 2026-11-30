//! What the two network threads share (device.md §4.2): the request budget
//! of §10.8, the backoff of §10.7, whether the socket is open, and the
//! session whose `Disconnected` has been delivered. Each part is a plain
//! state machine with the clock passed in, so its tests need no thread and
//! no sleep.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use taskdeck_seal::{Entropy, OsEntropy};

use super::{Back, Sink};

// ------------------------------------------------------------ the budget (§10.8)

/// Requests per UTC day of the device clock (DEV-BUDGET-001).
pub(crate) const DAY_MAX: u32 = 5_000;
/// Over the budget, one `Hello` per this many ms (relay.md §14.3).
pub(crate) const FREE_HELLO_MS: i64 = 900_000;
/// The count is written every this many requests (§10.8).
pub(crate) const STEP: u32 = 100;
/// `device.tdk`'s `requests.count` is at most this (§16).
pub(crate) const COUNT_MAX: u32 = 1_000_000;
const DAY_MS: i64 = 86_400_000;

pub(crate) fn utc_day(wall_ms: i64) -> i64 {
    wall_ms.div_euclid(DAY_MS)
}

/// "Next 00:00 UTC" (device.md §10.6).
pub(crate) fn next_midnight(wall_ms: i64) -> i64 {
    (utc_day(wall_ms) + 1) * DAY_MS
}

/// The client's request budget (relay.md §14.3, ruling S23).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Budget {
    day: i64,
    count: u32,
    /// The last `Hello` let through over the budget.
    free_hello: Option<i64>,
}

/// What [`Budget::admit`] decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Admit {
    /// Send; `persist` is the `(day, count)` to write when the count reached
    /// a multiple of 100 (§10.8).
    Send { persist: Option<(i64, u32)> },
    /// Do not send: over the budget until `until` (the next 00:00 UTC).
    Over { until: i64 },
}

impl Budget {
    fn roll(&mut self, wall_ms: i64) {
        let d = utc_day(wall_ms);
        if d != self.day {
            self.day = d;
            self.count = 0;
            self.free_hello = None;
        }
    }

    /// One request to the relay, `hello` when it is a `Hello`'s.
    pub(crate) fn admit(&mut self, wall_ms: i64, hello: bool) -> Admit {
        self.roll(wall_ms);
        if self.count >= DAY_MAX {
            if hello && self.free_hello.is_none_or(|t| wall_ms - t >= FREE_HELLO_MS) {
                self.free_hello = Some(wall_ms);
                return Admit::Send { persist: None };
            }
            return Admit::Over { until: next_midnight(wall_ms) };
        }
        self.count += 1;
        Admit::Send { persist: self.count.is_multiple_of(STEP).then_some((self.day, self.count)) }
    }

    /// Whether a `Hello` would be let through now (without counting it).
    pub(crate) fn hello_open(&mut self, wall_ms: i64) -> bool {
        self.roll(wall_ms);
        self.count < DAY_MAX || self.free_hello.is_none_or(|t| wall_ms - t >= FREE_HELLO_MS)
    }

    pub(crate) fn over(&mut self, wall_ms: i64) -> bool {
        self.roll(wall_ms);
        self.count >= DAY_MAX
    }

    /// Today's count.
    pub(crate) fn today(&mut self, wall_ms: i64) -> u32 {
        self.roll(wall_ms);
        self.count
    }

    /// `(utc_day, count)` for `device.tdk`.
    pub(crate) fn snapshot(&mut self, wall_ms: i64) -> (i64, u32) {
        self.roll(wall_ms);
        (self.day, self.count)
    }

    /// At `open` (and when an identity becomes active): a stored count of
    /// today starts the count at the stored value plus 100 (DEV-BUDGET-002);
    /// requests already counted in this process (a create, a join, before
    /// `device.tdk` existed) are kept when they are more (fit.md t1-1).
    pub(crate) fn load(&mut self, stored: Option<(u64, u32)>, wall_ms: i64) {
        self.roll(wall_ms);
        if let Some((day, count)) = stored
            && i64::try_from(day).is_ok_and(|d| d == self.day)
        {
            self.count = self.count.max(count.saturating_add(STEP).min(COUNT_MAX));
        }
    }
}

// ------------------------------------------------------------ the backoff (§10.7)

/// A session healthy this long after its welcome resets the failures.
pub(crate) const HEALTHY_MS: u64 = 60_000;
const WAIT_MIN: u64 = 1_000;
const WAIT_MAX: u64 = 60_000;

/// The bounds of the wait after the `k`-th consecutive failure (DEV-BACKOFF-001).
pub(crate) fn wait_bounds(k: u32) -> Option<(u64, u64)> {
    if k == 0 {
        return None;
    }
    let hi = WAIT_MIN.saturating_mul(1u64 << (k - 1).min(16)).min(WAIT_MAX);
    Some((WAIT_MIN, hi))
}

/// A uniform draw from the integers `lo..=hi` from `fill` (rejection
/// sampling, so no value is likelier than another); `hi` when `fill` fails.
pub(crate) fn draw(lo: u64, hi: u64, fill: &mut dyn FnMut(&mut [u8]) -> bool) -> u64 {
    let span = hi - lo + 1;
    let zone = u64::MAX - (u64::MAX % span);
    for _ in 0..64 {
        let mut b = [0u8; 8];
        if !fill(&mut b) {
            return hi;
        }
        let x = u64::from_be_bytes(b);
        if x < zone {
            return lo + x % span;
        }
    }
    hi
}

/// Where the jitter comes from: `OsEntropy` (DEV-GEN-003), or with
/// `test-trust` a seeded generator (§11.1 item 8).
pub(crate) enum Jitter {
    Os,
    #[cfg(feature = "test-trust")]
    #[allow(dead_code)]
    Seeded(u64),
}

impl Jitter {
    fn fill(&mut self, out: &mut [u8]) -> bool {
        match self {
            Jitter::Os => OsEntropy.fill(out).is_ok(),
            #[cfg(feature = "test-trust")]
            Jitter::Seeded(s) => {
                for chunk in out.chunks_mut(8) {
                    // splitmix64
                    *s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
                    let mut z = *s;
                    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                    z ^= z >> 31;
                    chunk.copy_from_slice(&z.to_be_bytes()[..chunk.len()]);
                }
                true
            }
        }
    }
}

/// The backoff of §10.7: consecutive failures, the skip of `notify_resume`,
/// and the session being judged.
#[derive(Debug, Default)]
pub(crate) struct Backoff {
    failures: u32,
    skip: bool,
    /// The session of the latest `Connect`: its generation and the
    /// `mono_ms` of its first welcome.
    session: Option<(u64, Option<u64>)>,
}

impl Backoff {
    /// At `open`, after a reset (a new identity): no failures, no session.
    pub(crate) fn reset(&mut self) {
        *self = Backoff::default();
    }

    /// `notify_resume`: the next wait is skipped once (DEV-BACKOFF-002).
    pub(crate) fn resume(&mut self) {
        self.skip = true;
    }

    /// A `Connect` of generation `conn`: the wait bounds before acting on
    /// it (`None`: none), the previous session judged first if it was not.
    pub(crate) fn connect(&mut self, conn: u64, mono_ms: u64) -> Option<(u64, u64)> {
        if let Some((c, _)) = self.session {
            self.ended(c, mono_ms);
        }
        self.session = Some((conn, None));
        if std::mem::take(&mut self.skip) {
            return None;
        }
        wait_bounds(self.failures)
    }

    /// The first welcome of session `conn`.
    pub(crate) fn welcome(&mut self, conn: u64, mono_ms: u64) {
        if let Some((c, w @ None)) = &mut self.session
            && *c == conn
        {
            *w = Some(mono_ms);
        }
    }

    /// Session `conn` ended: a failure when it had no welcome, or ended less
    /// than 60,000 ms after it; healthy otherwise (§10.7).
    pub(crate) fn ended(&mut self, conn: u64, mono_ms: u64) {
        match self.session {
            Some((c, welcome)) if c == conn => {
                self.session = None;
                match welcome {
                    Some(w) if mono_ms.saturating_sub(w) >= HEALTHY_MS => self.failures = 0,
                    _ => self.failures = self.failures.saturating_add(1),
                }
            }
            _ => {}
        }
    }

    /// Whether session `conn` has had its welcome.
    pub(crate) fn welcomed(&self, conn: u64) -> bool {
        matches!(self.session, Some((c, Some(_))) if c == conn)
    }

    /// Session `conn` ended by the device itself (a background run's fresh
    /// session, §10.9): neither a failure nor a healthy session.
    pub(crate) fn forget(&mut self, conn: u64) {
        if self.session.is_some_and(|(c, _)| c == conn) {
            self.session = None;
        }
    }

    #[cfg(test)]
    pub(crate) fn failures(&self) -> u32 {
        self.failures
    }
}

// ------------------------------------------------------------ the link

/// The state both network threads share, and the sink to the sync thread.
pub(crate) struct Link {
    sink: Sink,
    budget: Mutex<Budget>,
    backoff: Mutex<Backoff>,
    jitter: Mutex<Jitter>,
    socket_open: AtomicBool,
    /// An `Admin` request is out over HTTPS: the socket's events wait (fit.md t1-2).
    admin_busy: AtomicBool,
    /// The generation whose `Disconnected` was delivered (0: none); its
    /// later effects are not sent.
    dead: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match m.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    }
}

impl Link {
    pub(crate) fn new(sink: Sink) -> Link {
        Link {
            sink,
            budget: Mutex::new(Budget::default()),
            backoff: Mutex::new(Backoff::default()),
            jitter: Mutex::new(Jitter::Os),
            socket_open: AtomicBool::new(false),
            admin_busy: AtomicBool::new(false),
            dead: AtomicU64::new(0),
        }
    }

    /// Hands `b` to the sync thread; `false` when it is gone.
    pub(crate) fn send(&self, b: Back) -> bool {
        (self.sink)(b)
    }

    /// One request to the relay through the budget: `Err(until)` when it
    /// may not be sent; a count to persist goes to the sync thread.
    pub(crate) fn admit(&self, wall_ms: i64, hello: bool) -> Result<(), i64> {
        let a = lock(&self.budget).admit(wall_ms, hello);
        match a {
            Admit::Send { persist } => {
                if let Some((day, count)) = persist {
                    self.send(Back::Requests { day, count });
                }
                Ok(())
            }
            Admit::Over { until } => Err(until),
        }
    }

    pub(crate) fn budget(&self) -> std::sync::MutexGuard<'_, Budget> {
        lock(&self.budget)
    }

    pub(crate) fn backoff(&self) -> std::sync::MutexGuard<'_, Backoff> {
        lock(&self.backoff)
    }

    /// The wait before a `Connect` of `conn`, drawn now (DEV-BACKOFF-001).
    pub(crate) fn connect_wait(&self, conn: u64, mono_ms: u64) -> u64 {
        let bounds = self.backoff().connect(conn, mono_ms);
        match bounds {
            None => 0,
            Some((lo, hi)) => {
                let mut j = lock(&self.jitter);
                draw(lo, hi, &mut |b| j.fill(b))
            }
        }
    }

    /// A delay of `attempt` (1, 2, …) of a flow's own retry (create): the
    /// same full jitter as a `Connect` after that many failures.
    pub(crate) fn retry_wait(&self, attempt: u32) -> u64 {
        match wait_bounds(attempt) {
            None => 0,
            Some((lo, hi)) => {
                let mut j = lock(&self.jitter);
                draw(lo, hi, &mut |b| j.fill(b))
            }
        }
    }

    pub(crate) fn set_socket_open(&self, open: bool) {
        self.socket_open.store(open, Ordering::SeqCst);
    }

    pub(crate) fn socket_open(&self) -> bool {
        self.socket_open.load(Ordering::SeqCst)
    }

    /// While an `Admin` request is out over HTTPS, the socket holds its
    /// events, so that the answer reaches the engine before a push of the
    /// entries it stored, as it does over HTTPS alone (fit.md t1-2).
    pub(crate) fn set_admin_busy(&self, busy: bool) {
        self.admin_busy.store(busy, Ordering::SeqCst);
    }

    pub(crate) fn admin_busy(&self) -> bool {
        self.admin_busy.load(Ordering::SeqCst)
    }

    /// Session `conn` ended with a delivered `Disconnected` (or silently):
    /// its later effects are dropped and the backoff judges it.
    pub(crate) fn end(&self, conn: u64, mono_ms: u64) {
        self.dead.store(conn, Ordering::SeqCst);
        self.backoff().ended(conn, mono_ms);
    }

    /// Session `conn` ended by the device itself, not judged (§10.9).
    pub(crate) fn retire(&self, conn: u64) {
        self.dead.store(conn, Ordering::SeqCst);
        self.backoff().forget(conn);
    }

    pub(crate) fn is_dead(&self, conn: u64) -> bool {
        conn != 0 && self.dead.load(Ordering::SeqCst) == conn
    }

    pub(crate) fn clear_dead(&self) {
        self.dead.store(0, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400_000;
    /// 2026-11-29 12:00 UTC.
    const NOON: i64 = 20_421 * DAY + DAY / 2;

    /// DEV-BUDGET-001: the count runs per UTC day of the device clock and
    /// starts again at the next midnight.
    #[test]
    fn budget_counts_across_midnight() {
        let mut b = Budget::default();
        for _ in 0..250 {
            assert!(matches!(b.admit(NOON, false), Admit::Send { .. }));
        }
        assert_eq!(b.today(NOON), 250);
        let before = NOON - DAY / 2 + DAY - 1; // 23:59:59.999
        assert_eq!(b.today(before), 250);
        let after = before + 1; // 00:00 the next day
        assert_eq!(b.today(after), 0);
        assert!(matches!(b.admit(after, false), Admit::Send { persist: None }));
        assert_eq!(b.snapshot(after), (utc_day(after), 1));
    }

    /// §10.8: the count is handed over for `device.tdk` every 100 requests.
    #[test]
    fn budget_persists_every_hundred() {
        let mut b = Budget::default();
        let mut writes = Vec::new();
        for _ in 0..350 {
            if let Admit::Send { persist: Some(p) } = b.admit(NOON, false) {
                writes.push(p);
            }
        }
        let d = utc_day(NOON);
        assert_eq!(writes, vec![(d, 100), (d, 200), (d, 300)]);
    }

    /// DEV-BUDGET-002: at `open` on the same UTC day the count starts at the
    /// stored value plus 100; another day's count is not carried.
    #[test]
    fn budget_load_adds_a_hundred() {
        let d = utc_day(NOON) as u64;
        let mut b = Budget::default();
        b.load(Some((d, 1_234)), NOON);
        assert_eq!(b.today(NOON), 1_334);
        let mut b = Budget::default();
        b.load(Some((d - 1, 4_900)), NOON);
        assert_eq!(b.today(NOON), 0);
        // Requests counted before the identity existed are kept when more.
        let mut b = Budget::default();
        for _ in 0..500 {
            b.admit(NOON, false);
        }
        b.load(Some((d, 100)), NOON);
        assert_eq!(b.today(NOON), 500);
        b.load(None, NOON);
        assert_eq!(b.today(NOON), 500);
    }

    /// DEV-BUDGET-001: at 5,000 nothing is sent but one `Hello` per
    /// 900,000 ms, until the next 00:00 UTC, when the count starts again.
    #[test]
    fn budget_over_allows_one_hello_per_quarter_hour() {
        let mut b = Budget::default();
        for _ in 0..DAY_MAX {
            assert!(matches!(b.admit(NOON, false), Admit::Send { .. }));
        }
        let midnight = next_midnight(NOON);
        assert_eq!(b.admit(NOON, false), Admit::Over { until: midnight });
        assert!(b.over(NOON));
        assert!(b.hello_open(NOON));
        assert_eq!(b.admit(NOON, true), Admit::Send { persist: None });
        assert!(!b.hello_open(NOON + 1));
        assert_eq!(b.admit(NOON + 1, true), Admit::Over { until: midnight });
        assert_eq!(b.admit(NOON + FREE_HELLO_MS - 1, true), Admit::Over { until: midnight });
        assert_eq!(b.admit(NOON + FREE_HELLO_MS, true), Admit::Send { persist: None });
        assert_eq!(b.admit(NOON + FREE_HELLO_MS, false), Admit::Over { until: midnight });
        assert_eq!(b.today(NOON + FREE_HELLO_MS), DAY_MAX);
        // The reset at the next midnight.
        assert_eq!(b.admit(midnight, false), Admit::Send { persist: None });
        assert_eq!(b.today(midnight), 1);
        assert!(!b.over(midnight));
    }

    /// DEV-BACKOFF-001: 1,000 to min(60,000, 1,000 × 2^(k − 1)) ms.
    #[test]
    fn backoff_bounds() {
        assert_eq!(wait_bounds(0), None);
        assert_eq!(wait_bounds(1), Some((1_000, 1_000)));
        assert_eq!(wait_bounds(2), Some((1_000, 2_000)));
        assert_eq!(wait_bounds(6), Some((1_000, 32_000)));
        assert_eq!(wait_bounds(7), Some((1_000, 60_000)));
        assert_eq!(wait_bounds(40), Some((1_000, 60_000)));
    }

    /// The draw is uniform over the integers of its bounds and stays inside them.
    #[test]
    fn draw_stays_in_bounds() {
        let mut state = 7u64;
        let mut fill = |b: &mut [u8]| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            b.copy_from_slice(&state.to_be_bytes()[..b.len()]);
            true
        };
        let (mut lo_seen, mut hi_seen) = (false, false);
        for _ in 0..20_000 {
            let x = draw(1_000, 1_003, &mut fill);
            assert!((1_000..=1_003).contains(&x));
            lo_seen |= x == 1_000;
            hi_seen |= x == 1_003;
        }
        assert!(lo_seen && hi_seen);
        assert_eq!(draw(1_000, 60_000, &mut |_| false), 60_000, "no entropy: the longest wait");
        assert_eq!(draw(5, 5, &mut |_| true), 5);
    }

    /// DEV-BACKOFF-002: failures count up; a session open 60,000 ms past
    /// its welcome resets them; `resume` skips exactly one wait.
    #[test]
    fn backoff_failures_and_health() {
        let mut b = Backoff::default();
        assert_eq!(b.connect(1, 0), None, "no wait for the first Connect after open");
        b.ended(1, 10);
        assert_eq!(b.failures(), 1, "ended without a welcome");
        assert_eq!(b.connect(2, 20), Some((1_000, 1_000)));
        b.welcome(2, 1_000);
        b.ended(2, 1_000 + HEALTHY_MS - 1);
        assert_eq!(b.failures(), 2, "ended less than 60,000 ms after its welcome");
        assert_eq!(b.connect(3, 70_000), Some((1_000, 2_000)));
        b.resume();
        // The resume is consumed by the next Connect only.
        b.ended(3, 70_001);
        assert_eq!(b.connect(4, 70_002), None);
        b.ended(4, 70_003);
        assert_eq!(b.connect(5, 70_004), Some((1_000, 8_000)));
        b.welcome(5, 80_000);
        b.welcome(5, 130_000); // only the first welcome counts
        b.ended(5, 80_000 + HEALTHY_MS);
        assert_eq!(b.failures(), 0, "a healthy session");
        assert_eq!(b.connect(6, 200_000), None);
        // A Connect while a session is still being judged ends it first.
        assert_eq!(b.connect(7, 200_001), Some((1_000, 1_000)));
        b.ended(6, 300_000); // not the current session: nothing
        assert_eq!(b.failures(), 1);
        b.reset();
        assert_eq!(b.connect(8, 0), None, "no wait after a reset");
    }

    /// §10.9: a session the device ends itself for a background run is
    /// neither a failure nor a healthy session.
    #[test]
    fn backoff_forgets_a_retired_session() {
        let mut b = Backoff::default();
        assert_eq!(b.connect(1, 0), None);
        assert!(!b.welcomed(1), "no welcome yet");
        b.welcome(1, 10);
        assert!(b.welcomed(1) && !b.welcomed(2));
        b.forget(1);
        assert_eq!(b.failures(), 0, "not a failure");
        assert_eq!(b.connect(2, 20), None, "no wait after it");
    }

    /// §11.1 item 8: the seeded jitter repeats.
    #[cfg(feature = "test-trust")]
    #[test]
    fn seeded_jitter_repeats() {
        let (mut a, mut b) = (Jitter::Seeded(42), Jitter::Seeded(42));
        let xs: Vec<u64> = (0..8).map(|_| draw(1_000, 60_000, &mut |x| a.fill(x))).collect();
        let ys: Vec<u64> = (0..8).map(|_| draw(1_000, 60_000, &mut |x| b.fill(x))).collect();
        assert_eq!(xs, ys);
        assert!(xs.iter().all(|x| (1_000..=60_000).contains(x)));
    }
}

//! The fetchers on the sync thread's side (device.md §13): the cadence of
//! §13.1.1 and §13.2, the jobs handed to `taskdeck-calendars` and
//! `taskdeck-weather` (which do no file I/O, §4.2), and what the sync thread
//! does with their results (§13.1.3): the overlay adopted, `overlay.tdk` (or
//! `subscribed_cache.json`) written when its digest changed, the feed body
//! files, the last good fetch per subscription, the quarantine, the feed's
//! own name adopted once, and the weather report kept with its place.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use taskdeck_core::board::{BoardData, Subscription};
use taskdeck_core::intent::Intent;
use taskdeck_core::overlay::{Covered, FetchOutcome, FetchStatus, Gathered, Overlay, OverlayEvent};
use taskdeck_core::time::Instant;

use crate::fetch::ics::{self, FeedBody, Got};
use crate::fetch::weather::{self, Stored};
use crate::fetch::{Code, Config};
use crate::runtime::{Clock, DeviceZone, Msg, Runtime};
use crate::store::DeviceSettings;
use crate::WeatherSource;

/// Every 600,000 ms (§13.1.1, §13.2).
pub(crate) const REFRESH_MS: u64 = 600_000;
/// Android in a background run: the calendars when older than six hours.
const CAL_STALE_MS: i64 = 21_600_000;
/// Android in a background run: the weather when older than an hour.
const WX_STALE_MS: i64 = 3_600_000;
/// The window (§13.1.1: `WINDOW_BACK_DAYS`, `WINDOW_FORWARD_DAYS`).
const WINDOW_BACK_DAYS: i64 = 60;
const WINDOW_FORWARD_DAYS: i64 = 400;
/// `added_here`, `named`, `quarantined`: at most 20 each (§16).
const IDS_MAX: usize = 20;
/// A rename's name: at most 200 scalars (§13.1.3).
const NAME_MAX: usize = 200;

/// One subscription of a round.
pub(crate) struct SubJob {
    id: u64,
    url: String,
    cached: Option<FeedBody>,
}

/// A round of the calendars thread: the enabled subscriptions not set
/// aside, ascending id; those set aside keep their events (`keep`).
pub(crate) struct CalJob {
    subs: Vec<SubJob>,
    keep: Vec<u64>,
    previous: Overlay,
    zone: Arc<DeviceZone>,
}

/// One subscription's result.
pub(crate) struct SubDone {
    id: u64,
    url_hash: [u8; 32],
    ok: bool,
    code: Option<Code>,
    /// After a `200`: the body file to write.
    fresh: Option<FeedBody>,
}

/// A round's result: the new overlay, as today's `fetch_all` builds it.
pub(crate) struct RoundDone {
    overlay: Overlay,
    subs: Vec<SubDone>,
}

/// A weather round's place and, when one attempt succeeded, the report.
pub(crate) struct WxJob {
    source: WeatherSource,
    lat: i32,
    lon: i32,
}

pub(crate) struct WxDone {
    source: WeatherSource,
    lat: i32,
    lon: i32,
    report: Option<taskdeck_core::weather::Report>,
}

/// A fetcher thread's result on the sync thread's channel.
pub(crate) enum FetchDone {
    Round(Box<RoundDone>),
    Weather(Box<WxDone>),
}

struct Worker<J> {
    tx: Sender<Option<J>>,
    join: std::thread::JoinHandle<()>,
}

/// The fetchers' state on the sync thread.
pub(crate) struct Fetchers {
    cfg: Arc<Config>,
    stop: Arc<AtomicBool>,
    cal: Option<Worker<CalJob>>,
    wx: Option<Worker<WxJob>>,
    cal_busy: bool,
    wx_busy: bool,
    /// The monotonic time of the next round (§13.1.1, §13.2).
    cal_next: u64,
    wx_next: u64,
    /// The enabled set and URLs of the last round started.
    cal_key: Option<Vec<(u64, String)>>,
    /// The place of the last weather round started.
    wx_key: Option<(WeatherSource, i32, i32)>,
    /// The wall time of the last calendars round (Android's background rule).
    cal_last_ms: Option<i64>,
    /// The last good fetch per subscription (§13.1.2 step 8), wall ms.
    pub(crate) last_good: BTreeMap<u64, i64>,
    /// The URL hash of each feed body file there is.
    feeds: BTreeMap<u64, [u8; 32]>,
    /// The last report (`weather.tdk`, or memory in local-only mode).
    pub(crate) weather: Option<Stored>,
    /// The board version the overlay last followed (DEV-ICS-010).
    followed: Option<(bool, u64)>,
}

impl Fetchers {
    pub(crate) fn new(cfg: Config) -> Fetchers {
        Fetchers {
            cfg: Arc::new(cfg),
            stop: Arc::new(AtomicBool::new(false)),
            cal: None,
            wx: None,
            cal_busy: false,
            wx_busy: false,
            cal_next: 0,
            wx_next: 0,
            cal_key: None,
            wx_key: None,
            cal_last_ms: None,
            last_good: BTreeMap::new(),
            feeds: BTreeMap::new(),
            weather: None,
            followed: None,
        }
    }

    /// A data folder's kept state: the last good fetches from its feed
    /// body files and its weather report (§13.1.2 step 8, §13.2).
    pub(crate) fn load(&mut self, feeds: &[(u64, [u8; 32], i64)], weather: Option<Stored>) {
        self.last_good = feeds.iter().map(|(id, _, ms)| (*id, *ms)).collect();
        self.feeds = feeds.iter().map(|(id, h, _)| (*id, *h)).collect();
        self.cal_last_ms = self.last_good.values().copied().max();
        if weather.is_some() {
            self.weather = weather;
        }
        self.cal_key = None;
        self.followed = None;
    }
}

// ---------------------------------------------------------------- the threads

/// The calendars thread (§4.2 `taskdeck-calendars`): one round at a time.
fn calendars(cfg: Arc<Config>, clock: Clock, stop: Arc<AtomicBool>, rx: Receiver<Option<CalJob>>, tx: Sender<Msg>) {
    while let Ok(Some(job)) = rx.recv() {
        let done = round(&cfg, &clock, &stop, job);
        if stop.load(Ordering::Relaxed) || tx.send(Msg::Fetch(FetchDone::Round(Box::new(done)))).is_err() {
            break;
        }
    }
}

/// The weather thread (§4.2 `taskdeck-weather`): up to 3 attempts a round,
/// waiting 1, 2 and 4 s after failures (today's `get_weather`); a stop
/// ends a wait at once.
fn weather_thread(cfg: Arc<Config>, rx: Receiver<Option<WxJob>>, tx: Sender<Msg>) {
    while let Ok(Some(job)) = rx.recv() {
        let mut report = None;
        for wait in [1u64, 2, 4] {
            if let Ok(r) = weather::once(&cfg, job.lat, job.lon) {
                report = Some(r);
                break;
            }
            match rx.recv_timeout(Duration::from_secs(wait)) {
                Ok(None) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(Some(_)) | Err(RecvTimeoutError::Timeout) => {}
            }
        }
        let done = WxDone { source: job.source, lat: job.lat, lon: job.lon, report };
        if tx.send(Msg::Fetch(FetchDone::Weather(Box::new(done)))).is_err() {
            break;
        }
    }
}

/// `FetchStatus.at`: the device clock at the zone's offset of that instant
/// (§13.1.2 step 8).
fn at_of(wall_ms: i64, zone: &dyn taskdeck_core::time::Zone) -> chrono::DateTime<chrono::FixedOffset> {
    use chrono::Offset as _;
    let t = Instant::from_at_ms(wall_ms).unwrap_or(Instant::MIN);
    let off = chrono::FixedOffset::east_opt(zone.offset_at(t)).unwrap_or_else(|| chrono::Utc.fix());
    t.to_chrono().with_timezone(&off)
}

/// Characters a calendar server puts between a course and its room
/// (today's `TRAILING_SEPARATORS`, subscriptions.rs).
const TRAILING_SEPARATORS: &str = "-\u{2013}\u{2014},\u{00b7}|@:;/\u{2022}";

/// Today's `without_repeated_location` (subscriptions.rs): the room taken
/// off the end of the summary when the feed says it twice.
pub(crate) fn without_repeated_location(summary: &str, location: &str) -> String {
    let summary = summary.trim();
    let location = location.trim();
    if location.chars().count() < 2 {
        return summary.to_string();
    }
    let Some((cut, _)) = summary.char_indices().rev().nth(location.chars().count() - 1) else {
        return summary.to_string();
    };
    if summary[cut..].to_lowercase() != location.to_lowercase() {
        return summary.to_string();
    }
    let kept = summary[..cut].trim_end_matches(|c: char| c.is_whitespace() || TRAILING_SEPARATORS.contains(c));
    if kept.is_empty() { summary.to_string() } else { kept.to_string() }
}

/// One round, as today's `fetch_all` (subscriptions.rs:593-639): every
/// subscription in turn; a failure keeps its previous events.
fn round(cfg: &Config, clock: &Clock, stop: &AtomicBool, job: CalJob) -> RoundDone {
    round_with(clock, stop, job, |s, from, until, zone| ics::fetch(cfg, &s.url, s.cached.as_ref(), from, until, zone, stop))
}

/// [`round`] with the fetch of one subscription given (its tests give the
/// answers).
fn round_with(
    clock: &Clock,
    stop: &AtomicBool,
    job: CalJob,
    mut fetch: impl FnMut(&SubJob, chrono::NaiveDate, chrono::NaiveDate, &dyn taskdeck_core::time::Zone) -> Got,
) -> RoundDone {
    let zone = job.zone.zone();
    let today = at_of(clock.wall_ms(), zone).date_naive();
    let from = today.checked_sub_signed(chrono::TimeDelta::days(WINDOW_BACK_DAYS)).unwrap_or(today);
    let until = today.checked_add_signed(chrono::TimeDelta::days(WINDOW_FORWARD_DAYS)).unwrap_or(today);
    let mut gathered = Gathered::default();
    let mut status = Vec::new();
    let mut subs = Vec::new();
    let mut read_something = false;
    let previous_of = |id: u64| job.previous.events.iter().filter(move |e| e.subscription == id).cloned();
    for id in &job.keep {
        gathered.add(previous_of(*id).collect());
        if let Some(s) = job.previous.status_for(*id) {
            status.push(s.clone());
        }
    }
    for s in job.subs {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let got = fetch(&s, from, until, zone);
        // A parse the quit flag stopped is not a result: nothing of it is recorded.
        if stop.load(Ordering::Relaxed) && matches!(got, Got::Failed(Code::ParseTime)) {
            break;
        }
        let wall = clock.wall_ms();
        let url_hash = ics::url_hash(&s.url);
        let at = at_of(wall, zone);
        let outcome = match got {
            Got::Parsed { parsed, fresh } => {
                read_something = true;
                let count = parsed.occurrences.len();
                let events = parsed.occurrences.into_iter().map(|o| OverlayEvent {
                    subscription: s.id,
                    day: o.day,
                    start: o.start,
                    end: o.end,
                    all_day: o.all_day,
                    free: o.free,
                    summary: without_repeated_location(&o.name, &o.location),
                    location: o.location,
                    description: o.description,
                });
                gathered.add(events.collect());
                let fresh = fresh.map(|(etag, lm, body)| FeedBody {
                    sub_id: s.id,
                    url_hash,
                    etag: etag.unwrap_or_default(),
                    last_modified: lm.unwrap_or_default(),
                    fetched_ms: wall,
                    body,
                });
                subs.push(SubDone { id: s.id, url_hash, ok: true, code: None, fresh });
                FetchOutcome::Ok { events: count, problems: parsed.problems, title: parsed.name }
            }
            Got::Failed(code) => {
                gathered.add(previous_of(s.id).collect());
                subs.push(SubDone { id: s.id, url_hash, ok: false, code: Some(code), fresh: None });
                FetchOutcome::Failed { why: code.why() }
            }
        };
        status.push(FetchStatus { subscription: s.id, at, outcome });
    }
    let covers = if read_something { Some(Covered { from, until }) } else { job.previous.covers };
    status.sort_by_key(|s| s.subscription);
    RoundDone { overlay: gathered.sealed(status).covering(covers), subs }
}

// ---------------------------------------------------------------- settings

fn ids(s: &DeviceSettings, key: &str) -> Vec<u64> {
    s.other.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

fn set_ids(s: &mut DeviceSettings, key: &str, mut v: Vec<u64>) {
    v.sort_unstable();
    v.dedup();
    v.truncate(IDS_MAX);
    if v.is_empty() {
        s.other.remove(key);
    } else {
        s.other.insert(key.into(), Value::Array(v.into_iter().map(Value::from).collect()));
    }
}

fn quarantined(s: &DeviceSettings) -> Vec<(u64, [u8; 32])> {
    let Some(a) = s.other.get("quarantined").and_then(Value::as_array) else { return Vec::new() };
    a.iter()
        .filter_map(|q| {
            let id = q.get("id")?.as_u64()?;
            let h = crate::strict_json::hex_exact::<32>(q.get("url_hash")?.as_str()?)?;
            Some((id, h))
        })
        .collect()
}

fn set_quarantined(s: &mut DeviceSettings, mut v: Vec<(u64, [u8; 32])>) {
    v.sort_by_key(|(id, _)| *id);
    v.dedup_by_key(|(id, _)| *id);
    v.truncate(IDS_MAX);
    if v.is_empty() {
        s.other.remove("quarantined");
    } else {
        let a = v.into_iter().map(|(id, h)| json!({"id": id, "url_hash": crate::strict_json::hex(&h)})).collect();
        s.other.insert("quarantined".into(), Value::Array(a));
    }
}

/// A feed's title as a subscription name (§13.1.3): trimmed, control
/// characters removed, at most 200 scalars.
pub(crate) fn clean_name(title: &str) -> String {
    let t: String = title.chars().filter(|c| !matches!(*c as u32, 0x00..=0x1f | 0x7f..=0x9f)).collect();
    t.trim().chars().take(NAME_MAX).collect::<String>().trim().to_string()
}

// ---------------------------------------------------------------- the sync thread's side

impl Runtime {
    /// The board the fetchers follow: the engine's pending view (synced)
    /// or the local board.
    fn fetch_board(&self) -> Option<&BoardData> {
        match (&self.synced, &self.plain) {
            (Some(s), _) => Some(s.engine.view()),
            (None, Some(p)) => Some(&p.board),
            _ => None,
        }
    }

    fn fetch_settings(&self) -> Option<&DeviceSettings> {
        match (&self.synced, &self.plain) {
            (Some(s), _) => Some(s.store.settings()),
            (None, Some(p)) => Some(&p.settings),
            _ => None,
        }
    }

    fn fetch_put_settings(&mut self, settings: DeviceSettings) {
        let _ = match (self.synced.as_mut(), self.plain.as_mut()) {
            (Some(s), _) => s.store.write_settings(settings),
            (None, Some(p)) => p.write_settings(settings),
            _ => return,
        };
    }

    pub(crate) fn overlay_now(&self) -> Option<&Overlay> {
        match (&self.synced, &self.plain) {
            (Some(s), _) => Some(&s.overlay),
            (None, Some(p)) => Some(&p.overlay),
            _ => None,
        }
    }

    /// Replaces the overlay; writes its file when `write` (§13.1.3).
    fn put_overlay(&mut self, o: Overlay, write: bool) {
        match (self.synced.as_mut(), self.plain.as_mut()) {
            (Some(s), _) => {
                s.overlay = o;
                if write {
                    let _ = s.store.write_overlay(&s.overlay);
                }
            }
            (None, Some(p)) => {
                p.overlay = o;
                if write {
                    let _ = p.write_overlay();
                }
            }
            _ => return,
        }
        self.dirty.overlay = true;
    }

    fn read_feed(&self, id: u64) -> Option<FeedBody> {
        match (&self.synced, &self.plain) {
            (Some(s), _) => s.store.read_feed(id),
            (None, Some(p)) => p.read_feed(id),
            _ => None,
        }
    }

    fn write_feed(&mut self, f: &FeedBody) {
        let _ = match (self.synced.as_mut(), self.plain.as_mut()) {
            (Some(s), _) => s.store.write_feed(f),
            (None, Some(p)) => p.write_feed(f),
            _ => Ok(()),
        };
    }

    fn remove_feed(&mut self, id: u64) {
        let _ = match (self.synced.as_mut(), self.plain.as_mut()) {
            (Some(s), _) => s.store.remove_feed(id),
            (None, Some(p)) => p.remove_feed(id),
            _ => Ok(()),
        };
    }

    /// Whether this device fetches now (§13.1.1, §13.2): desktops always;
    /// Android in the foreground, and in a background run when the last
    /// result is older than `stale_ms`.
    fn may_fetch(&self, last_ms: Option<i64>, stale_ms: i64) -> bool {
        if self.desktop || self.foreground {
            return true;
        }
        self.background_run && last_ms.is_none_or(|t| self.clock.wall_ms().saturating_sub(t) > stale_ms)
    }

    /// The weather's place (§13.2): the phone's own place when chosen,
    /// else the board's home.
    fn weather_place_now(&self) -> Option<(WeatherSource, i32, i32)> {
        let board = self.fetch_board()?;
        let mut p = crate::Published::empty(self.mode, self.zone.clone());
        if let Some(s) = self.fetch_settings() {
            crate::draft::settings_into(&mut p, s);
        }
        Some(match p.weather_place {
            (WeatherSource::Own, Some(h)) => (WeatherSource::Own, h.lat, h.lon),
            _ => (WeatherSource::Home, board.home.lat, board.home.lon),
        })
    }

    /// The earliest monotonic time a round may start, for the loop's wait:
    /// none while a round runs, while this device may not fetch (Android out
    /// of the foreground), or when there is nothing to fetch.
    pub(crate) fn fetch_next_due(&self) -> Option<u64> {
        if !self.fetch.cfg.on || self.exiting() {
            return None;
        }
        let board = self.fetch_board()?;
        let mut t = None::<u64>;
        let any = board.subscriptions.iter().any(|s| s.enabled);
        if !self.fetch.cal_busy && any && self.may_fetch(self.fetch.cal_last_ms, CAL_STALE_MS) {
            t = Some(self.fetch.cal_next);
        }
        let last = self.fetch.weather.as_ref().map(|w| w.fetched_ms);
        if !self.fetch.wx_busy && self.may_fetch(last, WX_STALE_MS) {
            t = Some(t.map_or(self.fetch.wx_next, |x| x.min(self.fetch.wx_next)));
        }
        t
    }

    /// `fetch_now` (devicectl, §19.2): both threads fetch at once.
    #[cfg(feature = "test-trust")]
    pub(crate) fn fetch_now(&mut self) {
        let now = self.clock.mono_ms();
        self.fetch.cal_next = now;
        self.fetch.wx_next = now;
    }

    /// Starts the rounds that are due (§13.1.1, §13.2); `true` when one started.
    pub(crate) fn fetch_due(&mut self) -> bool {
        if !self.fetch.cfg.on || self.exiting() {
            return false;
        }
        self.start_calendars() | self.start_weather()
    }

    fn start_calendars(&mut self) -> bool {
        if self.fetch.cal_busy {
            return false;
        }
        let Some(board) = self.fetch_board() else { return false };
        let mut key: Vec<(u64, String)> =
            board.subscriptions.iter().filter(|s| s.enabled).map(|s| (s.id, s.url.clone())).collect();
        // One at a time in ascending id (§13.1.1).
        key.sort_by_key(|(id, _)| *id);
        let changed = self.fetch.cal_key.as_ref() != Some(&key);
        if key.is_empty() {
            self.fetch.cal_key = Some(key);
            return false;
        }
        let now = self.clock.mono_ms();
        if !(changed || now >= self.fetch.cal_next) || !self.may_fetch(self.fetch.cal_last_ms, CAL_STALE_MS) {
            return false;
        }
        let q = self.fetch_settings().map(quarantined).unwrap_or_default();
        let (mut subs, mut keep) = (Vec::new(), Vec::new());
        for (id, url) in &key {
            if q.contains(&(*id, ics::url_hash(url))) {
                keep.push(*id);
            } else {
                subs.push(SubJob { id: *id, url: url.clone(), cached: self.read_feed(*id) });
            }
        }
        self.fetch.cal_key = Some(key);
        self.fetch.cal_next = now.saturating_add(REFRESH_MS);
        if subs.is_empty() {
            return false;
        }
        let previous = self.overlay_now().cloned().unwrap_or_default();
        let job = CalJob { subs, keep, previous, zone: self.zone.clone() };
        if self.fetch.cal.is_none() {
            let Some(tx) = self.sync_sender() else { return false };
            let (jtx, jrx) = std::sync::mpsc::channel();
            let (cfg, clock, stop) = (self.fetch.cfg.clone(), self.clock.clone(), self.fetch.stop.clone());
            let spawned = std::thread::Builder::new()
                .name("taskdeck-calendars".into())
                .spawn(move || calendars(cfg, clock, stop, jrx, tx));
            match spawned {
                Ok(join) => self.fetch.cal = Some(Worker { tx: jtx, join }),
                Err(_) => return false,
            }
        }
        if self.fetch.cal.as_ref().is_some_and(|w| w.tx.send(Some(job)).is_ok()) {
            self.fetch.cal_busy = true;
            true
        } else {
            false
        }
    }

    fn start_weather(&mut self) -> bool {
        if self.fetch.wx_busy {
            return false;
        }
        let Some(place) = self.weather_place_now() else { return false };
        let now = self.clock.mono_ms();
        let changed = self.fetch.wx_key != Some(place);
        let last = self.fetch.weather.as_ref().map(|w| w.fetched_ms);
        if !(changed || now >= self.fetch.wx_next) || !self.may_fetch(last, WX_STALE_MS) {
            return false;
        }
        if self.fetch.wx.is_none() {
            let Some(tx) = self.sync_sender() else { return false };
            let (jtx, jrx) = std::sync::mpsc::channel();
            let cfg = self.fetch.cfg.clone();
            let spawned = std::thread::Builder::new().name("taskdeck-weather".into()).spawn(move || weather_thread(cfg, jrx, tx));
            match spawned {
                Ok(join) => self.fetch.wx = Some(Worker { tx: jtx, join }),
                Err(_) => return false,
            }
        }
        let (source, lat, lon) = place;
        self.fetch.wx_key = Some(place);
        self.fetch.wx_next = now.saturating_add(REFRESH_MS);
        if self.fetch.wx.as_ref().is_some_and(|w| w.tx.send(Some(WxJob { source, lat, lon })).is_ok()) {
            self.fetch.wx_busy = true;
            true
        } else {
            false
        }
    }

    /// A fetcher's result (§13.1.3, §13.2 "Result").
    pub(crate) fn fetch_done(&mut self, d: FetchDone) {
        match d {
            FetchDone::Round(r) => self.round_done(*r),
            FetchDone::Weather(w) => self.weather_done(*w),
        }
    }

    fn round_done(&mut self, r: RoundDone) {
        self.fetch.cal_busy = false;
        let wall = self.clock.wall_ms();
        self.fetch.cal_last_ms = Some(wall);
        let Some(mut settings) = self.fetch_settings().cloned() else { return };
        let before = settings.clone();
        let mut q = quarantined(&settings);
        let added = ids(&settings, "added_here");
        let mut named = ids(&settings, "named");
        let board: Vec<Subscription> = self.fetch_board().map(|b| b.subscriptions.clone()).unwrap_or_default();
        let mut renames = Vec::new();
        for s in &r.subs {
            // A result for a subscription that is gone or has another URL now
            // is not this subscription's (the board moved during the round).
            let Some(sub) = board.iter().find(|b| b.id == s.id && ics::url_hash(&b.url) == s.url_hash) else { continue };
            if s.ok {
                self.fetch.last_good.insert(s.id, wall);
                if let Some(f) = &s.fresh {
                    self.write_feed(f);
                    self.fetch.feeds.insert(f.sub_id, f.url_hash);
                }
                if added.contains(&s.id) && !named.contains(&s.id) {
                    // DEV-ICS-008: once, by the device that added it.
                    named.push(s.id);
                    let title = match r.overlay.status_for(s.id).map(|st| &st.outcome) {
                        Some(FetchOutcome::Ok { title: Some(t), .. }) => clean_name(t),
                        _ => String::new(),
                    };
                    if taskdeck_core::overlay::is_unnamed(sub) && !title.is_empty() && title != sub.name {
                        renames.push((s.id, title));
                    }
                }
            }
            if s.code == Some(Code::Panic) {
                // DEV-ICS-009: set aside until its URL changes, it is
                // disabled and enabled again, or it is removed.
                q.retain(|(id, _)| *id != s.id);
                q.push((s.id, s.url_hash));
            }
        }
        set_quarantined(&mut settings, q);
        set_ids(&mut settings, "named", named);
        if settings != before {
            self.fetch_put_settings(settings);
        }
        // §13.1.3: adopt as today's `adopt_overlay`, then keep only what the
        // board still has enabled (the board may have moved meanwhile).
        let mut fresh = r.overlay;
        let enabled: Vec<u64> = board.iter().filter(|s| s.enabled).map(|s| s.id).collect();
        fresh.events.retain(|e| enabled.contains(&e.subscription));
        fresh.status.retain(|s| enabled.contains(&s.subscription));
        let old = self.overlay_now().cloned().unwrap_or_default();
        if old.digest() == fresh.digest() {
            let mut kept = old;
            kept.status = fresh.status;
            kept.covers = fresh.covers;
            self.put_overlay(kept, false);
        } else {
            self.put_overlay(fresh, true);
        }
        for (id, name) in renames {
            self.submit(&Intent::RenameSubscription { id, name }, false, false, Box::new(|_| {}));
        }
    }

    fn weather_done(&mut self, w: WxDone) {
        self.fetch.wx_busy = false;
        // DEV-WX-003: a failed round keeps the last report.
        let Some(mut report) = w.report else { return };
        let fetched_ms = self.clock.wall_ms();
        report.fetched_at = u64::try_from(fetched_ms / 1_000).unwrap_or(0);
        let stored = Stored { fetched_ms, source: w.source, lat: w.lat, lon: w.lon, report: Arc::new(report) };
        if let Some(s) = self.synced.as_mut() {
            let _ = s.store.write_weather(&stored);
        }
        self.fetch.weather = Some(stored);
        self.dirty.weather = true;
    }

    /// After each turn (DEV-ICS-010, §7.5, §13.1.3): when the board moved,
    /// the events and statuses of subscriptions gone or disabled are
    /// dropped, the feed body files of subscriptions gone or with another
    /// URL removed, and the quarantine records cleared that no longer stand.
    pub(crate) fn follow_board(&mut self) {
        if self.local_busy() {
            return;
        }
        let version = (self.synced.is_some(), match (&self.synced, &self.plain) {
            (Some(s), _) => s.engine.view_version(),
            (None, Some(p)) => p.version(),
            _ => return,
        });
        if self.fetch.followed == Some(version) {
            return;
        }
        let Some(board) = self.fetch_board() else { return };
        let subs: Vec<(u64, bool, [u8; 32])> =
            board.subscriptions.iter().map(|s| (s.id, s.enabled, ics::url_hash(&s.url))).collect();
        self.fetch.followed = Some(version);
        let enabled = |id: u64| subs.iter().any(|(i, e, _)| *i == id && *e);
        if let Some(o) = self.overlay_now() {
            let mut n = o.clone();
            n.events.retain(|e| enabled(e.subscription));
            n.status.retain(|s| enabled(s.subscription));
            if n != *o {
                self.put_overlay(n, true);
            }
        }
        let feeds: Vec<(u64, [u8; 32])> = self.feed_index();
        for (id, hash) in feeds {
            if !subs.iter().any(|(i, _, h)| *i == id && *h == hash) {
                self.remove_feed(id);
                self.fetch.feeds.remove(&id);
                self.fetch.last_good.remove(&id);
            }
        }
        self.fetch.last_good.retain(|id, _| subs.iter().any(|(i, _, _)| i == id));
        if let Some(mut settings) = self.fetch_settings().cloned() {
            let before = settings.clone();
            let mut q = quarantined(&settings);
            q.retain(|(id, h)| subs.iter().any(|(i, e, hh)| i == id && *e && hh == h));
            set_quarantined(&mut settings, q);
            let on_board = |v: Vec<u64>| v.into_iter().filter(|id| subs.iter().any(|(i, _, _)| i == id)).collect();
            let a = on_board(ids(&settings, "added_here"));
            set_ids(&mut settings, "added_here", a);
            let n = on_board(ids(&settings, "named"));
            set_ids(&mut settings, "named", n);
            if settings != before {
                self.fetch_put_settings(settings);
            }
        }
    }

    /// The feed body files there are: their ids and URL hashes.
    fn feed_index(&self) -> Vec<(u64, [u8; 32])> {
        self.fetch.feeds.iter().map(|(id, h)| (*id, *h)).collect()
    }

    /// A subscription this device's `add_subscription` created (§13.1.3
    /// `added_here`, from its `Enqueued` reply or the local-only apply).
    pub(crate) fn added_here(&mut self, id: u64) {
        let Some(mut settings) = self.fetch_settings().cloned() else { return };
        let mut v = ids(&settings, "added_here");
        if v.contains(&id) {
            return;
        }
        v.push(id);
        set_ids(&mut settings, "added_here", v);
        self.fetch_put_settings(settings);
    }

    /// At shutdown (DEV-THREAD-003): both threads told to stop and joined.
    pub(crate) fn fetch_stop(&mut self) {
        self.fetch.stop.store(true, Ordering::Relaxed);
        if let Some(w) = self.fetch.cal.take() {
            let _ = w.tx.send(None);
            let _ = w.join.join();
        }
        if let Some(w) = self.fetch.wx.take() {
            let _ = w.tx.send(None);
            let _ = w.join.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §13.1.3: a title cleaned as a name.
    #[test]
    fn names_are_cleaned_dev_ics_008() {
        assert_eq!(clean_name("  Team\u{0007} cal\u{0085}endar \n"), "Team calendar");
        assert_eq!(clean_name(&"é".repeat(250)).chars().count(), 200);
        assert_eq!(clean_name("\u{0001}\u{009f}"), "");
    }

    #[test]
    fn repeated_locations_as_today() {
        assert_eq!(without_repeated_location("MS-C1350, Luento - L01 - U4 NORDEA - U142", "U4 NORDEA - U142"), "MS-C1350, Luento - L01");
        assert_eq!(without_repeated_location("U142", "U142"), "U142");
        assert_eq!(without_repeated_location("Lunch", ""), "Lunch");
    }

    fn test_clock() -> Clock {
        #[cfg(feature = "test-trust")]
        return Clock::new(None);
        #[cfg(not(feature = "test-trust"))]
        Clock::new()
    }

    fn job(subs: &[u64], previous: Overlay) -> CalJob {
        CalJob {
            subs: subs.iter().map(|id| SubJob { id: *id, url: format!("https://cal{id}.example/a.ics"), cached: None }).collect(),
            keep: Vec::new(),
            previous,
            zone: Arc::new(DeviceZone::Table(taskdeck_core::time::TableZone::new(0, Vec::new()).expect("a zone"))),
        }
    }

    fn occurrences(count: usize, name: &str) -> taskdeck_core::ics::Parsed {
        let day = chrono::NaiveDate::from_ymd_opt(2026, 9, 10).unwrap();
        taskdeck_core::ics::Parsed {
            occurrences: (0..count)
                .map(|k| taskdeck_core::ics::Occurrence {
                    day: day + chrono::TimeDelta::days((k / 20) as i64),
                    start: (k % 20) as i32 * 60,
                    end: (k % 20) as i32 * 60 + 30,
                    all_day: false,
                    free: false,
                    name: format!("{name}{k}"),
                    location: String::new(),
                    description: String::new(),
                })
                .collect(),
            name: None,
            problems: Vec::new(),
        }
    }

    /// H17 (review finding M5): a feed with thousands of occurrences, subscribed before the
    /// others, used to fill the overlay's cap and push them out while its own status read `Ok`
    /// with the count before the cut.
    #[test]
    fn a_big_feed_does_not_push_the_later_calendars_out_and_says_what_it_lost() {
        let clock = test_clock();
        let got = |s: &SubJob, _: chrono::NaiveDate, _: chrono::NaiveDate, _: &dyn taskdeck_core::time::Zone| Got::Parsed {
            parsed: match s.id {
                1 => occurrences(7_000, "big"),
                2 => occurrences(30, "mine"),
                _ => occurrences(5, "other"),
            },
            fresh: None,
        };
        let done = round_with(&clock, &AtomicBool::new(false), job(&[1, 2, 3], Overlay::default()), got);
        let per = |id: u64| done.overlay.events.iter().filter(|e| e.subscription == id).count();
        assert_eq!((per(2), per(3)), (30, 5), "the later calendars are all there");
        assert_eq!(per(1), taskdeck_core::overlay::EVENTS_MAX - 35);
        assert!(done.overlay.is_cut(), "so Reflow will not plan over what is hidden");
        match done.overlay.status_for(1).map(|s| &s.outcome) {
            Some(FetchOutcome::Ok { events, problems, .. }) => {
                assert_eq!(*events, per(1), "the count is what is shown");
                assert!(problems.iter().any(|p| p.starts_with(taskdeck_core::overlay::CUT_NOTE)), "{problems:?}");
            }
            other => panic!("{other:?}"),
        }
        for id in [2, 3] {
            assert!(matches!(done.overlay.status_for(id).map(|s| &s.outcome), Some(FetchOutcome::Ok { problems, .. }) if problems.is_empty()));
        }
    }

    /// H17 (review finding L5): a feed whose parse ran out of time keeps its earlier events and
    /// has a status line; one the quit flag stopped records nothing.
    #[test]
    fn a_parse_that_ran_out_of_time_keeps_the_earlier_events_and_says_so() {
        let clock = test_clock();
        let first = round_with(&clock, &AtomicBool::new(false), job(&[1], Overlay::default()), |_, _, _, _| Got::Parsed {
            parsed: occurrences(4, "kept"),
            fresh: None,
        });
        let timed_out = |_: &SubJob, _: chrono::NaiveDate, _: chrono::NaiveDate, _: &dyn taskdeck_core::time::Zone| Got::Failed(Code::ParseTime);
        let second = round_with(&clock, &AtomicBool::new(false), job(&[1], first.overlay.clone()), timed_out);
        assert_eq!(second.overlay.events, first.overlay.events, "the earlier events stay");
        match second.overlay.status_for(1).map(|s| &s.outcome) {
            Some(FetchOutcome::Failed { why }) => assert_eq!(why, "that calendar took too long to read; its earlier events are kept"),
            other => panic!("{other:?}"),
        }
        assert_eq!(second.subs[0].code, Some(Code::ParseTime));
        // A stop of the quit flag mid-parse records nothing.
        let quit = AtomicBool::new(true);
        let third = round_with(&clock, &quit, job(&[1], first.overlay.clone()), timed_out);
        assert!(third.subs.is_empty());
    }

    #[test]
    fn id_lists_are_canonical() {
        let mut s = DeviceSettings::new("d");
        set_ids(&mut s, "named", vec![5, 3, 5]);
        assert_eq!(ids(&s, "named"), vec![3, 5]);
        set_ids(&mut s, "named", vec![]);
        assert!(!s.other.contains_key("named"));
        set_quarantined(&mut s, vec![(9, [1; 32]), (2, [2; 32])]);
        assert_eq!(quarantined(&s), vec![(2, [2; 32]), (9, [1; 32])]);
        assert!(s.to_bytes().is_ok());
    }
}

//! The fetchers (device.md §13; milestone M3), one test per flow, against
//! the harness's loopback server (`harness/feeds.rs`): a subscription added
//! on a desk fills its overlay and a paired laptop fetches the same feed
//! itself; a redirect chain of three is followed and a fourth refused; a
//! name the test resolver maps to a private address is refused without a
//! connection, and no failure text carries any part of a URL; an oversized
//! body is refused; the weather reaches `weather()`, and a failed round
//! keeps it with its age.

use crate::first_sync::{converged, restart, settle, settle_both, start, synced, text};
use crate::harness::{Ctl, CtlOptions, FeedServer, Reply, Source, Standby};
use crate::operations::pair;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How long a fetch may take in real time.
const FETCH: Duration = Duration::from_secs(60);

/// A calendar named `name` with one event today at 10:00 UTC.
fn calendar(name: &str, summary: &str) -> String {
    let d = chrono::Utc::now().date_naive().format("%Y%m%d");
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//e2e//EN\r\nX-WR-CALNAME:{name}\r\nBEGIN:VEVENT\r\nUID:1@e2e\r\n\
         DTSTAMP:20260101T000000Z\r\nDTSTART:{d}T100000Z\r\nDTEND:{d}T110000Z\r\nSUMMARY:{summary}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

/// A local-only device (no board on a relay) with the fetchers' hooks.
fn local(dir: &std::path::Path, name: &str, extra: &[&str]) -> Ctl {
    let mut o = CtlOptions::in_dir(dir, name);
    o.extra_args = extra.iter().map(|s| s.to_string()).collect();
    Ctl::start(o)
}

fn add_subscription(dev: &mut Ctl, name: &str, url: &str) -> u64 {
    let r = dev.submit(json!({"op": "add_subscription", "name": name, "url": url}));
    r["reply"]["id"].as_u64().unwrap_or_else(|| panic!("an id: {r}"))
}

/// Waits until `done` accepts the `overlay` answer.
fn overlay_until(dev: &mut Ctl, what: &str, mut done: impl FnMut(&Value) -> bool) -> Value {
    let end = Instant::now() + FETCH;
    loop {
        let o = dev.call_ok("overlay", json!({}));
        if done(&o) {
            return o;
        }
        assert!(Instant::now() < end, "{what}: not reached; last {o}\n{}", dev.context());
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn events_of(o: &Value, sub: u64) -> Vec<String> {
    o["overlay"]["events"]
        .as_array()
        .map(|a| a.iter().filter(|e| e["subscription"] == json!(sub)).filter_map(|e| e["summary"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn status_of(o: &Value, sub: u64) -> Value {
    o["overlay"]["status"]
        .as_array()
        .and_then(|a| a.iter().find(|s| s["subscription"] == json!(sub)).cloned())
        .unwrap_or(Value::Null)
}

fn why(o: &Value, sub: u64) -> String {
    let s = status_of(o, sub);
    if s["outcome"]["state"] != json!("failed") {
        return String::new();
    }
    s["outcome"]["why"].as_str().unwrap_or("").to_string()
}

/// DEV-ICS-001, -002, -005, -008, -011; §13.1.3: the desk fetches the feed,
/// adopts its name once, sends the validators of its cached body and keeps
/// its events through a `304`; the paired laptop fetches the same feed
/// itself, and the relay holds no blob.
#[test]
fn a_feed_on_the_desk_and_the_laptop() {
    let standby = Standby::start();
    let feeds = FeedServer::start();
    feeds.route("/team.ics", Reply { etag: Some("\"v1\"".into()), ..Reply::ok(calendar("Team", "Standup")) });
    let dir = tempfile::tempdir().unwrap();
    let mut desk = local(dir.path(), "desk", &[]);
    desk.create(standby.url(), standby.create_secret(), Source::Empty, "desk");
    let sheet = desk.sheet();
    desk.confirm_sheet(&sheet.sheet);
    desk.finish_create();
    settle(&mut desk, 30_000, "genesis", |s, _| synced(s, None));

    // The name `name_from_url` gives (the host): the device adopts the feed's own.
    let sub = add_subscription(&mut desk, "127.0.0.1", &feeds.url("/team.ics"));
    let o = overlay_until(&mut desk, "the desk's overlay", |o| events_of(o, sub) == ["Standup"]);
    assert!(o["fetched"].as_array().is_some_and(|f| f.iter().any(|x| x[0] == json!(sub))), "the last good fetch: {o}");
    settle(&mut desk, 1_000, "the rename", |s, b| synced(s, None) && b.contains("\"Team\""));
    let first = feeds.seen_at("/team.ics");
    assert_eq!(first.len(), 1, "one request: {first:?}");
    let r = &first[0];
    assert_eq!(r.header("user-agent"), Some("TaskDeck-Calendar/1"));
    assert_eq!(r.header("accept"), Some("text/calendar, text/plain;q=0.9, */*;q=0.5"));
    assert_eq!(r.header("accept-encoding"), Some("identity"));
    for h in ["referer", "cookie", "if-none-match", "if-modified-since", "authorization"] {
        assert_eq!(r.header(h), None, "{h} on the first request: {r:?}");
    }

    // The second round sends the cached body's validator; a `304` keeps the events.
    desk.clock_advance(1_000);
    let before = feeds.seen_at("/team.ics").len();
    desk.call_ok("fetch_now", json!({}));
    let end = Instant::now() + FETCH;
    while feeds.seen_at("/team.ics").len() == before {
        assert!(Instant::now() < end, "no second request\n{}", desk.context());
        std::thread::sleep(Duration::from_millis(50));
    }
    let second = feeds.seen_at("/team.ics").pop().unwrap();
    assert_eq!(second.header("if-none-match"), Some("\"v1\""), "{second:?}");
    std::thread::sleep(Duration::from_millis(300));
    let o = desk.call_ok("overlay", json!({}));
    assert_eq!(events_of(&o, sub), ["Standup"], "kept through the 304: {o}");

    // The laptop joins and fetches the feed itself: the feed's bytes never
    // cross the relay, only the subscription does.
    let asked = feeds.seen_at("/team.ics").len();
    let mut laptop = start(dir.path(), "laptop");
    pair(&mut desk, &mut laptop, "laptop");
    settle_both(&mut desk, &mut laptop, 30_000, "the laptop joined", |a, _, b, _| converged(a, b));
    let o = overlay_until(&mut laptop, "the laptop's overlay", |o| events_of(o, sub) == ["Standup"]);
    assert_eq!(why(&o, sub), "");
    let all = feeds.seen_at("/team.ics");
    assert!(all.len() > asked, "the laptop asked the feed itself: {all:?}");
    // DEV-ICS-008: only the desk renamed it, once; the board holds the feed's name.
    let board = text(&laptop.board().canonical);
    assert!(board.contains("\"name\":\"Team\""), "the feed's name on the board: {board}");

    // DEV-ICS-010: disabled on the laptop, its events leave both overlays.
    laptop.submit(json!({"op": "set_subscription_enabled", "id": sub, "enabled": false}));
    let off = |b: &str| b.contains("\"enabled\":false");
    settle_both(&mut desk, &mut laptop, 1_000, "the disable", |a, ba, b, bb| converged(a, b) && off(ba) && off(bb));
    for dev in [&mut laptop, &mut desk] {
        let o = overlay_until(dev, "dropped", |o| events_of(o, sub).is_empty());
        assert!(status_of(&o, sub).is_null(), "{o}");
    }
    assert_eq!(laptop.shutdown(), 0);
    assert_eq!(desk.shutdown(), 0);
}

/// DEV-ICS-001, DEV-ICS-002: three redirects are followed by hand (relative
/// and absolute `Location`s), a fourth is `device/ics_redirects`; the target
/// after a fourth is never asked.
#[test]
fn three_redirects_and_not_four() {
    let feeds = FeedServer::start();
    let abs = format!("http://127.0.0.1:{}/a3", feeds.port());
    feeds.route("/a1", Reply::redirect(302, "/a2?step=2"));
    feeds.route("/a2", Reply::redirect(301, &abs));
    feeds.route("/a3", Reply::redirect(307, "a4"));
    feeds.route("/a4", Reply::ok(calendar("Chain", "Followed")));
    feeds.route("/b1", Reply::redirect(302, "/b2"));
    feeds.route("/b2", Reply::redirect(303, "/b3"));
    feeds.route("/b3", Reply::redirect(308, "/b4"));
    feeds.route("/b4", Reply::redirect(302, "/b5"));
    feeds.route("/b5", Reply::ok(calendar("Too far", "Never")));
    let dir = tempfile::tempdir().unwrap();
    let mut dev = local(dir.path(), "desk", &[]);
    let a = add_subscription(&mut dev, "a", &format!("{}?secret=1", feeds.url("/a1")));
    let b = add_subscription(&mut dev, "b", &feeds.url("/b1"));
    let o = overlay_until(&mut dev, "both done", |o| !status_of(o, a).is_null() && !status_of(o, b).is_null());
    assert_eq!(events_of(&o, a), ["Followed"], "{o}");
    assert_eq!(why(&o, b), "that calendar redirected too many times", "{o}");
    assert!(feeds.seen_at("/b5").is_empty(), "the fourth redirect was not followed");
    assert_eq!(feeds.seen_at("/b4").len(), 1);
    // DEV-ICS-002: a hop carries none of the previous URL's query.
    let hop = &feeds.seen_at("/a4")[0];
    assert_eq!(hop.query, "", "{hop:?}");
    assert_eq!(feeds.seen_at("/a2")[0].query, "step=2");
    assert!(feeds.seen().iter().all(|s| s.header("referer").is_none()));
    assert_eq!(dev.shutdown(), 0);
}

/// DEV-ICS-003, DEV-ICS-006: a name the test resolver maps to a private
/// address is refused without a connection; failures from URLs that carry
/// a marker in host, path, query and userinfo leave the marker nowhere in
/// what the facade publishes or devicectl prints.
#[test]
fn private_addresses_and_secret_urls() {
    let feeds = FeedServer::start();
    feeds.route("/m4rk3r/cal.ics", Reply::status(500));
    let dir = tempfile::tempdir().unwrap();
    let mut dev = local(
        dir.path(),
        "desk",
        &["--resolve", "private.example=127.0.0.1", "--resolve", "inner.example=10.1.2.3", "--resolve", "m4rk3r.example=192.168.7.7"],
    );
    let p = feeds.port();
    let private = add_subscription(&mut dev, "p", &format!("https://private.example:{p}/cal.ics"));
    let inner = add_subscription(&mut dev, "i", "https://inner.example/cal.ics");
    let secret_host = add_subscription(&mut dev, "s", &format!("https://m4rk3r:m4rk3r@m4rk3r.example:{p}/m4rk3r?m4rk3r=m4rk3r"));
    let unknown = add_subscription(&mut dev, "u", "https://m4rk3r.invalid/m4rk3r?k=m4rk3r");
    let failing = add_subscription(&mut dev, "f", &format!("https://u:m4rk3r@127.0.0.1:{p}/m4rk3r/cal.ics?t=m4rk3r"));
    let all = [private, inner, secret_host, unknown, failing];
    let o = overlay_until(&mut dev, "all failed", |o| all.iter().all(|s| !why(o, *s).is_empty()));
    assert_eq!(why(&o, private), "that calendar's address is not allowed");
    assert_eq!(why(&o, inner), "that calendar's address is not allowed");
    assert_eq!(why(&o, secret_host), "that calendar's address is not allowed");
    assert_eq!(why(&o, unknown), "that calendar's host could not be found");
    assert_eq!(why(&o, failing), "the calendar answered 500");
    // Only the failing feed on a loopback name was connected to.
    assert_eq!(feeds.connections(), 1, "{:?}", feeds.seen());
    // The userinfo went as `Basic` to its own origin, not in the URL.
    let hit = &feeds.seen_at("/m4rk3r/cal.ics")[0];
    assert!(hit.header("authorization").is_some_and(|a| a.starts_with("Basic ")));
    let shown = format!("{o}{}{}", dev.status(), dev.call_ok("weather", json!({})));
    assert!(!shown.contains("m4rk3r"), "the marker leaked: {shown}");
    assert_eq!(dev.shutdown(), 0);
    let stderr = std::fs::read_to_string(dir.path().join("desk").join("stderr.log")).unwrap_or_default();
    assert!(!stderr.contains("m4rk3r"), "the marker reached stderr: {stderr}");
}

/// DEV-ICS-004: a `Content-Length` above 8,388,608 and a body longer than
/// that are `device/ics_too_large`; a subscription's previous events stay.
#[test]
fn oversized_bodies_are_refused() {
    let feeds = FeedServer::start();
    feeds.route("/claims.ics", Reply { claimed_length: Some(9_000_000), ..Reply::ok(calendar("C", "Claimed")) });
    let mut long = calendar("L", "Long").into_bytes();
    long.resize(8_388_609, b' ');
    feeds.route("/long.ics", Reply { no_length: true, ..Reply::ok(long) });
    feeds.route("/later.ics", Reply::ok(calendar("K", "Kept")));
    feeds.route("/boom.ics", Reply::ok(calendar("B", "Boom")));
    let dir = tempfile::tempdir().unwrap();
    let boom_url = feeds.url("/boom.ics");
    let mut dev = local(dir.path(), "desk", &["--ics-panic", &boom_url]);
    let boom = add_subscription(&mut dev, "b", &boom_url);
    let claims = add_subscription(&mut dev, "c", &feeds.url("/claims.ics"));
    let long = add_subscription(&mut dev, "l", &feeds.url("/long.ics"));
    let later = add_subscription(&mut dev, "k", &feeds.url("/later.ics"));
    let o = overlay_until(&mut dev, "first round", |o| [claims, long, later].iter().all(|s| !status_of(o, *s).is_null()));
    assert_eq!(why(&o, claims), "that calendar is too large to read");
    assert_eq!(why(&o, long), "that calendar is too large to read");
    assert_eq!(events_of(&o, later), ["Kept"]);
    // Grown too large: the events of the last good fetch stay (DEV-ICS-011).
    let mut big = calendar("K", "Kept").into_bytes();
    big.resize(8_388_700, b' ');
    feeds.route("/later.ics", Reply::ok(big));
    dev.clock_advance(1_000);
    dev.call_ok("fetch_now", json!({}));
    let o = overlay_until(&mut dev, "second round", |o| !why(o, later).is_empty());
    assert_eq!(why(&o, later), "that calendar is too large to read");
    assert_eq!(events_of(&o, later), ["Kept"], "{o}");
    // DEV-ICS-009: the parse panicked; set aside, never fetched again.
    assert_eq!(why(&o, boom), "this calendar could not be read and was set aside");
    assert_eq!(feeds.seen_at("/boom.ics").len(), 1, "a quarantined feed is skipped");

    // Kept across a restart: `subscribed_cache.json`, and the last good fetch
    // from `feeds/feed-<id>.bin` (§13.1.2 step 8).
    let fetched = o["fetched"].clone();
    let wall = dev.clock_advance(0);
    assert_eq!(dev.shutdown(), 0);
    restart(&mut dev, wall);
    let o = dev.call_ok("overlay", json!({}));
    assert_eq!(events_of(&o, later), ["Kept"], "after the restart: {o}");
    let at = |f: &Value| f.as_array().and_then(|a| a.iter().find(|x| x[0] == json!(later)).cloned());
    assert_eq!(at(&o["fetched"]), at(&fetched), "{o}");
    assert!(at(&fetched).is_some());
    assert_eq!(dev.shutdown(), 0);
}

/// DEV-WX-001, DEV-WX-003, §13.2: the report reaches `weather()` from the
/// loopback stand-in for Open-Meteo, with the place in two decimals; a
/// phone's own place reaches the weather thread; a failed round keeps the
/// report, and `status().weather_age_ms` is its age.
#[test]
fn the_weather_and_a_failed_round() {
    let feeds = FeedServer::start();
    feeds.route("/v1/forecast", Reply::ok(WEATHER));
    let dir = tempfile::tempdir().unwrap();
    let origin = format!("127.0.0.1:{}", feeds.port());
    let mut opts = CtlOptions::in_dir(dir.path(), "phone");
    // The local-only board's home comes from `userconfig.toml` (§9.2).
    std::fs::write(opts.data.join("userconfig.toml"), "coordinates = [52.37, -0.12]\n").unwrap();
    opts.platform = "android:34".into();
    opts.extra_args = vec!["--weather-origin".into(), origin];
    let mut dev = Ctl::start(opts);
    // Android fetches in the foreground only.
    std::thread::sleep(Duration::from_millis(300));
    assert!(feeds.seen_at("/v1/forecast").is_empty(), "nothing while in the background");
    dev.call_ok("set_foreground", json!({"visible": true}));
    let w = weather_until(&mut dev, |w| w["source"] == json!("home") && w["report"]["latitude"].as_f64().is_some_and(|l| (l - 52.37).abs() < 1e-3));
    let r = feeds.seen_at("/v1/forecast").pop().unwrap();
    assert!(r.query.starts_with("latitude=52.37&longitude=-0.12&current="), "{}", r.query);
    assert_eq!(r.header("user-agent"), Some("TaskDeck-Weather/1"));
    assert_eq!(w["report"]["hours"].as_array().map(Vec::len), Some(2), "{w}");

    // The phone's own place (set_weather_place) reaches the weather thread.
    dev.call_ok("set_weather_place", json!({"source": "own", "lat": 6017, "lon": 2494}));
    let w = weather_until(&mut dev, |w| w["source"] == json!("own"));
    let r = feeds.seen_at("/v1/forecast").pop().unwrap();
    assert!(r.query.starts_with("latitude=60.17&longitude=24.94&"), "{}", r.query);
    let fetched = w["fetched_ms"].as_i64().unwrap();

    // A failed round (three attempts) keeps the report and its time.
    feeds.route("/v1/forecast", Reply::status(503));
    let before = feeds.seen_at("/v1/forecast").len();
    dev.clock_advance(5_000);
    dev.call_ok("fetch_now", json!({}));
    let end = Instant::now() + FETCH;
    while feeds.seen_at("/v1/forecast").len() < before + 3 {
        assert!(Instant::now() < end, "three attempts\n{}", dev.context());
        std::thread::sleep(Duration::from_millis(100));
    }
    let w = dev.call_ok("weather", json!({}))["weather"].clone();
    assert_eq!(w["fetched_ms"].as_i64(), Some(fetched), "kept: {w}");
    let wall = dev.clock_advance(0);
    assert_eq!(dev.status()["weather_age_ms"].as_i64(), Some(wall - fetched));
    assert_eq!(dev.shutdown(), 0);
}

fn weather_until(dev: &mut Ctl, mut done: impl FnMut(&Value) -> bool) -> Value {
    let end = Instant::now() + FETCH;
    loop {
        let w = dev.call_ok("weather", json!({}))["weather"].clone();
        if !w.is_null() && done(&w) {
            return w;
        }
        assert!(Instant::now() < end, "the weather: last {w}\n{}", dev.context());
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A small Open-Meteo answer (two hours, one day).
const WEATHER: &str = r#"{"timezone":"Europe/Helsinki","utc_offset_seconds":7200,
"current":{"temperature_2m":-3.5,"apparent_temperature":-8.0,"weather_code":71,"is_day":1,"wind_speed_10m":4.0,"wind_gusts_10m":9.0,"wind_direction_10m":200,"relative_humidity_2m":90,"precipitation":0.2},
"hourly":{"time":["2026-11-29T10:00","2026-11-29T11:00"],"temperature_2m":[-3.5,-3.0],"apparent_temperature":[-8.0,null],"weather_code":[71,3],"is_day":[1,1],"precipitation_probability":[80,20],"precipitation":[0.2,0.0],"wind_speed_10m":[4.0,3.0],"wind_gusts_10m":[9.0,7.0],"wind_direction_10m":[200,210],"uv_index":[0.1,0.2],"relative_humidity_2m":[90,85]},
"daily":{"time":["2026-11-29"],"weather_code":[71],"temperature_2m_max":[-1.0],"temperature_2m_min":[-6.0],"apparent_temperature_max":[-4.0],"apparent_temperature_min":[-11.0],"precipitation_sum":[2.0],"precipitation_probability_max":[80],"wind_speed_10m_max":[5.0],"wind_gusts_10m_max":[11.0],"uv_index_max":[0.4],"sunrise":["2026-11-29T09:01"],"sunset":["2026-11-29T15:20"]}}"#;

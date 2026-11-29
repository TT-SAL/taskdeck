# M3 (X1): the fetchers, and the apps on them

Owner's items d and e (`device.md`, "How this stage is run (the owner's decisions of 2026-11-29)",
decision L10): plan §6.7 task 6. Model `opus`, effort `high`; one builder, a continuation only if you
stop. Common rules: `README.md` beside this file. You start while the last milestone's pull request
is in CI: your worktree holds its commits; the lead merges any CI fix into your branch.

## Where

- Worktree `/home/user/taskdeck-m3`, local branch `device-m3` (made by the lead). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/m1` (the device crate's warm directory: one device builder at a time).
- **Paths:** `crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (entries
  `x1-<n>`); `docs/sync/spec/device.md` and `CHANGES.md` only for a format or the facade's API;
  and, in a commit of its own with the subject starting `desktop:`, the root package (`src/`, and
  the root `Cargo.toml` and `Cargo.lock` only to drop a dependency nothing uses any more, item 5); a
  change in `crates/taskdeck-android/` or `android/` only if the phone cannot follow the facade
  without one (a commit of its own, `android:`).
- Read (sections only): `device.md` §4.2 (the `taskdeck-calendars` and `taskdeck-weather` threads),
  §6.4.10, §6.4.12, §7.5, §9.2 and §9.3 (local-only mode's plain files: `subscribed_cache.json`,
  `taskdeck_data/feeds/`), §10.1 and §10.2 (the clients, the User-Agent strings), §11.1 (items 1, 3,
  8), §13 whole (lines 942 to 1029), §16 (`added_here`, `named`, `quarantined`, `own_place`,
  `weather_source`), §25 (`Published::overlay`, `overlay_fetched`, `weather`, `status().weather_age_ms`);
  `core.md` §8.3, §9.3 item 7 and §14.6 (the overlay, `adopt_overlay`, `overlay_forget`,
  `ics::parse` and its `Limits`, `weather::build_report`; the code is `crates/taskdeck-core/src/
  {overlay,ics,weather}.rs`).
- **Today's fetchers**, the behaviour to keep where §13 cites them: `src/subscriptions.rs` (the
  calendars thread, `Feeds`, lines near 593 to 791), `src/weather.rs` (the request near 291 to 299,
  `get_weather` near 432 to 514). The desktop still runs them (`desktop.md` decision D5) until item 5.

## Build

1. **The ICS fetcher (§13.1), its handling of untrusted input done properly:**
   - the steps of §13.1.2 in order: the URL parsed with `url`, `https` only (`device/insecure_url`;
     with `test-trust`, `http` for the loopback names of §11.1 item 1); userinfo kept only as
     `Authorization: Basic` for its own origin, dropped on a redirect to another origin;
   - **the address guard (§13.1.4, DEV-ICS-003):** IP-literal hosts refused (the forms §13.1.4 lists:
     bracketed IPv6, a last label of digits or `0x` hex, `localhost` and `*.localhost`); the host
     resolved with the OS resolver; **every** address checked after normalising IPv4-mapped and
     -compatible IPv6; any refused address refuses the fetch; the connection made only to the first
     allowed address, pinned, with TLS on the URL's host (SNI and certificate); with `test-trust`,
     loopback allowed for the loopback names, and a test resolver (§11.1 item 8). With `ureq`
     3.5.2 a custom resolver (or connector) that returns only the checked, pinned address is the
     natural shape; whatever you choose, nothing may resolve the name a second time;
   - **redirects by hand** (`ureq` with redirects off): 301, 302, 303, 307, 308 with a `Location`,
     resolved against the current URL, `https`, steps 1 and 2 again (a new resolution, a new pin), the
     next request with only step 3's headers for the new URL, at most 3 (`device/ics_redirects`);
   - the headers of step 3 exactly: no `Referer`, no cookies (no cookie store anywhere), `If-None-Match`
     and `If-Modified-Since` only with a cached body of the same URL hash (DEV-ICS-005);
   - the limits: `Content-Length` above 8,388,608 refused, at most 8,388,609 bytes read
     (`device/ics_too_large`), 20,000 ms for the whole fetch with its redirects (`device/ics_timeout`);
     `taskdeck_core::ics::parse` with `Limits::default()` under `catch_unwind`, a panic quarantining
     the subscription (§13.1.3, DEV-ICS-009);
   - **errors that never contain a URL** (DEV-ICS-006: subscription URLs are credentials): every
     `FetchOutcome::Failed { why }` one of §13.1.2's fixed texts, no host, header or library message
     in any error, log, status or devicectl answer; a test that fetches from failing URLs carrying a
     marker in host, path, query and userinfo and finds the marker nowhere in what the facade
     publishes or devicectl prints;
   - the raw body and its validators kept (`feed-<id>.tdk` sealed in synced mode, `taskdeck_data/
     feeds/feed-<id>.bin` in local-only mode, §6.4.10's layout), a `304` re-expanding the cached body
     for the current window; the overlay adopted (`adopt_overlay`), written (`overlay.tdk` or
     `subscribed_cache.json`) when its digest changed, the overlay counter raised; after each
     `ViewChanged` in synced mode, the events of removed or disabled subscriptions dropped
     (DEV-ICS-010); the last good fetch per subscription published (`overlay_fetched`, DEV-ICS-011);
     the feed's own name adopted once by the device that added it (DEV-ICS-008, `added_here` and
     `named`); a feed body file removed when its subscription goes or its URL hash changes (§7.5);
   - the cadence of §13.1.1 (at start, every 600,000 ms, at once when the enabled set or a URL
     changes; on Android only in the foreground, and in a background run only when the last fetch is
     older than six hours: M1's foreground state), one fetch at a time in ascending id, on the
     `taskdeck-calendars` thread, which does no file I/O.
2. **Weather (§13.2):** the board's home place, or on Android the phone's own place when
   `weather_source` is `own`; today's Open-Meteo URL with exactly two decimals (DEV-WX-001),
   `User-Agent: TaskDeck-Weather/1`, `api.open-meteo.com` through the address guard, no redirect
   followed, 10,000 ms, at most 1,048,576 bytes; at start, every 600,000 ms and at once when the
   place changes, up to 3 attempts a round with 1, 2 and 4 s between; Android only in the foreground,
   and in a background run when the report is older than an hour; `weather::build_report`, written to
   `weather.tdk` with its source (synced) or kept in memory (local-only); a failed round keeps the
   last report (DEV-WX-003); `status().weather_age_ms`. Under `test-trust` only, an option that
   points the weather origin at a loopback server for the tests (a test hook; record it in
   `fit.md` as a decision).
3. **Both modes:** local-only mode (the desktop with no sync configured, as today, and an unpaired
   phone) and synced mode publish the overlay and the report the same way through `Published`.
4. **End to end (`tests/e2e/`), one test per flow,** against a small loopback HTTP server of the
   harness's own (`tests/e2e/harness/`): a subscription added on a desk shows its events in the
   desk's overlay, and a paired laptop fetches the same feed itself (its own overlay; the feed's
   bytes never cross the relay); a redirect chain of three is followed and a fourth refused; a name
   that the test resolver maps to a private address is refused without a connection; an oversized
   body is refused; the weather report reaches `weather()` from the loopback server, and a failed
   round keeps it with its age. Unit tests for the guard's ranges and literal forms and for the fixed
   texts.
5. **The apps on the fetchers (item e).**
   - **Desktop (`desktop:` commit; `desktop.md` decision D5):** the app drops today's weather
     thread and calendars thread (`subscriptions::Feeds`, `weather::get_weather`) with the code and
     tests only they use, and reads the overlay and the report from the facade's `Published` (its
     display mirror, `desktop.md` decision D1); `subscribed_cache.json` is now the device's to write
     in local-only mode. **The desktop's own background picture stays as today** (the owner: each
     desktop keeps its own background). Drop the root package's `reqwest` dependency only if nothing
     uses it any more, letting cargo rewrite `Cargo.lock` (then check that only removals changed).
     DOCUMENTATION.md §14 is off-limits (the render loop, `ui.rs` as one file, the widget numbers):
     change where the data comes from, not how it is drawn. Green: `cargo test --locked --lib` (with
     the window, in the background), `cargo test --locked --no-default-features --lib`, `cargo test
     --locked -p task_deck --features test-trust --test headless_flows`, `cargo clippy --locked
     --all-targets -- -D warnings` for the root package.
   - **The phone** follows from the facade (the bridge's `/api/weather` reads `view.weather()`, the
     snapshot carries the overlay): check that it does, and that the place the phone chose
     (`set_weather_place`) reaches the weather thread; change `crates/taskdeck-android/` only if it
     must (`cargo test --locked -p taskdeck-android` and clippy green).

## Gate

The README's green, the desktop's commands of item 5, and `cargo test --locked -p taskdeck-android`
with its clippy.

## Answer

Structured output: `done`, `commits` (sha and subject), `e2e_tests`, `unit_tests` (how many new),
`changed_paths`, `spec_changed` (where), `findings` (the `fit.md` ids), `next`.

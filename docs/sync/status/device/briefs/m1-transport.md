# M1 (T1): the transport

Owner's item b (`device.md`, "How this stage is run (the owner's decisions of 2026-11-29)"): plan
§6.7 task 4. Model `opus`, effort `high`; one builder for the milestone, a continuation only if you
stop. Common rules: `README.md` beside this file. E1 runs beside you in the engine's crate; you
write only the paths below.

## Where

- Worktree `/home/user/taskdeck-m1`, local branch `device-m1` (made by the lead). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/m1` (warmed with the device crate's `test-trust` tests).
- **Paths:** `crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (entries
  `t1-<n>`); for `webpki-roots` only, the root `Cargo.toml`'s `[workspace.dependencies]` and
  `Cargo.lock` (item 6); `docs/sync/spec/device.md` and `CHANGES.md` only where a wire or file format
  or the facade's API (§25) must change.
- Read (sections only): `device.md` §4.2 (threads: the socket is `taskdeck-net`'s), §8.1, §8.2,
  §10 whole (lines 687 to 848), §11.1, §16 (`device.tdk`'s `requests`), §17.9, §25 (`TrustRoots`,
  `DeviceStatus.socket_open`, `requests_today`, `BackgroundOutcome`); `relay.md` §5.6, §11 (the
  socket: upgrade, hello and welcome, append, read and push, pings, close codes), §14.3, §14.5,
  §15.1; `engine.md` §11.1 and §11.9 (sessions and the guards on `Offline`); `bridge.md` §12.6.
- **What is built** (`src/net/`, `src/runtime.rs`, W1b and W3): HTTPS on `ureq` with the platform
  verifier, every effect of §10.5 except the socket, answers parsed strictly; a fixed 1 s retry;
  polling every 30 s while `Live`; no request budget; `set_foreground`, `notify_resume` and
  `background_sync` in some form (read what they do before you change them).

## Build

1. **Backoff (§10.7, DEV-BACKOFF-001, -002), done properly.** Full jitter, the draw through
   `taskdeck_seal::OsEntropy` (DEV-GEN-003; seeded jitter only under `test-trust`, §11.1 item 8);
   failure and healthy session exactly as §10.7 defines them; no wait for the first `Connect` after
   `open`, after a reset, and once after each `notify_resume`. The fixed 1 s retry goes. **No path
   may resend to the relay without passing the backoff or the budget**: look for every retry (login,
   `caps`, admin, blobs, pairing, create) and bound it.
2. **The request budget (§10.8, DEV-BUDGET-001, -002), done properly**, so that no device, however
   it misbehaves, can use up the relay's free plan: one counter that every relay request passes,
   HTTPS of every kind (sync, login, `caps`, admin, blobs, pairing, create) and every socket message
   sent (protocol pings and `ping` texts excepted), so that no code path can bypass it; `(utc_day,
   count)` in `device.tdk`'s `requests` (§16) every 100 requests and at `shutdown`; at `open` on the
   same UTC day, the stored count plus 100; at 5,000, every relay effect answered `Disconnected {
   unreachable: false, paused_until_ms: Some(next 00:00 UTC) }` without sending, except one `Hello`
   per 900,000 ms; `DeviceStatus.requests_today` (the status shows it above 4,000). Requests sent
   before `device.tdk` exists (a create, a join) are counted and limited in memory: decide how they
   are carried into the identity and record it (`fit.md`, `decision`). Unit tests with an injected
   clock: the count across a UTC midnight, the 100-step write and the +100 at `open`, the answer over
   the budget and the one `Hello` per 900,000 ms, the reset at the next midnight.
3. **Foreground and background (§10.9, DEV-NET-013, -014, -017).** On `Platform::Android` the state
   at `open` is not foreground, and every `Connect` is held (no socket, no relay request) until
   `set_foreground(true)` or a background run; `set_foreground(false)` on Android closes the socket
   and delivers `Disconnected { unreachable: false }`; `background_sync(budget_ms)` (at most 600,000)
   lets one `Connect` through over HTTPS only and returns as §10.9 says (`BackgroundOutcome`). Desktops
   start in the foreground. The phone's callers must keep working: read
   `android/app/src/main/kotlin/app/taskdeck/phone/{MainActivity,SyncJobs,CoreHost}.kt`,
   `crates/taskdeck-android/src/device_backend.rs` and the instrumented
   `android/app/src/androidTest/kotlin/app/taskdeck/phone/E2eSteps.kt` (which calls
   `set_foreground(true)` after each open). Do not edit android's paths; if a change there is
   needed, report it in `next`.
4. **The socket (§10.1, §10.5, §10.6, §10.10; `relay.md` §11), its authentication done properly.**
   The `taskdeck-net` thread; `wss://<host>/v1/b/<board hex>/socket` over the device's own rustls
   connection with the same verifier as HTTPS (tungstenite's `handshake` on a stream you build; with
   `test-trust`, `ws://` for the loopback hosts of §11.1 item 1, as `http` is now); the upgrade
   carries `Host`, `User-Agent: TaskDeck-Sync/1`, `Authorization` with the token (`relay.md` §5.6)
   and the WebSocket headers, nothing else (DEV-NET-004); the token never in the URL (DEV-NET-005);
   hello `0x01 ‖ session ‖ u32 0` with one session id per `open` (DEV-NET-006); nothing but hello
   before the welcome; then `Connected { push: true }` and `Welcome`; reads and appends over the
   socket with the transport's own request ids mapped back; `push` as `Page { req: None }`, `second`,
   `displaced`, `slot` (to the pairing machine, §18.3), the fenced `state`; the close codes of §10.6
   (4003: login, then `Disconnected`); a protocol ping every 30,000 ms and 75,000 ms of silence as
   unreachable (DEV-NET-015, -016); events of a socket other than the current one discarded
   (DEV-NET-019); a refused upgrade as DEV-NET-020; a socket only when the stored capability says
   `push` and the device is in the foreground (DEV-NET-008, after `caps` when the token has no
   `push`, DEV-NET-018). Every socket message sent counts against the budget.
5. **Timeouts (§10.10, DEV-NET-015)** for HTTPS and the socket.
6. **`TrustRoots::Bundled` (DEV-NET-002; `bridge.md` §12.6; android notes lead-1), done properly.**
   For a run opened with `Bundled`, HTTPS and the socket verify with a `rustls::RootCertStore` built
   from `webpki_roots::TLS_SERVER_ROOTS` (rustls' WebPKI verifier, the ring provider); `Platform`
   keeps the platform verifier; `Extra` stays `test-trust` only. The one new dependency: add
   `webpki-roots = { version = "=1.0.12", default-features = false }` to the root `Cargo.toml`'s
   `[workspace.dependencies]` (beside `rustls-platform-verifier`) and `webpki-roots = { workspace =
   true }` to the device crate (DEV-GEN-011 lists it; it is already a package in `Cargo.lock`). Run
   one cargo build without `--locked` so that cargo adds the edge, then check that `git diff
   Cargo.lock` adds only `"webpki-roots"` to `taskdeck-device`'s dependency list and changes no
   version; every other command keeps `--locked`. Tests: a run with `Bundled` gets the bundled store
   (HTTPS and socket alike); nothing in a build without `test-trust` can add an anchor.
7. **End to end (`tests/e2e/`), one test per flow:**
   - **The socket, on the Worker under `wrangler dev`:** a harness type beside `Standby`
     (`tests/e2e/harness/`) that starts the pinned wrangler (`bash scripts/dev-setup.sh relay`
     installs it; `relay/test/run.sh` shows how it is found and started: a copy of the sources in a
     temporary directory, `--ip 127.0.0.1 --port <p> --persist-to <tmp>`, no metrics, the log kept
     for a failure) with `relay/worker.js` and a configuration of the harness's own, whose vars give
     `RELAY_ORIGIN` the origin the device signs logins with (`https://127.0.0.1:<port>`, device.md
     §10.3 and §11.1 item 1) and a made-up create secret (`relay/test/worker/wrangler.toml` shows the
     vars). The test: a desk creates a board on the Worker, a laptop pairs, both hold sockets
     (`status().socket_open`), and an edit on each reaches the other by push, well inside the 30 s
     poll.
   - **An outage, on the standby:** the relay stops, the device's attempts back off, the relay comes
     back on the same port, the device reconnects, and an edit made meanwhile arrives.
   - **A background run, on the standby:** a devicectl started with `--platform android` holds its
     connects until `background_sync`, which returns synced with nothing queued.
   - `tests/e2e/ci.sh`: on Linux, install wrangler with `bash scripts/dev-setup.sh relay` (the CI
     runner and this container both can) and run the Worker test with the rest; a missing wrangler
     fails the step, it is never skipped.
8. Everything that is not a format or the facade's API goes to `fit.md`. Add devicectl commands
   only as the tests need them (§19.2's table names most).

## Gate

The README's green, and also: `cargo test --locked -p taskdeck-android` and `cargo clippy --locked
-p taskdeck-android --all-targets -- -D warnings` (the phone's library links the device crate),
`cargo check --locked -p task_deck --all-targets` (the desktop links it too), each in the
background. The Android emulator jobs run only in CI; the lead reads them.

## Answer

Structured output: `done`, `commits` (sha and subject), `e2e_tests` (the new tests' names),
`unit_tests` (how many new), `changed_paths`, `spec_changed` (and where), `findings` (the `fit.md`
ids), `next` (what the lead or M2 must know: anything android's or desktop's code must change).

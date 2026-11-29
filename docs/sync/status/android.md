# Stage `android`: status

**State: in progress** (wave 3), taking in stage `android-shell`. Not final. Lead: the session on
branch `claude/sleepy-mayer-16xp7u`, started 2026-11-29 while `device` is stopped at its budget
(`docs/sync/status/device.md`) and `desktop` runs in its own session (`docs/sync/status/desktop.md`).
This file is the stage's memory: rewritten as things change, not appended to.

## How this stage is run (the owner's decisions of 2026-11-29)

These override SYNC_PLAN.md where they differ; everything else of plan §3 holds.

**Scope.** This stage now also takes in stage `android-shell` (plan §6.6): one stage, built directly
on the real device runtime (`crates/taskdeck-android` with `backend-device`), skipping the shell's
fixture-backed bridge (the echo backend of `bridge.md` §6.7).

**Goal:** the Android app complete on the new runtime, prototype grade, as fast as possible.
Hardening comes in a later stage.

1. **Do properly** anything costly to reverse or security-critical: the bridge envelope
   (`bridge.md` §5), the allow-list (§6), the asset origin (§7), the WebView hardening (§9) with the
   exfiltration harness's sink staying empty (§10), `catch_unwind` at every JNI entry (§11), the
   Keystore key store and its `ld.wrap` file (`device.md` §12.5), the backup and transfer exclusions,
   minSdk 26 and the three ABIs (plan §2). Plan §3.4 holds in full.
2. **Everything else: build until it works end to end.** The agents' check is one test per major
   flow: open and edit offline; a pairing and an edit both ways with a `taskdeck-devicectl` desktop
   through `relay/standby.js` (the host's standby reached from the emulator with `adb reverse`, so
   loopback test-trust rules hold); revoke. No separate verify, security or exit-review agents, no
   clause-coverage chasing, no new checker scripts, no budgets.
3. **Order:** the toolchain and Gradle project (`kotlin-stdlib` and `androidx.webkit` only,
   dependency verification); the JNI library on `backend-device`; the page forked from
   `src/phone.html` (from git history if `desktop` has removed it) with `bridge.md` §8's changes,
   in the hardened WebView; the bridge answering from the real facade; the Keystore key store;
   pairing and the native screens (§13); background work (§14); reminders (§15) last; then the
   unsigned release APK as a CI artifact and a rehearsal APK under its own application id with a
   throwaway key. Weather and the pictures: answer what the facade has; `device` brings its
   fetchers and blobs later.
4. **This container has no usable emulator:** unit tests run here, instrumented tests only in CI's
   emulator jobs (WebView tests at API 36, the rest also at API 26). Plan each CI round to test a
   lot; the lead reads the emulator jobs itself.
5. **A small change needed in `device`'s paths:** its own pull request, noted in both status files.
   Anything larger: listed here ("Needed from other stages") and told to the owner.
6. **Specs:** findings are logged in `docs/sync/status/android/notes.md`; spec text is changed only
   for a format, protocol, crypto rule or cross-crate API.
7. **One pull request per milestone**; a small CI or shared-file change may ride in the pull request
   that needs it; merge when `gate` is green.
8. **Agents:** one builder per milestone (`opus`, `high`), a continuation agent only if it stops;
   `sonnet` (`high`) for mechanical work (Gradle plumbing, docs); never `max`.
9. **Budget: 5 million agent tokens**, booked by the ledger method of `docs/sync/status/device.md`
   (decision L5 there: per workflow, the higher of the workflow's own report and the sum over its
   agents' transcripts of input, cache writes and output). At 4 million the owner is told where the
   stage is; at 5 million it stops and reports what works, what does not, and what it cost.

The lead may open pull requests from its branch into `day-planner` and merge them itself once CI is
green. It asks the owner only about what plan §3.5 lists; otherwise it decides, records the decision
here, and keeps going.

## The plan of work

Briefs: `docs/sync/status/android/briefs/` (rules common to all in its `README.md`). One writer at a
time in a path; the milestones are serial, each one pull request.

| Milestone | Plan | Agents | What | Check (CI's emulator jobs) | Pull request |
|---|---|---|---|---|---|
| M1 | §6.6 items 1, 2, 5; §6.10 item 1 | G1 (`sonnet`, `high`), then J1 (`opus`, `high`); J1b only if J1 stops | G1: the toolchain, the Gradle project (`kotlin-stdlib`, `androidx.webkit`, the vendored verifier AAR; dependency verification; the wrapper's checksum), the manifest (permissions, backup and transfer exclusions, minSdk 26, three ABIs, 16 KB pages), `android/ci.sh`, the emulator job building and running instrumented tests. J1: the JNI library on `backend-device` (the nine entry points and `JNI_OnLoad` under `catch_unwind`, the envelope, `open`'s configuration, the zone, the `call` table, the Rust rows of the route table), the Keystore key store (`KeyVault`, `AndroidKeyStore`, `ld.wrap`), `CoreHost` | open, edit through `Native.request`, process death, the board back; the Keystore round trip (API 26 and 36) | "android: the runtime behind JNI" |
| M2 | §6.6 items 3, 4, 5 (start-up check); §6.10 items 2, 5 | P2 (`opus`, `high`) | the page forked with S-01 to S-20 and A-01 to A-09; the hardened WebView (§9); the asset origin (§7); the bridge's Kotlin side (§5, the Kotlin rows of §6, §8.4); the watcher's events; the exfiltration harness (§10); the page's Node vectors (§19) | open and edit offline through the page; the sink empty (API 36) | "android: the page on the runtime" |
| M3 | §6.10 items 3, 4 | S3 (`opus`, `high`) | the native screens (§13: Pair, Devices, Health, the code field, authentication); background work (§14); the end-to-end driver on the host (`relay/standby.js`, `taskdeck-devicectl`, `adb reverse`) | pair, an edit both ways, revoke (API 36; API 26 without the WebView) | "android: pairing, screens and background work" |
| M4 | §6.10 items 6, 7 | R4 (`opus`, `high`) | reminders (§15); the unsigned release APK as a CI artifact; the rehearsal APK (`app.taskdeck.phone.rehearsal`, a throwaway key made in CI) | a reminder scheduled, fired and acted on; the two APKs built | "android: reminders and the builds" |

## Decisions (with reasons)

- **D1. No `echo` flavour and no `EchoBackend`.** The owner's scope: built directly on the real
  runtime, skipping the fixture-backed bridge. The `full` flavour's variants are the only ones
  (`fullDebug` with `test-trust`, `fullRelease`, and the rehearsal variant); the `backend-echo`
  feature and its `compile_error!` pair stay in the crate as foundation left them (BRIDGE-GEN-011),
  unused.
- **D2. One branch, pull requests in sequence** (as `device` L1). The session pushes only to
  `claude/sleepy-mayer-16xp7u`; a pull request "of its own" (a change in `device`'s paths) is the
  branch's only commits at that moment, put first at integration.

## Needed from other stages

- **`device`:** `TrustRoots::Bundled` is accepted by `OpenOptions` but the transport always uses the
  platform verifier (no `webpki-roots` in `taskdeck-device`); `bridge.md` §12.6 asks for bundled
  roots below API 34. The shell passes `trust` as §12.6 says; what the device does with it is
  `device`'s (open).
- **`device`, not built yet** (answered as "not available yet" by the bridge, never called):
  `set_look_dials`, `set_own_picture`, `clear_own_picture`, `set_shared_picture`; the fetchers
  (`weather()` and `picture()` are `None`, the synced overlay is empty).

## Token ledger

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|

## Gate

`scripts/gates/android.gate` (and `android-shell.gate`, which this stage takes in). Under the
owner's model the agents' check is the end-to-end tests above. What the lead runs for each pull
request: the CI jobs it triggers (the `android` stage job and both emulator jobs), read by the lead;
`cargo test --locked -p taskdeck-android` and `cargo clippy --locked -p taskdeck-android
--all-targets -- -D warnings`; `bash android/ci.sh unit` and `bash android/ci.sh link`.

## Open questions for the owner

None yet.

## Commands

- The crate: `cargo test --locked -p taskdeck-android`, `cargo clippy --locked -p taskdeck-android
  --all-targets -- -D warnings`
- The tools: `bash scripts/dev-setup.sh android`, then `eval "$(bash scripts/dev-setup.sh --env)"`
- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a finished workflow: `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`

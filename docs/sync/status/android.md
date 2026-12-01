# Stage `android`: status

**State: every milestone of the plan of work built and merged, prototype grade; not final** (wave
3), as of 2026-11-29, the last milestone (M4) merged as 18ffdff. The owner's decisions of 2026-11-29
(below) leave hardening to a later stage, so this file does not say `final`. The stage took in
`android-shell`. Lead: the session on branch `claude/sleepy-mayer-16xp7u`. Budget: **3.57 M of 5 M**
agent tokens (ledger below). This file is the stage's memory: rewritten as things change, not
appended to.

**What works**, each in CI's emulator jobs on every merge (API 26 with WebView 58, API 36 with
WebView 133), on the real device runtime (`crates/taskdeck-android` on `backend-device`):
- **The app opens and edits offline:** the core opens through `CoreHost`; an edit through the bridge
  and one through the forked page's own controls in the hardened WebView (API 36) reach the facade,
  show in `GET /api/state` and on the page, and are there again after `am force-stop`.
- **Pairing with a desktop, edits both ways, revoke** (the owner's flows): a `taskdeck-devicectl`
  desk on the host through `relay/standby.js`, reached from the emulator by `adb reverse`; the phone
  joins with the address, the code and the six digits, ends synced with its `L_d` wrapped by the
  Android Keystore (`ld.wrap`), an edit made on the phone reaches the desk and one made on the desk
  reaches the phone, the desk revokes the phone and the phone shows the `Revoked` stop; at both API
  levels.
- **The exfiltration harness's sink stays empty** (API 36), on a local board and again on the
  paired board.
- **Security done properly:** the envelope (§5) and the allow-list (§6, the 17 verbs, §6.6's
  refusals); the asset origin (§7, never `null`); the WebView hardening (§9: the start-up check and
  the update screen at API 26, every setting, every client, `PAGE_GUARD`, the policy with the
  script's hash checked by the build); `catch_unwind` at every JNI entry (§11); the Keystore key
  store and `ld.wrap` (§11.5, §12.5); the backup and transfer exclusions of every domain, no
  cleartext, system roots only (§12.3); minSdk 26 and the three ABIs with 16 KB pages (§12.1);
  `unsafe` only in `jni_entry.rs`; no log line; secrets zeroed.
- **The native screens** (Pair with the hardened code field, Devices by API level, Health),
  `FLAG_SECURE`, `BIOMETRIC_STRONG` before every "auth" call (the window and once-per-success as
  tested logic; the emulator has no strong biometric); **background work** (the periodic and the
  leaving job, the network callback, `SystemReceiver`).
- **Reminders** (§15): scheduled as one exact alarm, fired and verified before they notify, private,
  Snooze, and Done completing the item from API 31 (none below), in the device-protected store
  without board text.
- **The builds:** the unsigned release APK (13.9 MB) and the rehearsal APK
  (`app.taskdeck.phone.rehearsal`, signed with a throwaway key made and deleted at build time) kept
  as CI artifacts (`taskdeck-release-unsigned`, `taskdeck-rehearsal`, 14 days).

**What does not work yet, or was not built** (the prototype's limits; none blocks the flows above):
- **Pictures and weather: built by `device` on 2026-11-29** (its M2 and M3): the own picture and the
  look dials through the facade (the rows changed by `device`'s commit cf61b51, below), the weather
  and the calendars from its fetchers; the phone needed no change for those. Not yet run on the
  emulator as a flow of their own.
- **Trust roots below API 34:** the device ignores `TrustRoots::Bundled` (notes lead-1); a phone on
  Android 8 to 13 verifies the relay against its own, possibly old, system roots.
- **Not tested on a device:** `BiometricPrompt` (no strong biometric on the emulator), Doze, a
  reboot, a zone change, a 10,000-row archive (the plan's gate list; hardening), and nothing on a
  real phone yet: the owner's rehearsal is the first.
- **Not built** (the owner's model): the echo flavour and the timing variants (decision D1), the
  budgets (cold start, bridge round trip), the vector families other than `tt-policy`, `sync-line`
  and `reminder-schedule`, clause coverage, verify and security agents.
- **Spec text due at the consolidation:** the notes (lead-1 to lead-3, j1-*, g1-*, p2a-*, p2b-*,
  s3-*, r4-*), among them DEV-LOCK-001's Android exception and §11.4's three extra `call` names.

**What the lead would do next** (the hardening stage): the tests the plan's gate lists and this
stage left (process death is done; reboot, forced Doze, a zone change, the 10,000-row archive); the
budgets on the API 36 emulator; `TrustRoots::Bundled` in `device` with `webpki-roots`; the
pictures and weather once `device` builds them; the spec consolidation of the notes; the owner's
rehearsal on a real phone (`docs/sync/runbooks/rehearsal.md`, stage `release`).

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
- **D3. A milestone's builders start while the previous milestone's pull request is in CI**, in a
  git worktree of their own (`/home/user/taskdeck-m<n>`, a local branch `android-m<n>`), committing
  there and never pushing; the lead pushes their commits to the session's branch once the previous
  pull request has merged, merging what CI's fixes changed. Reason: one CI round with the emulator
  takes the better part of an hour, and the owner asked for speed; one branch per session (D2)
  means the next milestone's commits cannot go up while the previous pull request is open without
  joining it. The risk, work held only in the container for that hour, is accepted.
- **D5. After a squash merge the branch is not rewritten.** The auto-mode guard refuses a
  force-push, so the lead merges `day-planner` (whose squash commit has the branch's own tree)
  into the branch, then the next milestone's local branch, and pushes a fast-forward; the next pull
  request's diff against `day-planner` holds only that milestone.
- **D4. Agents keep their context in the prompt cache** (`briefs/README.md`): W1 booked 1.73 M, its
  cache writes 1.49 M of it; long builds run in the background with a short check every few
  minutes, and logs are read through `tail` and `grep`.

## Needed from other stages

- **`device`, done (TT-SAL/taskdeck#69, 2026-11-29):** `TrustRoots::Bundled` verifies with
  `webpki-roots` 1.0.12 for HTTPS and the socket (notes lead-1); the shell already passes `trust` as
  `bridge.md` §12.6 says.
- **`engine` (open, not this stage's):** the simulator's seed 5629730191618204898 (base
  5629730191618204853, configuration `gate`) breaks invariant 3: "dev 0: enqueued entry
  8900dd012239afb6bd23250ef940d5b7 is accepted 0 times and not held or refused (in its outbox:
  true): no relay acknowledged it; its device was retired, but no relay acknowledged it". Met on
  the push run of 4e20d1c (TT-SAL/taskdeck#62), whose `Cargo.lock` and `ci.yml` changes run every
  area; reproduced in the container with `TD_SIM_BASE=5629730191618204853 cargo test --locked -p
  taskdeck-sync --test simulator seeds_hold_every_invariant` on an engine crate identical to
  `day-planner`'s. As `device`'s rule of 2026-11-27 says: the simulator, model relay, fake and
  invariants are not changed for it, nothing is pushed only to get new seeds, and the owner is
  told. A pull request of this stage whose PR run meets such a seed cannot merge on a green
  `gate` until the engine's item is settled.
- **`device`, done here in a commit of its own (a182b47, TT-SAL/taskdeck#64):** the data folder's lock on
  Android (notes lead-3; noted in `device.md`, "Changes by the android session"). Spec text due at
  the consolidation: DEV-LOCK-001's Android exception.
- **`foundation`, done here (48278ae, in M4's pull request):** `actions/upload-artifact` allowed by
  `scripts/tests/test-ci-workflow.sh` and `scripts/ci/README.md` (noted in `foundation.md`).
- **`device`, done (stage `device`'s M2, 2026-11-29):** `set_look_dials`, `set_own_picture`,
  `clear_own_picture` (`device.md` §14.3), and the reminder leads readable (`reminder_leads()`,
  `DeviceStatus.reminder_leads`; notes s3-2). The board's shared picture was removed by the owner on
  2026-11-29 (`set_shared_picture` is gone; the phone keeps only its own picture). The fetchers
  (stage `device`'s M3): `weather()` and the overlay fill, on the phone in the foreground and in a
  background run as `device.md` §13 says; no change in this stage's paths was needed.

## Changes by the device session

`device` (its status file `docs/sync/status/device.md`) changed this stage's paths in commits of
their own, the owner's rule of 2026-11-29:

- **The picture rows on the facade, the reminder leads shown** (cf61b51, in stage `device`'s pull
  request "device: the phone's own picture"): `PageFacade`'s three picture methods call
  `set_look_dials`, `set_own_picture` and `clear_own_picture` instead of answering
  `bridge/not_built` (notes j1-2); `picture` answers the shown look's id and `/bg-<id>.jpg` serves
  its look; `facade_json.rs` carries `reminder_leads`; `DevicesModel` shows the three leads (notes
  s3-2). The page's "Use the desk's picture" button now only removes the phone's own picture; its
  words are left for the consolidation (`bridge.md` §8; device fit p1-1, p1-2).

## Changes by the release session

`release` (its status file `docs/sync/status/release.md`) changed this stage's paths in a commit of
its own, the owner's rule of 2026-11-29 for that stage:

- **The Devices screen opens Pair to join a board, and Health** (8c458f4, in stage `release`'s pull
  request "release: the signing scripts"; `DevicesModel.kt`, `Screens.kt`, `DevicesModelTest.kt`):
  writing the rehearsal's runbook found no way for a phone that holds no board to reach the Pair
  screen's join flow (the page opens only Devices, `bridge.md` §8; the Devices screen offered Pair
  only in re-pair mode), and none to Health. The Devices screen now offers "Join a board" (opens
  `PairActivity` in join mode) while the phone is unpaired (no engine, mode not `key_lost`), and
  "Open Health" always: navigation only, no call, no authentication. JVM test
  `anUnpairedPhoneJoinsFromHereAndEveryPhoneOpensHealth`. Spec text due at the consolidation:
  §13.1's table and BRIDGE-SCREEN-001 gain the two rows (release finding m3-2, flagged to the
  owner).

## Changes by the hardening session

- **H2 (`docs/sync/status/hardening.md`, builder A, 5d683d4 and e4c1f16):** r-1 (`PAGE_GUARD` step 3
  removes the offending elements, never the head), r-3 and r-11 (the foreground while any activity is
  started, `Foreground.kt`), "Paired." and Cancel hidden once persisted; the appearance check, the
  own-picture step and the locked-phone steps (rehearsal 42 to 46) in the emulator flow. The lead's
  58e5a27, 508bd23, 2aa9c0a: the forced job in a Doze maintenance window, a debug-only trace of the
  job's outcome (`files/e2e-job.txt`), the driver waiting for it. Merged as c99c41a
  (TT-SAL/taskdeck#81).
- **H5 (the lead, 4dde914):** `facade_json.rs`'s backup status test takes B2's two new
  `BackupStatus` fields by default.
- **H5 (the lead, 8b3dbfd):** `android/ci.sh` runs a Gradle run again, at most twice, when Maven
  Central answered `429 Too Many Requests` (#83 and #84 each lost a round of the stage job to it).
- **H7 (builder O, 24a8953):** `E2eSteps.lockedSync` wants "Not synced since" again, the job's
  sync time now kept across processes (a-1; decision H6 ends).
- **H9 (the lead):** the notes' spec text due written into `bridge.md` (`CHANGES.md`'s rows of
  2026-11-30); j1-5 and lead-3 left to the owner (Q5), p2a-6 needs the page's words.

## Token ledger

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W1 (wf_cdf40613-7b8): G1 0.32 M (`sonnet`), J1 1.41 M (cache writes 1.24 M); no continuation needed | 2 | 0.67 M | 1.73 M | 1.73 M | 1.73 M |
| W2 (wf_998d2d06-5b3): P2a 0.38 M (`sonnet`), P2b 0.81 M (cache writes 0.67 M); in the worktree `taskdeck-m2` beside M1's CI | 2 | 0.62 M | 1.19 M | 1.19 M | 2.92 M |
| W3 (wf_edadc944-b25): S3 alone (cache writes 0.24 M); in the worktree `taskdeck-m3` beside M2's CI | 1 | 0.29 M | 0.35 M | 0.35 M | 3.27 M |
| W4 (wf_2f33bc92-522): R4 alone (cache writes 0.20 M); in the worktree `taskdeck-m4` beside M3's CI | 1 | 0.26 M | 0.30 M | 0.30 M | **3.57 M** |

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_2f33bc92-522 | W4: R4, brief `r4-reminders.md`, in the worktree `taskdeck-m4` | done (20 min, 98 tool uses) | 804cbf5: reminders (§15): the pure `Scheduler` (the window, missed reminders within the hour, notified for 24 hours, snoozes), the device-protected `reminders.json` (replaced whole, read as empty when malformed or oversized, no board text), one exact alarm rescheduled at every event of §15.3 through M3's marked places, `AlarmReceiver` (the locked path, the verify sync, posting only what the recomputation lists, each key once, `finish()` within 9 s), the channels and texts of §15.5 with private notifications, Done and Tomorrow behind `setAuthenticationRequired(true)` and Snooze from API 31, `ActionReceiver` (the action stored first, submitted at most once), the sync-problem notification, `POST_NOTIFICATIONS` asked once; the `rehearsal` build type (`app.taskdeck.phone.rehearsal`, the release Rust build) and `android/ci.sh rehearsal` (a throwaway EC key made by `keytool` outside the repository, the password only in the environment, `apksigner verify`, the key deleted); the CI step. JVM tests `SchedulerTest` (23 cases of the new `reminder-schedule.json`), `DpStoreTest`, `ReminderTextTest`; instrumented `RemindersTest`, first run in CI. Findings r4-1 to r4-7. The lead (48278ae): `actions/upload-artifact` allowed by the workflow checker and the two APKs uploaded (r4-4) |
| wf_edadc944-b25 | W3: S3, brief `s3-screens.md`, in the worktree `taskdeck-m3` | done (22 min, 84 tool uses) | 5e257f3, d6a8f33: `PairActivity` (join and re-pair, the address field taking paste, `CodeField` and the SAS field of §13.3, the code zeroed from the `Editable` to `callSecret`), `DevicesActivity` (every row of §13.1 from the pure `DevicesModel` by API level, the Rejoin line, "add a device" on the secure window), `HealthActivity`; `FLAG_SECURE` on Pair and Devices; `AdminClient` (`authed` through the framework `BiometricPrompt`, `BIOMETRIC_STRONG` only, the 30,000 ms window, once per success); background work (§14: `set_foreground`, the default-network callback, `SyncJobService` and the two jobs, `SystemReceiver` with the six actions); the host's end-to-end driver `android/e2e/driver.mjs` (the standby on loopback, a devicectl desk with the system clock, `adb reverse`, `@HostDriven` `E2eSteps` one `am instrument` run per step, data in through `run-as`): pair, an edit each way, the harness again on the paired board, revoke. JVM tests `CodeRulesTest`, `AuthWindowTest`, `DevicesModelTest`, `JobPlanTest`; instrumented `ScreensTest`, `JobsTest` and the driver's steps, first run in CI. Findings s3-1 to s3-6. The lead's run in the worktree: clippy, `unit`, `link`, `apk-size` (13.96 MB), `reads` |
| wf_998d2d06-5b3 | W2: P2a ∥ P2b, briefs `p2a-page.md`, `p2b-shell.md`, in the worktree `taskdeck-m2` | done (31 min, 235 tool uses) | P2a (64ac38f, 53cfd26, e1c362c, 5c094dd): the fork base committed alone (SHA-256 checked), then S-01 to S-20 and A-01 to A-09; the policy's script hash; `ttHtml` and `syncText` between their markers; `tt-policy.json` (98 cases) and `sync-line.json` (43 cases); 12 Node tests (the vectors and the fork's text-provable results). P2b (0588632, 7733c07): `PageAssets` and `AssetRules` (§7, never `null`), `checkPageCsp` writing `BuildConfig.PAGE_CSP`, the 28 sky symbols copied by Gradle, `WebViewCheck` and the update screen, `WebViewSetup` (§9.2, §9.3, the service-worker settings), `PAGE_GUARD` (`android/page/guard.js`, §9.6), renderer crashes, the photo picker, `PlaceFinder`, `PageBridge` (§5.2's checks, page loads, `hello`), `BridgeRouter`, the two worker threads, the Kotlin rows (place, prefs, screen), the `Watcher` and its events, three `call` names (`sync_data`, `notices_data`, `changed_data`), stub screens. Instrumented: `StartupCheckTest` (API 26: the update screen, no WebView), `PageFlowTest` (open, a quick-add through the page's own controls, seen in the page and in `GET /api/state`, found again after `am force-stop`), `ExfiltrationTest` (§10). Findings p2a-1 to p2a-7, p2b-1 to p2b-8. The lead's run in the worktree: 35 Rust tests, clippy, `unit` (with the Node tests), `link`, `apk-size` (13.95 MB) |
| wf_cdf40613-7b8 | W1: G1 ∥ J1, briefs `g1-gradle.md`, `j1-jni.md` | done (49 min, 256 tool uses) | G1 (5febdb0, 76454b4): the Gradle project (Gradle 9.6.1 with its checksum, AGP 9.5.2, built-in Kotlin with `kotlin-stdlib` 2.2.10, `androidx.webkit` 1.18.0, the verifier's AAR 0.2.0 vendored as a Maven layout, 241 components verified by SHA-256, the tamper check failing the build), the `full` flavour with `fullDebug` (`--features test-trust`, cargo `dev`) and `fullRelease` (cargo `--release`, R8), 16 KB pages, the manifest of §12.2 and §12.3, `android/ci.sh` (`unit`, `link`, `apk-size`, `emulator-build`, `instrumented <api>`), the emulator job building before the boot and running the instrumented tests (60 min). Release APK 13.75 MB. J1 (f466f0d, 204d451, 35cbee9): the nine entry points and `JNI_OnLoad` under `catch_unwind`, strict UTF-16 strings, the envelope, `open`, the zone, the Rust routes (1 to 5, 8 to 11, the 17 verbs, §6.6's refusals, the request-key cache, §6.5's mapping), every `call` row with §11.4.1's serialiser, `callSecret` zeroed, `reminders`; `AndroidKeyStore` and `ld.wrap`; `KeyVault`, `CoreHost`, `ZoneBuilder`, `OpenConfig`, `TaskDeckApp`. 32 Rust tests, 8 JVM tests; instrumented `KeyVaultTest`, `CoreHostTest`, `BeforeOpenTest`, `ProcessDeathTest` (two runs around `am force-stop`), `LibraryLoadsTest`, first run in CI. Findings j1-1 to j1-11, g1-1 to g1-4. The lead moved `reminders` into its own file (the `reads` check refuses a `#[path]` beside an inline module) |

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|
| TT-SAL/taskdeck#65 | M4: reminders, the rehearsal build type, the two APKs as CI artifacts (`actions/upload-artifact` allowed by the workflow checker, noted in `foundation.md`). CI green at the first round: at API 26 24 of 24 and at API 36 27 of 27 instrumented tests (`RemindersTest` among them), the end-to-end flow at both, both artifacts uploaded | 18ffdff |
| TT-SAL/taskdeck#64 | M3: the native screens, authentication, background work, the end-to-end driver. CI round 1: at API 26 the app's periodic job reopened the core inside `BeforeOpenTest` (lead-2), at API 36 a test counted the platform's own `EditText` filter (fixed, b69832f); round 2: every join refused with `device/folder_unlockable`, std has no file lock on Android (lead-3; `device:` commit a182b47, noted in `device.md`); round 3: the driver looked for the phone in the desk's device list too early (fixed, 736637d); round 4 green: at API 26 20 of 20 and at API 36 23 of 23 instrumented tests, the post-death runs, and the driver's every step at both levels (pair with the Keystore's `ld.wrap` made, an edit each way, the harness again on the paired board at API 36, revoke) | eedec9d |
| TT-SAL/taskdeck#63 | M2: the forked page, the hardened WebView, the asset origin, the bridge's Kotlin side, the watcher, the exfiltration harness. CI green at the first round: at API 36 15 of 15 instrumented tests (the sink empty; an edit through the page's own controls reached the facade and was on the page again after `am force-stop`), at API 26 12 of 12 (the update screen for WebView 58, no WebView) | e14ee08 |
| TT-SAL/taskdeck#62 | M1: the Gradle project, the runtime behind JNI, the Keystore key store, the emulator job's instrumented tests. CI round 1: `Stage android` failed on the runner's `ANDROID_SDK_ROOT` (fixed, 79b9a1a), `Stage engine` on a push run met the engine's seed (above); round 2: the key store's host tests on Windows (a directory cannot be opened there; fixed, 64a7613); round 3 green on every job, the instrumented tests 11 of 11 at API 26 and at API 36 and the edit found after `am force-stop` at both | 2900806 |

## Gate

`scripts/gates/android.gate` (and `android-shell.gate`, which this stage takes in). Under the
owner's model the agents' check is the end-to-end tests above. What the lead runs for each pull
request: the CI jobs it triggers (the `android` stage job and both emulator jobs), read by the lead;
`cargo test --locked -p taskdeck-android` and `cargo clippy --locked -p taskdeck-android
--all-targets -- -D warnings`; `bash android/ci.sh unit` and `bash android/ci.sh link`.

## Open questions for the owner

None. Told to the owner at the end of the stage: the engine's simulator seed (above, "Needed from
other stages"), which can turn any pull request that touches a shared file red; the `device:` commit
of TT-SAL/taskdeck#64 (the lock on Android), made inside the milestone's pull request because the
session has one branch and the guard refuses a force-push; the `foundation` change of
TT-SAL/taskdeck#65 (`actions/upload-artifact`).

## Commands

- The crate: `cargo test --locked -p taskdeck-android`, `cargo clippy --locked -p taskdeck-android
  --all-targets -- -D warnings`
- The tools: `bash scripts/dev-setup.sh android`, then `eval "$(bash scripts/dev-setup.sh --env)"`
- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a finished workflow: `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`

## Changes by later stages

- **2026-11-30, by stage `hardening` (builder P, H17, low 34): `.github/workflows/ci.yml`.** The android job's
  two uploads, `taskdeck-release-unsigned` and `taskdeck-rehearsal`, are skipped for a pull request from a
  fork. Test: `scripts/tests/test-workflow-fork-uploads.sh`.

- **H17 (builder E2, 2026-11-30), changes from the second outsider review in this stage's paths:** the vendored platform-verifier AAR, its Gradle repository, dependency and verification entries and the `initPlatform` entry are removed, and the shell passes `bundled` at every API level (finding H3; `bridge.md` §12.6, `android/vendor/README.md`); `ttHtml` refuses an `on*` attribute after a slash or a quote (unverified lows 26 and 30); the phone's default device name is `Build.MODEL` only (L9). Tests: `scripts/tests/test-android-no-platform-verifier.sh`, `OpenConfigTest`, `NativeSurfaceTest`, the vectors `tt-policy.json`. Details: `hardening.md`, H17-E, builder E2.

- **H20 (builder, 2026-12-01), `docs/sync/runbooks/install-android.md`:** "A release" signs only from `~/taskdeck` at the verified tag and sets `TAG` itself; step 4 and 5 cover a failed keygen and the `.sha256` file; step 10 lists the successful last line; step 11 names `adb` in full and the January 2027 developer verification; steps 13 and 14 (revoke USB debugging; never sign a build of a run after the cutover). Items in `hardening.md`, H20.

# S3: pairing, the native screens and background work

Milestone M3, plan §6.10 items 3 and 4. Common rules: `README.md` beside this file. Task id `s3` (a
continuation agent, if one runs, is `s3b`). You own `android/` and `crates/taskdeck-android/`
(M1 and M2's code: read `docs/sync/status/android.md`, notes.md and their commits first).

## Goal

The phone pairs itself with a board, shows and administers it from native screens, and syncs while
visible and in the background. **The check (CI's emulator jobs), the owner's flows:** a pairing and
an edit both ways with a `taskdeck-devicectl` desktop through `relay/standby.js`, and a revoke. The
host's standby is reached from the emulator through `adb reverse`, so the phone's `fullDebug`
build (`test-trust`) connects to `http://127.0.0.1:<port>` as `device.md` §11.1 allows on loopback.

## Before you start: what M1 and M2 left you

- You work in the worktree `/home/user/taskdeck-m3` on its local branch `android-m3`, built on M2's
  commits; M1's pull request (TT-SAL/taskdeck#62) and then M2's are in CI meanwhile, and the lead
  merges what their CI rounds change into your branch later. Commit, never push.
- M1: `CoreHost.ensureOpenAsync(context) { state -> }`, `CoreHost.lifecycle` (the thread for
  `set_foreground`, `notify_resume`, `set_zone`), `ZoneBuilder.text(...)`; every `call` row of
  §11.4 answers from the real facade with §11.4.1's JSON (`crates/taskdeck-android/src/
  device_backend.rs`, `facade_json.rs`); `callSecret` takes the code as a `ByteArray` it zeroes.
  The first real `AndroidKeyStore` traffic is your pairing: its `create` runs on the device's sync
  thread through `KeyVault` (notes j1-6).
- M2: `MainActivity` shows the page in the hardened WebView; `PageBridge`, `BridgeRouter`,
  `PageAssets`, the `Watcher` (it already calls `set_foreground` and `set_zone` at `onStart`); the
  `call` names `sync_data`, `notices_data`, `changed_data` (notes p2b-1); `PairActivity`,
  `DevicesActivity` and `HealthActivity` are stubs (not exported; `FLAG_SECURE` on the first two)
  that `POST /api/screen` starts, and yours to fill. Test hooks: `PageBridge.firstDayMarks`,
  `MainActivity.shown`, `hasWebView()`, `webViewForTest()`, `PageAssets.foreign()`, and
  `PageDriver` (androidTest) to drive the real page with `evaluateJavascript`.
- `android/ci.sh instrumented` runs every instrumented test, then two second runs after
  `am force-stop` (M1's and M2's); add the end-to-end driver at the marked place. `android/ci.sh
  unit` runs the page's Node tests (`node --test 'android/page/test/*.test.mjs'`).
- The briefs README's rules on tokens hold: long builds in the background, logs through `tail`.

## Read

`bridge.md` §4.2, §4.4, §11.4 (the rows these screens call), §12.2 and §12.3 (the components you
add to the manifest), §13 in full, §14 in full; `device.md` §17.8, §17.9, §17.10, §18.3 (pairing:
N is the phone, E the desktop: E shows the code and the six digits, N types both), §19.1 and §19.2
(devicectl: `--clock system`, its JSON-lines protocol and its commands), §20.1; `tests/e2e/
first_sync.rs` (how two devicectl processes pair, and the phases `status().pairing` passes through)
and `tests/e2e/harness/` (how the standby is started and its port taken) as examples, not to edit.

## What to build

1. **The native screens** (§13.1, plain framework views, `android.app.Activity`): `PairActivity`
   (join and re-pair: the relay address field that accepts paste, BRIDGE-CODE-002; the `CodeField`
   of §13.3, BRIDGE-CODE-001; the device name; the SAS field; progress from `status().pairing`;
   Join through `callSecret join` with the code only in zeroed `CharArray`/`ByteArray`,
   BRIDGE-GEN-007; Cancel), `DevicesActivity` (every row of §13.1's table, each only where its
   "Needs" column allows, below API 30 the text "This needs Android 11 or later. Use a desktop.";
   BRIDGE-SCREEN-001, -002), `HealthActivity` (its readouts and the Samsung "never sleeping apps"
   walk-through as text); `FLAG_SECURE` on Pair and Devices before their first content
   (BRIDGE-SCREEN-003); the screens refresh on the watcher's `status`, `banners` and `pairing`
   counters. `AdminClient` (§11.4, §13.2): `call`, and `authed` with the framework
   `BiometricPrompt`, `BIOMETRIC_STRONG` only, no device credential, the 30,000 ms rule, once per
   success (BRIDGE-AUTH-001). The page reaches the screens only through `POST /api/screen` (M2).
   Words: §13's own texts where it gives them; plain and short elsewhere.
2. **Background work** (§14): `set_zone` then `set_foreground(true)` at `MainActivity.onStart`,
   `set_foreground(false)` at `onStop`, `notify_resume` from the default-network callback
   (BRIDGE-BG-003); `SyncJobService` and the two jobs of §14.2 with exactly those parameters
   (BRIDGE-BG-001; the reminder reschedule and the sync-problem check of its worker come with M4:
   leave a marked place); no foreground service, no other alarm (BRIDGE-BG-002). The manifest gains
   `SyncJobService` (not exported, `BIND_JOB_SERVICE`) and `SystemReceiver` (exported, the filter of
   §12.3, every other action ignored, BRIDGE-MAN-002; it reschedules the periodic job after boot;
   the alarm parts come with M4). Every `PendingIntent` explicit and `FLAG_IMMUTABLE`
   (BRIDGE-MAN-003).
3. **The end-to-end driver on the host**, `android/e2e/` (Node 22, no npm packages): starts
   `relay/standby.js` on a loopback port as `tests/e2e/harness/standby.rs` does, runs
   `adb reverse tcp:<port> tcp:<port>`, starts `taskdeck-devicectl run … --clock system --name desk`
   (built by `cargo build --locked -p taskdeck-device --features test-trust --bin
   taskdeck-devicectl`) and drives it over its JSON lines, and runs instrumentation steps on the
   phone (`adb shell am instrument -w -r -e class <class>#<method> -e <key> <value> …`). Data the
   phone's test must receive while it runs (the six digits) goes into the app's files through
   `adb shell run-as app.taskdeck.phone …` (the `fullDebug` app is debuggable), which the test
   polls; data the phone reports comes back in the instrumentation's status output. The flow:
   - the desk creates a board on the standby and starts pairing (`pair_start`: address and code);
   - the phone's test joins with them through `Native.callSecret("join", …)` (the same call the Pair
     screen makes), the desk shows the six digits, the driver hands them to the phone, the phone
     calls `join_sas`, the desk confirms (`pair_confirm`); both reach `done` and the phone's mode is
     `synced` (and its `ld.wrap` exists: the Keystore key store end to end);
   - an edit on the phone (through `Native.request` `POST /api/command`, the page's route) reaches
     the desk, and an edit on the desk reaches the phone (seen in `GET /api/state`);
   - the desk revokes the phone (`revoke` with `replace: false`); the phone ends with the stop
     `Revoked` in `status().engine.stops`;
   - each step bounded by a generous timeout; the phone polls every 30 s while live, so allow for it
     (`set_foreground(true)` from the test, `notify_resume` where it shortens a wait).
   Then, before the revoke, run M2's exfiltration harness once more on the API 36 emulator with the
   paired board on the phone (BRIDGE-HARN-002). At API 26 the same pairing flow runs (it needs no
   WebView); the harness only at API 36.
4. **CI.** `android/ci.sh`: `emulator-build` also builds `taskdeck-devicectl`; `instrumented <api>`
   runs the driver after M1 and M2's runs. The emulator job's step order in `ci.yml` stays: build,
   boot, `instrumented`. Node 22 is on the runner as `relay/ci.sh` finds it (read how).
5. **Tests on the host**: JVM unit tests for the pure parts (the code field's filter, the 30,000 ms
   rule as a function of time, the row rules of §13.1 by API level).

## Done

Green as `README.md` says; `cd android && ./gradlew assembleFullDebug assembleFullDebugAndroidTest
assembleFullRelease` passes; the driver's host side runs here as far as it can without an emulator
(the standby starts, devicectl creates a board and starts a pairing; then it stops at the first
`adb` call with a clear message). Commit and push as you go.

Answer with: `done`, the flow's steps and the timeout of each, `not_done`, `next`.

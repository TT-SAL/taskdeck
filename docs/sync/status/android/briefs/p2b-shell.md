# P2b: the page in the hardened WebView, on the real bridge

Milestone M2, plan §6.6 items 3, 4 and 5 (the start-up check), §6.10 items 2 and 5. Common rules:
`README.md` beside this file. Task id `p2b` (a continuation agent, if one runs, is `p2bb`). **You
run at the same time as P2a**, who forks the page (`android/page/index.html`, its Node tests and two
vector files). You own the rest of `android/` and `crates/taskdeck-android/` (M1's code, by J1 and
G1: read `docs/sync/status/android.md` and M1's commits first). Stage only your own files by name.

## Goal

`MainActivity` shows the forked page in a WebView hardened as `bridge.md` §9, served from the asset
origin of §7, talking to the real device runtime over the bridge of §5 and §6, with the page's
preferences of §8.4, the place of §6.4.5, the photo picker of §9.8 and the exfiltration harness of
§10. **The check (CI's emulator jobs):** at API 36, the page boots (`hello`), shows the local board,
an edit made through the page's own controls or its own `api()` reaches the facade and shows on the
page and in `GET /api/state`, and survives the process being killed; the exfiltration harness
passes (BRIDGE-HARN-001; a paired board comes in M3); at API 26 (WebView 58), the start-up check
shows the update screen and creates no WebView (BRIDGE-WV-002).

## Before you start: what M1 left you

- `CoreHost.ensureOpenAsync(context) { state -> }` opens on the `lifecycle` thread;
  `CoreHost.lifecycle` runs `set_foreground`, `notify_resume` and `set_zone`; the zone argument of
  `set_zone` is `{"zone": <ZoneBuilder.text(...)>}`. `KeyVault.attach(context)` is done by the app.
- The Rust rows answer already (`crates/taskdeck-android/src/device_backend.rs`); `facade_json.rs`
  serialises `DeviceStatus` by §11.4.1; the picture rows answer `503 bridge/not_built` (notes j1-2).
- `android/ci.sh instrumented` runs every instrumented test, then `ProcessDeathTest#b_…` again after
  `am force-stop`; add your own second-run tests the same way, at the marked place.
- Gradle: regenerate `android/gradle/verification-metadata.xml` from an **empty** Gradle home when
  you add a dependency (`android/README.md`, notes g1-4); you should need none. Maven Central may
  answer 429 through the container's proxy: retry (G1's flags are in `android/README.md`).
- The `reads` check of CI (`bash scripts/ci/reads.sh`) refuses a `#[path]` in a Rust file that also
  holds an inline `mod … { }`; run it before you commit Rust.

## Read

`bridge.md` §4.2, §4.4, §5 in full, §6 in full, §7 in full, §8.4, §9 in full, §10 in full, §12.2 and
§12.3 (what the manifest must keep), §20 (`device.md`'s side), §21 (Kotlin); §8.2 and §8.3 only as
far as you need to know what the page sends. `device.md` §17.3 (the change counters), §17.5, §17.6.

## What to build

1. **The asset origin (§7).** `PageAssets` for `/`, answering every request itself and never `null`
   (BRIDGE-ASSET-001): the page with `<!--td-prefs-->` replaced as §7.2 says and §7.2's headers; the
   28 sky symbols copied by Gradle from `weather_svgs_2/` (read only; the build fails when one is
   missing; served only for a stem of the fixed set, BRIDGE-ASSET-002); `/bg-<id>.jpg` through
   `Native.picture` (BRIDGE-ASSET-003: today it is empty, so the 404); the 404 and 403 of §7.1;
   `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`.
   Gradle copies `android/page/index.html` and `guard.js` into the APK's assets `page/`.
2. **The policy (§9.4).** The Gradle task `checkPageCsp`, run by every build: computes the script
   hash of `android/page/index.html`, fails when the `<meta>` policy's hash differs (BRIDGE-CSP-002),
   and writes the header policy into `BuildConfig.PAGE_CSP` (BRIDGE-CSP-001).
3. **The WebView (§9).** The start-up check and its update screen (§9.1, BRIDGE-WV-001, -002); every
   setting of §9.2 before the first `loadUrl`, the two manifest meta-data entries, no debugging in a
   release build (BRIDGE-WV-003, -004); every client callback of §9.3 (BRIDGE-WV-005, -006);
   `PAGE_GUARD` in `android/page/guard.js` with the five steps of §9.6, registered with
   `addDocumentStartJavaScript` before the first `loadUrl` (BRIDGE-DOC-001, -002); renderer crashes
   (§9.7, BRIDGE-WV-007); the photo picker (§9.8, BRIDGE-WV-008: the chosen image is handed back to
   the page, which crops it and posts it to `POST /api/background`; that route answers "not
   available yet" until `device`'s pictures exist, M1's choice).
4. **The bridge (§5).** `PageBridge` registered only with `WebViewCompat.addWebMessageListener`,
   object `TaskDeckBridge`, the one origin rule (BRIDGE-MSG-001 to -003); the envelope checks of §5.2
   that are the shell's (the Rust side re-parses: M1); page loads, `ready` and `hello` (§5.6, §5.8,
   BRIDGE-MSG-010, -013, BRIDGE-EVT-001); the two worker threads `bridge-io` and `bridge-slow`
   (§4.4, BRIDGE-PROC-007, BRIDGE-MSG-009); `BridgeRouter` and the route table (§6.1, §6.2,
   BRIDGE-ROUTE-001): the Rust rows passed to `Native.request` unchanged, the Kotlin rows answered
   here: row 2's `here.at` (§6.4.2), row 6 `POST /api/place` (§6.4.5 with the platform's location,
   BRIDGE-ROUTE-004, -005), row 7 `POST /api/prefs` (§8.4: the `page_prefs` file, only `mode` is
   kept in this stage, BRIDGE-PREF-001), row 12 `POST /api/screen` (§6.4.7, BRIDGE-ROUTE-006: the
   three activities of §13 by explicit intent; create `PairActivity`, `DevicesActivity` and
   `HealthActivity` as minimal stubs, not exported, with `FLAG_SECURE` on the first two, which M3
   fills in).
5. **The watcher and the events (§4.4, §5.4).** A `watcher` thread on `Native.waitForChange` that
   pushes `changed` (BRIDGE-EVT-002), `sync` and `notices` (BRIDGE-EVT-003), `weather` and `picture`
   to the current page load, each to every new load among its first events, and reloads the WebView
   when the mode differs from the load's `hello` (BRIDGE-EVT-005). The sync data and the notices data
   of §5.4 need `Published::pending_marks()` and `Published::notices()`, which no `call` row returns:
   add to the library two `call` names, `sync_data` and `notices_data`, that build exactly §5.4's
   tables in Rust from the facade (record the addition in notes.md as a change to §11.4's table;
   the page cannot reach `call`). `set_foreground` on `onStart`/`onStop` and `set_zone` at every
   `onStart` (§12.7) go through the `lifecycle` thread.
6. **The page's tests.** When P2a's `android/page/test/` exists, add its command
   (`TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/`) to `android/ci.sh unit`.
7. **Tests.**
   - Kotlin JVM unit tests: `BridgeRouter` against the route table (every row, every §6.6 refusal
     that the router answers), `PageAssets`' path rules (as far as they run without Android),
     the `td-prefs` replacement, the zone and place rounding.
   - Instrumented, API 26 and API 36: the start-up check (at API 26 it fails and shows the update
     screen with no WebView; at API 36 it passes).
   - Instrumented, `@RecentWebView` (API 36 only): **the open-and-edit flow** above, driven by
     `ActivityScenario` and `evaluateJavascript` (or espresso-web) on the real page: wait for the
     `first_day` mark or the day to paint, create an item through the page (its own `api()` with a
     `create` verb, or its controls), see it in the page's DOM and in `Native.request` `GET
     /api/state`; then the process-death pair run by `android/ci.sh` (as M1 did) finds it again
     through the page. **The exfiltration harness** `ExfiltrationTest.kt` (§10: the sink of §10.1
     in the test process, every attempt of §10.2, the six conditions of §10.3).
   Any instrumented test must be robust on a slow emulator (generous waits on conditions, never on
   fixed sleeps alone).

## Done

Green as `README.md` says; `cd android && ./gradlew assembleFullDebug assembleFullDebugAndroidTest
assembleFullRelease` passes; `bash android/ci.sh unit`, `link` and `apk-size` pass. Commit and push
as you go. If a harness attempt cannot be closed by the page, the policy, `PAGE_GUARD` or §9.2's
settings, say so at once in notes.md and your answer (§10.4: it blocks the stage).

Answer with: `done`, what each instrumented test checks, the additions to the `call` table,
`not_done`, `next`.

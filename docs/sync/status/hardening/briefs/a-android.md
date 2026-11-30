# Brief A: the phone's rehearsal fixes (task 2, milestone H2)

Agent A, `opus` at `medium`. Worktree `/home/user/taskdeck-a` (branch `hard-a`),
`CARGO_TARGET_DIR=/home/user/target-2`. Read `README.md` beside this file first. Commits: `android:`.

The owner ran the rehearsal on 2026-11-29 on a phone with Android 10 (API 29, WebView 157). The
causes below were traced in `docs/sync/status/release/rehearsal-2026-11-29.md` (file and line of
`day-planner` at 5fae1c7, still valid): do not trace them again. Each fix comes with a CI test that
would have caught it, so that no second rehearsal is needed. The emulator does not run in this
container (no virtualisation): CI's emulator jobs (API 26 with WebView 58, API 36 with WebView 133)
run your instrumented tests; here run what can run. Set up the tools with `bash scripts/dev-setup.sh
android`, then `eval "$(bash scripts/dev-setup.sh --env)"`.

## 1. r-1: the page loses its styles (confirmed)

`PAGE_GUARD` step 3 (`android/page/guard.js`, about lines 55 to 63) removes every added node that
*contains* a `meta[http-equiv]`: `if (unwanted(node) || node.querySelector(SELECTOR))
node.remove();`. The page's own `<head>` holds the CSP `<meta http-equiv>` that `bridge.md` §9.4
requires, so the whole head goes, the `<style>` with it. **Fix:** remove the offending elements,
never the container: `if (unwanted(node)) node.remove(); else for (const el of
node.querySelectorAll(SELECTOR)) el.remove();`. Removing the CSP meta after it was parsed does not lift
its policy, and the header sends the same policy. **Test:** an appearance check in the emulator tests
(in `PageFlowTest` or `ScreensTest`, at API 36): `document.head` exists, `document.styleSheets.length
== 1`, `getComputedStyle(document.body).backgroundColor == 'rgb(15, 17, 19)'`, and no
`meta[http-equiv]` and no banned element survives a node added at run time that contains one (the
guard's purpose holds). If `android/page/` has Node tests of the guard, add a case there too. The
policy's script hash is checked by the build (`checkPageCsp`): if `guard.js` is hashed into the
policy, the build tells you what to update.

## 2. r-2: the phone's own picture

The picture and the crop frame are drawn only by the CSS that r-1 removed; the API 29 path
(`ACTION_GET_CONTENT`, `MainActivity.kt` about lines 311 to 339) looks right. **Test:** an
instrumented test that feeds the picker path a test `content://` image URI (a small JPEG the test
provides through a test `ContentProvider` or the app's own test assets), and checks that
`status().picture` reaches `ready` and `#field` has a `background-image`. If it fails with the
styles back, the next suspect is `allowContentAccess = false` (`WebViewSetup.kt` about line 65) and
the `content://` upload; fix the smallest thing that makes the test pass without widening what the
page may load (`bridge.md` §9.3; the exfiltration harness must stay empty).

## 3. r-3 and r-11: pairing stalls behind a native screen (likely)

The Pair screen is an activity of its own (`Screens.kt` about line 151). Opening it stops
`MainActivity`, whose `onStop` calls `set_foreground(false)` (`MainActivity.kt` about lines 102 to
106 and 121 to 131, BRIDGE-BG-003); no native screen ever calls `set_foreground(true)`, and the
device holds every `Connect` on Android out of the foreground (`crates/taskdeck-device/src/net/mod.rs`
about lines 265 to 267). So a join never reaches `Done` (it waits for the engine's own `DeviceAdded`,
`device.md` §18.3), and adding a device from the phone's Devices screen (API 30 and later) stalls
the same way (r-11). **Fix:** "foreground" means *any TaskDeck activity is started*: a
started-activity counter (in `CoreHost` or beside it), raised and lowered in `MainActivity` and in
`NativeScreen`'s `onStart`/`onStop`; `set_foreground(true)` when it goes 0 to 1 and
`set_foreground(false)` when it goes 1 to 0, on the lifecycle thread (a plain `set_foreground(true)` in
`PairActivity.onStart` is not enough: `MainActivity.onStop` runs after it). In `PairActivity`: on
`done` show "Paired." and close; once the join is persisted, hide Cancel (it has nothing left to
cancel, `pairing.rs` about lines 346 to 358). **Tests:** a JVM test of the counter (two activities
overlapping in the order Android starts and stops them keeps the foreground true throughout); and a
step of the host's end-to-end flow (`android/e2e/driver.mjs`, `E2eSteps.kt`) in which the phone joins
*through the Pair screen* with `MainActivity` stopped behind it and reaches `done` without a restart
(the present `pair` step joins without the screen, which is why CI never saw r-3).

## 4. The rehearsal's untested steps: background sync with the phone locked

The owner could not run steps 42 to 46 of `docs/sync/runbooks/rehearsal.md` (read them). Make them
steps of the host's end-to-end flow, after the edits both ways, at both API levels where the
commands exist (say in a comment where one does not): the phone synced; the screen off and the
device forced idle (`input keyevent KEYCODE_SLEEP`, `dumpsys deviceidle force-idle`); the desk renames
a task; the app's periodic job run by force (`cmd jobscheduler run -f`); then, with the network cut
(airplane mode or Wi-Fi and data off, whatever the emulator image allows), the app opened: the
rename is there and the sync line says `Not synced since`; the network back: the line says `Synced`
within a minute. Read the phone's state without bringing the app to the foreground before the step
that opens it (a phone step that reads the facade from `CoreHost` without `set_foreground`, or the
files through `run-as`): the point is that the background job alone carried the rename.

## Spec text due

BRIDGE-DOC-001 (§9.6 step 3, r-1), BRIDGE-BG-003 (§14.1, r-3: "while any of the app's activities is
started"), and m3-2's two rows of §13.1 ("Join a board", "Open Health"): write in your report what each
should say; do not edit `bridge.md`.

## Done means

`cargo test --locked -p taskdeck-android`, `cargo clippy --locked -p taskdeck-android --all-targets
-- -D warnings`, `bash android/ci.sh unit` and `bash android/ci.sh link` pass in your worktree; the
instrumented tests and the driver's new steps compile (`bash android/ci.sh emulator-build` if it
runs here); each new test fails without its fix where it can run here (say which only CI can show).
Change only `android/` and `crates/taskdeck-android/`.

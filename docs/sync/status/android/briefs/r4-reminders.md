# R4: reminders, then the release and rehearsal APKs

Milestone M4, plan §6.10 items 6 and 7. Common rules: `README.md` beside this file. Task id `r4` (a
continuation agent, if one runs, is `r4b`). You own `android/` and `crates/taskdeck-android/`
(M1 to M3's code: read `docs/sync/status/android.md`, notes.md and their commits first), and the
small CI change of part B.

## Before you start: what M1 to M3 left you

- You work in the worktree `/home/user/taskdeck-m4` on its local branch `android-m4`, built on
  M3's commits; M2's and then M3's pull requests are in CI meanwhile, and the lead merges what their
  CI rounds change into your branch later. Commit, never push.
- `call("reminders", {"from_ms", "until_ms"})` answers already, with §15.2's records
  (`crates/taskdeck-android/src/reminders.rs`, tested on the host: notes j1-9); `submit_intent`
  answers through `submit_json`.
- M3 left marked places for you in `SyncJobService.run` (the reminder reschedule and the
  sync-problem check of §14.2's worker), `Watcher.loop` (the debounced reschedule on
  `Changes.view`, the sync-problem notification of §15.7) and `SystemReceiver` (the alarm chain on
  boot, time, zone, package and exact-alarm events); `CoreHost.ensureOpen` schedules the periodic
  job after each open (add the reschedule and the action queue there too). The Health screen has an
  "Allow notifications" button from API 33.
- `android/ci.sh instrumented` runs every instrumented test except `@HostDriven` ones (a
  comma-separated `notAnnotation` list, with `@RecentWebView` below API 30), the two second runs
  after `am force-stop`, then M3's end-to-end driver. Add your tests to the ordinary run.
- The briefs README's rules on tokens hold: long builds in the background, logs through `tail`.

## Part A: reminders (§15)

Read `bridge.md` §12.2 (POST_NOTIFICATIONS), §12.3 (the receivers), §15 in full, §21 (the Kotlin
types `Scheduler`, `ReminderRecord`, `DpStore`, `DpAction`); `core.md` §14.5 only if a record's
field is unclear. Build:

1. **`Scheduler`**, pure (§21, §15.3, §15.4): the next alarm and the due reminders from the records
   and the DP store at a time; the window of 540,000 ms, the hour of missed reminders, notified kept
   24 hours, snoozes. **`DpStore`** (§15.6): `reminders.json` in device-protected storage, written
   by replacing (temporary file, `fd.sync()`, rename), at most 1,048,576 bytes, a parse failure or
   an oversized file read as empty; only §15.6's fields, never a name or other board text
   (BRIDGE-REM-006).
2. **The chain** (§15.3): at most one alarm, `setExactAndAllowWhileIdle(RTC_WAKEUP, T, pi)` (or
   `setAndAllowWhileIdle` when exact alarms are not allowed on API 31 and later), `pi` explicit and
   immutable to `AlarmReceiver`; rescheduled at every event §15.3 lists (BRIDGE-REM-001), through
   M3's marked places.
3. **A firing** (§15.4, `AlarmReceiver`, not exported, `directBootAware`, `goAsync`): the locked
   path before the first unlock (§15.6, BRIDGE-REM-007), else `ensureOpen`, the verify sync of
   5,000 ms in synced mode, the recomputation, posting only what it lists, each key once
   (BRIDGE-REM-002), at most 9 notifications and one `more`, `finish()` within 9,000 ms.
4. **Notifications and actions** (§15.5): the three channels in `TaskDeckApp.onCreate`; the texts
   of §15.5; `VISIBILITY_PRIVATE` with a public version without the name (BRIDGE-REM-004); from API
   31 only, Done and Tomorrow with `setAuthenticationRequired(true)` and Snooze (BRIDGE-REM-003),
   none below; `ActionReceiver` (not exported, `directBootAware`): the action written to the DP
   store first, the notification cancelled, the queue processed when unlocked, each action
   submitted at most once (BRIDGE-REM-005). Every `PendingIntent` explicit and `FLAG_IMMUTABLE`.
5. **Sync problems** (§15.7) and asking for `POST_NOTIFICATIONS` once at the first start with the
   core open on API 33 and later (the `shell` preference `notifications_asked`, §12.2).
6. **Tests.** JVM unit tests of `Scheduler` and the DP store's encoding, against the vector
   families of §19 that M1 left unwritten (`reminder-schedule.json`; the records' family
   `reminder-records.json` only as far as it comes cheaply). Instrumented (API 26 and 36; no
   WebView): a block created through `Native.request` to start a few minutes ahead; the reschedule
   sets the alarm for its `fire_ms` (read back from the DP store's `next_alarm_ms`); a firing run
   through `AlarmReceiver` at that time posts exactly one notification with the reminder's tag
   (`NotificationManager.activeNotifications`) and a second firing posts it again never; Snooze
   through `ActionReceiver` adds the snooze and the later firing posts it; at API 31 and later Done
   through `ActionReceiver` completes the item (seen in `GET /api/state`), and below API 31 the
   notification has no actions. `adb install -g` already grants the notification permission.

## Part B: the builds (§12.1; plan §6.10 item 7)

1. **The unsigned release APK** (`fullRelease`, as `android/ci.sh apk-size` builds it) and the
   **rehearsal APK**: a build type `rehearsal` made from `release` with
   `applicationIdSuffix = ".rehearsal"` (so `app.taskdeck.phone.rehearsal`, §12.1) and the label
   "TaskDeck rehearsal", the same Rust build as `fullRelease` (no `test-trust`, no feature
   arguments), signed with a **throwaway key made at build time**: `android/ci.sh rehearsal`
   generates a fresh keystore with the JDK's `keytool` in a temporary directory outside the
   repository, hands its path and passwords to Gradle through environment variables only, builds
   `assembleFullRehearsal`, verifies the signature with the SDK's `apksigner verify`, and deletes the
   keystore. No key, keystore or password is ever committed, printed or uploaded.
2. **CI artifacts.** In `.github/workflows/ci.yml`'s `android` job, on the Ubuntu runner only: run
   `bash android/ci.sh rehearsal` after the stage checks, then upload the two APKs with
   `actions/upload-artifact`, **pinned by commit** like every action there (find the newest release
   at least seven days old: `git ls-remote https://github.com/actions/upload-artifact 'refs/tags/v*'`,
   then a shallow fetch of that tag into a temporary repository to read its commit date; record the
   pin and its date in `android/README.md`), retention 14 days, names `taskdeck-release-unsigned`
   and `taskdeck-rehearsal`. `bash scripts/tests/run.sh` must stay green (it checks the workflow).
3. `android/README.md`: how the owner installs the rehearsal APK (`adb install`, or from the
   artifact on the phone), that it lives beside a release build under its own id, and that its key
   changes with every build (so a new rehearsal build installs only after the old one is removed).

## Done

Green as `README.md` says; `cd android && ./gradlew assembleFullDebug assembleFullDebugAndroidTest
assembleFullRelease` passes; `bash android/ci.sh rehearsal` passes here and leaves no key behind.
Commit as you go.

Answer with: `done`, what each new test checks, the upload-artifact pin, `not_done`, `next`.

# Stage `android`: findings

Spec findings and places where the parts did not fit, written as they are met (the owner's decision
6 of 2026-11-29, `docs/sync/status/android.md`). Spec text changes only for a format, protocol,
crypto rule or cross-crate API; everything else stays here.

Entry shape:

```
## <task id>-<n>. <one-line title>
- Kind: misfit | spec-wrong | spec-unclear | spec-silent | decision | device-gap | core-fault | seal-fault | relay-fault | platform
- Where: <spec file §section / clause id; facade call; file:line>
- Says / does: <what the spec or facade says; what the code does>
- Done here: <the workaround or decision taken, and where in the code>
- Proposed fix: <spec change (briefly) | device change | none>
```

## lead-1. `TrustRoots::Bundled` reaches no code
- Kind: device-gap
- Where: `bridge.md` §12.6 (BRIDGE-TRUST-001); `device.md` §10.1; `crates/taskdeck-device/src/lib.rs`
  `TrustRoots`
- Says / does: the shell passes `bundled` below API 34 and `platform` from 34; the device's transport
  builds its TLS with the platform verifier whatever `OpenOptions.trust` says, and the device crate
  has no `webpki-roots`
- Done here: the shell passes `trust` as §12.6 says (BRIDGE-TRUST-001 holds on the shell's side)
- Proposed fix: device change (`TrustRoots::Bundled` with `webpki-roots`, pre-approved by plan §3.4)

## j1-1. The serialiser of §11.4.1 names `taskdeck_sync` types
- Kind: spec-silent
- Where: `bridge.md` §12.4 ("taskdeck-android" row), §11.4.1, BRIDGE-JNI-006
- Says / does: §12.4 lists the crate's dependencies without `taskdeck-sync`; §11.4.1 asks for
  `DeviceStatus.engine` (`taskdeck_sync::Status` and its types) to be serialised field by field,
  which needs the types named, and `taskdeck_device` does not re-export them
- Done here: `taskdeck-sync` (a workspace dependency, already linked through `taskdeck-device`)
  added under `backend-device`; `crates/taskdeck-android/src/facade_json.rs`
- Proposed fix: spec change (add `taskdeck-sync` to §12.4's row) or a device re-export

## j1-2. The picture rows answer without the facade
- Kind: device-gap
- Where: `bridge.md` §6.2 rows 4 and 5, §6.4.3, §6.4.4; facade `set_look_dials`,
  `set_own_picture`, `clear_own_picture` (bodies `unimplemented!()`)
- Says / does: the rows call those facade methods, which are not built (`device` task 7)
- Done here: `PageFacade`'s three methods answer `DeviceError { code: "bridge/not_built" }` without
  calling the facade; each row first runs its own checks (§6.4.3's dials, §6.4.4's table), then
  answers `503 {"error":"Pictures are not available on this phone yet."}`. `bridge/not_built` is
  not in §17's catalogue. `picture` answers `""` (`Published::picture()` is `None`).
- Proposed fix: none until `device` builds the pictures; then the three methods call the facade

## j1-3. `Backend` has two methods beyond §21
- Kind: decision
- Where: `bridge.md` §21 (`trait Backend`), §11.2 (`close`, a second `open`)
- Says / does: §11.2 needs the current mode for a second `open` and `shutdown` for `close`; the
  trait of §21 has neither
- Done here: `Backend::mode() -> &'static str` and `Backend::shutdown()`; `crates/taskdeck-android/src/lib.rs`
- Proposed fix: none (or list them in §21)

## j1-4. Messages, codes and limits the spec leaves open
- Kind: spec-silent
- Where: `bridge.md` §5.2, §11.2, §11.3, §11.4, §17, §18
- Says / does: no message for `400 bridge/envelope`; no code for a bad `open` configuration or a
  failed `initPlatform`; no length limit for `open`'s configuration or `call`'s arguments; no
  `request` answer for an unpaired surrogate
- Done here: `bridge/envelope` answers "The app sent a request this phone could not read."; a bad
  configuration is `bridge/bad_args` (a bad zone in it `bridge/zone`); `initPlatform` failing is
  `bridge/platform_init`; configuration and arguments are capped at 65,536 bytes before parsing;
  `request` with an unpaired surrogate answers the `bridge/envelope` 400; a `call` error with no
  message carries its code as the message; a body of a Rust row 8 to 11 that does not match its row
  is `400 {"error":"Could not read that request."}`
- Proposed fix: none (or add them to §17 and §18)

## j1-5. §11.4.1 and BRIDGE-GEN-006 meet in `call`'s values
- Kind: spec-unclear
- Where: `bridge.md` §11.4 (`pair_start`, `status`), §11.3 (`identity.relay_address`), BRIDGE-GEN-006
- Says / does: GEN-006 forbids a pairing code or relay door "in any reply"; §11.4 returns
  `pair_start`'s `code_display` and `DeviceStatus.relay_address` (an address holds the door), and
  §11.3 returns `relay_address`, all for the native screens. Tuples (`(u64, u8)`, `(u32, Dev,
  u64)`) are not named by §11.4.1's rule
- Done here: §11.4 and §11.3 followed as written (the page never reaches `call`); tuples are arrays
- Proposed fix: spec change: GEN-006 to say "any page reply or event, notification, error or
  exception message"; §11.4.1 to name tuples

## j1-6. `jni` 0.22 has no daemon attachment
- Kind: platform
- Where: `bridge.md` §11.5 "Threading", BRIDGE-KEY-005
- Says / does: the key store attaches its thread with `attach_current_thread_as_daemon`; `jni`
  0.22.4 removed daemon attachments (its migration guide, "No Daemon Thread Attachments")
- Done here: `JavaVM::attach_current_thread` (a permanent attachment, detached by `jni` when the
  thread exits); on Android the JVM is never destroyed, so daemon and normal attachments do not
  differ; `crates/taskdeck-android/src/jni_entry.rs` `vault_call`
- Proposed fix: spec change (BRIDGE-KEY-005: "attach … when it is not attached", without "as a daemon")

## j1-7. A second `open` answers less than the first
- Kind: decision
- Where: `bridge.md` §11.2 last paragraph, §11.3
- Says / does: "a second `open` while open answers the current mode with `"already": true`"
- Done here: `{"ok": true, "mode": <mode>, "already": true}`, without `warnings` and `identity`
  (they belong to the open that happened)
- Proposed fix: none

## j1-8. Lines written by the platform verifier and `jni`
- Kind: platform
- Where: BRIDGE-GEN-005; `rustls-platform-verifier` 0.7.1 `src/android.rs` (`Error::from`), `jni`'s `log` calls
- Says / does: the verifier's Android part calls `exception_describe()` (a line in logcat) when a
  JNI call of its own fails; `jni` uses the `log` facade
- Done here: no logger is installed, so `log` writes nothing; `JNI_OnLoad` sets a silent panic hook;
  the verifier's `exception_describe` is outside this crate and stays
- Proposed fix: none here (a verifier option, upstream)

## j1-9. Reminders built in M1
- Kind: decision
- Where: `bridge.md` §15.2, §11.4 `reminders`
- Says / does: the brief allowed leaving them for M4
- Done here: `reminders::record_json` and the `reminders` call are built from
  `Published::reminders` and tested on the host (M4 builds the Kotlin side)
- Proposed fix: none

## j1-10. `delete` of a missing alias
- Kind: spec-silent
- Where: `bridge.md` §11.5 (`delete`), BRIDGE-KEY-002
- Says / does: §11.5 says a missing `ld.wrap` is no error but not what status 1 of
  `KeyVault.delete` means
- Done here: status 1 (no alias) is no error either: the file is still removed
- Proposed fix: none (or say so in §11.5)

## g1-1. `rustls-platform-verifier-android` ships no AAR
- Kind: spec-wrong
- Where: `bridge.md` §12.4 ("vendored as an AAR"); brief g1 item 3
- Says / does: the crate `rustls-platform-verifier-android` 0.2.0 has `include = ["src/*"]` and no Rust code or AAR;
  the Maven artifact (`org.rustls:rustls-platform-verifier:0.2.0`) is hosted on the upstream repository's `maven-archive`
  branch. `github.com` is blocked in the build container (403); `raw.githubusercontent.com` is not.
- Done here: the AAR and POM fetched from the branch's raw URL, vendored as a Maven layout under `android/vendor/maven/`,
  SHA-256 in `android/vendor/README.md` and in the verification metadata
- Proposed fix: none (the spec's "the version `rustls-platform-verifier` 0.7.1 requires" holds: 0.2.0)

## g1-2. The AAR's network security configuration is replaced
- Kind: misfit
- Where: `bridge.md` §12.3 (`network_security.xml`); the AAR's `res/xml/network_security_config.xml`
- Says / does: the AAR's own configuration permits cleartext to about 400 CRL/OCSP hosts so that the platform trust
  manager can fetch revocation lists over HTTP; the manifest merger refuses two `networkSecurityConfig` values.
  §12.3 says no cleartext at all.
- Done here: `tools:replace="android:networkSecurityConfig"` on `<application>`: §12.3's file wins, so revocation
  fetches over plain HTTP made by Android's trust manager are refused (the verifier then soft-fails or reports no
  revocation info; not tested here)
- Proposed fix: none for the prototype; revisit with the hardening stage if a relay's chain needs a CRL

## g1-3. Gradle floor and the SDK platform name
- Kind: platform
- Where: `bridge.md` §12.1; AGP 9.5 release notes
- Says / does: AGP 9.5.x requires Gradle 9.6.0 or later (the spec says only "the version AGP requires"); the SDK that
  `dev-setup.sh` installs has `platforms/android-37.0` and build-tools 37.0.0 only, so `buildToolsVersion` is set to
  37.0.0 (AGP's default 36.0.0 is not installed). Gradle 9.9.x and AGP 9.5.3 were younger than seven days on 2026-11-29.
- Done here: Gradle 9.6.1, AGP 9.5.2, `buildToolsVersion = "37.0.0"`
- Proposed fix: none

## g1-4. Verification metadata must be written from an empty Gradle home
- Kind: platform
- Where: `android/gradle/verification-metadata.xml`
- Says / does: `--write-verification-metadata` records only what it downloads in that run; with a warm
  `GRADLE_USER_HOME` it omitted four plugin-classpath `.pom`/`.module` files, and a fresh CI home then failed
  verification. Maven Central also answered 429 once from the container's proxy (a retry passed).
- Done here: the metadata is regenerated with an empty `GRADLE_USER_HOME` (see `android/README.md`)
- Proposed fix: none

## j1-11. `build_id` from the package, not `BuildConfig`
- Kind: decision
- Where: `bridge.md` §11.3 (`build_id` = `BuildConfig.VERSION_NAME`)
- Says / does: AGP 9 generates no `BuildConfig` unless `buildFeatures.buildConfig` is on, and the
  build file is G1's
- Done here: `PackageManager.getPackageInfo(packageName, 0).versionName`, the same value;
  `android/app/src/main/kotlin/app/taskdeck/phone/OpenConfig.kt`
- Proposed fix: none

## j1-12. The device name is made to fit `seal.md` §5.5
- Kind: spec-silent
- Where: `bridge.md` §11.3 (`device_name`)
- Says / does: §11.3 cuts the platform's name to 64 bytes; a name with a control character would
  still be refused by `open` (`bridge/bad_args`), and the phone could not open its board
- Done here: control characters and unpaired surrogates dropped, cut at a scalar boundary, and
  "Android phone" when nothing is left; `OpenConfig.deviceName`
- Proposed fix: spec change (say so in §11.3)

## j1-13. The process-death pair and the state before `open`
- Kind: decision
- Where: brief j1 item 7; `bridge.md` §11.2 (`close`, tests only), BRIDGE-JNI-002
- Says / does: an instrumentation run's test order is not fixed, and the first run cannot leave
  a test out without changing G1's filter
- Done here: `ProcessDeathTest` orders its two methods by name; the second (`b_…`) also passes in
  the first run and runs alone after `am force-stop` with `-e afterDeath true`, where it first
  asserts the fresh process's core is `Closed`. `BeforeOpenTest` closes the core with
  `CoreHost.closeForTest()` (`Native.close`) before it checks the answers before `open`, and
  opens it again after, so it holds in any order
- Proposed fix: none

## p2a-1. `bridge.nextChange` also resolves with a `changed` that came while nobody waited
- Kind: decision
- Where: `bridge.md` §8.2 S-03, S-14, §5.4
- Says / does: S-03 resolves `nextChange(seen, ms)` by "the first `changed` event whose `version`
  differs from `seen`"; between two `watch()` iterations nobody waits (the page is in `load()`), so
  an event arriving then would be lost and the page would wait 25 s for nothing
- Done here: `bridge` keeps the latest `changed` version; `nextChange` resolves at once when it is
  above `seen`, otherwise as S-03 says (`android/page/index.html`, `const bridge`)
- Proposed fix: none (S-03 could say it)

## p2a-2. `api()` waits for `hello` before it sends
- Kind: spec-silent
- Where: `bridge.md` §8.2 S-02, S-12, BRIDGE-MSG-014
- Says / does: S-12 says no request is sent before `hello`, but `visibilitychange`, `online` and the
  60-second timers call `load()` whatever the boot has done; the fork base had the same shape
  (they ended in the gate on a 401)
- Done here: `api()` awaits `bridge.hello` after it has checked the port, so the rule holds for every
  caller; the timeout starts after `hello`
- Proposed fix: none

## p2a-3. A comment at phone.html:2294 named `/api/wait`
- Kind: decision
- Where: `bridge.md` §8.2 S-14 ("no request to `/api/wait`"), §8.1 (comments elsewhere are not touched)
- Says / does: the comment above `patchAgenda` says the long poll makes that path hot; a text search
  for `/api/wait` (the Node test) would find it
- Done here: the comment's words changed to "the `changed` event", nothing else in the hunk
- Proposed fix: none

## p2a-4. `node --test android/page/test/` does not find the tests under Node 22
- Kind: platform
- Where: P2a brief ("Run with `TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/`")
- Says / does: Node 22.23 takes the argument as a file ("Cannot find module"); a glob works
- Done here: the command is `TZ=UTC LANG=en_GB.UTF-8 node --test 'android/page/test/*.test.mjs'`
- Proposed fix: none

## p2a-5. A-03's `time()` for an instant after `now`
- Kind: spec-unclear
- Where: `bridge.md` §8.3 A-03 ("less than 6 × 86,400,000 ms before `now`")
- Says / does: read literally, a pause that ends in three weeks is "less than six days before now"
  and would print `Sun 08:15`
- Done here: the weekday form needs `ms < now`; an instant after `now` and not today prints the date
  (`30 Nov`); `sync-line.json` has the cases (`row4-paused-*`)
- Proposed fix: A-03 says "before `now`, and less than ..."

## p2a-6. S-11 changes "exactly these strings", yet other texts still say "desk"
- Kind: spec-unclear
- Where: `bridge.md` §8.2 S-11 ("no text says the forecast comes from the desk"), S-20
- Says / does: the first `wxNone` branch ("This phone asks Open-Meteo for the place below"), the
  footer's "via the desk", the chip "Use the desk's place" and the place line "· the desk's place"
  stay as in the fork base; the first of them is now false (the page never asks Open-Meteo)
- Done here: nothing changed beyond S-11's two strings (BRIDGE-FORK-001)
- Proposed fix: S-11 lists those four as well

## p2a-7. Small readings of S-12, S-06, A-03 and §9.5
- Kind: decision
- Where: S-12, S-06, A-03, §9.5 step 2
- Says / does: (a) "in `echo`, the action is absent" is read as `hello.flavour === 'echo'`; (b)
  `hidePanel()` also calls `showView(state.mode)`, since `showPanel` hid the views; (c) the new
  `.syncline` shares the rule of `.stalenote` (the weather's own note still uses that class); (d)
  "then a space, `/` or `>`" in §9.5 is U+0020 only, so `<b\t>` is refused (`tt-policy.json`)
- Done here: as read
- Proposed fix: none

## p2b-1. Three `call` names beyond §11.4's table, for the watcher
- Kind: spec-silent
- Where: `bridge.md` §5.4 (the sync data, the notices data, `changed`'s `version`), §11.4, BRIDGE-EVT-002, -003
- Says / does: §5.4's tables need `Published::pending_marks()`, `Published::notices()` and
  `Published::version()`, which no `call` row returns, and the page cannot reach `call`
- Done here: `call` takes `sync_data`, `notices_data` and `changed_data` (each `{}` only), which build
  §5.4's two tables and `{"version": Published::version()}` in Rust;
  `crates/taskdeck-android/src/page_events.rs`, `device_backend.rs` `call_table`. Without an engine
  (local-only, key lost) the counts are 0, the flags false, `devices` is `{}`
- Proposed fix: spec change: add the three rows to §11.4's table (stage `android`)

## p2b-2. Messages the spec leaves open on the shell's side
- Kind: spec-silent
- Where: `bridge.md` §5.2 steps 6 and 7, §5.3, §6.4.7, §17
- Says / does: no message for `409 bridge/no_ready`, `503 bridge/busy`, `429 bridge/busy`, nor for a
  `POST /api/screen` body that names no screen
- Done here: "The page asked before it was ready.", "TaskDeck is busy. Try again in a moment.", and
  `400 bridge/bad_body` "That is not a screen."; `500 bridge/too_large` uses the Rust side's "That
  answer is too large for the phone." (`BridgeRouter.kt`)
- Proposed fix: none (or add them to §17)

## p2b-3. `onReceivedSslError` is left to the platform
- Kind: misfit
- Where: `bridge.md` §9.3 (`onReceivedSslError` → `handler.cancel()`), BRIDGE-GEN-008
- Says / does: overriding it names `android.net.http.SslError`, a package GEN-008 says the shell never
  uses; `WebViewClient`'s own `onReceivedSslError` is `handler.cancel()`
- Done here: not overridden (`WebViewSetup.kt`); the answer is §9.3's. No TLS load can happen anyway
  (`blockNetworkLoads`, every request answered by the asset handler)
- Proposed fix: spec change: §9.3 to say "not overridden (the platform cancels)"

## p2b-4. §21's Kotlin signatures, as built
- Kind: decision
- Where: `bridge.md` §21 (`WebViewSetup.configure(webView)`, `PageBridge(webView)`)
- Says / does: the clients of §9.3 need the asset handler, the bridge and the activity (renderer gone,
  the photo picker, the location permission, the screens)
- Done here: `WebViewSetup.configure(webView, assets, bridge, host: PageHost)`,
  `PageBridge(webView, host: BridgeHost)`; `PageBridge.coreReady(state)` and `onCounters(counters)`
  added for the core host's answer and the watcher. JSON in the shell is `Json.kt` (strict as README
  §5.3, plain Kotlin so the JVM unit tests run it; Android's `org.json` is a stub there)
- Proposed fix: none (or §21 to show the parameters)

## p2b-5. `hello` of a failed core has no `sync`
- Kind: spec-unclear
- Where: `bridge.md` §5.4 (`hello`'s `sync`, "absent in `echo`"), §5.8
- Says / does: with `Failed(code)` the core is not open and there is no sync data to build
- Done here: `{"mode": "failed", "code", "api", "flavour": "full"}` without `sync`, and no `sync` or
  `notices` event follows it (`PageBridge.hello`)
- Proposed fix: spec change: "absent in `echo` and with `failed`"

## p2b-6. `HEAD` and `OPTIONS`: §5.2 step 4 or §6.6
- Kind: spec-wrong
- Where: `bridge.md` §5.2 (`method` is `"GET"` or `"POST"`; step 4 answers `400 bridge/envelope`),
  §6.6 ("every `HEAD` and `OPTIONS`" is `404 bridge/no_route`), BRIDGE-ROUTE-008
- Says / does: a `req` with `HEAD` fails step 4 before the router could answer §6.6's 404
- Done here: the shell's step 4 lets `HEAD` and `OPTIONS` through (without a body) and the router has no
  row for them: `404 bridge/no_route`; any other method is the 400 (`PageEnvelope.kt`). `Native.request`
  is never given them, and refuses them with its 400 if it were
- Proposed fix: spec change: §5.2's `method` row to admit `HEAD` and `OPTIONS` "answered by §6.6"

## p2b-7. The harness's TLS listener is a TCP listener
- Kind: decision
- Where: `bridge.md` §10.1 (a listener on 127.0.0.1:47813 "speaking TLS with a self-signed certificate")
- Says / does: making a self-signed certificate inside the test needs a certificate builder that the
  platform does not offer and §12.4's test dependencies do not include
- Done here: `ExfiltrationTest`'s third listener accepts and records every TCP connection on 47813, which
  every `https:` or `wss:` attempt must make before any TLS byte: the pass (zero accepted connections)
  is the same
- Proposed fix: none (or §10.1 to say "a TCP listener; a TLS handshake is not needed to observe it")

## p2b-8. `PAGE_GUARD`'s observer removes the page's own policy `<meta>`
- Kind: spec-unclear
- Where: `bridge.md` §9.6 step 3 ("a `meta` with an `http-equiv` attribute"; "the observer never touches
  the page's own nodes"), S-01
- Says / does: S-01's `<meta http-equiv="Content-Security-Policy">` is such a `meta`; the observer,
  registered at document start, sees the parser insert it and removes it
- Done here: step 3 as written (`android/page/guard.js`): a policy from a `<meta>` holds from its
  insertion, before the observer's callback runs, and is not lifted by the removal; the header carries
  the whole policy anyway (§7.2)
- Proposed fix: spec change: step 3 to say "except the page's own policy `<meta>`", or to accept it

## s3-1. The native screens' calls need a thread of their own
- Kind: spec-silent
- Where: `bridge.md` §4.4 (threads), §13.1, §13.2
- Says / does: the screens' calls block (`pair_start` up to 20,000 ms, `device.md` §17.10) and may not
  run on the main thread (BRIDGE-PROC-006); §4.4 names no thread for them, and `lifecycle` would hold
  `set_foreground` behind a pairing
- Done here: one `screen-io` thread, calls in arrival order (`AdminClient.io`); the Pair screen's
  `callSecret` runs there too
- Proposed fix: spec change (a `screen-io` row in §4.4's table)

## s3-2. The reminder leads cannot be read back
- Kind: device-gap
- Where: `bridge.md` §13.1 ("Devices: reminders", shows "the three leads"); facade `set_reminder_leads`
- Says / does: the row shows the leads, but neither `DeviceStatus` nor a `call` row returns them
- Done here: the row explains the leads and offers Change (three numbers, `set_reminder_leads`) without
  showing the current values (`DevicesModel.build`)
- Proposed fix: device change (the leads in `DeviceStatus`) and a `call` row, or `status` carrying them

## s3-3. Which device `Adopt` names
- Kind: spec-unclear
- Where: `bridge.md` §13.1 ("Devices: alarms", `Adopt`), §11.4 `adopt {"dev", "typed_fp"}`
- Says / does: the stop's action `Adopt` takes a device, which `StopView` does not carry
- Done here: the `author` of the alarm the stop names (`StopView.alarm`); with no such author the row
  says "Do this from a desktop." (`DevicesModel.alarmsAndStops`). An alarm is "one that stops the
  engine" when a stop names its id; only the others get Dismiss
- Proposed fix: spec change (§13.1 to name the device, or `StopView` to carry it)

## s3-4. The phone's pairing runs in one instrumentation run, and says its phase through a file
- Kind: decision
- Where: brief s3 item 3 ("data the phone reports comes back in the instrumentation's status output")
- Says / does: the pairing machines live in memory and the process of an `am instrument` run ends with
  it, so join, the digits and the wait for `done` are one run (`E2eSteps.pair`); the desk must
  confirm only once the phone accepted the digits, which the driver must know while that run lasts
- Done here: the phone writes `files/e2e/phase` (`ask_sas`, `accepted`, `done`), which the driver reads
  with `run-as cat`; each step's results also go out as `INSTRUMENTATION_STATUS: e2e_<key>=<value>`
  lines. The address and the code reach the phone in `files/e2e/join`, never as an `-e` argument, so
  that the code is in no process's argument list on the phone; the test reads it as bytes
- Proposed fix: none

## s3-5. What M3 leaves to M4 in the receiver, the jobs and the watcher
- Kind: decision
- Where: `bridge.md` §12.3 (`SystemReceiver`), §14.2 (the worker), §4.4 (`watcher`), §12.2
  (`POST_NOTIFICATIONS` asked once at the first start with the core open)
- Says / does: the brief leaves the alarm chain to M4
- Done here: `SystemReceiver` acts on `BOOT_COMPLETED` and `MY_PACKAGE_REPLACED` only (the periodic job,
  if it is not pending; the job is persisted anyway); `LOCKED_BOOT_COMPLETED`, `TIME_SET`,
  `TIMEZONE_CHANGED` and the exact-alarm action are accepted and do nothing yet. The marked places
  are in `SystemReceiver.onReceive`, `SyncJobService.run` and `Watcher.loop`. The permission request
  at the first start is not built (reminders need it); the Health screen asks from API 33
- Proposed fix: none

## s3-6. The leaving job reads `status` on `lifecycle` at `onStop`
- Kind: decision
- Where: `bridge.md` §14.1 ("schedules the leaving job when `status.engine.queued > 0`")
- Says / does: `onStop` runs on the main thread, which may not call `status` (BRIDGE-PROC-006)
- Done here: after `set_foreground(false)` on `lifecycle`, `status` is read there and job 2 is scheduled
  when `engine.queued > 0` (`MainActivity.platform`); the periodic job is scheduled inside
  `CoreHost.ensureOpen` right after a successful `open`
- Proposed fix: none

## lead-2. The app's own periodic job opens the core during the instrumented runs
- Kind: decision
- Where: M3's `CoreHost.ensureOpen` (`Jobs.ensurePeriodic` after each open, `bridge.md` §14.2);
  M1's `BeforeOpenTest`, `ProcessDeathTest`, M2's `PageFlowTest`; TT-SAL/taskdeck#64, API 26 run
- Says / does: on the API 26 image the periodic job runs at once; its worker's `ensureOpen` reopened
  the core between `CoreHost.closeForTest()` and the test's own direct `Native.close()`, which then
  closed the job's core while `CoreHost` still said `Open`: every later test met a closed core (9
  of 20 failed). After `am force-stop` a fresh process may likewise be opened by the job before a
  test runs, so "a fresh process opens nothing by itself" no longer holds (BRIDGE-PROC-004 forbids
  only `TaskDeckApp.onCreate` from opening)
- Done here: `closeForTest()` holds the core closed until `releaseForTest()` (`ensureOpen` answers
  `Closed` meanwhile; tests only); the two post-death checks prove a fresh process by its process id
  instead. Also: API 35 and later give every `EditText` an input filter of their own, so
  BRIDGE-CODE-002's check is a pasted address accepted whole, not "no filters"
- Proposed fix: none

## lead-3. The data folder's lock cannot be taken on Android
- Kind: device-gap
- Where: `device.md` §5.2, DEV-LOCK-001, DEV-LOCK-002; `crates/taskdeck-device/src/store/folder.rs`
  `take_lock`; Rust std 1.97 `library/std/src/sys/fs/unix.rs` (`try_lock` is implemented for
  linux, the BSDs, hurd, cygwin, illumos, aix and apple, not android)
- Says / does: `File::try_lock` answers `Unsupported` on Android, so `open` gave
  `Lock::Unsupported`, local-only mode opened with `device/folder_unlockable` as a warning, and
  every `join` was refused with `device/folder_unlockable`: the first end-to-end pairing on the
  API 26 emulator stopped there (TT-SAL/taskdeck#64), after the six digits were accepted
- Done here: in `device`'s paths (commit a182b47, its own, noted in `device.md`): on
  `target_os = "android"` the open `.lock` file is kept as the held lock without an OS lock; the
  one-writer rule holds through the one process (BRIDGE-PROC-001) and DEV-THREAD-009
- Proposed fix: spec text at the consolidation: DEV-LOCK-001 names Android's exception (the
  process model in place of the file lock)

## r4-1. The keys counted in `more`
- Kind: spec-unclear
- Where: `bridge.md` §15.4 steps 5 and 6 ("add the posted keys to `notified`")
- Says / does: past nine, the rest is one `<n> more reminders`; step 6 names only the posted keys, so
  the rest would stay candidates at `max(fire_ms, now) = now` and fire again at once, nine at a time
- Done here: every due key of the firing, those behind `more` too, is added to `notified`
  (`Scheduler.fire`; vector `nine-and-more`)
- Proposed fix: spec change (step 6: "the due keys")

## r4-2. A firing or a reschedule when the core does not open
- Kind: spec-silent
- Where: `bridge.md` §15.3, §15.4 step 2 (`ensureOpen` may give `Failed` after the unlock)
- Says / does: nothing for a core that cannot verify
- Done here: a firing posts nothing and sets the next alarm at the first `upcoming` time at or after
  `t + 540,000` (`Scheduler.skip`); a reschedule keeps the chain from `upcoming` as the locked step 1
  does (`Reminders.reschedule`). The app's own background work (after an open, the watcher's quiet
  period) never opens the core: it runs only while the core is open, so a test's `closeForTest` is
  not undone behind it
- Proposed fix: none

## r4-3. "Submitted at most once" across a process death
- Kind: decision
- Where: `bridge.md` §15.5 ("Processing the queue"), BRIDGE-REM-005
- Says / does: an action leaves the queue when its call succeeds or fails with a `core/` or `engine/`
  code; a death between the call and the write would submit it again
- Done here: the action is removed and the store written before `submit_intent`; on
  `bridge/not_open`, `device/closed` (and `device/keystore_unavailable`, which leaves the core closed
  for the next try, BRIDGE-PROC-008) it is put back first and the queue stops there; any other
  failure posts `TaskDeck could not do that: <message>` (`Reminders.processQueue`). The same key and
  action is queued once (`Scheduler.enqueue`)
- Proposed fix: none

## r4-4. `actions/upload-artifact` is not an allowed action
- Kind: misfit
- Where: brief r4 part B item 2; `scripts/ci/README.md` ("Rules for ci.yml": only `actions/checkout`
  and the emulator runner); `scripts/tests/test-ci-workflow.sh` (`is allowed`)
- Says / does: the brief asks for the two APKs as artifacts and for `scripts/tests/run.sh` to stay
  green; the workflow checker fails on any third action, and `scripts/` is not this stage's to edit
- Done here: the `android` job runs `bash android/ci.sh rehearsal` on `ubuntu-latest` after the
  stage checks; no upload step. The pin is found and recorded (`android/README.md`):
  `actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2` (2026-10-07). The two
  steps, ready for when the checker allows the action (both `if: matrix.os == 'ubuntu-latest'`):
  `name: taskdeck-release-unsigned`, `path: android/app/build/outputs/apk/full/release/app-full-release-unsigned.apk`;
  `name: taskdeck-rehearsal`, `path: android/app/build/outputs/apk/full/rehearsal/app-full-rehearsal.apk`;
  each `retention-days: 14`, `if-no-files-found: error`
- Proposed fix: foundation change (`actions/upload-artifact` in the checker's list and the README's
  rule, then the two steps above in `ci.yml`). **Done by the lead** (48278ae, in M4's pull request,
  noted in `foundation.md`): the action is allowed, pinned by commit, and the two steps upload
  `taskdeck-release-unsigned` and `taskdeck-rehearsal`

## r4-5. When the sync-problem notification is posted and cancelled
- Kind: spec-unclear
- Where: `bridge.md` §15.7
- Says / does: post when `halted` or `stopped` "turns true" or the alarms grow; cancel "when both are
  false". A job runs in a fresh process that has not seen the last state; and an alarm that grows
  with both false would be posted and cancelled at once
- Done here: the last state seen is the `shell` preference `sync_seen` (`halted,stopped,alarms`, no
  board text); the cancel happens when both are false and the alarms did not grow in that check
  (`SyncSeen.decide`). `halted` is `engine.halt` not null, `stopped` a non-empty `engine.stops`, the
  alarms `engine.alarms`'s length, read from `status`
- Proposed fix: spec change (name the fields of `status`; say "cancels when both are false and no
  alarm was added")

## r4-6. The locked step 1 of §15.3, and a snooze's place in the order
- Kind: spec-silent
- Where: `bridge.md` §15.3 step 1 ("schedule from `upcoming`"), §15.4 step 5 (order by `fire_ms`)
- Says / does: neither which `upcoming` time step 1 takes nor the `fire_ms` a snoozed reminder sorts by
- Done here: step 1 takes the first `upcoming` at or after `max(locked_until_ms, now − 60,000)`, at
  the earliest `now`, the bound of the locked path (`Scheduler.lockedReschedule`); a snoozed reminder
  sorts by its snooze's time (`Scheduler.due`)
- Proposed fix: none

## r4-7. `reminder-records.json` is not written
- Kind: decision
- Where: `bridge.md` §19 (`reminder-records.json`, `android`)
- Says / does: the family needs a fixture board, a zone and a window through the facade
- Done here: `record_json` keeps its host test (notes j1-9) and the instrumented `RemindersTest`
  checks a real block's record (`at_ms`, `fire_ms` with a lead of 0); the family is left for a later
  task
- Proposed fix: none

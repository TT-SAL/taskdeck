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

# android/

The Android app: the Gradle project, the Kotlin shell (`app/src/main/kotlin/app/taskdeck/phone/`), the hardened WebView, the forked phone page (`android/page/`: `index.html`, `guard.js`, its Node tests in `test/`). The JNI library it loads is `crates/taskdeck-android`.

- Owner: stage `android` (which took in `android-shell`), SYNC_PLAN.md §4. Spec: `docs/sync/spec/bridge.md` (§12 for everything here).
- Namespace, Kotlin package and `applicationId` of the `full` flavour: `app.taskdeck.phone`. `minSdk` 26, `targetSdk` 36, `compileSdk` 37. One flavour dimension `backend` with the single flavour `full` (status file, decision D1: no `echo` flavour). Variants: `fullDebug`, `fullRelease` (unsigned, R8 on).
- Dependencies, exactly bridge.md §12.4: `kotlin-stdlib`, `androidx.webkit:webkit` (and its transitive set); for tests JUnit and the `androidx.test` set. Gradle verifies every artifact, plugins included, against `gradle/verification-metadata.xml` (SHA-256).

## Building

From the repository root, once: `eval "$(bash scripts/dev-setup.sh --env)"` (after `bash scripts/dev-setup.sh android` on a fresh machine). Then, in `android/`:

| Command | What |
|---|---|
| `./gradlew assembleFullDebug` | debug APK, `app/build/outputs/apk/full/debug/app-full-debug.apk`; Rust built with `--features test-trust` (a relay on loopback, reached through `adb reverse`) |
| `./gradlew assembleFullRelease` | unsigned release APK, `.../full/release/app-full-release-unsigned.apk`; Rust built `--release`, no feature arguments (BRIDGE-GEN-011) |
| `./gradlew assembleFullRehearsal` | the rehearsal APK, `.../full/rehearsal/app-full-rehearsal.apk`: the release build (the same Rust build: `--release`, no features) as `app.taskdeck.phone.rehearsal`, labelled "TaskDeck rehearsal"; signed only when `TASKDECK_REHEARSAL_KEYSTORE` and `TASKDECK_REHEARSAL_PASSWORD` are set, which `android/ci.sh rehearsal` does |
| `./gradlew assembleFullKit` | the testkit APK (build type `kit`; Gradle refuses one named `test…`), `.../full/kit/app-full-kit.apk`: the debug build with `test-trust` but a `--release` Rust build for `arm64-v8a` only, as `app.taskdeck.phone.testkit`, labelled "TaskDeck test", signed with the test kit's own public key `android/app/testkit.p12` (each build installs over the last; `android/ci.sh testkit` checks the signer and copies it to `TaskDeck-test.apk`); for trying the app fully offline (`android/ci.sh testkit`, kit in `android/testkit/`), never for a real board |
| `./gradlew assembleFullDebugAndroidTest` | the instrumented-test APK |
| `./gradlew testFullDebugUnitTest` | the JVM unit tests |
| `-Ptaskdeck.abis=x86_64` on any of them | build one ABI only (default `arm64-v8a,armeabi-v7a,x86_64`) |

Each variant has a task `buildRust<Variant>`: `cargo ndk --platform 26 -t <abi>… -o app/build/rustJniLibs/<variant> build --locked -p taskdeck-android` from the repository root, with `CARGO_TARGET_<TRIPLE>_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"` (16 KB pages) for the three Android targets only. Its output directory is a generated `jniLibs` source of the variant; the task is up to date when no file under `crates/`, and no `Cargo.toml`, `Cargo.lock` or `rust-toolchain.toml`, changed. `.cargo/` is foundation's and untouched.

Every variant also runs `checkPageCsp` (bridge.md §9.4, BRIDGE-CSP-002: the page's one inline `<script>` hashed, the `<meta>` policy compared with §9.4's, the header policy written into `BuildConfig.PAGE_CSP`) and `pageAssets` (`android/page/index.html`, `guard.js` and the 28 sky symbols of §7.3 from `weather_svgs_2/` into the APK's assets `page/`; a missing symbol fails the build).

`android/ci.sh` (run from anywhere; Linux only, other systems exit 0):

| Mode | What |
|---|---|
| none | `unit`, `link`, `apk-size` in turn, each run even if one failed (the stage job, through `scripts/ci/stage.sh android`) |
| `unit` | `./gradlew testFullDebugUnitTest`; `cargo test --locked -p taskdeck-android --features test-trust`; `TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/*.test.mjs` (Node 22 takes files, not a folder) |
| `link` | the three ABIs' `libtaskdeck.so` (dev profile) built; every `LOAD` segment aligned to at least `0x4000` (`llvm-readelf -lW`; BRIDGE-PLAT-001, -002) |
| `apk-size` | `assembleFullRelease` with the three ABIs; APK under 25,000,000 bytes; `zipalign -c -P 16 -v 4`; `aapt2 dump permissions` equals the eight permissions of §12.2 (BRIDGE-PERM-001) |
| `rehearsal` | a fresh PKCS12 keystore (EC P-256, alias `rehearsal`, 30 days) made by the JDK's `keytool` in a `mktemp -d` directory outside the repository, its random password in an environment variable only (`-storepass:env`); `assembleFullRehearsal`; `apksigner verify --min-sdk-version 26`; `aapt2 dump badging` shows the package `app.taskdeck.phone.rehearsal` and its label; fails if the password is found anywhere under `app/build` or `.gradle`; the directory is deleted at the end, whatever happened. Nothing of the key is printed, committed or uploaded |
| `emulator-build` | `assembleFullDebug` and `assembleFullDebugAndroidTest`, x86_64 only, and `taskdeck-devicectl` (the emulator job, before the emulator boots) |
| `instrumented <api>` | on a running emulator: installs both APKs, `am instrument -w -r` (leaving out `@RecentWebView` tests below API 30); fails unless the output holds `OK (<n> tests)`, n > 0; then, each after `am force-stop`, the second halves of the process-death pairs (`ProcessDeathTest`, and from API 30 `PageFlowTest`); then the end-to-end driver `node android/e2e/driver.mjs --api <api>` (Node 22): the standby on the host through `adb reverse`, a `taskdeck-devicectl` desk, the `@HostDriven` steps of `E2eSteps` (left out of the runs above): a pairing through the Pair screen with `MainActivity` stopped behind it, an edit both ways, from API 30 the phone's own picture through the picker path, background sync with the phone locked (the screen off, the device forced idle, the desk's rename, the periodic job run by force, the app opened offline, then online), from API 30 `ExfiltrationTest` again on the paired board, a revoke |

## CI

- `Stage android` (every pull request touching `android/` or `crates/taskdeck-android/`): `scripts/ci/stage.sh android` runs the crate's cargo tests and clippy, `crates/taskdeck-android/ci.sh` (the Android-target check), then `android/ci.sh` (`unit`, `link`, `apk-size`).
- `Stage android · ubuntu-latest` then runs `bash android/ci.sh rehearsal`. Uploading the two APKs as artifacts (`taskdeck-release-unsigned`, `taskdeck-rehearsal`, 14 days) waits for `actions/upload-artifact` to be allowed by `scripts/tests/test-ci-workflow.sh` and `scripts/ci/README.md` (only `actions/checkout` and the emulator runner are today; notes r4-4); the pin is below.
- `Android emulator · API 26 / API 36` (wide runs): checkout, toolchain, `bash android/ci.sh emulator-build`, KVM, boot, then `bash android/ci.sh instrumented <api>` as the emulator runner's last script line.

## Pins (each published at least seven days before 2026-11-29)

| What | Version | Published |
|---|---|---|
| Gradle (wrapper `distributionSha256Sum` `9c0f7faeeb306cb14e4279a3e084ca6b596894089a0638e68a07c945a32c9e14`, from `services.gradle.org/distributions/gradle-9.6.1-bin.zip.sha256`) | 9.6.1 (AGP 9.5 needs 9.6.0 or later) | 2026-06-26 (`buildTime`) |
| Gradle wrapper jar (SHA-256 `497c8c2a7e5031f6aa847f88104aa80a93532ec32ee17bdb8d1d2f67a194a9c7`, equal to `gradle-9.6.1-wrapper.jar.sha256`) | 9.6.1 | 2026-06-26 |
| Android Gradle plugin | 9.5.2 | 2026-11-20 (9.5.3 is of 2026-11-25: too young) |
| Kotlin (AGP's built-in Kotlin; `kotlin-stdlib`) | 2.2.10 | 2025-08-13 |
| `androidx.webkit:webkit` | 1.18.0 | 2026-10-21 |
| `junit:junit` | 4.13.2 | 2021-02-13 |
| `androidx.test:runner`, `rules`, `androidx.test.ext:junit`, `espresso-core`, `espresso-web` | 1.7.0, 1.7.0, 1.3.0, 3.7.0, 3.7.0 | 2025-07-30 |
| `androidx.test.uiautomator:uiautomator` | 2.4.1 | 2026-11-04 |
| `actions/upload-artifact` (for the CI artifacts; not in `ci.yml` yet, notes r4-4) | v7.0.2, commit `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (a lightweight tag: `git ls-remote https://github.com/actions/upload-artifact 'refs/tags/v*'`, then a shallow fetch of the tag) | 2026-10-07 (the commit's date; v7.0.1, `043fb46d…`, is of 2026-04-10) |
| Build tools / compileSdk platform / NDK / cargo-ndk | 37.0.0 / android-37.0 / 28.2.13676358 / 4.1.2 | from `scripts/dev-setup.sh` |

Dates are the `Last-Modified` of the POM on `dl.google.com/dl/android/maven2/` or `repo1.maven.org`, or Gradle's `services.gradle.org/versions/all`.

## The rehearsal APK on a phone

The rehearsal APK is the release build under its own application id, `app.taskdeck.phone.rehearsal`, so it installs beside a release build (`app.taskdeck.phone`) and shares nothing with it: its own data, its own Keystore key, its own board. It carries no test-only trust.

- With a computer: `bash android/ci.sh rehearsal`, then `adb install android/app/build/outputs/apk/full/rehearsal/app-full-rehearsal.apk`.
- On the phone alone (once CI uploads it): download the `taskdeck-rehearsal` artifact of a CI run, unzip it, open the APK and allow installing from that app when Android asks.

Its key is made for each build and deleted after it, so every rehearsal build is signed by a different key. Android installs an update only over an APK of the same key: before a newer rehearsal build installs, uninstall the old one (`adb uninstall app.taskdeck.phone.rehearsal`, or from the phone's settings), which deletes its data and board too.

## Dependency verification

`gradle/verification-metadata.xml`: `verify-metadata` true, signatures not verified, a SHA-256 for every artifact the tasks above resolve (plugins included). Regenerate it from an **empty** Gradle home (a warm one skips what it already holds):

```
rm -rf /tmp/gh && GRADLE_USER_HOME=/tmp/gh ./gradlew -Ptaskdeck.abis=x86_64 assembleFullDebug assembleFullRelease assembleFullDebugAndroidTest testFullDebugUnitTest --write-verification-metadata sha256
```

Proven to bite (2026-11-29): one recorded sum changed, a build from an empty Gradle home failed with "Dependency verification failed", the sum restored.

## Measured build times (this container: 4 CPUs, 15 GB)

Measured on 2026-11-29 against the skeleton crate of that day (`crates/taskdeck-android` before the runtime landed, so the Rust side will grow):

| Step | Time |
|---|---|
| `cargo ndk` dev profile (`--features test-trust`), three ABIs, empty `target/` (registry sources cached) | 211 s |
| the same, nothing changed / one file touched | 1 s / 1 s |
| `cargo ndk --release`, three ABIs, empty `target/` (fat LTO, one codegen unit) | 272 s |
| the same, one file touched | 18 s |
| `./gradlew assembleFullDebug assembleFullRelease assembleFullDebugAndroidTest testFullDebugUnitTest` from an empty Gradle home, all three ABIs, Rust already built | 349 s (the Gradle download of about 240 components included) |
| the same, nothing changed | about 15 s |
| `bash android/ci.sh apk-size`, warm | 2 s; the release APK is 13,751,413 bytes (limit 25,000,000), of which the three `libtaskdeck.so` are 13.5 MB |
| `bash android/ci.sh unit` (Gradle unit tests and the crate's tests with `test-trust`), warm | about 60 s |

## Notes

`docs/sync/status/android/notes.md` holds the findings (the AAR's origin, its network-security config, the Gradle floor).

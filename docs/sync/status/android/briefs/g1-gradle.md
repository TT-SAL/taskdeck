# G1: the toolchain and the Gradle project

Milestone M1, plan §6.6 items 1 and 2 (the build side). Common rules: `README.md` beside this file.
Task id `g1`. You run **at the same time as J1**, who writes the JNI library in
`crates/taskdeck-android/` and, once your first commit is pushed, the Kotlin sources under
`android/app/src/main/kotlin/` and `android/app/src/androidTest/`. You own everything else under
`android/`, and the two CI files below. Stage only your own files by name when you commit.

## Goal

A Gradle project under `android/` that builds the app around `libtaskdeck.so` for the three ABIs,
with exactly the dependencies of `bridge.md` §12.4, verified by checksum; the manifest of §12.2 and
§12.3; `android/ci.sh`, which the stage's CI job and the emulator jobs call; and the emulator job
building the APKs and running the instrumented tests. Read `bridge.md` §2 ("flavour"), §4.2, §11.1,
§12.1 to §12.4 and the Kotlin part of §21 (nothing else of the spec is needed for this task).

## What to build

1. **Gradle wrapper and versions.** Under `android/`: `gradlew`, `gradle/wrapper/gradle-wrapper.jar`,
   `gradle/wrapper/gradle-wrapper.properties` with `distributionUrl` (the `-bin` zip) and
   `distributionSha256Sum` taken from `https://services.gradle.org/distributions/<file>.sha256`;
   check the wrapper jar against Gradle's published wrapper checksum and record both sums in
   `android/README.md`. The Android Gradle plugin is **9.5.x** (§12.1; the exact patch release you
   pin), and Gradle the version that AGP release requires. **Seven-day rule:** every version you pin
   (Gradle, AGP, Kotlin, every library) was published at least seven days before 2026-11-29 (check
   the `Last-Modified` header of the artifact's POM on `dl.google.com/dl/android/maven2/` or
   `repo1.maven.org`, or Gradle's `services.gradle.org/versions/all` build times); record each pin
   and its date in `android/README.md`. Versions in `android/gradle/libs.versions.toml`.
   `android/settings.gradle.kts` (repositories: `google()` and `mavenCentral()` only, plus a local
   flat directory for the vendored AAR), `android/build.gradle.kts`, `android/gradle.properties`
   (`android.useAndroidX=true`, a JVM heap that fits a 15 GB, 4-CPU container). Use AGP's built-in
   Kotlin support if AGP 9.5 has it; else the Kotlin Android plugin at the version AGP asks for.
2. **The app module** `android/app/`: namespace and Kotlin package `app.taskdeck.phone`;
   `applicationId` `app.taskdeck.phone`; `minSdk` 26, `targetSdk` 36, `compileSdk` 37 (§12.1); one
   flavour dimension `backend` with the single flavour `full` (decision D1 of the status file: no
   `echo` flavour); build types `debug` and `release` (`release` unsigned for now: no signing
   config; R8 on with keep rules for every class and method JNI or the platform verifier's component
   calls by name: `app.taskdeck.phone.Native`, `app.taskdeck.phone.KeyVault` and the AAR's classes;
   if the AAR ships consumer rules, rely on them). Java/Kotlin target 17. Variants then are
   `fullDebug` and `fullRelease`. `packaging.jniLibs.useLegacyPackaging = false`. One universal APK,
   no splits, no bundle.
3. **Dependencies exactly as §12.4.** Run time: `kotlin-stdlib`, `androidx.webkit:webkit:1.18.0` (its
   transitive set comes along), and the platform verifier's Android component: copy the AAR that
   the crate `rustls-platform-verifier-android` 0.2.0 ships (find it under
   `~/.cargo/registry/src/*/rustls-platform-verifier-android-0.2.0/`; it is a Maven layout) to
   `android/vendor/` and depend on it as a file or flat-dir dependency; record its SHA-256 in
   `android/vendor/README.md`. Tests: `junit:junit`, `androidx.test:runner`, `androidx.test:rules`,
   `androidx.test.ext:junit`, `androidx.test.uiautomator:uiautomator`,
   `androidx.test.espresso:espresso-core`, `androidx.test.espresso:espresso-web`;
   `testInstrumentationRunner` `androidx.test.runner.AndroidJUnitRunner`. Nothing else.
4. **Dependency verification.** `android/gradle/verification-metadata.xml` with a SHA-256 for every
   artifact Gradle resolves for the tasks below (plugins included), `verify-metadata` true,
   signatures not verified. Generate it with `./gradlew --write-verification-metadata sha256 <the
   tasks of item 8>`, then prove it bites: change one recorded sum, see the build fail, restore it
   (say so in your answer).
5. **The Rust build in Gradle.** A task per variant, wired before the variant's native libraries
   are merged, that runs from the repository root `cargo ndk --platform 26 -t <abi>… -o
   <app build dir>/rustJniLibs/<variant> build --locked -p taskdeck-android` with:
   - `fullDebug`: `--features test-trust` (the crate's feature that turns on `taskdeck-device`'s
     test-only trust, so the end-to-end tests reach a relay on loopback); the cargo `dev` profile
     unless a measured reason says otherwise;
   - `fullRelease`: no feature arguments at all (`backend-device` is the default; BRIDGE-GEN-011:
     never `--no-default-features`), `--release` (the workspace's release profile, `panic =
     "unwind"`);
   - 16 KB pages (§12.1): `-C link-arg=-Wl,-z,max-page-size=16384` for the Android targets only
     (per-target rustflags in the environment of the cargo call, e.g.
     `CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS`; do not touch `.cargo/`, which is foundation's);
   - the ABIs from a Gradle property `taskdeck.abis` (default `arm64-v8a,armeabi-v7a,x86_64`; the
     emulator job passes `x86_64`), and `ndk.abiFilters` to match;
   - the output directory added to the variant's `jniLibs` source set. Up to date when no Rust
     source changed is nice to have, not required.
   Measure how long each variant's Rust build takes in this container (cold and warm) and record it.
6. **The manifest** (`android/app/src/main/AndroidManifest.xml`) as §12.2 and §12.3 state: exactly
   the eight permissions (with `SCHEDULE_EXACT_ALARM` `android:maxSdkVersion="32"`); the
   `<application>` attributes (`allowBackup="false"`, `fullBackupContent="@xml/backup_none"`,
   `dataExtractionRules="@xml/extraction_none"`, `usesCleartextTraffic="false"`,
   `networkSecurityConfig="@xml/network_security"`, `hasFragileUserData="false"`,
   `android:name=".TaskDeckApp"`); `res/xml/backup_none.xml`, `res/xml/extraction_none.xml` (its
   `<cloud-backup>`, `<device-transfer>` and `<cross-platform-transfer platform="ios">` each
   excluding the nine domains) and `res/xml/network_security.xml` exactly as §12.3 gives them;
   `MainActivity` exported with only the `MAIN`/`LAUNCHER` filter, `launchMode="singleTask"`,
   `android:taskAffinity=""`; no `android:process` anywhere (BRIDGE-PROC-001). The other components
   of §4.2 come with later milestones. **`fullDebug` reaches the host's standby relay over plain
   `http` on `127.0.0.1` through `adb reverse`** (milestone M3): the device's Rust transport makes
   that connection, not Android's HTTP stack, so the network security configuration does not apply
   to it; do not add a cleartext exception. App label "TaskDeck"; the launcher icon from the
   repository's `icon.png` scaled into `mipmap` densities (a copy under `android/`, never a
   reference outside it).
7. **Placeholder Kotlin** (J1 replaces these files once you have pushed; keep them minimal so the
   APK builds): `TaskDeckApp.kt` (`Application`; `onCreate` calls `System.loadLibrary("taskdeck")`),
   `Native.kt` (the `object Native` of §21 with its nine `@JvmStatic external fun`), `MainActivity.kt`
   (an empty `android.app.Activity`). One JVM unit test under `src/test/` and one instrumented test
   under `src/androidTest/` that checks the library loads; and the annotation class
   `app.taskdeck.phone.RecentWebView` (runtime retention, on classes and methods) under
   `src/androidTest/`, for the tests that need a recent WebView.
8. **`android/ci.sh`** (bash, `set -euo pipefail`, runs from the repository root, does its own
   `eval "$(bash scripts/dev-setup.sh --env)"` after `bash scripts/dev-setup.sh android` when the
   tools are missing; on a system other than Linux it says so and exits 0). Modes:
   - no argument (what `scripts/ci/stage.sh android` calls, with `CI_OS`): on Linux `unit`, `link`,
     `apk-size` in turn, each step run even if one failed, exit 1 if any failed;
   - `unit`: `./gradlew testFullDebugUnitTest` and `cargo test --locked -p taskdeck-android
     --features test-trust` (the stage script already runs it without the feature);
   - `link`: the three ABIs' `libtaskdeck.so` built (the `dev` profile is enough to prove they link,
     BRIDGE-PLAT-002) and every `LOAD` segment of each checked for an alignment of at least `0x4000`
     with the NDK's `llvm-readelf -lW` (BRIDGE-PLAT-001);
   - `apk-size`: `assembleFullRelease` with the three ABIs; the APK under 25,000,000 bytes;
     `zipalign -c -P 16 -v 4` from the SDK's build-tools passes; the merged manifest of the built APK
     (`aapt2 dump permissions` or `aapt2 dump badging`) requests exactly §12.2's eight permissions
     (BRIDGE-PERM-001). Print the size;
   - `emulator-build`: `assembleFullDebug` and `assembleFullDebugAndroidTest` with
     `-Ptaskdeck.abis=x86_64`, nothing else (the emulator job's step before the emulator boots);
   - `instrumented <api>`: with an emulator running (`adb wait-for-device`), installs the two
     `fullDebug` APKs (`adb install -r -t`), then runs `adb shell am instrument -w -r -e
     notAnnotation app.taskdeck.phone.RecentWebView <test package>/androidx.test.runner.AndroidJUnitRunner`
     at an API below 30 and without the filter at 30 and above; prints the whole instrumentation
     output; fails unless it ends with `OK (<n> tests)` and `n` > 0. Leave a clearly marked place
     where later milestones add more steps (J1 adds a second run after `am force-stop`, M3 the host's
     relay and `adb reverse`).
   Keep the script plain: it is the stage's hook, not a checker of other code.
9. **CI.** In `.github/workflows/ci.yml`, the `emulator` job (keep its name, matrix and `if:`):
   checkout and `bash scripts/ci/toolchain.sh` as the other jobs do; a step running `bash
   android/ci.sh emulator-build` before the emulator boots; the existing KVM step; the emulator
   runner step's `script:` becomes the boot report lines it has now followed by `bash android/ci.sh
   instrumented ${{ matrix.api }}`; `timeout-minutes: 60`. The android stage job's `timeout-minutes`
   may rise to 90 if your measurements need it. Every action stays pinned by commit; no caches, no
   secrets. Then `bash scripts/tests/run.sh` must pass (it checks the workflow's shape). Note: the
   emulator runner uses the runner's own `ANDROID_HOME` for the emulator and system images; your
   `emulator-build` step uses the pinned SDK of `dev-setup.sh` inside the script only.
10. **`android/.gitignore`** (`.gradle/`, `build/`, `app/build/`, `local.properties`, `.kotlin/`), and
    `android/README.md`: what is here, how to build each variant, the pins and their dates, the
    measured build times, how CI runs it.

## Done

From the repository root, after `eval "$(bash scripts/dev-setup.sh --env)"`: `cd android &&
./gradlew assembleFullDebug assembleFullRelease assembleFullDebugAndroidTest testFullDebugUnitTest`
passes; `bash android/ci.sh unit`, `bash android/ci.sh link` and `bash android/ci.sh apk-size` pass;
`bash android/ci.sh emulator-build` passes; `bash scripts/tests/run.sh` passes; `cargo clippy
--locked -p taskdeck-android --all-targets -- -D warnings` still passes. **Push your first green
commit as early as you can** (the wrapper, the module, the manifest and the placeholders building
`fullDebug`), subject `android: the Gradle project (stage in progress)`: J1 waits for it before
touching `android/`. Then commit and push the rest.

Answer with: `done`, the pins (name, version, date), the measured build times, the APK size, what CI
will do in each job, `not_done`, `next`.

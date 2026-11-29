# M1 (B1): the release builds, and the proof that they lack test-trust

The owner's item 1: release builds as CI artifacts from `day-planner` (the Windows app, the macOS
app bundle, the unsigned release APK, the relay bundle), every release binary proved to lack the
test-only trust as `device.md` §11.2 says. **Done properly:** this is security-critical. Worktree
`/home/user/taskdeck-m1`, branch `release-m1`. Rules: `briefs/README.md`.

Read first: `docs/sync/status/release.md` decisions R2 to R6 and R11; `docs/sync/spec/device.md`
§11 (lines 849 to 876); `.github/workflows/ci.yml` (its conventions, and the `android` job's two
upload steps); `scripts/ci/README.md`, "When jobs run"; `android/ci.sh` (`step_apk_size`);
`android/app/build.gradle.kts` lines 120 to 160 and 278 to 300 (the release APK's Rust is
`cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a -t x86_64 -o <dir> build --locked -p
taskdeck-android --release`, no feature arguments); `relay/deploy.sh`; `src/paths.rs`; `src/main.rs`
lines 1 to 30; the header of `scripts/dev-setup.sh` (what it installs, `--env`);
`scripts/tests/lib.sh` and one test in `scripts/tests/` for the style.

## A. `.github/workflows/release.yml`

- `name: release`. Triggers: `push` to `day-planner`; `workflow_dispatch`; `pull_request` whose
  changes touch `.github/workflows/release.yml`, `scripts/release/**` or `scripts/mac-bundle.sh`
  (the dry run: the same builds and checks). It publishes nothing (R5).
- The CI rules of `briefs/README.md`. Actions: `actions/checkout` and `actions/upload-artifact` at
  the commits `ci.yml` pins; `actions/download-artifact` pinned the same way, at the commit of its
  newest release published at least seven days ago (the project's cooldown; give version, commit
  and date in your report). Concurrency: a newer run of a pull request cancels the older; a push
  run is never cancelled.
- `SOURCE_DATE_EPOCH` is the commit's time for every build.
- Jobs:
  - `windows` (`windows-latest`): the feature check (B) for the Windows build, then `cargo build
    --release --locked -p task_deck --bin TaskDeck --target x86_64-pc-windows-msvc` with
    `TASKDECK_USER_DIR_NAME=TaskDeck Rehearsal` (E); the file staged as `TaskDeck
    Rehearsal/TaskDeck.exe` and uploaded as an intermediate artifact (kept one day).
  - `macos` (`macos-latest`, Apple silicon): the feature check for `aarch64-apple-darwin`; the
    build with the same environment and `--target aarch64-apple-darwin`; `scripts/mac-bundle.sh`
    (D) makes `TaskDeck Rehearsal.app`, identifier `app.taskdeck.desktop.rehearsal`; a smoke run of
    the bundle's binary: `--data-folder` prints a path ending in `Application Support/TaskDeck
    Rehearsal` and creates nothing, `--import-check fixtures/legacy-main/small` exits 0; zipped with
    `ditto -c -k --keepParent` (an artifact upload drops file modes; the zip keeps the executable
    bit); intermediate artifact.
  - `android` (`ubuntu-latest`): the feature check for each of the three Android targets; `bash
    android/ci.sh apk-size` (builds the unsigned release APK and checks its size, alignment and
    permissions); the file staged as `TaskDeck-unsigned.apk`; intermediate artifact.
  - `relay` (`ubuntu-latest`): `bash scripts/dev-setup.sh relay`, its `--env`, then `bash
    relay/deploy.sh --dry-run --outdir <dir>` (C); intermediate artifact.
  - `verify` (`ubuntu-latest`, needs the four): downloads them; the marker scan (B) of every file
    of every artifact, archives opened, with the shape checks (`TaskDeck.exe`; the bundle's
    `Contents/MacOS/TaskDeck`; exactly the three ABIs' `lib/<abi>/libtaskdeck.so` in the APK); both
    positive controls (B), in this job; then the four artifacts the owner downloads, uploaded only
    here (R6): `taskdeck-windows`, `taskdeck-macos`, `taskdeck-android-unsigned`, `taskdeck-relay`,
    kept 30 days, each with a `SHA256SUMS`; every file's SHA-256 and the commit on the run's
    summary page.
- Any failed check fails the run. Nothing is downloaded at run time that `scripts/dev-setup.sh` or
  the toolchain step does not pin.

## B. The proof, under `scripts/release/` (plan §6.11 item 1 names these scripts)

- **The feature check:** `cargo tree -e features --locked` with the exact package, target and
  feature arguments of each release build, failing when the output contains `taskdeck-device
  feature "test-trust"`, `taskdeck-seal feature "test-entropy"` or `taskdeck-sync feature "sim"`,
  and when `cargo tree` fails or prints no line for the package. Each desktop build's arguments are
  held in one place that both the feature check and the build use, so they cannot drift; for the
  APK, whose Rust Gradle starts, a comment names the lines of `build.gradle.kts` the arguments
  mirror. If a dev-dependency puts one of the strings into the output although a release build
  cannot see it, give the evidence in your report and use `-e features,normal,build` (what a release
  build compiles); loosen nothing else.
- **The marker scan:** the two byte strings of §11.2 item 2, `taskdeck-test-trust-enabled-6f1c2a`
  and `taskdeck-test-entropy-enabled-3b9e5d`, searched in every file given and recursively in every
  zip archive among them, found by content and not by name (`.zip`, `.apk`, a zip inside a zip);
  the report names the file and the member. Two modes, the same code: every given file must lack
  both (the artifacts), or a given file must hold a named one (the controls). An empty input, an
  unreadable file or a damaged archive is an error, never a pass. Python 3 with its standard library
  only (`python3 -I`), or bash; it runs on Linux (the `verify` job) and on macOS.
- **The positive controls** (§11.2 item 3): `taskdeck-devicectl` built with `--features test-trust`
  must hold the trust marker; the library test binary of `cargo test --locked -p taskdeck-seal
  --features test-entropy --no-run` must hold the entropy marker, its path taken from
  `--message-format=json`, not guessed.
- **Tests** in `scripts/tests/test-release-*.sh` (a `scripts:` commit of its own: the directory is
  foundation's), in the style of the others, citing DEV-TRUST-003: a clean file passes; each marker
  found in a plain file, in a member of a zip and in a member of a zip inside a zip; a control file
  without its marker fails; an empty input and a damaged archive are errors; the shape check
  refuses an APK without one of the ABIs; the feature check against a stand-in `cargo` on `PATH`
  that prints a tree with each forbidden feature, a clean tree, nothing, or fails. They run in the
  container (`bash scripts/tests/run.sh`).

## C. The relay bundle (a `relay:` commit of its own)

`relay/deploy.sh --dry-run` takes an optional `--outdir <dir>` that keeps the bundle there; without
it, as today (a temporary folder, listed and deleted). The deploy, `--open` and `--close` modes stay
exactly as they are. In `relay/README.md` and the script's header, "CI never runs it" becomes: CI's
release workflow runs only `--dry-run`, which uploads nothing and needs no account.

## D. `scripts/mac-bundle.sh` (release's path)

Run on CI's macOS runner; plain bash that also runs under bash 3.2. From a built binary and
`icon.png`, the bundle `<name>.app`: `Contents/Info.plist` (CFBundleIdentifier, CFBundleName,
CFBundleDisplayName, CFBundleExecutable `TaskDeck`, CFBundlePackageType `APPL`,
CFBundleShortVersionString from `Cargo.toml`'s `version`, a numeric CFBundleVersion,
LSMinimumSystemVersion matching the build's deployment target, NSHighResolutionCapable),
`Contents/MacOS/TaskDeck`, the icon as `Contents/Resources/TaskDeck.icns` (made with `sips` and
`iconutil`); `plutil -lint`; ad-hoc signed (`codesign --force --sign -`) and `codesign --verify
--strict`. Name, identifier and build number are arguments. Signing with the owner's identity is
M2's, not this script's.

## E. The desktops' own data folder (a `desktop:` commit of its own; decision R2)

In `src/paths.rs` and `src/main.rs`, with their tests; nothing in `ui.rs`.
- The per-user folder's name is fixed at build time by `TASKDECK_USER_DIR_NAME`, read with
  `option_env!`. A plain folder name: ASCII letters, digits, space, `-`, `_`, `.`, not `.` or `..`,
  1 to 64 bytes. A bad value fails the build through a `const` check; it never falls back to
  `TaskDeck`. Unset, the names are exactly today's (`TaskDeck` on Windows and macOS, `taskdeck` on
  Linux). The resolution order of `resolve_root` does not change.
- `TaskDeck --data-folder` prints the root and the data folder the app would use
  (`AppDirs::locate()`), creates nothing and exits 0, before any window, handled where
  `--import-check` is. Release builds on Windows have no console (`windows_subsystem`): say in your
  report how its output is read there (a pipe in PowerShell).
- Unit tests for the name rule and the printed text; `user_data_dir_is_absolute_and_named` checks
  the configured name.

## Done means

In the worktree: `bash scripts/tests/run.sh` passes, every test; the root package's `cargo test
--locked --lib`, `cargo test --locked --no-default-features --lib` and `cargo test --locked -p
task_deck --features test-trust --test headless_flows -- local_only` pass; a release build of
`TaskDeck` with `TASKDECK_USER_DIR_NAME="TaskDeck Rehearsal"` builds, and a copy of it in a
read-only folder prints with `--data-folder` a path ending in `TaskDeck Rehearsal` and creates
nothing; `bash relay/deploy.sh --dry-run --outdir <tmp>` keeps a bundle (after `bash
scripts/dev-setup.sh relay`); the scan on real binaries here: that Linux release binary lacks both
markers, `taskdeck-devicectl` (test-trust) holds the trust marker, the seal test binary holds the
entropy marker; the feature check passes for the Linux desktop build and for the three Android
targets. Only CI builds the Windows app, the bundle and (unless you build it here, which you need
not) the APK, and runs the workflow: say so in the report.

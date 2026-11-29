# M2 (B2): the two signing scripts the owner runs

The owner's items 2 and 3. Worktree `/home/user/taskdeck-m2`, branch `release-m2`, made by the lead
on M1's commits (`.github/workflows/release.yml`, `scripts/mac-bundle.sh`, the proof under
`scripts/release/` are there). Rules: `briefs/README.md`. The owner's keys never enter this
container, the repository or CI: every key you make is a throwaway (`briefs/README.md`).

Read first: `docs/sync/status/release.md` decisions R2, R3 and R10; `docs/sync/spec/device.md`
§12.4 (lines 921 to 925); SYNC.md §8, the paragraphs "macOS" and "Android" (lines 368 to 375);
`crates/taskdeck-device/src/platform.rs` lines 236 to 300 (the Keychain store: the legacy
`SecKeychain` API, service `TaskDeck storage key`, the default keychain); `.github/workflows/release.yml`
and `scripts/mac-bundle.sh` (M1's); `android/ci.sh` `step_rehearsal` (how the throwaway key is
handled there); the head of `scripts/dev-setup.sh` and its Android pins (`CMDLINE_TOOLS_URL`,
`SDK_BUILD_TOOLS_PACKAGE`).

## A. `scripts/release/mac-sign.sh`: the owner's Mac

What the Keychain store needs to keep working across updates (owner's item 2): every build signed
by one local identity, "TaskDeck Local", a 20-year self-signed code-signing certificate kept in a
keychain of its own, locked outside signing and never granted "Always Allow" (SYNC.md §8, V1-8).
The Keychain item's access control then trusts that identity's apps (device.md §12.4).

- `identity` (once): makes the identity in `~/Library/Keychains/taskdeck-signing.keychain-db`,
  whose password `security create-keychain` asks for at the terminal (never in an argument or a
  file); locks after 5 minutes and on sleep; refuses when the keychain exists. Key and certificate
  made with macOS's own `/usr/bin/openssl` (LibreSSL): RSA 3072, SHA-256, 7,305 days, `CN=TaskDeck
  Local`, basic constraints CA false, key usage digital signature, extended key usage code signing,
  all critical. Imported into that keychain only, with no application pre-authorised (no `-T`, no
  partition list), then locked. The private key exists outside the keychain only in a temporary
  folder of mode 700 removed by a trap; no secret in an argument where it can be avoided (say where
  it cannot). Writes the certificate's SHA-1 and SHA-256 fingerprints beside the keychain
  (`taskdeck-signing.fingerprint`, public) and prints them for the owner to keep.
- `sign <zip or .app> [--sha256 <hex>] [--into <folder>]` (each build): the `--sha256` checked
  first when given (the runbook gives the value from the run's summary page); the zip opened with
  `ditto -x -k` into a temporary folder; exactly one bundle whose CFBundleIdentifier starts with
  `app.taskdeck.desktop` and whose `Contents/MacOS/TaskDeck` is an arm64 Mach-O; `xattr -cr` (the
  quarantine goes); the signing keychain unlocked at the terminal and locked again by a trap
  whatever happens; `codesign --force --options runtime --timestamp=none --sign "TaskDeck Local"
  --keychain <that keychain> --identifier <CFBundleIdentifier>`; then `codesign --verify --strict`,
  and the designated requirement must name the identifier and the certificate hash written by
  `identity` ("the same identity as every earlier build"). Installs into `--into` (default
  `~/Applications`): an existing bundle of the same name is replaced only when its identifier is
  the same and it is not running; anything else is refused and left untouched. Last, it runs the
  installed binary's `--data-folder` and prints the answer; for the rehearsal's identifier
  (`app.taskdeck.desktop.rehearsal`) the data folder must end in `TaskDeck Rehearsal`, else it says
  STOP and exits non-zero.
- `status`: the fingerprints, whether the signing keychain is locked, and for an installed bundle
  its designated requirement and whether it is this identity's.
- **A test mode for CI only**, refused unless `CI=true`: the keychain path and password from the
  environment, no prompts, the partition list set so `codesign` runs without a window. If
  `codesign` refuses a self-signed identity that has no trust setting, the test shows it; then the
  owner's mode adds a user trust setting for code signing only (`security add-trusted-cert -r
  trustRoot -p codeSign`, which macOS confirms with the owner's password), and says so.
- **Its CI self-test** (`scripts/release/test-mac-sign.sh`, a step of `release.yml`'s `macos` job
  after the bundle is zipped, on a copy, never on the artifact): `identity` and `sign` in the test
  mode, the signed bundle verified, its binary started with `--data-folder` and with
  `--import-check fixtures/legacy-main/small` (hardened runtime: it must still run). Then **the
  measurement** the runbook needs: a small C program (`clang -framework Security`) that creates or
  reads a generic password item in the default keychain through the legacy API the app uses, with
  `SecKeychainSetUserInteractionAllowed(false)`, built twice with different contents (two cdhashes,
  "build N" and "build N+1") and once more signed by a second throwaway identity; against a
  temporary keychain made the default: N creates and reads; N+1, same identity, reads (prints the
  `OSStatus`: 0 means no prompt after an update, -25308 means macOS would ask once); the other
  identity reads (must not succeed silently: if it does, the test fails). The item's ACL and
  partition list printed (`security dump-keychain -a`). The step prints the three results in one
  line each, plainly, for the lead to record; it fails only on the third or on a broken step.

## B. `scripts/release/apk-sign.sh`: the owner's computer (the Mac; Linux too)

The release key made once, each unsigned APK signed with it (owner's item 3). The key never
enters a session or the repository.

- `tools` (once): checks for a JDK 17 or later (`java -version`; when missing, it says where to get
  one, adoptium.net, and stops: it installs no JDK); installs Android's command-line tools from
  Google's official zip for macOS or Linux at the revision `scripts/dev-setup.sh` pins, checked
  against a SHA-256 written in the script, then `build-tools;37.0.0` through `sdkmanager`, into
  `~/.taskdeck-tools/android-sdk` (the licence shown to the owner to accept; the test mode accepts
  it).
- `keygen [--keystore <file>]` (once): default `~/.taskdeck-signing/taskdeck-release.p12` (folder
  mode 700, file 600); refuses a file that exists, a path inside a git work tree, and the usual
  synced folders (iCloud Drive, `~/Library/CloudStorage`, OneDrive, Dropbox). `keytool -genkeypair
  -storetype PKCS12 -alias taskdeck-release -keyalg EC -groupname secp256r1 -sigalg SHA256withECDSA
  -validity 10950 -dname "CN=TaskDeck release"`; keytool asks for the password at the terminal.
  Writes the certificate's SHA-256 (lowercase hex) beside it as `<file>.sha256` (public) and prints
  it, with a line telling the owner to back the keystore up to a second, encrypted place: a lost
  key means no update can be installed over the app.
- `sign <unsigned.apk> [--keystore <file>] [--sha256 <hex>] [--out <file>]` (each build): the
  `--sha256` checked first when given; the package is `app.taskdeck.phone` (`aapt2 dump badging`)
  and the APK is unsigned (else refused); `zipalign -c -P 16 -v 4` (16 KB pages) passes; `apksigner
  sign --ks <file> --ks-key-alias taskdeck-release --min-sdk-version 26`, apksigner asking for the
  password; `apksigner verify --min-sdk-version 26 --print-certs` must verify and its signer's
  certificate SHA-256 must equal `<file>.sha256`; prints the signed file, its SHA-256 and the
  install command (`adb install -r <file>`).
- `status [--keystore <file>]`: the fingerprint, and whether the keystore is where it should be.
- **A test mode**, refused unless `CI=true` or `CLAUDE_CODE_REMOTE=true`: the password from the
  environment (`-storepass:env`, `--ks-pass env:`), the keystore in a temporary folder outside the
  repository, removed at the end.
- **Its self-test** (`scripts/release/test-apk-sign.sh <unsigned.apk>`, a step of `release.yml`'s
  `android` job after the APK is built, on a copy): `keygen` and `sign` in the test mode, the signed
  APK verified with the fingerprint; `keygen` refusing an existing keystore and a path inside the
  repository; `sign` refusing a signed APK; a fingerprint that is another key's refused. Run it in
  this container too, on an unsigned release APK you build here (`bash scripts/dev-setup.sh
  android`, then `bash android/ci.sh apk-size`, in the background: it takes a while).

## Done means

`bash scripts/tests/run.sh` passes (M1's tests among them); `apk-sign.sh`'s self-test passes in
this container on a real unsigned APK; `release.yml` runs both self-tests (only CI runs the macOS
one: say what you could and could not check here; `bash -n` and a read of every macOS command
against its manual are the least); both scripts run under bash 3.2 (no bash 4 features: check by
reading, and with `bash --posix -n` where it helps). Report the macOS commands you were unsure of,
so that the lead reads the first CI run with them in mind.

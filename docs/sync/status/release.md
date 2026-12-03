# Stage `release`: status

**State (2026-11-30): every item of the owner's list built and merged (TT-SAL/taskdeck#74 to #78);
the owner ran the rehearsal on 2026-11-29 and handed back the report; its findings traced to
their causes (below, "The rehearsal of 2026-11-29") and handed to the hardening stage; not final**
(the nightly jobs, the signed-tag workflow and the other runbooks are the owner's "not now"). Lead:
the session on branch `claude/determined-carson-uh60hc`. Budget: **1.20 M of 1.5 M** agent tokens
(ledger below; the owner told at 1 M). This file is the stage's memory: rewritten as things change,
not appended to. A fresh session resumes from it alone.

## The report of 2026-11-29

**What the owner has now:**
- **The builds**, from every push to `day-planner` (and on demand): the release workflow's newest
  green run offers `taskdeck-windows` (`TaskDeck Rehearsal/TaskDeck.exe`), `taskdeck-macos` (`TaskDeck
  Rehearsal.app` in a zip), `taskdeck-android-unsigned` (`TaskDeck-unsigned.apk`) and `taskdeck-relay`
  (the dry run's bundle), each file's SHA-256 in `SHA256SUMS` and on the run's summary page, kept 30
  days. Every run proves the binaries lack the test-only trust (`device.md` §11.2: the feature
  check with an inverted tree, the marker scan of every file and archive member, both positive
  controls in the same run) and runs both signing scripts' self-tests.
- **The desktops' own data folder** (R2): the rehearsal builds use `TaskDeck Rehearsal`, never the
  legacy app's folder; `TaskDeck --data-folder` shows it before the first start.
- **`scripts/release/mac-sign.sh`** (the Mac: the "TaskDeck Local" identity once, each build signed
  and installed) and **`scripts/release/apk-sign.sh`** (the release key once, each APK signed and
  checked against its fingerprint). Measured on a Mac runner: an update signed by the same identity
  reads its Keychain key with no prompt; another signer is refused.
- **The runbooks** (`docs/sync/runbooks/`): the rehearsal and its report form, install and update on
  each platform, deploying a relay, a lost or stolen device; README's "Getting started with sync";
  SERVER.md and MOBILE.md marked as history.

**What the owner does next:** done on 2026-11-29 (the rehearsal and its report). Next: the
hardening stage, starting from "The rehearsal of 2026-11-29" below.

**Open, for the hardening stage** (and told to the owner):
- **The engine's simulator seeds (e-1):** they fail about half the runs of any pull request that
  marks every area, in code no stage of this session touched; this stage merged only on green
  rounds, never on a push made for new seeds.
- **The phone's way to Pair and Health (m3-2):** fixed here in the Devices screen; `bridge.md`
  §13.1 and BRIDGE-SCREEN-001 need the two rows at the consolidation, flagged to the owner.
- `device.md` §11.2 item 1's method misses a feature turned on by the root's own `[features]`
  (m1-1; the check is stricter than the text).
- The relay suite's slow-body bound (desktop notes lead-2) failed once more here.
- Not built (the owner's "not now"): the signed-tag release workflow and attestations, `nightly.yml`,
  the measurement script, the cutover and other runbooks, `check-runbooks.sh`, the documentation
  rewrite.

## The rehearsal of 2026-11-29 (the owner's report, and the causes)

**How it went.** The owner ran `rehearsal.md` on 2026-11-29, on the builds of 5fae1c7: a Mac on
macOS 15.0 (Apple silicon), a PC on Windows 11 Pro 25H2, a phone on Android 10 (API 29) with
WebView 157. Every step ran except 40 (the phone's own picture: did not work), 41 (so not
applicable) and 42 to 44 (background sync with the phone locked: not run, no time for the 40
minutes). Edits between the desktops showed in well under a second; the phone's reached both at
once; the public calendar feed and the weather reached all three at once; offline edits, revoking
the PC and pairing it again worked; the test relay and every device's test data were deleted. No
printer: the test sheet was saved as a PDF (allowed for the test sheet only; the runbook now says
so and says to delete it).

**The findings and their causes** (W4, two read-only investigators; full evidence, file and line,
in the working paper `docs/sync/status/release/rehearsal-2026-11-29.md`):

| Id | What the owner saw | Cause | Fix | Where | Status |
|---|---|---|---|---|---|
| r-1 | the phone app "looks completely borked", an unstyled page that works | **confirmed** (reproduced in headless Chromium with the release CSP): `PAGE_GUARD` step 3 (`android/page/guard.js`) removes every added node that *contains* a `meta[http-equiv]`, and the page's own `<head>` holds the CSP meta `bridge.md` §9.4 requires: the whole head goes, the stylesheet with it. The CSP itself lets the styles through | remove only the offending elements, never their container (one line); an appearance check in the emulator tests | `android`; `bridge.md` §9.6 (BRIDGE-DOC-001) text due | hardening, **first** |
| r-2 | the phone's own picture "doesn't work" | follows from r-1: the picture and the crop frame are drawn only by that CSS; the API 29 path (`ACTION_GET_CONTENT`) looks right | r-1, then check again on the phone; a test feeding the picker a content URI | `android` | hardening, with r-1 |
| r-3 | the Pair screen stuck on "Joining the board…", Cancel did nothing, a restart fixed it | likely: the Pair screen is an activity of its own; opening it stops `MainActivity`, whose `onStop` sets the app to the background, so the engine may not connect and the join never reaches Done (`device.md` §18.3); Cancel has nothing left to cancel after the join is persisted | "foreground" while any TaskDeck activity is started (a started-activity counter); on Done show "Paired." and close; no Cancel once persisted | `android`; BRIDGE-BG-003 text due | hardening |
| r-4 | every pairing needs a restart: to pair the next device, and to retry after a failure | **confirmed**: the facade keeps an ended pairing `Done` or `Aborted` until the next `pair_start` or `join` (`device.md` §18.3), and the SYNC section offers "Pair a device" and Join only when it is `Idle` | in `src/ui.rs` only: treat `Done` and `Aborted` like `Idle`; Cancel only for a live pairing | `desktop` | hardening |
| r-5 | took part of the address for the code | **likely**: the sheet shows the address and the code unlabelled, in the same large font; both are hyphenated groups of four ending in a group of two; the address wraps | label them "Address" and "Code" as the Join form does; never wrap the address (the owner asked for clearer marks) | `desktop` (`ui.rs`'s sheet) | hardening; the runbook explains it now |
| r-6 | the PC took about 20 s to go online after the network returned | **confirmed**: the desktop never calls `notify_resume()`, which `device.md` §17.9 asks of a desktop on a network change and on waking, so the reconnect waits out the full-jitter backoff | call it from the OS's network-change and wake events (Windows `NetworkInformation.NetworkStatusChanged`, a `windows` crate feature; macOS Network.framework or SCNetworkReachability, and the wake notification) | `desktop`, a shared-file change | hardening |
| r-7 | the Mac's CPU busy; the owner: "it should by default find the refresh rate of the monitor and set itself at twice that" | **confirmed**, the documented design: the frame cap defaults to uncapped, the surface is not paced by the display (`AutoNoVsync`), and the loop sleeps only when unfocused with the cursor outside for 10 s | **the owner's decision now** (it changes DOCUMENTATION.md §14.1 and §11's default): a default "auto" cap of twice the monitor's refresh rate (winit's `refresh_rate_millihertz`), clamped 15 to 360 | `desktop` | hardening |
| r-8 | renaming a task on Windows shows no text box (it does on the Mac); started with the ✎ button, the typing invisible in the planner's block, yet Enter saved the new name everywhere (the owner, 2026-11-30) | **likely** (the lead, from the owner's answers): the block's editor is laid out in `Rect::from_min_max(top + 15, min(top + 41, text bottom))` (`src/ui.rs` about line 6097), where the text area is the block less 5 points top and bottom; for a block shorter than about 25 points that rectangle is inverted, so the field gets focus and keystrokes but draws nothing. How tall a block is depends on its length and on the planner's points per minute at that window size, not on the system; the due marker's editor (a fixed 26-point field on its line) has no such case | lay the editor over the block's own row when the block is too short for two lines, a fixed-height field as the marker's (`src/ui.rs`) | `desktop` | hardening |
| r-9 | the Mac's install "asked for keychain password multiple times" | **confirmed**: `identity` asked three times at the terminal (twice at create, once more to unlock a keychain already unlocked) and once in the window | **done here**: the redundant unlock dropped in the owner's mode; every prompt numbered; the runbook says how many | `release` | done |
| r-10 | Health had no "Exact alarms:" row | by design: that row exists from Android 12 (API 31); below it exact alarms need no permission | **done here**: the runbook says so | `release` | done |
| r-11 | (found by D1) adding a device from a phone (API 30 and later) would stop the same way as r-3 | the same cause as r-3 | the same counter | `android` | hardening, with r-3 |

**The owner's words, for the hardening stage:** pairing must work without restarts (r-4); the pairing
code clearly marked (r-5); "the app is really crusty and needs to be polished"; the frame cap of r-7.

**The owner's ideas, not to be built yet** (the owner: "this should not be built yet obviously I just
wanted it written down somewhere"):
- several notes at once, for lists such as groceries;
- a password vault in the synced board: the passwords file encrypted, on top of the board's own
  encryption, with nothing in plain text anywhere. The lead's note for when it is planned: the
  strength would come from a vault key derived from a passphrase of its own (a memory-hard KDF,
  Argon2id), never stored and asked for on use, with the sealed entries carried by the existing
  sync as opaque values; more cipher layers add little against the attacks that matter (a weak
  passphrase, a device in someone's hands while unlocked), so one AEAD under that key, as seal
  already uses, is the usual design.

**r-8 answered by the owner (2026-11-30):** the rename was started with the ✎ button; in the planner
the typing could not be seen at all, and after Enter the new name showed in the task list and on
the other devices. That points at the block's editor drawing nothing (r-8 above).

**Recommended order for the hardening stage:** r-1 and r-2, r-3 and r-11, r-4, r-5, r-8, r-6, r-7 (all
small or medium); then the engine's seeds (e-1), backups (stage `recovery`, `device` task 11), the open
items of `device.md`, `android.md` and `desktop.md`, the security pass; then the rehearsal's steps 40
and 42 to 44 again on the phone.

## How this stage is run (the owner's decisions of 2026-11-29)

The owner's instructions for this stage, given when it started. They override SYNC_PLAN.md §6.11
where they differ; everything else of plan §3 holds.

**Goal: the rehearsal of plan §1.4 on the owner's own machines:** Windows, macOS and Android
against a test relay of the owner's own, with a made-up board only. After it comes a full hardening
stage (fixes, backups, the security pass), and only then do the owner's legacy board and private
calendars move in.

- **Nothing in this stage creates a board from the owner's legacy folders, and the new app must
  never read, move or write the legacy data folders:** it runs with a data folder of its own on each
  desktop (`TASKDECK_HOME` or the portable layout; if neither is safe on macOS, the smallest fix is
  added).
- **Prototype grade:** edge cases and minor things are ignored unless they would be very expensive
  to redo later.

**In this order:**
1. **Release builds as CI artifacts from `day-planner`:** the Windows app, the macOS app bundle,
   the unsigned release APK (built already) and the relay bundle (`relay/deploy.sh --dry-run`).
   Every release binary is proved to lack test-trust as `device.md` §11.2 says (`cargo tree`, the
   marker scan, both positive controls). **Done properly.**
2. **macOS:** what the Keychain store needs to keep working across updates (one local signing
   identity, `device.md` §12.4, SYNC.md §8): a script the owner runs once on the Mac to create the
   identity, and to sign each new build.
3. **Android:** a script the owner runs on their computer to make the release signing key once and
   to sign each unsigned APK with it. The key never enters a session or the repository.
4. **Runbooks in `docs/sync/runbooks/`,** short and literal, for the owner: the rehearsal (deploy a
   test relay; install the three apps, each desktop with its own data folder; create a made-up
   board; print a test recovery sheet; pair; try an edit each way, offline edits, revoke and
   re-pair, a public calendar feed, the weather, the phone's own picture, background sync with the
   phone locked; note what goes wrong in a form the owner can hand back; then delete the test relay
   and the test data); install and update per platform; deploying a relay; a lost or stolen device.
   An agent follows every step that can run in a container, literally.
5. **README:** getting started on the new system; SERVER.md and MOBILE.md marked as history.

**Not now:** the cutover runbook (written after hardening), any legacy import, the signed-tag
release workflow and attestations, nightly jobs, the measurement script, the other runbooks, the
documentation rewrite.

**Rules:**
- Plan §3.4 holds in full; agents never deploy, never touch a real relay, never handle the owner's
  keys.
- A change in another stage's paths is a commit of its own, noted in both status files.
- Specs change only for a format, protocol, crypto rule or cross-crate API.
- One pull request per milestone, merged by the lead when `gate` is green.
- One builder per milestone (`opus`, `high` or `medium` by difficulty), `sonnet` (`high`) for
  mechanical work, never `max`; no separate verify, security or exit-review agents.
- **Budget: 1.5 million agent tokens,** booked by `device.md`'s ledger method (its decision L5: per
  workflow, the higher of the workflow's own report and the sum over its agents' transcripts of
  input, cache writes and output). At 1 million the owner is told where the stage is; at 1.5
  million the stage stops and reports.
- The lead asks the owner only about what plan §3.5 lists; otherwise it decides, records the
  decision here, and keeps going.

## The plan of work

Briefs: `docs/sync/status/release/briefs/` (rules common to all in its `README.md`). Milestones in
this order, each one pull request merged on a green `gate`. Each builder works in a worktree of its
own (`/home/user/taskdeck-<id>`, local branch `release-<id>`) and never pushes; the lead pushes
(R7).

| Milestone | Owner's item | Agent | What | Check | Pull request |
|---|---|---|---|---|---|
| M0 | — | the lead | this file: the owner's decisions and the plan (status only, R9) | `changes`, `gate` | "release: the owner's decisions of 2026-11-29 and the plan of work" |
| M1 | 1 | B1 (`opus`, `high`) | `.github/workflows/release.yml`; the proof in `scripts/release/` (`cargo tree`, the marker scan, both positive controls) and its tests; `scripts/mac-bundle.sh`; the relay bundle (`relay:` commit); the desktops' own data folder (`desktop:` commit, R2) | the workflow's run on the pull request: four artifacts, each scanned, both controls passing in the same run; the scripts' tests in the container | "release: the builds" |
| M2 | 2, 3 | B2 (`opus`, `medium`) | `scripts/release/mac-sign.sh`: the "TaskDeck Local" identity once, each build signed and installed; a self-test on CI's macOS runner, with the Keychain measured across two builds. `scripts/release/apk-sign.sh`: the release key once, each unsigned APK signed and checked against the key's fingerprint; a self-test on the APK the workflow built, with a throwaway key | the self-tests in the workflow's run; `apk-sign.sh` in the container with a throwaway key | "release: the signing scripts" |
| M3 | 4, 5 | B3 (`sonnet`, `high`) | the runbooks (the rehearsal, the report form, install and update on Windows, macOS and Android, deploying a relay, a lost or stolen device); README's getting started; SERVER.md and MOBILE.md marked as history; every container step run literally, its output recorded | the record of the literal run | "release: the runbooks" |

## Decisions (with reasons)

- **R1. The milestones follow the owner's order, three builders for five items.** Item 1 is its own
  milestone (the largest, and security-critical). Items 2 and 3 are one (two owner-run signing
  scripts of the same shape, each with a self-test in the release workflow M1 writes). Items 4 and
  5 are one (documentation, written against what M1 and M2 built). Each agent costs about 83,000
  tokens before it does anything (`device.md`), and the budget is 1.5 M.
- **R2. The desktops' own data folder: the per-user folder's name fixed at build time, and a
  look before the first start.** Today (`src/paths.rs`) the app takes `TASKDECK_HOME`; else the
  project root under `target/`; else the executable's folder when it holds `taskdeck_data/` or
  `images/`, or is writable and not inside a macOS bundle (the portable layout); else the per-user
  folder, `%APPDATA%\TaskDeck` or `~/Library/Application Support/TaskDeck`, which is where a legacy
  app installed as a bundle or in a read-only place keeps its board (README, "Getting started").
  On Windows the portable layout is safe: the rehearsal's build is unzipped into a new folder of its
  own and keeps `taskdeck_data\` there. **On macOS neither is safe:** a bundle never takes the
  portable layout and always ends at `~/Library/Application Support/TaskDeck`; an app started from
  Finder or the Dock gets no `TASKDECK_HOME` (only `launchctl setenv`, which would redirect the
  legacy app too if it reads the variable); and a quarantined bundle started where it was unzipped
  runs translocated, from a random read-only path. The smallest fix (a `desktop:` commit in M1):
  - the per-user folder's name is fixed when building, by `TASKDECK_USER_DIR_NAME`; unset, it stays
    `TaskDeck` (`taskdeck` on Linux), so every other build, the resolution order and the cutover
    later (the app opening the folder the legacy app used) are unchanged. The release workflow
    builds both desktop apps with `TaskDeck Rehearsal`: on macOS the data then lives in
    `~/Library/Application Support/TaskDeck Rehearsal` wherever the bundle sits, translocated or
    not; on Windows the fallback behind the portable layout is `%APPDATA%\TaskDeck Rehearsal`;
  - `TaskDeck --data-folder` prints the folder the app would use and creates nothing, so the
    runbook checks it before the first start. The two ways left to a legacy folder, a
    `TASKDECK_HOME` set for the whole account and (Windows) unzipping into the legacy app's own
    folder, are what that check catches.
  - Not taken: `taskdeck_data/` beside the `.app` (it falls back to the legacy folder when the
    bundle is moved or translocated); `LSEnvironment` in the bundle's `Info.plist` (Launch Services
    caches it, and a stale cache falls back silently); refusing a folder that holds legacy files
    (the cutover needs the app to open that folder later).
  The keys are not in the data folder: DPAPI's under `%LOCALAPPDATA%\TaskDeck\keys\`
  (DEV-KEY-003), the Keychain's as items `TaskDeck storage key` (DEV-KEY-004). Neither is a legacy
  folder (the legacy app keeps nothing there); the rehearsal's cleanup removes them.
- **R3. The CI artifacts are the rehearsal's builds.** Release profile, no test-trust, built from
  `day-planner`, the desktop apps with the folder name of R2; the macOS bundle is
  `TaskDeck Rehearsal.app`, identifier `app.taskdeck.desktop.rehearsal`, so it cannot replace a
  legacy `TaskDeck.app` beside it and the Dock tells the two apart. The builds the owner keeps after
  the cutover come from the signed-tag release workflow, which is not built now. The phone takes the
  unsigned release APK (`app.taskdeck.phone`), signed by the owner's own release key (owner's item
  3), not the rehearsal APK of stage `android` (its throwaway key changes with every build, so no
  build could update the last); the rehearsal's data on the phone goes when the app is uninstalled
  at the end.
- **R4. `taskdeck-recover` is not built or scanned in this stage.** It is not among the owner's four
  artifacts, and stage `recovery` has not merged (its crate is the skeleton). `device.md` §11.2 item
  2's other binaries are all scanned.
- **R5. The release workflow is `.github/workflows/release.yml`, and it does only what the owner
  asked now:** it builds and checks on pushes to `day-planner`, on demand (`workflow_dispatch`), and
  on pull requests that change release's files (the dry run); it publishes nothing (no release, no
  tag, no attestation). The owner downloads the artifacts of the newest green run on `day-planner`.
- **R6. Only the last job uploads what the owner downloads.** The build jobs hand their files to a
  `verify` job, which scans every file of every artifact and runs both positive controls in the
  same run (DEV-TRUST-003), then uploads the four artifacts with their SHA-256s, also on the run's
  summary page. A run whose check failed leaves the owner nothing to take.
- **R7. One branch, pull requests in sequence; builders in worktrees, never pushing; the lead
  pushes** (as `device` L1 and L11, `android` D2, D3 and D5). After a squash merge, `day-planner` is
  merged back into the branch instead of rewriting it.
- **R8. Agents.** B1 `opus` at `high` (the hardest, security-critical); B2 `opus` at `medium`; B3
  `sonnet` at `high` (documentation). B3 also runs every runbook step that can run in a container,
  literally, and records what each printed: the owner's "an agent follows every step" with one
  builder per milestone, so no second agent.
- **R9. The owner's decisions and this plan go up first, alone** (as `device` L12): a status-only
  pull request needs no CI job but `changes` and `gate`, and a reclaimed container then loses
  nothing of them.
- **R10. The owner runs the signing scripts on the Mac.** Both are bash, written for macOS's bash
  3.2 and its own tools (`security`, `codesign`, `ditto`; for the APK a JDK and Android's
  build-tools); the APK script also runs on Linux, where its self-test runs. Windows would need Git
  Bash and the build-tools' `.bat` wrappers, which nothing here can test.
- **R11. The relay bundle comes from `relay/deploy.sh --dry-run`,** which gains `--outdir <dir>` to
  keep it (a `relay:` commit). Its deploy and secret modes are unchanged and still refuse to run in
  CI and in a cloud session; `relay/README.md`'s "CI never runs it" becomes "CI runs only
  `--dry-run`, which uploads nothing".

## Gate

`scripts/gates/release.gate`. This stage builds only part of it (the owner's "not now"), so it does
not reach `final`:
- `verifier-tests` (`bash scripts/tests/run.sh`): the proof's tests are among them (M1);
- `runbooks` (`bash scripts/release/check-runbooks.sh`): not written; under the owner's model an
  agent follows the steps (R8), and its record stands in this file;
- `dry-run`: the release workflow's run on a pull request (M1, M2);
- `nightly`: not now;
- `spec-coverage`: release owns one clause, DEV-TRUST-003, cited by the proof's tests (M1);
- `no-unimplemented`, `no-skipped-tests`: hold.

What the lead runs for each pull request: the CI jobs it triggers and the release workflow's run,
read by the lead; `bash scripts/tests/run.sh`; the root package's `cargo test --locked --lib` when
`src/` changes; `bash relay/test/run.sh core` when `relay/` changes.

## The runbooks' literal run (B3, 2026-11-29)

The owner's "an agent follows every step that can run in a container, literally" (R8). In this
Linux container, in M3's worktree, with the Mac's Terminal commands run where they work on Linux and
`HOME` pointed at a scratch folder for the APK steps (so the default paths were the real defaults):

| Runbook, step | Command | What it printed | As the runbook says |
|---|---|---|---|
| rehearsal 2 | `echo "TASKDECK_HOME=[$TASKDECK_HOME]"`; the grep of the shell start-up files | `TASKDECK_HOME=[]`; nothing | yes |
| rehearsal 7 | `git clone https://github.com/TT-SAL/taskdeck.git …`, `git checkout <sha>` | the clone; "detached HEAD"; the commit | yes |
| deploy-relay 4 | `node --version` | `v22.23.5` | yes |
| deploy-relay 5 to 8 | `cd scripts/wrangler`, `npm ci`, `export WRANGLER=…`, `"$WRANGLER" --version` | `added 82 packages`, `found 0 vulnerabilities`; `4.166.0` | yes |
| deploy-relay 9 | `bash relay/deploy.sh --dry-run` | `Total Upload: 85.89 KiB / gzip: 22.82 KiB`, the BOARD binding, `--dry-run: exiting now.`, the bundle listed; exit 0 | yes |
| deploy-relay 11, 12 | `NAME="td-$(openssl rand -hex 6)"`; the `ORIGIN` line | a name `deploy.sh` accepts; an upper-case placeholder failed `deploy.sh`'s rule, so the runbook now says "lowercase" (run again: passes) | after the fix |
| install-android 2 | `java -version` | `openjdk version "21.0.13.1"` | yes |
| install-android 3 | `bash scripts/release/apk-sign.sh tools` (twice) | the checksum matched the pin; sdkmanager's licences (`y` nine times, on standard input); `installed build-tools;37.0.0`; then "already in" | yes |
| install-android 4 | `bash scripts/release/apk-sign.sh keygen` | through a pseudo-terminal: three password prompts, the keystore (folder 700, file 600) and its SHA-256 written. A pipe does not work (m3-1) | yes, at a terminal |
| install-android 6 | `… status` | the keystore, `-rw-------`, the same SHA-256, the build-tools | yes |
| install-android 9, 10 | `shasum -a 256 …/TaskDeck-unsigned.apk`; `… sign … --sha256 <it>` | `SHA-256 matches`, `package app.taskdeck.phone`, `unsigned`, `aligned`, the password prompt, `signed and verified: the signer is <keygen's SHA-256>`, the signed file and its hash; a wrong `--sha256`: `nothing signed`, exit 1 | yes |

Not runnable here: rehearsal 3, 5, 8 to 53 (Windows, macOS, the phone, a Cloudflare account, a
printer, the 40-minute wait); deploy-relay 1 to 3, 10, 13 to 20 (`wrangler login`, the deploy, the
create secret, `--close`, `wrangler delete`); every step of install-windows, install-macos (macOS
only: `mac-sign.sh` says so on Linux) and lost-device; install-android 5, 7, 8, 11 to 14 (the
backup, the download, `adb`, the phone). `deploy.sh` ran only with `--dry-run`; `wrangler login`
never ran; the throwaway key and its folder were deleted.

## Changes by the hardening session

- **H3 (`docs/sync/status/hardening.md`, builder D, 6a62814):** DOCUMENTATION.md §11, §13, §14.1: the
  "auto" frame cap, twice the display (the owner's decision of 2026-11-30, rehearsal r-7).
- **H9 (the lead):** m1-1 written into `device.md` §11.2 item 1.
- **H10 (builder R, the lead):** `release.yml`'s real release on a signed `v*` tag with attestations
  (the dry run kept), `nightly.yml`, release mode naming `day-planner`'s `allowed_signers`, the
  cutover runbook and the install runbooks' verification; the lead's fix of the runbook's
  recovery-tool steps (`--address`), found by running its container steps literally.
- **s1-1 (the lead):** a release is checked with git alone, before any checkout, against a copy of
  `allowed_signers` kept outside the repository; the tag ruleset; `scripts/tests/test-release-verify-tag.sh`.

## Token ledger

Booked by `device.md`'s decision L5. At 1 M the owner is told where the stage is; at 1.5 M it stops.

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W1 (wf_012dc720-f15): B1 alone (cache writes 0.24 M), no continuation | 1 | 0.24 M | 0.33 M | 0.33 M | 0.33 M |
| W2 (wf_83d897ba-985): B2 alone (cache writes 0.12 M), beside M1's CI, no continuation | 1 | 0.17 M | 0.18 M | 0.18 M | 0.51 M |
| W3 (wf_199f1a0f-0ee): B3 alone, `sonnet` at `high` (cache writes 0.28 M), beside M1's CI, no continuation | 1 | 0.28 M | 0.36 M | 0.36 M | 0.87 M |
| W4 (wf_e42670b5-4ad): the rehearsal's diagnosis, D1 (the Android app) ∥ D2 (the desktops), `opus` at `medium`, read-only (cache writes 0.27 M) | 2 | 0.33 M | 0.33 M | 0.33 M | **1.20 M** |

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_e42670b5-4ad | W4: the rehearsal's diagnosis (D1 ∥ D2), read-only, no commits | done (7 min, 108 tool uses) | the causes of r-1 to r-11 with their evidence: the working paper `release/rehearsal-2026-11-29.md`; r-1 reproduced in headless Chromium with the release CSP and the guard, and its fix checked there |
| wf_199f1a0f-0ee | W3: B3 (`sonnet`, `high`; brief `m3-runbooks.md`, worktree `taskdeck-m3` on M1's and M2's commits), beside M1's CI | done (16 min, 101 tool uses; no continuation) | 1ccb4fe (the eight runbooks: `README.md`, `rehearsal.md` (53 steps), `rehearsal-report.md`, `install-windows.md`, `install-macos.md`, `install-android.md`, `deploy-relay.md`, `lost-device.md`), 579fc13 (README's "Getting started with sync", "On your phone" a pointer to the Android app; SERVER.md and MOBILE.md marked as history). The literal run (below, "The runbooks' literal run"). Findings m3-1 to m3-7; m3-2 fixed by the lead (an `android:` commit) |
| wf_83d897ba-985 | W2: B2 (brief `m2-signing.md`, worktree `taskdeck-m2` on M1's commits), beside M1's CI | done (20 min, 43 tool uses; no continuation) | 85f5d44 (`scripts/release/mac-sign.sh`: `identity` once, `sign` each build, `status`; signs by the certificate's SHA-1 and checks the designated requirement names the identifier and only that hash; hardened runtime; installs into `~/Applications` replacing only the same identifier when not running; `--data-folder` must end in `TaskDeck Rehearsal` for the rehearsal's identifier. `scripts/release/test-mac-sign.sh`: the CI self-test and the Keychain measurement, a C probe built twice and once by a second identity), ec572bb (`scripts/release/apk-sign.sh`: `tools` (Google's command-line tools for Linux, Mac arm64 and Mac x86_64 pinned by SHA-256, `build-tools;37.0.0`), `keygen` (EC P-256, 30 years, `~/.taskdeck-signing/taskdeck-release.p12`, refusing git work trees and synced folders), `sign` (unsigned `app.taskdeck.phone` only, `zipalign -P 16`, the signer's SHA-256 against `<keystore>.sha256`), `status`; `scripts/release/test-apk-sign.sh`, 20 cases), cd06ec9 (`release.yml` runs both self-tests). Its checks here: the APK built (17,458,983 bytes, the eight permissions); `apk-sign.sh tools` in the test mode installed build-tools 37.0.0; `test-apk-sign.sh` 20 of 20 on that APK, made to fail by disabling the fingerprint comparison; `scripts/tests/run.sh` all passed; `bash -n` and `bash --posix -n` on the four scripts. **Nothing macOS has run yet**: the first run of the macOS self-test is M2's pull request. Findings m2-1 to m2-6 (below) |
| wf_012dc720-f15 | W1: B1 (brief `m1-builds.md`, worktree `taskdeck-m1`) | done (27 min, 107 tool uses; no continuation) | 84b5355 (relay: `deploy.sh --dry-run --outdir`), b7663b7 (desktop: `TASKDECK_USER_DIR_NAME`, `--data-folder`), d43e7ff (release: `release.yml`; `scripts/release/` `builds.sh` (each build's arguments in one place), `feature-check.sh`, `scan-markers.py` (`absent`, `present`, `shape`), `controls.sh`, `build-desktop.sh`; `scripts/mac-bundle.sh`), ca9cde6 (scripts: `test-release-scan.sh` 50 cases, `test-release-features.sh` 34, each made to fail by a mutation of the code it tests). Its checks in the worktree: `scripts/tests/run.sh` all passed; the root package's library tests (197; 181 without the window) and the local-only headless flow; a bad `TASKDECK_USER_DIR_NAME` fails the build; the Linux release build with `TaskDeck Rehearsal`, copied into a read-only folder, prints `…/.local/share/TaskDeck Rehearsal` with `--data-folder` and creates nothing; the relay dry run keeps a bundle; the scan finds neither marker in that release binary; both positive controls pass; the feature check is clean for all six builds, and with `test-trust` put into the root's `default` for a moment it fails. Findings m1-1 to m1-8 (below) |

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|
| TT-SAL/taskdeck#77 | M3, "release: the runbooks": the eight runbooks, README's "Getting started with sync", SERVER.md and MOBILE.md as history, the stage's report. Documentation only: `changes` and `gate` green at the first run | 7fec061 |
| TT-SAL/taskdeck#76 | M2, "release: the signing scripts": `mac-sign.sh`, `apk-sign.sh`, their self-tests in `release.yml`, the `android:` fix 8c458f4 (m3-2). Seven rounds: the macOS self-test's three fixes (m2-7 the search list, m2-8 codesign pre-authorised in the test mode with time limits, m2-9 the locked keychain's settings), the engine's seeds red in three, the relay's slow-body bound and a slow API 36 emulator once each; merged on round 7, every job of `ci.yml` and the release workflow green | 2902aa2 |
| TT-SAL/taskdeck#75 | M1, "release: the builds": `release.yml`, the proof, `mac-bundle.sh`, the `relay:`, `desktop:` and `scripts:` commits. Round 1: the release workflow green at once (the four builds, the shapes, the scan; its controls cancelled by the next push); `gate` red from the engine's seed 14940337513401812398 (e-1). Round 2 (a status commit): green on all 29 jobs (the engine's seeds passed on three systems, the desktop matrix, both emulators) and the release workflow green end to end, both positive controls passing | 4bc1a9e |
| TT-SAL/taskdeck#74 | M0: the owner's decisions and the plan (status only) | 843ae7a |

## Changes in other stages' paths (this session)

Each a commit of its own, its subject naming the area, noted in that stage's status file too.

- **`android:` 8c458f4** (M2's pull request; made by the lead, finding m3-2):
  `DevicesModel.kt`, `Screens.kt`, `DevicesModelTest.kt`. A phone that holds no board had no way to
  the Pair screen's join flow, and no phone any way to Health; the Devices screen now offers "Join a
  board" while unpaired and "Open Health" always. Noted in `android.md`.

- **`relay:` 84b5355** (M1): `relay/deploy.sh --dry-run` takes `--outdir <dir>` and keeps the
  bundle there (R11); without it, as before. The deploy, `--open` and `--close` modes are unchanged
  and still refuse CI and a cloud session; `relay/README.md` says CI runs only the dry run. Noted in
  `relay.md`.
- **`desktop:` b7663b7** (M1): `src/paths.rs`, `src/main.rs`: the per-user folder's name from
  `TASKDECK_USER_DIR_NAME` at build time (unset: today's names), and `TaskDeck --data-folder` (R2).
  Noted in `desktop.md`.
- **`scripts:` ca9cde6** (M1): `scripts/tests/test-release-scan.sh` and
  `test-release-features.sh`, the proof's tests, in foundation's test directory (the gate's
  `verifier-tests` row runs `scripts/tests/run.sh`). Noted in `foundation.md`.

## Findings (M1 on)

Low unless marked; left as they are unless the line says otherwise.

- **m1-1 (spec text due at the consolidation; done properly here).** `device.md` §11.2 item 1's
  method, `cargo tree -e features`, does not show a dependency's feature that the root package turns
  on through its own `[features]` table (`test-trust` put into `task_deck`'s `default` leaves the
  plain tree clean). `feature-check.sh` therefore also runs `cargo tree -e features -i <crate>` for
  `taskdeck-device`, `taskdeck-seal` and `taskdeck-sync`, which shows it; the experiment is in W1's
  row. Stricter than the text, nothing loosened; no dev-dependency puts a forbidden feature into a
  tree, so `-e features` is used as written. The spec is not changed now (the owner's rule: specs
  change only for a format, protocol, crypto rule or cross-crate API).
- **m1-2 (fixed by B1).** `printf | grep -q` under `pipefail` fails open on a long tree (grep leaves
  early, printf gets SIGPIPE, the pipe's failure reads as "not found"); here-strings instead, and a
  test with a long tree.
- **m1-3 (decided by B1).** The folder name must also begin and end with a letter or digit: Windows
  drops a trailing space or dot, so `TaskDeck ` would be the legacy folder.
- **m1-4.** A build name equal to the default but for letter case (`taskdeck` on macOS's
  case-insensitive disk) would reach the legacy folder; not refused. CI sets `TaskDeck Rehearsal`.
- **m1-5 (for the runbooks).** The keys do not follow the folder name: DPAPI's under
  `%LOCALAPPDATA%\TaskDeck\keys\`, the Keychain items `TaskDeck storage key` (R2). The rehearsal's
  cleanup removes them.
- **m1-6 (a rule broken, no effect).** To see `--outdir` refused outside `--dry-run`, B1 ran
  `relay/deploy.sh --name abc-def --outdir x` once without `--dry-run`. It stopped at its argument
  check (exit 2), before any wrangler call and before its own cloud-session guard; nothing was
  deployed or contacted. Against the letter of plan §3.4 ("never run deploy.sh except with
  `--dry-run`", `briefs/README.md`); recorded, and the next briefs repeat the rule.
- **m1-7.** `TaskDeck Rehearsal` is 18 characters; Apple suggests at most 15 for CFBundleName.
  Harmless (the menu bar shows it whole).
- **m1-8.** The relay artifact holds wrangler's `worker.js.map` and `README.md` beside `worker.js`.
- **m2-1.** Build-tools 37's `apksigner verify --print-certs` prints `V3.0 Signer: certificate
  SHA-256 digest:`, not `Signer #1 …`; `apk-sign.sh` takes both and wants one digest only.
- **m2-2.** Google publishes the Mac command-line tools as two zips (`mac_arm64`, `mac_x86_64`) at
  build 15859902; both pinned, checked against Google's published SHA-256 and the repository XML's
  SHA-1. `dev-setup.sh` (Linux only) is unchanged.
- **m2-3.** In the test mode `mac-sign.sh` gives `security` the throwaway keychain's password as an
  argument (`-p`, `-k`); in the owner's mode `security` asks at the terminal. `security import`
  takes the p12's one-time passphrase only as an argument, in both modes; it guards a file in a
  mode-700 folder for seconds.
- **m2-4.** The refusal of an APK of another package is tested with a zip that is no APK.
- **m2-5.** The scripts were checked against bash 3.2 by reading and `bash --posix -n` only.
- **m2-6 (for the runbooks).** If `codesign` refuses a self-signed identity without a trust setting,
  `identity` adds a user trust setting for code signing only, and macOS asks for the login
  password once. The CI self-test shows whether that happens.
- **e-1 (the engine's, told to the owner).** TT-SAL/taskdeck#75's runs met two more failing
  simulator seeds in `crates/taskdeck-sync`, which this stage does not touch: **9082504638601879953**
  (the push run, base 9082504638601879920; invariant 2: an acknowledged entry lost to a relay
  rollback with no alarm, its device retired but meeting a relay state of the reference log later)
  and **14940337513401812398** (the pull-request run, base 14940337513401812349 on all three
  systems; invariant 3: entries accepted 0 times, in their outboxes, acknowledged by no relay, the
  family of the open seed 5629730191618204898); TT-SAL/taskdeck#76's second round met
  **2626537340951043333** (invariant 3, a retired device's entries acknowledged by no relay, the
  same family) and **2626537340951043349** (invariant 2, an acknowledged entry lost to a relay
  rollback), base 2626537340951043323. Three of the five runs of this stage's pull requests so far
  met one. The engine job runs on this stage's pull requests
  because `.github/workflows/release.yml` marks every area (`test-ci-changes.sh` lists it so, on
  purpose: the rule stays). Under `device.md`'s rule the simulator and its invariants are not
  changed, and no commit is pushed only for new seeds. A red `gate` from them blocks a merge: one
  more round with this stage's own commits, then the owner decides (plan §3.5: merging past a red
  check would weaken the gate).
- **m3-1.** `apk-sign.sh keygen` takes its password only at a terminal (its two keytool runs each
  read the console; a pipe is used up by the first). A real Terminal works (checked through a
  pseudo-terminal); the runbook never pipes it.
- **m3-2 (fixed by the lead; spec text due at the consolidation; told to the owner).** A phone that
  holds no board had no way to the Pair screen: the page opens only Devices (`bridge.md` §8, the
  tray sheet, BRIDGE-FORK-002 lists no other button), the Devices screen offered Pair only in
  re-pair mode (§13.1), and nothing opened Health. Without it the rehearsal cannot pair the phone.
  The fix, in the native Devices screen rather than in the page: "Join a board" (opens Pair in join
  mode) while the phone is unpaired, "Open Health" always; navigation only, no call, no
  authentication (8c458f4, JVM test `anUnpairedPhoneJoinsFromHereAndEveryPhoneOpensHealth`).
  §13.1's table and BRIDGE-SCREEN-001 ("exactly the actions of §13.1's table") get the two rows at
  the consolidation: the lead reads the MUST as incomplete, not loosened (both rows open screens
  §13.1 lists; nothing desktop-only is reachable), and flags it to the owner, who may reverse it. The
  page was left alone, because a button there would be a difference BRIDGE-FORK-002 does not admit.
- **m3-3.** The runbooks' screen words come from the code (`src/ui.rs`, `Screens.kt`,
  `DevicesModel.kt`); no window was driven here.
- **m3-4.** The owner installs wrangler with `npm ci` in `scripts/wrangler/` (`dev-setup.sh`
  refuses wrangler outside CI and cloud sessions); its `node_modules` shows as untracked in the
  owner's clone.
- **m3-5 (left for the documentation rewrite).** README's other paragraphs still name the removed
  `taskdeck-server` and the old phone view.
- **m3-6.** `deploy.sh` deploys from the clone's `relay/`; the `taskdeck-relay` artifact is only the
  dry run's proof.
- **m3-7.** `deploy-relay.md`'s dashboard steps and what `wrangler delete` asks and removes come
  from what is known, not from a run; the rehearsal confirms them.
- **m2-7 (fixed by the lead).** The first run of the macOS self-test stopped at `identity`'s trial
  signature: `codesign` answered "no identity found" for the new identity, with and without the
  admin trust setting. `codesign` looks an identity up only in a keychain of the user's search list,
  `--keychain` or not; `unlock()` now puts the signing keychain on that list (every keychain already
  there kept) before each signature, and a refusal prints the list and the keychain's code-signing
  identities (f89b547).
- **m2-8 (fixed by the lead).** With the keychain on the search list, the self-test's first
  signature waited for the key's "Allow" window, which a CI runner never shows (the key is imported
  with no application allowed, as the owner's mode wants). The test mode alone imports with `-T
  /usr/bin/codesign`; in the test mode every `codesign` and probe run stops after 120 s (60 s)
  through perl's `alarm` (1ffe8ae).
- **m2-9 (fixed by the lead).** The self-test then waited in its own `security show-keychain-info`,
  which asks for the password of a locked keychain; the lock state now comes from `mac-sign.sh
  status` (read without unlocking) and the settings are read unlocked (dc51fbb, a3287da).
- **The Keychain across updates, measured (TT-SAL/taskdeck#76, release run 46269207882 on
  a3287da, macOS runner):** a small C program on the legacy `SecKeychain` API the app uses, signed
  by a throwaway "TaskDeck Local", made a generic password item in a temporary default keychain
  (`create OSStatus 0`, `read OSStatus 0`); **the next build, same identity, a new cdhash, read it
  with no prompt (`OSStatus 0`)**; the same binary signed by another self-signed identity was
  refused (`-25293`, errSecAuthFailed). So one local signing identity is what keeps the Keychain
  store working across updates (`device.md` §12.4), and an app signed otherwise cannot read the key
  without the owner's consent. Also measured: `codesign` takes the self-signed identity with no
  trust setting (so `identity` asks for no login password), the hardened-runtime bundle runs
  (`--data-folder`, `--import-check`), and its designated requirement is `identifier
  "app.taskdeck.desktop.rehearsal" and certificate leaf = H"<the identity's SHA-1>"`.
- **m1-9 (fixed by the lead).** The release workflow's relay job called `dev-setup.sh relay`, which
  stops when the runner's default Node is older than 22; it now first takes a Node 22 from the
  runner's tool cache, as `relay/ci.sh` does.

## Open questions for the owner

Flagged, for the owner to keep or reverse:
- **m3-2:** the lead's reading of BRIDGE-SCREEN-001 ("exactly the actions of §13.1's table") as
  incomplete, with the Devices screen's two navigation rows ("Join a board", "Open Health") added
  before the spec says so.
- **R2:** the rehearsal builds differ from the eventual release builds by the per-user folder's name
  (`TaskDeck Rehearsal`), set at build time.

Told: the engine's simulator seeds (e-1) hold `gate` red on about half the runs of the pull requests
that mark every area; the hardening stage, or the engine's session, settles them.

## Changes by later stages

Changes to this stage's paths after its exit.

- **2026-11-30, by stage `hardening` (builder P, H17, finding H2): `scripts/release/apk-sign.sh`,
  `scripts/release/ApkCompare.java`.** The build-tools are Google's archive, pinned by SHA-256; every
  signing checks the files it runs against pinned hashes and compares the signed APK with the
  unsigned one. `install-android.md` updated. Test: `scripts/tests/test-release-apk-sign.sh`.

- **2026-11-30, by stage `hardening` (builder P, H17, finding H5): `scripts/release/build-desktop.sh`.**
  It runs `bash scripts/ci/toolchain.sh --verify` (no compiler is run to find the toolchain) before the release compile; a compiler that is not
  the pinned one stops the build. Test: `scripts/tests/test-release-features.sh`.

- **2026-11-30, by stage `hardening` (builder P, H17, finding M6): `docs/sync/runbooks/deploy-relay.md`.** The
  deploy runbook installs wrangler with `npm ci --ignore-scripts` and says why. Test: the npm cooldown's
  `scripts/tests/test-npm-cooldown.sh`; the runbook itself cannot be driven by a test.

- **2026-11-30, by stage `hardening` (builder P, H17, low 34): `.github/workflows/release.yml`.** The seven
  owner-facing uploads are skipped for a pull request from a fork. Test: `scripts/tests/test-workflow-fork-uploads.sh`.

## Commands

- The scripts' tests: `bash scripts/tests/run.sh`
- The release workflow: `.github/workflows/release.yml` (its run on a pull request is the dry run)
- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a finished workflow: `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`
- **2026-11-30, by stage `hardening` (second outsider review L8, builder E1, H17):
  `docs/sync/runbooks/lost-device.md` section D.** After Reset trust or a move the old board stays alive
  on its Worker: the runbook now says to put the new board on a separate Worker and delete the old one
  (never while the new board shares it), or to revoke devices before Reset trust.
- **2026-11-30, by stage `hardening` (second outsider review, unverified lows 1 and 31, builder E1, H17):
  `relay/deploy.sh`, `docs/sync/runbooks/deploy-relay.md` step 13.** A list of secrets that wrangler could
  not return no longer reads as "no TOKEN_KEY": the script stops and changes no secret, in deploy,
  `--open` and `--close`. Its test is `relay/test/deploy.test.mjs` (stage relay's CI).
- **2026-11-30, by stage `hardening` (the lead, H19, the owner's answer to Q9): `docs/sync/runbooks/cutover.md`
  step 10.** A branch ruleset for `day-planner` (no deletion, no force push, a pull request required),
  and why code-owner review stays off while the agents open pull requests under the owner's account.
- **2026-12-01, by stage `hardening` (builder, H20): `scripts/tests/test-release-mode.sh`, `scripts/release/apk-sign.sh`,
  `scripts/tests/test-release-apk-sign.sh`, `.github/workflows/release.yml` (the release notes' pointer).** The release-mode
  test now builds its "no key" fixtures from the committed file's comment lines and accepts the file empty or with the
  owner's one key, so the cutover's key pull request (step 9) can go green; `apk-sign.sh keygen` removes the new keystore
  when the certificate export fails (a mistyped third password) instead of promising a `status` that writes nothing;
  the notes name the heading `A release: verify every file first` of `install-macos.md`. Items cut-B-1, and-3, rel-A-1.
- **2026-12-01, by stage `hardening` (builder, H20): `docs/sync/runbooks/` (all pages except `install-android.md`'s own lines, below).** The
  runbooks were audited step by step against the code and the cutover's one-time path fixed: `gh` and git sign-in and identity (steps 6, 9),
  the one `gate` check in the branch ruleset (step 10), a release signed and installed only from `~/taskdeck` at the verified tag
  (`install-macos.md` R5, R6; `deploy-relay.md`), the cutover's real screens and prompts (steps 21 to 33), the create secret's
  closing, wrangler's logout and new-window lines, `lost-device.md` sections D to F, `cutover.md` part L. Each item is in `hardening.md`, H20.
- **2026-12-01, by stage `hardening` (builder, H21-A): `docs/sync/runbooks/total-loss.md` (new), `README.md`, `cutover.md` part J,
  `lost-device.md`.** A runbook for losing every device at once or the relay: a trusted recovery tool from the sheet's release
  key, `check-sheet`, `verify`, `restore`, `top-up`, a new relay, the board made again from the restored folder with a new sheet,
  `fence`, new devices and backups, what is lost. Part J copies the release's recovery tool to the backups' offline stick;
  after the review, the stick (exFAT, step 30) is kept unplugged away from the computers and plugged into the PC once a month.
  After the second review, total-loss.md gives the stick back to the PC (step 27), step 9 stops on `seal/backup_recipient` for a
  newer file, part J checks the stick's drive letter, and `lost-device.md` section D no longer says deleting the old Worker ends
  the risk. Details in `hardening.md`, H21-A.
- **2026-12-01, by stage `hardening` (builder, H21-B): `docs/sync/runbooks/cutover.md`.** Steps 21 and 23 and part K name the
  desktop's **Unfinished board** row and its **Finish creating** and **Abandon** buttons for a create that failed after the
  sheet was printed (gap-create-halfway's code part); the way back stays the last resort. Details: `hardening.md`, H21-B.
- **2026-12-01, by stage `hardening` (builder, H21-B review round): `docs/sync/runbooks/cutover.md`.** Part K and step 23's
  **Stop** quit TaskDeck on the PC before step 37 with LEGACY (Windows cannot replace a running `TaskDeck.exe`); step 23 item 1
  names `relay/unauthorized` and the emptied secret field; step 21 compares fields still filled after an **Abandon**. Details:
  `hardening.md`, H21-B. Second review round, also `docs/sync/runbooks/lost-device.md`: part K says which devices have
  started TaskDeck at step 23 (the Mac has not, the phone's is open but not paired); section D item 3 says what to do
  when Reset trust fails after its sheet (the **Unfinished reset** row, **Finish the new board** or **Abandon**, and
  **Abandon** only on a desktop whose key is gone).
- **2026-12-01, by stage `hardening` (builder, H25): `docs/sync/runbooks/*.md`.** After #99 the runbooks' cross-references and
  quoted words were checked against the code: `README.md` holds the one version stamp (#99, `b21778e`) and `cutover.md` steps 1
  and 6 check the release candidate contains it; `total-loss.md` step 19 gives the Finish creating / Abandon way on a halfway
  create; `lost-device.md` section C splits the replacement desktop's backups by machine; wrong or stale pointers fixed in
  `cutover.md` (steps 3, 25, 32), `deploy-relay.md` and `total-loss.md`. Details: `hardening.md`, H25.
- **2026-12-03, by stage `hardening` (the lead, H27, the owner's answer to Q15): `cutover.md` steps 6
  and 34, `total-loss.md` steps 3 and 25.** Disk encryption is recommended, never a stop; the
  pre-sync copy is deleted after its 30 days.
- **2026-12-03, by stage `hardening` (the lead, H28): the version 2.0.0.** `Cargo.toml` and
  `Cargo.lock` (task_deck), the Android `versionName`, and the runbooks' first tag `v2.0.0` (v1.0.0
  was January's release, tag `1.0.0-release`); `release.yml`'s notes name a real heading (Q16).

# M3 (B3): the runbooks and the README

The owner's items 4 and 5. Worktree `/home/user/taskdeck-m3`, branch `release-m3`, made by the lead
on M1's and M2's commits. Rules: `briefs/README.md`. Documentation only, except that you run every
step that can run in this container, literally (below).

Read first: `docs/sync/status/release.md` (all of it: the owner's decisions, R2, R3, R10, and what
M1 and M2 built, in "Workflows"); `scripts/release/mac-sign.sh`, `scripts/release/apk-sign.sh`,
`scripts/mac-bundle.sh` and `.github/workflows/release.yml` (their headers and usage lines: the
runbooks call them exactly as they are); `relay/deploy.sh` and `relay/README.md`; the
`docs/sync/status/device.md` section "The report of 2026-11-29" (what works); `android.md` and
`desktop.md`, their first sections. For the screens, find the words the owner will see, by
`grep` rather than reading whole files: the desktop's Settings → SYNC in `src/ui.rs` and
`src/deck_sync.rs` (Create, Join, Pair a device, the devices with Revoke, the recovery sheet's
Print, the sync line); the desktop's calendar subscriptions and weather place in `src/ui.rs`; the
phone's native screens (`android/app/src/main/`, the Pair, Devices and Health activities and their
strings) and the page's settings (`android/page/`, the own picture). `docs/sync/spec/device.md`
§13.1 says which calendar addresses a fetch accepts (https, a public address), §10.9 when the phone
syncs in the background.

## The runbooks, `docs/sync/runbooks/`

Short and literal, for the owner: numbered steps, one action each, every command in its own fenced
block for the platform it runs on (PowerShell on Windows, Terminal on the Mac), what the owner
should see after it, and where to stop and write a line in the report. No secret, relay address,
Worker name, account name or anything from a real board in a runbook or in the report form; the
runbooks say where the owner writes such things down (on paper) and that they never go into the
report. Every file names the commit range it was written for ("written for the builds of
`day-planner` from <M2's merge>").

1. `README.md`: which runbook when; the order for the rehearsal; the words used ("the Mac", "the
   PC", "the phone", "the test relay"); "Stop" means stop and write it in the report.
2. `rehearsal.md`: the rehearsal of plan §1.4, in the owner's order: before starting (what is
   needed; check that no `TASKDECK_HOME` is set for the account on either computer; leave the
   legacy app and its folders alone, and do not run it during the rehearsal); deploy a test relay
   (`deploy-relay.md`); install the three apps, each desktop with its own data folder, checked with
   `--data-folder` before the first start (the install runbooks); create a made-up board (on the
   Mac, starting from the empty rehearsal folder, a few made-up tasks, a note, an event), then
   Create board on the test relay with the create secret, and close the create secret at once;
   print a test recovery sheet; pair the PC and the phone; try an edit each way (each pair of
   devices), offline edits (the phone in airplane mode, the PC with its network off, then back),
   revoke the PC and re-pair it, a public calendar feed (a public https `.ics` address, added on a
   desktop, seen on all three), the weather, the phone's own picture (set on the phone; the
   desktops never receive it), background sync with the phone locked (an edit on the Mac while the
   phone is locked for 40 minutes; then the phone in airplane mode before opening the app, so what
   it shows was fetched in the background; the Health screen's readouts); write what went wrong
   in the report; then delete the test relay (`deploy-relay.md`) and the test data on every device:
   the apps, their data folders, the keys (Windows: the rehearsal's files under
   `%LOCALAPPDATA%\TaskDeck\keys\`; the Mac: every Keychain item `TaskDeck storage key`), the phone's
   app (uninstalling removes its data and its Keystore keys), the printed sheet shredded. Kept: the
   Mac's signing identity and the release key with its backup (later builds need both).
3. `rehearsal-report.md`: the form the owner fills in and hands back: per step done, fine, or what
   happened (what was on the screen, word for word where possible); the devices (model, OS
   version, the phone's Android version and WebView version from the Health screen); the commit
   and the SHA-256s of the builds used; time taken. A warning at the top: nothing secret in it.
4. `install-windows.md`, `install-macos.md`, `install-android.md`: install and update, each with
   the check of the file's SHA-256 against the run's summary page, the data folder checked before
   the first start (Windows: the zip unzipped into a new, empty folder of its own, never the legacy
   app's folder; the Mac: `mac-sign.sh identity` once, `mac-sign.sh sign` each build; Android:
   `apk-sign.sh tools` and `keygen` once, `sign` each build, installed by `adb install -r` or by
   opening the file on the phone, Samsung's Auto Blocker off for the install and on again after),
   SmartScreen's and Gatekeeper's warnings, what an update keeps (the data folder, the keys; on the
   Mac what macOS asks after an update, from M2's measurement in "Workflows"), and what never to do
   (uninstall the phone app with data that is not on another device; give the phone app's update a
   key other than the release key).
5. `deploy-relay.md`: deploying a relay of the owner's own (the test relay now; the real one later
   is the cutover's, which says what differs): a free Cloudflare account with an address used for
   nothing else and a passkey (SYNC.md §6.1); Node 22 from nodejs.org; the pinned wrangler (`npm
   ci` in `scripts/wrangler/`, with `WRANGLER` pointing at it); `wrangler login`; a random Worker
   name; `bash relay/deploy.sh --name … --origin https://…workers.dev`; the create secret shown once,
   written on paper, and `--close` as soon as the board exists; deleting a relay (`wrangler delete`)
   and `wrangler logout` at the end.
6. `lost-device.md`: a lost or stolen device: revoke it from another device (the desktop's Devices
   list; the phone's from Android 11), what the revocation does (keys rotated; the relay refuses the
   lost device), pairing a replacement, Reset trust when the device may be in someone's hands and
   unlocked (`desktop.md`: it is in Settings → SYNC), what is lost (its unsent edits). Short.

Not now (the owner): the cutover runbook, the measurement script, the other runbooks.

## The README, SERVER.md and MOBILE.md

- `README.md`: a section "Getting started with sync" near the top: the three apps and the relay in
  three sentences; where the builds come from now (the release workflow's artifacts, the rehearsal
  builds, R3); the runbooks to follow; the data folders (the rehearsal builds' own folder; R2's
  `--data-folder`). The section "On your phone", which describes the removed phone server, becomes
  a short pointer to the Android app; nothing else in the README is rewritten (the documentation
  rewrite is not now).
- `SERVER.md` and `MOBILE.md`: a banner at the top: history, describing the phone server and the
  phone page that stage `desktop` removed (TT-SAL/taskdeck#60); the new system is in the README and
  SYNC.md. Their text is otherwise unchanged.

## The literal run

Follow every step of every runbook that can run in this Linux container, exactly as written, and
record each in your report: the step, the command, what it printed (a line), and whether that is
what the runbook says the owner sees. Steps that need Windows, macOS, a phone, a Cloudflare account
or a printer are listed as not runnable here. A step that does not work as written is fixed in the
runbook and run again. Never run `deploy.sh` without `--dry-run`, not even to see it refuse (its
deploy, `--open` and `--close` steps are "not runnable here"); never `wrangler login`. For a step
that asks for a password at the terminal, give it on standard input and say so. Where the runbooks
say what macOS asks after an update, write it as M2's measurement in `release.md` gives it; when
that row has no measurement yet, write the sentence once, end it with `<!-- lead: the Keychain
measurement -->`, and the lead puts the measured answer in.

## Done means

The eight runbook files, the README section and the two banners committed (`release:`); the record
of the literal run in your report; `bash scripts/tests/run.sh` still passes.

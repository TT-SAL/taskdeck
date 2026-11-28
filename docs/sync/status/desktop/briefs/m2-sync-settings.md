# B2: Settings → SYNC, part one

Milestone M2, plan §6.9 task 2. Common rules: `README.md` beside this file. Task id `b2` (a
continuation agent, if one runs, is `b2b`).

## Goal

Plan §6.9 item 2: "Settings, SYNC, part one: create board; pair with the typed code and the six
digits, with capture excluded while the sheet is open; the device list; revoke and replace; sync
status and last seen; the fingerprint; banners for every membership change; the notices list; the
notes merge view; the clock-confirm prompt; what blocks a rules upgrade. Windows Hello or Touch ID
before membership changes." Wired to what the facade offers.

The check is the owner's: **one headless test per major flow — create, pair, edit, revoke — through
the code paths the screens call, against `relay/standby.js`** (in `tests/desktop/headless_flows.rs`,
beside M1's local edit flow).

## Before you start

The facade calls are `device`'s: its session merged "device: operations" (TT-SAL/taskdeck#51), so
`revoke` (with `replace`), `wait_op`, `ops`, the user actions of §17.7 (`ack_banner`,
`dismiss_notice`, `dismiss_alarm`, `confirm_clock`, `confirm_rejoin`, the `ack_*` calls,
`use_this_copy`), `forget_identity`, `re_pair`, `resume_create`, `abandon_create` and the platform
events of §17.9 are built; read `docs/sync/status/device.md`, "For `desktop` and `android`: what
the facade offers now", and its "Shortcuts". Call only what `grep -n 'unimplemented!()'
crates/taskdeck-device/src/lib.rs` shows built; you do not change `device`'s paths (a call you
need that is missing: notes.md, and say so in `not_done`). What B2a learned building the same
calls (notes.md b2a-1 to b2a-3): the device that revokes gets no banner of its own revocation (show
it from `status().engine.devices[i].status`); the revoked device ends with the stop `Revoked` in
`status().engine.stops`; `status().engine.banners` lists only banners not yet acknowledged;
`revoke` can be refused at its start with any of `engine/revoke_target`, `engine/op_busy`,
`engine/not_eligible`, `engine/halted`, `engine/clock_unconfirmed` (no ticket then).

B1's hand-off (M1, `src/deck.rs`):
- The headless tests open a `Deck` with `deck::options(&dir)`; under `test-trust` it uses a
  `FileKeyStore` at `<data_dir>.testkeys`. The standby is reached over plain `http` on `127.0.0.1`,
  which `test-trust` allows with `TrustRoots::Platform` (`device`'s decision L4): no test certificate
  is needed. Give each test device its own data folder.
- `Deck::device()` exposes the facade. `TaskApp::follow_device` runs on the facade's waker and calls
  `deck.take_changes()`, which looks at `view().version()` only: watch `changes()` (`status`,
  `pairing`, `notices`, `banners`, `ops`) and `mode()` too, so a pairing's progress, a mode change
  after create or join, a banner or a notice reaches the screen.
- `TaskApp` still has a `sync` field that is always `None`, the old server settings rows and
  `sync_indicator`: the SYNC section replaces the server rows in Settings (the desktop is no longer a
  `taskdeck-server` client, decision D4); `sync.rs` itself stays for task 5.
- `NoKeyStore` (Linux release builds) answers `Unavailable`: find what `begin_create` and `join`
  answer with it, and show "This build cannot keep keys on this system" instead of their buttons
  there (`device.md` §12.2 means `device/no_keystore`; record what the facade does in notes.md).

### The windowless flows (in M1's module, or one beside it)

Every SYNC action is a function of the windowless module the screens call and the headless tests
call: creating, joining, pairing, revoking, acknowledging, the notes merge. Calls marked **long** in
`device.md` §17 (`begin_create`, `CreateFlow::finish`, `pair_start`, `wait_op`) run on a worker
thread with their result sent back to the UI (wake the event loop with the proxy, as the other
threads do); **short** and **read** calls may run on the UI thread. A flow's secrets (the create
secret, the pairing code typed on N, the sheet text) live in `zeroize::Zeroizing` from the text field
on and are dropped when the call returns (README "Secrets").

### The screens (in `ui.rs`, a SYNC section of Settings like the others)

What the section shows depends on `mode()` and `status()`:

- **Local-only:** "Create a board" — relay host, the relay's create secret (64 hex characters,
  pasted), this device's name — then `begin_create` with `CreateSource::Empty` (the board starts
  empty: "Create board from this folder" is task 4, blocked on fit f1-5; say so beside the button),
  the sheet shown full screen with capture excluded (below; printing is task 3), the retype field,
  `confirm_sheet`, `finish`; the app then runs synced. "Join a board" — the address, the code
  (typed; no suggestions; the host part may be pasted), this device's name — `join`, then the six
  digits shown on the other device typed in (`join_sas`), then "Accepted, confirm on the other
  device", then done; when the join set the local files aside, say where (`OpenWarning::SetAside` or
  what the facade gives; f4-14 says it may not report it yet: record what you find).
- **Synced:** the sync line (session state, last synced, unreachable since, queued and doomed
  counts, head) and the board's fingerprint (`status().engine.fingerprint`); the device list
  (`status().engine.devices`: name, key fingerprint, this device, current or revoked, last seen from
  `last_beat_ms` and `last_entry_ms`, never an alarm, V2-10); "Pair a device" (device
  authentication, then `pair_start`, the code sheet with capture excluded, the digits of
  `ShowSas`, "The new device accepted the digits" → `pair_confirm`, Cancel → `pair_cancel`);
  "Revoke" and "Replace" per other device (device authentication first; `revoke(dev, false)` or
  `revoke(dev, true)`; with replace, say that the machine is to be paired again as a new device);
  the banners of `status().engine.banners` for every membership change (device added, revoked,
  reinstated, keys rotated, …) with "OK" → `ack_banner`, and for a device added, the text of SYNC.md
  §5.3 step 6 ("New device '<name>', key <fp>, added by '<name>'. Not you? Revoke"); the notices
  list (`view().notices()`), each record's line as `bridge.md` A-04 gives it with "This device's" for
  "This phone's" (DEV-FACADE-010), "Dismiss" → `dismiss_notice`; the notes merge view while
  `notes_merge()` is `Some` (mine and theirs side by side, the merged text editable, "Save" →
  `resolve_notes`, "Discard mine" → `discard_notes_draft`); the clock prompt while
  `status().engine.clock` warns or blocks ("Confirm the clock" → `confirm_clock`); what blocks a
  rules upgrade (`status().engine.rules.versions[i].blockers`, by device name); the Rejoin line and
  "Rebuild" of DEV-FACADE-011.
- **KeyLost, revoked, or stopped for good:** the old identity (`OpenReport.identity`,
  `identities()`), "Pair this machine again" (`re_pair`, which also resubmits its unsent edits,
  §18.4) and, after device authentication, "Forget the old identity" (`forget_identity`).

Marks of edits that will be refused (`view().pending_marks()`) are the phone's (A-07); on the desktop
they are not required in this task.

### Device authentication and capture exclusion

- **Device authentication before every call §17 marks "auth"** (DEV-FACADE-003): `pair_start`,
  `revoke`, `begin_create`, … Windows Hello through the `windows` crate (already in `Cargo.lock`; the
  root package may depend on it with the features it needs, `Security_Credentials_UI` and
  what that pulls), Touch ID with its password fallback through `LAContext` (`objc2` and `block2`
  are in `Cargo.lock`; a crate that is not, such as `objc2-local-authentication`, is a blocker to
  report, not to add). Put it behind a small trait in the windowless module so the headless tests
  use one that always approves; on Linux there is none (release builds have no key store, so no
  membership change happens there; under `test-trust` approve with a confirmation dialog).
- **Capture exclusion on the main window while the pairing code or a seed shows** (DEV-PAIR-001;
  plan §2: no second window, the render loop untouched): Windows `SetWindowDisplayAffinity(hwnd,
  WDA_EXCLUDEFROMCAPTURE)`, reset to `WDA_NONE` when the sheet closes; macOS the `NSWindow`'s
  `sharingType` set to `NSWindowSharingNone` and back (`objc2-app-kit` is in `Cargo.lock`); the
  handle from winit's `window_handle()`. Linux has no such call: record it in notes.md.
- These are compiled only on their systems: CI's `desktop` job on Windows and macOS is their
  compile check. Keep them small and `cfg`'d; `unsafe` only where the platform call needs it, each
  block with a `// SAFETY:` comment.

### The panic hook

`src/panic_abort.rs` aborts on any panic in release builds, which defeats the device's guards: the
sync thread catches a panic of a local `apply` (`engine/trial_panic`) and the engine guards against a
poison entry from another device (SYNC.md §4.5). Narrow the hook so that a panic on the device's sync
thread (named `taskdeck-sync`) unwinds to those guards, and every other thread still aborts;
`bash scripts/check-release-panic.sh` must still pass (read what it checks).

## Tests

`tests/desktop/headless_flows.rs`, through the windowless module only (the code paths the screens
call), with the standby from the device's harness (`#[path]` to `tests/e2e/harness/standby.rs` and
`node.rs`; do not change them), a `MemoryKeyStore` or `FileKeyStore` per device, the approving
verifier, and two data folders in one process (two `Device`s are allowed, one per folder):

1. **create:** A creates a board on the standby from an empty local folder: the sheet read through
   the flow and typed back, `finish`, synced; shut down and reopened, still synced on that board.
2. **pair:** B joins A's board with the code and the digits; both end `Done`; B's mirror holds A's
   items; each device's list shows both devices.
3. **edit:** an edit through the mirror's `apply` on each device reaches the other (wait on the
   change counters with a timeout), and A's notes draft, flushed, reaches B.
4. **revoke:** A revokes B through the screen's path (device authentication by the approving
   verifier, then `revoke`, then `wait_op` off the UI thread): `wait_op` is `Ok`, A's list shows B revoked, B
   reports itself revoked, and an edit on A after it still reaches the relay.

The CI step of M1 runs `headless_flows` on the `desktop` job's three systems; the synced flows need
Node 22 for the standby. Run the step on Linux only from now on (as `device`'s decision L3 did for
its e2e suite) unless the Windows and macOS runners have Node 22 without a new action, and say which
in `ci_changes`.

## Not this task

Task 3 (alarm evidence and adopt, the halted view and Skip, restore, purge, move, reset trust, the
printed sheet, the recovery-key change, backups, the shared picture), task 4 (import, "Create board
from this folder", "Export legacy"), task 5 (removing old code). A screen for a call the facade does
not offer yet is not built.

## Read

- `docs/sync/status/desktop.md`, B1's report in it, M1's module and its tests.
- `device.md` §17.7, §17.8, §17.10, §18.1, §18.3, §18.4 ("Set-aside"), §21 (codes the screens
  show), §25 (`DeviceStatus`, `PairState`, `CreateRequest`, `SheetData`); `engine.md` §28.5 (revoke),
  §30.1 (`Status`) as needed; `crates/taskdeck-sync/src/ui.rs` (the status types).
- `bridge.md` A-04 (the notice lines); SYNC.md §5.3 to §5.5.
- The device's e2e tests `tests/e2e/first_sync.rs` (how create and pairing run against the standby)
  and `tests/e2e/harness/`.

## Output

`{done, summary, commits, tests_added, ci_changes, findings, not_done, next}` as M1's brief says;
`next` what task 3 and task 4 must know.

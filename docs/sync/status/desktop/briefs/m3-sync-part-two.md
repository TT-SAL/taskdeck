# B3: Settings → SYNC, part two (task 3)

Milestone M3, plan §6.9 task 3, wired to what the facade offers. Common rules: `README.md`
beside this file. Task id `b3` (a continuation agent, if one runs, is `b3b`).

## Goal

Plan §6.9 item 3: "Settings, SYNC, part two: alarm evidence and adopting a state by fingerprint; the
halted view and Skip; restore to a point; purge history, and the retention wording in the Forget
dialog; move board; reset trust; the recovery sheet, printed through the OS dialog and never through
a file; the recovery-key change, with the current sheet; backup destinations and status; uploading
the shared picture."

Gate row this milestone serves (`scripts/gates/desktop.gate`): `headless-flows`. Task 4 (the
import, "Create board from this folder", "Export legacy") is the next milestone's.

## Before you start

`device`'s session has merged, besides the operations (TT-SAL/taskdeck#51): "Create board from this
folder" with every `CreateSource` (`Empty`, `ThisFolder`, `Folder(path)`, `CurrentBoard`), the
genesis snapshot of an imported board, the plain files set aside in `pre-sync-<stamp>/`,
`reset_trust`, `resume_create`, and **the platform key stores** with
`taskdeck_device::platform_key_store()` (`Some` on Windows and macOS, `None` elsewhere)
(TT-SAL/taskdeck#52, #53). Still `unimplemented!()` (at this brief's writing; check again with
`grep -n 'unimplemented!()' crates/taskdeck-device/src/lib.rs`): the recovery-key change
(`begin_recovery_change` and its flow), every backup call, the shared and own picture and
`set_look_dials`, and `export_legacy`.

**First, the key stores** (B2's hand-off, notes.md b2-1): `deck::key_store` takes
`taskdeck_device::platform_key_store()` in release builds, `NoKeyStore` only where it is `None`,
and `deck::keys_kept()` is true where a store exists, so a release build on Windows and macOS offers
Create and Join. B2's other hand-off notes are in its workflow row of `docs/sync/status/desktop.md`
and in M2's code: new long or "auth" calls go into `deck_sync::SyncFlows` with a `Done` variant,
short calls are plain functions, `take_sync_results` runs once a frame, and a new screen that shows a
seed or a code adds its condition to `TaskApp::wants_capture_excluded`; the synced headless tests use a manual test clock per device and `settle()`.

## Part two (task 3), as far as the facade offers it

1. **Alarm evidence and adopt** (`device.md` §17.7): `status().engine.alarms` with each stop's
   `action`, shown in the SYNC section with its evidence; "Adopt this state" for a device whose
   fingerprint the user types (`adopt(dev, typed_fp)`, device authentication first, then
   `wait_op` off the UI thread); `dismiss_alarm` (ignored for a stopping alarm).
2. **The halted view and Skip:** while `status().engine.halt` is set, the board is shown frozen with
   the line of its halt (frozen since, the entry's author) and its Skip offer: "Skip this entry"
   (`skip(seq)`, authentication first) and "Use this copy" (`use_this_copy`).
3. **Restore to a point:** `restore_targets()` as a list of dates (local time at the edge), one
   chosen, authentication, `restore_to(seq)`, `wait_op`; `ack_restored_copy` where the status asks.
4. **Purge history:** `purge_preview()` (the seq and the date it reaches), the dialog with the
   retention wording of SYNC.md §4.7 ("deleted text lingers in the relay log (365 days, plus 30 days
   of point-in-time recovery), snapshots, device logs and bases (400 days) and backups"),
   authentication, `purge()`, `wait_op`. The archive's Forget dialog gains the same wording and a way
   to Purge history.
5. **Move board:** `move_board(host, create_secret)` (authentication; the secret zeroizing), the
   move code from `move_status()` to type on the other devices, `enter_move_code(text)` on them;
   `follow_address(address, code)` for a device that was away.
6. **Reset trust** (§18.6): `reset_trust(request)` like Create with the current board, the sheet,
   retype, finish (authentication first).
7. **The recovery sheet through the operating system's print dialog, from memory, never through a
   file** (SYNC.md §5.5, V3-15, DEV-SHEET-001), at Create and at Reset trust, beside the full-screen
   view of M2: Windows through the common print dialog and GDI text, macOS through
   `NSPrintOperation` (crates already in `Cargo.lock` only); none on Linux (record it). The sheet's
   text never reaches a file, the clipboard or a log.
8. **Not offered by the facade yet** (show "not available yet", build nothing): the recovery-key
   change and backups (`device` task 11), uploading the shared picture (task 7), whatever else
   `grep -n 'unimplemented!()' crates/taskdeck-device/src/lib.rs` still shows.

## Tests

In `tests/desktop/headless_flows.rs`, through the windowless module (the code paths the screens
call), against the standby: **restore to a point** (two devices, an edit, a restore to the point
before it through `SyncFlows`, both converge); **the key store** (a unit test that a release
build's `deck::key_store` is `platform_key_store()`'s where it is `Some`, and `keys_kept()` agrees).
Purge, move and reset trust are wired to their screens; `device`'s workflow W5 is running them end
to end against the standby as this brief is written (its status file says which passed): test one
here only if `device` has merged it as passing, and say which in `not_done`.

## Not this task

Task 4 (the import, "Create board from this folder", "Export legacy"; the next milestone) and
task 5 (removing old code). Anything in `device`'s paths.

## Read

`docs/sync/status/desktop.md` (D1 to D7 and the M2 integration notes), `src/deck.rs` and the SYNC
section of `src/ui.rs` (M2), `docs/sync/status/device.md` "For `desktop` and `android`";
`device.md` §17.7, §17.8, §17.10, §18.1, §18.6, §21 as needed; SYNC.md §4.7, §5.5; `engine.md`
§28 for what each operation does.

## Economy

The stage has a token budget. Read each file once and in parts; while you work, run the tests you
are changing (`--test headless_flows <name>`, one `--lib` test by name) rather than the whole suite,
and run the full "Green" list of the README once at the end. Two compiles never run at once.

## Output

`{done, summary, commits, tests_added, ci_changes, findings, not_done, next}`; `next` what task 4
(the next milestone) and task 5 must know.

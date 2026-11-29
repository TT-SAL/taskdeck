# Stage `desktop`: findings

Spec findings and places where the parts did not fit, written as they are met (the owner's decision
5 of 2026-11-28, `docs/sync/status/desktop.md`). Spec text changes only for a format, protocol,
crypto rule or cross-crate API; everything else stays here.

Entry shape:

```
## <task id>-<n>. <one-line title>
- Kind: misfit | spec-wrong | spec-unclear | spec-silent | decision | device-gap | core-fault | seal-fault | relay-fault
- Where: <spec file §section / clause id; facade call; file:line>
- Says / does: <what the spec or facade says; what the code does>
- Done here: <the workaround or decision taken, and where in the code>
- Proposed fix: <spec change (briefly) | device change | none>
```

## lead-1. The facade's overlay is the one read at `open`
- Kind: device-gap
- Where: `device.md` §9.2 step 3, §17.5 `overlay()`; `Device` has no call that takes a fetched overlay
- Says / does: in local-only mode the facade reads `subscribed_cache.json` once, at `open`, and
  compiles `reflow` against it; until `device`'s ICS fetcher exists, today's calendars thread
  fetches and the desktop keeps the fresh overlay itself (the owner's decision 3)
- Done here: the desktop's mirror carries the fetched overlay for display and `subscribed_cache.json`
  is written as today; an event fetched after the start is not a `reflow` anchor until the next start
- Proposed fix: none; it ends when the fetcher lands (plan §6.7 task 6)

## b1-1. Linux release builds: a key store whose `kind` is 0
- Kind: decision
- Where: `device.md` §12.2 (Linux release: "none", no `kind`); `KeyStore::kind` returns a `u8`
- Says / does: `OpenOptions.key_store` is not optional, so Linux needs some store
- Done here: `deck::NoKeyStore`, `kind` 0, every call `Unavailable` (`src/deck.rs`); local-only never calls it
- Proposed fix: none for M1; `begin_create`/`join` must answer `device/no_keystore` for it (check in M2)

## b1-2. The home place is kept in hundredths of a degree
- Kind: misfit
- Where: `core.md` `Home { lat, lon }` (i32 hundredths); `device.md` §9.3 step 6
- Says / does: today's `coordinates` are `f32`; after the move the forecast is asked for the board's
  home, rounded to 0.01° (about 1 km), and `SetHome` rewrites `coordinates` with two decimals
- Done here: the forecast follows `deck.home()` at start; the map picker's own value goes to the
  weather service until the next start (`ui.rs` `set_weather_coordinates`)
- Proposed fix: none

## b1-3. Two writers of `subscribed_cache.json` in one process
- Kind: misfit
- Where: `device.md` §9.3 step 7 (`overlay_forget`); decision D5 (the desktop keeps the fetched overlay)
- Says / does: the facade rewrites the cache from its open-time overlay on `RemoveSubscription`; the
  desktop rewrites it from the fetched one on every changed fetch. Both run from the UI thread
  (`submit` is synchronous), so they do not race, but the facade's write can briefly hold an older
  overlay until the next fetch is written
- Done here: after `RemoveSubscription` the mirror forgets that calendar's events as today
- Proposed fix: none; it ends when the ICS fetcher lands (plan §6.7 task 6)

## b1-4. A quarantine warning has no stamped file name
- Kind: spec-silent
- Where: `OpenWarning::Quarantined { kind, file }`, `device.md` §9.2 step 2
- Says / does: `file` is the plain name (`read_at_startup.json`); today's message named the
  `.corrupt-<YYYYMMDD-HHMMSS>` file it was moved to
- Done here: the startup message says "moved aside (to <file>.corrupt-<date>)"
- Proposed fix: none (could carry the new name)

## b1-5. Apply refusals carry no status
- Kind: misfit
- Where: `DeviceError` from `apply` refusals (`status: None`, `message: None`, local.rs `submit`)
- Says / does: today's `BoardError` always has a status and a message
- Done here: `deck::board_error`: `core/gone` 410, other `core/*` 409, `device/write_failed` 500,
  `device/legacy_unreadable` 503, with fixed texts
- Proposed fix: none

## b2a-1. devicectl's `ack_banner` and `dismiss_alarm` cannot take an argument named `id`
- Kind: spec-wrong
- Where: `device.md` §19.2, the row `ack_banner`, `dismiss_alarm` (argument `id`); DEV-CTL-004
- Says / does: the argument `id` is also the request's own member, which the strict parser refuses
  to read twice, so the row as written cannot be sent
- Done here: nothing (B2a's devicectl took `banner_id` and `alarm_id`; its commit was dropped, D6)
- Proposed fix: for `device`: name the arguments `banner_id` and `alarm_id` (a protocol, so the spec)

## b2a-2. `revoke`'s refusals at the start are more than §17.8 lists
- Kind: spec-unclear
- Where: `device.md` §17.8 (`engine/revoke_target`, `engine/op_busy`); `engine.md` §28
- Says / does: the engine can also refuse an operation at its start with `engine/not_eligible`,
  `engine/halted` or `engine/clock_unconfirmed`; the screens show any refusal by its code
- Proposed fix: for `device`: list them in the row

## b2a-3. The revoking device gets no banner of its own revocation
- Kind: decision
- Where: `engine.md` §14.2, ENG-BANNER-001 (a banner on every device except the entry's author)
- Says / does: the desktop that revokes shows the result from `status().engine.devices[i].status`,
  not from a banner; the revoked device ends with the stop `Revoked` (B2a's test: the relay's
  `403 relay/revoked` reached it before the revoking entry)
- Proposed fix: none

## b2-1. No key store yet on any release build; `begin_create` does not answer `device/no_keystore`
- Kind: device-gap
- Where: `device.md` §12.2, §17.10 (`begin_create` lists `no_keystore`); `DpapiKeyStore`, `KeychainKeyStore` (`unimplemented!()`); `store/folder.rs` `create_identity`
- Says / does: with `NoKeyStore` (kind 0, every call `Unavailable`) `begin_create` succeeds (it draws the keys and asks the relay for a door) and only `finish` fails, with `device/keystore_unavailable`; no call answers `device/no_keystore`. The Windows and macOS stores still panic in every method, and a release build aborts on a panic
- Done here: release builds use `NoKeyStore` on all three systems until the platform stores exist (`deck::key_store`); `deck::keys_kept()` is false there and the SYNC section shows "This build cannot keep keys on this system" instead of Create and Join. Only `test-trust` builds (the `FileKeyStore`) can create or join
- Proposed fix: device: `begin_create` and `join` refuse a store of kind 0 with `device/no_keystore` before any request (§12.2); the platform stores (its task 5)

## b2-2. The standby launcher of the device harness cannot be reused from the root package
- Kind: misfit
- Where: `tests/e2e/harness/standby.rs` (`CARGO_MANIFEST_DIR/../../relay/standby.js`)
- Says / does: the path is relative to `crates/taskdeck-device`; from the root package it points outside the repository
- Done here: `tests/desktop/standby.rs`, the same launcher with the root's path; Node is found by the harness's `node.rs` through `#[path]`. The synced flows use a manual `TestClock` per device, as the e2e suite does, so the 2 s pairing polls and 30 s `hello` polls run at once
- Proposed fix: none (the harness could take the path from its caller)

## b2-3. A join does not report the folder it set the plain files aside in
- Kind: device-gap
- Where: `device.md` §18.4, DEV-PAIR-004; `create.rs` (join persist) drops `local::set_aside`'s folder name; `OpenWarning::SetAside` only at `open` (f4-14)
- Done here: after a join ends `Done`, the SYNC section names the newest `local-*` folder of the data folder (`deck_sync::set_aside_folder`)
- Proposed fix: device: carry the name in `PairState::Done` or in `status()`

## b2-4. Linux has no capture exclusion and no device authentication
- Kind: decision
- Where: DEV-PAIR-001, DEV-FACADE-003
- Says / does: no X11 or Wayland call keeps a window out of screenshots, and there is no system prompt like Windows Hello or Touch ID
- Done here: Linux release builds keep no keys, so no code or seed is ever shown and no membership change happens there (`NoVerifier`); Linux `test-trust` builds approve with the screen's own "Are you sure?" (`deck_sync::screen_confirms`) and show the sheets without exclusion
- Proposed fix: none

## b2-5. Secrets in egui's text fields
- Kind: misfit
- Where: README "Secrets"; egui `TextEdit`
- Says / does: the fields edit a `Zeroizing<String>` in place, but egui keeps its own undo copies of a field's text in its memory, which are not zeroized; egui's labels lay the code and the seed out in galleys it caches for a frame
- Done here: the create secret is a password field; every secret field is cleared (`mem::replace` with an empty `Zeroizing`) when its call is made
- Proposed fix: none for the prototype; a field without undo (a custom `TextBuffer`) when hardening

## b2-6. The board fingerprint moves with every entry
- Kind: spec-unclear
- Where: `status().engine.fingerprint` (`engine.md` §30.1)
- Says / does: it is the fingerprint of the confirmed state (it changed between two reads of the same board after one more entry), not of the board's identity; the brief's "the board's fingerprint" reads as the latter
- Done here: the SYNC section shows it as "Fingerprint" beside the relay address (which names the board); the create test checks the relay address and the active identity's board id across a restart
- Proposed fix: none, or a board-identity fingerprint in `status()`

## b3-1. Release builds keep keys on Windows and macOS (b2-1 closed for them)
- Kind: decision
- Where: `device.md` §12.2; `taskdeck_device::platform_key_store()`; `src/deck.rs` `key_store`, `keys_kept`
- Says / does: release builds hand the facade `platform_key_store()` (DPAPI, the login Keychain) and `NoKeyStore` only where it is `None` (Linux); `keys_kept()` is true where a store exists, so Create and Join show there
- Done here: `deck::release_key_store`, `deck::release_keys_kept`; unit test `a_release_build_keeps_keys_in_the_platform_store`. The stores have run only in CI's Windows and macOS jobs (device's status)
- Proposed fix: none (`begin_create` answering `device/no_keystore` for kind 0 stays open, b2-1)

## b3-2. Linux has no print dialog for the recovery sheet
- Kind: decision
- Where: SYNC.md §5.5, V3-15, DEV-SHEET-001; `src/sheet_print.rs`
- Says / does: Windows prints through `PrintDlgW` and GDI `TextOutW` on the printer DC (no output file in `DOCINFOW`), macOS through `NSPrintOperation` on an `NSTextView`; Linux has no dialog callable without a new dependency (GTK, CUPS)
- Done here: Linux shows "copy the sheet by hand" under the full-screen sheet; Linux release builds keep no keys, so they never show a sheet
- Proposed fix: none

## b3-3. The system print dialogs can still print to a PDF file
- Kind: misfit
- Where: SYNC.md §5.5 ("never through a file"); "Microsoft Print to PDF", macOS's PDF menu in the print panel
- Says / does: TaskDeck never writes the sheet to a file, but the user may pick a print-to-file destination in the system's own dialog; neither dialog lets an app remove it
- Done here: nothing; the sheet's text is held in `Zeroizing` and the system objects only
- Proposed fix: none for the prototype; a warning line beside "Print…" when hardening

## b3-4. No facade call for "the old relay is gone" during a move
- Kind: device-gap
- Where: `engine.md` §28.3 stage 2, `UserAction::OldRelayGone`, ENG-MOVE-011; `Device` has no call that sends it
- Says / does: a move whose old relay does not answer waits in stage 2 until the user says the relay is gone; the desktop cannot say it
- Done here: the SYNC section shows the move as running; nothing offers "the old relay is gone"
- Proposed fix: device: `old_relay_gone()` in §17.8 (a short call, desktops)

## b3-5. Purge, move, follow and reset trust are wired but not run end to end here
- Kind: decision
- Where: brief `m3-sync-part-two.md` "Tests"; `device`'s status ("Not yet end to end: purge, move, `follow_address`"; `reset_trust` f6-8)
- Says / does: `device` has not merged an end-to-end run of these against the standby as passing
- Done here: each is a `SyncFlows` call (`purge`, `move_board`, `follow_address`, `reset_trust` then `finish_create`) behind its screen; no headless test of them yet
- Proposed fix: none; add one headless test each once `device`'s W5 merges them as passing

## b4-1. `CreateFlow::import_report` was `unimplemented!()`; built with `export_legacy`
- Kind: device-gap
- Where: `device.md` §17.10, §18.1 step 2, §18.2; `CreateFlow::import_report`; `create::begin`
- Says / does: the Create sheet shows the import report before the sheet; the facade computed it in `import_bytes` and dropped it, and the accessor panicked
- Done here: in part A's `device` commit: `Call::GenesisBoard` answers the bytes and the report, `create::Flow` keeps it, `CreateFlow::import_report` returns it (`None` for `Empty` and `CurrentBoard`). The desktop shows `import_check::summary` (counts only) above the sheet
- Proposed fix: none further; `device`'s session should know it changed with `export_legacy` (both in `crates/taskdeck-device/`)

## b4-2. `MIGRATION.json` does not say which folders the import refuses
- Kind: spec-unclear
- Where: brief "each passes or fails as its `MIGRATION.json` says"; `fixtures/README.md` "`MIGRATION.json`"; `core.md` §15.3
- Says / does: `MIGRATION.json` records today's `Board::open` of each folder, which opens all of them (`problems: 0`); the import refuses `legacy-main/dst-edges` and `boards/dst-edges` (`instant_range`), `legacy-main/id-limits` and `boards/id-limits` (`id_range`), `legacy-main/unreadable` and `boards/unreadable` (`field_range`), `legacy-other/empty` (`notes_unreadable`), as `core`'s tests assert (`counts_match_today_s_open_of_the_legacy_folders`, `snapshot_fixtures.rs`)
- Done here: `tests/desktop/import_check.rs` checks that `MIGRATION.json` lists every folder of its set and takes the verdicts from `core`'s test (the table `REFUSED`, with the kinds). So the owner's migration source must not be one of those shapes, or SYNC.md §9 step 4 stops there
- Proposed fix: none for the desktop; whether the owner's real folder imports is known only by running `TaskDeck --import-check` on it

## b4-3. `finish` does not name the `pre-sync-<stamp>/` folder
- Kind: device-gap
- Where: `device.md` §18.2; `CreatedBoard { address }`; `local::set_aside_pre_sync` returns the name and `create::activate` drops it
- Says / does: the desktop is to say where the plain files went; the facade does not tell it (as b2-3 for a join)
- Done here: `deck_sync::after_create_from_folder` takes the newest `pre-sync-*` folder of the data folder
- Proposed fix: device: `CreatedBoard.set_aside: Option<String>`

## b4-4. The phone token is deleted in the data folder only, not in the `pre-sync-*` copy
- Kind: spec-unclear
- Where: SYNC.md §9 step 6 ("deletes their phone token"); `device.md` §18.2 (`userconfig.toml` copied, the files moved "untouched")
- Says / does: the token sits in `userconfig.toml`, which the facade copies into `pre-sync-*` and keeps in the data folder
- Done here: after a create from this folder, `phone_token = ""` is written to the data folder's `userconfig.toml` and the running app mints a new key (the old links stop working); the copy in `pre-sync-*` is left untouched, so an old build opened on it for a rollback (§9 step 8) serves the old link again
- Proposed fix: none unless the owner wants the copy's token cleared too (it would no longer be untouched)

## b4-5. `--import-check` prints nothing visible from a Windows release build
- Kind: decision
- Where: `src/main.rs` (`windows_subsystem = "windows"` in release builds on Windows)
- Says / does: a GUI-subsystem program has no console; the report goes to stdout, which is lost unless redirected (`TaskDeck --import-check <folder> > report.txt`); the exit code still says pass (0) or fail (1)
- Done here: the flag is read before any window or folder is touched; writes to a missing stdout are ignored
- Proposed fix: none for the prototype; attach to the parent console (`AttachConsole`) at hardening

## b4-6. "Create board from this folder" needs the folder to hold a board
- Kind: decision
- Where: `device.md` §18.2 ("the default source of Create when the folder holds a board")
- Says / does: the spec does not define "holds a board"
- Done here: `deck_sync::folder_holds_board`: local-only mode and the published board has any item, archive row or line, notes or subscription; the screen offers "start empty instead"
- Proposed fix: none

## lead-2. The relay suite's slow-body case can fail by a fraction of a millisecond
- Kind: relay-fault (a test's bound, not the relay)
- Where: `relay/test/vectors/cases-a.mjs:154`, `relay-gate: a body that arrives too slowly`
  (RELAY-GATE-006, RELAY-GATE-004, RELAY-TEST-002); `relay/test/lib/harness.mjs:343`
- Says / does: the case expects the standby to cut a slow body at an elapsed time in
  `[10016, 11016]` ms; the deadline is exactly 10,016 ms, which the standby schedules with a
  millisecond timer while the harness measures with `performance.now()` from before the request.
  The push run of TT-SAL/taskdeck#60 (46203617104) measured 10,015.96 ms and failed; the same suite
  passed in that pull request's own run (46203637081), which nothing in `relay/` separates from it
- Done here: nothing (`relay`'s paths); a comment on #60 explains it
- Proposed fix: for `relay` (or the hardening stage): a lower bound a millisecond under the deadline,
  or the elapsed time measured on the relay's own clock

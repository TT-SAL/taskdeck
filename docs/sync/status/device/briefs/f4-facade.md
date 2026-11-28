# F4: the facade for `desktop`: local-only mode and the read queries

Workflow W2: the second part of the milestone, "device: facade" (plan §6.7 task 1). Its merge
unblocks wave 3 (`desktop`, `release`, `android`). Common rules: `README.md` beside this file. Task
id `f4` (a continuation agent, if one runs, is `f4b`).

## Goal

What `desktop`'s first task needs of the facade (plan §6.9 item 1: "Put `TaskApp` on the facade in
local-only mode. With no sync configured, the wall calendar behaves exactly as today. The UI keeps its
own display order and never reorders replicated data. Times convert to local at the edge. The notepad
edits a draft. The palette and the home place become board settings."), built on the runtime of W1b:

1. **Local-only mode** (device.md §9.1 to §9.3): a data folder that holds today's plain files and no
   board opens in `Mode::LocalOnly`; the sync thread holds the board as a `BoardData` loaded through
   `taskdeck_core::legacy::import` (§9.2, with its quarantines, the frozen subscriptions and
   `device/legacy_unreadable`), takes intents through the same `submit`/`submit_json` path (compile
   with `device_no` 1 and the overlay, `apply` under `catch_unwind`), and writes the plain files
   from each change set in today's formats and in today's order (§9.3), so that today's build and
   the older `main` build still open the folder. A folder with neither plain files nor a board opens
   empty in local-only mode, as today's first start does. A synced folder keeps working as W1b built
   it; a local-only folder that creates or joins a board does what §9.4 and §18.4 say as far as an
   **empty** new board (`source: "empty"`) or a join goes: "Create board from this folder" is blocked
   by fit f1-5 (a genesis snapshot of a non-empty board), so it is refused with the code §21 gives
   for it, or a new one recorded in `fit.md`.
2. **The read queries** (§17.5, DEV-FACADE-004): every method of `Published` in the table, each
   wrapping the core function it names (`core.md` §14) with the device's current zone, under the same
   names; `zone()`; the overlay read from today's cache in local-only mode (§9.2 step 3) and the
   sealed store's in synced mode, as far as the store holds one (no fetching: the fetchers are later
   work, so `weather()` is `None` until then); `pending_marks()` and `notices()` from the engine in
   synced mode, empty in local-only mode; `status()` as far as W1b built it.
3. **The notes draft** (§17.6, DEV-FACADE-005, DEV-FACADE-006, DEV-FACADE-008): the calls of its
   table, the 30,000 ms flush, the flush at `shutdown`, `notes_merge` after a `core/notes_stale`
   refusal, `draft.tdk` (§6.4.13) in synced mode and the plain `notepad_text.json` path in local-only
   mode as §9.3 and §17.6 say.
4. **The rest of the facade that `desktop`'s first task calls** (§17.2 to §17.4, §16, §25): `mode()`
   and the open report (with the import report of local-only mode), `set_waker` (§17.3: the waker is
   called after each publish, never under the view's lock), `submit_named` and `release_hold`
   (§17.4, the naming hold), `identities()`, `weather_place()`/`set_weather_place` and
   `set_reminder_leads` (§16, as far as `device.tdk` or local-only mode keeps them), and
   `import_check(folder)` (§17.12, `TaskDeck --import-check`).
5. `taskdeck-devicectl`: the `snapshot` command (§19.2), so a test can read the phone page's JSON
   through the facade.

6. **Follow-ups from W1b's spec change (TT-SAL/taskdeck#46, merged before you start):**
   - `taskdeck-devicectl`'s manual clock starts at the host's clock when `run` starts, or at
     `<ms>` with `--clock manual:<ms>` (an integer within ±(2^53 − 1), else an argument error);
     `set_ms` sets the wall clock only, `advance_ms` moves both (device.md §19.1, `src/ctl.rs`);
     the e2e tests' `clock set_ms` calls may then go.
   - `pairing::intern` passes every code of `relay.md` §19 through; `device/relay_refused` only for
     a code outside it (§21).
   - In `pairing.rs`'s frame read, a refusal or a lost answer ends the pairing with the relay's
     code or `device/relay_unreachable`, as the log read does; `seal/bundle_invalid` only for a
     `200` that does not parse or holds no entry (§18.3 "Refusals and lost answers").

**Not this task:** fetchers (ICS, weather), blobs and the shared picture beyond what exists, backups,
operations, the socket, platform key stores, `export_legacy`, "Create board from this folder".

## Paths

`crates/taskdeck-device/` and `tests/e2e/` (only if a scenario through devicectl helps; the main
tests are the crate's own), `docs/sync/status/device/fit.md`. Engine faults only as the README says.

## Read

- `docs/sync/status/device/w1a-next.md` is history now; read the code W1a and W1b wrote instead:
  `src/lib.rs` (§25 as code), `src/runtime.rs`, `src/create.rs`, `src/store/`, `src/adapt/`.
- `device.md` §9 (local-only mode, in full), §17.2 to §17.6 and §17.9, §16, §6.4.13 (draft), §21,
  §22, §25 (the facade's types: `Published`, `Draft`, `NotesMerge`, `Changes`, `OpenReport`,
  `ImportCheck`).
- `core.md` §14 (read queries, the snapshot JSON, the archive by day, reminders), §15 (legacy import:
  inputs, steps, the report), §13 (the compile step), §20 for names. `docs/sync/status/core.md`
  "What the next stages need to know".
- The made-up boards under `fixtures/` (`fixtures/README.md` says what is where): the legacy
  folders in today's and the older `main` build's formats, and the snapshot JSON today's
  `phone::snapshot` returns for each. Tests read them with `include_str!`/`include_bytes!` or from
  the path, never from the old code in `src/` (plan §6.1 item 5).
- To see what today's app asks of the board (the names to keep), `docs/sync/research/` R1 §1 and §9
  and `src/` may be read, never changed (DOCUMENTATION.md §14 is off-limits).

## Tests

- Local-only round trips over copies of the legacy fixtures: open, submit intents of each kind the
  desktop sends (create, complete, delete, restore, notes, settings), reopen, and the files on disk
  in today's formats (the bytes the old writer produces for the same change; where a fixture's
  recorded state exists, equal to it), the write order of §9.3, the quarantines and the frozen
  subscriptions of §9.2, `device/legacy_unreadable` with nothing written.
- Each `Published` query equal to the core function it wraps on a published board, under two zones
  (DEV-FACADE-004); the snapshot JSON equal to the fixtures' for the same board, as `core`'s own
  snapshot test does.
- The notes draft: the 30 s flush with the test clock, the flush at `shutdown`, `notes_merge` after a
  stale refusal (in synced mode the two-device setup of W1b's tests or an in-process engine, your
  choice), DEV-FACADE-008.
- The whole crate's tests keep passing, and `bash tests/e2e/ci.sh` too.

## Done

The README's green commands and `bash tests/e2e/ci.sh`. Commit and push each green step. Every place
where the parts did not fit, a spec was wrong, unclear or silent, and every decision, in `fit.md`
(ids `f4-<n>`). In `next`: what `desktop` can call now and what it cannot yet (each missing call or
behaviour, and which later device task brings it), so the lead can write the pull request that
unblocks wave 3.

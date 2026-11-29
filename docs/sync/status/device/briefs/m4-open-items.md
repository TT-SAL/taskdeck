# M4 (H1): the harness clock, and the open items that can lose or hide user data

Owner's item f (`device.md`, "How this stage is run (the owner's decisions of 2026-11-29)"), its
device half; the engine half (f7-3, f7-4, f7-5, f7-6) is E1's part B, merged before you start
(decision L9). Model `opus`, effort `high`; one builder, a continuation only if you stop. Common
rules: `README.md` beside this file.

## Where

- Worktree `/home/user/taskdeck-m4`, local branch `device-m4` (made by the lead). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/m1` (the device crate's warm directory: one device builder at a time).
- **Paths:** `crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (entries
  `h1-<n>`), `docs/sync/status/device/w5-compaction-duty.rs.txt` (removed once its test is back);
  `docs/sync/spec/device.md` and `CHANGES.md` for a format or the facade's API; `relay/standby.js`
  only if the harness clock cannot be built without it (a commit of its own, `relay:`, the relay's
  suite green: `bash relay/ci.sh` or `bash relay/test/run.sh standby`); the root package (`src/`) and
  `android/`, `crates/taskdeck-android/` only for item 3's display (commits of their own, `desktop:`,
  `android:`).
- Read: `fit.md` entries f7-1 to f7-6, f4-14, f5-7, f6-4, f6-9 (each names its clauses and code);
  `device.md` §17.2, §18.1, §18.2, §18.4, §18.6, §20.2; the working paper
  `docs/sync/status/device/w5-compaction-duty.rs.txt` and `tests/e2e/wire.rs`; the harness
  `tests/e2e/harness/standby.rs`; `desktop.md`'s notes b2-3 and b4-3
  (`docs/sync/status/desktop/notes.md`).

## Build

1. **The harness clock:** the standby's clock moves only when the test moves it (frozen at a start
   the test chooses, advanced by `advance_clock`), so that the relay's and the devices' manual clocks
   cannot drift apart on a slow runner (W5's `wire::compaction_duty` failed on CI with
   `engine/clock_unconfirmed` for that reason: `device.md`, "Workflows", the W5 row). Then
   `wire::compaction_duty` goes back into `tests/e2e/wire.rs` from the working paper, passing in the
   container three times in a row and in well under the suite's time; the working paper is removed.
2. **Reset trust on the same relay, end to end (f7-5, after E1's part B):** `wire::reset_trust_whole`
   gains (or a new test runs) the flow with the new board on the **same** standby: the old board's
   other device ends in stop `Closed` with `RePair`, re-pairs to the new board, and an edit reaches it.
   If E1's fix does not make this pass, record what the test shows (`fit.md`) and report it in `next`;
   do not change the engine.
3. **What can lose or hide user data:**
   - **The re-pair's resubmit, durable (f5-7):** a restart (or a crash) between a re-pair's join and
     its resubmit report no longer leaves `unsent.tdk` unsent: at `open`, a pending resubmit is found
     from what is on disk and run; `unsent.tdk` goes only after the report. An e2e test: re-pair,
     stop the device before the report, start it again, the queued edit reaches the desk once.
   - **The set-aside folder shown (f4-14; desktop's b2-3 and b4-3):** after a join or a create that
     set the plain files aside (§18.2, §18.4), the facade carries the folder's name until the user has
     seen it (an acknowledgement, or until the next `open` as f4-14 proposes: choose and write it into
     §17.2 or §18.4 and §25, a cross-crate API), and both apps show it in one line: the desktop's sync
     settings (`desktop:` commit, `src/deck_sync.rs`) and the phone's Devices screen (`android:`
     commit: the field in `crates/taskdeck-android/src/facade_json.rs`, one line in `DevicesModel`).
     Keep both display changes small.
   - **Local-only edits while a create from this folder runs (f6-9):** they must not be lost: refuse
     them while the flow runs (`device/create_in_progress`, a new code in §21) or carry them into the
     new board; choose the smaller that is safe, write it into §18.1 or §18.2 and §21.
   - **The create's source (f6-4):** if, while you are there, `resume_create` can pick the wrong step
     10 after a restart and so set aside or keep the wrong files, record the source durably as f6-4
     proposes; otherwise leave it in `fit.md`.
4. One e2e test per flow above; unit tests where they come naturally.

## Gate

The README's green; for each other stage's path you changed, its tests and clippy (`cargo test
--locked --no-default-features --lib` and `cargo test --locked -p task_deck --features test-trust
--test headless_flows` for the desktop; `cargo test --locked -p taskdeck-android` for the phone;
`bash relay/test/run.sh standby` for the relay).

## Answer

Structured output: `done`, `commits` (sha and subject), `e2e_tests`, `unit_tests` (how many new),
`changed_paths`, `spec_changed` (where), `findings` (the `fit.md` ids), `next`.

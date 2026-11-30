# Brief O: the open items that can lose or hide data (task 4, milestone H7)

Agent O, `opus` at `high`. Worktree `/home/user/taskdeck-o` (branch `hard-o`), `CARGO_TARGET_DIR` as
the lead's prompt says. Read `README.md` beside this file first. Commits: `device:` for
`crates/taskdeck-device/` and `tests/e2e/`; `desktop:` for `src/`; `android:` only if a phone screen
must show something (say why).

**The owner's words:** "the open items that can lose or hide data, or leave a device unable to
recover: only those." Data safety: done properly. Each item below was found and described by the
earlier stages (the entries named, in `docs/sync/status/device/fit.md` and
`docs/sync/status/desktop/notes.md`): read the entry, then the code it names, and build. Each fix has
a test that fails without it: an end-to-end test under `tests/e2e/` against `relay/standby.js` where
the flow crosses a relay, a unit test otherwise. In this order; if your context runs long, stop after
a commit and report what is left.

1. **A re-pair's resubmit held only in memory** (`device.md` "Shortcuts left"; L17): a restart in
   the seconds between a re-pair's join and its report leaves the exported unsent edits
   (`unsent.tdk`) never resubmitted. Make the resubmit durable and resumed at `open`, exactly once
   (`device.md` §18.4, `engine.md` §24.5). E2e: kill the device process at that point and see each
   edit arrive once.
2. **A join's or a create's set-aside folder is never shown** (fit f4-14, desktop notes b2-3, b4-3;
   the promise "the user is told their local board was kept" stays, the lead's ruling in
   `device.md`'s W2 table): the facade carries the `pre-sync-<stamp>/` folder's name until the user
   has acknowledged it (a status field and an acknowledgement call), and the desktop's SYNC section
   shows it with the folder's path until acknowledged. Unit test of the field's lifetime across a
   restart; the desktop's row in its headless or UI test.
3. **Local-only edits during a create from this folder go to the files set aside** (fit f6-9): take
   the proposed fix that loses nothing: `begin_create` with `ThisFolder` refuses local-only submits
   until the flow ends or is abandoned (`device/create_in_progress`, a new code of §21: say so in your
   report), and the desktop shows why an edit was refused. Unit test.
4. **`resume_create` does not know the create's source** (fit f6-4): an interrupted "Create board from
   this folder" (the cutover's own step) must resume to the end after a restart, setting the plain
   files aside exactly once; record the source kind durably at step 7 (`device.md` §18.1, §18.2). E2e:
   kill the creating device after its upload and before the activation, reopen, resume, then pair a
   second device and compare the boards.
5. **No call for "the old relay is gone" during a move** (desktop notes b3-4): `old_relay_gone()` on
   the facade (`device.md` §17.8, sending `UserAction::OldRelayGone`, `engine.md` §28.3 stage 2,
   ENG-MOVE-011), and the desktop's button on a move waiting in stage 2. E2e: a move whose old
   standby is stopped completes after the call.
6. **`userconfig.toml` read line by line** (fit f4-1): a key in a shape the line reader does not know
   reads as absent, so a palette or a home place could be dropped silently at the cutover's import.
   Read it with `toml` (already in `Cargo.lock`, so allowed; a `Cargo.toml` line for the device crate,
   in a commit of its own) and write it as today (a single-key rewrite that keeps every other line,
   `device.md` §9.2); refuse nothing that today's app or the older `main` build writes (the fixtures
   under `fixtures/legacy-main/` and `fixtures/` hold both). Test: every fixture's palette and home
   place read, and an inline-table or multi-line shape read too.
7. **Reset trust on the same relay, end to end** (L17; the engine's f7-5 made it work, only its own
   tests run it): e2e on one standby: reset trust, the old board's other device stops `Closed` and
   offers re-pair, re-pairs into the new board, its unsent edit arrives once.
8. **The compaction duty's e2e test** (`docs/sync/status/device/w5-compaction-duty.rs.txt`, the
   working paper; L17): it failed on CI's runner because the harness's standby clock moves in real
   time while the devices' manual clocks do not. Give the harness one clock the test drives for the
   standby and the devices (`Standby::advance_clock` exists), put the test back into
   `tests/e2e/wire.rs`, and run the suite twice.

9. **The time of the last sync is lost when the process dies** (android finding a-1 of H2): the
   engine keeps `last_synced_ms` only in its session (`crates/taskdeck-sync/src/engine/sess.rs` about
   lines 59 and 94), so after a restart the phone says "Not synced yet" although a background job
   synced it, which hides how fresh the data is. Keep it in the device (`device.tdk`, served by
   `status()` until a newer sync) rather than in the engine, unless the engine is the only place that
   knows it; then make `E2eSteps.lockedSync`'s offline check (`android/`) want "Not synced since"
   again. Unit test across a reopen.

Not in your list (others take them): a revoked device's login for a reinstatement (§10.3 case 4) is
B2's; the backup thread is B2's; the engine is E's.

## Done means

`cargo test --locked -p taskdeck-device` with and without `--features test-trust`, clippy on both,
`bash tests/e2e/ci.sh` (Node 22), and, if you touched `src/`, the root package's `cargo test --locked
--lib` and the headless flows, all pass in your worktree. Report each new error code and facade
call as spec text due (`device.md` §17, §21, §25), unless it is a cross-crate API change you made in
a `spec:` commit (the facade's new calls are: make that commit, with `CHANGES.md`'s line).

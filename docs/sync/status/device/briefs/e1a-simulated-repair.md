# E1a: the simulated user exports before a re-pair (seed 5629730191618204898)

Owner's item a, decided by the owner on 2026-11-29 (`device.md`, question Q1 and decision L14):
**the simulator's simulated user is fixed; the invariant stays.** Model `opus`, effort `high`.
Common rules: `README.md` beside this file; this brief overrides its "never change the simulator"
for exactly the change below, by the owner's word, and nothing else in `src/sim/**`.

## Where

- Worktree `/home/user/taskdeck-e1a`, local branch `device-e1a` (made by the lead from
  `day-planner`). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/e1` (warm).
- **Paths:** `crates/taskdeck-sync/src/sim/world/load.rs` (and, only if the fix needs it, the
  simulator's runtime helpers in `src/sim/world/rt.rs`), `crates/taskdeck-sync/tests/regress/` (the
  regression file), `docs/sync/status/device/fit.md` (a line under e1-1: what was done). Nothing in
  the engine (`src/engine/**` and the rest outside `src/sim/`), the model relay, the fake, the toy or
  the invariants (`src/sim/check.rs`) changes.

## What E1 found (fit.md e1-1)

Seed 5629730191618204898 (configuration `gate`, base 5629730191618204853) breaks invariant 3 for
device 0's entry 8900dd01…: device 0 enqueues a create under the naming hold (ENG-HOLD-001, not
sealed for 30,000 ms), sleeps 23 s later with the held record durable in its outbox (ENG-HOLD-004);
on a relay fork, device 2 revokes device 0 with replace and the engine emits `ReplaceReady` (§28.5
step 3); then the simulated user's `begin_repair` (`src/sim/world/load.rs`, near line 337) retires
identity 0 and re-pairs the machine, but sends `ExportUnsent` only while the identity's process runs
(`if self.idents[o].proc.is_some()`), so the sleeping identity's unsent edit is stranded. A real
device cannot do this: re-pairing is a facade call on the running app, which exports first
(`device.md` §18.4, `engine.md` §24.5 step 1; `crates/taskdeck-device/src/flows.rs` `re_pair`).

## Do

1. In `begin_repair`, when the identity's process is not running, start it (`start_proc`, as the
   simulator starts a process elsewhere: let it load, as an app that opens does), then send
   `ExportUnsent`, so that its export reaches `resubmit` exactly as it does for a running process,
   then stop it and retire the identity as today. Nothing else in the world's behaviour changes.
   Read how `ExportUnsent`'s answer is collected (`resubmit`, near line 323) so that the started
   process's export is the one used.
2. The seed as a regression file under `tests/regress/`, the way the others are
   (`docs/sync/status/engine/api-simulator.md` says how; `tests/regressions.rs` runs them): it fails
   before the fix and passes after.
3. Green: `cargo test --locked -p taskdeck-sync` (the 50 default seeds and the regressions),
   `TD_SIM_BASE=5629730191618204853 cargo test --locked -p taskdeck-sync --test simulator
   seeds_hold_every_invariant`, and `cargo clippy --locked -p taskdeck-sync --all-targets -- -D
   warnings`. Also the 50 seeds of `TD_SIM_BASE=1` and `TD_SIM_BASE=2026112900`, to see that the fix
   makes nothing worse: a seed that fails there and also fails without your fix is another open item
   (name it, do not chase it); one that fails only with your fix means the fix is wrong.
4. One commit touching only the paths above, subject `engine: the simulated user exports a sleeping
   identity's edits before a re-pair (seed 5629730191618204898)`.

## Answer

Structured output: `done`, `commit`, `regression_file`, `seeds` (what you ran, what failed, and for
each failure whether it fails without the fix too), `next`.

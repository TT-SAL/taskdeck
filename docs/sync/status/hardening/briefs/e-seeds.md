# Brief E: the engine's failing simulator seeds (task 1, milestone H1)

Agent E, `opus` at `high`. Worktree `/home/user/taskdeck-e` (branch `hard-e`),
`CARGO_TARGET_DIR=/home/user/target-1`. Read `README.md` beside this file first. Commits: `engine:`.

**The owner's words:** "fix the engine so the seeds hold. An invariant that is itself wrong is a
question for me, not a change."

## What you need of the engine stage

Read `docs/sync/status/engine.md`'s "Map of the code", "Commands" and "Open, and lows" (not the rest),
and `docs/sync/status/engine/api-simulator.md` for the simulator's interface. The spec is
`engine.md`; its §31.7 (the six invariants) is short, read it whole; for the rest use the clause
index. The engine stage's rules hold for you, with one change: you, not the engine's lead, edit the
engine (the owner's instructions for this stage: one builder per milestone).
- **Engine wrong** (it breaks a clause): fix it, with a unit test where one fits; the seed becomes a
  regression file (`tests/regress/<seed>.json`, the JSON the failing run prints; §31.8).
- **Simulator, model relay or fake wrong** (they do something no real device, relay or user can
  do, or the check misreads §31.7's text): fix that, citing the clause; never to make a seed pass
  otherwise.
- **An invariant's text wrong** (§31.7 itself asks for something the spec makes impossible, or
  misses a case the owner has already accepted): **change nothing**. Write the question in your
  report: the seed, the first bad trace line, the clause, what the text says, the options, your
  recommendation. If you can prepare the change, commit it on a second local branch
  `hard-e-question` from your branch, not on `hard-e`, so that it is ready if the owner says yes.

## The lead's baseline (day-planner at d1dbba9)

1,000 seeds each, `gate` configuration, release build (about 110 s per 1,000 here):
- base 15121885314429973289 (the commit's id): 3 fail: **...668**, **...672**, **...714** (full
  numbers below);
- base 1: 3 fail: **179**, **512**, **522**;
- base 2026113000: **2026113319**, **2026113481**, **2026113558** (all F2, below), and any the
  lead adds at the end of this brief.

They fall into these families (the first five violations of each, as printed):
- **F2, entries stuck in an outbox** (invariant 3, sometimes 1 and 6): 15121885314429973672 (dev 2:
  "enqueued entry … accepted 0 times and not held or refused (in its outbox: true): no relay
  acknowledged it", five entries); 179 (devs 2 and 4, the same); 522 (invariant 1 "dev 1: B = 55 but
  the reference head is 56", then invariant 3 for devs 2 and 3); 2026113319 (dev 2), 2026113481 (dev
  3), 2026113558 (dev 4), the same text. Earlier seeds of the same text,
  run before the engine's last changes: 11128315989682063640 (devs 0 and 2), 3996381313176633862
  (fork: a device raises `relay_behind` at a welcome and stays `Reconciling` to the end, no stop, no
  read; invariants 3 and 6). The most frequent family: start here.
- **F1, an acknowledged entry lost to a rollback with no alarm** (invariant 2):
  15121885314429973668 (devs 0 to 3: "lost to a removed relay state (the relay before a rollback,
  fault at trace line 5823), and no device that held its frame raised an alarm of §21.1 with evidence
  after it"). Earlier: 17731659848299532453 (26 entries), 9082504638601879953 (its device retired but
  meeting a relay state of the reference log later), 2626537340951043349.
- **F4, a rollback seen with no alarm** (invariant 4): 512 ("dev 4: a relay head 288 below its log
  head 290, and no alarm was raised").
- **F3, a retired device's held entries** (invariant 3): 15121885314429973714 ("its device was
  retired, but no relay acknowledged it"). Earlier: 5629730191618204898, 14940337513401812398,
  2626537340951043333. **Already diagnosed** (`device.md` decisions L14 and L17, Q1 and Q2): the
  engine is right; the simulated user's `begin_repair` (`crates/taskdeck-sync/src/sim/world/load.rs`,
  near line 337) retires a sleeping identity without `ExportUnsent`, which no real device can do
  (`re_pair` exports first, `device.md` §18.4, `engine.md` §24.5 step 1). The owner chose to fix the
  simulated user (L14): when the identity's process is not running, start it (`start_proc`, its
  machine awake for that call), send `ExportUnsent`, `stop_proc`, then retire it as before. Rebuild
  that fix (the earlier commit was lost with its container) with its unit test
  (`a_re_pair_exports_a_sleeping_identitys_unsent_edits`, failing without the fix). With it the seed
  still failed: invariant 3 tracks the old entry id, the replacing device resubmits the command under
  a new id, and the check's "retired while cut off" outcome wants at least one relay acknowledgement
  (`src/sim/check.rs` near line 1208). That is the owner's question (Q2, closed then as "later"): your
  report states it again with what you see now, and the recommended option 1 ("its device was
  retired after a `ReplaceReady` that named it, its unsent command was exported and resubmitted by
  the replacing device, and the reference log holds that command once") goes on `hard-e-question`.
- **E2** (17163374614648704878: a move's `Fence` sealed before a key change it had not read; the
  owner left it open on 2026-11-28; `engine.md` "Open, and lows" says what a fix needs): only if
  every other family is done; otherwise list it.

The older seeds were found before the engine's latest changes: run each once first (`one_seed`,
below) and drop from your list those that pass now.

## Commands

- 1,000 seeds: `SIM_SEEDS=1000 TD_SIM_BASE=<n> cargo test --locked --release -p taskdeck-sync --test
  simulator seeds_hold_every_invariant -- --nocapture 2>&1 | grep -v "Panic command\|^stack\|^note:\|panicked at crates/taskdeck-sync/src/toy.rs" | tail -40`
  (the poison entries' panics are expected; filter them).
- One seed, every violation: `TD_SIM_SEED=<n> TD_SIM_CONFIG=gate TD_SIM_ALL=1 cargo test -q --release
  -p taskdeck-sync --test simulator one_seed -- --exact --nocapture`; `TD_SIM_FULL=1` for the whole
  trace, written to a file under your build directory and read with `grep` and `sed -n`, never whole.
- The crate's tests and lints: `cargo test --locked -p taskdeck-sync`, `cargo clippy --locked -p
  taskdeck-sync --all-targets -- -D warnings`, the wasm checks of `crates/taskdeck-sync/ci.sh`.

## Done means

Each family diagnosed; every engine or simulator fault fixed with its test and regression file; the
unit tests, `regressions`, `relay_conformance`, clippy and the wasm checks pass; then 1,000 seeds at
each of the three bases above. **Only if all three pass**, add the 1,000-seed step to
`crates/taskdeck-sync/ci.sh` (its header names the command; ENG-SIM-004). Work family by family,
committing after each; if your context runs long before every family is done, stop after a commit
and report what is left and what you know of it. Change only `crates/taskdeck-sync/`. A fix that
needs a spec change (a format, protocol or the engine's API): stop and report it instead.

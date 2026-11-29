# E1: the engine's simulator seed, then the follow questions (f7-3, f7-4, f7-5)

Owner's items a and (its engine half) f (`device.md`, "How this stage is run (the owner's decisions
of 2026-11-29)", item 3). Model `opus`, effort `high`. Common rules: `README.md` beside this file.
You run beside M1's builder, who writes `crates/taskdeck-device/`; you write only the engine.

## Where

- Worktree `/home/user/taskdeck-e1`, local branch `device-e1` (made by the lead). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/e1` (warmed by the lead with `cargo test -p taskdeck-sync
  --no-run`).
- **Paths:** `crates/taskdeck-sync/` except `src/sim/**`, the model relay, the fake (`src/fake*`), the
  toy (`src/toy.rs`) and the invariants, which you never change; `docs/sync/spec/engine.md` and
  `docs/sync/spec/CHANGES.md` for part B's protocol text only; `docs/sync/status/device/fit.md`
  (entries `e1-<n>`). The lead writes the status files.
- Read first: `docs/sync/status/engine.md` sections "For the device session" and "Open, and lows";
  `docs/sync/status/engine/api-simulator.md` (how to run one seed, read its trace, and how a seed
  becomes a regression file under `tests/regress/`); the engine's code map in `engine.md` (status),
  "Map of the code".

## Part A: seed 5629730191618204898

Met on a push run of TT-SAL/taskdeck#62; reproduced (stage `android`, `android.md` "Needed from
other stages") on an engine crate identical to today's with

```
TD_SIM_BASE=5629730191618204853 cargo test --locked -p taskdeck-sync --test simulator seeds_hold_every_invariant
```

(configuration `gate`, seed 5629730191618204898). It breaks invariant 3: "dev 0: enqueued entry
8900dd012239afb6bd23250ef940d5b7 is accepted 0 times and not held or refused (in its outbox: true):
no relay acknowledged it; its device was retired, but no relay acknowledged it".

1. Reproduce it (in the background; read the log through `tail`/`grep`). Run that one seed alone
   with its trace as `api-simulator.md` says.
2. Diagnose it to the first trace line where something goes wrong, and decide which side is wrong,
   by `engine.md` (the spec; clause index first, then only the sections you need):
   - **the engine** does what the spec forbids, or fails to do what it requires (for example an entry
     left in an outbox that the spec says must be sent, held or refused): fix the engine;
   - **the invariant (or the simulator's world)** demands what the spec does not, while the engine
     follows the spec: **change nothing** and report it, with the trace lines and the clauses (the
     owner decides: "if the invariant is wrong, stop and ask me");
   - **the spec** is silent or contradicts itself, so that both readings are possible: change nothing
     and report both readings.
3. An engine fix: the smallest change that makes the engine follow the spec; a test in the crate that
   fails before and passes after (the seed as a regression file under `tests/regress/`, the way the
   others are, and a unit test where one comes naturally); then `cargo test --locked -p
   taskdeck-sync` (the 50 default seeds), the seed's own run, and `cargo clippy --locked -p
   taskdeck-sync --all-targets -- -D warnings`. Also run the 50 seeds of two other bases
   (`TD_SIM_BASE=1` and `TD_SIM_BASE=2026112900`) to see that the fix makes nothing worse. A seed
   that fails there and also fails without your fix is another open item: name it (seed, base, the
   invariant's first line) and do not chase it. One that fails only with your fix: your fix is wrong.
4. Commit: one commit touching only `crates/taskdeck-sync/`, subject `engine: <what> (seed
   5629730191618204898)`. Then write `$TD_SCRATCH/e1/part-a.json` (`{"verdict": ..., "commit":
   "<sha or null>", "summary": "..."}`) at once, so that the lead can open its pull request while you
   go on.

## Part B: following a move or a close (fit f7-3, f7-4, f7-5, f7-6)

Read `docs/sync/status/device/fit.md` entries f7-1 to f7-6 (each names the clauses and the code), then
`engine.md` §12.2, §28.3, §28.7 and what they cite; `device.md` §18.6; `relay.md` §12.6. The e2e
test of these flows (`tests/e2e/wire.rs`) is the lead's next milestone (M4), not yours: you prove
each fix with tests in the engine crate on the fake and the model relay, as the crate's own tests do
(`src/engine/**` tests, `tests/`).

1. **f7-3:** while a follow is under way (`FollowAddress`, engine.md §28.3 step 4), a session to the
   candidate that ends does not send the engine back to the old relay for good: the candidate is tried
   again under the session guards, or the follow ends with a code the spec names. Follow the spec;
   where it is silent, choose, and record the choice (`fit.md`, kind `decision`).
2. **f7-4:** an own frame's sequenced seq (an append result, or the `fence` answer) above the known
   relay head raises the known head, so the engine reads at once instead of waiting for the next
   30,000 ms poll (engine.md §12.2 is silent: write the rule into §12.2).
3. **f7-5 (a protocol question):** after `reset_trust` on the same relay, the old board's devices
   follow the close's `Fence` to the same host with their own board id, find their old board fenced
   there, raise `RelayProtocol relay/fenced`, and never stop `Closed`, so `re_pair` is refused
   (`engine/not_eligible`). Make a device that follows a close end in stop `Closed` with the
   `RePair` action, on the same relay as on another. Prefer the fix that changes no format (fit
   f7-5's first proposal: a relay at the `Fence`'s host that answers the device's own board as
   fenced, or whose door for that board differs from the `Fence`'s, means the board was closed). If
   only a format change is sound (the close's `Fence` carrying the new board id, `seal.md` §12.7), do
   not make it: report it with the reason. Write the protocol rule into `engine.md` §28.7 (and
   wherever else it is stated), with a line in `CHANGES.md`; `bash scripts/spec-lint.sh` passes.
4. **f7-6** (an `Evidence` stop beside `Closed` after following a close): fix it if it falls out of
   f7-5; otherwise leave it.

After each fix: the crate's tests (the 50 default seeds) and clippy green; a commit of its own,
subject `engine: <what> (fit f7-<n>)`, touching only `crates/taskdeck-sync/` and, for the spec text,
`docs/sync/spec/engine.md` and `CHANGES.md` (a spec text commit may be separate: `spec: ...`).

## Answer

Structured output: `done` (part A decided and, if an engine fault, fixed green; part B attempted),
`part_a` (`verdict`: `engine-fault` | `invariant-wrong` | `simulator-wrong` | `spec-open` |
`not-reproduced`; `commit`; `summary`, with the first bad trace line and the clauses), `part_b` (one
item per fit id: `done`, `commit`, `summary`, `spec_changed`), `seeds` (what you ran and what failed),
`findings` (the `fit.md` ids you added) and `next`.

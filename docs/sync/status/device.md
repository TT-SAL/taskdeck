# Stage `device`: status

**State: stopped at the budget** (5.04 M of the owner's 5 M, decision 7; 2026-11-28). Not final.
After the milestone ("device: first sync", "device: facade") it went on under the owner's model of
2026-11-28 (below) with operations (#51), the genesis snapshot and key stores (#52, #53) and the
wire check (W5, stopped by the lead's budget guard, its green work integrated). Both parts of
the milestone are merged: "device: first sync" (TT-SAL/taskdeck#45, with its spec changes #44 and
#46) and "device: facade" (TT-SAL/taskdeck#47, with #48). The rest of the stage has not started.
Plan §1.2 starts wave 3 when "device: facade" is merged: `desktop` and `release` can start, and
`android` once `android-shell` is merged. Lead: the session on
branch `claude/optimistic-lovelace-6z2f55`. Started 2026-11-28 while stage `engine` is paused before
its exit (its code is merged, its session paused; `docs/sync/status/engine.md`). This file is the
stage's memory: rewritten as things change, not appended to.

## How this stage is run (the owner's decisions of 2026-11-27)

These override SYNC_PLAN.md where they differ; everything else of plan §3 holds.

1. **Start although `engine` has not exited.** Its code is merged and its session is paused. The
   stage may change `crates/taskdeck-sync/` through small pull requests of their own, noted here
   and in `docs/sync/status/engine.md` ("Changes by the device session"). Where the plan allows, the
   adapters that fit the real core and seal to the engine's traits live in `crates/taskdeck-device/`
   (`device.md` §4.1, decision D6), so that most pull requests leave `crates/taskdeck-sync/` alone.
   A pull request that changes `crates/taskdeck-sync/` runs the simulator's 50 default seeds, chosen
   from the merge commit's id (CI does this: `cargo test -p taskdeck-sync`). If such a pull request
   fails only on one of the simulator's seeds, that is `engine`'s open item: it is listed in
   `engine.md` as open; the simulator, the model relay, the fake and the invariants are not changed
   for it; nothing is pushed only to get new seeds; and the owner is told.
2. **One milestone for now, in two parts.**
   - First **"device: first sync"**: two `taskdeck-devicectl` processes with the real core and the
     real seal in the engine. One creates a board, the other pairs with it, an edit made on each
     reaches the other through `relay/standby.js` on loopback, and each still holds the board after
     it is stopped and started again. It is a test under `tests/e2e/` that CI runs.
   - Then **"device: facade"**: what `desktop` needs of the facade, with local-only mode and the read
     queries.
   This is plan §6.7 tasks 1 and 2, and only as much of tasks 3, 4, 5 and 9 as they need.
3. **The spec's file and wire formats from the first line**, even where their tests come later.
   Shortcuts for now: what sits behind the feature `test-trust`. **Not now:** the crash-kill suite,
   backoff and budgets, platform key stores, fetchers, blobs beyond the snapshot that pairing needs,
   operations, the hostile-proxy suite, V2's scenarios, backups.
4. **The end-to-end test is the check** in this milestone: no separate verify or security agents
   (this overrides plan §7) and no chase for clause coverage. The lead still runs every gate and
   reads CI itself, and plan §3.2 and §3.4 hold in full.
5. **Where the real parts do not fit, or a spec is wrong:** finding that is what this milestone is
   for. Each case is listed here ("Where the parts did not fit"). Fixes go through spec-change pull
   requests as plan §3.3 says, one per workflow for everything it found.
6. **Merge each pull request as soon as it is green**, marked "(stage in progress, not the exit)".
7. **Budget: 5 million agent tokens**, counted as the other stages' ledgers do (below). Integrate
   once per finished workflow and keep the lead's own turns few. At 3 million, tell the owner where
   the stage is; at 5 million, stop.
8. **Then stop and report:** what works, every place the parts did not fit, what it cost, and what
   the lead would do next. The rest of the stage does not start.

**The owner, 2026-11-28 (two messages):** agents are generally never on the `max` effort level,
only the most important security or otherwise critical ones; and agents whose instructions are
thorough and whose work needs little judgment may run on `sonnet`, at `high` effort (Sonnet is not
usable on the lowest levels). The lead sets model and effort on every agent: the builders (adapters,
store, runtime, pairing, facade) and spec drafting on `opus` at `high`; the end-to-end harness, a
mechanical task with a full brief, on `sonnet` at `high`; none of this milestone's agents on `max`.

**The owner, 2026-11-28, after the milestone: how the rest of the stage is run** (it overrides
decisions 2 to 6 above where they differ; the budget of decision 7 stands, 5 million in all):
- The goal is the full product by the shortest path: get every part working end to end, then
  harden once, at the end, on the whole system.
- **Done properly, once:** wire and on-disk formats, the crypto's composition and key handling
  (plan §3.4), the APIs between crates, the import of today's files.
- **Everything else prototype grade:** build until it works end to end; one end-to-end test per
  major flow is the agents' own check; unit tests where they come naturally.
- **Not until a final hardening stage:** verify, security and exit-review agents, clause coverage,
  the crash, hostile-relay, fuzz and simulator suites, budgets, seed chasing, new checker scripts.
- **Specs:** findings go to `fit.md`; spec text changes only for a format, protocol, crypto rule
  or cross-crate API; the rest is consolidated once at the end.
- **Pull requests:** one per milestone; a small CI or shared-file change may ride in the pull
  request that needs it; merge on a green `gate`.
- **Agents:** one builder per milestone (`opus`, `high`), a continuation agent only if it stops;
  `sonnet` (`high`) for mechanical work; never `max`.
- `desktop` runs in parallel from 2026-11-28 (its own session); its small changes in `device`'s
  paths arrive through pull requests of their own, so each workflow here merges `day-planner` first.

The lead may open pull requests from its branch into `day-planner` and merge them itself once CI is
green. It asks the owner only about what plan §3.5 lists; otherwise it decides, records the decision
here, and keeps going.

## The plan of work

All agents run on model `opus`, at most two at a time (plan §3.1), one writer at a time in a crate.
Briefs: `docs/sync/status/device/briefs/` (rules common to all in its `README.md`). Every agent's
findings go to `docs/sync/status/device/fit.md` as they are met.

| Workflow | Agents | What | Pull requests |
|---|---|---|---|
| W1a | H ∥ (F1 → F2) | H: the end-to-end harness and a standby smoke test (`tests/e2e/`). F1: the adapters `StateMachine` over core and `Sealer` over seal, with an in-process engine test. F2: the sealed store, the key stores of `test-trust`, `Loaded` at open | the work; one spec change for what it found |
| W1b | F3 (a continuation agent F3b only if F3 does not finish) | one builder, brief `f3-first-sync.md`: transport, runtime, the facade's subset, creating a board, `taskdeck-devicectl`, one device end to end through the standby (part A); pairing (both roles, the snapshot blob it needs) and the first-sync test in CI (part B). One agent rather than two, because each agent's start costs about 83,000 tokens and a second would read the whole runtime again | "device: first sync"; one spec change |
| W3 | F5 (a continuation F5b only if needed) | brief `f5-operations.md`: every operation (revoke and replace, restore, purge, rules override, move), the transport's admin operations, the user actions on notices, banners and alarms, the platform events, the identity flows; an end-to-end test of revoke with three devices (the first real epoch rotation) | "device: operations" |
| W5 | F7 alone (no continuation: the budget) | brief `f7-wire-check.md`: the relay paths daily use will run, end to end against the standby: the snapshot and compaction duties, purge, the move and `follow_address`, `reset_trust` | "device: wire check" |
| W4 | F6 (a continuation F6b only if needed) | brief `f6-genesis-keystores.md`: seal's genesis snapshot of a non-empty board (fit f1-5, a format: spec, code, vectors) and `RegisterFailed { code }` (f3-10), in `seal`'s paths and a pull request of their own; then "Create board from this folder" and `reset_trust`; then the DPAPI and Keychain key stores | the seal change; "device: genesis and key stores" |
| W2 | F4 (a continuation F4b only if F4 does not finish) | brief `f4-facade.md`: local-only mode over today's plain files (§9.1 to §9.3), the `Published` read queries (§17.5), the notes draft (§17.6), the facade calls `desktop`'s first task makes, devicectl's `snapshot`, and W1b's two code follow-ups | "device: facade"; one spec change |

## Decisions (with reasons)

- **L1. One branch, pull requests in sequence** (as `engine` L4). The session pushes only to its own
  branch, so a pull request "of its own" (a spec change, a change to `crates/taskdeck-sync/`, to
  another exited stage's crate, or to a shared file) is the branch's only commits at that moment.
  Agents commit and push their work to the branch as they go (a container can be reclaimed). A
  change outside `device`'s paths is made in a commit of its own, touching only that path, with a
  subject that starts with its area (`engine:`, `core:`, `seal:`, `relay:`); at integration the lead
  puts such commits into a pull request of their own first (restarting the branch from
  `day-planner`, the other commits kept and replayed after it merges).
- **L2. The end-to-end harness is a test target of `taskdeck-device`**: `[[test]] name = "e2e"`,
  `path = "../../tests/e2e/main.rs"`, `required-features = ["test-trust"]`, so the code lives under
  `tests/e2e/` (device.md §4.1, §20.1) and the test finds the binary through
  `CARGO_BIN_EXE_taskdeck-devicectl`, with no new workspace member and no change to `Cargo.lock`.
  `tests/e2e/ci.sh` runs `cargo test --locked -p taskdeck-device --features test-trust --test e2e`.
  The gate file's row `e2e` (`scripts/gates/device.gate`) names the command without
  `--features test-trust`; that row is put right when the stage's gate is first run, in a pull
  request of its own.
- **L3. The end-to-end test runs on the Linux job only for now** (CI_OS `linux`); on Windows and
  macOS `tests/e2e/ci.sh` says so and exits 0. Node 22 with `node:sqlite` is found as
  `relay/ci.sh` finds it. The other operating systems come with the crash suite and the key stores.
- **L4. The standby is reached over plain `http` on `127.0.0.1`** (device.md §11.1 item 1, behind
  `test-trust`), not over TLS with a test certificate; `TrustRoots::Extra` comes with the Worker
  runs.
- **L6. A change to an exited stage's path goes first, in its own pull request, even when the CI
  of this stage's work needs it** (plan §3.2, which the owner said holds in full): #41 was closed,
  the branch restarted from `day-planner` with the CI fix alone (#42), the W1a commits kept on the
  local ref `backup/w1a` and replayed after it merged. (`engine` put its own read rule into its work
  pull request, TT-SAL/taskdeck#28; this stage does not follow that.)
- **L7. SEAL-FRAME-005 is narrowed to what the engine does** (spec change of W1a, f1-12): "at most
  once per (author, `ctr`)" becomes "the stored bytes for the same entry, epoch and counter; a new
  sealing under that counter only for another entry, or the same entry under another epoch, after
  the engine cleared that counter's frame" (`engine.md` ENG-SEALER-005, ENG-RECON-003, §11.4,
  §24.3). The old text contradicted the engine's re-sealing, which the fake has done through every
  simulator run; SYNC.md §4.3 rule 2 (a retry gets the same bytes) is unchanged. The lead reads this
  as a contradiction between two specs put right, not a MUST weakened; **flagged to the owner**,
  who may reverse it.
- **L8. DEV-GEN-001's list read as the calls whose output an `unsafe` block may also read** (W4, f6-6):
  the clause lets `unsafe` call only `CryptProtectData`, `CryptUnprotectData`, `LocalFree` and
  `MoveFileExW`, but DPAPI's output (a pointer and a length) cannot be copied out and zeroed
  without `std::slice::from_raw_parts_mut` over the buffer `CryptProtectData` or
  `CryptUnprotectData` returned. The code does that, in `platform::windows`, with a `// SAFETY:`
  comment. The lead reads the clause as incomplete, not broken (its aim, `unsafe` confined to those
  four calls, holds); the text gets the case at the consolidation. **Flagged to the owner** with L7.
- **L5. Tokens are booked as `seal` books them**: per workflow, the workflow's own report and the
  sum over its agents' transcripts of input, cache writes and output
  (`docs/sync/status/foundation/tools/tokens.py <journal.jsonl>`, its `in+cw+out`); the higher is
  booked.

## Where the parts did not fit

The full list, with evidence, is `docs/sync/status/device/fit.md` (written by the agents as they
meet each case). The lead's judgement, workflow by workflow:

**W5 (6: f7-1 to f7-6).** The protocol finding: **f7-5, reset trust on the same relay** (spec-wrong):
a device of the old board follows the close's `Fence` by logging in at its host with its own board
id, the only one it knows; on the same relay that board is the old, fenced one, where it is still a
member, so it reads the fenced board (`relay/fenced`), no `Closed` stop comes and `re_pair` is
refused. The test puts the new board on a second relay. Proposed: the follower tells a close from a
move (a relay at the same host whose door for its board differs from the `Fence`'s, or that answers
its board as fenced, means closed), or the close's `Fence` carries the new board id (a format
change, `seal.md` §12.7). Also: f7-2 fixed (spec text due: §17.8 `relay_address` from `Meta.relay`
as last persisted); f7-3 a suspected engine fault (while following, a disconnected candidate makes
the engine reconnect the old relay; met only with a wrong address); f7-4 spec-silent (`engine.md`
§12.2: an own frame's sequenced seq could raise the known head, so `CloseBoard` need not wait for a
poll); f7-6 (an `Evidence` stop beside `Closed` after following a close).

**W4 (11: f6-1 to f6-11).** The format change (f6-1, the genesis form) went with its spec text and
vectors in TT-SAL/taskdeck#52. Spec text due at the consolidation: a genesis board whose rules
version is not 1 is refused with `engine/bad_genesis` (f6-2); where `resume_create` finds the
create's source (f6-4); local-only edits made while a create from this folder runs (f6-9: they go to
the files set aside; refuse them or compare at step 10); the Keychain tests' temporary keychain
(f6-7); `CurrentBoard` only from synced mode, the other sources only from local-only or `KeyLost`
(f6-11). **DEV-GEN-001 (f6-6, decision L8).**

**W3 (13: f5-1 to f5-13), under the owner's model: no spec change now.** None changes a format,
protocol or crypto rule. Spec text due at the consolidation: §19.2's `ack_banner` and
`dismiss_alarm` argument names, which collide with the request's own `id` (f5-1; devicectl uses
`banner_id`, `alarm_id`), and its rows for `ops`, `identities`, `forget_identity` (f5-11); a move's
requests to the new relay failing as refusals (f5-5); `FileLayer::remove_dir` (f5-6); §18.4's
re-pair preconditions (f5-7); where `ReplaceReady`, `PurgeBackups` and `ReuploadPicture` show in
`DeviceStatus` (f5-13). Open: the engine's `ResubmitReport` could carry the origin state after the
rebind, which the runtime now recomputes itself (f5-7).

**W2 (18: f4-1 to f4-18): 15 spec, 3 none, none for the owner** (TT-SAL/taskdeck#48).

| Fit | Verdict | What |
|---|---|---|
| f4-1, f4-6 | spec, and open | `device.md` §9.2 said `userconfig.toml` is read "with today's parser", but DEV-GEN-011 lists no TOML crate: the text now states what the device does (its two keys read line by line; `coordinates` written by a single-key rewrite that keeps every other line; a missing file created). **Open:** DEV-GEN-011 may admit `toml` (in `Cargo.lock`, so pre-approved by plan §3.4), in a pull request of its own since `Cargo.lock` changes; until then a key in a shape today's writers never produce reads as absent |
| f4-14 | spec, and open | a join sets the plain files aside, and **the promise that the user is told their local board was kept stays**: since a join activates inside the running facade and no open report follows it, the facade carries the folder's name until the user has seen it. **The code does not report it yet** (open). The drafter's text dropped the promise; the lead did not take that, because it removes a feature (plan §3.5) |
| f4-2, f4-3, f4-4, f4-5, f4-8, f4-9, f4-10, f4-11, f4-12, f4-13, f4-15 | spec | what `open` reports (`legacy_unreadable`'s failure in `DeviceError.message`, a plain file's quarantine as kind 0, `SubscriptionsFrozen`); a missing `device.json`; `version()` from 0; the draft read at a synced open, `flush_notes_draft` as `Option<Submitted>`, a damaged `draft.tdk` renamed aside; `device/needs_genesis_snapshot` (temporary, until f1-5); archive rows tied on `archived_at` in core's order, which both builds read; a caught local apply panic is `engine/trial_panic`; `zone()`; devicectl's six draft commands |
| f4-7, f4-16, f4-17 | none | the synced overlay waits for the ICS fetcher; a test's scope; the pairing fix of W1b's follow-up is what the spec says |

**W1b (13: f3-1 to f3-13): 11 spec, 1 crate, 1 none, none for the owner** (TT-SAL/taskdeck#46).

| Fit | Verdict | What |
|---|---|---|
| f3-1 | spec | `device.md` §19.1: `taskdeck-devicectl`'s manual clock starts at the host's clock, or at `--clock manual:<ms>` (it started at 2026-01-05 while the standby runs on the real clock, so the engine's clock guard refused composing); the code change is W2's |
| f3-9 | spec | the six open points of the pairing runtime that `seal` left (`CHANGES.md`, 2026-11-23) decided as the code does them: §8.4, §18.3 (both tables redone), §26 item 8 |
| f3-2, f3-3, f3-4, f3-5, f3-7, f3-8, f3-11, f3-12, f3-13 | spec | loopback `http` follows from the host (§11.1); devicectl `board` answers the confirmed state (`Published::confirmed_state()`); `taskdeck-https` starts at the first request in any mode and hands tokens over before use; a write's reply after the turn's publish (DEV-THREAD-007 gains this, nothing loosened); `pair_start`'s checks; `status().pairing`'s phases; what a join writes; four new codes (§21) |
| f3-6 | none | the milestone's shortcuts (no socket, fixed retry, no budget, no `MissedRoots`, no blob resume, partial admin operations and devicectl): later work against the spec as written |
| f3-10 | crate | `seal`: `ExistingEvent::RegisterFailed` should carry a code, not a `SealError`, so the engine's `PairFailed` code can reach the machine (now: cancel, then show the engine's code) |

**W1a (31): 21 spec, 6 crate, 4 none, none for the owner.** The spec change is one pull request
(`spec/w1a`, after the W1a work).

| Fit | Verdict | What |
|---|---|---|
| h-3 | spec | `device.md` §19.2 "Answers": a result's members sit beside `id` and `ok`; every Result cell filled; `wait` takes `since`, `timeout_ms`; new DEV-CTL-003, DEV-CTL-004 |
| f1-2, f1-6, f1-11 | spec | `engine.md` §5.1/§6.1: a receipt's `author`, `ctr`, `frame_hash` defined where seal's `Receipt` lacks them; `rebind` refuses a foreign origin state (`device/record_format`); `reset` may also fail `core/cap` |
| f1-7, f1-8, f1-9, f1-14, f1-15 | spec | `device.md` §6.4.7, §8.3, §15.7, §24: the identity export has no board id (from `store.tds`); the genesis anchor stays until a purge deletes `R_1`; a 17th pending rotation is `device/pending_roots`; a root is checked once, when learned; the adapter keeps a snapshot's history |
| f1-12 | spec | `seal.md` SEAL-FRAME-005 narrowed to the engine's re-sealing (decision L7, flagged to the owner) |
| f2-1, f2-2, f2-3, f2-5 to f2-10, f2-12, f2-13 | spec | `device.md` §5.4, §6.1, §6.5, §7.1, §7.3 to §7.5, §12.6, §21, §25: the store maps the engine's records itself; `Option` only as a named field; segment closing (DEV-STORE-003); the lock and key-store files outside the `FileLayer` (DEV-FILE-001); `device/write_failed` for any failed write; quarantine stamps; absent files at open; a stale `bootstrap.tdk`; a gap above the checkpoint (new DEV-FILE-012); `KeyLost` shows only what `store.tds` holds; `read_identity_dir` is `recovery`'s |
| h-2, f1-13, f2-4, f2-11 | none | the harness's own choice; already what the spec says; implementation details |
| h-1 | crate | `relay`: `startStandby` takes the bound port into the origin (now: the harness reserves a port and retries) |
| f1-1, f1-3, f1-4, f1-10 | crate | `seal`'s API gives the adapter too little: `Membership` not `Clone` and no field accessors (the adapter parses §13.2 itself); no opener for one own frame (a probe `classify`); no `genesis_membership` (the adapter lays out `M_1` by §13.3); no inflated length from `seal_snapshot`. Each workaround is honest and tested |
| **f1-5** | **crate, open** | **A genesis snapshot of a non-empty board is circular as `seal.md` stands** (its body at S = 1 needs `C_1` and the history record of seq 1, which contain the frame that names the body's hash). Proposed rule: a genesis snapshot carries a zero chain and an empty history, which the reader fills from `frame_1` (`seal.md` §20.4, §20.5, SEAL-BLOB-006, `blob.rs`, a vector). Only an empty board can be created until it is done; **"Create board from this folder" (`desktop`'s migration) needs it**, so it is due before that task |

## Token ledger

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W1a, first launch (wf_90de5f43-084), stopped at once by the lead to move H to `sonnet` (the owner's message) | 2 | — | 0.17 M | 0.17 M | 0.17 M |
| W1a (wf_94e3dd4d-937): H 0.18 M (sonnet), F1 0.46 M, F2 0.44 M | 3 | 0.89 M | 1.09 M | 1.09 M | 1.26 M |
| W1a-spec (wf_8d2bf413-830): S1 | 1 | 0.22 M | 0.27 M | 0.27 M | 1.53 M |
| W1b (wf_13a69fd0-1d0): F3 alone (no continuation needed) | 1 | 0.52 M | 0.72 M | 0.72 M | 2.25 M |
| W1b-spec (wf_73ca5bc4-3cf): S2 | 1 | 0.23 M | 0.27 M | 0.27 M | 2.52 M |
| W2 (wf_8f4b8538-7f1): F4 alone (no continuation needed) | 1 | 0.44 M | 0.58 M | 0.58 M | **3.10 M** |

| W2-spec (wf_87d86263-ec5): S3 | 1 | 0.21 M | 0.25 M | 0.25 M | **3.35 M** |
| W3 (wf_3a77ac5c-b6d): F5 alone (no continuation needed; no spec drafter, per the owner's model) | 1 | 0.36 M | 0.46 M | 0.46 M | **3.81 M** |
| W4 (wf_bb6e90cd-22c): F6 alone (no continuation needed) | 1 | 0.44 M | 0.57 M | 0.57 M | **4.38 M** |
| W5 (wf_7d239677-21a): F7, stopped by the lead's budget guard at the 5 M stop; its uncommitted green work checked and integrated by the lead | 1 | — | 0.66 M | 0.66 M | **5.04 M** |

**The budget is spent: 5.04 M of 5 M.** The 0.04 M over came from W5's agent, which had used more
than the lead's estimate by the time the guard fired.

**3 million passed with W2** (3.10 M at its integration, 2026-11-28); the owner was told then, as
decision 7 asks.

Each agent costs about 83,000 tokens of cache writes before it does anything (its system prompt and
tool definitions), so the stage uses few, larger agents.

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_90de5f43-084 | W1a, first launch | stopped by the lead at once | nothing kept (H moved to `sonnet`) |
| wf_7d239677-21a | W5: F7, brief `f7-wire-check.md` | stopped by the lead (budget, about 37 min); nothing pushed; its working copy checked and integrated by the lead | the relay address the device shows and hands out follows a move (f7-2, `runtime.rs`); the harness's standby with an injectable clock (`Standby::advance_clock`) and read-only board queries; devicectl `close_board` and a clock step for `finish_create` (test-trust). End to end, passing in CI: `wire::snapshot_duty`, `wire::purge_history`, `wire::move_board` (with `follow_address`), `wire::close_board_alone`, `wire::reset_trust_whole` (on a second relay, f7-5). **`wire::compaction_duty` is not in the suite:** it passed in the container (alone and serially) and failed on CI's runner with `engine/clock_unconfirmed`, because the harness's standby clock moves in real time while the devices' manual clocks move only when the test moves them, and on a slower runner the skew of this long test crossed the clock guard; the test is kept as the working paper `docs/sync/status/device/w5-compaction-duty.rs.txt`. The suite runs one test at a time now (`tests/e2e/ci.sh`). 6 findings (f7-1 to f7-6) |
| wf_bb6e90cd-22c | W4: F6, brief `f6-genesis-keystores.md` | done (32 min, 183 tool uses; F6b not needed) | c6a4ea2 + 2d557ce (seal, TT-SAL/taskdeck#52): the genesis form of a snapshot (zero chain, no history, opened against the accepted record of seq 1; its own sealer and opener; `seal.md` §12.2, §20.4, §20.5, §26, SEAL-BLOB-006, new SEAL-BLOB-011; seven vectors), `RegisterFailed` and `Abort` with the engine's code. 1620822 (device): `begin_create` from every source (`ThisFolder`, `Folder`, `CurrentBoard`), the genesis snapshot sealed, kept in `genesis.tdb` and uploaded, the plain files set aside (§18.2), `resume_create` uploading it, `reset_trust` built; `DpapiKeyStore` and `KeychainKeyStore` and `platform_key_store()`. End to end: `genesis::a_board_created_from_this_folder_pairs` (a desk creates from a copy of `fixtures/legacy-main/small`, a laptop pairs, the genesis hash equals `import_check`'s). The key stores were only type-checked here (cross-target clippy with stub headers); CI's Windows and macOS jobs are their first run. 11 findings (f6-1 to f6-11) |
| wf_3a77ac5c-b6d | W3: F5, brief `f5-operations.md` | done (16 min, 103 tool uses; F5b not needed) | e512abd, f6a6859: every operation of §17.8 through the facade (`revoke` with and without replace, `restore_targets`, `restore_to`, `purge_preview`, `purge`, `rules_override`, the move and `follow_address`, `wait_op`, `ops`); the transport's eleven admin requests the engine emits (`register`, by seq, `recovery_register` by seq, `revoke`, `fence`, `door`, `seed`, `seed-tail`, `compact`, `restore_tail`, `purge`), so `device/not_built` is gone; the eleven user actions of §17.7; the platform events; `forget_identity`, `resume_create`, `abandon_create`, `re_pair` with its resubmit (`reset_trust` refused with `device/needs_genesis_snapshot`); devicectl's commands for all of them. End to end: **`revoke_with_three_devices`** (the first epoch rotation with the real seal and core: no fault met), `restore_to_a_point`, `re_pair_after_revoke`. 13 findings (f5-1 to f5-13) |
| wf_87d86263-ec5 | W2-spec: S3, brief `w2-spec.md` | done (9 min, 69 tool uses) | the 18 findings judged (15 spec, 3 none); one commit on `spec/w2` (`device.md`, one sentence of `core.md`, `CHANGES.md`); reviewed by the lead in full, who changed f4-14's text (below) |
| wf_8f4b8538-7f1 | W2: F4, brief `f4-facade.md` | done, integrated (28 min, 124 tool uses; F4b not needed) | 086106d, 0b14ef8: local-only mode (`src/local.rs`: §9.2 loading through `legacy::import` with the quarantines, frozen subscriptions and `device/legacy_unreadable`; §9.3 writing in today's formats and order, a failed write leaving the board unchanged; an empty folder opens empty), every `Published` query of §25 wrapping its core function with the device's zone, `zone()`, `pending_marks()` and `notices()` from the engine; the notes draft (`src/draft.rs`, the six calls, the 30 s flush, the flush at `shutdown`, `draft.tdk`, DEV-FACADE-008, the merge after `core/notes_stale`); `set_waker`, `submit_named`, `release_hold`, `identities()`, the weather place and reminder leads, `import_check`; a join sets the plain files aside; devicectl `snapshot`, `submit_named`, `release_hold`, six draft commands, the manual clock at the host's clock; W1b's two pairing follow-ups. Tests: today's files reproduced for the `empty`, `small` and `archive-10k` fixtures; the §9.3 order by a recording file layer; each query against core under two zones; the snapshot JSON against the 16 `small` fixtures; a two-device e2e test of the synced draft. 18 findings (f4-1 to f4-18) |
| wf_73ca5bc4-3cf | W1b-spec: S2, brief `w1b-spec.md` | done (10 min, 77 tool uses) | the 13 findings judged (11 spec, 1 crate, 1 none); one commit on `spec/w1b` (`device.md`, `CHANGES.md`); `spec-lint` ok; reviewed by the lead in full; two small code follow-ups handed to W2 |
| wf_13a69fd0-1d0 | W1b: F3, brief `f3-first-sync.md` | done, integrated (37 min, 138 tool uses; F3b not needed) | part A (2fa2ab2): the sync thread and its loop (`src/runtime.rs`), the transport on `taskdeck-https` (`src/net/`: ureq, no proxy, no redirects, the §10.2 headers, login, `caps`, `hello`, `read`, `append`, `register`, `revoke`, blobs; answers parsed strictly, classified as §10.6 says; tokens typed and durable before use), the facade's open, shutdown, changes, `wait_for_change`, `submit`, `submit_json`, `view`, `status`, creating a board (`src/create.rs`), devicectl's protocol (`src/ctl.rs`); `one_device_round_trip` passes. Part B (348860c): both pairing roles on the sync thread (`src/pairing.rs`), `SealSealer::join_identity` checking each bundle root against its commitment, the join persisted and started with `Bootstrap::Join`; `first_sync` passes. W1a's follow-ups done (DEV-FILE-012, f2-6, DEV-CTL-003/004 cited). 13 findings (f3-1 to f3-13) |
| wf_8d2bf413-830 | W1a-spec: S1, brief `w1a-spec.md` | done (8 min, 61 tool uses) | the 31 findings judged (21 spec, 6 crate, 4 none, none for the owner); one commit on the local branch `spec/w1a` (`device.md`, `engine.md`, `seal.md`, `CHANGES.md`); `spec-lint` ok. Reviewed by the lead in full |
| wf_94e3dd4d-937 | W1a: H ∥ (F1 → F2), briefs `h-harness.md`, `f1-adapters.md`, `f2-store.md` | done, integrated (43 min, 201 tool uses) | H: the harness (`tests/e2e/harness/`: `Standby`, `Ctl` with typed helpers, Node 22 lookup), the standby smoke test and seven tests of the harness against a Node stand-in device, `tests/e2e/ci.sh`. F1: `CoreMachine`, `SealSealer`, `SealMembership` (`src/adapt/`), the engine in process on them from genesis through an edit, a restart and a second edit, 33 tests. F2: the sealed store (`src/store/`: file layer, data folder and lock, the §6.4 encodings, record JSON, `IdentityStore` with `persist`, `read_log`, `read_base`, `open` with torn and bad tails), `FileKeyStore` and `MemoryKeyStore`, 17 tests and F1's flow from disk. 31 findings (`fit.md` h-1 to h-3, f1-1 to f1-15, f2-1 to f2-13) |

**The lead's gate run of W2** (2026-11-28): `scripts/ci/stage.sh device` passes (79 unit tests;
the e2e suite's 11, the synced notes draft among them), the `test-trust` build (86 tests, clippy),
and the e2e suite twice more. Nothing outside `device`'s paths changed; no `unsafe` beyond
`platform::windows`; no ignored test; `unimplemented!()` 81 left. The lead read the
`userconfig.toml` writer (f4-1): it replaces only the top-level `coordinates` line and keeps every
other line, so today's app keeps its configuration.

**The lead's gate run of W1b** (2026-11-28): `scripts/ci/stage.sh device` passes (61 unit tests;
the e2e suite's 10 tests, `one_device_round_trip` and `first_sync` among them), the `test-trust`
build (65 tests, clippy), and the e2e suite twice more (with the agent's runs: five runs of the whole
suite and ten of `first_sync`, none failing). Nothing outside `device`'s paths changed (no engine,
core, seal, relay, spec or shared file); no `unsafe` beyond `platform::windows`; no ignored test;
`unimplemented!()` 113 left. The lead read the two tests' assertions: after pairing, B holds A's
board bytes and state hash; an edit from each reaches the other and the hashes agree; both restart
and hold the board, both edits in it. The relay's JSON answers go through `serde_json` with a depth
bound (8) and duplicate keys and floats refused, each body read under a byte limit, redirects off.

**The lead's gate run of W1a** (2026-11-28): `scripts/ci/stage.sh device` (51 unit tests; the e2e
target's 8; clippy) and the `test-trust` build (53 tests, clippy) pass; `Cargo.lock` and every path
outside `device`'s are unchanged; no ignored test, no print outside tests; `unimplemented!()` 135 of
the skeleton's 161 left, all in facade methods no task has built. **One defect, fixed by the lead:**
DEV-GEN-001 allows `unsafe` only in the module `platform::windows`; F2 had put the Windows
`MoveFileExW` call in `store/os_files.rs`'s module `platform_windows`. Moved, unchanged, to
`src/platform.rs` (`crate::platform::windows`); its `// SAFETY:` comment was there. The Windows CI
job is its compile check (no Windows target in the container).

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|
| TT-SAL/taskdeck#41 | W1a: adapters, store, harness | closed: its `changes` job failed (`reads.sh`: a change under `tests/e2e/` did not mark the areas a change to the crate marks); its work follows in a new pull request after #42 |
| TT-SAL/taskdeck#43 | W1a: adapters, store, harness (the work of #41, after #42) | 93ce6ef |
| TT-SAL/taskdeck#44 | spec: W1a's 31 findings (device, engine, seal; SEAL-FRAME-005 flagged, L7) | 6b870c6 |
| TT-SAL/taskdeck#45 | W1b: the first sync (runtime, transport, create, pairing, devicectl, the two e2e tests); CI green on the three systems, `first_sync` passing in CI's Linux job (Node 24) | 86ce75d |
| TT-SAL/taskdeck#56 | W5: the wire check (snapshot duty, purge, move, reset trust end to end; the relay address follows a move); the compaction test kept as a working paper | cc2aaeb |
| TT-SAL/taskdeck#53 | W4: create board from this folder, `reset_trust`, the DPAPI and Keychain key stores; their tests passing on CI's Windows (`dpapi_round_trips_and_another_entropy_cannot_unwrap_dev_key_003`) and macOS (`the_keychain_store_round_trips_in_a_temporary_keychain_dev_key_004`) runners | df9fc70 |
| TT-SAL/taskdeck#52 | seal: the genesis snapshot of an imported board (f1-5), `RegisterFailed` with the engine's code (f3-10), with the two lines of `pairing.rs` the API change needs (f6-10) | 7945ee6 |
| TT-SAL/taskdeck#51 | W3: operations, the transport's admin requests, user actions, platform events, identity flows; `revoke_with_three_devices` | 2912baf |
| TT-SAL/taskdeck#47 | W2: the facade for `desktop` (local-only mode, the read queries, the notes draft); its merge unblocks wave 3 | fe6a3f5 |
| TT-SAL/taskdeck#48 | spec: W2's 18 findings (`device.md`, `core.md` §15.2) | 8c9d59b |
| TT-SAL/taskdeck#46 | spec: W1b's 13 findings (`device.md`; the pairing runtime's six open points answered) | f495c82 |
| TT-SAL/taskdeck#42 | ci: `tests/e2e/*` marks every area a change to the device crate marks (foundation's paths, a pull request of its own; noted in `foundation.md`); CI green on every job, the engine's 50 seeds included | 4c14329 |

## For `desktop` and `android`: what the facade offers now

After W3 ("device: operations"), in local-only and synced mode:
- **Open and life:** `Device::open` (import report, warnings), `mode`, `shutdown` (flushes the notes
  draft), `identities`, `forget_identity`.
- **Changes:** `set_waker`, `changes`, `wait_for_change`.
- **Edits:** `submit`, `submit_named`, `release_hold`, `submit_json`.
- **Reads:** `view()` and every `Published` method of §25, `zone()`; `status()`, with the engine's
  `Status` in `status().engine` (devices, banners, stops, alarms, operations, last synced, session).
- **Notes:** the six notes-draft calls.
- **Boards and devices:** `begin_create` from every source (`Empty`, `ThisFolder`, `Folder(path)`,
  and `CurrentBoard` in synced mode), `resume_create`, `abandon_create`, `reset_trust` (built, not
  yet run end to end: fit f6-8); `pair_start`, `pair_confirm`, `pair_cancel`, `join`, `join_sas`,
  `re_pair`; `import_check` (its SHA-256 is the genesis board's).
- **Key stores:** `platform_key_store()`: DPAPI on Windows, the login Keychain on macOS, none
  elsewhere (`test-trust` builds may use `FileKeyStore`).
- **Operations:** `revoke` (with or without replace), `restore_targets`, `restore_to`,
  `purge_preview`, `purge`, `rules_override`, `move_board`, `move_status`, `enter_move_code`,
  `follow_address`, `wait_op`, `ops`.
- **Notices and alarms:** `dismiss_notice`, `ack_banner`, `dismiss_alarm`, `confirm_clock`,
  `confirm_rejoin`, `ack_continuity`, `ack_restored_copy`, `ack_based_on_unchecked`,
  `use_this_copy`, `adopt`, `skip`.
- **Platform events:** `set_foreground`, `notify_resume`, `background_sync`, `set_zone`.
- **Settings:** `weather_place`; `set_weather_place`, `set_reminder_leads` (Android only).

End to end on the real core, seal and standby: create, pair, edit both ways, restart, revoke with
three devices, restore to a point, re-pair after a revoke, the synced notes draft, a board created
from a legacy folder and paired, the snapshot duty, purge, the move with
`follow_address`, reset trust (with the new board on another relay: f7-5). Not yet end to end:
`resume_create`, the user actions, `restore_tail`, the compaction duty (its test is a working
paper: the harness's standby clock moves in real time, the devices' manual clocks do not).

Not yet, with the device task that brings each:
- the recovery-key change and every backup call (task 11, after `recovery`);
- the shared and own picture, `set_look_dials` (blobs, task 7);
- ICS and weather fetching (task 6): `weather()` and `picture()` are `None`, the synced overlay is
  empty; `export_legacy`;

Shortcuts: no socket (HTTPS polling, every 30 s while `Live`); a fixed 1 s retry; no request
budget; a re-pair's pending resubmit is held in memory only (a restart between the join and the
report leaves `unsent.tdk` unsent); the device that revokes sees no `DeviceRevoked` banner (the
engine adds banners on the other devices).

## Open, for the rest of the stage

None of these blocks what is merged; each is listed with the fit entry that has its evidence.

- **f1-5 is settled** (TT-SAL/taskdeck#52) and "Create board from this folder" works. `reset_trust`
  passes end to end with the new board on another relay; **on the same relay the old board's devices
  never learn it was closed (f7-5, a protocol question)**. Left from W4:
  local-only edits while a create from this folder runs (f6-9); `resume_create` and the create's
  source (f6-4); the genesis upload resends the whole blob on a retry (f6-3); nothing in the device
  reads a genesis snapshot yet (`open_genesis_snapshot` is for `recovery`'s replay from seq 1).
- **The platform key stores** pass their tests on CI's Windows and macOS runners (#53); they have run
  nowhere else yet.
- **Seal's API** gives the adapter less than the traits need; each workaround is honest and tested:
  `Membership` not `Clone` and without field accessors (f1-1), no opener for one own frame
  (f1-3), no `genesis_membership` (f1-4), no inflated length from `seal_snapshot` (f1-10)
  (`RegisterFailed` with a code, f3-10, is done: #52).
- **The relay's standby:** `startStandby` could take its bound port into its origin (h-1); the
  harness reserves a port and retries meanwhile.
- **The device crate:** the shortcuts of f3-6 (no socket, a fixed 1 s retry instead of the §10.7
  backoff, no request budget, no `MissedRoots`, no blob resume, admin operations other than
  `register` and `revoke`, the rest of devicectl's table); a join's set-aside folder not yet shown
  to the user (f4-14); DEV-GEN-011 and `toml` (f4-1); an I/O error reading a plain file reported as
  `legacy_unreadable` with `invariant` (f4-2: it may deserve a code of its own); a flush whose text
  equals the board's notes leaves the draft until the next open (f4-9, harmless); the 81
  `unimplemented!()` of the facade methods no task has built ("For `desktop` and `android`").
- **The gate file:** `scripts/gates/device.gate`'s row `e2e` needs `--features test-trust`
  (decision L2), in a pull request of its own when the stage's gate is first run.
- **For the owner:** SEAL-FRAME-005 was narrowed to the engine's re-sealing (decision L7); DEV-GEN-001
  read as also letting `unsafe` read the output of the calls it names (decision L8).
- **Engine:** nothing. The real core and seal met no engine fault in this milestone; no change to
  `crates/taskdeck-sync/` was made, so no simulator seed was run for this stage (#42, which touched
  every area, ran the engine job with its 50 default seeds, green).

## What the lead would do next (not started)

In this order, under the owner's model of 2026-11-28 (prototype grade, formats and keys exact):

1. **Fetchers** (plan §6.7 task 6): ICS with its address guard and weather, feeding the overlay and
   `weather()` in both modes; `desktop` drops today's fetch threads once they land.
2. **The shared picture and blobs** (task 7), and the **socket and backoff** of the transport (task
   4) with the end-to-end suite against `wrangler dev` (the Worker has push; the standby does not).
3. **The harness clock**, so `docs/sync/status/device/w5-compaction-duty.rs.txt` can go back into
   `tests/e2e/wire.rs`: a relay clock the test alone drives.
4. **The open protocol and engine questions**, each a small pull request of its own: f7-5 (reset
   trust on the same relay), f7-3 (a follow's candidate dropped), f7-4 (an own frame's seq raising
   the known head), seal's accessors (f1-1, f1-3, f1-4, f1-10).
5. **Backups and the recovery tool's online steps** (task 11) once `recovery` is merged.
6. Then the final hardening stage of the owner's model: the crash suite (task 3), V2's scenarios and
   the hostile proxy (task 10), budgets, the spec consolidation (every "spec text due" above).

## Gate

`bash scripts/gate.sh device` cannot pass during this milestone (the hostile-relay, crash and
fetcher suites, coverage and the skeleton's `unimplemented!()` are later work). What the lead runs
for each pull request: the CI jobs it triggers, read by the lead; `cargo test` and `cargo clippy` of
`taskdeck-device` with and without `test-trust`; `bash tests/e2e/ci.sh`; and `cargo test -p
taskdeck-sync` (with its 50 default seeds) when the engine's crate changes.

## Changes by the desktop session

`desktop` (its status file `docs/sync/status/desktop.md`) changes this stage's paths only in small
pull requests of its own (the owner's decision of 2026-11-28):

- **`export_legacy` and `CreateFlow::import_report`** (desktop's B4, part A): `Device::export_legacy`
  as §18.7 and DEV-EXPORT-001 say, on the sync thread through `Call::ExportLegacy`, from the pending
  view in local-only and synced mode, with `local.rs`'s writers; devicectl's `export_legacy` row; the
  create flow keeps the import's report (`Call::GenesisBoard` returns it beside the bytes), so
  `CreateFlow::import_report` answers. Test: `local_tests::export_legacy_writes_todays_files_that_import_back_dev_export_001`.

## Changes by the android session

`android` (its status file `docs/sync/status/android.md`) changes this stage's paths only in small
commits of their own, noted here (the owner's decision 5 of 2026-11-29 for that stage):

- **The data folder's lock on Android** (a182b47, in TT-SAL/taskdeck#64): Rust's standard library
  has no file locking for `target_os = "android"` (`File::try_lock` answers `Unsupported`), so
  `take_lock` gave `Lock::Unsupported` and every `join` on a phone was refused with
  `device/folder_unlockable` (DEV-LOCK-002). On Android the open `.lock` file is now kept as the
  held lock without an OS lock; the one-writer rule holds through the app's single process
  (`bridge.md` §4.1, BRIDGE-PROC-001) and DEV-THREAD-009. Other platforms are unchanged. Spec text
  due at the consolidation: DEV-LOCK-001's Android exception (android notes lead-3).

## Open questions for the owner

None yet.

## Commands

- Device tests: `cargo test --locked -p taskdeck-device` and again with `--features test-trust`
- Lints: `cargo clippy --locked -p taskdeck-device --all-targets -- -D warnings`, again with
  `--features test-trust`
- End to end: `bash tests/e2e/ci.sh` (needs Node 22)
- CI's steps for this stage: `bash scripts/ci/stage.sh device`
- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a finished workflow: `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`

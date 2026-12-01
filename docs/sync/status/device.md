# Stage `device`: status

**State (2026-11-29): the device runtime complete for daily use on the three apps, prototype
grade; not final.** The session's goal (the owner's decisions of 2026-11-29, below) is reached with
M1 (transport, TT-SAL/taskdeck#69), E1's engine fixes (#70), M2 (the phone's own picture,
TT-SAL/taskdeck#71, merged as 033de28) and M3 (the fetchers, TT-SAL/taskdeck#72, merged as 9d030ae); M4 was
not built (the owner's later message: edge cases later, decision L17). Budget: **2.0 M of 4 M** agent
tokens (ledger). Hardening, backups (after `recovery`) and the edge cases come later; "The report of
2026-11-29" below says what works, what does not, and what the next stages need to know.

**Earlier:** the stage resumed on 2026-11-29 with a new budget (4 M agent tokens).
Lead: the session on branch `claude/nifty-ramanujan-r9ovs2`. The earlier session (branch
`claude/optimistic-lovelace-6z2f55`) stopped at its budget on 2026-11-28 (5.04 M of 5 M) after the
milestone ("device: first sync" TT-SAL/taskdeck#45, "device: facade" #47), operations (#51), the
genesis snapshot and key stores (#52, #53) and the wire check (#56). Waves 3 (`desktop`, `android`)
have built every task on that facade, prototype grade (`desktop.md`, `android.md`). Stage `engine`
is paused before its exit; stage `recovery` has not merged. This file is the stage's memory:
rewritten as things change, not appended to.

## The report of 2026-11-29

**What works, end to end in CI on every merge** (the device crate's e2e suite against
`relay/standby.js`, the socket test against the Worker under `wrangler dev`, the emulator jobs at
API 26 and 36 against a devicectl desk, the desktop's headless flows):
- **Sync among desktops and the phone:** create, pair (the code and the six digits), an edit each
  way, restart, revoke and replace (three devices), restore to a point, re-pair, the notes draft, a
  board created from a legacy folder, the snapshot duty, purge, a move with `follow_address`, reset
  trust (end to end with the new board on another relay; on the same relay by the engine's tests,
  f7-5). The phone pairs with a desk and syncs both ways at API 26 and 36.
- **The transport:** a socket on a relay that pushes (the Worker), HTTPS polling where it does not;
  backoff with full jitter; the request budget of 5,000 a day over every relay request and socket
  message, kept across restarts; Android out of the foreground holds every sync until the app is
  visible or a background job runs (`background_sync`); the timeouts of §10.10; TLS with the
  platform verifier, or `webpki-roots` where the phone asks for bundled roots (below API 34).
- **The phone's own picture** (JPEG only, decoded under limits inside `catch_unwind`, re-encoded,
  never uploaded) and the look dials on every platform; the reminder leads readable.
- **The fetchers:** ICS (the address guard with every resolved address checked and the connection
  pinned, redirects followed by hand and checked again, no `Referer` or cookies, the size and parse
  limits, errors that never hold the URL, a panicking feed quarantined, the cached body for `304`)
  and Open-Meteo weather, in local-only and synced mode. The desktop reads both from the runtime;
  its own fetch threads, `src/ics.rs` and `reqwest` are gone. The phone follows from the facade.
- **Key stores:** DPAPI and the login Keychain (tested on CI's Windows and macOS runners), the
  Android Keystore (stage `android`).

**What does not work yet, or was not built:**
- **Backups** (nightly files, monthly segments), **the recovery tool's online steps** and **the
  recovery-key change** (plan §6.7 task 11): stage `recovery` has not merged (L13). The desktop's
  rows say "not available yet".
- **Left for later by the owner's rule** (L17): M4's items (the harness clock and the compaction
  duty's e2e test; reset trust on the same relay end to end; the re-pair's resubmit across a restart
  in the seconds before its report; showing the folder a join or a create set the plain files aside
  in; local-only edits while a create from this folder runs); the simulator seeds
  5629730191618204898 and 11128315989682063640 (engine open items, `engine.md`); f7-6's extra
  `Evidence` stop after a close onto another relay (L15).
- **Known limits, in `fit.md`:** the engine fault t1-2 (a pushed `DeviceAdded` before the HTTPS
  `register` answer), worked around in the device; DNS lookups without a deadline of their own
  (t1-8, x1-3); a `shutdown` may wait for an ICS fetch in flight (up to 20 s, §17.2 says 10 s);
  §10.3 case 4 (a login at every `Connect` while revoked, for a reinstatement) not built; devicectl
  has no `--trust-pem`; tungstenite's frame masks come from `rand` (t1-6, DEV-GEN-003 needs the
  exception in its text); the page's "Use the desk's picture" button and `bridge.md` §6.4.4 still
  speak of a shared picture (p1-1, p1-2).
- **Not run outside CI:** nothing of this has met a real relay, phone, Windows or Mac machine; the
  owner's rehearsal (plan §1.4) is the first real run.

**For the next stages:** the rehearsal needs stage `release`'s runbook and a relay of the owner's
own (the device speaks to the Worker, tested under `wrangler dev`). Stage `recovery`, once merged,
unblocks task 11 here. The hardening stage finds every deferred item above, the spec text due at the
consolidation (`fit.md`; android's and desktop's notes), and the flags for the owner (L7, L8, and
DEV-GEN-003's masks).

**Cost:** 2.0 M of the 4 M budget (W6 0.90 M, W7 0.52 M, W8 0.56 M; ledger below).

## How this stage is run (the owner's decisions of 2026-11-29)

These override SYNC_PLAN.md and the earlier decisions below (2026-11-27 and 2026-11-28) where they
differ; everything else of plan §3 holds.

**Goal:** the device runtime complete for daily use on all three apps, so that the owner's
rehearsal is worth running, prototype grade. Hardening comes in a later stage.

**A feature removed by the owner (plan §3.5): the board's shared picture.**
- Each desktop keeps its own background, as today; the phone keeps only its own picture
  (`device.md` §14.3).
- Neither §14.1 nor §14.2 is built. The facade's `set_shared_picture` and `clear_shared_picture`
  are removed, with their spec text (a cross-crate API). The device ignores the engine's
  `ReuploadPicture`.
- `core`'s `set_picture` and `seal`'s picture blob stay in place, unused.
- Desktop's "not available yet" upload row is removed (a small change in `desktop`'s paths).
- The page's "Use the desk's picture" button now only removes the phone's own picture. Its words are
  left for the consolidation (`bridge.md` §8 governs them); logged in `fit.md`.

1. **Done properly:** anything costly to reverse or security-critical:
   - the fetchers' handling of untrusted input: size and parse limits on ICS; the address guard
     (private, loopback and link-local addresses refused; redirects followed by hand, each hop
     checked again); no `Referer` and no cookies; errors that never contain a URL (subscription URLs
     are credentials);
   - the phone's own picture: JPEG only, decoded under limits inside `catch_unwind`, re-encoded,
     never uploaded (DEV-PIC-005);
   - TLS: bundled roots through `webpki-roots` where `bridge.md` §12.6 asks for them (Android below
     API 34), the platform verifier otherwise, never test-trust in a release build;
   - backoff with jitter and the request budgets of §10.7 and §10.8, so that no device, however it
     misbehaves, can use up the relay's free plan;
   - the socket's authentication; wire and on-disk formats.
   Plan §3.4 holds in full.
2. **Everything else: build until it works end to end.** The agents' check is one test per flow in
   `tests/e2e` against `relay/standby.js`, and the Worker under `wrangler dev` in CI for the socket.
   No separate verify, security or exit-review agents, no clause-coverage chasing, no new checker
   scripts, no budgets.
3. **Order.** The lead cuts the milestones; one writer at a time in a crate.
   - a. The engine's failing simulator seed 5629730191618204898 (`android.md`, "Needed from other
     stages", with the command that reproduces it), beside b, since it is another crate. If the
     engine is wrong: a fix in a small pull request of its own in `crates/taskdeck-sync`, with the
     simulator's seeds green. **If the invariant is wrong: stop and ask the owner.**
   - b. The transport (plan §6.7 task 4): backoff, budgets, foreground and background (§10.7 to
     §10.9), and the socket. Then `TrustRoots::Bundled` with `webpki-roots` (android notes lead-1).
   - c. The phone's own picture and `set_look_dials` (§14.3, §17.12), and the android rows that call
     them (android j1-2, a small change in `android`'s paths).
   - d. The fetchers (task 6): ICS and weather, feeding the overlay and `weather()` in both modes.
   - e. The fetchers wired into the apps, each a small change in that stage's paths: `desktop` drops
     today's fetch threads (its D5); the phone's weather and calendars follow from the facade.
   - f. The harness clock, so `w5-compaction-duty` goes back into the suite. Then f7-5 (a protocol
     question: the spec changes if the fix needs it), f7-3 and f7-4, and the shortcuts of "Open"
     that can lose or hide user data (the re-pair resubmit held only in memory; f4-14).
   - g. Task 11 (backups) only if stage `recovery` has merged; otherwise it is listed.
4. **A change in another stage's paths:** a commit of its own, its subject naming that area, noted
   in both status files. Anything larger: listed here and told to the owner.
5. **Specs:** findings are logged in `docs/sync/status/device/fit.md`; spec text changes only for a
   format, protocol, crypto rule or cross-crate API.
6. **One pull request per milestone;** a small CI or shared-file change may ride in the pull request
   that needs it. The lead merges it when `gate` is green. Every device change also runs `android`'s
   emulator jobs, the phone's pairing test against a devicectl desk among them; the lead reads them.
7. **Agents:** one builder per milestone (`opus`, `high`), a continuation agent only if it stops;
   `sonnet` (`high`) for mechanical work; never `max`. Stage `android`'s practices (its D3 to D5):
   the next milestone's builder works in a worktree while the last pull request is in CI; builders
   run long builds in the background and read logs through `tail`; the lead fixes small CI failures
   itself; after a squash merge, `day-planner` is merged back into the branch instead of rewriting
   it. Other sessions (`recovery`, `release`) may be running: `day-planner` is merged before each
   workflow.
8. **Budget: 4 million agent tokens**, booked by decision L5. At 3 million the owner is told where
   the stage is; at 4 million the stage stops and reports what works, what does not, and what it
   cost.

The lead asks the owner only about what plan §3.5 lists; otherwise it decides, records the decision
here, and keeps going.

**The owner, 2026-11-29, a later message (it narrows the order above):** "If it isn't something that
affects a major architectural thing in the sense it would be very expensive to do over later, and
it doesn't need to be handled for taskdeck to be built into the first full release, I say that edge
cases and minor things can just be ignored. My aim is to get taskdeck into a state where it is
capable of normal operation (windows, macos, android sync together and have the features and
security I need) ASAP with as few tokens used as possible, and to then do more work on it later to
for example catch all the edge cases." Decision L17 says what it changed.

## The plan of work (2026-11-29)

Briefs: `docs/sync/status/device/briefs/` (rules common to all in its `README.md`, rewritten for this
session). Milestones in this order, each one pull request merged on a green `gate`; one writer at a
time in a crate. Each builder works in a worktree of its own (`/home/user/taskdeck-<id>`, local
branch `device-<id>`) and never pushes; the lead pushes (decision L11).

| Milestone | Owner's item | Agent | What | Check | Pull request |
|---|---|---|---|---|---|
| E1 | a, and the engine half of f | E1 (`opus`, `high`), beside M1 | part A: seed 5629730191618204898 diagnosed; an engine fault fixed with a regression test and the default seeds green; an invariant at fault reported to the owner, nothing changed. Part B: f7-3 (a follow's candidate tried again), f7-4 (an own frame's seq raises the known head), f7-5 (a close told from a move on the same relay; `engine.md` §28.7), f7-6 if it falls out | the simulator's seeds and the engine's own tests | "engine: …", one per part, each of its own |
| E1a | a (the owner's answer to Q1, L14) | E1a (`opus`, `high`), after E1 | the simulated user starts a sleeping identity and exports its unsent edits before a re-pair; the seed as a regression file | the simulator's seeds and regressions | "engine: …", of its own |
| M1 | b | T1 (`opus`, `high`) | §10.7 backoff, §10.8 budget, §10.9 foreground and background, §10.10 timeouts, the socket; `TrustRoots::Bundled` (`webpki-roots`; the root `Cargo.toml` and `Cargo.lock` ride along) | e2e: an edit pushed over the socket on the Worker under `wrangler dev`; a reconnect after an outage and a background run on the standby | "device: transport" |
| M2 | c, with android s3-2 | P1 (`opus`, `high`), beside M1's CI | the phone's own picture and the look dials (§14.3, §17.12); the reminder leads readable (android s3-2); `set_shared_picture` and `clear_shared_picture` removed with their spec text, `ReuploadPicture` ignored; android's rows (`android:` commit); desktop's upload row (`desktop:` commit) | e2e: an Android-platform devicectl sets, restarts with and clears its own picture; the desk never receives it | "device: the phone's own picture" |
| M3 | d, e | X1 (`opus`, `high`) | §13's fetchers in both modes; `desktop` drops its fetch threads (`desktop:` commit); the phone follows from the facade | e2e against a loopback feed and weather server: events reach the overlay and the report `weather()`; redirects, a private address and an oversized body refused | "device: fetchers" |
| ~~M4~~ (not built: decision L17) | f | — | the harness clock and `wire::compaction_duty` back; reset trust on the same relay end to end (after E1's part B); the re-pair resubmit made durable; a join's and a create's set-aside folder shown (f4-14; desktop notes b2-3, b4-3); local-only edits during a create from this folder (f6-9) | e2e, one per flow | "device: the open items" |
| — | g | — | task 11 listed, not built: `recovery` has not merged | | |

## How this stage was run before (the owner's decisions of 2026-11-27)

These overrode SYNC_PLAN.md where they differed; the decisions of 2026-11-29 above override them.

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

## The plan of work of 2026-11-27 and 28 (done or superseded)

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

Decisions of the session of 2026-11-29 (L9 on); the earlier ones (L1 to L8) follow.

- **L9. The engine's agent E1 also takes the engine half of item f** (f7-3, f7-4, f7-5, f7-6 are
  engine behaviour, `engine.md` §12.2, §28), beside M1 and M2, because it is another crate and the
  second agent slot would otherwise sit idle; its e2e tests (reset trust on the same relay) come in
  M4, after its pull request merges. Part A (the seed) goes up as soon as it is committed, as a pull
  request of its own; part B is a second one.
- **L10. Items d and e are one milestone (M3), one builder:** the builder who wrote the fetchers
  knows their API best, and `desktop`'s change (dropping its fetch threads) is a commit of its own in
  that pull request. Item c takes android's note s3-2 (the reminder leads cannot be read back, a
  device gap the owner named in the reading list) beside j1-2: both are rows of the phone's
  settings.
- **L11. Every builder works in a worktree and never pushes; the lead pushes** (android D3, D5): the
  session has one branch, so a pull request "of its own" (the engine's) must be the branch's only
  commits when it goes up. The lead pushes a worktree's commits when their pull request is next,
  after merging `day-planner` into that branch. The risk, work held only in the container while it
  waits, is accepted as `android` accepted it.
- **L12. The owner's decisions and this plan went up first, alone** (a status-only pull request
  needs no CI job but `changes` and `gate`), so that a reclaimed container loses nothing of them.
- **L13. Task 11 (backups) is listed, not built:** stage `recovery` has not merged (it has no status
  file; `crates/taskdeck-backup` is the skeleton), as the owner's item g says.
- **L14. Seed 5629730191618204898: the simulated user is fixed (the owner's answer to Q1).** E1
  found the engine right and the simulator's `begin_repair` wrong (it retires a sleeping identity
  without exporting its unsent edits, which no real device can do). The owner chose the fix in the
  simulator: the simulated user starts a sleeping identity and exports its unsent edits before
  retiring it, the seed becomes a regression file, the invariant is unchanged. This is the one
  change to `src/sim/` the engine stage's rule allows here, by the owner's word. It is agent E1a's
  (milestone E1, item a): a small pull request of its own in `crates/taskdeck-sync`, started when E1
  stops writing in that crate (one writer at a time in a crate).
- **L15. f7-6's narrowing of ENG-SESS-007 withdrawn; f7-6 open.** E1 fixed f7-6 (an `Evidence`
  stop beside `Closed` after following a close onto another relay) by counting, on a board that
  followed a `Fence`, only acknowledgements above the `Fence`'s seq. That also drops the
  `relay_behind` alarm when a move's new relay later refuses as `unauthorized` a device that logged
  in there and holds only acknowledgements from before the move: a relay that lost a seeded board,
  where the old rule rightly alarms. Narrowing when a MUST's alarm fires is the owner's (plan §3.5),
  and f7-6 was not on the owner's list (the brief made it optional), so the lead reverted that hunk,
  its test lines and its spec text (e121576), keeping f7-3, f7-4 and f7-5. The usual reset trust
  (the same relay, ENG-OPS-014) raises no alarm without it; a close onto another relay still shows
  the extra `Evidence` stop (cosmetic; `fit.md` e1-4 says what a sound fix needs).
- **L17. Edge cases and minor things are left for later (the owner's later message of 2026-11-29).**
  What it changed:
  - **Q2 closed, the seed left open:** seed 5629730191618204898 is an edge case of the simulator (a
    revocation seen only on a fork, a sleeping device, a re-pair). E1a's fix (c101d77, on the local
    branch `device-e1a`, not put up) is recorded for later: in `begin_repair`
    (`crates/taskdeck-sync/src/sim/world/load.rs`), an identity whose process is not running is
    started (`start_proc`, its machine awake for that call), then `ExportUnsent`, `stop_proc` and the
    retirement as before; and invariant 3 (`src/sim/check.rs`) would need the outcome of Q2's option
    1 for the seed to pass.
  - **M4 not built.** Each item is an edge case or test infrastructure, none needed for normal
    operation: the harness clock and `wire::compaction_duty` in CI (the duty is built and passed in
    the container; its e2e test stays a working paper); reset trust on the same relay end to end (the
    engine's own tests cover f7-5); the re-pair's resubmit surviving a restart in the seconds between
    its join and its report; f4-14's display of a join's or a create's set-aside folder (a one-time
    event, the folder is kept, the runbooks can name it); f6-9 (the desktop's screens hold edits while
    a create from this folder runs). They stay in "Open" for the later stage.
  - **Kept:** E1's part B (TT-SAL/taskdeck#70): f7-5 makes reset trust, the answer to a compromised
    device, work in its usual case (the same relay). M2 and M3: the phone's own picture, and the
    fetchers the desktop and the phone need for their calendars and weather.
  - After M3 the stage stops and reports.
- **L16. M1 goes up before E1's part B**, because the device milestones M2 to M4 build on it; part B
  follows, then E1a. Each is a pull request of its own, merged on a green `gate`.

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

### The budget of 2026-11-29: 4 M

Booked by decision L5. At 3 M the owner is told where the stage is; at 4 M it stops.

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W6 (wf_bb6b9b8d-261): E1 0.37 M ∥ T1 0.52 M (cache writes 0.67 M), no continuation | 2 | 0.67 M | 0.90 M | 0.90 M | 0.90 M |
| W7 (wf_73faca01-3bc): P1 0.34 M ∥ E1a 0.18 M (cache writes 0.41 M), no continuation | 2 | 0.46 M | 0.52 M | 0.52 M | 1.42 M |
| W8 (wf_ea8af052-ee1): X1 alone (cache writes 0.39 M), no continuation | 1 | 0.45 M | 0.56 M | 0.56 M | **1.98 M** |

### The earlier budget (2026-11-27 and 28): 5 M, spent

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

### Of 2026-11-29

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_ea8af052-ee1 | W8: X1 (brief `m3-fetchers.md`, worktree `taskdeck-m3` on M2's commits), beside the CI of #69, #70 and #71 | done (35 min, 188 tool uses; no continuation) | 721900c, ef6f81f (device: `src/fetch/` with the address guard of §13.1.4, ICS and weather, `src/fetchers.rs` on the calendars and weather threads, both modes; `device/ics_parse` for a body the parser refuses, §13.1.2 and §21; devicectl's `overlay`, `weather`, `set_weather_place` and the run options `--resolve`, `--weather-origin`, `--ics-panic`, §19); 9a024bf (desktop: the calendars and the weather from the runtime, today's fetch threads, `src/ics.rs` and `reqwest` dropped; `Cargo.lock` loses 30 packages, gains none); e2e `fetchers::a_feed_on_the_desk_and_the_laptop`, `three_redirects_and_not_four`, `private_addresses_and_secret_urls`, `oversized_bodies_are_refused`, `the_weather_and_a_failed_round`; 17 unit tests; findings x1-1 to x1-6. Its gate in the worktree: the device crate both ways, the e2e suite's 29, `taskdeck-android`, the desktop's library tests (195 and 179) and headless flows (8). The root package's own clippy with `-D warnings` fails before and after on lints in files M3 does not touch (not a CI step) |
| wf_73faca01-3bc | W7: P1 (brief `m2-own-picture.md`, worktree `taskdeck-m2` on M1) ∥ E1a (brief `e1a-simulated-repair.md`, worktree `taskdeck-e1a` from day-planner) | done (22 min, 199 tool uses; no continuation) | **P1:** 1a34284 (device: the phone's own picture of §14.3 on the `taskdeck-picture` thread under `catch_unwind`, JPEG only, re-encoded, `own-picture.tdk`; `set_look_dials`; `reminder_leads()` and `DeviceStatus.reminder_leads`; `set_shared_picture` and `clear_shared_picture` removed, `ReuploadPicture` ignored; spec text: `device.md` §6.1, §8.4, §14, §17.5, §17.12, §19.2, §22, §25, DEV-PIC-001 to 004 withdrawn, `bridge.md` §6.6 and §7.4, `README.md`'s requirement map, `CHANGES.md`), 85c3d56 (desktop: the "Shared picture" row of "not available yet" dropped), cf61b51 (android: the picture rows call the facade, the Devices screen shows the reminder leads); e2e `picture::own_picture_on_the_phone`; 9 unit tests; findings p1-1 to p1-8 (the page's words and §6.4.4's still promise a shared picture: p1-1, p1-2). **E1a:** c101d77 (the simulated user's `begin_repair` starts a sleeping identity and exports its unsent edits before retiring it; unit test `a_re_pair_exports_a_sleeping_identitys_unsent_edits`, failing without the fix); the seed still fails: invariant 3 has no outcome for an edit exported and resubmitted under a new entry id after a revocation seen only on a fork (question Q2); the regression file is kept in the scratchpad until the owner rules |
| wf_bb6b9b8d-261 | W6: E1 (brief `e1-engine.md`, worktree `taskdeck-e1`) ∥ T1 (brief `m1-transport.md`, worktree `taskdeck-m1`) | done (31 min, 285 tool uses; no continuation) | **E1:** part A, the seed traced to the simulator's `begin_repair` (Q1, L14; nothing changed); part B, e1c7a0d (f7-3: while a follow lasts every `Connect` goes to the candidate, a `Start` reopens it; a decision, fit e1-2), 46c312d (f7-4: an own frame's seq above the known head reads at once, ENG-RECV-008, `engine.md` §12.2), c9c8a66 (f7-5: a welcome at the `Fence`'s relay showing this board fenced by that very `Fence` is stop `Closed` with `RePair`, no alarm, ENG-OPS-014, §28.7; no format change), its f7-6 part withdrawn by the lead (e121576, L15). Seeds: the default 50 at each commit, bases 1 and 2026112900, all green; another older failing seed met and named (fit e1-3). **T1:** 3c97bff: the backoff of §10.7 (full jitter through `OsEntropy`, seeded only under `test-trust`); the request budget of §10.8 in one gate every relay request passes (`net/link.rs`), written to `device.tdk`'s `requests`, carried from before an identity exists (t1-1); §10.9 (Android held out of the foreground, `background_sync` over HTTPS only); §10.10's timeouts; the socket (`net/socket.rs`, `taskdeck-net`, over the device's rustls, the token only in the upgrade's `Authorization`, `Sec-WebSocket-Key` through `OsEntropy`); `TrustRoots::Bundled` from `webpki-roots` 1.0.12 for HTTPS and the socket (`net/tls.rs`); e2e `transport::socket_push_on_the_worker` (the Worker under `wrangler dev`, `tests/e2e/harness/worker.rs`), `transport::reconnect_after_an_outage`, `transport::background_run_on_android`; 16 unit tests. Its gate in the worktree: 99 and 108 device tests, the e2e suite's 23 in 54 s, clippy both ways, `taskdeck-android` 35 tests and clippy, `task_deck` checked. 13 findings (t1-1 to t1-13), among them an engine fault worked around (t1-2: a push of the `register`'s `DeviceAdded` before the HTTPS answer loses `PairRegistered`; the socket holds its events while an admin request is out) |

### Of 2026-11-27 and 28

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
| TT-SAL/taskdeck#72 | M3, "device: fetchers": §13 in both modes; the desktop on them (`desktop:` 9a024bf, `reqwest` dropped); the stage's report of 2026-11-29. CI green at the first run: the engine's seeds on three systems, the e2e suite's 29 (the five fetcher flows among them), both emulators (27 and 24 instrumented tests, the phone's pairing flow) | 9d030ae |
| TT-SAL/taskdeck#71 | M2, "device: the phone's own picture": §14.3 and the look dials, the reminder leads readable, the shared picture removed with its spec text; the `android:` and `desktop:` commits (below, "Changes in other stages' paths") | | 033de28 |
| TT-SAL/taskdeck#70 | E1's part B: f7-3, f7-4, f7-5 in the engine (f7-6's part withdrawn, L15); `engine.md` §12.2 (ENG-RECV-008), §28.7 (ENG-OPS-014). CI green at its third run (two cancelled by status pushes): the engine's seeds on three systems, both emulators (24 and 27 instrumented tests, the phone's pairing flow) | 8689e35 |
| TT-SAL/taskdeck#69 | M1, "device: transport": backoff, the request budget, foreground and background, the socket, `TrustRoots::Bundled` (`webpki-roots`, one line in `Cargo.lock`). CI green on every job at the second run (the first was cancelled by a status push): the device job's e2e suite of 23 with `transport::socket_push_on_the_worker` on wrangler 4.166.0; the emulators at API 36 (27 instrumented tests; pair, an edit each way, the harness on the paired board, revoke) and API 26 (24; the same flow without the harness). The push run's engine job met seed 11128315989682063640 (not this pull request's: noted on #69) | 657e5de |
| TT-SAL/taskdeck#68 | the briefs of M2 to M4 (status only) | c2aabfb |
| TT-SAL/taskdeck#67 | the owner's decisions of 2026-11-29 and the plan of work (status only) | 24fee89 |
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

**From M2 ("device: the phone's own picture", 2026-11-29):** `set_own_picture`, `clear_own_picture`
(Android, synced mode; JPEG only, decoded under limits inside `catch_unwind` on the
`taskdeck-picture` thread, re-encoded, kept in `own-picture.tdk`, never uploaded), `set_look_dials`
on every platform, `Published::picture()` the phone's own look or none, `reminder_leads()` and
`DeviceStatus.reminder_leads`. Removed by the owner: `set_shared_picture`, `clear_shared_picture`;
`ReuploadPicture` is ignored.

**From M1 ("device: transport", 2026-11-29):** a socket on a relay that pushes (the Worker), in the
foreground, HTTPS polling on the standby; the backoff of §10.7 and the request budget of §10.8
(`status().requests_today`, `socket_open` are real); on Android the foreground starts false and
every sync is held until `set_foreground(true)` or `background_sync` (the phone's `MainActivity`
and the e2e steps already call it), flows (create, pairing, re-pair) excepted (t1-4);
`TrustRoots::Bundled` verifies with `webpki-roots`. Not built: §10.3 case 4 (a login at every
`Connect` while stopped `Revoked`), devicectl `--trust-pem`.

Shortcuts left: a re-pair's pending resubmit is held in memory only (a restart between the join and the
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

## What the earlier lead would have done next (superseded by the plan of 2026-11-29)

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

## Changes in other stages' paths (this session)

Each a commit of its own, its subject naming the area, noted in that stage's status file too:
- **`desktop:` 85c3d56** (in M2's pull request): the "Shared picture" row of "not available yet"
  dropped (`src/deck_sync.rs`): the owner removed the shared picture. Noted in `desktop.md`.
- **`android:` cf61b51** (in M2's pull request): the picture rows call the facade, `/bg-<id>.jpg`
  serves the shown look, the Devices screen shows the reminder leads (android notes j1-2, s3-2).
  Noted in `android.md`.
- **`engine:` TT-SAL/taskdeck#70** (E1's part B), a pull request of its own. Noted in `engine.md`.
- **`desktop:` 9a024bf** (in M3's pull request): the calendars and the weather from the device
  runtime; today's fetch threads (`subscriptions::Feeds`, `weather::get_weather`), `src/ics.rs` and
  the root package's `reqwest` dropped; the desktop's own background stays. Noted in `desktop.md`
  (its decision D5 is done).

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

## Changes by the hardening session

- **#82 (`docs/sync/status/hardening.md` H11, builder O and the lead):** 73c5cc1 (`background_sync`
  returns `synced` only on a sync confirmed during the run, §10.9), 47f6b7d (e2e: the live-session
  run ends the desk's naming hold).
- **H4 (builder B1, the lead):** 0bd6717 (`store::write_legacy_files` writes a restored board as a
  local-only folder, §25), 123815f (e2e: the live-session run makes its stale head again when the
  phone caught up by itself).
- **H5 (builder B2):** 7afae5c (backups from any awake desktop, §15.1 to §15.7, and devicectl's backup
  commands), 83d49ab (e2e backups: the relay's skew measured anew before composing), a757e2d (spec).
- **H6 (builder B3):** f7772ea (`RecoveryLink` over the transport, a revoked device's login at every
  `Connect`, the recovery-key change), 927f506 (the login's missed roots; e2e of the change, top-up,
  reinstate, the truncated top-up, fence), 03826d4, 25e2302 (spec).
- **H7 (builder O, the lead):** 850ec20 (a re-pair's resubmit durable, resumed at `open` exactly once),
  a60ca2e (the set-aside folder named in `status()` until `ack_set_aside`), 9649bf2
  (`device/create_in_progress`), 8ae1716 (a create's source durable), 755ecbb (`old_relay_gone()`),
  26e05b9 and 083982a (`userconfig.toml` read as TOML), 92037d4 (the last sync's time kept in
  `device.tdk`), f7b0a1c (spec); the lead's single copy of the live-session e2e test.
- **#86 (the lead, eaa5185):** e2e: `backup_until` steps the clocks past 03:00 and asks `backup_now`
  again (a day's step that ended before §15.2's 03:00 left the wait at 01:27); `wire.rs` gains
  `try_drive` and `try_drive_on`.
- **#87 (the lead, 02c4d8a):** e2e: the backup drill passes more days until the newest base has its
  segment (its layout hung on the beats and the month boundaries); the backups tests' first submit
  of a batch retries the clock guard (`submit_settled`, b2-6); H7's genesis test reads both boards
  again until their state hashes agree at one head.
- **s3-2 (the lead):** a nightly day recorded while the clock ran ahead is due again, and
  `backup_stale` fires for a last good nightly more than 25 hours in the future; S3's e2e
  reproduction kept as `tests/e2e/backup_clock.rs`.
- **H9 (builder F, the lead):** the spec text due from this stage written into `device.md` and
  `engine.md` (`CHANGES.md`'s rows of 2026-11-30); not written, and why, in `hardening.md`'s report.
- **H10 (builder R):** the release key's fingerprint on the recovery sheet, from the build.
- **H17-S M2 (`hardening.md`, builder S):** `adapt/seal_sealer.rs` drops a missed wrap that does not
  open at its rotation in `classify` instead of the commitment halt (ENG-EPOCH-006).

## Open questions for the owner

- **Q2 (2026-11-29, item a), closed by the owner's later message of 2026-11-29 (edge cases are left
  for later; decision L17): the seed stays open, E1a's fix is not put up.** What was asked:
  **invariant 3 needs an outcome for a re-pair's resubmitted edit.** E1a built the fix the owner chose in Q1 (c101d77, held on `device-e1a`): the
  simulated user starts a sleeping identity and exports its unsent edits before retiring it; the
  trace now shows the export, and the replacing device resubmits it and the relay accepts it once.
  The seed still fails: invariant 3 tracks the old entry id, the resubmitted command has a new one,
  the device was revoked only on a fork (so not "revoked" in the reference log), and the outcome
  "retired while cut off" (the owner's decision of 2026-11-25, task D7) needs at least one relay
  acknowledgement, which this held entry never had (`src/sim/check.rs`, near line 1208; fit e1a-1).
  Options: **(1, recommended)** invariant 3 gains the outcome "its device was retired after a
  `ReplaceReady` that named it, its unsent command was exported and resubmitted by the replacing
  device, and the reference log holds that command once": the check still proves the edit arrived
  exactly once; then the simulator fix, the new outcome and the seed's regression file go up as one
  small engine pull request. (2) A device retired after a `ReplaceReady` counts as revoked for this
  invariant (simpler, but it no longer checks that the edit arrived). (3) Leave the seed open; the
  simulator fix may go up alone, without a regression file.

- **Told to the owner (2026-11-29): another failing simulator seed, the engine's open item.** The
  push run of TT-SAL/taskdeck#69 (M1, whose `Cargo.lock` change runs every area) failed `Stage
  engine · ubuntu-latest` on `gate` 11128315989682063640 (base 11128315989682063624, the commit's
  id): invariant 3 for devices 0 and 2 ("accepted 0 times and not held or refused … no relay
  acknowledged it"). M1 changes nothing in `crates/taskdeck-sync/`; the lead reproduced the same
  failure on day-planner's engine. By decision 1 of 2026-11-27 it is not chased and nothing is pushed
  for new seeds (noted on #69); it is listed in `engine.md`'s open items with the others.

- **Q1 (2026-11-29, item a), answered by the owner on 2026-11-29: "go with 1, the recommended
  option"** (decision L14): the simulated user is fixed, the invariant stays. What was asked:
  **seed 5629730191618204898 is the simulator's, not the engine's.** E1 reproduced it and traced it (`fit.md` e1-1): device 0 enqueues an edit under the
  naming hold (ENG-HOLD-001), sleeps 23 s later with the held record durable in its outbox (ENG-HOLD-004);
  on a relay fork, device 2 revokes it with replace and the engine emits `ReplaceReady` (§28.5 step
  3); then the simulated user's `begin_repair` (`crates/taskdeck-sync/src/sim/world/load.rs`, near
  line 337) retires identity 0 and re-pairs the machine, but sends `ExportUnsent` only while the
  identity's process runs (`if self.idents[o].proc.is_some()`), so the sleeping identity's unsent
  edit is stranded. The lead checked that code. A real device cannot do this: `re_pair` is a facade
  call on the running app, which exports first (`device.md` §18.4, `engine.md` §24.5 step 1). The
  engine follows the spec at every step. Readings: the simulator's world is wrong (E1's verdict and
  the lead's), or invariant 2's "retired while cut off" outcome is read too narrowly for an entry no
  relay acknowledged. By the owner's rule nothing was changed. **Recommended:** a small pull request
  of its own in `crates/taskdeck-sync` that makes the simulated user start a sleeping identity and
  export its unsent edits before retiring it, with the seed as a regression file and the default
  seeds green; the invariant unchanged.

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

- **H17 (builder E2, 2026-11-30), changes from the second outsider review in this stage's paths:** the Android build verifies with the bundled roots and links no platform verifier (H3); the feed parse runs under a 10 s deadline and the quit flag (`device/ics_parse_time`, L5), the name lookup under the fetch's deadline (low 28), the address guard reads the SIIT form (low 25), the calendars round is split for its tests (M5); `RecoveryLink::read_token` takes an epoch cap (L3), and the recovery e2e expects `device/recovery_token` for an old backup of a board whose epoch moved on. Details: `hardening.md`, H17-E, builder E2.

- **H20 (builder, 2026-12-01), `create.rs`, `lib.rs`:** `begin_create` refuses a cloud-synced data folder at §18.1 step 1 (`device/cloud_folder`), before any request to the relay and before the recovery sheet; until now only `persist` refused it, at the end, after the owner had printed the sheet (device.md §18.1 step 1 lists it among `begin_create`'s checks). `Inner` carries the `cloud` flag. Test: `a_create_in_a_cloud_folder_is_refused_before_any_request` (`local_tests.rs`). Item cut-F-3.
- **2026-11-30, by stage `hardening` (builder H18, N2): `crates/taskdeck-device/src/recovery_online.rs`,
  `crates/taskdeck-recover` and `tests/e2e/recovery.rs`.** `RecoveryLink::read_token` takes
  `accept_read_epoch: Option<u32>` (device.md §15.8 step 1, §25): the strict cap stays, and the relay's
  own `read_epoch` above it is signed once when the user passes exactly that value as
  `--accept-read-epoch`. The recovery crate has no status file of its own; its line is here.
- **2026-11-30, by stage `hardening` (builder H18, N7): `crates/taskdeck-device/src/fetch/ics.rs` (tests).** The hostile-rules timing
  test accepts a finished parse or a stop by the deadline and bounds the time by the deadline plus 22 s, instead of 10 s for an 8 s deadline.
- **2026-11-30, by stage `hardening` (builder H18, N8): `crates/taskdeck-device/src/adapt/seal_sealer/tests.rs`.** A unit test of the
  adapter's missed-wrap branch in `classify` (a second device, revoked by a rotation, holding a wrap that does not open).

- **H21-B (builder, 2026-12-01), `create.rs`, `runtime.rs`, `flows.rs`, `lib.rs`, and `docs/sync/spec/device.md`:** a new read call `create_pending()` (`sync/pending.tds` exists, published with the view), and `begin_create` from local-only mode refuses with `device/create_pending` while a create waits for `resume_create` or `abandon_create` (DEV-CREATE-008, §18.1 step 1), before any request and before the sheet; until now a second Create printed another sheet and failed at step 7. Test: `a_pending_create_refuses_a_new_create_until_it_is_abandoned` (`local_tests.rs`). The desktop's **Finish creating** and **Abandon** use it. Details: `hardening.md`, H21-B.

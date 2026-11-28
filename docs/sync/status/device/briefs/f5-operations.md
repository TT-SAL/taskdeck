# F5: the operations, the user actions and the platform events

Workflow W3. Common rules: `README.md` beside this file. Task id `f5` (a continuation agent, if one
runs, is `f5b`). **This workflow runs under the owner's model of 2026-11-28** (the status file,
"How this stage is run"): build until it works end to end; wire bytes, file formats, the crypto's
composition and keys exactly as the specs say; nothing else is hardened now (no crash, hostile or
fuzz suites, no budgets, no clause coverage).

## Goal

Every facade call that `desktop`'s settings screens need beyond what exists, working in synced mode
on the real core, seal and standby (the list "For `desktop` and `android`" of the status file):

1. **Operations** (device.md §17.8, `engine.md` §28): `revoke` with and without replace,
   `restore_targets` and `restore_to`, `purge_preview` and `purge`, `rules_override`, the move
   (`move_board`, `move_status`, `enter_move_code`, `follow_address`), `wait_op` and `ops`. The
   transport builds every admin operation the engine can emit (`relay.md` §12: `revoke`,
   `reinstate`, `fence`, `seed`, `seed-tail`, `compact`, `restore_tail`, `purge`, with `register`
   already built), signed as `seal.md` §16.2 says, so that `device/not_built` goes away.
2. **The user actions** (§17.7, `engine.md` §30.4): `dismiss_notice`, `ack_banner`,
   `dismiss_alarm`, `confirm_clock`, `confirm_rejoin`, `ack_continuity`, `ack_restored_copy`,
   `ack_based_on_unchecked`, `use_this_copy`, `adopt`, `skip`.
3. **Platform events** (§17.9): `set_foreground`, `notify_resume`, `background_sync`, `set_zone`.
4. **Identity flows:** `forget_identity` (§17.2), `resume_create` and `abandon_create` (§18.1),
   `re_pair` with its resubmit (§18.4). `reset_trust` needs a genesis snapshot of a non-empty board
   (fit f1-5): refuse it with `device/needs_genesis_snapshot` as `begin_create` does.
5. **devicectl** (§19.2): the commands for all of the above.

## Tests

- **Required, end to end, three devices:** desk creates, laptop and phone join; the desk revokes the
  phone; desk and laptop keep syncing on the new epoch (an edit each way after the rotation); the
  phone is told it was removed (its status shows the stop) and cannot read what is written after
  it; desk and laptop restart and are still converged. This is the first epoch rotation with the
  real seal: whatever does not fit goes to `fit.md`.
- One end-to-end test of `restore_to` (two devices converge on the restored state) if the harness
  makes it cheap. Unit tests where they come naturally. Nothing more.

## Read (sections only)

`device.md` §17.2, §17.7 to §17.10, §18.1 (resume, abandon), §18.4, §10.5, §10.6, §21;
`engine.md` §28, §30.4, §11.7, §24, §37 for the types; `relay.md` §12, §5.6; `seal.md` §16.2, §7,
§26 for the calls. The code of `src/` as W1 and W2 left it (`runtime.rs`, `net/`, `pairing.rs`,
`create.rs`, `local.rs`, `draft.rs`, `ctl.rs`).

## Paths and the parallel session

`crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (ids `f5-<n>`; mark each
one that changes a format, protocol, crypto rule or cross-crate API, since only those get spec text
now). Engine faults as the README says. **`desktop` works in `src/` in parallel and may land small
changes in `device`'s paths:** run `git fetch origin day-planner && git merge --no-edit
origin/day-planner` before you start and before your last commit, keeping both sides' intent.

## Done

The README's green commands and `bash tests/e2e/ci.sh`; commit and push each green step. In `next`:
the updated list of what `desktop` can call now and what not yet.

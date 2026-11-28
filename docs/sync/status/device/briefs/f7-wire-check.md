# F7: the relay paths daily use will run, end to end against the standby

Workflow W5. Common rules: `README.md` beside this file, under the owner's model of 2026-11-28
(status file, "How this stage is run"). Task id `f7`. **One agent, no continuation**: the stage's
budget is nearly spent, so do the four parts in order and stop with what passes.

## Goal

The device sends and parses relay requests that no test has run against a real relay yet
(W3's and W4's notes): the snapshot and compaction duties, `purge`, the move and `follow_address`,
`reset_trust` with `CloseBoard`, and the answers to `fence`, `seed`, `seed-tail`, `compact`,
`purge`. These are protocol paths, so a layout that does not fit is costly once real data exists.
Run each end to end against `relay/standby.js` with the harness of `tests/e2e/`, and fix the device
where a request, an answer's parsing or a flow does not fit (`relay.md` is the contract; a relay
that does not follow it is a finding, not something to change).

1. **Snapshots and compaction** (`engine.md` §19.2 to §19.4, §20): with the manual clock and enough
   edits (advance days as the duties need), the snapshot duty uploads a snapshot and the compaction
   duty sends `compact`; the relay compacts; a device that pairs afterwards still converges.
2. **Purge** (`engine.md` §28.2, device.md §17.8): `purge_preview`, `purge`; the devices' logs and
   bases truncated, the relay purged, the board still syncing after it.
3. **Move** (`engine.md` §28.3): a second standby with its own create secret; `move_board`,
   `move_status`, the move code typed with `enter_move_code` on the other device (and
   `follow_address` once); both devices converge on the new relay, and the old one is fenced.
4. **Reset trust** (fit f6-8; device.md §18.6): drive `CloseBoard` alone first, then the whole
   flow. W4's timed-out attempt is `$TD_SCRATCH/f6/reset_trust_e2e.rs`.

## Paths

`crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (ids `f7-<n>`; mark each
that changes a format or protocol). Engine faults as the README says (a commit of its own).
`git fetch origin day-planner && git merge --no-edit origin/day-planner` before you start and before
your last commit (`desktop` works in parallel).

## Done

The README's green commands and `bash tests/e2e/ci.sh`, with the new tests that pass. In `next`:
which of the four passed, and for any that did not, how far it got and why.

# B2a: the facade calls the SYNC screens need (`device`'s paths)

Milestone M2, part A: a small change in `device`'s paths, which the owner allows as a pull request
of its own, noted in both status files. Task id `b2a`. The screens that use these calls are B2's
(brief `m2-sync-settings.md`), after this is merged.

## Rules

- The crate's own rules hold: `docs/sync/status/device/briefs/README.md`, sections "Reading" and
  "Writing" (no `unsafe`, the spec's formats, no new dependency, `Cargo.lock` unchanged, tests next
  to the code, no `unimplemented!()` in code you write). Its "Where to work", "Findings" and
  "Ending" sections are replaced by the ones below.
- The desktop stage's rules (`README.md` beside this file) for reading and for the scratch
  directory; your scratch directory is `$TD_SCRATCH/b2a/`.

## Where to work

- **You run in a git worktree of your own** (the workflow made it); work only there. Commit on its
  branch; **never push, never switch branches, never open a pull request**. The lead cherry-picks
  your commits.
- Every cargo command sets `CARGO_TARGET_DIR=/home/user/td-target/b2a` (another build runs at the
  same time in the main checkout).
- Change only `crates/taskdeck-device/` and `tests/e2e/`. Never `crates/taskdeck-sync/` (the
  engine), `crates/taskdeck-seal/`, `crates/taskdeck-core/`, `relay/`, the specs, `src/`, any
  manifest or `Cargo.lock`. If the work needs one of them, stop that item and report it.

## What to build

1. **Operations, starting with revoke** (`device.md` §17.8; `engine.md` §28.5, §28.8): a facade call
   sends `Input::Op { ticket, op }` with a ticket the facade numbers (unique for the open facade),
   and returns the ticket; the runtime performs every effect the operation's stages emit (the admin
   `revoke` request is built in `src/net/`; find what else the stages reach and say if anything is
   missing); `Notify(OpDone { ticket, result })` is kept so that `wait_op(ticket, timeout_ms)`
   (long, at most 60,000 ms, `None` at the timeout) answers it, also when the operation ended before
   the call; `ops()` answers the operations in progress from the published status; `Changes.ops`
   rises when they change (DEV-NOTIFY-001). Build `revoke(dev, replace)` on it: platforms desktops
   and Android API 30 (DEV-FACADE-007, `device/needs_api30` below), the engine's refusals
   (`engine/revoke_target`, `engine/op_busy`) as the call's error. The device authentication before
   it is the caller's (DEV-FACADE-003). With `replace`, `Notify(ReplaceReady)` needs no more than
   what the status already shows; say what you did with it.
2. **The user actions of §17.7** as `Input::User(UserAction::…)`, each a short call: `ack_banner`,
   `dismiss_notice`, `dismiss_alarm`, `confirm_clock`, `confirm_rejoin`, `ack_continuity`,
   `ack_restored_copy`, `ack_based_on_unchecked`, `use_this_copy`.
3. **`taskdeck-devicectl`**: the rows of §19.2 for these calls (`revoke`, `wait_op`, `notices`,
   `dismiss_notice`, `ack_banner`, `dismiss_alarm`, `confirm_clock`, `confirm_rejoin`,
   `use_this_copy`, the three `ack_*`), answered by exactly the facade call (DEV-CTL-001, DEV-CTL-003).
4. **One end-to-end test** under `tests/e2e/` (with the harness's `Standby` and `Ctl`): A creates a
   board, B joins it, an edit from each reaches the other; A revokes B (`replace: false`) and
   `wait_op` answers `Ok`; A's device list shows B revoked and A's banners hold the revocation; B's
   status shows it revoked (or its requests refused as revoked, whichever the engine reports: say
   which); an edit made on A after the revoke still reaches the relay (A's head moves past it).
   Plus a test of one user action through devicectl (`ack_banner` on A's revocation banner, the
   banner then acked).

**Keep it small.** If revoke needs a change outside your paths, or grows past a few hundred lines,
stop that item, record why, and finish the rest.

## Green

From your worktree: `cargo test --locked -p taskdeck-device`, `cargo test --locked -p
taskdeck-device --features test-trust`, `cargo clippy --locked -p taskdeck-device --all-targets --
-D warnings` and the same with `--features test-trust`, and `bash tests/e2e/ci.sh` (it needs Node 22,
which is on the `PATH`), each with your `CARGO_TARGET_DIR`.

## Commits

One or more commits touching only your paths, subject `device: <what> (stage desktop)`, each ending
with the two lines of the desktop README ("Ending"). `git status` clean at the end.

## Findings

Anything the spec says that the code cannot do, or that the spec leaves open, goes into your final
answer's `findings` (one line each: what, where, what you did); the lead writes them into both
stages' status files. Do not edit any status file or `notes.md`.

## Output

`{done, summary, commits, tests_added, findings, not_done, next}`: `done` true only if green;
`commits` the hashes in order (they are on your worktree's branch: give its name in `summary`);
`next` what B2, who builds the screens over these calls, must know.

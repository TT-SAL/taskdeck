# Briefs of stage `device`

One file per agent task. The rules below hold for every brief; each brief adds only what differs.
The stage's status file is `docs/sync/status/device.md`; its "How this stage is run (the owner's
decisions of 2026-11-29)" overrides the plan and the earlier decisions where they differ. In short:
**the device runtime complete for daily use on all three apps, prototype grade.** Done properly,
once: the fetchers' handling of untrusted input, the phone's own picture (DEV-PIC-005), TLS roots,
backoff with jitter and the request budgets, the socket's authentication, wire and on-disk formats,
and plan §3.4 in full. Everything else: built until it works end to end; your check is one test per
flow in `tests/e2e` (against `relay/standby.js`, and the Worker under `wrangler dev` for the
socket), plus unit tests where they come naturally. No clause-coverage chasing, no new checker
scripts, no budgets (performance limits).

(The briefs `f1` to `f7`, `h`, `w1a-spec` to `w2-spec` are the earlier sessions'; they named
another scratch directory and branch.)

## Reading

- **Never read a spec in full.** The clause index (every clause on one line, under its section
  heading) is at `$TD_SCRATCH/clauses.txt`; grep it, then read only the sections your brief names
  (`grep -n '^#' docs/sync/spec/<file>.md`, then `sed -n` on the line range). Rebuild it with
  `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec $TD_SCRATCH/clauses.txt`
  if it is missing; never write it inside the repository.
- `$TD_SCRATCH` is `/tmp/claude-0/-home-user-taskdeck/b511c03d-9ae3-5bb7-8df7-e60650a26299/scratchpad`.
  Keep your scratch files under `$TD_SCRATCH/<your task id>/`, never in the repository.
- The facade is `crates/taskdeck-device/src/lib.rs` (`device.md` §25 as code): read the code rather
  than the spec where they agree. What is built: `device.md`, "For `desktop` and `android`: what the
  facade offers now", and its "Shortcuts".
- Read large files once, and in parts. Prefer `grep -n` and `sed -n` over whole files.

## Where to work

- **Your worktree**, named in your brief (`/home/user/taskdeck-<id>` on a local branch
  `device-<id>`): every edit, build and commit happens there. The lead pushes; **you never push**,
  never force-push, never open a pull request, never switch the branch of `/home/user/taskdeck`.
- Every cargo command sets `CARGO_TARGET_DIR=/home/user/td-target/<your task id>` (two agents
  compile at once; the lead may have warmed that directory) and takes `--locked`.
- **Tokens are this stage's budget, and most of them are cache writes.** A pause of more than a few
  minutes between your turns makes your whole context be written to the cache again. So: a command
  that may run longer than 4 minutes (a cold cargo build, the e2e suite, `wrangler dev`, Gradle)
  runs with `run_in_background`, and you check on it with a short command (`tail -3` of its log)
  about every 3 minutes until it ends; never block on one in the foreground. Pipe build and test
  output through `tail`, `grep` or `head`; never dump a whole log or a whole large file into your
  context, and do not re-read a file you just wrote.
- Change only the paths your brief lists. Never edit: `crates/taskdeck-core/`,
  `crates/taskdeck-seal/`, `relay/`, `fixtures/`, `scripts/`, `.github/`, other stages' status
  files, unless your brief names the change. A change your brief allows in another stage's paths
  (`src/` is `desktop`'s, `android/` and `crates/taskdeck-android/` are `android`'s,
  `crates/taskdeck-sync/` is `engine`'s) is **a commit of its own touching only those paths, with a
  subject that starts with that area** (`desktop:`, `android:`, `engine:`).
- **`crates/taskdeck-sync/`** (the engine; its stage is paused): change it only where your brief
  says, or when an engine fault blocks your task and cannot be worked around in the device crate.
  Then: a commit of its own, touching only `crates/taskdeck-sync/` (and `docs/sync/spec/engine.md`
  where the protocol changes), subject starting `engine:`, with a test in that crate that fails
  before the fix and passes after; `cargo test --locked -p taskdeck-sync` (which runs the simulator's
  50 default seeds) and `cargo clippy --locked -p taskdeck-sync --all-targets -- -D warnings` must
  pass. **Never change the simulator (`src/sim/**`), the model relay, the fake (`src/fake*`), the toy
  or an invariant**, and never run or push anything only to get new seeds.
- A fault in `core`, `seal` or the relay: do not edit those paths unless your brief says so. Work
  around it in the device crate if that is honest, record it in `fit.md` with a reproduction, and
  report it. If it blocks you entirely, report `done: false` with the blocker.
- **Spec text** (`docs/sync/spec/`) changes only for a format, protocol, crypto rule or cross-crate
  API, and only where your brief allows it: the clause text, a line in `docs/sync/spec/CHANGES.md`,
  and `bash scripts/spec-lint.sh` passing. Everything else goes to `fit.md`.

## Writing

- Rust as the crates around it: no `unsafe` (except where DEV-GEN-001 allows it); secrets in
  `zeroize::Zeroizing` and zeroized on drop; constant-time comparison of secrets (`subtle`); every
  size checked before allocation; nothing parsed before it is authenticated (plan §3.4). Never
  print or log a token, key, seed, pairing code, create secret or subscription URL (DEV-CTL-002,
  DEV-ICS-006).
- **The spec's file and wire formats from the first line**: every byte the store writes and the
  transport sends is as `device.md`, `seal.md` and `relay.md` state. Shortcuts are allowed only
  behind the feature `test-trust` (device.md §11.1), never in a release build.
- **No new dependency** unless your brief names it. `Cargo.lock` must not change otherwise: every
  cargo command takes `--locked`. If a crate feature you need would change `Cargo.lock`, stop and
  report it as a blocker.
- Tests next to the code they test, deterministic; cite the clause id a test checks in its name or
  doc comment where there is one. Never `#[ignore]`, skip or loosen a test; delete one only with the
  code it tests. No `unimplemented!()` or `todo!()` in code you write.
- Unit tests do not sleep or touch the network. The end-to-end harness may wait, always with a
  timeout. The e2e suite runs one test at a time (`tests/e2e/ci.sh`); keep each new test under about
  a minute on a CI runner.

## Findings: `docs/sync/status/device/fit.md`

Record every place the parts do not fit, or a spec is wrong, unclear or silent, as you meet it,
appending to `fit.md`:

```
## <task id>-<n>. <one-line title>
- Kind: misfit | spec-wrong | spec-unclear | spec-silent | decision | engine-fault | core-fault | seal-fault | relay-fault
- Where: <spec file §section / clause id; trait method; crate function, file:line>
- Says / does: <what the spec or trait says; what the real crate does>
- Done here: <the workaround or decision taken, and where in the code>
- Proposed fix: <spec change (the text, briefly) | engine change | core/seal/relay change | none>
- Evidence: <test name, or the command and its output in one line>
```

A **decision** is a choice the spec leaves to `device`: state the choice and the reason. Keep
entries short.

## Ending

- Green means, from your worktree: `cargo test --locked -p taskdeck-device`, `cargo test --locked
  -p taskdeck-device --features test-trust`, `cargo clippy --locked -p taskdeck-device --all-targets
  -- -D warnings` and the same clippy with `--features test-trust` all pass, `bash tests/e2e/ci.sh`
  passes, plus whatever your brief adds (the crates of other stages you changed: their tests and
  clippy).
- Commit each green step, and at least at the end. Subject `device: <what> (stage in progress)` (or
  the area of another stage's path); end the message with these two lines:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and
  `Claude-Session: https://claude.ai/code/session_01QD8DmT7RQkahh2Wr2pZ7i6`.
- `git status` clean of stray files before the last commit.
- Your final answer is the structured output your task asks for. `done` is true only if green.
  `next` is what the lead or the next task must know that is not in the code or `fit.md`.

# Briefs of stage `desktop`

One file per agent task. The rules below hold for every brief; each brief adds only what differs.
The stage's status file is `docs/sync/status/desktop.md`; its "How this stage is run" (the owner's
decisions of 2026-11-28) overrides the plan where they differ. In short: **prototype grade, as fast
as possible**; do properly only what is costly to reverse (file and wire formats, keys and secrets,
APIs you add, the import of today's files); everything else is built until it works end to end, and
the check is one headless test per major flow through the code paths the screens call.

## Reading

- **Never read a spec in full.** The clause index (every clause on one line, under its section
  heading) is at `$TD_SCRATCH/clauses.txt`; grep it, then read only the sections your brief names
  (`grep -n '^#' docs/sync/spec/<file>.md`, then `sed -n` on the line range). Rebuild it with
  `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec $TD_SCRATCH/clauses.txt`
  if it is missing; never write it inside the repository.
- `$TD_SCRATCH` is `/tmp/claude-0/-home-user-taskdeck/d7439de3-e271-5b02-a496-cdf1920e999a/scratchpad`.
  Keep your scratch files under `$TD_SCRATCH/<your task id>/`, never in the repository.
- Read large files in parts: `src/ui.rs` is 8,400 lines. Prefer `grep -n` and `sed -n` over whole
  files. Read the facade's code (`crates/taskdeck-device/src/lib.rs` is `device.md` §25 as code)
  rather than its spec where they agree.
- `DOCUMENTATION.md` §14 (the render loop, the single-file `ui.rs`, the hand-tuned widget numbers,
  the daily shuffle, plans staying out of the calendar grid, the UI scale) is **off-limits**: read
  it, never change what it protects. New desktop screens go in `ui.rs` like the rest; what has no
  window in it gets a module of its own (§14.2).

## Where to work

- `/home/user/taskdeck`, branch `claude/great-sagan-uqm3xf`. One writer at a time. Cargo uses the
  default `target/` (a warm build is there) unless your brief says otherwise.
- **Your paths:** `src/` (the root package), the root `Cargo.toml`'s `[package]`, `[features]`,
  `[dependencies]`, `[dev-dependencies]` and target tables (never `[workspace.*]`, never a profile),
  `Cargo.lock` only as cargo rewrites it for those changes (no new crate may enter it: a dependency
  already in the workspace is fine, anything else is a blocker to report), the desktop's tests under
  `tests/desktop/`, `docs/sync/status/desktop/notes.md`. A small change to CI (`scripts/ci/`,
  `scripts/tests/`, `scripts/gates/desktop.gate`, `.github/workflows/ci.yml`) only where your brief
  names it.
- **Never edit:** `crates/` (any crate; `device`'s paths only where a brief names a change, in a
  commit of its own touching only `crates/taskdeck-device/` or `tests/e2e/`, subject starting
  `device:`), `relay/`, `docs/sync/spec/`, `fixtures/`, other stages' status files, the device's
  harness under `tests/e2e/` (reuse it with `#[path]`; do not change it).
- A fault or a missing call in the device runtime, core or seal: do not work around it by
  reimplementing it in `src/`. Record it in `notes.md` (below), leave the screen showing what it can,
  and report it.

## Writing

- **Formats from the first line:** every file the desktop writes in the data folder is today's
  format (or the facade writes it); nothing new is written there by `src/`.
- **Secrets:** a pairing code, a create secret, a recovery sheet or a relay token is held in
  `zeroize::Zeroizing` from the text field on, never logged, never written to a file by `src/`, and
  cleared from the UI's state as soon as the call that needs it returns.
- **No new dependency** beyond the workspace crates (`taskdeck-device`, `taskdeck-core`, and what
  `[workspace.dependencies]` already declares). Every cargo command takes `--locked`.
- **Panics:** a release build aborts on any panic (`src/panic_abort.rs`). Never call a facade
  method whose body is still `unimplemented!()` (`grep -n 'unimplemented!()'
  crates/taskdeck-device/src/lib.rs`): a screen whose call is not built shows that it is not
  available yet.
- **Blocking:** facade calls marked "long" (`device.md` §17.1) never run on the UI thread; "short"
  and "read" calls may.
- Tests are deterministic and cite the clause id they check where there is one (do not chase
  coverage). Never `#[ignore]`, skip or loosen a test; delete one only with the code it tests. No
  `unimplemented!()` or `todo!()` in code you write.

## Findings: `docs/sync/status/desktop/notes.md`

Record every place where the facade, the core or a spec does not fit what the desktop needs, as you
meet it, in the entry shape at the top of that file. Keep entries short.

## Ending

- Green means, from the repository root: `cargo build --locked --bin TaskDeck`,
  `cargo build --locked --no-default-features --bin taskdeck-server`, `cargo test --locked --lib`,
  `cargo test --locked --no-default-features --lib`, and
  `cargo test --locked -p task_deck --features test-trust --test headless_flows`, plus whatever your
  brief adds. `bash scripts/tests/run.sh` too when you changed anything under `scripts/`.
- Commit each green step, and at least at the end. Subject `desktop: <what> (stage in progress)`;
  end the message with these two lines:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and
  `Claude-Session: https://claude.ai/code/session_01QD8DmU8oHrEhyQFynjT64Y`.
  Push each commit: `git push -u origin claude/great-sagan-uqm3xf` (retry up to four times on a
  network error, waiting 2, 4, 8, 16 s). Never push to another branch, never force-push, never open
  a pull request.
- `git status` clean of stray files before the last commit.
- Your final answer is the structured output your task asks for. `done` is true only if green.
  `next` is what the next task must know that is not in the code or `notes.md`.

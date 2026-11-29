# B5: remove what the new runtime replaced (task 5)

Milestone M5, plan §6.9 task 5. Common rules: `docs/sync/status/desktop/briefs/README.md`, except
"Where to work" and "Ending", which this brief replaces. Task id `b5`. This task is mechanical: follow
the list; where something is not on it, stop and report rather than decide.

## Where to work (replaces the README's)

- **You run in a git worktree of your own** (the workflow made it). First `git reset --hard 3cda89a`
  (branch `claude/great-sagan-uqm3xf`: `day-planner` with `device`'s `export_legacy`), then
  `git cherry-pick 1220146` (M4's desktop commit, the import; it applies cleanly): that is the code
  you start from. Work only in the worktree; commit on its branch; **never push, never switch
  branches, never open a pull request**. The lead cherry-picks your commits.
- Every cargo command sets `CARGO_TARGET_DIR=/home/user/td-target/b5` (your first build is cold).
- Keep every file's line endings as they are (`src/initialization.rs` and `src/lib.rs` are CRLF):
  check `git diff --stat` before each commit.
- M4's hand-off: keep `board::Board::open`, `load_archive`, `initialization::write_config_value` and
  today's file types (the export test reads its output with `Board::open`; Create from this folder
  deletes the phone token with `write_config_value`). With `phone.rs` gone, the phone token's deletion
  in `deck_sync::after_create_from_folder`, the `renew_phone_token()` call after `Done::Created` in
  `ui.rs` and the token assertion in the headless test `create_from_this_folder` go too. The test
  `import_check` runs the `TaskDeck` binary and needs the `desk` feature: keep it.

## Goal

Plan §6.9 item 5: "Remove what is replaced, with its tests: the `taskdeck-server` binary, the phone
server, `src/phone.html` and the feed, tokens and QR codes, `sync.rs`, the old fetch threads, the
fixture generator, and their dependencies." **Except the old fetch threads** (the weather thread,
the calendars thread `subscriptions::Feeds`, the background picture): they stay, because `device`'s
fetchers do not exist yet (the owner's decision 3 of 2026-11-28). Everything they need stays.

Done means `bash scripts/gate-lib.sh removed-modules` passes (it lists what must be gone; read its
`REMOVED_FILES`, `REMOVED_ANYWHERE_RE` and `REMOVED_ROOT_RE` first) and every check of "Green" below
passes.

## The list

Delete, with the tests that test only them:

1. `src/phone.rs`, `src/phone.html`, `src/phone_sw.js` (the phone view and its server, the feed,
   the phone token, the QR code), and in what stays: the phone's settings rows and QR drawing in
   `src/ui.rs`, `serve_phone_requests` and its callers, `phone_changed`/`phone_repaint` and what
   only they use, the phone's fields of `TaskApp` and `TaskAppConfig`, the phone server's start and
   its channel in `src/main.rs`, `Deck::answer_query` in `src/deck.rs`, the phone keys of the
   config (`phone_server_enabled`, `phone_server_port`, `phone_token`, `phone_bind_address`,
   `phone_public_url`) in `src/initialization.rs`: stop reading and writing them; never delete a key
   from a user's `userconfig.toml`.
2. `src/sync.rs` (the old client) and what only it uses: `TaskApp`'s `server_url_input` and
   `server_token_input`, the `server_url`/`server_token` config keys (stop reading them; the startup
   note of decision D4 goes with them), `sync::forget_replica` in `src/main.rs`.
3. `src/server_main.rs` and its `[[bin]]` in the root `Cargo.toml`; the CI step "The server still
   builds" in `.github/workflows/ci.yml` (the Linux job keeps its library tests); `deploy/` (the
   server's install script and unit file).
4. The dependencies only these used: `tiny_http`, `qrcode`, and any other whose last user is gone
   (`cargo build` tells you; `Cargo.lock` then loses them: run cargo with `--locked` only after
   `cargo update -w` or a build without it has rewritten the lockfile once; no crate may be added or
   change version: check `git diff Cargo.lock` shows only removals and the root's dependency list).
5. The fixture generator: `fixtures/generator/` and its workspace member in the root `Cargo.toml`;
   `scripts/regen-fixtures.sh`. The committed fixtures stay as they are (later stages test against
   them). `scripts/check-fixtures.sh` becomes the check that `fixtures/` holds exactly the files of
   `fixtures/MANIFEST.sha256` with those hashes (no stray, missing, changed or symlinked file), so
   `scripts/gates/foundation.gate`'s row `fixtures` says that; its test
   `scripts/tests/test-check-fixtures.sh` follows (its regen case goes). `scripts/ci/changes.sh`'s
   rule for `fixtures/generator/*`, the README table's mention of it, and
   `scripts/tests/test-ci-changes.sh` and `test-ci-reads.sh` follow (`root` no longer marks
   `foundation` for the generator's sake: keep the rule only if something else still needs it, and
   say which).
6. Comments and strings in kept files that name the removed things (`taskdeck-server`, `phone.rs`,
   `sync.rs`, `server_main`, `tiny_http`, `qrcode`, `fixtures/generator`, `taskdeck-fixtures`): reword
   them or drop them. `docs/`, Markdown files and the gate's own files are not scanned and stay as
   they are; DOCUMENTATION.md is never edited.

Keep: `src/board.rs`, `src/tasks.rs`, `src/archive.rs`, `src/planner.rs` and the rest of the display
types the mirror uses (`src/deck.rs`); `src/subscriptions.rs`, `src/ics.rs`, `src/weather.rs` (the
fetch threads); `src/deck_sync.rs`, `src/platform_auth.rs`; the headless flows. Where a kept module's
code is now used by nothing (for example `Board::apply` and the saves, which only the server and the
generator called), leave it: removing it is not on the list.

## Green

With your `CARGO_TARGET_DIR`: `cargo build --locked --bin TaskDeck`, `cargo test --locked --lib`
with and without the window (`--no-default-features`), `cargo test --locked -p task_deck --features
test-trust --test headless_flows`, `cargo test --locked -p task_deck --test import_check`; plus
`bash scripts/gate-lib.sh removed-modules`, `bash scripts/check-fixtures.sh`, `bash
scripts/tests/run.sh`, `bash scripts/ci/reads.sh`, `bash scripts/check-release-panic.sh`.

## Economy

The stage's budget is nearly spent. Use `grep -n` to find what to delete instead of reading whole
files; run the full test suites once at the end.

## Ending (replaces the README's)

Commit each green step on your worktree's branch, subject `desktop: <what> (stage in progress)`,
each ending with the README's two trailer lines; `git status` clean at the end.

## Output

`{done, summary, commits, removed, kept_and_why, ci_changes, not_done}`: `removed` the files and
dependencies removed; `kept_and_why` anything on the list you kept, and why.

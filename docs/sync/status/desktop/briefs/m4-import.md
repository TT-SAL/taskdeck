# B4: the import and the way back (task 4)

Milestone M4, plan §6.9 task 4. Common rules: `docs/sync/status/desktop/briefs/README.md`, except
"Where to work" and "Ending", which this brief replaces (below). Task id `b4` (a continuation agent,
if one runs, is `b4b`).

## Where to work (replaces the README's)

- **You run in a git worktree of your own** (the workflow made it). First `git reset --hard 712041a`
  (M3's head on branch `claude/great-sagan-uqm3xf`, which is in the shared object store; the
  workflow may have based the worktree elsewhere), then `git fetch origin day-planner && git merge
  --no-edit origin/day-planner`. Work only in the worktree; commit on its branch; **never push,
  never switch branches, never open a pull request**. The lead cherry-picks your commits.
- Every cargo command sets `CARGO_TARGET_DIR=/home/user/td-target/b4` (another build runs in the
  main checkout at the same time; your first build is cold).
- Your paths: part A's (below), and the README's desktop paths for part B. Keep every file's line
  endings as they are (`src/initialization.rs` and `src/lib.rs` are CRLF): check `git diff --stat`
  before each commit.

## Goal

Plan §6.9 item 4: "Import and cutover: `TaskDeck --import-check <folder>`; 'Create board from this
folder'; the old files moved aside untouched; 'Export legacy'." The import of today's files is one
of the things the owner wants done properly (it is costly to reverse): the check, the report and the
set-aside are exactly as `device.md` §18.1, §18.2 and SYNC.md §9 say.

Gate rows this milestone serves (`scripts/gates/desktop.gate`): `import-check` ("the import check
passes on every legacy fixture and its report contains no board text") and `headless-flows`.

## Part A: `export_legacy` in `device`'s paths (a pull request of its own)

`Device::export_legacy` is still `unimplemented!()` and no `device` workflow builds it. The owner
allows a small change in `device`'s paths as a pull request of its own: make it in commits that touch
only `crates/taskdeck-device/` (and `tests/e2e/` if you add a scenario), subject `device: <what>
(stage desktop)`, **before** any desktop commit; the lead puts them in their own pull request.
`git fetch origin day-planner && git merge --no-edit origin/day-planner` first: `device`'s own
session works in that crate in parallel (its workflow W5).

- `export_legacy(target)` (`device.md` §18.7, DEV-EXPORT-001): `target` absolute, a directory that
  does not exist or is empty, outside the data folder (`device/export_target`); from the pending
  view, on the sync thread, in local-only and synced mode; `read_at_startup.json`,
  `archived.jsonl`, `notepad_text.json`, `subscriptions.json` by the mapping of §9.3 (reuse
  `src/local.rs`'s writers; do not write a second copy of today's formats); `colorschemes.json` with
  one scheme under `"200000"` (`{"name": "Board palette", "colors": palette,
  "is_user_configurable": true}`, or `{}` for six `[0,0,0,0]`); `userconfig.toml` with `coordinates =
  [lat / 100, lon / 100]` and `selected_colorscheme_id = 200000` (or 0); each by today's atomic
  procedure; `device/write_failed` on a failed write. Long: the desktop calls it off the UI thread.
- `taskdeck-devicectl`'s `export_legacy` row (`target`), answered by exactly that call.
- A test in the crate: a board with items, archive rows, notes, subscriptions, a palette and a home
  place, exported; `legacy::import` of the exported folder gives the same items, rows, notes,
  subscriptions, palette and home place (DEV-EXPORT-001); a non-empty or relative target is refused.
- Green for this part: `cargo test --locked -p taskdeck-device` with and without `--features
  test-trust`, `cargo clippy --locked -p taskdeck-device --all-targets -- -D warnings` with and
  without the feature, `bash tests/e2e/ci.sh`. The crate's rules: `docs/sync/status/device/briefs/
  README.md` "Writing" (no `unsafe`, no new dependency, the formats).

## Part B: the desktop

1. **`TaskDeck --import-check <folder>`** (SYNC.md §9 step 4, `device.md` §18.2): no window; it
   calls `taskdeck_device::import_check`, prints the report (counts, kinds, ids; never an item's
   name, the notes, a subscription's name or address) and the genesis SHA-256, and exits 0, or 1 with
   the failure's kind and ids. A test target `import_check` (`tests/desktop/import_check.rs`, a
   `[[test]]` in the root manifest like `headless_flows`, without `required-features` if it needs
   none) runs it on every legacy fixture (`fixtures/boards/*`, `fixtures/legacy-main/*`,
   `fixtures/legacy-other/*`, read from the path, never edited): each passes or fails as its
   `MIGRATION.json` says, the SHA-256 repeats on a second run, and the output holds no board text
   (checked against the fixture's names, notes and addresses). CI: a step in the `desktop` job runs
   it on the three systems, and the gate row `import-check` names the command.
2. **"Create board from this folder"** (§18.1, §18.2): the default source of Create when the folder
   holds a board (`CreateSource::ThisFolder` in `SyncFlows::begin_create`, where M2 hard-coded
   `Empty`); the import report shown before the sheet (counts only, from `CreateFlow::import_report`);
   after `finish`, say where the facade set the plain files aside (`pre-sync-<stamp>/`); the phone
   view's token is deleted then (SYNC.md §9 step 6: "Deleting the phone token is `desktop`'s").
3. **"Export legacy"** (§18.7): a SYNC section action with a typed target folder (no new dependency
   for a folder dialog), the call on a worker thread through `SyncFlows`, the result shown.

## Tests

In `tests/desktop/headless_flows.rs`, through the windowless module, against the standby:
**create from this folder** (a copy of `fixtures/legacy-main/small` created as a board, the plain
files set aside in `pre-sync-*`, a second device pairs and holds the imported items) and **export
legacy** (the synced board exported to a new folder; today's `board::Board::open` reads it back with
the same items and notes). And `tests/desktop/import_check.rs` as above.

## Not this task

Task 5 (removing old code), the recovery-key change, backups, the shared picture.

## Read

`docs/sync/status/desktop.md` (the workflow rows of M1 to M3), `src/deck.rs`, `src/deck_sync.rs`,
`src/main.rs` (where the flag is read); `device.md` §17.12, §18.1, §18.2, §18.7, §21 as needed;
SYNC.md §9; `core.md` §15.4 (the import report); `fixtures/README.md` and the `MIGRATION.json` files;
`crates/taskdeck-device/src/local.rs` for part A.

## Economy

The stage's budget is nearly spent. Read each file once and in parts; while you work, run the tests
you are changing rather than whole suites, and run the full "Green" lists once at the end. Two
compiles never run at once.

## Ending (replaces the README's)

Green as each part says, each command with your `CARGO_TARGET_DIR`. Commit part A first, in commits
touching only `device`'s paths, then part B, each subject as the README says and ending with its two
trailer lines. `git status` clean at the end. Write your findings into
`docs/sync/status/desktop/notes.md` (ids `b4-<n>`) in a desktop commit.

## Output

`{done, summary, commits, device_commits, tests_added, ci_changes, findings, not_done, next}`:
`device_commits` part A's hashes in order (touching only `device`'s paths); `next` what task 5 must
know.

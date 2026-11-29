# Briefs of stage `release`: the rules every builder follows

The stage's status file is `docs/sync/status/release.md`; its "How this stage is run" is the
owner's word and overrides SYNC_PLAN.md where they differ. Read your own brief, then this file.
Do not read the plan, SYNC.md or a spec in full: your brief names the sections you need; for a
spec, the clause index (`python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec
<file outside the repository>`) lists every clause, one line each.

## Where you work

- **Your worktree only:** `/home/user/taskdeck-<id>`, on the local branch `release-<id>`, made by
  the lead. Commit there as you go (a container can be reclaimed). **Never push**, never touch the
  main checkout `/home/user/taskdeck` or another worktree; the lead pushes.
- **One commit per area.** Release's own paths (plan §4: `.github/workflows/release.yml`,
  `scripts/release/`, `scripts/mac-bundle.sh`, `docs/sync/runbooks/`, the top-level docs) take the
  subject prefix `release:`. A change in another stage's paths is a commit of its own touching only
  that path, its subject naming the area: `desktop:` for `src/`, `relay:` for `relay/`, `scripts:`
  for the rest of `scripts/` (foundation's, `scripts/tests/` among them). Do not edit any status
  file; say in your report what the lead should note.
- **Shared files** (`Cargo.lock`, the root `Cargo.toml`, `.github/workflows/ci.yml`): only if your
  brief says so. No new dependency of any kind.

## What holds without exception

- **Plan §3.4.** Agents never deploy, never touch a real relay, never handle the owner's keys. Never
  run `relay/deploy.sh` except with `--dry-run`, never `wrangler login`, `deploy`, `secret` or
  `delete`, never call Cloudflare's API. A key you make for a test is a throwaway: in a temporary
  folder outside the repository, its password only in the environment, deleted when the test ends.
- **Tools from their official sources at pinned versions, with checksums where published**
  (`scripts/dev-setup.sh` shows how). This repository is public: no secret, relay address, account
  name or anything from a real board in any file.
- **Plan §3.3:** never weaken, skip or loosen a gate or a test to pass it; delete a test only with
  the code it tests; no `unimplemented!()`; no new checker or scanner script beyond what your brief
  names. DOCUMENTATION.md §14 is off-limits (no change to the render loop or `ui.rs`'s widgets).
- **Prototype grade** (the owner): edge cases and minor things are left, unless they would be very
  expensive to redo later. What your brief marks "done properly" is not prototype grade.
- **Scripts the owner runs on a Mac** run under macOS's own `/bin/bash` 3.2 and its own tools: no
  `mapfile`, associative arrays, `${x,,}`, `readarray`, `[[ -v ]]`, GNU-only flags (`sed -i ''`
  differs from GNU `sed -i`; `stat`, `date`, `readlink -f` differ too). Say what you could not test.
- **CI rules** for any workflow (as `.github/workflows/ci.yml` keeps them): `permissions:
  contents: read`, no secrets, no caches of any kind, actions pinned by full commit with the version
  in a comment, `persist-credentials: false`, a `timeout-minutes` on every job, `shell: bash` for
  bash, no `${{ }}` inside `run:` text (through `env:` instead), `bash scripts/ci/toolchain.sh`
  before any cargo.

## How you work

- Long builds in the background; read their logs with `tail` and `grep`, not whole. Keep your
  context small: read the parts of files your brief names.
- A test of yours must fail without the code it tests; check that once.
- **Your report** (your final message) is what the lead reads: the commits (hash and subject); what
  you ran and what it printed, in a line each; what only CI or the owner's machines can check;
  findings for the status file, numbered `<id>-1`, `<id>-2` and so on (what, where, why it was left);
  anything the owner must decide (plan §3.5) or know.

# Briefs of stage `hardening`: the rules every builder follows

The stage's status file is `docs/sync/status/hardening.md`; its "How this stage is run" is the
owner's word and overrides SYNC_PLAN.md where they differ. Read your own brief, then this file. Do
not read the plan, SYNC.md or a spec in full: your brief names the sections you need; for a spec,
the clause index (`python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
outside the repository>`) lists every clause, one line each. Your brief hands you the known causes
and fixes: do not investigate them again; read the code at the places named and build.

## Where you work

- **Your worktree only:** `/home/user/taskdeck-<id>`, on the local branch `hard-<id>`, made by the
  lead. Commit there as you go (a container can be reclaimed). **Never push**, never touch the main
  checkout `/home/user/taskdeck` or another worktree; the lead pushes.
- **Your build directory only:** the `CARGO_TARGET_DIR` your brief names, for every cargo command.
  Another agent builds beside you in another directory; the container has four CPUs, so keep
  `cargo test` to the crates you changed (`-p`), and pass `-j 2` to long builds.
- **One commit per area**, its subject naming the area: `engine:` (`crates/taskdeck-sync/`),
  `device:` (`crates/taskdeck-device/`, `tests/e2e/`), `recovery:` (`crates/taskdeck-backup/`,
  `crates/taskdeck-recover/`), `android:` (`android/`, `crates/taskdeck-android/`), `desktop:` (`src/`,
  the root package's tests), `relay:`, `seal:`, `core:`, `release:` (`.github/workflows/release.yml`,
  `scripts/release/`, `docs/sync/runbooks/`, the top-level docs), `scripts:` (the rest of `scripts/`),
  `ci:` (`.github/workflows/ci.yml`), `spec:` (`docs/sync/spec/`, `docs/sync/vectors/`). Do not edit
  any status file; say in your report what the lead should note.
- **Shared files** (`Cargo.lock`, the root `Cargo.toml`, `.github/workflows/ci.yml`): only if your
  brief says so, each change a commit of its own. No dependency that plan §3.4 does not pre-approve
  (anything already in `Cargo.lock` is; a new crate is not).

## What holds without exception

- **Plan §3.4.** Agents never deploy, never touch a real relay, never handle the owner's keys or real
  data. Never run `relay/deploy.sh` except with `--dry-run`; never `wrangler login`, `deploy`,
  `secret` or `delete`; never call Cloudflare's API. A key you make for a test is a throwaway: in a
  temporary folder outside the repository, its password only in the environment, deleted when the
  test ends. Cryptography: compose `seal`'s functions exactly as `spec/seal.md` says; no primitive of
  your own; secrets zeroized; comparisons constant-time; every size checked before allocation;
  nothing parsed before it is authenticated. Test-only trust only behind the feature `test-trust`.
- **This repository is public:** no secret, relay address, token, account name or anything from a
  real board in any file.
- **Plan §3.3:** never weaken, skip or loosen a gate or a test to pass it; delete a test only with
  the code it tests; no `unimplemented!()` left in what you build; no new checker or scanner script.
  DOCUMENTATION.md §14 (the render loop, `ui.rs`'s widgets and numbers) changes only where your brief
  says the owner decided it.
- **Grade.** Security, data safety and formats are done properly (no prototype shortcuts); looks and
  minor edge cases stay prototype grade.
- **Specs** change only for a format, protocol, crypto rule or cross-crate API, with vectors and a
  line in `docs/sync/spec/CHANGES.md`, in a `spec:` commit of its own. Any other clause your work
  makes wrong or leaves incomplete goes into your report as "spec text due": the clause id, what it
  says, what it should say. The stage writes those texts at the end (task 6).
- **CI rules** for any workflow: `permissions: contents: read` unless the brief says otherwise, no
  secrets, no caches, actions pinned by full commit with the version in a comment,
  `persist-credentials: false`, a `timeout-minutes` on every job, `shell: bash` for bash, no `${{ }}`
  inside `run:` text (through `env:` instead), `bash scripts/ci/toolchain.sh` before any cargo.

## How you work

- Long builds and test runs in the background; read their logs with `tail` and `grep`, never whole.
  Read the parts of files your brief names, not whole large files. Your tokens are the stage's
  budget: spend them on building.
- **Every fix has a test that fails without it;** check that once (revert the fix, see it fail,
  restore it).
- **Your report** (your final message) is what the lead reads, in this order: the commits (hash and
  subject); what you ran and what it printed, one line each; what only CI or the owner's machines can
  check; spec text due; findings for the status file, numbered `<id>-1`, `<id>-2` and so on (what,
  where, why it was left); anything the owner must decide (plan §3.5).

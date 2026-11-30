# Brief R: the real release, the nightly jobs and the cutover runbook (task 7, milestone H10)

Agent R, `opus` at `medium`. Worktree `/home/user/taskdeck-r` (branch `hard-r`), `CARGO_TARGET_DIR`
as the lead's prompt says. Read `README.md` beside this file first, then `SYNC.md` §8 (short; the
release and verification rules), `docs/sync/status/release.md`'s decisions R2, R3, R5 and R6, and the
runbooks in `docs/sync/runbooks/` (the rehearsal's are the model for the cutover's). Commits:
`release:` for `.github/workflows/release.yml`, `nightly.yml`, `scripts/release/`, the runbooks and the
top-level docs; `device:` or `desktop:` for the one build-time value below; `scripts:` for foundation's
checkers if they must learn a new workflow file (say why).

**The owner's words:** "the release workflow builds the non-rehearsal apps (TaskDeck, the default data
folder) for a v* tag I sign and push, with provenance attestations, and keeps its dry run on pull
requests (§6.11 item 1); nightly.yml (the simulator at 10,000 seeds, the fuzz targets); the cutover
runbook (the real relay deployed once, the signed builds installed, the board made from my legacy
folder, the Mac and the phone paired, both recovery sheets printed and retyped, the way back), its
container steps run literally by an agent." Not now: the measurement script, any documentation
rewrite beyond what the cutover needs. Plan §3.4: you never push a tag, never deploy, never create a
real key; a key for a test is a throwaway.

## 1. The release workflow (`.github/workflows/release.yml`)

Today it builds the rehearsal apps on pushes to `day-planner`, on demand and on pull requests (the dry
run), and publishes nothing (`release.md` R5). Keep that, and add the real release:
- **On a pushed `v*` tag only:** the tag must verify as signed by the owner's release key before
  anything builds (`git verify-tag` against a public key or an SSH `allowed_signers` file committed in
  the repository at a path you choose; the owner adds it at the cutover; until then the tag job fails
  closed and says why). The tag's commit must be on `day-planner`.
- **Builds, cache-free:** the Windows and macOS apps named `TaskDeck` with the default data folder
  (no `TASKDECK_USER_DIR_NAME`, so the cutover opens the legacy folder; the bundle identifier
  `app.taskdeck.desktop`), the unsigned release APK (`app.taskdeck.phone`), the relay bundle, and
  `taskdeck-recover` for Windows, macOS and Linux (`device.md` §11.2 item 2 scans it). The same
  proof as today (no test-only trust, both positive controls in the run, `release.md` R6).
- **The release key's fingerprint on the sheet:** `SheetData.release_fp` is empty today
  (`crates/taskdeck-device/src/create.rs`, `src/sheet_print.rs` prints "Release key:"). SYNC.md §5's
  sheet holds the release-signing key's fingerprint: give the build a value for it from the committed
  public key (a build-time environment variable read once, in a commit of its own, the rehearsal and
  dry-run builds printing "none"), and test that the sheet shows it.
- **Provenance:** `actions/attest-build-provenance` for every artifact, in the publishing job alone,
  which alone has `id-token: write`, `attestations: write` and `contents: write`; every other job keeps
  `contents: read`. A GitHub release for the tag with the artifacts and `SHA256SUMS`. Actions pinned
  by commit, no caches anywhere (SYNC.md §8, V1-4).
- **The runbooks:** `install-*.md` gain the verification of a release: `gh attestation verify` with the
  flags of SYNC.md §8 (the signer workflow, the source ref, the source digest from `git verify-tag`,
  `--deny-self-hosted-runners`), then the steps already there (sign on the Mac with `mac-sign.sh`, sign
  the APK with `apk-sign.sh`).

## 2. `nightly.yml`

A scheduled workflow (and `workflow_dispatch`), `contents: read`, no caches: the simulator at 10,000
seeds (`SIM_SEEDS=10000`, the base from the date or the commit, release build, a timeout that fits),
and each fuzz target of the repository (`crates/*/fuzz/`) for a bounded time on a nightly toolchain
pinned by date and used nowhere else (plan §6.11 item 2). A failing seed or crash prints what a
regression file needs. It must not run on pull requests.

## 3. The cutover runbook (`docs/sync/runbooks/cutover.md`)

Short and literal, for the owner, in the rehearsal runbook's style (numbered steps, what to type, what
the owner should see, where to stop), from the rehearsal's runbooks and the owner's list: before
(update the legacy app's data folder backup, check the tools: `node`, the pinned wrangler, `gh`, a JDK
and the build-tools for `apk-sign.sh`); the release signing key made once and its public key committed
through a pull request (the owner's own steps), the tag signed and pushed, the release workflow's run
read; **the real relay deployed once** (`relay/deploy.sh`, the create secret shown once and closed
after the board exists); the signed builds verified and installed on the PC, the Mac (`mac-sign.sh`
reusing the rehearsal's "TaskDeck Local" identity if the owner kept it) and the phone (`apk-sign.sh`
reusing the rehearsal's release key if kept); the board made from the legacy folder ("Create board
from this folder" after `TaskDeck --import-check`), the files set aside named; **both recovery
sheets printed and retyped**, stored apart; the Mac and the phone paired; backups pinned and a first
backup written to two destinations; a restore drill with `taskdeck-recover` into a scratch folder; and
**the way back** (stop the new app, "Export legacy" or the folder set aside, the legacy app opened
again). Each step that can run in a container (tag verification with a throwaway key, `gh attestation
verify` against a dry-run artifact if possible, `deploy.sh --dry-run`, `apk-sign.sh` with a throwaway
key, `taskdeck-recover` on a made-up board, `--import-check` on a fixture): **run it literally** and
record in your report what it printed. What only the owner's machines can run: say so in the runbook's
own words and in your report.

## Done means

`bash scripts/tests/run.sh` passes (foundation's checkers know the new workflow file; if a checker
refuses something these rules require, change the checker in a `scripts:` commit and say why);
`actionlint`-style care by reading: every job's permissions, every `${{ }}` through `env:`; the dry run
on a pull request still builds and verifies everything and publishes nothing (the lead reads its run).

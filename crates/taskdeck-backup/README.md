# taskdeck-backup

The backup format, its writer and its reader.

- Owner: stage `recovery`, then `device` (SYNC_PLAN.md §4). Created as a shell by stage `foundation`.
- Spec: `docs/sync/spec/seal.md` §21 (the format) and `docs/sync/spec/device.md` §15 (scheduling, destinations, re-reading).
- CI: `bash scripts/ci/stage.sh recovery` runs `cargo test --locked -p taskdeck-backup` and
  `cargo clippy --locked -p taskdeck-backup --all-targets -- -D warnings` from the
  repository root, then `bash crates/taskdeck-backup/ci.sh` if that file exists, with
  `CI_STAGE`, `CI_OS` and `CI_WIDE` set (the contract is at the top of
  `scripts/ci/stage.sh`). The stage's own checks go in that `ci.sh`, not in
  `ci.yml`.

## What it holds (stage `hardening`, task 3)

- `write`: `seal`'s `BackupInput` for a nightly file and for a segment from a device's confirmed
  state, history records, bases, log frames, roots, read token and `meta` (device.md §15.2, §15.3,
  DEV-BKP-005); `segment_start` (the start base of §15.2) and `plan_segments` (the 200 MiB split,
  made at bases so that each segment's membership and chain come from a base).
- `names`: the file names of §15.3 and their strict parsing; the writer tag of §2.
- `meta`: the `meta` JSON of §15.3.1, canonical (DEV-BKP-004).
- `retention`: what a `folder` and an `offline` destination keep and delete (§15.6, DEV-BKP-008),
  `offline_receives`, and `delete_before` for `delete_backups_before` (DEV-BKP-009), as pure
  functions over file names and header `written_ms`.
- `restore`: a verified nightly file and segments chained from its head chain (the comparison
  `seal.md` §21.6 step 11 leaves to the caller), then replayed as every device applies the log
  (classification with the files' roots and those the recovery key unwraps, `core`'s apply, Skip,
  `ResetTo`, rules upgrades), ending in a board, `M_K` and the state hash; `push_frames` continues it
  with a top-up's frames (§15.8 step 2); `summary` is what the tool shows of each file.

The device's backup thread (scheduling, destinations, the check of a written file) is builder
B2's, after this.

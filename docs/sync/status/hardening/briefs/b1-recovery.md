# Brief B1: backups and the recovery tool, offline (task 3, milestone H4)

Agent B1, `opus` at `high`. Worktree `/home/user/taskdeck-b1` (branch `hard-b1`),
`CARGO_TARGET_DIR` as the lead's prompt says. Read `README.md` beside this file first. Commits:
`recovery:` for `crates/taskdeck-backup/` and `crates/taskdeck-recover/`; `device:` for the one
public function the tool needs from the device (below); `spec:` for that function's line in
`device.md` §25 and `CHANGES.md` (a cross-crate API); `ci:` or `scripts:` only for the restore drill's
wiring.

**Done properly:** this is data safety and cryptography (the owner: no prototype shortcuts). Stage
`recovery` (plan §6.8) never ran; you build it. The online steps, the scheduling in the device, the
recovery-key change and the desktop's rows are builder B2's (H5), after you: give them an API that
fits `device.md` §15 and §15.8.

## What exists

- `taskdeck-seal` already has the file format and its checks: `write_backup`, `read_backup` (→
  `VerifiedBackup`), `verify_backup_file`, `HistoryRecord` (`crates/taskdeck-seal/src/backup.rs`;
  `seal.md` §21, read §21 whole: it is the contract), `RecoverySeed::to_sheet`/`from_sheet` (§18),
  `wrap_root`/`unwrap_root` (§7), `receipt::classify` (§14). Do not change `seal` unless a defect
  forces it (then a `seal:` commit of its own with its test, and say so).
- `taskdeck-backup` and `taskdeck-recover` are shells. `taskdeck-recover` depends on `taskdeck-device`
  (`device.md` §4.1, §15.8), whose adapters `CoreMachine` and `SealSealer` are public
  (`crates/taskdeck-device/src/adapt/`), and whose local-only writer (`src/local.rs`, §9.3) writes
  today's plain files.
- The desktop already prints the sheet (`src/sheet_print.rs`) from the device's `SheetData`.

## What to build

1. **`taskdeck-backup`: nightly files and monthly segments as functions over a state and a log**
   (`device.md` §15.2, §15.3, §15.3.1, §15.6): from a device's confirmed state (membership bytes,
   board bytes, `B`, `C_B`, state hash), its history records, its log frames and bases, its roots,
   its read token and its metadata, build `seal`'s `BackupInput` for a nightly file and for a segment
   (the start base rules of §15.2, the 200 MiB split of §15.3, DEV-BKP-005); the file names of §15.3
   and their parsing; the `meta` JSON of §15.3.1 (canonical, DEV-BKP-004); the retention choice of
   §15.6 as a pure function over the writer's file names and headers (which to keep, which to delete,
   in a `folder` and an `offline` destination, DEV-BKP-008), and the `delete_backups_before` choice
   by header `written_ms` (DEV-BKP-009). B2 calls these from the device's backup thread; take the
   device's types or plain bytes, whichever keeps the crates' dependency directions as `device.md`
   §4.1 lists them (the backup crate depends on core and seal, not on the device).
2. **The reader's side: a restore.** A verified nightly file (`read_backup` with the sheet's board id
   and recovery keys) gives the state at `b`; segments and frames after it continue it: the chain
   from the previous file's head chain (`seal.md` §21.6 step 11 leaves this comparison to the
   caller), then the replay (classification from the membership at `b` with the file's roots and the
   roots the recovery key unwraps from later rotations' wraps, then `core`'s apply), ending in a board
   and a state hash. A nightly file restores to its own state hash; an older nightly file plus the
   segments up to a newer one restores to the newer one's state hash. Show for each file the writer,
   `written_ms` and the seq of the last control entry, and trust no file over another for its seq or
   date alone (`seal.md` §21.6, the paragraph after the projection).
3. **`taskdeck-recover`, offline:** commands to check a typed sheet (the retype check of `seal.md`
   §18.2: what the user typed reads back, with the board id and the recovery fingerprint shown so the
   user can compare them with the printed sheet); to verify backup files; and to restore a local-only
   data folder from the sheet and a backup (plus segments), which a desktop opens and turns into a
   new board with "Create board from this folder" (`device.md` §15.8 step 3, §18.2). The seed is read
   from the terminal or standard input, never from the command line or a file the tool writes; it is
   zeroized; nothing the tool prints or writes holds it. The output folder must be new or empty. Give
   the tool's library the offline halves of the recovery signer's operations that B2 sends online
   (`device.md` §15.8 steps 4, 5, 7 and 9: sealing the `Fence` entry and the reinstating entry,
   wrapping the missed roots, each checked against its commitment), with tests against `seal`'s
   vectors or round trips where no vector exists.
4. **The device's local-only writer, public:** one function in `taskdeck-device` that writes a board
   as a local-only data folder in today's files (the writer `local.rs` already has), its line in
   `device.md` §25 (a cross-crate API) and in `CHANGES.md`.
5. **The restore drill in CI.** `scripts/gates/recovery.gate` already names the three test targets:
   `--test restore`, `--test forged`, `--test drill` (in either crate); CI's `recovery` job runs
   `scripts/ci/stage.sh recovery` on the three systems, which runs the crates' tests and a `ci.sh` in
   a stage directory if one exists (read its header). The drill runs on a made-up board (a fixture under `fixtures/`, never real
   data): write a nightly file and segments, restore with `taskdeck-recover`, open the folder with the
   device (`import_check`), and compare the state hash with the original's. Tests beside it: every
   backup kind restores to an identical state hash; forged, truncated and re-signed files are refused
   at the step of §21.6 that the spec names (SEAL-BKP-003); a backup of another board or for another
   recovery key is refused.

## Done means

`cargo test --locked -p taskdeck-backup -p taskdeck-recover`, the device crate's tests with and
without `test-trust` (you change one function there), clippy with `-D warnings` on the three, and the
drill pass in your worktree; `bash scripts/spec-coverage.sh recovery` shows what your tests cite
(cite the clause ids of `seal.md` §21 and `device.md` §15 your code meets). Plan §3.4 in full:
`#![forbid(unsafe_code)]` in both crates, secrets zeroized, sizes checked before allocation, nothing
parsed before it is authenticated.

# taskdeck-recover

The offline recovery tool, a binary: reads a backup with the recovery sheet, prints and re-types the sheet, and runs the recovery signer's operations.

- Owner: stage `recovery`, then `device` (SYNC_PLAN.md §4). Created as a shell by stage `foundation`.
- Spec: `docs/sync/spec/seal.md` §12, §13.12, §18 and §21; `docs/sync/spec/device.md` §15.8.
- CI: `bash scripts/ci/stage.sh recovery` runs `cargo test --locked -p taskdeck-recover` and
  `cargo clippy --locked -p taskdeck-recover --all-targets -- -D warnings` from the
  repository root, then `bash crates/taskdeck-recover/ci.sh` if that file exists, with
  `CI_STAGE`, `CI_OS` and `CI_WIDE` set (the contract is at the top of
  `scripts/ci/stage.sh`). The stage's own checks go in that `ci.sh`, not in
  `ci.yml`.

## Use (offline)

```text
taskdeck-recover check-sheet --address <relay address>
taskdeck-recover verify      --address <relay address> <file>...
taskdeck-recover restore     --address <relay address> --out <new or empty folder>
                             --start <nightly file> [<segment file>...]
```

The relay address is the one on the recovery sheet; the board id comes from it, never from a file.
The sheet's 56 characters are typed on standard input after a prompt; they are never an argument,
and nothing printed or written holds them. `check-sheet` is the retype check of `seal.md` §18.2 and
shows the recovery fingerprint and the board id to compare with the sheet. `verify` shows each
file's writer, `written_ms` and the seq of its last control entry: no file is trusted over another
for its seq or date. `restore` writes a local-only data folder in today's files, which a desktop
opens and turns into a new board with "Create board from this folder".

The library (`src/lib.rs`) holds the same steps, and `ops`: the offline halves of the recovery
signer's operations (device.md §15.8 steps 4 to 7 and 9): the `Fence` entry, the reinstatement
offer, the missed roots wrapped to the device, and the reinstating entry. The online steps
(`recovery_online::RecoveryLink`) are builder B2's.

Tests: `restore`, `forged` and `drill` are the gate's targets (`scripts/gates/recovery.gate`);
`ops` and `sheet` beside them. `tests/common` builds a made-up board over `seal` and `core` from
the `small` fixture.

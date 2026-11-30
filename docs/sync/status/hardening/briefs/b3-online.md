# Brief B3: the recovery tool's online steps and the recovery-key change (task 3, milestone H6)

Agent B3, `opus` at `high`. Worktree `/home/user/taskdeck-b3` (branch `hard-b3`, on top of B1's and
B2's work), `CARGO_TARGET_DIR` as the lead's prompt says. Read `README.md` beside this file first.
Commits: `device:` for `crates/taskdeck-device/` and `tests/e2e/`; `recovery:` for
`crates/taskdeck-recover/` and `crates/taskdeck-backup/`; `desktop:` for `src/`.

**Done properly** (cryptography, credentials and data safety, the owner). This is plan §6.7 task 11's
second half and the owner's "the online steps, the recovery-key change". Read B1's and B2's reports
in the lead's prompt and the public items of `crates/taskdeck-backup`, `crates/taskdeck-recover` and
the device's backup code; call them, do not rebuild them.

## What to build

1. **`RecoveryLink`** (`device.md` §15.8 and the API at the end of §25;
   `crates/taskdeck-device/src/recovery_online.rs`, now `unimplemented!()`): `new`, `read_token`,
   `read_after`, `fence`, `reinstate`, `append`, `revoke`, over the device's transport (§10: the
   platform verifier, the constant User-Agent, the budget and backoff, the strict answer parsing),
   with the relay address only from the sheet (DEV-BKP-011), the door as credential where no token
   exists, every admin request signed by the recovery identity.
2. **`taskdeck-recover`'s online steps** (§15.8): the top-up of a verified backup (steps 1 to 3:
   the backup's token or one minted for `dev_R` at epoch 1 then at the refusal's `read_epoch`; the
   chain recomputed for every entry, DEV-BKP-012; `truncated` stops with `device/recovery_truncated`,
   DEV-BKP-013; the restored folder written); fencing the old board once the new one exists (steps 4
   and 5, one re-seal on `gap` or `conflict`); reinstating a revoked device (steps 6 to 11, the
   offer's conditions, DEV-BKP-014 to 016, the undo). B1 gave the tool the offline halves (the sealed
   entries, the wraps): wire them.
3. **A revoked device logs in at every `Connect`** (`device.md` §10.3 case 4, not built): so that a
   device the recovery tool reinstates receives its wraps (`relay.md` §10.3, RELAY-LOGIN-006) and
   reads what it missed (`engine.md` §24.4).
4. **The recovery-key change** (`device.md` §18.5, `engine.md` §26.1, `seal.md` §13.11):
   `begin_recovery_change` (auth), the current sheet typed and checked (`device/sheet_mismatch`), the
   new sheet shown and retyped (`sheet`, `confirm_sheet`), `finish` sealing the `K`-shape entry with
   the current recovery identity, appended with the door (one re-seal on `gap`), `recovery_register`
   only after this device classified it `Accept`, both seeds erased when the flow returns or drops
   (DEV-SHEET-001). B2's backup writers stop until their fingerprint is pinned again.
5. **The desktop's recovery-key row** (`src/`, "not available yet" now): "Change the recovery key",
   desktop only, behind Windows Hello or Touch ID, the current sheet typed, the new sheet printed
   through the OS dialog and retyped (as the create flow's sheet), capture excluded while a seed is
   shown (DEV-PAIR-001's rule).

## Tests

E2e against `relay/standby.js`: the recovery-key change on one desktop, seen on the other (banner
`RecoveryChanged`, its backups stopped until it pins the new fingerprint, then writing again); a
backup older than the head topped up to the relay's head by `taskdeck-recover` and restored, its
state hash equal to a device's; a truncated top-up stopping with its code and changing nothing; a
device revoked by another device reinstated by the tool (it logs in, receives its wraps, reads what
it missed, its edit arrives once); the old board fenced after a restore to a new board, its devices
offered re-pair. Unit tests where a flow does not cross the relay. The desktop's row in a UI or
headless test.

## Done means

The device crate's tests with and without `--features test-trust`, clippy on both, `bash
tests/e2e/ci.sh`, the recovery crates' tests and the root package's tests pass in your worktree;
`scripts/gates/recovery.gate`'s rows run. Spec text due in your report; a cross-crate API change is a
`spec:` commit with `CHANGES.md`'s line.

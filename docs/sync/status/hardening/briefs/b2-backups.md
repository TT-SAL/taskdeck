# Brief B2: backups in the device and on the desktop (task 3, milestone H5)

Agent B2, `opus` at `high`. Worktree `/home/user/taskdeck-b2` (branch `hard-b2`, on top of B1's
work), `CARGO_TARGET_DIR` as the lead's prompt says. Read `README.md` beside this file first.
Commits: `device:` for `crates/taskdeck-device/` and `tests/e2e/`; `desktop:` for `src/`; `recovery:`
only for a fix in B1's crates (say why).

**Done properly** (data safety, the owner). This is plan §6.7 task 11's first half: the backups that
any awake desktop writes (the owner: "nightly files and monthly segments from any awake desktop").
The contract is `device.md` §15.1 to §15.7: read them whole (they are short), and `seal.md` §21.1 to
§21.5. B1 built the files' functions (`crates/taskdeck-backup`) and the offline tool
(`crates/taskdeck-recover`): read B1's report in the lead's prompt and the crate's public items;
call them, do not rebuild them. The online steps, the recovery-key change and the revoked device's
login are builder B3's, after you.

## What to build

1. **The backup thread** (§15.1 to §15.3): only a desktop (Windows, macOS) in synced mode writes; the
   six conditions of §15.1 in order, the first failing one reported with its code; the schedule of
   §15.2 (300,000 ms after `open`, then every 600,000 ms, and at `backup_now`; nightly at the first
   chance after 03:00 local or after a day off; a segment per UTC month from the base rules of §15.2);
   the inputs of §15.3 through B1's functions; each destination written and checked as §15.3.2
   (temporary name, sync, rename, sync the directory, read back, SHA-256, `verify_backup_file` with
   this device's signing key); `last_nightly_day` and `last_segment` in `device.tdk`. The thread never
   blocks the sync thread and is stopped by `shutdown`.
2. **The backup-read token** (§15.4, DEV-BKP-006): minted per writer and epoch through the transport
   (`relay.md` §12.11), stored in `device.tdk`, never a role-1 token in a file.
3. **The pinned recovery fingerprint** (§15.5, DEV-BKP-007): pinned at create (§18.1), by
   `pin_recovery_fingerprint(typed)` on another desktop, cleared to "pin needed" on
   `Notify(RecoveryKeyChanged)`, backups stopped with `device/backup_unpinned` until pinned again.
4. **Destinations, retention, status, alarms** (§15.6): `backup_destinations`,
   `set_backup_destinations` (at most 4, absolute, outside the data folder, a writable directory),
   `backup_status`, `backup_now`, `delete_backups_before` (after `Notify(PurgeBackups)`), each now
   `unimplemented!()` in `crates/taskdeck-device/src/lib.rs`; retention through B1's choice function;
   the two alarms `backup_failed` and `backup_stale`; nothing outside this writer's name patterns is
   ever touched. `history.tdk` complete from seq 1 on a device that joined from a snapshot (§15.7): if
   it is not built yet, build it (a paired desktop must be able to write backups).
5. **`taskdeck-devicectl`:** the commands an e2e test needs for these calls (`device.md` §19).
6. **The desktop's rows** (`src/`, the SYNC section's "not available yet" rows for backups): the
   destinations (add a folder through the OS folder picker the app already uses for folders, remove),
   per-destination status and the overall reason, the two alarms, "Back up now", the fingerprint to
   pin when needed (typed or compared from the printed sheet, on this desktop's own screen), and the
   purge's "delete old backups" prompt.

## Tests

E2e (`tests/e2e/`, against `relay/standby.js`): a desktop-platform devicectl with a folder
destination writes a nightly file and, after a month boundary on its manual clock, a segment; each
file passes `verify_backup_file`; the retention keeps exactly the §15.6 set after a run of days;
another writer's file and a foreign file in the folder are untouched; a paired second desktop pins
the fingerprint and writes its own files with its own tag; **the restore drill end to end:**
`taskdeck-recover` restores the device's newest nightly file (and its segments) into a new folder,
the device opens that folder (`import_check`), and the state hash equals the writing device's. Unit
tests for the conditions and the schedule. The desktop's rows in a UI or headless test.

## Done means

`cargo test --locked -p taskdeck-device` with and without `--features test-trust`, clippy on both,
`bash tests/e2e/ci.sh`, the recovery crates' tests, and the root package's `cargo test --locked
--lib` and headless flows pass in your worktree. Spec text due in your report; a cross-crate API change
(a new facade call or type) is a `spec:` commit with `CHANGES.md`'s line.

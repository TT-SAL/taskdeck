# Stage `device`: where the parts did not fit

Every case met while the real core, seal and relay are wired into the engine, or where a spec is wrong, unclear or silent, in the order met. Format: `briefs/README.md`. The lead's judgement of each is in `../device.md` ("Where the parts did not fit").

## f1-1. `seal::Membership` is not `Clone` and exposes too little for the view
- Kind: misfit
- Where: engine.md §6.1 `type Membership: Clone`, §6.2 `MembershipView`; seal.md §26 `Membership`; `crates/taskdeck-device/src/adapt/membership.rs`
- Says / does: the engine needs a `Clone` membership and every field of seal.md §13.1 in the view (epoch_seq, clocks, home, purge_seq, commitments, pending_override, last_reset, skips, ctl_seqs); seal's `Membership` has no `Clone` (its `dup` is crate-private) and public accessors only for board, epoch, rules, devices, current_recovery and device_no.
- Done here: `SealMembership` holds the seal value in an `Arc` with its canonical bytes; a second reader of the §13.2 layout (`Fields::parse`, bounds-checked, run only on bytes seal accepted or wrote) gives the view and `c_e`.
- Proposed fix: seal change: `impl Clone for Membership` (it holds no secret, SEAL-MEM-003) and read accessors for the §13.1 fields, or a public read-only fields struct; then `Fields` goes.
- Evidence: `adapt::seal_sealer::tests::the_view_agrees_with_seal_and_the_bytes_round_trip`

## f1-2. `seal::Receipt` lacks the engine receipt's `author`, `ctr`, `frame_hash` and `keys_changed`
- Kind: misfit
- Where: engine.md §6.1 `Receipt`; seal.md §26 `Receipt { learned_root, .. }`; `SealSealer::classify`
- Says / does: the engine's receipt carries the header's author and counter, the frame hash and whether a secret changed; seal's carries `learned_root` and none of the others.
- Done here: author and counter from `frame_header` (zero when step 1 fails, as the fake), the hash from `frame_hash`; `keys_changed` is true when the adapter stores a root it did not hold (the own wrap's, or a missed wrap's) or removes a pending root.
- Proposed fix: none needed; engine.md §6.1 `classify` could say that `keys_changed` is the adapter's, from `learned_root`, the pending root and the missed wraps.
- Evidence: `adapt::seal_sealer::tests::classify_is_repeatable`, `an_own_rotation_is_pending_until_accepted`

## f1-3. seal has no opener for one own frame, which `open_own` needs
- Kind: seal-fault
- Where: engine.md §6.1 `open_own` (used by §11.3's reconcile, rows "`open_own` returns …" and "`open_own` fails"); seal.md §26; `SealSealer::open_own`
- Says / does: `open_own` opens a frame this device signed under any root it holds; seal.md §26 offers no function that verifies and opens one frame outside `classify`, whose step 5 needs a membership with the author's counter at `ctr − 1`.
- Done here: a frame this process sealed is found by its hash; any other own frame is opened by `classify` on a probe state built from `M_K` (this device current at `ctr − 1`, the frame's epoch as the current one), so seal's own steps 1 to 11 (signature, AEAD under a held root, unpadding) run, and the opened `entry_id` is taken whatever the later steps say.
- Proposed fix: seal change: `open_own_frame(keys: &DeviceKeys, board: &BoardId, roots: &dyn Fn(u32) -> Option<&EpochRoot>, frame: &[u8]) -> Result<Plain, SealError>` (§14.2 steps 1, 2, 4, 8 to 11 for the device's own key); then the probe goes.
- Evidence: `adapt::seal_sealer::tests::open_own_opens_an_own_frame_in_a_new_process`

## f1-4. The Genesis item's state hash needs `M_1`, which seal cannot compute before seq 1 exists
- Kind: spec-silent
- Where: device.md §18.1 step 4 ("the state hash of the genesis board and `M_1`"); seal.md §12.2, §13.3; `SealSealer::create`
- Says / does: the creating device puts `state_hash(board, M_1)` into the Genesis item; `M_1` is what classifying that frame produces, and seal's `Membership::genesis` is crate-private, so seal gives no `M_1` before the frame is sealed.
- Done here: `create` lays `M_1` out by §13.3 (`Fields`), has seal's parser judge it, and hashes it; a test compares it with the `M_1` that `classify` returns and the item's hash with ENG-HASH-001 of it.
- Proposed fix: seal change: a public `genesis_membership(salt, recovery, device, commit, at_ms) -> Membership` (or `Genesis` item → `M_1`); device.md §18.1 step 4 names it.
- Evidence: `adapt::seal_sealer::tests::the_genesis_state_hash_covers_the_m1_classify_produces`

## f1-5. A genesis snapshot cannot be built: its body depends on the frame that names it
- Kind: spec-wrong
- Where: device.md §18.1 step 4 (a non-empty genesis board's snapshot at `S = 1`, purpose 3); seal.md §12.2 `snapshot`, §20.4 (`chain` is `C_S`; `history` one record per seq of `M_S.ctl_seqs`, the first at seq 1, SEAL-BLOB-006)
- Says / does: the body at `S = 1` must hold `C_1` and the history record of seq 1, both of which contain the Genesis frame's hash; the Genesis item in that frame holds the snapshot's `sha256`. `seal_snapshot` refuses a body whose history is not exactly `[1]`.
- Done here: `SealSealer::create` builds only a Genesis without `snapshot` (source `Empty`); the other `CreateRequest` sources wait for the spec.
- Proposed fix: spec change (seal.md §20.4, §20.5, §12.2): a genesis snapshot (`S = 1`, purpose 3) carries `chain` = 32 zero bytes and an empty history, which the reader replaces by `C_1` and the record of seq 1 from the log it holds; or the genesis board travels in a first `cmd`-like import entry instead.
- Evidence: seal.md §20.4 table and `taskdeck_seal::seal_snapshot` (`crates/taskdeck-seal/src/blob.rs`, the `starts_at_1` check)

## f1-6. `rebind`'s origin state: layout and a mismatched `device_no`
- Kind: decision
- Where: engine.md §5.1 `rebind`; device.md §8.3 (origin state `device_no u16 ‖ next_item u64 ‖ next_block u64`); `CoreMachine::rebind`
- Says / does: engine.md does not say what `rebind` answers for an origin state that is not the adapter's encoding, or one minted for another `device_no` than `to_device_no`.
- Done here: both are `SmError { code: "device/record_format" }` and nothing is rebound; core's `core/bad_id` (no number left) passes through.
- Proposed fix: engine.md §5.1 `rebind` row: "an error when `origin_state` is not this adapter's encoding of a minter for `to_device_no`".
- Evidence: `adapt::core_machine::tests::rebind_refuses_an_origin_state_that_is_not_the_new_identitys`

## f1-7. The identity export does not carry the board id
- Kind: spec-silent
- Where: device.md §6.4.7; `SealSealer::open`
- Says / does: kind 7 holds keys, roots, pending roots and the anchor; the anchor names the board only on the creating device. Every later `open` needs the board id (chain zero, sealing, AD) from elsewhere.
- Done here: `SealSealer::open(board_id, identity, history)` takes it from the caller, which is the store (the sealed files bind board and `dev`, seal.md §19).
- Proposed fix: device.md §6.4.7 or §17.2: "the board id comes from the identity directory (`active.tds`)", or a `board_id[16]` field in kind 7.
- Evidence: `adapt::seal_sealer::tests::the_identity_export_round_trips`

## f1-8. The genesis anchor is kept, not dropped when seq 1 is accepted
- Kind: decision
- Where: device.md §6.4.7 (`anchor` "present on the creating device until seq 1 is accepted"); engine.md §6.1 `classify` repeatable, §19.8; `SealSealer::classify`, `forget_roots_below`
- Says / does: dropping the anchor at the acceptance of seq 1 makes that classification unrepeatable, and a crash after the `WriteIdentity` without it and before the checkpoint at 1 is durable leaves a folder whose `Start` with `Bootstrap::Genesis` cannot classify seq 1 again (`engine/bad_genesis`). The anchor holds nothing beyond `R_1`, which `roots` hold anyway.
- Done here: the anchor stays for the identity's life; `forget_roots_below(e)` with `e > 1` drops it with `R_1` (a purge).
- Proposed fix: device.md §6.4.7: "present on the creating device until a purge deletes `R_1`".
- Evidence: `adapt::seal_sealer::tests::forgetting_roots_drops_the_anchor_with_r1`

## f1-9. A 17th pending rotation
- Kind: decision
- Where: device.md §6.4.7 (`n_pending` 0 to 16); `SealSealer::seal`
- Says / does: nothing says what `seal` does when 16 own rotations are pending.
- Done here: `seal` refuses a 17th `Rotate` with `device/pending_roots` before it draws anything.
- Proposed fix: device.md §6.4.7 names the code.
- Evidence: `crates/taskdeck-device/src/adapt/seal_sealer.rs`, `PENDING_FULL`

## f1-10. `seal::SealedBlob` has no inflated length
- Kind: misfit
- Where: engine.md §6.1 `SealedBlob.inflated` (it goes into `SnapInfo.inflated`, which the exact open compares); seal.md §26 `SealedBlob { id, bytes, sha256, parts }`
- Says / does: seal knows the body's length before compression and does not return it.
- Done here: the adapter computes it from the §20.4 layout (`inflated_len`); a test opens the blob with `exact = true` against it.
- Proposed fix: seal change: `seal_snapshot` returns the inflated length (a field of its result).
- Evidence: `adapt::seal_sealer::tests::a_snapshot_seals_and_opens_in_both_modes`

## f1-11. `reset` also fails with `core/cap`
- Kind: spec-unclear
- Where: engine.md §5.1 `reset` ("an error only for a rules version this build lacks"); core.md §11.3, CORE-RULES-005; `CoreMachine::reset`
- Says / does: core's `reset` returns `core/cap` when `notes_rev` is at 2^53 − 1 and cannot be raised.
- Done here: passed through as `SmError { code: "core/cap" }`; the engine treats any `reset` error as `engine/local_fault`.
- Proposed fix: engine.md §5.1 `reset` row: "or `core/cap` when the notes revision cannot be raised (core.md §11.3); both are the local fault".
- Evidence: `adapt::core_machine::tests::reset_fails_at_the_last_notes_revision`

## f1-12. SEAL-FRAME-005 and a counter cleared for re-sealing
- Kind: spec-unclear
- Where: seal.md SEAL-FRAME-005 ("at most once" per author and counter); engine.md §11.3 (frames cleared for re-sealing), ENG-SEALER-005; `SealSealer::seal`
- Says / does: the engine may ask for another entry, or the same entry under a newer epoch, under a counter whose frame it cleared; "at most once" reads as forbidding it.
- Done here: as the fake: the same entry under the same epoch gets the stored bytes; another entry or epoch is sealed anew and replaces the stored sealing (memory only).
- Proposed fix: SEAL-FRAME-005: "… once for one entry and epoch; an entry the engine cleared for re-sealing (engine.md §11.3) is sealed anew".
- Evidence: `adapt::seal_sealer::tests::sealing_the_same_entry_again_returns_the_same_bytes`

## f1-13. Which supported rules the sealer classifies with
- Kind: decision
- Where: engine.md §6.1 `classify` ("its build's supported rules"); seal.md §14.1 `supported_rules`; `SealSealer`
- Says / does: the `Sealer` trait gives the sealer no access to `SM::supported_rules`.
- Done here: the sealer takes `taskdeck_core::apply::SUPPORTED_RULES`, the same build's list.
- Proposed fix: none.
- Evidence: `crates/taskdeck-device/src/adapt/seal_sealer.rs`, `SealSealer::blank`

## f1-14. Roots and SEAL-KEY-013 where no membership is at hand
- Kind: decision
- Where: SEAL-KEY-013; engine.md §6.1 `open_snapshot` (no membership argument); `SealSealer::open`, `open_snapshot`
- Says / does: `open_snapshot` derives `K_snap` with no membership to check the root against; `open` reads roots from the identity file.
- Done here: a root enters the sealer only checked (by `classify`, by `unwrap_root` against `m`'s `c_e`, or `R_1` of its own genesis); roots read back from `identity.tdk` (sealed under `L_d`) are trusted as checked when learned. `seal` and `seal_snapshot` check the root against `m` again.
- Proposed fix: none; device.md §24's SEAL-KEY-013 bullet could say "checked when learned".
- Evidence: `SealSealer::checked_root`

## f1-15. The control history is held whole in memory
- Kind: decision
- Where: device.md §15.7 ("the adapter then drops the body's history"), §6.4.8; engine.md §6.1 `seal_snapshot` (the history up to `S`); `SealSealer::history`
- Says / does: `seal_snapshot` needs every record from seq 1, so a sealer that drops records cannot seal snapshots.
- Done here: the sealer keeps every record (from `open`, from each accepted control entry, from opened snapshots) and `history()` lists them for the store to write those above `history.tdk`'s last seq.
- Proposed fix: none now; F2 may read `history.tdk` on demand instead if memory matters (at most 1,048,576 records).
- Evidence: `adapt::seal_sealer::tests::an_own_rotation_is_pending_until_accepted` (history holds 1 and 2)

## f2-1. The engine's records have no `serde`, so `record_json<T: Serialize>` cannot write them
- Kind: misfit
- Where: device.md §6.5, §25 `store::record_json`; engine.md §37 (`Registry`, `OutboxRecord`, `Meta` and their parts); `crates/taskdeck-device/src/store/rjson.rs`
- Says / does: §6.5 maps the engine's Rust types to canonical JSON and §25 gives `record_json<T: serde::Serialize>`; none of `taskdeck_sync`'s record types implement `Serialize`, and the derive's output (`null` for `None`, externally tagged enums in Rust case) is not §6.5's mapping anyway.
- Done here: the mapping is written out over `serde_json::Value` (trait `Rj`, one impl per type of §37, about 30), encoded and parsed with `taskdeck_core::canon`. `record_json`/`from_record_json` stay generic for the device's own records.
- Proposed fix: device.md §25: name the three functions `registry_json`, `outbox_record_json`, `meta_json` (and their readers) instead of a generic `Serialize` bound; or engine derives behind a feature, with §6.5's attributes.
- Evidence: `store::tests::record_json_is_canonical_and_strict`

## f2-2. §6.5 maps `Option<T>` only as a named field
- Kind: spec-unclear
- Where: device.md §6.5 table, first row
- Says / does: "a field of type `Option<T>` that is `None` is absent"; an `Option` in a tuple, a `Vec` or a tuple variant has no mapping. Today every `Option` of §37's records is a named field.
- Done here: `rjson` maps `Option` only as a field (`Obj::o`, `Fields::o`); an `Option` elsewhere would not compile.
- Proposed fix: §6.5: "`Option<T>` occurs only as a named field; a new record type that needs one elsewhere extends this table."
- Evidence: `store::tests::record_json_is_canonical_and_strict`

## f2-3. When a log segment is closed
- Kind: spec-unclear
- Where: device.md §6.1 last paragraph, DEV-STORE-003
- Says / does: "a segment is closed when it holds 16,384 entries or 67,108,864 bytes"; silent on whether one `AppendLog` may cross the count, and on which bytes count.
- Done here: an `AppendLog` is cut at the entry boundary, so a segment holds at most 16,384 entries; the bytes are the file's length, checked before each page record, so a segment may pass 67,108,864 bytes by one page record. `IdentityStore::append_log`.
- Proposed fix: §6.1: "a page record never crosses a segment's 16,384th entry; a segment whose file has reached 67,108,864 bytes takes no further page."
- Evidence: `store::tests::segments_roll_over_truncate_and_quarantine` (the second segment starts at 16,385)

## f2-4. `device.tdk`'s fields that the store does not own
- Kind: decision
- Where: device.md §16 table; `store::settings::DeviceSettings`
- Says / does: the record has 16 fields; the store reads `device_name`, `log_floor`, `floor_chain`, `minter`, `history_complete`; the rest (tokens, backup, look, requests, ...) are the transport's, the fetchers', the backups'.
- Done here: those five are typed and checked; the others are carried verbatim in `DeviceSettings::other`, checked only by name and by the canonical parser (which refuses a field written at its default). The relay `tokens` are secrets held in plain `serde_json::Value`s, which nothing in the spec forbids (SEAL-FILE-004 names kind 7 only).
- Proposed fix: none; the tasks that own them type them (F3 the tokens and `requests`, in `Zeroizing` for the token).
- Evidence: `store::tests::settings_round_trip_with_defaults`

## f2-5. The `FileLayer` has no lock, and the test key stores write outside it
- Kind: spec-silent
- Where: device.md §7.1 (DEV-FILE-001 "every file system call through its `FileLayer`"), §5.2, §12.6
- Says / does: the lock is a held `File` with `try_lock`, which no `FileLayer` call gives; a key store keeps its own files (§12.5 says so for `AndroidKeyStore` only).
- Done here: `store::take_lock` uses `std::fs` directly; `FileKeyStore` writes `<dir>/<board>-<dev>.testkey` with `std::fs` by the replace steps. Neither is a write boundary of `CrashFiles`.
- Proposed fix: §7.1: "the lock file (§5.2) and the key stores' files (§12) are outside the `FileLayer`."
- Evidence: `store::tests::a_second_open_of_a_locked_folder`, `keystore::tests::file_key_store_round_trips`

## f2-6. No code for a failed store write
- Kind: spec-silent
- Where: device.md §7.3, §7.4, §21
- Says / does: a failed write boundary of a `Persist` delivers `PersistFailed` (no code); a failed write at open (removing `*.tmp`, truncating a torn tail, renaming a quarantined file) has no code at all. `device/write_failed` is "a plain-file write failed".
- Done here: both use `device/write_failed`; the persist error only feeds `PersistFailed`, the open error is returned by `IdentityStore::open`.
- Proposed fix: §21: widen `device/write_failed` to "a write to the data folder failed", raised by `open` too.
- Evidence: `store::tests::a_failed_write_stops_the_store`

## f2-7. The quarantine stamp's zone, and how its age is read
- Kind: spec-silent
- Where: device.md §7.4 (`<name>.corrupt-<YYYYMMDD-HHMMSS>`), §7.5 (removed after 30 days "by the device clock")
- Says / does: the zone of the stamp is not stated (§18.2's `pre-sync-` stamp is local time); nor whether the age is the stamp's or the file's modification time.
- Done here: UTC of the device clock (`now_ms` passed to `open`), and the age is read from the stamp in the name (`identity_dir::stamp`, `stamp_ms`).
- Proposed fix: §7.4: "the stamp is UTC of the device clock; §7.5 reads the age from it."
- Evidence: `store::tests::corrupt_files_at_open` (a 2020 stamp removed, a recent one kept)

## f2-8. Absent files at open other than `checkpoint.tdk` and `meta.tdk`
- Kind: spec-silent
- Where: device.md §7.4, the paragraph after the second table
- Says / does: only the absence of `checkpoint.tdk` and `meta.tdk` is ruled.
- Done here: `device.tdk` and `identity.tdk` absent are `device/store_corrupt` (both are written at creation); `bootstrap.tdk` absent with no checkpoint is `device/store_corrupt` (kind 17); an absent append file (`hashes.tdk`, `outbox.tdo`, `notices.tdk`, `history.tdk`, any segment) is empty, since the append procedure creates it at its first record.
- Proposed fix: §7.4: list those cases.
- Evidence: `store::tests::every_persist_op_through_disk_and_back` (the first reopen has no append file)

## f2-9. A `bootstrap.tdk` left beside a checkpoint
- Kind: decision
- Where: device.md §7.3 `WriteCheckpoint` ("then, if `bootstrap.tdk` exists, remove it"), §7.4 order (bootstrap before checkpoint)
- Says / does: a crash between the checkpoint's rename and the bootstrap's remove leaves both; §7.4 does not say which wins or whether to finish the remove.
- Done here: when `checkpoint.tdk` exists, `bootstrap.tdk` is not read (`Loaded.bootstrap` absent, a damaged one not reported) and is removed by the next `WriteCheckpoint`; no removal at open, so DEV-FILE-011 holds.
- Proposed fix: §7.4: "`bootstrap.tdk` is read only when there is no checkpoint."
- Evidence: `store::tests::every_persist_op_through_disk_and_back`

## f2-10. A gap in the log above the checkpoint
- Kind: spec-silent
- Where: device.md §7.4, DEV-STORE-006
- Says / does: DEV-STORE-006 binds the writer; §7.4 does not say what a reader does with records above the checkpoint that are not consecutive from `board_seq + 1` (a removed or renamed segment).
- Done here: such a tail is `device/store_corrupt` naming kind 1; below the checkpoint a gap (a quarantined segment) is allowed and those seqs are absent from `Loaded.chains`. Within a segment the pages must continue from the name's seq (else `record_format`).
- Proposed fix: §7.4: "the records above the checkpoint's seq must be consecutive from `board_seq + 1`, else `device/store_corrupt`."
- Evidence: `store::tests::segments_roll_over_truncate_and_quarantine`

## f2-11. How the store finds the history records of §8.3
- Kind: decision
- Where: device.md §8.3 rows 1 and 2, DEV-RUN-003, DEV-RUN-006; `IdentityStore::persist(ops, history)`
- Says / does: the store must write the history records of accepted control entries after an `AppendLog` and a snapshot's before the first `WriteCheckpoint`; it does not know which `Persist` follows a snapshot open.
- Done here: `persist` takes the sealer adapter's `history()` (ascending). After an `AppendLog` it appends the records above `history.tdk`'s last seq and at or below the op's last seq; before every `WriteCheckpoint` those at or below its `board_seq`. A snapshot's records (all at or below `S`) thus go before the rejoin's checkpoint, and nothing is written twice.
- Proposed fix: none.
- Evidence: `store::tests::history_records_follow_the_log_and_the_checkpoint`; `adapt::flow_tests::genesis_edit_restart_edit_on_disk` (history.tdk equals the sealer's after the restart)

## f2-12. `KeyLost` cannot show the old device's name
- Kind: spec-wrong
- Where: device.md §12.6 ("shows the old identity's board, `dev`, device name (from `store.tds` and the plaintext headers)"), §5.4 table row `KeyLost`
- Says / does: `store.tds` (§6.2) holds board, `dev`, key store kind and `created_ms`; the sealed headers hold `dev` and `board_id`. The device name is only in `device.tdk`, sealed under `L_d`, which is lost.
- Done here: `FolderState::KeyLost` carries the `StoreDescriptor` only.
- Proposed fix: either drop "device name" from §12.6, or add a `device_name vb8` to `store.tds` (and its length to §6.2, §22).
- Evidence: device.md §6.2 table

## f2-13. `read_identity_dir` has no build id, clock or file layer
- Kind: spec-unclear
- Where: device.md §25 `store::read_identity_dir(dir, l_d) -> (Loaded, Vec<HistoryRecord>)`
- Says / does: no caller is named; it cannot fill `Loaded.build_id`, has no device clock for the quarantine stamp and no `FileLayer`, and reading at open writes (tmp removal, tail truncation, quarantine).
- Done here: implemented over `OsFiles` and `IdentityStore::open`, with the board and `dev` of the directory's `store.tds`, an empty `build_id` and the system clock; documented as writing what §7.4 writes.
- Proposed fix: §25: name its caller, or replace it by `IdentityStore::open`.
- Evidence: `crates/taskdeck-device/src/store.rs` `read_identity_dir`

## h-1. The standby's origin must name its port, which port 0 only learns after the start
- Kind: misfit
- Where: relay.md §17.2 (`TD_RELAY_ORIGIN`, `TD_LISTEN`), §5.4 (the origin of an address is `https://` and its host, with the port); `relay/standby.js` `startStandby` (the origin is read once, by `makeConfig`); device.md §20.1, §19.1 (a relay on `127.0.0.1`, port 0).
- Says / does: a device derives the relay origin it signs in its login from the host of the relay address, which for the standby on loopback is `127.0.0.1:<port>` (§5.4, port written when not 443). The standby checks the login against the origin it was configured with. With `listen: '127.0.0.1:0'` the port is known only after `startStandby` returned, but the origin is needed to call it.
- Done here: `tests/e2e/harness/standby.rs` reserves a free loopback port (bind to port 0, read it, release it), starts the standby on that port with origin `https://127.0.0.1:<port>`, and retries up to five times if the port was taken in between. A small race remains, retried.
- Proposed fix: relay change: when `startStandby` is given `origin` with port `0` (or a `{port}` placeholder, or no origin and an `originFromListen` option), it takes the bound port into the origin after `listen`; or `startStandby` accepts `origin` as a function called with the port. Either removes the race for every test that wants port 0.
- Evidence: `smoke::standby_origin_names_its_own_host`.

## h-2. Decision: the harness stops the standby by closing its standard input
- Kind: decision
- Where: relay.md §17.2 (the standby serves until `SIGTERM`); `tests/e2e/harness/standby.rs`.
- Says / does: `node standby.js` stops on `SIGTERM` and prints nothing, so the port cannot be learned from it. The harness launches `startStandby` through `node --input-type=module -e`, which prints its `url` as one line and stays up until its standard input ends.
- Done here: `Standby::stop` (and drop) closes the child's standard input and waits up to 10 s, then kills it. Std's `Child` has no portable way to send `SIGTERM` without `unsafe` or a dependency, and the end of standard input also stops the standby if the test process itself dies.
- Proposed fix: none.
- Evidence: `smoke::standby_serves_several_requests_and_refuses_an_unknown_route`.

## h-3. §19.2 does not say how a result sits in the answer, nor what `wait` and an unknown `cmd` do
- Kind: spec-unclear
- Where: device.md §19.2 (the Answer line and the table's Result and Arguments columns); §17.3 (`wait_for_change(since_any, timeout_ms)`).
- Says / does: an answer is `{"id", "ok": true, ...result}`, which the harness reads as the result's fields at the top level (`{"id": 3, "ok": true, "wall_ms": …}`); for results the table calls "the status as record JSON", `Submitted`, "the counters", "a ticket" the spec does not say whether they are flattened into the answer or under one key. The table gives `wait` the argument `since` where §17.3 has `since_any`, and the counters as `Changes` (§17.3) whose field names the harness assumes to be the answer's top-level fields (`any`, `view`, …). `{"id": 0, "ok": false, "error": "device/ctl_request"}` is the answer to an invalid line; the answer to a valid line with an unknown `cmd` is not stated (the stand-in used by the harness's tests answers it with its own id and the same code).
- Done here: the typed helpers return the whole answer line and read `canonical`, `state_hash`, `sheet`, `address`, `recovery_fp`, `code`, `wall_ms`, `any` at the top level; `wait` sends `since` and `timeout_ms`. F3 writes the device; if it differs, the helpers of `tests/e2e/harness/ctl.rs` change, not the tests.
- Proposed fix: spec change in §19.2: "a result's fields are written in the answer beside `id` and `ok`; a record is written as its JSON object, `Submitted` and tickets as the fields of their records; `wait`'s answer is the fields of `Changes`; an unknown `cmd` is answered `{"id": <id>, "ok": false, "error": "device/ctl_request"}`".
- Evidence: `smoke::ctl_drives_a_device_by_the_protocol` (against the stand-in; no device exists yet).

## f3-1. The manual clock starts ten months before the standby's clock, and the clock guard blocks composing
- Kind: misfit
- Where: device.md §19.1 (`--clock manual`, "starting at 2026-01-05T12:00:00Z"), engine.md §27.2 (ENG-CLOCK-002), relay/standby.js (`now = Date.now`)
- Says / does: the standby stamps `relay_now` with the real clock, the device's manual clock starts at 2026-01-05; the skew is months, so the engine refuses every `Enqueue` with `engine/clock_unconfirmed` and composes no beat. `confirm_clock` does not help: the confirmation lasts only while the skew stays within five minutes of the confirmed one, and every `clock advance_ms` moves it.
- Done here: the end-to-end tests set each device's manual clock to the real time right after it starts (`clock set_ms`), and `set_ms` moves `wall_ms` alone, not `mono_ms`, so that the jump is not months of monotonic time (`ctl::ManualClock`). A test's steps (30 s per poll) keep the skew under an hour.
- Proposed fix: device.md §19.1: "`--clock manual` starts at the host's clock when `run` starts (or at `--clock manual:<ms>`); `clock set_ms` sets the wall clock and leaves the monotonic clock; `advance_ms` moves both." Or the harness gives the standby a clock the test drives (`startStandby({ now })` exists).
- Evidence: `tests/e2e/first_sync.rs` before the change: `{"error":"engine/clock_unconfirmed","id":16,"ok":false}` answering the first `submit`

## f3-2. Decision: with `test-trust`, a loopback host is reached over `http`, chosen by the host
- Kind: decision
- Where: device.md §11.1 item 1, DEV-NET-001, DEV-TRUST-004; `RelayTarget { host, door, home_gen }` (engine.md §37) carries no scheme; `net::http::origin_for`, `create::relay_host`
- Says / does: §11.1 allows `http` relay targets on `127.0.0.1`, `[::1]` or `localhost`; a stored relay target has only a host, so nothing records which scheme a board was created with.
- Done here: with the feature, a host whose name is `127.0.0.1` or `localhost` is reached over `http`, every other over `https`; without it, every host over `https`. `begin_create` takes `https://host`, a bare host, or (with the feature, loopback only) `http://host`; any other `scheme://` is `device/insecure_url`. `[::1]` cannot be a host of `seal.md` §5.4 (no brackets), so it is not offered. The login origin stays `relay_origin(host)` = `https://<host>`, which is what the standby signs (h-1).
- Proposed fix: device.md §11.1 item 1: "the scheme is not stored: with the feature, a relay target whose host is `127.0.0.1` or `localhost` (with any port) is reached over `http`; `[::1]` is not a host of `seal.md` §5.4."
- Evidence: `net::http::tests::origins`; `first_sync::one_device_round_trip`

## f3-3. `board` in devicectl: the state hash exists only for the confirmed state
- Kind: spec-unclear
- Where: device.md §19.2 row `board` ("`view().board()`", "the board bytes and the state hash with the current membership")
- Says / does: `view().board()` is the pending view (§4.4), which has no membership seq to hash with; engine.md §18 defines the state hash of a confirmed state and `M_B`.
- Done here: `board` answers the confirmed board's canonical bytes and `state_hash(1, board_hash, M_B)`, from the published view (`Published::confirmed_state`, a new read beside `board()`); in local-only mode it is `device/needs_sync`.
- Proposed fix: §19.2: "`board` | `view().confirmed_state()` | the confirmed board's bytes and the state hash of it and `M_B`"; add `Published::confirmed_state(&self) -> Option<(&[u8], [u8; 32])>` to §25.
- Evidence: `first_sync::one_device_round_trip` (equal before and after the restart)

## f3-4. Decision: the https thread starts at the first HTTPS request in any mode
- Kind: decision
- Where: device.md §4.2 (`taskdeck-https`: "synced mode, at the first HTTPS request"), §18.1 steps 3 and 8, §18.3 (the joining device's requests), DEV-THREAD-002
- Says / does: a create and a join send requests before the device is in synced mode, and the sync thread may not do network I/O.
- Done here: one `taskdeck-https` thread per facade, started at the first request of any mode (`runtime::Net::submit`), joined by `shutdown`. Engine effects, the create flow's `door` and `create` (waited for on the caller's thread) and both pairing machines' requests (answered to the sync thread's queue) all go through it, one at a time in queue order.
- Proposed fix: §4.2 table, `https` row, Started: "at the first HTTPS request, in any mode".
- Evidence: `first_sync::one_device_round_trip`

## f3-5. Decision: a token the transport learns is made durable by the sync thread while the transport waits
- Kind: decision
- Where: device.md §10.3 (DEV-LOGIN-001: durable before use), §4.2 (`https` never does file I/O; the sync thread never waits for another thread)
- Says / does: the login runs on the https thread, which may not write `device.tdk`; the token must be durable before the next request uses it.
- Done here: the transport hands the token to the sync thread (`net::Back::StoreToken`) and blocks until the sync thread has replaced `device.tdk` and acknowledged; the same for the `push` learned from `caps`. The tokens are typed in `DeviceSettings.tokens` (`store::RelayToken`, the token `Zeroizing`, `Debug` without it; the record's JSON value is wiped after encoding and decoding), closing f2-4 for `tokens`.
- Proposed fix: §10.3: "the transport hands a token to the sync thread and sends nothing with it before the sync thread has made it durable."
- Evidence: `store::tests::settings_tokens_round_trip`; `first_sync::one_device_round_trip` (the create token, then `caps` storing `push: false`)

## f3-6. Shortcuts of this milestone in the transport and the runtime
- Kind: decision
- Where: device.md §10.5 to §10.8, §11.1, §19.2; `net`, `runtime`, `ctl`
- Says / does: the stage's plan defers the socket, backoff and budgets (status file, decision 3).
- Done here (each a shortcut to undo later): no socket thread: `Connect` always ends in `Connected { push: false }` and every relay is polled over HTTPS, a push relay too; a `Connect` after a failed one waits a fixed 1,000 ms instead of the backoff of §10.7; no request budget (§10.8; `requests_today` is 0); `MissedRoots` is never sent (a login's `wraps` is parsed by presence and dropped: no reinstatement yet); a blob upload sends every part and does not resume from `blob-meta` (DEV-NET-010); admin operations other than `register` and `revoke` are answered `device/not_built`; devicectl answers every command of §19.2 other than the seventeen F3 built with `device/ctl_request`, writes one `changed` event per change it sees (a thread waiting on the counters, so close publishes coalesce), maps only part of the engine's `Status` in `status`, and refuses `--trust-pem`, `--crash-at` and `--zone table:`; `DeviceStatus.backup`, `.picture`, `.weather_age_ms` are empty; `release_fp` is empty (no release key yet); the local-only board is not loaded (`view().board()` is empty there).
- Proposed fix: none (the plan's later tasks).
- Evidence: the code comments at each place (`net/mod.rs` module doc, `ctl.rs` module doc)

## f3-7. Codes the spec does not name
- Kind: spec-silent
- Where: device.md §21; §18.1 step 1 (a create secret not of 64 lowercase hex), §17.10 `join_sas`, §18.3 (a pairing request with no answer)
- Says / does: these failures have no code.
- Done here: `device/create_secret` (a malformed create secret, before any request), `device/sas_format` (digits that are not six ASCII digits after removing spaces and hyphens; costs no attempt), `device/relay_unreachable` (a pairing or create request with no answer, as `Aborted { code }`), `device/relay_refused` (a relay refusal of a pairing request whose code is not one of the pairing routes'; `PairState::Aborted` holds a `&'static str`), `device/not_built` (above).
- Proposed fix: §21: add `device/create_secret`, `device/sas_format`, `device/relay_unreachable`; give `PairState::Aborted` a `String` code so a relay code passes through as it is.
- Evidence: `pairing::code_of`, `create::begin`

## f3-8. Decision: a write's reply is sent after the turn's publish
- Kind: decision
- Where: device.md §4.3 (steps 2 to 4), §4.5, DEV-THREAD-006, DEV-THREAD-007, DEV-FACADE-002 ("the view version that includes it")
- Says / does: §4.3 publishes at the end of the turn and §4.5 has a write block until its reply; nothing orders the two. A caller whose `pair_start` had returned read `status().pairing = Idle`, and a `submit`'s `view_version` could be ahead of `view()`.
- Done here: every reply of a facade request (and the `Enqueued` answer of a `submit`) is queued during the turn and sent after the turn's publish (`runtime::later`, `Runtime::deferred`), so a read made after a write returned sees what the write changed.
- Proposed fix: §4.3 step 4: "…then send the replies of the requests this turn served"; DEV-THREAD-007: "and MUST send a request's reply only after the publish of the turn that served it".
- Evidence: `first_sync::first_sync` failed 2 runs in 3 (`left: "idle"`, `right: "showing_code"` after `pair_start`) before the change, and passed 10 in 10 after

## f3-9. Decision (CHANGES.md, pairing runtime, points 1 to 6)
- Kind: decision
- Where: `docs/sync/spec/CHANGES.md` row 2026-11-23 "Left open by stage `seal` for the pairing runtime"; device.md §8.4, §18.3; seal.md §17.10, §17.11, SEAL-PAIR-013; `pairing.rs`
- Says / does: six points left to `device`.
- Done here: (1) a `PairFailed` for the pairing's ticket sets `status().pairing = Aborted { code }` with the engine's code whatever E's machine state, `Done` included (the machine, if not ended, is cancelled first): the user never sees success on E for a device that was not added. (2) N's `ReadLog { from }` is performed as `read` pages from `after = from − 1` (limit 256) until `more` is clear, then one `Entries` with every entry; `FetchFrames { seqs }` as one `read` with `after = t − 1, limit = 1` per seq, in order, then one `Frames`. (3) A ticket is deleted (`DELETE …/pair/<tid>`) only when E's machine emits `DeleteTicket`; `Abort` alone deletes nothing. (4) After an abort that follows `Registered`, the runtime does nothing more: the device that never joins shows in the device list with no last beat and the user revokes it, as after a crash while registering (§18.3). (5) Each machine gets `Tick { now }` with the device's monotonic time every 1,000 ms while it is neither `Done` nor `Aborted`. (6) `join_sas` removes spaces and hyphens and hands on exactly six ASCII digits; anything else is refused with `device/sas_format` before the machine sees it, so it costs no attempt.
- Proposed fix: device.md §18.3 and §8.4: state the six as above.
- Evidence: `first_sync::first_sync`

## f3-10. E's `RegisterFailed` takes a seal code; the engine reports a pairing's failure with its own
- Kind: misfit
- Where: seal.md §17.10, `ExistingEvent::RegisterFailed { code: SealError }`; engine.md §30.3 `Notification::PairFailed { ticket, code: &'static str }` (codes `engine/…`, `relay/…`, `seal/…`); device.md §8.4
- Says / does: the engine's code cannot be made a `SealError`, so `PairFailed` cannot be handed to the machine as `RegisterFailed`.
- Done here: on `PairFailed` the runtime cancels the machine (`Cancel`: `DeleteTicket`, `Abort { seal/pair_cancelled }`) and then shows the engine's code (`Aborted { code }`, decision f3-9 point 1).
- Proposed fix: seal.md §26: `RegisterFailed { code: &'static str }` (the machine passes it to `Abort` unchanged), or device.md §18.3 states the cancel as above.
- Evidence: `pairing::Runtime::pair_failed`

## f3-11. `pair_start` checks the engine's refusals itself, and returns once the ticket is registered
- Kind: decision
- Where: device.md §17.10 `pair_start` (errors `engine/not_eligible`, `engine/halted`, `engine/pair_busy`; long, 20,000 ms), §18.3; engine.md §28.4 (refusals of `PairRegister`)
- Says / does: the engine sees the pairing only at `PairRegister`, after the user confirmed on E; `pair_start`'s errors are the engine's refusals of that input.
- Done here: `pair_start` refuses before `Existing::start` with `engine/halted` (a halt), `engine/not_eligible` (no `device_no`, a stop, or a session other than `Live`) and `engine/pair_busy` (a pairing not ended); then it answers once the relay has answered `pair-open`, so that the code shown is one the new device can use (a refusal there aborts the machine and is returned).
- Proposed fix: §17.10: "`pair_start` returns after the relay stored the ticket; its refusals are checked against the engine's status before the machine starts."
- Evidence: `first_sync::first_sync`

## f3-12. `PairState` has no state for the new device before it is asked for the digits
- Kind: spec-unclear
- Where: device.md §18.3 tables, §25 `PairState`
- Says / does: N's table names `AskSas`, `Accepted`, `Joining`, `Done`, `Aborted`; between `join` and `AskSas` (reading slot A, posting B, waiting for C) and while it reads slot D, the snapshot and the log nothing is named.
- Done here: `Joining` from `join` until `AskSas`, again from `Accepted`'s slot D on, and until the engine has applied the `DeviceAdded` and has a `device_no` (then `Done`, engine.md §19.8). devicectl's `pair_status` answers `{"state": snake_case name, "sas"?: digits}` and, for an aborted pairing, `"reason": code`.
- Proposed fix: §18.3: say so, or add `PairState::Connecting`; §19.2 `pair_status`: add `reason`.
- Evidence: `first_sync::first_sync`

## f3-13. The store writes a joining device's history before its bootstrap; the sealer builds its identity from the bundle
- Kind: decision
- Where: device.md §18.3 "Persisting the join", DEV-PAIR-006, SEAL-KEY-013; `store::NewIdentity`, `SealSealer::join_identity` (F1's open item "a joining device's constructor from a pairing bundle")
- Says / does: §18.3 lists `history.tdk` among the identity directory's files but `create_identity` wrote none; the identity bytes of a joiner had no constructor.
- Done here: `NewIdentity.history` (ascending `(seq, HistoryRecord::to_bytes)`), appended to `history.tdk` after `device.tdk` and before `bootstrap.tdk`; empty for a creating device. `SealSealer::join_identity(board, keys, roots, membership)` checks every bundle root against the commitment the snapshot's membership records for its epoch (a root without one, or a mismatch, is `seal/bundle_invalid`) and lays out `identity.tdk` with no pending root and no anchor. `create_identity` also writes `pending.tds` for a join, which `activate` then removes; the plain files of a local-only board are not set aside (§18.4 is not built).
- Proposed fix: §18.3: "…`history.tdk` (written before `bootstrap.tdk`) … `pending.tds` as for a create, removed by the activation."
- Evidence: `first_sync::first_sync` (the joined device restarts from its files and holds the board with the same state hash)

## f4-1. The device has no TOML parser; `userconfig.toml` is read and written line by line
- Kind: misfit
- Where: device.md §9.2 step 1, §9.3 step 6, §18.2, DEV-CREATE-007 ("today's parser", `write_config_value`); DEV-GEN-011; `local::read_config`, `local::write_coordinates` (src/local.rs)
- Says / does: the spec asks for today's `initialization` parser (the `toml` crate with a fallback) and today's `toml_edit` single-key writer; neither crate is among the device's dependencies, and none may be added.
- Done here: the reader takes the top-level `key = value` lines before the first `[table]`, `coordinates` as two finite `f32` (today's type, widened to `f64` for `LegacyConfig`) and `selected_colorscheme_id` as `u32` clamped to 200,000. The writer replaces the `coordinates` line in place (every other byte kept), appends it when absent, writes `[lat / 100, lon / 100]` as `f64` in TOML float form (`52.52`, `13.41`), by the replace procedure. Values today's writer never produces (multi-line arrays, inline tables, keys in quotes) are not read.
- Proposed fix: device.md §9.2/§18.2: "today's parser, for the two keys and the line shape today's writer produces (no TOML library: DEV-GEN-011)"; or allow a TOML parser in DEV-GEN-011.
- Evidence: `local::tests::the_config_reader_takes_coordinates_and_the_scheme`, `the_change_set_is_written_in_todays_order_dev_local_001`

## f4-2. `open` cannot return the import report with `device/legacy_unreadable`
- Kind: spec-unclear
- Where: device.md §9.2 step 2 ("`open` fails with `device/legacy_unreadable` and the import report"), §17.2, §25 (`open -> Result<(Device, OpenReport), DeviceError>`)
- Says / does: the report is in `OpenReport`, which exists only on success; `DeviceError` has `code`, `status`, `message`.
- Done here: the failure's kind and ids travel in `DeviceError.message` as `"<kind>: <id>,<id>"` (`"id_range: 1099511627776"`): counts, kinds and ids only (CORE-IMP-003). `import_check` answers the same way.
- Proposed fix: §21/§25: `DeviceError` gains `import: Option<Box<ImportReport>>`, or §9.2 says the message holds the failure's kind and ids in that form.
- Evidence: `local::tests::another_import_failure_is_legacy_unreadable_and_writes_nothing_dev_local_004`

## f4-3. The open report has no warning for frozen subscriptions, and no kind for a quarantined plain file
- Kind: spec-silent
- Where: device.md §9.2 step 2, §9.2 step 4, §25 `OpenWarning`
- Says / does: §9.2 reports the quarantines and the frozen subscriptions in the open report; `OpenWarning::Quarantined { kind: u8, file }` has a sealed file kind, and nothing names the freeze.
- Done here: a quarantined plain file is `Quarantined { kind: 0, file: "<name>" }` (no sealed kind is 0); a new variant `OpenWarning::SubscriptionsFrozen` (src/lib.rs).
- Proposed fix: §25: `OpenWarning::SubscriptionsFrozen`; §9.2: "a plain file's quarantine is reported with `kind` 0".
- Evidence: `local::tests::unreadable_files_are_quarantined_or_frozen_dev_local_004`

## f4-4. `device.json` that is missing, unreadable or holds a synced-only field
- Kind: decision
- Where: device.md §16 (`device.json`; `device_name` required); `local::read_device_json`
- Says / does: §16 says what `device.json` holds and that it is created on the first write; not what a missing `device_name` or an unreadable file means.
- Done here: missing or unreadable (or holding `tokens`, `minter` or `backup`): the defaults with `default_device_name`; the first write writes `device_name` too (`{"device_name":"desk",…}`), canonical JSON, by the replace procedure.
- Proposed fix: §16: "an absent or unreadable `device.json` is read as the defaults with the open's `default_device_name`".
- Evidence: `local::tests::local_settings_live_in_device_json_dev_set_001`

## f4-5. The local-only `version()` is 0 at open and raised once per applied command
- Kind: decision
- Where: device.md §9.1 (`local_seq` starts at 1), §17.5 (`version()`: "the local-only counter"), `core.md` §14.3 item 1
- Says / does: §17.5 does not say which value the local counter starts at.
- Done here: `version() = local_seq − 1`: 0 at each open, so the snapshot of an unchanged legacy folder carries `version: 0` as today's fixtures do; a command that changed nothing (`Compiled.command` none) does not raise it.
- Proposed fix: §17.5: "`version()` … in local-only mode `local_seq − 1`".
- Evidence: `local::tests::the_snapshot_equals_the_fixtures`, `a_local_board_round_trips_through_its_files_dev_local_003`

## f4-6. The home place is written as `f64` hundredths; a missing `userconfig.toml` is created
- Kind: decision
- Where: device.md §9.3 step 6; today's `write_config_value` (fails on a missing file), `float_pair_array` (`f32` widened)
- Says / does: today's desktop writes `[f32 as f64]` pairs (`52.52000045776367`); the spec says `[lat / 100, lon / 100]`.
- Done here: `f64::from(lat) / 100.0` (`52.52`), which today's `f32` reader reads back to the same hundredths; a missing `userconfig.toml` is created holding that one line (today's desktop always has the file).
- Proposed fix: §9.3 step 6: "the values `lat / 100` and `lon / 100` as `f64`; the file created when it is missing".
- Evidence: `local::tests::the_change_set_is_written_in_todays_order_dev_local_001`

## f4-7. The synced overlay is empty, and the synced compile step runs with an empty overlay
- Kind: spec-silent
- Where: device.md §17.4 ("compile … the overlay"), §17.5 `overlay()`, §6.4.10 (`overlay.tdk`); `runtime::compile_synced`
- Says / does: the store does not read or write `overlay.tdk` yet (the ICS fetcher is later work), so in synced mode there is no overlay.
- Done here: `Published::overlay()` is empty and `overlay_fetched()` is `[]` in synced mode; `reflow` and the snapshot see no subscribed events there. In local-only mode the overlay is today's `subscribed_cache.json` (§9.2 step 3) and the compile step gets it.
- Proposed fix: none (the fetcher's task brings `overlay.tdk`).
- Evidence: `local::tests::each_read_query_wraps_its_core_function_dev_facade_004` (local-only overlay)

## f4-8. Reading `draft.tdk` at open: which state the draft is in
- Kind: spec-silent
- Where: device.md §17.6 ("so a draft survives a restart"), §6.4.13; `Runtime::restore_draft` (src/draft.rs)
- Says / does: the spec says the draft survives; not whether, after the restart, its entry is pending, applied, refused or was never sent.
- Done here: text equal to the confirmed notes: applied, `draft.tdk` removed; a pending `set_notes` mark: the draft follows that entry; else the newest own `set_notes` refusal `core/notes_stale`: the merge is open; else the draft is unflushed and is flushed 30,000 ms later. A `draft.tdk` that does not open is quarantined like `marker.tdk` (kind 15).
- Proposed fix: §17.6: these four cases, in this order.
- Evidence: `notes::the_notes_draft_in_synced_mode` (the shutdown flush, then the restart)

## f4-9. The local-only flush, `flush_notes_draft`'s return, and a refusal other than `notes_stale`
- Kind: decision
- Where: device.md §17.6 (table, "In local-only mode there is no conflict"); §25 `flush_notes_draft -> Result<Option<Submitted>, …>`
- Says / does: §17.6's table answers `Submitted`; §25 `Option<Submitted>`; local-only "has no conflict" but a `set_notes` with an old `base` would still be `core/notes_stale` at compile.
- Done here: local-only flushes against the board's current `notes_rev` (no conflict possible) and ends the draft once `notepad_text.json` is written; no `draft.tdk` in local-only mode (a crash loses at most 30 s of typing, as today). `flush_notes_draft` is `None` with nothing unflushed or while the merge is open (DEV-FACADE-006). A flushed draft's entry refused with any other code ends the flight, keeps the draft and writes `draft.tdk`, without a new flush until the next edit; an `EnqueueRefused` flush is flushed again on the 30 s schedule.
- Proposed fix: §17.6: these rules; the table's `flush_notes_draft` row as `Option<Submitted>`.
- Evidence: `local::tests::the_local_draft_is_saved_on_its_schedule_dev_facade_005`

## f4-10. "Create board from this folder" is refused with a code of its own
- Kind: decision
- Where: device.md §18.1 step 2, §18.2, §21; fit f1-5; `create::begin`
- Says / does: W1b refused every source but `Empty` with `device/legacy_unreadable`, which says the plain files cannot be imported (they can).
- Done here: `ThisFolder`, `Folder(path)` and `CurrentBoard` are refused with the new `device/needs_genesis_snapshot` before any request, until f1-5 is decided.
- Proposed fix: §21: `device/needs_genesis_snapshot` ("this build cannot seal a genesis snapshot of a non-empty board", §18.1 step 4), removed when f1-5 is.
- Evidence: `create.rs` (`begin`); not driven by a test (the source is checked before any request)

## f4-11. The archive's tie order differs from today's file order
- Kind: spec-unclear
- Where: device.md §9.3 step 2 ("every row oldest first in the archive order"), `core.md` §6.12, §14.3 item 8; fixtures/README.md ("Order in `state`")
- Says / does: rows with equal `archived_at` come in the archive order of `core.md` §6.12; today's rewrite wrote them in its in-memory order (the file's order). `small`'s three rows at 2026-10-12T11:30 come out 25, 26, 28 where the fixture has 28, 26, 25.
- Done here: the archive order (as §9.3 says); every line is byte for byte today's; `archive-10k` (no ties) is equal in order.
- Proposed fix: §9.3 step 2: "rows that tie on `archived_at` in the archive order, which may differ from the order today's build wrote them in; both builds read either order".
- Evidence: `local::tests::the_writers_give_todays_bytes_for_the_board_fixtures_dev_local_003`

## f4-12. devicectl drives the notes draft with commands §19.2 does not list
- Kind: spec-silent
- Where: device.md §19.2's table; `ctl.rs`
- Says / does: the draft calls of §17.6 have no devicectl commands, so the synced draft (which needs two devices and a relay) could not be tested end to end.
- Done here: `notes_draft` (`{"draft": null | {text, base_rev, edited_ms}}`), `set_notes_draft {text}`, `flush_notes_draft` (`{"submitted": null | Submitted}`), `notes_merge` (`{"merge": null | {mine, theirs, base_rev, current_rev}}`), `resolve_notes {text}` (`Submitted`), `discard_notes_draft`.
- Proposed fix: §19.2: these six rows.
- Evidence: `notes::the_notes_draft_in_synced_mode`

## f4-13. A local-only `apply` that panics
- Kind: spec-silent
- Where: device.md §9.3 ("`apply` … under `catch_unwind`"), §17.4 errors
- Says / does: the code for a caught panic in local-only mode is not named.
- Done here: `engine/trial_panic`, the code a synced submit gets for the same fault (§17.4's list); the board and the files are unchanged.
- Proposed fix: §9.3: "a panic is `engine/trial_panic`".
- Evidence: `local.rs` (`LocalBoard::submit`)

## f4-14. A join's set-aside is not in any open report
- Kind: spec-unclear
- Where: device.md §18.4 ("The open report of the synced mode names the folder"), §17.2 (a join reopens inside the running facade, with no new `OpenReport`)
- Says / does: the join is activated inside the facade; there is no open report to carry `SetAside`, and a later `open` cannot tell a set-aside folder from an old one.
- Done here: the plain files are moved to `local-<YYYYMMDD-HHMMSS>/` (local time) before `active.tds`, every move undone on a failure (`device/set_aside_failed`, the join not activated, its directory left inactive); the folder's name is not reported.
- Proposed fix: §18.4: the folder's name in `DeviceStatus` (or `status().pairing = Done { set_aside }`) until the next `open`.
- Evidence: `local::tests::a_join_sets_aside_the_plain_files_dev_pair_004`; `first_sync::first_sync` (a folder with no plain files)

## f4-15. §17.5 names read queries that §25's `Published` lacks
- Kind: spec-unclear
- Where: device.md §17.5 (`group_by_month(rows)`, "the other planner functions that take a day"), §25 `impl Published`
- Says / does: §17.5's table lists them; §25 does not.
- Done here: §25's list exactly; `zone()` lets the desktop call `archive::group_by_month(rows, view.zone())`, `planner::appears_on` and the others itself.
- Proposed fix: §17.5: "the other functions of `core.md` §14.2 that take a zone are called with `zone()`".
- Evidence: `local::tests::each_read_query_wraps_its_core_function_dev_facade_004`

## f4-16. The transcripts' recorded states are not replayed through the local Store
- Kind: decision
- Where: brief f4 "Tests" ("where a fixture's recorded state exists, equal to it"); fixtures/transcripts
- Says / does: the transcripts carry today's ids (the legacy counter: 30, 31, …); local-only mode mints `2^40 + n` (§9.2), so a replay needs core's id map and session-index translation (crates/taskdeck-core/tests/transcripts.rs).
- Done here: the recorded state of each board fixture (its files) is compared byte for byte with the writers' output, and the round trip of every intent kind is compared with the bytes the writers give for the board before the reopen; the apply itself is covered by core's transcript test.
- Proposed fix: none; a later task may port core's replay with the id map if wanted.
- Evidence: `local::tests::the_writers_give_todays_bytes_for_the_board_fixtures_dev_local_003`, `a_local_board_round_trips_through_its_files_dev_local_003`

## f4-17. A pairing read's refusal was reported as `seal/bundle_invalid`
- Kind: misfit
- Where: device.md §18.3 "Refusals and lost answers", §21; `pairing.rs` (blob meta, log and frame reads), `pairing::intern`
- Says / does: W1b's meta and log reads answered any refused answer (an `Ok` with a 4xx) with `seal/bundle_invalid`, the frame read every failure; `intern` knew 16 relay codes.
- Done here: `read_failed`: a `200` that does not parse or holds nothing is `seal/bundle_invalid`; a refusal or a lost answer is the relay's code (`device/bad_answer` when it does not parse) or `device/relay_unreachable`, for the meta, log and frame reads; `intern` passes all 66 codes of `relay.md` §19 through.
- Proposed fix: none (the spec already says this; W1b's follow-up)
- Evidence: `pairing::tests::a_failed_read_names_the_relays_code`, `every_relay_code_passes_through`

## f4-18. `import_check` tests the lock without creating `.lock`
- Kind: decision
- Where: device.md DEV-LOCK-004, §17.12 ("writes nothing"); `store::lock_held_elsewhere`
- Says / does: `try_lock` needs an open file; the lock procedure of §5.2 creates `.lock`.
- Done here: a missing `.lock` is held by no one (nothing created); an existing one is opened read-only and `try_lock_shared` is tried and released at once. A source folder open in this same process is refused too.
- Proposed fix: DEV-LOCK-004: "a missing `.lock` is free; nothing is created".
- Evidence: `local::tests::import_check_reports_and_writes_nothing`

## f5-1. §19.2's `ack_banner` and `dismiss_alarm` take an argument named `id`, which is the request's own (spec text: protocol)
- Kind: spec-wrong
- Where: device.md §19.2 (the rows `ack_banner`, `dismiss_alarm`); `ctl::Ctl::command`
- Says / does: the request is `{"id": u53, "cmd": …, ...arguments}` and these rows name their argument `id`: a request would need the key twice, which strict parsing refuses (README §5.3).
- Done here: `ack_banner` takes `banner_id` (`[seq, item]`, the `Banner.id` pair) and `dismiss_alarm` takes `alarm_id`.
- Proposed fix: §19.2: "`ack_banner` | `banner_id` `[seq, item]`; `dismiss_alarm` | `alarm_id`".
- Evidence: `operations::revoke_with_three_devices` (the laptop acknowledges its `DeviceRevoked` banner)

## f5-2. Tickets must stay unique across a restart, and the spec does not say how
- Kind: spec-silent
- Where: device.md §17.8 (`wait_op`, a ticket), `engine.md` ENG-OPS-003, §28.4 "After a `Start`"; `runtime::Runtime::start_synced`
- Says / does: an operation's record and a pairing's `Register` record keep the ticket they were given and report under it after a `Start`; the runtime's counter restarted at 1, so a new call could reuse an old ticket.
- Done here: after every `Start` the counter is raised to at least the wall clock in ms (below 2^53) and above every ticket of `status().ops`.
- Proposed fix: device.md §17.8: "tickets are unique within a data folder: the runtime starts its counter above the clock in ms and above every resumed operation's ticket".
- Evidence: `operations::revoke_with_three_devices` (tickets near 1.79e12)

## f5-3. An operation's refusal before it starts comes back as an `OpDone`, and the facade returns it
- Kind: decision
- Where: device.md §17.7, §17.8 (the Errors column: `engine/op_busy`, `engine/revoke_target`, …); `engine.md` §28 (`on_op` refuses with `OpDone { Err }`); `ops::Runtime::op_call`
- Says / does: the table lists the refusals as the call's errors; the engine has no refusal other than an `OpDone` with `Err` in the same `handle` call.
- Done here: the call feeds `Op` and, when an `OpDone` for its ticket came in that `handle` call with `Err`, returns that code (`engine/restore_target` as `device/restore_target`); otherwise the ticket. Every `OpDone` is kept by ticket for `wait_op` for the life of the process; `wait_op` of a ticket nobody reported waits to its timeout.
- Proposed fix: none (device.md §17.8 could say "an `OpDone` of the same `handle` call is the call's error").
- Evidence: `operations::revoke_with_three_devices` (a second `revoke` is `engine/op_busy`)

## f5-4. `reinstate`, `mint_read_token` and `revoke_read_token` are not built in the transport: the engine never emits them
- Kind: decision
- Where: brief f5 item 1; `engine.md` §11.7 (`AdminRequest` has no `Reinstate`: "reinstate (§12.5) is the recovery tool's"); `net::Worker::admin`
- Says / does: the brief asks for every admin operation the engine can emit, naming `reinstate`; the engine's `AdminRequest` holds `Register`, `RegisterSeq`, `RecoveryRegisterSeq`, `Revoke`, `Fence`, `Door`, `Seed`, `SeedTail`, `Compact`, `RestoreTail`, `Purge`.
- Done here: those eleven are built (relay.md §12.1 envelope, seal.md §16.2 arguments, each answer parsed strictly); `device/not_built` is gone. `reinstate` and the backup-read tokens wait for the recovery tool and backups.
- Proposed fix: none.
- Evidence: `cargo test -p taskdeck-device --features test-trust --test e2e revoke_with_three_devices` (`revoke`); the others have no end-to-end test yet

## f5-5. A move's requests to the new relay fail as refusals, not as a disconnect of the session
- Kind: spec-silent
- Where: device.md §10.5, §10.6; `engine.md` §28.3 stages 1, 3, 4; `net::Worker::admin` (`other_relay`)
- Says / does: §10.6 maps an unreachable relay to `Disconnected`, which ends the session; `Door`, `Seed` and `SeedTail` go to the new relay while the session is on the old one.
- Done here: an outcome of those three other than an answer is an `AdminResult` refusal (`device/relay_unreachable`, `device/bad_answer`, `device/insecure_url`, or the relay's refusal), so the session on the old relay goes on and the engine's move logic sees a refusal. A `Door` or `Seed` with no create secret held for that host is `device/create_secret`. The `seed` answer's token is made durable for the new host (generation 1) before the `AdminOk` (DEV-LOGIN-001); `seed-tail` and the session there use it.
- Proposed fix: device.md §10.6: "a request of a move to its new relay is never a `Disconnected`: an outcome other than an answer is an `AdminResult` refusal with `device/relay_unreachable`".
- Evidence: none end to end yet (no second standby in a test)

## f5-6. The file layer cannot remove a directory, which `forget_identity` and `abandon_create` need (spec text: cross-crate API)
- Kind: misfit
- Where: device.md §7.1 (`FileLayer`), §17.2 `forget_identity` ("then the directory"), §18.1 `abandon_create`; `flows::remove_identity_dir`
- Says / does: §17.2 removes every file, `store.tds` last, then the directory, then syncs `sync/`; `FileLayer` has `create_dir` and no `remove_dir`.
- Done here: files through `FileLayer::remove`, the directories through `std::fs::remove_dir` (so a `CrashFiles` cannot cut there).
- Proposed fix: `FileLayer::remove_dir(&Path)` in device.md §7.1, a write boundary of §7.6.
- Evidence: `operations::re_pair_after_revoke` (the old identity forgotten after the re-pair)

## f5-7. Re-pair: who may, what happens to the old engine, and the minter after the resubmit (spec text: cross-crate API)
- Kind: misfit
- Where: device.md §18.4; `engine.md` §24.5, §30.3 `ResubmitReport`; `flows::Runtime::re_pair`, `ops::Runtime::check_resubmit`
- Says / does: §18.4 says the facade's minter is "the `origin_state` of the newest resubmitted record" after the report; neither `ResubmitReport` nor any accessor gives it. §18.4 does not say how the old engine stops before `join`, or what a failed join leaves.
- Done here: `re_pair` needs a stop or a halt in `status()` (else `engine/not_eligible`); `User(ExportUnsent)`; its `Unsent` is written to `unsent.tdk` (kind 18) of the old directory in the same `handle` call; the old engine is set down (its state is durable) and the join runs as `join`. An aborted join reopens the old identity, which is still active. Once the new engine has a `device_no`, the runtime makes the same `StateMachine::rebind` the engine makes, takes the minter from its `origin_after`, and sends `Resubmit`; `unsent.tdk` goes after the report. The pending resubmit is held in memory only: a restart between the join and the report leaves `unsent.tdk` unsent (a shortcut).
- Proposed fix: engine: `ResubmitReport { …, origin_state: Vec<u8> }`, the origin state after the rebind; device.md §18.4: the re-pair's preconditions and "an aborted join leaves the old identity active".
- Evidence: `operations::re_pair_after_revoke` (an edit queued while revoked reaches the desk after the re-pair)

## f5-8. The user actions in local-only mode, and an `enter_move_code` without its result
- Kind: decision
- Where: device.md §17.7, §17.8 (`enter_move_code`); `ops::Runtime::user_call`
- Says / does: the Errors column of §17.7 is empty; ENG-MOVE-008 promises a `MoveCodeResult` in the same `handle` call.
- Done here: outside synced mode every user action and operation is `device/wrong_mode`; an `enter_move_code` that met no `MoveCodeResult` (which the engine never does) is `engine/move_no_fence`.
- Proposed fix: none.
- Evidence: `ops.rs`

## f5-9. The platform events without a socket
- Kind: decision
- Where: device.md §17.9, §10.7, §10.9; `ops::Runtime::platform_call`, `Device::background_sync`
- Says / does: `set_foreground` and `background_sync` are about the socket and the Android background run, neither built.
- Done here: `notify_resume` clears the transport's one-second retry delay once (`Job::Resume`) and makes the engine's next tick due now; `set_foreground(true)` after `false` does the same; `background_sync` resumes, then waits on the change counters until the status is synced (live, nothing queued, the board at the head) or the budget (at most 600,000 ms) ends, on every platform (devicectl runs it on Linux); `set_zone` replaces the zone and republishes.
- Proposed fix: none now; the socket task settles §10.9.
- Evidence: `ops.rs`

## f5-10. `follow_address` names a board id the spec does not check
- Kind: spec-silent
- Where: device.md §17.8 `follow_address`; `Device::follow_address`
- Says / does: `parseAddress` gives host, board id and door; `Op(FollowAddress { host, door, code })` carries no board id.
- Done here: in synced mode an address naming another board is `relay/address`.
- Proposed fix: §17.8: "an address of another board is `relay/address`".
- Evidence: `lib.rs`

## f5-11. devicectl: commands and status fields beyond §19.2
- Kind: decision
- Where: device.md §19.2, §6.5; `ctl.rs`
- Says / does: §19.2 has no row for `ops()`, `identities()` or `forget_identity`; `status`'s mapping of `Status` is partial (f3-*).
- Done here: `ops`, `identities` and `forget_identity` (`board`, `dev` hex) are commands; `status` adds the stops' actions, banners (`id`, `kind`, `seq`, `acked`), operations, warnings, the move in progress and each device row's `status`; `notices` gives each record's debug text, not its JSON (a shortcut); `move_status` gives the move code (test only, as `pair_start`'s code).
- Proposed fix: §19.2 rows for `ops`, `identities`, `forget_identity`.
- Evidence: `operations::revoke_with_three_devices`

## f5-12. `resume_create` rebuilds the `create` body from the pending identity
- Kind: decision
- Where: device.md §18.1 ("`resume_create(create_secret)` runs steps 8 to 10"); `flows::Runtime::resume_prepare`, `SealSealer::anchor_public`
- Says / does: step 8's body needs `rsign_pk`, the salt, the device's keys and seq 1; after a restart only the identity directory holds them.
- Done here: the pending directory is opened with its key-store entry; seq 1 and the relay from `bootstrap.tdk`, `rsign_pk` and the salt from the genesis anchor in `identity.tdk`, the keys from the sealer; then steps 8 to 10 as `finish`. No `genesis.tdb` exists (only empty boards, f1-5), so its SHA-256 check is not reached.
- Proposed fix: none.
- Evidence: none end to end yet

## f5-13. `ReplaceReady`, `PurgeBackups` and `ReuploadPicture` have nowhere to go
- Kind: spec-silent
- Where: device.md §17.8 (`revoke(dev, replace)`), §17.11; `engine.md` §28.2 step 4, §28.5 step 3; `runtime::Runtime::notify`
- Says / does: `DeviceStatus` has no field that tells the screen a replaced device may now be paired again; backups and the picture are not built.
- Done here: `ReplaceReady` raises `Changes.status` only (the screen learns it from `wait_op` of the revoke); the other two are ignored until backups and blobs exist.
- Proposed fix: §17.8: `DeviceStatus.replace_ready: Vec<Dev>` until the next `pair_start`.
- Evidence: `runtime.rs`

## f6-1. Decision (f1-5): the genesis snapshot has a genesis form, opened against the accepted record of seq 1
- Kind: decision
- Where: seal.md §12.2 `snapshot`, §20.4 "The genesis snapshot", §20.5 "Opening the genesis snapshot", SEAL-BLOB-006, SEAL-BLOB-011, §26; `crates/taskdeck-seal/src/blob.rs` (`seal_genesis_snapshot`, `open_genesis_snapshot`)
- Says / does: the W1a proposal (a zero chain and an empty history, filled from `frame_1`) checked and taken. Sound: the signed Genesis item fixes the blob's SHA-256 (every sealed byte) and its state hash fixes board and `M_1`; `M_1` holds no frame hash, so it is computable before seq 1. Made explicit by purpose, not by `S`: a pairing snapshot at `S = 1` (a pairing right after the create) keeps the full form, so the genesis form has its own sealer and opener and each opener refuses the other form. The opener takes `record_1` (`HistoryRecord::from_accepted` of the accepted seq 1), verifies it by §21.6's projection first, takes every expected value from its Genesis item, and fills `C_1` from `record_1.frame_hash`.
- Done here: seal commit c6a4ea2 (code, unit tests `blob::tests::a_genesis_snapshot_is_filled_from_seq_1_seal_blob_011`, `genesis_snapshot_refusals_seal_blob_011`, 7 vectors appended to `seal-blob.json`, spec text, one CHANGES.md row); the device seals it in `SealSealer::create` (`GenesisInput.board`).
- Proposed fix: none (in the seal commit).
- Evidence: `cargo test --locked -p taskdeck-seal --features test-entropy` (vectors included); `adapt::seal_sealer::tests::an_imported_board_has_a_genesis_snapshot_seal_blob_011`

## f6-2. A genesis board whose rules version is not 1
- Kind: spec-silent
- Where: device.md §18.1 step 2, §18.6; seal.md §12.2 (`rules` is 1); engine.md ENG-BOOT-004
- Says / does: seq 1 fixes rules 1 and the engine refuses a genesis board with other rules (`engine/bad_genesis`), but only at `Start`, after the relay holds the board. Reset trust of a board that went through a `RulesUpgrade` would create a board that cannot start.
- Done here: `create::begin` refuses a genesis board with `rules != 1` with `engine/bad_genesis` before any request (today's builds support rules 1 only, so it is not reached).
- Proposed fix: §18.1 step 2 states the check; or, later, `Genesis.rules` takes the board's version.
- Evidence: `create.rs` (`begin`); not driven by a test

## f6-3. Decision: the genesis upload resends the whole blob
- Kind: decision
- Where: device.md §18.1 step 9 ("resuming from `blob-meta` as DEV-NET-010 states"); relay.md §10.7 "Repeat"; `create::upload_genesis`
- Says / does: the create flow uploads on the caller's thread through `Job::Raw` with the board's first token (the transport's blob path needs an active identity).
- Done here: `blob-begin` (a repeat is answered as the first), then every part; a part already stored with the same bytes is answered 200, so a retry or `resume_create` sends the whole blob again instead of reading `blob-meta` first. Correct, at most 64 MiB more on a retry.
- Proposed fix: none for now (prototype grade); `blob-meta` first when uploads are hardened.
- Evidence: `genesis::a_board_created_from_this_folder_pairs` (the upload is accepted, `finish_create` returns)

## f6-4. `resume_create` does not know the source of the create
- Kind: spec-silent
- Where: device.md §18.1 ("`resume_create(create_secret)` runs steps 8 to 10"), §18.2, §18.6; `flows::Runtime::resume_prepare`
- Says / does: step 10 depends on the source (`ThisFolder` sets the plain files aside; `CurrentBoard` closes the old board first), but nothing durable records it.
- Done here: the plain files are set aside when the genesis board is not empty and this folder's plain files still import to it byte for byte; `resume_create` in synced mode stays `device/wrong_mode`, so a pending reset trust can only be abandoned.
- Proposed fix: §18.1 step 7: `pending.tds` (or `device.tdk`) records the source kind; §18.6 states the resume of a reset trust (close, then activate).
- Evidence: `flows.rs` (`resume_prepare`); not driven by a test

## f6-5. The brief names an `ld.wrap` file for DPAPI; §12.3 names `%LOCALAPPDATA%\TaskDeck\keys\<board hex>-<dev hex>.ldk`
- Kind: spec-unclear
- Where: device.md §12.3, DEV-KEY-003 (never in the data folder); §12.5 (`ld.wrap` is Android's, in the identity directory); the brief of f6
- Says / does: an `ld.wrap` in the identity directory would put the DPAPI blob in the data folder, which DEV-KEY-003 forbids.
- Done here: the spec is followed: `platform::dpapi` writes `%LOCALAPPDATA%\TaskDeck\keys\<board hex>-<dev hex>.ldk` by the replace procedure (`MoveFileExW`), `%LOCALAPPDATA%` empty or relative is `Unavailable`.
- Proposed fix: none (the brief's wording).
- Evidence: `platform.rs` (`dpapi`)

## f6-6. DEV-GEN-001's list of calls does not admit reading DPAPI's output buffer
- Kind: spec-unclear
- Where: device.md DEV-GEN-001 ("every `unsafe` block … call only `CryptProtectData`, `CryptUnprotectData`, `LocalFree` and `MoveFileExW`"), §12.3 ("output buffers are copied into a `Zeroizing` value, overwritten with zeros, and freed with `LocalFree`")
- Says / does: copying and zeroing the `CRYPT_INTEGER_BLOB` DPAPI returns needs `std::slice::from_raw_parts_mut`, an `unsafe` call of `std`, not of the `windows` crate.
- Done here: one `unsafe` block of its own in `platform::windows::take`, with its `// SAFETY:` comment; every other block calls only the four functions.
- Proposed fix: DEV-GEN-001: "… and `std::slice::from_raw_parts_mut` over a buffer one of them returned".
- Evidence: `platform.rs` (`windows::take`); `cargo clippy --target x86_64-pc-windows-msvc` (below)

## f6-7. The Keychain tests use a temporary keychain object, not a temporary default keychain
- Kind: decision
- Where: device.md §12.4 ("CI tests run against a temporary keychain made the default for the test process"); `security-framework` 3.7.0
- Says / does: `security-framework` wraps no `SecKeychainSetDefault`, so a test cannot make its keychain the default without `unsafe` FFI (denied outside `platform::windows`) or a `security default-keychain` call that changes the runner user's default.
- Done here: `platform::keychain` takes the `SecKeychain` to use: `KeychainKeyStore` passes `SecKeychain::default()` (the login keychain), the test a keychain it creates in a temporary directory (`CreateOptions`, unlocked); the same calls (`set_generic_password`, `find_generic_password`, `SecKeychainItem::delete`) either way. Codes: `errSecItemNotFound` (-25300) `NotFound`; `errSecInteractionNotAllowed` (-25308), `errSecAuthFailed` (-25293) `Unavailable`; other `Failed`; data of other than 32 bytes `CannotUnwrap`.
- Proposed fix: §12.4: "CI tests run the store's calls against a temporary keychain".
- Evidence: `platform::keychain::tests::the_keychain_store_round_trips_in_a_temporary_keychain_dev_key_004` (runs on the macOS runner only)

## f6-8. Reset trust is built but did not run end to end in the harness
- Kind: misfit
- Where: device.md §18.6, DEV-CREATE-006; `create::Flow::finish` (`close_old_board`), engine.md §28.7 `CloseBoard` (by the `fence` admin operation, ENG-OPS-010)
- Says / does: `finish_create` after `reset_trust` waits for the old board's `CloseBoard` (at most 600,000 ms). In a harness test (desk: empty board, one edit, `reset_trust` on the same standby) `finish_create` did not answer within the harness's 30 s; the new identity stayed pending (`pending.tds` present). devicectl answers one request at a time, so the test cannot advance the manual clock while `finish_create` waits; whether the op waits on the clock or the `fence` admin path fails against the standby (it had not met a real relay, status file) was not found.
- Done here: the flow is built as §18.6 states (new seed, keys and board id, the confirmed board unchanged as the genesis with its snapshot, the close before step 10); the test is kept out of the suite.
- Proposed fix: none to the spec; the next task drives `CloseBoard` alone (`ops`/`wait_op` in devicectl) against the standby, then the flow.
- Evidence: scratch test `$TD_SCRATCH/f6/reset_trust_e2e.rs` (appended to `tests/e2e/genesis.rs`: "no answer to `finish_create` in time")

## f6-9. Local-only edits between `begin_create(ThisFolder)` and the activation
- Kind: spec-silent
- Where: device.md §18.1 steps 2 and 10, §18.2
- Says / does: the import is taken at `begin_create`; until step 10 the facade stays in local-only mode and takes edits, which go to the plain files that step 10 then sets aside: they are kept in `pre-sync-…/` but are not in the new board.
- Done here: nothing (the screens hold edits during the flow).
- Proposed fix: §18.1: `begin_create` with `ThisFolder` refuses local-only submits until the flow ends (`device/create_in_progress`), or step 10 compares the files with the import.
- Evidence: none (by reading)

## f6-10. Part A's seal commit alone does not build `taskdeck-device`
- Kind: misfit
- Where: seal.md §26 `ExistingEffect::Abort { code: &'static str }`; `crates/taskdeck-device/src/pairing.rs`
- Says / does: E's `Abort` now carries the code as text, which the pairing runtime called `.code()` on.
- Done here: the device commit right after it (2d557ce, `pairing.rs` only: `Abort`'s code taken as is, `PairFailed` feeds `RegisterFailed { code }`) makes the workspace build again.
- Proposed fix: the seal pull request carries 2d557ce with c6a4ea2.
- Evidence: `cargo clippy --locked -p taskdeck-device --all-targets` at c6a4ea2 fails at `pairing.rs` (`code.code()` on `&str`)

## f6-11. Decision: which modes each create source starts from
- Kind: decision
- Where: device.md §18.1 step 1 ("mode `LocalOnly` or `KeyLost` (or `Synced` for `CurrentBoard`)"), §18.6
- Says / does: read as: `CurrentBoard` only from `Synced` (it needs the engine's confirmed board), every other source only from `LocalOnly` or `KeyLost`.
- Done here: `create::begin` answers `device/wrong_mode` otherwise; `reset_trust` is `begin_create` with the source forced to `CurrentBoard`; the identity directory is persisted beside the running synced identity, which stays active until step 10.
- Proposed fix: §18.1 step 1 says "only" for each.
- Evidence: `ctl::tests` (`reset_trust` in local-only mode is `device/wrong_mode`)

## f7-1. The relay's clock in the harness, and an acknowledged append is not a known head
- Kind: decision
- Where: `tests/e2e/harness/standby.rs` (`advance_clock`, `query`); engine.md §12.2; §20.2 (366 days, `L − 16,384`); relay.md §20 (3,000 appends a device a day)
- Says / does: compaction needs entries 366 days old by the log clock and 365 by the relay's `at`, more than 16,384 entries, and at most 3,000 appends per device per relay day, which a standby on the host's clock cannot give. And the engine learns a relay head only from a welcome or a page (§12.2): after its appends are acknowledged (`queued` 0) its head stays where it was until the next poll, so "converged" by status alone is not "caught up".
- Done here: the launcher passes `startStandby({ now })` a clock that adds the offset in a file (`Standby::advance_clock`); `Standby::query` reads a board's tables read only (`node:sqlite`); `wire::drive` moves the relay and the devices together, `wire::align` brings the devices to the relay with `clock_advance` (a `set_ms` moves the wall without `mono_ms`, and the drift soon asks `confirm_clock`), a day's jump is followed by fresh polls before composing (a page read between the relay's jump and the device's carries a day of skew: `engine/clock_unconfirmed`, engine.md §27.2), and `wire::caught_up` also compares the relay's `max(seq)`.
- Proposed fix: none (spec-silent whether an own append's or a `fence` answer's seq raises the known head; see f7-4).
- Evidence: `wire::compaction_duty`, `wire::snapshot_duty`

## f7-2. The relay address stayed the old one after a move (format of what the device shows and hands out)
- Kind: misfit
- Where: device.md §17.8 (`status().relay_address`), §18.3 (the pairing address); `runtime.rs` `perform` (`Effect::Persist`); engine.md §28.3 stage 5 and step 2 of "every other device" (`meta.relay` changes)
- Says / does: `relay_address` (and `Synced.relay`, which pairing uses for the address it hands out) was computed once at open from `Meta.relay`; after `move_board`, `enter_move_code` or `follow_address` the device showed, and would have paired with, the old relay's host and door. A device following the shown address went to the old, gone relay and never ended (`follow_address` stuck at stage 1, `connecting`).
- Done here: on every durable `WriteMeta`, the runtime sets `relay_address` and `Synced.relay` from `Meta.relay` (`runtime.rs`, the `Effect::Persist` arm).
- Proposed fix: device.md §17.8: `relay_address` is the address of `Meta.relay` as last persisted.
- Evidence: `wire::move_board` (failed with "follow_address did not end" before the fix)

## f7-3. While a follow's candidate is unreachable the engine reconnects to the old relay
- Kind: engine-fault (suspected; not fixed)
- Where: engine.md §28.3 "every other device" step 4; `taskdeck-sync` `engine/sess.rs` `step_session` (`Offline` connects `meta.relay`), `engine/movement.rs` `follow_begin`
- Says / does: `FollowAddress` connects to the candidate once; when that session ends (`Disconnected`), `step_session` connects `meta.relay`, the old relay, and the operation stays at stage 1 until the 30-day operation timeout, never trying the candidate again. Met only through f7-2 (a wrong address); with the right address the follow ends at once.
- Done here: nothing (not needed once f7-2 was fixed; the engine stage is paused).
- Proposed fix: engine: while `follow` is set, `step_session` reconnects the candidate (or the follow ends with `engine/move_no_fence` after a disconnect).
- Evidence: `wire::move_board` before f7-2's fix: phone status `ops: [follow_address stage 1]`, `session: connecting`, `relay_host` the old relay

## f7-4. `finish_create` of reset trust waits on a poll the manual clock never brings
- Kind: misfit (harness); spec-silent (engine.md §12.2)
- Where: device.md §18.6 (wait for `CloseBoard`, at most 600,000 ms); engine.md §28.7, §12.2; `create::close_old_board`; fit f6-8
- Says / does: `CloseBoard` ends when its `Fence` is applied from a page; the engine reads only when a welcome or page shows a higher head, so after the `fence` answer it waits for the next 30,000 ms poll of `mono_ms`. On the system clock that is at most 30 s; under `--clock manual` devicectl cannot advance the clock while `finish_create` blocks, so the flow waited the full 600,000 ms (f6-8). `CloseBoard` alone works against the standby (`wire::close_board_alone`).
- Done here: devicectl (test-trust) adds `close_board { address }` (`Device::close_board`, test-trust only) and an optional `clock_step_ms` on `finish_create`, which runs the manual clock by that step every 20 ms while the flow waits.
- Proposed fix: engine.md §12.2: an own frame's sequenced seq (`append` or `fence` answer) above `L` also raises the known relay head, so the engine reads at once.
- Evidence: `wire::close_board_alone` (`wait_op` 5,000 ms without a clock step: `done: false`), `wire::reset_trust_whole`

## f7-5. Reset trust on the same relay: the old board's devices never learn it was closed (protocol)
- Kind: spec-wrong
- Where: engine.md §28.7 ("finds it is no member of the board there (`relay/unauthorized` at login)"), device.md §18.6, relay.md §12.6; `CtlIntent::Fence { host, door, home_gen }`
- Says / does: a follower logs in at the `Fence`'s host with its **own** board id, the only one it knows; the `Fence` names no board id. When the new board is on the same relay (the usual case of reset trust), that board is the old, fenced one, where the follower is still a member: login succeeds, it reads the fenced board (alarm `RelayProtocol` `relay/fenced`), no `Closed` stop comes, and `re_pair` is refused `engine/not_eligible`. On another relay it works as specified (stop `Closed`, action `RePair`).
- Done here: `wire::reset_trust_whole` puts the new board on a second standby.
- Proposed fix: the follower tells a close from a move: after following, a relay at the same host whose door for its board differs from the `Fence`'s door (or which answers its own board as fenced) means the board was closed: stop `Closed`. Or the close's `Fence` carries the new `board_id` (a format change of seal.md §12.7).
- Evidence: `wire::reset_trust_whole` with `fresh` replaced by `standby`: laptop `alarms: [RelayProtocol relay/fenced]`, `stops: []`, `re_pair` → `engine/not_eligible`

## f7-6. Following a close raises an evidence stop beside `Closed`
- Kind: spec-unclear
- Where: engine.md §28.7, §11.9 (`Closed`), §21 (evidence stops)
- Says / does: after `enter_move_code` on a closed board's device and a refused login at the new relay, the status shows `stops: [Evidence, Closed]`, `stop_actions: [RestoreTail, RePair]` and an alarm `RelayBehind` with `relay/unauthorized`; only `Closed` and `RePair` are what §28.7 names.
- Done here: nothing; the test checks `Closed` and `RePair`.
- Proposed fix: engine.md §28.7: a refused login after following a `Fence` raises only `Closed`.
- Evidence: `wire::reset_trust_whole` (laptop status after the code)

## t1-1. Requests sent before `device.tdk` exists
- Kind: decision
- Where: device.md §10.8, §16 `requests`; `net/link.rs` `Budget::load`, `runtime.rs` `start_synced`, `write_requests`
- Says / does: §10.8 counts every relay request; a create (§18.1 steps 3, 8) and a join (§18.3) send requests before the identity's `device.tdk` exists.
- Done here: the budget lives in `Link`, made at `open` in every mode, so those requests are counted and limited in memory. When an identity becomes active (`start_synced`: an open, the end of a create or a join) the count is the larger of the in-memory count and the stored count plus 100 (same UTC day); it is written at the next multiple of 100 and at `shutdown`.
- Proposed fix: device.md §10.8, one sentence: "Requests sent before the identity exists are counted in memory and carried into its count when it becomes active."
- Evidence: `net::link::tests::budget_load_adds_a_hundred`, `transport::reconnect_after_an_outage`

## t1-2. A push before the `register` answer loses `PairRegistered`
- Kind: engine-fault
- Where: engine.md §28.4 step 4; `taskdeck-sync` `engine/ops.rs` `pair_entry_done` (sets `opx.pair = None`) and `carried_done` (looks the pairing up in `opx.pair`)
- Says / does: over a socket the relay pushes the `DeviceAdded` frame that `admin/register` stored as soon as it commits; relay.md §11.4 orders a result before its push only for socket appends, not for an HTTPS admin answer. When the push is applied first, `pair_entry_done(None)` drops the pairing, and the later `AdminResult` finds none: no `PairRegistered`, so E never posts slot D and both ends time out (`seal/pair_timeout`). Over HTTPS polling the answer always comes first.
- Done here: while an `Admin` request is out over HTTPS, `taskdeck-net` holds its events and delivers them after the answer (`Link::set_admin_busy`, `socket::Ctx::back`), which restores the HTTPS order. No engine change (E1 works in that crate).
- Proposed fix: engine: `pair_entry_done` keeps the pairing until its carried answer was handled (or `carried_done` reports from the applied entry when the pairing is already gone), with a simulator case of a push before the admin answer.
- Evidence: `transport::socket_push_on_the_worker` without the hold: wrangler log `admin/register 200`, then `DELETE …/pair/<tid>` and no `POST …/d`; both pairings `aborted seal/pair_timeout`

## t1-3. Which clock the backoff and the socket's timers use
- Kind: decision
- Where: device.md §10.7, §10.10, §11.1 item 5; `net/mod.rs` `Worker::on_connect`, `net/socket.rs`
- Says / does: §10.7 gives waits in ms without naming a clock.
- Done here: the backoff waits on the device's `mono_ms` (the injected clock under `test-trust`, so a test moves it as it moves ticks; the https thread looks at an injected clock every 20 ms). Timeouts, the 30,000 ms ping and the 75,000 ms silence are real time (`Instant`), like ureq's own timeouts: they measure the network.
- Proposed fix: device.md §10.7: "waits are in `mono_ms` (§8.1)"; §10.10: "real time".
- Evidence: `transport::reconnect_after_an_outage`

## t1-4. Flow requests of a phone outside the foreground
- Kind: decision
- Where: device.md §10.9, DEV-NET-013; `net/mod.rs` `Job::Raw`
- Says / does: DEV-NET-013 forbids relay requests while not in the foreground outside a background run; a create, a pairing or a re-pair sends requests from the flow's own calls, which the person makes in the visible app.
- Done here: only the engine's session is held (its `Connect` and what follows). Flow requests (`Job::Raw`) go out in any state, through the budget. The joining device's engine, once synced, waits for the foreground like any other (the phone's app calls `set_foreground(true)` at `onStart`; the e2e test does the same before pairing).
- Proposed fix: device.md §10.9: "flows started by a call of the visible app (§18) are not held".
- Evidence: `transport::background_run_on_android`

## t1-5. One `Hello` per 900,000 ms over the budget, and the engine's pause
- Kind: spec-unclear
- Where: device.md §10.8, DEV-BUDGET-001; engine.md §11.9 (`Disconnected { paused_until_ms: Some(t) }`: no request until `t`)
- Says / does: over the budget every effect is answered `Disconnected { paused_until_ms: next 00:00 UTC }` except one `Hello` per 900,000 ms; but that answer makes the engine send nothing until 00:00 UTC, so it never emits the `Hello` the exception allows.
- Done here: as written. A `Connect` over the budget goes through as `Connected { push: false }` (no login, no `caps`) when a `Hello` is open and a token with a known capability is stored; the `Hello` itself passes the budget once per 900,000 ms; everything else is refused. In practice the engine's pause wins.
- Proposed fix: device.md §10.8: say whether the exception is for the runtime to use on its own (a `Hello` it sends to refresh the status) or drop it.
- Evidence: `net::link::tests::budget_over_allows_one_hello_per_quarter_hour`

## t1-6. tungstenite draws the masking keys from `rand`
- Kind: misfit
- Where: device.md DEV-GEN-003 (every random byte through `OsEntropy`); tungstenite 0.30 frame masking
- Says / does: a WebSocket client masks every frame with 4 random bytes tungstenite draws from `rand`; they are not secrets (RFC 6455 §10.3) and the API offers no hook.
- Done here: the `Sec-WebSocket-Key` is drawn through `OsEntropy` and set on the request; the masks stay tungstenite's.
- Proposed fix: DEV-GEN-003: "except the WebSocket frame masks of tungstenite".
- Evidence: `net/socket.rs` `open`

## t1-7. A refused upgrade's body is what came with its headers
- Kind: misfit
- Where: device.md §10.6 (a JSON refusal of the upgrade), DEV-NET-020; tungstenite 0.30 `HandshakeError::Failure(Error::Http(resp))`
- Says / does: tungstenite returns a non-101 answer with the bytes it had read past the headers as the body and gives the stream no more; a JSON error that arrived in a later segment parses as `device/bad_answer` (still `RelayRefused { req: None }` and `Disconnected { unreachable: false }`, only with another code).
- Done here: nothing more; the relay's refusals are short and come in one write.
- Proposed fix: none (or the upgrade read by the device itself before handing the stream to tungstenite).
- Evidence: `net/socket.rs` `open`

## t1-8. The socket's DNS lookup has no limit
- Kind: misfit
- Where: device.md §10.10 (DNS, TCP and TLS in 10,000 ms); `net/socket.rs` `tcp`
- Says / does: `std` offers no timeout for `ToSocketAddrs`; TCP (`connect_timeout`) and TLS (socket timeouts) are bounded at 10,000 ms each. HTTPS keeps ureq's resolver limit.
- Done here: nothing; a hung resolver delays only that `Connect` (and `shutdown`'s join, t1-10).
- Proposed fix: none for the prototype; a resolver thread with a deadline in the hardening stage.
- Evidence: `net/socket.rs` `tcp`

## t1-9. An upgrade refused `token_stale`
- Kind: decision
- Where: device.md §10.3 case 2, §10.6 (a JSON refusal of the upgrade ends the `Connect`)
- Says / does: §10.3 logs in on any `401 relay/token_stale`; §10.6 lists every JSON error of the upgrade as a refused `Connect`.
- Done here: as for any request, `token_stale` on the upgrade is a login on the https thread and one more upgrade with the new token (`Job::Relogin { reopen: true }`); a second one ends the `Connect` as §10.6 states. A close with 4003 is a login, then `Disconnected { unreachable: false }`.
- Proposed fix: device.md §10.6: name the upgrade's `token_stale` in the `token_stale` row.
- Evidence: `net/mod.rs` `Worker::relogin`

## t1-10. `shutdown` may wait for a socket being opened
- Kind: misfit
- Where: device.md §17.2 (returns within 10,000 ms), DEV-THREAD-003 (every thread joined)
- Says / does: `taskdeck-net` opens a socket on its own thread: TCP and TLS up to 10,000 ms each, the upgrade and the welcome up to 20,000 ms; `shutdown` joins it, so a relay that stalls an open can make `shutdown` take longer than 10,000 ms (as an HTTPS request in flight on `taskdeck-https` already could).
- Done here: nothing.
- Proposed fix: the hardening stage: interruptible opens (a socket closed from `shutdown`).
- Evidence: `net/mod.rs` `Worker::stop_socket`

## t1-11. HTTPS on the device's own rustls configuration
- Kind: decision
- Where: device.md §10.1, DEV-NET-002; `net/tls.rs` `Connect`, `net/http.rs` `Client::new`
- Says / does: ureq offers the WebPKI roots only with its feature `rustls-webpki-roots` (which would change `Cargo.lock`) and takes no `ClientConfig`.
- Done here: the agent is built with `Agent::with_parts` and a connector chain TCP, then the device's TLS connector (`ureq::unversioned::transport`), which wraps the stream in a `rustls::ClientConnection` of the run's `ClientConfig`; the socket uses the same `ClientConfig`. No proxy or other TLS connector is in the chain. `ureq::unversioned` may change in a later ureq: the pin (`=3.5.2`) holds it.
- Proposed fix: none.
- Evidence: `net::tls::tests::bundled_roots_are_webpki_roots`

## t1-12. A socket `error` of `429 relay/budget` carries no `until`
- Kind: spec-silent
- Where: relay.md §11.3 (`0x88 error`: req, status, code), device.md §10.6 (`429 relay/budget` as JSON: `until` from the body)
- Says / does: the socket's error message has no `until`.
- Done here: a socket `error` with status 429 or 507 is `RelayRefused { req, until: next 00:00 UTC }`, the day the relay's budget ends.
- Proposed fix: device.md §10.6: say so for the socket.
- Evidence: `net/socket.rs` `message`

## t1-13. `TrustRoots::Extra` on Android
- Kind: decision
- Where: device.md §11.1 item 2; `net/tls.rs`
- Says / does: `rustls-platform-verifier` takes extra roots everywhere but on Android.
- Done here: with `test-trust`, `Extra(pem)` adds the anchor to the platform verifier on desktops (`Verifier::new_with_extra_roots`); on Android it is the platform verifier alone. devicectl's `--trust-pem` stays "not built yet".
- Proposed fix: none.
- Evidence: `net/tls.rs` `Tls::new`

## e1-1. Seed 5629730191618204898: the simulated user retires a sleeping identity without exporting its unsent edits
- Kind: misfit (the simulator's world; the owner decides, nothing changed)
- Where: engine.md §31.7 invariant 3 ("retired while cut off, as invariant 2 states"), §24.5 step 1, §9.3, §28.5 step 3; device.md `re_pair` ("first `User(ExportUnsent)`"); `src/sim/world/load.rs` `begin_repair` (`if self.idents[o].proc.is_some()`), `src/sim/check.rs` invariant 3
- Says / does: `gate` seed 5629730191618204898 (base 5629730191618204853). Dev 0 enqueues a held create (trace line 3446, §9.3: not sealed for 30,000 ms) and sleeps 23 s later (line 3452, `Shutdown`, the record durable). A fork (t 22,202,409) serves dev 2 from a copy; there dev 2 revokes dev 0 with `replace` and emits `ReplaceReady { dev 0 }` (line 3905, as §28.5 step 3 says; it cannot know the branch is a fork). The simulated user then retires identity 0 and re-pairs machine 0, but sends `ExportUnsent` only to a running process; dev 0 is asleep, so §24.5 step 1 never runs and the entry stays, unsent, in a retired identity's outbox. The revoke is not in the reference log, and no relay acknowledged the entry, so the check finds no outcome of invariant 3. Every engine step follows the spec.
- Done here: nothing (simulator and invariants are not changed).
- Proposed fix: simulator: `begin_repair` exports from an identity whose process is not running too (start it, `ExportUnsent`, then retire), as device.md `re_pair` does. Or, if the owner reads invariant 2's retired outcome as vacuous for an entry no relay acknowledged (its device met no reference relay state after the fork that removed its revocation), the check is too strict.
- Evidence: `TD_SIM_SEED=5629730191618204898 TD_SIM_CONFIG=gate cargo test --release -p taskdeck-sync --test simulator one_seed`: "invariant 3 at line 3446: dev 0: enqueued entry 8900dd012239afb6bd23250ef940d5b7 is accepted 0 times and not held or refused (in its outbox: true): no relay acknowledged it; its device was retired, but no relay acknowledged it"
- After e1's f7-4 commit (an own frame's seq is read at once) the seed's trace changes (13,460 lines, sha256 74f0b6e2…) and it passes, as do the 50 seeds of base 5629730191618204853: the timing moved, the world's gap (a retired sleeping identity's unsent edits) is still there.

## e1-2. A follow's candidate session that ends (fit f7-3)
- Kind: decision
- Where: engine.md §28.3 "every other device" step 4 (silent on a candidate session that ends), §28.8, ENG-OPS-003; `taskdeck-sync` `engine/sess.rs` `step_session`, `engine/movement.rs` `follow_open`, `follow_target`
- Says / does: the spec says the engine "reads from the new relay as a candidate" and ends the follow on a missing `Fence` or a wrong code; it says nothing of a candidate that drops the session or a `Start` in between. The engine connected the old relay and the follow stayed at stage 1 for 30 days.
- Done here: while a follow lasts, every `Connect` of the session table goes to the candidate, under the `Offline` row's guards (a refused login there: once per 3,600,000 ms, §11.1); a `Start` that finds the follow's record opens the candidate again; the operation's 30-day timeout (§28.8) ends the follow with `engine/op_timeout` and the old relay is the target again. Chosen over ending the follow at the first disconnect: an address the user typed is not wrong because the network dropped once.
- Proposed fix: engine.md §28.3 step 4 could say so in one sentence (not written: no format or protocol change).
- Evidence: `relay_tests::a_follow_whose_candidate_drops_the_session_connects_the_candidate_again` (before: the Connect after `Disconnected` named the old relay)

## e1-3. Another failing seed at the worktree's first commit (not chased)
- Kind: engine-fault or simulator (open; not diagnosed)
- Where: `gate` seed 17233517178814836673, base 17233517178814836639 (the 50 default seeds of commit ef29c09)
- Says / does: invariant 3 at trace line 3102 ("dev 0: enqueued entry e215ea70… is accepted 0 times and not held or refused (in its outbox: true): no relay acknowledged it", 261 violations) and invariant 6 at line 5751 (dev 0 `Reconciling`, `L` 72, relay head 73, queued 74, no read). Faults before it: an injected frame at 73 (bad signature), a rollback 73 → 73. The trace is identical with and without this task's changes (sha256 7fb285e4…), so it is older than them.
- Done here: nothing (the brief: name it, do not chase it).
- Proposed fix: diagnose in the engine stage: why a session with a known head above `L` issues no read.
- Evidence: `TD_SIM_SEED=17233517178814836673 TD_SIM_CONFIG=gate cargo test --release -p taskdeck-sync --test simulator one_seed`; after e1's f7-4 commit its trace changes (18,857 lines) and it passes, undiagnosed.

## e1-4. Reset trust onto the same relay: closed without a format change (fit f7-5, f7-6)
- Kind: decision
- Where: engine.md §28.7, §11.9 (`401 relay/unauthorized` row), ENG-SESS-007, new ENG-OPS-014; `taskdeck-sync` `engine/sess.rs` `closed_here`, `on_relay_refused`
- Says / does: f7-5 and f7-6 as recorded there.
- Done here: the first proposal of f7-5, no format change: a welcome at the relay of `M_K`'s latest accepted `Fence`, showing `fenced` with a `fence` equal to the target the device followed (host, door, home generation), means the board was closed onto another board of that relay: stop `Closed`, action `RePair`, `Disconnect`, no alarm; after a `Start` the next welcome stops it again. A move's new relay is seeded open, so it never shows that welcome. f7-6: on a board that followed a `Fence` at `f`, the refused login raises `relay_behind` first only when the refusing relay can have acknowledged an own entry (`L > f` and `last_ctr > 0`, or an outbox acknowledgement above `f`); what the old relay acknowledged is still there, fenced. The door check of f7-5's proposal (the board's door at that host differs from the `Fence`'s) is not used: the engine never learns its board's door from a welcome, only the target's. `device.md` §18.6 ("find they are not members, and re-pair") holds as written and is not changed.
- Proposed fix: none beyond the spec text written (engine.md §11.9, §28.7, ENG-SESS-007, ENG-OPS-014; CHANGES.md).
- Evidence: `relay_tests::a_board_closed_onto_the_same_relay_stops_who_follows` (before: no stop `Closed`), `relay_tests::a_closed_board_is_fenced_to_nowhere_and_stops_who_follows` (before: `stops: [Evidence, Closed]`)
- **The lead, 2026-11-29 (decision L15): f7-6's part withdrawn, f7-6 open.** E1's f7-6 change narrowed ENG-SESS-007's alarm to an acknowledgement above the `Fence`'s seq. That also drops `relay_behind` when a move's new relay later refuses, as `unauthorized`, a device that logged in there before and holds only acknowledgements from before the move (`L = f`): a relay losing a seeded board, where the old rule rightly alarmed. Narrowing a MUST is the owner's (plan §3.5) and f7-6 was not on the owner's list, so the `acked_here` hunk, its test lines and its spec text (§11.9's row, ENG-SESS-007, the CHANGES row's second half) are reverted; the same-relay close (f7-5, ENG-OPS-014) raises no alarm without it. A sound fix needs to tell a first login refused at the `Fence`'s relay (a close onto another relay: no alarm) from a refusal by a relay this device logged in at before (an alarm), which needs that fact kept durably.

## p1-1. The page's "Use the desk's picture" now only removes the phone's own picture
- Kind: decision
- Where: bridge.md §8 (the page's words), §6.4.4 (`headers.clear`); the owner's decision of 2026-11-29 (plan §3.5)
- Says / does: the button's words promise the desk's picture; there is none any more.
- Done here: the route calls `clear_own_picture()`, which answers `None`; the page's words are left as they are for the consolidation.
- Proposed fix: bridge.md §8: the button's words ("Remove my picture"), with the page fork.
- Evidence: `crates/taskdeck-android/src/device_backend.rs` `background`

## p1-2. bridge.md §6.4.4 still says the phone shows the shared picture after a clear
- Kind: decision
- Where: bridge.md §6.4.4 (the text after its table), §8
- Says / does: after `clear` the phone "shows the shared picture again"; now it shows none.
- Done here: left for the consolidation with p1-1 (§8 governs the page); §7.4 was changed because it named DEV-PIC-002, which is withdrawn.
- Proposed fix: bridge.md §6.4.4: "then the page shows no picture".
- Evidence: `docs/sync/spec/CHANGES.md`, the row of 2026-11-29

## p1-3. A damaged `own-picture.tdk` is reported as `Quarantined`
- Kind: decision
- Where: device.md §7.4 (the last row of its table: "removed and treated as absent; reported"), §25 `OpenWarning`
- Says / does: `OpenWarning` has no variant for a removed file.
- Done here: the file is removed and reported as `Quarantined { kind: 19, file: "own-picture.tdk" }`; `store/identity_dir.rs` `Reader::drop_damaged`.
- Proposed fix: none, or a `Removed { kind }` warning in §25 when the other cache files are built.
- Evidence: `store::tests::own_picture_at_open`

## p1-4. A JPEG cut inside its scan decodes
- Kind: spec-silent
- Where: device.md §14.3 step 2, DEV-PIC-005; the `image` crate's JPEG decoder
- Says / does: the decoder fills a scan cut short and answers a picture; only a JPEG cut before its scan (or its headers) fails.
- Done here: accepted: the result is re-encoded like any other (DEV-PIC-005 holds); the unit test refuses JPEGs cut at 3 bytes, 20 bytes and before `FF DA`.
- Proposed fix: none.
- Evidence: `picture::tests::dev_pic_005_png_and_truncated_jpeg_refused`

## p1-5. How the reminder leads are read back
- Kind: decision
- Where: device.md §17.12, §25; android note s3-2
- Says / does: `set_reminder_leads` stored the leads, and nothing read them back.
- Done here: `DeviceStatus.reminder_leads` (so the phone's `status` carries them, as `reminder_leads: {event_lead_minutes, block_lead_minutes, due_lead_minutes}` by bridge.md §11.4.1) and `Device::reminder_leads()`; written into §17.12 and §25.
- Proposed fix: none.
- Evidence: `local::tests::look_dials_and_own_picture_in_local_only_mode`

## p1-6. `top` is averaged before the look's encode
- Kind: spec-unclear
- Where: device.md §6.4.11 (`top`: "of `look`"), §14.2 step 7 (today's code, phone.rs:1630-1638)
- Says / does: today averages the top eighth of the pixels handed to the encoder, not of the decoded `look` bytes; the two differ by the codec's error.
- Done here: today's, as §14.2 step 7 asks ("reproduce today's look").
- Proposed fix: §6.4.11: "the average RGB of the top eighth of the pixels `look` was encoded from".
- Evidence: `picture.rs` `make_look`

## p1-7. Withdrawing DEV-PIC-001 to DEV-PIC-004 reaches the requirement map
- Kind: misfit
- Where: `docs/sync/spec/README.md`'s requirement map (SYNC.md §3 row 10, §7 row 3), bridge.md §7.4
- Says / does: spec-lint refuses a withdrawn id in the map or as live elsewhere.
- Done here: those map rows now name DEV-PIC-005 (the one picture rule left), the desktop row names no picture clause; bridge.md §7.4 names DEV-PIC-005. Both in the CHANGES row.
- Proposed fix: none.
- Evidence: `bash scripts/spec-lint.sh`: ok

## p1-8. How the picture calls run
- Kind: decision
- Where: device.md §4.2 (`taskdeck-picture`, "on demand"), §14.3, §17.12
- Says / does: the spec names the thread and the steps, not how the calls are ordered.
- Done here: the sync thread runs the three calls one at a time in arrival order (`picture_queue`); each job runs on a new `taskdeck-picture` thread whose whole body is under `catch_unwind` and whose result comes back through the sync thread's channel; the sync thread writes the file, publishes and answers. `shutdown` joins a running job and answers the queued calls `device/closed`. `set_look_dials` clamps each dial to 100; when re-making the look fails it keeps the look shown and answers its id. A job whose identity changed meanwhile is answered `device/needs_sync`. `aspect_milli` is 720 / 1560 rounded: 462.
- Proposed fix: none.
- Evidence: `picture.rs`; e2e `picture::own_picture_on_the_phone`

## x1-1. An ICS URL on loopback cannot be `http`: the core refuses it
- Kind: misfit
- Where: device.md §11.1 item 1 ("ICS URLs with the scheme `http` whose host is `127.0.0.1`, `[::1]` or `localhost`"); `core.md` `checked_url` (`core/url_http`, a host with a dot)
- Says / does: the spec lets `test-trust` fetch `http` ICS URLs on loopback, but `add_subscription` refuses every `http://` URL at compile, so no such subscription can exist.
- Done here: as for a relay host, with `test-trust` an ICS URL (or redirect target) whose host as written is one of the three loopback names is reached over `http` whatever its scheme, so the tests subscribe to `https://127.0.0.1:<port>/…`; an `http` loopback `Location` is followed too. Without the feature every hop is `https` (`fetch/ics.rs` `target`, `Target::wire`).
- Proposed fix: §11.1 item 1: "ICS URLs and redirect targets whose host is one of the three loopback names are reached over `http`".
- Evidence: e2e `fetchers::three_redirects_and_not_four`; unit `fetch::ics::tests::step_one`

## x1-2. A body the ICS parser refuses had no code
- Kind: spec-silent
- Where: device.md §13.1.2 step 7 and its table, §21; `taskdeck_core::ics::parse` returns `Err(String)` for a file that is structurally not a calendar
- Says / does: the table had no code for the parser's `Err`, and DEV-ICS-006 forbids any text but the table's (today's build showed the parser's message).
- Done here: `device/ics_parse`, "that calendar's file is not a calendar", added to §13.1.2's table and §21 (a format: the overlay's `why` is written to `overlay.tdk` and `subscribed_cache.json`), with a line in CHANGES.md.
- Proposed fix: done in the spec.
- Evidence: unit `fetch::tests::the_fixed_texts_dev_ics_006`

## x1-3. How the fetchers run on the sync thread's side
- Kind: decision
- Where: device.md §4.2 (`taskdeck-calendars`, `taskdeck-weather`), §13.1.1, §13.1.3, §13.2
- Says / does: the spec gives the threads, the cadence and the results, not how they are handed over.
- Done here: the sync thread keeps the cadence on the monotonic clock (a round at once when the enabled set or a URL changes or the place changes, else 600,000 ms after the last start) and hands each thread one job at a time: the calendars thread gets the enabled subscriptions not set aside with their cached feed bodies (read by the sync thread) and the previous overlay, and builds the round's overlay as today's `fetch_all` (a failure keeps its previous events; `covers` moves only when something was read; `without_repeated_location` ported). The sync thread then drops what the board no longer has enabled, adopts (`adopt_overlay`: same digest keeps the events and copies status and covers, no write), writes the bodies of `200`s, the last good fetches, the quarantine and `named`, and submits at most one rename per subscription. The weather thread does one round (3 attempts, 1, 2, 4 s, a stop ends a wait). `added_here` is filled from the `Enqueued` reply (synced) or the applied reply (local-only). After every turn that changed the board (and once the engine's local events are drained, so a replay at `Start` does not look like an empty board) the overlay drops subscriptions gone or disabled, the feed body files of subscriptions gone or with another URL hash are removed, and quarantine records whose subscription is gone, disabled or has another URL are cleared; `added_here` and `named` keep only ids on the board. `shutdown` joins both threads; a fetch in flight finishes first (at most its own timeout). DNS is the operating system's, on the calendars or weather thread, without its own timeout: the 20 s limit is checked after it.
- Proposed fix: none.
- Evidence: `fetchers.rs`; e2e `fetchers::*`

## x1-4. The fetchers in test builds; the weather origin hook
- Kind: decision
- Where: device.md §11.1 item 8, §13.2 (`api.open-meteo.com`), §20 (tests do not touch the network)
- Says / does: §11.1 lists a test resolver and a panic hook but no way to point the weather at a test server; and every `open` starts the fetchers, which in a test would reach the internet.
- Done here: `taskdeck_device::set_test_hooks(TestHooks { resolve, weather_origin, panic_url })` (`test-trust` only) is read by the next `open`; devicectl sets it from `--resolve <name>=<ip>` (repeatable), `--weather-origin <host:port>` (Open-Meteo replaced by that loopback origin, over `http`, still through the guard) and `--ics-panic <url>` (§19.1 updated). With `test-trust` the fetchers run only once the hooks were set (devicectl always sets them), and never in the crate's own unit tests, so the desktop's `headless_flows`, the android crate's tests and the device's unit tests reach no network; a release build always runs them.
- Proposed fix: §11.1 item 8: add "a loopback origin for Open-Meteo", and "with the feature the fetchers run only after the hooks are set".
- Evidence: `fetch/mod.rs` `Config::new`; e2e `fetchers::the_weather_and_a_failed_round`

## x1-5. devicectl's `overlay`, `weather` and `set_weather_place`
- Kind: spec-silent
- Where: device.md §19.2's table
- Says / does: the table had `fetch_now` but no command to read what the fetchers published, nor to choose the phone's place.
- Done here: three rows added to §19.2: `overlay` (the overlay's serde form and `overlay_fetched`), `weather` (`fetched_ms`, `source`, the report's serde form) and `set_weather_place`; `status` shows `weather_age_ms` when there is a report.
- Proposed fix: done in the spec.
- Evidence: e2e `fetchers::*`

## x1-6. The apps on the fetchers
- Kind: decision
- Where: desktop.md decision D5; the bridge's `/api/weather` and snapshot (`crates/taskdeck-android/src/device_backend.rs`)
- Says / does: the desktop ran its own calendars and weather threads until the device's existed; the phone reads `view().weather()` and the snapshot's overlay.
- Done here: the desktop (a `desktop:` commit) drops `subscriptions::Feeds`, its own ICS parser (`src/ics.rs`, used by the fetch alone), `weather::get_weather` and the report it built, with their tests and `reqwest`; `Deck::refresh` adopts the facade's overlay into the display mirror when `Changes::overlay` moves, and the forecast column's grid comes from `weather::grid(Published::weather())`. Its own feed-name adoption goes too (the device does it, DEV-ICS-008). The phone needed no change: `set_weather_place` reaches the weather thread (e2e `fetchers::the_weather_and_a_failed_round` drives it through devicectl). The root package's `cargo clippy --all-targets -- -D warnings` fails before and after this change on lints in files this milestone does not touch (`build.rs`, `archive.rs`, `tasks.rs`, `ui.rs`, ...); this change adds none (the warning list shrank from 45 to 42).
- Proposed fix: none here; the root package's lints are stage `desktop`'s.
- Evidence: `cargo test --locked --lib` 195 passed, `--no-default-features --lib` 179 passed, `headless_flows` 8 passed

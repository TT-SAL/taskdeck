# M2 (P1): the phone's own picture, the look dials, the reminder leads; the shared picture removed

Owner's item c, with android's note s3-2 (`device.md`, "How this stage is run (the owner's decisions
of 2026-11-29)", and decision L10). Model `opus`, effort `high`; one builder, a continuation only if
you stop. Common rules: `README.md` beside this file. You start while M1's pull request is in CI:
your worktree holds M1's commits; the lead merges any CI fix of M1 into your branch.

## Where

- Worktree `/home/user/taskdeck-m2`, local branch `device-m2` (made by the lead). Never push.
- `CARGO_TARGET_DIR=/home/user/td-target/m1` (the device crate's warm directory: one device builder at a time).
- **Paths:** `crates/taskdeck-device/`, `tests/e2e/`, `docs/sync/status/device/fit.md` (entries
  `p1-<n>`); spec text in `docs/sync/spec/device.md`, `docs/sync/spec/bridge.md` and `CHANGES.md` as
  item 1 says; and, each in a commit of its own with its area as the subject's first word:
  `crates/taskdeck-android/` and `android/` (`android:`, items 4 and 5), `src/deck_sync.rs`
  (`desktop:`, item 6).
- Read (sections only): `device.md` §4.2 (the `taskdeck-picture` thread), §6.1, §6.4.11, §6.4.14,
  §7.4 (what open does with a bad `own-picture.tdk`), §14 whole (lines 1030 to 1081), §16 (`look`,
  the reminder leads), §17.5 (the snapshot's `look` and `dials`), §17.12, §25 (`PictureView`,
  `DeviceStatus`); `bridge.md` §6.2 rows 4 and 5, §6.4.3, §6.4.4, §7.4 (the picture id), §13.1 (the
  "Devices: reminders" row), §21; android's notes `docs/sync/status/android/notes.md` j1-2 and s3-2.
- **Today's picture code** was removed with the old phone server; read it from history: `git show
  1aee349^:src/phone.rs` (the crop, resize, blur and tone map and the top colour near lines
  1525 to 1640, the constants near 1423 to 1520). §14.2 step 7 says what the look is; reproduce
  today's look, not a new one.

## Build

1. **The shared picture removed (the owner's decision, plan §3.5).** Remove `Device::set_shared_picture`
   and `clear_shared_picture` (and any devicectl row for them, §19.2's `set_picture`); the device
   ignores `Notify(ReuploadPicture)` (it changes nothing and shows nothing). Neither §14.1 nor §14.2
   is built: `Published::picture()` is the phone's own picture while it has one, else none, on every
   platform. Spec text (a cross-crate API): in `device.md`, §14's introduction, §14.1 and §14.2 say
   that the shared picture was removed by the owner on 2026-11-29 (what stays: §14.2 step 7's look and
   step 8's id, which §14.3 uses), DEV-PIC-001 to DEV-PIC-004 marked `(withdrawn)` the way
   DEV-KEY-005 is, §17.12's two rows and §25's two methods gone, §19.2's `set_picture` row gone, §8.4's
   `ReuploadPicture` row "ignored", `picture.tdk` (kind 13) kept in §6.1 as reserved and never
   written (its §6.4.11 layout stays: §6.4.14 uses it), §14.3 and §17.5 without "else the shared
   one"; in `bridge.md` §6.6's list of methods no route reaches, the two names gone. **Not** the
   page's words: the page's "Use the desk's picture" button now only removes the phone's own picture;
   its words are left for the consolidation (`bridge.md` §8 governs them, and §6.4.4 says the phone
   then shows the shared picture again): log both in `fit.md` (kind `decision`). `core`'s
   `set_picture` and `seal`'s picture blob stay, unused. One line in `CHANGES.md`; `bash
   scripts/spec-lint.sh` passes.
2. **The phone's own picture (§14.3, DEV-PIC-005), done properly.** `set_own_picture(bytes)`: synced
   mode only (`device/needs_sync`); 1 to 6,291,456 bytes (`device/picture_too_large`) starting
   `FF D8 FF` (`device/picture_format`), checked before anything else; decoded only with
   `ImageReader::with_format(ImageFormat::Jpeg)` under `image::Limits` of §14.1 step 3, **inside
   `catch_unwind`**, on the `taskdeck-picture` thread (DEV-THREAD-002: never on the sync thread); a
   failure or panic is `device/picture_decode`; centre-cropped, resized and re-encoded (§14.2 step 6),
   its look made with the device's dials (§14.2 step 7), `own-picture.tdk` written by the sync thread
   in §6.4.14's layout, then published; the call returns the look's id after the publish. Never
   sealed as a blob, uploaded, or put in an intent, frame, backup or the board. `clear_own_picture()`
   removes the file, publishes, returns `None`. Both raise `Changes.picture`. At `open`, a valid
   `own-picture.tdk` is published; a damaged one as §7.4 says.
3. **The look dials (`set_look_dials(blur, light)`, §14.2's last paragraph, §16).** Stored in
   `device.tdk`'s `look` (in `device.json` in local-only mode, §16), the shown picture's look re-made
   from its stored clean copy on the picture thread and its file rewritten, published, the id returned
   (`None` when no picture is shown, the dials still stored). The snapshot's `look` and `dials`
   (§17.5) follow.
4. **The reminder leads readable (android s3-2).** The leads `set_reminder_leads` stores (§16) are
   read back through the facade: choose the shape (a `DeviceStatus` field, or a `Published` query
   beside `weather_place()`), write it into §25 and the row of §17.12 (a cross-crate API), and give
   the phone's "Devices: reminders" row the current values (`android:` commit: the `call` row or the
   status's serialiser in `crates/taskdeck-android/src/facade_json.rs`, and `DevicesModel` in
   `android/`). Keep it small.
5. **The phone's rows (android j1-2; `android:` commit).** In `crates/taskdeck-android/src/device_backend.rs`,
   `PageFacade`'s three picture methods call the facade instead of answering `bridge/not_built`; the
   rows keep their own checks (§6.4.3, §6.4.4); `picture` answers the shown look's id; the asset
   handler serves `/bg-<id>.jpg` from `Published::picture()`'s look bytes only (BRIDGE-ASSET-003;
   `AssetRules.kt` already matches the path: check what serves it). The routes' error mapping stays
   §6.5's. `cargo test --locked -p taskdeck-android` and its clippy green; `bash android/ci.sh unit`
   if the Kotlin changes (the tools: `eval "$(bash scripts/dev-setup.sh --env)"` after `bash
   scripts/dev-setup.sh android`, in the background). Instrumented tests run only in CI: if you add
   one, keep it to one flow (a JPEG posted to `/api/background` shows as the page's background).
6. **Desktop's upload row (`desktop:` commit):** remove the "Shared picture" row of "not available
   yet" (`src/deck_sync.rs`, near line 976) and anything that only it used; `cargo check --locked -p
   task_deck --all-targets` and the root package's library tests that touch it green (in the
   background).
7. **End to end (`tests/e2e/`), one flow:** a devicectl started with `--platform android` pairs with a
   desk through the standby, sets its own picture (a JPEG the test makes with the `image` crate),
   shows its look in `picture()` and the snapshot, keeps it across a restart, changes the dials (a new
   id), clears it (none); the desk's board and its blobs never carry it (the relay saw no blob
   upload). devicectl gets the commands the test needs (`set_own_picture` takes a file path,
   `clear_own_picture`, `set_look_dials`, `picture`), as §19.2's table lists them.
   Unit tests where they come naturally: the size and magic checks before decoding, a PNG and a
   truncated JPEG refused, a decoder panic caught (the `test-trust` hook of §11.1 item 8 style, if
   you need one), the look's dimensions and quality.

## Gate

The README's green, and: `cargo test --locked -p taskdeck-android`, `cargo clippy --locked -p
taskdeck-android --all-targets -- -D warnings`, `cargo check --locked -p task_deck --all-targets`,
`bash scripts/spec-lint.sh`.

## Answer

Structured output: `done`, `commits` (sha and subject), `e2e_tests`, `unit_tests` (how many new),
`changed_paths`, `spec_changed` (where), `findings` (the `fit.md` ids), `next`.

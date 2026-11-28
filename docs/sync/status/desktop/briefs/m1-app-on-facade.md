# B1: `TaskApp` on the facade, local-only mode

Milestone M1, plan §6.9 task 1. Common rules: `README.md` beside this file. Task id `b1` (a
continuation agent, if one runs, is `b1b`).

## Goal

Plan §6.9 item 1: "Put `TaskApp` on the facade in local-only mode. With no sync configured, the wall
calendar behaves exactly as today. The UI keeps its own display order and never reorders replicated
data. Times convert to local at the edge. The notepad edits a draft. The palette and the home place
become board settings."

After this task the desktop app opens its data folder through `taskdeck_device::Device` (local-only
mode: core over today's plain files, `device.md` §9), every change goes through `Device::submit`,
and nothing in `src/` writes the board's plain files any more (the facade writes them in today's
formats and order, §9.3). A user of today's build sees no difference.

## The approach (the lead's decisions D1 to D5 in `docs/sync/status/desktop.md`)

1. **A display mirror.** `TaskApp` keeps today's display types and code: `board::Board` as the
   container the UI reads (`items: Vec<tasks::Active>`, the `ArchiveLog`, notes, subscriptions,
   overlay), the planner, scoring and archive code over them. The mirror is rebuilt from
   `Device::view()` (`Arc<Published>`) whenever the view's `version()` moves: core `Item` →
   `Active`, `ArchiveRow` → `Archived`, `Subscription` → today's, times through the device's zone
   (`device.md` §9.3 "Mapping to today's types" states the field mapping; use the same one, here at
   the edge, `DateTime<Local>` in the UI only). Rebuild the archive only when it changed (it is
   10,000 rows on the `archive-10k` board). `Board::replace` exists for this (the old client used
   it). The UI never calls `Board::apply`, `save_*`, `adopt_temporaries` or `seed_version` on the
   real data folder again; make that structural (for example a mirror whose `data_dir` is not the
   data folder, or a mirror type of your own), not a convention.
2. **Edits go to the facade.** `TaskApp::apply(command)` maps today's `board::Command` to
   `taskdeck_core::intent::Intent` (they are field for field the same, `core.md` §12.3; but a
   `session` in today's command is an **index** into `Active::sessions`, in the intent a block
   **sid**: keep each mirrored session's sid beside it so the index maps to the sid), calls
   `Device::submit` (or `submit_named` where a create is followed by the name the user is about to
   type, then `release_hold`; in local-only mode both behave as `submit`), maps the core `Reply`
   (`id`, `session` as a sid → back to an index, `moved`) and a `DeviceError` (code, status,
   message) to today's `Reply` and `BoardError` so every caller in `ui.rs` keeps working, then
   rebuilds the mirror from `view()` (which already holds the change when `submit` returns) and runs
   today's follow-ups (`summarize_calendar`, `phone_changed`, the planner's ghosts, the calendars
   service's subscription list).
3. **A windowless module** (`src/deck.rs`, or a name you choose) holds everything above that needs
   no window: opening the device, the mirror, the command mapping, the notes draft calls, shutdown.
   `TaskApp` holds it and calls it; the headless tests call the same functions. DOCUMENTATION.md
   §14.2 gives what has no window in it a module of its own; screens stay in `ui.rs`.
4. **Fetchers stay as they are** (the owner: until `device`'s fetchers exist, today's fetch threads
   keep feeding calendars, weather and the background picture). The calendars thread's overlay
   is adopted into the mirror and `subscribed_cache.json` is written as today
   (`adopt_calendar_overlay`); a mirror rebuild keeps the UI's overlay, not `Published::overlay()`
   (which is what the facade read at `open`). See notes.md `lead-1`.
5. **The desktop stops being a client of `taskdeck-server`** (D4): with `server_url` set, the app
   says so once at start (the folder opens as its own board) and does not start `sync.rs`. Leave
   `sync.rs`, `phone.rs`, `server_main.rs` and the `taskdeck-server` binary compiling (task 5 removes
   them); the `taskdeck-server` binary must still build. The **phone view served by the desktop
   keeps working**: its commands go through the same `apply` path to the facade, its snapshot is
   built from the mirror as today, and its version keeps rising across restarts as today's does
   (today's board seeds it from the clock).

## What to build

1. **Manifests and features** (root `Cargo.toml`, shared file; the change rides in this milestone's
   pull request): path dependencies on `taskdeck-device` and `taskdeck-core` (`workspace = true`),
   and `zeroize` if you need it; `[features] test-trust = ["taskdeck-device/test-trust"]` (never in
   `default`); `autotests = false` in `[package]` with explicit `[[test]]` targets, because today
   cargo picks up `tests/e2e/main.rs` (the device crate's suite) as a test of the root package and
   it does not compile; `[[test]] name = "headless_flows"`, `path = "tests/desktop/headless_flows.rs"`,
   `required-features = ["test-trust"]`. `Cargo.lock` changes only by the root's new dependency
   lines (check `git diff Cargo.lock`: no crate added or moved).
2. **Opening** (`main.rs`): `Device::open` with `data_dir = dirs.data`, the platform from `cfg`,
   `ZoneSource::System`, `TrustRoots::Platform`, a `build_id` of 1 to 64 bytes naming the app and its
   version, a `default_device_name` from the machine (valid by `seal.md` §5.5; fall back to a plain
   name), and a key store: under `test-trust` a `FileKeyStore` in a folder beside the data folder
   (never inside it); otherwise the platform's (`DpapiKeyStore` on Windows, `KeychainKeyStore` on
   macOS; their bodies are `unimplemented!()` until `device`'s task 5, which is safe here because
   local-only mode never calls them — check that in `store::open_folder`) and on Linux a store whose
   every call answers `KeyStoreError::Unavailable` (Linux release builds have none, `device.md`
   §12.2). **Drop `paths::claim_data_dir`**: the facade takes the same `taskdeck_data/.lock`
   (§5.2) and would find it held by this process; map `OpenWarning::FolderLocked` to today's
   second-instance warning. Map the other `OpenWarning`s and the import report to the startup
   messages today's `Board::open` gives (a quarantined file, frozen subscriptions). A failed open
   (`device/legacy_unreadable` with the kind and ids in `message`, §9.2 step 2) writes nothing:
   show the message and the kind and ids (the user repairs those items in the previous build), and
   run with an empty board that refuses edits rather than crash. `set_waker` with the event loop
   proxy (§17.3); on a wake, compare `changes()` with the last seen and rebuild the mirror when
   `view` moved.
3. **Shutdown:** `Device::shutdown()` replaces `flush_pending_saves` and `shutdown_sync` on every
   exit path (`exiting`, the restart button). It flushes the notes draft (§17.2, §17.6).
4. **The notepad edits a draft** (§17.6): an edit calls `set_notes_draft(text)` (debounce it in the
   UI if a call per keystroke shows); losing focus calls `flush_notes_draft()`; the facade's own
   30 s flush and the flush at shutdown do the rest; a mirror rebuild never overwrites text the user
   is typing; the notepad shows `notes_draft()` when there is one, else the board's notes. Today's
   `should_save_textbox_text`/`last_textbox_edit_time` debounce goes.
5. **The palette is a board setting:** the colours the UI paints with come from the board's
   `palette` (`view().board().palette`); choosing a scheme or editing the selected scheme's colours
   submits `SetPalette` with its six colours, and the desktop still writes `selected_colorscheme_id`
   and `colorschemes.json` as today (in local-only mode the facade writes nothing for a palette
   change and the next `open` reads the palette back from those two, §9.3 step 6).
6. **The home place is a board setting:** the weather coordinates come from the board's `home`
   (hundredths of a degree); confirming new coordinates submits `SetHome` and tells the weather
   service; the desktop no longer writes `coordinates` to `userconfig.toml` itself (the facade does,
   §9.3 step 6, keeping every other line).
7. **Display order** (CORE-READ-006, `core.md` §14.2, the paragraph after the table): the calendar
   summary orders a copy (the mirror) and its entries by ascending (start, id, sid). The task list's
   ranking, the daily shuffle and its seed stay exactly as today (DOCUMENTATION.md §14.4).
8. **CI** (small changes that ride in this pull request; `scripts/ci/README.md` gives the rules):
   - `scripts/ci/changes.sh`: the root package now links the device runtime, so `device` marks
     `root` (README: "when the root package gains a path dependency on a workspace crate, that
     crate's area must mark `root`"), and `root` then marks `foundation` (the fixture generator links
     the root package): mind the order of the propagation at the end of the script. A rule
     `tests/desktop/*` → `root`. The README's area table says the same. Update
     `scripts/tests/test-ci-changes.sh` (and `test-ci-reads.sh` if `reads.sh` needs it) so that
     `bash scripts/tests/run.sh` passes; `bash scripts/ci/reads.sh` must pass on the tree.
   - `scripts/gates/desktop.gate`: the `headless-flows` row's command gains `--features test-trust`
     (as `device`'s decision L2 did for its `e2e` row).
   - `.github/workflows/ci.yml`: one step in the `desktop` job (all three systems) after "The app
     builds": `cargo test --locked -p task_deck --features test-trust --test headless_flows`.
9. **Tests.** `tests/desktop/headless_flows.rs`, the start of the stage's headless suite; this task
   adds the **edit** flow in local-only mode, through the module of item 3 (the code path the
   screens call): copy a made-up board (`fixtures/boards/small/`, read from the path, never edited)
   into a temporary folder, open it, make the edits the screens make (add a task and an event,
   rename, plan a block and move it by session index, set a deadline, complete one, delete one,
   restore one from the archive, add and remove a subscription, set the notes through the draft and
   flush, change the palette and the home place), shut down, then check that (a) today's
   `board::Board::open` reads the folder back with those edits (the files are still today's), and
   (b) reopening through the module gives the same mirror. Unit tests beside the code for the
   mappings (an instant to `DateTime<Local>` and back, a session index to a sid and back, a
   `DeviceError` to a `BoardError` status). `fixtures/` changes nothing: if you touch `board.rs`,
   `tasks.rs`, `archive.rs` or `phone.rs`, `bash scripts/check-fixtures.sh` must still pass.

## Not this task

Settings → SYNC (task 2), creating or joining a board, the notes merge view, notices, banners, the
recovery sheet, backups, the shared picture, the import check, removing old code (task 5), changing
the panic hook (`src/panic_abort.rs` stays as it is for now).

## Read

- `docs/sync/status/desktop.md` (D1 to D5), `docs/sync/status/device.md` "For `desktop` and
  `android`: what the facade offers now".
- `crates/taskdeck-device/src/lib.rs` (the facade as built), `src/local.rs` (local-only mode).
- `device.md` §5.1, §5.2, §9 (in full), §16 (`device.json`), §17.1 to §17.6.
- `core.md` §12.2, §12.3 (intents), §13.1 (`Reply`), §14.2 (read queries and the display-order
  paragraph), §5 (time and zones) as needed.
- DOCUMENTATION.md §4.1, §14, §16 to §19 for what the UI does today; `src/ui.rs` around
  `TaskApp::apply` (about line 2696), `summarize_calendar` (about 2911), `save_textbox_text`,
  `set_colorscheme`, `set_weather_coordinates`; `src/main.rs`; `src/initialization.rs` (`exiting`).

## Output

`{done, summary, commits, tests_added, ci_changes, findings, not_done, next}`: `done` true only if
green as the README says; `summary` what works now in a few lines; `commits` the hashes pushed;
`tests_added` the test names; `ci_changes` each file under `scripts/` or `.github/` you changed and
why; `findings` the ids you added to notes.md; `not_done` what of this brief is not built, with the
reason; `next` what M2 (Settings → SYNC, part one) must know.

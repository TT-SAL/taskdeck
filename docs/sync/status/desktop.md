# Stage `desktop`: status

**State: every task of plan §6.9 built and merged, prototype grade; not final** (wave 3), as of
2026-11-29, the last milestone (M5) merged as 1aee349. The owner's decisions of 2026-11-28 (below) leave hardening to a later
stage, so this file does not say `final`. Lead: the session on branch `claude/great-sagan-uqm3xf`,
started 2026-11-28 after "device: facade" (TT-SAL/taskdeck#47) merged; `device` ran in parallel in
its own session and has stopped at its budget (`docs/sync/status/device.md`). Budget: **3.59 M of
4 M** agent tokens (ledger below). This file is the stage's memory: rewritten as things change, not
appended to.

**What works now** (each merged with CI green on Windows, macOS and Linux): the app on the device
facade with no sync configured, as today (M1, #50); Settings → SYNC part one, creating, pairing with
the code and the six digits, devices, revoke and replace, status, banners, notices, the notes merge,
the clock prompt, with Windows Hello or Touch ID and capture exclusion (M2, #54); part two, alarms and
adopt, the halted view and Skip, restore, purge, move, follow, reset trust, the printed sheet, and the
platform key stores in release builds (M3, #55); the import check, "Create board from this folder"
and "Export legacy" (M4, #59, with #58 in `device`'s paths); the old phone server, client, server
binary and fixture generator removed (M5, #60). The headless flows create, pair, edit, revoke, restore,
create from this folder and export run against `relay/standby.js` through the code paths the
screens call.

## How this stage is run (the owner's decisions of 2026-11-28)

These override SYNC_PLAN.md where they differ; everything else of plan §3 holds.

**Goal:** the desktop app complete on the new runtime, prototype grade, as fast as possible.
Hardening comes in a later stage.

1. **Do properly** anything costly to reverse: file and wire formats, keys and secrets (plan §3.4),
   APIs added, the import of today's files. DOCUMENTATION.md §14 stays off-limits.
2. **Everything else: build until it works end to end.** The agents' check is one headless test per
   major flow (create, pair, edit, revoke) through the code paths the screens call, against
   `relay/standby.js`. No separate verify, security or exit-review agents, no clause-coverage
   chasing, no new checker scripts, no budgets.
3. **Order:** task 1 (`TaskApp` on the facade; with no sync configured the app behaves as today),
   then tasks 2 and 3, wired to whatever the facade offers, adding each call as `device` merges it;
   task 4 once "Create board from this folder" works; task 5 (removing the old code) last. Until
   `device`'s fetchers exist, today's fetch threads keep feeding calendars, weather and the
   background picture.
4. **A small change needed in `device`'s paths:** its own pull request, noted in both status files.
   Anything larger: listed here ("Needed from other stages") and told to the owner.
5. **Specs:** findings are logged in `docs/sync/status/desktop/notes.md`; spec text is changed only
   for a format, protocol, crypto rule or cross-crate API.
6. **One pull request per milestone**; a small CI or shared-file change may ride in the pull request
   that needs it; merge when `gate` is green.
7. **Agents:** one builder per milestone (`opus`, `high`), a continuation agent only if it stops;
   `sonnet` (`high`) for mechanical work; never `max`.
8. **Budget: 4 million agent tokens**, booked by the ledger method of `docs/sync/status/device.md`
   (decision L5 there: per workflow, the higher of the workflow's own report and the sum over its
   agents' transcripts of input, cache writes and output). At 3 million the owner is told where the
   stage is; at 4 million it stops and reports what works, what does not, and what it cost.

The lead may open pull requests from its branch into `day-planner` and merge them itself once CI is
green. It asks the owner only about what plan §3.5 lists; otherwise it decides, records the decision
here, and keeps going.

## The plan of work

Briefs: `docs/sync/status/desktop/briefs/` (rules common to all in its `README.md`). One writer at a
time (plan §6.9: the stage is serial).

| Milestone | Plan §6.9 | Agent | What | Pull request |
|---|---|---|---|---|
| M1 | task 1 | B1 (`opus`, `high`; B1b only if B1 stops) | `TaskApp` on the facade in local-only mode; the windowless glue the screens call; the headless `edit` flow; CI and manifest changes it needs | "desktop: the app on the facade" |
| M2 | task 2 | B2 | Settings → SYNC, part one; `device`'s small additions (revoke, the acknowledgements) first, as a pull request of their own; the headless `create`, `pair`, `edit`, `revoke` flows against the standby | "desktop: SYNC settings, part one" |
| M3 | task 3 | B3 | the platform key stores in `deck.rs` first; then alarm evidence and adopt, the halted view and Skip, restore, purge with the retention wording, move, reset trust, the printed sheet (what the facade offers); the headless restore flow | "desktop: SYNC settings, part two" |
| M4 | task 4 | B4 | `--import-check` and its test over every legacy fixture, "Create board from this folder" (built by `device`, #53), "Export legacy" (`export_legacy` in `device`'s paths, a pull request of its own, after `device`'s W5 merges) | "desktop: the import" |
| M5 | task 5 | B5 (`sonnet`, `high`) | removing the replaced code, as far as its replacement exists | "desktop: the old code removed" |

## Decisions (with reasons)

- **D1. `TaskApp` reads a display mirror built from `Published`.** The UI keeps today's display
  types (`board::Board` as a read-side container, `tasks::Active`, `archive::ArchiveLog`), rebuilt
  from `Device::view()` whenever the view's version moves; every change goes through
  `Device::submit`, and the old `Board::apply` and its saves are never called by the desktop again
  (the facade writes the plain files, `device.md` §9.3). Reason: the shortest route that leaves
  DOCUMENTATION.md §14 untouched (widgets, scoring shuffle, planner, render loop); `Board::replace`
  already exists for the old client's replica. The mirror is the UI's own copy, so ordering it is
  the UI's display order and never reorders replicated data (SYNC.md §4.5, CORE-READ-006).
- **D2. The windowless glue is a module of its own** (`src/deck.rs` or as the builder names it):
  opening the device, the mirror, intents, the notes draft, shutdown, and later the SYNC flows.
  DOCUMENTATION.md §14.2 gives what has no window in it its own module; new screens stay in
  `ui.rs`. The headless tests drive this module, so they run the code paths the screens call.
- **D3. Feature `test-trust` on the root package** forwards to `taskdeck-device/test-trust`; the
  headless tests require it; release builds never enable it (plan §3.4). The root does not take
  `test-trust` through a dev-dependency, because `OpenOptions` gains fields under that feature and
  the root's code must see the same configuration the device crate is built with.
- **D4. The desktop stops being a client of `taskdeck-server` at task 1.** With the facade owning
  the board, keeping `sync.rs`'s client in `TaskApp` until task 5 would mean two board models in the
  UI for a mode the owner's migration source does not use (plan §2: one standalone desktop folder).
  A configured `server_url` is left in `userconfig.toml` and gives a startup note; the folder opens
  as its own board through the facade (as today when no server is set). The `taskdeck-server`
  binary and the phone view served by the desktop keep working until task 5.
- **D5. Fetchers.** Until `device`'s fetchers exist (plan §6.7 task 6), today's weather thread,
  calendars thread (`subscriptions::Feeds`) and background picture keep running: the UI keeps the
  fetched overlay in its mirror and writes `subscribed_cache.json` as today. The facade's own overlay
  is the one it read at `open`, which its compile step uses (`reflow` anchors): a calendar event
  fetched after the start is not an anchor until the next start (notes.md).

- **D6. B2a's commit is dropped; every workflow first reads what `day-planner` gained.** `device`
  resumed in its own session on 2026-11-28 (its status file: the owner's go-ahead, "desktop runs in
  parallel") and merged "device: operations" (TT-SAL/taskdeck#51) at 20:23 UTC with every call
  B2a then built (launched 20:51 UTC, without that check: the lead's mistake, plan §3.2 "stay
  current"). B2a's 0.29 M is booked as spent. From now on the lead fetches `day-planner` and reads
  its new commits and `device.md` "For `desktop` and `android`" before each workflow, and a call
  the facade lacks is first looked for there.
- **D7. Spec findings that only `device` can settle stay in notes.md**, for `device`'s session to
  take up, unless they block a desktop flow (then a small pull request in its paths, as the owner's
  decision 4 says).

## Needed from other stages

- **`device`, small (pull requests of this stage, in `device`'s paths):** TT-SAL/taskdeck#58, "device:
  export_legacy and `CreateFlow::import_report` (stage desktop)" (B4's part A, merged as 88b646a): `Device::export_legacy`
  (`device.md` §18.7, DEV-EXPORT-001) on the sync thread from the pending view, in local-only and
  synced mode, with `local.rs`'s writers; devicectl's `export_legacy` row; `CreateFlow::import_report`
  (the flow keeps the import's report). Noted in `device.md`, "Changes by the desktop session".
- **From `device`'s own session (running in parallel since 2026-11-28):** it merged the operations,
  the user actions, the platform events and the identity flows (TT-SAL/taskdeck#51), and `seal`'s
  genesis snapshot of an imported board with `RegisterFailed { code }` (TT-SAL/taskdeck#52, fit f1-5
  and f3-10). Still to come from it, by its status: "Create board from this folder" and
  `reset_trust` in the device crate (on #52), the platform key stores (task 5: without them a
  release build on Windows or macOS cannot create or join a board; Linux release builds have none
  by design, `device.md` §12.2), the fetchers (task 6), blobs and the shared picture (task 7), the
  recovery-key change and backups (task 11).

## Changes by the device session

`device` (its status file `docs/sync/status/device.md`) changed this stage's paths in commits of
their own, the owner's rule of 2026-11-29:

- **The "Shared picture" row of "not available yet" dropped** (85c3d56, in stage `device`'s pull
  request "device: the phone's own picture"; `src/deck_sync.rs`): the owner removed the board's
  shared picture on 2026-11-29 (plan §3.5); each desktop keeps its own background, as today.
- **The calendars and the weather from the device runtime** (9a024bf, in stage `device`'s pull
  request "device: fetchers"; `src/deck.rs`, `src/ui.rs`, `src/main.rs`, `src/subscriptions.rs`,
  `src/weather.rs`): the app reads the overlay and the weather report from `Published` through its
  mirror; today's fetch threads (`subscriptions::Feeds`, `weather::get_weather`), `src/ics.rs` and
  the root package's `reqwest` (with the 30 packages only it pulled in) are gone; a feed's own name
  is adopted by the device (DEV-ICS-008). The desktop's own background picture stays. Decision D5 is
  done. Only data sources changed in `ui.rs` (DOCUMENTATION.md §14 untouched).

## Changes by the release session

`release` (its status file `docs/sync/status/release.md`) changed this stage's paths in commits of
their own, the owner's rule of 2026-11-29 for that stage:

- **The per-user folder's name fixed at build time, and `TaskDeck --data-folder`** (b7663b7, in
  stage `release`'s pull request "release: the builds"; `src/paths.rs`, `src/main.rs`): the owner's
  rule for the rehearsal is that the new app never reads, moves or writes the legacy data folders,
  and a macOS bundle always ends at `~/Library/Application Support/TaskDeck`. `TASKDECK_USER_DIR_NAME`,
  read with `option_env!` and checked by a `const` (a bad value fails the build), names the
  per-user folder; unset, the names and the resolution order are exactly today's. The release
  workflow builds the rehearsal's desktop apps with `TaskDeck Rehearsal`. `--data-folder` prints
  the root and the data folder from `AppDirs::locate()`, creates nothing and exits 0, before any
  window. Tests: `paths::tests` (the name rule, the printed text, the configured name). Nothing in
  `ui.rs`.

## Changes by the hardening session

- **H3 (`docs/sync/status/hardening.md`, builder D, 362c820, 1b67bfc):** r-4 (an ended pairing offers a
  new one, `deck_sync::pairing_offers_new`), r-5 (the sheet's "Address" and "Code", the address never
  wrapped, an address typed as a code named), r-6 (`src/resume_watch.rs`: `notify_resume` on a network
  change and on waking, debounced; on focus when not live), r-7 (the "auto" frame cap, twice the
  display, `frame_cap_mode`), r-8 (the short block's rename field).
- **H5 (builder B2, b4bedb3):** the Backups rows of Settings → SYNC (`device.md` §15, §17.11), with the
  headless test `backups_from_the_sync_section`.
- **H6 (builder B3, 8866685):** the recovery-key row: Change the recovery key behind device
  authentication (`device.md` §18.5).
- **H7 (builder O, the lead):** d19218b (the Local board row names the set-aside folder until Got
  it), 5867c24 (an edit refused with `device/create_in_progress` says why), 379b9aa (The old relay is
  gone, on a move waiting in stage 2); the lead: the joining note says only "Joined." now.
- **s2-1 (builder X2):** `src/secret_field.rs`: one field for every SYNC secret (no undo copies, no
  clipboard; paste only for the create secret), with its two lib tests.
- **H9 (the lead):** b2a-2 written into `device.md` §17.8.
- **H10 (builder R):** the headless create flow checks the sheet's release key.

## Token ledger

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W1 (wf_8a89f9a6-845): B1 alone (no continuation needed) | 1 | 0.32 M | 1.01 M (cache writes 0.94 M) | 1.01 M | 1.01 M |
| W2a (wf_4c7c4770-934): B2a, the facade's operations in `device`'s paths; **discarded** (decision D6) | 1 | 0.24 M | 0.29 M | 0.29 M | 1.30 M |
| W2 (wf_a82b096d-583): B2 alone (no continuation needed) | 1 | 0.29 M | 0.66 M (cache writes 0.57 M) | 0.66 M | 1.96 M |
| W3 (wf_33753397-64d): B3 alone (no continuation needed) | 1 | 0.24 M | 0.52 M (cache writes 0.46 M) | 0.52 M | 2.48 M |
| W4 (wf_3923aff2-846): B4 alone, in a worktree beside M3's CI (no continuation needed) | 1 | 0.28 M | 0.86 M (cache writes 0.79 M) | 0.86 M | 3.34 M |
| W5 (wf_3a0fda7a-306): B5 alone, `sonnet` at `high`, in a worktree beside M4's pull requests | 1 | 0.21 M | 0.25 M (cache writes 0.21 M) | 0.25 M | **3.59 M** |

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_3a0fda7a-306 | W5: B5 (`sonnet`, `high`), brief `m5-remove-old-code.md`, in a worktree | done (18 min, 76 tool uses) | 871653c: `src/phone.rs`, `src/phone.html`, `src/phone_sw.js` (the phone view, its server, the feed, the token, the QR code) and their settings rows, fields and calls; `src/sync.rs` and the server settings; `src/server_main.rs`, its `[[bin]]`, CI's server build step and `deploy/`; `tiny_http`, `qrcode`, `flate2` from the root (`Cargo.lock` lost `ascii`, `chunked_transfer`, `httpdate`, `qrcode`, `taskdeck-fixtures`, `tiny_http`, nothing added); `fixtures/generator/` and `scripts/regen-fixtures.sh` (the committed fixtures stay; `scripts/check-fixtures.sh` now checks them against `MANIFEST.sha256`, and the foundation gate's row says so; `changes.sh` drops the generator's rules and `root` no longer marks `foundation`). Kept, by the owner's decision 3: the weather and calendars threads (their `Wake` is now `deck_sync::Wake`). The lead dropped the foundation gate's `server-build` row, which built the removed binary. `bash scripts/gate-lib.sh removed-modules` passes |
| wf_3923aff2-846 | W4: B4, brief `m4-import.md`, in a worktree | done (38 min, 125 tool uses; B4b not needed) | Part A, dea64c1 (16f0651 after `device`'s #56): `Device::export_legacy` (§18.7: an absolute, new or empty target outside the data folder, `device/export_target`; the four plain files by `local.rs`'s writers, `colorschemes.json` with the board palette under "200000", `userconfig.toml`; the replace procedure), devicectl's row, `CreateFlow::import_report`, and the crate test of DEV-EXPORT-001. Part B, 1220146: `TaskDeck --import-check <folder>` (`src/import_check.rs`: counts, kinds, ids and the genesis SHA-256; exit 0, 1 with the failure, 2 without a folder); "Create board from this folder" as Create's default when the folder holds a board, the import's counts above the sheet, the `pre-sync-*` folder named after it, the phone token deleted (SYNC.md §9 step 6); "Export legacy" in the SYNC section on a worker thread. Tests: `the_import_check_on_every_legacy_fixture` (`tests/desktop/import_check.rs`, every fixture of `boards/`, `legacy-main/`, `legacy-other/`: the import's verdict, the SHA-256 repeated, no board text in the output), `create_from_this_folder`, `export_legacy_from_a_synced_board`. Findings b4-1 to b4-6 |
| wf_33753397-64d | W3: B3, brief `m3-sync-part-two.md` | done (20 min, 78 tool uses; B3b not needed) | 712041a: release builds hand the facade `platform_key_store()` (DPAPI, the login Keychain; `NoKeyStore` only on Linux) and offer Create and Join there (b3-1); `SyncFlows` gains adopt, skip, `use_this_copy`, `restore_to`, purge, `move_board`, `follow_address` and `reset_trust` (each "auth" call authenticated first, each operation waited off the UI thread, `Done::OpEnded`), with `dismiss_alarm`, the three warning acknowledgements and `enter_move_code` as plain calls; the halted view with Skip and Use this copy, the alarms with their evidence and Adopt (the fingerprint typed), the warnings, the move code, restore to a point, purge history with the retention wording of SYNC.md §4.7 (also in the archive's Forget dialog), move, follow a move, reset trust, and "not available yet" rows for the recovery-key change, backups and the shared picture; the recovery sheet printed from memory through the system's dialog (`src/sheet_print.rs`: `PrintDlgW` and GDI on Windows, `NSPrintOperation` on macOS, none on Linux), its seed no longer selectable. Tests: `restore_to_a_point_on_two_desktops`, the key store's unit test, the printed sheet's lines. Purge, move, follow and reset trust are wired without a headless test (`device`'s W5 runs them end to end). Findings b3-1 to b3-5 |
| wf_a82b096d-583 | W2: B2, brief `m2-sync-settings.md` | done (25 min, 100 tool uses; B2b not needed) | 016cc53: `src/deck_sync.rs` (`SyncFlows`: the long and "auth" calls on worker threads that wake the event loop: `begin_create` with the empty board, `finish`, `pair_start`, `revoke` and replace to the end of `wait_op`, `forget_identity`; a `Verifier` first: Windows Hello, Touch ID, `Approve` for tests and Linux test builds, `NoVerifier` for Linux release builds; `join`, `join_sas`, `pair_confirm`, `pair_cancel`, `re_pair`, `confirm_sheet`, `ack_banner`, `dismiss_notice`, `confirm_clock`, `confirm_rejoin` as plain calls; the A-04 notice lines with "This device's" (DEV-FACADE-010), the banner lines (SYNC.md §5.3 step 6 for a device added), the sync line, last seen, the clock line, the Rejoin line, the rules blockers); `Deck::take_changes` also follows status, pairing, notices, banners, operations and the mode; the notes merge; the SYNC section of Settings in `ui.rs` (local-only: Create, Join; synced: status, fingerprint, clock, Rejoin, rules blockers, banners, notices, the notes merge, devices with Revoke and Replace, Pair a device; key lost or stopped: pair again, forget) in place of the server rows, the sheets full screen; capture exclusion and authentication in `src/platform_auth.rs` (applied once a frame before the frame is presented); the panic hook spares the `taskdeck-sync` thread. Tests: `create_a_board_on_the_standby`, `pair_a_second_desktop`, `edit_on_two_synced_desktops`, `revoke_the_second_desktop` (against `relay/standby.js`, a manual test clock per device), two unit tests, the panic hook's child run. CI: the synced flows run on Linux only; Windows and macOS run the local-only flow. Findings b2-1 to b2-6. The lead put `src/initialization.rs` and `src/lib.rs` back in CRLF (B2's edit had rewritten both whole) |
| wf_4c7c4770-934 | W2a: B2a, brief `m2a-device-calls.md`, in a worktree | done (12 min, 75 tool uses), **not used** | 6207dbf on the worktree branch: `revoke`, `wait_op`, `ops` and the user actions of §17.7 with devicectl rows and an e2e revoke test, green. `device`'s own W3 (TT-SAL/taskdeck#51, merged 20:23 UTC, before this workflow started) had built the same calls and more, so the commit conflicts with it and is dropped (D6). Its findings that still hold went to notes.md (b2a-1 to b2a-3) |
| wf_8a89f9a6-845 | W1: B1, brief `m1-app-on-facade.md` | done (39 min, 112 tool uses; B1b not needed) | f67038e: `src/deck.rs` (the device opened with the platform's key store, `NoKeyStore` on Linux release builds, a `FileKeyStore` beside the data folder under `test-trust`; the display mirror, rebuilt when the view's version moves, the archive only when its fingerprint moves; `Command` to `Intent` with session index to sid; `Reply` and `DeviceError` back; the notes draft; `select_palette`, `set_home`; the overlay adopted and `subscribed_cache.json` written as today; the phone's queries from the mirror; `shutdown`); `TaskApp` on it (`apply`, `apply_named` with `release_hold` for the planner's creates, `after_board_change`, `follow_device` on the facade's waker; the notepad on the draft, flushed at focus loss; the palette and the forecast's place from the board; `Device::shutdown` on every exit path; no `claim_data_dir`; a failed open leaves an empty board refusing edits; `server_url` gives a note and no client); events ordered by (deadline, id, first session) on the mirror (CORE-READ-006). Tests: the headless `edit_in_local_only_mode` (fixture `small` copied, a dozen edits through `Deck`, shut down, today's `Board::open` reads them back, a reopen gives the same mirror) and four unit tests of the mappings. CI: `device` marks `root`, `tests/desktop/**` marks `root`, `root` then marks `foundation`; the desktop job runs the headless flows on the three systems; the gate row takes `--features test-trust`. Findings b1-1 to b1-5 |

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|
| TT-SAL/taskdeck#60 | M5: the old code removed (task 5); CI green on the pull-request run (`gate`); the push run's relay job met the timing case of notes.md lead-2 once | 1aee349 |
| TT-SAL/taskdeck#59 | M4: the import (task 4): `--import-check` with its test over every legacy fixture, "Create board from this folder", "Export legacy"; CI green | babdd84 |
| TT-SAL/taskdeck#58 | `device`'s paths: `export_legacy` and `CreateFlow::import_report` (B4's part A), noted in `device.md`; CI green (the `device`, desktop and foundation jobs; core, seal, engine, relay and supply skipped as the rules say) | 88b646a |
| TT-SAL/taskdeck#55 | M3: Settings → SYNC, part two (task 3), with the platform key stores in release builds; CI green on all 29 jobs (the print code's first compile on Windows and macOS) | 5a7607d |
| TT-SAL/taskdeck#54 | M2: Settings → SYNC, part one (task 2), with `day-planner` (#53) merged in; CI green on all 29 jobs (the synced flows on Linux, the local-only flow on Windows and macOS; `src/platform_auth.rs` compiled on both) | ab1f373 |
| TT-SAL/taskdeck#50 | M1: the app on the facade (task 1), with its CI rules (`device` marks `root`, `tests/desktop/**` marks `root`, the desktop job runs the headless flows); CI green on all 29 jobs, the headless flow on the three systems | 2ae6f22 |

## Trying the app (plan §6.9 item 6)

The lead ran the M4 build of `TaskDeck` under Xvfb in the container (2026-11-28, 23:35 UTC), on a
copy of the made-up board `fixtures/boards/small` (`TASKDECK_HOME` pointing at a scratch folder;
`libxkbcommon-x11-0` and Mesa's software Vulkan driver installed for it). It started on the facade
in local-only mode and drew the board's tasks, calendar and notes as today; the weather service was
refused by the forecast host (429, shared address) and said so. Settings → SYNC showed "The board is
on this computer only" and, on this Linux build without `test-trust`, "This build cannot keep keys
on this system, so it cannot create or join a board", with "Export legacy" below. Screenshots:
`docs/sync/status/desktop/screens/` (`wall-local-only.png`, `settings-sync-local-only.png`). Not a
gate (plan §6.9 item 6); no flow was driven through the window.

## Gate

`scripts/gates/desktop.gate`. What the lead runs for each pull request: the CI jobs it triggers,
read by the lead; `cargo test --locked --lib` and `cargo clippy --locked --lib --all-targets` of the
root package; the headless flows (`cargo test --locked -p task_deck --features test-trust --test
headless_flows`); and `scripts/ci/stage.sh device` when `device`'s paths change.

## What is left (for the owner, and for the hardening stage)

- **Not built, because the facade does not offer it yet:** the recovery-key change (`device`'s task
  11, after `recovery`), backup destinations and status (task 11). Their rows say "not available
  yet". The board's shared picture was removed by the owner on 2026-11-29 (each desktop keeps its own
  background, as today); its row is gone (below, "Changes by the device session").
- **Done by `device` (9a024bf, 2026-11-29):** today's weather and calendars threads are gone; the
  desktop reads the overlay and the report from the device runtime (decision D5's end; notes.md
  lead-1, b1-3).
- **Never run outside tests and CI:** the SYNC screens were never driven by hand; Windows Hello,
  Touch ID, capture exclusion, printing and the DPAPI and Keychain stores have only been compiled
  and unit-tested by CI. The rehearsal (plan §1.4) is their first real run.
- **Limits recorded in notes.md:** Linux release builds keep no keys, so they cannot create or join
  (b1-1, b2-1, by design in `device.md` §12.2); Linux has no capture exclusion or print dialog (b2-4,
  b3-2); the systems' print dialogs offer print-to-PDF (b3-3); egui keeps non-zeroized undo copies of
  secret fields (b2-5); the facade has no call for "the old relay is gone" during a move (b3-4), no
  name for a join's or a create's set-aside folder (b2-3, b4-3); the copy of `userconfig.toml` in
  `pre-sync-*` keeps the old phone token (b4-4).
- **The gate** (`scripts/gates/desktop.gate`): its rows pass except `spec-coverage` (not chased, the
  owner's decision 2) and the `recover` flow of `headless-flows` (the recovery tool is `recovery`'s
  and `device`'s task 11).

## Open questions for the owner

None. The owner was told at 3 million (2026-11-28, after M4) where the stage was.

## Commands

- The app's library tests: `cargo test --locked --lib` (with the window) and `cargo test --locked
  --no-default-features --lib`
- The headless flows: `cargo test --locked -p task_deck --features test-trust --test headless_flows`
  (needs Node 22 for the standby relay)
- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a finished workflow: `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`

- **H17 (builder E2, 2026-11-30), change from the second outsider review in this stage's paths:** `deck::default_device_name()` is `Desktop`, not the computer's name (L9: slot B shows the joining device's name to the relay). Test: `deck::tests::the_default_device_name_is_not_the_computers`. Details: `hardening.md`, H17-E, builder E2.

- **H21-B (builder, 2026-12-01), `src/deck_sync.rs`, `src/ui.rs`, `src/deck.rs`, `tests/desktop/`:** a create whose `create` failed after its sheet was printed (in this run or an earlier one, `deck_sync::create_pending`) gets an **Unfinished board** row in Settings, SYNC, in place of Create and Join: **Finish creating** (the create secret typed again, device authentication, `resume_create`) and **Abandon** (the section's question or system prompt, `abandon_create`), with what each does; a Create met by `device/create_pending` says to use them, and the open warning and the `device/create_in_progress` line name them. The test relay can stop and start again on its address (`standby.rs`). Tests: `a_create_that_failed_halfway_then_finish_creating`, `..._then_abandon`, `..._then_a_restart_then_finish_creating` (`headless_flows.rs`). Details: `hardening.md`, H21-B.

- **H21-B review round (builder, 2026-12-01), `tests/desktop/headless_flows.rs`, `src/ui.rs`:** `a_create_that_failed_halfway_then_abandon` now makes its new create in the same run after **Abandon** (the runbook's way, through `create_on`), then restarts and opens synced with the same 19 items; the comment on a failed **Finish creating** says the secret field is empty afterwards (it is taken by the try). No behaviour change. Details: `hardening.md`, H21-B.

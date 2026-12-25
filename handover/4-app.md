# Building it into the app

What the app has today, where each part of the new screen goes, and what will bite. Read from the code of [TT-SAL/taskdeck](https://github.com/TT-SAL/taskdeck) at commit `5585261` (17 December 2026, branch `claude/sweet-cori-j1pgz8`, [pull request 104](https://github.com/TT-SAL/taskdeck/pull/104)). Nothing was built or run there. Line numbers are from that commit. Checked again on 25 December against `day-planner` at `71d4de8` (version 2.0.2): the files under `src/` compared here are unchanged, so the numbers hold; in `core/ics.rs` and `core/overlay.rs` go by the function names.

`core/` stands for `crates/taskdeck-core/src/`, `device/` for `crates/taskdeck-device/src/`, `DOC` for `DOCUMENTATION.md`.

## 1. Before the first line

- **Base.** `day-planner`. The skin system this builds on is merged there. Fetch first: a local clone may be far behind.
- **Read `docs/design/main-screen.md` in the repository too.** It was written for this session by the one that built the skins, and is the best source on `src/ui.rs`, fonts, egui's surprises, taking pictures without a screen, and CI. Two things in it are superseded by this package: **the design is chosen**, so its "Waiting for their pick" and the designs in `docs/design/sources/` are history; and a picture named `tile_…` does **not** repeat on screen, because egui's shader clamps it (see [3-look.md](3-look.md#drawing-it-with-egui)).
- **`src/initialization.rs` has CRLF line ends.** Keep them, or the diff is the whole file.
- **The repository's rules**: `CLAUDE.md` (merging; anything in `.github/CODEOWNERS` needs the owner's word), `SYNC_PLAN.md` §3.2 to §3.5, and DOC §14, which protects decisions the owner made. Do not run `cargo fmt`; there is no format check and a pinned test hashes some code.
- **The repository is public**, and so are the texts and screenshots of its pull requests. This package holds nothing private. Keep it so: never commit or show the owner's picture, anything from a real board, or their week. Office days and hours are settings on their computer, and the code's own default is no job on any day. For screenshots use the demo board and the placeholder picture.
- **The old screen stays**, untouched, until the owner says it can go.
- **No new crate is needed** for anything here.

### Written decisions this design overrules

The owner chose these in the design, listed in [decisions.md](decisions.md). DOC §14 may only change on the owner's word, so show them this table before the first pull request that touches it, then update the document in the same pull request.

| Document says | Now |
|---|---|
| §14.5, §16.4: plans stay out of the calendar grid | planning happens on the main screen; days are rows with an hour scale |
| §16.4: a session has no completion state | a past block is confirmed, shortened or removed |
| §20.4: do not schedule the whole day, do not fill a day up | `f` and `g` do, as previews, and only on a key press |
| §18.4: routines have no business on the calendar | they are quiet zones on it, and leave the planner free time |
| §23.1: nothing fetched becomes an item | a deadline from a calendar can become a task, when the owner says so |

What still stands: the uncapped render loop (§14.1), one fixed design size with scaling (§14.6), the pinned card animation of the old screen (§14.3), the daily shuffle of near-ties in the task list (§14.4), and a task that is planned over several evenings is still one task with one ✓.

## 2. The new screen beside the old one

**Make it a skin** (`F4`). Loading and freeing pictures, fonts, the saved choice and the list in Settings then come for free. LEADLIGHT is the precedent for a skin with its own board (`src/ui.rs:9562`).

| Place | Change |
|---|---|
| `src/initialization.rs:504-556` | a `TrialSkin` variant, its label and file name |
| `src/skin.rs:34`, `:42-78`, `:587-594`, `:1200-1203` | the module, its description, and one new field: this skin has its own main screen |
| new `src/skin/<name>.rs` | pictures (`include_bytes!`, plain literals) and painters |
| new `src/ui/<name>.rs` | the screen, as `src/ui/trial.rs` does it; `ui.rs` itself is not to be split |
| `src/ui.rs:9351-9599` | the branch: the new screen, or everything that is there now. Lines 9330–9349 run for both |
| `src/ui.rs:10499` | its own key handler with the same two guards |
| `src/ui.rs:7770-7783` | every window it opens itself, or keys leak under it |
| `src/ui.rs:10602-10771` | the five fonts, each with DejaVu behind it, always registered |
| `src/ui.rs:10900-10970` | the graded copies of the picture |
| `src/ui.rs:11547-11555` | the new files, in the glyph test's list |

The new screen has to do itself what the old one did: quit, the sync mark, the frozen-board line, "not saved" on the notes, and `notes_focused` / `flush_notes` for its notes field, or a sync overwrites what is being typed.

**Scaling.** The app fits its width only (`apply_ui_scale`, `src/ui.rs:8087`). This screen also needs 1080 points of height. In a window with a title bar the bottom would be cut off. For this skin set the zoom to the smaller of width / 1920 and height / 1080 as it is, without the quarter steps and the limit of 100 % in `fitted_ui_scale` (`src/ui.rs:831`).

**Keys and the mouse.** Follow what is there:

- Ask what was open at the *start* of the frame (`modal_owned_frame`, `src/ui.rs:9266`); a window that closes on a key would otherwise leave that key to the board.
- Stand down while a field has the focus (`egui_wants_keyboard_input`). Ask for the focus in one frame only, or `Enter` can never end the edit.
- `F4` to `F12` are all taken. The new board needs none of them.
- The planner's drag code is a good pattern (one state, the same pure function for preview and drop), but it is vertical and writes to `self.planner_day`. Here every command carries its own day.
- The new board has its own `Esc` during a drag: cancel the drag, nothing else.

**A clock to test with.** There is none. Every picture here was taken at a fixed moment, so add one first: an environment variable read where `self.date` is set (`src/ui.rs:9341`) and in the other direct reads (`ui.rs:2305, 3949, 3993, 4002, 6738, 7803, 7804`, `trial.rs:944`, `initialization.rs:1549`). `TASKDECK_HOME=<empty folder>` already gives a separate data folder. [demo-board.json](reference/demo-board.json) holds the data on the pictures as plain lists. Feed it to the layout functions in tests; it is not a board file, and some of it (stars, backdrops, switched days, an all-day event of five days) has no place in one yet.

## 3. What each part can use

| On the board | In the app today | To do |
|---|---|---|
| Items of a day | `planner::placements_for`, `Overlay::events_on`; `daydock::build` shows how they are combined | take the sources, not `daydock`'s rows: those have no block identity, no severity, and all-day events only as a name. Leave hidden calendar events out here *and* in free time. Group once per board change, not per frame |
| Lanes | `planner::lay_out` packs by time | new: lanes here pack by the width of names |
| Free stretches, capacity, load | nothing | new, pure; build busy time from the same sources as the items: `placements_for`, and the events of `Overlay::events_on` that are busy and not hidden. `reflow_inputs` (`core/read.rs:76`) shows the rule, but returns bare times, so hidden events cannot be taken out of its result |
| Task order | `Active::importance_score`, `Board::ranked_ids` | use as it is |
| Groups Overdue, To plan, Planned | `wants_planning`, `remaining_minutes` | small |
| Due colours | – | new |
| Past days | `read::archive_by_day` (no events), past blocks of open tasks, own events from `placements_for`, `Overlay::events_on` (60 days back) | combine all four |
| Notes, weather, archive data | all there; the weather report has every hour of 7 days | new drawing. Use the date in each weather hour: a report kept over midnight otherwise shows yesterday |
| Typed line | nothing but a task name | port [parse.js](prototype/src/parse.js) with [typed-lines.json](planner/typed-lines.json) |
| Find | in the archive only | new |
| Undo | nothing, only Restore | see 5 |
| Reflow | the command moves blocks that are not behind, pushes job blocks out of job hours, and slides confirmed ones | own rules ([2-planner.md](2-planner.md#10-r-when-the-day-runs-late)) over the pure `planner::reflow` or instead of it |
| Messages | errors open a window | the line under the typed line |
| Right-click menus | none | new, small |

## 4. Where new data lives

The board's format is frozen and refuses unknown fields. Anything new that should sync needs a new rules version, which every device, the phone included, must support first; the owner decides on that (`docs/sync/spec/README.md` 8.1). So take it in two steps.

**First: this desktop only.** Enough for slices 1 to 5.

| What | Where |
|---|---|
| Day window, daily limit, breathing room, quiet evening, night hours, usual day type per weekday, office and remote hours | `userconfig.toml`: `Config`, `config_from`, `write_normalized_config` in `src/initialization.rs`, then `src/main.rs:55` |
| Switched dates, a day's job changed by hand, planner marks with reason and reset, confirmed blocks, job tasks, stars, prep links, the last three replaced plans, calendar roles, letters and decisions, hidden events and backdrops (by calendar, title, day and start), rolled-up windows, the moment the new screen was first used | one JSON file beside `feed-filters.json`, read and written the same way |

**Later: one format upgrade with everything that should sync**, not field by field: planner mark, reason and reset id on a block; confirmed; job tag; star; prep link; day types; all-day and several-day events of your own; estimates over 24 hours; and one command that applies a whole plan. Until then the phone does not know these things.

**Identity.** A screen command names a block by its position in the task, in order of creation, which shifts when one is removed. The stable id (`sid`) is renumbered at every start when sync is off. So key marks in the file by item id and start time, keep start and length with the mark, and drop the mark when they no longer match: then someone moved the block, here or on the phone, and it is the owner's.

## 5. Commands and limits

- **Change data only through `TaskApp::apply` or `Deck::apply`** (`src/deck.rs:428`). `Board::apply` is the old path; its tests do not describe today's rules. Those are in `core/compile.rs`.
- **Quarters.** Starts and lengths are rounded to 15 minutes, at least 15. The planner already works in quarters. "Partly done" and a push round to the nearest quarter.
- **An estimate** is 15 minutes to 24 hours and cannot be cleared once set. Say so under the typed line until the upgrade.
- **Severity** is stored as 0–4 or not at all. The app shows words; the new board shows the stored number plus one. **Horizons** are the same four, in the order `[2, 1, 0, 3]`.
- **A routine** ends by midnight and cannot skip a date. `off 22-7 daily` becomes two routines. Do not build the job's hours as routines: they need switched days, and the app's reflow would push job tasks out of them.
- **All-day and several-day events of your own do not exist.** Until the upgrade the typed line says so, and a trip is a run of off days.
- **Nothing checks for overlaps or for the past.** The screen has to.
- **No batch.** Each command is its own durable write and log entry.
  - Applying a plan: compare old and new first, keep blocks that are the same, move where a task only shifts, then remove and add. On the demo board that left 32 to 57 of about 60 blocks alone.
  - Loop on `Deck` and call `after_board_change` once at the end, not once per block.
  - The stored format already has `MoveBlocks` and `RemoveBlocks` for many blocks at once. Two new intents would reach them without a format change.
- **Undo, one step.** Keep the inverse of the last change: add ↔ remove a block, move back, `Complete` or `Delete` ↔ `Restore`. A replaced plan is restored from the saved copy. A first estimate, severity or horizon cannot be unset today; say so instead of pretending.
- **The board can change under the screen** at any time through sync. An open preview has to survive that or be put away with a message.

## 6. The planner

Put it in its own file without a window, like `src/daydock.rs` (say `src/plan.rs`). Give it plain data: the board, calendar spans, settings, now, time zone. Then it can move into the core later, if the phone should plan too.

The table test: copy `boards.json` and `typed-lines.json` beside it and read them with `include_str!`. `serde_json` is there already. It runs with `cargo test --locked --lib`. Do not put them in `/fixtures`; a check refuses files it does not know.

Busy time must include calendar events the owner attends, and leave out backdrops and skipped ones. The app's command `Reflow` cannot know about those decisions.

## 7. Calendars

- **Use the app's own feed reader**, not the prototype's: it handles recurrence, exceptions and time zones, which the prototype does not. Take from the prototype what happens after reading.
- **Background** starts at 12 hours in the app (the prototype says 8). Keep the app's number; it was measured on real feeds.
- **To notice that an event moved**, the event's UID has to be carried from `core/ics.rs` through `core/overlay.rs` to the screen. Today it is read and dropped.
- **Deadlines in feeds** arrive as 15-minute busy blocks. Entries without a length ("is due", "closes", also in Finnish and Swedish: [ics.js](prototype/src/ics.js) line 10) are deadlines and belong in the inbox.
- The same event from two calendars is drawn twice today; merge by day, start, length and course.
- A calendar's address is a secret. Never log or show it.

## 8. The sleeping screen

The app stops drawing 10 seconds after it loses focus and pointer, then draws once a minute (`src/initialization.rs:1676-1689`, `next_change` in `src/ui/trial.rs:943`). The board usually stands alone, so this is its normal state.

- The clock, the now line and Next up are fine with one frame a minute.
- **Cues must return their moments from `next_change`**: five minutes before a start, the start, five minutes before a block ends, its end, night, and falling asleep. While something breathes or fades, ask for frames; that holds off the sleep.

## 9. Tests and checks

- The window is never built in a test. Write painters and layout as functions that take data and return shapes or positions, and test those: row heights, lanes, lines around words, no two names overlapping, on the demo board and on 5 and 100 tasks.
- Before a pull request, on Linux or with a newer bash than macOS has:

```sh
cargo test --locked --no-default-features --lib
cargo test --locked --lib
cargo build --locked --bin TaskDeck
bash scripts/ci/reads.sh
bash scripts/gate.sh desktop
```

- A new section in `DOCUMENTATION.md` (the next is §14.19), font credits in `README.md` and licence texts in `fonts/LICENSES/`.

## 10. A good order

Each step is one or two pull requests, keeps the app working, and ends with something to look at.

1. The test clock, the fonts, the skin entry with an empty board.
2. Slice 1: the board, read only, on flat panels.
3. The plates, the light and the picture. From here on the owner can leave it on the wall.
4. `plan.rs` with both JSON files as tests. No screen work.
5. Slice 2: planning by hand. The planner window is no longer needed.
6. Slice 3: the typed line.
7. Slices 4 and 5: day types, load, `f`, `g`.
8. Slices 7 and 8: cues, night, settings.
9. Slice 6: calendars.
10. The format upgrade, if the owner wants the marks on every device.

After each step, show the owner the running app at full size beside the reference picture.

## Noticed on the way

Not checked on a screen, and not part of this work:

- Because textures cannot repeat, LEADLIGHT's glass tiles and PASSE-PARTOUT's mat may smear beyond their first tile (`src/skin/images.rs:55`, `src/ui.rs:9551`).
- A feed entry with no length at 23:59 seems to be drawn on the next day too (`core/ics.rs:1898-1932`).
- `DOCUMENTATION.md` chapters 21 and 22 describe a phone server that no longer exists.

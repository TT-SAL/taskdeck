# For the session that builds the new main screen

Written 2026-12-23, at the end of the v2.0.1 round. It holds only what `DOCUMENTATION.md` does not say.
Read there first: §14.3 (the pinned animation), §14.7 (the layouts), §14.8 (the faces), §14.16 to
§14.18 (the skins). All 43 designs, with what became of each, are in `designbook.pdf` beside this file.

## What the owner has said that a new screen must respect

- Talk to them before a major visual change. Mockups first, then the build they pick.
- The picture behind stays completely or mostly visible: no large opaque surfaces. Theirs is
  character art, not the landscape in the screenshots.
- Not too dark (PHOSPHOR), not too bright (RISO). Over the test photograph the glass measures about
  43 mean luma (of 255), BEVEL DELUXE and LEADLIGHT about 56.
- A top bar of real buttons, a big clock and date at the top right, each weather slot one centred
  column. The phone's metro timeline is "absolutely golden".
- The display is a fixed 1920 by 1080 side monitor at 100 %, looked at all day.
- BEVEL DELUXE is the favourite; its calendar cards are the part that "need more work". PLATFORM is
  liked for its layout only. The carrier console must not look "cartoony".

**The design is chosen**: the console of the branch `design/next-screen`, being built as
the skin CONSOLE (DOCUMENTATION.md §14.19). What follows on picks is history.

**Was waiting for their pick:** Kai's three calendars for BEVEL DELUXE (WINDOWS, KEYS, DIALOG) and Ines's
three consoles on PLATFORM's layout (BOARD, SCOPE, GLASS). PLATFORM's layout is not in the app.

## The skin system in practice

- **To add a skin:** a `TrialSkin` variant with its name in `ALL`, the label and the file value
  (`src/initialization.rs`), a `static Skin` in `src/skin/<name>.rs`, and an arm in `skin::of`. The
  compiler then lists every match that needs an answer; there are about 25, in `skin.rs`, `ui.rs`
  and `ui/trial.rs`. Leave no `_ =>` in them: those lists are the whole safety net.
- **Two ways exist to draw a board.** Glass, PASSE-PARTOUT and BEVEL DELUXE go through the shared flow
  in `TaskApp::ui` (tasks, calendar, right column in one `horizontal_top`). LEADLIGHT returns early
  into `show_leaded`, which places every region by its rectangle (`leadlight::Regions`). A screen with
  a layout of its own should follow LEADLIGHT. F8 does nothing there.
- **A skin can draw a whole day** (`leadlight::paint_day`): the hook is in the calendar's cell, after
  the pinned block, and returns before the card widgets. So a new card design does not have to touch
  `calendarwidgets.rs`.
- **What spans several days is drawn after all of them.** LEADLIGHT collects each day's rectangle
  (`leaded_panes`) and paints lines, today's box and the hover box at the end. Drawn day by day, the
  next day paints over them.
- **Pictures** go under `images/skins/<name>/` with the designer's `manifest.json`, and a test holds
  the code to it. CI's path rules know `images/`; `scripts/ci/reads.sh` checks tracked files only, so
  `git add` before running it. A picture whose name starts with `tile_` was
  meant to repeat, but does not: egui's shader clamps it (`predictable_texture_filtering`).
- **Process-wide state:** the skin, its pictures and the glow are globals, because the pinned code
  cannot pass anything down. Tests that set them can disturb each other.

## src/ui.rs

- It is about 12,000 lines now, not the eight thousand §14.2 says, and `ui/trial.rs` (layouts, task
  rows, "Next up", the popup) is a submodule of it. Navigate by name:
  `ui` (the frame), `show_calendar` (the pinned animation), `show_calendar_in_skin`, `show_leaded`,
  `show_notepad`, `show_weather_forecast`, `paint_clock_plate`, `font_definitions`, `top_key`.
- **`src/initialization.rs` has CRLF line ends.** An editor that writes LF makes a diff of 2,500 lines.
- **Changing the pinned block** needs the owner's word, then `CARD_ANIMATION_NUMBERS` and
  `CARD_ANIMATION_CODE_FNV`. The failing test prints the code, not the new hash: compute it as
  `card_animation_code` and `fnv1a` in the tests do.

Things that cost time, and are not visible in the code:

- **egui, `scope_builder` moves the parent's cursor** to the end of the child. In the calendar the
  child is the day's inner rectangle, 12 points in, so a day advances by its width plus the gap minus 4.
- **To paint under something laid out later,** keep a place first: `painter.add(Shape::Noop)`, then
  `painter.set`. Every window and pane does this.
- **The photograph is dark because it is laid at `background_image_tint_percent` over the central
  panel's dark fill.** Without that fill it washes out. It is normally painted below the top bar only;
  LEADLIGHT keeps a place at the start of the frame to have it under everything.
- **`held_day` must run after the calendar.** The calendar sets `hovered_day` during the frame; asked
  earlier, the popup never opens.
- **See-through panels cannot be stacked.** The popup replaces what is under it, which is laid out with
  `set_invisible` so that nothing moves.
- **`override_text_color` does not reach `.strong()` text;** that takes `widgets.active.fg_stroke`.
- **egui mitres sharp corners** of closed outlines into long spikes. Draw such icons as open strokes.
- **`Margin` is `i8`:** more than 127 points of margin needs `add_space`.
- The planner, the archive, Settings and all dialogs are egui windows over the board. No skin styles
  them yet, nor the ✓ and ✕ on a hovered task.

## Fonts

- Some family names are historical: `bungee` is Faculty Glyphic, `spaceb` is Lexend Giga, and egui's
  `Monospace` is Fixedsys, which the notes use in every skin.
- `reading` and `cards` change with F9 or the skin, and may be scaled. A skin's own lettering should
  name families that are always registered at their true size, as `della`, `news` and `newsb` are.
- **egui panics on a family that is not registered,** so register it in `font_definitions` whatever the
  skin, with `dejavu` as the fallback.
- `every_ui_glyph_is_in_the_fonts` reads every literal in the desktop's sources. A new symbol in the UI
  must be in some family's fallback.
- Each embedded file is in the program: the fonts are 8 MB of it. When the owner has chosen, most of
  the 38 can go, with their licences and README lines.
- For exact positions, place text by its baseline (`leadlight::put`): designers' specs give baselines,
  and egui places boxes.

## Seeing the app without a screen

Nothing for this is in the repository. What worked, on Linux:

1. `apt-get install xvfb faketime xdotool imagemagick mesa-vulkan-drivers`.
2. A folder with `images/` and a copy of `fixtures/boards/small` as `taskdeck_data`, its dates moved to
   the week you want; `userconfig.toml` in it chooses `trial_skin`, `trial_layout` and the rest.
   Since CONSOLE, `TASKDECK_NOW=2026-12-16T20:15` starts the clock at a moment without `faketime` (it
   runs on from there; `faketime` is still the way to freeze it for comparing pixels).
3. `Xvfb :99 -screen 0 1920x1080x24`, then with `DISPLAY=:99 TZ=UTC TASKDECK_HOME=<folder>` and
   `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`:
   `faketime -m --exclude-monotonic '2026-12-16 20:15:00' target/release/TaskDeck`.
4. Wait about five seconds, move the pointer with `xdotool mousemove`, and take it with
   `import -window root shot.png`.

The board has no forecast without a relay. For screenshots, return invented slots from
`Deck::weather_grid` behind an environment variable in the working copy only, and never commit that.

With a frozen clock two runs of one build are identical, so comparing pictures before and after shows
whether the other skins moved. Do it for every change to shared code. A release build takes about three minutes here, a picture ten seconds.

## Tests and CI

- Desktop: `cargo test --release --lib` (308 tests), and
  `cargo test --release --features test-trust --test headless_flows` (27 flows, 70 seconds, no window).
- Since v2.0.1 a pull request runs Linux only, unless it changes a build or release path. Put
  `[ci full]` in its title for every system. A path no rule knows, such as `docs/design/`, runs every
  area.
- The dependency check also fails on days when nothing changed here, when a new advisory appears.
  A pull request is judged by the rules on `day-planner` too, so a change to the rules goes first, alone.

**Failures seen that were not the change's fault.** Read the log before running it again:

| Where | What it says | What it is |
|---|---|---|
| Android jobs | HTTP 429 | Maven Central refusing Gradle; run again |
| Android emulator | "Premature EOF" | a broken download of the system image; run again |
| macOS jobs | cancelled, never started | no runner was free; run again |
| Supply chain | HTTP 618 | a failed download from GitHub; run again |
| Engine, nightly | a failing seed | a known rare family, or new; pull requests use fixed seeds (H30) |

Two flaky tests were fixed in this round and should stay fixed: the backups test (`backups.rs`) and the
headless reset-trust flows (test clocks running ahead, and freed ports taken by another test's relay).
The device crate's end-to-end harness has a clock of its own without that limit.
Seen once and never again: five early failures elsewhere in the backups test.

## Open ends

- **The trials are all still in:** three layouts, twenty faces, the glow, the panes, the neon, the text
  drawing, the motion and four skins, each with a key, a setting and a line in the top bar. They were
  meant to be removed as the owner chooses. A new main screen is the moment to ask.
- `DOCUMENTATION.md` is behind in places: §14.2's size, §8 and §12 (they describe the glass's cards
  only), and §21 and §22 (the phone server and client before sync).
- LEADLIGHT's keys and task rows have no frost under their glass (the painters there cannot reach the
  photograph), and its popup skips the "now" line the other skins have.
- LEADLIGHT is drawn for 1920 points across. A wider window centres the calendar; a narrower one has
  not been tried.
- The designers' working files (mockup sources, specs and unbuilt parts, such as Kai's 26 pieces for the
  BEVEL calendars) are in `sources/`; its `README.md` says what is where and what was left out.
- Simulator seed 13982742149086140467 and the others in `docs/sync/status/hardening.md`, "Deferred,
  known", are untouched by any of this.

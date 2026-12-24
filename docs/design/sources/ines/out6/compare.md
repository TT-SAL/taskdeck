# BEVEL DELUXE: four calendars

Four versions of BEVEL DELUXE as it is built. Only the calendar changes: its cells, its cards and the weekday heading. The top bar, clock plate, Tasks window, weather, notes and Next up stay as built, at the build's sizes and places.

V4 is the one exception. Its weather moves into a frieze across the calendar's head, so the right column re-flows (described under V4).

Every screen is 1920×1080 at 1:1, on the photo as the build lays it (28 % brightness, σ 6.6 blur).

## What all four share

- **No opaque colour blocks.** The photo shows through every card. Colour is a small accent:
  - V1: a lamp.
  - V2: a station.
  - V3: a tinted time tab.
  - V4: an icon.
- **The date appears once, on a raised plate.**
  - Today's plate is in the active title gradient.
  - Next month's plates are in the inactive grey.
  - The built cells repeat the date upside down at the bottom right, like a playing card's corner. All four versions drop it, because their rows and slots now use the cell's full height. It could come back in V2, whose text stops short of the bottom.
- **The cells are shorter, so all five weeks fit.**
  - The built cells are 160×215 on a 170×225 pitch, which cuts the fifth week off at the screen's edge.
  - V1–V3 use 160×195 on a 170×203 pitch. The fifth week ends at y 1067, level with the Tasks window.
  - V4 has its own grid, described below.
- **Unchanged from the build:**
  - seven columns;
  - the calendar's place in layout A (x 272–1452);
  - weeks as rows, so the rows-coming-in motion works as it does now;
  - the hover cell (`cell_hover`; V4 paints a rim instead), the popup, and the month mark at the turn of the month.

## The four

### V1 · ROWS (`v1-rest.png`, `v1-cards.png`)

- Each thing is one thin raised row, 150×22, on a 25 px pitch.
  - At its left is a colour lamp, 8×14: filled for tasks, plans and events, hollow for feeds.
  - Then the time, in Space Mono 11.
  - Then the name, in Andika 12.5 on one line, ending in an ellipsis.
- The row's face is the bevel lilac at 26 %, so it reads as a raised part without hiding the picture.
- A busy day shows six rows, or five plus a "+n more" button. Thu 17 shows all six.
- **Strength:** the most things per day of V1–V3, and the cheapest new parts (`row`, `lamps`).
- **Catch:** names stop at about 15 characters, so you read the beginnings of names.

### V2 · METRO (`v2-rest.png`, `v2-cards.png`)

- The day is a line: a sunken groove, 8 px wide, down the cell's left.
- Each thing is a raised station on that line:
  - a square for tasks and plans;
  - a disc for events;
  - a ring for feeds.
- Beside each station: the time in Space Mono 11, then the **whole name** in Andika 12.5/14, wrapping to at most three lines.
- When the next thing would not fit, a "+n more" button closes the line. Thu 17 shows three plus "+3 more".
- **Strength:** you read whole names. It is also the calmest of the four, with very little chrome.
- **Catch:**
  - Things sit at different heights from day to day, so lines do not run across the week.
  - On busy days, how many things show depends on how long their names are.

### V3 · TABS (`v3-rest.png`, `v3-cards.png`, `v3-popup.png`)

This is LEADLIGHT's anatomy in bevel language.

- **Fixed slots.** Each cell has four slots, 38 tall on a 41 pitch, starting 30 px below the cell's top. A slot sits at the same height in every cell, so lines run level across the week.
- **The time tab** (left, 32×38) is a raised bevel over a face tinted in the slot's colour at 55 %.
  - Feeds are tinted at 32 %, with a ring in their colour.
  - The hour is in Silkscreen Bold 16, with the minutes under it in Space Mono 11.
  - An all-day thing shows ◆.
- **The name** sits in a sunken, see-through well (116×38), in Andika 12/14, on two lines.
- A day with more than four things shows three plus "+n more". Thu 17 shows three plus "+3 more".
- **Strength:**
  - The colour is there, but only in the tab, and it never floods the name.
  - The big hours make it easy to scan "what's at 10" across the week.
  - It is the tight, level grid you liked.
- **Catch:**
  - Four slots a day, so busy days lean on the popup.
  - Names stop at two lines, about 30 characters.

### V4 · LIST VIEW (`v4-rest.png`, `v4-cards.png`)

The calendar becomes the era's grid control.

- **The grid:**
  - one sunken frame around the whole grid;
  - column-header buttons for the weekdays; today's is pressed, in the active gradient;
  - etched gridlines, and stripes on alternate 21 px rows, level across the week.
- **Each day:**
  - The date and an etched rule head the day, like a group header.
  - Up to seven rows: a 10 px icon (hollow for feeds), the time, and the name on one line.
  - Today's column is tinted, with an orchid rim.
  - The next thing (Thu 06:00) is the selected row.
- **The weather frieze.** It sits across the calendar's head: 24 raised tiles for Wednesday and Thursday, every two hours. Each tile is a centred column (hour, sky, temperature), and the "now" tile is sunken.
- **What moves in the right column:**
  - The weather window goes, because the frieze replaces it.
  - **Next up** moves to the top (y 72–408) and lists all six of tomorrow's things instead of three.
  - **Notes** takes the rest (y 422–1066).
- Grid cells are 168×188 with no gaps between them. The frieze runs y 38–96, the headers y 100–122, and the five weeks y 124–1064.
- **Strength:** the most information. It is also the boldest change, with the right column freed for Next up and Notes.
- **Catch:**
  - Names stop at about 16 characters.
  - It moves the weather, which you didn't ask for.
  - It has the most new parts (seven) and the most new code: the frieze, the grid and the re-flow.
  - The mock never has more than seven things on a day. The rule for one that does would be six rows plus a "+n more" row.

## Side by side

| | V1 ROWS | V2 METRO | V3 TABS | V4 LIST VIEW |
|---|---|---|---|---|
| a thing is | a raised row | a station and its text | a time tab and a name well | a striped grid row |
| colour lives in | an 8×14 lamp | a 12 px station | the tab, at 55 % | a 10 px icon |
| name | 1 line, about 15 chars | up to 3 lines, whole | 2 lines, about 30 chars | 1 line, about 16 chars |
| level across the week | yes (25 px pitch) | no | yes (41 px slots) | yes (21 px rows) |
| things before "+n" | 6 | by name length (3 on Thu 17) | 4 | 7 |
| Thu 17 (6 things) | all 6 | 3 + "+3 more" | 3 + "+3 more" | all 6 |
| right column | as built | as built | as built | weather → frieze; Next up and Notes re-flow |
| new parts | 3 + date plates | 3 + date plates | 3 + date plates | 7 |

## My pick: V3 · TABS

- It is the closest to the tight, level calendar you liked, and it is still clearly BEVEL DELUXE:
  - raised tabs;
  - sunken wells;
  - Silkscreen numerals, like the clock.
- It answers "opaque colours" directly. The colour stays, because you know your slots by it, but it lives in one small tinted tab with the photo behind it. Names are white on a see-through well.
- The cost is small: two new 9-slices, the date plates and the "+n" button. The tab's face is one painted rectangle.
- The popup screen is drawn for V3 (`v3-popup.png`): Thu 17 is hovered and its popup stands where the weather and notes are, as built.

**Runner-up: V1 ROWS**, if you would rather see every thing on a busy day than whole names. It is the cheapest of the four.

**If you want the bigger move, V4.** The frieze is the best use of the weather I have drawn, but it is a layout change as well as a calendar one.

## Brightness

Mean luma, 0.299 R + 0.587 G + 0.114 B, on a scale of 0 to 255, on the photo:

| | whole screen | calendar | first week of cells | brightest 40×40 block in the calendar |
|---|---|---|---|---|
| the photo alone | 41.4 | 42.4 | | |
| as built (`ident/bevel/rest.png`) | 56.3 | 47.9 | 73.0 | 101 |
| V1 ROWS | 56.4 | 44.8 | 70.9 | 111 |
| V2 METRO | 55.4 | 43.1 | 65.3 | 111 |
| **V3 TABS** | **55.7** | **43.6** | **66.2** | 115 |
| V4 LIST VIEW | 57.9 | 49.6 | 64.3 | 115 |
| V3 popup | 55.6 | 44.3 | | the popup window: 69.8 |

- How the regions were measured:
  - Calendar: x 272–1462, y 28–1068, the heading included. For V4: x 270–1458, y 20–1068, the frieze included.
  - First week: the first row of cells.
- All four sit inside 45 to 90 for the whole screen, and nothing large passes 170.
- The calendars of V2 and V3 sit within about a point of the bare photo, so they are almost all see-through. The built calendar's first week reads 73 because of its opaque cards. V1–V4 read 64 to 71 there.
- V4's frieze strip alone reads 96.9. It is the brightest large area of the four, and still well under 170.

## New parts

Seventeen PNGs, ready for the app, are in `assets/bevel-new/`. Their entries are in `assets/bevel-new/manifest-additions.json`, to add to the bevel manifest's `parts`.

- Insets are [top, right, bottom, left].
- The sprite sheets have one column per slot, in this order: sev0, sev1, sev2, sev3, sev4, event, team, club, holidays. They come pre-coloured, so the app does no tinting.

| part | size | kind | insets / grid | used by |
|---|---|---|---|---|
| `dateplate`, `dateplate_today`, `dateplate_dim` | 26×20 | 9-slice | [4,4,4,4] | V1, V2, V3 |
| `minibtn` ("+n more") | 30×14 | 9-slice | [3,3,3,3] | V1, V2, V3 |
| `row` | 40×22 | 9-slice | [3,3,3,3] | V1 |
| `lamps` | 72×14 | sprite | grid 8×14 | V1 |
| `groove` | 8×24 | 9-slice | [4,0,4,0] | V2 |
| `stations` | 108×36 | sprite | grid 12×12; rows: square, disc, ring | V2 |
| `timetab` | 32×38 | 9-slice | [5,5,5,5]; face painted by code | V3 |
| `namewell` | 40×38 | 9-slice | [4,4,4,4] | V3 |
| `gridframe` | 40×40 | 9-slice | [6,6,6,6]; centre clear | V4 |
| `colhead`, `colhead_today` | 40×22 | 9-slice | [4,4,4,4] | V4 |
| `selrow` | 40×20 | 9-slice | [0,6,0,6] | V4 |
| `icons10` | 90×10 | sprite | grid 10×10 | V4 |
| `wxtile` | 40×64 | 9-slice | [4,4,4,4] | V4 |
| `wxtile_now` | 40×64 | 9-slice | [5,5,5,5] | V4 |

V1–V3 also use the built `cell`, `cell_today` and `cell_hover`, and V4 uses the built `wx26` skies.

## Files

- **Screens:** `v1-rest.png`, `v2-rest.png`, `v3-rest.png`, `v4-rest.png`, and `v3-popup.png`.
- **Card sheets:** `v1-cards.png`, `v2-cards.png`, `v3-cards.png`, `v4-cards.png`. Each shows two weeks at 1:1, then three day cells at 3× (Wed 16, Thu 17, Mon 21).
- **Parts:** `assets/bevel-new/*.png` and `assets/bevel-new/manifest-additions.json`.
- **Source:**
  - `src/parts6.js` and `src/exportparts6.js`: the parts.
  - `src/screen6.js`: the four calendars.
  - `src/render6.js`: the screens.
  - `src/cards6.py`: the sheets and the brightness figures.

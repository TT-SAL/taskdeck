# TaskDeck main screen: a denser, calmer wall (Michael)

The mockups use the board from current-wall.png (now is Mon 14 Dec, 21:40). `concept-a.png` and `concept-b.png` show a day being hovered; the `-idle` versions show the screen at rest. The amber tags and the amber strip are annotations.

## What is wrong today

1. **The popup leaves things out.** The Wed 16 cell shows 3 items, but the popup lists 2. It reads only board items dated that day, so ◇ events, planned blocks and routines never appear. It is also 14 px, has no date, and opens under each hovered cell, covering the next week, so it jumps as you sweep.
2. **Each task takes 74 px for a grey name.** The 300 px column fits 14 of 16 tasks, each a 284×70 card. Names are 17 px at α120 (the biggest and dimmest text on screen), with no due date or urgency.
3. **The cells cut names short and break time order.** They hold 11 px text, about 13 characters a row ("…twelve-hour…"). Thu 17 reads 15:00, 17:00, 08:00, and its 4th item hides behind "…". The cells are pinned and stay; what is missing is a place to read the whole day.
4. **Half the weather is in the past.** It uses 24 tiles in 350×572 px, and at 21:40 ten of them show hours already gone.
5. **The notes card is 85 % empty.** It is 443 px tall for three lines, and 17 px text sits off Fixedsys's crisp 16 px grid.
6. **Nothing says what comes next.** Today is marked only by a white "14" and "Mon", and reading a whole day means opening the Planner over everything.
7. **The type sizes are upside down.** Names and notes get 17 px; what happens and when gets 10–11 px.

## What the popup and the dock list

They list everything on the day in start-time order, from the planner's own sources (`planner::placements_for` on each board item, plus `overlay().events_on(day)` filtered like `paint_subscribed`):

- events, with their end time
- tasks due
- planned blocks
- ◇ events
- all-day items, as chips
- routines, on one dim line

Each row has the start time over the end time (17/12 px Space Mono), then a station on a 2 px line (dot: event or due task; ring in the calendar's hue: ◇; square: planned). Next comes the name (16 px Faculty Glyphic, at most two lines), then one line of detail in 11 px capitals ("DUE · IN 2 DAYS", "ROOM 0 (INVENTED)"). The days that follow come after it, headed in the phone's style ("FRIDAY, 18 DEC").

## Concept A: Tighten

| | today | A |
|---|---|---|
| Tasks | 300 px; 284×70 cards; 17 px α120 | 252 px; rows of 48 px (two lines) or 30 px; 15 px α220; urgency bar; due chip |
| Calendar | cells from x 320 | same cells, from x 276 |
| Right column | x 1533, 350 px | x 1488, 422 px |
| Weather | 2 days × 12 tiles, 80×78 | same, tiles 98×78 |
| Next up | none | 222 px: "Free for 12 h 20 min, then ◇ stand-up at 10:00", then three rows |
| Notes | 443 px, 17 px | 220 px, 16 px |
| Popup | floats; board items only | complete, pinned over the weather (422×580) while a day is hovered |

**What you gain:**

- 19 two-line task rows instead of 14.
- The Wed 16 popup lists 4 items plus routines instead of 2, and always appears in the same place.
- The next three items are always on screen.

**Risk:** the weather is hidden while you sweep across days, as you suggested. About two days of work.

## Concept B: The day dock (recommended)

B uses A's columns, but the right column becomes:

- **Weather for the next 24 h** (276 px instead of 572 px): one grid of the same tiles, starting at now, with the midnight tile reading "Tue".
- **The day dock** (422×578 px):
  - At rest it shows today from now, as the phone does: "Free for …, then …", a coral now-line, then the following days.
  - Hovering a cell shows that day in full, then the days after it, always in the same place. A week takes seven glances and no clicks.
  - It holds the last hovered day across the 10 px gaps between cells, and returns to today 1.5 s after the pointer leaves the calendar.
  - A click still opens the Planner. The dock senses nothing, so the calendar's press and drag handling is untouched.
- **Notes**: 160 px.

**What you gain:**

- A hovered day shows everything at 16–17 px instead of at most three cut-off 11 px previews. Thu 17 shows 6 items plus its routines, where its cell shows 3 of its 4 dated items and neither planned block.
- At rest, about ten upcoming items under a 58 px date, readable from across the room.
- 296 px of weather freed.
- The same task gains as A.

**Risks:**

- The weather looks 24 h ahead instead of 24–48 h. A fourth row gives 32 h but costs the dock 88 px.
- egui has no CSS fade, so the dock ends at its last whole row with "+N more", or paints a `Mesh` with per-vertex alpha.
- Three to four days of work: a new `daydock.rs` (a pure, testable `build(day, now)` and one painter), plus a rolling slice of the weather cache.

## The card animation

Neither concept changes anything between the marks. The cells stay 160×215 px, 10 px apart, 7 a row, and all 101 pinned numbers are untouched. Only the calendar's x position moves, 44 px left. The reveal follows the vertical scroll position, not x.

The amber today ring is painted after the end mark, on the cell's own animated `rect`, and faded by the block's `color_factor`, so it grows in with the card. It adds no repaints. Please still check it once on Windows.

**No C.** Every bolder idea I tried changes the cells. Five full weeks would need cells at most 196 px tall. That is a pinned number, and three 60 px cards no longer fit. **Question for you:** is that worth re-tuning the card height? I'd say no: the dock gives the detail, and the half row hints that you can scroll.

## Plan

I recommend **B**, built in steps that each ship on their own:

1. **Quick wins (half a day):**
   - Complete the existing tip with ◇ events, planned blocks, routines and a date heading, at 16 px. Its code is outside the marks.
   - Notes: maximum height 520 → 220 px, text 17 → 16 px.
   - The today ring.
2. **Tasks and width (1 day):**
   - Task rows; `fit_text_rows` shortens the first line for the chip.
   - `WEATHER_CELL` 98 px wide.
3. **The dock (2–3 days):** first pinned over the weather (A), then in the column with the rolling weather (B).
4. **Polish:** the "Free for …" headline and folding away the earlier part of today.

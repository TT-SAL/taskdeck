# A larger day popup (Michael, follow-up)

You asked whether the popup could grow over the notes. Next up sits between the weather and the notes, and you love its smear, so the real question is what to do with Next up. Below are three answers. I recommend **option 2**.

## The mockups

- `option-1-whole-column.png`
- `option-2-over-the-notes.png` (recommended)
- `option-2-at-rest.png` (option 2 with no day hovered)
- `option-3-day-and-thing.png`

They are drawn over the real app: `n-a-hover.png`, strong glow, now Wed 16 Dec 18:28. I made one change to that base. The hover is moved from Fri 25 to **Thu 17**, and Fri 25 is put back from `n-a-idle.png`. Thursday is tomorrow, so the forecast covers it, and it holds six things of five kinds. Friday holds one.

The popup itself is rebuilt from `paint_day_list`'s own coordinates. A calibration render of Fri 25 lands on the build's pixels within about 1 px (`build/calib.png`). The faces are the build's current ones. If the font trial changes the reading face, the sizes below stay the same.

The amber letters and boxes are my notes, not part of the design.

## How the build does it today (measured)

| | rect (x0,y0 → x1,y1) | size |
|---|---|---|
| Right column | x 1485 → 1907 | 422 wide |
| Weather, and the popup over it | 1485,30 → 1907,606 | 422×576 |
| Next up | 1485,618 → 1907,840 | 422×222 |
| Notes | 1485,855 → 1907,1063 | 422×208 |

The popup is painted in this order:

1. `under_panel`: the strong shadow, `(0,3)`, blur 20, spread 1, black α165, then the frost.
2. `PANEL_FILL`: (12,13,15) at α252.
3. The edge: 0.8 pt, white α150, radius 15.

It is painted right after the weather. Next up and the notes are painted later, so a taller popup would end up under them.

## In all three options

1. **Showing and hiding.** Keep `shown_day` exactly as it is now:
   - the hovered day;
   - else the last day, but only while the pointer is in `days_area`, which includes the gaps between cells;
   - else nothing.

   That means no timer and no fade. The popup appears in the frame the pointer enters a cell and is gone in the frame it leaves the days. The gap rule is not a delay: without it, a sweep across the week would flash the whole column between every pair of cells.

2. **The notepad's focus.** If the notepad has keyboard focus, the popup keeps today's rect (over the weather only). Otherwise you could type into a note you can't see.

3. **Paint order.** Paint the popup last in `show_right_column_a`, after `show_notepad`. It is the same layer, just later.

4. **The popup's material: the smear, slightly darker.** With the glow on, paint the shadow, then an **opaque black base**, then `frost_shape(rect, 15)`, then the content. Drop `PANEL_FILL`.
   - The frost carries the backdrop's tint. That is α 0.30 here, from the 30 % tint setting, so over black it gives 0.30 × the frost.
   - Next up measures about 0.45 × the frost, so the popup is the same glass, a shade darker for its smaller text.
   - It still hides everything under it.
   - With the glow off there is no frost, so keep `PANEL_FILL` as now.
   - The edge and the radius are unchanged.

5. **Text gets the halo.** Paint the popup's text through `glow::text` / `glow::galley`. `paint_day_list` uses plain `painter.text` today, which was invisible on near-black but shows on glass.

## Option 1: the whole column

**Rect:** 1485,30 → 1907,1063, which is **422×1033**, 79 % taller.

**What the extra room shows:**
- The day strip (B in the mockup).
- A third line on the hovered day's rows (C).
- Both routines.
- The next days, until the panel is full (D). For Thu 17 that is all of Friday and Saturday's first thing.

**What stays visible:** the task column and the calendar. The weather, Next up and the notes are all covered while you point at a day. The popup's own glass keeps the smear look.

**Trade-offs:**
- It is the most room and the simplest change, with nothing moving at rest.
- But the whole right column flips on every entry and exit.
- Most of what it adds beyond option 2 is the following days, and those are one cell away under the pointer anyway.

## Option 2: down over the notes (recommended)

**At rest**, swap the notes and Next up. Each keeps its frost and shadow:

| | rect | size |
|---|---|---|
| Weather | 1485,30 → 1907,606 | unchanged |
| Notes | 1485,618 → 1907,829 | 422×211 |
| Next up | 1485,841 → 1907,1063 | 422×222 |

In `show_right_column_a`, call `show_notepad` before `show_next_up`. Size the notes so Next up keeps its 222.

**Hovered:** the popup is 1485,30 → 1907,829, which is **422×799** (+223 px, +39 %). It grows straight down from where it is now, over the weather and the notes. **Next up is never covered.**

**What the extra room shows:**
- The day strip.
- The third lines.
- Both routines.
- Then the next days, while there is room. Thu 17 fills the panel with its own six things. A light day such as Fri 25 also gets the next week.

**What stays visible:** the task column, the calendar and Next up.

**Trade-offs:**
- The date stays where your eye already goes.
- The thing you love stays on screen.
- The 223 px go to what is most worth reading: the day's own weather and detail.
- At rest, the notes move up between the weather and Next up. This is a one-time change.

## Option 3: day and thing

Nothing moves.

- **The popup** stays as it is today: 1485,30 → 1907,606.
- **A thing card** covers the notes: **1485,855 → 1907,1063 (422×208)**. It shows the one thing under the pointer, whole: its calendar, place, length and description.
  - A feed's `description` is "what a hover or a long press says", and nothing paints it today.
  - Over the empty part of a cell, the card shows the day strip and the day's free windows instead.
- **The pointed row** is lit in the popup.

**What stays visible:** Next up, in its place between the two.

**Trade-offs:**
- There is no layout change at all, and it shows depth nobody else shows.
- But the list stays 576 px tall, so Thu 17 has no room for its weather.
- Your eye has to jump over Next up between two panels.
- It needs hit-testing of the cell's three card slots, and the card changes as the pointer moves inside a cell.

## Recommendation

**Option 2.** It does what you asked: the popup goes over the notes. It keeps Next up and its smear on screen at all times, and it leaves the popup's top exactly where it is. The 223 px it adds are enough for a busy day's whole story, weather included.

Option 1 adds 234 px more, but those mostly hold the following days, and the cost is losing Next up on every sweep. Option 3's lit row is cheap, and it could be added inside option 2 later.

## Numbers for the new parts

Coordinates are relative to the popup's rect: L = left, T = top, W = 422. Everything not listed stays as in `paint_day_list`:

- number at T+8;
- status at T+82;
- time column at L+14;
- line at L+92;
- names at L+106, 302 wide;
- `ROW_GAP` 10.

Colours are white at the given alpha unless a hue is named. "Hue" means `row_hue` with the given alpha.

### The day strip (options 1 and 2; option 3 shows it in the thing card)

It is drawn when the weather cache holds the day: today, tomorrow, and the day after when three-day weather is on. It starts at **T+106**, under the status line.

**Slots:**
- 12 two-hour slots from L+14. The pitch is (W − 28) / 12 = **32.83 pt**.
- Hour labels ("00" to "22"): Space Mono 10, α125, centred in the slot, at strip y+0.
- Icon: 26×26, centred, at y+15. Use the tiles' own SVGs.
- Temperature ("27°"): Space Mono 12, α225, centred, at y+41.

**Ribbon,** at y+62:
- The track is 394×5 pt, radius 2.5, α22. It maps 00:00 → 24:00 linearly, so each slot sits over its own two hours.
- Busy rows: their hue α225, from start to end, at least 3 pt wide.
- Day markers (a feed's span of 12 h or more, not busy): their hue α70, under the busy rows.
- A due time: a 2×11 pt tick in its hue α235, at y+59.

**Today only:**
- Slots before now are at half alpha.
- A 1.5 pt coral line marks now, from y+0 to y+67.

**After the strip:**
- The hairline goes at strip end + 12, which is **T+185**.
- Rows start at **T+197**, instead of T+106 and T+118.

**A day with no forecast:** only the ribbon, with "00 06 12 18" in Space Mono 10, α125, above it. That is 24 pt tall, then the hairline.

### The third line (hovered day only; options 1 and 2)

**Placement:** at L+106, 3 pt under the detail line. Faculty 13 (the reading face), α150, at most 2 rows, 302 wide. The row's height includes it.

**Text:** only from fields that already exist:

| row | third line |
|---|---|
| A feed's event | "‹calendar name› · ‹description›" |
| A planned block | "block 3 of 3 · all of ~4h planned", or "1h 30m of ~4h planned", from `sessions` and `duration_minutes` |
| A due task with no sessions | "no time planned for it yet" |
| Anything else | none |

**Routines:** up to 2 rows (Space Mono 11, α115). Advance y by rows × 16.3 + 8.

**Following days:** draw a heading only if its first row fits under it. Today the check is `y + 52 > bottom`, which can leave a heading with nothing under it at the bottom.

### Option 3's parts

**The lit row:**
- A band from (L+6, y−6) to (W−6, y+h+4), radius 9, α19, with a 1 pt α26 edge.
- The name at α255.
- The card under the pointer comes from the cell's fixed slots, at rest: cell + (12,12), (12,77) and (12,142), each 136×60. Nothing inside `show_calendar` changes.

**The thing card,** inside its 422×208 rect, with L = 14:

| y | what |
|---|---|
| 12 | Left: the source in Space Mono 11 capitals, spacing 1. For a feed: "◇ ‹CALENDAR›" in its hue α235. Otherwise "EVENT", "TASK" or "PLANNED". Right: "THU 17 DEC · TOMORROW", α130. |
| 34 | The name: Faculty 20, α240, at most 2 rows, 394 wide. |
| 92 | "08:00 → 20:00" in Space Mono 15, α230, then the length in Space Mono 12, α150, 10 pt after. Right: the place in 11 pt capitals, hue α210. |
| 122 | A hairline: 0.6 pt, α70. |
| 132 | The description, or for a task its due time and planned blocks: Faculty 14, α175, at most 3 rows. |
| 182 | "CLICK: THURSDAY 17 IN THE PLANNER": Space Mono 11, α105, spacing 1. |

The card shows and hides with the popup.

## Files

`out2/`:
- the four PNGs above;
- `options.html` (`?opt=1`, `2`, `2idle`, `3`);
- `pop.js`: the painters, written in the build's coordinates;
- `kit2.css`;
- `calib.html`.

`out2/build/`:
- `render.js` (Playwright, 1920×1080, scale 1);
- `base17.png`: the base with the hover on Thu 17;
- `frost_raw.png` and `backdrop_est.png`: the frost, remade as the build makes it (480 px wide, σ 7, cover-mapped);
- `calib.png`, `calib-side.png` and `calib-overlay.png`: the calibration against the real popup.

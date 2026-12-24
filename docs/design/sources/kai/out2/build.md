# LEADLIGHT — the build spec (1920×1080, 100 %)

TaskDeck is drawn as one leaded-glass window over the backdrop.
- Glass pieces are painted first, then the came (the metal lines) over them, then the lettering and pictograms.
- The renders in `ref/` are the reference. They were made from `kai/out1/src/leadlight.js`, which holds the same numbers.

The parts are in `assets/`, listed in `assets/manifest.json`. A contact sheet of all of them at 4× is `contact-4x.png`.

## 0. Conventions

- **Coordinates.**
  - Screen pixels, origin at the top-left.
  - A rect is `x, y, w, h`. A range is `x0–x1`, end exclusive.
  - Fractional positions come from measured text. Round them as egui does.
- **Colours** are RGBA, 0–255. The alpha is also given as a fraction where that is how it was designed: `rgba(30,20,10,.08)` means alpha 20/255.
  - **lift(c, k)** = c + (255 − c)·k, per channel (toward white).
  - **c·k** means each channel multiplied by k.
- **Text positions.** `x` is the left edge of the text, `b` is the baseline. For wrapped text the rows step by the given pitch.
  - Line boxes in the mockup are each face's normal line height (hhea).
  - Baselines above a box top: Della Respira 1.0723 em, News Cycle 1.2568 em, Courier Prime 0.78125 em.
  - Centred text is centred on the advance width, letter spacing included. With tracking, the mockup adds the tracking after every letter, the last one too; centring shifts the text right by half the tracking.
- **Painting order** in every region:
  1. backdrop;
  2. glass pieces, in the order listed;
  3. came: all verticals, then all horizontals over them, then joints;
  4. gilded or lit boxes, last of the came;
  5. lettering and pictograms.

## 1. Materials: how each glass is made in egui

Every glass piece is one of these kinds. "Tile" means a texture repeated with `TextureWrapMode::Repeat`, with UV = screen position / tile size, so neighbouring pieces continue the same sheet. The wisps are the exception: each piece's wisps start at an offset (see below).

| kind | layers, bottom to top |
|---|---|
| **clear** (α a) | 1. `rect_filled` rgba(30,20,10,a) 2. `rect_filled` rgba(255,214,150,9) (α .035: the room's warm light) 3. `tile_drawn` 4. **sheen**: a vertex-coloured mesh over the top 40 % of the rect, rgba(255,236,200,15) at the top edge to alpha 0 at 40 % |
| **smoke** (α a) | as clear, with 1 = rgba(24,16,9,a) and without the warm layer |
| **opal** (colour c, α a, core k) | 1. **the frost** under the rect: the app's second, more blurred backdrop, with screen-space UV. The mockup used the build's photo blurred again at σ 9. 2. A vertical gradient mesh: top c at α a, bottom c·0.72 at α a. 3. `opal_core` stretched over the rect, tint lift(c, k). The sprite holds the core's shape: alpha .72 at (50 %, 26 %), gone at 66 % of an ellipse 120 % × 105 % of the rect. 4. `tile_hammer`, untinted. 5. `tile_wisps`, untinted, UV = (pos + o)/256 with o = ((7·x0 + 3·y0) mod 256, (5·y0 + x0) mod 256) and (x0, y0) the piece's top-left. 6. `opal_edge` as a 9-slice over the rect, tint c·0.32 at full alpha: the glass darkening toward its came, .7 at the edge and gone by 8 px. |
| **reed** (α a, default .44) | 1. the frost 2. `rect_filled` rgba(30,21,12,a) 3. `tile_reed` (6 × 8, ribs across x) 4. sheen |
| **cream**, **smoke-opal**, **gold** | the 9-slices `jewel_cream`, `jewel_smoke`, `jewel_gold`, then `tile_wisps` over them with the opal offset. No frost is needed: they are ≥ 86 % opaque. |
| **lit** (the hovered day's clear glass) | 1. `rect_filled` rgba(236,220,186,41) (α .16) 2. `opal_core` stretched, tint rgba(255,240,205,57) 3. `tile_wisps` 4. sheen |

**Lettering halos.**
- Cream lettering on clear, smoke, reed or opal glass gets the **halo**: the app's halo stamps (glow Strong, k = 1) in rgb(12,7,2). The mockup used a 2 px blur at α .9 plus a 6 px blur at α .5.
- Key labels and small headings get the **short halo**: a 2 px blur at α .75 plus a shadow 1 px down at α .5.
- Umber lettering on cream or gold has no halo.

## 2. Came

Came is antique brass with an H-section: lit along its middle from above, dark at both edges.

**Profiles.** Each profile is a 16-px strip, stretched across the came's thickness and along its length: `came_*_h` is 1×16, `came_*_v` is 16×1. Or paint the stops as a vertex-coloured mesh.

| tone | across a horizontal came (top → bottom) | across a vertical came (left → right) |
|---|---|---|
| brass | 0 `#1D140A`, .22 `#5A4628`, .44 `#B39465`, .60 `#7B603A`, .84 `#3B2D19`, 1 `#170F07` | 0 `#1D140A`, .24 `#5E4A2B`, .46 `#A1845A`, .64 `#6A5333`, 1 `#170F07` |
| gilt (today) | 0 `#4A3209`, .28 `#B8862E`, .45 `#FBE2A0`, .62 `#D09D40`, 1 `#4A3209` | the same, with .45 `#F4D690` and .62 `#C89538` |
| lit (the hovered day) | 0 `#5A4A36`, .40 `#F6EAD0`, .65 `#CDB98F`, 1 `#4A3C2A` | the same, with .40 `#F0E2C4` and .65 `#C8B48A` |

**Widths** (px):

| came | width |
|---|---|
| sash frame (task list, calendar, right light, clock) | 7 |
| transom frame | 6 |
| bottom rail: task list, calendar, right light | 12 |
| bottom rail: clock | 10 |
| bottom rail: transom | 6 |
| calendar day lines, week lines, the line over the first week, the key separators | 4 |
| the line between the weather frieze and the weekday band | 6 |
| the frieze's middle line (between the two days) | 4 |
| the frieze's head line | 3 |
| the frieze's slot lines, the popup's sky lines | 2 |
| inside a day: the jewel's right and bottom, the band line, the stem, the card lines | 3 |
| task list: the head line, the row lines | 4 |
| task list: the band divider, the chip divider | 3 |
| right light: lines under head strips and the free piece | 4 |
| right light: the Next up row lines, the stem column lines | 3 |
| right light: the line between Next up and Notes | 7 |
| today's gilded box, the hovered day's lit box | 4 |
| the month edge | 6 |
| clock: band lines and divider | 3 |
| plaque, clock jewels | 2 (in the parts) |

**Joints** (`joints` sheet: brass, gilt, lit). An ellipse rx = r, ry = 0.86 r, centred on the crossing; draw the cell at 2r × 1.72r.
- week line × day line: r 4;
- task list band divider × row line, and chip divider × row line: r 3.2;
- today's box corners: gilt, r 4.2.

## 3. Palette

**Ink**
| name | RGBA |
|---|---|
| cream | 244,234,211,255 |
| creamDim | 244,234,211,189 (.74) |
| creamFaint | 244,234,211,128 (.50) |
| umber (on cream and gold) | 43,31,20,255 |
| gold ink (TODAY) | 235,199,119,255 |
| next-month numerals | 232,220,192,255 |
| halo | 12,7,2 |

**The six slots, as glass** (colour c):
| slot | name | c |
|---|---|---|
| 0 (importance 0, no horizon, whenever, routines) | smoke | 110,102,92 |
| 1 | sage | 74,126,100 |
| 2 | moss | 124,124,46 |
| 3 | amber | 186,104,38 |
| 4 (most pressing) | gold-ruby | 172,38,54 |
| 5 (events) | cobalt | 50,86,166 |

**Feeds** keep the colour the owner set: team 200,120,40; club 120,175,110; holidays 90,140,200. The colour appears only in the time piece, the Next up jewel, popup stations and the day strip. A feed's name piece is reeded glass.

**Opal settings by use:**
| use | colour | α | core k |
|---|---|---|---|
| card name piece | c | .86 | .30 |
| card time piece, own item | c·0.80 | .92 | .20 |
| card time piece, feed | c·0.90 | .92 | .20 |
| task band | c | .95 | .38 |
| Next up jewel strip | c | .94 | .35 |
| popup day-strip piece | c | .95 | .35 |
| keys: honey | 150,104,46 | — | — |
| keys: Quit and overdue | 172,38,54 | — | — |

The keys use parts; their α and core are baked in.

**Clear and smoke tints:**
| piece | kind | α |
|---|---|---|
| calendar fields | clear | .08 |
| today's field | clear | .04 |
| transom lights, the space under the last task | clear | .08 |
| Next up's free piece | clear | .10 |
| clock band | clear | .14 |
| frieze future hours, popup sky lights | clear | .16 |
| frieze past hours | smoke | .30 |
| head strips, task name pieces | smoke | .34 |
| chip column (no chip, or an estimate) | smoke | .26 |
| weekday lights, frieze head | smoke | .30 |
| clock centre | smoke | .42 |
| Next up time cells | smoke | .40 |
| Next up name pieces (own items) | smoke | .32 |
| notes body | smoke | .38 |
| popup heading | smoke | .36 |
| popup status | smoke | .30 |
| popup day strip | smoke | .22 |
| popup time column | smoke | .44 |
| popup list body | smoke | .40 |
| popup following-day heads | smoke | .42 |

## 4. Type

The faces are in `fonts/`: Della Respira Regular, News Cycle Regular and Bold. Courier Prime is the app's own. "tr" is letter spacing in px (egui `extra_letter_spacing`).

| role | face | size / row pitch | tr | ink |
|---|---|---|---|---|
| clock time | Della | 86 | −1 | cream |
| clock weekday / date | Della | 27 / 17 | | cream / creamDim |
| keys | Della, capitals | 14.5 | 2.4 | cream, short halo |
| panel heads (TASKS, NEXT UP, NOTES) | Della, capitals | 15 | 4 | cream, short halo |
| task count | Della | 19 | | creamDim |
| task names | News | 16 / 19 | | cream |
| due chip | Della | 20 | | umber |
| "overdue" | News Bold | 12 | 0.2 | cream |
| estimate ("≈ 4h"; the app's "~" becomes "≈ ") | News | 15 | | creamDim |
| frieze day label / its tag | Della, capitals / lower | 12 / 13 | 3 / 0 | cream / creamFaint |
| frieze hour | News | 11.5 | | creamDim (umber on now, creamFaint when past) |
| frieze temperature | Della | 18 | | cream (umber on now, creamFaint when past) |
| weekday names | Della, capitals | 14 | 4 | cream (umber on today's gold) |
| day number | Della | 19 | | umber (next month: 232,220,192) |
| TODAY | Della, capitals | 12.5 | 3.5 | gold ink |
| month name on the 1st | Della, capitals | 12 | 3 | creamDim |
| "+ n more" | Della | 14 | | cream, short halo |
| card hour / minutes | Della 17 / News 11 | | | cream / creamDim, short halo |
| card name | News | 13.5 / 16 | | cream, short halo |
| Next up "Free for …" | Della | 34 | | cream |
| Next up "then …" / "at … tomorrow" | News | 15 | | creamDim / creamFaint |
| Next up times / names / "tomorrow" | Della 19 / News 15.5 / Della 14 | | | cream / cream / creamFaint |
| notes | Courier Prime | 14 / 21 | | cream |
| popup date / weekday / month | Della | 68 / 38 / 18 | | umber / cream / creamDim |
| popup TOMORROW | Della, capitals | 12.5 | 3 | creamDim |
| popup status | News | 14 | | creamDim |
| popup sky hour / temperature | News 11 / Della 15 | | | creamDim / cream |
| popup strip hours | News | 10.5 | | creamFaint |
| popup start / end time | Della | 18 / 14 | | cream / creamFaint |
| popup names | News | 16.5 / 19 | | cream |
| popup detail | News, capitals | 11.5 | 1.5 | the thing's colour, lifted .5 |
| popup note, routines | News | 13.5 / 16, 13 / 16 | | creamFaint |
| following-day head / count | Della, capitals / Della | 13 / 14 | 3 / 0 | cream / creamFaint |

Della Respira has no `’ → ≈`, so those are set in News Cycle Regular only. None of the faces has `↻ ☃ ☐ ◇`; they come from the app's fallback face.

## 5. Layout

| region | outer rect (frame included) | interior |
|---|---|---|
| transom (keys) | 8, 4, 1492 × 40 (frame 6, rail 6) | 14–1494 × 10–38 |
| clock | 1516, 4, 396 × 140 (the `clock_frame` 9-slice) | 1523–1905 × 11–134 |
| task list | 8, 50, 272 × 1024 (frame 7, rail 12) | 15–273 × 57–1062 |
| calendar sash | 291, 50, 1214 × 1024 (frame 7, rail 12) | 298–1498 × 57–1062 |
| right light | 1516, 150, 396 × 924 (frame 7, rail 12) | 1523–1905 × 157–1062 |

Inside the calendar sash:

| band | rect |
|---|---|
| frieze head strip | 298, 57, 1200 × 18, then a 3 px line at y 75–78 |
| frieze lights | y 78–146; Wednesday from x 298, Thursday from x 900; the middle line is x 896–900 |
| line under the frieze | y 146–152 (6) |
| weekday band | y 152–174: 7 lights 168 × 22 at x = 298 + 172 c |
| line over the first week | y 174–178 (4) |
| panes | 168 × 180 at x = 298 + 172 c, y = 178 + 184 r, for c 0–6 and r 0–4 (the fifth row shows 148 px; it runs under the rail) |
| day lines (4 px) | x = 466 + 172 (c − 1) for c 1–6 (466, 638, 810, 982, 1154, 1326), y 174–1062 |
| week lines (4 px) | y = 174 + 184 r for r 1–4 (358, 542, 726, 910), x 298–1498 |

## 6. The transom: keys

- **Keys** are 28 px tall at y 10.
  - Width = the label's advance (Della 14.5, tracking 2.4, capitals) + 38, rounded.
  - A 4 px came follows each key.
  - In the mockup:

    | key | x | w |
    |---|---|---|
    | NEW TASK | 14 | 144 |
    | NEW EVENT | 162 | 164 |
    | PLANNER | 330 | 132 |
    | ARCHIVE | 466 | 128 |
    | SETTINGS | 598 | 137 |
    | QUIT | 1404 | 90 |

  - The came after SETTINGS is at 735–739.
- **Clear lights** (clear .08) fill 739–1400. Their 4 px bars stand on the calendar's day lines: 810, 982, 1154, 1326, plus 1400 before QUIT. Only lines more than 40 px from a key are kept.
- **Labels** are centred, b 33.5, cream, short halo.
- **States.**
  - Honey keys: `key_normal`, `key_hover`, `key_pressed`, and `key_active` for the mode that is on.
  - QUIT: `quit_normal`, `quit_hover`, `quit_pressed`.
  - All are 9-slices with insets 6, the frost under, the wisps over.

## 7. The clock

- `clock_frame` (64 × 64 9-slice, insets 26, 26, 29, 26) is drawn over 1516, 4, 396 × 140. It holds:
  - the sash;
  - the 9 px clear band;
  - the band lines at x 1532–1535 and 1893–1896, y 20–23 and 122–125;
  - four 13 px gold jewels centred on (1533.5, 21.5), (1894.5, 21.5), (1533.5, 123.5), (1894.5, 123.5);
  - the smoked centre 1535–1893 × 23–122.
- **Time** "20:15": Della 86, tracking −1, cream with halo, right edge at x 1715, b 109.2. Right-aligned so that the date stays put. In the mockup it is 168 px wide, starting at 1547.
- **Divider:** a came 3 px wide at x 1729–1732, y 23–122.
- **Weekday** "Wednesday": Della 27, cream, x 1743, b 69.0.
- **Date** "16 December 2026": Della 17, creamDim, x 1744, b 95.2.

## 8. The task list

1. **Head:** smoke .34, 15, 57, 258 × 38.
   - "TASKS" at x 28, b 85.1.
   - The count, Della 19 creamDim, right edge 259, b 86.4.
   - Line 4 at y 95–99.
2. **Rows** i = 0–15 at y<sub>i</sub> = 99 + 60 i. The glass is 56 px tall, with a 4 px line under each row except the last.
   - **Band:** 15–25 (10 px), opal in the slot colour (α .95, core .38).
   - **Divider:** came 3 at 25–28.
   - **Name piece:** 28–220 (192), smoke .34.
     - Name: News 16 on 19 px rows, at most 2 rows, x 38, wrap width 172, first b y<sub>i</sub> + 26.45, ellipsis on the second row.
   - **Chip divider:** came 3 at 220–223.
   - **Chip cell:** 223–273 (50 × 56).
     - **Due** ("3d", "18h"): `chip_due` + wisps; Della 20 umber, centred, b y<sub>i</sub> + 38.4.
     - **Overdue:** the frost, then `chip_overdue` + wisps; News Bold 12 cream, centred, b y<sub>i</sub> + 36.1.
     - **Estimate:** smoke .26; "≈ 4h" in News 15 creamDim, centred, b y<sub>i</sub> + 38.9.
     - **None:** smoke .26.
   - **Joints** r 3.2 at (26.5, y<sub>i</sub> + 58) and (221.5, y<sub>i</sub> + 58).
3. **After the last row:** a line at 1055–1059 and clear .08 at 1059–1062.

## 9. The calendar

### The weather frieze

- **Head strip:** "WEDNESDAY", Della 12 capitals tracking 3, cream, x 308, b 73.9. Then "today", Della 13 creamFaint, 8 px after the label, b 73.9. "THURSDAY" and "tomorrow" sit the same way from x 910.
- **Lights:** each day is 12 lights across 598 px (pitch 49.833).
  - x<sub>i</sub> = round(298 + 49.833 i) for Wednesday, round(900 + 49.833 i) for Thursday; w = x<sub>i+1</sub> − x<sub>i</sub>.
  - Lines 2 px at x<sub>i</sub> − 1, y 78–146.
- **In each light:**
  - hour: News 11.5, centred, b 97.5;
  - pictogram: `wx28` at (x + (w − 28)/2, 96);
  - temperature: Della 18, centred and shifted 2 px right for the "°", b 144.3.
- **States:**

  | hour | glass | hour ink | temperature ink | pictogram |
  |---|---|---|---|---|
  | future | clear .16 | creamDim | cream | full |
  | now | `jewel_gold` 9-slice over the light | umber, no halo | umber, no halo | full |
  | past (today before now) | smoke .30 | creamFaint | creamFaint | α .55 |

### The weekday band

- Seven lights, 168 × 22, smoke .30.
- Today's light is `jewel_gold`, with the name in umber.
- Name: Della 14 capitals, tracking 4, centred (+2), b 172.0.
- Lines: 4 px between the lights.

### A day (pane p: 168 × 180)

- **Jewel:** p.x, p.y, 30 × 24.
  - `jewel_cream` this month, `jewel_smoke` next month, `jewel_gold` today.
  - Number: Della 19, centred, b p.y + 23.4.
  - Came 3 on its right (x p.x+30–33, y p.y–p.y+24) and under it (y p.y+24–27).
- **Band field** (p.x+33–p.x+168, y p.y–p.y+24): clear .08 (today .04). It holds:
  - "TODAY" at x p.x+42, b p.y+19.4;
  - the month's name on the 1st at x p.x+42, b p.y+18.9;
  - the overflow plaque at its right end.
- **With items:**
  - The band line runs across the whole pane, y p.y+24–27.
  - **Slots** k = 0, 1, 2: top t<sub>k</sub> = p.y + 27 + 50 k. The glass is 47 tall, then a 3 px line across the pane (t<sub>k</sub>+47–t<sub>k</sub>+50).
  - Every card line sits at the same height in every day of a week.
  - **Stem:** came 3 at x p.x+30–33 from p.y+24 to the last card's bottom line.
  - **Below the last card:** clear .08 down to the pane's bottom.
- **Without items:** the jewel's two short cames only. The rest of the pane is one clear light: p.x+33…p.x+168 × p.y…p.y+27, and p.x…p.x+168 × p.y+27 to the bottom.
- **Card** in slot k:
  - **Time piece:** p.x, t<sub>k</sub>, 30 × 47, opal (own c·0.80, feed c·0.90; α .92, core .20).
    - Hour: Della 17, centred, b t<sub>k</sub> + 24.2.
    - Minutes: News 11 creamDim, centred, b t<sub>k</sub> + 39.8.
    - No time (an all-day feed item): a 9 × 9 square turned 45°, cream at α .9, centred in the piece.
  - **Name piece:** p.x+33, t<sub>k</sub>, 135 × 47.
    - The owner's own: opal c (α .86, core .30).
    - A feed's: reed.
    - The app's "◇ " prefix on feed names is dropped.
    - Name: News 13.5 on 16 px rows, at most 2 rows, x p.x+40, wrap width 123, first b t<sub>k</sub> + 19.9, ellipsis.
- **Overflow** (more than 3 items):
  - Text "+ n more" in Della 14 cream.
  - Plaque width m = round(text advance) + 16, glass at x p.x + 163 − m, y p.y + 3, m × 18.
  - Draw `plaque_more` (it includes its 2 px came) over (p.x + 161 − m, p.y + 1, m + 4, 22).
  - Text at x p.x + 171 − m, b p.y + 19.0.
- **Today:**
  - the gold jewel and TODAY;
  - every came inside the pane is gilt;
  - a gilt box of 4 px around the pane (p.x−4 … p.x+172, p.y−4 … p.y+184), with gilt joints r 4.2 at its corners.
- **Hovered day:**
  - its clear glass (band field and the rest) is **lit**;
  - a lit box of 4 px around the pane;
  - the popup replaces Next up and Notes.
- **Month edge:** a 6 px brass came along the line where the month ends. In the mockup, December 31 is a Thursday in row 2:
  - x 984–1498, y 541–547 (over Friday to Sunday);
  - x 984–990, y 541–731 (between Thursday and Friday);
  - x 298–990, y 725–731 (under Monday to Thursday).
  - In general it follows the pane edges between the two months, 1 px outside the 4 px lines.
- **Next month:** `jewel_smoke` and numerals 232,220,192.

## 10. The right light

### Next up

1. **Head strip** 1523, 157, 382 × 32, smoke .34.
   - "NEXT UP": x 1536, b 183.1.
   - "Wed 16 Dec · 20:15": Della 14 creamDim, right edge 1892, b 181.0.
   - Line 4 at 189–193.
2. **Free piece** 1523, 193, 382 × 94, clear .10. Free time is clear glass.
   - `roundel` at 1537, 212.
   - "Free for 9 h 44 min": x 1569, b 239.5.
   - "then Fixture plan with a block removed": x 1570, b 266.9.
   - "at 06:00 tomorrow": x 1570, b 284.9.
   - Line 4 at 287–291.
3. **Rows** k = 0–2 at y<sub>k</sub> = 291 + 40 k, 37 tall, then a line 3 at y<sub>k</sub>+37–40.
   - **Time cell:** 1523, 64 wide, smoke .40. Time: Della 19, x 1534, b y<sub>k</sub> + 29.4.
   - Came 3 at 1587–1590.
   - **Jewel strip:** 1590, 14 wide, opal in the thing's colour (α .94, core .35).
   - Came 3 at 1604–1607.
   - **Name piece:** 1607–1905, reed for a feed, smoke .32 otherwise.
     - Name: News 15.5, x 1618, b y<sub>k</sub> + 29.5, one line, ellipsis at 213 px.
     - "tomorrow": Della 14 creamFaint, right edge 1893, b y<sub>k</sub> + 26.

### Notes

- Line 7 at 408–415.
- Head strip 1523, 415, 382 × 32, "NOTES" at b 441.1, then line 4 at 447–451.
- Body 1523, 451, 382 × 611, smoke .38.
- Text: Courier Prime 14 on 21 px rows, cream, x 1537, wrap width 356, first b 477.6. Tabs are spaces, as today.

### The popup (it replaces Next up and Notes while a day is hovered)

1. **Heading.**
   - `jewel_cream` at 1523, 157, 94 × 92, plus wisps. "17": Della 68 umber, centred, b 238.9.
   - Came 4 at 1617–1621.
   - Smoke .36 at 1621, 157, 284 × 92:
     - "Thursday": Della 38, x 1637, b 207.7;
     - "December 2026": Della 18 creamDim, x 1638, b 234.3;
     - "TOMORROW" (the day's tag): right edge 1891, b 232.4.
   - Line 4 at 249–253.
2. **Status.** 1523, 253, 382 × 28, smoke .30. Text "6 things   ·   06:00 → 20:00   ·   1 due   ·   2 from feeds" (three spaces around each dot), News 14 creamDim, x 1535, b 277.6. Line 3 at 281–284.
3. **Sky.** Twelve lights at x<sub>i</sub> = round(1523 + 31.833 i), y 284, 68 tall, clear .16, with 2 px lines at x<sub>i</sub> − 1.
   - Hour: News 11 creamDim, centred, b 301.8.
   - Pictogram: `wx24` at (x + (w − 24)/2, 301).
   - Temperature: Della 15, centred (+1), b 345.1.
   - Line 4 at 352–356.
4. **The day as a strip of glass:** 1523, 356, 382 × 22, smoke .22. The scale is 382/1440 px per minute.
   - **Ticks:** 1 px, creamFaint at α .35, at the strip's bottom: 4 px tall at 3, 9, 15 and 21 h; 7 px tall at 6, 12 and 18 h.
   - **A long feed span** (the club's 08–20): reed α .50 over its length, a 5 px band of the feed's colour (opal α .95) along the strip's bottom, and a 2 px came at each end.
   - **Busy spans:** opal in the thing's colour (α .95, core .35), at least 5 px wide, with a 2 px came at each end.
   - **A due time:** a 4 px `jewel_gold` bar, full height.
   - Line 3 at 378–381.
   - Labels "06", "12" and "18": News 10.5 creamFaint, centred on their ticks, b 396.2.
5. **The list.**
   - Time column 1523, 381, 62 × 681, smoke .44. Stem came 3 at 1585–1588. Body 1588, 381, 317 × 681, smoke .40.
   - The first row's name starts at y 399. Each row:
     - **Name:** News 16.5 on 19 px rows, at most 2 rows, x 1609, wrap width 284, first b y + 16.7.
     - **Detail:** News 11.5, capitals, tracking 1.5, in lift(colour, .5), b y + h<sub>name</sub> + 17.4.
     - **Note** (the hovered day only): News 13.5 on 16 px rows, at most 2 rows, creamFaint, first b y + h<sub>name</sub> + 20 + 13.9.
     - **Start time:** Della 18, x 1534, b y + 20.3. **End time:** Della 14 creamFaint, x 1535, b y + 37.0.
     - **Station:** a 20 × 20 `stations` cell centred on (1586.5, y + 9), tint lift(colour, .12). Cells: square = plan, diamond = feed, notch = due, disc = event.
     - Row height = max(text height, 36 if it has an end, else 22). Rows are 13 px apart on the hovered day and 11 px apart on the following days.
   - **Routines:** "↻  name time  ·  name time", News 13 on 16 px rows creamFaint, x 1609, at most 2 rows, then 14 px.
   - **Following days.** For each:
     - line 4;
     - head 26 px, smoke .42: "FRIDAY 18" in Della 13 capitals, tracking 3, x 1536; the count in Della 14 creamFaint, right edge 1892;
     - line 3;
     - rows without notes.
   - Stop before a row would pass y 1062.

## 11. Pictograms

- `wx28` is used in the frieze and `wx24` in the popup's sky. Each is one row, in the manifest's order: 01d, 01n, 02d, 02n, 03d, 03n, 04, 15, 46, 09, 10, 47, 48, 49, 13, 50, 40d, 40n, 05d, 05n, 41d, 41n, 44d, 44n, 45d, 45n, 22, 11.
- They are leaded: glass shapes with a dark came outline (1.6 px at 32 px scale).
  - **Light:** a pale cloud and 2 short marks.
  - **Normal:** a grey cloud and 3 marks.
  - **Heavy:** a slate cloud and 4 long marks.
  - **Marks:** rain is blue slivers, snow is white flakes, sleet alternates the two.
  - **Showers** put the sun or the moon behind the cloud.
  - **Thunder** is a gold bolt.
- Past hours draw them at α .55.

## 12. Parts (assets/manifest.json)

| part | size | kind | insets / grid |
|---|---|---|---|
| `key_normal`, `key_hover`, `key_pressed`, `key_active` | 48 × 28 | 9slice | 6, 6, 6, 6 |
| `quit_normal`, `quit_hover`, `quit_pressed` | 48 × 28 | 9slice | 6, 6, 6, 6 |
| `jewel_cream`, `jewel_smoke`, `jewel_gold` | 30 × 24 | 9slice | 6, 6, 6, 6 |
| `chip_due`, `chip_overdue` | 24 × 24 | 9slice | 6, 6, 6, 6 |
| `plaque_more` | 28 × 22 | 9slice | 6, 8, 6, 8 |
| `clock_frame` | 64 × 64 | 9slice | 26, 26, 29, 26 |
| `roundel` | 20 × 20 | sprite | 20 × 20 |
| `stations` | 80 × 20 | sprite | 20 × 20: plan, feed, due, event |
| `wx28`, `wx24` | 784 × 28, 672 × 24 | sprite | 28 or 24 square, 28 skies |
| `came_{brass,gilt,lit}_{h,v}` | 1 × 16 / 16 × 1 | sprite, stretched | |
| `joints` | 36 × 12 | sprite | 12 × 12: brass, gilt, lit |
| `opal_core` | 64 × 64 | sprite, stretched | |
| `opal_edge` | 24 × 24 | 9slice | 10, 10, 10, 10 |
| `tile_drawn`, `tile_wisps` | 256 × 256 | tile | |
| `tile_reed` | 6 × 8 | tile | |
| `tile_hammer` | 128 × 128 | tile | |

Painted, with no part: the clear, smoke, reed and opal fills and gradients, the came strips' placement, the lettering and the hover box.

## 13. Brightness of the reference

Mean luma, 0–255:

| backdrop | whole screen, rest / popup | calendar | task list | right light, rest / popup |
|---|---|---|---|---|
| photo | 56 / 57 | 57 | 58 | 40 / 47 |
| stand-in | 74 / 74 | 76 | 71 | 62 / 66 |

The brightest 32-px block is 192–199: the cream due chip and the popup's date jewel. Under 3.4 % of pixels pass 170.

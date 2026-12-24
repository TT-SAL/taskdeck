# BEVEL DELUXE: three calendars (Kai)

The cards are built from the same craft as BEVEL's windows: the two-pixel lilac-silver bevel, raised against sunken, plum-to-orchid title strips, Silkscreen at 8 and 16 px, Andika for reading, crisp 1 px detail, and the photograph through 20 % bodies.

- **Colour is an accent, never a fill.** It sits in a strip, an icon or a control, as each version below describes.
- **All five weeks show.**
- **Only the calendar area changes.** Every screen is the build's own screenshot (`ident/bevel/rest.png`, and `popup.png` for the hover) with the calendar area (x 264–1484) replaced. The top bar, clock plate, Tasks, Weather, Notes and Next up are the build's pixels.
- **The test board throughout:** long names; six things on Thursday 17; feeds in their own colours; an all-day holiday on Monday 21; deadlines; events; the turn to January.

## V1 · WINDOWS — every thing is a small window (`v1-rest.png`, `v1-cards.png`, `v1-popup.png`)

The calendar becomes a desktop of small windows, the same object as Tasks, Weather and Notes in miniature.

- **The day** is the built sunken well, 160 × 194 on a 170 × 202 pitch from (272, 60). The fifth week ends at y 1062.
  - The date is Silkscreen 16, white, at the top-left.
  - Today has the orchid well, and its date sits on the active title strip.
  - Next month is dimmed to 55 %, with "1 JAN" on the first day.
- **A thing is a window.** Its parts:
  - **Frame (`miniwin`):** a 3 px frame with the outline, a 1 px bevel and 1 px of lilac-silver.
  - **Title strip:** 12 px, carrying the colour, the time (Silkscreen 8) and the kind:
    - a glyph: block for a plan, flag for a deadline, disc for an event;
    - "DUE" at the right for a deadline.
  - **Body:** see-through, lilac at 20 % like the big windows, with a dark top line. The name is Andika 12.5 on 13.5 px rows. The window is one or two lines tall, to fit its name.
- **Feeds are background windows.**
  - Their strip is BEVEL's *inactive* grey, and the feed's own colour is the window's icon.
  - The daily stand-up and the club stop painting every day orange and green.
- **All-day** things are **rolled-up windows**: the strip only, the name in it (Andika Bold 12), a sun glyph at the right.
- **Events** carry BEVEL's own active gradient, plum to orchid.
- **Overflow is minimised windows.**
  - Windows go in time order while they fit. The rest sit on the day's little taskbar as raised 22 × 16 buttons, each with its glyph in its colour, then "+n".
  - Thu 17 shows three windows and three minimised: a plan, a deadline, an event.
- **Hover** is the built raised cell. The popup is as built.
- **Cost:**
  - Twelve new parts: `miniwin`, seven `strip_*`, `glyphs8`, `feedicons`, `minbtn`, `glyphs8c`.
  - Reused: `cell`, `cell_today`, `cell_hover`, `title_active`.
  - Code: the skin draws each day whole (as LEADLIGHT does), with the time-order fitting rule. The body tint is one painted rect with two 1 px lines.

## V2 · KEYS — every day is a raised key (`v2-rest.png`, `v2-cards.png`)

The calendar becomes a bank of keys, as buttony as the top bar, and raised against sunken carries it.

- **The day** is a raised, see-through key (`daykey`): an outline, a two-pixel bevel, and a lilac face at 16 %, a shade lighter at the top.
  - 162 × 195 on a 170 × 201 pitch from (272, 64); the fifth week ends at y 1063.
  - The weekday heading is a row of the same keys; today's is lit.
- **A thing** is a slot sunk into the key: a dark inset with a light lower edge, 36 px on a 40 px pitch.
  - On the left, a **16 px pixel icon** carries the colour: a block on a page for a plan, an hourglass for a deadline, a calendar page with a coloured head for an event, two pages with a diamond for a feed, a pennant for all day.
  - Then the time in Space Mono 11 (pink for a deadline) and the name in Andika 12.5, on two lines.
- **States:**
  - **Today:** the key lit, with an orchid rim inside its bevel and an orchid face.
  - **Hover:** the key **pressed in**. The bevel inverts and the contents move 1 px down and right.
  - **Next month:** disabled keys with etched, greyed legends, the era's disabled text.
- **Overflow:** up to four slots. Beyond that, three plus a raised "+n more" key in Fixedsys, the top bar's face. Thu 17 shows three plus "+3 more".
- **Cost:**
  - Six new parts: `daykey`, `daykey_today`, `daykey_pressed`, `daykey_off`, `minikey`, `icons16`.
  - Code: each day drawn whole; the slots are painted rects with two 1 px lines; the 1 px pressed offset.

## V3 · DIALOG — the calendar is a window (`v3-rest.png`, `v3-cards.png`)

The calendar becomes what everything else on the screen already is: a BEVEL window, with each day an etched group box.

- **The window:**
  - BEVEL's frame and active title strip, a calendar icon, "DECEMBER 2026" in Silkscreen 16 and "week 51 · 16 December".
  - Previous and next month controls where the other windows have fold, pin and close.
  - Its body is the windows' see-through lilac. Window: 268, 28, 1192 × 1040.
- **The day** is an etched group box (dark line over light), 162 × 186 on a 168 × 194 pitch from (277, 92). The last week ends at y 1054, inside the frame.
  - The date breaks the box's top line, as a group box's label does.
  - Today is etched in orchid, with its date on the active strip.
  - The next month's labels are disabled.
- **A thing** is a check control, colour inside it, followed by the time (Space Mono 11) and the name (Andika 12.5, two lines):
  - a sunken checkbox filled with its colour for a task or plan;
  - the same with a "!" for a deadline, its time in pink with "due";
  - a radio button for an event;
  - a hollow diamond rimmed in its colour for a feed (the app's ◇, made a control).
  - All day is the diamond with the name in Andika Bold and "all day".
  - Rows are divided by the same etched lines as the Tasks window.
- **Overflow:** up to four rows. Beyond that, three plus a "More (n)…" push button, the top bar's button.
- **Hover** raises the box.
- **Cost:**
  - Eight new parts: `calicon`, `navcontrols`, `groupbox`, `groupbox_today`, `groupbox_hover`, `etch_h`, `etch_h_today`, `checks`.
  - Reused: `frame`, `title_active`, `button_normal`.
  - Code: a window around the calendar, from the chrome the other windows already use; the box's top line drawn either side of its label.

## Side by side

| | V1 WINDOWS | V2 KEYS | V3 DIALOG |
|---|---|---|---|
| the day is | a sunken well, as built | a raised key | an etched group box in a calendar window |
| a thing is | a small window | a sunken slot | a check control and its text |
| colour lives in | the window's 12 px title strip | a 16 px pixel icon | the control (13 px) |
| feeds | inactive grey windows, their colour as the icon | the two-page icon in their colour | a hollow diamond in their colour |
| name | Andika 12.5, 1–2 lines | Andika 12.5, 2 lines after the time | Andika 12.5, 2 lines |
| Thu 17 (6 things) | 3 windows + 3 minimised | 3 + "+3 more" | 3 + "More (3)…" |
| hover | the built raised cell | the key pressed in | the box raised |
| new parts | 12 | 6 | 8 |
| whole screen, mean luma | **56.2** (as built 56.3) | 61.1 | 67.8 |

## My pick: V1 · WINDOWS

- **The cards are designed now, out of the parts you love.** A thing gets a frame, a title strip and a see-through body, exactly what makes Tasks, Weather and Notes "buttery". So the calendar pops the same way, and it is no longer a different language in the middle.
- **It answers "opaque colours" head-on.** The colour shrinks to a 12 px title strip, the way a window's title carries its colour, and the names sit on the same see-through lilac as the windows.
- **Feeds as background windows** quiet the week: the daily stand-up and the club go grey, with only their icon in their colour.
- **The metaphor carries the hard cases.**
  - Overflow is minimised windows on the day's taskbar, still showing their colours.
  - All-day is a rolled-up window.
- **It stays as calm as the build:** whole screen 56.2 against 56.3 as built.

**Runner-up: V3** if you want the calendar itself to become a window. It is the most coherent with the rest of the screen, though brighter (67.8) and lighter on chrome per thing. V1's small windows could also live inside V3's frame, as child windows in a parent.

**V2** if you want the calendar as buttony as the top bar.

## Brightness

Mean luma on the photograph, 0–255. The same figures are in `brightness.md`.

| | whole screen | calendar (x 266–1484, y 25–1080) | first week (y 56–258) | brightest 40×40 in the calendar |
|---|---|---|---|---|
| the photo alone | 41.4 | 42.5 | 63.1 | 84 |
| as built | 56.3 | 47.8 | 73.7 | 107 |
| V1 WINDOWS | 56.2 | 47.6 | 80.6 | 119 |
| V2 KEYS | 61.1 | 55.5 | 76.7 | 108 |
| V3 DIALOG | 67.8 | 66.3 | 86.3 | 120 |
| V1 popup | 55.6 | 48.1 | 83.0 | 119 |

- All three sit within 45–90, and nothing large passes 170: under 2 % of the calendar's pixels do.
- The brightest 40 px blocks are small title strips, as bright as the windows' own:
  - today's date on the active strip (V1 at 119, V2 at 108);
  - the orchid end of the calendar window's title strip (V3 at 120).
- V3 is the brightest because its whole calendar sits under one lilac window body.

## New parts

The parts are in `assets/new/`, with entries in Ines's format in `assets/new/manifest-additions.json`:
- Insets are [top, right, bottom, left].
- Sprite sheets have one column per colour, in this order: sev0, sev1, sev2, sev3, sev4, event, team, club, holidays.
- They come pre-coloured, so the app does no tinting. They use the owner's scheme; sev0 is lifted to a slate so it reads on the dark.

| part | size | kind | insets / grid | version |
|---|---|---|---|---|
| `miniwin` | 16×16 | 9slice | 3,3,3,3 | V1 |
| `strip_sev0` … `strip_sev4`, `strip_event`, `strip_feed` | 24×12 | 9slice | 0,6,0,6 | V1 |
| `glyphs8` | 40×8 | sprite | 8×8: plan, due, event, feed, allday | V1 |
| `feedicons` | 24×8 | sprite | 8×8: team, club, holidays | V1 |
| `minbtn` | 22×16 | 9slice | 3,3,3,3 | V1 |
| `glyphs8c` | 72×40 | sprite | 8×8; rows = kinds, columns = colours | V1 |
| `daykey`, `daykey_today`, `daykey_pressed`, `daykey_off` | 24×24 | 9slice | 5,5,5,5 | V2 |
| `minikey` | 22×16 | 9slice | 3,3,3,3 | V2 |
| `icons16` | 144×80 | sprite | 16×16; rows: plan, due, event, feed, allday; columns = colours | V2 |
| `calicon` | 16×16 | sprite | | V3 |
| `navcontrols` | 36×48 | sprite | 18×16; prev, next; rows: normal, hover, pressed | V3 |
| `groupbox`, `groupbox_today` | 16×16 | 9slice | 4,4,4,4 (no top line) | V3 |
| `etch_h`, `etch_h_today` | 1×2 | sprite, stretched along x | | V3 |
| `groupbox_hover` | 16×16 | 9slice | 3,3,3,3 | V3 |
| `checks` | 117×52 | sprite | 13×13; rows: check, due, radio, diamond; columns = colours | V3 |

## Files

Everything is in `SCRATCH/kai/out3/`:

- **Screens:** `v1-rest.png`, `v2-rest.png`, `v3-rest.png`, and `v1-popup.png` (Thu 17 hovered, the build's popup).
- **Card sheets:** `v1-cards.png`, `v2-cards.png`, `v3-cards.png`. Each shows two weeks at 1:1, then Wed 16, Thu 17 and Mon 21 at 3×.
- **Parts:** `assets/new/*.png` and `assets/new/manifest-additions.json`.
- **Brightness:** `brightness.md`.
- **Sources** (`src/`):
  - `parts.py`: the parts;
  - `cal.js`, `cal.html` and `render.js`: the screens;
  - `sheets.py`: the sheets and the brightness figures.

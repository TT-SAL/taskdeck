# PLATFORM · skin sheet (short)

## Brightness

Mean luma, 0–255, measured on the renders.

| | backdrop | whole screen | a panel (notes) | a sign band | the board's cells | brightest 64×64 | brightest 128×128 |
|---|---|---|---|---|---|---|---|
| backdrop alone | photo | 41 | 32 | – | 33 | – | – |
| **PLATFORM at rest** | photo | **58** | 60 | 34 | 48 | 127 | 106 |
| **PLATFORM with the popup** | photo | **55** | | | | | |
| backdrop alone | stand-in | 72 | 61 | – | 63 | – | – |
| **PLATFORM at rest** | stand-in | **84** | 85 | 40 | 76 | 143 | 133 |
| **PLATFORM with the popup** | stand-in | **79** | | | | | |

**Inside 45–90 on both backdrops.** The only things above 170 are the small solid signs: the 30 px white platform plates (a 32×32 window on one measures 204), the keys and the clock's figures. Nothing 64 px or larger exceeds 143.

## The parts

| part | look | how it would be made |
|---|---|---|
| **backdrop** | the build's own pass | — |
| **glass pane** (tasks, clock, weather, notes, popup) | white at 5 %, radius 6, a 1 px light edge top-left and a dark edge bottom-right, a 1 px outline at α90; the popup adds a dark backing at α92 | painted (rect plus strokes) |
| **standoffs** | 10 px stainless discs at each pane's corners | a sprite (10×10) |
| **sign band** | rgba(22,28,34,.86), 28 px, radius 4, the title in Barlow SemiBold 16, a pictogram (18 px, 2 px strokes), a note on the right | painted, plus pictogram sprites |
| **top bar** | rgba(16,20,24,.50); keys are sign plates 19 px tall with a pictogram and a word (Barlow SemiBold 13) | painted, or a 9-slice per state |
| **key states** | normal (dark); hover (lighter); pressed (sunk 1 px, inner shadow); active (inverted white); Quit (red #C8343A) | painted, or a 9-slice per state |
| **clock** | a glass dial (84 px) with 60 ticks, white hands with a dark edge and a yellow centre; "20:15" in Barlow SemiBold 50; weekday 22, date 16, week 13 | painted: an analog clock painter |
| **Next up** | an LED box: rgba(12,14,16,.58), a steel rim, standoffs. DotGothic16 amber (255,178,62) with an LED glow: "FREE 9H 44M" at 32 px, then three numbered rows with bullets and "TMRW" | painted, plus the glow as text stamps |
| **weekday band** | white at 7 % across the board; labels in Barlow SemiBold 13, letter-spaced 1.5; today in yellow with a ▼ | painted |
| **day cell** | glass white at 5 % (hovered 13 %, with a 1.5 px white ring), radius 6; today has a 3 px yellow top rule | painted |
| **platform plate** | 30×30, #E9EDF0 (today yellow #F2C230), the number in Barlow SemiBold 19, #1B2026 | painted |
| **stations (cards)** | a bullet (11–12 px: ● ■ ○ in the line colour with a 1.5 px white ring) on a 2 px line at white α87. Time in Barlow SC SemiBold 13, name in Barlow SC Medium 13, white, up to 3 lines of 15 px in 122 px. A DUE plate (10 px, the line colour on white). A "+N more ›" plate (white α46). | painted: the new card anatomy |
| **all-day notice** | a band beside the plate, the feed colour at α107 with a 1 px edge; the name in Barlow SC SemiBold 13 | painted |
| **task row** | an 18 px bullet with its slot's numeral, the name in Barlow Medium 15 on 2 lines, a 1 px white α31 rule. Due chips on rgba(22,28,34,.88); estimates outlined white α153; overdue red | painted |
| **weather slot** | 61×64, white α15, radius 4; the hour (Barlow SC SemiBold 13), a white pictogram (the app's icons as silhouettes, 26 px), the temperature (Barlow SemiBold 16). Now: a 2 px yellow ring and a yellow hour | painted, plus icon silhouettes |
| **notes** | a frosted field, white α18 with a 1 px edge; Fixedsys 16 white, with the halo; a 2 px white cursor | painted |
| **popup (timetable)** | a glass pane with a dark backing and the sign "Timetable · Thursday 17 December". The date is a 52 px platform plate. The metro list is as built, in these line colours, with a white line at α102 and white pictograms | painted, with the list's inks re-mapped |
| **dialogs and Settings** | sign-plate buttons; text fields as frosted fields with a white caret; checkboxes as 14 px plates that fill green when on; windows as glass panes with a sign band | egui `Visuals` and painted |

## What the skin system would need, and doesn't have

1. **A per-skin card palette:** slot 0–5 → a line colour, plus a rule for feeds: keep the hue and set the tone, drawn hollow.
2. **A new card anatomy:** a day as a list of stations (bullet, line, time, wrapping name), a platform plate, an all-day notice band and an overflow plate, instead of three fixed cards with a fold and two numbers. This is the big one, and it is what makes the design whole.
3. **Bullet shapes by kind:** circle, square or ring, with a numeral in the task list.
4. **A layout per skin:** the right column's order and sizes (clock, Next up, weather, notes) and the popup's rect.
5. **An analog clock painter:** ticks, hands and a centre.
6. **Text glow,** for the LEDs: stamped text in amber.
7. **Pictograms** for keys and signs, as a sprite or as paths.
8. **Icon silhouettes,** baked once to white masks.
9. **Standoffs** as a small sprite at each pane's corners.

Nothing here needs blur, gradients, cut corners or tiled textures.

# CONSOLE · skin sheet (short)

## Brightness

Mean luma, 0–255, measured on the renders.

| | backdrop | whole screen | a module (notes) | a module header | the board's cells | brightest 64×64 | brightest 128×128 |
|---|---|---|---|---|---|---|---|
| backdrop alone | photo | **41** | 32 | – | 33 | – | – |
| backdrop alone | stand-in | **72** | 61 | – | 63 | – | – |
| CONSOLE teal, rest | photo | **54** | 41 | 44 | 42 | 109 | 97 |
| CONSOLE teal, popup | photo | **53** | – | – | 42 | 119 | 97 |
| CONSOLE teal, rest | stand-in | **77** | 63 | 76 | 67 | 125 | 115 |
| CONSOLE teal, popup | stand-in | **75** | – | – | 67 | 135 | 121 |
| CONSOLE amber, rest | photo | **53** | 39 | 43 | 40 | 111 | 96 |

**Every screen is inside 45–90, and no 64 px area is above 135.** It is calmer than PLATFORM (no white plates) and never dark: the screens add only a faint cast to the picture.

## The parts

| part | look | how it would be made |
|---|---|---|
| **backdrop** | the build's own pass | — |
| **module** (tasks, clock, Next up, weather, notes, popup) | a tint of α0.18, clipped to the cut corners. A 1.5 px rule at α224 with the top-right corner cut 14 and the bottom-left 8, and a peach stroke on the cut. A 12×12 dot grid at α0.2. Next up and the popup add a dark backing at α77 and α87. | a 9-slice for the frame (as round 7's `frame.png`), painted tint, tiled dots |
| **module header** | the name in Khand SemiBold 19 capitals; a code in Share Tech Mono 10 at α153; a value on the right (13); a 36×16 hatched block (peach when active); a 2 px rule underneath | painted, plus a hatch tile |
| **top bar** | a tint of α107 and a rule. Keys are lit push-button legends, 19 px with a 5 px cut corner: a dark face, a pictogram and a label in Khand SemiBold 15 capitals with a faint teal light. **Active** is lit peach; **hover** is the teal face; **pressed** sinks with an inner shadow; **Quit** is coral. | a 4-state sprite, plus round 8's pictograms |
| **clock** | a 76 px vector dial: ticks, a ring at α64, teal hands and a peach centre square. "20:15" in 28×46 segment digits. Weekday in Khand 23; date in Share Tech Mono 15; "WK 51 · DAY 84%" at 11. | painted (a dial painter), plus a digit sprite |
| **Next up** | "T−" in Khand 28 peach, then "09:44" in segment digits. "FREE, THEN" over "06:00 TOMORROW". A 12-lamp bar of the hours until the next thing, 10 lit in peach. Three numbered rows (01–03): time in Khand 17, a bullet, the name in Khand Medium 16, a "TMRW" chip. | painted, plus a digit sprite |
| **weekday band** | a 2 px rule; MON…SUN in Khand SemiBold 17, spaced 1.2; D1…D7 codes; today in peach with a ▼ | painted |
| **day cell** | the cut frame (corner 12), with a tint of α36 and a rule at α87 (1.5 px at α217 on today, α242 hovered). A corner tab, peach on today and hover. Hatching at α64 when hovered. | painted: a polygon plus a hatch tile |
| **date plate** | 34×28, the corner cut 7, teal at α224 (peach today), the number in Khand SemiBold 22. A TODAY chip on today. | painted |
| **stations (the cards)** | Bullets of 11–12 px: ● or ■ in the slot colour with a dark ring, ○ for a feed. They sit on a 2 px line at α128. The time is Khand SemiBold 14, the name Khand Medium 14, white, up to 3 lines of 15 px in 122 px. **DUE** is a 10 px chip in the slot colour. **+N MORE ›** is an outlined cut-corner chip. **A notice** is a hatched band in the feed's colour. | painted: the new card anatomy |
| **job queue** | a 19 px bullet with the slot's numeral; J01… codes; names in Khand Medium 17 on 2 lines; 3 px hatched dividers. Chips are cut-corner: due in peach, estimates outlined, overdue coral. | painted |
| **weather slot** | 62×62 with the corner cut 7, a rule at α77 (the slot for now in peach). One centre line: the hour in Share Tech Mono 11, the icon at 26 px tinted teal, the temperature in 10×16 segment digits with a "°". The day header has its range in peach and a 24-tick scale. | painted, plus a digit sprite and tinted icons |
| **notes (log)** | line numbers 001…019 in a 40 px margin with a rule; Fixedsys 16 in the text colour; a peach block cursor | painted |
| **popup (timetable)** | the active module (a peach header): "TIMETABLE · THU 17 DEC" with DAY-17. A 56×48 cut plate holds "17". The metro list is as built, re-inked: the line at α140, the slot colours, icons tinted teal. | painted, with the list's inks re-mapped |
| **dialogs and Settings** | Buttons are the lit keys. Text fields are cut-corner screens with a rule and a peach caret. Checkboxes are 12 px cut squares, filled peach when on. Windows are modules. | egui `Visuals` and painted |

## What the skin system would need, and doesn't have

1. **A per-skin card palette:** slots 0–5 → colours, a rule for feeds (their hue at the palette's tone, drawn hollow), and **colourways**: teal or amber as a second palette on the same parts.
2. **The new card anatomy:** the day as a line diagram (plate, notice band, stations, overflow chip). This is the same need as PLATFORM, so building one gives both.
3. **Corner cuts:** a per-corner 45° cut for modules, cells, plates, chips, keys and slots.
4. **Tiled, tinted textures** for the dot grid and the hatching.
5. **Digits from a sprite sheet:** the clock, the T-minus and the temperatures.
6. **A per-skin layout:** PLATFORM's right-column order and the popup's rect.
7. **A dial painter** for the clock.
8. **Bullet shapes by kind,** plus the numeral in the queue.

**What it does not need:** blur, glows, gradients and large images.

**Shared with PLATFORM:** items 1, 2, 6 and 8 are the same needs, so building one of the two designs makes the other mostly a matter of parts.

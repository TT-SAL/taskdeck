# Skin sheet · HUD BEZEL

A game launcher's titanium bezels:
- chamfered corners and angled title tabs;
- safety orange accents and hazard ticks;
- hex grilles and stencil-cut segment digits.

It is the sharpest and boxiest of the three.

**Assets.** All in `assets/hud/`. The 9-slice insets are top, right, bottom, left.

| # | part | how it's made | numbers |
|---|---|---|---|
| 1 | **backdrop** | the build's own pass, **plus `hex.png`** (18×31 alpha tile) | The hex tile is laid under the board at α13: 272..1464 × 26..1080. |
| 2 | **top bar: strip** | painted | rgba(20,22,26,.42); a 1 px orange α115 line under it |
| 2 | **buttons** | `buttons.png`, 44×88: four rows of 44×22, 9-slice **6 8 6 8** | Chamfered 5 px: a titanium face (66,71,79) with a vertical sheen and a 2 px orange underline (α110; full on hover and active). Pressed is darker and inverted. Labels in Fixedsys 16, #f4f1ff. |
| 2 | **Quit** | `quit.png`, with a red underline | — |
| 3 | **clock plate** | `clockplate.png`, 64×64, 9-slice **16 16 16 16** (dark chamfered plate, titanium band, an orange tick) | A hex patch at α41, "SYS OK" in Russo One 14 orange. |
| 3 | **time** | `digits_big.png`, 336×46 | stencil-cut orange segments (255,140,62), skewed, unlit segments at α26 |
| 3 | **date** | painted | weekday in **Russo One 18**, white, with a 1 px black shadow; date in Fixedsys 16, orange |
| 4 | **window frame** | `frame.png`, 48×48, 9-slice **12 12 12 12** | a 4 px titanium band, chamfered 9, with orange accents along the corner cuts |
| 4 | **title strip** | `title_active.png` and `title_inactive.png`, 128×26, 9-slice **0 4 0 104** | The angled tab (0..100) holds the title and stretches with it. The rail beyond carries hazard ticks. Title in **Russo One 14**, #f2f4f7; white when active. |
| 4 | **controls** | `controls.png`, 42×28 | a chevron (fold), a diamond (pin) and an ×; grey when inactive, orange when active |
| 4 | **body tint** | painted | rgba(14,16,20,.22), chamfered 9 (a convex polygon), plus the hex tile at α15. **No blur.** |
| 5 | **task rows** | painted | No ground. A rule in orange α36. **The urgency bar** is a 5×37 slanted bar in the light hue. Names in **Quantico 15**, rgb(236,240,245), with the halo. Chips in Space Mono 12, orange; overdue in red. |
| 6 | **weekday header** | painted | Russo One 15, #c9ced6; today in orange |
| 6 | **cell frames** | painted (convex polygon) | **Chamfered bays** (10 px cuts): fill rgba(14,16,20,.22), a 1 pt edge rgba(176,182,190,.36). Orange 2 px ticks sit on the top-left and bottom-right cuts. **Today:** a 1.5 pt orange edge at α204. **Hover:** an orange edge at α242, fill orange α26, an 8 px glow. |
| 6 | **cards** | painted | Flat: the hue at α77. Outline 1 pt in the light hue at α235. **Bent edge:** the light hue at α224. **An orange corner tick** (2 pt, 8 px) at the card's bottom-left. Text white with the card-shade halo. Numbers as built. |
| 6 | **hour tags** | painted | chamfered 3 px, rgba(16,18,22,.85), Space Mono 10 orange |
| 6 | **under the cells** | the hex tile | — |
| 7 | **weather slot** | painted, plus `digits_small.png` (white stencil segments) | 94×68, chamfered 6. Hour, icon and temperature on one centre line. Icons in their own colours, saturation 75 %. The now slot is orange. |
| 8 | **notes** | painted | Fixedsys 16 white; cursor orange; heading "Notes" in the tab |
| 9 | **Next up** | painted | "Free for 9 h 44 min" in Quantico 22, then "then 06:00 tomorrow · …" in Space Mono 12 orange. **A 24-segment bar** of slanted 13×6 segments: one per half hour until the next thing (20 lit = 9 h 44 rounded up). Then three rows. |
| 10 | **popup** | window chrome (active) | The tab reads "Thursday 17 December"; "17" comes from the digit sprite. The metro line is orange α153 with a glow. |
| 11 | **dialogs and Settings** | egui `Visuals` | Chamfered buttons from `buttons.png`. Text fields: chamfered, rgba(14,16,20,.6), a 1 px titanium edge, an orange focus edge. Checkboxes are a 12 px diamond, orange-filled when on. |
| 12 | **fonts** | SIL OFL, static, from google/fonts | **Russo One** `ofl/russoone/RussoOne-Regular.ttf`: titles 14, weekdays 15, the clock's weekday 18. **Quantico** `ofl/quantico/Quantico-Regular.ttf`: names 15, cards 11.5, headline 22. Fixedsys, Space Mono and Anton as in the app. |

**What does not fit the parts:**
- **Chamfered corners.** The skin system needs a corner style, `round(r)` or `chamfer(c)`. It applies to cells, slots, pills, bodies and the task bars, all drawn as convex polygons.
- **The hex tile.** The backdrop part needs an overlay texture with a rect.

# Skin sheet · HI-FI STACK

Brushed-aluminium hi-fi separates:
- each window is a component with rack ears and slotted screws;
- teal VFD readouts and amber indicator LEDs;
- a backlit VU meter in Next up.

**Assets.** All in `assets/hifi/`. The 9-slice insets are top, right, bottom, left, in px.

| # | part | how it's made | numbers |
|---|---|---|---|
| 1 | **backdrop** | the build's own pass: the photo at its brightness and blur (28 %, σ 6.6) | no overlay texture |
| 2 | **top bar: strip** | painted | 0..24 full width, rgba(40,42,46,.38); a 1 px rgba(220,224,230,.35) line under it |
| 2 | **buttons** | `buttons.png`, sprite sheet 44×88: four rows of 44×22, in the order normal, hover, pressed, active. Each is a 9-slice with insets **6 10 6 10**. | 22 px tall, 6 px apart. Labels in Fixedsys 16, #1c1f23, with a 1 px white α115 highlight below. Pressed and active move the label down 1 px. Active lights the amber LED. |
| 2 | **Quit** | `quit.png`, same layout: oxblood brushed caps with a red LED | label #fff1ee |
| 3 | **clock plate** | `clockplate.png`, 64×64, 9-slice **14 14 14 14** (brushed bezel, smoked VFD window, four screws) | 1485,0 → 1907,64 |
| 3 | **time** | `digits_big.png`, sprite sheet 336×46: 12 cells of 28×46, the characters `0123456789: ` | teal VFD (86,240,212), unlit segments α26, glow baked in |
| 3 | **date** | painted | weekday in Michroma 12 px, teal with a glow; date in Fixedsys 16 at α230. AM and PM lamps (6 px; the amber one is lit). |
| 4 | **window frame** | `frame.png`, 48×48, 9-slice **8 8 8 8**: a 5 px brushed band, rounded 6, with a 1 px highlight, shade and dark outline | — |
| 4 | **title strip** | `title_active.png` and `title_inactive.png`, 96×26, 9-slice **0 18 0 18** (rack ears with screws, an engraved line) | 26 px tall, at 5,5 inside the frame. Title in Michroma 10 px capitals, #1d2024, letter-spaced 1.6, with a white α115 emboss. |
| 4 | **controls** | `controls.png`, 42×28: columns fold (a knurled knob), pin (a LED), close (a square key); row 0 inactive, row 1 active | 14×14, 2 px apart, right-aligned in the strip |
| 4 | **body tint** | painted | rgba(22,24,28,.20), radius 6. **No blur.** |
| 5 | **task rows** | painted | No ground of their own: the body tint shows. A rule rgba(220,224,230,.16) between rows. A round LED in the item's hue (8 px). Names in **Electrolize 15 px**, rgb(236,240,244), with Strong's halo. Chips in Space Mono 12, VFD teal with a glow; estimates in teal at 70 %; overdue in (255,96,80). |
| 6 | **weekday header** | painted | Michroma 13 px, #d6dadf, letter-spaced 1.2; today in amber (255,172,64) with a glow |
| 6 | **cell frames** (the skin's own) | painted | Rack slots, radius 4: fill rgba(10,12,14,.22), a 1 pt edge rgba(214,218,224,.32), a white α51 lip line on top and a black α115 line underneath. Four 1.9 px screws, the same sprite as the controls. **Today:** a 1.5 pt amber rim. **Hover:** a teal VFD backlight, rgba(86,240,212,.10), with a 1.5 pt teal edge at α217 and an 8 px glow. |
| 6 | **cards** | painted (mesh) | Anodised badge: a vertical gradient from the hue lifted 12 % toward white at α128 to the hue at α87. Outline 1 pt rgba(206,210,216,.85). **Bent edge:** brushed silver, a 3-stop gradient (#e9ecef, #9aa0a6, #cfd3d8) at α235. Text white α247 with the card-shade halo. Numbers: Anton 16, white for today and rgb(168,168,168) for other days, with Strong's halo. |
| 6 | **hour tags** | painted | rgba(8,20,18,.80), radius 3; Space Mono 10, teal with a glow |
| 6 | **under the cells** | — | nothing: the photograph |
| 7 | **weather slot** | painted, plus sprites | 94×68 (4 a row, 100 px pitch, 74 px rows), radius 8, fill white α8, a 1 pt white α20 edge. **One centre line:** the hour (Space Mono 11) at y 4; the icon (32×32) at y 18; the temperature at y 50, from `digits_small.png` (120×16: 12 cells of 10×16) plus a 3 px ring for "°". The now slot: amber α41 fill and a 1 pt α217 edge. Day headers in Fixedsys 16 with the range on the right, a rule under them. |
| 7 | **icons** | the app's own SVG set, baked at load to a one-colour mask, tinted teal | — |
| 8 | **notes** | painted | Body: the window tint. Text: Fixedsys 16, rgb(236,240,244), with the halo. Cursor: 2×16 amber with a glow. Heading: the title strip ("NOTES"). |
| 9 | **Next up** | sprite plus painted | **The VU meter**, `vu.png` (200×64): an amber backlit scale at α150, 0–12 h, with the last two hours red. The **needle** is painted: 1.5 pt, rgb(36,22,10), pivoting below the plate. 0 h is at −50° and 12 h at +50°, so the angle is −50° + 100° × hours free / 12. Beside it, "Free for" over "9 h 44 min" in Electrolize 15 and 22, and "then 06:00 tomorrow" in Space Mono 12 teal. Then three rows: Space Mono 15 times, stations in their hues, Electrolize 15 names, "tomorrow" in teal. |
| 10 | **popup** | window chrome (active) | The active title strip: "DAY · THU 17 DEC". The big date comes from `digits_big.png`. The metro list is as built, with its line in teal α153 with a glow and each station in its own hue. While the popup is up, the weather and notes windows are not painted. |
| 11 | **dialogs and Settings** | egui `Visuals` | Buttons use `buttons.png` (the same 9-slice). Text fields: rgba(10,12,14,.55) with a 1 px rgba(214,218,224,.4) edge and a teal caret. Combo boxes are buttons with a ▾. Checkboxes are 14 px LEDs: amber when on, grey when off. Window frames use `frame.png` and `title_active.png`. |
| 12 | **fonts** | all SIL OFL, static, from google/fonts | **Electrolize** `ofl/electrolize/Electrolize-Regular.ttf`: names 15, cards 11.5, the Next-up headline 22. **Michroma** `ofl/michroma/Michroma-Regular.ttf`: titles 10, weekdays 13, the clock's weekday 12. Fixedsys (buttons, notes, labels), Space Mono (times) and Anton (numbers) are already in the app. |

**What does not fit the parts:**
- **The VU meter.** Next up needs a "meter" option: a sprite plus a needle angle computed from the minutes free.
- **Digits.** The clock and the temperatures need "digits: a font *or* a sprite sheet".
- **Icons.** They need a one-colour tint option.

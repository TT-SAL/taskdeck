# Skin sheet · SPECTRUM

A visualiser player:
- indigo glass, lit by a magenta → violet → cyan gradient;
- spectrum bars in the title strips and the clock;
- urgency as a 5-band equaliser;
- cards that read as lit spectrum bars, with a bright peak cap.

**Assets.** All in `assets/spectrum/`. The 9-slice insets are top, right, bottom, left.

| # | part | how it's made | numbers |
|---|---|---|---|
| 1 | **backdrop** | the build's own pass | Plus a painted glow at the board's foot: 272..1454 × 1000..1080, from magenta α0 to α26. |
| 2 | **top bar: strip** | painted | rgba(30,18,66,.40); a 1 px magenta α115 line under it |
| 2 | **buttons** | `buttons.png`, 44×88: four rows of 44×22 (normal, hover, pressed, active), 9-slice **10 11 10 11** | Pills, radius 11: a violet glass face and a gradient rim. Hover and active glow magenta; pressed is an inverted face. Labels in Fixedsys 16, #f4f1ff, with a black 1 px shadow. |
| 2 | **Quit** | `quit.png`, same layout, glowing red | — |
| 3 | **clock plate** | `clockplate.png`, 64×64, 9-slice **16 16 16 16** (dark indigo glass, a gradient rim) | Painted spectrum bars on its right: 16 bars of 3 px, magenta to cyan, α217. |
| 3 | **time** | `digits_big.png`, 336×46 (28×46 cells) | segments with a vertical magenta → cyan gradient, skewed 6°, violet glow baked in |
| 3 | **date** | painted | weekday in **Audiowide 17**, #f2ecff, with a magenta glow; date in Fixedsys 16, cyan |
| 4 | **window frame** | `frame.png`, 48×48, 9-slice **12 12 12 12** | a 4 px gradient rim, radius 10, with a 1 px highlight |
| 4 | **title strip** | `title_active.png` and `title_inactive.png`, 96×24, 9-slice **0 40 0 26** | Indigo glass, three LEDs on the left, spectrum bars along the foot, a cyan top line. The inactive one is dimmer, with its LEDs off. Title in **Audiowide 12**, #f2ecff, with a magenta glow. |
| 4 | **controls** | `controls.png`, 42×28 | three round LEDs: cyan (fold), violet (pin), magenta (close); off when inactive |
| 4 | **body tint** | painted | rgba(34,20,78,.20), radius 10. **No blur.** |
| 5 | **task rows** | painted | No ground. A rule in cyan α36. **Urgency is a 5-band equaliser**: 5×6 px segments, lit up to severity + 1, in the item's hue with a glow. Names in **Saira Semi Condensed 15**, rgb(240,236,255), with the halo. Chips in Space Mono 12 cyan; overdue in (255,96,80). |
| 6 | **weekday header** | painted | Audiowide 15, #cbbcff; today in magenta with a glow |
| 6 | **cell frames** | painted (or a 9-slice PNG for the gradient rim) | Glass tiles, radius 12: fill rgba(30,18,70,.18), a 1 pt gradient rim (magenta → violet → cyan) at α107. **Today:** the rim at α242 and 1.5 pt, with a 5 px magenta glow. **Hover:** fill violet α51, rim at α255, a 9 px glow. egui cannot stroke a gradient, so bake the rim as a 9-slice: 48×48, insets 14. |
| 6 | **cards** | painted (mesh) | A spectrum bar: a vertical gradient from the hue at α140 to the hue at α36. **A 2.5 px peak cap** in the hue lifted 42 % toward white. Outline 1 pt in the light hue at α217. **Bent edge:** the light hue at α217. Text white with the card-shade halo. Numbers as built. |
| 6 | **hour tags** | painted | rgba(24,14,56,.82), radius 8; Space Mono 10 cyan |
| 6 | **under the cells** | painted | the foot glow above |
| 7 | **weather slot** | painted, plus `digits_small.png` (120×16) | 94×68, radius 8. Hour, icon and temperature on one centre line, as Hi-Fi. Icons in their own colours, with a cyan α115 glow. The now slot is magenta. |
| 8 | **notes** | painted | Fixedsys 16, rgb(240,236,255); cursor magenta 2×16; heading "Notes" in the strip |
| 9 | **Next up** | painted | "Free for 9 h 44 min" in Saira Semi Condensed 22. "then 06:00 tomorrow · …" in Space Mono 12 cyan. **A scope line:** a 1.5 pt cyan wave, 394×12, decorative. Then three rows, as Hi-Fi. |
| 10 | **popup** | window chrome (active) | Title "Thursday 17 December". The date is "17" from `digits_big.png`. The metro line is magenta α153 with a glow. |
| 11 | **dialogs and Settings** | egui `Visuals` | Pill buttons from `buttons.png`. Text fields: indigo α140 with a 1 px gradient rim (the cell's 9-slice) and a magenta caret. Checkboxes and radios are the round LEDs from `controls.png`. |
| 12 | **fonts** | SIL OFL, static, from google/fonts | **Audiowide** `ofl/audiowide/Audiowide-Regular.ttf`: titles 12, weekdays 15, the clock's weekday 17. **Saira Semi Condensed** `ofl/sairasemicondensed/SairaSemiCondensed-Regular.ttf`: names 15, cards 12, headline 22. Fixedsys, Space Mono and Anton as in the app. |

**What does not fit the parts:**
- **The equaliser.** It replaces the task row's urgency bar, so it needs a "row marker" option.
- **The scope line.** It is decoration in Next up.
- **Gradient rims.** These must be 9-slice images rather than strokes.

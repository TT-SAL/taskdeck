# Skin sheet · RACK

Every window is a **rack-mounted screen**:
- a light painted-metal bezel with a screw in each corner;
- a band of F-keys under the screen;
- a model code at the band's left.

The screens are see-through deep blue with cyan line work and warm accents. The top bar is a row of light hardware keycaps.

**Assets.** All in `assets/rack/`, listed in `assets/manifest.json`. Insets are top, right, bottom, left.

**Palette:**
- paint: (172,180,188)
- screen rule: (150,226,255)
- accent: (255,196,120)
- text: (232,244,252)
- screen tint: rgba(16,46,74,.22)

| # | part | how it's made | numbers |
|---|---|---|---|
| 1 | **backdrop** | the build's own pass | — |
| 2 | **top bar: strip** | painted | rgba(150,160,170,.45), a 1 px cyan rule at α128 under it |
| 2 | **keys** | `keys.png`, 48×88: four rows of 48×22, 9-slice **6 6 6 6** | Light keycaps: a vertical gradient from (226,230,234) to (184,192,200) with a 1 px outline. Hover is lighter; pressed is darker and inverted. **Active lights a green bar** across the top. Labels in Saira Condensed SemiBold 14 capitals, #1c2228. |
| 2 | **Quit** | `quit.png`: a red key with a light lip on hover and active | label #fff3f0 |
| 3 | **clock unit** | `clockplate.png`, 64×64, 9-slice **12 12 12 12** | The painted bezel with screws around a dark screen at α225 (allowed for the clock plate). Time from `digits_big.png` (cyan, with a warm colon). Weekday in Saira Condensed SemiBold 21; date in Share Tech Mono 14; a ring gauge of the day, as Teal. |
| 4 | **bezel** | `bezel.png`, 64×64, 9-slice **12 12 12 12** | An 8 px painted band with a light top-left edge, an outlined opening and four screws. The opening stays empty. |
| 4 | **F-key band** | painted, plus `fkey.png` | A band 24 + 8 px tall under each screen, in the paint colour with a 1 px dark outline. The model code sits at the left ("Q-16", "ATM-48", "LOG-01", "T-CNT", "BAY 17"), in Share Tech Mono 10, #2a3038. **3 to 7 F-keys**: 24×12, normal or lit, from `fkey.png`, labelled F1… in 8 px. The active window lights F1. |
| 4 | **title strip** | `title_active.png` and `title_inactive.png`, 120×26, 9-slice **0 32 0 4** | Inside the screen: a cyan rule and a hatched block, warm when active. Title in **Saira Condensed SemiBold 17** capitals. |
| 4 | **controls** | `controls.png`, 42×28 | ▾, ● and × in ruled boxes |
| 4 | **screen** | painted, plus `dots.png` | The tint rgba(16,46,74,.22), with the dot grid in cyan at α56. **No blur.** |
| 5 | **task rows** | as Teal | The urgency bar, job codes and chips as Teal (filled chips are the warm accent). Names in **Saira Semi Condensed 15**. |
| 6 | **weekday header** | painted | Saira Condensed SemiBold 19, white at α217; today in the accent |
| 6 | **cells (bays)** | painted | As Teal, in blue: fill rgba(16,46,74,.16) and a cyan rule at α87; today and hover in the warm accent |
| 6 | **cards** | painted | Fill: the hue at α77. Outline and bent edge in the light hue. Text: Saira Semi Condensed 12, white, with the card-shade halo. |
| 6 | **hour tags** | painted | **Light F-key chips**: rgba(230,236,242,.92), the corner cut, Share Tech Mono 10, #1c2228 |
| 7 | **weather slot** | as Teal | Slots are 91×60 on a 64 px pitch, so both days fit above the F-key band. Icons are tinted cyan. |
| 8 | **notes (log)** | as Teal | line numbers, a margin rule, Fixedsys 16, a warm block cursor |
| 9 | **Next up** | as Teal | The countdown "T− 09:44" and a 12-segment bar, then **two** rows, because the F-key band takes the third row's room. |
| 10 | **popup** | the active rack screen | A warm title, "THURSDAY 17 DECEMBER", F1 lit and "BAY 17" on the band; the metro line in the warm accent |
| 11 | **dialogs and Settings** | egui `Visuals` | Light keycaps from `keys.png`. Text fields are the dark screen with a cyan rule. Checkboxes are small keycaps with a green bar when on. A dialog can sit in `bezel.png` with an F-key band of its own actions. |
| 12 | **fonts** | SIL OFL, static, from google/fonts | **Saira Condensed SemiBold** `ofl/sairacondensed/SairaCondensed-SemiBold.ttf`: keys 14, titles 17, weekdays 19, the clock's weekday 21. **Saira Semi Condensed** `ofl/sairasemicondensed/SairaSemiCondensed-Regular.ttf`: names 15, cards 12. **Share Tech Mono**: codes, chips, F-key labels. Fixedsys, Space Mono and Anton as in the app. |

**Brightness note:** the light paint is the brightest thing on screen. The busiest 32×32 patch, where the bezel, an F-key band and keycaps meet, measures 168–170, which is right at the limit. If it ever feels glaring, take the paint down 10 % to (156,164,172).

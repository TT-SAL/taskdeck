# Skin sheet · TEAL CONSOLE (and AMBER CONSOLE)

A flat duotone console: see-through teal screens with peach accents. The modules have cut corners, thin rules, hatched title ends and a dot grid. The real labels (Tasks, Weather, Notes, Next up) are set in blocky condensed capitals. Small invented codes sit beside them as quiet decoration.

**AMBER CONSOLE uses exactly the same parts and numbers.** Only the palette and the faces change; they are listed at the end.

Assets are in `assets/teal/` and `assets/amber/`, and `assets/manifest.json` lists every 9-slice inset and sprite cell. The insets below are top, right, bottom, left.

**Palette (Teal):**
- rule: (138,232,226)
- accent (peach): (255,178,128)
- text: (226,248,246)
- body tint: rgba(30,96,100,.20)
- text on the accent: #13262a

| # | part | how it's made | numbers |
|---|---|---|---|
| 1 | **backdrop** | the build's own pass | no overlay; the dot grid lives in the windows |
| 2 | **top bar: strip** | painted | 0..24, rgba(14,48,52,.42), a 1 px rule at α128 under it |
| 2 | **keys** | `keys.png`, 48×88: four rows of 48×22 (normal, hover, pressed, active), 9-slice **6 8 6 6** | Flat keys with the top-right corner cut 5 px, a 1 px rule and a 1 px foot line. The face is teal at α150 (normal), α175 (hover) or darker (pressed). **Active is filled peach**, with its label in #13262a. Labels in **Khand SemiBold 14**, all capitals, letter-spaced 0.6. |
| 2 | **Quit** | `quit.png`: the same keys with a red rule; active is filled red | label #ffd9d2 |
| 3 | **clock plate** | `clockplate.png`, 64×64, 9-slice **16 16 16 16** | A teal ground at α200 (near-opaque is allowed here), a 1.5 px rule, the top-right corner cut 16, a peach hatched corner. |
| 3 | **time** | `digits_big.png`: 13 cells of 28×46, for `0123456789: -` | blocky segments with square ends, in teal, a peach colon, faint unlit segments |
| 3 | **date and gauge** | painted | "WEDNESDAY" in Khand SemiBold 22; "16 DEC 2026" in Share Tech Mono 14 teal. **A ring gauge** of the day gone: 48 px, a 4 px arc over 295°, the track in teal α64, the fill in peach. 20:15 is 84 %. |
| 4 | **window frame** | `frame.png`, 48×48, 9-slice **16 16 16 16** | A 1.5 px rule. The top-right corner is cut 14 px (with a peach accent on the cut) and the bottom-left 8 px. It is transparent inside. |
| 4 | **title strip** | `title_active.png` and `title_inactive.png`, 120×28, 9-slice **0 40 0 4** | A 2 px rule under the title and a 36 px hatched block at the right end: peach when active, teal at α150 when inactive. The title is in **Khand SemiBold 18** capitals: TASKS, WEATHER, NOTES, NEXT UP. A code follows it ("Q-16", "ATM-48", "LOG-01", "T-CNT") in Share Tech Mono 10 at α140. |
| 4 | **controls** | `controls.png`, 42×28 | ruled 14 px boxes holding ▾, ◆ and × (inactive and active rows) |
| 4 | **body** | painted, plus `dots.png` (12×12 tile) | The tint is rgba(30,96,100,.20), clipped to the same cut corners. The dot grid is tinted with the rule colour at α51. **No blur.** |
| 5 | **task rows ("job queue")** | painted, plus `hatch.png` (8×8 tile) | A 2 px hatched divider in the rule colour at α90. **A 5-block urgency bar**: 6×6 blocks lit up to the severity, in the item's hue. **A job code**: "J01" in Share Tech Mono 10 at α115. Names in **Khand Medium 17**, 19 px lines. **Status chips** in Share Tech Mono 11 with a cut corner: due ("3D") is filled peach; estimates ("~4H") are outlined; overdue is filled red. |
| 6 | **weekday header** | painted | Khand SemiBold 20, text at α217; today in peach |
| 6 | **cells ("bays")** | painted (polygon plus pattern) | 160×215, the top-right corner cut 12. Fill rgba(30,96,100,.12), a 1 pt rule at α87, a hatched triangle in the cut. **Today:** a 1.5 pt peach rule and a "TODAY" chip (34×11, peach) at the bottom right. **Hover:** a peach rule at α242, a peach fill at α26, and hatching over the bay at α46. |
| 6 | **cards** | painted | Fill: the hue at α77. Outline: 1 pt in the hue lifted 42 % toward white, at α235. **Bent edge:** the same light hue at α224. Text: Khand Medium 13, white, with the card-shade halo. Numbers: Anton 16, white for today, otherwise a teal-grey, with Strong's halo. |
| 6 | **hour tags** | painted | rgba(6,16,18,.80), the corner cut 4, Share Tech Mono 10 in teal |
| 6 | **under the cells** | — | the backdrop |
| 7 | **weather slot ("atmospherics")** | painted, plus `digits_small.png` (10×16 cells) | Slots are 91×64, the top-right corner cut 6, with a 1 px rule at α77. **One centre line:** the hour (Share Tech Mono 11) at y 3; the icon (28 px, tinted to the rule colour) at y 17; the temperature at y 45 from the digit sprite, plus a square "°". Each day header ("WED 16 · TODAY") is in Khand SemiBold 16, with the range in peach on the right and a 24-tick scale under it. **The slot for now** is outlined and tinted peach. |
| 8 | **notes ("log")** | painted | A 26 px margin of line numbers (001…, Share Tech Mono 10; the used lines at α140, the rest at α64) and a 1 px rule. Text: Fixedsys 16, rgb(226,248,246), with the halo. Cursor: an 8×14 peach block. |
| 9 | **Next up ("countdown")** | painted, plus `digits_big.png` | "T−" in Khand 26 peach, then **"09:44"** from the big digits. Beside it, "free, then" (Share Tech Mono 13) over "06:00 TOMORROW" (Khand 16). **A 12-segment bar** of the hours until the next thing, 10 of them lit in peach. Then three rows: Space Mono 15 times, a station in the item's hue, Khand Medium 16 names. |
| 10 | **popup** | the active window chrome | A peach title, "THURSDAY 17 DECEMBER", with the code "BAY 17". The big date comes from the digit sprite, and the weekday is in Khand 26 capitals. The metro list is as built, with its line in peach at α179. While it is up, the weather and notes windows are not painted. |
| 11 | **dialogs and Settings** | egui `Visuals` | Buttons use `keys.png`. Text fields: the body tint at α100 with a 1 px rule and a peach caret. Combo boxes are keys with a ▾. Checkboxes are 12 px ruled squares, filled peach when on. Window chrome uses `frame.png` and `title_active.png`. |
| 12 | **fonts** | SIL OFL, static, from google/fonts | **Khand SemiBold** `ofl/khand/Khand-SemiBold.ttf`: keys 14, titles 18, weekdays 20, the clock's weekday 22. **Khand Medium** `ofl/khand/Khand-Medium.ttf`: names 17, cards 13. **Share Tech Mono** `ofl/sharetechmono/ShareTechMono-Regular.ttf`: codes 10, chips 11, hours 11, date 14. Fixedsys (notes), Space Mono (list times) and Anton (numbers) are already in the app. |

## AMBER CONSOLE: the same parts, one warm ink

**Palette:**
- rule: (246,170,96)
- accent: (255,206,150)
- text: (255,232,204)
- body tint: rgba(92,56,26,.18)
- text on the accent: #2a1a0c

**What differs:**
- **Cards:** the hue mixed 55 % toward the amber ground at α87, so the board stays one colour. The outline and the bent edge keep the item's own hue, so its meaning survives.
- **Icons:** tinted amber.
- **The clock:** a 24-tick **scale of the day**, with a 3 px marker at 20:15, instead of the ring.

**Faces:**
- **Sarpanch SemiBold** `ofl/sarpanch/Sarpanch-SemiBold.ttf`: keys 14, titles 15, weekdays 17.
- **Tomorrow** `ofl/tomorrow/Tomorrow-Regular.ttf`: names 15, cards 11.
- **B612 Mono** `ofl/b612mono/B612Mono-Regular.ttf`: codes, chips and hours.

**The files:** `assets/amber/` has the same files as `assets/teal/`.

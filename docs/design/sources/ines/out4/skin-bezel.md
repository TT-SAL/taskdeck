# Skin sheet: BEZEL

Every window is a cyan screen set in a worn gunmetal bezel. The bezels have chamfered corners, screws, a 12 px lower lip with orange LED segments and three small keys, and header tabs with a cut corner. The top bar is a rail of gunmetal hardware keys, each with an orange lamp.

**The files.** The parts are in `out4/assets/bezel/`, and their numbers are in `manifest.json` there.

- A **9-slice** is drawn as nine quads.
- Insets are given as **top, right, bottom, left**, in px.
- A **sprite** sheet is a fixed grid.
- **Painted** means egui shapes and text.

## 1. backdrop treatment

**Painted:**

- Photo: the build's backdrop as it is (28 % brightness, σ 6.6 blur).
- Overlay: none.
- Nothing is laid over the whole screen, so the picture shows through everywhere.

## 2. top bar (hardware keys)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `button_normal.png` | 48×20 | 9-slice | 5, 6, 5, 12 | a hardware key, normal; an orange lamp in the left inset (lit when active) |
| `button_hover.png` | 48×20 | 9-slice | 5, 6, 5, 12 | a hardware key, hover; an orange lamp in the left inset (lit when active) |
| `button_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 12 | a hardware key, pressed; an orange lamp in the left inset (lit when active) |
| `button_active.png` | 48×20 | 9-slice | 5, 6, 5, 12 | a hardware key, active; an orange lamp in the left inset (lit when active) |
| `quit_normal.png` | 48×20 | 9-slice | 5, 6, 5, 12 | Quit, normal; a red lamp |
| `quit_hover.png` | 48×20 | 9-slice | 5, 6, 5, 12 | Quit, hover; a red lamp |
| `quit_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 12 | Quit, pressed; a red lamp |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 4 | the key rail: gunmetal with a thin orange LED line along its foot |

**Painted:**

- Labels: Fixedsys 16 px in `#D6DEE6`, with a 1 px black shadow.
- Padding: 14 px on the left (after the lamp), 9 px on the right. Gap: 5 px.
- Quit: `#FFC9BE` with a red lamp.
- Active: the lamp is lit, with a glow.

## 3. clock readout

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 160×64 | 9-slice | 8, 26, 16, 26 | the clock: a gunmetal bezel around a cyan readout screen, LEDs on the lip |

**Painted:**

- Time: Tomorrow SemiBold 40 px, `#DFFBFF`, tracked 2 px, with a cyan glow (8 px at α 0.85).
- Day: Tomorrow SemiBold 14 px, tracked 2 px, `WEDNESDAY`.
- Date: Tomorrow 14 px in `#BDF4FF`.
- Both sit 18 px right of the time, on the plate's cyan screen.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 64×64 | 9-slice | 14, 14, 20, 14 | the bezel: worn gunmetal, chamfered corners, screws; 6 px sides and top, a 12 px lip below; centre transparent |
| `lip.png` | 120×9 | sprite sheet | 120×9 cells | the ornament centred on each bezel's lower lip: orange LED segments and three small keys (fixed size, not stretched) |
| `title_active.png` | 48×20 | 9-slice | 0, 12, 0, 10 | the screen's header tab (active): cyan, a cut corner, sized to its text |
| `title_inactive.png` | 48×20 | 9-slice | 0, 12, 0, 10 | the header tab (inactive): dimmer |
| `controls.png` | 48×36 | sprite sheet | 16×12 cells | three bezel keys with lamps (fold, pin, close); rows: normal, hover, pressed |

**Painted:**

- Screen: a see-through tint, `rgba(40,190,220,.14)` to `rgba(20,130,160,.12)`, plus scanlines (white α 0.035 every 3 px). It sits inside the bezel at 6 px from the sides and top and 12 px from the bottom.
- Inner glow: 14 px of cyan at α 0.16.
- Lip ornament: the `lip` sprite, centred, 10.5 px from the bottom.
- Header tab: sized to its text, 9 px in and 9 px down.
- Title: Tomorrow SemiBold 13 px in capitals, tracked 1.5 px.
- Code: Space Mono 10 px, cyan at α 0.8. The codes are Q 16, ATM-2, LOG, T− and BAY 17.
- Rule: a 1 px line from the tab to the keys, cyan at α 0.28.
- Controls: three 16×12 bezel keys.
- Drop shadow: (0, 4), blur 7, black α 0.55, following the chamfers.

## 5. task rows (the job queue)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 5, 4, 5 | a due chip: a small cyan readout |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 5, 4, 5 | the overdue chip: orange-red, lit |

**Painted:**

- Rows: a 1 px cyan line at α 0.16.
- Urgency: a 4×36 LED bar in the slot colour, with a 6 px glow.
- Names: Tomorrow 15 px, white, dark halo.
- Due chips: `chip` with Space Mono 12 px in `#CFF9FF`.
- Overdue: `chip_overdue`, lit orange-red.

## 6. calendar (the bays)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `cell.png` | 40×40 | 9-slice | 10, 10, 10, 10 | a day bay: a faint cyan outline, bright corner brackets, a light smoke fill |
| `cell_hover.png` | 40×40 | 9-slice | 10, 10, 10, 10 | the hovered bay: lit cyan |
| `cell_today.png` | 40×40 | 9-slice | 10, 10, 10, 10 | today: orange brackets and a lamp |
| `tag.png` | 20×15 | 9-slice | 3, 4, 3, 4 | the hour tag on a card: a tiny readout |

**Painted:**

- Weekday header: Tomorrow SemiBold 14 px (Mon…Sun) in `#BDF4FF` with a cyan glow. Today's is orange `#FFC08A` with a 2 px orange underline.
- Cells: `cell` (a bay with cyan corner brackets), `cell_hover` (lit cyan), and `cell_today` (orange brackets).
- Bay codes: B01–B35 in Space Mono 8 px, cyan at α 0.45, at the bottom-left of each cell. They are decoration.
- Card fill: the slot colour at α 0.60.
- Card outline: the hue mixed 45 % toward white, at α 0.95, 1.2 px.
- Glow: a 2 px inner band of the hue at α 0.5, on the card's own path.
- Fold: the hue mixed 25 % toward white.
- Card text: white, with a dark halo in the card's shade.
- Number ink: white.
- Hour tags: `tag` with Space Mono 10 px in `#9FF4FF`.

## 7. weather slot (atmospherics)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 8, 8, 8, 8 | the weather's now slot: bracketed, lit cyan |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px), icon (`wx38`, cyan line art with an orange sun), temperature (Tomorrow SemiBold 19 px, glow).
- Now: the `nowslot`.
- Day header: Tomorrow SemiBold 13 px in capitals, with a cyan rule.

## 8. notes (the log)

**Painted:**

- Text: the owner's Fixedsys 16 px.
- Line numbers: 01, 02 … in a dim gutter, with a 1 px rule. These are decoration; the text is the owner's own.

## 9. Next up (the countdown)

**Painted:**

- Headline: "Free for 9 h 44 min" in Tomorrow SemiBold 24 px, with a cyan glow.
- **Countdown readout:** `T−09:44` in Tomorrow SemiBold 20 px, orange, at the right of the headline.
- Rows: Space Mono 15 px times, LED stations (squares and rings with a glow), Tomorrow 14.5 px names.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Date: Tomorrow Bold 52 px, with a cyan glow.
- Weekday: Tomorrow SemiBold 24 px.
- TOMORROW: an orange `chip_overdue`.
- Line: 2 px of cyan with a glow.
- Stations: LED squares, rings and dots in each item's hue.
- Names: Tomorrow 15 px.
- Following days: Tomorrow SemiBold 12 px, tracked.

## 11. dialogs and Settings

**Painted:**

- Visuals: corners cut at 3 px. egui can't cut corners, so draw the 9-slices.
- Buttons: hardware keys.
- Text fields: a cyan screen tint with a 1 px cyan rim.
- Checkboxes: a 12 px key whose lamp lights orange.
- Combo boxes: a key with a cyan chevron.
- Dialogs: the bezel frame.

## 12. fonts

**Painted:**

- Tomorrow Regular, for names (15) and cards (11.5): `ofl/tomorrow/Tomorrow-Regular.ttf`.
- Tomorrow SemiBold, for titles (13), the clock (40), the headline (24), temperatures (19) and labels: `ofl/tomorrow/Tomorrow-SemiBold.ttf`.
- Tomorrow Bold, for the popup's date (52): `ofl/tomorrow/Tomorrow-Bold.ttf`.
- Kept: Fixedsys, Space Mono and Anton 16.
- All are SIL OFL 1.1.

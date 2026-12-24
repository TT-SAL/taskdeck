# Skin sheet: HUD

Line art, almost nothing but lines. Windows are red chamfered outlines with an inner green line, ticks and a hexagon. Headers are underlined tabs; the controls are hexagons. Days are bays marked only by green corner brackets, with a red ruler above the calendar and hexagon stations on the lines. The bodies are a 4 % green tint with a micro dot grid, so the backdrop shows everywhere.

**The files.** The parts are in `out4/assets/hud/`, and their numbers are in `manifest.json` there.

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
| `button_normal.png` | 48×20 | 9-slice | 5, 6, 5, 8 | a key in line art, normal |
| `button_hover.png` | 48×20 | 9-slice | 5, 6, 5, 8 | a key in line art, hover |
| `button_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 8 | a key in line art, pressed |
| `button_active.png` | 48×20 | 9-slice | 5, 6, 5, 8 | a key in line art, active |
| `quit_normal.png` | 48×20 | 9-slice | 5, 6, 5, 8 | Quit, normal: red |
| `quit_hover.png` | 48×20 | 9-slice | 5, 6, 5, 8 | Quit, hover: red |
| `quit_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 8 | Quit, pressed: red |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 4 | the key rail: a smoked band between a green line above and a red line below |

**Painted:**

- The keys are line-art outlines.
- Labels: Fixedsys 16 px in `#CFFFE2`, with a dark halo.
- Quit: a red outline.
- Active: a red outline with a red wash.

## 3. clock readout

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 160×64 | 9-slice | 16, 30, 16, 60 | the clock in line art: a ring segment at the left, ticks, a chamfered red outline; a light smoke |

**Painted:**

- The plate is a light smoke with a ring segment at the left. The time starts 66 px in.
- Time: Electrolize 42 px, white, with a green glow.
- Day: Electrolize 13 px, tracked 3 px.
- Date: Saira Semi Condensed 14 px.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 64×64 | 9-slice | 16, 16, 16, 16 | a window in line art: a red chamfered outline, a green inner line, ticks and a hexagon; no fill |
| `title_active.png` | 48×18 | 9-slice | 0, 12, 0, 14 | the header in line art (active): a red underline with an angled end and a hex mark; no fill |
| `title_inactive.png` | 48×18 | 9-slice | 0, 12, 0, 14 | the header in line art (inactive): green, dimmer |
| `controls.png` | 48×42 | sprite sheet | 16×14 cells | three hexagon marks (fold, pin, close); rows: normal, hover, pressed |

**Painted:**

- Screen: `rgba(92,255,160,.04)` plus a 12 px dot grid (green at α 0.10), inset 3 px.
- Header: a line tab with a hexagon and an underline.
- Title: Electrolize 13 px in capitals, tracked 2 px. Active titles are `#FFE2DD`; inactive are `#C9FFE0`.
- Rule: a dotted green line to the hexagon controls.
- Shadow: a 2 px dark edge.

## 5. task rows (the job queue)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 5, 4, 5 | a due chip: green outline |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 5, 4, 5 | the overdue chip: red, lit |

**Painted:**

- Rows: a dotted green line.
- Urgency: a small hexagon (filled with the slot colour) on a 1.6 px stem.
- Names: Saira Semi Condensed 16 px, white, with a full halo.
- Due chips: green outlines.
- Overdue: red.

## 6. calendar (the bays)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `cell.png` | 40×40 | 9-slice | 10, 10, 10, 10 | a day bay: green corner brackets, a faint outline, mid-edge ticks, a light smoke |
| `cell_hover.png` | 40×40 | 9-slice | 10, 10, 10, 10 | the hovered bay: bright green brackets and a green wash |
| `cell_today.png` | 40×40 | 9-slice | 10, 10, 10, 10 | today: red brackets, a red outline, a hexagon mark |
| `tag.png` | 20×15 | 9-slice | 3, 4, 3, 4 | the hour tag: an outlined readout |

**Painted:**

- Underneath: a red ruler (a 1 px line with ticks every 10 px) at y 55 across the calendar.
- Weekday header: Electrolize 14 px (Mon…Sun) in green. Today's is pink-red with a red underline.
- Cells: `cell` (green corner brackets on a faint outline), `cell_hover`, and `cell_today` (red brackets with a hexagon).
- Bay codes: B01–B35.
- Card fill: the hue at α 0.44, the most see-through of the three.
- Outline: the hue mixed 20 % toward white.
- Fold: the hue at α 0.85.
- Card text: Saira Semi Condensed 12.5 px, white, with a halo.
- Hour tags: green-outlined readouts.

## 7. weather slot (atmospherics)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 8, 8, 8, 8 | the weather's now slot: red brackets and a light wash |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px), icon (`wx38`: green line art with a red sun), temperature (Saira Medium 19 px).
- Now: red brackets.
- Day header: Electrolize 13 px, with a dotted rule.

## 8. notes (the log)

**Painted:**

- Text: the owner's Fixedsys 16 px.
- Line numbers: 01, 02 … in a dim gutter, with a 1 px rule. These are decoration; the text is the owner's own.

## 9. Next up (the countdown)

**Painted:**

- Headline: Electrolize 25 px.
- **Countdown:** `T−09:44` in Electrolize 20 px, red.
- Stations: hexagons (plans), rings (feeds) and dots (due).
- Names: Saira 15 px.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Date: Electrolize 56 px.
- Weekday: Saira SemiBold 25 px.
- TOMORROW: a red outline.
- Ribbon: a 24-tick timeline.
- Line: 1.5 px red with ticks.
- Stations: hexagons, rings and dots.
- Names: Saira 16 px.
- Following days: Electrolize 12 px, tracked.

## 11. dialogs and Settings

**Painted:**

- Visuals: no fills, 1 px strokes, corners cut at 3.
- Buttons: line keys.
- Text fields: a green underline only.
- Checkboxes: a hexagon that fills red.
- Combo boxes: a line key with a chevron.

## 12. fonts

**Painted:**

- Electrolize, for titles (13), labels, the clock (42), headlines (25) and the popup's date (56): `ofl/electrolize/Electrolize-Regular.ttf`.
- Saira Semi Condensed Regular, Medium and SemiBold, for names (16), cards (12.5), temperatures (19) and the popup's weekday (25): `ofl/sairasemicondensed/SairaSemiCondensed-{Regular,Medium,SemiBold}.ttf`.
- All are SIL OFL 1.1.

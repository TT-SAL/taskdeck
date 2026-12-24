# Skin sheet: CARBON

The tuned desktop of the mid-2000s. Title bars are brushed aluminium with an engraved title and a blue anodised tab, frames are carbon twill between chrome lines with chrome corner caps, and the controls are round chrome buttons. Buttons are brushed plates (blue anodised when active, red for Quit), and the clock is engraved into a chamfered aluminium plate. It has no readouts and no screens: it is metal and fibre only.

**The files.** The parts are in `out3/assets/carbon/`, and their numbers are in `manifest.json` there.

- A **9-slice** is drawn as nine quads. Its corners keep their size, its edges stretch along one axis, and its centre stretches both ways.
- Insets are given as **top, right, bottom, left**, in px.
- A **sprite** sheet is a fixed grid: one quad with its UV rectangle.
- **Painted** means egui shapes and text.
- The PNGs are 1:1, drawn with `TextureOptions::LINEAR` at whole-pixel positions.

## 1. backdrop treatment

**Painted:**

- Photo: the build's backdrop as it is.
- Overlay: none.

## 2. top bar

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `button_normal.png` | 48×20 | 9-slice | 5, 6, 5, 6 | top-bar button, normal |
| `button_hover.png` | 48×20 | 9-slice | 5, 6, 5, 6 | top-bar button, hover |
| `button_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 6 | top-bar button, pressed |
| `button_active.png` | 48×20 | 9-slice | 5, 6, 5, 6 | top-bar button, active: blue anodised |
| `quit_normal.png` | 48×20 | 9-slice | 5, 6, 5, 6 | Quit, normal: red anodised |
| `quit_hover.png` | 48×20 | 9-slice | 5, 6, 5, 6 | Quit, hover: red anodised |
| `quit_pressed.png` | 48×20 | 9-slice | 5, 6, 5, 6 | Quit, pressed: red anodised |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 4 | top bar: carbon twill with a chrome lip below |

**Painted:**

- Button labels: Fixedsys 16 px in `#1B2129`, with a (0, 1) white shadow at α 0.6 (engraved).
- Quit: white with a dark red shadow.
- Padding: 10 px. Gap: 5 px.
- States: hover has a blue inner rim; pressed is darker and inset; active is blue anodised.

## 3. clock plate

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 120×64 | 9-slice | 4, 20, 20, 20 | the clock plate: brushed aluminium, chamfered below, a blue anodised inlay |

**Painted:**

- Time: Michroma 36 px, engraved `#1B2129` with a (0, 1) white highlight.
- Day: Titillium Web SemiBold 16 px, tracked 2 px, `WEDNESDAY`.
- Date: Titillium Web 15 px in `#2B333D`.
- A blue anodised inlay runs along the bottom; it is baked into the plate.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 40×40 | 9-slice | 8, 8, 8, 8 | window frame: 5 px of carbon twill between chrome lines, chrome corner caps; centre transparent |
| `title_active.png` | 64×22 | 9-slice | 0, 12, 0, 12 | title bar, active: brushed aluminium, chrome edges, a blue anodised accent at the left |
| `title_inactive.png` | 64×22 | 9-slice | 0, 12, 0, 12 | title bar, inactive: graphite brushed steel |
| `controls.png` | 54×54 | sprite sheet | 18×18 cells | chrome buttons; columns: fold, pin, close; rows: normal, hover, pressed |

**Painted:**

- Frame: a 5 px carbon band with chrome lines and chrome corner caps.
- Title bar: 22 px, inside the frame.
- Title text: Titillium Web Bold 12 px in capitals, tracked 2 px, `#1B2129` engraved with a (0, 1) white line. Inactive titles are `#262D36`.
- Controls: three 18×18 chrome sprites.
- Body: a gradient from `rgba(150,165,185,.17)` to `rgba(90,105,125,.14)`.
- Drop shadow: (0, 4), blur 12, black α 0.5.

## 5. task rows

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 9, 4, 9 | a task's due chip: brushed chrome |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 9, 4, 9 | the overdue chip: red anodised |

**Painted:**

- Rows: 1 px dark plus 1 px light hairlines.
- Urgency: a 6×36 anodised bar with a sheen; sev0 is a chrome outline.
- Names: Titillium Web 16.5 px, white, Strong halo.
- Due chips: `chip` (brushed chrome) with Space Mono 12 px in `#1B2129`.
- Overdue: `chip_overdue` (red anodised).

## 6. calendar

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `cell.png` | 40×40 | 9-slice | 8, 8, 8, 8 | a day cell: a smoked tile, rounded 6, a thin chrome edge |
| `cell_hover.png` | 40×40 | 9-slice | 8, 8, 8, 8 | the hovered cell: lighter, a blue anodised rim |
| `cell_today.png` | 40×40 | 9-slice | 8, 8, 8, 8 | today: a chrome rim with a blue anodised inlay |
| `tag.png` | 20×15 | 9-slice | 3, 4, 3, 4 | the hour tag on a card: a small brushed plate |

**Painted:**

- Weekday header: Michroma 12 px (Mon…Sun), tracked 1 px, steel `rgb(215,222,230)`. Today's header sits on a blue `button_active`.
- Cells: `cell` (a smoked tile, rounded 6, chrome edge), `cell_hover` (blue rim), and `cell_today` (a chrome rim with a blue inlay).
- Card fill: anodised hues:
  - sev0 `#6B7480`, sev1 `#D8363A`, sev2 `#2FA65A`, sev3 `#3A6BE0`, sev4 `#E0B530`;
  - event `#8A4FD0`, team `#E07B28`, club `#7FB06E`, holidays `#4A9BE0`.
- Sheen: white from α 0.38 at the top, to 0.12 at 38 %, to 0 at 42 %.
- Outline: 1 px `rgba(10,12,16,.85)`.
- Fold: chrome `#C9D0D8` with a white 1 px line on the fold's diagonal.
- Card text: white, or `#141A22` on light hues.
- Number ink: white, dark halo.
- Hour tags: `tag` (a brushed plate) with Space Mono 10 px in `#1B2129`.

## 7. weather slot

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 8, 8, 8, 8 | the weather's now slot: blue anodised rim, clear blue glass |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px, steel), icon (`wx38`, chrome with blue rain), temperature (Titillium Web Bold 20 px, white).
- Now: the blue anodised `nowslot`.
- Day header: Michroma 11 px in capitals.

## 8. notes

**Painted:**

- Text: Fixedsys 16 px, white.
- Cursor: a 2×16 blue bar (`#4C9BFF`).
- Heading: the title bar, NOTES.

## 9. Next up

**Painted:**

- Headline: Titillium Web Bold 29 px, with a blue ring.
- Rows: Space Mono 15 px time, anodised stations with chrome rings, Titillium Web 16 px names.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Date: Michroma 48 px.
- Weekday: Titillium Web Bold 28 px.
- TOMORROW: blue anodised, Michroma 11 px.
- Line: a 5 px polished chrome rod.
- Stations: anodised discs and squares with a chrome rim, and chrome rings for feeds.
- Following days: Michroma 11 px headings.

## 11. dialogs and Settings

**Painted:**

- Visuals: rounding 4.
- Buttons: the brushed-plate 9-slices.
- Text fields: smoked `rgba(10,14,20,.35)` with a chrome 1 px rim and a blue rim when focused.
- Checkboxes: a chrome 13 px box with a blue anodised tick.
- Combo boxes: a brushed plate with an engraved chevron.
- Sliders: a chrome rod with a brushed knob.

## 12. fonts

**Painted:**

- Michroma, for the clock (36), weekday headers (12) and the popup's date (48): `ofl/michroma/Michroma-Regular.ttf`.
- Titillium Web Regular, for names (16.5) and cards (13): `ofl/titilliumweb/TitilliumWeb-Regular.ttf`.
- Titillium Web SemiBold, for the clock's day (16): `ofl/titilliumweb/TitilliumWeb-SemiBold.ttf`.
- Titillium Web Bold, for window titles (12, tracked), headlines (28 and 29) and temperatures (20): `ofl/titilliumweb/TitilliumWeb-Bold.ttf`.
- All are SIL OFL 1.1.

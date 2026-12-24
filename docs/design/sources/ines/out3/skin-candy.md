# Skin sheet: CANDY

Translucent candy plastic. Window frames are clear grape plastic with molded ribs and a gloss. The controls are jelly beans (tangerine, lime, strawberry), the buttons are grape jelly capsules, and the clock sits on a tangerine plastic plate. The days are clear jelly tiles. It is the most playful of the three, and its type is a Japanese pop face.

**The files.** The parts are in `out3/assets/candy/`, and their numbers are in `manifest.json` there.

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
| `button_normal.png` | 48×20 | 9-slice | 4, 10, 4, 10 | top-bar button, normal |
| `button_hover.png` | 48×20 | 9-slice | 4, 10, 4, 10 | top-bar button, hover |
| `button_pressed.png` | 48×20 | 9-slice | 4, 10, 4, 10 | top-bar button, pressed |
| `button_active.png` | 48×20 | 9-slice | 4, 10, 4, 10 | top-bar button, active (tangerine) |
| `quit_normal.png` | 48×20 | 9-slice | 4, 10, 4, 10 | Quit, normal (strawberry) |
| `quit_hover.png` | 48×20 | 9-slice | 4, 10, 4, 10 | Quit, hover (strawberry) |
| `quit_pressed.png` | 48×20 | 9-slice | 4, 10, 4, 10 | Quit, pressed (strawberry) |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 4 | top bar: grape plastic with ribs |

**Painted:**

- Button labels: Fixedsys 16 px, white, with a (0, 1) shadow at `rgba(40,18,100,.8)`. Quit's shadow is `rgba(120,0,30,.7)`.
- Padding: 11 px. Gap: 5 px. Height: 20 px.
- States: hover is brighter; pressed is darker with an inner shadow; active is the tangerine jelly.

## 3. clock plate

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 120×64 | 9-slice | 4, 24, 24, 24 | the clock plate: tangerine plastic, rounded 22 below |

**Painted:**

- Time: Mochiy Pop One 42 px, white, with a (0, 2) shadow at `rgba(150,50,0,.6)` and a 10 px glow at `rgba(255,200,120,.5)`.
- Day: Zen Maru Gothic Bold 18 px.
- Date: Zen Maru Gothic Medium 15 px.
- Both are white and sit 22 px right of the time.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 48×48 | 9-slice | 14, 14, 14, 14 | window frame: 6 px of translucent grape plastic, rounded 12; centre transparent |
| `title_active.png` | 64×26 | 9-slice | 0, 14, 0, 14 | title bar, active: grape plastic, molded ribs, a gloss, rounded top |
| `title_inactive.png` | 64×26 | 9-slice | 0, 14, 0, 14 | title bar, inactive: the same plastic, greyer and clearer |
| `controls.png` | 72×48 | sprite sheet | 24×16 cells | jelly beans; columns: fold (tangerine), pin (lime), close (strawberry); rows: normal, hover, pressed |

**Painted:**

- Frame: a 6 px plastic band, rounded 12.
- Title bar: 26 px across the whole width, rounded on top. It covers the frame's top band.
- Title text: Mochiy Pop One 14 px, white, with a (0, 1) grape shadow and a 6 px grape glow. It starts 14 px in.
- Controls: three 24×16 jelly sprites at the right.
- Body: a gradient from `rgba(190,160,255,.20)` to `rgba(130,90,230,.13)`, rounded 7 at the bottom.
- Drop shadow: (0, 6), blur 16, `rgba(30,10,60,.45)`, rounded 12.

## 5. task rows

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 9, 4, 9 | a task's due chip: grape jelly |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 9, 4, 9 | the overdue chip: strawberry jelly |

**Painted:**

- Rows: a fading 1 px white line at α 0.20.
- Urgency: an 8×36 jelly bar in the slot colour; sev0 is a clear outline.
- Names: Zen Maru Gothic Medium 15.5 px, white, grape halo.
- Due chips: `chip` (grape jelly) with white Space Mono 12 px.
- Overdue: `chip_overdue` (strawberry).

## 6. calendar

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `cell.png` | 40×40 | 9-slice | 15, 15, 15, 15 | a day cell: a clear grape jelly tile, rounded 14, a gloss on top |
| `cell_hover.png` | 40×40 | 9-slice | 15, 15, 15, 15 | the hovered cell: brighter jelly, a white rim |
| `cell_today.png` | 40×40 | 9-slice | 15, 15, 15, 15 | today: a tangerine rim and glow |
| `tag.png` | 22×15 | 9-slice | 3, 7, 3, 7 | the hour tag on a card: clear ice jelly |

**Painted:**

- Weekday header: Mochiy Pop One 15 px (Mon…Sun), white, grape halo. Today's header sits on a tangerine `button_active`.
- Cells: `cell` (clear jelly, rounded 14), `cell_hover`, and `cell_today` (with a tangerine rim and glow).
- Card fill: candy hues:
  - sev0 `#7B7394`, sev1 `#FF5A7A`, sev2 `#4CD07A`, sev3 `#6A7BFF`, sev4 `#FFD23F`;
  - event `#B46CFF`, team `#FF9A3C`, club `#9BE07E`, holidays `#5EC8FF`.
- Gloss: white from α 0.50 at the top to 0.16 at 42 %, clear at 46 %, then 0.12 at the bottom, on the same path.
- Outline: the hue × 0.5 at 1.2 px.
- Fold: the hue mixed 50 % toward white, at α 0.95.
- Card text: white with the card-shade halo, or `#2A1A50` on yellow and light hues.
- Number ink: white with a grape halo.
- Hour tags: `tag` (clear ice jelly) with Space Mono 10 px in `#3A2380`.

## 7. weather slot

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 12, 12, 12, 12 | the weather's now slot: clear tangerine jelly |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px, lavender), icon (`wx38`, candy gel), temperature (Mochiy Pop One 18 px, white).
- Now: the tangerine `nowslot`.

## 8. notes

**Painted:**

- Text: Fixedsys 16 px, white, grape halo.
- Cursor: a 3×16 tangerine bar.
- Heading: the title bar, "Notes".

## 9. Next up

**Painted:**

- Headline: Mochiy Pop One 26 px, with a tangerine ring.
- Rows: Space Mono 15 px time, jelly stations, Zen Maru Gothic Medium 15 px names.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Date: Mochiy Pop One 58 px with a grape drop.
- Weekday: Zen Maru Gothic Bold 28 px.
- "tomorrow": a tangerine jelly.
- Line: a 6 px clear candy tube, white to grape.
- Stations: jelly discs and squares, and white rings for feeds.
- Following days: Mochiy Pop One 14 px headings.

## 11. dialogs and Settings

**Painted:**

- Visuals: rounding 10.
- Buttons: the jelly 9-slices.
- Text fields: clear `rgba(255,255,255,.12)` with a 1.5 px lavender rim, rounded 8.
- Checkboxes: a rounded 14 px jelly with a white tick.
- Combo boxes: a jelly capsule with a down-chevron.
- Selection: tangerine.

## 12. fonts

**Painted:**

- Mochiy Pop One, for titles, the clock, headlines and temperatures (14 to 58 px): `ofl/mochiypopone/MochiyPopOne-Regular.ttf`.
- Zen Maru Gothic Medium, for names (15.5) and cards (12): `ofl/zenmarugothic/ZenMaruGothic-Medium.ttf`.
- Zen Maru Gothic Bold, for the date and the popup's weekday: `ofl/zenmarugothic/ZenMaruGothic-Bold.ttf`.
- Both families are CJK, so the files are 3.8 to 5.2 MB.
- All are SIL OFL 1.1.

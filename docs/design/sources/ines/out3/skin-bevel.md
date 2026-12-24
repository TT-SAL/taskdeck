# Skin sheet: BEVEL DELUXE

The classic two-pixel bevel window, grown up. It has a lilac-silver frame with a resize grip, a plum-to-orchid title strip with a pixel title and a small icon, square bevel controls, a toolbar grip on the top bar, an etched clock label, and sunken wells for the days. Everything is boxy and crisp, and nothing is shiny.

**The files.** The parts are in `out3/assets/bevel/`, and their numbers are in `manifest.json` there.

- A **9-slice** is drawn as nine quads. Its corners keep their size, its edges stretch along one axis, and its centre stretches both ways.
- Insets are given as **top, right, bottom, left**, in px.
- A **sprite** sheet is a fixed grid: one quad with its UV rectangle.
- **Painted** means egui shapes and text.
- The PNGs are 1:1, drawn with `TextureOptions::LINEAR` at whole-pixel positions.

## 1. backdrop treatment

**Painted:**

- Photo: the build's backdrop as it is (28 % brightness, σ 6.6 blur).
- Overlay: none.

## 2. top bar

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `button_normal.png` | 48×20 | 9-slice | 4, 4, 4, 4 | top-bar button, normal |
| `button_hover.png` | 48×20 | 9-slice | 4, 4, 4, 4 | top-bar button, hover |
| `button_pressed.png` | 48×20 | 9-slice | 4, 4, 4, 4 | top-bar button, pressed |
| `button_active.png` | 48×20 | 9-slice | 4, 4, 4, 4 | top-bar button, active |
| `quit_normal.png` | 48×20 | 9-slice | 4, 4, 4, 4 | Quit, normal |
| `quit_hover.png` | 48×20 | 9-slice | 4, 4, 4, 4 | Quit, hover |
| `quit_pressed.png` | 48×20 | 9-slice | 4, 4, 4, 4 | Quit, pressed |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 14 | top bar; a toolbar grip baked into the left inset |

**Painted:**

- Button labels: Fixedsys 16 px in `#21182E`; Quit is `#8A1F3A`.
- Padding: 9 px a side. Gap: 4 px. Height: 20 px, at y 2.
- The first button starts at x 18, after the grip.
- States: hover draws an orchid inner line; pressed and active are sunken.
- Active is the state for a button whose panel is open.

## 3. clock plate

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 120×64 | 9-slice | 8, 10, 10, 10 | the clock plate, hanging from the top bar; an etched label frame 5 px in |

**Painted:**

- Time: Silkscreen Bold 40 px, `#2A1F3A`, with a 1 px white emboss (+1, +1). It sits 16 px in and 12 px down.
- Day: Silkscreen Bold 16 px, `WEDNESDAY`.
- Date: Andika Bold 15 px, `#3A2E4A`.
- Both sit 22 px right of the time.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 40×40 | 9-slice | 6, 16, 16, 6 | window frame, 5 px; centre transparent; a resize grip baked into the bottom-right corner |
| `title_active.png` | 64×20 | 9-slice | 0, 8, 0, 8 | title strip, active window (plum to orchid) |
| `title_inactive.png` | 64×20 | 9-slice | 0, 8, 0, 8 | title strip, inactive window (greyed) |
| `controls.png` | 54×48 | sprite sheet | 18×16 cells | columns: fold, pin, close; rows: normal, hover, pressed |
| `winicons.png` | 80×16 | sprite sheet | 16×16 cells | title-bar icons: tasks, weather, notes, next up, day |

**Painted:**

- Frame band: 5 px.
- Title strip: 20 px, inside the frame.
- Icon: a 16 px sprite from `winicons` (tasks, weather, notes, next up, day).
- Title text: Silkscreen Bold 16 px in capitals, white, with a (1, 1) shadow at `rgba(20,10,30,.6)`. It starts 22 px in.
- Controls: three 18×16 sprites, 2 px apart.
- Body: `rgba(150,138,180,.20)` with a 1 px sunken edge, dark `rgba(20,10,30,.7)` at the top-left and light `rgba(255,255,255,.35)` at the bottom-right.
- Drop shadow: (0, 3), blur 10, black α 0.40.

## 5. task rows

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 4, 4, 4 | a task's due chip |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 4, 4, 4 | the overdue chip |

**Painted:**

- Ground: the window body.
- Rows: an etched separator, 1 px dark at α 0.45 plus 1 px light at α 0.16.
- Urgency: a raised 7×36 bar in the slot colour; sev0 is a sunken empty bar.
- Names: Andika 16 px, white, 20 px rows, Strong halo.
- Due chips: `chip` with Space Mono 12 px in `#21182E`.
- Overdue: `chip_overdue` with white text.
- Estimates (~4h): bare Space Mono 12 px in lilac.

## 6. calendar

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `cell.png` | 40×40 | 9-slice | 4, 4, 4, 4 | a day cell: a sunken well, square |
| `cell_hover.png` | 40×40 | 9-slice | 4, 4, 4, 4 | the hovered cell: raised, lighter |
| `cell_today.png` | 40×40 | 9-slice | 5, 5, 5, 5 | today: the well with an orchid rim |
| `tag.png` | 20×15 | 9-slice | 3, 3, 3, 3 | the hour tag on a card |

**Painted:**

- Weekday header: Silkscreen Bold 16 px (Mon…Sun), lilac-white, with a crisp 1 px shadow. Today's header sits on a `title_active` strip.
- Cells: the `cell` well, `cell_hover`, and `cell_today` (with an orchid rim).
- Card fill: the slot colour at α 0.92, muted:
  - sev0 `#4F5560`, sev1 `#C0504D`, sev2 `#4F9A5A`, sev3 `#4A5FB0`, sev4 `#C8B045`;
  - event `#7E5AA6`, team `#CF8240`, club `#88A97E`, holidays `#6D97C4`.
- Card outline: 1 px `rgba(20,10,30,.7)`, plus a 2 px inner highlight at white α 0.28 on the same path.
- Fold: the hue × 0.68 (the paper's back).
- Card text: white with the card-shade halo, or `#1E1728` on light hues.
- Number ink: white, with a dark plum halo.
- Hour tags: `tag` with Space Mono 10 px in `#21182E`.

## 7. weather slot

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 6, 6, 6, 6 | the weather's now slot, a sunken well |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px, lilac), icon (`wx38`), temperature (Andika Bold 19 px, white). All centred on the slot's axis.
- Now: the `nowslot` well.
- Day header: Silkscreen Bold 16 px, with "today" in Andika 14 px at the right and an etched rule.

## 8. notes

**Painted:**

- Body: the window body.
- Text: Fixedsys 16 px, white, Strong halo.
- Cursor: an 8×16 orchid block (`#B27BB5`).
- Heading: the title strip, NOTES.

## 9. Next up

**Painted:**

- Headline: Andika Bold 28 px, with an orchid ring mark.
- "then …": Andika 14 px, lilac.
- Rows: Space Mono 15 px time, a bevel station, Andika 15.5 px name, and "tomorrow" in Space Mono 11 px.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Window: the active title strip, with the day icon.
- Date: Silkscreen Bold 56 px with an orchid offset shadow (+3, +3).
- Weekday: Andika Bold 27 px.
- TOMORROW: a `title_active` plate.
- Strip: `wx26` icons.
- Line: a 4 px sunken groove.
- Stations: a bevel disc (due), a bevel square (plan), and a ring on a silver disc (feed).
- Names: Andika 16.5 px.
- Details: Space Mono 11 px caps in the hue mixed 50 % toward white.
- Following days: Silkscreen Bold 16 px headings.

## 11. dialogs and Settings

**Painted:**

- Visuals: square corners (rounding 0).
- Buttons: the same 9-slices as the top bar, through a custom `ui.add(SkinButton)`. egui's own Button can't take a 9-slice.
- Text fields: a sunken 1 px bevel on `rgba(20,10,30,.35)`.
- Combo boxes: a raised field with a bevel arrow button.
- Checkboxes: a 13 px sunken box with a pixel tick.
- Dialog windows: the same frame and title strip.
- egui's `Visuals` alone gives flat fills and one stroke, so the bevel's second edge needs a custom paint.

## 12. fonts

**Painted:**

- Silkscreen Bold, for titles, labels, the clock and the popup's date: `ofl/silkscreen/Silkscreen-Bold.ttf`. Use it only at whole multiples of its 8 px grid: 16, 40 and 56 px.
- Andika Regular, for names (16) and cards (12.5): `ofl/andika/Andika-Regular.ttf`.
- Andika Bold, for headlines (27 and 28), temperatures (19) and the date (15): `ofl/andika/Andika-Bold.ttf`.
- Kept: Fixedsys, Space Mono, and Anton 16 for card numbers.
- All are SIL OFL 1.1, from google/fonts.

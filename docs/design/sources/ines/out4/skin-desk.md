# Skin sheet: CONSOLE DESK

The wall is a console desk of CRTs: amber screens for the task list and the notepad, and cyan screens for the weather, Next up and the popup. They sit in painted console-steel housings with rounded glass and status lamps. Each header is a reverse-video line in VT323, and the top bar is a row of beige terminal keycaps. The calendar is the desk's main monitor, a large housing drawn under the cells.

**The files.** The parts are in `out4/assets/desk/`, and their numbers are in `manifest.json` there.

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
| `button_normal.png` | 48×20 | 9-slice | 5, 12, 5, 5 | a terminal keycap, normal; an amber lamp in the right inset (lit when active) |
| `button_hover.png` | 48×20 | 9-slice | 5, 12, 5, 5 | a terminal keycap, hover; an amber lamp in the right inset (lit when active) |
| `button_pressed.png` | 48×20 | 9-slice | 5, 12, 5, 5 | a terminal keycap, pressed; an amber lamp in the right inset (lit when active) |
| `button_active.png` | 48×20 | 9-slice | 5, 12, 5, 5 | a terminal keycap, active; an amber lamp in the right inset (lit when active) |
| `quit_normal.png` | 48×20 | 9-slice | 5, 12, 5, 5 | Quit, normal: a red-lamped keycap |
| `quit_hover.png` | 48×20 | 9-slice | 5, 12, 5, 5 | Quit, hover: a red-lamped keycap |
| `quit_pressed.png` | 48×20 | 9-slice | 5, 12, 5, 5 | Quit, pressed: a red-lamped keycap |
| `strip.png` | 40×24 | 9-slice | 4, 4, 4, 4 | the keyboard deck: painted steel |

**Painted:**

- Keycap legends: Fixedsys 16 px in `#2A271E`, with a light 1 px shadow.
- Padding: 8 px on the left and 15 px on the right, where the lamp sits.
- Quit: `#6A1A12` with a red lamp.
- Active: the amber lamp is lit.

## 3. clock readout

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `clockplate.png` | 160×64 | 9-slice | 14, 18, 14, 18 | the clock: an amber CRT in a steel housing |

**Painted:**

- Time: VT323 62 px, amber `#FFC266`, tracked 2 px, with a 10 px amber glow.
- Day: VT323 26 px, `WEDNESDAY`.
- Date: VT323 24 px in `#FFD08A`.

## 4. window chrome

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `frame.png` | 56×56 | 9-slice | 14, 14, 14, 14 | a CRT housing: painted console steel, 6 px, the glass rounded 10 inside, a status lamp top-left; centre transparent |
| `title_active_amber.png` | 48×18 | 9-slice | 0, 8, 0, 8 | the header line, reverse video, amber (active) |
| `title_inactive_amber.png` | 48×18 | 9-slice | 0, 8, 0, 8 | the header line, amber (inactive): outlined |
| `title_active_cyan.png` | 48×18 | 9-slice | 0, 8, 0, 8 | the header line, reverse video, cyan (active) |
| `title_inactive_cyan.png` | 48×18 | 9-slice | 0, 8, 0, 8 | the header line, cyan (inactive): outlined |
| `controls.png` | 48×42 | sprite sheet | 16×14 cells | three push-lamps on the housing (amber, green, red); rows: normal, hover, pressed |

**Painted:**

- Screen: amber `rgba(255,190,100,.16→.10)` or cyan `rgba(110,240,240,.15→.09)`, as a radial glow from the top-left, plus scanlines (black α 0.10 every 3 px) and a CRT vignette (an 18 px inset shadow). It is rounded 10 and inset 6 px.
- Title: a reverse-video bar (`title_active_<tint>`) running from x 12 to the lamps, 18 px tall.
- Title text: VT323 22 px in capitals, dark (`#1A1206` on amber, `#06201F` on cyan).
- Code: VT323 18 px. The codes are JOBS 16, ATMOS, LOG, NEXT and BAY 17.
- Inactive windows: an outlined bar with phosphor text.
- Controls: three push-lamps (amber, green, red).

## 5. task rows (the job queue)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `chip.png` | 24×19 | 9-slice | 4, 5, 4, 5 | a due chip: reverse-video amber |
| `chip_overdue.png` | 24×19 | 9-slice | 4, 5, 4, 5 | the overdue chip: reverse-video red |

**Painted:**

- Rows: a dashed amber line at α 0.28.
- Urgency: a 6×36 lamp bar in the slot colour, with a glow.
- Names: IBM Plex Mono 13.5 px on 18 px rows. Being mono, it fits about 28 characters a line, so the longest names lose their last word.
- Due chips: reverse-video amber.
- Overdue: reverse-video red.

## 6. calendar (the bays)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `housing.png` | 72×72 | 9-slice | 22, 22, 22, 22 | the main monitor around the calendar (drawn under the cells): painted steel, 8 px, rounded glass, two lamps |
| `cell.png` | 40×40 | 9-slice | 10, 10, 10, 10 | a day bay: a phosphor outline, rounded 8, light smoke |
| `cell_hover.png` | 40×40 | 9-slice | 10, 10, 10, 10 | the hovered bay: lit phosphor |
| `cell_today.png` | 40×40 | 9-slice | 10, 10, 10, 10 | today: an amber outline and lamp |
| `tag.png` | 20×15 | 9-slice | 3, 4, 3, 4 | the hour tag: a tiny amber readout |

**Painted:**

- Underneath: the `housing` 9-slice, the main monitor, around 262–1462 × 22–1106.
- Weekday header: VT323 24 px (Mon…Sun), cyan with a glow. Today's is a reverse-video amber block.
- Cells: `cell` (a phosphor outline, rounded 8), `cell_hover` (lit), and `cell_today` (amber, with a lamp).
- Bay codes: B01–B35.
- Card fill: the hue at α 0.58.
- Outline: the hue mixed 40 % toward white.
- Fold: the hue mixed 30 % toward white.
- Card text: IBM Plex Sans Condensed 12 px, white.
- Hour tags: `tag` (an amber readout) with Space Mono 10 px in amber.

## 7. weather slot (atmospherics)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `nowslot.png` | 32×32 | 9-slice | 9, 9, 9, 9 | the weather's now slot: a lit phosphor frame |
| `wx38.png` | 304×38 | sprite sheet | 38×38 cells | weather pictograms at 38 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- One column per slot: hour (Space Mono 11 px, cyan), icon (`wx38`, phosphor line art), temperature (VT323 30 px with a glow).
- Now: the `nowslot`.
- Day header: VT323 24 px.

## 8. notes (the log)

**Painted:**

- Text: the owner's Fixedsys 16 px.
- Line numbers: 01, 02 … in a dim gutter, with a 1 px rule. These are decoration; the text is the owner's own.

## 9. Next up (the countdown)

**Painted:**

- Headline: VT323 31 px, cyan, with a glow.
- **Countdown:** `T-09:44` in VT323 27 px, amber, at the right.
- Rows: IBM Plex Mono 13.5 px names.

## 10. popup (day list)

| file | size | kind | insets (t, r, b, l) or grid | what it is |
|---|---|---|---|---|
| `wx26.png` | 208×26 | sprite sheet | 26×26 cells | weather pictograms at 26 px: 01d, 01n, 02d, 02n, 03d, 04, 46, 03n |

**Painted:**

- Date: VT323 86 px, cyan.
- Weekday: IBM Plex Mono Medium 22 px.
- TOMORROW: a reverse-video amber chip.
- Line: 2 px of cyan with a glow.
- Stations: lamps.
- Names: IBM Plex Mono 14 px.
- Following days: VT323 22 px.

## 11. dialogs and Settings

**Painted:**

- Visuals: rounding 3.
- Buttons: keycaps.
- Text fields: an amber CRT tint with a 1 px phosphor rim and a block cursor.
- Checkboxes: a keycap with a lamp.
- Combo boxes: a keycap with a ▼.
- Lists: reverse-video selection.

## 12. fonts

**Painted:**

- VT323, for titles (22), the clock (62), headlines (31), temperatures (30) and the popup's date (86): `ofl/vt323/VT323-Regular.ttf`.
- IBM Plex Mono Regular and Medium, for names (13.5) and the popup (14 and 22): `ofl/ibmplexmono/IBMPlexMono-{Regular,Medium}.ttf`.
- IBM Plex Sans Condensed, for cards (12): `ofl/ibmplexsanscondensed/IBMPlexSansCondensed-Regular.ttf`.
- All are SIL OFL 1.1.

# PROOF: a short skin sheet

## The parts it would export, if chosen

| part | kind | size | notes |
|---|---|---|---|
| `tab_{normal,hover,pressed,active}`, `tab_quit_*` | 9-slice, insets 4 / 4 / 4 / 6 | 48×24 | clear film at 13 % (ruby at 62 % for Quit), a white keyline, a 4 px knife cut top-left, a 2 px drop; pressed loses the drop; active is a magenta film |
| `target_{14,24}` | sprite | 14, 24 | the registration target, in magenta (today, now) and in white (the clock) |
| `screen_dots` | tile, `Repeat` | 4×4 | one white dot on clear, tinted per feed by vertex colour; it fills feed cards and swatches |
| `wx26` | sprite sheet, 28 skies | 26 px | white-ink line skies, with yellow-ink suns and cyan-ink rain |
| `peel` | sprite | 10×10 | the folded corner: the film's pale back and its shadow line |
| crop marks, hairlines, stack edges, colour-bar patches | painted | – | 1 px white strokes at fixed offsets; the patches are rects in the sky's ink |
| card bodies | painted | 161×34 | a convex polygon (cut corner, optional peel notch); solid alpha, dashed stroke, or the dot tile |
| fonts | per skin | – | Encode Sans Condensed (Black, Bold, SemiBold), Encode Sans Semi Condensed (Regular, Medium), Space Mono |

## What the skin system has

- nine-slices and sprites;
- window chrome;
- a clock plate;
- picture cells;
- sprite skies;
- per-skin fonts.

## What it would need for this design

1. **A layout block per skin.**
   - PROOF moves the weather out of the right column into a strip across the top.
   - It narrows the right column to 356 and widens the calendar.
   - It changes the cell size and pitch (169×176 at 175×182) and adds a colour-key panel.

   Today the layout is fixed, so the skin would need rects for every panel, the calendar's origin, cell size, pitch and visible weeks, plus a toggle for which panels exist.
2. **A card renderer per skin, not just card colours.** PROOF cards are full-width strips with:
   - a time column;
   - a name over two rows;
   - a peel notch on tasks only;
   - no day number on the card (the folio is drawn by the cell);
   - a maximum of four per cell, then a stack edge and a "+n" slug.

   That is a different geometry, not a recolouring. A skin needs to choose a card *model*:
   - card width and height, and the maximum per cell;
   - where the time and the name go;
   - corner cut and peel, per card kind;
   - who draws the day number.
3. **A slot-to-material map.** Each of slots 0–5 and each feed maps to a *material*, not a colour:
   - `film(colour, alpha)`;
   - `clear(colour, dashed)`;
   - `screen(colour)`, which is the dot tile clipped to the card polygon.

   The rule for feeds ("screened in their own hue") must be expressible.
4. **Pattern fills.** A tiled texture clipped to a card or swatch polygon. egui can do it as a mesh with UVs on a `Repeat` texture, but the skin system needs it as a primitive.
5. **A small vocabulary of marks** that a skin can attach to any rect:
   - crop marks (length, gap, colour, width);
   - a registration target at "today" or "now";
   - stack edges;
   - slug text along a rect's edge.
6. **A weather layout mode:** a horizontal strip of 24 slots with sky swatches, beside today's column of tiles.
7. **Tracking** for titles and tabs (`extra_letter_spacing`), and a halo colour per text style. The halo becomes the "underbase".
8. **The popup's own film.** It is a sheet with a 32 % smoke base and a drop. Today it shares the window chrome.

## Cost per frame

About the same as today:
- crop marks are about 300 short strokes;
- 35 cells, 45 card polygons and their outlines;
- about 10 dot-tiled meshes for feed cards;
- 24 weather patches;
- text with the existing halo stamps.

There is no blur and nothing is baked per frame.

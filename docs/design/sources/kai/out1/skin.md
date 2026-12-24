# Skin sheet: LEADLIGHT

**Key to the columns:**
- **Have:** the skin system can do this today, with nine-slices and sprites, window chrome, a clock plate, picture cells, sprite skies and per-skin fonts.
- **New:** the app needs this added.

The texture files are in `assets/`; `bake.py` makes them.

## The parts

| part | how it is made | have / new |
|---|---|---|
| **Sash frame** (task list, calendar, right light, clock, transom) | A brass frame 7 px wide with a 12 px bottom rail (6 / 10 on the transom and clock), and a transparent centre. | Have: a nine-slice. |
| **Came strip** (every inner line) | A 2 to 6 px rect filled with a fixed cross-section gradient, in three tones: brass, gilded (today) and pale (hover). Horizontals are drawn after verticals, and a 4–5 px solder joint goes at each crossing. | New: a strip that stretches a 1-px gradient along one axis. It is cheap: a stretched sprite, but drawn per line. A joint is a sprite. |
| **Clear glass** | A warm smoke tint (α 0.08–0.16) plus `antique_draw.png` (faint vertical waves) plus a top sheen. | New: **tiled textures** with screen-anchored repeat. |
| **Smoked glass** (under lettering) | The same, with a smoke tint of α 0.34–0.44. | New: tiled textures, as above. |
| **Opal glass** (cards, keys, jewels, the task band, weather "now") | **The picture diffused**, then the glass colour, then a lighter core, then wisps and hammered texture, then an inner edge falloff. The diffused picture is the backdrop blurred again (σ 9), baked once when the backdrop changes and drawn with screen-space UVs. The colour is a vertical gradient from the body to 72 % of it, at α 0.86–0.95. The core is a radial lift of 30 % toward white at the top centre. The textures are `opal_wisps.png`, `hammer_lit.png` and `hammer_shade.png`. The edge falloff is an inset darkening of about 8 px. | New: a second baked backdrop, sampled in screen space under a shape. New: tiled textures. New: an inner-edge nine-slice or a gradient mesh. |
| **Reeded glass** (a feed's name piece) | The diffused picture, then a smoke tint of α 0.44, then `reed_lit.png` and `reed_shade.png` (6 px ribs). | New: as above. |
| **Cream, gold, dim** (jewels, chips, the today band, the "now" hour) | A gradient plus wisps. Gold is a diagonal gradient. | Have: a stretched sprite each. |
| **Bevel on keys** | An inset frame: a 3 px light facet top-left and a 3 px dark facet bottom-right, over opal glass. | Have: a nine-slice. |
| **Clock** | A border band with four 13 px gold jewels where its lines cross, and a smoked centre. | Have: clock plate, a nine-slice plus four corner sprites. |
| **Weather pictograms** | Leaded sprites: glass shapes with 1.6 px came outlines, for six codes. There is a day and a night cloud, at 28 px (frieze) and 24 px (popup). | Have: sprite skies. |
| **Fonts** | Della Respira, News Cycle Regular and Bold, Courier Prime. | Have: per-skin fonts. Tracking, 2.4–4 px on capitals, is egui's `extra_letter_spacing`. |
| **Lettering halo** | Cream text on clear or smoked glass uses today's halo stamps. Keys use a 1 px shadow. | Have. |

## What the skin system lacks

1. **A per-skin card palette.**
   - It holds six slot colours, plus the rule that a feed's colour appears **only in the time piece**, with its name on reeded glass.
   - Gold is reserved for the present, so it is not a slot colour.
2. **A new card and cell anatomy.** This is code in the calendar widgets, not paint:
   - the day jewel at the head of a stem;
   - fixed 50 px slots, so card lines align across a week;
   - the card split into a time piece (hour above minutes) and a name piece;
   - "+ n more" moved into the day band;
   - no fold and no rotated second number;
   - panes that share came, with no gaps between cells;
   - the gilded box for today and the pale one for hover;
   - a stepped heavy came along the month boundary.
3. **Tiled textures** (repeat mode), anchored to the screen so neighbouring pieces continue.
4. **A diffused picture under a shape:** a second, more blurred backdrop, baked once and sampled in screen space. The app's frost may already be most of this.
5. **Came as stretched gradient strips, with joints.** This is many small quads. Batched, it is about 400 for the screen.
6. **Layout changes:**
   - the weather becomes a 24-slot frieze across the calendar's head;
   - the right column holds Next up and the notes, and the popup replaces both;
   - the transom keys are sized to their labels, and the empty lights are cut on the calendar's pane lines.
7. **Not needed:** glows and blend modes. No blur is needed at runtime: the one blur is baked.

## Small notes

- News Cycle's `~` sits high, so task estimates are set as `≈ 4h`, in News Cycle, which has `≈`.
- The popup's notes keep the app's own text.
- Della Respira has no `’`, `→` or `≈`, so those are only ever set in News Cycle Regular.
- None of the three faces has `↻`, `☃`, `☐` or `◇`. They come from the app's fallback face, as they do today.

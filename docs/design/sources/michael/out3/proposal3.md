# One material for the whole wall (Michael, round 3)

Thank you, I'm glad option 2 landed.

The mismatch you see is real, and it is measurable. Every surface mixes the photograph in its own way:

| surface | what it paints | measured ground (luminance) |
|---|---|---|
| task rows | black α70 + frost | 7–27 |
| notepad | frost, no fill | about 11 |
| Next up | frost, no fill | about 33 |
| weather tiles | black α90 + frost | about 80 |
| calendar cells | no frost | about 20 |
| top bar | opaque grey | 27 |

On top of that, the edges come in 0.5, 1 and 1.5 pt, at alpha 40, 55 or 150, and the corner radii are 8, 14 or 15.

The photograph runs from very bright (top right) to very dark (bottom left), so any plain "frost × k" follows it. The fix is a single glass that pulls everything toward one dark ink:

**ground = 0.30 × frost × (1 − a) + ink × a**

That keeps the smear's colour but squeezes the brightness range from about 16 : 1 to about 3 : 1.

## The mockups

Each file is the whole screen repainted at the build's positions. The background is rebuilt from the photograph as the build draws it (0.28 × the photo blurred σ 6.6 + 20). As a check, `build/today.png` repaints today's look with the same renderer and matches `u-rest.png`.

- `option-A-one-glass.png`: at rest.
- `option-B-panes-and-board.png`: Thu 17 hovered, so the popup is up. **This is the one I recommend.**
- `option-B-at-rest.png`
- `option-C-edge-lit.png`: at rest.
- `option-B-with-plex.png`: B with the top-ranked faces.
- `typography-candidates.png`: the faces to try, each in both of its roles.

All of them keep Strong, and the soft-edge text drawing shows the same way.

## The pieces every option shares

**The glass,** one function for every pane. In egui, paint these in order:

1. the panel shadow: Strong, unchanged at (0,3), blur 20, spread 1, black α165;
2. a black base, α255;
3. `frost_shape(rect, r)`: the frost at the backdrop's tint, so 0.30 × the frost;
4. the ink: `INK = (16,20,22)` at alpha *a*;
5. the sheen: white α13 at the top, fading to 0 at 40 % of the height. That is a 4-vertex mesh with vertex alpha;
6. the edge: an inside stroke, white.

**The halo:** Strong's stamps, unchanged: 8 at 1.3 pt with α85, and 8 at 2.6 pt with α40. On cards, keep `OnGround`: the card's colour × 0.28 at 0.72 of each stamp.

**Radii:** 14 for panes and cells, 10 for rows, 12 for tiles. The cards keep theirs.

**One lightness for every card colour.** The palette's slot alphas run from 74 to 136, so yellow cards glow and blue ones sink. Instead, take the card's wash alpha from the hue's own lightness:

**a = clamp((T − g) / (L − g), a_min, a_max)**

where L = 0.299 r + 0.587 g + 0.114 b of the slot's colour, and g is the ground the card sits on. The values of T, g, a_min and a_max are given per option below. This replaces the slot alpha for cards only. It works with any colour scheme.

**The cards' animation is untouched.** Every card change below is a colour, a stroke or a halo inside the existing paint calls. No card changes its size, position, rows, fold geometry, number placement or motion.

## Option A: one glass

Every surface is the same glass, and each is still its own tile.

| surface | rect / radius | ink α | edge | sheen | shadow |
|---|---|---|---|---|---|
| top bar | 0,0 → 1920,22, radius 0 | 140 | a bottom hairline, white α26 | none | none |
| task rows | as now, radius 10 | 140 | 1 pt, white α41 | 13 | Strong |
| calendar cells | as now, radius 14 | 140, *with* frost | 1 pt, α41 | 13 | Strong |
| weather tiles | as now, radius 12 | 140 | 1 pt, α41; the now tile 1 pt, α217 | 13 | Strong |
| notes, Next up, popup | as now, radius 14 | 140 | 1 pt, α41 | 13 | Strong |
| hovered cell | | ink (70,76,80) at α158 | 1.5 pt, α107 | | |

**Cards:** the same shapes and the same fold. The wash uses T 64, g 14, between 0.30 and 0.80. The fold is the same hue at a + 0.12. The edge becomes 1 pt of the hue mixed 35 % toward white, at α102, in place of today's rgb(60,60,60).

**Trade-offs:**
- It is the simplest rule: one glass everywhere.
- But it is busy. About 75 framed tiles each carry an edge and a Strong shadow.
- The board gets darker (cells at about 14), so the cards jump forward.

## Option B: panes and a board (recommended)

There are two tiers, each consistent with itself. The side columns become glass **panes**. The calendar is the **board**, one step lighter and without shadows, so the cards stay the brightest thing on screen.

| surface | rect / radius | ink α | edge | sheen | shadow |
|---|---|---|---|---|---|
| top bar | 0,0 → 1920,22, radius 0 | 128 | a bottom hairline, white α26 | none | none |
| **task pane** | 8,28 → 264,1065, radius 14 | 128 | 1 pt, white α41 | 13 | Strong |
| **weather pane** | 1485,30 → 1907,606, radius 14 | 128 | 1 pt, α41 | 13 | Strong |
| notes | 1485,618 → 1907,829, radius 14 | 128 | 1 pt, α41 | 13 | Strong |
| Next up | 1485,842 → 1907,1065, radius 14 | 128 | 1 pt, α41 | 13 | Strong |
| popup | 1485,30 → 1907,829, radius 14 | 128 | 1 pt, α41 | 13 | Strong |
| calendar cells | as now, radius 14 | 77, **no frost** | 1 pt, white α33 | none | none |
| hovered cell | | ink (150,160,165) at α51 | 1.5 pt, α115 | | |

**Inside the task pane,** rows have no fill and no edge of their own.
- A 1 px hairline, white α19, separates rows: from the row's x + 12 to its right edge − 6, 3 px above each row.
- The urgency bar, the chip and the names stay as they are.
- The pane is painted once behind the `ScrollArea`, and the rows scroll inside it.
- A hovered row gets a band of white α15 instead of a frame.

**Inside the weather pane,** `paint_tile_ground` goes away and the slots are open: hour, icon and temperature as now.
- The icon gets a soft drop shadow (0,1), blur 2, black α140, instead of the frost square behind it, which you found "kind of bad".
- The now slot gets a fill of white α18, a 1 pt edge of white α107, and radius 12.
- A hairline of white α15 runs between tile rows.

**The notepad:** `Frame::NONE`, with the glass painted under it.

**Cards: stained glass.**
- The wash uses T 60, g 20, between 0.32 and 0.78.
- A sheen of white α26 at the top, fading to 0 by 45 % of the card's height.
- **The bent edge is a lit fold:** the hue mixed 30 % toward white, at min(1, a + 0.22).
- The edge: 1 pt of the hue mixed 35 % toward white, at α140.
- Text: white α237.
- **The double number is as today:** Anton 16, white for today, grey 150 for other days.

**Trade-offs:**
- This fixes exactly what you named: the task column and the notepad are now the same glass as Next up and the popup.
- The weather loses its tiles' "effect behind the icons".
- The calendar reads as one board under the panes.
- It is more code than A, because the task column and the weather each become one pane.

## Option C: edge-lit cards (bolder)

C uses B's panes and board. The cards turn into **dark glass lit from their edges**, like edge-lit acrylic. This is Strong's glow, carried into the colour itself.

- **Body:** (12,14,16) mixed 16 % toward the hue, at α204.
- **Inner glow:** egui cannot blur, so stroke the card's outline three times, inside the clip: 9 pt at the hue α35, then 5 pt at α70, then 2.4 pt at α200. The outer half of each stroke spills onto the cell as a soft neon. The mockup's version is a σ 4.5 blur clipped inside.
- **Edge:** 1.2 pt of the hue mixed 25 % toward white, at α230.
- **The fold** is filled solid with the hue mixed 12 % toward white, at α242, so the bent edge is the brightest part of the card.
- **The double number** gets a glow in its card's hue (mixed 20 % toward white, at α230) under the usual halo.
- **Text:** white α237.

**Trade-offs:**
- It has the least colour mass and the strongest single identity.
- Colour is still read from across the room through the folds and edges, but less from the card's area.
- It costs about 3 strokes more per card.

## Typography

Times stay in Space Mono. The menu, buttons, Settings and the notepad stay in Fixedsys. Each candidate below is used twice: in names (the task rows, the popup, Next up) and in the cards' text.

**What this screen asks of a face:**
- With coverage^0.8 and light hinting, thin strokes fade, so the face needs sturdy, even stems.
- It needs a large x-height and open apertures to be read from across the room.
- I, l and 1 must differ, as must 0 and O.
- For the cards, it should have a narrower sibling, so more of each name fits a 136 px row at the pinned 13 px pitch.

All of these are SIL OFL, and each link below was fetched and returned 200 today.

| rank | face (names / cards) | why this screen | names | cards | static Regular TTF |
|---|---|---|---|---|---|
| **1** | **IBM Plex Sans / IBM Plex Sans Condensed** | Engineered and technical, so it sits naturally beside Space Mono and Fixedsys. I, l and 1 and 0 and O all differ, the stems are sturdy, and the Condensed cut fits about 15 % more per card row. | 15 px | 12 px | `IBM/plex` → `packages/plex-sans/fonts/complete/ttf/IBMPlexSans-Regular.ttf` and `packages/plex-sans-condensed/fonts/complete/ttf/IBMPlexSansCondensed-Regular.ttf` |
| 2 | Barlow / Barlow Semi Condensed | California highway-sign roots, so it reads at a distance. Its slightly rounded corners suit the soft edges. It is a width family, like the Lexend widths you have used, and fits the most text per card row. **I and l are identical.** | 16 px | 12 px | `jpt/barlow` → `fonts/ttf/Barlow-Regular.ttf`, `fonts/ttf/BarlowSemiCondensed-Regular.ttf` |
| 3 | Space Grotesk | Space Mono's own proportional sibling, so a name and its time read as one family. It has character without being a display face. It is wider, so it fits fewer characters per card row. | 15 px | 11.5 px | `floriankarsten/space-grotesk` → `fonts/ttf/static/SpaceGrotesk-Regular.ttf` |
| 4 | Mona Sans / Mona Sans SemiCondensed | GitHub's screen grotesque. It is very crisp at small sizes and comes in a full set of widths, from Condensed to Expanded. It is neutral, and I and l are close. | 15 px | 11.5 px | `github/mona-sans` → `fonts/static/ttf/MonaSans-Regular.ttf`, `fonts/static/ttf/MonaSansSemiCondensed-Regular.ttf` |
| 5 | Fira Sans / Fira Sans Condensed | Made for small phone screens. It is humanist and very legible, its l has a tail, and it has a good Condensed cut. It is the warmest and least "tech" of the six. | 15 px | 12 px | `mozilla/Fira` → `ttf/FiraSans-Regular.ttf`; Condensed: `google/fonts` → `ofl/firasanscondensed/FiraSansCondensed-Regular.ttf` |
| 6 | B612 | Made for Airbus cockpit displays: the most distinct letters of all six. It is wide, so it suits names better than cards. | 14 px | 10.5 px | `google/fonts` → `ofl/b612/B612-Regular.ttf` |

`typography-candidates.png` shows each one in its roles on option B's glass, with today's Atkinson + Lexend on the far right for comparison. Each column has four task rows (the last one is an "Il1 0O rn m" test), two popup rows, and six cards at their real 136×60 size.

## Recommendation

**Option B, panes and a board, with IBM Plex Sans in names and IBM Plex Sans Condensed on the cards.**

- B fixes what you named: the task column and the notepad become the same glass as Next up and the popup, instead of dark slabs.
- It turns the left and right columns into two matching panes around one calm board.
- It keeps the cards' bent edge, double number and animation exactly, and gives them stained glass of even lightness.

C's edge-lit cards are the bolder card to try on the same panes. They are worth a toggle like F8 to F10, because B and C differ only in the card painter. If Plex feels too engineered once it's on the wall, Barlow is the next one to try.

## Files

All under `out3/`:

- **Mockups:** the six PNGs above.
- **Mockup source:**
  - `options.html`: `?opt=today|A|B|C`, `&hover=1`, `&font=plex|barlow|spacegrotesk|mona|fira|b612|inter`, `&legend=0`;
  - `wall.js`: the painters in the build's coordinates, and every material number;
  - `wall.css`;
  - `pop3.js`: the popup and Next up painters;
  - `type.html`: the face specimens.
- **In `build/`:**
  - `render.js`;
  - `backdrop.png` and `frost_raw.png`: the background and the frost, rebuilt as the build makes them;
  - `today.png`: the renderer's check against `u-rest.png`;
  - `fonts-dl/`: the six fetched faces plus the condensed cuts, one folder each.

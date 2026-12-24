# Three retro skins for TaskDeck (Michael, round 4)

Each skin is a whole main screen, at the build's positions:
- layout A / option 2;
- 1920×1080 at 100 %;
- now is Wed 16 Dec, 20:15.

All three draw on the craft of late-90s and early-2000s skinned software. None of them uses another product's artwork, layout, name or logo. Each skin brings **its own faces**, chosen for its material and clearly different from the other two.

| | material | light | names | cards' text | readouts |
|---|---|---|---|---|---|
| **1 · Machined** | brushed gunmetal, bolted modules, chrome-ringed screens | amber LCD | Chakra Petch (squarish techno) | Rajdhani (condensed techno) | DSEG7 / DSEG14 segments |
| **2 · Phosphor** | black smoked acrylic, hex mesh, scanlines | cyan VFD and deep neon | DotGothic16 (dot matrix) | Share Tech Mono (techno mono) | DSEG7 / DSEG14 segments |
| **3 · Pixel Forge** | your photograph dithered to pixel art, bevelled pixel windows | none: a fixed 14-tone night palette | Fixedsys (bitmap) | Departure Mono (11 px bitmap mono) | Fixedsys at 32 px |

## Files

All in `out4/`:

- Whole screens:
  - `skin-1-machined-rest.png`, `skin-1-machined-popup.png`
  - `skin-2-phosphor-rest.png`, `skin-2-phosphor-popup.png`
  - `skin-3-pixel-forge-rest.png`, `skin-3-pixel-forge-popup.png`
  - The popup versions show Thu 17 hovered.
- Detail sheets:
  - `skin-1-machined-details.png`, `skin-2-phosphor-details.png`, `skin-3-pixel-forge-details.png`.
  - Each crop appears at **1:1** (left) and at **2×, nearest-neighbour** (right). The crops are: the menu buttons; the clock and Quit; two task rows; Wed 16 and Thu 17 with their cards; weather slots with the now slot; Next up; and the popup's date, strip and metro line.
- Source:
  - `skin.html` takes `?skin=machined|phosphor|pixel&hover=1`.
  - `skins.js` holds every number below.
  - `skins.css`.
  - `build/maketex.py` makes the textures.
  - `build/sheets.py` makes the sheets.
  - `build/tex/`: the baked textures.
  - `build/fonts-dl/`: the faces, one folder each.

## What all three keep

**The cards.** No card changes its size, position, rows, motion, fold geometry or number placement. A skin changes only what each card's existing paint calls draw:
- the body's fill;
- the fold's fill (the bent edge);
- the outline stroke;
- the text colour and its halo or shadow;
- the colours of the two numbers and their halos.

In every mockup the notch, the fold triangle, both day numbers (the turned one included) and the hour pills stay exactly where `calendarwidgets.rs` puts them.

**The metro line.** The popup is the same `paint_day_list`:
- the time column;
- the line;
- one station per thing, each still in its own calendar or palette hue;
- the name;
- the detail line.

Only the inks change: the panel's white text takes the skin's light, and the line takes the skin's colour.

**Positions.** Every surface keeps option 2's rectangles:

| surface | rectangle |
|---|---|
| task column | 6,28 → 266,1068 |
| cells | 160×215, pinned |
| weather | 1485,30 → 1907,606 |
| notes | 1485,618 → 1907,829 |
| Next up | 1485,842 → 1907,1065 |
| popup | 1485,30 → 1907,829 |
| top bar | 22 px |

**Times.** List times stay in Space Mono in Machined and Phosphor. Pixel Forge sets them in Fixedsys, so nothing anti-aliased sits next to its bitmap type. Segment digits are only used for instrument readouts: the clock, temperatures, the "free" readout and the popup's date.

**Crisp at 100 %, and how it maps to egui 0.35:**
- **Positions.** Every texture is drawn at whole-pixel positions, at 1× or exactly 2× its texel size.
- **Filtering.** Photographic textures (brushed metal, grain) use `TextureOptions::LINEAR` with wrap `Repeat`. Pixel textures (the dither, the checker, the title strip, the 24 px icons) use `NEAREST`.
- **Lines.** 1 px lines are axis-aligned at integer rects with `StrokeKind::Inside`.
- **Pixel Forge's feathering.** Pixel Forge turns tessellation feathering off (`tessellation_options.feathering = false`) only for its own shapes, which are painted in their own pass. Its diagonals then stair-step like pixel art.
- **No blur at run time.** Every glow is either stacked strokes, text stamps (the way Strong's halo is drawn today), or baked. Every inner shadow is a baked 9-slice.

**What a frame costs.** Nothing here changes when TaskDeck repaints: it still redraws only on input and on its timers. One full repaint is roughly:
- 150–250 textured quads;
- 300–400 strokes;
- 2–4× the glyph quads of today. The glyph count grows because glows and LCD ghosts are extra text stamps.

That is under a millisecond of tessellation and trivial GPU work: no blur, no render-to-texture, no shaders. The baking happens once, at load or when the photograph changes, like today's frost:
- the dither: about 15 ms for 960×540;
- rasterising the icons to 24 px;
- the textures, shipped as PNGs.

## 1 · Machined: gunmetal, bolts and amber LCDs

**The idea.** TaskDeck as an instrument. The board is a window cut into a brushed-gunmetal chassis, looking out onto your photograph. Around it, bolted modules carry recessed amber LCD screens. The cards are enamel badges whose bent corner shows the brushed metal on their back. It is the most "baked hardware" of the three, and the closest to the detailed skins you described.

**Palette:**

| part | colour |
|---|---|
| chassis and plates | brushed gunmetal about rgb(62–70,64–72,66–75) |
| raised bevel | 1 px white α61 top-left, 1 px black α140 bottom-right, 1 px #08090a outline |
| screens | #120b04 to #24170a (radial) |
| amber light | rgb(255,176,60); dim at α0.62 |
| unlit segments | amber α0.07 |
| engraved labels | #bfc3c7 with a 1 px highlight below and a 1 px shadow above |
| Quit | an oxblood cap, #8e3b32 to #5e231d |

**Baked textures:**

| texture | size and use |
|---|---|
| `brushed_gunmetal.png` | 512×256, seamless (made by `maketex.py`). Tiled under the whole chassis, and under each module offset by its own position so the brushing runs on across the plates. |
| inner-shadow 9-slice | 32×32 with 8 px borders: under each screen and under the board window |
| LCD dot grid | 3×3 alpha texture, tiled at α0.30 |
| screw | 8×8, with four rotations |
| weather icons | rasterised once to an alpha mask and tinted amber by vertex colour |

**Painted parts:**
- the screen rects and their 1 px bevels;
- a 4-vertex mesh for the glass glare, white α18 to 0 at 162°;
- the LED urgency lights: a 4×37 rounded rect in the hue lifted 25 % toward white, with three glow strokes;
- the LCD chips;
- the top bar's bevelled pill buttons. Each is a gradient mesh from #61666b to #3d4145, with a 1 px white α77 top line and a black α115 bottom line.

**The cards (enamel):**
- **Body:** a vertical gradient mesh, from the hue lifted 10 % toward white to the hue darkened 30 %, at α237. The gradient uses vertex colours on the tessellated card path.
- **Shine:** a 3 px white stroke inside the outline, fading from α140 to 0 over the top 18 %.
- **The bent edge:** the fold triangle shows the brushed texture (UV-mapped), darkened by α46, with a 0.8 pt white α90 crease.
- **Outline:** 1 pt, rgba(8,8,9,.9).
- **Text:** rgba(255,250,240,.97) with the card-shade halo, as today.
- **Both numbers:** stamped, #fff for today and #c9cbcd otherwise, with a 1 px black α217 shadow above and a 1 px white α56 highlight below.
- **Hour pills:** amber LCD chips.
- **Cells:** engraved panes over the photograph, rgba(8,9,10,.38) with 1 px groove lines. A hovered cell gets an amber backlight: α0.13 fill, a 1 px α166 ring, and a 12 px glow made of strokes.

**Faces (all SIL OFL):**

| role | face | size | file |
|---|---|---|---|
| names (tasks, popup, Next up) | **Chakra Petch** Regular | 15 px, 20 px lines | `google/fonts` → `ofl/chakrapetch/ChakraPetch-Regular.ttf` |
| cards' text | **Rajdhani** Regular | 13 px on the 13 px row pitch (its x-height is small, so 13 here reads like 11 elsewhere) | `google/fonts` → `ofl/rajdhani/Rajdhani-Regular.ttf` |
| engraved labels | **Michroma** | 9–10 px capitals, letter-spaced 1.6 | `google/fonts` → `ofl/michroma/Michroma-Regular.ttf` |
| readouts | **DSEG7 Classic Bold** and **DSEG14 Classic Bold** | 13–50 px | `keshikan/DSEG`, release v0.46 zip: `fonts-DSEG_v046/DSEG7-Classic/DSEG7Classic-Bold.ttf` and `…/DSEG14-Classic/DSEG14Classic-Bold.ttf` |

The menu and the notes stay in Fixedsys. The notepad's rules sit exactly under each 16 px Fixedsys line.

## 2 · Phosphor: black smoked acrylic, VFD cyan, deep neon

**The idea.** Night instruments. The photograph is dimmed to 48 % behind scanlines. The panels are black smoked acrylic with a hex mesh behind cyan vacuum-fluorescent text. The cards are your neon, made deeper, darker and more spread, as you asked after round 3. It is the darkest of the three, so it is best at night across a room.

**Palette:**

| part | colour |
|---|---|
| chassis | the photograph × 0.48, then 1 px black α51 scanlines every 3 px |
| panels | grain about rgb(12–15,13–16,14–17), a 1 px top edge rgba(150,255,240,.20), a 1 px black outline |
| VFD light | rgb(112,250,232) |
| names | rgb(222,250,246) |
| Quit | a coral LED |

**Baked textures:**

| texture | size and use |
|---|---|
| `grain_black.png` | 256×256, tiled |
| `hexmesh.png` | 12×14, a 1 px mesh tiled at α0.075 on readouts and α0.035 on lists |
| scanlines | a 1×3 texture tiled at α0.22 |
| weather icons | baked to an alpha mask, tinted cyan |

**Painted parts:**
- **Every glow** is either text stamps (the halo machinery, recoloured: 8 stamps at 2 px α0.85, 8 at 6 px α0.5, 8 at 14 px α0.25) or stacked strokes.
- **Menu buttons:** text with a 6 px LED dot and a glow of two strokes.

**The cards (deep neon):**
- **Body:** (3,5,7) mixed 10 % toward the hue, at α230. That is darker than round 3's.
- **Tube:** a 2 pt outline in the hue lifted 35 % toward white, plus a 0.7 pt white α166 core.
- **Bloom:** spread outside and in. In egui these are stacked outline strokes:

  | width | alpha |
  |---|---|
  | 24 pt | α15 |
  | 16 pt | α26 |
  | 10 pt | α46 |
  | 6 pt | α90 |

  These stand in for the mockup's σ 5 and σ 11 blurs. The outer half of each stroke spills onto the cell.
- **The bent edge:** filled solid with the hue lifted 25 % toward white, plus its own 6 pt bloom stroke.
- **Both numbers:** glow in the card's hue: stamps at 3, 9 and 18 px.
- **Text:** white, with Strong's black halo, so it reads on the dark body.
- **Cells:** rgba(1,3,5,.64) with a 1 px cyan α26 edge. A hovered cell gets a cyan α191 ring with a 16 px glow.

**Faces (all SIL OFL):**

| role | face | size | file |
|---|---|---|---|
| names | **DotGothic16** Regular, a dot-matrix face | **16 px only**, or 32 px for the popup's weekday. It stays on its own 16 px grid, so it stays sharp. | `google/fonts` → `ofl/dotgothic16/DotGothic16-Regular.ttf` |
| cards' text | **Share Tech Mono** | 11 px | `google/fonts` → `ofl/sharetechmono/ShareTechMono-Regular.ttf` |
| readouts | **DSEG14 / DSEG7 Classic Bold** | | as in Machined |

Labels and the menu are in Fixedsys. An alternative for the names is **VT323** (`ofl/vt323/VT323-Regular.ttf`), a terminal face, at 20 px.

## 3 · Pixel Forge: pixel art, baked from your own photograph

**The idea.** TaskDeck as hand-made pixel art. At load, your photograph is dithered once to a 14-tone night palette (Bayer 4×4, at half size, shown at 2× nearest). Every surface is a bevelled pixel window with a dithered title strip and a small lamp and pin. It is the most "baked and hard to change after the fact", and the cheapest to draw.

**Palette:**

| part | colours |
|---|---|
| ink and slate | #0b0d12, #141824, #1d2333, #283048, #3a4562, #52608a, #7c8db8, #a9b7d9, #e6ecf7 |
| sand | #f0d79a |
| amber | #e0a04a |
| sea | #4a9aa0 |
| oxblood | #6b2f2a |
| greens and browns (dither only) | moss, pine, umber |

**Windows:**
- A raised 2 px bevel: 1 px #7c8db8 and 1 px #52608a top-left, 1 px #0b0d12 and 1 px #283048 bottom-right.
- A 1 px #0b0d12 outline, and a hard 3 px shadow at α191.
- Wells: a 1 px sunken bevel.

**Baked textures:**

| texture | size and use |
|---|---|
| `dither_photo.png` | made at load: 960×540, drawn at 1920×1080 with `NEAREST` |
| `pixel_title.png` | 16×18 dithered strip, tiled |
| fold checker | 2×2: the hue lightened and the hue darkened |
| weather icons | rasterised to 24×24, drawn at 48×48 with `NEAREST`, so they become pixel art |

**The cards (pixel):**
- **Body:** a flat fill: the hue mixed 35 % toward #1d2333.
- **Bevel:** inside the outline, 1 px of the fill lightened 35 % top-left, and 1 px of the fill darkened 45 % bottom-right.
- **The bent edge:** dithered with the 2×2 checker, so its diagonal stair-steps.
- **Outline:** a 1 px #0b0d12 outline.
- **Both numbers:** Anton, as today, with a hard 1 px #0b0d12 shadow instead of the halo.
- **Text:** #f2f5fb with a hard 1 px shadow.
- **Hour pills:** square, #0b0d12, with sand text.
- **Cells:** rgba(20,24,36,.80) with a 1 px sunken bevel. A hovered cell is raised: #a9b7d9 top-left and #0b0d12 bottom-right.

**Faces:**

| role | face | size | file |
|---|---|---|---|
| names, labels and times | **Fixedsys Excelsior** | 16 px; 32 px for headlines | already in the app, `FSEX300.ttf` |
| cards' text | **Departure Mono** Regular, drawn on an 11 px pixel grid | 11 px on the 13 px row pitch | `rektdeckard/departure-mono` → `public/assets/DepartureMono-Regular.otf` (SIL OFL) |

Departure Mono's file is an OTF, and egui's ttf-parser reads CFF fonts. I could not confirm a TTF of it at a stable path.

## Recommendation

**Build Machined first.** It answers what you asked for most directly: an extremely detailed, baked, made-for-this-app skin, with bevels, screws, chrome-ringed screens and LCD readouts. It also keeps your photograph as the view through the board window, and its amber light reads warm and calm on a wall at night.

**Build Phosphor second.** It is the deeper, more spread neon you asked for, on a fully dark instrument face, and its cards are the neon trial taken all the way.

**Keep Pixel Forge as the wild card.** It is the most original and the cheapest, but the furthest from today.

All three share one layout and one set of paint calls, so one `Skin` value can carry them. A skin is about 15 colours and strokes per surface, a handful of baked PNGs, and its three faces. They could then sit behind a key, like the trials, so you can compare them on the wall itself.

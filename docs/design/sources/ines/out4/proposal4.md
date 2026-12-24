# Console skins (Ines, round 4)

You want to feel plugged in at a critical terminal in a bunker. My references were the physical monitors: worn bezels, cyan beside amber, a desk of screens, and the red and green line-art display.

The references are dark: mean luma 16 to 28, on black. TaskDeck's surroundings are your picture, so I translated the mood rather than the darkness:
- **thin bezels;**
- **see-through screens;**
- **the glow in lines, lamps and type, not in black fields.**

Nothing here is copied, traced or taken from the references (not their layouts, labels or names).

All three are skins, built only from their exported parts. These are 9-slices and sprites in `assets/<skin>/` with a `manifest.json`, and the screens are drawn from those PNGs.

## The three skins

| | in one line | type |
|---|---|---|
| **1 · BEZEL** | every window is a cyan screen in a worn gunmetal bezel: chamfered corners, screws, an orange LED lip with small keys, header tabs with a cut corner; the top bar is a rail of hardware keys with lamps | Tomorrow |
| **2 · CONSOLE DESK** | a desk of CRTs: amber screens for the tasks and notes, cyan for weather, Next up and the popup, in painted console steel with rounded glass and lamps; reverse-video headers; beige terminal keycaps; the calendar is the desk's main monitor | VT323, IBM Plex Mono, IBM Plex Sans Condensed |
| **3 · HUD** | line art only: red chamfered outlines with green inner lines, ticks, hexagons, corner-bracket bays, a red ruler over the calendar, hexagon stations; 4 % screens with a dot grid, so the picture shows everywhere | Electrolize, Saira Semi Condensed |

**TaskDeck mapped onto the console.** The real labels stay readable. The invented codes are small and dim, and they are decoration.

| TaskDeck | as a console | decoration added |
|---|---|---|
| task list | a job queue | `Q 16` (BEZEL), `JOBS 16` (DESK), `QUEUE 16` (HUD); urgency as an LED bar or hex stem |
| calendar days | bays | corner brackets; codes B01–B35, Space Mono 8 px at the cell's bottom-left |
| weather | an atmospherics module | `ATM-2` / `ATMOS` / `ATM`; every slot one centred column (hour, icon, temperature) |
| Next up | a countdown | a readout `T−09:44` beside "Free for 9 h 44 min" |
| notes | a log | line numbers 01–03 in a dim gutter, a block or bar cursor; the text is the owner's own, in Fixedsys |
| top bar | hardware keys | gunmetal keys with lamps (BEZEL), terminal keycaps (DESK), line keys (HUD) |
| clock | a big readout | at the top right: Tomorrow 40 px, VT323 62 px, or Electrolize 42 px |

**Kept as before:**
- **Layout:** the 24 px top bar; the clock plate at 1485–1907 × 0–64, which moves the weather window to y 72; the popup at 72–829, replacing the weather and the notepad while it is up.
- **Cells and motion:** the cells keep their size and pitch (160 × 215 at 170 × 225), and the motion is untouched.
- **Cards:** only the fill, outline, fold colour, text and hour tags change.
  - Card fills are see-through: α 0.60 (BEZEL), 0.58 (DESK), 0.44 (HUD).
  - BEZEL's inner glow is a stroke on the card's own path.

## Screens and sheets

All are 1920×1080 at 1:1:
- `<skin>-rest.png`
- `<skin>-popup.png` (Thu 17 hovered)
- `<skin>-standin-rest.png`
- `<skin>-standin-popup.png`

The stand-in is laid brighter than the build lays the photo (42 % against 28 %), as a harder legibility test.

`<skin>-detail.png` is the 1:1 sheet:
- 1:1 crops and 2× insets: the keys, the clock, a header with its controls, a window corner, two bays, the weather, Next up, and the popup;
- the faces set live at 1:1;
- the skin's own files at 1:1 on a checkerboard.

## Brightness

Mean luma, 0 to 255, on the photo unless marked:

| | whole screen | whole screen (stand-in) | screen body | header | clock | top bar | bays |
|---|---|---|---|---|---|---|---|
| refs 3 / 6 / 8 | 28 / 28 / 16 | – | – | – | – | – | – |
| today (`u-rest.png`) | 43 | – | 11 | – | – | – | – |
| 1 · BEZEL | **56** | 77 | 45 | 89 | 93 | 65 | 34 |
| 2 · CONSOLE DESK | **59** | 80 | 47 | 86 | 104 | 86 | 38 |
| 3 · HUD | **50** | 74 | 37 | 50 | 60 | 68 | 32 |

- All three are inside 45 to 90, and nothing large passes 170. The brightest parts are DESK's beige keycaps, which are 20 px tall.
- None comes near the references' black.
- HUD's body reads 37 because it barely tints the picture: that is the backdrop itself.

## What does not fit the twelve parts

- **Extra parts:**
  - BEZEL's `lip`, the fixed-size LED and key ornament centred on each bezel's lower lip. A 9-slice can't hold a centred ornament without stretching it.
  - DESK's per-tint header bars (`title_*_amber`, `title_*_cyan`).
  - DESK's `housing`, the main monitor under the calendar.
- **Header tabs** (BEZEL, HUD) are sized to their text, not the window: the renderer measures the label and draws the 9-slice to that width. DESK's bar runs the full width.
- **Painted decoration:** the bay codes, the log's line numbers and gutter, the countdown readout, and HUD's ruler above the calendar.
- **No blur anywhere.** The glows are CSS here. In egui they are a second, wider, low-alpha stroke or a halo stamp, which costs a few strokes per item.
- **DESK's mono names:** IBM Plex Mono fits about 28 characters a line in the task list, so the longest names lose their last word.
- **Cell fade-in:** the cells' fade-in alpha has to multiply into the cell 9-slices, as in round 3.

## Fonts

All are SIL OFL 1.1 static TTFs from google/fonts; I checked each licence field.

| skin | file | role and sizes |
|---|---|---|
| BEZEL | `ofl/tomorrow/Tomorrow-{Regular,SemiBold,Bold}.ttf` | names 15; cards 11.5; titles SemiBold 13 tracked; clock 40; headline 24; temperatures 19; popup date Bold 52 |
| CONSOLE DESK | `ofl/vt323/VT323-Regular.ttf` | titles 22; clock 62; headline 31; temperatures 30; popup date 86 |
| | `ofl/ibmplexmono/IBMPlexMono-{Regular,Medium}.ttf` | names 13.5; popup names 14; popup weekday Medium 22 |
| | `ofl/ibmplexsanscondensed/IBMPlexSansCondensed-Regular.ttf` | cards 12 |
| HUD | `ofl/electrolize/Electrolize-Regular.ttf` | titles 13 tracked; weekdays 14; clock 42; headline 25; popup date 56 |
| | `ofl/sairasemicondensed/SairaSemiCondensed-{Regular,Medium,SemiBold}.ttf` | names 16; cards 12.5; temperatures 19; popup weekday 25 |

Kept in all three: Fixedsys (keys, the log), Space Mono (times) and Anton 16 (card numbers).

## My pick, and the cheapest

**My pick is 1 · BEZEL.**
- It is the one that feels like the bunker terminal you described, and the one closest to the monitors you sent.
- It keeps the coherence you liked in BEVEL: one material, one accent pair (cyan and orange), and every part the same family.
- It stays see-through and calm: whole screen 56, screens 45.

CONSOLE DESK is the "analog mainframe" alternative, the warmest and most characterful. HUD is the lightest touch.

**The cheapest to build is 3 · HUD:**
- its parts are thin line 9-slices with no textures;
- it could even be painted entirely with egui strokes, without PNGs.

BEZEL is next: a textured 9-slice per part plus one fixed ornament. CONSOLE DESK costs the most: two tint sets, the housing, and the CRT vignette.

## Files

All under `SCRATCH/ines/out4/`:

- **Proposal:** `proposal4.md`.
- **Skin sheets:** `skin-bezel.md`, `skin-desk.md`, `skin-hud.md`.
- **Screens:** `{bezel,desk,hud}-{rest,popup,standin-rest,standin-popup}.png`.
- **Detail sheets:** `{bezel,desk,hud}-detail.png`.
- **Skin files (`assets/`):**
  - `assets/<skin>/` holds the PNGs and `manifest.json`, ready for the app;
  - `assets/tex/` holds `gunmetal.png` and `steel.png`;
  - the backdrops are `backdrop_photo.png`, `backdrop_standin.png` and `standin_source.png`.
- **Source (`src/`):**
  - `parts.js`, `parts.html` and `exportparts.js` draw and export the parts;
  - `skin4.html?skin=bezel|desk|hud&hover=1&bg=photo|standin` renders a screen, using `screen4.js`, `skins4.js` and `skin4.css`;
  - `sheet4.html`, `renderall4.js` and `rendersheet4.js` make the screens and detail sheets;
  - `bake4.py` makes the textures, and `skinsheets4.py` writes the skin sheets.
- **Fonts (`fonts/`):** the TTFs above.

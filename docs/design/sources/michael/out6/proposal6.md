# Three media-player and hardware skins (Michael, round 6)

Each design is a **skin**, built only from a fixed set of parts: 9-slice PNGs, sprite sheets and painted numbers. The mockups are assembled from the very PNGs in `assets/`, so what you see is what the skin system would load.

| | the look | type | my verdict |
|---|---|---|---|
| **HI-FI STACK** | brushed-aluminium separates: rack-ear title strips with slotted screws, teal VFD segment clock, amber LEDs, a backlit **VU meter** in Next up, rack-slot cells | Electrolize and Michroma | **my pick** |
| **SPECTRUM** | a visualiser player: indigo glass, magenta-to-cyan rims, spectrum bars in strips and on the clock, a **5-band equaliser** for urgency, cards lit like spectrum bars | Audiowide and Saira Semi Condensed | the most colourful |
| **HUD BEZEL** | a game launcher: chamfered titanium bezels, angled title tabs, safety orange, hazard ticks, hex grilles, stencil-cut segments | Russo One and Quantico | **the cheapest to build** |

All three are original work in the genre. None copies a real skin, player, theme, logo or product name.

## The rules they keep

**See-through:**
- Window bodies are tints at α0.20–0.22 with **no blur**.
- Only thin chrome is near-opaque: frames of 4–5 px, title strips of 24–26 px, buttons and the clock plate.
- Cells and cards are translucent. The backdrop shows through everywhere, and Ines's stand-in proves it.

**Layout (shared with Ines):**

| surface | rectangle |
|---|---|
| top bar | 0..24, real raised buttons; Quit at the right of the board |
| clock plate | 1485,0 → 1907,64, with 46 px segment digits and the weekday and date |
| tasks | 8,30 → 264,1065 |
| weather | 1485,72 → 1907,606 |
| notes | 1485,618 → 1907,829 |
| Next up | 1485,842 → 1907,1065 |
| popup | 1485,72 → 1907,829 |

While the popup is up, the weather and notes windows aren't painted, because see-through bodies cannot stack.

**Weather:** every slot is one centred column: the hour, a 32 px icon, and the temperature from the skin's digit sprite. Each day header carries its range, "26–28°".

**Cells:** each skin draws its own frames now, as you allowed:
- Hi-Fi: rack slots with four screws;
- Spectrum: glass tiles with a gradient rim;
- HUD: chamfered bays with orange ticks.

Their size, positions and motion are as built: 160×215, at the build's pitch.

**Cards:** only the fill, outline, bent edge, text and pills change. The rows, fold geometry and the double Anton number are untouched.

**Buttons:** the top bar shows all four states at once, so you can judge them: normal, normal, active (Planner), hover (Archive), pressed (Settings).

## Brightness

These are mean luma, 0–255, at rest. "Body" is the notes window's empty body; "title" is its title strip.

| design | backdrop | whole screen | a window body | a title strip | brightest 32×32 area |
|---|---|---|---|---|---|
| backdrop alone | photo | 41 | 30 | – | 84 |
| backdrop alone | stand-in | 72 | 66 | – | 119 |
| **HI-FI STACK** | photo | **50** | 28 | 118 | 141 |
| | stand-in | **72** | 57 | 119 | 143 |
| **SPECTRUM** | photo | **49** | 30 | 45 | 115 |
| | stand-in | **71** | 59 | 48 | 137 |
| **HUD BEZEL** | photo | **48** | 29 | 62 | 112 |
| | stand-in | **69** | 57 | 63 | 138 |

**Every screen is within 45–90, and no area is above 143.** The bodies follow the backdrop, as they should when they let it through. Hi-Fi's brushed strips are the brightest chrome, at about 118, but they are 26 px tall.

## The files

All in `out6/`.

**For each design** (`hifi`, `spectrum`, `hud`):
- `<s>-rest-photo.png`
- `<s>-popup-photo.png`
- `<s>-rest-standin.png`
- `<s>-popup-standin.png`
- `<s>-details.png`: every crop at 1:1, with a 2× nearest-neighbour inset under it. The crops are:
  - the buttons in all four states;
  - Quit and the clock plate;
  - a frame, title strip and controls;
  - task rows;
  - today's and Thursday's cells;
  - the hovered cell;
  - the weather;
  - Next up;
  - the popup;
  - the stand-in.

**Skin sheets:** `skin-hifi.md`, `skin-spectrum.md`, `skin-hud.md`. They cover the 12 parts each, with colours, sizes, fonts, and whether each part is painted, a 9-slice (with its insets) or a sprite sheet.

**App-ready parts:** `assets/<skin>/`. The manifest is `assets/skins.json`, which lists every file's 9-slice insets and sprite cells. Each skin has:

| file | size and use |
|---|---|
| `frame.png` | 48×48 |
| `title_active.png`, `title_inactive.png` | 96 or 128 × 24 or 26 |
| `buttons.png`, `quit.png` | 44×88, four states |
| `controls.png` | 42×28: fold, pin and close, inactive and active |
| `clockplate.png` | 64×64 |
| `digits_big.png` | 336×46 (28×46 cells) |
| `digits_small.png` | 120×16 (10×16 cells), for `0123456789: ` |

Plus `vu.png` (Hi-Fi) and `hex.png` (HUD).

**Source:** `skin6.html?s=hifi|spectrum|hud&hover=1&bg=photo|standin`, `skin6.js`, `build/makeskins.py` (which bakes every PNG), and `build/brightness.txt`.

## What doesn't fit the parts list

The skin system would need these hooks:
1. **Digits from a sprite sheet** as an alternative to a font, for the clock, the temperatures and the popup's date. All three skins use one.
2. **A corner style**, `round(r)` or `chamfer(c)`, for cells, slots, pills and bodies (HUD).
3. **A row marker style** for the task rows: an LED (Hi-Fi), a 5-band equaliser (Spectrum) or a slanted bar (HUD).
4. **A Next-up instrument:** a meter sprite and a needle angle from the minutes free (Hi-Fi's VU), a segment bar (HUD), or a decorative wave (Spectrum).
5. **An icon tint:** the app's weather icons baked to a one-colour mask at load (Hi-Fi's VFD teal).
6. **An overlay texture with a rect** in the backdrop part (HUD's hex grille under the board).
7. **Gradient rims** (Spectrum's cells), which must be 9-slice images, because egui strokes one colour.

## My pick, and the cheapest

**My pick is HI-FI STACK.** It is the genre at its most "baked":
- screws, rack ears, a VFD clock, LEDs and a real VU meter;
- in a calm silver, teal and amber palette that sits well on a side monitor all day;
- and it carries on the Machined vibe you liked in round 4, now fully see-through.

**The cheapest to build is HUD BEZEL.** It needs:
- flat fills, with no gradient meshes on the cards;
- convex polygons for every chamfer;
- one tiled texture;
- no rotated parts and no gradient strokes.

Hi-Fi needs a gradient mesh per card and a rotated needle. Spectrum needs gradient-rim 9-slices for its cells and a glow per lit element.

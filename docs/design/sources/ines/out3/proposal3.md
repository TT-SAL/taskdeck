# Three skins (Ines, round 3)

You liked BEVEL's visual language, and you asked for extravagant skins in the tradition of 2000s applications that can be rotated like skins. So each of these three is a **skin**: a fixed set of baked parts plus a few painted rules.
- The parts are 9-slice PNGs and sprite sheets, in `assets/<skin>/`.
- The mockups below are drawn **from those PNGs** (CSS border-image is a 9-slice). What you see is what the files give.
- Each skin has a skin sheet (`skin-<name>.md`) that covers the twelve parts: colours, sizes, fonts, and whether each piece is painted, a 9-slice (with its insets) or a sprite sheet.

| | material | type | in one line |
|---|---|---|---|
| **1 · BEVEL DELUXE** | two-pixel bevels, lilac-silver, plum-to-orchid title strips | Silkscreen (pixel) and Andika | BEVEL, grown up: window icons, resize grips, a toolbar grip, an etched clock label, sunken day wells |
| **2 · CANDY** | translucent candy plastic: grape frames with molded ribs, jelly beans and capsules, a tangerine plate | Mochiy Pop One and Zen Maru Gothic | the playful one; the type is a Japanese pop face that sits well next to anime art |
| **3 · CARBON** | brushed aluminium, carbon twill, chrome, blue and red anodising | Michroma and Titillium Web | the tuned desktop of the mid-2000s: engraved metal, no readouts |

All three follow the round's rules:
- **The picture shows through.** Window bodies are tints at 13 to 20 % with no blur. Only title bars, 5 to 6 px frames, buttons and the clock plate are near-opaque.
- **The top bar is real raised buttons**, with normal, hover, pressed and active states plus Quit's states, all baked.
- **The big clock and date** sit on a plate hanging from the top bar at the right.
- **Every weather slot is one centred column:** hour, icon, temperature.
- **The cards** keep their size, position, rows, motion, fold geometry and double number (Anton 16). Only their fill, outline, fold colour, text, halo and hour tags are the skin's.
- **The cells are the skin's** (you freed them): a normal, a hover and a today 9-slice per skin, at the build's size and pitch. The motion is untouched.

## The screens

All are 1920×1080 at 1:1. Each skin has four:
- `<skin>-rest.png`: on the photo, at rest;
- `<skin>-popup.png`: on the photo, with Thu 17 hovered;
- `<skin>-standin-rest.png`: on the stand-in, at rest;
- `<skin>-standin-popup.png`: on the stand-in, with the popup.

`<skin>-detail.png` is the 1:1 detail sheet:
- the top bar at 1:1 and 2×, the clock plate, a title bar and its controls (2×), and a window corner (2×);
- task rows and two cells, at 1:1 and 2×;
- the weather, with two slots at 2×;
- Next up, the popup, and a crop on the stand-in;
- the faces, set live at 1:1;
- **the skin's own files at 1:1** on a checkerboard.

The stand-in is the original illustration from round 2, laid **brighter and sharper than the build lays the photo** (42 % and σ 3.3, against 28 % and σ 6.6). That makes legibility harder, and it is why its means run higher.

## Brightness

Mean luma, 0 to 255:

| | whole screen (photo) | whole screen (stand-in) | window body | title bar | clock plate | top bar | cells |
|---|---|---|---|---|---|---|---|
| today (`u-rest.png`) | 43 | – | 11 | – | – | – | – |
| 1 · BEVEL DELUXE | **63** | 83 | 53 | 126 | 149 | 137 | 34 |
| 2 · CANDY | **74** | 95 | 49 | 139 | 162 | 131 | 46 |
| 3 · CARBON | **62** | 82 | 45 | 153 | 150 | 87 | 35 |

- All three sit inside 45 to 90 on the photo.
- Nothing large passes 170. The brightest large parts are Candy's clock plate at 162 and Carbon's title bars at 153, which are 22 px strips.
- None is as dark as a terminal.
- Candy on the over-bright stand-in reaches 95. On your real setting it would land near its 74.

## The skin system: what these parts assume

A skin here is a folder holding the PNGs, a `manifest.json` (each part's size, kind, insets or grid), and the painted rules in the skin sheet. One renderer draws any skin by name.

**Twelve parts, plus the files:**

| part | files |
|---|---|
| 1. backdrop | photo treatment only |
| 2. top bar | `strip`, `button_*` (four states), `quit_*` (three) |
| 3. clock plate | `clockplate` |
| 4. window chrome | `frame`, `title_active`, `title_inactive`, `controls` (3 × 3 sprite) |
| 5. task rows | `chip`, `chip_overdue` |
| 6. calendar | `cell`, `cell_hover`, `cell_today`, `tag` |
| 7. weather | `nowslot`, `wx38` (8-icon sprite) |
| 8. notes | painted |
| 9. Next up | painted |
| 10. popup | `wx26`, plus the window chrome |
| 11. dialogs | notes only |
| 12. fonts | – |

**In egui 0.35:**
- A 9-slice is nine textured quads, about 36 vertices, with UVs from the insets.
- A sprite is one quad with a UV rectangle.
- Hover, pressed and active come from the widget's `Response`.
- One full repaint adds about 250 textured quads to today's frame. The frost goes. Text halos stay as today.

### What does not fit these parts

- **The clock plate moves the layout.** It hangs over 1485–1907 × 0–64, so the weather window starts at y 72 and the popup covers 72–829. The top bar is 24 px instead of 22.
- **The popup takes the weather's and the notepad's place.** They aren't painted while it is up, because see-through windows can't be stacked. This is behaviour, not a part.
- **Extra chrome in BEVEL:**
  - the title-bar icons (`winicons.png`, a 5-icon sprite) are a part that isn't in the list;
  - the frame's resize grip is decorative, since the panels don't resize.
- **Window controls are decorative** (fold, pin, close) unless the app gives them jobs.
- **Card paint goes slightly beyond "fill, outline, fold":**
  - Candy and Carbon add a gloss mesh over the card's own vertices;
  - BEVEL adds a 2 px inner highlight stroke on the same path;
  - Carbon draws a white line on the fold's existing diagonal.

  Nothing moves.
- **Cell 9-slices replace the cell frame's `rect_filled` and `rect_stroke`.** The rows' fade-in, which is fill alpha 5 → 60 today, should multiply the 9-slice's tint so rows still fade in as they do now.
- **CARBON's carbon twill should repeat, not stretch.** Its frame edges and its top-bar strip need a repeat edge mode: separate edge textures with `TextureWrapMode::Repeat`. The mockup stretches them; on a 5 px band it barely shows, but a real build should tile. The brushed metal stretches fine, because its streaks run along the stretch.
- **Tracking** (letter spacing on titles and labels) needs `TextFormat::extra_letter_spacing`.
- **Candy's two CJK fonts are 3.8 to 5.2 MB each.** They can be subset to Latin; the OFL allows it, under a new name if the font has a Reserved Font Name.
- **Dialogs and Settings:** egui's own widgets take `Visuals` (one fill, one stroke, a radius). Skinned buttons, fields and checkboxes need small wrapper widgets that draw the 9-slices. Each skin sheet notes their look.

## Fonts

All are SIL OFL 1.1 static TTFs from google/fonts; I checked each file's licence field.

| skin | file (`google/fonts`) | role and sizes |
|---|---|---|
| BEVEL DELUXE | `ofl/silkscreen/Silkscreen-Bold.ttf` | titles and labels 16; clock 40; popup date 56 (multiples of its 8 px grid) |
| | `ofl/andika/Andika-Regular.ttf`, `Andika-Bold.ttf` | names 16; cards 12.5; headline 28; temperatures 19; date 15 |
| CANDY | `ofl/mochiypopone/MochiyPopOne-Regular.ttf` | titles 14; weekdays 15; clock 42; headline 26; temperatures 18; popup date 58 |
| | `ofl/zenmarugothic/ZenMaruGothic-Medium.ttf`, `-Bold.ttf` | names 15.5; cards 12; date 15; the clock's day 18; popup weekday 28 |
| CARBON | `ofl/michroma/Michroma-Regular.ttf` | clock 36; weekdays 12; weather day headers 11; popup date 48 |
| | `ofl/titilliumweb/TitilliumWeb-Regular.ttf`, `-SemiBold.ttf`, `-Bold.ttf` | names 16.5; cards 13; window titles (Bold 12, tracked); headline 29; temperatures 20 |

Kept in all three: Fixedsys (buttons, notepad), Space Mono (times) and Anton 16 (card numbers).

## My pick, and the cheapest

**My pick is 1 · BEVEL DELUXE.**
- It keeps the language you singled out and takes it further with the craft of the era: window icons, grips, an etched label and sunken wells. None of that costs coherence.
- It is the calmest of the three for all-day viewing: mid lilac chrome, nothing glossy.
- Its type is the most legible at size.

CANDY is the one to rotate to when you want fun. CARBON is the one for a sharper, "machine" mood without terminal darkness.

**BEVEL DELUXE is also the cheapest to build:**
- every part is a flat bevel with 4 to 6 px insets that stretches cleanly;
- it has no textures to tile and no translucent rounded slices;
- it could even be painted with no PNGs at all, as two strokes per edge.

CANDY is next: rounded translucent slices, but simple ones. CARBON costs the most, because its weave needs repeat edges and its engraved type needs care.

## Files

All under `SCRATCH/ines/out3/`:

- **proposal3.md:** this file.
- **Skin sheets:** `skin-bevel.md`, `skin-candy.md`, `skin-carbon.md`.
- **Screens:** `{bevel,candy,carbon}-{rest,popup,standin-rest,standin-popup}.png`.
- **Detail sheets:** `{bevel,candy,carbon}-detail.png`.
- **Skin files (`assets/`):**
  - `assets/<skin>/` holds the PNGs and `manifest.json`, ready for the app;
  - `assets/tex/` holds the source textures, `brushed.png` and `carbon.png`;
  - the backdrops are `backdrop_photo.png`, `backdrop_standin.png` and `standin_source.png`.
- **Source (`src/`):**
  - `parts.js` draws every part, `parts.html` lays them out, and `exportparts.js` writes the PNGs and manifests;
  - `skin3.html?skin=bevel|candy|carbon&hover=1&bg=photo|standin` renders a screen, using `screen3.js` (the renderer, from parts), `skins3.js` (the painted rules), `skin3.css`, and `common.js` and `shared.js`;
  - `sheet3.html` makes the detail sheets;
  - `renderall3.js` and `rendersheet3.js` are the Playwright scripts;
  - `bake3.py` makes the textures, and `skinsheets.py` writes the skin sheets from the manifests.
- **Fonts (`fonts/`):** the TTFs above.

# Three directions for the wall (Ines)

You asked for "just different stuff", so I took you at your word. None of these is a better version of today's dark glass. Each is a different answer to one question: what kind of object is a planner that hangs on a wall?

1. **RISO.** The wall is a printed sheet.
2. **LINIE.** The wall is a transit network.
3. **PASSE-PARTOUT.** The wall is a framed photograph, and your free time is the frame's windows.

Each direction also brings its own type, as the coordinator asked. The three are a slab serif, a condensed gothic and a display serif paired with a text serif. Neutral grotesques are out. I kept the faces you already chose:
- Fixedsys for the menu and the notepad;
- Space Mono for times;
- Anton 16 for the cards' day numbers. Anton has to stay, because the fold is cut around the number's measured size.

## What every direction keeps

**The cards are untouched as objects.** Their sizes, positions, rows (13 px pitch), motion, fold geometry and number placement all come from the build. The mockups reuse the build's card paths as Michael measured them.

Each direction changes only what the cards' existing paint calls draw:
- the `convex_polygon` fill colour;
- the `closed_line` or `rect` stroke;
- the text colour and its halo;
- the hour pills' fill and stroke.

Where a direction adds paint, it reuses vertices that already exist:
- a grain texture on the same polygon;
- the fold triangle painted again in an explicit colour;
- a 1 px line along the fold's existing diagonal.

In the build, the bent edge is the place where the fan of `convex_polygon` covers itself twice. A direction that wants its own fold colour paints that same triangle again. The card face is a direction's choice, like the F9 trial's faces, and its rows stay at the build's positions and widths.

**The popup keeps its job:** a time column, the line, stations, names, and then the following days. Each direction redraws it in its own material.

**Everything is at the build's positions** at 1920×1080 and 100 %, over the real photograph framed as the build frames it. The photo is cover-fitted with a 100 px vertical offset, which matches `backdrop.png` to an MSE of 2.9.

**How it switches:** the card widgets already read the glow level from a process-wide value (`glow::level()`), because the pinned animation code can't pass anything down. A `skin::current()` read the same way lets one key cycle today, 1, 2 and 3 live.

---

## Direction 1 · RISO, a printed sheet

**Idea.** The whole wall is one freshly printed risograph sheet: cream paper, spot inks that overprint, drum grain, and black ink type in a sturdy slab serif. Your photograph survives as a faint two-ink print in the paper. The room's own light sets the mood instead of a glow.

Files: `dir1-rest.png`, `dir1-hover.png`, `dir1-detail.png`.

**Palette and materials.**
- **Paper and ink:** paper `#F3EEE4`; riso black `#1F1E1C` for type and rules; a grey ink `#6E685E` for secondary text.
- **Spot inks:** each slot of the scheme maps to its nearest real riso ink. This is a colour change only.

  | slot | ink | hex |
  |---|---|---|
  | sev1 | Bright Red | `#F15060` |
  | sev2 | Green | `#00A95C` |
  | sev3 | Medium Blue | `#3255A4` |
  | sev4 | Yellow | `#FFE800` |
  | event | Purple | `#765BA7` |
  | team | Orange | `#FF6C2F` |
  | club | Kelly | `#67B346` |
  | holidays | Cornflower | `#62A8E5` |
  | sev0 | black at a 20 % tint | `#C8C4BB` |

  Fluorescent Pink `#FF48B0` is the house accent.
- **The sheet:** the photo printed into the paper as continuous tone. Blue goes into the shadows at 13 % density and pink into the mid-tones at 9 %, with paper fibre noise.
  - I tried a 5 px halftone screen first. It reads as a screen door at 1:1 and would shimmer on the wall, so the print is continuous.
- **Grain:** a 256 px tile of white specks plus a slow density wobble. It sits on every ink area: cards, the urgency tabs, the top bar at 28 %, and the Next up tint.
- **No glow anywhere.** Paper doesn't glow. The only shadow belongs to the one physical object, the popup card lying on the sheet.
- **Unified by construction:** everything is ink on one sheet, so no surface can have a different "level".

**Type.** All faces are SIL OFL 1.1 with static TTFs.

| role | face and size | static TTF (repository → path) |
|---|---|---|
| **names** (task rows, Next up, popup) | **Zilla Slab Medium, 17 px**, rows of 20 px (16 px in Next up) | `google/fonts` → `ofl/zillaslab/ZillaSlab-Medium.ttf` |
| **cards' text** | **Zilla Slab Medium, 13 px**, on the build's 13 px rows (112 to 124 px wide in a 136 px card). It fits about 20 characters per 112 px row; today's Lexend 11 fits about 21. | same file |
| headings | Zilla Slab Bold: 30 px "Free for…", 66 px for the popup's date, 12 to 15 px tracked 2.5 px for labels and weekdays | `ofl/zillaslab/ZillaSlab-Bold.ttf` |
| the popup's weekday | Zilla Slab SemiBold, 28 px | `ofl/zillaslab/ZillaSlab-SemiBold.ttf` |
| notes and "then …" | Zilla Slab Regular, 14 to 15 px | `ofl/zillaslab/ZillaSlab-Regular.ttf` |
| tags: today's weekday, TOMORROW | Zilla Slab Highlight Bold, 17 to 19 px. The glyph is a highlighter bar with the letter cut out. | `ofl/zillaslabhighlight/ZillaSlabHighlight-Bold.ttf` |

Why Zilla Slab: its slabs and stems stay solid under egui's coverage curve. It is narrow, so a name still fits a 136 px card. It reads as print, not as screen.

**What happens to each part.**
- **Top bar.** A black ink band with a light grain. The menu is knocked out of it in Fixedsys, in paper colour. It reads like a masthead.
- **Task column.** A printed list with a heavy rule under TASKS and dotted rules between rows. The urgency bar becomes a 7 px ink tab with grain; sev0 is drawn as an outline. "overdue" is set on a pink ink block.
- **Calendar.**
  - Each cell is a printed box: a 1.2 px rule at 62 % black, radius 3.
  - **Today:** a 3 px fluorescent pink ring and a 16 % pink tint. Its weekday is set in Highlight pink.
  - **The hovered day:** a yellow highlighter swipe and a 2 px black rule.
  - Day numbers are black ink. Next month's are a lighter ink.
- **Cards.**
  - Opaque ink with grain. Type is black ink; blue and purple cards get paper-coloured type instead.
  - **The bent edge is the same ink printed twice** (ink × ink, mixed 55 %), which is exactly what a second pass of the drum gives.
  - No edge stroke and no halo.
  - The hour pills are paper tags with a black hairline.
- **Weather.** A printed table under a ruled "WEDNESDAY" heading. Each slot has:
  - the hour in Space Mono;
  - the temperature in Zilla Slab Bold 24 px;
  - an original two-ink pictogram: a yellow sun with orange rays, a pink moon, blue clouds and rain. Where a sun meets a cloud, the inks overprint.
  - The now slot is ringed in pink.
- **Notepad.** Ruled paper: cornflower rules every 16 px, a pink margin line, Fixedsys in black.
- **Next up.** The one field of colour on the right: a flat pink tint with grain. "Free for 9 h 44 min" is set in Zilla Slab Bold 30 px. The rows have black Space Mono times and ink stations.
- **Popup.** A loose, whiter card lying on the sheet, the only thing with a shadow.
  - The date is Zilla Slab Bold 66 px over a pink copy offset (+3, +2), deliberately misregistered.
  - **The metro line is a 3 px black ink rule.** Stations are ink discs and squares; feeds are rings knocked out of the line.
  - Details are set in the hue's darker ink. The strip and ribbon are printed in inks.

**Building it in egui 0.35.**
- **Baked** (precomputed once per background, like the frost today):
  - `riso_ghost.png`, the photo printed into the paper, as one 1920×1080 texture drawn with `painter.image`;
  - `riso_grain.png`, a 256² tile with `TextureWrapMode::Repeat`.
- **Grain on a shape:** a `Mesh::with_texture(grain)` over the same vertices as the card's polygon, with uv = pos / 256. The fold gets its grain twice, as ink does.
- **Painted:** every rule, tab, ring and block is a `rect_filled`, `rect_stroke` or `line_segment`. The fold is the polygon's own overlap painted in the double-hit colour.
- **Overprint:** egui has no multiply blend, so the overprint colours are precomputed (ink × ink, and ink × paper), and translucent ink is ordinary alpha over a light ground. That is visually the same on paper.
- **The misregistered date** is the galley painted twice, pink then black.
- **Cost per frame: lower than today.**
  - One background quad replaces the photo plus the frost passes.
  - About 60 grain meshes of 4 to 12 vertices each.
  - **No text halos.** Strong draws every glyph 17 times; this draws it once. That is roughly 4k glyph quads instead of about 60k, so on the order of 20k vertices a frame against about 250k today.

**Trade-offs.**
- It is the brightest of the three: a light wall in a dark room at night. A "night paper" variant would need a second ghost and the same inks a step darker.
- The photo becomes a watermark, not a scene.
- It is the most different from what you have, which is the point.

---

## Direction 2 · LINIE, a transit network

**Idea.** Your favourite thing in the product is the metro line, so I drew the whole wall with it:
- the task list is a line with a station per task;
- Next up is the departure board;
- days are platforms, and the popup is the line map for a day.

Flat enamel signs on black, a condensed gothic, thick lines. Wayfinding is built to be read across a hall, so it reads across a room.

Files: `dir2-rest.png`, `dir2-hover.png`, `dir2-detail.png`.

**Palette and materials.**
- **Neutrals:** ground `#0B0C0E`; sign enamel `#17191C` (cells `#15171A`); rules `#272A2F`; track `#3A3F46`; white `#F4F4F2`; secondary `#9AA0A7`; faint `#5E646B`.
- **"You are here" yellow,** `#F5C400`, marks today, now, the time column of the departures and the TOMORROW badge.
- **Line colours:** the scheme's slots made opaque and signage-saturated.

  | slot | hex |
  |---|---|
  | sev1 | `#E2312B` |
  | sev2 | `#12A04B` |
  | sev3 | `#2F55D4` |
  | sev4 | `#F5C400` |
  | event | `#8A3FC0` |
  | team | `#F07D1A` |
  | club | `#7FBF6A` |
  | holidays | `#4F9BE0` |
  | sev0 | the track `#3A3F46`, a "night line" |

  Type on a line is white, or black on the light lines (yellow, orange, club, holidays).
- **Material:** flat, opaque enamel at radius 10 for signs and 6 for tiles. No photo, no frost, no shadows, no glow.
  - **The one exception is a keyline:** the day numbers on cards get the halo stamps in the ground's black at about 1.6× strength. Signs put round type on colour this way, and it keeps a yellow 16 legible on an orange card.
- **Unified:** every panel is the same sign, and every mark is a line, a station or a badge.

**Type.** All faces are SIL OFL 1.1 with static TTFs.

| role | face and size | static TTF (repository → path) |
|---|---|---|
| **names** (task rows, popup) | **Oswald Regular, 18 px**, rows of 21 to 22 px (17 px in Next up) | `googlefonts/OswaldFont` → `fonts/ttf/Oswald-Regular.ttf` |
| **cards' text** | **Oswald Regular, 12.5 px**, on the build's 13 px rows. Being condensed, it fits about 25 characters per 112 px row against about 21 for today's Lexend 11, nearly a fifth more. | same file |
| headline and temperatures | Oswald Medium: 31 px "Free for…", 30 px temperatures, 14 px strip | `fonts/ttf/Oswald-Medium.ttf` |
| labels, weekdays, badges, the date | Oswald SemiBold, 13 to 14 px tracked 2.5 px; 64 px for the popup's date | `fonts/ttf/Oswald-SemiBold.ttf` |
| secondary lines | Oswald Light, 14 to 15 px | `fonts/ttf/Oswald-Light.ttf` |

Why Oswald: it is a reworking of the classic condensed "gothic" of signs and posters. It has tall caps and a large x-height, so it holds up at 12.5 px on a card and gives big numerals for the across-the-room read.

**What happens to each part.**
- **Top bar.** Black, with a hairline below and Fixedsys in light grey.
- **Task column.**
  - **One line:** a 6 px track runs down the pane, and each task is a 16 px station in its urgency colour, cut into the track by a 3 px ring of the sign colour. sev0 is a white ring, the "night line".
  - Names are Oswald 18 px.
  - Chips are rounded platform badges ("3d", "18h"); "overdue" is a red badge and estimates are bare.
  - The count sits in a badge.
- **Calendar.**
  - Flat tiles. Weekdays are tracked caps.
  - **Today:** a yellow "WED" badge, a 4 px yellow bar on top of the cell, and yellow day numbers.
  - **The hovered day:** a lighter tile with a 2 px white outline.
- **Cards.**
  - Solid line colour, no stroke, and white or black type with no halo.
  - **The bent edge is the folded-back corner of a sign:** the line colour at 62 %.
  - The hour pills are black capsules with white Space Mono; "more" is a ••• capsule.
- **Weather.** One sign with open slots. Each slot has:
  - the hour in Space Mono, secondary grey;
  - an original flat white pictogram: a yellow sun, white moon and clouds, and blue rain, with the cloud cut out of the sun by a gap stroke as signage does;
  - the temperature in Oswald Medium 30 px.
  - The now slot is a yellow-outlined tile with a yellow hour, and a dated label sits right of each day.
- **Notepad.** The same sign, with Fixedsys.
- **Next up: the departure board.**
  - "Free for 9 h 44 min" in Oswald Medium 31 px.
  - Times in yellow Space Mono 17 px, line badges, names in Oswald 17 px, and "tomorrow" as the platform.
- **Popup: the line map of a day.**
  - The date is Oswald SemiBold 64 px; Thursday is 30 px; TOMORROW is a yellow badge.
  - **The line is a 6 px track.** Stations:
    - **feeds** are interchanges: a white dot ringed in the line's colour;
    - **plans** are squares;
    - **due tasks and events** are discs.
    - All are cut into the track.
  - Detail caps are in the line's colour, lightened on the dark lines. The ribbon is a 7 px band of line colours, and each following day starts with a short rule.

**Building it in egui 0.35.**
- **Baked:** nothing but the font atlas.
- **Painted:**
  - `rect_filled` for signs, tiles, tracks and badges;
  - `circle_filled` and `circle_stroke` for stations;
  - the pictograms as a handful of `circle`, `line_segment` and `convex_polygon` calls, or one small SVG atlas.
- **The fold:** the existing polygon plus the fold triangle painted at 62 %.
- **The keyline:** today's `glow` stamps with the colour set to the ground and Strong's alphas times 1.6.
- **Cost per frame: the lowest of all.** There are no textures beyond the atlas, no frost, no shadows, and halos only on about 35 day numbers. Roughly 15k vertices against about 250k today.

**Trade-offs.**
- It gives up the photograph and the glow entirely. It is the test of whether you love those, or just a calm dark wall.
- It is the most legible and the most systematic. It is also the coolest in mood.

---

## Direction 3 · PASSE-PARTOUT, free days are windows

**Idea.** The wall is a deep umber mat board laid over your photograph. Wherever time is free, a window is cut with a bevelled edge, and the photograph shows through crisp, in full colour and never blurred. Today that means every empty day, and Next up while you're free.

At a glance, the amount of landscape you can see *is* how open your week is.

Files: `dir3-rest.png`, `dir3-hover.png`, `dir3-detail.png`.

**Palette and materials.**
- **The mat:** umber `#2B241F` with a faint board fibre.
- **Ivory:** `#F1E8D8` for type, bevels and rules (rules at 9 to 22 %).
- **A vermilion dot** `#D9452F` marks today. It is the gallery's "red dot", here next to "Wed".
- **Cards in gouache:** flat, opaque and slightly earthy, so they sit on umber.

  | slot | hex |
  |---|---|
  | sev1 | `#C8463D` |
  | sev2 | `#3E9A56` |
  | sev3 | `#3D5DBA` |
  | sev4 | `#D8B23A` |
  | event | `#7D4C9F` |
  | team | `#D67A2E` |
  | club | `#8DB27E` |
  | holidays | `#6F9DCB` |
  | sev0 | `#5C554E` |

  Type on a card is ivory, or umber on the light ones.
- **Windows:**
  - the crisp photo at screen position, graded a touch (contrast ×1.08);
  - an inner shadow on the top and left edges, the mat's cut edge falling on the picture;
  - a **2 px ivory bevel** with a 1 px dark line inside it.
- **Glow, kept where it earns its place:**
  - **Strong** text halos where type crosses the photograph (dates in windows, Next up);
  - **a quieter halo** on the mat (about 60 %);
  - the **Strong panel shadow** under the popup.
- **Unified by construction:** one mat. The only objects are the windows, the one ivory label (the notepad) and the one inset mat (the popup).

**Type.** All faces are SIL OFL 1.1 with static TTFs.

| role | face and size | static TTF (repository → path) |
|---|---|---|
| **names** (task rows, popup, Next up) | **Source Serif 4 (text cut), 16.5 px**, rows of 20 px (17 px in the popup, 15.5 px in Next up) | `adobe-fonts/source-serif` (release branch) → `TTF/SourceSerif4-Regular.ttf` |
| **cards' text** | **Source Serif 4 SmText, 12.5 px**, on the build's 13 px rows. This is the optical size drawn for small text: sturdier hairlines and wider spacing. It fits about 19 characters per 112 px row. | `TTF/SourceSerif4SmText-Regular.ttf` |
| secondary lines and "then …" | Source Serif 4 SmText, 13.5 to 14 px | same file |
| **display, 20 px and up only** | **Instrument Serif:** weekdays 24 px; temperatures 38 px; "Free for…" 38 px; the popup's date 86 px | `google/fonts` → `ofl/instrumentserif/InstrumentSerif-Regular.ttf` |
| captions and the popup's weekday | Instrument Serif Italic: "Tasks", "Wednesday", "Next up", "Notes" and the following days at 20 to 22 px; "Thursday" at 38 px; "tomorrow" in vermilion | `ofl/instrumentserif/InstrumentSerif-Italic.ttf` |

Why this pair: Instrument Serif is a condensed, high-contrast editorial face. At 38 to 86 px it gives the wall its voice: gallery and magazine, not dashboard. Its hairlines would fade under egui's coverage curve below about 20 px, so all reading is done by Source Serif 4, whose small optical sizes are made for exactly that.

**What happens to each part.**
- **Top bar.** The mat, a shade deeper, with a hairline below and Fixedsys in ivory.
- **Task column.** On the mat. The caption "Tasks" is in italic. Rows are separated by ivory hairlines at 9 %. The urgency is a 4 px gouache bar; sev0 is drawn as an outline. Names are Source Serif 16.5 px, and "overdue" is set in a coral text colour.
- **Calendar.**
  - **Busy days** are mat, with a 1 px ivory edge at 13 %.
  - **Empty days are windows.** In this month that is the 28th to the 30th and all of next month, so the lower half of the board becomes a mosaic of the lake.
  - **Today:** a 1.5 px ivory rule, and an italic "Wed" with the red dot.
  - **The hovered day:** a lighter mat with a 2 px ivory bevel.
  - Day numbers are ivory with Strong; next month's are at 62 %.
- **Cards.**
  - Opaque gouache with a 1 px dark edge, and the card-shade halo as today.
  - **The bent edge is the paper core showing at the bend:** the hue mixed 26 % toward ivory, with a fine ivory line along the fold's diagonal, like a bevel.
  - The pills are deep-mat tags with an ivory hairline.
- **Weather.** On the mat, under italic day captions with a hairline. Each slot has:
  - the hour in Space Mono;
  - the temperature in Instrument Serif 38 px;
  - an original thin-line ivory pictogram at 1.7 px.
  - The now slot is framed by a 1.5 px ivory rule, like a hung label.
- **Notepad.** **The wall label:** an ivory card mounted on the mat, with a small shadow, an italic "Notes" and Fixedsys in umber.
- **Next up.** **A window while you're free.** Its text sits on a soft dark scrim inside the window, with Strong halos. When the next thing starts, the window closes back to mat, so the panel itself tells you whether you're free.
- **Popup.** A second, deeper mat laid in with its own 2 px ivory bevel and the Strong shadow.
  - The date is Instrument Serif 86 px, the weekday italic 38 px, and "tomorrow" is in vermilion italic.
  - **The line is a fine 1.5 px ivory rule.** Stations are small gouache discs and squares, and feed rings are cut into the line.
  - Following days have italic headings.

**Building it in egui 0.35.**
- **Baked:**
  - the crisp photo: the build already loads it, so this is no new cost;
  - `mat.png`, or a 512² tile with `Repeat`.
- **Painted:**
  - **A window** is `painter.image(photo, cell, uv_of(cell))`, plus two 4-vertex gradient meshes for the cut's shadow (black α160 to 0 over 7 px, top and left), plus `rect_stroke(2 px ivory, Inside)` and a 1 px dark line.
  - A cell is a window when it has no cards.
  - Next up is a window when `show_next_up` is in its "free" state.
  - **The mat** is one textured quad.
  - **The label** is a `rect_filled` and a `Shadow`.
- **The fold:** the polygon's overlap painted in the ivory-mixed hue, plus one `line_segment` on the existing diagonal.
- **Cost per frame: somewhat below today.**
  - The frost passes go: there is no blur at all.
  - About 25 window quads and 50 gradient strips.
  - Halos: Strong only over the photo and the quieter one on the mat. That is roughly half of today's glyph stamps, so on the order of 120k vertices against about 250k.

**Trade-offs.**
- The photo is busy where it shows. Dates in bright windows rely on Strong, and a 20 to 30 % scrim in windows is the dial if it is too lively.
- A very free month shows a lot of landscape. That is the point: the wall is literally more open.
- The ivory label is the brightest thing on the right. If it's too bright at night, drop it to the mat with ivory Fixedsys.

---

## Which one I'd try first

**PASSE-PARTOUT.**
- **It is the only direction where the background means something.** Today the photo is wallpaper under glass. Here, free time is literally where you see the landscape, and that reads from across the room before any text does.
- **It keeps what you've told us you love.** The photograph is still there, crisper than ever. Strong is still there wherever type crosses it. And it is unified by construction: one mat, one bevel, one material.
- **Everything else about it is new:** opaque matte board instead of glass, no blur at all, and a serif voice.
- **It is cheap and low-risk.** The cards change only colours, plus a fold line on vertices that already exist. Windows are textured quads, and dropping the frost pays for them.

Try **LINIE** second, as the yardstick. It answers whether the wall reads better as pure signage, and it is the cheapest to paint. **RISO** is the wild card for daylight. If you find yourself liking it, it deserves a night variant before you judge it.

## Files

All under `SCRATCH/ines/out/`:

- **Mockups:** `dir1-rest.png`, `dir1-hover.png`, `dir2-rest.png`, `dir2-hover.png`, `dir3-rest.png` and `dir3-hover.png`. Each is 1920×1080 at device scale 1, with Thu 17 hovered in the hover renders.
- **Detail sheets:** `dir1-detail.png`, `dir2-detail.png` and `dir3-detail.png`. Each holds 1:1 crops of:
  - task rows, two cards and a weather band;
  - a pinned-board strip;
  - Next up, the popup's top and its following days;
  - the notepad, the top bar, and free days with the month mark.

  Each also has a 2× nearest-neighbour inset of the cards, and the direction's faces set live at 1:1 on its own ground, with each face's role and size named.
- **Source** (`src/`):
  - `ines.html?dir=1|2|3&hover=1` renders a screen. It uses `common.js` (data, the build's card geometry, the pictograms), `shared.js` (the popup and Next up layouts), `dir1.js` to `dir3.js` (every material number) and `ines.css`.
  - `sheet.html?dir=N` makes the detail sheets.
  - The render scripts are `render.js` and `rendersheet.js` (both Playwright).
  - `bake.py` makes the textures.
- **Textures** (`assets/`): `riso_ghost.png`, `riso_grain.png`, `mat.png`, `photo_crisp.png` (the build's framing) and `photo_window.png`.
- **Fonts** (`fonts/`): the static TTFs used here, fetched from the paths in the tables above. Space Mono, Fixedsys, Anton and DejaVu are copied from Michael's kit.

The mockups are browser renders. egui draws text with coverage^0.8 and light hinting, so thin strokes come out a little lighter in the app. Every face here was chosen to have sturdy stems for that reason.

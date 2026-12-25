# The look

A flight console: plates of graphite anodised aluminium, screens cut into them, and a picture of the user's choice seen through clear glass. The look is settled: build it as it is, do not restyle it.

- Every constant: [look/tokens.json](look/tokens.json). Every position: [measurements.json](reference/measurements.json).
- The baked images: [look/images](look/images). They are grey masks, so colours can change without baking again.
- Compare with [rest.png](reference/rest.png) and [front.png](reference/front.png), which are exact pixels. The other pictures are JPEG.

## What it is made of

1. **The picture stays visible.** The glass over it is clear (22 % dark over the days). Text is readable because each letter has a tight dark halo, not because the picture is darkened.
2. **One light in the room**, upper left: it shades the plates, throws the screens' shadows down and right, and shows as a soft reflection in the glass. It is baked in.
3. **The instruments make their own light**: the amber clock, the lit lamp, the now line, the edge of each screen, and a soft glow of each bar in its own colour. Nothing else glows.
4. **Nothing about it is a setting.**

## Colour has a meaning

| Colour | Means | Used for |
|---|---|---|
| Amber | now, yours, in hand | the clock, the now line, today, the selection, a block in hand, previews, what is still to plan |
| Ice | the machine offers or reports | what you type before `Enter`, find matches, sync, the lit lamp |
| Red | wrong | will not fit, missed, overdue |
| White | planned work | blocks, bars |
| Calendar colours | where an event comes from | bars, two letters, strips |

No green chrome. Severity 1 to 3 are the same grey box, 4 is amber, 5 is red. A far deadline is ice-white, today's is amber, one in its last hour is red.

**Calendar colours** are drawn exactly as set. The five main ones are far enough apart to tell in a 4-pixel bar, also with red-green colour blindness: at least 12 apart in OKLab × 100. Holidays and Routines are greys and closer to each other, because their names tell them. None comes near amber or red. Keep that if you add one.

## Type

| Size | Used for |
|---|---|
| 10 | tags, legends, zone names (capitals or two letters) |
| 11 | detail, compact rows, hour scale |
| 12 | working text: names on the front day, the task list |
| 13 | tomorrow, the clock's lines, notes, title strips (12 on the board, weekdays 11) |
| 15 | today, the typed line |
| 18 · 20 · 24 · 34 | the line under Next up · alert title · day numbers · Next up |

- **Barlow Semi Condensed** for words, **JetBrains Mono** for times and counts, **Barlow Condensed** for legends in spaced capitals. All three are under the SIL Open Font License.
- Weights 500 and 600 only. That is five font files: Barlow Semi Condensed Medium and SemiBold, JetBrains Mono Medium and SemiBold, Barlow Condensed SemiBold.
- Whatever has to line up in a column is set in JetBrains Mono, whose digits all have the same width. Barlow's do not, and egui cannot switch on its tabular figures; nothing set in Barlow depends on it.
- **Measure text in the face it is drawn in.** The prototype once measured in another font, and every name plate was 30 px too wide.
- Text that has to be read must hold on the brightest part of the picture. In the prototype it measures at least 3 : 1 on the rendered pixels everywhere, and mostly above 4.5 : 1. Only past hours and the etched codes are quieter.

**The halo** is four blurred copies under the text: radius 1, 3 and 7 px nearly black, then a faint cool one at 12 px (values in `tokens.json`, `text.halo`). On the clock, Next up and today the last one is a little stronger.

## A window

Say the window's box is x, y, w, h and T is its title strip: 20 on the top band and the side, 16 on the board, 0 for the clock.

- **Plate**: the box grown by 3 on every side. Neighbouring plates meet in a dark seam.
- **Screen**: x + 3, y + 3 + T, w − 6, h − 6 − T.
- **On the board** the rows run from 0 to 1450, over the side edges of the plates. Only the recess, the corners, the reflection and the backlight keep to the screen.

Draw in this order. "Add" means the colour is added to what is there.

| | Layer | Where | How |
|---|---|---|---|
| 1 | the picture, graded | whole screen | |
| 2 | vignette | whole screen | black-blue, 0 in the middle to 30 % in the corners |
| 3 | metal: `panel-tile.png` | plate without the screen | repeated from the screen's origin, not the window's |
| 4 | the ceiling light on it: `m-sheen.png` | plate without the screen | add; one image for the whole screen, each plate shows its part |
| 5 | shade: `m-plate-shade-tT.png` | plate | black, the mask as opacity |
| 6 | light: `m-plate-light-tT.png` | plate | add white × mask |
| 7 | the screen's glow on its cut edge: `m-spill-tT.png` | plate | add, colour by level |
| 8 | glass, then everything the window shows | screen | |
| 9 | the shadow in the recess: `m-recess-tT.png` | screen | near black at 90 % × mask |
| 10 | darker corners: `m-corners.png` | screen | black × mask |
| 11 | the room in the glass: `m-reflect.png` | screen | add; one image for the whole screen |
| 12 | backlight, for the clock, Next up and today | screen | add 2.8 % |

Layers 5, 6, 7, 9 and 10 are nine-slice images: corners keep their size, the middle row and column are stretched. The slices are in `tokens.json`. Menus, pages and a dragged block lie above all of this.

**Levels.** The clock, Next up and today are primary: brighter edge, extra backlight. Notes and the weeks ahead are quiet: dimmer edge, darker glass. The rest is normal.

[tools/compose-plates.js](tools/compose-plates.js) does layers 3 to 7 in 60 lines and compares the result with the real screen: 90 % of the pixels are within 1 step of 255, and the rest is lettering drawn on top.

### Drawing it with egui

Checked against the app as it is (egui 0.35, one draw call per mesh, one blend mode).

- **Masks.** They are white with the mask as opacity, which is what `Images::load` and a tint need. A normal tint darkens. A tint with **zero alpha adds light**, because egui blends premultiplied colours; the neon cards already do this (`src/neon.rs`, `light`).
- **Metal.** Multiplying, soft light and screen are not available, and **a texture cannot repeat** here: `predictable_texture_filtering` clamps it to its edge. So work out layers 3 and 4 once, when the look is loaded, into one picture of 1920 × 1080 (the formula is `PANEL.map(…)` in `compose-plates.js`). Draw it for each plate as four rectangles around the screen, with texture coordinates taken from the position on the screen.
- **Nine-slice.** The masks have a middle of one pixel. The app's `nine_quads` stretches it from edge to edge, so its neighbours bleed in, by up to 33 steps of 255 along the screens' cut. On a stretched side take the texture coordinate of the middle pixel's centre, `(inset + 0.5) / size`, at both ends.
- **Reflection** (layer 11): one quad per screen with texture coordinates `position / (1920, 1080)`.
- **Whole pixels.** Filtering is always bilinear, so images must be drawn 1 : 1 at whole pixels. The look is exact when one point is one pixel, or two: fullscreen at 1920 wide. At any other scale the images are resampled and a little soft. Round to pixels, not points.
- **The halo.** egui cannot blur text. The app's `glow` functions draw copies up to 2.6 px out: use them in the dark colour for the tight part. For the soft part, put one blurred dark shape under each line of text (`Shadow::as_shape`, blur 7). Copies are the most expensive thing on this screen, so measure with 100 tasks (`TASKDECK_FRAME_LOG`). Blurring each text once and keeping it as a texture is the better answer if it is too slow.
- **Hatches**: one mask per period, as large as the screen, shown through each zone's rectangle and tinted. **Dashed lines**: `Shape::dashed_line`.
- **Less colour at night** cannot be done while drawing, so keep a night copy and a sleep copy of the picture. Brightness is a grey tint.
- Shade, light and spill of a window only change when it moves. If they ever cost too much, add them up into one picture: light in the colour, darkening in the alpha.

### The title strip

Legend in Barlow Condensed capitals, letter spacing 0.18 em, etched grey. Then a scale of ticks: 1 px every 6 px, 3 high, and every 30 px, 6 high. Then a code ("M-04"). Before the legend a lamp of 9 × 4: a dark slot, or ice-white with a small glow on the window the keys act on, whose legend is lit too. Board strips carry the hours or weekdays instead of ticks.

## The picture

The user picks any image. Here it is a [placeholder](look/images/placeholder.jpg). It is graded once when it is loaded, so it sits in the console's light, then drawn without filters. Steps, on linear colour values:

1. Fit it over 1920 × 1080 (cover, centred, slightly above the middle).
2. Blur with a round lens of radius 8 px. For sleep: radius 16.
3. Multiply by (0.95, 0.99, 1.07); bring 20 % of the way to grey.
4. Roll off highlights: L → L (1 + L / 2.2) / (1 + L).
5. Lift shadows below L = 0.18 by up to (0.004, 0.006, 0.011).
6. Scale so the average brightness is what it was after the blur.
7. Convert to sRGB and add noise of 1.6 / 255, so smooth areas do not band.

[tools/grade-picture.js](tools/grade-picture.js) does exactly this, and [placeholder-graded.webp](look/images/placeholder-graded.webp) and [placeholder-sleep.webp](look/images/placeholder-sleep.webp) are its results. At night the picture is drawn at 69 % brightness and 81 % saturation; asleep, the blurrier one at 30 % and 48 %.

## Patterns

Fine lines at 45°, 1 px wide, never chunky: routines, the job's hours, the way to the office, time that has passed, events not yet sorted, blocks waiting for an answer. Periods and colours are in `tokens.json`, `hatches`. Textures cannot repeat here, so draw them as the section on egui says: one mask per period, as large as the screen, tinted.

## Motion

| What | How long |
|---|---|
| Rows and windows changing size | none: they are set, not slid |
| Other days stepping back while something is in hand | 0.18 s |
| Next up before a start | breathes, 2.6 s per breath |
| At a start: the window and the item | 6 pulses of 1.1 s |
| A deadline in its last 15 minutes | breathes, 1.6 s |
| Something changed on another device | glows and fades over 10 s |
| Falling asleep, waking | 3 s, 0.5 s |

With reduced motion, all of these are steady states instead.

## Baking again

Only needed if the metal or the light should change. `look/bake/mission.py` renders all of it in Blender 5.3 (about a minute); the colours above never need it. `panel-tile.png` is `m-grain.png` blended (soft light) into the panel colour rgb(51, 52, 55).

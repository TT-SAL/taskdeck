# Bunker mainframe terminal: three variants (Michael, round 5)

**You are plugged in, at a terminal of critical importance**, and your art stays in view.

The three variants differ in phosphor colour and in how far they lean analog:

| | phosphor | how analog | names | cards' text | readouts |
|---|---|---|---|---|---|
| **V1 · Amber Mainframe** | amber (255,182,72) | most: screws, lamps with engraved labels, keycaps with depth, a lamp-bar gauge | **Courier Prime**, a teletype face, 15 px | Courier Prime 11.5 px | DSEG7 and DSEG14 segments |
| **V2 · Cyan Ops Console** (my pick) | cyan-blue (112,214,255), the blue you liked | middle: corner brackets, lamps, backlit push buttons | **DotGothic16**, dot matrix, 16 px | **Share Tech Mono** 11 px | DSEG7 and DSEG14 segments |
| **V3 · Green Terminal** | green (110,255,150) | least: a pure CRT terminal, with double rules, titles set into the rule, `[ KEY ]` buttons and a block cursor | **VT323**, a CRT terminal face, 20 px | **Departure Mono** 11 px | VT323 at 48–64 px |

All the content is original. There is no Fallout (or other) artwork, name, logo or face.

## Files

All in `out5/`. For each variant:

| | V1 | V2 | V3 |
|---|---|---|---|
| at rest, over our photo | `v1-amber-mainframe-rest.png` | `v2-cyan-ops-rest.png` | `v3-green-terminal-rest.png` |
| popup up, Thu 17 hovered | `…-popup.png` | `…-popup.png` | `…-popup.png` |
| over the bright, busy stand-in | `…-standin.png` | `…-standin.png` | `…-standin.png` |
| detail sheet | `…-details.png` | `…-details.png` | `…-details.png` |

**The detail sheets** show every crop at **1:1**, with its **2× nearest-neighbour** inset underneath. The crops are:
- the keys and lamps;
- Quit;
- the clock;
- two task rows;
- the Wed 16 and Thu 17 cards;
- the reworked weather;
- Next up;
- the popup's head;
- the cards and task pane over the stand-in.

**The stand-in** is `build/tex/standin_art.png`: flat colours, a figure, a sun, clouds and sparkles. It goes through the app's own pipeline, a 4.2 px blur and the frost, and I darkened it much less than our photo (0.50× + 14 against 0.28× + 20). That makes it a deliberately bright stress test for transparency and legibility.

**Source:**
- `term.html` (`?v=amber|cyan|green&hover=1&bg=photo|standin`);
- `term.js`, with every number below;
- `build/standin.py`;
- `build/sheets.py`.

## The layout

It is layout A / option 2, with the clock moved to the top right, as you asked:

| surface | rectangle |
|---|---|
| top bar (real keys) | 0,0 → 1920,26 |
| task pane | 6,28 → 266,1068 |
| cells | 160×215 at 272 + 170c, 60 + 225r, pinned and unchanged |
| **clock** | **1485,30 → 1907,92**: 44 px segments (64 px VT323 in V3), the date beside it |
| weather | 1485,100 → 1907,606 (was 30 → 606) |
| notes | 1485,618 → 1907,829 |
| Next up | 1485,842 → 1907,1065 |
| **popup** | **1485,100 → 1907,829**: it never covers the clock or Next up |

**The keys stay in egui's top bar.** Only the bar's height grows, 22 → 26. The clock sits in its own module at the top of the right column. A 44 px face cannot fit in a 26 px bar without pushing the calendar down, and the calendar's position is pinned.

## See-through first

Nothing is a slab. Every large surface lets the art through:

**Panels** (task pane, clock, weather, notes, Next up) use **your Next-up glass**: the Strong shadow and `frost_shape` at the backdrop's tint (about 30 %). On top of that, all low:
- a veil, rgba(4,6,8) at α51;
- a phosphor wash at α11;
- scanlines, 1 px of black α31 every 3 px;
- a 1 pt phosphor edge at α128;
- an inner glow: three inset strokes at α26, α18 and α10;
- 13 px corner brackets in V1 and V2. V3 uses a double rule instead.

**Cells** have no frost: rgba(4,6,8) at α51, with a 1 pt phosphor edge at α43. The art shows through sharp.

**Cards** are translucent in all three. Their bodies are between α36 and α77 (below), so the art reads through them.

**The popup** lies over the weather and the notes. It first repaints the **backdrop texture's own sub-rect** under itself, opaque, and then the same glass. So the art still shows through it, but the panels beneath don't ghost through it. In egui, this is one textured rect, using the backdrop's UV mapped the way `frost_shape` does it.

**Neither dark nor bright.** The veil holds each panel in a narrow middle band of brightness, over our dark photo and over the bright stand-in alike. Text is the phosphor's light tint at α242, not pure white, with a moderate glow. Scanlines are α31 in the panels and α18 across the whole screen.

## The pieces

**Top-bar keys:** New Task, New Event, Planner, Archive and Settings, with Quit at the far right.

| | V1 (keycaps with depth) | V2 (backlit push buttons) | V3 (`[ NEW TASK ]` in VT323) |
|---|---|---|---|
| face | warm plastic gradient, (74,64,52) to (44,38,32) at α235 | rgba(6,16,24) at α140, radius 6 | rgba(0,24,10) at α115, square |
| edges | 1 px white α71 top line, a 1 px dark outline | 1 pt phosphor ring at α191 | 1 pt phosphor edge at α166 |
| depth and glow | a 3 px darker side below, for depth | an 8 px glow at α102, an inner glow | a 2 px "key bottom" at α90 |
| Quit | an oxblood keycap | a coral ring | coral |
| label | Fixedsys 16 | Fixedsys 16 | VT323 20 |

V1 and V2 add three **indicator lamps** after the keys: SYNC, WX and BOARD. Each is 7 px, with a radial gradient and a glow. These are where a sync or weather error could light later.

**Clock:**
- V1 and V2: **DSEG7 Classic Bold at 44 px**, with ghost segments "88:88" at α18 behind. Beside it, the weekday in DSEG14 20 px and the date in Fixedsys 16 (Michroma 10 px in V1). Then a PM lamp and an ALM lamp (V1 adds DST).
- V3: VT323 at 64 px, the date in VT323 28 px, and a block cursor.
- It repaints once a minute, as the build already does.

**The weather, reworked.** You said the temperature sat off to the side and the alignment was off. Now:
- Each slot (94×70, 10 px apart) **stacks the hour, the icon and the temperature on one centre line**:
  - hour: Space Mono 11 at y 5;
  - icon: 30×30 at y 20;
  - temperature: DSEG7 15 with a small "°", at y 52.
- Each day has a header: the day on the left and its **range** on the right ("26–28°").
- The slot for now is lit: a phosphor fill at α33, a 1 pt edge at α217, a glow, and a 5 px lamp.
- The icons are baked once to alpha masks and tinted with the phosphor, so the whole display reads in one colour.

**Task pane:**
- One pane for the whole column, as you liked in round 3.
- The urgency marks:
  - V1: round lamps;
  - V2: glowing bars;
  - V3: square bars.
- Rows are separated by phosphor hairlines (dashed in V3).
- Chips in the phosphor colour, or coral for overdue.

**Next up:**
- V1 and V2: **"FREE 9H44M"** in DSEG14 24 px, with ghost segments.
- V3: "FREE 09:44" in VT323 48.
- Then "THEN 06:00 TOMORROW" (with a ">" prompt in V3), and the three next things.
- V1 adds a **12-lamp bar** for the hours until the next thing.

**Popup:** the same metro day list:
- the big date in segments (VT323 in V3);
- the strip;
- the line in the phosphor, with a glow;
- every station still in its own hue.

## The cards

Only paint changes, as before: the bent edge, the double number, the rows, the pills and the animation all stay. The numbers glow in their card's hue; today's is white.

| | body | edge | glow / bloom | the bent edge |
|---|---|---|---|---|
| **V1 glass** | hue α77, with a top sheen mesh (white α56 → 0 over 30 %) | 1.2 pt, the hue lifted 40 % toward white, α230 | the outline stroked at 5 pt, hue α140 (mockup: σ 3.5 blur; egui: strokes at 6/3 pt, α40/α90) | hue +20 % white, α158 |
| **V2 tube** | hue α41 | a 1.6 pt tube (hue +40 % white), plus a 0.6 pt white α153 core | spread wide: strokes at 20/12/6 pt, α15/α35/α80 | hue +30 % white, α217, with its own bloom |
| **V3 wire** | hue α36 | 1 pt, hue +40 % white, α242 | none | **hatched** with 45° phosphor lines (a 4×4 texture), plus its outline |

## Faces

All are SIL OFL, with a static file at a path I fetched successfully.

| face | used for | file |
|---|---|---|
| Courier Prime | V1 names and cards | `google/fonts` → `ofl/courierprime/CourierPrime-Regular.ttf` |
| DotGothic16 | V2 names, at 16 px only (on its own 16 px grid) | `google/fonts` → `ofl/dotgothic16/DotGothic16-Regular.ttf` |
| Share Tech Mono | V2 cards | `google/fonts` → `ofl/sharetechmono/ShareTechMono-Regular.ttf` |
| VT323 | V3 names, clock and readouts | `google/fonts` → `ofl/vt323/VT323-Regular.ttf` |
| Departure Mono | V3 cards | `rektdeckard/departure-mono` → `public/assets/DepartureMono-Regular.otf` (see below) |
| DSEG7 / DSEG14 Classic Bold | segment readouts | `keshikan/DSEG`, release v0.46 zip → `fonts-DSEG_v046/DSEG7-Classic/DSEG7Classic-Bold.ttf`, `…/DSEG14-Classic/DSEG14Classic-Bold.ttf` |
| Michroma | V1 engraved labels | `google/fonts` → `ofl/michroma/Michroma-Regular.ttf` |

**Departure Mono** is an OTF only, which egui reads (ttf-parser handles CFF). If you need a TTF there, use Share Tech Mono 11 px instead.

Space Mono (list times), Fixedsys (keys, notes, labels) and Anton (the double number) are already in the app.

## Building it in egui 0.35

**Textures, baked once:**
- the 1×3 scanline;
- the 8×8 screw (V1);
- the 4×4 hatch (V3);
- the weather icons as alpha masks.

All are drawn at whole-pixel positions. The hatch uses `NEAREST`.

**Painted every frame:**
- rect fills and 1 pt strokes;
- the glows, as stacked strokes or text stamps (the halo machinery, in the phosphor's colour);
- the popup's backdrop sub-rect;
- the ghost segments, as one more text draw at α18.

There is no blur at run time.

**What a repaint costs:** about 200 textured quads, 400–500 strokes, and 2–4× today's glyph quads. That is well under a millisecond, and repaint timing does not change.

## My pick

**V2, the Cyan Ops Console.**
- It carries the blue neon you singled out in Phosphor ("a very Fallout-esque vibe"), but it is no longer too dark: the panels are your Next-up glass with a light veil, and the cards are see-through.
- It sits in the middle of the analog scale: lamps, backlit buttons, segment readouts and corner brackets, without screws on glass.
- The stand-in shows that the art stays visible behind every panel and card, and the text stays readable.

**If you want it warmer for all-day viewing,** V1's amber is the easiest on the eyes. Its keys, screws and lamp-bar gauge are the most "mainframe".

**V3 is the purist option:** all text, closest to a real terminal.

All three share one layout and one set of paint calls, so they could sit behind one trial key, like F5 and F6.

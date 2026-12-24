# TaskDeck as desktop windows (Ines, round 2)

You asked for panels that are real windows: clean, slightly cartoony, retro-ish, somewhere between the classic bevelled desktop and the glossy one just before blurred glass. You also asked for the picture to stay visible, a buttony top bar, a big clock at the top right, and nothing glaring on a monitor you look at all day.

Here are three variants of that window, from the same layout and the same rules:
- **A · GUMDROP**: chunky jade gel, the most cartoony;
- **B · BEVEL**: the classic two-pixel bevel, cleaned up, the most retro;
- **C · BUBBLE**: pearl and pinstripes, the glossiest, just before Aero.

**My pick is A, GUMDROP.** The reasons are at the end.

## The rules all three follow

**See-through bodies.** A window's body is a pale tint with **no blur**, at 12 % to 20 % alpha plus a faint sheen, so the picture reads through. Only the thin parts are near-opaque: title bars (20 to 26 px), the 3 to 4 px frames, buttons and the clock plate. That was the craft of the era too; blurred glass came after it.

**Neither dark nor bright.** These are measured mean luminances, from 0 to 255:

| | whole screen | a window body | a title bar |
|---|---|---|---|
| today (`u-rest.png`) | 43 | 11 | – |
| A · Gumdrop | 70 | 49 | 155 |
| B · Bevel | 69 | 52 | 128 |
| C · Bubble | 77 | 56 | 153 |

So the wall is a step lighter than today. Window bodies sit in the low middle, and nothing large is bright: the brightest areas are 20 to 26 px strips.

**The top bar is buttons.** It is 24 px instead of 22. New Task, New Event, Planner, Archive and Settings are real buttons in each variant's style, in Fixedsys 16 as you like it. Quit sits at the right end, in the warning colour.

**The clock hangs from the top bar at the right.** It is a plate across the right column, 1485 to 1907 and 0 to 64 px, with a 40 to 48 px clock and the weekday and date next to it.
- To make room, the weather window starts at y 72 instead of 30.
- The popup covers 72 to 829, so the clock stays visible while you hover.

**The weather is reworked.** Every slot is one centred column: hour, icon, temperature, on one vertical axis.
- The temperature is no longer off to the side.
- Each day gets a header ("Wednesday · today", "Thursday · tomorrow"), with a hairline under it.
- Icons are original pictograms in each variant's style, at 38 px instead of 48.
- The now slot is a capsule, well or bubble in the variant's accent.

**The popup takes the weather's and the notepad's place.** Because bodies are see-through, the popup can't just lie on top of two other windows. While it's up, those two are not painted, so its translucent body shows the picture, not their text.

**Windows and their controls:**
- Task list, weather, notepad, Next up and the popup each get a title bar.
- Each has three controls, which are decorative and original: fold (a chevron), pin (a diamond or a dot) and close (×). They are drawn as gumdrops, bevelled squares or glass beads, never as any system's own set or arrangement.
- An *active* window (the popup) is vivid. The rest are the softer, greyer *inactive* version, as the era did, which keeps the wall calm.

**The cards** change only what their existing paint calls draw:
- the fill colour;
- the outline stroke's colour and width;
- the fold's colour;
- the text and halo colours;
- the pills.

Gloss, where there is any, is a second mesh over the card's own vertices. Size, position, rows, motion, fold geometry and the double number (Anton 16) are untouched.

**The metro list** keeps its time column, line, stations, names and following days. Only its inks and the shapes of its stations change.

**Glow.** Strong's halo stays on every line of body text (black at about 85 %), so type holds up over a busy picture. Title text gets a 1 px drop shadow instead, which is the era's way.

**Originality.** I used no system artwork, logos, names or fonts and no start-button lookalike: there is no button set apart at the left. Controls, pictograms, colours and chrome are drawn here. The faces are all SIL OFL.

### The stand-in

`assets/standin_source.png` is an original flat-colour illustration I drew for this: a pink-to-orange sky, a ringed sun with rays, a city, hills, a striped sea, stars, petals, a speech bubble, halftone dots, and a big figure with blue twin-tails in a red jacket.

It is laid behind the app **brighter and sharper than the build lays the photo**: 42 % brightness with a σ 3.3 blur, against the photo's 28 % and σ 6.6. That makes legibility harder than your real setting will. The `*-standin*.png` renders show the figure, the city and the sun through every window, with the text still readable.

---

## A · GUMDROP (my pick)

**Idea.** Chunky, friendly gel windows in jade. The title bars are rounded on top with a glossy upper half, the controls are gumdrops, the buttons are pills, and the cards get a cartoon outline. It is the early-2000s desktop drawn a little like a cartoon, which sits well with illustrated art.

**Materials.**
- **Gel:** jade, `#7AD9C8` to `#1F8F80` with a white gloss on the upper half. Inactive windows use `#8CC3BA` to `#3E7C73`.
- **Frame:** 3 px of the gel colour, with an 11 px radius on top and 7 px below.
- **Body:** pale jade, `rgba(170,235,225)` at 0.20 to 0.12, with a 1 px top highlight.
- **Coral** `#FFA08A` to `#D9503C` is used for close, Quit and "overdue".
- **The clock plate** is a darker jade gel with a recessed screen.
- **Cards:** vivid hues. The edge is the hue × 0.42 at 1.6 px, which is the cartoon outline. Gloss is white at 34 % fading by the middle of the card. **The bent edge** is the hue mixed 38 % toward white.

**Type.** All of it is SIL OFL, from the static TTFs in `google/fonts`.

| role | face and size | file |
|---|---|---|
| **names** | M PLUS Rounded 1c Medium, **15.5 px** on 20 px rows | `ofl/mplusrounded1c/MPLUSRounded1c-Medium.ttf` |
| **cards' text** | M PLUS Rounded 1c Medium, **12 px** on the build's 13 px rows (about 19 characters per 112 px row; today's Lexend 11 fits about 21) | same file |
| titles and weekdays | M PLUS Rounded 1c ExtraBold, 14 and 15 px | `…/MPLUSRounded1c-ExtraBold.ttf` |
| clock, headline, temperatures, the popup's date | M PLUS Rounded 1c Black, 44, 28, 19 and 60 px | `…/MPLUSRounded1c-Black.ttf` |

It is a rounded Japanese gothic: cartoony, very legible at size, and at home next to anime art.

## B · BEVEL

**Idea.** The classic two-pixel bevel window, cleaned up and made translucent:
- a lilac-silver frame, light at the top-left and dark at the bottom-right;
- a plum-to-orchid title strip with pixel titles;
- square bevel controls, raised buttons and sunken wells.

It is the most retro of the three, and the calmest.

**Materials.**
- **Frame:** the face is `rgba(206,200,220)` at 0.62, in a 4 px band only, so the body stays see-through. The bevels are white at 80 % and 30 %, and near-black at 85 % and 40 %.
- **Title:** `#4E3880` to `#B27BB5`. Inactive titles are `#655C78` to `#A497B2`.
- **Body:** `rgba(150,138,180)` at 0.20, sunken.
- **Cells** are sunken wells; the hovered day is raised.
- **Cards:** muted hues with a 1 px dark edge and a 2 px inner highlight. **The bent edge** is the paper's back, the hue × 0.68.

**Type.** All SIL OFL, from `google/fonts`.

| role | face and size | file |
|---|---|---|
| **names** | Andika Regular, **16 px** on 20 px rows | `ofl/andika/Andika-Regular.ttf` |
| **cards' text** | Andika Regular, **12.5 px**, about 19.5 characters per row | same file |
| headline, temperatures, the popup's weekday | Andika Bold, 28, 19 and 27 px | `ofl/andika/Andika-Bold.ttf` |
| titles, labels, clock, the popup's date | Silkscreen Bold at 16, 40 and 56 px. These are whole multiples of its 8 px grid, so it stays crisp. | `ofl/silkscreen/Silkscreen-Bold.ttf` |

Andika (by SIL, made for clarity) is friendly and clear. Silkscreen is the pixel accent.

## C · BUBBLE

**Idea.** The glossy, bubbly desktop just before blurred glass:
- pearl title bars split by a specular line;
- pinstriped translucent bodies with a 13 px radius;
- three glass beads in azure, lime and lilac for controls;
- azure gel capsules for buttons;
- the clock in a bubble-gum display face.

**Materials.**
- **Pearl:** `rgba(244,248,253)` to `rgba(186,203,224)` with the split at 50 %. Inactive is greyer.
- **Body:** 1 px white pinstripes at 5.5 % every 3 px, over `rgba(190,218,245)` at 0.17 to 0.12.
- **Accent:** azure gel `#A8DDFF` to `#2B86D8`; coral for Quit.
- **Cards:** candy hues with a strong top gloss and a glow at the bottom edge. The edge is the hue mixed toward white. **The bent edge** is glassy: the hue at 60 % toward white.

**Type.** All SIL OFL, from `google/fonts`.

| role | face and size | file |
|---|---|---|
| **names** | PT Sans Regular, **16 px** on 20 px rows | `ofl/ptsans/PT_Sans-Web-Regular.ttf` |
| **cards' text** | PT Sans Regular, **12.5 px**, about 21 characters per row (as many as today) | same file |
| titles, weekdays, clock, headline, temperatures, the popup's date | Sniglet ExtraBold at 15 and 16, 48, 29, 20 and 64 px | `ofl/sniglet/Sniglet-ExtraBold.ttf` |

**Caveat:** the pearl title bars are the brightest strips of the three (about 153). If C wins, they can go a tone darker.

---

## Building it in egui 0.35

- **Chrome is baked, as skins were.** For each variant and state (active or inactive), the title bar, frame, buttons, clock plate and controls are small PNGs drawn as **9-slice** meshes, nine quads each, with `TextureOptions::LINEAR`. C's pinstripes are a 1×3 tile with `TextureWrapMode::Repeat`.
- **Bodies are painted:** a `rect_filled` with the translucent tint and a 4-vertex gradient mesh for the sheen. There is no frost, so the backdrop pass is the existing one.
- **Cards:**
  - colours and stroke width go into the existing `convex_polygon`, `closed_line` and `rect` calls;
  - the gloss is one extra `Mesh` over the polygon's own vertices, with alpha by y;
  - the fold keeps its triangle and only takes a colour.
- **Clock:** the trial already repaints once a minute for its clock, so the plate's text updates on that frame.
- **Weather:** the slot layout is three centred `painter.text` and `painter.image` calls, one centre x per slot. The icons are baked 64 px sprites drawn at 38 px, or epaint shapes.
- **Popup:** while it is up, skip painting the weather and the notepad.
- **Cost per frame:** about the same as today, at about 200 extra textured quads for the chrome. Today's halo stamps stay, the frost goes, and nothing is blurred at run time.

## My pick: A · GUMDROP

- **It is the one that reads as "windows" from across the room.** Coloured title bars and frames outline each panel, so the layout is clear at a glance, and the bodies still let the picture through.
- **It is the right era for what you described.** It is cartoony and retro-ish but clean, not pixel-retro (that's B) and not yet glossy glass (that's C). If Michael's pixel windows were "a little bit too retro", A is the clean middle.
- **It is calm all day.** Its gel is mid-tone jade, not pearl or white, and inactive windows go greyer, so only the popup is vivid.
- **Its type is the best fit for illustrated art.** M PLUS Rounded is soft, cartoony and very legible at 15 to 16 px.

Try B if you want it calmer and more retro, and C if you want it glossier.

## Files

All under `SCRATCH/ines/out2/`:

**Screens.** Every screen is 1920×1080 at device scale 1. For each variant there is a rest screen, the popup with Thu 17 hovered, the stand-in at rest, and the stand-in with the popup:
- **A · Gumdrop:**
  - `varA-gumdrop-rest.png`
  - `varA-gumdrop-popup.png`
  - `varA-gumdrop-standin.png`
  - `varA-gumdrop-standin-popup.png`
- **B · Bevel:**
  - `varB-bevel-rest.png`
  - `varB-bevel-popup.png`
  - `varB-bevel-standin.png`
  - `varB-bevel-standin-popup.png`
- **C · Bubble:**
  - `varC-bubble-rest.png`
  - `varC-bubble-popup.png`
  - `varC-bubble-standin.png`
  - `varC-bubble-standin-popup.png`

**Detail sheets** (`varA-gumdrop-detail.png`, `varB-bevel-detail.png`, `varC-bubble-detail.png`). Each holds:
- 1:1 crops: the buttons, the clock, a title bar, task rows, two cards, the weather, Next up, the popup's top, and the stand-in;
- 2× nearest-neighbour insets: the buttons, the controls, a window corner, the cards and two weather slots;
- the faces set live at 1:1 on the window body.

**Source** (`src/`):
- `win.html?v=A|B|C&hover=1&bg=photo|standin` renders a screen, using:
  - `win.js` (layout and shared parts);
  - `varA.js`, `varB.js`, `varC.js` (every material number);
  - `win.css`;
  - `common.js` and `shared.js` (round 1's data, card geometry and list layouts).
- `sheet2.html?v=…` makes a detail sheet.
- `renderall.js` and `rendersheet2.js` are the Playwright scripts.
- `bake2.py` makes the stand-in.

**Assets** (`assets/`):
- `backdrop_photo.png`: the build's 28 % backdrop of the photo, from Michael's kit;
- `standin_source.png`;
- `backdrop_standin.png`.

**Fonts** (`fonts/`): the static TTFs above. Fixedsys, Space Mono and Anton are kept from today.

The mockups are browser renders. egui will draw thin strokes slightly lighter. Every face here has sturdy stems, and Silkscreen is used only at multiples of its grid.

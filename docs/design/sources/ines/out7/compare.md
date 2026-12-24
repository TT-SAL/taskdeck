# Three consoles on PLATFORM's layout

These are three versions of the combat-information centre of a capital ship. All three use Michael's PLATFORM layout unchanged:
- the task list on the left;
- the calendar's seven columns and five weeks, at the build's cells (160×215 on a 170×225 pitch);
- each day as a metro line with stations: the time, then the full name on up to three lines, then "+N more";
- the right column in station order: clock, Next up, weather, notes;
- the popup over the weather and the notes.

The data is the same fixture data as my earlier rounds.

Each version is a different display era, so the three cannot blur together:
- **V1 BOARD:** a 1970s hardware console. Lamps, engraved plates, fluorescent readouts.
- **V2 SCOPE:** a 1980s plotting console. Amber raster CRTs.
- **V3 GLASS:** today's flat-panel console.

## What makes them "the real thing" (and not round 9's toy)

- **Every mark does a job.**
  - The rulers under the weekdays are the day's 24 hours: a tick every three hours, a longer one at noon, and a "now" mark at 20:15 on today.
  - The numbers down the right edge are real ISO week numbers: 51, 52, 53, 01, 02.
  - The codes are reference designators, the way assemblies are labelled in real equipment: 1A1 to 1A7 in V1, DSPL/4A in V2, MFD in V3.
- **Light, not paint.** Colour only ever comes from something that emits light:
  - a lamp lens or a lit legend in V1;
  - phosphor in V2;
  - the cockpit colour convention in V3.
  Nothing is a candy fill.
- **No friendly shapes.**
  - Frames are square steel, a CRT bezel or a machined bezel. There are no cut corners and no big rounded plates.
  - Large numerals are thin: vacuum-fluorescent segments with their unlit segments faintly showing (V1), stroke-written vector digits (V2), or B612 Regular (V3).
- **Time reads at a glance.**
  - Things already past are quieter: dark lamps in V1, dimmer phosphor in V2, 58 % white in V3.
  - The next thing (Thu 06:00) is marked: the brightest lamp, a ringed marker, or a green ring.
- **Hazard marking appears once,** on V1's Quit, which sits under a hinged guard as a real "dangerous" switch does.
- **The owner's constraints hold in all three:**
  - The photograph shows through every panel. Panels are glass; the frames are thin.
  - The whole screen sits at 53–59 mean luma, the same band as BEVEL DELUXE as built (56).
  - The top bar is made of real keys.
  - The clock and date are big, at the top right.
  - Each weather slot is one centred column.
  - Text at 1:1 is about PLATFORM's size: cell names are 13 px Plex, 17 px VT323 or 12 px B612, against PLATFORM's 13 px Barlow Semi Condensed.

## V1 · BOARD (`v1-rest.png`, `v1-cards.png`, `v1-popup.png`)

**What it is.** A fleet console of the 1970s. Each region is a panel insert of lightly smoked glass in a grey steel frame. The panels are:
- held by quarter-turn fasteners;
- named on black engraved plates (TASKS, NEXT UP, WEATHER, NOTES, DAY BOARD);
- carrying their reference designator in a corner.

**The calendar.** It is the console's mimic board, the kind plant and rail control rooms use to draw their lines.
- Each day is a painted line, and each thing is an **indicator lamp** on it, with a chrome ring and a lens in the slot's colour:
  - round for tasks and plans;
  - square for events;
  - a ring for calendar feeds.
- Future things are lit, past ones dark, and the next thing glows strongest.
- A due task carries a small lit amber "DUE" legend.
- Today's date is a lit amber legend window.
- An all-day feed (Mon 21's holiday) is a lit annunciator in its colour.

**The rest of the screen.**
- **Top bar:** legend switches. Planner is the lit (active) one, and the shown states are normal, active, hover and pressed. Quit sits under a guard with yellow-and-black stripes.
- **Clock:** a vacuum-fluorescent readout, 20:15 in thin teal segments. Beside it are the weekday, the date, and "WK 51 · DAY 350", engraved.
- **Next up:**
  - an event timer, T− 9:44;
  - a bank of four annunciators: FREE (lit), BUSY, DUE, ALERT;
  - the next three things, each on its lamp.
- **Weather:** a met repeater. Each slot shows the hour, then the sky **in synoptic notation**: an open circle is clear, a quarter filled is fair, a full circle is overcast, two dots are rain. Then the temperature. The "now" slot has an amber rim, and a printed key sits at the bottom, as met charts carry one.
- **Notes:** Fixedsys on faintly ruled glass.
- **Popup (Thu 17):** a DAY BOARD panel with:
  - the big date;
  - the day strip of synoptic symbols;
  - a day bar with the day's busy spans in lamp colours;
  - the metro list with lamps, end times, details and notes;
  - then Friday.

**Type.**
- **IBM Plex Sans Condensed** Regular, Medium and SemiBold, from `ofl/ibmplexsanscondensed/`, for all engraving and reading. The app already bundles the Regular.
- Fixedsys for the notes.

**What it costs to build.** The most of the three, about BEVEL DELUXE's size. Parts (PNG):
- the steel panel frame (a 9-slice, centre clear);
- a fastener sprite (four slot angles);
- the engraved plate (a 9-slice);
- five key caps: normal, hover, pressed, lit and Quit;
- the hazard guard;
- the VFD window;
- the engraved cell window;
- a lamp sheet: 9 slots × round/square/ring × lit/dark, at 11 px;
- lit and unlit annunciator legends in five colours.

Code:
- seven-segment figures (hexagonal polygons; a few dozen lines);
- the synoptic symbols (a circle, a pie sector, dots);
- the ruler ticks;
- the lamp's past/future state.

## V2 · SCOPE (`v2-rest.png`, `v2-cards.png`)

**What it is.** A plotting console of the 1980s.
- Each region is an **amber raster CRT** in a charcoal bezel, with:
  - four screws;
  - a green power lamp;
  - a silkscreened code (DSPL 1 · 4A1 and so on).
- The screens are tinted glass with scanlines, a warm phosphor haze and a vignette.
- Everything on them is drawn by the display: raster type, vector lines and markers, and the clock and countdown in **stroke-written numerals**, thin vector digits with a little bloom.
- Emphasis is brightness or **inverse video**, never a second colour: today's date, WED, FREE, "+3 MORE", OVERDUE and the task numbers are amber blocks with dark letters.

**The calendar.** It is one large plot display:
- the weekday scale along the top;
- registration corners on every day;
- week numbers silkscreened on the bezel.

Each day is a vector line with markers:
- ● a plan;
- ◆ a task that is due;
- □ an event;
- ○ a feed (so the ◇ prefix is dropped here; the ring says it).

Times are written the operations way, 0600 rather than 06:00. A task's slot is its **number** in inverse video beside the time.

**The rest of the screen.**
- **Top bar:** grey terminal keycaps with dark legends. Planner has its lamp lit; Quit is an orange-red key in a recessed collar.
- **Weather:** raster sky glyphs (sun, moon, cloud, rain), set dot by dot, as a character generator holds them.

**The catch.** It is **monochrome**: the slot colours become numbers and marker shapes. Its dimmer, warmer screens may also sit close to the "Phosphor" look you didn't like, though it measures 53, not dark.

**Type.**
- **VT323** (`ofl/vt323/VT323-Regular.ttf`) on the screens. The app already bundles it.
- **Fira Sans Condensed SemiBold** (`ofl/firasanscondensed/`) for the silkscreen and the keys.
- Fixedsys for the notes.

**What it costs to build.** Middle.

Parts (PNG):
- the bezel (a 9-slice frame);
- the screw and power-lamp sprites;
- a 1×3 scanline tile, repeated;
- the vignette;
- four keycaps and the key lamp;
- a 6-frame raster weather sheet.

Code: everything else is text and lines.
- Bloom is the app's existing glow stamps, in amber.
- Inverse video is a rectangle with dark text.
- The stroke numerals are a dozen small paths.
- The markers are drawn.

## V3 · GLASS (`v3-rest.png`, `v3-cards.png`)

**What it is.** Today's console: flat displays behind thin machined bezels, with small screws and a page code such as MFD 1.

Everything is in **B612**, the typeface Airbus commissioned for cockpit screens. Colour follows the cockpit convention:
- white for data;
- cyan for legends, scales and times;
- green for now and active (today, Planner, the "now" slot, the clock's marker);
- amber for caution (DUE);
- red for warning (OVERDUE, Quit).

Slot colours live only in the small symbols (● ■ ○) and in the task list's numbered boxes.

**The calendar.** A fine dot grid behind it, the weekday scale with today's ▼ and a now-mark, and each day a route line with symbols.

**The rest of the screen.**
- **Clock:** 20:15 in B612 Regular at 56 px, the date beside it, and under both **the day as a scale**, 00–24, with the time so far in green.
- **Top bar:** soft keys with backlit legends. The active one has a green lamp bar; Quit has a red one.
- **Weather:** thin line pictograms (sun, moon, cloud, rain).

**Type.**
- **B612** Regular and Bold (`ofl/b612/`). The app already bundles the Regular.
- Fixedsys for the notes.

**What it costs to build.** The least.

Parts (PNG):
- the bezel (a 9-slice frame);
- the screw sprite;
- three soft keys and the lamp bar;
- a dot-grid tile;
- a white line set of the weather skies.

Code: rectangles, lines, symbols and tags.

**The catch.** It is the most familiar look, the "modern dark dashboard". It is the least of a carrier and the least tactile of the three.

## Side by side

| | V1 BOARD | V2 SCOPE | V3 GLASS |
|---|---|---|---|
| era and technology | 1970s hardware: lamps, engraved plates, VFD | 1980s amber raster CRT | today's flat panels |
| panels | smoked glass in steel, fasteners | CRT glass in bezels, scanlines | glass in thin machined bezels |
| a station on the day's line | a lamp (lit, dark, glowing next) | a vector marker; the task's number in inverse | a symbol in the slot's colour; a green ring on the next |
| slot colours | kept (lamp lenses) | lost (numbers and shapes) | kept (small symbols) |
| big numerals | VFD seven-segment | stroke-written vector | B612 Regular |
| weather | synoptic notation, with a key | raster glyphs | line pictograms |
| type | IBM Plex Sans Condensed | VT323, Fira Sans Condensed | B612 |
| top bar | legend switches; Quit under a hazard guard | terminal keycaps | soft keys with lamp bars |
| build cost | most | middle | least |

## My pick: V1 · BOARD

- **It is the real thing.** It is the one you could build in a workshop: steel, glass, fasteners, engraved plates, lamps, a fluorescent clock. It is the closest to the "carrier in space" control room and to the engineered panels in your references.
- **It keeps BEVEL's tactility.** The parts you love about BEVEL (raised keys, lit states, things that look pressable) exist here as hardware rather than as cartoon.
- **The metro day becomes literal.** It is a mimic line with lamps. Lit means still to come, dark means done, and the brightest is next, so the day reads at a glance across the week.
- **It keeps your colour habit and stays readable.** The slot colours stay, as lamp lenses. Text is white engraving at the sizes PLATFORM uses, and the screen sits at 58.

The one new habit it asks for is the synoptic weather notation. The panel prints its key, and if it doesn't win you over, V3's pictograms drop straight in.

- **Runner-up: V2 SCOPE,** if you want the atmosphere of the amber screens in your references more than the slot colours.
- **V3 GLASS** is the cheapest and cleanest, but it is the least of a carrier.

## Brightness

Mean luma, 0.299 R + 0.587 G + 0.114 B, on a scale of 0 to 255. Everything is on the photograph as the build lays it (28 %, σ 6.6).

| | whole screen | calendar | first week of cells | task list | right column | top bar | brightest 40×40 block |
|---|---|---|---|---|---|---|---|
| the photograph alone | 41.4 | 42.4 | | | | | |
| BEVEL DELUXE as built, for reference | 56.3 | | | | | | |
| **V1 BOARD** | **58.5** | 57.1 | 76.5 | 63.1 | 61.0 | 67.4 | 140 |
| V2 SCOPE | 53.0 | 52.5 | 72.9 | 56.7 | 53.2 | 62.2 | 109 |
| V3 GLASS | 56.7 | 56.7 | 76.9 | 59.0 | 59.0 | 41.7 | 124 |
| V1 popup (Thu 17 hovered) | 57.2 | 57.7 | | | the popup panel: 46.4 | | |

- How the regions were measured:
  - Calendar: x 264–1482, y 26–1080.
  - First week: the first row of cells.
  - Right column: x 1485–1907, y 28–1065.
- All three sit inside 45 to 90, none darker than the build's BEVEL, and nothing large passes 170.
- The brightest 40×40 blocks are:
  - in V1, the lit Planner key, then Mon 21's lit holiday legend;
  - in V2, the grey keycaps;
  - in V3, the clock's white figures.

## Files

All in `out7/`:
- **Screens:** `v1-rest.png`, `v2-rest.png`, `v3-rest.png`, each 1920×1080 at 1:1 on the photograph.
- **Popup:** `v1-popup.png`, with Thu 17 hovered and its day board up.
- **Card sheets:** `v1-cards.png`, `v2-cards.png`, `v3-cards.png`. Each shows two weeks at 1:1, then three day cells at 3× (Wed 16 today, Thu 17 with "+3 more", Mon 21 with the all-day holiday).
- **Fonts:** `fonts/`, each with its OFL.txt.
- **Source:**
  - `src/c7.html` (`?v=1|2|3&hover=1`);
  - `src/core7.js`: the layout, the metro day, segment figures and synoptic symbols;
  - `src/v1.js`, `src/v2.js`, `src/v3.js`;
  - `src/screen7.js`;
  - `src/render7.js`;
  - `src/cards7.py`: the sheets and these brightness figures.

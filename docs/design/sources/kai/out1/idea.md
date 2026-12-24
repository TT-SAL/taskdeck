# LEADLIGHT — TaskDeck as a Prairie School art-glass window (Kai)

**The idea.** TaskDeck is one leaded-glass window and your picture is the view through it. Free time is clear glass, and the things you plan are pieces of coloured glass held in brass came, as in the "light screens" of the Prairie School (Chicago, about 1900–1917).

**Why it is grounded.** It is a real craft with physical rules. Glass is cut into convex pieces, and every piece is held by came that runs on to another line. The Prairie men kept most of the glass clear, so the view stayed, and put colour in small pieces. Horizontals lead, and the bottom rail of a sash is the heaviest. They also designed everything in a house as one thing: glass, lettering and furniture. That last point answers "the cards are disjunct". Here the cards, the panels, the keys and the clock are cut from the same glass, held in the same came and lettered in the same faces.

## The rules (everything below follows from them)

1. **The view comes first.** Panels and empty days are clear glass, barely tinted (8–14 % warm smoke, plus a faint wave of drawn glass). Lettering on a panel gets smoked glass (34–44 %). Nothing is opaque except small pieces: jewels, chips, keys and came.
2. **Everything is held by came.** Lines are antique brass with an H-section profile, lit from above (4 px inside, 6–7 px for frames). Sashes have a 12 px bottom rail. Neighbouring panes share one came, so there are no gaps. Week lines are drawn over the day lines.
3. **Colour is glass, lit from behind.** Coloured pieces are opalescent. They show the picture diffused, not hidden, under their own colour (α 0.86–0.95), with a lighter core, milky wisps and edges that darken toward the came.
4. **Lettering is painted on glass:** cream on darker glass, umber on cream. A painted letter never floats over the clear view without a halo.
5. **Gold is the present, and only the present:** today's pane in gilded came, today's jewel and weekday, the current weather hour, the clock's corner jewels and the "free" roundel.
6. **One ornament,** as the Prairie windows had: the clock carries a border band with gold jewels where its lines cross. Everything else is plain.

## Palette

| slot | glass | rgb | used for |
|---|---|---|---|
| 0 | smoke | 110 102 92 | importance 0, no horizon, "whenever", routines: the calmest |
| 1 | sage | 74 126 100 | importance / horizon 1 |
| 2 | moss | 124 124 46 | importance / horizon 2 |
| 3 | amber | 186 104 38 | importance / horizon 3 |
| 4 | gold-ruby | 172 38 54 | importance / horizon 4: the most pressing |
| 5 | cobalt | 50 86 166 | events |

- Slots 1–4 are a ramp from cool and calm to hot. The six keep a similar weight, and ruby is kept for what presses most.
- **Feeds keep their own colour, in one place only.** A feed item's time piece is a jewel in the feed's colour (team 200 120 40, club 120 175 110, holidays 90 140 200). Its name sits on **reeded clear glass**: ribbed and see-through, the world outside.
  - The daily stand-up no longer paints every weekday orange.
  - The app's ◇ prefix is dropped, because the material says "from a feed".
- **The rest of the palette:**
  - cream `#F4EAD3` for lettering;
  - umber `#2B1F14` for lettering on cream;
  - cream opal for the day jewels and due chips;
  - smoke opal for next month's jewels;
  - gold `#EBC777` for the present.
  - Brass came: core `#7B603A`, light `#B39465`.

## Type

These are three faces of the window's own years (SIL OFL, static TTFs from google/fonts):

| face | its source | used for |
|---|---|---|
| **Della Respira** | a revival of ATF's Della Robbia (1902), the Arts and Crafts inscriptional roman | the "inscriptions": the clock (86 px), weekday (27), popup date (68), day jewels (19), card hours (17), temperatures (18), "Free for…" (34), and tracked capitals for labels and keys (12–15 px, tracking 2.4–4 px) |
| **News Cycle** | a revival of ATF's News Gothic (1908), the draftsman's plain gothic | reading: task names (16), card names (13.5 on 16 px rows), popup names (16.5), details (11.5 tracked) |
| **Courier Prime** | the office typewriter | your notes (14) |

## What changes in the structure, and why

- **Layout** (1920×1080):
  - **Transom (keys), 8–1500 × 4–44.** Six bevelled honey-glass keys, with Quit in ruby at the right end. The bars of the empty lights stand on the calendar's pane lines.
  - **Clock, 1516–1912 × 4–144.** A 86 px clock and the date.
  - **Task list, 8–280 × 50–1074.** A side light: 16 rows at a 60 px pitch, with a border band of coloured glass down the left and a chip column at the right.
  - **Calendar sash, 287–1505 × 50–1074:**
    - **the weather is now a frieze across its head**, 48 hours of sky as a clerestory of 24 small lights. Each slot is one centred column: hour, a leaded pictogram, temperature. Sky sits above the days, where it is outdoors;
    - under it, the weekday band;
    - week rows at a 184 px pitch, with panes 168 × 180 at a 172 px pitch. 4.9 rows are visible, and the fifth scrolls under the bottom rail.
  - **Right light, 1516–1912 × 150–1074.** Next up sits directly under the clock, with the notes below it. The hover popup replaces both and gets 920 px of height.
- **Card anatomy:**
  - Each day pane has a **day jewel** (30 × 24, the number once, in Della) at the head of a **stem**.
  - Up to three cards hang off the stem in **fixed 50 px slots**, so card lines run level across the week, as Prairie horizontals do.
  - A card is **two pieces**: the **time piece** (hour large, minutes small) and the **name piece** (two lines). There is no fold and no second, rotated number.
  - An overflow shows as "+ 1 more" in the day's band. An empty day is one clear light.
  - Today is held in gilded came. On hover, the day's glass lights up and its came turns pale.
  - A heavier came steps along the edge where one month gives way to the next, and the first day of the new month carries the month's name.
- **The popup** reads as the day's own leaded strip:
  - the date in a cream jewel;
  - the day's sky as 12 small lights;
  - the day as a 24-hour strip of glass, clear where free;
  - the list on a stem with stations: a square for a plan, a diamond for a feed, a notch for a due task, a disc for an event.
- **Next up:** "Free for 9 h 44 min" sits on clear glass beside an empty gilded roundel. Free time is the view here too.

## Brightness

Mean luma, 0–255. The full table is in `brightness.md`.

| backdrop | whole screen, rest / popup | calendar | task list | right column | brightest 32×32 |
|---|---|---|---|---|---|
| photo | 56 / 58 | 56 | 58 | 40 / 47 | 192 (the "3d" chip); 198 (the popup's "17" jewel) |
| stand-in | 74 / 75 | 76 | 71 | 62 / 66 | 194; 199 |

- Under 3.5 % of pixels pass 170: lettering, the cream jewels and gold.
- The largest bright piece is the popup's 94 × 92 date jewel.

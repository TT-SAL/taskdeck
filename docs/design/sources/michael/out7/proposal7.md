# Three flat console skins (Michael, round 7)

These are original work in the flat sci-fi console genre. The references set the mood only. Nothing is copied, traced or quoted from them: no layouts, names or labels.

| | the look | faces |
|---|---|---|
| **TEAL CONSOLE** (my pick) | see-through teal screens with peach accents; cut-corner modules, thin rules, hatched title ends, a dot grid, a ring gauge of the day | Khand, Share Tech Mono |
| **AMBER CONSOLE** (cheapest to build) | **the same parts in one warm ink**: amber rules, readouts and icons, with the cards' own hues kept on their edges; a tick scale of the day | Sarpanch, Tomorrow, B612 Mono |
| **RACK** | each window a **rack-mounted screen**: a light painted bezel with screws, an F-key band with a model code under it, light hardware keycaps in the top bar | Saira Condensed, Share Tech Mono |

## TaskDeck as a console

| TaskDeck | on the console |
|---|---|
| task list | the **job queue**: J01… codes, a 5-block urgency bar, status chips (filled due, outlined estimate, red overdue) |
| calendar days | **bays**: one corner cut and hatched, a TODAY chip, a hatched hover |
| weather | **atmospherics**: a 24-tick scale per day, and each slot one centred column (hour, icon, temperature) |
| Next up | a **countdown**, "T− 09:44", with a 12-segment bar of hours until the next thing, then the next three things |
| notes | a **log**, with line numbers in the margin and a block cursor |
| top bar | **hardware keys** in four states; Quit at the board's right edge |
| clock | **a big readout** at the top right in blocky segment digits, with the weekday, the date and the day gone |

The real labels stay large and plain: TASKS, WEATHER, NOTES, NEXT UP and the weekday names. The invented codes ("Q-16", "ATM-48", "LOG-01", "T-CNT", "BAY 17") are 10 px at about half alpha: decoration you can ignore.

## The rules

**See-through.** Screens are tints at α0.18–0.22, with no blur and a dot grid at α0.2. Only thin parts are near-opaque:
- the 1.5 px rules;
- the 28 px title strips;
- the keys;
- the clock plate;
- in Rack, the 8 px painted bezels and F-key bands.

Peach appears only in accents: chips, the today rule, the active key, the countdown prefix and the gauge.

**Layout:** as round 6 and Ines's.

| surface | rectangle |
|---|---|
| top bar | 0..24 |
| clock | 1485,0 → 1907,64 |
| tasks | 8,30 → 264,1065 |
| weather | 1485,72 → 1907,606 |
| notes | 1485,618 → 1907,829 |
| Next up | 1485,842 → 1907,1065 |
| popup | 1485,72 → 1907,829 |

While the popup is up, the weather and notes windows aren't painted.

**Calendar:**
- The bays are the skin's own frames, 160×215 at the build's pitch, and the motion is untouched.
- Cards change only their fill, outline, bent-edge colour, text and hour tags.

## Brightness

These are mean luma, 0–255, at rest. "Body" is the notes window's body; "title" is its title strip.

| skin | backdrop | whole screen | a screen body | a title strip | brightest 32×32 area |
|---|---|---|---|---|---|
| backdrop alone | photo | 41 | 30 | – | 84 |
| backdrop alone | stand-in | 72 | 67 | – | 119 |
| **TEAL** | photo | **55** | 40 | 58 | 139 |
| | stand-in | **78** | 69 | 66 | 141 |
| **AMBER** | photo | **51** | 37 | 52 | 144 |
| | stand-in | **74** | 67 | 60 | 144 |
| **RACK** | photo | **57** | 37 | 39 | **168** |
| | stand-in | **78** | 64 | 48 | **170** |

**All six screens are inside 45–90.** Teal and Amber stay at 144 or below everywhere.

**Rack's light paint is at the limit.** Its busiest 32×32 patch, where the bezel, an F-key band and keycaps meet, measures 168–170. If it feels bright on the wall, take the paint down 10 %, as its sheet says.

## The files

All in `out7/`.

**For each skin** (`teal`, `amber`, `rack`):
- `<s>-rest-photo.png`
- `<s>-popup-photo.png`
- `<s>-rest-standin.png`
- `<s>-popup-standin.png`
- `<s>-details.png`: every crop at 1:1, with a 2× inset under it. The crops are:
  - the keys in all four states;
  - Quit and the clock;
  - a window's chrome;
  - the job queue;
  - today's and Thursday's bays;
  - the hovered bay;
  - atmospherics;
  - the countdown;
  - the log;
  - the popup;
  - the stand-in.

**Skin sheets:**
- `skin-teal.md` covers Teal, and Amber as its palette and face swap.
- `skin-rack.md` covers Rack.

Each covers the twelve parts, with colours, sizes, faces, and whether a part is painted, a 9-slice (with its insets) or a sprite.

**App-ready parts:** in `assets/teal/`, `assets/amber/` and `assets/rack/`, listed in `assets/manifest.json`:

| file | size and use | skins |
|---|---|---|
| `frame.png` | 48×48 | Teal, Amber |
| `bezel.png` | 64×64 | Rack |
| `title_active.png`, `title_inactive.png` | 120 × 26 or 28 | all |
| `keys.png`, `quit.png` | 48×88, four states | all |
| `controls.png` | 42×28 | all |
| `clockplate.png` | 64×64 | all |
| `digits_big.png` | 364×46 (13 cells of 28×46: `0123456789: -`) | all |
| `digits_small.png` | 130×16 (13 cells of 10×16) | all |
| `hatch.png` | 8×8 tile | all |
| `dots.png` | 12×12 tile | all |
| `fkey.png` | 24×24 (normal and lit) | Rack |

**Source:** `skin7.html?s=teal|amber|rack&hover=1&bg=photo|standin`, `skin7.js`, `build/makeskins7.py` (which bakes every PNG), and `build/brightness.txt`.

## What doesn't fit the twelve parts

The skin system would need these hooks:
1. **Digits from a sprite sheet** for the clock, the countdown, the temperatures and the popup's date (as in round 6).
2. **Corner cuts:** a per-corner 45° cut for cells, slots, chips, keys and hour tags, drawn as convex polygons.
3. **Tinted tiles:** the dot grid in screen bodies and the hatching in dividers, cut corners and hovered bays. Each is a small white tile drawn tinted, with UV repeat.
4. **Status chips**, a new small part: filled, outlined or warning, with the corner cut. They show due, estimate and overdue.
5. **Decorative codes:** job numbers, log line numbers and window codes, generated from position, never from data.
6. **Day gauges** in the clock plate: a ring arc (Teal, Rack) or a tick scale with a marker (Amber).
7. **The countdown** in Next up: "T−" plus digit sprites, and a segment bar of hours.
8. **Rack's F-key band:** an extra strip below each window's screen, holding N keys from the sprite and a model code. The active window lights F1.
9. **Today's chip** in the bay.

## My pick, and the cheapest

**My pick is TEAL CONSOLE.** It is the plugged-in console you described, and the teal is the blue you liked in round 5, now see-through and mid-bright (55 on the photo, 78 on the stand-in). Peach appears only where something needs your eye: due chips, today, the active key and the countdown. The real labels read from across the room, and the codes stay quiet.

**The cheapest to build is AMBER CONSOLE.** It is Teal's exact part set (same PNG shapes, same insets, same painters) with one ink. Once one is built, the other is a palette and face file. **Rack costs the most:** it adds the bezel, the F-key band with its keys, light keycaps and a model-code slot to every window.

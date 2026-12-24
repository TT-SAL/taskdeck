# PLATFORM: TaskDeck as a station's glass wayfinding

**The idea.** You stand in a metro station and read the day off its glass. Every panel is a **clear glass pane** mounted on stainless standoffs, and your picture is the world behind the glass. Everything on the glass is something a sign shop could cut from **vinyl**:
- white lettering;
- line-colour bullets and bars;
- frosted bands;
- the platform's number on a small white plate.

There is one electrical thing, the **departure indicator**: amber LEDs behind smoked glass, the way every platform shows the next trains.

**Each day is a line diagram.** Its number stands on a platform plate, and its things are stations down a thin line: time, a bullet in the line's colour, the full name. That is the metro line you call golden, now on every day of the month and not only in the popup.

## The rules

Everything below comes from these rules.

1. **Glass, vinyl and steel, and nothing else.**
   - Panes are clear: white at 5 %, with a 1 px light edge top-left and a dark edge bottom-right, the way a polished glass edge catches light. There is no blur.
   - Vinyl is solid, but only ever small: plates, bullets, bars, bands and letters.
   - Steel is only the standoffs and the key rims.
2. **Lettering is white vinyl with a dark backing,** a 2 px shadow halo, so it reads on any picture.
3. **Colour means a line.** It appears only as bullets, bars and notice bands, never as a large fill.
4. **Yellow means now.** It is used only for today's plate and rule, today's weekday, the weather slot for now, and the clock's centre.
5. **One type family for the signs** (Barlow, drawn from highway-sign lettering), a dot-matrix face for the live indicator, and Fixedsys for typed notices.
6. **Shapes tell the kind of thing:**
   - a circle is a task or a plan;
   - a square is an event;
   - a hollow ring is a calendar feed, a "partner line";
   - a solid band is an all-day notice.
7. **Signs are capitalised words on dark vinyl bands:** Tasks, Weather, Notes, Timetable. Each has a pictogram drawn in 2 px strokes.
8. **Daylight, no glow,** except the LEDs.

## The palette (the app's colour slots, as lines)

| slot | meaning | line colour | bullet |
|---|---|---|---|
| 0 | importance 0, "whenever", routines | **grey** #8C979F | ● with "0" in the task list |
| 1 | importance or horizon 1 | **green** #36A56A | ● with "1" |
| 2 | importance or horizon 2 | **blue** #3B7DD8 | ● with "2" |
| 3 | importance or horizon 3 | **orange** #E8782A | ● with "3" |
| 4 | importance or horizon 4 | **red** #D7363C | ● with "4" (also the red of "overdue" and Quit) |
| 5 | events | **violet** #8A5CC8 | ■ |
| feeds | your team, club and holidays | **their own hue, at the lines' tone**: team #D6843A, club #60B268, holidays #5692DC | ○ hollow, as a partner line; an all-day feed event is a notice band in its colour |
| now | today and now | **signage yellow** #F2C230 | — |
| glass | panes | white at 5 %; hovered 13 % | — |
| vinyl | plates, the notes field | #E9EDF0 plates; white at 7 % for frosted fields | — |
| signs | the bands, keys and LED box | rgba(22,28,34,.86) bands; rgba(12,14,16,.58) LED box | — |

The numerals inside the task bullets mean the pressure reads without colour, too.

## Type

All are SIL OFL static TTFs from google/fonts, with the licence checked.

| face | used for |
|---|---|
| **Barlow SemiBold** `ofl/barlow/Barlow-SemiBold.ttf` | sign titles 16, keys 13, the platform plates 19 (34 in the timetable), the clock 50 and its weekday 22, temperatures 16 |
| **Barlow Medium** `ofl/barlow/Barlow-Medium.ttf` | task names 15, the date 16, popup names 16 |
| **Barlow Semi Condensed SemiBold / Medium** `ofl/barlowsemicondensed/BarlowSemiCondensed-SemiBold.ttf` and `-Medium.ttf` | the day's stations: times in SemiBold 13, names in Medium 13; chips and weather hours 13 |
| **DotGothic16** `ofl/dotgothic16/DotGothic16-Regular.ttf` | the departure indicator only: 16 and 32 px, on its own grid |
| Fixedsys | notes, typed on a frosted field, as you like them |

Space Mono and Anton leave this design.

## What changes in the app's structure, and why

**The card anatomy is new.** A day is no longer three fixed 136×60 cards with a fold and a doubled Anton number. It is a list:
- **The platform plate.** The number appears once, on a 30×30 white plate at the top-left; today's is yellow, with a 3 px yellow rule along the top edge of the cell. The 1st of the month adds "JANUARY" beside its plate.
- **An all-day notice** goes beside the plate, as a band in the feed's colour.
- **The stations,** stacked from y 50:
  - each has a bullet on a 2 px line, with the time and then the full name;
  - a name wraps to three lines (13 px on 15 px lines, 122 px wide), so most names are read whole;
  - due tasks carry a small "DUE" plate in their line's colour.
- **Overflow:** when the next station would not fit, the day ends with a "+N more ›" plate. The popup is the full timetable.
- **Motion:** the rows can still grow in as they do now. Each station is a row that eases into place, instead of three fixed slots.

**The right column follows a station's order: clock, then next departures, then conditions, then notices.**

| surface | rectangle |
|---|---|
| clock (a glass dial, plus the time in 50 px figures and the date) | 1485,28 → 1907,124 |
| Next up (the departure indicator) | 1485,132 → 1907,316 |
| weather | 1485,324 → 1907,700 |
| notes | 1485,708 → 1907,1065 |
| the popup (the day's timetable) | 1485,324 → 1907,1065, over the weather and notes, which are not painted while it is up |

Next up moves up under the clock because "what is next" belongs beside "what time is it". The notes get the room at the bottom: 357 px instead of 211.

**The rest:**
- **Weather:** two rows of six slots a day, each one centred column (hour, white pictogram, temperature), with the day's range in the header.
- **The weekday band:** a frosted strip across the board, today's day in yellow with a ▼.
- **The top bar:** sign plates you press, each with a pictogram and its word. Planner, when open, is the inverted white plate; Quit is red.
- **Unchanged:** the calendar (centre, 7 days a week, 5 rows visible, scrolling, 160×215 cells at the build's pitch), and the task list's place and size.

## Files

All in `out8/`:
- `rest-photo.png`, `popup-photo.png` (Thu 17 hovered), `rest-standin.png`, `popup-standin.png`: each 1920×1080 at 1:1;
- `cards.png`: two weeks at 1:1, then three departures at 3×;
- `detail.png`: every part at 1:1;
- `skin.md`: the parts, the brightness table, and what the skin system would need;
- source: `plat.html` (`?hover=1&bg=photo|standin`), `plat.js`, `cards.html`.

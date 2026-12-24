# CONSOLE: PLATFORM's layout, as an operations-room console

**The idea.** You are at a console in an operations room of the 1960s–70s: the kind where the day is run off flat vector graphics on screen glass, and a few hard parts you can press or read at a glance. Everything is drawn from that one world.

**Screens.** Each module is a sheet of screen glass, see-through, with a faint teal cast and a dot grid. The graphics on it are flat vector:
- 1.5 px rules, with the top-right corner of every module cut at 45° and an accent stroke on the cut;
- diagonal hatching for fills and dividers;
- blocky condensed capitals, with small codes beside them.

**Hard parts.** Only small things are solid:
- the **lit push-button legends** of the top bar;
- the **segment readouts** of the clock and the sequence timer;
- the **date plates** at the top of each day.

**Each day is a flight-plan line diagram.** The date stands on a plate; its things are stations down the line. This is PLATFORM's structure, now drawn as console graphics.

## The rules

Everything is derived from these.

1. **Screen glass and vector graphics only:** a tint of α0.17–0.18, a dot grid at α0.2, no blur. Nothing large is solid.
2. **Two inks, teal for the structure and peach for attention:**
   - rules, text, plates and codes are teal;
   - peach marks only today, now, the active key, the T-minus and due chips.
3. **Every module has the same frame:** a 1.5 px rule, the top-right corner cut 14 and the bottom-left 8, a peach stroke on the cut, a header in condensed capitals with a small code, and a hatched block at the header's end.
4. **Hard parts are small:** keys are 19 px tall; plates 34×28 (today's in peach); readouts are segment digits.
5. **Colour means a slot.** It is used only in bullets and chips, never as a fill.
6. **Shapes tell the kind:**
   - ● a task or a plan;
   - ■ an event;
   - ○ a calendar feed, hollow;
   - a hatched band is an all-day notice.
7. **Real names stay large:** TASKS, WEATHER, NOTES, NEXT UP and the weekday names. Codes (Q-16, SEQ-01, ATM-48, LOG-01, DAY-17, D1…D7, J01…) are 10 px at α0.5: quiet decoration, never data.
8. **No glow, no gradients:** flat ink, with a dark edge behind white text so it reads on any picture.

## The palette (teal colourway)

| slot | meaning | colour | bullet |
|---|---|---|---|
| 0 | importance 0, "whenever", routines | **slate** #96ACAE | ● with "0" in the queue |
| 1 | importance or horizon 1 | **mint** #70DEA8 | ● with "1" |
| 2 | importance or horizon 2 | **sky** #5CB2F2 | ● with "2" |
| 3 | importance or horizon 3 | **amber** #F2B654 | ● with "3" |
| 4 | importance or horizon 4 | **coral** #F4685C | ● with "4" (also overdue and Quit) |
| 5 | events | **lilac** #BA98F4 | ■ |
| feeds | team, club, holidays | **their own hue at the slots' tone:** team #EC965C, club #7ECC86, holidays #70A2E8 | ○ hollow; an all-day event is a hatched notice in its colour |
| ink | structure | teal #8AE8E2; text #E2F8F6 | — |
| ink | attention, now, today | peach #FFB280 | — |
| screen | modules | rgba(24,84,88,.18), dot grid α0.2 | — |
| screen | cells | rgba(24,84,88,.14) | — |

**The amber colourway** uses the same rules with an amber ink (#F6AC62), a pale peach accent (#FFDEA8), warm text (#FFECD4) and a warm screen (rgba(86,52,22,.17)). Its slots are retuned to sit on amber: slate-sand, lime, sky, gold, coral and lilac. See `amber-rest-photo.png` and `amber-cards.png`.

## Type

All are SIL OFL static TTFs from google/fonts, with the licence checked.

| face | used for |
|---|---|
| **Khand SemiBold** `ofl/khand/Khand-SemiBold.ttf` | module headers 19, keys 15, the weekday band 17, plates 22 (40 in the timetable), station times 14, the clock's weekday 23, "06:00 TOMORROW" 18 |
| **Khand Medium** `ofl/khand/Khand-Medium.ttf` | names: stations 14 on 15 px lines, the queue 17, the sequence rows 16, the popup 16 |
| **Share Tech Mono** `ofl/sharetechmono/ShareTechMono-Regular.ttf` | codes 10, chips 10, weather hours 11, the date 15 |
| segment digits | round 7's teal and amber sprites (28×46 and 10×16), for the clock, the T-minus and the temperatures |
| Fixedsys | the log (notes) |

## What is kept from PLATFORM, and what is new

**Kept: PLATFORM's layout and structure.**

| surface | rectangle |
|---|---|
| clock | 1485,28 → 1907,124 |
| Next up | 1485,132 → 1907,316 |
| weather (two rows of six a day, one centred column per slot) | 1485,324 → 1907,700 |
| notes | 1485,708 → 1907,1065 |
| popup | 1485,324 → 1907,1065, over the weather and notes |
| task list | 8,30 → 264,1065 |
| calendar | the build's cells, 5 rows visible, scrolling |

**Kept: the day as a line diagram.** The date appears once, on a plate; stations follow, each a bullet, the time and the full name, on up to 3 lines. The DUE chip, the notice band and "+N MORE ›" are all there.

**New in this world:**
- **Cells:** the cut-corner frame, with a teal corner tab (peach on today and hover), and a hatched fill when hovered.
- **Plates:** cut-corner plates, with a TODAY chip on today.
- **The weekday band:** a rule with D1…D7 codes, and today's day in peach with a ▼.
- **The clock:** a vector dial beside segment figures, and "WK 51 · DAY 84%".
- **Next up:** a sequence readout. "T− 09:44" is in segment digits, with a 12-lamp bar of the hours until the next thing; the three next things are numbered 01–03.
- **The job queue:** hatched dividers, and job codes J01… above the names.
- **The log:** line numbers 001… in a margin.
- **The timetable:** a cut-corner date plate, and the metro list re-inked into this palette.

**Not used:** no game's names, logos, icons, screens or layouts. The look comes from the craft of flat console graphics, and the pieces come from TaskDeck's own content.

## Files

All in `out9/`:
- `rest-photo.png`, `popup-photo.png` (Thu 17 hovered), `rest-standin.png`, `popup-standin.png`;
- `cards.png`: two weeks at 1:1, then three stations at 3×;
- `detail.png`: every part at 1:1, plus the amber colourway;
- `amber-rest-photo.png` and `amber-cards.png`: the second colourway;
- `skin.md`: the parts, the brightness table, and what the skin system would need;
- source: `console.html` (`?hover=1&bg=photo|standin&c=teal|amber`), `console.js`, `cards.html` (`?c=teal|amber`).

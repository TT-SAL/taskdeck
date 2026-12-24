# PROOF: the planner as a press proof on clear film

**The idea.** The planner is a press proof printed on clear film and laid over your picture, the way a printer lays a proof over artwork on a light table. Nothing is a box: pages are marked by crop marks, colour is cut masking film and translucent process ink that overprints your picture, and type is white ink. The press's own furniture does the planner's jobs: registration targets mark today and now, the colour bar is the weather, slug lines carry the metadata, and the colour key is printed on the sheet.

## The rules (everything is derived from these)

1. **The film is clear.** No sheet has a fill beyond the film's own 3.5 % base, so the picture is the page.
2. **Type and rules are white ink on a dark underbase.** The underbase is the halo, which is what a printer lays under white on film. There is one white, and nothing is dimmer than full ink except by a lighter screen, which is opacity.
3. **Colour is translucent, never opaque.**
   - Pressure is cut masking film: amber and ruby.
   - The other slots are process ink: cyan, yellow, magenta.
   - "Whenever" is non-reproducing blue, the layout pencil.
   - Subscribed feeds are **screened**, a halftone: printed elsewhere, proofed here.
4. **Things are framed by crop marks, not boxes.** The days sit on an imposed sheet, so their marks cross between them like the marks between pages.
5. **Magenta is the proofer's mark.** A registration target means today, and now.
6. **The proof's own furniture carries the information.** The colour bar is the weather, slug lines carry the codes, and the colour key is printed in a corner.
7. **What you do can be peeled.** Tasks carry a peel tab where the knife cut ends. Events and feeds are printed flat.
8. **One family voice.**
   - Encode Sans Condensed: folios, the clock, titles, tabs.
   - Encode Sans Semi Condensed: names.
   - Space Mono: slugs, times, notes. It is the proof's typewriter.

## The cards, designed first

- **Shape.** A card is a strip of film 161×34, cut with a knife: a 5 px corner at the top-left.
  - Tasks (slots 0–4) get a **10 px peel tab** at the bottom-right, folded back to show the film's pale side, with a shadow line. This replaces the old bent edge, and now it means something: only things you can do have it.
  - Events and feeds are flat rectangles.
- **Inside.** The time sits in a 36 px slug column (Space Mono 10 px) with a hairline after it. The name gets two lines, in Encode Sans Semi Condensed Medium 12.5 px on 13.5 px rows. Tasks with no time start their name at the left edge.
- **The day number is no longer on a card.** Each day has one **folio**: Encode Sans Condensed Black 20 px at the cell's top-left. The double number is gone.
- **Overflow.** A day shows up to four cards. After that comes a stack edge (two hairlines, as of film piled underneath) and a **"+n ▸"** slug at the cell's top-right. Thu 17 shows 4 of its 6.
- **The cells** are pages on an imposed sheet: 169×176, a 2.5 % film base, a hairline, and crop marks that meet as crosses in the 6 px gutters.
  - **Today:** magenta marks and frame, and a registration target beside the folio and in the weekday header.
  - **Hover:** a loupe, which is a white wash at 10 % plus heavier white marks.

## The palette: six slots and the feeds

| slot | means | made of | colour | alpha |
|---|---|---|---|---|
| 0 | importance 0, "whenever", routines | non-repro blue, dashed keyline (the layout pencil) | `#9AD8FF` | 16 % |
| 1 | importance or horizon 1 | process cyan | `#00AEEF` | 52 % |
| 2 | 2 | process yellow | `#FFE600` | 50 % |
| 3 | 3 | amber masking film | `#FF8C1A` | 60 % |
| 4 | 4, the most pressing | ruby masking film | `#E8173C` | 64 % |
| 5 | events | process magenta, flat | `#EC008C` | 55 % |
| feeds | team, club, holidays | **screened**: a 45° dot screen at 4 px pitch, plus a 16 % tint and a keyline, plus ◇ | `#FF9A3D`, `#62D16A`, `#4FA8FF` | dots at 95 % |

- **The order of pressure** is clear → blue → cyan → yellow → amber → ruby. It is the order a printer reads masking film, from "leave" to "block out".
- **Feeds keep their own hue,** moved to the nearest print-friendly ink. The screen tells you they came from elsewhere.
- **Every card's type** is white with an underbase in its own film's shade.
- **Marks:**
  - white ink;
  - magenta for today and now;
  - non-repro blue for the notes' margin and line numbers.

## Type

All are SIL OFL 1.1 static TTFs from google/fonts, licence fields checked.

| role | face | sizes | file |
|---|---|---|---|
| folios, clock, popup date | Encode Sans Condensed Black | 20, 78, 64 | `ofl/encodesanscondensed/EncodeSansCondensed-Black.ttf` |
| headlines, weekday, popup weekday | Encode Sans Condensed Bold | 30, 17, 26 | `…/EncodeSansCondensed-Bold.ttf` |
| titles, tabs, labels (tracked 1.5–2.5 px), temperatures | Encode Sans Condensed SemiBold | 13–15, 15 | `…/EncodeSansCondensed-SemiBold.ttf` |
| task names, notes in Next up | Encode Sans Semi Condensed | 15 (19 px rows), 13.5 | `ofl/encodesanssemicondensed/EncodeSansSemiCondensed-Regular.ttf` |
| card names, popup names | Encode Sans Semi Condensed Medium | 12.5, 15 | `…/EncodeSansSemiCondensed-Medium.ttf` |
| slugs, times, notes | Space Mono | 9–16 | `ofl/spacemono/SpaceMono-Regular.ttf` (kept) |

Fixedsys and Anton retire in this design: one family voice, with Space Mono as the typewriter.

## What changes in the app's structure, and why

- **The weather becomes the colour bar:** 24 patches across the top of the calendar (312–1532 × 40–120). Each patch is one centred column: a sky swatch, the hour, the icon, the temperature.
  - A proof carries its colour bar along an edge.
  - The two days read in one sweep.
  - It frees the right column.
- **The calendar grows.**
  - Cells are 169×176 at a pitch of 175×182. Before they were 160×215 at 170×225.
  - The weekday row sits at y 128, and the cells start at y 152.
  - Five full weeks are visible, with room for four cards a day.
  - The motion can stay as it is, scaled to the new cells.
- **The right column narrows to 356:**
  - the clock at the top right (78 px folio, weekday, date slug);
  - Next up, with a countdown slug;
  - the notes, a marked-up sheet;
  - the colour key.
  - The popup lays over Next up, the notes and the key, on a 32 % smoke film so its list stays readable.
- **The task docket is 280 wide.** Each row has a film swatch of its slot, a two-line name, and a film tag for due, overdue (ruby) or an estimate.
- **The top bar is cut film tabs**, raised by a 2 px shadow so they are buttons, with Quit in ruby film.

## Brightness

Mean luma, 0 to 255:

| | whole screen | docket | calendar | first week's cards | weather bar | top bar | clock | notes | popup |
|---|---|---|---|---|---|---|---|---|---|
| photo backdrop alone | 41 | | | | | | | | |
| **rest, photo** | **54.5** | 52 | 53 | 88 | 79 | 78 | 94 | 40 | – |
| popup, photo | 53.2 | | | | | | | | 40 |
| rest, stand-in | 80.9 | | | | | | | | |
| popup, stand-in | 77.7 | | | | | | | | |

- Every figure is inside 45 to 90, and nothing large passes 170.
- The bodies read about 40 because they barely tint the picture: that is the backdrop itself, at the build's 28 %.
- The stand-in is laid brighter than the build lays the photo (42 % against 28 %), to test legibility harder.

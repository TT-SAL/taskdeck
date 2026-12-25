# The board

What is on the screen, what it does, and the exact rules. It is cut into slices that can be built and used one after another. Numbers are pixels on a 1920 × 1080 screen.

Open [the prototype](prototype/A43-taskdeck.html) beside this. It is the reference: where this text and the prototype disagree, the prototype wins. Pictures of every state are in [reference/](reference/index.md).

## What must stay true everywhere

1. **One screen.** Planning happens on the board itself. There is no planner window. Only Settings and the Archive are separate pages.
2. **Everything at once.** This week and next as day rows, five more weeks under them, the whole task list beside them.
3. **One hour scale.** Every day row uses the same scale, so a width always means the same length of time.
4. **Names are whole.** On the day rows a bar has its exact length; its name stands under it and is never cut to fit. (A week cell may end a long name with "…".)
5. **What you plan toward is never hidden or dimmed**: the selected task's deadline, its blocks, the place a block would land.
6. **The view stays on the day you acted on.** Dropping, adding or accepting never jumps elsewhere.
7. **Nothing planned moves by itself.** The machine only shows previews; `Enter` applies, `Esc` puts everything back.
8. **Keys are one press**, without Shift: `{` `}` shorten and lengthen a block where the layout has them that way, `[` `]` everywhere.
9. **One lit title** shows which window the keys act on.
10. **24-hour clock, °C, weeks start on Monday.**

## Slices

| | You get | Needs |
|---|---|---|
| 1. [The board, to look at](#1-the-board-to-look-at) | the screen with your real data, read only | – |
| 2. [Planning by hand](#2-planning-by-hand) | keys and mouse for blocks; this replaces the planner window | 1; a few keys wait for 3 |
| 3. [The typed line](#3-the-typed-line) | one line for tasks, events, routines, editing and finding | 1 |
| 4. [Days that know your week](#4-days-that-know-your-week) | office, remote, no-job and off days; load against capacity | 1 |
| 5. [Plans made for you](#5-plans-made-for-you) | `f`, `g`, and what a switched day pushes aside | 2, 4 |
| 6. [Calendars](#6-calendars) | an inbox that sorts imports once, and notices changes | 1, 3 |
| 7. [From the chair](#7-from-the-chair) | cues before a start, landmarks, the alert plate, night | 1 |
| 8. [Settings, Archive, menu](#8-settings-archive-menu) | the two pages and the menu | 1 |
| 9. [The look](3-look.md) | the console: plates, light, type, colour | 1; can run beside 2–8 |

Slice 1 already uses the final sizes, type and colours from [3-look.md](3-look.md), on flat panels. The rendered plates and light come with slice 9.

---

## 1. The board, to look at

Pictures: `rest`, `morning`, `office`, `evening`, `front`, `far`, `back`, `long`, `packedf`.

This slice shows what the app already knows. Write the drawing for all of 1.1 to 1.11 now and feed it plain lists. In a test, the demo data fills every list and has to match `rest`. On the real board some lists stay empty until their slice, and their place stays free, so nothing moves later:

- the typed line and the keys under it (3), its two cards (2 and 6), the menu button (8);
- Load, "of 1h45" in the labels and "19h of 49h" in the weeks (4);
- the kinds of day with their hours, the clock's second line, the quiet evening (4);
- stars and Landmarks (7), events not sorted yet (6).

Backdrops are there from the start, by the rule in 1.13. A block that has ended is drawn as over until slice 2 asks about it. The day window comes from the settings file. The only keys are those in 1.12; for everything else the old screen is one `F4` away. Notes can be typed in.

### 1.1 Where things sit

| Part | x, y, width, height |
|---|---|
| Clock | 2, 2, 342, 90 (as wide as its content) |
| Next up | from the clock to 987, 2, –, 90 |
| Landmarks | 993, 2, 456, 90 |
| Board | 0, 100, 1450, 976 |
| – day label | 0 to 150 |
| – time area | 150 to 1450 |
| TaskDeck (typed line and cards) | 1455, 2, 463, by content (160 at rest) |
| Load | under it, 463, by content (110) |
| Tasks | under it, 463, all height that is left |
| Notes | at the bottom, 463, 106 |

Windows in the side column are 6 apart. Every window except the clock has a title strip: 20 high on the top band and the side, 16 high on the board. A board strip also carries the hours, or the weekdays for the weeks. Exact positions of everything at rest: [measurements.json](reference/measurements.json).

The board holds, from the top: **Today**, **Tomorrow**, **Days after** (up to the Sunday of next week) and **Weeks ahead** (five rows of seven days). **Earlier** opens above Today when you look back. These windows are 4 apart, and each spends 19 above its rows (the strip and its edge) and 3 below. At rest that leaves 876 of the 976 for rows. A rolled-up window is only its strip, and the other rows get its height; it opens by itself while one of its days is in front. Today and Earlier cannot be rolled up.

### 1.2 Time across

- The **day window** is a setting (08–24). 1300 px carry the whole window: 81.25 px an hour at 16 hours. Positions are rounded to whole pixels.
- If the window ends before midnight, the hours share 1209 px (07–22: 80.6 an hour) and the last 91 become a dark cap headed "22+". It lists what starts later ("22:30 Late film") and when something that runs on ends ("→ 23:30").
- What is over before the window starts is written in the day's label: "07:15 Dentist". Something that reaches into the window is a bar from the left edge, with its true start in its name.
- A block or deadline outside the window stands at the nearer edge, as a bar of 3 px or a pin.

### 1.3 How tall each row is

There are three kinds of row: **compact** (one short line per item), **large** (today and tomorrow at rest, the day after the one in front, and Earlier) and **front** (the day you brought forward). A row asks for the height its content needs: what is above the lanes + lanes × lane, at least one + what is under them + 3 for the gap to the next row. Tomorrow at rest: 2 + 21 for the weather + 2 × 27 + 21 + 3 = 101. An empty compact day asks for 25.

| | Compact | Large | Today / tomorrow at rest | Front |
|---|---|---|---|---|
| Bar height | 4 | 7 | 9 | 12 (7 with more than 4 lanes) |
| Text | 11 | 11 | 15 / 13 | 12 and 11, two lines (or 11, one line) |
| Lane | 18 | 22 | 29 / 27 | 43 (22) |
| Under the lanes | 1 | 21 for free time and zone names | 21 | 21 + 74 for a block in hand, always, so the row does not jump when you take one |
| Asks for at least, gap included | its label | 89 or its label | 89 or its label | 239 or its label |
| Can shrink to | its label | 76 or its label | 76 or its label | 230 |

- **A label** needs 24 on a compact row and 14 more for each line under the first. On a large row it needs 77 and 15 for each line about something before the window.
- **Above the lanes**: large and front rows that are not first in their window start with an hour scale (14, in front 17). Then a space of 2 (3 on compact rows), the weather (21) while today or tomorrow is large or in front, one line of 17 for each all-day event (large and front rows only), and one for each backdrop.
- **A week row** asks for 66 and can shrink to 38.

When the rows need more than there is, space is taken in this order until it fits, shared within a group in proportion to what each row can still give: weeks → next week's days → the rest of this week → today, tomorrow and Earlier → the front row. The date decides, not the kind of row: the large row after the front day gives way with its week. Height left over goes to the front day, or in equal parts to today, tomorrow and Earlier.

### 1.4 What a day row draws, back to front

1. The picture behind the glass, and lines at each hour and half hour (quarters too on the front day).
2. A thin dark veil over all taken time, so free time is where the picture is clearest.
3. **Free time**, on large and front rows with its length at the bottom: "30m" from 35 px of width, "2h free" from 85. Today's starts at now.
4. **Zones**: routines, the job's hours, the way to the office. See 1.7.
5. The quiet evening, on large and front rows, from 45 minutes: a dashed line where it starts, and the word "quiet".
6. The place `p` would use for the selected task, as a dashed outline.
7. All-day lines, backdrops, the weather. On a compact row an all-day event is only a line of 1 px along the top, in its calendar's colour; its name is in the label.
8. Bars.
9. On today, a darker hatch over the time that has passed, also over the weather, the backdrops and the passed part of a running bar. Items that are over and blocks waiting for an answer lie above it.
10. The now line and the deadline pins; over them all names; on top the deadline plates, and "+3 more" at the top right if names had no room.

### 1.5 Items and their lanes

- A name is the calendar's two letters in its colour for an event, or a boxed severity number for a block, then the words. One line: "13:00 Sprint review" or "Ship release notes · 1h30". Two lines on the front day: the name, then "13:00–14:30 · 1h30", with the place first if there is one.
- An event past midnight ends with "→ 02:00". One without a length is a bar of 3 px at its moment and takes no time, as in the app today.
- The name starts at the bar's left edge and moves left only if it would leave the row.
- **An all-day event** is a tinted band across the row, 15 high: "Last day before leave · all day", "Ski trip · day 2 of 5".
- **A backdrop** is a dashed outline without filling, 15 high: "08:00–20:00 Club open day". While it is on, its words stand beside the now line: "until 20:00 Club open day".

| State | Bar | Name |
|---|---|---|
| event | its calendar's colour | medium weight, `↻` after it if it repeats (see 1.13) |
| planned block | paper white, grey left edge | semibold |
| running | amber ring | `▶` |
| ended, waiting for an answer | amber hatch | amber, `?` before it |
| done | pale, thin outline | grey, `✓` |
| overlapped by an event | red ring | pale red, `!` |
| over (events and answered blocks) | all of it at 62 % | |
| not sorted yet | hatched in its colour | `?` after it |
| moved by its calendar | | `⇄` |
| landmark | | `★` |
| proposed · under the cursor | amber, dashed outline · solid, with a ring | pale amber · white |
| picked with `Tab` | | an inverted plate with an amber ring |

`▶`, `?`, `✓` and `!` belong to blocks; a running event has no mark. The 62 % are for today: on earlier days events, backdrops and all-day lines stand at 82 %. Colours and widths: [tokens.json](look/tokens.json), `items`.

**Lanes, first fit.** Take items from left to right, by the left edge of the bar or of the name, whichever is further left; on a tie the longer one first. Each goes into the first lane where its bar and name have 6 px free on both sides. Then place deadlines the same way, choosing between two places for the plate, ending at the pin or starting at it: whichever fits in the upper of the two lanes, ending at the pin on a tie.

**When the row cannot hold all lanes**, pack again in this order: deadlines, blocks, one-off events, then repeating and unsorted ones. What still has no lane is counted in "+3 more".

### 1.6 Deadlines and lines

- A pin (2 px line with a small triangle) at the exact minute, and a solid plate with severity, name and time: "Ship release notes · 16:00". No time if it is due at the end of the window. The pin always stays, even if its plate has no room.
- Colour says when: ice-white far off, amber today, red in the last hour and for an hour after it is missed, then grey.
- Deadlines on the same minute share one plate, "+3 more", led by the most severe. The front day shows up to three separately.
- **Lines stop at words.** A pin and the now line are interrupted around every name, zone name, free amount, all-day name and backdrop name they would cross. Pins start under the weather strip.
- **The now line** runs from the top of the row, through the weather. A reading in its way moves to its right.
- **The now flag** sits right of the line, on a large or front row; a compact today has only the line. It flips to the left if it would cover a weather reading and the left side is clear, or near the right edge. If both sides are taken, that reading is left out. Before the first hour the flag waits at the lower left as "◂ 07:40", after the last one at the right edge.

### 1.7 Zones

Time that is spoken for is a quiet zone, never a bar.

- Routines get a fine grey hatch, the job's hours a hatch in the work colour with a line on top.
- The name stands at the bottom, only if it fits and nothing is in the way.
- On compact rows "Daily, then job" is called "job", and routines of every day or every weekday are only the veil: no hatch, no name. "Off" has no name there either. A routine that happens once has its name on every row.
- The far weeks leave out daily routines and travel, and count what repeats besides them: "2 routines". That is your own weekly routines, and calendar events whose title is on three or more of the days in view. A routine that happens once shows only in the strip.

### 1.8 The day's label

- **Large rows**: the day number, "FRI · DEC", the kind of day (slice 4), a small bar (taken, planned, still to plan, free), "0m of 1h45 planned", "7h30 free · 3 items".
- **Compact rows**: "Mon 21", the kind of day, "7h15 free" at the right, on one line. Then the first all-day event with "+1" for more; one that *starts* on this day goes first, so a holiday is not hidden by a trip.
- **Earlier days**: "3 DAYS AGO", "2h55 worked", "4 items · read only".
- Below that, one line for each thing before the window: "07:15 Dentist", "until 02:00 New Year's party".
- **Items** are events, blocks and deadlines. Routines and the job's hours are not counted.

### 1.9 The weeks ahead

Each cell has a date, its kind if that is office or off or if the day was switched, and its free time if that is under three quarters of the usual (the median of the 35 days shown). Then names, most important first: landmarks, all-day, deadlines `▲`, backdrops, one-off events with their time, blocks `■`. If they do not fit, "+2 more"; then "2 routines" if a line is left. At the bottom a strip of 4 px shows when things are: events in their colour, the job as a paler band, blocks white, deadlines as ticks.

The label holds the week number, its dates, "19h of 49h" (work against capacity) with a small bar, and "11 items · 1 ★".

A row under 50 px, as while a day is in front, drops the first line: the date stands before the first name ("28 Dec ▲ Book physio"), and the kind, the free time and the count of items are left out. Lines are 13 apart: (height − 23) / 13 fit, or (height − 10) / 13 on a short row.

### 1.10 Clock and Next up

Three lines beside the clock: "FRI 18 DEC · W51", what matters about today's job (slice 4), and the weather "−1° CLOUD". A clear sky is always "clear", because "sun" beside weekday names reads as Sunday.

Next up says one thing large and one line under it:

| Now | Large | Under it |
|---|---|---|
| free | Free until 22:00 | 2h30 · then off |
| free, nothing more today | Free for the rest of the day | next tomorrow 10:00 Dentist, or: nothing more today or tomorrow |
| something runs | Now: Sprint review | 47m left · until 14:00 · then free until 22:00, then off |
| … and something else runs on after it | Now: Sprint review | 47m left · until 14:00 · free 15:00–22:00, then off |
| … and the next follows within 15 minutes | Now: Sprint review | 47m left · until 14:00 · then Lunch |
| … and something starts inside it | Now: Office | 3h left · until 17:00 · 14:00 Review |
| … and nothing starts later today | Now: Sprint review | 47m left · until 14:00 · nothing more today |
| 5 minutes before a start | In 4 min: Christmas market | at 12:00 · 2h, or while something runs: now Sprint review · 12m left |
| night | Tomorrow starts 10:00 (after midnight: Today starts) | Buy gifts · in 11h20 |
| night, nothing ahead | Nothing planned tomorrow | the next two days are free |

A block wins over an event, and both win over job hours and routines. If the line is too long, names give way first, then the type shrinks: 34 down to 22, and 18 down to 15. A thin amber bar shows how much of the current stretch has passed.

### 1.11 The task list

- Three groups: **Overdue**, **To plan**, **Planned** (all of its time has blocks; a task without an estimate, once it has any block). Use the app's own order inside them.
- The first 12 of Overdue and To plan take two lines: severity, name, calendar letters; then "15m to plan" (or "45m of 2h · 1h15 to plan", "no estimate"), a bar as long as the estimate (0.16 px a minute, 6 to 190), and when it is due. The words line up under the name and the bars start on one line, so lengths compare.
- The rest take one line: severity, name, due, the time left to plan. Long names end in "…".
- Group headings stick to the top. "▼ 17 more below" shows what is out of sight.

### 1.12 Moving around

| Key or mouse | Does |
|---|---|
| `l` `h`, `→` `←` | the next or previous day to the front; left of today opens Earlier, one day per press |
| `t` | back to the resting view; from there, today to the front |
| `Esc` | one step back: the key sheet, Earlier, the front day, paged weeks, the selection |
| click a day's label, a compact row or a week cell | that day to the front; again puts it back |
| `PgDn` `PgUp`, or the wheel over the weeks | five weeks on or back; one week with the wheel |
| the small buttons on a strip | bring to front, roll up, page |

A far day opens as a row under its week, with the day after it below as a large row (not after a Sunday). An earlier day is read only: what was on, and hours worked as outlined bars. While Earlier is open, the weeks fold to their strip.

### 1.13 What the pictures do not show

- **Two letters for each calendar**: from its name, the first two, or the next free pair if they are taken. Settings can change them. The app does not have them yet.
- **A task without a severity** has a dot in its box and counts as 3.
- **Hidden calendar events** (the app's filters) are neither drawn nor busy.
- **Before slice 6**, events marked free or 12 hours and longer are backdrops. Everything else takes time.
- **All-day events over several days** reach the screen as one piece a day, without a word about the others. One goes on if the same calendar has the same title the day before; count both ways for "day 2 of 5". On its later days a week cell writes "… At the cabin".
- **Repeating calendar events** reach it without saying so. For the packing order in 1.5, one repeats if its title is on three or more of the days in view. `↻` waits until the feed reader passes the flag on.
- **Blocks that ended before the new screen was first used** count as done: they look like that on earlier days, are part of "2h55 worked", and nobody is asked about them.
- **Other window sizes** show the same board, smaller or larger, centred. It is fitted to width and height, so nothing is cut off at the bottom.

**Done when**
- [ ] With the [demo data](reference/demo-board.json) in a test, rows, lanes, names, lines, weeks and the task list stand where `rest` has them, within a pixel or two.
- [ ] The board shows your real tasks, events, routines and planned blocks.
- [ ] No name on a day row is cut and no two names overlap, with 5 and with 100 tasks, on empty and packed days.
- [ ] No line runs through a word.
- [ ] Every row keeps the same hour scale, also with another day window.
- [ ] Switching to the old main screen and back loses nothing.

---

## 2. Planning by hand

Pictures: `task`, `hand`, `week`, `pick`, `follow`, `done`, `mblock`, `mevent`.

### 2.1 Selecting

`j` `k` (or `↓` `↑`) walk the task list and wrap around. A click selects too. While a task is selected, light up where it touches the board: its row, its deadline with an amber ring, its blocks (an amber ring outside their dark outline), its week cell (an amber frame, its line first and in amber), and a dashed outline where `p` would put it, on a day row or a week cell. All free time turns faintly amber, also while a block is in hand. Under the typed line stands its one-line form, cut with "…" so that both keys stay in view: `"Renew home insurance" 30m by 19.12 … · p Fri 18 15:15–15:45 · e edits`.

### 2.2 A block in hand

`p` (or `Enter`) takes the selected task in hand; rules for where in [2-planner.md](2-planner.md#5-p-one-block-for-the-selected-task). `b` lifts the first block of the day in front. A click on a block lifts it.

| Key | Does |
|---|---|
| `←` `→` | 15 minutes; past the edge of a free stretch, on to the next one |
| `Tab` `Shift+Tab` | the next or previous free stretch of the day |
| `1`–`9` | that free stretch; the numbers are written in them and stay the same while the block is in hand |
| `↑` `↓` | the day before or after that has free time: at the same time if at least half an hour is free there, else in the first stretch after it, else in the day's first |
| `{` `}` | 15 minutes shorter or longer |
| `Enter` | drop it |
| `b` | lift the next block of the day instead |
| `Del` | remove the block, or put the task back |
| `Esc` | put everything back |

The block in hand is gone from its old place. It is as long as it wants to be or as the stretch allows, and gets its length back in a longer one. `Tab` and the numbers put it at the start of a stretch, `←` over an edge at the end of the one before; `{` `}` move its end.

It is drawn on its day as an amber column with exact times on the scale, the bar, the distance to what comes before and after, and a plate: name, times, length, how much is left to plan or how much shorter it is than it was, when it is due. If it ends after its deadline the plate turns red and says so. A task that is already overdue says "was due" instead: it has no deadline left to miss. The other days step back to 50 %, the day after it to 82 %, except their strips and what belongs to the selected task.

**After a drop** the day stays in front. If the task needs more time, the rest is in hand at once, later on the same day, or earlier on it if nothing later is free. With no room left that day it goes back to the list, and the line says how much is still to plan. When it is fully planned, the next task that needs time is selected.

### 2.3 The mouse

- Drag a block to move it, its ends to resize it, a task from the list to place it. An amber bar shows where it would land, with day, times and length on a plate below; it keeps the pointer's height and snaps only sideways. The block it came from fades. A block has to fit whole; a task takes what fits ("1h of 2h, rest stays in the list"). Where nothing fits, the bar is grey and dashed and says why. Everything snaps to 15 minutes and stays inside free time.
- Rest on a compact row or a week cell for 0.4 s while dragging, and that day opens.
- Let go over the side column to unplan a block.
- With a task selected, a click on free time places it at the start of that stretch, on the next quarter, for as long as it needs or the stretch allows (an hour without an estimate); a drag across free time places it for exactly that span.
- With nothing selected, a drag across open time opens the typed line with day and hours filled in. Only the name is left to type.
- Right-click a block: split in two, move to the next day, remove. Right-click an event: edit, add its prep task, star, make it a backdrop, remove; on a routine, "Edit the routine, every day"; on the job, half an hour longer or shorter, no job today (slice 4).
- **An event from a calendar cannot be deleted**: "remove" and `Del` hide it on this desktop.

### 2.4 The item cursor

`Tab` and `Shift+Tab` step through events and blocks of the day in front. Today it starts at what is running or next. Routines, job hours, all-day events and backdrops are skipped. A click on any event on a large or front row picks it as well. The picked item is an inverted plate with an amber ring. Then: `Enter` edits an event or lifts a block, `x` marks a block done, `Del` removes, `t` adds a prep task, `*` stars, `b` switches between blocking time and backdrop.

### 2.5 Done, dropped, answered

- `x` on a task finishes it, `Del` drops it. Both go to the Archive and can be put back.
- **Follow-up.** A block whose time has passed waits for an answer, from today or earlier days. The board marks it `?`, a card counts them, and `c` goes through them: `d` did it, `p` partly (type the minutes; the rest is in hand again), `n` not done (back in hand), `x` the whole task is finished.
- A block that an event now overlaps is asked about too: `n` plan it again, `s` split around the event, `d` keep it there.
- These open the typed line and come with slice 3: `e`, `Enter` on an event, `t`, "partly", `r`, "Edit the routine", and the drag across open time.

**What the window says.** The line under the typed line tells what the keys act on: "IN HAND Study for Algorithms exam · Mon 21 11:15–11:45", the picked item's own line, or "FOLLOW-UP what happened to this block?". The keys of that mode stand under it. While a block is in hand or an item is picked, the two cards step aside and the window keeps its height. After a change the line says what happened, in amber, with "· u takes it back", until the next key. The open follow-up card shows "1 of 2", when the block was, the task and the answers.

### 2.6 Undo and running late

`u` takes back the last change, one step. `r` reflows or pushes today. Rules in [2-planner.md](2-planner.md#9-accepting-merging-undo).

**Done when**
- [ ] A week can be planned without the mouse, and without the old planner window.
- [ ] Gap numbers never change while a block is in hand.
- [ ] Two blocks of one task that touch become one; a split pair does not.
- [ ] `u` after any change restores the board exactly, and a second `u` says there is nothing to take back.

---

## 3. The typed line

Pictures: `typing`, `typedsun`, `typedtask`, `find`.

`n` opens it. One line makes a task, an event, an all-day event or a routine, and the board shows the result while you type. Words are read in any order; what is not understood becomes the name.

| Write | Reads as |
|---|---|
| `tom` `fri` `14.1` `24.` `+3d` `in 2 weeks` `next mon` `Dec 24` | a day |
| `9-13` `15.30` `9am-10am` `at 14` | hours, which make it an event (one hour if only a start is given) |
| `30m` `2h` `1h30` `1.5h` | a length: the estimate of a task, or how long an event lasts |
| `by fri` `by fri 15` `due 21.12 16:00` | a deadline |
| `every tue` `daily` `weekdays`, with hours | a routine; without hours the words stay in the name |
| `off fri 19-24` | time off |
| `!4` · `~days` `~week` `~month` `~whenever` · `@work` · `*` | severity · horizon · calendar · landmark |
| `26.12-28.12` | an all-day event over several days |
| `for:exam` | the prep task of that event, due when it starts |
| `"…"` or `\word` | a name, taken literally |

A day without hours, length or anything else of a task is an all-day event. Finnish day words, small spelling mistakes in day names and `am`/`pm` are understood. 93 lines with their exact reading: [typed-lines.json](planner/typed-lines.json).

- **The line under it** says what `Enter` will make: `EVENT Dentist · Mon 21 Dec 14:00–15:00 · Mine`. Anything that looks like a time but was not read as one comes first, in orange.
- **While you type** the keys and a short list of what can be written stay in view, and the window keeps the height it had, so nothing under it jumps.
- `↑` `↓` move the day, `Shift+↑` `Shift+↓` the time by 15 minutes. A date beyond the view takes the far weeks there.
- **Editing** (`e`, or a click on the line) opens the same form of the item: `"Dentist" 21.12 14:00-15:00 @me`. `Enter` saves over it.
- **Find** (`/`): the list narrows to matching tasks and events, matches light up on the board, everything else steps back. `Enter` goes there.
- **Prompts** use the same line: minutes done, a push, a course's short name, `window 7-24`.
- `o` opens it with "off", the day in front and 19 to the end of the window filled in.

**Done when**
- [ ] All 93 lines read as listed.
- [ ] A name with a date in it can always be kept by quoting it.
- [ ] Typing never triggers a board key.

---

## 4. Days that know your week

Pictures: `rest` (labels), `mday`, `office`, `alarm`, `settings`.

### 4.1 Kinds of day

| Kind | Its hours | Planner |
|---|---|---|
| **Office** | way there 9:30–10, office 10–16, way home until 16:45. Only the office hours are work | plans around them |
| **Remote** | the daily at 12:00, then job for about 3 hours | plans around them |
| **No job** | none | plans freely, up to the daily limit |
| **Off** | none | plans nothing. Blocks you placed stay |

Each weekday has a usual kind and all hours are settings. The table and the pictures show an invented week; the app's default is no job on any day. A single day is switched from its label, or with `d` between office and remote. A day's job can be stretched or removed on that day only, and then a change of the usual hours leaves that day alone. What a switch pushes aside: slice 5.

The label shows the kind in plain words; only "office" is outlined, and a day that was switched is brighter.

### 4.2 The clock's second line

One fact, lit while there is something to act on: "leave 9:30" → "to the office" → "job until 16:00" → "home 16:45", or "daily 12:00" → "job until 15:00". Then unlit: "job done". Else "no job today" or "day off".

### 4.3 Load

The Load window compares work with the time for it: a legend line ("5h15 to plan · 1h30 planned · 14h free"), then a bar each for this week and next. White is planned, amber is this week's share still to plan, the rest can stay free. Then only what needs saying: "15m overdue, counted as due by tomorrow night". How it is worked out: [2-planner.md](2-planner.md#4-load-against-capacity).

If work cannot fit before a deadline, the header turns red ("1h will not fit · first miss Tue 22 Dec 12:00") and so does the alert plate in the top band.

`w` walks through this week's share, task by task, with each block in hand.

**Done when**
- [ ] Changing the usual week or the hours updates every day from today on, except days changed by hand.
- [ ] Job hours never appear as items, and their time is counted once with a meeting inside them.
- [ ] `load` in every test board matches.

---

## 5. Plans made for you

Pictures: `fill`, `replan`, `reset`, `resettab`, `sw`. All rules: [2-planner.md](2-planner.md).

- **`f`** proposes blocks for the day in front; again, a new plan for the whole day; again, only the steady share. The hint names what the next press offers and how much: "fill the day, 4h".
- **`g`** proposes a new plan for every day.
- **Switching a day** shows where the blocks in the way would go.

A preview looks the same everywhere: dashed amber bars, the one under the cursor solid with an amber ring, the blocks it replaces hidden, "+2h50 proposed" in the day's label, `+` lines in the week cells. The line under the typed line says what it is, how much, and what will not make it: `RESET 63 blocks · 83h30 · Study for exam 2h short`. While walking through it with `Tab`, the line names the block under the cursor.

`Enter` applies, `Tab` next, `Del` leaves one out, `Esc` puts everything back. Until then, other clicks and keys change nothing. At midnight an open preview is put away.

**Done when**
- [ ] The named test boards give the same blocks; every rule in `check-boards.js` holds on all boards.
- [ ] `Esc` restores the board, the day types and the previous undo step exactly.
- [ ] After a reset, `u` brings the old plan back in one step, and the menu can still bring it back days later.

---

## 6. Calendars

Pictures: `inbox`, `change`.

- **Each calendar has a role**, used until you decide: blocks time, backdrop (shown, takes no time), becomes tasks, or your own.
- **The inbox** holds every new series and deadline once, shown hatched on the board meanwhile. `i` goes through it: `a` attend, `b` backdrop, `p` attend and add its work as a task, `t` make it a task, `e` make a deadline an event, `s` skip, `*` star, `r` a short name for the course.
- **A letter decides for its kind**: this and everything like it, waiting or yet to come (same course and type, or same name with the numbers ignored). `Enter`, or the letter with Shift, decides this one only.
- **A calendar that changes something you had sorted** is applied at once and waits in the inbox until you have seen it. A moved event shows where it was with a dashed amber line; a cancelled one is struck through and takes no time; a moved deadline says how much earlier or later. Your own tasks are never deleted for you.
- **Names**: long timetable entries become "Course · Kind", with the room kept apart. The same session from two calendars is one item.
- **Prep**: a task can belong to an event. It is due when the event starts and follows it if it moves. The event becomes a landmark.

The import rules were made from what real exports look like and are written out in [ics.js](prototype/src/ics.js) and [changes.js](prototype/src/changes.js).

**Done when**
- [ ] A calendar with 100 new entries is sorted in a handful of keys.
- [ ] Nothing you skipped comes back with the next fetch.
- [ ] A moved lecture you had accepted is noticed without opening anything.

---

## 7. From the chair

Pictures: `soon`, `running`, `alarm`, `night`, `sleep`.

- **Cues.** Five minutes before a start, Next up turns amber, counts down and breathes slowly; the last five minutes of a block show the same way. At the minute something starts, the window and the item pulse six times. A soft two-note sound can go with a start and with a block's end; off unless turned on. Nothing pops up.
- **Landmarks** (starred events and deadlines) count down: "12 d ★ Pay tax prepayment due · 30 Dec", with what is left to plan and the pace it needs.
- **The alert plate** takes the first two lines of that window for one thing at a time, the worst first: work that will not fit (red), work planned after its deadline or just missed (red), blocks that ended without an answer ("1h45 behind", amber), a calendar change.
- **Night** (22:00–07:00): the picture is darker. After two minutes without input the screen sleeps: the picture sinks, rows and side column fade to 28 %, only the clock, Next up and alerts stay bright. Any input wakes it for two minutes, and that first key or click does nothing else.

**Done when**
- [ ] The next start, free time and any alarm can be read from three metres.
- [ ] A key pressed in the dark never changes the board.

---

## 8. Settings, Archive, menu

Pictures: `settings`, `archive`, `mapp`, `sheet`.

- **Settings** (`s`): day window, workload, your week, breathing room, cues, night, calendars (colour, two letters, role, words that star), routines, import rules, data. A change applies at once and `u` takes it back there too.
- **Archive** (`a`): what was finished or dropped, estimate against time spent, and one sentence on how your estimates run. `r` puts back, `f` twice forgets for good.
- Each page closes on its own key and on `Esc`.
- **Menu** (top right): settings, archive, keys, fill, reset, "Bring back the plan from before the reset" for the last three, import and export, print, quit.
- **`?`** opens the key sheet in three columns: tasks, planning, moving. At rest, the five most useful keys stand under the typed line.

## All keys

`n` new · `j` `k` select · `p` plan · `e` edit · `x` done · `Del` drop · `/` find · `u` take back
`f` fill the day · `g` reset the plan · `w` this week's share · `r` reflow or push · `d` office or remote · `o` off time · `c` ended blocks · `i` inbox
`h` `l` day · `Tab` items of the day · `b` lift a block · `t` today · `PgDn` `PgUp` weeks · `s` settings · `a` archive · `?` keys

The topmost open thing owns the keyboard, and nothing fires while you type.

# Decisions

What is settled, who settled it, and what was left out on purpose. Before changing a behaviour, look here.

## Settled by the owner

**17 December**: layout with one hour scale and all days as rows; one screen, planning on it; keyboard first; at least a quarter of the picture always visible; planning beats overview beats picture when they collide.

**18 December**, all accepted together after comparing with the app:

1. **Undo is one step**: the last change only. Done and dropped items come back from the Archive.
2. **A past block asks** what happened (did it, partly, not done, task finished) and keeps asking.
3. **Tasks do not repeat.** Only routines do.
4. **Off time and repeating events are routines**: quiet zones, never bars; far weeks count them.
5. **Imported series are sorted once**: attend, backdrop or skip, remembered for the kind.
6. Stars, prep tasks and your own short names for courses stay in the design. (Travel times too, at first; dropped later, see below.)
7. A deadline from a calendar becomes a task, and is not offered twice.
8. Changes a calendar makes after sorting are applied and shown until seen.
9. Load against capacity, daily limit, day window, cues are part of it.
10. **`←` from today walks back** through earlier days, read only.
11. **The far weeks page**, five at a time; a typed date takes them there.
12. Dragging across open time makes a block; the typed line opens with its day and hours.
13. **The typed line replaces the row of editable fields.** Every item has one text form.
14. Four horizons: days, week, month, whenever.
15. **The task order is the app's own**, unchanged.
16. `x` completes, `Del` drops into the Archive, forgetting for good happens only there.
17. "1h45 behind" stands on the alert plate.
18. `r` reflows; with an amount it pushes the rest of today.
19. The app's own Archive, weather and notes are used.
20. Severity colours are fixed. Calendar colours may come from the app's palette if they stay equal in weight.
21. Sync is one small mark; what needs you goes to the alert plate.
22. Printing a day needs a home in the menu.

Keys: `s` settings, `a` archive, `r` reflow, `t` today, `n` new, `e` edit, `u` take back, `Del` drop. The planner window goes.

**Later**, asked for or approved:

- `{` `}` instead of `[` `]`; every list walked with `j` `k` wraps; `Tab` skips routines (18 December).
- **No travel times.** The planner keeps a gap between things instead, the breathing room of 10 minutes (18 December).
- Automatic planning only as proposals on a key press, never by itself (18 December).
- No separate idle and active modes. A night look, asked for (18 December).
- `f` fills the day up to the daily limit, must get work done before its deadline, can replan a whole day, and touching blocks of one task merge (18 December).
- `g` resets the whole plan, one key, and must always be undoable (18 December).
- Office, remote and free days, the job's hours counted in the daily limit, no dinner block but a quiet evening (19 December).
- The console look, with no settings for look, light or glow (18 to 23 December).

## Settled while designing

The owner left these to the design. They can be changed, but each has a reason.

| Decision | Why |
|---|---|
| Job tasks go into the job's hours, a quarter left open; what still fits there later is not put on private time | that time is the job's anyway |
| "Off" is a day type of its own; "no job" days are planned freely | a rest day and a study day are different things |
| On a trip, `g` asks before leaving days empty | an exam week looks the same as a trip |
| The first `g` keeps blocks you placed yourself | your own choices are information |
| Meals are never planned as blocks | they move too much from day to day; the quiet evening leaves room |
| Planner blocks start and end on a quarter, and what a task still needs is rounded up to one, the same for `p`, `f` and `g` | the app stores quarters, and leftovers of ten minutes would stay in the list for good |
| Nothing under half an hour, unless it finishes the task | crumbs make a day look full and get little done |
| A full day still takes job tasks into the job's hours | they cost your own time nothing |
| Blocks that ended before the new screen was first used count as done | nobody should answer for weeks that are over |
| Events from a calendar are hidden, not deleted | the next fetch would bring them back |
| An open preview, `f` or `g`, is decided before anything else changes | otherwise it no longer matches the board under it |
| The menu keeps the last three replaced plans | a reset may be regretted days later |
| Rows are set, not slid, when heights change | moving title bars covered the text |
| "Clear", never "sun", for the weather | beside weekday names it reads as Sunday |
| Daily routines have no name on compact rows | the same word eleven times is noise |

## Left out on purpose

- Repeating tasks, a deep undo history, travel times on events.
- Two-column or paged layouts, a separate planner window, pop-up reminders.
- Any setting for look, light or glow.
- Automatic replanning: the plan changes only when you press a key.
- Guessing estimates. A task without one is shown and counted, never planned.

## Corrected since 18 December

Two statements about the app in the comparison of 18 December were wrong, found while reading the code for this handover:

- **Printing (22).** The app has no code that prints a day; what it has prints the sync recovery sheet. Printing a day would be new work.
- **Routines (4).** Not every form of the typed line fits the app's routines: they cannot run past midnight or skip a single date.

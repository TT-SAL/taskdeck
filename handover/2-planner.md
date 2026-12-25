# The planner

What `p`, `f`, `g` and switching a day do, as exact rules. Everything here is pure calculation: it reads the board and returns blocks. Nothing changes until the user accepts.

The prototype's code is the reference: [plan.js](prototype/src/plan.js) (`planAll`), [act.js](prototype/src/act.js) (`proposeDay`, `makeProp`, `landing`, `mergeAt`, `slipPlan`, `slipDay`), [daytype.js](prototype/src/daytype.js) (`dayLimit`, `blockLoad`, `placeElsewhere`), [load.js](prototype/src/load.js) (`loadCalc`). If this text and the code disagree, the code wins.

**Test it with** [planner/boards.json](planner/boards.json): 91 boards with what the prototype does on each. See the last section. The rules for `p`, `f` and switching a day were written a second time in another language, and both versions give the same answer in all 696 cases. So where a port differs, it is the port.

## Terms

- All times are whole minutes. A day `d` is counted from today (0). `abs(d, m) = d × 1440 + m`. Compare whole minutes, not fractions of a day: ties come out differently otherwise.
- **Quarter**: every planner block starts and ends on a quarter of an hour. Free time that ends at 11:20 is used until 11:15.
- **Left** of a task: estimate − minutes done on earlier days − minutes of all its blocks, never below 0.
- **Need** of a task: what is left, rounded up to a quarter. 70 minutes need 75, ten minutes need 15. When less than 15 minutes are left of a bigger task, `f` and `g` let it be. A task without an estimate is never planned by `f` or `g`.
- **Due**: a day and minute. **Overdue**: that moment has passed.
- **Horizon**, for tasks without a deadline: days 3, week 7, month 30, whenever 120 days ahead, at the end of that day. It makes work urgent, but it is a wish, not a deadline: work whose horizon has passed can still go on any day. In `f`, "whenever" counts as never.
- **Severity** 1 to 5. 3 is normal, and stands for none.
- **Job task**: a task tagged with the work calendar.
- **Still to come**: a block that is not done and has not started. Only these are ever moved by the planner.

## 1. Free time

Busy time on a day is the union of: events that take time (not backdrops, not cancelled), an event from yesterday that runs past midnight, routines, the job's hours, the way to and from the office, and blocks.

- **Free stretches** lie between busy times, inside the day window, at least 15 minutes long. Today starts at now, rounded up to 5 minutes.
- **Breathing room** (setting, 10 minutes): the planner keeps this much between its block and any busy time on either side, also after something that ended just before now. The edges of the day window need none. A block placed by hand may sit edge to edge.
- **For a job task** the job's own hours are not busy as long as it lies inside them. Outside them they are busy for it too, breathing room included. The way there and back always is.
- **Free job time**: the free stretches inside the job's hours, after breathing room, in whole quarters. Job tasks may take three quarters of it, rounded down to a quarter of an hour. The rest stays open, and gives way in one case only: when a task finds room there for all but its last quarter of an hour, it takes that one too.

## 2. What a day can take

- **Daily limit** (setting, 7 hours) is the most work in one day, *the job included*.
- **Job minutes** of a day: the job's hours plus meetings from the work calendar, overlaps counted once. Travel does not count.
- **Room for tasks** = limit − job minutes, never below 0. An off day has none. "No limit" means 24 hours.
- **A block's load** is its length, except that the part of a job task lying inside the job's hours counts as nothing: that time is the job's own.

## 3. The quiet evening

Nothing that can wait is planned in the last hours before the night off, so the evening stays open for what nobody planned.

- **Bedtime** is the start of a repeating routine that begins at 17:00 or later and runs to within 30 minutes of the end of the day window. Without one it is the hour Night starts (if 17:00 or later), else the end of the window.
- **Quiet from** = bedtime − setting (3 hours; can be none).
- **Who may use it**: work that has to happen on that day (`f` step 2, and `g`), whatever its deadline. In `f` step 3 and on a switched day also overdue work, and work with a real deadline by the end of the day after.

## 4. Load against capacity

Used by the Load window, the share in each day's label, the red "will not fit" plate, and `f`'s third step. Function `loadCalc`; every number is in `boards.json` under `load`.

1. Job tasks first use the free job time of today and later days, as much as they may take (section 1): soonest due first, the more important first on a tie, in pieces of half an hour or more, or all that is left of the task. On the day of the deadline it is three quarters of the free job time before it, less what earlier tasks took on that day. Only the rest is demand.
2. Demand is work left on tasks with a deadline or a horizon other than "whenever", due within the days in view. Overdue work counts as due by tomorrow night. Work planned after its own deadline counts as still to place. Tasks without an estimate, and work due after the view, are reported and not counted.
3. A day's capacity is its free time, at most its room for tasks after what is already planned.
4. **Will not fit**: go through the deadlines in order; if the work due by then exceeds the capacity until then by 15 minutes or more, that is the shortfall. Report the largest shortfall and the first missed deadline.
5. **Steady pace**: the lightest even pace that still meets every deadline. It looks at *all* remaining work, planned or not, against all capacity, planned blocks included, so that placing a block does not move the target. Take the points (capacity until a deadline, work due by it) and follow their upper hull: from where you are, pick the later point with the steepest slope (the furthest one on a tie), repeat from there. A slope is a share of the capacity, at most 1; what cannot be done in time is carried on to the next stretch, and after the last deadline at full pace.
6. A day's share: add up the pace over the days so far, take away what is planned on them and the shares already given, round to a quarter. Never more than the day's free capacity, or than there is work left to place.

[tools/load.py](tools/load.py) is this section in 100 lines of Python, working from the board file alone. It gives every number in `load` for all 91 boards.

## 5. `p`: one block for the selected task

Goes through the days in view from the one in front. On each day it takes the first free stretch (after breathing room, in whole quarters) that holds a need of up to 2 hours whole. Failing that, the first one of half an hour or more, or of the whole need if that is less. A job task looks for a place that holds it whole inside the job's hours first, then outside; only then for half an hour, in the same order. The block starts where the stretch starts and is as long as the need or the stretch allows.

- `p` does not ask about the daily limit, the quiet evening or an off day: the user decides. A missed deadline is shown in red.
- A fully planned task: `p` lifts its running or next block instead. If all its blocks are over, it plans the whole estimate again.
- A task without an estimate gets an hour. Once it has a block it counts as planned.

While a task is selected, the place `p` would use is shown as a faint outline.

## 6. `f`: a proposal for the day in front

Pressing `f` again goes round: **fill** → **replan** → **steady share**. Replan is skipped when there is nothing to take back.

| | The room it may use |
|---|---|
| fill | the room for tasks, less the load of the blocks already on the day |
| replan | the same, after taking back the day's blocks that are still to come |
| steady share | the day's share from section 4. Under a quarter of an hour there is nothing to propose |

**Who takes part** (`proposeDay`): every task with a need, unless it is due before this day. Overdue tasks take part. In a replan the need is what is left once the blocks taken back are gone.

**Urgency**: the moment a task is due, a day earlier for each step of severity above 3, a day later for each step below. Overdue work comes before everything, "whenever" after everything. On a tie the earlier deadline, then the more important, then the order of the list.

Three steps. Each takes one task at a time: find the amount, lay it down, take off what was laid down, go on to the next.

1. **Job tasks into this day's job hours**, most urgent first, at most 3 hours each in this proposal, as much as they may take of the free job time. This costs the day's room nothing, so it also happens on a full day. What is left of a job task and still fits into *later* free job time waits for it, counted as in section 4, step 1. Overdue ones do not wait. If a quarter of an hour would be all that does not fit there, half an hour is planned now.
2. **What must happen on this day.** Go through the moments work is due: overdue work first (it counts as due at the start of this day), then by date, horizons too, the more important first on the same moment. For each moment: the needs due by then that step 1 left open, less the capacity after this day until then. The largest of these numbers, rounded up to a quarter, has to happen today. Hand it out in the same order. Each task gets its need or what is still to hand out, whichever is less, but not under half an hour if it needs that much, and never more than the room. What was handed out is gone, placed or not.
   The capacity of a later day is its free time (no breathing room, the quiet evening included), at most its room after what is planned there. On the day something is due, only the minutes before it, also where that cuts a stretch shorter than a quarter.
3. **The rest of the room, most urgent first.** At most 3 hours for one task in this proposal: what step 2 laid down for it counts, blocks that were already on the day do not. What a task cannot use goes to the next.

**Laying an amount down.** In step 1 inside the job's hours, in steps 2 and 3 only outside them, for job tasks too. Free stretches after breathing room, in whole quarters, from the start of the day:

- up to 2 hours: the first stretch that holds it whole;
- otherwise: fill the first stretch of half an hour or more, then lay down the rest by the same rules;
- nothing under half an hour, unless it finishes the task, or the part of a job task that does not wait;
- every piece ends before a real deadline on this day, and keeps breathing room to the next;
- step 3 keeps out of the quiet evening (section 3).

`Enter` accepts, `Tab` walks the blocks, `Del` drops one, `Esc` puts it away.

## 7. `g`: the whole plan again

For when the plan has fallen apart. `g` shows a new plan for every day in view; nothing changes until `Enter`.

**What it redoes.** The first `g` takes back only blocks the planner made. `g` again takes back all blocks still to come, the user's too. A third `g` returns to the first kind.

**How it plans**, in this order of importance. This describes it; port `planAll` in [plan.js](prototype/src/plan.js) line by line, it is 160 lines.

1. **Every deadline that can be met is met.** Days are filled from today on. Each day first takes the work that will not fit into the capacity after it, counted 10 % short to be safe.
2. **Too much work before a deadline**: capacity until then is counted at 90 %. The work with the most minutes per step of severity gives way first, is planned last, and is named in the preview with its missing time. Small or important work still makes it.
3. **Job tasks** go into the job's hours, soonest due first, a quarter left open. Only what will not fit there before it is due is planned like other work.
4. **Finish early.** Each task aims at a point a fifth of its remaining time before it is due, at most a week.
5. **Steady, not crammed.** A task follows a straight line from now to its aim and gets a session once it is more than six tenths of a session behind that line. A session is all of it if 75 minutes or less are left, 2 hours if 4 hours or more are left, else 1½ hours; 3 hours when it is two sessions behind.
6. **Even days.** The day's budget is the lightest steady pace that meets every aim, plus a tenth, carried forward as a running total. Within it, the earliest aim goes first and importance moves a task up (a star counts as one step). A day under its budget takes urgent work early.
7. **Today stays light**: only what cannot wait.
8. **Good blocks.** A session goes where it fits whole, as early as it can. Nothing under half an hour unless it finishes the task, at most 3 hours of one task a day unless it must, and half an hour of break after 3 hours of work in a row.
9. The daily limit, off days, breathing room and the quiet evening always hold.

**A trip.** If the plan puts work on an all-day event of the user's own that lasts two days or more, the preview says how much and offers `a`: those days become off days and the rest is planned again. It is never done without asking, because an exam week looks the same as a trip.

**After `Enter`**: the new blocks carry the mark "made by the planner", the reason, and the id of this reset. `u` takes the whole reset back. The replaced blocks are also saved, for the last three resets, and the menu can bring any of them back later: it removes what that reset and later ones placed (unless done or running) and returns the old blocks wherever their task is still open and the time still free.

## 8. Switching a day's type

The new hours apply at once, and blocks in their way need new places (`placeElsewhere`):

- Any block still to come that overlaps the new hours has to move, the user's own too. Touching them is fine. A job task may stay in the job's hours, also when it reaches from there into free time.
- If the day is then a quarter of an hour or more over its room, the planner's blocks go as well, latest first, until it is not. Job blocks that count as nothing stay, and so do the user's own.
- All of them are taken off the board first. Then they choose new places one after another: real deadlines still ahead first, the soonest first; then overdue work; then work with only a horizon, the nearest first; otherwise in the order they stood on the board.
- Each looks on the same day first, then on the other days in view, the nearest first; of two equally near the later one; today last. On each day a job task tries the free job time first, all of it and without a limit. Everything else needs room under the daily limit.
- A block keeps its length and its breathing room, takes the first quarter that holds it whole, ends before its deadline, and keeps out of the quiet evening (section 3).
- What finds no place goes back to the list, and the preview says so.

`Enter` moves them. `Esc` puts everything back exactly, the switch included. If nothing has to move, there is no preview.

## 9. Accepting, merging, undo

- **Accepting** checks each block once more against the board and skips one that no longer fits, saying so.
- **Merging**: a block that touches or overlaps another block *of the same task on the same day* becomes one block with it. This holds for drops, drags, resizes and accepted proposals. It never happens to done or past blocks, or right after "Split in two". The result is the planner's only if both were.
- **Touching a planner's block** by hand (move, resize, merge with your own) makes it yours.
- **Undo is one step.** `u` takes back the last change, whole: a reset of 60 blocks is one step. A preview that is put away gives back both the board and the undo step that was there before it.

## 10. `r`: when the day runs late

- **Reflow** (`r`, `Enter`): everything still open today moves so that nothing starts before now. Order and length are kept, later blocks move only if they are pushed, and what no longer fits today goes back to the list.
- **Push** (`r`, an amount, `Enter`): a running block ends that much later, as far as the next event allows. Every later block starts that much later, in order, in the first stretch that holds it whole.

## The test files

[boards.json](planner/boards.json) holds one board per line. The first 31 are small and named; each has an `about` line saying which rule it shows. The other 60 are random, every second one with a plan already on it. The week in them is invented.

| Field | Meaning |
|---|---|
| `now` | local date and time; day 0 is its date |
| `days` | days in view, the length of every per-day list |
| `settings` | `window`, `limit`, `breath`, `quiet` (0: no quiet evening), `night`; `week` (usual day types, Monday first); `office` `{leave, from, to, home}`; `remote` `{from, len}` |
| `switched` | day → type, where it differs from the usual week. Types: `office`, `remote`, `free` (no job), `off` |
| `tasks` | `id`, `est` in minutes or null, `sev`, `due {d, m}` or `horizon`; `done` minutes, `star`, `job` if they apply |
| `blocks` | `id`, `task`, `d`, `s`, `e`; `by` is `planner` or `you`; `done` |
| `events` | what went in: `d`, `s`, `e`, `cal` (the user's own if missing), `backdrop`; on the board `trip` also `all`, `days`, `name` |
| `busy` | what comes out of it, per day `[start, end, kind]`: `e` event, `w` work meeting, `r` routine, `j` job hours, `t` on the way. Sorted by start; pieces may overlap. Backdrops and blocks are not in it, and today is not cut at now |
| `dayType`, `quietFrom` | per day; `quietFrom` is the end of the window when there is no quiet evening |
| `limitLeftByJob` | per day, the room for tasks of section 2, before any blocks |
| `load` | per day `free` (the capacity of section 4, after what is planned), `placed` (plain minutes of blocks not done; of a running one only what is still to come), `pace` (the share); `weeks` as `[placed, pace, capacity]`; `short` and `overdue` in minutes; `miss`, the first missed moment as `abs`, or null |
| `cases` | `do` with `day`, `task`, `to` or `mode`, and `expect` |

What `expect` holds. Lists are sorted by time.

| `do` | |
|---|---|
| `place` | where `p` puts the block: `d`, `s`, `e`; `lifts` if it picks up a block that is there |
| `fill`, `share` | `blocks`, each with `why`: `job` step 1, `must` step 2, `next` step 3 |
| `replan` | also `drops`, the blocks taken back. With nothing to take back it answers like `share`; on these boards that is always `none` |
| `reset` | `mode` `auto` (the first `g`) or `all`; `blocks` (`why` also `pace` and `early`), `drops`, `misses` with minutes, `trip`; with `leaveTrip` the `offDays` |
| `switch` | `moves` with the `block` that moved, `back` for what found no place |
| `accept` | the board `after` pressing `f` and `Enter` |

`none` instead of a result means there was nothing to show, and holds the prototype's message. Compare that there is none, not the wording.

Use them in two steps:

1. **Same answer.** A faithful port gives exactly these blocks. Start with the named boards, then `load`, then the random ones.
2. **Same rules.** If you improve the algorithm later, the exact answers change but the rules must not. [tools/check-boards.js](tools/check-boards.js) states them in about 50 lines, using nothing but the file. It is the plainest list of what to assert.

[typed-lines.json](planner/typed-lines.json) does the same for the typed line: 93 lines and what each is read as, on Friday 18 December 2026 at 13:13.

To make new boards, edit [tools/named-boards.js](tools/named-boards.js) and run `node make-boards.js` in `tools`. It needs Node and nothing else.

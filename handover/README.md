# TaskDeck: the new main screen

A handover for building it into the app, [TT-SAL/taskdeck](https://github.com/TT-SAL/taskdeck) (Rust, egui).

The screen was designed as a working prototype between 17 and 23 December 2026, in 43 versions. This folder holds the last version, the exact rules behind it, and tests that carry over.

**First, open [prototype/A43-taskdeck.html](prototype/A43-taskdeck.html)** in a browser, fullscreen on a 1920 × 1080 screen, and use it for ten minutes. `?` shows the keys. It loads its three fonts from Google Fonts, so open it online. It is the reference for everything: where a text here disagrees with it, the prototype wins.

## Read in this order

1. [1-board.md](1-board.md): what is on the screen and how it behaves, in slices that can be built one after another
2. [4-app.md](4-app.md): what the app has today, where each part goes, limits and traps, a good order
3. [2-planner.md](2-planner.md): the planner's rules, when you get to slice 5
4. [3-look.md](3-look.md): plates, light, colour, type
5. [decisions.md](decisions.md): what is settled and why, before changing any behaviour

## What is here

| | |
|---|---|
| `prototype/` | the prototype as one file, and its sources in `src/`, with a placeholder picture and invented data. The files that matter are named in the chapters; `looks.*`, `look-cyber.*` and `lit-*` belong to looks that were not chosen |
| `planner/` | [boards.json](planner/boards.json): 91 boards with the plan the prototype makes for each. [typed-lines.json](planner/typed-lines.json): 93 typed lines with their reading |
| `look/` | the baked images, every constant in [tokens.json](look/tokens.json), the Blender script, and the [placeholder picture](look/images/placeholder.jpg) with [the page that draws it](look/bake/placeholder.html) |
| `reference/` | [40 states](reference/index.md) as pictures, and exact measurements of three |
| `tools/` | small scripts, nothing to install: `make-boards.js`, `check-boards.js`, `make-typed-lines.js`, `compose-plates.js`, `grade-picture.js`, `export-demo.js` (Node), `load.py` (Python) |

**Everything here is safe to publish.** The picture is a placeholder drawn by a shader, and the tasks, events and week are invented. The owner's own picture and week live in their app and nowhere else: keep them out of code, tests, pictures and pull requests.

**What to commit.** The app itself needs `planner/*.json` and `look/images/`. The chapters and `tools/` are small and useful beside the code. `reference/` and `prototype/` are 20 MB of pictures, and everything committed stays in every clone for good. So this package has a branch of its own, `design/next-screen`, which shares no history with the app: read from it, never merge it, and delete it when the screen is built.

## Where things are in the prototype

| Part | File in `prototype/src` | Functions |
|---|---|---|
| Scale, row heights, who gives way | `render.js` | `geom`, `rowList`, `layout` |
| Lanes and names of a day | `day.js` | `buildDay` (its inner `lay`), `dueFlags` |
| Drawing a day; lines that stop at words | `day.js` | `renderDay` (`WORDS`, `line`) |
| Free time, breathing room | `render.js` | `busy`, `gaps`, `roomyGaps`, `fit` |
| Week cells, Next up, landmarks | `weeks.js` | `renderWeek`, `nowNext`, `hud`, `dayNote`, `marksList` |
| Typed line's messages, cards, task list | `side.js`, `lib.js` | `sideUI`; `ranked`, `listed`, `urgOf` |
| A block in hand | `act.js`, `render.js` | `startGhost`, `landing`, `seat`, `ghostKey`, `dropGhost`; `handHTML` |
| Mouse | `mouse.js` | the pointer handlers, `newDrag` |
| Reading the typed line | `parse.js` | `parseLine`, `normToks`, `dateTok`, `timeOf`, `toLine`, `describe` |
| Day types, the job's hours | `daytype.js` | `dtParts`, `setDayTypes`, `placeElsewhere`, `dayLimit`, `quietFrom`, `jobGaps`, `jobShare` |
| Load | `load.js` | `loadCalc` |
| `f` and `g` | `act.js`, `plan.js` | `makeProp`, `proposeDay`; `startReset`, `planAll`, `acceptReset`, `restoreReset` |
| Follow-up, reflow, push | `act.js` | `checkKey`, `slipDay`, `slipPlan` |
| Inbox and rules | `act.js`, `ics.js` | `inboxKey`, `remember`, `doAction`; `importICS`, `icsName` |
| Changed by a calendar, find, cues | `changes.js` | `evMoved`, `evCancelled`, `dueMoved`; `findList`; `cueState` |
| Night | `render.js` | `nightUI`, `wakeOn` |
| Light layers | `lit.js`, `look-mission.css` | `syncLit` |

## Settle with the owner first

1. **Where new marks are kept.** Recommended: on this desktop only at first, then one format upgrade that syncs everything at once ([4-app.md](4-app.md#4-where-new-data-lives)).
2. **The written decisions this overrules** ([4-app.md](4-app.md#written-decisions-this-design-overrules)).

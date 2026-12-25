# Reference pictures

Taken from the prototype at 1920 × 1080. `rest.png` and `front.png` are exact pixels; the others are JPEG. To see a state live, open [the prototype](../prototype/A43-taskdeck.html) with the moment in the address, `?now=2026-12-18T13:13`, and press the keys. The menu's "Load the demo data" starts over.

The picture behind the console is a [placeholder](../look/images/placeholder.jpg), and all data is invented.

| Picture | Moment | Keys | Look at |
|---|---|---|---|
| [rest](rest.png) | Fri 18 Dec 13:13 | | everything at rest |
| [morning](morning.jpg) | Fri 18 Dec 07:40 | | before the day window; the now flag waits at the corner |
| [office](office.jpg) | Tue 22 Dec 09:05 | | an office day, "leave 9:30", the red plate |
| [evening](evening.jpg) | Fri 18 Dec 19:30 | | free time large; the flag flips to the left of its line |
| [soon](soon.jpg) | Sat 19 Dec 11:56 | | four minutes before a start |
| [running](running.jpg) | Sat 19 Dec 12:30 | | during an event |
| [night](night.jpg) | Fri 18 Dec 22:40 | | night, awake |
| [sleep](sleep.jpg) | Fri 18 Dec 23:40 | wait two minutes | night, asleep |
| [front](front.png) | 13:13 | `l` `l` `l` | a day in front, two lines per item |
| [far](far.jpg) | 13:13 | click a far cell | a day opened under its week |
| [back](back.jpg) | 13:13 | `←` `←` `←` | three days ago, read only |
| [wide](wide.jpg) | 13:13 | `n` `window 6-22` | another day window, with the cap for what is later |
| [empty](empty.jpg) | 13:13 | menu, Start empty | no data at all |
| [long](long.jpg) | 13:13 | | very long names |
| [packedf](packedf.jpg) | 13:13 | | nine overlapping meetings on the front day |
| [task](task.jpg) | 13:13 | `j` `j` | a selected task lights up where it touches the board |
| [hand](hand.jpg) | 13:13 | Monday in front, `p` | a block in hand, numbered free stretches |
| [week](week.jpg) | 13:13 | `w` | walking through this week's share |
| [pick](pick.jpg) | 13:13 | `Tab` `Tab` | the item cursor |
| [follow](follow.jpg) | 13:13 | `c` | a past block asks |
| [done](done.jpg) | 13:13 | `c` `d` `Esc` | after answering one |
| [mblock](mblock.jpg) | 13:13 | right-click a block | its menu |
| [mevent](mevent.jpg) | 13:13 | right-click an event | its menu |
| [mday](mday.jpg) | 13:13 | click a day's type | the kinds of day |
| [typing](typing.jpg) | 13:13 | `n` | the empty line, and what it understands |
| [typedsun](typedsun.jpg) | 13:13 | `n` `Swim sun 9-10` | an event while it is typed |
| [typedtask](typedtask.jpg) | 13:13 | `n` `Essay draft 3h by wed 12 !4` | a deadline while it is typed |
| [find](find.jpg) | 13:13 | `/` `exam` | matches light up, the rest steps back |
| [fill](fill.jpg) | 13:13 | Monday in front, `f` | a proposal for one day |
| [replan](replan.jpg) | 13:13 | `f` `f` | the whole day planned again |
| [reset](reset.jpg) | 13:13 | `g` | a new plan for every day |
| [resettab](resettab.jpg) | 13:13 | `g` `Tab` `Tab` `Tab` | walking through it |
| [sw](sw.jpg) | 13:13 | Monday in front, `d` | the day switched to an office day |
| [alarm](alarm.jpg) | 13:13 | daily limit 3 h | work that will not fit |
| [inbox](inbox.jpg) | 13:13 | `i` | sorting an import |
| [change](change.jpg) | 13:13 | menu, "Try: a calendar update arrives" | moved, cancelled and earlier than before |
| [settings](settings.jpg) | 13:13 | `s` | |
| [archive](archive.jpg) | 13:13 | `a` | |
| [mapp](mapp.jpg) | 13:13 | menu button | |
| [sheet](sheet.jpg) | 13:13 | `?` | all keys |

[demo-board.json](demo-board.json) is the data on these pictures, with real dates: events, tasks, blocks, routines, day types, inbox, archive, weather, notes. All of it is invented. Load it into a test board to compare the app with a picture.

[measurements.json](measurements.json) lists every visible part of `rest`, `front` and `settings`: which part, x, y, width, height, text, font, colour. The names in `is` are the prototype's own CSS selectors.

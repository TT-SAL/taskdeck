use super::demo::Demo;
use super::*;

mod odd;

/// Everything a real board gets to show only later is there on the pictures.
const ALL: Parts = Parts { kinds: true, quiet: true, follow_up: true };

/// The day window on the pictures.
const WINDOW: Span = (480, 1440);

/// Nothing is being done.
static IDLE: Acting = Acting { selected: None, hand: None, preview: None, picked: None, sorted: Vec::new(), lifted: None, would: None, finds: Vec::new(), offer: None };

/// Words as wide as Barlow Semi Condensed sets them on average, for tests
/// that need no exact widths and no window's fonts.
fn roughly(text: &str, size: f32, semibold: bool) -> f32 {
    text.chars().count() as f32 * size * if semibold { 0.46 } else { 0.45 }
}

fn input<'a>(demo: &'a Demo, load: &'a plan::Load, view: View, measure: Measure<'a>) -> Input<'a> {
    Input { plan: &demo.plan, view, parts: ALL, load: Some(load), weather: [&demo.weather[0], &demo.weather[1]], measure, acting: &IDLE }
}

/// The hours share the time area on whole points; a window that closes before
/// midnight leaves a cap at the end.
#[test]
fn the_hours_share_the_time_area() {
    let day = Scale::new((480, 1440));
    assert_eq!((day.width, day.cap), (1300, 0));
    assert_eq!([480, 540, 600, 1380, 1440].map(|m| day.x(m)), [0, 81, 163, 1219, 1300]);
    let early = Scale::new((420, 1320));
    assert_eq!((early.width, early.cap), (1209, 91));
    assert_eq!((early.x(480), early.x(1320), early.within(1380), early.within(60)), (81, 1209, 1209, 0));
}

#[test]
fn times_and_lengths_are_said_shortly() {
    assert_eq!([0, 65, 1439, 1440].map(clock), ["00:00", "01:05", "23:59", "24:00"]);
    assert_eq!([0, 45, 60, 90, 605].map(duration), ["0m", "45m", "1h", "1h30", "10h05"]);
    assert_eq!([600, 1170, 97, 270].map(rough), ["10h", "20h", "1h30", "4h30"]);
    assert_eq!(ago(59), "59m");
    assert_eq!((ago(1140), ago(2880)), ("19h".into(), "2 d".into()));
}

/// What a calendar has changed stands where the picture `change` has it: the
/// line where an event was, the event at its new time, one that is cancelled
/// and takes no time, the deadline that came sooner, and the alert. With the
/// day in front, or after it, there is room to say so in words; but not where
/// something else stands there.
#[test]
fn what_a_calendar_changed_is_the_picture() {
    let mut demo = Demo::read(None, WINDOW).after_a_fetch();
    let load = demo.plan.load();
    let at_rest = board(&input(&demo, &load, View::default(), &roughly));
    let row = |board: &Board, day: i32| board.days.iter().find(|row| row.day == day).unwrap().clone();
    let bar = |row: &DayRow, name: &str| row.bars.iter().find(|bar| bar.name.contains(name)).map(|bar| (bar.x, bar.w, bar.state, bar.name.clone())).unwrap();
    assert_eq!((row(&at_rest, 2).was, bar(&row(&at_rest, 2), "Brunch")), (vec![(244, 203, false)], (447, 203, State::Event, "13:30 ⇄ Brunch at parents".into())));
    assert_eq!(bar(&row(&at_rest, 1), "market"), (325, 163, State::Cancelled, "12:00 Christmas market".into()));
    assert!(row(&at_rest, 1).free.iter().any(|free| free.text.as_deref().is_some_and(|text| text.contains("4h30"))), "{:?}", row(&at_rest, 1).free);
    assert!(at_rest.days.iter().filter(|row| row.day != 2).all(|row| row.was.is_empty()));
    for front in [1, 2] {
        let board = board(&input(&demo, &load, View { front: Some(front), ..View::default() }, &roughly));
        assert_eq!(row(&board, 2).was, [(244, 203, true)], "{front} in front");
    }
    let list = task_list(&demo.plan, &demo.ranked, Some(&load));
    let due = |name: &str| list.iter().find_map(|row| if let ListRow::Task(row) = row { Some(row).filter(|row| row.name == name) } else { None }).map(|row| row.due.clone());
    assert_eq!((due("Weekly review").as_deref(), due("Renew home insurance").as_deref()), (Some("⇄ tmrw 12:00"), Some("tmrw 21:00")));
    let said = |plan: &Plan, parts: Parts| alert(plan, parts, Some(&plan.load())).map(|alert| (alert.figure, alert.head, alert.text));
    assert_eq!(said(&demo.plan, ALL), Some(("1h45".into(), "behind".into(), "2 blocks ended without an answer · c answers, r reflows · 3 calendar changes (i)".into())));
    assert_eq!(said(&demo.plan, Parts { follow_up: false, ..ALL }), Some(("3".into(), "calendar changes".into(), "something you had sorted moved or was cancelled · press i".into())));

    // Something else begins where the words would be.
    demo.plan.events.push(plan::Event::new(EventId::Item(9000), 2, 660, 780, "Something else", 0));
    demo.plan.index();
    let board = board(&input(&demo, &load, View { front: Some(1), ..View::default() }, &roughly));
    assert_eq!(row(&board, 2).was, [(244, 203, false)]);
}

/// In the far weeks what was changed is named, also where it is one of many.
#[test]
fn a_change_in_the_far_weeks_has_a_name() {
    let mut demo = Demo::read(None, WINDOW);
    let lecture = |n: u64, day: i32| plan::Event::new(EventId::Item(9000 + n), day, 600, 705, "Seminar", 0);
    demo.plan.events.extend((0..4).map(|n| lecture(n, 12 + 7 * n as i32)));
    let changes = [Some(Change::Moved { day: 11, start: 480, end: 540 }), Some(Change::Cancelled), None, None];
    let from = demo.plan.events.len() - 4;
    for (event, change) in demo.plan.events[from..].iter_mut().zip(changes) {
        event.change = change;
    }
    demo.plan.index();
    let load = demo.plan.load();
    let board = board(&input(&demo, &load, View::default(), &roughly));
    let named: Vec<&str> = board.weeks.iter().flat_map(|week| &week.cells).flat_map(|cell| &cell.lines).map(|line| line.text.as_str()).filter(|text| text.contains("Seminar")).collect();
    assert_eq!(named, ["⇄ 10:00 Seminar", "10:00 Seminar ✕ cancelled"]);
}

/// The windows follow one another down to the board's end, and the rows fill
/// them.
fn check_rows(board: &Board, about: &str) {
    let last = board.windows.last().unwrap();
    assert_eq!(last.y + last.h, BOARD, "{about}");
    for pair in board.windows.windows(2) {
        assert_eq!(pair[0].y + pair[0].h + GAP, pair[1].y, "{about}");
    }
    let mut rows: Vec<(i32, i32)> = board.days.iter().map(|row| (row.y, row.h + 3)).chain(board.weeks.iter().map(|row| (row.y, row.h))).collect();
    rows.sort_unstable();
    for window in &board.windows {
        let inside: Vec<_> = rows.iter().filter(|(y, _)| (window.y..window.y + window.h).contains(y)).collect();
        let sum: i32 = inside.iter().map(|(_, h)| h).sum();
        assert_eq!(sum, window.h - STRIP - FOOT, "{about}: {:?} is full", window.window);
        assert_eq!(window.rolled, inside.is_empty(), "{about}: {:?}", window.window);
    }
}

/// The rows fill the board to the point whatever is on it and whatever is in
/// front: at rest, with each day in front, looking back, paged, rolled up.
#[test]
fn the_rows_fill_the_board() {
    let demo = Demo::read(None, WINDOW);
    let load = demo.plan.load();
    let mut views = vec![View::default(), View { back: 3, ..View::default() }, View { weeks_on: 5, ..View::default() }];
    views.extend((0..45).map(|front| View { front: Some(front), ..View::default() }));
    views.push(View { rolled: Rolled { tomorrow: true, days_after: true, weeks: true }, ..View::default() });
    views.push(View { front: Some(4), rolled: Rolled { days_after: true, ..Rolled::default() }, back: 2, ..View::default() });
    for mut view in views {
        view.weeks_on = page_for(&demo.plan, &view);
        let board = board(&input(&demo, &load, view, &roughly));
        check_rows(&board, &format!("{view:?}"));
        if let Some(front) = view.front {
            assert!(board.days.iter().any(|row| row.day == front && row.in_front), "{view:?}: it is there");
        }
    }
}

/// No two names on a row overlap, and none is cut: each is as wide as its
/// words. On the demo board, with every day in front in turn.
#[test]
fn no_two_names_overlap() {
    let demo = Demo::read(None, WINDOW);
    let load = demo.plan.load();
    for front in std::iter::once(None).chain((0..45).map(Some)) {
        let mut view = View { front, ..View::default() };
        view.weeks_on = page_for(&demo.plan, &view);
        check_names(&board(&input(&demo, &load, view, &roughly)), &roughly);
    }
}

/// A board of so many tasks, half of them with a deadline in the weeks in
/// view, some with a severity, an estimate and blocks; and on day 3 `meetings`
/// that overlap each other. Names are of every length.
fn crowded(tasks: u64, meetings: i32, now: i32) -> Demo {
    const WORDS: [&str; 8] = ["Call", "Write the report on the third quarter", "Taxes", "Prepare slides for the kickoff in January", "Book", "Clean the workshop, then list what is missing", "Study", "Water the plants"];
    let mut demo = Demo::read(None, WINDOW);
    let settings = plan::Settings { window: WINDOW, ..plan::Settings::default() };
    let mut plan = Plan::new(demo.plan.today, now, settings);
    plan.calendars = std::mem::take(&mut demo.plan.calendars);
    for n in 0..tasks {
        let mut task = Task::new(n + 1, format!("{} {n}", WORDS[n as usize % WORDS.len()]));
        task.severity = [None, Some(1), Some(3), Some(4), Some(5)][n as usize % 5];
        task.estimate = [Some(30), Some(120), None, Some(600)][n as usize % 4];
        task.due = (n % 2 == 0).then_some(((n * 7 % 45) as i32, 480 + (n * 45 % 960) as i32));
        plan.tasks.push(task);
        if n % 3 == 0 {
            let start = 480 + (n * 75 % 900) as i32;
            plan.blocks.push(plan::Block::new(n, n + 1, (n % 13) as i32, start, start + 45));
        }
    }
    for n in 0..meetings {
        let start = 540 + 20 * n;
        plan.events.push(plan::Event::new(EventId::Feed(n as u64), 3, start, start + 60, format!("{} with everybody", WORDS[n as usize % WORDS.len()]), 3));
    }
    plan.index();
    demo.ranked = plan.tasks.iter().map(|task| task.id).collect();
    Demo { plan, ..demo }
}

/// With no task, 5 and 100, on empty days and on one with nine meetings at
/// once, whatever is in front and whatever hours the rows show: every name
/// keeps to its place, and the rows to the board.
#[test]
fn names_keep_apart_with_few_and_with_many_tasks() {
    for (tasks, meetings) in [(0, 0), (5, 0), (5, 9), (100, 0), (100, 9)] {
        for now in [300, 793, 1290] {
            let demo = crowded(tasks, meetings, now);
            let load = demo.plan.load();
            for front in [None, Some(0), Some(3), Some(5), Some(20)] {
                let mut view = View { front, ..View::default() };
                view.weeks_on = page_for(&demo.plan, &view);
                let board = board(&input(&demo, &load, view, &roughly));
                check_names(&board, &roughly);
                let last = board.windows.last().unwrap();
                assert_eq!(last.y + last.h, BOARD);
                for row in &board.days {
                    let shown = row.bars.len() + row.plates.len() + row.more.map_or(0, |more| more.count);
                    let there = row.pins.len() + row.bars.len();
                    assert!(shown >= there, "day {}: what has no room is counted", row.day);
                }
            }
        }
    }
}

/// Today and tomorrow give way last: on a first morning, with a term over
/// every day and much that is not sorted yet, all of theirs is shown while the
/// later days come down to a name each and count the rest.
#[test]
fn today_gives_way_last() {
    let mut demo = crowded(0, 0, 492);
    let mut id = 100;
    let mut add = |day: i32, start: i32, end: i32, title: &str, backdrop: bool| {
        id += 1;
        let mut event = plan::Event::new(EventId::Feed(id), day, start, end, title, 3);
        event.backdrop = backdrop;
        demo.plan.events.push(event);
    };
    for day in 0..14 {
        add(day, 480, 1200, "Teaching period", true);
        for n in 0..5 {
            add(day, 555 + 20 * n, 615 + 20 * n, ["Daily stand-up", "Team weekly", "Distributed Systems · Lecture", "Interview debrief", "Lunch with Sanna"][n as usize], false);
        }
    }
    demo.plan.index();
    let load = demo.plan.load();
    let board = board(&input(&demo, &load, View::default(), &roughly));
    check_rows(&board, "a full first morning");
    check_names(&board, &roughly);
    let row = |day: i32| board.days.iter().find(|row| row.day == day).unwrap();
    for day in [0, 1] {
        assert_eq!((row(day).bars.len(), row(day).backdrops.len(), row(day).more), (5, 1, None), "day {day}");
    }
    let last = demo.plan.last_row();
    for day in 2..=last {
        assert!(!row(day).bars.is_empty() && row(day).more.is_some_and(|more| more.count >= 1), "day {day}: {:?}", row(day).more);
    }
}

/// With a far day in front the rows are short of room, and tomorrow gives way:
/// the days after keep what is written on their labels, as on the picture `far`.
#[test]
fn holidays_keep_their_names() {
    let demo = Demo::read(None, WINDOW);
    let load = demo.plan.load();
    let mut view = View { front: Some(20), ..View::default() };
    view.weeks_on = page_for(&demo.plan, &view);
    let board = board(&input(&demo, &load, view, &roughly));
    let label = |day: i32| &board.days.iter().find(|row| row.day == day).unwrap().label;
    assert_eq!(label(3).before.iter().map(|aside| aside.text.as_str()).collect::<Vec<_>>(), ["07:15 Dentist"]);
    let named = (4..=9).map(|day| label(day).all_day.as_ref().map(|(_, title, more)| (title.as_str(), *more)));
    assert_eq!(named.collect::<Vec<_>>(), [Some(("Last day before leave", 0)), Some(("At the cabin", 0)), Some(("Christmas Eve", 1)), Some(("Christmas Day", 1)), Some(("St Stephen's Day", 1)), Some(("At the cabin", 0))]);
    let tomorrow = board.days.iter().find(|row| row.day == 1).unwrap();
    assert_eq!((tomorrow.bars.len(), tomorrow.plates.len(), tomorrow.more.map(|more| more.count)), (1, 1, Some(2)));
}

/// Without a forecast nothing moves up under the now flag: its place is kept.
#[test]
fn the_now_flag_lies_on_nothing() {
    let demo = Demo::read(None, WINDOW);
    let load = demo.plan.load();
    for hour in 0..24 {
        let mut demo = Demo::read(Some(demo.plan.today.and_hms_opt(hour, 25, 0).unwrap()), WINDOW);
        demo.weather = [Vec::new(), Vec::new()];
        for front in [None, Some(0)] {
            let board = board(&input(&demo, &load, View { front, ..View::default() }, &roughly));
            let today = board.days.iter().find(|row| row.day == 0).unwrap();
            let Some((_, down, _)) = today.now.as_ref().filter(|now| !now.waits).and_then(|now| now.flag.clone()) else { continue };
            let under = down + if today.at_rest { 17 } else { 14 };
            let highest = today.bars.iter().map(|bar| bar.y).chain(today.plates.iter().map(|plate| plate.y)).chain(today.bands.iter().map(|band| band.y)).chain(today.backdrops.iter().map(|backdrop| backdrop.y));
            for y in highest {
                assert!(y >= under, "{hour}:25, front {front:?}: something stands at {y}, under the flag down to {under}");
            }
        }
    }
}

fn check_names(board: &Board, measure: Measure) {
    for row in &board.days {
        let mut names: Vec<([i32; 4], &str)> = row.bars.iter().map(|b| ([b.name_x, b.name_x + b.name_w, b.name_y, b.name_y + b.name_h], b.name.as_str())).collect();
        names.extend(row.plates.iter().map(|p| ([p.x, p.x + p.w, p.y, p.y + p.h], p.text.as_str())));
        for (at, (a, name)) in names.iter().enumerate() {
            for (b, other) in &names[at + 1..] {
                assert!(a[1] <= b[0] || b[1] <= a[0] || a[3] <= b[2] || b[3] <= a[2], "day {}: {name:?} at {a:?} lies on {other:?} at {b:?}", row.day);
            }
        }
        for bar in &row.bars {
            let words = width(measure, &bar.name, bar.size, bar.second.is_some() || !matches!(bar.item, Item::Event(_)));
            // Only one that is wider than the hours is cut.
            assert!(bar.name_w as f32 >= (words + 20.0).min((TIME - 91 - CUT_BEFORE) as f32), "day {}: {:?} has {} points and needs {words}", row.day, bar.name, bar.name_w);
            assert!(bar.name_x >= 0 && bar.name_y + bar.name_h <= row.h, "day {}: {:?} is on its row: {} + {} in {} (front {:?})", row.day, bar.name, bar.name_y, bar.name_h, row.h, board.days.iter().find(|r| r.in_front).map(|r| r.day));
        }
        // No line runs through a word: neither a pin nor the now line.
        let lines = row.pins.iter().map(|pin| (pin.x, &pin.pieces)).chain(row.now.iter().map(|now| (now.x, &now.pieces)));
        for (x, pieces) in lines {
            for bar in row.bars.iter().filter(|bar| x > bar.name_x && x < bar.name_x + bar.name_w) {
                for (from, to) in pieces {
                    assert!(*to <= bar.name_y as f32 || *from >= (bar.name_y + bar.name_h) as f32, "day {}: a line at {x} runs through {:?}", row.day, bar.name);
                }
            }
        }
    }
}

/// The first day of the weeks ahead pages them, so that it is in view with a
/// week before it; at rest nothing is paged.
#[test]
fn a_far_day_brings_its_week_into_view() {
    let demo = Demo::read(None, WINDOW);
    let page = |front: i32, weeks_on: i32| page_for(&demo.plan, &View { front: Some(front), weeks_on, ..View::default() });
    assert_eq!((page(3, 0), page(10, 0), page(44, 0)), (0, 0, 0), "in view already");
    assert_eq!(page(45, 0), 4, "the sixth week, the fifth before it");
    assert_eq!(page(10, 9), 0, "and back");
    assert_eq!(page_for(&demo.plan, &View { weeks_on: 7, ..View::default() }), 7);
}

/// The task list's groups and the words of its rows, on the demo board.
/// `l`, `h`, `t` and Esc walk as the handover's 1.12 says.
#[test]
fn keys_walk_through_the_days_and_back() {
    let demo = Demo::read(None, WINDOW);
    let walk = |steps: &[Step]| {
        let mut view = View::default();
        for step in steps {
            view.step(&demo.plan, *step);
        }
        (view.front, view.back, view.weeks_on)
    };
    use Step::*;
    assert_eq!(walk(&[Next]), (Some(1), 0, 0), "from rest, tomorrow");
    assert_eq!(walk(&[Next, Previous]), (Some(0), 0, 0));
    assert_eq!(walk(&[Previous]), (None, 1, 0), "left of today is yesterday");
    assert_eq!(walk(&[Previous, Previous, Next]), (None, 1, 0), "one day a press, and back the same way");
    assert_eq!(walk(&[Previous, Next, Next]), (Some(1), 0, 0));
    assert_eq!(walk(&[Previous; 70]), (None, DAYS_BACK, 0));
    assert_eq!(walk(&[Today]), (Some(0), 0, 0));
    assert_eq!(walk(&[Today, Today]), (None, 0, 0));
    assert_eq!(walk(&[Weeks(5), Today]), (None, 0, 0), "anything else than rest goes back to rest first");
    assert_eq!(walk(&[Front(4), Previous, Previous, Previous, Previous, Previous]), (Some(0), 1, 0));
    // Esc, one step at a time.
    let from = [Weeks(5), Front(3), Earlier(2)];
    assert_eq!(walk(&[from[0], from[1], from[2], Back]), (Some(3), 0, 5));
    assert_eq!(walk(&[from[0], from[1], from[2], Back, Back]), (None, 0, 5));
    assert_eq!(walk(&[from[0], from[1], from[2], Back, Back, Back]), (None, 0, 0));
    let mut rest = View::default();
    assert!(!rest.step(&demo.plan, Back), "at rest there is nothing to go back from");
}

/// A day clicked comes to the front, and goes back when it is clicked again;
/// the far weeks follow it, and paging them away from it puts it back.
#[test]
fn clicks_and_the_wheel_move_the_view() {
    let demo = Demo::read(None, WINDOW);
    let last = demo.plan.last_row();
    let mut view = View::default();
    assert!(view.step(&demo.plan, Step::Front(last + 3)));
    assert_eq!(view.front, Some(last + 3));
    view.step(&demo.plan, Step::Weeks(1));
    assert_eq!((view.front, view.weeks_on), (None, 1), "its week has gone out of view");
    view.step(&demo.plan, Step::Front(last + 38));
    assert_eq!(view.weeks_on, 1, "in view already");
    view.step(&demo.plan, Step::Next);
    view.step(&demo.plan, Step::Front(last + 39));
    assert_eq!(view.front, None, "clicked again, it goes back");
    view.step(&demo.plan, Step::Weeks(500));
    assert_eq!(view.weeks_on, 95);
    view.step(&demo.plan, Step::Weeks(-500));
    assert_eq!(view.weeks_on, 0);
    for window in [Window::Tomorrow, Window::DaysAfter, Window::Weeks] {
        view.step(&demo.plan, Step::Roll(window));
        assert!(view.rolled(window));
        assert_eq!(strip_keys(&view, window).last(), Some(&(StripKey::Down, Step::Roll(window))));
        view.step(&demo.plan, Step::Roll(window));
        assert!(!view.rolled(window));
    }
    for window in [Window::Earlier, Window::Today] {
        assert!(!view.step(&demo.plan, Step::Roll(window)), "they cannot be rolled up");
    }
}

/// At midnight the day in front stays the same day.
#[test]
fn the_view_keeps_its_days_over_midnight() {
    let mut view = View { front: Some(3), back: 2, ..View::default() };
    view.after_midnight(1);
    assert_eq!((view.front, view.back), (Some(2), 3));
    view.after_midnight(3);
    assert_eq!((view.front, view.back), (None, 6), "a day that is over cannot be in front");
    let mut rest = View::default();
    rest.after_midnight(1);
    assert_eq!(rest, View::default());
}

/// A task that is selected with the keys is brought into sight.
#[test]
fn the_list_scrolls_to_what_is_selected() {
    let demo = crowded(100, 0, 793);
    let rows = task_list(&demo.plan, &demo.ranked, Some(&demo.plan.load()));
    let place = |id: u64, scroll: f32, room: f32| {
        let mut top = -scroll;
        for row in &rows {
            if matches!(row, ListRow::Task(row) if row.id == id) {
                return (top, top + row.height(), room);
            }
            top += row.height();
        }
        panic!("task {id} is in the list")
    };
    let (room, mut scroll) = (654.0, 0.0);
    let at = |id: u64| rows.iter().position(|row| matches!(row, ListRow::Task(row) if row.id == id)).unwrap();
    // Down the list and up again: every row in sight, below the group's name.
    let ids: Vec<u64> = rows.iter().filter_map(|row| if let ListRow::Task(row) = row { Some(row.id) } else { None }).collect();
    for id in ids.iter().chain(ids.iter().rev()) {
        scroll = in_sight(&rows, scrolled_to(&rows, at(*id), scroll, room), room).scroll;
        let (top, bottom, room) = place(*id, scroll, room);
        assert!(top >= HEADING - 0.5 && bottom <= room + 0.5, "task {id}: {top} to {bottom}");
    }
    assert_eq!(scrolled_to(&rows, at(ids[0]), 0.0, room), 0.0);
}

/// What is wrong is said over the landmarks, how much of it and what to do.
#[test]
fn what_waits_for_an_answer_is_said() {
    let mut demo = crowded(5, 0, 793);
    let blocks = |list: &[(i32, i32, i32)]| list.iter().map(|(day, start, end)| plan::Block::new(0, 1, *day, *start, *end)).collect::<Vec<_>>();
    demo.plan.blocks = blocks(&[(1, 600, 660)]);
    demo.plan.key_blocks();
    assert_eq!(alert(&demo.plan, ALL, None), None);
    demo.plan.blocks = blocks(&[(-1, 885, 930), (0, 600, 660), (1, 600, 660)]);
    demo.plan.events.push(plan::Event::new(EventId::Feed(1), 1, 630, 690, "a call", 3));
    demo.plan.key_blocks();
    let said = alert(&demo.plan, ALL, None).unwrap();
    assert_eq!((said.figure.as_str(), said.head.as_str(), said.text.as_str()), ("1h45", "behind", "2 blocks ended without an answer · c answers, r reflows · 1 overlapped"));
    demo.plan.blocks = blocks(&[(1, 600, 660)]);
    demo.plan.key_blocks();
    let said = alert(&demo.plan, ALL, None).unwrap();
    assert_eq!((said.figure.as_str(), said.head.as_str()), ("1", "block overlapped"));
    assert_eq!(alert(&demo.plan, Parts { follow_up: false, ..ALL }, None), None);
}

/// What the sync needs stands before what can wait, and after what will be
/// missed; whichever stands there names the other.
#[test]
fn the_sync_says_what_it_needs() {
    let alert = |figure: &str, head: &str, grave| Alert { figure: figure.into(), head: head.into(), text: "words".into(), grave, tip: "".into() };
    let said = |before: Option<Alert>, needs: Option<(String, String)>| with_sync(before, needs).map(|alert| (alert.figure, alert.head, alert.text));
    let revoked = || Some(("This device was revoked".to_string(), "This device was revoked, since then. Pair it again.".to_string()));
    let seen = |figure: &str, head: &str, text: &str| Some((figure.to_string(), head.to_string(), text.to_string()));
    assert_eq!(said(None, None), None);
    assert_eq!(said(Some(alert("1h45", "behind", false)), None), seen("1h45", "behind", "words"));
    assert_eq!(said(None, revoked()), seen("sync", "needs you", "This device was revoked"));
    assert_eq!(said(Some(alert("1h45", "behind", false)), revoked()), seen("sync", "needs you", "This device was revoked · 1h45 behind"));
    assert_eq!(said(Some(alert("−1h", "will not fit", true)), revoked()), seen("−1h", "will not fit", "words · the sync needs you"));
}

/// The list never scrolls past its end, and the line under it counts what is
/// out of sight; with everything in sight it is not there.
#[test]
fn the_list_says_how_much_is_below() {
    let demo = Demo::read(None, WINDOW);
    let rows = task_list(&demo.plan, &demo.ranked, Some(&demo.plan.load()));
    let whole: f32 = rows.iter().map(ListRow::height).sum();
    let top = in_sight(&rows, 0.0, 654.0);
    assert_eq!((top.height, top.below), (640.0, 17), "as on the picture");
    let end = in_sight(&rows, 1e6, 654.0);
    assert_eq!((end.scroll, end.height, end.below), (whole - 654.0, 654.0, 0));
    assert!(in_sight(&rows, whole - 655.0, 654.0).below >= 1);
    assert_eq!(in_sight(&rows[..3], 40.0, 654.0), InSight { scroll: 0.0, height: 654.0, below: 0 });
}

#[test]
fn the_task_list_says_what_is_left() {
    let demo = Demo::read(None, WINDOW);
    let rows = task_list(&demo.plan, &demo.ranked, Some(&demo.plan.load()));
    let headings: Vec<_> = rows.iter().filter_map(|row| if let ListRow::Heading(group, n) = row { Some((group.name(), *n)) } else { None }).collect();
    assert_eq!(headings, [("Overdue", 1), ("To plan", 30), ("Planned", 6)]);
    let row = |name: &str| rows.iter().find_map(|row| if let ListRow::Task(row) = row { Some(row).filter(|row| row.name.ends_with(name)) } else { None }).unwrap();
    let ham = row("Order Christmas ham");
    assert_eq!((ham.left.as_str(), ham.due.as_str(), ham.overdue, ham.tall), ("15m to plan", "overdue 19h", true, true));
    let gifts = row("Buy gifts for Mum and Noa");
    assert_eq!((gifts.planned.as_deref(), gifts.left.as_str(), gifts.due.as_str()), (Some("1h30 of 2h · "), "30m to plan", "Wed 23 18:00"));
    assert!(gifts.bar.is_some_and(|(length, planned)| (length - 19.2).abs() < 0.01 && planned == 0.75));
    assert_eq!(row("Learn new keyboard layout").left, "no estimate");
    assert_eq!(row("Review PR backlog").due, "~ a week");
    let physio = row("Book physio");
    assert_eq!((physio.tall, physio.amount.as_str(), physio.due.as_str()), (false, "10m", "Mon 28 Dec 21:00"));
    assert_eq!(rows.iter().filter(|row| matches!(row, ListRow::Task(row) if row.tall)).count(), 12);
}

/// What another device did stands out: a task that is new or says something
/// else, and a block that is new or has moved, with its task. This desktop's
/// marks are nobody else's.
#[test]
fn what_changed_elsewhere_is_found() {
    let before = Demo::read(None, WINDOW).plan;
    assert_eq!(changed(&before, &before), Changed::default());
    let mut after = before.clone();
    after.tasks[3].name += "!";
    after.tasks[5].star = !after.tasks[5].star;
    after.tasks.push(Task::new(9001, "Return library books"));
    let at = after.blocks.iter().position(|block| block.day == 1).unwrap();
    after.blocks[at].start += 30;
    after.blocks[at].end += 30;
    after.blocks[at].done = true;
    after.key_blocks();
    let moved = after.blocks[at].clone();
    // The board's own event moves, and one of a calendar.
    let own = EventId::Item(77);
    after.events.push(plan::Event::new(own, 2, 600, 660, "Vet with the cat", plan::OWN));
    let of_calendar = after.events.iter().position(|event| matches!(event.id, EventId::Feed(_))).unwrap();
    after.events[of_calendar].end += 15;
    let found = changed(&before, &after);
    assert_eq!(found.tasks, [after.tasks[3].id, 9001, moved.task].into());
    assert_eq!(found.items, [Item::Block(moved.id), Item::Event(own)].into());
    // A minute, and a mark, are no news.
    after = before.clone();
    after.now += 1;
    after.blocks[at].done = true;
    assert_eq!(changed(&before, &after), Changed::default());
}

/// What asks for a glance does so at its minute: five minutes before a start or
/// before a block is over, at the start, and when a block has ended without an
/// answer. What begins is lit on the board, too.
#[test]
fn cues_come_at_their_minute() {
    let at = |hour, minute| Demo::read(chrono::NaiveDate::from_ymd_opt(2026, 12, 19).unwrap().and_hms_opt(hour, minute, 0), (480, 1440)).plan;
    let (none, soon) = (Cues::default(), Cues { soon: true, ..Cues::default() });
    // Buying gifts is planned until 11:30, the market starts at 12.
    for ((hour, minute), expected) in [
        ((11, 24), none),
        ((11, 25), soon),
        ((11, 29), soon),
        ((11, 30), Cues { ended: true, ..none }),
        ((11, 31), none),
        ((11, 54), none),
        ((11, 55), soon),
        ((12, 0), Cues { begins: true, ..none }),
        ((12, 1), none),
        ((13, 58), none),
    ] {
        assert_eq!(cues(&at(hour, minute)), expected, "{hour}:{minute:02}");
    }
    let begins = |hour, minute| {
        let plan = at(hour, minute);
        let load = plan.load();
        let measure = |text: &str, size: f32, _: bool| text.chars().count() as f32 * size * 0.45;
        let laid = board(&Input { plan: &plan, view: View::default(), parts: ALL, load: Some(&load), weather: [&[], &[]], measure: &measure, acting: &IDLE });
        laid.days.iter().flat_map(|row| &row.bars).filter(|bar| bar.begins).map(|bar| bar.name.clone()).collect::<Vec<String>>()
    };
    assert_eq!(begins(12, 0), ["12:00 Christmas market"]);
    assert_eq!(begins(10, 0), ["▶ Buy gifts for Mum and Noa · 1h30"]);
    assert_eq!(begins(12, 1), [""; 0], "and only for that minute");
}

/// Each case of the headline, by the minute.
#[test]
fn next_up_says_one_thing_large_and_one_under_it() {
    let said = |date: &str, room: f32| {
        let demo = Demo::read(Some(chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M").unwrap()), WINDOW);
        let headline = headline(&demo.plan, room, &roughly);
        (headline.large, headline.small)
    };
    let say = |date: &str| said(date, 607.0);
    let is = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(say("2026-12-18T13:13"), is("Now: Sprint review", "47m left · until 14:00 · free 15:00–22:00, then off"));
    assert_eq!(said("2026-12-18T13:13", 500.0), is("Now: Sprint review", "47m left · until 14:00 · free 15:00–22:00"), "names give way first");
    assert_eq!(say("2026-12-18T19:30"), is("Free until 22:00", "2h30 · then off"));
    assert_eq!(say("2026-12-19T11:56"), is("In 4 min: Christmas market", "at 12:00 · 2h"));
    assert_eq!(say("2026-12-22T10:05").0, "Now: Year-end all-hands", "a meeting wins over the office");
    assert_eq!(say("2026-12-22T09:05").0, "Now: Breakfast");
    assert_eq!(say("2026-12-18T22:40"), is("Tomorrow starts 10:00", "Buy gifts for Mum and Noa · in 11h20"));
    assert_eq!(say("2026-12-19T00:30").0, "Today starts 10:00");
}

/// What the clock says about the job, through an office day and beside others.
#[test]
fn the_clock_says_what_matters_about_the_job() {
    let note = |date: &str| day_note(&Demo::read(Some(chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M").unwrap()), WINDOW).plan);
    let is = |text: &str, on| (text.to_string(), on);
    assert_eq!(note("2026-12-18T13:13"), is("job until 15:00", true));
    assert_eq!(note("2026-12-18T11:00"), is("daily 12:00", true));
    assert_eq!(note("2026-12-18T16:00"), is("job done", false));
    assert_eq!(note("2026-12-22T09:05"), is("leave 09:30", true));
    assert_eq!(note("2026-12-22T09:45"), is("to the office", true));
    assert_eq!(note("2026-12-22T12:00"), is("job until 16:00", true));
    assert_eq!(note("2026-12-22T16:20"), is("home 16:45", true));
    assert_eq!(note("2026-12-19T12:00"), is("no job today", false));
}

/// With the window's own fonts: the demo board against the measurements the
/// handover took of its pictures.
#[cfg(feature = "desk")]
mod measured {
    use super::*;
    use crate::initialization::{TrialFont, TrialText};
    use serde_json::Value;

    /// Runs `f` with words measured in the fonts they are drawn in, and how
    /// wide the plate behind a bar's name is painted.
    fn in_the_faces(f: impl Fn(Measure, &dyn Fn(&Bar) -> f32)) {
        use crate::skin::console::{board::name_types, width, words_width};
        let ctx = egui::Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        // The fonts are there from the second frame on.
        for frame in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                if frame == 1 {
                    let painter = ui.painter();
                    f(&|text, size, semibold| words_width(painter, text, size, semibold), &|bar| {
                        let (first, second) = name_types(bar);
                        bar.plate_width(width(painter, &bar.name, first), bar.second.as_deref().map_or(0.0, |detail| width(painter, detail, second)))
                    });
                }
            });
        }
    }

    /// A box or a text on the stage, as the measurements give it.
    #[derive(Debug, Clone)]
    struct Part {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        text: String,
    }

    fn part(x: i32, y: i32, w: i32, h: i32, text: impl Into<String>) -> Part {
        Part { x: x as f32, y: y as f32, w: w as f32, h: h as f32, text: text.into() }
    }

    fn expected(state: &str, is: &str) -> Vec<Part> {
        let all: Value = serde_json::from_str(include_str!("measured.json")).unwrap();
        let of = |e: &Value, name: &str| e[name].as_f64().unwrap() as f32;
        all[state]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["is"] == is)
            .map(|e| Part { x: of(e, "x"), y: of(e, "y"), w: of(e, "w"), h: of(e, "h"), text: e["text"].as_str().unwrap_or("").to_string() })
            .collect()
    }

    /// Every part the picture has, we have within `near` points, and no more.
    /// `sizes` compares widths and heights too.
    #[track_caller]
    fn same(state: &str, is: &str, mut ours: Vec<Part>, near: f32, sizes: bool) {
        let expected = expected(state, is);
        let (total, mut missing) = (ours.len(), Vec::new());
        for want in &expected {
            let fits = |have: &Part| {
                have.text == want.text
                    && (have.x - want.x).abs() <= near
                    && (have.y - want.y).abs() <= near
                    && (!sizes || ((have.w - want.w).abs() <= near && (have.h - want.h).abs() <= near))
            };
            match ours.iter().position(fits) {
                Some(at) => {
                    ours.remove(at);
                }
                None => missing.push(want),
            }
        }
        assert!(missing.is_empty(), "{state} {is}: {} of {} are not where the picture has them:\n{missing:#?}\nleft over of our {total}:\n{ours:#?}", missing.len(), expected.len());
        assert!(ours.is_empty(), "{state} {is}: the picture has {}, we have {total}; too many:\n{ours:#?}", expected.len());
    }

    fn check(state: &str, front: Option<i32>) {
        in_the_faces(|measure, painted| {
            let demo = Demo::read(None, WINDOW);
            let load = demo.plan.load();
            let board = board(&input(&demo, &load, View { front, ..View::default() }, measure));
            check_names(&board, measure);
            let letters = |tag: Tag| match tag {
                Tag::Calendar(at) => demo.plan.calendars[at].letters.clone(),
                Tag::Severity(severity) => severity.map_or(String::new(), |severity| severity.to_string()),
            };
            let (left, top) = (LABEL, BOARD_TOP);
            let days = || board.days.iter();

            let rows = days().map(|row| (row.y, row.h + 3)).chain(board.weeks.iter().map(|row| (row.y, row.h)));
            let mut measured: Vec<Part> = expected(state, "#rows > .row");
            let mut rows: Vec<Part> = rows.map(|(y, h)| part(0, top + y, 1450, h, "")).collect();
            let by_y = |a: &Part, b: &Part| a.y.total_cmp(&b.y);
            measured.sort_by(by_y);
            rows.sort_by(by_y);
            assert_eq!(rows.iter().map(|r| (r.y, r.h)).collect::<Vec<_>>(), measured.iter().map(|r| (r.y, r.h)).collect::<Vec<_>>(), "{state}: the rows");

            let bars = || days().flat_map(|row| row.bars.iter().map(move |bar| (row, bar)));
            let is_event = |bar: &Bar| matches!(bar.item, Item::Event(_));
            let bar = |(row, bar): (&DayRow, &Bar)| part(left + bar.x, top + row.y + bar.y, bar.w, bar.h, "");
            same(state, ".ev", bars().filter(|(_, bar)| is_event(bar)).map(bar).collect(), 0.5, true);
            same(state, ".bk", bars().filter(|(_, bar)| !is_event(bar)).map(bar).collect(), 0.5, true);
            let name = |(row, bar): (&DayRow, &Bar)| {
                let text = format!("{}{}{}", letters(bar.tag), bar.name, bar.second.as_deref().unwrap_or(""));
                let wide = painted(bar);
                assert!(wide <= bar.name_w as f32, "{state}: {text:?} keeps to its place");
                Part { w: wide, ..part(left + bar.name_x, top + row.y + bar.name_y, 0, bar.name_h, text) }
            };
            same(state, ".cap", bars().map(name).collect(), 1.5, true);
            let plates = days().flat_map(|row| row.plates.iter().map(move |p| (row, p)));
            let plate = |(row, p): (&DayRow, &Plate)| {
                let severity = p.severity.flatten().map_or(String::new(), |severity| severity.to_string());
                // Two spaces before "+3 more" are one in the page.
                part(left + p.x, top + row.y + p.y, p.w, p.h, format!("{severity}{}", p.text.replace("  ", " ")))
            };
            same(state, ".dl", plates.map(plate).collect(), 1.5, true);
            let pieces = days().flat_map(|row| row.pins.iter().flat_map(move |pin| pin.pieces.iter().map(move |piece| (row, pin.x, *piece))));
            let piece = |(row, x, (from, to)): (&DayRow, i32, (f32, f32))| Part { x: (left + x - 1) as f32, y: (top + row.y) as f32 + from, w: 2.0, h: to - from, text: String::new() };
            same(state, ".dline", pieces.map(piece).collect(), 0.6, true);
            let now = days().flat_map(|row| row.now.iter().flat_map(move |now| now.pieces.iter().map(move |piece| (row, now.x, *piece))));
            same(state, ".now s", now.map(piece).collect(), 0.6, true);

            let zones = || days().flat_map(|row| row.zones.iter().map(move |zone| (row, zone)));
            same(state, ".offz", zones().map(|(row, zone)| part(left + zone.x, top + row.y, zone.w, row.h, zone.name.clone().unwrap_or_default())).collect(), 0.5, true);
            let free = days().flat_map(|row| row.free.iter().filter_map(move |free| free.text.as_ref().map(|text| (row, free, text))));
            let amount = |(row, free, text): (&DayRow, &Free, &String)| {
                let wide = expected(state, ".well b span").into_iter().find(|e| e.text == *text).map_or(0.0, |e| e.w);
                let h = if row.at_rest { 17 } else { 14 };
                Part { x: (left + free.x) as f32 + (free.w as f32 - wide) / 2.0, y: (top + row.y + row.h - 2 - h) as f32, w: wide, h: h as f32, text: text.clone() }
            };
            same(state, ".well b span", free.map(amount).collect(), 1.5, true);
            let quiet = days().filter_map(|row| row.quiet.map(|(x, w, word)| part(left + x, top + row.y, w, row.h, if word.is_some() { "quiet" } else { "" })));
            same(state, ".qz", quiet.collect(), 0.5, true);
            let readings = days().flat_map(|row| row.weather.iter().flat_map(move |(y, readings)| readings.iter().map(move |(x, reading)| (row, *y, *x, reading))));
            same(state, ".wx", readings.map(|(row, y, x, r)| part(left + x, top + row.y + y, 0, 0, format!("{}°", r.degrees))).collect(), 0.5, false);
            let backdrops = days().flat_map(|row| row.backdrops.iter().map(move |b| (row, b)));
            let mut backdrops: Vec<Part> = backdrops.map(|(row, b)| part(left + b.x, top + row.y + b.y, b.w, 15, format!("{}{}", demo.plan.calendars[b.calendar].letters, b.text))).collect();
            // The page calls the light on the clock's edge by the same name.
            backdrops.extend(expected(state, ".amb").into_iter().filter(|e| e.y < 0.0));
            same(state, ".amb", backdrops, 0.5, true);
            let more = days().filter_map(|row| row.more.map(|more| part(left + more.x, top + row.y + row.scale + 2, more.w, 16, format!("+{} more", more.count))));
            same(state, ".hid", more.collect(), 1.5, true);

            let weeks = || board.weeks.iter().flat_map(|week| week.cells.iter().enumerate().map(move |(at, cell)| (week, at, cell)));
            for ((week, at, cell), want) in weeks().zip(expected(state, ".wc")) {
                let have = (left as f32 + CELL * at as f32 + 2.0, (top + week.y) as f32, CELL - 3.0, (week.h - 4) as f32);
                assert!((have.0 - want.x).abs() < 1.0 && have.1 == want.y && (have.2 - want.w).abs() < 1.0 && have.3 == want.h, "{state}: the cell of {}: {have:?}, not {want:?}", cell.date);
                let kind = cell.kind.map_or("", |(kind, _)| kind.name()).to_lowercase();
                let head = if week.short { String::new() } else { format!("{}{kind}{}", cell.date, cell.free.as_deref().unwrap_or("")) };
                let lines: String = cell.lines.iter().map(|line| format!("{}{}{}", line.date.as_deref().unwrap_or(""), if line.date.is_some() && !line.text.is_empty() { " " } else { "" }, line.text)).collect();
                // The measurements leave out a long text.
                if !want.text.is_empty() {
                    assert_eq!(format!("{head}{lines}"), want.text, "{state}: what the cell of {} says", cell.date);
                }
            }
            let line = |week: &WeekRow, at: usize, n: usize, line: &CellLine| {
                let text = format!("{}{}{}", line.date.as_deref().unwrap_or(""), if line.date.is_some() && !line.text.is_empty() { " " } else { "" }, line.text);
                Part { x: left as f32 + CELL * at as f32 + 9.0, y: (top + week.y + 2 + if week.short { 0 } else { 13 } + 13 * n as i32) as f32, w: 0.0, h: 0.0, text }
            };
            let lines: Vec<Part> = weeks().flat_map(|(week, at, cell)| cell.lines.iter().enumerate().map(move |(n, l)| line(week, at, n, l))).collect();
            let measured = expected(state, ".ln");
            let there = |want: &Part| lines.iter().any(|have| have.text == want.text && (have.x - want.x).abs() < 1.0 && (have.y - want.y).abs() < 1.0);
            let lost: Vec<&Part> = measured.iter().filter(|want| !there(want)).collect();
            assert!(measured.len() >= 40 && lost.is_empty(), "{state}: lines of the weeks not where the picture has them: {lost:#?}\nours: {lines:#?}");
            assert_eq!(weeks().count(), 35);
        });
    }

    /// The rows have the heights the prototype gives them, in a dozen states:
    /// one with another day window, with days in front near and far, looking
    /// back, and with windows rolled up. (`rows.json` is what it answered.) Where
    /// room is short, a row under a backdrop keeps a little more here, for one
    /// whole name; that is two points.
    #[test]
    fn the_rows_are_as_high_as_the_prototypes() {
        type Rows = Vec<(i32, i32, i32)>;
        #[derive(serde::Deserialize)]
        struct State {
            days: Rows,
            weeks: Rows,
        }
        let states: std::collections::BTreeMap<String, State> = serde_json::from_str(include_str!("rows.json")).unwrap();
        assert_eq!(states.len(), 12);
        in_the_faces(|measure, _| {
            for (name, State { days, weeks }) in &states {
                let front = |text: &str| name.strip_prefix(text).map(|day| day.parse::<i32>().unwrap());
                let mut view = View { front: front("front ").or(front("wide ")), back: front("back ").unwrap_or(0), ..View::default() };
                if name == "rolled" {
                    view.rolled = Rolled { tomorrow: true, weeks: true, ..Rolled::default() };
                }
                let demo = Demo::read(None, if name.starts_with("wide") { (360, 1320) } else { WINDOW });
                view.weeks_on = page_for(&demo.plan, &view);
                let load = demo.plan.load();
                let board = board(&input(&demo, &load, view, measure));
                let ours: Rows = board.days.iter().map(|row| (row.day, row.y, row.h + 3)).collect();
                let far: Rows = board.weeks.iter().map(|week| (week.cells[0].day, week.y, week.h)).collect();
                for (what, ours, theirs) in [("days", &ours, days), ("weeks", &far, weeks)] {
                    assert_eq!(ours.iter().map(|row| row.0).collect::<Vec<_>>(), theirs.iter().map(|row| row.0).collect::<Vec<_>>(), "{name}: the {what}");
                    for (row, there) in ours.iter().zip(theirs) {
                        let near = (row.1 - there.1).abs() <= 2 && (row.2 - there.2).abs() <= 2;
                        assert!(near, "{name}: {row:?} is {there:?} there");
                    }
                }
            }
        });
    }

    /// At rest: rows, lanes, names, lines, zones, weather and weeks stand
    /// where the picture `rest` has them.
    #[test]
    fn the_board_at_rest_is_the_picture() {
        check("rest", None);
    }

    /// With Monday in front: two lines an item, a row of its own hours, the
    /// day after it large, and the weeks shorter.
    #[test]
    fn the_board_with_a_day_in_front_is_the_picture() {
        check("front", Some(3));
    }

    /// The headline and the list beside it, too.
    /// Taking a block in hand and selecting a task: the column, its times, the
    /// distances, the plate, the numbered free stretches, the outline of `p`,
    /// the deadline and the week's cells are where the prototype has them.
    #[test]
    fn planning_by_hand_is_the_picture() {
        use super::desk::{Desk, Press, Scene};
        let demo = Demo::read(None, WINDOW);
        let load = demo.plan.load();
        let order = demo.ranked.clone();
        let scene = Scene { plan: &demo.plan, order: &order, parts: ALL };
        let task = |name: &str| demo.plan.tasks.iter().find(|task| task.name.contains(name)).map(|task| task.id);
        let right = [Press::Right; 3];
        for (state, front, selected, keys) in [("hand", Some(3), task("Algorithms exam"), &[Press::Key('p')][..]), ("between", Some(2), task("Review PR"), &[Press::Key('p'), right[0], right[1], right[2]]), ("task", None, task("home insurance"), &[])] {
            let mut desk = Desk::default();
            (desk.view.front, desk.selected) = (front, selected);
            for key in keys {
                desk.press(&scene, *key);
            }
            let acting = desk.acting(&scene, None);
            in_the_faces(|measure, _| {
                let input = Input { acting: &acting, ..input(&demo, &load, desk.shown(&demo.plan), measure) };
                let board = board(&input);
                let mut all: HashMap<&str, Vec<Part>> = HashMap::new();
                let mut put = |is, x: f32, y: f32, w: f32, h: f32, text: &str| all.entry(is).or_default().push(Part { x: LABEL as f32 + x, y: BOARD_TOP as f32 + y, w, h, text: text.into() });
                for row in &board.days {
                    let (y, h, scale) = (row.y as f32, row.h as f32, row.scale as f32);
                    for free in row.free.iter().filter(|_| state != "task") {
                        put("well", free.x as f32, y + scale, free.w as f32, h - scale, "");
                        for text in free.number.map(|n| n.to_string()).iter().chain(&free.text) {
                            put("well.b", free.x as f32, 0.0, 0.0, 0.0, text);
                        }
                    }
                    if let Some((x, w)) = row.preview {
                        put("pvw", x as f32, y + scale, w as f32, h - scale, "");
                    }
                    for plate in row.plates.iter().filter(|plate| plate.lit == Lit::Selected) {
                        put("dl.sel", plate.x as f32, y + plate.y as f32, plate.w as f32, plate.h as f32, &format!("{}{}", plate.severity.flatten().unwrap_or(0), plate.text));
                    }
                    let Some(held) = &row.held else { continue };
                    let (x, w) = (held.x as f32, held.w as f32);
                    put("gcol", x, y, w, h, "");
                    let words = held.words.as_ref().expect("the day in front has room for words");
                    put("gbar", x, y + h - 78.0, w, 21.0, "");
                    let detail: String = words.detail.iter().map(|(text, _)| text.as_str()).collect();
                    put("gcap", x, y + h - 53.0, 0.0, 39.0, &format!("{}{detail}", words.name));
                    for (x, w, text) in &words.around {
                        put("dimn", *x as f32, y + h - 73.0, *w as f32, 11.0, "");
                        put("dimn.b", *x as f32, 0.0, 0.0, 0.0, text);
                    }
                }
                for week in &board.weeks {
                    for (n, cell) in week.cells.iter().enumerate().filter(|(_, cell)| cell.frame == CellFrame::Selected) {
                        put("wc.sel", CELL * n as f32 + 2.0, week.y as f32, CELL - 3.0, week.h as f32 - 4.0, "");
                        let line = cell.lines.iter().find(|line| line.lit == Lit::Selected).expect("its own line");
                        assert!(line.text == cell.lines[0].text, "{state}: it comes first");
                        put("ln.sl", 0.0, 0.0, 0.0, 0.0, &line.text);
                    }
                }
                for is in ["well", "pvw", "dl.sel", "gcol", "gbar", "wc.sel", "dimn"] {
                    same(state, is, all.remove(is).unwrap_or_default(), 1.0, true);
                }
                // Of the words, that they are the same.
                for is in ["well.b", "gcap", "dimn.b", "ln.sl"] {
                    let said = |parts: Vec<Part>| {
                        let mut texts: Vec<String> = parts.into_iter().map(|part| part.text).collect();
                        texts.sort();
                        texts
                    };
                    assert_eq!(said(all.remove(is).unwrap_or_default()), said(expected(state, is)), "{state}: {is}");
                }
            });
        }
    }

    /// What is typed is on its day while it is typed, where the prototype has
    /// it: an event's hours with the distances around them, and a deadline.
    #[test]
    fn what_is_typed_is_the_picture() {
        use super::desk::{Desk, Press, Scene};
        let demo = Demo::read(None, WINDOW);
        let load = demo.plan.load();
        let scene = Scene { plan: &demo.plan, order: &demo.ranked, parts: ALL };
        for (state, line) in [("typedsun", "Swim sun 9-10"), ("typedtask", "Essay draft 3h by wed 12 !4")] {
            let mut desk = Desk::default();
            desk.press(&scene, Press::Key('n'));
            desk.typed(&demo.plan, line.into());
            let acting = desk.acting(&scene, None);
            in_the_faces(|measure, _| {
                let input = Input { acting: &acting, ..input(&demo, &load, desk.shown(&demo.plan), measure) };
                let board = board(&input);
                let mut all: HashMap<&str, Vec<Part>> = HashMap::new();
                let mut put = |is, x: f32, y: f32, w: f32, h: f32, text: &str| all.entry(is).or_default().push(Part { x: LABEL as f32 + x, y: BOARD_TOP as f32 + y, w, h, text: text.into() });
                let wide = |text: &str, size, strong| measure(text, size, strong);
                for row in &board.days {
                    let (y, h) = (row.y as f32, row.h as f32);
                    if let Some(held) = &row.held {
                        assert!(held.typed && row.in_front);
                        let (x, w) = (held.x as f32, held.w as f32);
                        put("gcol", x, y, w, h, "");
                        let words = held.words.as_ref().expect("the day in front has room for words");
                        put("gbar", x, y + h - 78.0, w, 21.0, "");
                        let text: String = words.detail.iter().map(|(text, _)| text.as_str()).collect();
                        put("gcap", x, y + h - 53.0, 0.0, 39.0, &format!("{}{text}", words.name));
                        let [start, end] = &words.times;
                        put("gflag", x - wide(start, 11.0, true) - 10.0, y + row.scale as f32, wide(start, 11.0, true) + 10.0, 15.0, start);
                        put("gflag", x + w, y + row.scale as f32, wide(end, 11.0, true) + 10.0, 15.0, end);
                        for (x, w, _) in &words.around {
                            put("dimn", *x as f32, y + h - 73.0, *w as f32, 11.0, "");
                        }
                        assert!(row.free.iter().all(|free| free.text.is_none() || free.x + free.w <= held.x || free.x >= held.x + held.w), "nothing is said under it");
                    }
                    if let Some(typed) = &row.typed {
                        assert!(row.in_front && typed.more.is_empty() && !typed.ends);
                        put("gcap", typed.x as f32, y + typed.y as f32, 0.0, 24.0, &typed.name);
                    }
                }
                for is in ["gcol", "gbar", "gcap", "gflag", "dimn"] {
                    // A plate is as wide as its words are painted.
                    same(state, is, all.remove(is).unwrap_or_default(), 1.0, is != "gcap");
                }
            });
        }
    }

    /// A search leaves what it has found as it was and lets the rest step
    /// back, on the rows and in the weeks.
    #[test]
    fn a_search_shows_what_it_has_found() {
        let demo = Demo::read(None, WINDOW);
        let load = demo.plan.load();
        let acting = Acting { finds: vec!["exam".into()], ..Acting::default() };
        in_the_faces(|measure, _| {
            let board = board(&Input { acting: &acting, ..input(&demo, &load, View::default(), measure) });
            let lines: Vec<&CellLine> = board.weeks.iter().flat_map(|week| &week.cells).flat_map(|cell| &cell.lines).collect();
            let found: Vec<&str> = lines.iter().filter(|line| line.lit == Lit::Found).map(|line| line.text.as_str()).collect();
            assert_eq!(found, ["■ Study for Algorithms exam 3h", "■ Study for Algorithms exam 3h", "★ 09:00 Exam: Algorithms", "▲ Study for Algorithms exam", "▲ Study for Statistics exam", "12:00 Exam: Statistics ?"]);
            assert!(lines.iter().all(|line| matches!(line.lit, Lit::Found | Lit::Faint)));
            for row in &board.days {
                assert!(row.bars.iter().all(|bar| bar.lit == Lit::Faint) && row.plates.iter().all(|plate| plate.lit == Lit::Faint) && row.pins.iter().all(|pin| pin.lit == Lit::Faint));
            }
        });
        // The list: tasks on two lines, then the events, each once.
        let found = line::find(&demo.plan, &demo.ranked, &acting.finds);
        assert_eq!(found.said(), "2 tasks · 2 events");
        let rows = found_list(&demo.plan, &found, None);
        let names: Vec<String> = rows.iter().map(|row| match row {
            ListRow::Task(task) => format!("{} · {}", task.name, task.due),
            ListRow::Event(event) => format!("{} · {}", event.title, event.when),
            ListRow::Heading(..) => unreachable!("no groups"),
        }).collect();
        assert_eq!(names, ["★ Study for Algorithms exam · Thu 14 Jan 09:00", "★ Study for Statistics exam · Tue 19 Jan 12:00", "Exam: Algorithms · Thu 14 Jan 09:00", "Exam: Statistics · Tue 19 Jan 12:00"]);
        assert_eq!(rows.iter().map(ListRow::height).collect::<Vec<_>>(), [TALL_ROW, TALL_ROW, SHORT_ROW, SHORT_ROW]);
    }

    #[test]
    fn next_up_and_the_task_list_are_the_pictures() {
        in_the_faces(|measure, _| {
            let demo = Demo::read(None, WINDOW);
            let (large, small) = (&expected("rest", "#free")[0], &expected("rest", "#next")[0]);
            let headline = headline(&demo.plan, large.w, measure);
            assert_eq!((&headline.large, &headline.small), (&large.text, &small.text));
            assert_eq!((headline.large_size, headline.small_size), (34.0, 18.0));
            // The list, from its top at 307; the page shows what fits in 640.
            let mut y = 307.0;
            let (mut headings, mut tasks) = (Vec::new(), Vec::new());
            for row in task_list(&demo.plan, &demo.ranked, Some(&demo.plan.load())) {
                match &row {
                    ListRow::Heading(group, n) => headings.push(Part { x: 1458.0, y, w: 457.0, h: HEADING, text: format!("{}{n}", group.name()) }),
                    ListRow::Task(task) => {
                        let severity = task.severity.map_or(String::new(), |severity| severity.to_string());
                        let words = if task.tall { format!("{}{}{}", task.planned.as_deref().unwrap_or(""), task.left, task.due) } else { format!("{}{}", task.due, task.amount) };
                        tasks.push(Part { x: 1458.0, y, w: 457.0, h: row.height(), text: format!("{severity}{}{words}", task.name) });
                    }
                    ListRow::Event(_) => unreachable!("only a search finds events"),
                }
                y += row.height();
            }
            let shown = |parts: Vec<Part>| parts.into_iter().filter(|part| part.y < 947.0).collect::<Vec<_>>();
            same("rest", ".tg", shown(headings), 0.5, true);
            same("rest", ".t", shown(tasks), 0.5, true);
        });
    }

    /// Even figures: every one takes the same room, and the others are where
    /// the face has them.
    #[test]
    fn figures_are_as_wide_as_each_other() {
        use crate::skin::console::{WORD, set, strong, width, words};
        let ctx = egui::Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        for frame in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                if frame == 0 {
                    return;
                }
                let wide = |text: &str, set| width(ui.painter(), text, set);
                for (set, all) in [(words(20.0), 9.9), (strong(20.0), 10.14)] {
                    for figure in '0'..='9' {
                        assert!((wide(&figure.to_string(), set) - all).abs() < 0.02, "{figure} in {}: {}", set.face, wide(&figure.to_string(), set));
                    }
                    assert!((wide("11:11", set) - wide("08:45", set)).abs() < 0.05);
                    assert!((wide("a17b", set) - wide("a", set) - wide("b", set) - 2.0 * all).abs() < 0.05);
                }
                assert_eq!(wide("Haircut", words(11.0)), wide("Haircut", set(WORD, 11.0)));
                assert!(wide("11:11", words(11.0)) > wide("11:11", set(WORD, 11.0)) + 5.0);
            });
        }
    }
}

/// An empty board on Friday 18 December, with these events of one's own.
fn with_events(now: i32, window: (i32, i32), events: &[(i32, i32, i32, &str)]) -> Demo {
    let mut demo = crowded(0, 0, now);
    demo.plan.settings.window = window;
    demo.plan.events = events.iter().zip(1..).map(|(&(day, start, end, title), id)| plan::Event::new(EventId::Item(id), day, start, end, title, 0)).collect();
    demo.plan.index();
    demo
}

fn laid(demo: &Demo, view: View, acting: &Acting) -> Board {
    let load = demo.plan.load();
    board(&Input { plan: &demo.plan, view, parts: ALL, load: Some(&load), weather: [&[], &[]], measure: &roughly, acting })
}

fn row_of(board: &Board, day: i32) -> &DayRow {
    board.days.iter().find(|row| row.day == day).unwrap()
}

/// An event without a length, as the app's older dialogs make them, takes no
/// time. But it begins, so it is announced; and it is on the board whenever
/// that is.
#[test]
fn a_moment_is_announced_and_never_lost() {
    let dentist = [(0, 840, 840, "Dentist"), (0, 900, 960, "Call")];
    let said = |now: i32, events: &[(i32, i32, i32, &str)]| {
        let demo = with_events(now, WINDOW, events);
        let Headline { large, small, .. } = headline(&demo.plan, 607.0, &roughly);
        (large, small, cues(&demo.plan))
    };
    let is = |large: &str, small: &str, soon: bool, begins: bool| (large.to_string(), small.to_string(), Cues { soon, begins, ended: false });
    assert_eq!(said(600, &dentist), is("Free until 14:00", "4h · then Dentist", false, false));
    assert_eq!(said(837, &dentist), is("In 3 min: Dentist", "at 14:00", true, false));
    assert_eq!(said(840, &dentist), is("Now: Dentist", "at 14:00 · then free until 15:00, then Call", false, true));
    assert_eq!(said(841, &dentist), is("Free until 15:00", "59m · then Call", false, false));
    assert_eq!(said(840, &dentist[..1]).1, "at 14:00 · nothing more today");
    assert_eq!(said(840, &[(0, 840, 840, "Dentist"), (0, 843, 900, "Call")]).1, "now Dentist");
    // With something that lasts, that is what goes on.
    assert_eq!(said(840, &[(0, 840, 840, "Dentist"), (0, 840, 900, "Call")]).0, "Now: Dentist");
    assert_eq!(said(841, &[(0, 840, 840, "Dentist"), (0, 840, 900, "Call")]).0, "Now: Call");

    let demo = with_events(600, (360, 1320), &[(0, 315, 315, "early"), (0, 360, 360, "first"), (0, 1320, 1320, "last"), (0, 1350, 1350, "late"), (1, 300, 330, "early, too")]);
    let board = laid(&demo, View::default(), &IDLE);
    let texts = |asides: &[Aside]| asides.iter().map(|aside| aside.text.clone()).collect::<Vec<_>>();
    let today = row_of(&board, 0);
    assert_eq!((texts(&today.label.before), texts(&today.later)), (vec!["05:15 early".to_string()], vec!["22:00 last".to_string(), "22:30 late".into()]));
    assert_eq!(today.bars.iter().map(|bar| bar.name.as_str()).collect::<Vec<_>>(), ["06:00 first"]);
}

/// What comes three times counts as a routine where room is short; but only
/// what is in view, not the same name once in half a year.
#[test]
fn a_title_repeats_only_in_view() {
    let cell = |days: &[i32], weeks_on: i32| {
        let events: Vec<_> = days.iter().map(|day| (*day, 840, 870, "Dentist")).collect();
        let demo = with_events(600, WINDOW, &events);
        let board = laid(&demo, View { weeks_on, ..View::default() }, &IDLE);
        let cell = board.weeks.iter().flat_map(|week| &week.cells).find(|cell| cell.day == days[0]).unwrap();
        cell.lines.iter().map(|line| line.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(cell(&[20, 200, 400], 0), ["14:00 Dentist"]);
    assert_eq!(cell(&[20, 27, 34], 0), ["1 routine"]);
    // The third is five weeks on, which is in view when they are paged.
    assert_eq!(cell(&[20, 27, 48], 0), ["14:00 Dentist"]);
    assert_eq!(cell(&[20, 27, 48], 1), ["1 routine"]);
}

/// At night "the next two days are free" is about two days.
#[test]
fn the_night_knows_the_day_after_tomorrow() {
    let said = |now: i32, events: &[(i32, i32, i32, &str)]| {
        let Headline { large, small, .. } = headline(&with_events(now, WINDOW, events).plan, 607.0, &roughly);
        (large, small)
    };
    let nothing = |small: &str| ("Nothing planned tomorrow".to_string(), small.to_string());
    assert_eq!(said(1380, &[]), nothing("the next two days are free"));
    assert_eq!(said(1380, &[(2, 480, 600, "Exam")]), nothing("next Sun 08:00 Exam"));
    assert_eq!(said(1380, &[(3, 480, 600, "Exam")]), nothing("the next two days are free"));
    // After midnight the two days are today and tomorrow.
    assert_eq!(said(30, &[(2, 480, 600, "Exam")]), nothing("the next two days are free"));
}

/// An hour of the next day is written as that day has it.
#[test]
fn no_day_has_more_than_24_hours() {
    let mut demo = with_events(600, (480, 1380), &[(0, 1200, 1560, "Night out"), (0, 1260, 1500, "Party"), (3, 0, 2040, "Cabin")]);
    demo.plan.events[0].backdrop = true;
    demo.plan.events[2].backdrop = true;
    let board = laid(&demo, View { front: Some(3), ..View::default() }, &IDLE);
    let (today, cabin) = (row_of(&board, 0), row_of(&board, 3));
    assert_eq!(today.backdrops[0].text, "20:00–02:00 Night out");
    assert_eq!(today.later.iter().map(|aside| aside.text.as_str()).collect::<Vec<_>>().first(), Some(&"→ 01:00"));
    assert_eq!(cabin.backdrops[0].text, "00:00–10:00 Cabin");
    // One that is on before the first hour is named where the hours begin.
    let mut demo = with_events(330, WINDOW, &[(0, 300, 1200, "Fair")]);
    demo.plan.events[0].backdrop = true;
    let board = laid(&demo, View::default(), &IDLE);
    assert_eq!(row_of(&board, 0).backdrops[0].words, Some(8));
}

/// The selected task's deadline is lit also where it shares a plate that
/// another leads, and so is one of a calendar that the inbox asks about.
#[test]
fn a_shared_deadline_is_lit() {
    let mut demo = with_events(600, WINDOW, &[]);
    for (id, severity) in [(1, 5), (2, 2)] {
        let mut task = Task::new(id, format!("task {id}"));
        (task.severity, task.due) = (Some(severity), Some((3, 960)));
        demo.plan.tasks.push(task);
    }
    demo.plan.arrivals.push(plan::Arrival { id: EventId::Feed(9), title: "Quiz closes".into(), calendar: 1, due: (4, 720) });
    demo.plan.index();
    let lit = |acting: &Acting, day: i32| {
        let board = laid(&demo, View::default(), acting);
        let row = row_of(&board, day);
        (row.plates.iter().map(|plate| plate.lit).collect::<Vec<_>>(), row.pins[0].lit)
    };
    assert_eq!(lit(&IDLE, 3), (vec![Lit::No], Lit::No));
    assert_eq!(lit(&Acting { selected: Some(2), ..Acting::default() }, 3), (vec![Lit::Selected], Lit::Selected));
    assert_eq!(lit(&Acting { sorted: vec![EventId::Feed(9)], ..Acting::default() }, 4), (vec![Lit::Asked], Lit::Asked));
}

/// Blocks that lie on each other take their time once: the bar on the label
/// stays within itself.
#[test]
fn the_labels_bar_starts_at_its_start() {
    let mut demo = with_events(480, WINDOW, &[]);
    demo.plan.tasks.push(Task::new(1, "essay"));
    demo.plan.blocks = vec![plan::Block::new(1, 1, 0, 600, 720), plan::Block::new(2, 1, 0, 600, 720)];
    demo.plan.index();
    let board = laid(&demo, View::default(), &IDLE);
    assert_eq!(row_of(&board, 0).label.meter[..2], [0.0, 120.0 / 960.0]);
}

/// A day that is further ahead than the weeks can be paged is not in front:
/// the board stays as it is.
#[test]
fn a_day_out_of_reach_is_not_in_front() {
    let demo = with_events(600, WINDOW, &[]);
    let far = last_day(&demo.plan);
    let heights = |front: Option<i32>| {
        let mut view = View { front, ..View::default() };
        view.weeks_on = page_for(&demo.plan, &view);
        let board = laid(&demo, view, &IDLE);
        check_rows(&board, &format!("{front:?}"));
        (board.days.iter().map(|row| row.h).collect::<Vec<_>>(), board.days.iter().any(|row| row.in_front))
    };
    assert!(heights(Some(far)).1);
    assert_eq!(heights(Some(far + 1)), heights(None));
}

/// Rounding does not cost a line: today and tomorrow keep theirs for what lies
/// before the hours on boards of every fullness, while a later row has a point
/// to spare.
#[test]
fn rounding_costs_no_line() {
    let readings: Vec<Reading> = (4..12).map(|n| Reading { hour: 2 * n, degrees: 1, sky: "cloud" }).collect();
    let mut close = 0;
    for extra in 0..80 {
        for early in 1..4 {
            let mut events: Vec<_> = (0..early).flat_map(|n| [(0, 420 + n, 465, "Swim"), (1, 435 + n, 465, "Dentist")]).collect();
            events.extend((0..extra).map(|n| (2 + n % 9, 600 + 60 * (n / 9) + 10 * (n % 2), 660 + 60 * (n / 9), "Meeting")));
            let demo = with_events(540, WINDOW, &events);
            let board = board(&Input { plan: &demo.plan, view: View::default(), parts: ALL, load: None, weather: [&readings, &readings], measure: &roughly, acting: &IDLE });
            let about = format!("{extra} more, {early} early");
            check_rows(&board, &about);
            for day in [0, 1] {
                let row = row_of(&board, day);
                let needs = row.label.line(false, early as usize) + 1;
                close += usize::from(row.h == needs);
                assert!(row.label.before.len() == early as usize || row.h < needs - 1, "{about}: day {day} is {} high and needs {needs}", row.h);
            }
        }
    }
    assert!(close > 0, "some come down to exactly what they need");
}

/// What is listed beside the hours, on a day's label or in the cap after them,
/// is found by the pointer and can be picked; a deadline's plate is not open
/// time, and a backdrop's words are its own also past its end.
#[test]
fn what_lies_beside_the_hours_can_be_picked() {
    use desk::{Desk, Hit, Scene};
    let mut demo = with_events(600, (480, 1380), &[(0, 420, 450, "Dentist"), (0, 1400, 1430, "Late film"), (0, 900, 915, "Open day of the harbour"), (3, 420, 450, "Bakery")]);
    demo.plan.events[2].backdrop = true;
    let mut task = Task::new(1, "essay");
    (task.estimate, task.due) = (Some(60), Some((0, 1200)));
    demo.plan.tasks.push(task);
    demo.plan.index();
    let acting = Acting { selected: Some(1), ..Acting::default() };
    let board = laid(&demo, View::default(), &acting);
    let scale = Scale::new((480, 1380));
    let today = row_of(&board, 0);
    let at = |x: i32, y: i32| hit::hit(&board, &scale, x as f32, (BOARD_TOP + today.y + y) as f32);
    let id = |n: u64| EventId::Item(n);
    assert_eq!(at(60, today.label.line(false, 0) + 6), Some(Hit::Listed { id: id(1), day: 0, compact: false }));
    assert_eq!(at(60, 20), Some(Hit::Day(0)));
    assert_eq!(at(LABEL + scale.width + 40, cap_line(0) + 6), Some(Hit::Listed { id: id(2), day: 0, compact: false }));
    assert_eq!(at(LABEL + scale.width + 40, cap_line(1) + 6), Some(Hit::Day(0)));
    let backdrop = &today.backdrops[0];
    assert!(backdrop.reach.1 > backdrop.x + backdrop.w + 40, "{backdrop:?}");
    assert!(matches!(at(LABEL + backdrop.reach.1 - 10, backdrop.y + 7), Some(Hit::Event { id: found, .. }) if found == id(3)));
    let plate = &today.plates[0];
    assert!(matches!(at(LABEL + plate.x + 20, plate.y + 8), Some(Hit::Open { free: None, .. })), "{plate:?}");
    assert!(matches!(at(LABEL + plate.x + 20, plate.y + 30), Some(Hit::Open { free: Some(_), .. })));

    let scene = Scene { plan: &demo.plan, order: &[1], parts: ALL };
    let mut desk = Desk::default();
    desk.click(&scene, Hit::Listed { id: id(1), day: 0, compact: false });
    assert_eq!((desk.picked, desk.view.front), (Some(Item::Event(id(1))), None));
    // On a small row a click brings the day to the front, wherever it is.
    let bakery = row_of(&board, 3);
    let listed = hit::hit(&board, &scale, 60.0, (BOARD_TOP + bakery.y + bakery.label.line(true, 0) + 6) as f32).unwrap();
    assert_eq!(listed, Hit::Listed { id: id(4), day: 3, compact: true });
    let mut desk = Desk::default();
    desk.click(&scene, listed);
    assert_eq!((desk.picked, desk.view.front), (None, Some(3)));
}

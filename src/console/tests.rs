use super::demo::Demo;
use super::*;

/// Everything a real board gets to show only later is there on the pictures.
const ALL: Parts = Parts { kinds: true, quiet: true, follow_up: true };

/// Words as wide as Barlow Semi Condensed sets them on average, for tests
/// that need no exact widths and no window's fonts.
fn roughly(text: &str, size: f32, semibold: bool) -> f32 {
    text.chars().count() as f32 * size * if semibold { 0.46 } else { 0.45 }
}

fn input<'a>(demo: &'a Demo, load: &'a plan::Load, view: View, measure: Measure<'a>) -> Input<'a> {
    Input { plan: &demo.plan, view, parts: ALL, load: Some(load), weather: [&demo.weather[0], &demo.weather[1]], measure }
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

/// The rows fill the board to the point whatever is on it and whatever is in
/// front: at rest, with each day in front, looking back, paged, rolled up.
#[test]
fn the_rows_fill_the_board() {
    let demo = Demo::read(None);
    let load = demo.plan.load();
    let mut views = vec![View::default(), View { back: 3, ..View::default() }, View { weeks_on: 5, ..View::default() }];
    views.extend((0..45).map(|front| View { front: Some(front), ..View::default() }));
    views.push(View { tomorrow_rolled: true, days_rolled: true, weeks_rolled: true, ..View::default() });
    views.push(View { front: Some(4), days_rolled: true, back: 2, ..View::default() });
    for mut view in views {
        view.weeks_on = page_for(&demo.plan, &view);
        let board = board(&input(&demo, &load, view, &roughly));
        let last = board.windows.last().unwrap();
        assert_eq!(last.y + last.h, BOARD, "{view:?}");
        for pair in board.windows.windows(2) {
            assert_eq!(pair[0].y + pair[0].h + GAP, pair[1].y, "{view:?}");
        }
        let mut rows: Vec<(i32, i32)> = board.days.iter().map(|row| (row.y, row.h + 3)).chain(board.weeks.iter().map(|row| (row.y, row.h))).collect();
        rows.sort_unstable();
        for window in &board.windows {
            let inside: Vec<_> = rows.iter().filter(|(y, _)| (window.y..window.y + window.h).contains(y)).collect();
            let sum: i32 = inside.iter().map(|(_, h)| h).sum();
            assert_eq!(sum, window.h - STRIP - FOOT, "{view:?}: {:?} is full", window.window);
            assert_eq!(window.rolled, inside.is_empty(), "{view:?}: {:?}", window.window);
        }
        if let Some(front) = view.front {
            assert!(board.days.iter().any(|row| row.day == front && row.in_front), "{view:?}: it is there");
        }
    }
}

/// No two names on a row overlap, and none is cut: each is as wide as its
/// words. On the demo board, with every day in front in turn.
#[test]
fn no_two_names_overlap() {
    let demo = Demo::read(None);
    let load = demo.plan.load();
    for front in std::iter::once(None).chain((0..45).map(Some)) {
        let mut view = View { front, ..View::default() };
        view.weeks_on = page_for(&demo.plan, &view);
        check_names(&board(&input(&demo, &load, view, &roughly)), &roughly);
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
            assert!(bar.name_w as f32 >= words + 20.0, "day {}: {:?} has {} points and needs {words}", row.day, bar.name, bar.name_w);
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
    let demo = Demo::read(None);
    let page = |front: i32, weeks_on: i32| page_for(&demo.plan, &View { front: Some(front), weeks_on, ..View::default() });
    assert_eq!((page(3, 0), page(10, 0), page(44, 0)), (0, 0, 0), "in view already");
    assert_eq!(page(45, 0), 4, "the sixth week, the fifth before it");
    assert_eq!(page(10, 9), 0, "and back");
    assert_eq!(page_for(&demo.plan, &View { weeks_on: 7, ..View::default() }), 7);
}

/// The task list's groups and the words of its rows, on the demo board.
#[test]
fn the_task_list_says_what_is_left() {
    let demo = Demo::read(None);
    let rows = task_list(&demo.plan, &demo.ranked);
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

/// Each case of the headline, by the minute.
#[test]
fn next_up_says_one_thing_large_and_one_under_it() {
    let said = |date: &str, room: f32| {
        let demo = Demo::read(Some(chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M").unwrap()));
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
    let note = |date: &str| day_note(&Demo::read(Some(chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M").unwrap())).plan);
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

    /// Runs `f` with words measured in the fonts they are drawn in.
    fn in_the_faces(f: impl Fn(Measure)) {
        let ctx = egui::Context::default();
        crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
        // The fonts are there from the second frame on.
        for frame in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                if frame == 1 {
                    f(&|text, size, semibold| crate::skin::console::words_width(ui.painter(), text, size, semibold));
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
        in_the_faces(|measure| {
            let demo = Demo::read(None);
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
                assert!(bar.plate_width(measure) <= bar.name_w as f32, "{state}: {text:?} keeps to its place");
                // The page sets every digit as wide as a 0, but not on a second
                // line; the app's text cannot, and is a little narrower.
                let even = bar.plate_width(&|text, size, semibold| {
                    if bar.second.as_deref() == Some(text) { measure(text, size, semibold) } else { width(measure, text, size, semibold) }
                });
                Part { w: even, ..part(left + bar.name_x, top + row.y + bar.name_y, 0, bar.name_h, text) }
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
            let more: Vec<Part> = days().filter(|row| row.more > 0).map(|row| part(0, top + row.y + row.scale + 2, 0, 0, format!("+{} more", row.more))).collect();
            let hidden: Vec<(f32, String)> = expected(state, ".hid").into_iter().map(|e| (e.y, e.text)).collect();
            assert_eq!(more.into_iter().map(|e| (e.y, e.text)).collect::<Vec<_>>(), hidden, "{state}: names without room");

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
    #[test]
    fn next_up_and_the_task_list_are_the_pictures() {
        in_the_faces(|measure| {
            let demo = Demo::read(None);
            let (large, small) = (&expected("rest", "#free")[0], &expected("rest", "#next")[0]);
            let headline = headline(&demo.plan, large.w, measure);
            assert_eq!((&headline.large, &headline.small), (&large.text, &small.text));
            assert_eq!((headline.large_size, headline.small_size), (34.0, 18.0));
            // The list, from its top at 307; the page shows what fits in 640.
            let mut y = 307.0;
            let (mut headings, mut tasks) = (Vec::new(), Vec::new());
            for row in task_list(&demo.plan, &demo.ranked) {
                match &row {
                    ListRow::Heading(group, n) => headings.push(Part { x: 1458.0, y, w: 457.0, h: HEADING, text: format!("{}{n}", group.name()) }),
                    ListRow::Task(task) => {
                        let severity = task.severity.map_or(String::new(), |severity| severity.to_string());
                        let words = if task.tall { format!("{}{}{}", task.planned.as_deref().unwrap_or(""), task.left, task.due) } else { format!("{}{}", task.due, task.amount) };
                        tasks.push(Part { x: 1458.0, y, w: 457.0, h: row.height(), text: format!("{severity}{}{words}", task.name) });
                    }
                }
                y += row.height();
            }
            let shown = |parts: Vec<Part>| parts.into_iter().filter(|part| part.y < 947.0).collect::<Vec<_>>();
            same("rest", ".tg", shown(headings), 0.5, true);
            same("rest", ".t", shown(tasks), 0.5, true);
        });
    }
}

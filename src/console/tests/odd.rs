//! Boards nobody would want: odd names, times and lengths, and far too much of
//! everything, gathered as the real board is. Whatever is on it, a row keeps to
//! its place, no name lies on another, and what has no room is counted.

use super::*;
use crate::console::gather::{self, Sources};
use crate::console::marks::Marks;
use crate::plan::{Horizon, Night};
use crate::subscriptions::{FeedFilters, Overlay, OverlayEvent, Subscription};
use crate::tasks::{Active, Recurrence, Session};
use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone};

/// The same numbers in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
}

fn name(dice: &mut Dice) -> String {
    const NAMES: [&str; 18] = ["Report", "Lecture: Algorithms", "a", "", " ", "line\nbreak", "tab\there", "★ star", "⇄ moved?", "👩‍👩‍👧‍👦 family 🏳️‍🌈", "עברית עם מספרים 123", "\u{200b}", "\u{202e}reversed", "ﷺ", "%s {} \\ /", "Quiz 1 closes", "by 24:00", "ABC-D1234, Navigation, spring 12.1.-28.4. - Lecture - Group 1 - Dome A1"];
    match dice.below(24) {
        0 => "x".repeat(600),
        1 => "A name that goes on and on ".repeat(30),
        2 => "とても長い名前".repeat(20),
        n if n < 10 => format!("{} {}", dice.one(&NAMES), dice.below(1000)),
        _ => dice.one(&NAMES).into(),
    }
}

/// A day from today, mostly one in view.
fn day(dice: &mut Dice) -> i32 {
    if dice.below(6) == 0 { dice.one(&[-400, -61, -60, 45, 46, 100, 364, 400, 3000]) } else { dice.below(20) as i32 - 3 }
}

fn minute(dice: &mut Dice) -> i32 {
    if dice.below(3) == 0 { dice.below(1440) as i32 } else { dice.one(&[0, 1, 7, 60, 299, 300, 480, 540, 600, 720, 793, 795, 1200, 1320, 1425, 1439]) }
}

fn length(dice: &mut Dice) -> i32 {
    dice.one(&[0, 1, 5, 15, 15, 30, 45, 60, 60, 90, 120, 240, 600, 1439, 1440])
}

struct Odd {
    plan: Plan,
    ranked: Vec<u64>,
    weather: [Vec<Reading>; 2],
}

/// Board number `seed`: every third is so full that its rows cannot have what
/// they need.
fn odd(seed: u64) -> Odd {
    let dice = &mut Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let now: NaiveDateTime = dice.one(&["2026-12-18T13:13:00", "2026-12-21T00:00:00", "2026-12-31T23:30:00", "2027-01-05T03:10:00", "2027-03-28T18:45:00", "2028-02-29T07:59:00"]).parse().unwrap();
    // A time that the clocks skip is an hour later.
    let local = |time: NaiveDateTime| -> DateTime<Local> { [time, time + Duration::hours(1)].iter().find_map(|time| Local.from_local_datetime(time).earliest()).unwrap() };
    let at = |day: i32, minute: i32| local(now.date().and_hms_opt(0, 0, 0).unwrap() + Duration::minutes(i64::from(day) * 1440 + i64::from(minute)));
    let (few, many) = if seed.is_multiple_of(3) { (60, 900) } else { (dice.one(&[1, 5, 30]), dice.one(&[1, 40, 150])) };

    let mut items = Vec::new();
    for id in 0..dice.below(few) as u64 {
        let mut item = Active { id, importance: dice.one(&[None, Some(0), Some(2), Some(4)]), time_importance: dice.one(&[None, Some(0), Some(3)]), name: name(dice), created: at(-5, 540), deadline: None, is_event: false, sessions: Vec::new(), planned_start: None, duration_minutes: None, recurrence: None };
        let (on, start, long) = (day(dice), minute(dice), length(dice) as u32);
        match dice.below(9) {
            0 => item.recurrence = Some(Recurrence { days: dice.one(&[0, 1, 31, 127]), anchor: now.date(), start_minutes: start, minutes: long }),
            1..4 => (item.is_event, item.deadline, item.duration_minutes) = (true, Some(at(on, start)), dice.one(&[None, Some(long)])),
            _ => {
                item.deadline = dice.one(&[None, Some(at(on, start))]);
                item.duration_minutes = dice.one(&[None, Some(long)]);
                item.sessions = (0..dice.one(&[0, 0, 1, 1, 2, 9])).map(|_| Session { start: at(day(dice), minute(dice)), minutes: length(dice) as u32 }).collect();
            }
        }
        items.push(item);
    }
    let subscriptions: Vec<Subscription> = (0..dice.one(&[0, 1, 3, 14])).map(|id| Subscription { id, name: name(dice), url: String::new(), color: [(40 * id % 256) as u8, 90, 200, 255], enabled: true }).collect();
    let mut events = Vec::new();
    for _ in 0..if subscriptions.is_empty() { 0 } else { dice.below(many) } {
        let (from, all_day) = (day(dice), dice.below(7) == 0);
        let start = if all_day { 0 } else { minute(dice) };
        let event = OverlayEvent { subscription: dice.below(subscriptions.len()) as u64, day: now.date(), start, end: if all_day { 1440 } else { (start + length(dice)).min(1440) }, all_day, free: dice.below(10) == 0, summary: name(dice), location: dice.one(&["", "Room 1", "Dome ".repeat(80).as_str()]).into(), description: String::new() };
        events.extend((from..=from + if all_day { dice.one(&[0, 0, 4]) } else { 0 }).map(|day| OverlayEvent { day: now.date() + Duration::days(i64::from(day)), ..event.clone() }));
    }

    let kinds = [DayType::Free, DayType::Remote, DayType::Office, DayType::Off];
    let settings = plan::Settings { window: dice.one(&[(480, 1440), (0, 1440), (240, 1080), (360, 1320), (720, 1080)]), week: std::array::from_fn(|_| dice.one(&kinds)), limit: dice.one(&[60, 420, 1440]), quiet: dice.one(&[0, 180, 480]), night: Night { on: true, from: 1320, to: 420 }, ..plan::Settings::default() };
    let (overlay, filters, marks) = (Overlay { events, ..Overlay::default() }, FeedFilters::default(), Marks::default());
    let since = subscriptions.iter().filter(|_| dice.below(2) == 0).map(|subscription| (subscription.id, at(-2, 600))).collect();
    let sources = Sources { items: &items, archive: &[], overlay: &overlay, subscriptions: &subscriptions, filters: &filters, marks: &marks, since: &since, now: local(now) };
    let plan = gather::plan(&sources, settings, 14 + 35 + 15).plan;
    let readings = |every: i32| -> Vec<Reading> { (0..24 / every).map(|n| Reading { hour: n * every, degrees: -8, sky: "drizzle" }).collect() };
    let weather = if dice.below(2) == 0 { [readings(2), readings(2)] } else { [Vec::new(), Vec::new()] };
    let mut ranked: Vec<u64> = plan.tasks.iter().map(|task| task.id).collect();
    ranked.sort_by_key(|id| plan.task(*id).map(|task| (task.due.is_none(), task.due, task.horizon == Horizon::Whenever)));
    Odd { plan, ranked, weather }
}

/// The board at rest, with a near and a far day in front, and looking back.
fn views(plan: &Plan) -> Vec<View> {
    let fronts = [None, Some(0), Some(1), Some(4), Some(plan.last_row() + 3), Some(plan.last_row() + 33)];
    let mut views: Vec<View> = fronts.iter().flat_map(|front| [0, 2].map(|back| View { front: *front, back, ..View::default() })).collect();
    views.push(View { rolled: Rolled { days_after: true, weeks: true, ..Rolled::default() }, ..View::default() });
    for view in &mut views {
        view.weeks_on = page_for(plan, view);
    }
    views
}

/// Everything on a row is inside it, and the count of what is not there lies
/// on no name.
fn check_day(row: &DayRow, scale: &Scale, about: &str) {
    let about = format!("{about}, day {} ({} high)", row.day, row.h);
    assert!(row.h >= 21, "{about}");
    let compact = row.mode == Mode::Compact;
    let lowest = |what: &str, bottom: Option<i32>| assert!(bottom.is_none_or(|bottom| bottom <= row.h), "{about}: {what} reaches down to {bottom:?}");
    lowest("a name", row.bars.iter().map(|bar| bar.name_y + bar.name_h).max());
    lowest("a deadline", row.plates.iter().map(|plate| plate.y + plate.h).max());
    lowest("a band", row.bands.iter().map(|band| band.y + 15).chain(row.backdrops.iter().map(|backdrop| backdrop.y + 15)).max());
    lowest("what comes later", Some(row.later.len() as i32 * 15 + 2).filter(|_| !row.later.is_empty()));
    if row.day >= 0 && !row.label.before.is_empty() {
        let first = if compact { 17 + 14 * i32::from(row.label.all_day.is_some()) } else { 73 };
        lowest("the label", Some(first + 15 * row.label.before.len() as i32 - 1));
    }
    for (x, w) in row.bars.iter().map(|bar| (bar.name_x, bar.name_w)).chain(row.plates.iter().map(|plate| (plate.x, plate.w))) {
        assert!(x >= 0 && x + w <= scale.width, "{about}: a name from {x}, {w} wide");
    }

    let Some(more) = row.more else { return };
    assert!(more.x >= 0 && more.x + more.w <= scale.width, "{about}: {more:?}");
    let (top, bottom) = (row.scale + 2, row.scale + 18);
    let names = row.bars.iter().map(|bar| (bar.name_x, bar.name_w, bar.y, bar.name_y + bar.name_h)).chain(row.plates.iter().map(|plate| (plate.x, plate.w, plate.y, plate.y + plate.h)));
    for (x, w, from, to) in names.filter(|(_, _, from, to)| *from < bottom && *to > top) {
        assert!(more.x + more.w <= x || more.x >= x + w, "{about}: the count at {more:?} lies on the name from {x} to {}, {from} to {to} down", x + w);
    }
    if let Some((now, (_, down, left))) = row.now.as_ref().and_then(|now| Some((now, now.flag.as_ref()?)))
        && *down == row.scale
    {
        let wide = if now.waits { 63 } else { 47 };
        let (from, to) = if *left { (now.x - 2 - wide, now.x) } else { (now.x - 1, now.x + 2 + wide) };
        assert!(more.x + more.w <= from || more.x >= to, "{about}: the count at {more:?} lies on the now flag, {from} to {to}");
    }
    for (x, _) in row.weather.iter().flat_map(|(_, readings)| readings) {
        assert!(more.x + more.w <= x + 4 || more.x >= x + 62, "{about}: the count at {more:?} lies on the weather at {x}");
    }
}

/// Everything of a day is on its row, or counted there.
fn check_count(plan: &Plan, row: &DayRow, scale: &Scale, about: &str) {
    let on = |test: &dyn Fn(&plan::Event) -> bool| plan.events_on(row.day).filter(|event| test(event)).count();
    let above = on(&|event| event.all_day || event.backdrop);
    let events = on(&|event| !event.all_day && !event.backdrop && !event.is_zone() && !event.over_by(scale.from) && event.start < scale.to);
    let mut there = above + events + plan.blocks_on(row.day).count() + row.pins.len();
    let asides = |asides: &[Aside]| asides.iter().map(|aside| 1 + aside.more).sum::<usize>();
    let mut shown = row.bars.len() + row.plates.len() + row.bands.len() + row.backdrops.len() + row.label.all_day.as_ref().map_or(0, |(_, _, more)| 1 + more);
    if row.day >= 0 {
        there += plan.running_on(row.day).count() + plan.at_its_hour(row.day).filter(|event| event.over_by(scale.from) && event.routine.is_none()).count();
        shown += asides(&row.label.before);
    }
    assert_eq!(shown + row.more.map_or(0, |more| more.count), there, "{about}: what has no room is counted");
    if scale.cap > 0 {
        let runs_on = plan.events_on(row.day).filter(|event| !event.all_day && (event.takes_time() || event.backdrop) && event.routine.is_none() && event.end > scale.to && event.start < scale.to).count();
        let later = plan.at_its_hour(row.day).filter(|event| event.routine.is_none() && event.start >= scale.to).count();
        assert_eq!(asides(&row.later), runs_on + later, "{about}: what comes later");
    }
}

#[test]
fn odd_and_overfull_boards_keep_their_rows() {
    let mut counted = 0;
    for seed in 1..=60 {
        let odd = odd(seed);
        let (plan, load) = (&odd.plan, odd.plan.load());
        let scale = Scale::new(plan.window());
        for view in views(plan) {
            let input = Input { plan, view, parts: ALL, load: Some(&load), weather: [&odd.weather[0], &odd.weather[1]], measure: &roughly, acting: &IDLE };
            let board = board(&input);
            let about = format!("board {seed}, {} in front, {} back", view.front.map_or("nothing".into(), |day| day.to_string()), view.back);
            check_rows(&board, &about);
            check_names(&board, &roughly);
            for row in &board.days {
                check_day(row, &scale, &about);
                check_count(plan, row, &scale, &about);
                counted += row.more.map_or(0, |more| more.count);
            }
        }
        headline(plan, 600.0, &roughly);
        assert_eq!(task_list(plan, &odd.ranked, Some(&load)).iter().filter(|row| matches!(row, ListRow::Task(_))).count(), plan.tasks.len());
    }
    assert!(counted > 1000, "some of them are too full: {counted}");
}

/// Keys at random on such boards, and words in the typed line. None ends in a
/// panic, every change can be taken back, and the rows keep to their places
/// whatever is in hand, picked, proposed or typed.
#[test]
fn keys_at_random_do_no_harm() {
    use crate::console::desk::{Act, Desk, Mode as Keys, Press, Scene};
    use crate::plan::edit::Edit;
    const LETTERS: &[u8] = b"jjkkhllppbwffggddccrrnnuiaestxom?*/123456789";
    const WORDS: [&str; 14] = ["Dentist 21.12 14-15", "report 3h by fri 16 !4", "Gym 18-19.30 every tue", "off 24.12-26.12", "2h", "window 6-22", "\"by\" every tomorrow", "* star", "x by 29.2", "99999999999h", "日本語 by 31.12", "עברית 9-10", "exam", ""];
    let mut done = 0;
    for seed in 1..=16 {
        let Odd { mut plan, ranked, weather } = odd(seed);
        let (dice, mut desk) = (&mut Dice(seed * 7919 + 1), Desk::default());
        for step in 0..150 {
            let order: Vec<u64> = ranked.iter().copied().filter(|id| plan.task(*id).is_some()).chain(plan.tasks.iter().map(|task| task.id).filter(|id| !ranked.contains(id))).collect();
            let scene = Scene { plan: &plan, order: &order, parts: ALL };
            let key = match dice.below(20) {
                0..12 => Press::Key(char::from(dice.one(LETTERS))),
                12 => Press::Alone(char::from(dice.one(LETTERS))),
                _ => dice.one(&[Press::Enter, Press::Enter, Press::Escape, Press::Tab, Press::Tab, Press::BackTab, Press::Up, Press::Down, Press::Left, Press::Right, Press::Shorter, Press::Longer, Press::Remove, Press::Further, Press::Nearer, Press::Sooner, Press::Later]),
            };
            let about = format!("board {seed}, step {step}, {key:?}");
            let act = if desk.mode() == Keys::Typing && dice.below(3) == 0 {
                desk.typed(&plan, dice.one(&WORDS).into());
                Act::Shown
            } else {
                desk.press(&scene, key)
            };
            if let Act::Edit(edits) = act {
                let edits = plan.numbered(&edits);
                let mut after = plan.clone();
                after.carry_out(&edits);
                // What has left the board comes back from its archive.
                if !edits.iter().any(|edit| matches!(edit, Edit::Finish(_) | Edit::Drop(_))) {
                    let mut back = after.clone();
                    back.carry_out(&edits.iter().rev().map(Edit::inverse).collect::<Vec<Edit>>());
                    assert_eq!(back.edits_to(&plan), [], "{about}: taken back");
                    assert!(plan.tasks.iter().all(|task| back.task(task.id) == Some(task)) && back.tasks.len() == plan.tasks.len(), "{about}: the tasks, taken back");
                }
                desk.carried_out(&edits);
                (plan, done) = (after, done + 1);
            }
            let scene = Scene { plan: &plan, order: &order, parts: ALL };
            desk.follow(&scene);
            let (acting, draft) = (desk.acting(&scene, None), desk.draft(&plan));
            let shown = draft.as_ref().unwrap_or(&plan);
            let board = board(&Input { plan: shown, view: desk.shown(&plan), parts: ALL, load: None, weather: [&weather[0], &weather[1]], measure: &roughly, acting: &acting });
            check_rows(&board, &about);
            for row in &board.days {
                check_day(row, &Scale::new(shown.window()), &about);
            }
            let _ = (desk.line_says(&scene), desk.found(&scene));
        }
    }
    assert!(done > 40, "some of the keys changed something: {done}");
}

/// The same boards through the painters, in the fonts of the app: whatever is
/// on one can be drawn, for the released app ends at the first panic. And in
/// those fonts, too, everything keeps to its place.
#[cfg(feature = "desk")]
#[test]
fn odd_boards_can_be_drawn() {
    use crate::initialization::{TrialFont, TrialText};
    use crate::skin::console::plates::Plates;
    use crate::skin::console::{Frame, Pen, SIZE, board as rows, side, words_width};
    use std::rc::Rc;

    let ctx = egui::Context::default();
    crate::ui::load_fonts(&ctx, TrialFont::Current, TrialText::Egui);
    let (plates, soft) = (Rc::new(Plates::load(&ctx)), Rc::default());
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE);
    // The fonts are there from the second frame on.
    let _ = ctx.run_ui(egui::RawInput::default(), |_| {});
    for seed in 1..=12 {
        let odd = odd(seed);
        let (plan, load) = (&odd.plan, odd.plan.load());
        let (scale, tasks) = (Scale::new(plan.window()), task_list(plan, &odd.ranked, Some(&load)));
        let view = views(plan)[seed as usize - 1];
        let _ = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
            let measure = |text: &str, size: f32, semibold: bool| words_width(ui.painter(), text, size, semibold);
            let input = Input { plan, view, parts: ALL, load: Some(&load), weather: [&odd.weather[0], &odd.weather[1]], measure: &measure, acting: &IDLE };
            let board = board(&input);
            check_rows(&board, &format!("board {seed}, drawn"));
            check_names(&board, &measure);
            let pen = Pen::new(ui.painter().clone(), screen, 1.0, Rc::clone(&soft), plates.clone());
            for row in &board.days {
                check_day(row, &scale, &format!("board {seed}, drawn"));
                rows::day(&pen, row, &plan.calendars, &scale, 1.0, rows::Lights::default());
            }
            for row in &board.weeks {
                rows::week(&pen, row, &plan.calendars, 1.0);
            }
            let next_up = side::next_up_frame(340.0);
            side::next_up(&pen, &next_up, &headline(plan, side::next_up_room(&next_up), &measure), cues(plan), 0.0);
            side::landmarks(&pen, plan, &landmarks(plan), alert(plan, ALL, Some(&load)).as_ref(), 0.0);
            side::load(&pen, &Frame::new(1456.0, 170.0, 461.0, 160.0, 16.0), &load, plan);
            let frame = Frame::new(1456.0, 338.0, 461.0, 626.0, 16.0);
            let sight = in_sight(&tasks, 100.0 * seed as f32, frame.screen()[3]);
            side::tasks(&pen, &frame, &side::List { rows: &tasks, sight, finished: 3, selected: odd.ranked.first().copied(), found: None, lit: true, changed: None }, &plan.calendars);
            pen.cover();
            pen.lay_soft();
        });
    }
}

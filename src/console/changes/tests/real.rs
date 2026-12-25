//! Calendars as they really are, through the app's own reader, over several
//! fetches: names that come twice, meetings that are called off by their name,
//! terms that are renamed, journeys into another time zone.

use super::*;
use taskdeck_core::ics;

/// What the reader makes of a file with these entries.
fn read(calendar: u64, entries: &[&str], now: DateTime<Local>) -> Vec<OverlayEvent> {
    let entry = |(n, lines): (usize, &&str)| format!("BEGIN:VEVENT\r\nUID:u{n}@test\r\n{}\r\nEND:VEVENT\r\n", lines.trim().lines().map(str::trim).collect::<Vec<_>>().join("\r\n"));
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{}END:VCALENDAR\r\n", entries.iter().enumerate().map(entry).collect::<String>());
    let (today, days) = (now.date_naive(), chrono::Duration::days);
    let parsed = ics::parse(&text, today - days(60), today + days(400), ics::Limits::default(), &taskdeck_core::time::FixedZone(0)).unwrap();
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    parsed.occurrences.into_iter().map(|one| OverlayEvent { subscription: calendar, day: one.day, start: one.start, end: one.end, all_day: one.all_day, free: one.free, summary: one.name, location: one.location, description: one.description }).collect()
}

/// An entry of December 2026: its name, its day, and from which minute to which.
fn on(title: &str, day: u32, from: &str, to: &str) -> String {
    format!("SUMMARY:{title}\nDTSTART:202612{day:02}T{from}00Z\nDTEND:202612{day:02}T{to}00Z")
}

fn weekly(title: &str, day: u32, from: &str, to: &str, times: u32) -> String {
    format!("{}\nRRULE:FREQ=WEEKLY;COUNT={times}", on(title, day, from, to))
}

impl Table {
    fn reads(uni: &[&str], club: &[&str]) -> Table {
        Table::new([read(UNI, uni, now()), read(CLUB, club, now())].concat())
    }

    /// Another fetch: how many things that were sorted have changed.
    fn again(&mut self, uni: &[&str], club: &[&str]) -> usize {
        self.fetch([read(UNI, uni, self.now), read(CLUB, club, self.now)].concat())
    }

    /// Opens the entry of the inbox that is called so, presses a key, and Enter
    /// where that has opened the line.
    fn decide(&mut self, title: &str, key: Press) -> String {
        self.press(Press::Key('i'));
        while self.plan().inbox[self.desk.inbox.unwrap()].title != title {
            let was = self.desk.inbox;
            self.press(Press::Key('j'));
            assert!(self.desk.inbox > was, "{title} waits: {:?}", self.shows().1);
        }
        let mut says = self.press(key);
        if self.desk.line.open {
            says = self.press(Press::Enter);
        }
        self.desk.inbox = None;
        says
    }

    /// The rules go on until they have nothing left to do.
    fn follow_rules(&mut self) {
        for _ in 0..5 {
            let Some((edits, _)) = self.plan().follow_rules() else { return };
            self.write(&edits);
        }
        panic!("the rules never end");
    }

    fn tasks(&self) -> Vec<(String, i32)> {
        let mut tasks: Vec<_> = self.plan().tasks.iter().map(|task| (task.name.clone(), task.due.map_or(-99, |(day, _)| day))).collect();
        tasks.sort();
        tasks
    }
}

/// A course site writes "Assignment 1 is due" for each of its courses, at the
/// last minute of the same day. They are two.
#[test]
fn two_deadlines_of_one_name_are_two() {
    let of = ["2359", "2359"].map(|at| on("Assignment 1 is due", 21, at, at));
    let mut table = Table::reads(&[&of[0], &of[1]], &[]);
    assert_eq!(table.shows().1, ["Assignment 1 ×1", "Assignment 1 ×1"], "and nothing at midnight");
    table.decide("Assignment 1", Press::Alone('t'));
    assert_eq!((table.shows().1, table.tasks()), (strings(&["Assignment 1 ×1"]), vec![("Assignment 1".into(), 3)]));
    table.decide("Assignment 1", Press::Alone('t'));
    assert_eq!((table.shows().1.len(), table.tasks().len()), (0, 2));
    assert_eq!(table.again(&[&of[0], &of[1]], &[]), 0);
    // One of them is taken away: one is told, and one is still there.
    assert_eq!(table.again(&[&of[0]], &[]), 1);
    assert_eq!(table.shows().1, ["⇄ Assignment 1 ×1"]);
}

/// A calendar that is published as free or busy: Tab goes on from one to the
/// next, and one alone is hidden.
#[test]
fn two_events_of_one_name_are_two() {
    let busy = [on("Busy", 19, "1000", "1100"), on("Busy", 19, "1000", "1230"), on("Supper", 19, "1700", "1800")];
    let mut table = Table::reads(&[], &busy.each_ref().map(String::as_str));
    table.sort(Becomes::Attend);
    table.press(Press::Key('l'));
    let ends: Vec<i32> = (0..3)
        .map(|_| {
            table.press(Press::Tab);
            let Some(crate::console::Item::Event(id)) = table.desk.picked else { panic!("an event") };
            table.plan().event(id).unwrap().end
        })
        .collect();
    assert_eq!(ends, [660, 750, 1080]);
    let first = FeedEvent { ..name(CLUB, 1, 600, "Busy") };
    table.marks.mark_event(&first, |mark| mark.hidden = true);
    assert_eq!(table.shows().0, ["1 1020 Supper", "1 600 Busy"]);
    // The other one keeps what was decided of it when the first goes.
    let left = [busy[1].as_str(), &busy[2]];
    table.again(&[], &left);
    assert_eq!((table.shows().0, table.shows().1.len()), (strings(&["1 1020 Supper", "1 600 Busy"]), 0));
}

/// The mail program of whoever calls a meeting off writes that into its name.
#[test]
fn a_name_can_call_it_off() {
    let sync = weekly("Team sync", 21, "0900", "0930", 3);
    let mut table = Table::reads(&[], &[&on("Budget review", 22, "1000", "1200"), &sync]);
    table.sort(Becomes::Attend);
    // One date of the series goes, and a cancelled one comes in its place.
    let less = format!("{sync}\nEXDATE:20261228T090000Z");
    assert_eq!(table.again(&[], &[&on("Canceled: Budget review", 22, "1000", "1200"), &less, &on("Cancelled: Team sync", 28, "0900", "0930")]), 2);
    assert_eq!(table.shows(), (strings(&["10 540 Team sync cancelled", "17 540 Team sync", "3 540 Team sync", "4 600 Budget review cancelled"]), strings(&["⇄ Budget review ×1", "⇄ Team sync ×1"])));
    assert!(table.plan().events.iter().filter(|event| event.change.is_some()).all(|event| !event.takes_time()));
}

/// What was decided of a series holds when it gets another name: a little
/// longer, or in another language at the start of a term.
#[test]
fn a_renamed_series_is_not_asked_about_again() {
    let course = |kind: &str| format!("ABC-D1234\\, Navigation\\, spring 1.1.-1.5.2027 - {kind} - All - Dome");
    let of = |lunch: &str, lecture: &str, exercise: &str| [weekly(lunch, 22, "1100", "1200", 4), weekly(&course(lecture), 21, "1000", "1145", 3), weekly(&course(exercise), 23, "1000", "1145", 3)];
    let mut table = Table::reads(&of("Team lunch", "Luento", "Harjoitus").each_ref().map(String::as_str), &[]);
    table.decide("Team lunch", Press::Alone('s'));
    table.decide("Navigation · Luento", Press::Key('a'));
    table.decide("Navigation · Harjoitus", Press::Key('s'));
    let shown = |kind: &str| [10, 17, 3].map(|day| format!("{day} 600 Navigation · {kind}")).to_vec();
    assert_eq!(table.shows(), (shown("Luento"), vec![]));
    assert_eq!(table.again(&of("Team lunch (new cafeteria)", "Lecture", "Exercise").each_ref().map(String::as_str), &[]), 0);
    assert_eq!(table.shows(), (shown("Lecture"), vec![]));
}

/// A lecture that is attended becomes an exercise, of which all are skipped:
/// that is told, for otherwise it would leave the board without a word.
#[test]
fn a_lecture_that_becomes_what_is_skipped_is_told() {
    let course = |kind: &str| format!("ABC-D1234\\, Navigation\\, spring 1.1.-1.5.2027 - {kind} - All - Dome");
    let lectures = weekly(&course("Lecture"), 21, "1000", "1145", 3);
    let exercises = weekly(&course("Exercise"), 23, "1000", "1145", 3);
    let mut table = Table::reads(&[&lectures, &exercises], &[]);
    table.decide("Navigation · Lecture", Press::Key('a'));
    table.decide("Navigation · Exercise", Press::Key('s'));
    let less = format!("{lectures}\nEXDATE:20261228T100000Z");
    assert_eq!(table.again(&[&less, &exercises, &on(&course("Exercise"), 28, "1000", "1145")], &[]), 1);
    assert_eq!(table.shows(), (strings(&["10 600 Navigation · Lecture cancelled", "17 600 Navigation · Lecture", "3 600 Navigation · Lecture"]), strings(&["⇄ Navigation · Lecture ×1"])));
}

/// All deadlines of a course are at the last minute of a day. One that goes is
/// not one of the others, nor what comes in its place.
#[test]
fn deadlines_at_one_minute_are_not_each_other() {
    for course in ["", " / ABC-D1234 - Navigation\\, blended\\, III"] {
        let title = |what: &str| if course.is_empty() { what.to_string() } else { format!("Navigation: {what}") };
        let due = |what: &str| on(&format!("{what} is due{course}"), 21, "2359", "2359");
        let (first, quiz) = (due("Assignment 2"), due("Quiz 2"));
        let sorted = || {
            let mut table = Table::reads(&[&first, &quiz], &[]);
            table.decide(&title("Assignment 2"), Press::Alone('t'));
            table
        };
        let mut table = sorted();
        assert_eq!((table.again(&[&quiz], &[]), table.shows().1), (1, vec![format!("⇄ {} ×1", title("Assignment 2")), format!("{} ×1", title("Quiz 2"))]));
        for other in ["Project report", "Assignment 3"] {
            let mut table = sorted();
            assert_eq!(table.again(&[&due(other), &quiz], &[]), 1, "{other}");
            assert!(table.shows().1.contains(&format!("{} ×1", title(other))), "{other}: {:?}", table.shows().1);
        }
        // One that says it otherwise is still the same.
        let mut table = sorted();
        assert_eq!((table.again(&[&due("Assignment 2: maps"), &quiz], &[]), table.shows().1.len()), (0, 1));
    }
}

/// What is there once is still the same when it is moved, however far, and what
/// was made for it goes along; what lasts over nights is moved as a whole.
#[test]
fn what_is_moved_as_a_whole_is_one_move() {
    let exam = |day: u32| format!("SUMMARY:Final exam\nDTSTART:202701{day:02}T090000Z\nDTEND:202701{day:02}T120000Z");
    let mut table = Table::reads(&[&exam(4)], &[]);
    table.decide("Final exam", Press::Key('p'));
    assert_eq!(table.tasks(), [("Prepare for Final exam".to_string(), 17)]);
    assert_eq!((table.again(&[&exam(29)], &[]), table.tasks()), (1, vec![("Prepare for Final exam".to_string(), 42)]));
    table.follow_rules();
    assert_eq!((table.tasks().len(), table.shows().0), (1, strings(&["42 540 Final exam from 17 540-720"])));

    let cabin = |day: u32| format!("SUMMARY:Cabin\nDTSTART:202612{day:02}T180000Z\nDTEND:202612{:02}T150000Z", day + 2);
    let mut table = Table::reads(&[], &[&cabin(25)]);
    table.sort(Becomes::Attend);
    assert_eq!(table.again(&[], &[&cabin(26)]), 3);
    assert_eq!(table.shows(), (strings(&["10 0 Cabin from 9 0-900", "8 1080 Cabin from 7 1080-1440", "9 0 Cabin from 8 0-1440"]), strings(&["⇄ Cabin ×3"])));
}

/// A task that prepares for an event follows it, also in the user's own
/// calendar, whose entries nobody sorts, and before it was sorted.
#[test]
fn a_prep_task_follows_every_event() {
    for role in [Role::Own, Role::Block] {
        let mut table = Table::reads(&[], &[&on("Dentist", 21, "1000", "1100")]);
        table.marks.sorting.calendars.insert(CLUB, OfCalendar { role, ..OfCalendar::default() });
        for _ in 0..3 {
            table.press(Press::Key('l'));
        }
        table.press(Press::Tab);
        table.press(Press::Key('t'));
        table.press(Press::Enter);
        assert_eq!(table.tasks(), [("Prepare for Dentist".to_string(), 3)], "{role:?}");
        for (day, on_day) in [(23, 5), (20, 2)] {
            assert_eq!(table.again(&[], &[&on("Dentist", day, "1000", "1100")]), 0, "{role:?}: there is nothing to look at");
            assert_eq!(table.tasks(), [("Prepare for Dentist".to_string(), on_day)], "{role:?}");
        }
    }
}

/// A calendar that lists only what is ahead does not cancel what has begun.
#[test]
fn what_has_begun_is_not_cancelled() {
    let mut table = Table::reads(&[], &[&on("Course day", 18, "1330", "1600"), &on("Choir", 18, "1700", "1800"), &on("Far", 28, "1700", "1800")]);
    table.sort(Becomes::Attend);
    table.now = at(0, 820);
    assert_eq!(table.again(&[], &[&on("Choir", 18, "1700", "1800"), &on("Far", 28, "1700", "1800")]), 0);
    assert_eq!(table.again(&[], &[&on("Far", 28, "1700", "1800")]), 1, "the choir's evening is still ahead");
}

/// `t` on what comes every week makes a task for each date in view and says
/// how many before Enter; the rule makes the others when they come near.
#[test]
fn a_series_becomes_tasks_as_it_comes_near() {
    let sync = format!("{}\nRRULE:FREQ=WEEKLY", on("Team sync", 24, "1100", "1130"));
    let mut table = Table::reads(&[], &[&sync]);
    table.press(Press::Key('i'));
    table.press(Press::Key('t'));
    let plan = table.plan();
    let says: String = table.desk.line_says(&Scene { plan: &plan, order: &[], parts: Parts { kinds: true, quiet: true, follow_up: true } }).into_iter().map(|(_, text)| text).collect();
    assert!(says.ends_with(" · from the inbox, one for each of its 6 dates in view, and the rest as they come"), "{says}");
    assert_eq!(table.press(Press::Enter), "Added: Team sync · remembered, and applied to 1 more like it");
    assert_eq!((table.tasks().len(), table.shows()), (6, (vec![], vec![])));
    table.now += chrono::Duration::days(14);
    table.again(&[], &[&sync]);
    table.follow_rules();
    assert_eq!((table.tasks().len(), table.shows()), (8, (vec![], vec![])));
}

/// "Sign-up opens" is a word about the deadline of that name. Where there is
/// none it is shown like anything else, but makes nothing in a calendar of
/// tasks.
#[test]
fn what_opens_and_never_closes_is_shown() {
    let mut table = Table::reads(&[&on("Quiz 1 opens", 21, "0800", "0800"), &on("Quiz 1 closes", 22, "1600", "1600")], &[&on("Ski trip sign-up opens", 21, "1200", "1200")]);
    assert_eq!(table.shows(), (strings(&["3 720 Ski trip sign-up opens ?"]), strings(&["Ski trip sign-up opens ×1", "Quiz 1 ×1"])));
    table.marks.sorting.calendars.insert(CLUB, OfCalendar { role: Role::Task, ..OfCalendar::default() });
    assert_eq!(table.shows(), (vec![], strings(&["Quiz 1 ×1"])));
}

/// The same calendar from two places: every deadline is asked about once, and
/// what was decided of a lecture in one holds for the other, whichever is first
/// in the list and wherever its end is.
#[test]
fn two_calendars_with_the_same_are_one() {
    let title = "ABC-D1234\\, Navigation\\, spring 1.1.-1.5.2027 - Lecture - All - Dome";
    let (lecture, essay) = (on(title, 21, "1000", "1145"), on("Essay is due", 22, "2359", "2359"));
    for becomes in [Becomes::Attend, Becomes::Skip] {
        for (from, to) in [(UNI, CLUB), (CLUB, UNI)] {
            for end in ["1130", "1145", "1200"] {
                let of = |calendar: u64, entries: &[&str]| read(calendar, entries, now());
                let mut table = Table::new(of(from, &[&lecture, &essay]));
                while let Some(waiting) = table.plan().inbox.first().cloned() {
                    let (edits, _) = table.plan().sort(&waiting, How::from(if waiting.is_due() { Becomes::Task } else { becomes }), false);
                    table.write(&edits);
                }
                let before = table.shows();
                assert_eq!((before.0.len(), before.1.len(), table.tasks().len()), (usize::from(becomes == Becomes::Attend), 0, 1));
                table.fetch([of(from, &[&lecture, &essay]), of(to, &[&on(title, 21, "1000", end), &essay])].concat());
                assert_eq!((table.shows(), table.tasks().len()), (before, 1), "{becomes:?} {from} {end}");
            }
        }
    }
    // Before anything was decided, too.
    let table = Table::reads(&[&essay], &[&essay]);
    assert_eq!(table.shows().1, ["Essay ×1"]);
}

/// A computer that is started in another time zone has the times of the former
/// one until the first fetch, and also when there is no network for that yet.
/// Two lectures an hour apart are not taken for each other.
#[test]
fn a_start_in_another_time_zone_moves_nothing() {
    let all = |hours: i32| [(3, 600, "Lunch"), (9, 600, "Lunch"), (4, 800, "Dentist"), (5, 600, "Lecture"), (5, 660, "Lecture")].map(|(day, start, title)| event(CLUB, day, start + 60 * hours, start + 45 + 60 * hours, title)).to_vec();
    for offline in [false, true] {
        let mut table = Table::new(all(0));
        table.sort(Becomes::Attend);
        // The second of the two lectures is a landmark.
        table.marks.mark_event(&name(CLUB, 5, 660, "Lecture"), |mark| mark.star = Some(true));
        for zone in table.said.zones.values_mut() {
            zone.0 += 60;
        }
        if offline {
            table.status(CLUB, FetchOutcome::Failed { why: "no network".into() });
        }
        assert_eq!(table.look(), 0, "the start");
        assert_eq!(table.fetch(all(-1)), 0, "the first fetch");
        assert_eq!(table.shows(), (strings(&["3 540 Lunch", "4 740 Dentist", "5 540 Lecture", "5 600 Lecture", "9 540 Lunch"]), vec![]));
        assert_eq!(table.plan().events.iter().filter(|event| event.star).map(|event| event.start).collect::<Vec<_>>(), [600]);
        // From then on it is this zone's. (Of two lectures an hour apart, an
        // hour later, one is where the other was.)
        assert_eq!(table.fetch(all(0)), 4);
    }
}

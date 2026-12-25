//! The inbox of the main screen (CONSOLE, DOCUMENTATION.md §14.19): what the
//! keys do with an entry of a calendar that nobody has sorted yet, what is said
//! of it meanwhile, and what the typed line makes of it. What was decided, and
//! what follows from that, is `plan::sorting`'s.

use super::desk::{Act, Desk, Press};
use super::line::{For, Ink, Words};
use super::{clock, day_name, duration};
use crate::plan::edit::Edit;
use crate::plan::sorting::{Becomes, How, Role, Waiting, Waits, Which, work_of};
use crate::plan::{DAY, Event, EventId, Plan, Task};

/// The card of the entry that is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// "1 of 8".
    pub count: String,
    /// Its calendar, as an index into the plan's.
    pub calendar: usize,
    pub note: String,
    /// The note is about a change.
    pub warns: bool,
    pub title: String,
    /// Why it is proposed as what it is, and what a key does.
    pub why: Vec<Words>,
    pub answers: Vec<(&'static str, &'static str)>,
}

/// "Fri 18 Dec 13:00", or only the day at the end of which something is due.
fn at(plan: &Plan, day: i32, minute: i32) -> String {
    let day = day_name(plan, day, true);
    if minute == DAY { day } else { format!("{day} {}", clock(minute)) }
}

/// What the card says of the entry at `n`.
pub fn card(plan: &Plan, n: usize) -> Option<Card> {
    let waiting = plan.inbox.get(n)?;
    let entry = plan.entry(waiting.first())?;
    let (day, start, end) = plan.when(waiting)?;
    let mut note = waiting.note.clone().unwrap_or_else(|| match &waiting.of {
        Waits::Events(ids) if ids.len() > 1 => format!("new series of {}", ids.len()),
        Waits::Events(_) => "new".into(),
        Waits::Due(_) => "deadline, no estimate yet".into(),
    });
    if let Some((day, minute)) = waiting.opens {
        note += &format!(" · opens {}", match day {
            0 => format!("today {}", clock(minute)),
            1 => format!("tomorrow {}", clock(minute)),
            _ => at(plan, day, minute),
        });
    }
    let role = plan.sorting.role(entry.by.calendar);
    let mut title = waiting.title.clone();
    let mut why = Vec::new();
    let answers = if waiting.is_due() {
        title += &format!(" · due {}", at(plan, day, start));
        let mut proposed = if entry.all_day {
            "Proposed as a task: it is a whole day in a calendar that makes tasks, so it reads as a deadline.".to_string()
        } else {
            "Proposed as a task: it is a moment with no length, so it reads as a deadline.".to_string()
        };
        if let Some((day, from, to)) = plan.hours_in(entry) {
            proposed += &format!(" Its name holds a time, {}–{}: e makes it an event then.", at(plan, day, from), clock(to));
        }
        why.push(vec![(Ink::Dim, proposed)]);
        vec![("t", "task: type the estimate"), ("e", "event instead"), ("s", "skip")]
    } else {
        if plan.event(waiting.first()).is_some_and(|event| event.star) {
            title.insert_str(0, "★ ");
        }
        title += &format!(" · {}–{}", at(plan, day, start), clock(if end > DAY { end - DAY } else { end }));
        if let Waits::Events(ids) = &waiting.of
            && ids.len() > 1
        {
            let in_view = ids.iter().filter(|id| plan.entry(**id).is_some_and(|entry| entry.day < plan.days())).count();
            title += &format!(" · whole series, {in_view} in view");
        }
        let long = duration(end - start);
        let backdrop = plan.event(waiting.first()).map_or(entry.is_frame(), |event| event.backdrop);
        let proposed = if backdrop && end - start >= DAY / 2 {
            format!("Proposed as a backdrop: it lasts {long}, so it frames the day and does not block it.")
        } else if backdrop && entry.frames {
            "Proposed as a backdrop: its calendar says that it takes no time.".into()
        } else if backdrop {
            "Proposed as a backdrop, as this calendar usually is one: it shows, and blocks no time.".into()
        } else {
            let usually = match role {
                Role::Block => " This calendar usually blocks time.",
                Role::Work => " This calendar is the job’s, and its time counts as work.",
                Role::Show => " This calendar is usually a backdrop.",
                Role::Task => " This calendar usually makes tasks.",
                Role::Own => "",
            };
            format!("Proposed as an event: it has a start and a length ({long}).{usually}")
        };
        why.push(vec![(Ink::Dim, proposed)]);
        vec![("a", "attend"), ("b", "backdrop"), ("p", "attend, and add its work as a task"), ("t", "task instead"), ("s", "skip"), ("*", "star")]
    };
    let more = match plan.alike(waiting) {
        0 => String::new(),
        1 => " and applies to the 1 more like it that is waiting".into(),
        more => format!(" and applies to the {more} more like it that are waiting"),
    };
    why.push(vec![(Ink::Dim, format!("A letter decides this kind{more}; Enter, or a letter with Shift, decides this one only."))]);
    Some(Card { count: format!("{} of {}", n + 1, plan.inbox.len()), calendar: entry.calendar, note, warns: false, title, why, answers })
}

/// What is added when a decision was remembered.
fn remembered(more: usize) -> String {
    if more > 0 { format!(" · remembered, and applied to {more} more like it") } else { " · remembered for this kind".into() }
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "'"))
}

impl Desk {
    /// The keys while an entry of the inbox is open. A letter decides for its
    /// kind; with Shift, and with Enter, for this one alone.
    pub(super) fn inbox_key(&mut self, plan: &Plan, key: Press) -> Act {
        let count = plan.inbox.len();
        let (Some(n), Some(waiting)) = (self.inbox, self.inbox.and_then(|n| plan.inbox.get(n))) else {
            self.inbox = None;
            return Act::Shown;
        };
        let Some(entry) = plan.entry(waiting.first()) else { return Act::Shown };
        let (letter, kind) = match key {
            Press::Key(letter) => (letter, true),
            Press::Alone(letter) => (letter, false),
            Press::Enter if waiting.is_due() => ('t', false),
            Press::Enter => (if plan.sorting.role(entry.by.calendar) == Role::Show || entry.is_frame() { 'b' } else { 'a' }, false),
            Press::Escape => ('i', false),
            Press::Down => ('j', false),
            Press::Up => ('k', false),
            _ => return Act::Nothing,
        };
        let title = waiting.title.clone();
        match (letter, waiting.is_due()) {
            ('i', _) => self.inbox = None,
            ('j', _) => self.inbox = Some((n + 1) % count),
            ('k', _) => self.inbox = Some((n + count - 1) % count),
            ('u', _) => return Act::Undo,
            ('s', _) => return self.sorted(plan, waiting, Becomes::Skip, kind, format!("Skipped: {title}")),
            ('a' | 'b', false) => {
                let all = if waiting.len() > 1 { format!(", all {}", waiting.len()) } else { String::new() };
                let (becomes, what) = if letter == 'b' { (Becomes::Backdrop, "kept as a backdrop") } else { (Becomes::Attend, "blocks time") };
                return self.sorted(plan, waiting, becomes, kind, format!("{title}: {what}{all}"));
            }
            ('*', false) => {
                let on = !plan.event(waiting.first()).map_or(entry.marked.star.unwrap_or(false), |event| event.star);
                return self.told(if on { "Starred as a landmark" } else { "Star removed" }, vec![Edit::Star(waiting.first(), on)]);
            }
            ('r', false) => {
                let Some(code) = &entry.named.code else {
                    self.say("Only a course with a code gets a short name");
                    return Act::Shown;
                };
                let name = plan.sorting.names.get(code).unwrap_or(&entry.named.course).clone();
                self.open_line(plan, For::ShortName(waiting.first()), name);
            }
            // What needs a number goes through the typed line.
            ('t', due) => {
                let (day, minute) = if due { (entry.due().0, entry.due().1) } else { plan.work_due(entry) };
                let made = Task { due: Some((day, minute)), job: self.is_works(plan, entry.calendar), ..Task::new(0, title) };
                self.open_line(plan, For::Sort { entry: waiting.first(), becomes: Becomes::Task, kind }, plan.task_line(&made) + " ");
            }
            ('e', true) => {
                let ((day, from, to), _) = plan.hours_for(entry);
                let hours = format!("{} {} {}-{} ", quoted(&title), plan.day_written(day), clock(from), clock(to));
                self.open_line(plan, For::Sort { entry: waiting.first(), becomes: Becomes::Event, kind }, hours);
            }
            // Both: the event stays, and the work it needs becomes a task.
            ('p', false) => {
                let Some(which) = plan.which(waiting) else { return Act::Shown };
                let mut sorting = (*plan.sorting).clone();
                sorting.decide(which, Becomes::Both);
                let (day, minute) = plan.work_due(entry);
                let by = if entry.is_frame() { format!("by {} {} ", plan.day_written(day), clock(minute)) } else { String::new() };
                let text = format!("{} {by}", quoted(&work_of(entry, &title)));
                self.open_line(plan, For::Sort { entry: waiting.first(), becomes: Becomes::Both, kind }, text);
                return Act::Edit(vec![plan.sorted(sorting)]);
            }
            _ => return Act::Nothing,
        }
        Act::Shown
    }

    fn is_works(&self, plan: &Plan, calendar: usize) -> bool {
        plan.calendars.get(calendar).is_some_and(|calendar| calendar.work)
    }

    fn sorted(&mut self, plan: &Plan, waiting: &Waiting, becomes: Becomes, kind: bool, says: String) -> Act {
        let (edits, more) = plan.sort(waiting, becomes.into(), kind);
        self.told(if kind { says + &remembered(more) } else { says }, edits)
    }

    /// The typed line has made an item of an entry: this one is done with, and
    /// where a letter had asked for its kind, so are those like it. Gives what
    /// is to be said after `says`.
    pub(super) fn sort_by_line(plan: &Plan, id: EventId, becomes: Becomes, kind: bool, edits: &mut Vec<Edit>, says: String) -> String {
        let Some(entry) = plan.entry(id) else { return says };
        let task = edits.iter().find_map(|edit| if let Edit::Task { from: None, to: Some(task) } = edit { Some(task.clone()) } else { None });
        let event = edits.iter().find_map(|edit| if let Edit::Event { from: None, to: Some(event) } = edit { Some(event.clone()) } else { None });
        let mut sorting = (*plan.sorting).clone();
        if becomes != Becomes::Both {
            sorting.decide(Which::One(entry.by.clone()), if task.is_some() { Becomes::Task } else { Becomes::Event });
        }
        // Only what was really made is remembered.
        let how = match (becomes, task, event) {
            (Becomes::Event, None, Some(Event { day, start, end, .. })) => {
                let ((on, from, to), own_hours) = plan.hours_for(entry);
                // Hours that were set by hand say nothing about the others.
                let by_hand = (day, end) != (on, to) || own_hours && start != from;
                Some((!by_hand).then_some(How { length: end - start, own_hours, ..becomes.into() }))
            }
            (Becomes::Task | Becomes::Both, Some(task), _) => Some(Some(How { estimate: task.estimate.unwrap_or(0), ..becomes.into() })),
            _ => None,
        };
        let due = plan.inbox.iter().find(|waiting| waiting.has(id)).is_some_and(Waiting::is_due);
        let says = match how.filter(|_| kind) {
            Some(Some(how)) => says + &remembered(plan.remember(&mut sorting, entry, due, how, edits)),
            Some(None) => says + " · not remembered for others like it, because you set the time by hand",
            None => says,
        };
        edits.push(plan.sorted(sorting));
        says
    }

    /// A course has got a short name, used wherever it comes.
    pub(super) fn name_course(&mut self, plan: &Plan, id: EventId) -> Act {
        let name = self.line.text.trim().to_string();
        let Some(code) = plan.entry(id).and_then(|entry| entry.named.code.clone()).filter(|_| !name.is_empty()) else { return Act::Shown };
        self.close_line();
        let mut sorting = (*plan.sorting).clone();
        let says = format!("{code} is now shown as {name}");
        sorting.names.insert(code, name);
        self.told(says, vec![plan.sorted(sorting)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::Parts;
    use crate::console::desk::{Mode, Scene};
    use crate::plan::feeds::named;
    use crate::plan::sorting::{Entry, FeedEvent, OfEvent};
    use crate::plan::{Calendar, Settings};
    use std::rc::Rc;

    fn plan(entries: &[(i32, i32, i32, &str)]) -> Plan {
        let mut plan = Plan::new(chrono::NaiveDate::from_ymd_opt(2027, 1, 4).unwrap(), 600, Settings::default());
        plan.calendars = [("Mine", "ME"), ("Routines", "RT"), ("Work", "WK"), ("Uni", "UN")].map(|(name, letters)| Calendar { name: name.into(), letters: letters.into(), colour: [0; 3], work: false }).to_vec();
        let entry = |(n, (day, start, length, title)): (usize, &(i32, i32, i32, &str))| Entry {
            id: n as u64 + 1,
            by: FeedEvent { calendar: 9, title: (*title).into(), day: plan.date(*day), start: *start },
            calendar: 3,
            day: *day,
            start: *start,
            end: start + (*length).max(15),
            all_day: false,
            days: 1,
            frames: *length >= 720,
            place: String::new(),
            named: named(title, ""),
            marked: OfEvent::default(),
            note: None,
        };
        let entries = entries.iter().enumerate().map(entry).collect();
        plan.entries = Rc::new(entries);
        plan.sort_out();
        plan
    }

    fn press(plan: &mut Plan, desk: &mut Desk, key: Press) {
        let order: Vec<u64> = plan.tasks.iter().map(|task| task.id).collect();
        let act = desk.press(&Scene { plan, order: &order, parts: Parts { kinds: true, quiet: true, follow_up: true } }, key);
        if let Act::Edit(edits) = act {
            let edits = plan.numbered(&edits);
            plan.carry_out(&edits);
            desk.carried_out(&edits);
        }
        desk.follow(&Scene { plan, order: &order, parts: Parts { kinds: true, quiet: true, follow_up: true } });
    }

    /// A term of four courses, a hundred entries and more, is sorted in a
    /// handful of keys, and the next fetch asks nothing again.
    #[test]
    fn a_hundred_entries_are_sorted_in_a_handful_of_keys() {
        let courses = ["ABC-D1234, Navigation", "XY-100, Ropes", "KITE101A, Kites", "QQ-2000, Maps"];
        let mut names = Vec::new();
        for week in 0..13 {
            for (n, course) in courses.iter().enumerate() {
                names.push((7 * week + n as i32 + 1, 600, 105, format!("{course}, spring 11.1.-9.4.2027 - Lecture - All - Dome A{n}")));
                names.push((7 * week + n as i32 + 1, 840, 90, format!("{course}, spring 11.1.-9.4.2027 - Exercise - H0{} - Dome B{n}", week % 2)));
            }
            names.push((7 * week + 5, 1200, 0, format!("Quiz {} closes / ABC-D1234 - Navigation, III", week + 1)));
        }
        let entries: Vec<(i32, i32, i32, &str)> = names.iter().map(|(day, start, length, name)| (*day, *start, *length, name.as_str())).collect();
        assert_eq!(entries.len(), 117);
        let (mut plan, mut desk) = (plan(&entries), Desk::default());
        assert_eq!(plan.inbox.len(), 21, "a series is asked about once, a deadline each");
        let mut keys = 0;
        let mut go = |plan: &mut Plan, desk: &mut Desk, key| {
            keys += 1;
            press(plan, desk, key);
        };
        go(&mut plan, &mut desk, Press::Key('i'));
        // Every lecture is attended, the exercises are only shown.
        while desk.mode() == Mode::Sorting {
            let card = card(&plan, desk.inbox.unwrap()).unwrap();
            match card.title {
                title if title.contains("Lecture") => go(&mut plan, &mut desk, Press::Key('a')),
                title if title.contains("Exercise") => go(&mut plan, &mut desk, Press::Key('b')),
                _ => {
                    // The quizzes become tasks, all with the length that is typed.
                    go(&mut plan, &mut desk, Press::Key('t'));
                    let text = format!("{}45m", desk.line.text);
                    desk.typed(&plan, text);
                    go(&mut plan, &mut desk, Press::Enter);
                }
            }
        }
        assert_eq!((keys, plan.inbox.len(), plan.tasks.len()), (11, 0, 13), "nine kinds, and the inbox opened");
        assert!(plan.tasks.iter().all(|task| task.estimate == Some(45) && task.name.starts_with("Navigation: Quiz")));
        assert_eq!(plan.events.iter().filter(|event| event.takes_time()).count(), 52);
        // The calendar is fetched again, with one more week.
        let mut again = plan.clone();
        let mut more = (*again.entries).clone();
        more.push(Entry { id: 999, day: 92, by: FeedEvent { day: plan.date(92), ..more[0].by.clone() }, ..more[0].clone() });
        again.entries = Rc::new(more);
        again.sort_out();
        assert_eq!((again.inbox.len(), again.follow_rules()), (0, None));
    }

    /// The card says what is proposed and why, and how many more it is about.
    #[test]
    fn the_card_says_why() {
        let plan = plan(&[
            (1, 600, 90, "Sprint 12 review"),
            (2, 480, 780, "Open day"),
            (3, 600, 60, "Sprint 13 review"),
            (3, 720, 0, "Seminar 20.1.2027 klo 9:30-12:30 is due"),
            (4, 600, 105, "ABC-D1234, Navigation, spring 11.1.-9.4.2027 - Lecture - All - Dome"),
            (11, 600, 105, "ABC-D1234, Navigation, spring 11.1.-9.4.2027 - Lecture - All - Dome"),
            (90, 600, 105, "ABC-D1234, Navigation, spring 11.1.-9.4.2027 - Lecture - All - Dome"),
        ]);
        let said = |n: usize| {
            let card = card(&plan, n).unwrap();
            let why: Vec<String> = card.why.iter().map(|words| words.iter().map(|(_, text)| text.as_str()).collect()).collect();
            (format!("{} · {} · {}", card.count, card.note, card.title), why)
        };
        let (head, why) = said(0);
        assert_eq!(head, "1 of 5 · new · Sprint 12 review · Tue 5 Jan 10:00–11:30");
        assert_eq!(why, ["Proposed as an event: it has a start and a length (1h30). This calendar usually blocks time.", "A letter decides this kind and applies to the 1 more like it that is waiting; Enter, or a letter with Shift, decides this one only."]);
        assert_eq!(said(1).1[0], "Proposed as a backdrop: it lasts 13h, so it frames the day and does not block it.");
        let (head, why) = said(2);
        assert_eq!(head, "3 of 5 · new · Sprint 13 review · Thu 7 Jan 10:00–11:00", "{why:?}");
        let (head, why) = said(3);
        assert_eq!(head, "4 of 5 · deadline, no estimate yet · Seminar 20.1.2027 klo 9:30-12:30 · due Thu 7 Jan 12:00");
        assert_eq!(why[0], "Proposed as a task: it is a moment with no length, so it reads as a deadline. Its name holds a time, Wed 20 Jan 09:30–12:30: e makes it an event then.");
        assert_eq!(said(4).0, "5 of 5 · new series of 3 · Navigation · Lecture · Fri 8 Jan 10:00–11:45 · whole series, 2 in view");
        assert_eq!(card(&plan, 5), None);
    }
}

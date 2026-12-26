//! The inbox of the main screen (CONSOLE, DOCUMENTATION.md §14.19): what the
//! keys do with an entry of a calendar that nobody has sorted yet, what is said
//! of it meanwhile, and what the typed line makes of it; and the same for what
//! a calendar has changed after that. What was decided, and what follows from
//! that, is `plan::sorting`'s.

use super::desk::{Act, Desk, Press, Scene, due_said, too_late};
use super::line::{For, Ink, Words};
use super::{clock, day_name, duration};
use crate::plan::edit::Edit;
use crate::plan::sorting::{Becomes, Changed, Entry, How, Role, Waiting, Waits, When, Which, work_of};
use crate::plan::typed::quoted;
use crate::plan::{DAY, Event, EventId, Horizon, Load, OWN, Plan, Task, abs};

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

/// What a calendar has changed of an entry that was sorted, and what there is
/// of it on the board.
struct News<'a> {
    entry: &'a Entry,
    changed: &'a Changed,
    /// The task or the event of the user's own that was made of it.
    task: Option<&'a Task>,
    own: Option<&'a Event>,
}

impl<'a> News<'a> {
    fn of(plan: &'a Plan, id: EventId) -> Option<News<'a>> {
        let task = plan.tasks.iter().find(|task| task.made_of == Some(id));
        let own = plan.events.iter().find(|event| event.made_of == Some(id));
        Some(News { entry: plan.entry(id)?, changed: plan.changed(id)?, task, own })
    }

    /// It is about a deadline, and not about an event on the board.
    fn is_due(&self) -> bool {
        self.task.is_some() || self.own.is_some()
    }
}

/// "today", "Mon 21 Dec".
fn day_said(plan: &Plan, day: i32) -> String {
    match day {
        0 => "today".into(),
        1 => "tomorrow".into(),
        _ => day_name(plan, day, true),
    }
}

/// "today 13:00–14:00".
fn when_said(plan: &Plan, day: i32, start: i32, end: i32) -> String {
    format!("{} {}–{}", day_said(plan, day), clock(start), clock(if end > DAY { end - DAY } else { end }))
}

/// What the card says of a change, or of several that are the same.
fn change_card(plan: &Plan, waiting: &Waiting, count: String, load: Option<&Load>) -> Option<Card> {
    let id = waiting.first();
    let news = News::of(plan, id)?;
    let News { entry, changed, task, own } = news;
    let more = waiting.entries().len() - 1;
    let was = changed.was.and_then(|When(day, start, end)| Some((i32::try_from((day - plan.today).num_days()).ok()?, start, end)));
    let dim = |text: String| (Ink::Dim, text);
    let warn = |text: String| (Ink::Warn, text);
    let mut title = task.map(|task| task.name.clone()).or_else(|| own.map(|event| event.title.clone())).unwrap_or_else(|| waiting.title.clone());
    let mut why: Vec<Words> = Vec::new();
    let answers;
    if news.is_due() {
        let now = entry.due();
        let of = if task.is_some() { "task" } else { "event" };
        let and_more = |same: &str| if more > 0 { format!(" {same} {more} more like it.") } else { String::new() };
        if let Some((day, start, _)) = was {
            let before = Entry { day, start, ..entry.clone() }.due();
            let shift = abs(now.0, now.1) - abs(before.0, before.1);
            let days = (f64::from(shift.abs()) / f64::from(DAY)).round() as i32;
            let far = if days == 0 || shift.abs() < DAY { duration(shift.abs()) } else { super::count(days as usize, "day") };
            title += &format!(" · now due {}", due_said(plan, now));
            why.push(vec![dim(format!("The calendar moved the deadline: it was {}, so {far} {}.{}", when_due(plan, before), if shift < 0 { "earlier" } else { "later" }, and_more("The same goes for")))]);
        } else {
            title += " · deadline removed";
            let blocks = task.map_or(0, |task| plan.blocks_of_task(task.id).filter(|block| !block.done).count());
            let stay = match blocks {
                0 => format!("The {of} stays"),
                blocks => format!("The {of} and its {} stay", super::count(blocks, "block")),
            };
            why.push(vec![dim(format!("The calendar no longer lists this deadline. {stay} until you say.{}", and_more("The same goes for")))]);
        }
        let mut plans = false;
        if let (Some(task), true) = (task, was.is_some()) {
            if task.due != Some(now) {
                let keeps = task.due.map_or("without a deadline, as you left it".to_string(), |due| format!("the deadline you gave it, {}", due_said(plan, due)));
                let text = format!("The task keeps {keeps}.");
                why.push(vec![if task.due.is_none_or(|due| abs(due.0, due.1) > abs(now.0, now.1)) { warn(text) } else { dim(text) }]);
            }
            if let Some(estimate) = task.estimate {
                let left = plan.left(task);
                why.push(vec![dim(if left > 0 { format!("{} of {} is still to plan.", duration(left), duration(estimate)) } else { "All of its time is planned.".into() })]);
            }
            let late = plan.blocks_of_task(task.id).filter(|block| !block.done && too_late(plan, task, block.day, block.end)).count();
            if late > 0 {
                why.push(vec![warn(format!("{late} of its blocks {} now after the deadline.", if late == 1 { "is" } else { "are" }))]);
            } else if load.is_some_and(|load| load.at_risk.contains(&task.id)) {
                why.push(vec![warn("As things stand it will not be done in time.".into())]);
            }
            plans = more == 0 && !plan.fully_planned(task);
        }
        if let (Some(event), true) = (own, was.is_some()) {
            why.push(vec![dim(format!("Your event is {}.", when_said(plan, event.day, event.start, event.end)))]);
        }
        answers = match (was, task) {
            (Some(_), _) if plans => vec![("Enter", "seen"), ("p", "seen, and plan it now")],
            (Some(_), _) => vec![("Enter", "seen")],
            (None, Some(_)) if more > 0 => vec![("Enter", "keep the tasks, without a deadline"), ("Del", "drop the tasks and their blocks")],
            (None, Some(task)) => {
                let blocks = plan.blocks_of_task(task.id).any(|block| !block.done);
                vec![("Enter", "keep the task, without a deadline"), ("Del", if blocks { "drop the task and its blocks" } else { "drop the task" })]
            }
            (None, None) => vec![("Enter", "keep the event"), ("Del", "drop the event")],
        };
    } else {
        let prepares = plan.tasks.iter().find(|task| task.prepares == Some(id));
        let (day, start, end) = (entry.day, entry.start, entry.end);
        let same = |what: &str| match more {
            0 => String::new(),
            1 => format!(" The one after it {what}."),
            _ => format!(" The {more} after it {what}."),
        };
        if let Some((from, at, until)) = was {
            title += &format!(" · now {}", when_said(plan, day, start, end));
            // Where it still lies on part of its former time, that is not free.
            let free = if from == day && at < end && until > start { "." } else { "; that time is free again." };
            why.push(vec![dim(format!("Moved by the calendar. It was {}{free}{}", when_said(plan, from, at, until), same("moved the same way")))]);
            let takes = plan.event(id).is_some_and(Event::takes_time);
            let hit: Vec<_> = plan.blocks_on(day).filter(|block| takes && !block.done && block.start < end && block.end > start).collect();
            if let Some(block) = hit.first() {
                let name = plan.task(block.task).map_or("", |task| task.name.as_str());
                let others = if hit.len() > 1 { format!(", and {} more", hit.len() - 1) } else { String::new() };
                why.push(vec![warn(format!("It now lies on your block {name}, {}–{}{others}.", clock(block.start), clock(block.end))), dim(" Press c afterwards to sort that out.".into())]);
            }
            if let Some(due) = prepares.and_then(|task| task.due) {
                why.push(vec![dim(format!("Its prep task is now due {}.", due_said(plan, due)))]);
            }
            answers = vec![("Enter", "seen")];
        } else {
            title += " · cancelled";
            why.push(vec![dim(format!("Cancelled by the calendar. Its time, {}, is free again.{}", when_said(plan, day, start, end), same(if more == 1 { "is cancelled as well" } else { "are cancelled as well" })))]);
            if let Some(task) = prepares {
                why.push(vec![dim(format!("Its prep task “{}” is still in your list.", task.name))]);
            }
            answers = if more > 0 { vec![("Enter", "take them off the board"), ("m", "keep them as my own events")] } else { vec![("Enter", "take it off the board"), ("m", "keep it as my own event")] };
        }
    }
    if more > 0 {
        title += &format!(" · and {more} more");
    }
    Some(Card { count, calendar: entry.calendar, note: "changed by the calendar".into(), warns: true, title, why, answers })
}

/// When a deadline was: "Sun 20 Dec 18:00", or only the day at its end.
fn when_due(plan: &Plan, (day, minute): (i32, i32)) -> String {
    if minute == DAY { day_said(plan, day) } else { format!("{} {}", day_said(plan, day), clock(minute)) }
}

/// What the card says of the entry at `n`. `load` knows what will not be done
/// in time.
pub fn card(plan: &Plan, n: usize, load: Option<&Load>) -> Option<Card> {
    let waiting = plan.inbox.get(n)?;
    let count = format!("{} of {}", n + 1, plan.inbox.len());
    if waiting.is_change() {
        return change_card(plan, waiting, count, load);
    }
    let entry = plan.entry(waiting.first())?;
    let (day, start, end) = plan.when(waiting)?;
    let mut note = waiting.note.clone().unwrap_or_else(|| match &waiting.of {
        Waits::Events(ids) if ids.len() > 1 => format!("new series of {}", ids.len()),
        Waits::Events(_) | Waits::Changed(_) => "new".into(),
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
    Some(Card { count, calendar: entry.calendar, note, warns: false, title, why, answers })
}

/// What is added when a decision was remembered.
fn remembered(more: usize) -> String {
    if more > 0 { format!(" · remembered, and applied to {more} more like it") } else { " · remembered for this kind".into() }
}

impl Desk {
    /// The keys while an entry of the inbox is open. A letter decides for its
    /// kind; with Shift, and with Enter, for this one alone.
    pub(super) fn inbox_key(&mut self, scene: &Scene, key: Press) -> Act {
        let plan = scene.plan;
        let count = plan.inbox.len();
        let (Some(n), Some(waiting)) = (self.inbox, self.inbox.and_then(|n| plan.inbox.get(n))) else {
            self.inbox = None;
            return Act::Shown;
        };
        let Some(entry) = plan.entry(waiting.first()) else { return Act::Shown };
        // A change has no kind to decide for: a letter means the same with Shift.
        let key = if let (Press::Alone(letter), true) = (key, waiting.is_change()) { Press::Key(letter) } else { key };
        if waiting.is_change() && !matches!(key, Press::Key('i' | 'j' | 'k' | 'u') | Press::Escape | Press::Down | Press::Up) {
            return self.change_key(scene, waiting, key);
        }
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
                let all = if waiting.entries().len() > 1 { format!(", all {}", waiting.entries().len()) } else { String::new() };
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
                let (day, minute) = if due { (entry.due().0, entry.due().1) } else { entry.work_due() };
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
                let (day, minute) = entry.work_due();
                let by = if entry.is_frame() { format!("by {} {} ", plan.day_written(day), clock(minute)) } else { String::new() };
                let text = format!("{} {by}", quoted(&work_of(entry, &title)));
                self.open_line(plan, For::Sort { entry: waiting.first(), becomes: Becomes::Both, kind }, text);
                return Act::Edit(vec![plan.sorted(sorting)]);
            }
            _ => return Act::Nothing,
        }
        Act::Shown
    }

    /// The keys that answer to a change. What it has done to the board is done;
    /// they only say that it was seen, or what becomes of what is left over.
    fn change_key(&mut self, scene: &Scene, waiting: &Waiting, key: Press) -> Act {
        let plan = scene.plan;
        let ids = waiting.entries();
        let Some(news) = News::of(plan, waiting.first()) else { return Act::Shown };
        let all: Vec<News> = ids.iter().filter_map(|id| News::of(plan, *id)).collect();
        let (gone, due, title) = (news.changed.was.is_none(), news.is_due(), waiting.title.clone());
        let more = if all.len() > 1 { format!(" and {} more", all.len() - 1) } else { String::new() };
        let seen = Edit::Changes { from: plan.changes.clone(), to: plan.changes.iter().filter(|changed| !all.iter().any(|news| news.changed == *changed)).cloned().collect() };
        // Should the calendar list a deadline again, it is asked about again.
        let asks_again = || {
            let mut sorting = (*plan.sorting).clone();
            sorting.decided.retain(|decided| !matches!(&decided.which, Which::One(event) if all.iter().any(|news| news.entry.by == *event)));
            plan.sorted(sorting)
        };
        let (says, mut edits) = match (key, gone, due) {
            (Press::Enter | Press::Key('a'), false, _) => (format!("Seen: {title}{more}"), Vec::new()),
            (Press::Enter | Press::Key('a'), true, false) => (format!("Taken off the board: {title}{more}"), Vec::new()),
            (Press::Key('m'), true, false) => {
                let own = |news: &News| Edit::Event { from: None, to: Some(Event::new(EventId::Item(0), news.entry.day, news.entry.start, news.entry.end, title.as_str(), OWN)) };
                (format!("Kept as your own {}: {title}{more}", if all.len() > 1 { "events" } else { "event" }), all.iter().map(own).collect())
            }
            (Press::Enter | Press::Key('a'), true, true) => {
                let undated = |task: &Task| Edit::Task { from: Some(task.clone()), to: Some(Task { due: None, horizon: Horizon::Week, ..task.clone() }) };
                let mut edits: Vec<Edit> = all.iter().filter_map(|news| news.task).map(undated).collect();
                let says = if edits.is_empty() { format!("Kept: {title}{more}") } else { format!("Kept without a deadline: {title}{more}") };
                edits.push(asks_again());
                (says, edits)
            }
            (Press::Remove, true, true) => {
                let id = |news: &News| news.task.map(|task| task.id).or_else(|| if let EventId::Item(id) = news.own?.id { Some(id) } else { None });
                let mut edits: Vec<Edit> = all.iter().filter_map(id).map(Edit::Drop).collect();
                edits.push(asks_again());
                (format!("Dropped: {title}{more}"), edits)
            }
            (Press::Key('p'), false, true) if all.len() == 1 && news.task.is_some_and(|task| !plan.fully_planned(task)) => {
                (self.inbox, self.selected) = (None, news.task.map(|task| task.id));
                self.rest_key(scene, key);
                return Act::Edit(vec![seen]);
            }
            _ => return Act::Nothing,
        };
        edits.push(seen);
        self.told(says, edits)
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
        if becomes != Becomes::Both {
            for edit in edits.iter_mut() {
                match edit {
                    Edit::Task { from: None, to: Some(task) } => task.made_of = Some(id),
                    Edit::Event { from: None, to: Some(event) } => event.made_of = Some(id),
                    _ => {}
                }
            }
        }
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
        let due = plan.inbox.iter().find(|waiting| waiting.entries().contains(&id)).is_some_and(Waiting::is_due);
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
            by: FeedEvent { calendar: 9, title: (*title).into(), day: plan.date(*day), start: *start, nth: 0 },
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
            waited: false,
            gone: false,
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
            let card = card(&plan, desk.inbox.unwrap(), None).unwrap();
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
            let card = card(&plan, n, None).unwrap();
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
        assert_eq!(card(&plan, 5, None), None);
    }
}

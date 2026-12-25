//! The typed line on the main screen (CONSOLE, DOCUMENTATION.md §14.19): what
//! it is open for, what its words make of the board when Enter is pressed, and
//! what is said of that while they are typed. The words themselves are read by
//! `plan::typed`.
//!
//! The board cannot keep everything the line can say. What it would keep
//! otherwise is said before Enter, and what it cannot keep at all is refused:
//! nothing is made that is not what the line says.

use chrono::Datelike;
use taskdeck_core::time::{event_span, fit_length};

use super::{clock, count, day_name, duration, plan};
use crate::plan::edit::{Edit, Routine};
use crate::plan::sorting::Becomes;
use crate::plan::typed::{Repeat, Typed, What};
use crate::plan::{ByHand, Cadence, DAY, EVERY_DAY, Event, EventId, Horizon, JOB, JobHours, OWN, Plan, ROUTINES, Span, Task, WEEKDAYS};

/// What the line is open for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum For {
    /// Something new.
    #[default]
    New,
    /// A new task that prepares for this event.
    Prepare(EventId),
    /// An item of the board, written out: what is typed takes its place.
    Task(u64),
    Event(u64),
    Routine(u64),
    /// A piece of the job on one day.
    Job(i32, u8),
    /// How long was worked on this block, one that waits for an answer.
    Worked(u64),
    /// How far the rest of today is pushed.
    Push,
    /// Part of a name.
    Find,
    /// This entry of the inbox becomes an item of the user's own; and whether
    /// that is remembered for its kind.
    Sort { entry: EventId, becomes: Becomes, kind: bool },
    /// The short name of the course that this entry is of.
    ShortName(EventId),
}

impl For {
    /// A question: what was typed for it means nothing once the line is left.
    pub fn asks(self) -> bool {
        matches!(self, For::Worked(_) | For::Push | For::Find | For::ShortName(_))
    }

    /// It is gone when the line is left: a question, or an answer to one.
    pub fn is_once(self) -> bool {
        self.asks() || matches!(self, For::Sort { .. })
    }

    /// The item of the board it changes.
    pub fn changes(self) -> bool {
        matches!(self, For::Task(_) | For::Event(_) | For::Routine(_) | For::Job(..))
    }
}

/// The line, open or left with something in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub text: String,
    pub purpose: For,
    /// The keys write in it.
    pub open: bool,
    /// How often it was opened: each time it is a new one, and nothing brings
    /// back what stood in the last.
    pub opened: u32,
    /// Only the name is still to come: it goes before the rest.
    pub name_first: bool,
    /// The days and the minutes that the arrow keys have moved it by.
    pub moved: (i32, i32),
    /// Which of what was found is marked.
    pub chosen: usize,
    /// The weeks that were in view before a far date turned the page.
    pub weeks_before: Option<i32>,
    /// What it was opened on.
    pub was: Was,
}

/// The item of the board that a line changes, as it was when the line was
/// opened. While that is open another device may change the same one, and then
/// only what was changed here is changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Was {
    #[default]
    Nothing,
    Task(Box<Task>),
    Event(Box<Event>),
    Routine(Routine),
}

/// Where a line says what it said when it was opened, the board's word holds.
fn hold<T: Clone + PartialEq>(to: &mut T, was: &T, now: &T) {
    if to == was {
        to.clone_from(now);
    }
}

impl Was {
    pub fn of(plan: &Plan, purpose: For) -> Was {
        let was = match purpose {
            For::Task(id) => plan.task(id).map(|task| Was::Task(Box::new(task.clone()))),
            For::Event(id) => plan.event(EventId::Item(id)).map(|event| Was::Event(Box::new(event.clone()))),
            For::Routine(id) => plan.routine(id).map(Was::Routine),
            _ => None,
        };
        was.unwrap_or_default()
    }

    fn task(&self) -> Option<&Task> {
        if let Was::Task(task) = self { Some(task) } else { None }
    }

    fn event(&self) -> Option<&Event> {
        if let Was::Event(event) = self { Some(event) } else { None }
    }

    fn routine(&self) -> Option<&Routine> {
        if let Was::Routine(routine) = self { Some(routine) } else { None }
    }

    /// Whether the line would be another one if it were opened now.
    fn has_changed(&self, plan: &Plan) -> bool {
        match self {
            Was::Nothing => false,
            Was::Task(was) => plan.task(was.id).is_some_and(|now| plan.task_line(now) != plan.task_line(was)),
            Was::Event(was) => plan.event(was.id).is_some_and(|now| plan.event_line(now) != plan.event_line(was)),
            Was::Routine(was) => plan.routine(was.id).is_some_and(|now| Routine { day: was.day, ..now } != *was),
        }
    }

    /// What was changed in the line, on the item as the board has it now.
    fn onto(&self, plan: &Plan, kept: Kept) -> Kept {
        match kept {
            Kept::Task(to) => {
                let Some((was, now)) = self.task().and_then(|was| Some((was, plan.task(was.id)?))) else { return Kept::Task(to) };
                let mut to = Task { done: now.done, made_of: now.made_of, ..to };
                hold(&mut to.name, &was.name, &now.name);
                hold(&mut to.estimate, &was.estimate, &now.estimate);
                match (&mut to.due, was.due, now.due) {
                    // The day and the hour are two things.
                    (Some(to), Some(was), Some(now)) => {
                        hold(&mut to.0, &was.0, &now.0);
                        hold(&mut to.1, &was.1, &now.1);
                    }
                    (to, was, now) => hold(to, &was, &now),
                }
                hold(&mut to.horizon, &was.horizon, &now.horizon);
                hold(&mut to.severity, &was.severity, &now.severity);
                hold(&mut to.prepares, &was.prepares, &now.prepares);
                Kept::Task(to)
            }
            Kept::Event(to) => {
                let Some((was, now)) = self.event().and_then(|was| Some((was, plan.event(was.id)?))) else { return Kept::Event(to) };
                let mut new = Event { star: to.star, calendar: to.calendar, title: to.title, ..now.clone() };
                hold(&mut new.title, &was.title, &now.title);
                if to.day != was.day {
                    new.day = to.day;
                }
                if (to.start, to.end) != (was.start, was.end) {
                    (new.start, new.end) = (to.start, to.end);
                }
                Kept::Event(new)
            }
            Kept::Routine(mut to, rest) => {
                let Some((was, now)) = self.routine().and_then(|was| Some((was, plan.routine(was.id)?))) else { return Kept::Routine(to, rest) };
                hold(&mut to.name, &was.name, &now.name);
                hold(&mut to.weekdays, &was.weekdays, &now.weekdays);
                hold(&mut to.day, &was.day, &now.day);
                if rest.is_none() && (to.start, to.end) == (was.start, was.end) {
                    (to.start, to.end) = (now.start, now.end);
                }
                Kept::Routine(to, rest)
            }
            kept => kept,
        }
    }

    /// The day it is on, or due.
    fn day_mut(&mut self) -> Option<&mut i32> {
        match self {
            Was::Nothing => None,
            Was::Task(task) => task.due.as_mut().map(|(day, _)| day),
            Was::Event(event) => Some(&mut event.day),
            Was::Routine(routine) => Some(&mut routine.day),
        }
    }
}

impl Line {
    /// When `days` midnights have passed.
    pub fn after_midnight(&mut self, days: i32) {
        if let For::Job(day, _) = &mut self.purpose {
            *day -= days;
        }
        if let Some(day) = self.was.day_mut() {
            *day -= days;
        }
    }

    /// Today is another day in `plan`, `days` later. A date that is written
    /// without its year may mean another one now: 18.12 is next year's on the
    /// day after. So the day that the line was opened with is written again, and
    /// so are those that have passed meanwhile, which somebody may have typed.
    pub fn dates_again(&mut self, plan: &Plan, days: i32) {
        if matches!(self.purpose, For::Find | For::ShortName(_) | For::Worked(_) | For::Push) {
            // No date is read there.
            return;
        }
        let opened = self.was.day_mut().copied();
        for day in opened.into_iter().chain((-days.min(366)..0).filter(|day| Some(*day) != opened)) {
            self.date_again(plan, day);
        }
    }

    fn date_again(&mut self, plan: &Plan, day: i32) {
        let (date, now) = (plan.date(day), plan.day_written(day));
        let short = format!("{}.{}", date.day(), date.month());
        // After the name, which is in quotes.
        let from = self.text.rfind('"').map_or(0, |at| at + 1);
        let whole = |at: usize| {
            let (before, after) = (self.text[..at].chars().next_back(), self.text[at + short.len()..].chars().next());
            before.is_none_or(char::is_whitespace) && after.is_none_or(char::is_whitespace)
        };
        let at = self.text[from..].match_indices(short.as_str()).map(|(at, _)| from + at).find(|at| whole(*at));
        if let Some(at) = at.filter(|_| now != short) {
            self.text.replace_range(at..at + short.len(), &now);
        }
    }
}

/// How a piece of what is said is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// What it is: "EVENT".
    Mode,
    Plain,
    Dim,
    /// What to look at before Enter is pressed.
    Warn,
    /// A key.
    Key,
}

pub type Words = Vec<(Ink, String)>;

/// What a line makes, before it is there.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    /// The line under it.
    pub says: Words,
    /// As the board shows it.
    pub shown: Option<Would>,
    pub does: Does,
}

/// What Enter does.
#[derive(Clone, Debug, PartialEq)]
pub enum Does {
    /// It changes the board, and this is said after it.
    Edit(Vec<Edit>, String),
    /// These days become off days.
    Off(Vec<i32>),
    /// Nothing, for this is what the board does not keep.
    Nothing(String),
}

/// Something that is typed, on its day.
#[derive(Clone, Debug, PartialEq)]
pub struct Would {
    pub day: i32,
    pub be: Be,
    pub title: String,
    /// Enter saves it, or adds it.
    pub saves: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Be {
    /// An event, or a routine's first day.
    Hours(Span),
    /// A task's deadline.
    Due(i32),
    AllDay,
}

/// The words read, with what the arrow keys have added.
pub fn typed(plan: &Plan, line: &Line, front: i32) -> Option<Typed> {
    let prepares = match line.purpose {
        For::Prepare(event) | For::Sort { entry: event, becomes: Becomes::Both, .. } => Some(event),
        For::Task(id) => plan.task(id).and_then(|task| task.prepares),
        _ => None,
    };
    let mut typed = plan.read(&line.text, front, prepares)?;
    let (days, minutes) = line.moved;
    // A day that was typed stays as it is, also one in the past; only the
    // arrow keys stop at today.
    let to_day = |day: i32| if days == 0 { day } else { (day + days).max(0) };
    let to_minute = |minute: i32| if minutes == 0 { minute } else { (minute + minutes).clamp(0, DAY - 15) };
    match &mut typed.what {
        What::Task { due: Some((day, minute)), .. } => (*day, *minute) = (to_day(*day), to_minute(*minute)),
        What::Task { .. } => {}
        What::Event { day, start, end, .. } => {
            let length = *end - *start;
            (*day, *start) = (to_day(*day), to_minute(*start));
            *end = *start + length;
        }
        What::AllDay { day, .. } => *day = to_day(*day),
    }
    Some(typed)
}

/// The day it is on, if it is on one.
pub fn day_of(typed: &Typed) -> Option<i32> {
    match typed.what {
        What::Task { due, .. } => due.map(|(day, _)| day),
        What::Event { day, .. } | What::AllDay { day, .. } => Some(day),
    }
}

/// What the board would have of it.
enum Kept {
    Task(Task),
    Event(Event),
    /// One that runs on past midnight is two, for one ends by it.
    Routine(Routine, Option<Routine>),
    Job { day: i32, at: u8, piece: JobHours },
    /// Days on which nothing is planned: a trip, or a rest.
    Off(i32, i32),
}

/// What the line makes of the board. `None` while it has no name.
pub fn made(plan: &Plan, line: &Line, front: i32) -> Option<Made> {
    let typed = typed(plan, line, front)?;
    let mut notes = typed.notes.clone();
    let kept = keep(plan, line, &typed, &mut notes).map(|kept| line.was.onto(plan, kept));
    let saves = line.purpose.changes();
    if saves && line.was.has_changed(plan) {
        notes.push("changed elsewhere meanwhile: what you leave alone stays as it is there".into());
    }

    let mut says: Words = Vec::new();
    let mut warn = |text: String| says.extend([(Ink::Warn, text), (Ink::Plain, " · ".into())]);
    if !typed.took.is_empty() {
        let words: Vec<String> = typed.took.iter().map(|word| format!("“{word}”")).collect();
        let what = if matches!(typed.what, What::Event { .. }) { "a time" } else { "a date" };
        warn(format!("read {} as {what} · \"quote\" the name to keep it", words.join(" ")));
    }
    if !typed.unread.is_empty() {
        warn(format!("not read as a time or date: {}", typed.unread.join(" ")));
    }
    if !notes.is_empty() {
        warn(notes.join(", "));
    }
    if let Err(why) = &kept {
        warn(why.clone());
    }
    let (mode, mut text) = describe(plan, &typed, kept.as_ref().ok());
    if typed.star && !matches!(kept, Ok(Kept::Routine(..))) {
        text += " · ★ landmark";
    }
    says.extend([(Ink::Mode, mode), (Ink::Plain, format!(" {text}"))]);
    // The weeks have been paged to a day further on than they go.
    let far = plan.days()..=plan.last_row() + 7 * (super::WEEKS_ON + 5);
    if day_of(&typed).is_some_and(|day| far.contains(&day)) {
        says.push((Ink::Plain, " · the weeks ahead have moved to it".into()));
    }
    match line.purpose {
        For::Prepare(_) => says.push((Ink::Dim, " · new".into())),
        For::Sort { entry, becomes: Becomes::Task, kind: true } if plan.dates_in_view(entry) > 1 => says.push((Ink::Warn, format!(" · from the inbox, one for each of its {} dates in view, and the rest as they come", plan.dates_in_view(entry)))),
        For::Sort { .. } => says.push((Ink::Dim, " · from the inbox".into())),
        // A task that is written over as days off is no task less.
        _ if saves && matches!(kept, Ok(Kept::Off(..))) => says.push((Ink::Dim, " · the original stays".into())),
        _ if saves => says.push((Ink::Dim, " · replaces the original".into())),
        _ => {}
    }

    let be = match (&typed.what, &kept) {
        (_, Ok(Kept::Event(event))) => Some(Be::Hours((event.start, event.end))),
        (_, Ok(Kept::Routine(routine, second))) => Some(Be::Hours((routine.start, second.as_ref().map_or(routine.end, |rest| DAY + rest.end)))),
        (_, Ok(Kept::Job { piece, .. })) => Some(Be::Hours((piece.start, piece.end))),
        (What::Task { due: Some((_, minute)), .. }, _) => Some(Be::Due(*minute)),
        (What::AllDay { .. }, _) => Some(Be::AllDay),
        _ => None,
    };
    let on = if let Ok(Kept::Job { day, .. }) = &kept { Some(*day) } else { day_of(&typed) };
    let shown = be.zip(on).map(|(be, day)| Would { day, be, title: typed.title.clone(), saves });
    let does = match kept {
        Ok(Kept::Off(day, days)) => Does::Off((day..day + days).collect()),
        Ok(kept) => {
            let after = after(plan, line.purpose, &typed, &kept);
            Does::Edit(edits(plan, line.purpose, kept), after)
        }
        Err(why) => Does::Nothing(why),
    };
    Some(Made { says, shown, does })
}

/// What the board keeps of a reading: lengths and times as it knows them, with
/// a note for each thing that is not as it was typed; or why it keeps nothing.
fn keep(plan: &Plan, line: &Line, typed: &Typed, notes: &mut Vec<String>) -> Result<Kept, String> {
    let Line { purpose, was: opened, .. } = line;
    let purpose = *purpose;
    // Only the board's own calendars can be written in.
    let calendar = typed.calendar.filter(|at| {
        let own = matches!(*at, OWN | ROUTINES | JOB);
        if let (false, Some(calendar)) = (own, plan.calendars.get(*at)) {
            notes.push(format!("“{}” is only read, so it is yours", calendar.name));
        }
        own
    });
    let job = calendar == Some(JOB);
    if let For::Job(on, at) = purpose {
        let work = plan.event(EventId::Job(on, at)).and_then(|event| event.job).is_none_or(|piece| piece.work);
        return match typed.what {
            What::Event { day, start, end, .. } => {
                if day != on {
                    notes.push("the job stays on its day".into());
                }
                Ok(Kept::Job { day: on, at, piece: JobHours { title: typed.title.clone(), start, end: end.min(DAY), work } })
            }
            _ => Err("a job with hours only, like 10-16".into()),
        };
    }
    match typed.what {
        What::Task { estimate, due, horizon, severity, prepares } => {
            let was = opened.task().filter(|_| purpose.changes());
            let new = Task { horizon: Horizon::Whenever, ..Task::new(0, "") };
            let mut task = Task { name: typed.title.clone(), due, star: typed.star, job, prepares, ..was.cloned().unwrap_or(new) };
            task.estimate = match (estimate, was.and_then(|was| was.estimate)) {
                (Some(minutes), was) if was == Some(minutes) => was,
                (Some(minutes), _) => {
                    if minutes < 15 {
                        notes.push("the board counts from 15m".into());
                    } else if minutes > DAY {
                        notes.push("the board keeps at most 24h of a task".into());
                    }
                    Some(minutes.clamp(15, DAY))
                }
                (None, Some(minutes)) => {
                    notes.push(format!("its {} stay: the board cannot clear a length yet", duration(minutes)));
                    Some(minutes)
                }
                (None, None) => None,
            };
            if due.is_none() {
                task.horizon = horizon.unwrap_or(Horizon::Week);
            }
            // A task with a date has a severity, as in the app's own dialogs;
            // one without has only what is said.
            let first_date = due.is_some() && was.is_none_or(|was| was.due.is_none());
            task.severity = severity.or(if first_date || was.is_some_and(|was| was.severity.is_some()) { Some(3) } else { None });
            Ok(Kept::Task(task))
        }
        What::Event { day, start, end, off, repeats } => {
            // What is written over a routine stays one, unless its calendar is
            // named.
            let was = opened.routine().filter(|_| purpose.changes());
            if repeats.is_none() && !off && calendar != Some(ROUTINES) && (was.is_none() || calendar.is_some()) {
                let was = opened.event().filter(|_| purpose.changes());
                // One that is left at its time stays as it is, also off the
                // quarters or without a length.
                let left = was.filter(|was| (was.day, was.start) == (day, start) && (was.end == end || typed.open && was.end == was.start));
                let span = left.map_or_else(
                    || {
                        let (from, minutes) = event_span(i64::from(start), i64::from(end - start));
                        (from, from + minutes.cast_signed())
                    },
                    |was| (was.start, was.end),
                );
                if left.is_none() && span != (start, end) {
                    notes.push("the board keeps quarters of an hour".into());
                }
                let new = Event::new(EventId::Item(0), day, 0, 0, "", OWN);
                let calendar = if job { JOB } else { OWN };
                return Ok(Kept::Event(Event { title: typed.title.clone(), day, start: span.0, end: span.1, star: typed.star, calendar, ..was.cloned().unwrap_or(new) }));
            }
            if typed.star {
                notes.push("a routine is no landmark".into());
            }
            let weekdays = match repeats {
                Some(Repeat::Daily) => EVERY_DAY,
                Some(Repeat::Weekdays) => WEEKDAYS,
                Some(Repeat::Weekly) => 1 << plan.weekday(day),
                None => was.map_or(0, |was| was.weekdays),
            };
            let (from, minutes) = match was {
                Some(was) if (was.start, was.end) == (start, end) => (start, (end - start).cast_unsigned()),
                _ => fit_length(i64::from(start), i64::from(end.min(DAY) - start)),
            };
            let first = Routine { id: was.map_or(0, |was| was.id), name: typed.title.clone(), weekdays, day, start: from, end: from + minutes.cast_signed() };
            let rest = (end > DAY).then(|| {
                let (_, minutes) = fit_length(0, i64::from(end - DAY));
                // The next morning is another weekday.
                let weekdays = (weekdays << 1 | weekdays >> 6) & EVERY_DAY;
                Routine { id: 0, weekdays, day: day + 1, start: 0, end: minutes.cast_signed(), ..first.clone() }
            });
            let whole = rest.as_ref().map_or(first.end, |rest| DAY + rest.end);
            if (first.start, whole) != (start, end) {
                notes.push("the board keeps quarters of an hour".into());
            }
            if rest.is_some() {
                notes.push("kept as two, until midnight and after it".into());
            }
            Ok(Kept::Routine(first, rest))
        }
        What::AllDay { day, days } if typed.title.eq_ignore_ascii_case("off") => Ok(Kept::Off(day, days)),
        What::AllDay { day, days } if days > 1 => Err(format!("no all-day events yet: off {}-{} leaves those days empty", plan.day_written(day), plan.day_written(day + days - 1))),
        What::AllDay { day, .. } => Err(format!("no all-day events yet: add hours, or by {}", plan.day_written(day))),
    }
}

/// A day in a sentence; one of another year with it.
fn day_said(plan: &Plan, day: i32) -> String {
    match day {
        0 => "today".into(),
        1 => "tomorrow".into(),
        _ if day.abs() > 300 => format!("{} {}", day_name(plan, day, true), plan.date(day).format("%Y")),
        _ => day_name(plan, day, true),
    }
}

/// What the line makes, in words: what it is, and the rest.
fn describe(plan: &Plan, typed: &Typed, kept: Option<&Kept>) -> (String, String) {
    let title = &typed.title;
    let hours = |start: i32, end: i32| match end {
        // The board has events without a length.
        end if end == start => clock(start),
        end if end > DAY => format!("{}–{} next day", clock(start), clock(end - DAY)),
        end => format!("{}–{}", clock(start), clock(end)),
    };
    let calendar = |at: usize| plan.calendars.get(at).map_or("Mine", |calendar| calendar.name.as_str());
    match (kept, &typed.what) {
        (Some(Kept::Event(event)), _) => ("EVENT".into(), format!("{title} · {} {} · {}", day_said(plan, event.day), hours(event.start, event.end), calendar(event.calendar))),
        (Some(Kept::Routine(routine, rest)), _) => {
            let end = rest.as_ref().map_or(routine.end, |rest| DAY + rest.end);
            let repeats = if routine.weekdays == 0 { String::new() } else { format!(" · {}", repeats(routine.weekdays)) };
            ("ROUTINE".into(), format!("{title} · {} {} · {}{repeats}", day_said(plan, routine.day), hours(routine.start, end), calendar(ROUTINES)))
        }
        (Some(Kept::Task(task)), _) => {
            let length = task.estimate.map_or("no estimate".into(), duration);
            let when = match task.due {
                Some((day, DAY)) => format!("due {}", day_said(plan, day)),
                Some((day, minute)) => format!("due {} {}", day_said(plan, day), clock(minute)),
                None => match task.horizon {
                    Horizon::Days => "within days",
                    Horizon::Week => "within a week",
                    Horizon::Month => "within a month",
                    Horizon::Whenever => "whenever",
                }
                .into(),
            };
            let mut text = format!("{title} · {length} · {when}");
            if let Some(severity) = task.severity {
                text += &format!(" · severity {severity}");
            }
            if let Some(event) = task.prepares.and_then(|id| plan.event(id)) {
                text += &format!(" · prep for {}", event.title);
            } else if let Some(word) = &typed.unmatched {
                text += &format!(" · nothing matches {word}");
            }
            ("TASK".into(), text)
        }
        (Some(Kept::Job { day, piece, .. }), _) => ("JOB".into(), format!("{title} · {} {} · {} · on this day only", day_said(plan, *day), hours(piece.start, piece.end), calendar(JOB))),
        (Some(Kept::Off(day, days)), _) => {
            let until = if *days > 1 { format!(" to {}", day_said(plan, day + days - 1)) } else { String::new() };
            (if *days > 1 { "OFF DAYS" } else { "OFF DAY" }.into(), format!("{}{until} · nothing is planned there", day_said(plan, *day)))
        }
        (None, What::AllDay { day, days }) if *days > 1 => (format!("{days} DAYS"), format!("{title} · {} to {}", day_said(plan, *day), day_said(plan, day + days - 1))),
        (None, _) => ("ALL-DAY".into(), format!("{title} · {}", day_of(typed).map_or(String::new(), |day| day_said(plan, day)))),
    }
}

/// On which weekdays a routine comes round, in words.
fn repeats(weekdays: u8) -> String {
    const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    match weekdays {
        EVERY_DAY => "daily".into(),
        WEEKDAYS => "weekdays".into(),
        _ => {
            let names: Vec<&str> = NAMES.into_iter().enumerate().filter(|(at, _)| weekdays >> at & 1 == 1).map(|(_, name)| name).collect();
            format!("every {}", names.join(" "))
        }
    }
}

/// What is said once it is there.
fn after(plan: &Plan, purpose: For, typed: &Typed, kept: &Kept) -> String {
    let done = if purpose.changes() { "Saved" } else { "Added" };
    let more = match kept {
        Kept::Task(_) | Kept::Off(..) => String::new(),
        Kept::Job { day, .. } => format!(" · {}", day_said(plan, *day)),
        Kept::Event(event) => format!(" · {}", day_said(plan, event.day)),
        Kept::Routine(routine, _) if Cadence::of(routine.weekdays) == Cadence::Once => format!(" · {}", day_said(plan, routine.day)),
        Kept::Routine(routine, _) => format!(" · {}{}", repeats(routine.weekdays), if matches!(purpose, For::Routine(_)) { ", from today on" } else { "" }),
    };
    format!("{done}: {}{more}", typed.title)
}

/// The changes that make the board as the line says.
fn edits(plan: &Plan, purpose: For, kept: Kept) -> Vec<Edit> {
    let was_task = if let For::Task(id) = purpose { plan.task(id).cloned() } else { None };
    let was_event = if let For::Event(id) = purpose { plan.event(EventId::Item(id)).cloned() } else { None };
    let was_routine = if let For::Routine(id) = purpose { plan.routine(id) } else { None };
    // What becomes something else goes when the other is there: the board may
    // refuse that one.
    let goes = match (&kept, purpose) {
        (Kept::Task(_), For::Event(id) | For::Routine(id)) | (Kept::Event(_), For::Task(id) | For::Routine(id)) | (Kept::Routine(..), For::Task(id) | For::Event(id)) => Some(Edit::Drop(id)),
        _ => None,
    };
    let mut edits = Vec::new();
    match kept {
        Kept::Task(task) => {
            // What one prepares for is a landmark.
            let event = task.prepares.filter(|event| was_task.as_ref().is_none_or(|was| was.prepares != Some(*event)));
            let star = event.and_then(|id| plan.event(id)).filter(|event| !event.star).map(|event| Edit::Star(event.id, true));
            if was_task.as_ref() != Some(&task) {
                edits.push(Edit::Task { from: was_task, to: Some(task) });
            }
            edits.extend(star);
        }
        Kept::Event(event) => {
            if let Some(was) = &was_event {
                // Its prep task stays due when it starts.
                let follow = plan.tasks.iter().filter(|task| task.prepares == Some(was.id) && task.due == Some((was.day, was.start)));
                let moved = follow.filter(|_| (was.day, was.start) != (event.day, event.start));
                edits.extend(moved.map(|task| Edit::Task { from: Some(task.clone()), to: Some(Task { due: Some((event.day, event.start)), ..task.clone() }) }));
            }
            if was_event.as_ref() != Some(&event) {
                edits.push(Edit::Event { from: was_event, to: Some(event) });
            }
        }
        Kept::Off(..) => {}
        Kept::Job { day, at, piece } => {
            let from = plan.by_hand(day);
            let mut pieces = plan.job_on(day);
            if let Some(was) = pieces.get_mut(usize::from(at)).filter(|was| **was != piece) {
                *was = piece;
                edits.push(Edit::Day { day, to: ByHand { job: Some(pieces), ..from.clone() }, from });
            }
        }
        Kept::Routine(first, rest) => {
            // The day of one that repeats is only where it was drawn.
            let same = was_routine.as_ref().is_some_and(|was| Routine { day: if first.weekdays == 0 { first.day } else { was.day }, ..first.clone() } == *was);
            if !same {
                edits.push(Edit::Routine { from: was_routine, to: Some(first) });
            }
            edits.extend(rest.map(|rest| Edit::Routine { from: None, to: Some(rest) }));
        }
    }
    edits.extend(goes);
    edits
}

// ---------------------------------------------------------------- find

/// What a search has found: tasks in the order of the list, and events, each
/// name once, by when they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub tasks: Vec<u64>,
    pub events: Vec<(EventId, i32)>,
}

impl Found {
    pub fn len(&self) -> usize {
        self.tasks.len() + self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// "2 tasks · 1 event".
    pub fn said(&self) -> String {
        format!("{} · {}", count(self.tasks.len(), "task"), count(self.events.len(), "event"))
    }
}

/// How many events a search names at most.
const EVENTS: usize = 12;

/// The words that are searched for, in small letters.
pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase().split_whitespace().map(String::from).collect()
}

/// Whether all the words are in a text.
pub fn has(text: &str, words: &[String]) -> bool {
    let text = text.to_lowercase();
    !words.is_empty() && words.iter().all(|word| text.contains(word.as_str()))
}

/// Tasks and events whose names, or whose calendar's, have all the words.
pub fn find(plan: &Plan, order: &[u64], words: &[String]) -> Found {
    let calendar = |at: usize| plan.calendars.get(at).map_or("", |calendar| calendar.name.as_str());
    let with = |name: &str, at: Option<usize>| has(&format!("{name} {}", at.map_or("", calendar)), words);
    let tasks = order.iter().copied().filter(|id| plan.task(*id).is_some_and(|task| with(&task.name, task.job.then_some(JOB)))).collect();
    let mut events: Vec<&Event> = plan.events.iter().filter(|event| event.day >= 0 && !event.is_zone() && with(&event.title, Some(event.calendar))).collect();
    events.sort_by_key(|event| (event.day, event.start));
    let mut named = std::collections::HashSet::new();
    events.retain(|event| named.insert(event.title.as_str()));
    Found { tasks, events: events.iter().take(EVENTS).map(|event| (event.id, event.day)).collect() }
}

/// What the line says while it asks for something else than an item.
pub fn asks(plan: &Plan, order: &[u64], line: &Line) -> Words {
    let mode = |mode: &str, text: String| vec![(Ink::Mode, mode.to_string()), (Ink::Plain, format!(" {text}"))];
    let warn = |text: &str| (Ink::Warn, text.to_string());
    match line.purpose {
        For::Find => {
            let words = words(&line.text);
            let found = find(plan, order, &words);
            if words.is_empty() {
                mode("FIND", "type part of a name · tasks and events · ↑ ↓ choose · Enter goes to it".into())
            } else if let Some(name) = name_of(plan, &found, line.chosen) {
                mode("FIND", format!("{} · Enter goes to {name}", found.said()))
            } else {
                vec![(Ink::Mode, "FIND".into()), (Ink::Plain, " ".into()), warn("nothing by that name")]
            }
        }
        For::Push => push_said(plan, &line.text),
        For::ShortName(id) => mode("SHORT NAME", format!("for {}, used everywhere it appears · Enter", plan.entry(id).and_then(|entry| entry.named.code.as_deref()).unwrap_or("it"))),
        For::Worked(id) => match (plan.block(id), plan::typed::amount(&line.text)) {
            (Some(block), Some(minutes)) => {
                let (done, whole) = (worked(minutes, block.minutes()), block.minutes());
                let rest = if done < whole { format!("{} is back in hand", duration(whole - done)) } else { "that is all of it".into() };
                mode("MINUTES DONE", format!("{} of {} · {rest} · Enter", duration(done), duration(whole)))
            }
            (Some(_), None) if !line.text.trim().is_empty() => vec![(Ink::Mode, "MINUTES DONE".into()), (Ink::Plain, " ".into()), warn("a length, like 20 or 1h")],
            _ => mode("MINUTES DONE", "type how long you actually worked, like 20 or 1h, then Enter".into()),
        },
        _ => Vec::new(),
    }
}

/// How much of a block of `whole` minutes counts as done after `minutes` of
/// work: the board keeps quarters.
pub fn worked(minutes: i32, whole: i32) -> i32 {
    near_quarter(minutes).clamp(15, whole.max(15))
}

/// The nearest quarter of an hour, at least one.
pub fn near_quarter(minutes: i32) -> i32 {
    ((minutes + 7).div_euclid(15) * 15).max(15)
}

/// What the task or the event that is marked is called.
pub fn name_of<'a>(plan: &'a Plan, found: &Found, chosen: usize) -> Option<&'a str> {
    match found.tasks.get(chosen) {
        Some(id) => plan.task(*id).map(|task| task.name.as_str()),
        None => plan.event(found.events.get(chosen.checked_sub(found.tasks.len())?)?.0).map(|event| event.title.as_str()),
    }
}

fn push_said(plan: &Plan, text: &str) -> Words {
    let mode = |mode: String, text: String| vec![(Ink::Mode, mode), (Ink::Plain, format!(" {text}"))];
    let Some(by) = plan::typed::amount(text).map(near_quarter) else {
        if text.trim().is_empty() {
            return mode("REFLOW".into(), "Enter moves what is behind to now · or type how far to push today, like 30".into());
        }
        return vec![(Ink::Mode, "PUSH".into()), (Ink::Plain, " ".into()), (Ink::Warn, "a length, like 30 or 1h".into())];
    };
    let late = plan.push(by);
    if late.put.is_empty() && late.back.is_empty() {
        return vec![(Ink::Mode, "REFLOW".into()), (Ink::Dim, " nothing planned is left today".into())];
    }
    let last = late.put.last().map_or(String::new(), |(_, _, end)| format!(", the last ends {}", clock(*end)));
    let mut says = mode(format!("PUSH {}", duration(by)), format!("{}{last}", if late.put.len() == 1 { "1 block moves".into() } else { format!("{} blocks move", late.put.len()) }));
    if !late.back.is_empty() {
        says.extend([(Ink::Plain, " · ".into()), (Ink::Warn, format!("{} will not fit today", late.back.len()))]);
    }
    if late.short > 0 {
        says.push((Ink::Plain, format!(" · the running block can only grow {}", duration(by - late.short))));
    }
    says.push((Ink::Plain, " · Enter".into()));
    says
}

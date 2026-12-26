//! The real board as the plain [`Plan`] the new main screen is laid out from:
//! items, blocks and routines of the board, the subscribed calendars' events
//! that this desktop does not hide, what it has marked (`marks`), and what
//! the archive knows of the last sixty days. Read only, and no window in here.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use chrono::{DateTime, Local, NaiveDate, Timelike};

use super::marks::{FeedEvent, Marks, Prepares};
use crate::archive::Archived;
use crate::console::{DAYS_BACK, Reading};
use crate::plan::edit::Routine;
use crate::plan::feeds::{Named, is_called_off, named};
use crate::plan::sorting::{Entry, OfEvent, Role, Sorting};
use crate::plan::{Block, Calendar, DAY, Event, EventId, FARTHEST, Horizon, JOB, OWN, Plan, Settings, Task, abs, one_line};
use crate::planner;
use crate::subscriptions::{FeedFilters, Overlay, OverlayEvent, Subscription};
use crate::tasks::Active;

/// Everything on the board that the screen reads.
pub struct Sources<'a> {
    pub items: &'a [Active],
    pub archive: &'a [Archived],
    pub overlay: &'a Overlay,
    pub subscriptions: &'a [Subscription],
    pub filters: &'a FeedFilters,
    pub marks: &'a Marks,
    /// Since when each calendar has been looked at here (`changes`).
    pub since: &'a BTreeMap<u64, DateTime<Local>>,
    pub now: DateTime<Local>,
}

/// The board as plain data.
pub struct Gathered {
    pub plan: Plan,
    /// The calendars' events by the ids they have in the plan, also those that
    /// are hidden here.
    pub feeds: HashMap<u64, FeedEvent>,
}

/// The plan at `sources.now`, with what repeats `ahead` days on.
pub fn plan(sources: &Sources, settings: Settings, ahead: i32) -> Gathered {
    let now = sources.now.naive_local();
    let today = now.date();
    let mut plan = Plan::new(today, (now.hour() * 60 + now.minute()) as i32, settings);
    plan.calendars = calendars(sources.subscriptions, &sources.marks.sorting);
    let at = |time: DateTime<Local>| moment(today, time);
    let ahead = ahead.max(plan.days());
    let marks = sources.marks;

    for item in sources.items {
        if let Some(routine) = routine_of(item, today) {
            plan.add_routine(&routine, ahead);
        } else if item.is_event {
            // However far ahead: a landmark is counted down to, and found.
            plan.events.extend(event_of(item, today, marks).filter(|event| event.day >= -DAYS_BACK));
        } else {
            plan.tasks.push(task_of(item, today, marks));
            for session in &item.sessions {
                let (on, start) = at(session.start);
                let minutes = session.minutes.max(planner::MIN_BLOCK_MINUTES);
                let mut block = Block::new(0, item.id, on, start, start + minutes as i32);
                marks.of_block(item.id, session).put_on(&mut block);
                // Nobody is asked about what was over before this screen was
                // there to ask.
                block.done |= marks.since.is_some_and(|since| session.start + chrono::Duration::minutes(i64::from(minutes)) <= since);
                plan.blocks.push(block);
            }
        }
    }

    // What earlier days were spent on for tasks that have left the board.
    for row in sources.archive.iter().filter(|row| !row.is_event && row.recurrence.is_none()) {
        for session in row.sessions.iter().filter(|session| session.start < row.archived_at) {
            let (on, start) = at(session.start);
            if (-DAYS_BACK..0).contains(&on) {
                let mut block = Block::new(0, row.id, on, start, start + session.minutes as i32);
                block.gone = Some((one_line(&row.name), row.importance.map(|importance| importance.min(4) + 1)));
                block.done = true;
                plan.blocks.push(block);
            }
        }
    }

    // What the days are, and the job's hours on them.
    for (date, by_hand) in marks.settled() {
        let Some(day) = i32::try_from((date - today).num_days()).ok().filter(|day| (0..ahead).contains(day)) else { continue };
        let kind = by_hand.kind.filter(|kind| *kind != plan.usual_type(day));
        plan.switched.extend(kind.map(|kind| (day, kind)));
        plan.own_job.extend(by_hand.job.clone().map(|job| (day, job)));
    }
    plan.add_job_hours(0..ahead, JOB);
    plan.old_plans = marks.kept_plans(today);

    // What the calendars say, what of it was decided, and what they have
    // changed since.
    let entries = entries(&plan, sources);
    let known: HashMap<&FeedEvent, EventId> = entries.iter().map(|entry| (&entry.by, EventId::Feed(entry.id))).collect();
    for task in &mut plan.tasks {
        task.made_of = marks.of_item(task.id).made_of.and_then(|event| known.get(&event).copied());
    }
    for event in &mut plan.events {
        let EventId::Item(id) = event.id else { continue };
        event.made_of = marks.of_item(id).made_of.and_then(|event| known.get(&event).copied());
    }
    let feeds: HashMap<u64, FeedEvent> = entries.iter().map(|entry| (entry.id, entry.by.clone())).collect();
    let prepares = |id: u64| match marks.of_item(id).prepares? {
        Prepares::Item(id) => Some(EventId::Item(id)),
        Prepares::Event(name) => known.get(&name).copied(),
    };
    let prepares: Vec<Option<EventId>> = plan.tasks.iter().map(|task| prepares(task.id)).collect();
    drop(known);
    (plan.entries, plan.sorting) = (Rc::new(entries), Rc::new(marks.sorting.clone()));
    plan.changes.clone_from(&marks.changes);
    plan.sort_out();
    // Now that the events are there: what a task prepares for.
    for (at, event) in prepares.into_iter().enumerate() {
        plan.tasks[at].prepares = event.filter(|id| plan.event(*id).is_some());
    }
    plan.key_blocks();
    Gathered { plan, feeds }
}

/// The day of a time, counted from `today`, and its minute. The board takes
/// years up to 9999, of which the minutes would be too many to count.
pub(super) fn moment(today: NaiveDate, time: DateTime<Local>) -> (i32, i32) {
    let local = time.naive_local();
    let days = (local.date() - today).num_days().clamp(-i64::from(FARTHEST), i64::from(FARTHEST));
    (days as i32, (local.hour() * 60 + local.minute()) as i32)
}

/// How soon a task without a deadline is wanted, by the board's own numbers.
const HORIZONS: [Horizon; 4] = [Horizon::Month, Horizon::Week, Horizon::Days, Horizon::Whenever];

/// The board's number for it.
pub(super) fn horizon_level(horizon: Horizon) -> u8 {
    HORIZONS.iter().position(|other| *other == horizon).unwrap_or(3) as u8
}

/// A task of the board with what this desktop has marked on it. The event it
/// prepares for is left out: that one is not in here.
pub(super) fn task_of(item: &Active, today: NaiveDate, marks: &Marks) -> Task {
    let mut task = Task::new(item.id, one_line(&item.name));
    task.severity = item.importance.map(|importance| importance.min(4) + 1);
    task.estimate = item.duration_minutes.filter(|minutes| *minutes > 0).map(|minutes| minutes as i32);
    // A deadline is a time of its day; the last one is the day's end.
    task.due = item.deadline.map(|time| moment(today, time)).map(|(day, minute)| (day, if minute == DAY - 1 { DAY } else { minute }));
    task.horizon = item.time_importance.and_then(|level| HORIZONS.get(usize::from(level)).copied()).unwrap_or(Horizon::Whenever);
    let of = marks.of_item(item.id);
    (task.star, task.job) = (of.star, of.job);
    task
}

/// An event of the user's own, with what this desktop has marked on it.
pub(super) fn event_of(item: &Active, today: NaiveDate, marks: &Marks) -> Option<Event> {
    let from = item.deadline.filter(|_| item.is_event)?;
    let (day, start) = moment(today, from);
    // Its end by the clock, so also over a change to summer time.
    let end = item.duration_minutes.map_or(start, |minutes| {
        let (on, minute) = moment(today, from + chrono::Duration::minutes(i64::from(minutes.max(planner::MIN_BLOCK_MINUTES))));
        (on - day) * DAY + minute
    });
    let mut event = Event::new(EventId::Item(item.id), day, start, end, one_line(&item.name), OWN);
    marks.put_on(&mut event);
    Some(event)
}

/// A routine's rule.
pub(super) fn routine_of(item: &Active, today: NaiveDate) -> Option<Routine> {
    let rule = item.recurrence.as_ref()?;
    let start = rule.start_minutes.clamp(0, DAY - 1);
    let day = i32::try_from((rule.anchor - today).num_days()).unwrap_or(i32::MAX);
    Some(Routine { id: item.id, name: one_line(&item.name), weekdays: rule.days, day, start, end: (start + rule.minutes as i32).min(DAY) })
}

/// The board's calendars with their colours and letters.
fn calendars(subscriptions: &[Subscription], sorting: &Sorting) -> Vec<Calendar> {
    let calendar = |name: &str, letters: &str, colour, work| Calendar { name: name.into(), letters: letters.into(), colour, work };
    let mut all = vec![
        calendar("Mine", "ME", [116, 180, 217], false),
        calendar("Routines", "RT", [139, 139, 166], false),
        calendar("Work", "WK", [207, 188, 245], true),
    ];
    let chosen = |subscription: &Subscription| sorting.calendars.get(&subscription.id).map(|of| of.letters.clone()).filter(|letters| !letters.is_empty());
    let mut taken: HashSet<String> = all.iter().map(|calendar| calendar.letters.clone()).chain(subscriptions.iter().filter_map(chosen)).collect();
    for subscription in subscriptions {
        let letters = chosen(subscription).unwrap_or_else(|| letters_for(&subscription.name, &taken));
        taken.insert(letters.clone());
        let [r, g, b, _] = subscription.color;
        all.push(Calendar { name: one_line(&subscription.name), letters, colour: [r, g, b], work: sorting.role(subscription.id) == Role::Work });
    }
    all
}

/// Two letters for a calendar: the first two of its name, or its first with
/// the next one that is still free, or with a digit.
fn letters_for(name: &str, taken: &HashSet<String>) -> String {
    let mut of: Vec<char> = name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_uppercase).collect();
    if of.is_empty() {
        of.push('C');
    }
    let first = of[0];
    let next = of[1..].iter().copied().chain('2'..='9').chain('A'..='Z');
    next.map(|second| format!("{first}{second}")).find(|pair| !taken.contains(pair)).unwrap_or_else(|| format!("{first}{first}"))
}

/// An event of a calendar in one piece, on this day, and until when or for how
/// many days it goes on.
pub(super) struct Whole<'a> {
    pub event: &'a OverlayEvent,
    pub day: i32,
    pub end: i32,
    pub days: i32,
    /// Which one it is of those that are called the same and begin together.
    pub nth: u32,
}

/// The places of the calendars that are switched on, among the plan's.
pub(super) fn places(subscriptions: &[Subscription]) -> HashMap<u64, usize> {
    subscriptions.iter().enumerate().filter(|(_, subscription)| subscription.enabled).map(|(at, subscription)| (subscription.id, JOB + 1 + at)).collect()
}

/// What the subscribed calendars say, but for what `hides` leaves out and for
/// what is called off, in order. A reader hands it over cut at midnight and one
/// day at a time: a piece that goes on where another ends is one again, and so
/// is an all-day one over several days.
pub(super) fn wholes<'a>(overlay: &'a Overlay, places: &HashMap<u64, usize>, today: NaiveDate, hides: impl Fn(&OverlayEvent) -> bool) -> Vec<Whole<'a>> {
    let mut shown: Vec<(i32, &OverlayEvent)> = overlay
        .events
        .iter()
        .filter(|event| places.contains_key(&event.subscription) && !hides(event) && !is_called_off(&event.summary))
        .filter_map(|event| Some((i32::try_from((event.day - today).num_days()).ok()?, event)))
        .filter(|(day, _)| *day >= -DAYS_BACK)
        .collect();
    shown.sort_by(|(a, x), (b, y)| (a, x.start, x.end, places[&x.subscription], &x.summary).cmp(&(b, y.start, y.end, places[&y.subscription], &y.summary)));
    let mut wholes: Vec<Whole> = Vec::with_capacity(shown.len());
    // Those that each run of days could still go on from: two of one name may
    // go on side by side.
    let mut running: HashMap<(u64, bool, &str), Vec<usize>> = HashMap::new();
    let mut twins: HashMap<(u64, bool, &str, i32, i32), u32> = HashMap::new();
    for (day, event) in shown {
        let run = running.entry((event.subscription, event.all_day, event.summary.as_str())).or_default();
        run.retain(|at| wholes[*at].day + wholes[*at].days >= day);
        // An all-day one goes on where it ended yesterday; another one at
        // midnight, if that is not longer than the night: the same evening.
        let goes_on = |last: &Whole| if event.all_day { last.day + last.days == day } else { event.start == 0 && event.end < DAY / 2 && last.end == DAY && last.day + 1 == day };
        if let Some(last) = run.iter().find(|at| goes_on(&wholes[**at])).map(|at| &mut wholes[*at]) {
            if event.all_day {
                last.days += 1;
            } else {
                last.end = DAY + event.end;
            }
            continue;
        }
        run.push(wholes.len());
        let nth = twins.entry((event.subscription, event.all_day, event.summary.as_str(), day, event.start)).or_default();
        wholes.push(Whole { event, day, end: event.end, days: 1, nth: *nth });
        *nth += 1;
    }
    wholes
}

/// The calendars' entries, without what the app's filters hide; and those that
/// a calendar no longer has, while the user has not seen that.
fn entries(plan: &Plan, sources: &Sources) -> Vec<Entry> {
    let (places, marks) = (places(sources.subscriptions), sources.marks);
    let marked: HashMap<&FeedEvent, OfEvent> = marks.events().collect();
    let marked = |by: &FeedEvent| marked.get(by).copied().unwrap_or_default();
    // A name is read once, however often it comes.
    let mut names: HashMap<(&str, &str), Named> = HashMap::new();
    let mut entries: Vec<Entry> = Vec::new();
    for Whole { event, day, end, days, nth } in wholes(sources.overlay, &places, plan.today, |event| sources.filters.hides(event)) {
        let (start, end) = if event.all_day { plan.settings.window } else { (event.start, end) };
        let (summary, location) = (event.summary.as_str(), event.location.trim());
        let named = names.entry((summary, location)).or_insert_with(|| named(summary, location)).clone();
        let by = FeedEvent { calendar: event.subscription, title: event.summary.clone(), day: event.day, start: event.start, nth };
        let mut entry = Entry {
            id: Entry::id_of(&by, event.all_day),
            calendar: places[&event.subscription],
            day,
            start,
            end,
            all_day: event.all_day,
            days,
            frames: !event.all_day && (event.free || event.is_background()),
            place: if named.room.is_empty() { one_line(location) } else { named.room.clone() },
            named,
            marked: marked(&by),
            note: None,
            waited: false,
            gone: false,
            by,
        };
        entry.waited = sources.since.get(&event.subscription).is_some_and(|since| {
            let (since, due) = (moment(plan.today, *since), entry.due());
            abs(due.0, due.1) > abs(since.0, since.1)
        });
        entries.push(entry);
    }
    let there: HashSet<u64> = entries.iter().map(|entry| entry.id).collect();
    for changed in marks.changes.iter().filter(|changed| changed.was.is_none()) {
        let day = i32::try_from((changed.entry.day - plan.today).num_days()).ok();
        let (Some(&calendar), Some(day)) = (places.get(&changed.entry.calendar), day) else { continue };
        let entry = Entry::remembered(changed.entry.clone(), changed.end, calendar, day);
        if day >= -DAYS_BACK && !there.contains(&entry.id) {
            entries.push(Entry { marked: marked(&entry.by), ..entry });
        }
    }
    entries
}

/// An hour of the forecast as the relay reports it: its local time, its
/// temperature and its WMO code.
pub struct Hour<'a> {
    pub time: &'a str,
    pub degrees: f64,
    pub code: i32,
}

/// The readings of today and tomorrow, every second hour of the window. Each
/// hour is taken by its own date: a report kept over midnight begins with
/// yesterday.
pub fn weather<'a>(hours: impl Iterator<Item = Hour<'a>>, today: NaiveDate, window: (i32, i32)) -> [Vec<Reading>; 2] {
    let mut days = [Vec::new(), Vec::new()];
    for hour in hours {
        let Ok(time) = chrono::NaiveDateTime::parse_from_str(hour.time, "%Y-%m-%dT%H:%M") else { continue };
        let at = time.hour() as i32 * 60;
        let Some(day) = usize::try_from((time.date() - today).num_days()).ok().filter(|day| *day < 2) else { continue };
        if (window.0..window.1).contains(&at) && (at - window.0) % 120 == 0 {
            days[day].push(Reading { hour: at / 60, degrees: hour.degrees.round() as i32, sky: sky(hour.code) });
        }
    }
    days
}

/// The sky in one short word. A clear one is always "clear": beside weekday
/// names "sun" would read as Sunday.
pub fn sky(code: i32) -> &'static str {
    match code {
        0 | 1 => "clear",
        45 | 48 => "fog",
        51..=67 | 80..=82 => "rain",
        71..=77 | 85 | 86 => "snow",
        95.. => "storm",
        _ => "cloud",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::Outcome;
    use crate::subscriptions::FeedFilter;
    use crate::plan::{Cadence, EVERY_DAY};
    use crate::tasks::{Recurrence, Session};
    use chrono::TimeZone;

    /// Friday, 18 December 2026, 13:13.
    fn now() -> DateTime<Local> {
        at(18, 13, 13)
    }

    fn at(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, day, hour, minute, 0).single().unwrap()
    }

    fn item(id: u64, name: &str) -> Active {
        Active { id, importance: None, time_importance: None, name: name.into(), created: at(1, 9, 0), deadline: None, is_event: false, sessions: Vec::new(), planned_start: None, duration_minutes: None, recurrence: None }
    }

    fn feed(id: u64, name: &str, enabled: bool) -> Subscription {
        Subscription { id, name: name.into(), url: String::new(), color: [10, 20, 30, 255], enabled }
    }

    fn entry(subscription: u64, day: u32, start: i32, end: i32, summary: &str) -> OverlayEvent {
        OverlayEvent { subscription, day: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(), start, end, all_day: false, free: false, summary: summary.into(), location: " Room 1 ".into(), description: String::new() }
    }

    fn gathered(items: Vec<Active>, archive: Vec<Archived>, events: Vec<OverlayEvent>, filters: FeedFilters) -> Plan {
        marked(items, archive, events, filters, &Marks::default()).plan
    }

    fn marked(items: Vec<Active>, archive: Vec<Archived>, events: Vec<OverlayEvent>, filters: FeedFilters, marks: &Marks) -> Gathered {
        let overlay = Overlay { events, ..Overlay::default() };
        let subscriptions = [feed(7, "Lectures", true), feed(8, "Lessons", false), feed(9, "Leisure", true)];
        plan(&Sources { items: &items, archive: &archive, overlay: &overlay, subscriptions: &subscriptions, filters: &filters, marks, since: &BTreeMap::new(), now: now() }, Settings::default(), 0)
    }

    /// Tasks keep what the board knows of them; what it does not know is not
    /// made up: no severity is none, and no horizon is no hurry.
    #[test]
    fn a_task_is_what_the_board_says() {
        let mut dated = item(1, "report");
        (dated.importance, dated.deadline, dated.duration_minutes) = (Some(4), Some(at(21, 12, 0)), Some(90));
        dated.sessions = vec![Session { start: at(19, 10, 0), minutes: 45 }, Session { start: at(17, 9, 0), minutes: 5 }];
        let mut wish = item(2, "wish");
        wish.time_importance = Some(1);
        let mut last = item(3, "by the day's end");
        last.deadline = Some(at(18, 23, 59));
        let plan = gathered(vec![dated, wish, last, item(4, "bare")], vec![], vec![], FeedFilters::default());
        assert_eq!((plan.today.to_string().as_str(), plan.now), ("2026-12-18", 793));
        let [dated, wish, last, bare] = &plan.tasks[..] else { panic!("four tasks") };
        assert_eq!((dated.severity, dated.due, dated.estimate), (Some(5), Some((3, 720)), Some(90)));
        assert_eq!((wish.severity, wish.horizon, bare.horizon, bare.severity), (None, Horizon::Week, Horizon::Whenever, None));
        assert_eq!(last.due, Some((0, 1440)));
        assert_eq!(plan.blocks.iter().map(|b| (b.task, b.day, b.start, b.end)).collect::<Vec<_>>(), [(1, 1, 600, 645), (1, -1, 540, 555)], "at least a quarter of an hour");
    }

    /// Own events run on past midnight in one piece; one without a length is
    /// there, but takes no time.
    #[test]
    fn an_event_runs_on_past_midnight() {
        let mut party = item(1, "party");
        (party.is_event, party.deadline, party.duration_minutes) = (true, Some(at(18, 22, 0)), Some(240));
        let mut bell = item(2, "bell");
        (bell.is_event, bell.deadline) = (true, Some(at(19, 9, 0)));
        let plan = gathered(vec![party, bell], vec![], vec![], FeedFilters::default());
        assert_eq!((plan.events[0].day, plan.events[0].start, plan.events[0].end), (0, 1320, 1560));
        let none = |_: u64| false;
        assert_eq!(plan.busy(1, &none, false), [(0, 120)], "until two in the morning; the bell takes nothing");
        assert_eq!(plan.items_on(1), 1);
    }

    /// Routines fall on their days from today on, and how often they come
    /// decides how loud they are.
    #[test]
    fn routines_come_round() {
        let rule = |id, name: &str, days, anchor| {
            let mut item = item(id, name);
            item.recurrence = Some(Recurrence { days, anchor: NaiveDate::from_ymd_opt(2026, 12, anchor).unwrap(), start_minutes: 1320, minutes: 180 });
            item
        };
        let items = vec![rule(1, "sleep", EVERY_DAY, 1), rule(2, "work", 0b1_1111, 1), rule(3, "class", 0b10, 1), rule(4, "once", 0, 20)];
        let plan = gathered(items, vec![], vec![], FeedFilters::default());
        let days = |id| plan.events.iter().filter(|e| e.id == EventId::Item(id)).map(|e| e.day).collect::<Vec<_>>();
        assert_eq!(days(1).len(), 45);
        assert_eq!(days(3)[..2], [4, 11], "Tuesdays");
        assert_eq!(days(4), [2]);
        let cadence = |id| plan.events.iter().find(|e| e.id == EventId::Item(id)).and_then(|e| e.routine);
        assert_eq!([1, 2, 3, 4].map(cadence), [Some(Cadence::Daily), Some(Cadence::Daily), Some(Cadence::Weekly), Some(Cadence::Once)]);
        assert_eq!(plan.events[0].end, DAY, "a routine ends by midnight");
    }

    /// Of the calendars only what is switched on and not hidden; pieces cut at
    /// midnight, and an all-day event's days, are one event again; free time
    /// and half a day or more are backdrops.
    #[test]
    fn a_calendars_events_are_put_together_again() {
        let mut trip: Vec<OverlayEvent> = (22..=25).map(|day| OverlayEvent { all_day: true, ..entry(7, day, 0, 1440, "trip") }).collect();
        trip.push(OverlayEvent { all_day: true, ..entry(7, 27, 0, 1440, "trip") });
        let mut events = vec![
            entry(7, 18, 1320, 1440, "late film"),
            entry(7, 19, 0, 90, "late film"),
            entry(8, 19, 600, 660, "of a calendar that is off"),
            entry(9, 19, 600, 660, "hidden"),
            entry(9, 20, 480, 1200, "course period"),
            OverlayEvent { free: true, ..entry(9, 20, 600, 660, "maybe") },
            entry(9, 21, 600, 660, "lecture"),
        ];
        events.extend(trip);
        let mut filters = FeedFilters::default();
        filters.feeds.insert(9, FeedFilter { titles: vec!["Hidden".into()], containing: vec![] });
        let plan = gathered(vec![], vec![], events, filters);
        let film = plan.events.iter().find(|e| e.title == "late film").unwrap();
        assert_eq!((film.day, film.start, film.end, film.place.as_str()), (0, 1320, 1530, "Room 1"));
        assert_eq!(plan.events.iter().filter(|e| e.title == "late film").count(), 1);
        assert!(!plan.events.iter().any(|e| e.title.starts_with("of a") || e.title == "hidden"));
        let trips: Vec<_> = plan.events.iter().filter(|e| e.all_day).map(|e| (e.day, e.days)).collect();
        assert_eq!(trips, [(4, 4), (9, 1)], "a day between them makes two");
        let backdrops: Vec<_> = plan.events.iter().filter(|e| e.backdrop).map(|e| e.title.as_str()).collect();
        assert_eq!(backdrops, ["course period", "maybe"]);
        assert_eq!(plan.calendars.iter().map(|c| c.letters.as_str()).collect::<Vec<_>>(), ["ME", "RT", "WK", "LE", "LS", "LI"]);
        let typed = |line| plan.read(line, 0, None).and_then(|read| read.calendar);
        assert_eq!((typed("report 2h @work"), typed("walk 1h @mine")), (Some(JOB), Some(OWN)), "a typed line finds them by name");
    }

    /// Earlier days show the blocks of tasks that have left the board, as
    /// done; time that was planned after they left is not among them.
    #[test]
    fn earlier_days_know_the_archive() {
        let mut done = item(5, "old report");
        done.importance = Some(2);
        done.sessions = vec![Session { start: at(16, 10, 0), minutes: 60 }, Session { start: at(17, 10, 0), minutes: 60 }, Session { start: at(20, 10, 0), minutes: 60 }];
        let row = Archived::retire(done, Outcome::Finished, at(16, 12, 0));
        let plan = gathered(vec![], vec![row], vec![], FeedFilters::default());
        assert_eq!(plan.blocks.len(), 1);
        let block = &plan.blocks[0];
        assert_eq!((block.day, block.done, block.gone.clone()), (-2, true, Some(("old report".into(), Some(3)))));
    }

    /// What this desktop has marked is on the plan; what ended before it could
    /// ask counts as done, and a hidden event goes with its night.
    #[test]
    fn the_marks_are_on_the_plan() {
        use super::super::marks::OfBlock;
        let mut task = item(1, "report");
        let sessions = [(16, 9, 60), (17, 9, 60), (18, 12, 30), (21, 9, 60)].map(|(day, hour, minutes)| Session { start: at(day, hour, 0), minutes });
        task.sessions = sessions.to_vec();
        let mut dinner = item(2, "dinner");
        (dinner.is_event, dinner.deadline, dinner.duration_minutes) = (true, Some(at(19, 18, 0)), Some(60));
        let mut marks = Marks::from(at(16, 12, 0));
        marks.mark_block(1, sessions[1].start, 60, OfBlock { done: true, ..OfBlock::default() });
        marks.mark_block(1, sessions[3].start, 45, OfBlock { planner: true, ..OfBlock::default() });
        marks.mark_item(2, |mark| (mark.star, mark.backdrop) = (true, true));
        let events = || vec![entry(7, 18, 1320, 1440, "late film"), entry(7, 19, 0, 90, "late film"), entry(7, 21, 480, 1200, "period")];
        let film = marked(vec![], vec![], events(), FeedFilters::default(), &marks);
        let name = |title: &str| film.feeds.values().find(|feed| feed.title == title).unwrap().clone();
        marks.mark_event(&name("late film"), |mark| mark.hidden = true);
        marks.mark_event(&name("period"), |mark| mark.backdrop = Some(false));
        let gathered = marked(vec![task, dinner], vec![], events(), FeedFilters::default(), &marks);
        let plan = &gathered.plan;
        assert_eq!(plan.blocks.iter().map(|b| (b.done, b.by_planner)).collect::<Vec<_>>(), [(true, false), (true, false), (false, false), (false, false)], "a mark of another length is not this one's");
        assert_eq!(plan.waiting().iter().map(|b| b.day).collect::<Vec<_>>(), [0, 3], "today's, and the one the period now lies on");
        assert_eq!(plan.events.iter().map(|e| (e.title.as_str(), e.star, e.backdrop)).collect::<Vec<_>>(), [("dinner", true, true), ("period", false, false)]);
        assert_eq!(gathered.feeds.len(), 2, "the hidden one is still known");
    }

    /// A landmark is counted down to from any distance, the board's own as well
    /// as a calendar's, and what is far ahead is found by its name. A deadline
    /// in a year that nobody plans for takes nothing down.
    #[test]
    fn what_is_far_ahead_is_known() {
        let mut exam = item(2, "Exam in Statistics");
        (exam.is_event, exam.deadline, exam.duration_minutes) = (true, Local.with_ymd_and_hms(2027, 4, 14, 9, 0, 0).single(), Some(180));
        let mut never = item(3, "tax for the year 9999");
        (never.deadline, never.duration_minutes) = (Local.with_ymd_and_hms(9999, 12, 31, 23, 59, 0).single(), Some(60));
        let far = OverlayEvent { day: NaiveDate::from_ymd_opt(2027, 5, 20).unwrap(), ..entry(7, 18, 600, 720, "Defence") };
        let mut marks = Marks::from(at(16, 12, 0));
        marks.mark_item(2, |mark| mark.star = true);
        let events = || vec![far.clone(), entry(7, 21, 600, 660, "Seminar")];
        let first = marked(vec![], vec![], events(), FeedFilters::default(), &marks);
        let defence = first.feeds.values().find(|feed| feed.title == "Defence").unwrap().clone();
        marks.mark_event(&defence, |mark| mark.star = Some(true));
        let plan = marked(vec![exam, never], vec![], events(), FeedFilters::default(), &marks).plan;
        assert_eq!(crate::console::landmarks(&plan).iter().map(|mark| (mark.title.as_str(), mark.day)).collect::<Vec<_>>(), [("Exam in Statistics", 117), ("Defence", 153)]);
        let found = crate::console::line::find(&plan, &[3], &["defence".to_string()]);
        assert_eq!(found.events.iter().map(|(_, day)| *day).collect::<Vec<_>>(), [153]);
        let load = plan.load();
        assert_eq!((plan.task(3).unwrap().due, load.short), (Some((FARTHEST, DAY)), 0));
        let (edits, _) = crate::console::offer::Offer::fill(&plan, 1, crate::plan::planner::Fill::Room, None).unwrap().accept(&plan, 0);
        assert!(edits.len() <= 1);
    }

    /// Two letters each, never the same twice.
    #[test]
    fn calendars_get_two_letters_each() {
        let mut taken: HashSet<String> = ["ME", "RT", "WK"].map(String::from).into();
        let mut next = |name: &str| {
            let letters = letters_for(name, &taken);
            assert!(taken.insert(letters.clone()), "{name}: {letters} is free");
            letters
        };
        assert_eq!(["Meetings", "Me", "Work", "Älä!", "", "1:1", "Work"].map(&mut next), ["MT", "M2", "WO", "ÄL", "C2", "11", "WR"]);
    }

    /// The forecast by each hour's own date, every second hour of the window.
    #[test]
    fn a_report_kept_over_midnight_shows_no_yesterday() {
        let times = ["2026-12-17T08:00", "2026-12-18T07:00", "2026-12-18T08:00", "2026-12-18T09:00", "2026-12-18T10:00", "2026-12-19T22:00", "2026-12-20T08:00", "nonsense"];
        let hours = times.iter().map(|time| Hour { time, degrees: -2.6, code: 73 });
        let [today, tomorrow] = weather(hours, now().date_naive(), (480, 1440));
        assert_eq!(today.iter().map(|r| (r.hour, r.degrees, r.sky)).collect::<Vec<_>>(), [(8, -3, "snow"), (10, -3, "snow")]);
        assert_eq!(tomorrow.len(), 1);
        assert_eq!([0, 2, 45, 61, 81, 75, 95, -1].map(sky), ["clear", "cloud", "fog", "rain", "rain", "snow", "storm", "cloud"]);
    }
}

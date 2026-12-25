//! What is not on the main screen itself (CONSOLE, DOCUMENTATION.md §14.19):
//! the page with the settings and the page with the archive, as plain data.
//! What can be set and to what, what gives way when it is, and what the pages
//! say. How they look is `skin::console::page`'s.

use chrono::{DateTime, Local, NaiveDate};

use super::desk::{Page, Press};
use super::offer::a_kind;
use super::{WEEKDAYS, clock, duration};
use crate::archive::{ArchiveKey, Archived, Outcome};
use crate::plan::edit::Routine;
use crate::plan::sorting::{Becomes, OfCalendar, Role, Rule, Sorting};
use crate::plan::{DAY, DayType, EVERY_DAY, Office, Remote, Settings, WEEKDAYS as WORKDAYS};

/// One thing that can be set, each a box with a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Setting {
    /// The hours a day row shows.
    WindowFrom,
    WindowTo,
    /// The most work in a day.
    Limit,
    /// What a weekday usually is, Monday first.
    Weekday(u8),
    /// An office day: leaving, the office from and to, home.
    Leave,
    Arrive,
    Depart,
    Home,
    /// A remote day: the daily, and how long the job goes on.
    Daily,
    Length,
    /// Before the night off, and around blocks.
    Quiet,
    Breath,
    Night,
    NightFrom,
    NightTo,
    /// What this calendar's entries are used for until they are sorted.
    Role(u64),
}

/// What holds now, which the boxes of the page show.
#[derive(Clone, Copy)]
pub struct Holds<'a> {
    pub settings: &'a Settings,
    pub sorting: &'a Sorting,
    pub calendars: &'a [OnPage],
}

/// How a role is called.
fn role_said(role: Role) -> &'static str {
    match role {
        Role::Block => "blocks time",
        Role::Work => "is the job’s",
        Role::Show => "shown as a backdrop",
        Role::Task => "becomes tasks",
        Role::Own => "my own entries",
    }
}

impl Setting {
    pub fn value(self, holds: Holds) -> i32 {
        let of = holds.settings;
        match self {
            Setting::WindowFrom => of.window.0,
            Setting::WindowTo => of.window.1,
            Setting::Limit => of.limit.min(DAY),
            Setting::Weekday(day) => DayType::ALL.iter().position(|kind| *kind == of.week[usize::from(day)]).unwrap_or(0) as i32,
            Setting::Leave => of.office.leave,
            Setting::Arrive => of.office.from,
            Setting::Depart => of.office.to,
            Setting::Home => of.office.home,
            Setting::Daily => of.remote.from,
            Setting::Length => of.remote.len,
            Setting::Quiet => of.quiet,
            Setting::Breath => of.breath,
            Setting::Night => i32::from(of.night.on),
            Setting::NightFrom => of.night.from,
            Setting::NightTo => of.night.to,
            Setting::Role(calendar) => Role::ALL.iter().position(|role| *role == holds.sorting.role(calendar)).unwrap_or(0) as i32,
        }
    }

    /// What it can be, in order: each value and how it is written. The one that
    /// holds is always among them, for the file can say more than the page.
    pub fn choices(self, of: Holds) -> Vec<(i32, String)> {
        let every = |from: i32, to: i32, step: usize| (from..=to).step_by(step).collect::<Vec<i32>>();
        let mut values = match self {
            Setting::WindowFrom => every(240, 720, 60),
            Setting::WindowTo => every(1080, DAY, 60),
            Setting::Limit => vec![120, 180, 240, 300, 360, 420, 480, 600, 720, DAY],
            Setting::Weekday(_) => every(0, 3, 1),
            Setting::Leave | Setting::Arrive | Setting::Daily => every(if self == Setting::Leave { 300 } else { 360 }, 1080, 15),
            Setting::Depart => every(600, 1320, 15),
            Setting::Home => every(600, 1410, 15),
            Setting::Length => every(30, 480, 30),
            Setting::Quiet => vec![0, 60, 90, 120, 180, 240],
            Setting::Breath => vec![0, 5, 10, 15, 20, 30],
            Setting::Night => return vec![(1, "on".into()), (0, "off".into())],
            Setting::NightFrom | Setting::NightTo => every(0, 1380, 60),
            Setting::Role(_) => every(0, Role::ALL.len() as i32 - 1, 1),
        };
        let now = self.value(of);
        if !values.contains(&now) {
            values.push(now);
            values.sort_unstable();
        }
        values.into_iter().map(|value| (value, self.words(value))).collect()
    }

    /// How a value is written.
    pub fn words(self, value: i32) -> String {
        match self {
            Setting::Limit if value >= DAY => "no limit".into(),
            Setting::Limit if value % 60 == 0 => format!("{} h", value / 60),
            Setting::Quiet if value == 0 => "none".into(),
            Setting::Limit | Setting::Length | Setting::Quiet => duration(value),
            Setting::Breath => if value == 0 { "none".into() } else { format!("{value} min") },
            Setting::Weekday(_) => DayType::ALL.get(value as usize).map_or("", |kind| kind.name()).into(),
            Setting::Night => if value == 1 { "on" } else { "off" }.into(),
            Setting::Role(_) => Role::ALL.get(value as usize).map_or("", |role| role_said(*role)).into(),
            _ => clock(value),
        }
    }

    /// The settings with this one chosen. The four times of an office day stay
    /// in their order: the others give way to the one that was changed.
    pub fn choose(self, of: &Settings, value: i32) -> Settings {
        let mut to = *of;
        let Office { leave, from, to: until, home } = of.office;
        match self {
            Setting::WindowFrom | Setting::WindowTo => {
                let window = if self == Setting::WindowFrom { (value, of.window.1) } else { (of.window.0, value) };
                if window.1 - window.0 >= 360 {
                    to.window = window;
                }
            }
            Setting::Limit => to.limit = value,
            Setting::Weekday(day) => to.week[usize::from(day)] = DayType::ALL.get(value as usize).copied().unwrap_or(DayType::Free),
            Setting::Leave => to.office = in_order(value, from.max(value), until, home),
            Setting::Arrive => to.office = in_order(leave.min(value), value, until, home),
            Setting::Depart => to.office = in_order(leave.min(value - 15), from.min(value - 15), value, home),
            Setting::Home => to.office = in_order(leave.min(value - 15), from.min(value - 15), until.min(value), value),
            Setting::Daily => to.remote = Remote { from: value, len: of.remote.len.min(DAY - value) },
            Setting::Length => to.remote.len = value.min(DAY - of.remote.from),
            Setting::Quiet => to.quiet = value,
            Setting::Breath => to.breath = value,
            Setting::Night => to.night.on = value == 1,
            Setting::NightFrom if value != of.night.to => to.night.from = value,
            Setting::NightTo if value != of.night.from => to.night.to = value,
            Setting::NightFrom | Setting::NightTo | Setting::Role(_) => {}
        }
        to
    }

    /// What holds for the calendars with this one chosen, where it is theirs.
    pub fn sort(self, of: &Sorting, value: i32) -> Option<Sorting> {
        let Setting::Role(id) = self else { return None };
        let mut to = of.clone();
        let calendar = to.calendars.entry(id).or_default();
        calendar.role = *Role::ALL.get(value as usize)?;
        if *calendar == OfCalendar::default() {
            to.calendars.remove(&id);
        }
        Some(to)
    }

    /// What is said after it was changed, where that means more than the box
    /// itself shows.
    pub fn says(self, to: &Settings) -> Option<String> {
        let what = match self {
            Setting::Weekday(day) => format!("{} is now usually {} day", WEEKDAYS[usize::from(day)], a_kind(to.week[usize::from(day)])),
            Setting::Leave | Setting::Arrive | Setting::Depart | Setting::Home | Setting::Daily | Setting::Length => "Job hours changed from today on".into(),
            _ => return None,
        };
        Some(format!("{what} · g replans the board around it"))
    }
}

/// An office day whose times come after each other, a quarter of an hour in the
/// office at least.
fn in_order(leave: i32, from: i32, to: i32, home: i32) -> Office {
    let to = to.max(from + 15);
    Office { leave: leave.min(from), from, to, home: home.max(to) }
}

/// A piece of a line on a page.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Words(String),
    /// The same, set strong.
    Strong(String),
    Dim(String),
    Pick(Setting),
    Push(Button, String),
}

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    /// Writes a routine out in the typed line, and takes one off the board.
    EditRoutine(u64),
    RemoveRoutine(u64),
    /// Forgets the rule for the inbox at this place.
    RemoveRule(usize),
    /// The app's own windows: everything else that can be set, and the archive
    /// with its search.
    Others,
    Search,
}

/// Something that is written on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// A calendar's two letters, and the words that make landmarks in it.
    Letters(u64),
    Stars(u64),
}

impl Field {
    pub fn value<'a>(self, holds: Holds<'a>) -> &'a str {
        match self {
            Field::Letters(id) => holds.calendars.iter().find(|calendar| calendar.of == Ok(id)).map_or("", |calendar| calendar.letters.as_str()),
            Field::Stars(id) => holds.sorting.calendars.get(&id).map_or("", |of| of.stars.as_str()),
        }
    }

    /// What holds with `text` written there, or why it cannot be.
    pub fn write(self, holds: Holds, text: &str) -> Result<Sorting, String> {
        let mut to = holds.sorting.clone();
        let (Field::Letters(id) | Field::Stars(id)) = self;
        let calendar = to.calendars.entry(id).or_default();
        match self {
            // Without any it has the first of its name again.
            Field::Letters(_) if text.trim().is_empty() => calendar.letters.clear(),
            Field::Letters(_) => {
                let letters: String = text.trim().to_uppercase();
                if letters.chars().count() != 2 || !letters.chars().all(char::is_alphanumeric) {
                    return Err("A calendar has two letters or digits on the board".into());
                }
                if let Some(other) = holds.calendars.iter().find(|other| other.of != Ok(id) && other.letters == letters) {
                    return Err(format!("{letters} is what {} has already", other.name));
                }
                calendar.letters = letters;
            }
            Field::Stars(_) => calendar.stars = text.trim().to_lowercase().chars().take(200).collect(),
        }
        if *calendar == OfCalendar::default() {
            to.calendars.remove(&id);
        }
        Ok(to)
    }
}

/// Something on a page that answers: a box with a list, a button, or words
/// that can be written over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Pick(Setting),
    Push(Button),
    Write(Field),
}

/// A part of a page's section, one under the other.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// What it is about, as long as it needs: words, some of them strong.
    About(Vec<(bool, String)>),
    /// Words and boxes on a line.
    Line(Vec<Piece>),
    /// A box for each weekday, under its name.
    Week,
    Calendar(OnPage),
    /// Cells of a table, each column as wide as its widest.
    Cells(Vec<Vec<Piece>>),
    /// "none yet".
    Nothing(&'static str),
}

/// A calendar as the page has it.
#[derive(Clone, Debug, PartialEq)]
pub struct OnPage {
    /// Its place among the plan's, for its colour.
    pub at: usize,
    pub letters: String,
    pub name: String,
    /// The subscription it is, whose entries can be used for this or that; or
    /// what else is in it.
    pub of: Result<u64, &'static str>,
}

/// A part of a page under a heading.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

/// On which days a routine comes round, in words.
pub fn days_said(weekdays: u8) -> String {
    let named: Vec<&str> = (0..7).filter(|day| weekdays & 1 << day != 0).map(|day| WEEKDAYS[day]).collect();
    match weekdays {
        EVERY_DAY => "daily".into(),
        WORKDAYS => "weekdays".into(),
        _ if named.len() == 1 => format!("weekly on {}", named[0]),
        _ => named.join(", "),
    }
}

/// The page with the settings, in its two columns.
pub fn settings(bedtime: i32, calendars: &[OnPage], routines: &[Routine], rules: &[Rule]) -> [Vec<Section>; 2] {
    let about = |text: &str| Row::About(vec![(false, text.to_string())]);
    let words = |text: &str| Piece::Words(text.to_string());
    let line = |pieces: Vec<Piece>| Row::Line(pieces);
    use Setting::*;
    let left = vec![
        Section {
            title: "Day window",
            rows: vec![
                about("The hours every day row shows, all at one scale. Anything earlier is listed under the day’s name; if the window ends before midnight, anything later is listed at the right end."),
                line(vec![words("From "), Piece::Pick(WindowFrom), words(" to "), Piece::Pick(WindowTo)]),
            ],
        },
        Section {
            title: "Workload",
            rows: vec![
                about("The most work you count on in one day, your job included: its hours and your work meetings count against it, and what is left is what f, g and the load view can use for tasks. Other events do not count against it."),
                line(vec![words("At most "), Piece::Pick(Limit), words(" of work a day")]),
            ],
        },
        Section {
            title: "Your week",
            rows: vec![
                Row::About(vec![
                    (false, "What kind of day each day usually is. The job’s hours are taken time and count against your daily limit. Switch a single day from its label on the board, or with ".into()),
                    (true, "d".into()),
                    (false, "; on a single day, right-click the job to make it longer, shorter or none.".into()),
                ]),
                Row::Week,
                line(vec![words("An office day: leave at "), Piece::Pick(Leave), words(", office "), Piece::Pick(Arrive), words(" to "), Piece::Pick(Depart), words(", and home by "), Piece::Pick(Home)]),
                line(vec![words("A remote day: the daily at "), Piece::Pick(Daily), words(", then job for about "), Piece::Pick(Length)]),
                line(vec![
                    words("Quiet evening: nothing that can wait in the last "),
                    Piece::Pick(Quiet),
                    words(&format!(" before your night off ({}), so the evening stays open", clock(bedtime))),
                ]),
            ],
        },
        Section {
            title: "Breathing room",
            rows: vec![
                about("When p or f puts a block on the board, it keeps this much free time after the block and next to every event, for breaks, food and getting places. Blocks you place yourself can still sit edge to edge."),
                line(vec![Piece::Pick(Breath)]),
            ],
        },
        Section {
            title: "Cues",
            rows: vec![about("Five minutes before something starts, at its start, and near the end of a block, the Next up window turns amber and pulses. Nothing pops up, and nothing makes a sound.")],
        },
    ];

    let mut mine = vec![about("The role decides what an imported item does before you have looked at it. The word stars matching items as landmarks when you accept them.")];
    mine.extend(calendars.iter().cloned().map(Row::Calendar));
    let mut spoken = vec![Row::About(vec![
        (false, "Time that is spoken for, made by typing ".into()),
        (true, "off".into()),
        (false, " with hours, or hours with ".into()),
        (true, "every tue".into()),
        (false, ", ".into()),
        (true, "daily".into()),
        (false, " or ".into()),
        (true, "weekdays".into()),
        (false, ". Removing a rule also removes its coming occurrences.".into()),
    ])];
    let cells = |routine: &Routine| {
        let hours = format!("{}–{}", clock(routine.start), clock(routine.end));
        let buttons = vec![Piece::Push(Button::EditRoutine(routine.id), "edit".into()), Piece::Push(Button::RemoveRoutine(routine.id), "remove".into())];
        vec![vec![Piece::Strong(routine.name.clone())], vec![Piece::Words(days_said(routine.weekdays))], vec![Piece::Words(hours)], buttons]
    };
    spoken.extend(routines.iter().map(cells).map(Row::Cells));
    if routines.is_empty() {
        spoken.push(Row::Nothing("none yet"));
    }
    let mut imports = vec![about("Made by your decisions in the inbox. A rule handles every item of its kind, now and with every later fetch. Removing one does not undo what it already did.")];
    let rule = |(at, rule): (usize, &Rule)| {
        let (how, minutes) = (&rule.how, |minutes: i32| if minutes > 0 { format!(" · {}", duration(minutes)) } else { String::new() });
        let does = match how.becomes {
            Becomes::Attend => "attend, blocks time".into(),
            Becomes::Backdrop => "backdrop".into(),
            Becomes::Skip => "skip".into(),
            Becomes::Task => format!("task{}", minutes(how.estimate)),
            Becomes::Event if how.own_hours => "event, at the hours in its name".into(),
            Becomes::Event => format!("event{}", minutes(how.length)),
            Becomes::Both => format!("event + its task{}", minutes(how.estimate)),
        };
        vec![vec![Piece::Strong(rule.label.clone())], vec![Piece::Words(does)], vec![Piece::Dim(format!("used {}×", rule.used))], vec![Piece::Push(Button::RemoveRule(at), "remove".into())]]
    };
    imports.extend(rules.iter().enumerate().map(rule).map(Row::Cells));
    if rules.is_empty() {
        imports.push(Row::Nothing("none yet"));
    }
    let right = vec![
        Section {
            title: "Night",
            rows: vec![
                about("From this hour the picture stays darker, and while nobody uses the screen it goes quiet: the picture sinks, the glow calms, and only the clock, Next Up and alerts stay bright. A key, a click or moving the mouse wakes it for two minutes; that first key or click only wakes it."),
                line(vec![Piece::Pick(Night), words(" from "), Piece::Pick(NightFrom), words(" to "), Piece::Pick(NightTo)]),
            ],
        },
        Section { title: "Calendars", rows: mine },
        Section { title: "Routines", rows: spoken },
        Section { title: "Import rules", rows: imports },
        Section {
            title: "Everything else",
            rows: vec![
                about("The window, the picture behind the board, the skins, sync and its devices, which calendars there are and their colours, the place of the weather. And the archive as a list to search in."),
                line(vec![Piece::Push(Button::Others, "Other settings…".into()), Piece::Push(Button::Search, "Search the archive…".into())]),
            ],
        },
    ];
    [left, right]
}

/// What of a page answers, in the order in which Tab goes through it.
pub fn controls(sections: &[Vec<Section>; 2]) -> Vec<Control> {
    let of = |piece: &Piece| match piece {
        Piece::Pick(setting) => Some(Control::Pick(*setting)),
        Piece::Push(button, _) => Some(Control::Push(*button)),
        Piece::Words(_) | Piece::Strong(_) | Piece::Dim(_) => None,
    };
    let mut all = Vec::new();
    for row in sections.iter().flatten().flat_map(|section| &section.rows) {
        match row {
            Row::Line(pieces) => all.extend(pieces.iter().filter_map(of)),
            Row::Cells(cells) => all.extend(cells.iter().flatten().filter_map(of)),
            Row::Week => all.extend((0..7).map(|day| Control::Pick(Setting::Weekday(day)))),
            Row::Calendar(OnPage { of: Ok(id), .. }) => all.extend([Control::Write(Field::Letters(*id)), Control::Pick(Setting::Role(*id)), Control::Write(Field::Stars(*id))]),
            Row::About(_) | Row::Calendar(_) | Row::Nothing(_) => {}
        }
    }
    all
}

// ---------------------------------------------------------------- the keys

/// How many choices of a list show at once.
pub const CHOICES: usize = 16;

/// A page that is open, and where on it the keys are.
#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub page: Page,
    /// The settings: the control the keys act on, and the list it has opened.
    pub at: Option<usize>,
    pub list: Option<List>,
    /// What is being written at that control, which has the keyboard then.
    pub writes: Option<String>,
    /// The archive: the row the keys act on, and whether that one is asked
    /// about; the second `f` forgets it.
    pub row: usize,
    pub forgets: bool,
}

/// An open list: what it sets, the choice that is marked, and the first that
/// shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct List {
    pub setting: Setting,
    pub marked: usize,
    pub first: usize,
}

/// What a page holds while a key is pressed.
pub struct Contents<'a> {
    pub controls: &'a [Control],
    pub holds: Holds<'a>,
    /// How many rows the archive has.
    pub rows: usize,
}

/// What a key or the mouse asked a page for.
#[derive(Clone, Debug, PartialEq)]
pub enum Does {
    /// Only what is shown has changed, if anything.
    Shown,
    Close,
    /// The last change is to be taken back.
    Undo,
    /// This one is to be set to this.
    Set(Setting, i32),
    /// This is to stand there.
    Write(Field, String),
    Push(Button),
    /// The archive's row at this place goes back on the board, or away for good.
    PutBack(usize),
    Forget(usize),
}

impl List {
    /// The list of what `setting` can be, open at what holds.
    pub fn of(setting: Setting, holds: Holds) -> List {
        let choices = setting.choices(holds);
        let marked = choices.iter().position(|(value, _)| *value == setting.value(holds)).unwrap_or(0);
        let first = marked.saturating_sub(CHOICES / 2).min(choices.len().saturating_sub(CHOICES));
        List { setting, marked, first }
    }

    /// Marks the choice `by` further, and brings it into sight.
    fn step(&mut self, by: isize, of: usize) {
        self.marked = self.marked.saturating_add_signed(by).min(of.saturating_sub(1));
        self.first = self.first.clamp((self.marked + 1).saturating_sub(CHOICES), self.marked);
    }

    /// Shows the choices `by` further down.
    pub fn scroll(&mut self, by: isize, holds: Holds) {
        let last = self.setting.choices(holds).len().saturating_sub(CHOICES);
        self.first = self.first.saturating_add_signed(by).min(last);
    }
}

impl Open {
    pub fn new(page: Page) -> Open {
        Open { page, at: None, list: None, writes: None, row: 0, forgets: false }
    }

    /// The page has other `controls` now than `before`: the keys stay on the one
    /// they were on, and what is written goes where it was begun, or nowhere.
    pub fn moved(&mut self, before: &[Control], controls: &[Control]) {
        if before == controls {
            return;
        }
        self.at = self.at.and_then(|at| before.get(at)).and_then(|was| controls.iter().position(|control| control == was));
        if self.at.is_none() {
            (self.list, self.writes) = (None, None);
        }
    }

    /// The archive has other `rows` now than `before`: the keys stay on the row
    /// they were on. Where that has left, nothing is asked about any more.
    pub fn follow(&mut self, before: &[ArchiveRow], rows: &[ArchiveRow]) {
        let on = before.get(self.row).and_then(|was| rows.iter().position(|row| row.key == was.key));
        self.forgets &= on.is_some();
        self.row = on.unwrap_or(self.row);
    }

    /// What a key does on the page. It closes on the key that opened it, and on
    /// Escape; an open list owns the keys, and so does what is being written.
    pub fn press(&mut self, key: Press, on: &Contents) -> Does {
        let asked = std::mem::take(&mut self.forgets);
        if self.writes.is_some() {
            return match key {
                Press::Enter => self.written(on),
                Press::Tab | Press::BackTab => {
                    let does = self.written(on);
                    self.step(key, on);
                    does
                }
                Press::Escape => {
                    self.writes = None;
                    Does::Shown
                }
                _ => Does::Shown,
            };
        }
        if let Some(list) = &mut self.list {
            let choices = list.setting.choices(on.holds);
            match key {
                Press::Up => list.step(-1, choices.len()),
                Press::Down => list.step(1, choices.len()),
                Press::Nearer => list.step(1 - CHOICES as isize, choices.len()),
                Press::Further => list.step(CHOICES as isize - 1, choices.len()),
                Press::Enter => {
                    let (setting, value) = (list.setting, choices.get(list.marked).map(|(value, _)| *value));
                    self.list = None;
                    return value.map_or(Does::Shown, |value| Does::Set(setting, value));
                }
                Press::Escape | Press::Tab | Press::BackTab => self.list = None,
                _ => {}
            }
            if matches!(key, Press::Tab | Press::BackTab) {
                self.step(key, on);
            }
            return Does::Shown;
        }
        match (self.page, key) {
            (_, Press::Escape) | (Page::Settings, Press::Key('s')) | (Page::Archive, Press::Key('a')) => return Does::Close,
            (_, Press::Key('u')) => return Does::Undo,
            (Page::Settings, Press::Tab | Press::BackTab) => self.step(key, on),
            (Page::Settings, Press::Up | Press::Down | Press::Enter) => {
                match (self.at.and_then(|at| on.controls.get(at)), key) {
                    (Some(Control::Pick(setting)), Press::Enter) => self.list = Some(List::of(*setting, on.holds)),
                    (Some(Control::Push(button)), Press::Enter) => return Does::Push(*button),
                    (Some(Control::Write(field)), Press::Enter) => self.writes = Some(field.value(on.holds).into()),
                    // The next or the one before, without the list.
                    (Some(Control::Pick(setting)), _) => {
                        let mut list = List::of(*setting, on.holds);
                        let (choices, was) = (setting.choices(on.holds), list.marked);
                        list.step(if key == Press::Down { 1 } else { -1 }, choices.len());
                        if list.marked != was {
                            return Does::Set(*setting, choices[list.marked].0);
                        }
                    }
                    _ => {}
                }
            }
            (Page::Archive, _) if on.rows > 0 => {
                self.row = self.row.min(on.rows - 1);
                match key {
                    Press::Down | Press::Key('j') => self.row = (self.row + 1) % on.rows,
                    Press::Up | Press::Key('k') => self.row = (self.row + on.rows - 1) % on.rows,
                    Press::Further => self.row = (self.row + ROWS).min(on.rows - 1),
                    Press::Nearer => self.row = self.row.saturating_sub(ROWS),
                    Press::Key('r') => return Does::PutBack(self.row),
                    // It asks once.
                    Press::Key('f') if asked => return Does::Forget(self.row),
                    Press::Key('f') => self.forgets = true,
                    _ => {}
                }
            }
            _ => {}
        }
        Does::Shown
    }

    /// The next control, or the one before; after the last comes the first.
    /// One for words is written in at once.
    fn step(&mut self, key: Press, on: &Contents) {
        let of = on.controls.len();
        self.at = match (self.at.filter(|at| *at < of), key) {
            _ if of == 0 => None,
            (None, Press::Tab) => Some(0),
            (None, _) => Some(of - 1),
            (Some(at), Press::Tab) => Some((at + 1) % of),
            (Some(at), _) => Some((at + of - 1) % of),
        };
        self.writes = self.at.and_then(|at| if let Control::Write(field) = on.controls[at] { Some(field.value(on.holds).into()) } else { None });
    }

    /// Ends the writing, and what was written holds.
    pub fn written(&mut self, on: &Contents) -> Does {
        let field = self.at.and_then(|at| on.controls.get(at));
        match (field, self.writes.take()) {
            (Some(Control::Write(field)), Some(text)) if field.value(on.holds) != text => Does::Write(*field, text),
            _ => Does::Shown,
        }
    }
}

/// How many rows of the archive Page Down goes on.
const ROWS: usize = 20;

// ---------------------------------------------------------------- the archive

/// What was finished or dropped.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveRow {
    pub key: ArchiveKey,
    pub name: String,
    /// 1 to 5, or none.
    pub severity: Option<u8>,
    pub dropped: bool,
    /// "event" or "routine", for what was no task.
    pub kind: Option<&'static str>,
    /// "today", "Wed 16 Dec".
    pub day: String,
    pub estimate: Option<i32>,
    pub spent: i32,
}

impl ArchiveRow {
    /// Time spent as a part of the estimate.
    pub fn ratio(&self) -> Option<f32> {
        self.estimate.filter(|estimate| *estimate > 0 && self.spent > 0).map(|estimate| self.spent as f32 / estimate as f32)
    }
}

/// Whether the page shows a row. An event that is over left the board by
/// itself: only those that were dropped are there, for they can be wanted back.
pub fn is_kept(row: &Archived) -> bool {
    row.outcome == Outcome::Dropped || !(row.is_event || row.is_routine())
}

/// The archive's rows, the latest first.
pub fn archive(entries: &[Archived], today: NaiveDate) -> Vec<ArchiveRow> {
    let mut rows: Vec<&Archived> = entries.iter().filter(|row| is_kept(row)).collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.archived_at));
    let day = |at: DateTime<Local>| {
        let date = at.date_naive();
        if date == today { "today".to_string() } else { date.format(if chrono::Datelike::year(&date) == chrono::Datelike::year(&today) { "%a %-d %b" } else { "%-d %b %Y" }).to_string() }
    };
    let row = |row: &Archived| ArchiveRow {
        key: row.key(),
        name: crate::plan::one_line(&row.name),
        severity: row.importance.map(|importance| importance.min(4) + 1),
        dropped: row.outcome == Outcome::Dropped,
        kind: if row.is_routine() { Some("routine") } else { row.is_event.then_some("event") },
        day: day(row.archived_at),
        estimate: row.duration_minutes.filter(|minutes| *minutes > 0 && !row.is_event).map(|minutes| minutes as i32),
        // Time that was still ahead when it left the board was not spent.
        spent: row.sessions.iter().filter(|session| session.start < row.archived_at).map(|session| session.minutes as i32).sum(),
    };
    rows.into_iter().map(row).collect()
}

/// How many of the latest rows say how estimates run.
const RECENT: usize = 50;

/// How estimates run, in pieces of which some are strong: "Across the 8 most
/// recent with both numbers, the work took 1.36× your estimate. ..."
pub fn estimates_said(rows: &[ArchiveRow]) -> Vec<(bool, String)> {
    let both: Vec<(i32, i32)> = rows.iter().filter(|row| row.ratio().is_some()).filter_map(|row| Some((row.estimate?, row.spent))).take(RECENT).collect();
    if both.is_empty() {
        return vec![(false, "Finish a few tasks that have estimates, and this will show how your estimates compare with the time you spent.".into())];
    }
    let (estimated, spent) = both.iter().fold((0, 0), |(estimated, spent), (e, s)| (estimated + e, spent + s));
    let ratio = f64::from(spent) / f64::from(estimated);
    // Two hours by that measure, to five minutes.
    let really = (120.0 * ratio / 5.0).round() as i32 * 5;
    let many = if both.len() == 1 { "In the one with both numbers".to_string() } else { format!("Across the {} most recent with both numbers", both.len()) };
    vec![
        (false, format!("{many}, the work took ")),
        (true, format!("{ratio:.2}×")),
        (false, " your estimate. A task you estimate at 2h has really taken about ".into()),
        (true, duration(really)),
        (false, ".".into()),
    ]
}

/// "8 finished · 2 dropped".
pub fn archive_title(rows: &[ArchiveRow]) -> String {
    let dropped = rows.iter().filter(|row| row.dropped).count();
    let finished = format!("{} finished", rows.len() - dropped);
    if dropped > 0 { format!("{finished} · {dropped} dropped") } else { finished }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::sorting::{How, Kind};
    use crate::tasks::Session;
    use chrono::TimeZone;

    fn holds(settings: &Settings) -> Holds<'_> {
        static NONE: std::sync::OnceLock<Sorting> = std::sync::OnceLock::new();
        Holds { settings, sorting: NONE.get_or_init(Sorting::default), calendars: &[] }
    }

    /// Whatever is chosen, in whatever order, the settings stay such that the
    /// file and the planner can keep them.
    #[test]
    fn every_choice_leaves_the_settings_whole() {
        let all = [
            Setting::WindowFrom, Setting::WindowTo, Setting::Limit, Setting::Weekday(0), Setting::Weekday(6), Setting::Leave, Setting::Arrive, Setting::Depart,
            Setting::Home, Setting::Daily, Setting::Length, Setting::Quiet, Setting::Breath, Setting::Night, Setting::NightFrom, Setting::NightTo,
        ];
        let mut settings = Settings::default();
        let mut dice = 7u64;
        for _ in 0..4000 {
            dice = dice.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            let setting = all[(dice >> 33) as usize % all.len()];
            let choices = setting.choices(holds(&settings));
            assert!(choices.iter().any(|(value, _)| *value == setting.value(holds(&settings))), "{setting:?} has what holds");
            let (value, words) = &choices[(dice >> 45) as usize % choices.len()];
            assert_eq!((&setting.words(*value), words.is_empty()), (words, false));
            let to = setting.choose(&settings, *value);
            let Office { leave, from, to: until, home } = to.office;
            assert!(leave <= from && from + 15 <= until && until <= home && leave >= 0 && home <= DAY, "{setting:?} {words}: {:?}", to.office);
            assert!(to.remote.len >= 15 && to.remote.from + to.remote.len <= DAY && to.window.1 - to.window.0 >= 360 && to.night.from != to.night.to, "{to:?}");
            // The file gives back exactly this.
            let written: Vec<(&str, String)> = super::super::days::written(&to).into_iter().map(|(key, value)| (key, value.to_string().trim().to_string())).collect();
            let read = super::super::days::read(|key| written.iter().find(|(other, _)| *other == key).map(|(_, value)| value.as_str()));
            assert_eq!(read, to, "after {setting:?} {words}");
            settings = to;
        }
    }

    /// The times of an office day push each other along, and only as far as
    /// they must.
    #[test]
    fn the_office_times_give_way_to_the_one_that_changed() {
        let of = Settings::default();
        let office = |setting: Setting, value| {
            let Office { leave, from, to, home } = setting.choose(&of, value).office;
            [leave, from, to, home].map(clock)
        };
        assert_eq!(office(Setting::Leave, 630), ["10:30", "10:30", "16:00", "16:45"]);
        assert_eq!(office(Setting::Arrive, 540), ["09:00", "09:00", "16:00", "16:45"]);
        assert_eq!(office(Setting::Arrive, 1020), ["09:30", "17:00", "17:15", "17:15"]);
        assert_eq!(office(Setting::Depart, 1050), ["09:30", "10:00", "17:30", "17:30"]);
        assert_eq!(office(Setting::Home, 900), ["09:30", "10:00", "15:00", "15:00"]);
        assert_eq!(office(Setting::Home, 600), ["09:30", "09:45", "10:00", "10:00"]);
        let to = Setting::Weekday(2).choose(&of, 0);
        assert_eq!(Setting::Weekday(2).says(&to).as_deref(), Some("Wed is now usually an office day · g replans the board around it"));
        assert_eq!((Setting::Breath.says(&to), Setting::Limit.words(420), Setting::Limit.words(450)), (None, "7 h".into(), "7h30".into()));
    }

    fn boxes(open: &mut Open, settings: &Settings, keys: &[Press]) -> Does {
        let sections = super::settings(1320, &[], &[Routine { id: 7, name: "Lunch".into(), weekdays: EVERY_DAY, day: 0, start: 720, end: 765 }], &[]);
        let controls = controls(&sections);
        keys.iter().map(|key| open.press(*key, &Contents { controls: &controls, holds: holds(settings), rows: 0 })).last().unwrap_or(Does::Shown)
    }

    /// A calendar's role, letters and words, without the mouse. What is written
    /// holds once the keys go on; Escape leaves it as it was.
    #[test]
    fn the_calendars_answer_the_keys() {
        use Press::{Down, Enter, Escape, Key, Tab};
        let settings = Settings::default();
        let calendar = |at: usize, letters: &str, name: &str, of| OnPage { at, letters: letters.into(), name: name.into(), of };
        let calendars = [calendar(0, "ME", "Mine", Err("what you add yourself")), calendar(3, "LE", "Lectures", Ok(41)), calendar(4, "CL", "Club", Ok(7))];
        let mut sorting = Sorting::default();
        let rule = |label: &str, becomes, estimate| Rule { kind: Kind { calendar: 41, due: false, code: None, shape: label.into() }, label: label.into(), how: How { becomes, estimate, length: 0, own_hours: false }, used: 3 };
        sorting.rules = vec![rule("Lab #", Becomes::Both, 90), rule("Fair", Becomes::Skip, 0)];
        let sections = super::settings(1320, &calendars, &[], &sorting.rules);
        let said: Vec<String> = sections[1]
            .iter()
            .filter(|section| section.title == "Import rules")
            .flat_map(|section| &section.rows)
            .filter_map(|row| if let Row::Cells(cells) = row { Some(cells) } else { None })
            .map(|cells| cells.concat().iter().map(|piece| if let Piece::Strong(text) | Piece::Words(text) | Piece::Dim(text) | Piece::Push(_, text) = piece { text.as_str() } else { "" }).collect::<Vec<_>>().join(" | "))
            .collect();
        assert_eq!(said, ["Lab # | event + its task · 1h30 | used 3× | remove", "Fair | skip | used 3× | remove"]);
        let controls = controls(&sections);
        let first = controls.iter().position(|control| *control == Control::Write(Field::Letters(41))).unwrap();
        assert_eq!(controls[first..first + 6], [Control::Write(Field::Letters(41)), Control::Pick(Setting::Role(41)), Control::Write(Field::Stars(41)), Control::Write(Field::Letters(7)), Control::Pick(Setting::Role(7)), Control::Write(Field::Stars(7))]);
        assert_eq!(controls.iter().filter(|control| matches!(control, Control::Push(Button::RemoveRule(_)))).count(), 2);

        let mut open = Open { at: Some(first - 1), ..Open::new(Page::Settings) };
        let press = |open: &mut Open, sorting: &Sorting, key| open.press(key, &Contents { controls: &controls, holds: Holds { settings: &settings, sorting, calendars: &calendars }, rows: 0 });
        let holds = |sorting| Holds { settings: &settings, sorting, calendars: &calendars };
        assert_eq!((press(&mut open, &sorting, Tab), open.writes.as_deref()), (Does::Shown, Some("LE")), "Tab writes at once");
        assert_eq!((press(&mut open, &sorting, Key('s')), press(&mut open, &sorting, Key('u')), open.writes.is_some()), (Does::Shown, Does::Shown, true), "letters are not keys now");
        open.writes = Some("xq".into());
        assert_eq!((press(&mut open, &sorting, Escape), open.writes.take(), open.at), (Does::Shown, None, Some(first)));
        press(&mut open, &sorting, Enter);
        open.writes = Some(" xq".into());
        assert_eq!(press(&mut open, &sorting, Tab), Does::Write(Field::Letters(41), " xq".into()));
        let sorting = Field::Letters(41).write(holds(&sorting), " xq").unwrap();
        assert_eq!(sorting.calendars[&41].letters, "XQ");
        for (text, says) in [("cl", "CL is what Club has already"), ("ME", "ME is what Mine has already"), ("q", "A calendar has two letters or digits on the board"), ("q-", "A calendar has two letters or digits on the board")] {
            assert_eq!(Field::Letters(41).write(holds(&sorting), text), Err(says.into()));
        }
        assert_eq!(Field::Letters(41).write(holds(&sorting), "").unwrap().calendars.len(), 0, "the first of its name again");
        // Its role, from the list or without it.
        assert_eq!((press(&mut open, &sorting, Down), open.writes.is_some()), (Does::Set(Setting::Role(41), 1), false));
        assert_eq!(Setting::Role(41).sort(&sorting, 4).unwrap().role(41), Role::Own);
        assert_eq!(Setting::Role(7).choices(holds(&sorting)).iter().map(|(_, words)| words.as_str()).collect::<Vec<_>>(), ["blocks time", "is the job’s", "shown as a backdrop", "becomes tasks", "my own entries"]);
        // The words that star, as they are compared.
        assert_eq!((press(&mut open, &sorting, Tab), open.writes.replace("Exam, Tentti ".into()).as_deref()), (Does::Shown, Some("")));
        assert_eq!((press(&mut open, &sorting, Enter), open.writes.take()), (Does::Write(Field::Stars(41), "Exam, Tentti ".into()), None));
        assert_eq!(Field::Stars(41).write(holds(&sorting), "Exam, Tentti ").unwrap().calendars[&41].stars, "exam, tentti");
    }

    /// Everything on the page with the settings can be reached and changed
    /// without the mouse.
    #[test]
    fn the_settings_answer_the_keys() {
        use Press::{BackTab, Down, Enter, Escape, Further, Key, Tab, Up};
        let settings = Settings::default();
        let mut open = Open::new(Page::Settings);
        assert_eq!((boxes(&mut open, &settings, &[Down]), open.at), (Does::Shown, None), "nothing has the keys yet");
        assert_eq!((boxes(&mut open, &settings, &[Tab, Tab]), open.at), (Does::Shown, Some(1)));
        assert_eq!(boxes(&mut open, &settings, &[Up]), Does::Set(Setting::WindowTo, 1380));
        assert_eq!(boxes(&mut open, &settings, &[Down]), Does::Shown, "24:00 is the last");
        // The list opens at what holds, and owns the keys.
        assert_eq!((boxes(&mut open, &settings, &[Tab, Enter]), open.list), (Does::Shown, Some(List { setting: Setting::Limit, marked: 5, first: 0 })));
        assert_eq!((boxes(&mut open, &settings, &[Key('s'), Key('u')]), open.list.is_some()), (Does::Shown, true));
        assert_eq!((boxes(&mut open, &settings, &[Down, Down, Enter]), open.list), (Does::Set(Setting::Limit, 600), None));
        assert_eq!((boxes(&mut open, &settings, &[Enter, Down, Escape]), open.list, open.at), (Does::Shown, None, Some(2)), "Escape closes the list alone");
        // A long one goes along with the mark.
        let mut list = List::of(Setting::Leave, holds(&settings));
        let of = Setting::Leave.choices(holds(&settings)).len();
        assert_eq!((list.marked, list.first), (18, 10));
        list.step(CHOICES as isize, of);
        assert_eq!((list.marked, list.first), (34, 19));
        list.step(-99, of);
        assert_eq!((list.marked, list.first), (0, 0));
        list.step(99, of);
        assert_eq!((list.marked, list.first), (of - 1, of - CHOICES));
        // Back over the first to the last: the buttons.
        open.at = None;
        assert_eq!(boxes(&mut open, &settings, &[BackTab, Enter]), Does::Push(Button::Search));
        assert_eq!(boxes(&mut open, &settings, &[BackTab, BackTab, Enter]), Does::Push(Button::RemoveRoutine(7)));
        assert_eq!(boxes(&mut open, &settings, &[Further]), Does::Shown);
        assert_eq!(boxes(&mut open, &settings, &[Key('u')]), Does::Undo);
        assert_eq!([Key('s'), Escape, Key('a')].map(|key| boxes(&mut open, &settings, &[key])), [Does::Close, Does::Close, Does::Shown]);
    }

    /// When another device takes a calendar away, or a routine, the keys stay
    /// where they were, and what is being written is not another calendar's.
    #[test]
    fn what_is_written_stays_with_its_field() {
        let of = |ids: &[u64]| ids.iter().flat_map(|id| [Control::Write(Field::Letters(*id)), Control::Pick(Setting::Role(*id)), Control::Write(Field::Stars(*id))]).collect::<Vec<_>>();
        let (before, less) = (of(&[41, 42, 43]), of(&[42, 43]));
        let open = Open { at: Some(5), writes: Some("exam".into()), ..Open::new(Page::Settings) };
        let mut page = open.clone();
        page.moved(&before, &before);
        assert_eq!(page, open);
        page.moved(&before, &less);
        assert_eq!((page.at, page.writes.as_deref()), (Some(2), Some("exam")), "the stars of 42");
        page.moved(&less, &of(&[43]));
        assert_eq!((page.at, page.writes), (None, None));
    }

    /// The archive goes round with `j` and `k`, and forgets only what was asked
    /// about just before.
    #[test]
    fn the_archive_asks_once_before_it_forgets() {
        use Press::{Down, Escape, Further, Key, Up};
        let settings = Settings::default();
        let mut open = Open::new(Page::Archive);
        let mut press = |keys: &[Press], rows: usize| {
            let does = keys.iter().map(|key| open.press(*key, &Contents { controls: &[], holds: holds(&settings), rows })).last().unwrap_or(Does::Shown);
            (does, open.row, open.forgets)
        };
        assert_eq!(press(&[Key('j'), Key('j')], 3), (Does::Shown, 2, false));
        assert_eq!(press(&[Down], 3), (Does::Shown, 0, false));
        assert_eq!(press(&[Up, Key('r')], 3), (Does::PutBack(2), 2, false));
        assert_eq!(press(&[Key('f')], 2), (Does::Shown, 1, true), "a row is gone");
        assert_eq!(press(&[Key('f')], 2), (Does::Forget(1), 1, false));
        assert_eq!(press(&[Key('f'), Key('k'), Key('f')], 2), (Does::Shown, 0, true), "asked again for another row");
        assert_eq!(press(&[Further, Key('u')], 90), (Does::Undo, 20, false));
        assert_eq!(press(&[Key('j'), Key('r'), Key('f')], 0), (Does::Shown, 20, false), "nothing in it");
        assert_eq!([Key('a'), Escape, Key('s')].map(|key| press(&[key], 9).0), [Does::Close, Does::Close, Does::Shown]);
    }

    #[test]
    fn a_routines_days_are_said_shortly() {
        assert_eq!([0b111_1111, 0b001_1111, 0b000_0010, 0b100_1000].map(days_said), ["daily", "weekdays", "weekly on Tue", "Thu, Sun"]);
    }

    /// The handover's own archive gives the handover's sentence; an event that
    /// is over is not there, one that was dropped is.
    #[test]
    fn the_archive_says_how_estimates_run() {
        let at = |day, hour| Local.with_ymd_and_hms(2026, 12, day, hour, 0, 0).single().unwrap();
        let row = |id: u64, day, estimate: u32, spent: u32| Archived {
            id,
            name: format!("task {id}"),
            created: at(1, 9),
            deadline: None,
            is_event: false,
            importance: Some(3),
            time_importance: None,
            sessions: vec![Session { start: at(day, 9), minutes: spent }, Session { start: at(28, 9), minutes: 60 }],
            duration_minutes: Some(estimate),
            recurrence: None,
            archived_at: at(day, 18),
            outcome: Outcome::Finished,
        };
        let numbers = [(16, 180, 260), (15, 120, 190), (15, 30, 25), (13, 120, 150), (12, 30, 30), (11, 60, 95), (9, 20, 15), (8, 10, 10)];
        let mut entries: Vec<Archived> = numbers.iter().enumerate().map(|(n, (day, estimate, spent))| row(n as u64 + 1, *day, *estimate, *spent)).collect();
        entries.push(Archived { is_event: true, name: "a lecture".into(), ..row(20, 17, 60, 0) });
        entries.push(Archived { is_event: true, name: "a dinner".into(), outcome: Outcome::Dropped, sessions: Vec::new(), ..row(21, 18, 60, 0) });
        let rows = archive(&entries, at(18, 13).date_naive());
        assert_eq!((rows.len(), archive_title(&rows)), (9, "8 finished · 1 dropped".to_string()));
        assert_eq!((rows[0].name.as_str(), rows[0].kind, rows[0].day.as_str(), rows[0].estimate), ("a dinner", Some("event"), "today", None));
        assert_eq!((rows[1].day.as_str(), rows[1].severity, rows[1].estimate, rows[1].spent), ("Wed 16 Dec", Some(4), Some(180), 260), "what was still planned was not spent");
        let said: String = estimates_said(&rows).into_iter().map(|(_, text)| text).collect();
        assert_eq!(said, "Across the 8 most recent with both numbers, the work took 1.36× your estimate. A task you estimate at 2h has really taken about 2h45.");
        assert!(estimates_said(&[])[0].1.starts_with("Finish a few tasks"));
    }
}

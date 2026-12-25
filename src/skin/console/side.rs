//! CONSOLE's top band and side column, painted: the clock, Next up, the
//! landmarks, load, the task list and the grounds of the rest; and the keys on
//! the windows' strips, with the small menu. Positions are the handover's own
//! measurements, in the stage's points.

use egui::Color32;

use super::board::{PAPER, key_cap, letters_ink, segments, severity};
use super::plates::Level;
use super::soft::Halo;
use super::{
    AMBER, AMBER_LINE, AMBER_TEXT, DIM, ETCHED, ETCHED_LIT, FAINT, Frame, GLASS_NOTES, GLASS_SIDE, GLASS_TOP, LEGEND, LEGEND_LARGE, MONO, MONO_SEMI, Pen, TEXT, WHITE, WORD, WORD_SEMI, ink, plate, set, strip, strong, ticks, words,
};
use crate::console::inbox::Card;
use crate::console::line::Ink;
use crate::console::{Alert, BOARD_TOP, Changed, Cues, EventRow, HEADING, Headline, InSight, Landmark, ListRow, MONTHS, StripKey, TaskRow, Urgency, clock as at_clock, day_name, duration, moment, rough};
use crate::plan::{Calendar, Load, Plan};

/// The windows whose place never changes.
pub const LANDMARKS: Frame = Frame::new(993.0, 2.0, 456.0, 90.0, 20.0);
pub const NOTES: Frame = Frame::new(1455.0, 970.0, 463.0, 106.0, 20.0).lit(Level::Quiet);

/// How tall Load is at rest.
pub const LOAD_AT_REST: f32 = 110.0;

/// The side column's upper windows, 6 apart: the typed line's and Load as tall
/// as what is in them, the tasks with all that is left above the notes.
pub fn column(taskdeck: f32, load: f32) -> [Frame; 3] {
    let y = 2.0 + taskdeck + 6.0;
    let tasks = y + load + 6.0;
    [Frame::new(1455.0, 2.0, 463.0, taskdeck, 20.0), Frame::new(1455.0, y, 463.0, load, 20.0), Frame::new(1455.0, tasks, 463.0, NOTES.y - 6.0 - tasks, 20.0)]
}

/// What a window's strip says beside its legend.
#[derive(Clone, Copy, Default)]
pub struct Beside<'a> {
    /// In the legend's own type: a count.
    pub count: &'a str,
    /// In small words, after it, so far on: what stands before them.
    pub note: &'a str,
    pub room: f32,
    /// Where the strip's keys start, if it has any.
    pub keys: Option<f32>,
    /// How much lower the legend sits.
    pub sink: f32,
    /// The metal of the strip turns to these colours, from the left over 55 %
    /// of its length to the right.
    pub turns: Option<[Color32; 3]>,
    /// The writing on it steps back so far.
    pub dim: f32,
}

/// A window with its plate, its glass and its strip. Returns where the note
/// starts and ends.
pub fn window(pen: &Pen, frame: &Frame, legend: &str, code: &str, glass: Color32, lit: bool, beside: Beside) -> (f32, f32) {
    plate(pen, frame);
    let [x, y, w, h] = frame.screen();
    pen.fill(x, y, w, h, glass);
    if let Some([left, middle, right]) = beside.turns {
        pen.across(x, frame.y + 3.0, w * 0.55, frame.strip, left, middle);
        pen.across(x + w * 0.55, frame.y + 3.0, w * 0.45, frame.strip, middle, right);
    }
    let pen = &pen.faded(1.0 - beside.dim);
    let mut end = strip(pen, frame, legend, code, lit, beside.sink);
    let ink = if lit { ETCHED_LIT } else { ETCHED };
    let gap = pen.width(" ", LEGEND_LARGE);
    if !beside.count.is_empty() {
        end = pen.etched(end + gap, frame.y + 17.0 + beside.sink, &beside.count.to_uppercase(), LEGEND_LARGE, ink, 0.4);
    }
    let from = end + 8.0;
    if !beside.note.is_empty() || beside.room > 0.0 {
        end = pen.etched(from + beside.room, frame.y + 17.0, beside.note, set(WORD, 11.0).spaced(0.22), Color32::from_rgb(188, 194, 200), 0.4);
    }
    ticks(pen, frame.y + 10.0, end + 10.0, beside.keys.map_or(frame.x + frame.w - 62.0, |keys| keys - 10.0));
    (from, end)
}

// ---------------------------------------------------------------- the typed line's window

/// The line under the typed line: what the keys act on, or what just happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// At rest: the first keys to know.
    Keys(Vec<Hint>),
    /// "IN HAND" and what is.
    Mode(&'static str, String),
    /// The selected item as a line that could be typed, cut so that what
    /// follows it stays in view: words, and keys among them.
    Item(String, Vec<Piece>),
    /// What a change did, or why there was none.
    Said { text: String, undo: bool, warns: bool },
    /// What is being typed makes, in pieces.
    Typed(Vec<(Ink, String)>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Words(String),
    Key(&'static str),
}

/// A key and what it does.
pub type Hint = (&'static str, &'static str);

/// The same, where what it does is worked out.
pub type HintSaid = (&'static str, std::borrow::Cow<'static, str>);

/// A question about a block, open.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// "1 of 2", when the block was, its task with its length, and the answers.
    pub count: String,
    pub when: String,
    pub severity: Option<u8>,
    pub task: String,
    pub answers: Vec<Hint>,
}

/// What the window says.
#[derive(Clone, Debug, PartialEq)]
pub struct Says {
    pub line: Line,
    /// The keys of what is going on, under the line; and under them what can be
    /// written in it.
    pub hints: Vec<HintSaid>,
    pub syntax: bool,
    /// A line above the keys: how far this week's share is gone through.
    pub note: Option<String>,
    /// All keys, on a sheet of their own.
    pub sheet: bool,
    /// How many blocks wait for an answer, and the question that is open.
    pub waiting: usize,
    pub question: Option<Question>,
    /// How many imported things wait to be sorted.
    pub inbox: usize,
    /// How many of these are changes of a calendar.
    pub changes: usize,
    /// The entry of the inbox that is open.
    pub card: Option<Card>,
    /// While something is in hand or picked the cards step aside, and the
    /// window keeps the height it has with them.
    pub aside: bool,
}

/// Where everything in the window is, in the stage's points.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// How tall the window is.
    pub height: f32,
    /// Each key's cap: where it starts, and its line's top; and the same of
    /// what can be written.
    hints: Vec<(f32, f32)>,
    syntax: Vec<(f32, f32)>,
    /// The top of the sheet with all keys.
    sheet: Option<f32>,
    /// The cards: their tops and heights.
    pub follow_up: Option<(f32, f32)>,
    pub inbox: Option<(f32, f32)>,
    /// The words of the open entry, each piece with its place, and where the
    /// answers to it are.
    card: Vec<(f32, f32, String, super::Type, Color32)>,
    pub sorts: Vec<[f32; 4]>,
    /// The answers, to be clicked.
    pub answers: Vec<[f32; 4]>,
}

const LINE_LEFT: f32 = 1466.0;
const LINE_WIDE: f32 = 441.0;
/// The typed line's box, and how far its words are in from its sides.
pub const FIELD: [f32; 4] = [LINE_LEFT, 31.0, LINE_WIDE, 30.0];
pub const FIELD_IN: f32 = 10.0;
/// What the typed line says is written in this light.
const LIGHT: Color32 = Color32::from_rgb(190, 222, 250);
/// What may be written in it, and how, for a look while it is typed.
const SYNTAX: [Hint; 9] = [
    ("day", "tom fri 14.1"),
    ("hours", "9-13 15.30"),
    ("length", "2h 30m"),
    ("due", "by fri 15"),
    ("repeat", "every tue"),
    ("severity", "!4"),
    ("sometime", "~week"),
    ("calendar", "@work"),
    ("star", "*"),
];
/// The line's box, under the typed line.
pub const SAID: [f32; 4] = [LINE_LEFT, 65.0, LINE_WIDE, 16.0];
/// All keys of the board at rest, in three columns.
const KEYS: [(&str, &[Hint]); 3] = [
    ("Tasks", &[("n", "new"), ("j k", "select"), ("p", "plan it"), ("e", "edit"), ("x", "done"), ("Del", "drop"), ("/", "find"), ("u", "take back")]),
    ("Planning", &[("f", "fill the day in front"), ("g", "reset the plan"), ("w", "this week’s share"), ("r", "reflow, or push today"), ("d", "office or remote day"), ("o", "off time"), ("c", "ended blocks"), INBOX]),
    ("Moving", &[("h l", "day before, after"), ("Tab", "items of the day"), ("t", "today"), ("PgDn", "weeks further"), ("s", "settings"), ("a", "archive"), ("?", "close this")]),
];
/// The one that is only there while something waits in the inbox.
const INBOX: Hint = ("i", "inbox");
/// How tall their sheet is.
const SHEET: f32 = 178.0;
const CARD: f32 = 31.0;
const OPEN_CARD: f32 = 72.0;
const HINT_LINE: f32 = 19.0;
const SYNTAX_LINE: f32 = 16.0;

/// Places the window's parts under each other.
pub fn placed(pen: &Pen, says: &Says) -> Placed {
    let plain = words(11.0);
    let cap = |key: &str| pen.width(key, set(MONO_SEMI, 10.0)) + 10.0;
    let mut y = SAID[1] + SAID[3];
    let mut hints = Vec::new();
    if !says.hints.is_empty() {
        y += 4.0 + if says.note.is_some() { HINT_LINE } else { 0.0 };
        let mut x = LINE_LEFT;
        for (key, does) in &says.hints {
            let wide = cap(key) + 3.0 + pen.width(does, plain) + 10.0;
            if x > LINE_LEFT && x + wide > LINE_LEFT + LINE_WIDE {
                (x, y) = (LINE_LEFT, y + HINT_LINE);
            }
            hints.push((x, y));
            x += wide;
        }
        y += HINT_LINE;
    }
    let mut syntax = Vec::new();
    if says.syntax {
        y += 3.0;
        let mut x = LINE_LEFT;
        for (what, how) in SYNTAX {
            let wide = pen.width(what, plain) + pen.width(" ", plain) + pen.width(how, set(MONO, 11.0));
            if x > LINE_LEFT && x + wide > LINE_LEFT + LINE_WIDE {
                (x, y) = (LINE_LEFT, y + SYNTAX_LINE);
            }
            syntax.push((x, y));
            x += wide + 13.0;
        }
        y += SYNTAX_LINE;
    }
    let sheet = says.sheet.then_some(y + 5.0);
    y += if says.sheet { 5.0 + SHEET } else { 0.0 };
    // How tall it is with its cards closed: what the window keeps while they
    // step aside.
    let card = |shown: bool| if shown { 5.0 + CARD } else { 0.0 };
    let rest = SAID[1] + SAID[3] + card(says.waiting > 0) + card(says.inbox > 0);
    let (mut follow_up, mut inbox, mut answers) = (None, None, Vec::new());
    if says.waiting > 0 && (says.question.is_some() || !says.aside) {
        let tall = if says.question.is_some() { OPEN_CARD } else { CARD };
        follow_up = Some((y + 5.0, tall));
        let mut x = LINE_LEFT + 10.0;
        for (key, does) in says.question.iter().flat_map(|question| &question.answers) {
            let wide = cap(key) + 3.0 + pen.width(does, plain);
            answers.push([x, y + 5.0 + 48.0, wide, 18.0]);
            x += wide + 10.0;
        }
        y += 5.0 + tall;
    }
    let (mut written, mut sorts) = (Vec::new(), Vec::new());
    if let Some(card) = &says.card {
        let (left, top) = (LINE_LEFT + 10.0, y + 5.0);
        let mut base = top + 40.0;
        let mut write = |parts: Vec<(&str, super::Type, Color32)>, base: &mut f32, line: f32| {
            let first = *base;
            for (at, x, part, text) in pen.broken(&parts.iter().map(|(text, set, _)| (*text, *set)).collect::<Vec<_>>(), LINE_WIDE - 20.0) {
                *base = first + line * at as f32;
                written.push((left + x, *base, text, parts[part].1, parts[part].2));
            }
        };
        write(vec![(&card.title, strong(13.0), TEXT)], &mut base, 16.0);
        base += 18.0;
        for (n, why) in card.why.iter().enumerate() {
            base += if n > 0 { 19.0 } else { 0.0 };
            write(why.iter().map(|(ink, text)| if *ink == Ink::Warn { (text.as_str(), strong(11.0), WARNS) } else { (text.as_str(), plain, DIM) }).collect(), &mut base, 15.0);
        }
        base += 21.0;
        let mut x = left;
        for (key, does) in &card.answers {
            let wide = cap(key) + 3.0 + pen.width(does, plain);
            if x > left && x + wide + 10.0 > left + LINE_WIDE - 20.0 {
                (x, base) = (left, base + 19.0);
            }
            sorts.push([x, base - 12.0, wide, 18.0]);
            x += wide + 10.0;
        }
        inbox = Some((top, base + 12.0 - top));
        y = base + 12.0;
    } else if says.inbox > 0 && !says.aside {
        inbox = Some((y + 5.0, CARD));
        y += 5.0 + CARD;
    }
    if says.aside {
        y = y.max(rest);
    }
    Placed { height: y + 6.0 + 3.0 - 2.0, hints, syntax, sheet, follow_up, inbox, card: written, sorts, answers }
}

/// The typed line's box. Its words are a field's, laid into it.
pub fn field(pen: &Pen, open: bool) {
    let [x, y, w, h] = FIELD;
    pen.fill(x, y, w, h, ink(6, 8, 12, if open { 0.86 } else { 0.62 }));
    if open {
        // Its light falls around the box, not on the ground in it.
        let reach = 14.0;
        for [x, y, w, h] in [[x - reach, y - reach, w + 2.0 * reach, reach], [x - reach, y + h, w + 2.0 * reach, reach], [x - reach, y, reach, h], [x + w, y, reach, h]] {
            let side = pen.within(pen.rect(x, y, w, h));
            side.soften();
            let [x, y, w, h] = FIELD;
            side.glow(x, y, w, h, 4.5, ink(255, 170, 50, 0.3));
        }
        pen.inner_line(x, y, w, h, 1.0, AMBER);
    } else {
        let (near, far) = (Color32::from_rgb(11, 15, 17), ink(255, 255, 255, 0.28));
        for (x, y, w, h, colour) in [(x, y + h - 1.0, w, 1.0, far), (x + w - 1.0, y, 1.0, h, far), (x, y, w, 1.0, near), (x, y, 1.0, h, near)] {
            pen.fill(x, y, w, h, colour);
        }
    }
}

/// What an empty line shows: how to begin.
pub fn field_hint(pen: &Pen, text: &str) {
    pen.text(FIELD[0] + FIELD_IN, FIELD_BASE, text, words(15.0), Color32::from_rgb(163, 173, 183));
}

/// Where the words in the box stand.
pub const FIELD_BASE: f32 = 52.0;

/// The line, the keys and the cards of the TaskDeck window.
pub fn deck(pen: &Pen, says: &Says, at: &Placed, calendars: &[Calendar]) {
    pen.soften();
    line(pen, &says.line);
    if let Some(note) = &says.note {
        pen.cut(LINE_LEFT, SAID[1] + SAID[3] + 18.0, LINE_WIDE, note, strong(11.0), AMBER, Some(Halo::Screen));
    }
    for ((key, does), (x, y)) in says.hints.iter().zip(&at.hints) {
        let end = key_cap(pen, *x, y + 4.0, 14.0, 5.0, key);
        pen.glass(end + 3.0, y + 14.0, does, words(11.0), DIM, Halo::Screen);
    }
    for ((what, how), (x, y)) in SYNTAX.iter().zip(&at.syntax) {
        let end = pen.glass(*x, y + 12.0, what, words(11.0), DIM, Halo::Screen) + pen.width(" ", words(11.0));
        pen.glass(end, y + 12.0, how, set(MONO, 11.0), Color32::from_rgb(238, 243, 248), Halo::Screen);
    }
    if let Some(y) = at.sheet {
        pen.fill(LINE_LEFT, y, LINE_WIDE, SHEET, ink(6, 8, 12, 0.9));
        pen.inner_line(LINE_LEFT, y, LINE_WIDE, SHEET, 1.0, ink(205, 216, 228, 0.22));
        pen.soften();
        for (column, (of, keys)) in KEYS.iter().enumerate() {
            let x = (LINE_LEFT + 9.0 + 144.33 * column as f32).round();
            pen.glass(x, y + 19.0, &of.to_uppercase(), set(LEGEND, 11.0).spaced(1.76), HEADINGS, Halo::Screen);
            let mut base = y + 39.0;
            for (key, does) in keys.iter().filter(|key| **key != INBOX || says.inbox > 0) {
                let end = key_cap(pen, x, base - 11.0, 14.0, 5.0, key);
                pen.glass(end + 3.0, base, does, words(11.0), Color32::from_rgb(217, 225, 232), Halo::Screen);
                base += 18.0;
            }
            if column == 2 {
                pen.glass(x, base, "right-click for more", words(11.0), FAINT, Halo::Screen);
            }
        }
    }
    if let Some((y, tall)) = at.follow_up {
        card(pen, y, tall, if says.question.is_some() { AMBER } else { ink(255, 200, 87, 0.4) });
        let title = match &says.question {
            Some(question) => format!("Follow-up {}", question.count),
            None => format!("Follow-up {}", says.waiting),
        };
        pen.soften();
        let end = pen.glass(LINE_LEFT + 10.0, y + 20.0, &title.to_uppercase(), CARD_TITLE, AMBER_LINE, Halo::Lamp) + 2.2;
        match &says.question {
            None => {
                let end = pen.glass(end, y + 20.0, if says.waiting == 1 { "block needs an answer" } else { "blocks need an answer" }, words(11.0), DIM, Halo::Screen);
                key_cap(pen, end + 2.2, y + 10.0, 14.0, 5.0, "c");
            }
            Some(question) => {
                pen.glass(end, y + 20.0, &format!("· {}", question.when), words(11.0), DIM, Halo::Screen);
                severity(pen, LINE_LEFT + 10.0, y + 29.0, 13.0, question.severity);
                pen.cut(LINE_LEFT + 26.0, y + 40.0, LINE_WIDE - 36.0, &question.task, strong(13.0), TEXT, Some(Halo::Screen));
                for ((key, does), [x, top, ..]) in question.answers.iter().zip(&at.answers) {
                    let end = key_cap(pen, *x, top + 2.0, 14.0, 5.0, key);
                    pen.glass(end + 3.0, top + 12.0, does, words(11.0), TEXT, Halo::Screen);
                }
            }
        }
    }
    if let (Some((y, tall)), Some(open)) = (at.inbox, &says.card) {
        card(pen, y, tall, AMBER);
        pen.soften();
        let (base, plain) = (y + 20.0, words(11.0));
        let end = pen.glass(LINE_LEFT + 10.0, base, &format!("INBOX {}", open.count.to_uppercase()), CARD_TITLE, INBOX_TITLE, Halo::Screen) + 2.2;
        let end = pen.glass(end, base, "· ", plain, TEXT, Halo::Screen);
        let of = calendars.get(open.calendar);
        let end = pen.text(end, base, of.map_or("", |of| of.letters.as_str()), set(MONO_SEMI, 10.0), letters_ink(calendars, open.calendar)) + 2.0;
        let end = pen.glass(end, base, &format!(" {} · ", of.map_or("", |of| of.name.as_str())), plain, TEXT, Halo::Screen);
        let (set, colour) = if open.warns { (strong(11.0), WARNS) } else { (plain, DIM) };
        pen.cut(end, base, LINE_LEFT + LINE_WIDE - 10.0 - end, &open.note, set, colour, Some(Halo::Screen));
        for (x, base, text, set, colour) in &at.card {
            pen.glass(*x, *base, text, *set, *colour, Halo::Screen);
        }
        for ((key, does), [x, top, ..]) in open.answers.iter().zip(&at.sorts) {
            let end = key_cap(pen, *x, top + 2.0, 14.0, 5.0, key);
            pen.glass(end + 3.0, top + 12.0, does, plain, TEXT, Halo::Screen);
        }
    } else if let Some((y, tall)) = at.inbox {
        card(pen, y, tall, ink(178, 191, 200, 0.1));
        let end = pen.text(LINE_LEFT + 10.0, y + 20.0, &format!("INBOX {}", says.inbox), CARD_TITLE, INBOX_TITLE) + 2.2;
        pen.soften();
        let (new, plain) = (says.inbox - says.changes.min(says.inbox), words(11.0));
        let mut end = end;
        if says.changes > 0 {
            end = pen.glass(end, y + 20.0, &format!("{} changed by a calendar", says.changes), strong(11.0), WARNS, Halo::Screen);
            end = pen.glass(end, y + 20.0, if new > 0 { " · " } else { "" }, plain, DIM, Halo::Screen);
        }
        if new > 0 {
            let text = if says.inbox == 1 { "imported item to sort, hatched on the board" } else { "imported items to sort, hatched on the board" };
            end = pen.glass(end, y + 20.0, text, plain, DIM, Halo::Screen);
        }
        key_cap(pen, end + 2.2, y + 10.0, 14.0, 5.0, "i");
    }
}

/// The headings of the key sheet and of the pages.
pub const HEADINGS: Color32 = Color32::from_rgb(184, 203, 224);

/// What did not work, and what to look at before Enter.
const WARNS: Color32 = Color32::from_rgb(255, 179, 143);

const CARD_TITLE: super::Type = set(LEGEND, 13.0).spaced(2.08);
const INBOX_TITLE: Color32 = Color32::from_rgb(223, 234, 245);

/// A card's ground.
fn card(pen: &Pen, y: f32, tall: f32, line: Color32) {
    pen.fill(LINE_LEFT, y + tall, LINE_WIDE, 1.0, ink(255, 255, 255, 0.06));
    pen.gradient(LINE_LEFT, y, LINE_WIDE, tall, ink(16, 18, 22, 0.92), ink(10, 12, 15, 0.92));
    pen.inner_line(LINE_LEFT, y, LINE_WIDE, tall, 1.0, line);
    pen.inner_line(LINE_LEFT + 1.0, y + 1.0, LINE_WIDE - 2.0, tall - 2.0, 1.0, ink(0, 0, 0, 0.8));
    pen.fill(LINE_LEFT + 1.0, y + 1.0, LINE_WIDE - 2.0, 1.0, ink(255, 255, 255, 0.05));
}

/// The line under the typed line.
fn line(pen: &Pen, says: &Line) {
    let (x, wide, base) = (LINE_LEFT + 2.0, LINE_WIDE - 4.0, SAID[1] + 13.0);
    let halo = Halo::Screen;
    let cap = |x: f32, key: &str| key_cap(pen, x, SAID[1] + 3.0, 12.0, 4.0, key);
    match says {
        Line::Keys(keys) => {
            let mut x = x;
            for (key, does) in keys {
                let end = cap(x, key);
                x = pen.glass(end + 3.0, base, does, words(12.0), Color32::from_rgb(219, 226, 233), halo) + 12.0;
            }
        }
        Line::Typed(pieces) => {
            let mut at = x;
            for (ink, text) in pieces {
                if at >= x + wide {
                    break;
                }
                // Spaces at a piece's ends keep it from the next.
                let gap = pen.width(" ", words(12.0));
                let (lead, tail) = (if text.starts_with(' ') { gap } else { 0.0 }, if text.ends_with(' ') { gap } else { 0.0 });
                let (set, colour) = match ink {
                    Ink::Mode => (set(MONO_SEMI, 11.0).spaced(0.66), LIGHT),
                    Ink::Plain => (words(12.0), TEXT),
                    Ink::Dim => (words(12.0), FAINT),
                    Ink::Warn => (strong(12.0), WARNS),
                    Ink::Key => {
                        at = cap(at, text) + 3.0;
                        continue;
                    }
                };
                at = pen.cut(at + lead, base, x + wide - at - lead, text.trim(), set, colour, Some(halo)) + tail;
            }
        }
        Line::Mode(mode, text) => {
            let end = pen.glass(x, base, mode, set(MONO_SEMI, 11.0).spaced(0.66), LIGHT, halo) + pen.width(" ", words(12.0));
            pen.cut(end, base, x + wide - end, text, words(12.0), TEXT, Some(halo));
        }
        Line::Item(text, after) => {
            let gap = pen.width(" ", words(12.0));
            let of = |piece: &Piece| match piece {
                Piece::Words(text) => pen.width(text, words(12.0)),
                Piece::Key(key) => pen.width(key, set(MONO_SEMI, 10.0)) + 8.0 + 3.0,
            };
            let tail: f32 = after.iter().map(of).sum();
            let mut x = pen.cut(x, base - 1.0, wide - tail, text, set(MONO, 12.0), TEXT, Some(halo));
            for piece in after {
                x = match piece {
                    Piece::Words(text) => {
                        // Spaces at its ends keep it from the keys.
                        let lead = if text.starts_with(' ') { gap } else { 0.0 };
                        pen.glass(x + lead, base, text.trim(), words(12.0), FAINT, halo);
                        x + of(piece)
                    }
                    Piece::Key(key) => cap(x, key) + 3.0,
                };
            }
        }
        Line::Said { text, undo, warns } => {
            let tail = "· u takes it back";
            let gap = pen.width(" ", words(12.0));
            let room = if *undo { pen.width(tail, words(12.0)) + gap } else { 0.0 };
            let end = pen.cut(x, base, wide - room, text, words(12.0), if *warns { WARNS } else { AMBER }, Some(halo));
            if *undo {
                pen.glass(end + gap, base, tail, words(12.0), FAINT, halo);
            }
        }
    }
}

/// What is dragged: a bar where it would land, at the pointer's height, and
/// under it a plate with where that is; grey and dashed where it fits nowhere.
pub fn dragged(pen: &Pen, x: f32, y: f32, w: f32, lands: bool, says: &str) {
    pen.soften();
    if lands {
        pen.glow(x, y, w, 14.0, 5.0, ink(255, 170, 50, 0.4));
        pen.fill(x, y, w, 14.0, ink(255, 200, 87, 0.42));
        pen.inner_line(x, y, w, 14.0, 1.0, AMBER);
    } else {
        pen.fill(x, y, w, 14.0, ink(205, 216, 228, 0.16));
        let line = Color32::from_rgb(207, 216, 224);
        for (x, y, long, down) in [(x, y, w, false), (x, y + 13.0, w, false), (x, y, 14.0, true), (x + w - 1.0, y, 14.0, true)] {
            pen.dashes(x, y, long, down, line);
        }
    }
    let set = strong(12.0);
    let (y, wide) = (y + 17.0, pen.width(says, set) + 16.0);
    pen.fill(x, y, wide, 21.0, ink(7, 11, 13, 0.95));
    pen.inner_line(x, y, wide, 21.0, 1.0, if lands { AMBER } else { ink(205, 216, 228, 0.5) });
    pen.text(x + 8.0, y + 15.0, says, set, if lands { Color32::WHITE } else { DIM });
}

// ---------------------------------------------------------------- the top band

/// The lines beside the clock.
pub struct ClockLines {
    pub day: String,
    pub week: String,
    /// What matters about today's job, and whether there is still something to
    /// act on.
    pub note: Option<(String, bool)>,
    pub weather: Option<String>,
}

/// The clock's window, as wide as what stands in it. Returns where it ends.
pub fn clock(pen: &Pen, lines: &ClockLines, time: &str) -> f32 {
    let bold = set(MONO_SEMI, 13.0).spaced(0.52);
    let plain = set(MONO, 13.0).spaced(0.52);
    let first = pen.width(&lines.day, bold) + pen.width(&lines.week, bold);
    let second = lines.note.as_ref().map_or(0.0, |(text, _)| pen.width(text, bold));
    let third = lines.weather.as_ref().map_or(0.0, |text| pen.width(text, plain));
    // Its own margins, the figure (164 units at 58/60), and the lines.
    let across = 3.0 + 12.0 + 164.0 * 58.0 / 60.0 + 16.0;
    let frame = Frame::new(2.0, 2.0, across + first.max(second).max(third) + 16.0 + 3.0, 90.0, 0.0).lit(Level::Clock);
    plate(pen, &frame);
    let [x, y, w, h] = frame.screen();
    pen.fill(x, y, w, h, GLASS_TOP);
    super::clock(pen, 17.0, 18.0, time);
    const LIT: Color32 = Color32::from_rgb(227, 235, 242);
    let x = frame.x + across;
    let end = pen.text(x, 32.5, &lines.day, bold, LIT);
    pen.text(end, 32.5, &lines.week, bold, FAINT);
    if let Some((text, on)) = &lines.note {
        pen.text(x, 51.5, text, bold, if *on { Color32::from_rgb(255, 194, 77) } else { LIT });
    }
    if let Some(text) = &lines.weather {
        pen.text(x, 70.5, text, plain, Color32::from_rgb(203, 213, 222));
    }
    frame.x + frame.w
}

/// Next up, from the clock to the landmarks.
pub fn next_up_frame(clock: f32) -> Frame {
    Frame::new(clock + 6.0, 2.0, 987.0 - clock - 6.0, 90.0, 20.0).lit(Level::Primary)
}

/// How wide its lines may be.
pub fn next_up_room(frame: &Frame) -> f32 {
    frame.screen()[2] - 24.0
}

/// One thing large and one line under it, with a bar for how much of it has
/// passed.
pub fn next_up(pen: &Pen, frame: &Frame, says: &Headline, cues: Cues, asleep: f32) {
    let rgb = Color32::from_rgb;
    let turns = if cues.begins {
        Some([rgb(154, 106, 12), rgb(227, 169, 50), rgb(255, 220, 146)])
    } else {
        cues.soon.then(|| [rgb(107, 74, 12), rgb(185, 131, 31), rgb(238, 191, 98)])
    };
    window(pen, frame, "Next up", "M-02", GLASS_TOP, false, Beside { turns, dim: DIMMED * asleep, ..Beside::default() });
    let [x, y, w, h] = frame.screen();
    let bar = y + h - 3.0;
    let calm = &pen.faded(1.0 - asleep);
    calm.fill(x, bar, w, 3.0, ink(178, 191, 200, 0.1));
    let far = (w * says.passed).round();
    pen.soften();
    let quiet = |colour: Color32| WHITE.lerp_to_gamma(colour, asleep);
    // A name that is too long at the smallest size ends in "…". The letters'
    // spacing is not counted where the size is chosen.
    let room = next_up_room(frame) + 8.0;
    pen.cut(frame.x + 15.0, frame.y + 55.0, room, &says.large, set(WORD_SEMI, says.large_size).spaced(0.005 * says.large_size), quiet(rgb(233, 238, 242)), Some(Halo::Primary));
    pen.cut(frame.x + 15.0, frame.y + 80.0, room, &says.small, set(MONO, says.small_size).spaced(-0.02 * says.small_size), quiet(rgb(192, 200, 206)), Some(Halo::Primary));
    let mut from = 0.0;
    while from < far {
        calm.fill(x + from, bar, 4.0f32.min(far - from), 3.0, AMBER);
        from += 6.0;
    }
}

/// How far the strips over the top band, and the landmarks under the alert,
/// step back while the screen sleeps; and everything on the board and beside
/// it.
const DIMMED: f32 = 0.55;
pub const SLEEPS: f32 = 0.72;

/// What sinks into the picture while the screen sleeps: the board, and the side
/// column.
pub fn sleeping() -> [[f32; 4]; 2] {
    let (across, down) = (1452.0, BOARD_TOP as f32 - 3.0);
    [[0.0, down, across, super::SIZE.y - down], [across, 0.0, super::SIZE.x - across, super::SIZE.y]]
}

/// The light around Next up before a start, `light` of its strength, and the
/// brighter one of the start itself.
pub fn next_up_shines(pen: &Pen, frame: &Frame, begins: bool, light: f32) {
    let around = [frame.x - 2.0, frame.y - 2.0, frame.w + 4.0, frame.h + 4.0];
    let (spread, sigma, most) = if begins { (7.0, 15.0, 0.9) } else { (2.0, 7.0, 0.6) };
    pen.shine(around, spread, sigma, ink(255, 200, 87, most * light));
}

/// The light around the alert when a block has just ended.
pub fn alert_shines(pen: &Pen, light: f32) {
    pen.shine(alert_plate(), 3.0, 8.0, ink(255, 200, 87, 0.8 * light));
}

/// Where the alert's plate is, over the landmarks.
pub fn alert_plate() -> [f32; 4] {
    let [x, y, w, _] = LANDMARKS.screen();
    [x, y, w, 41.0]
}

/// The day of each landmark that has a row, and where that is; the alert takes
/// the place of two.
pub fn landmark_rows(marks: &[Landmark], alerted: bool) -> Vec<(i32, [f32; 4])> {
    let [x, y, w, _] = LANDMARKS.screen();
    let (top, shown) = match (alerted, marks.len()) {
        (true, many) => (y + 42.0, many.min(1)),
        // The last row says how many more there are.
        (false, many) if many > 3 => (y, 2),
        (false, many) => (y, many),
    };
    marks.iter().take(shown).enumerate().map(|(row, mark)| (mark.day, [x, top + 21.0 * row as f32, w, 20.0])).collect()
}

/// Where the load's two weeks are in its window.
pub fn load_rows(frame: &Frame) -> [[f32; 4]; 2] {
    let [x, y, w, _] = frame.screen();
    [0.0, 17.0].map(|down| [x, y + 27.0 + down, w, 17.0])
}

/// The landmarks, the nearest three: how far off, what, and what is still to
/// plan for it at which pace. What is wrong takes the place of the first two.
pub fn landmarks(pen: &Pen, plan: &Plan, marks: &[Landmark], alert: Option<&Alert>, asleep: f32) {
    let rows = if alert.is_some() { 1 } else { 3 };
    let shown = landmark_rows(marks, alert.is_some()).len();
    let count = if shown < marks.len() { format!("{shown} of {}", marks.len()) } else if marks.is_empty() { String::new() } else { marks.len().to_string() };
    window(pen, &LANDMARKS, "Landmarks", "M-03", GLASS_TOP, false, Beside { count: &count, dim: DIMMED * asleep, ..Beside::default() });
    let [x, mut top, w, _] = LANDMARKS.screen();
    if let Some(alert) = alert {
        if alert.grave {
            pen.soften();
            pen.glow(x, top, w, 41.0, 4.5, ink(255, 107, 127, 0.28));
        }
        pen.fill(x, top, w, 41.0, if alert.grave { ink(104, 20, 40, 0.72) } else { ink(58, 69, 77, 0.7) });
        top += 42.0;
    }
    // The alert stays bright while the screen sleeps, and only that.
    let quiet = pen.faded(1.0 - DIMMED * asleep);
    for row in 0..marks.len().min(rows) {
        quiet.fill(x, top + 21.0 * row as f32, w, 20.0, ink(254, 255, 255, 0.035));
    }
    pen.soften();
    let halo = Halo::Screen;
    if let Some(alert) = alert {
        let y = LANDMARKS.screen()[1];
        // The figure ends beside the landmarks' own, a long one further on.
        let set = set(MONO, 24.0).spaced(-0.96);
        let from = (1068.0 - pen.width(&alert.figure, set)).max(1004.0);
        let (figure, text) = if alert.grave { (Color32::from_rgb(255, 107, 127), Color32::from_rgb(222, 229, 235)) } else { (AMBER, Color32::from_rgb(226, 237, 246)) };
        let end = pen.glass(from, y + 29.0, &alert.figure, set, figure, halo).max(1068.0) + 12.0;
        let room = 1436.0 - end;
        pen.cut(end, y + 21.5, room, &alert.head, super::set(WORD_SEMI, 20.0), WHITE, Some(halo));
        pen.cut(end, y + 36.5, room, &alert.text, super::set(WORD, 12.0), text, Some(halo));
    }
    let pen = &quiet;
    if marks.is_empty() && alert.is_none() {
        pen.glass(x + 12.0, top + 35.0, "Star an event or a deadline, and it counts down here", words(12.0), DIM, halo);
    }
    for (row, mark) in marks.iter().take(rows).enumerate() {
        let y = top + 21.0 * row as f32;
        let count = |text: &str| {
            pen.glass_to(1064.0, y + 16.0, text, set(LEGEND, 15.0), Color32::from_rgb(207, 216, 222), halo);
        };
        if row >= shown {
            count(&format!("+{}", marks.len() - shown));
            pen.glass(1072.0, y + 15.0, "more landmarks", strong(12.0), TEXT, halo);
            break;
        }
        count(&match mark.day {
            ..0 if mark.on => "now".to_string(),
            ..0 => "late".to_string(),
            0 => "today".to_string(),
            1 => "tmrw".to_string(),
            day => format!("{day} d"),
        });
        let (plain, bold) = (set(MONO, 11.0).spaced(-0.11), set(MONO_SEMI, 11.0).spaced(-0.11));
        let (words, pace) = match mark.task.and_then(|id| plan.task(id)) {
            Some(task) => {
                let (planned, left, whole) = (plan.planned(task), plan.left(task), task.estimate.unwrap_or(0));
                let pace = (f64::from(left) / (f64::from(mark.day) / 7.0).max(1.0) / 15.0).ceil() as i32 * 15;
                let words = if left == 0 {
                    format!("all {} planned", duration(whole))
                } else if planned > 0 {
                    format!("{} of {}", duration(planned), duration(whole))
                } else {
                    format!("{} to plan", duration(whole))
                };
                if left > 0 && pace < left { (format!("{words} · "), format!("{}/wk", duration(pace))) } else { (words, String::new()) }
            }
            None if mark.all_day => ("all day".into(), String::new()),
            None => (at_clock(mark.minute), String::new()),
        };
        let from = 1438.0 - pen.width(&pace, bold) - pen.width(&words, plain);
        let end = pen.glass(from, y + 14.0, &words, plain, Color32::from_rgb(218, 225, 231), halo);
        pen.glass(end, y + 14.0, &pace, bold, TEXT, halo);
        let date = plan.date(mark.day);
        let title = format!("★ {} · {} {}", mark.title, chrono::Datelike::day(&date), MONTHS[chrono::Datelike::month0(&date) as usize]);
        pen.cut(1072.0, y + 15.0, from - 8.0 - 1072.0, &title, strong(12.0), TEXT, Some(halo));
    }
}

// ---------------------------------------------------------------- the strips' keys

const GLYPHS: [(StripKey, [&str; 7]); 7] = [
    (StripKey::ToFront, ["#######", "#######", "#.....#", "#.....#", "#.....#", "#.....#", "#######"]),
    (StripKey::PutBack, ["..#####", "..#####", "#####.#", "#####.#", "#...###", "#...#..", "#####.."]),
    (StripKey::Up, [".......", "...#...", "..###..", ".#####.", "#######", ".......", "......."]),
    (StripKey::Down, [".......", ".......", "#######", ".#####.", "..###..", "...#...", "......."]),
    (StripKey::Left, ["....#..", "...##..", "..###..", ".####..", "..###..", "...##..", "....#.."]),
    (StripKey::Right, ["..#....", "..##...", "..###..", "..####.", "..###..", "..##...", "..#...."]),
    (StripKey::Close, ["##...##", "###.###", ".#####.", "..###..", ".#####.", "###.###", "##...##"]),
];

/// A strip key's size, and how far apart they stand.
pub const KEY: [f32; 2] = [17.0, 13.0];
const KEY_STEP: f32 = 20.0;

/// Where the `at`th of `of` keys on a board strip at `y` is.
pub fn key_at(at: usize, of: usize, y: f32) -> [f32; 2] {
    [1413.0 - KEY_STEP * (of - 1 - at) as f32, y + 4.0]
}

const GRAPHITE: Color32 = Color32::from_rgb(18, 19, 21);
const SIGN: Color32 = Color32::from_rgb(217, 221, 226);

/// A key on a board window's strip.
pub fn key(pen: &Pen, [x, y]: [f32; 2], shows: StripKey, under_pointer: bool) {
    let [w, h] = KEY;
    let (top, bottom) = if under_pointer { (Color32::from_rgb(80, 85, 91), Color32::from_rgb(57, 61, 66)) } else { (Color32::from_rgb(74, 77, 82), Color32::from_rgb(54, 57, 61)) };
    pen.ring(x, y, w, h, 1.0, GRAPHITE);
    pen.gradient(x, y, w, h, top, bottom);
    pen.fill(x, y, w, 1.0, ink(255, 255, 255, 0.16));
    pen.fill(x, y + h - 1.0, w, 1.0, ink(0, 0, 0, 0.45));
    let Some((_, rows)) = GLYPHS.iter().find(|(key, _)| *key == shows) else { return };
    for (down, row) in rows.iter().enumerate() {
        // A run of lit points is one fill.
        let mut run = 0;
        for (across, point) in row.bytes().chain([b'.']).enumerate() {
            if point == b'#' {
                run += 1;
            } else if run > 0 {
                pen.fill(x + 5.0 + (across - run) as f32, y + 3.0 + down as f32, run as f32, 1.0, SIGN);
                run = 0;
            }
        }
    }
}

/// Where the menu's key is on the TaskDeck window's strip: x and width; it is
/// as tall as the strip.
pub const MENU_KEY: [f32; 2] = [1822.0, 34.0];

/// The menu's key, three lines.
pub fn menu_key(pen: &Pen, frame: &Frame, under_pointer: bool) {
    let ([x, w], y, h) = (MENU_KEY, frame.y + 3.0, frame.strip - 1.0);
    pen.fill(x, y, w, h, ink(254, 255, 255, if under_pointer { 0.14 } else { 0.07 }));
    for (at, colour) in [(x - 1.0, GRAPHITE), (x + w, GRAPHITE), (x, ink(178, 191, 200, 0.2)), (x + w - 1.0, ink(178, 191, 200, 0.2))] {
        pen.fill(at, y, 1.0, h, colour);
    }
    for line in 0..3 {
        pen.fill(x + 12.0, y + 6.0 + 3.0 * line as f32, 9.0, 1.0, SIGN);
    }
}

/// How sync stands, as the TaskDeck strip shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lamp {
    InSync,
    /// Changes wait to be sent.
    Waiting,
    Offline,
}

/// The lamp before the words on sync, at `x`; it and the gap after it take
/// `LAMP_ROOM`.
pub const LAMP_ROOM: f32 = 12.0;
pub fn sync_lamp(pen: &Pen, frame: &Frame, x: f32, lamp: Lamp) {
    let (colour, light) = match lamp {
        Lamp::InSync => (Color32::from_rgb(213, 233, 251), Some(ink(170, 215, 255, 0.6))),
        Lamp::Waiting => (AMBER_TEXT, Some(ink(255, 178, 56, 0.6))),
        Lamp::Offline => (Color32::from_rgb(92, 97, 103), None),
    };
    let y = frame.y + 10.0;
    if let Some(light) = light {
        pen.soften();
        pen.glow(x, y, 7.0, 7.0, 2.5, light);
    }
    pen.ring(x, y, 7.0, 7.0, 1.0, GRAPHITE);
    pen.fill(x, y, 7.0, 7.0, colour);
}

// ---------------------------------------------------------------- load

/// Load: what this week still asks for, and this week and next against what
/// they can carry.
pub fn load(pen: &Pen, frame: &Frame, load: &Load, plan: &Plan) {
    window(pen, frame, "Load", "M-05", GLASS_SIDE, false, Beside::default());
    let y = frame.screen()[1];
    let halo = Halo::Screen;
    let (plain, bold) = (words(12.0), strong(12.0));
    pen.soften();
    let swatch = |x: f32, colour: Color32| {
        pen.ring(x, y + 12.0, 9.0, 7.0, 1.0, ink(178, 191, 200, 0.35));
        pen.fill(x, y + 12.0, 9.0, 7.0, colour);
    };
    let base = y + 19.0;
    let to_plan = ink(255, 178, 56, 0.42);
    let Some(this) = load.weeks.first() else { return };
    let mut x = 1466.0;
    let says = |x: f32, text: &str, set, colour| pen.glass(x, base, text, set, colour, halo);
    if load.short > 0 {
        let near = (f64::from(load.short) / 15.0 + 0.5).floor() as i32 * 15;
        let miss = load.miss.map_or(String::new(), |at| format!(" · first miss {}", moment(plan, at)));
        says(x, &format!("✕ {} will not fit{miss}", duration(near)), bold, Color32::from_rgb(255, 163, 170));
    } else if load.jobs.is_empty() && load.weeks.iter().all(|week| week.placed == 0) {
        says(x, "nothing with a deadline is waiting to be planned", plain, TEXT);
    } else if this.pace < 15 && this.capacity < 15 {
        says(x, "no free time is left this week", plain, TEXT);
    } else {
        if this.pace >= 15 {
            swatch(x + 1.0, to_plan);
            x = says(x + 14.0, &duration(this.pace), bold, AMBER);
            x = says(x, " to plan · ", plain, TEXT);
        } else {
            x = says(x, "on pace · ", plain, TEXT);
        }
        swatch(x + 1.0, PAPER);
        x = says(x + 14.0, &duration(this.placed), bold, TEXT);
        says(x, &format!(" planned · {} free", rough(this.free)), plain, TEXT);
    }
    for (at, week) in load.weeks.iter().take(2).enumerate() {
        let base = y + 39.0 + 17.0 * at as f32;
        let part = |minutes: i32| if week.capacity > 0 { (minutes as f32 / week.capacity as f32).min(1.0) } else { 0.0 };
        let colour = if at == 0 { TEXT } else { DIM };
        pen.glass(1466.0, base, if at == 0 { "This week" } else { "Next week" }, set(WORD_SEMI, 11.0), colour, halo);
        let share = if at == 0 { to_plan } else { ink(190, 204, 218, 0.3) };
        segments(pen, 1538.0, base - 9.0, 285.0, 9.0, &[(part(week.placed), PAPER), (part(week.pace), share)], ink(178, 191, 200, 0.09));
        let (plain, bold) = (set(MONO, 11.0).spaced(-0.11), set(MONO_SEMI, 11.0).spaced(-0.11));
        let whole = format!(" of {}", rough(week.capacity));
        let needs = if week.needs > 0 { rough(week.needs) } else { "–".into() };
        let from = 1907.0 - pen.width(&whole, plain) - pen.width(&needs, bold);
        let end = pen.glass(from, base - 1.0, &needs, bold, TEXT, halo);
        pen.glass(end, base - 1.0, &whole, plain, DIM, halo);
    }
    let mut base = y + 74.0;
    for note in load_notes(load, plan) {
        pen.glass(1466.0, base, &note, words(11.0), DIM, halo);
        base += NOTE;
    }
}

/// A line of the load's notes, and how tall its window is with so many.
const NOTE: f32 = 17.0;
pub fn load_height(notes: usize) -> f32 {
    93.0 + NOTE * notes as f32
}

/// What else is to be said about the load, a line each.
pub fn load_notes(load: &Load, plan: &Plan) -> Vec<String> {
    let mut notes = Vec::new();
    if let Some(until) = load.full_until.filter(|_| load.short == 0) {
        notes.push(format!("every free hour is needed until {}", moment(plan, until)));
    }
    if load.overdue > 0 {
        notes.push(format!("{} overdue, counted as due by tomorrow night", duration(load.overdue)));
    }
    if load.short > 0 && !load.late.is_empty() {
        notes.push(format!("{} planned after its deadline", duration(load.late.iter().map(|(_, minutes)| minutes).sum())));
    }
    if load.without_estimate > 0 {
        notes.push(format!("{} without an estimate, not counted", load.without_estimate));
    }
    if load.later > 0 {
        notes.push(format!("{} due after {}", rough(load.later), day_name(plan, plan.days() - 1, true)));
    }
    notes
}

// ---------------------------------------------------------------- the tasks

/// What the list's window shows.
pub struct List<'a> {
    pub rows: &'a [ListRow],
    pub sight: InSight,
    pub finished: usize,
    pub selected: Option<u64>,
    /// While a search goes on: what it has found, in words, and the row that is
    /// marked.
    pub found: Option<(String, usize)>,
    /// The keys act on it.
    pub lit: bool,
    /// What another device has just changed, and how strong the light on it is.
    pub changed: Option<(&'a Changed, f32)>,
}

/// The task list in `frame`, whose heading says how many there are; or what a
/// search has found.
pub fn tasks(pen: &Pen, frame: &Frame, list: &List, calendars: &[Calendar]) {
    let List { rows, sight, selected, .. } = list;
    let count = rows.iter().filter(|row| matches!(row, ListRow::Task(_))).count().to_string();
    let finished = format!("most pressing first · {} finished", list.finished);
    let (legend, beside) = match &list.found {
        Some((note, _)) => ("Find", Beside { note, sink: 0.5, ..Beside::default() }),
        None => ("Tasks", Beside { count: &count, note: &finished, sink: 0.5, ..Beside::default() }),
    };
    window(pen, frame, legend, "M-06", GLASS_SIDE, list.lit, beside);
    let marked = list.found.as_ref().map(|(_, marked)| *marked);
    let finds = list.found.is_some();
    let changed = list.changed;
    let [x, y, w, _] = frame.screen();
    let list = &pen.within(pen.rect(x, y, w, sight.height));
    list.soften();
    let mut top = y - sight.scroll;
    let mut headings = Vec::new();
    for (at, row) in rows.iter().enumerate() {
        let seen = top + row.height() > y && top < y + sight.height;
        if seen && marked == Some(at) {
            list.across(x, top, w, row.height(), ink(190, 222, 250, 0.24), ink(190, 222, 250, 0.04));
            list.fill(x, top, 4.0, row.height(), LIGHT);
            list.soften();
        }
        match row {
            ListRow::Heading(group, count) => headings.push((top, group.name(), *count)),
            ListRow::Task(task) if seen => {
                if *selected == Some(task.id) && !finds {
                    selection(list, x, top, w, row.height());
                }
                if let Some((_, light)) = changed.filter(|(changed, _)| changed.tasks.contains(&task.id)) {
                    let [r, g, b] = super::board::ELSEWHERE;
                    list.fill(x, top, w, row.height(), ink(r, g, b, 0.34 * light));
                    list.soften();
                }
                task_row(list, task, calendars, x, top, w);
            }
            ListRow::Event(event) if seen => event_row(list, event, calendars, x, top, w),
            ListRow::Task(_) | ListRow::Event(_) => {}
        }
        top += row.height();
    }
    // A heading stays at the top while its group goes by, and the next one
    // slides over it.
    for (top, name, count) in headings {
        let top = top.max(y);
        if top < y + sight.height {
            heading(list, name, count, x, top, w);
        }
    }
    if sight.below > 0 {
        pen.soften();
        let (text, set) = (format!("▼ {} more below", sight.below), set(MONO, 11.0).spaced(-0.11));
        pen.glass(x + (w - pen.width(&text, set)) / 2.0, y + sight.height + 11.0, &text, set, DIM, Halo::Screen);
    }
    if rows.is_empty() {
        pen.soften();
        let halo = Halo::Screen;
        if finds {
            pen.glass(x + 9.0, y + 13.5, "nothing by that name", words(11.0), DIM, halo);
            return;
        }
        let end = pen.glass(x + 9.0, y + 23.0, "No tasks yet. Press", words(12.0), DIM, halo) + pen.width(" ", words(12.0));
        let end = key_cap(pen, end, y + 12.0, 14.0, 5.0, "n") + 3.0;
        pen.glass(end, y + 23.0, "and type one, like", words(12.0), DIM, halo);
        pen.glass(x + 9.0, y + 41.0, "problem set 6 3h by mon 16 !4", set(MONO, 12.0), TEXT, halo);
    }
}

/// An event a search has found, with when it is.
fn event_row(pen: &Pen, event: &EventRow, calendars: &[Calendar], x: f32, y: f32, w: f32) {
    let halo = Halo::Screen;
    pen.fill(x, y + crate::console::SHORT_ROW - 1.0, w, 1.0, ink(178, 191, 200, 0.06));
    let letters = calendars.get(event.calendar).map_or("", |calendar| calendar.letters.as_str());
    pen.glass(x + 9.0, y + 12.5, letters, set(MONO_SEMI, 10.0), letters_ink(calendars, event.calendar), halo);
    let from = pen.glass_to(x + 451.0, y + 13.0, &event.when, set(MONO, 11.0).spaced(-0.11), DIM, halo);
    pen.cut(x + 29.0, y + 13.5, from - 8.0 - x - 29.0, &event.title, words(11.0), TEXT, Some(halo));
}

/// The ground of the selected task's row.
fn selection(pen: &Pen, x: f32, y: f32, w: f32, h: f32) {
    pen.soften();
    pen.glow(x, y, w, h, 4.5, ink(255, 200, 87, 0.16));
    pen.across(x, y, w, h, ink(255, 200, 87, 0.2), ink(255, 200, 87, 0.03));
    pen.fill(x, y, 4.0, h, AMBER);
    pen.soften();
}

fn heading(pen: &Pen, name: &str, count: usize, x: f32, y: f32, w: f32) {
    pen.fill(x, y, w, HEADING, ink(19, 26, 30, 0.97));
    pen.fill(x, y + HEADING - 1.0, w, 1.0, ink(178, 191, 200, 0.1));
    pen.soften();
    let end = pen.glass(x + 9.0, y + 12.5, &name.to_uppercase(), set(LEGEND, 11.0).spaced(1.76), Color32::from_rgb(203, 211, 218), Halo::Screen);
    pen.glass(end + 7.0, y + 11.5, &count.to_string(), set(MONO, 11.0), DIM, Halo::Screen);
}

fn task_row(pen: &Pen, task: &TaskRow, calendars: &[Calendar], x: f32, y: f32, w: f32) {
    let halo = Halo::Screen;
    let height = if task.tall { crate::console::TALL_ROW } else { crate::console::SHORT_ROW };
    pen.fill(x, y + height - 1.0, w, 1.0, ink(178, 191, 200, 0.06));
    severity(pen, x + 9.0, y + if task.tall { 4.0 } else { 2.5 }, 13.0, task.severity);
    let left = x + 28.0;
    let letters = |x: f32, baseline: f32| {
        if let Some(at) = task.calendar {
            let letters = calendars.get(at).map_or("", |calendar| calendar.letters.as_str());
            pen.glass(x, baseline, letters, set(MONO_SEMI, 10.0), letters_ink(calendars, at), halo);
        }
    };
    let due_ink = match task.urgency {
        Urgency::Far | Urgency::Past => DIM,
        Urgency::Today => Color32::from_rgb(255, 191, 138),
        Urgency::LastHour | Urgency::Final | Urgency::Missed => Color32::from_rgb(255, 138, 148),
    };
    let due_ink = if task.at_risk { Color32::from_rgb(255, 138, 148) } else { due_ink };
    let near = matches!(task.urgency, Urgency::LastHour | Urgency::Final | Urgency::Missed);
    let mono = set(if near { MONO_SEMI } else { MONO }, 11.0).spaced(-0.11);
    let (right, base) = if task.tall { (x + 451.0, y + 29.5) } else { (x + 401.0, y + 13.0) };
    // When it is due; what is overdue stands in a box.
    let due = if task.overdue {
        let wide = pen.width(&task.due, mono) + 12.0;
        let (from, top) = (right - wide, base - 11.5);
        let missed = task.urgency == Urgency::Missed;
        if missed {
            pen.fill(from, top, wide, 15.0, Color32::from_rgb(255, 107, 127));
        } else {
            pen.inner_line(from, top, wide, 15.0, 1.0, ink(255, 107, 127, 0.5));
        }
        if missed {
            pen.text(from + 6.0, base - 0.5, &task.due, mono, Color32::from_rgb(16, 21, 25));
        } else {
            pen.glass(from + 6.0, base - 0.5, &task.due, mono, Color32::from_rgb(234, 163, 174), halo);
        }
        from
    } else {
        pen.glass_to(right, base, &task.due, mono, if task.settled && !task.at_risk { DIM } else { due_ink }, halo)
    };
    if !task.tall {
        let colour = if task.settled { DIM } else { TEXT };
        let room = due - if task.calendar.is_some() { 28.0 } else { 8.0 } - left;
        pen.cut(left, y + 13.5, room, &task.name, words(11.0), colour, Some(halo));
        letters(due - 20.0, y + 12.5);
        let amount = set(MONO, 11.0).spaced(-0.11);
        pen.glass_to(x + 451.0, y + 13.0, &task.amount, amount, if task.settled || task.amount == "—" { DIM } else { TEXT }, halo);
        return;
    }
    let room = x + 451.0 - left - if task.calendar.is_some() { 20.0 } else { 0.0 };
    let end = pen.cut(left, y + 15.0, room, &task.name, strong(12.0), TEXT, Some(halo));
    letters(end + 6.0, y + 14.0);
    let mut end = left;
    if let Some(planned) = &task.planned {
        end = pen.glass(end, y + 30.0, planned, words(11.0), DIM, halo);
    }
    let (set, colour) = if task.counts { (strong(11.0), TEXT) } else { (words(11.0), DIM) };
    pen.cut(end, y + 30.0, left + 124.0 - end, &task.left, set, colour, Some(halo));
    if let Some((long, done)) = task.bar {
        let (x, y) = (x + 160.0, y + 23.0);
        let long = long.min(due - 8.0 - x);
        pen.fill(x + 1.0, y + 1.0, (long - 2.0) * done, 4.0, PAPER);
        pen.inner_line(x, y, long, 6.0, 1.0, ink(214, 224, 234, 0.5));
    }
}

// ---------------------------------------------------------------- the notes

/// The notes' window. The text goes in `notes_text`.
pub fn notes(pen: &Pen, note: &str, lit: bool) -> (f32, f32) {
    let place = window(pen, &NOTES, "Notes", "M-07", GLASS_NOTES, false, Beside { note, ..Beside::default() });
    if lit {
        let [x, y, w, h] = NOTES.screen();
        pen.inner_line(x, y, w, h, 1.0, AMBER);
    }
    place
}

/// Where the notes' text goes: x, y, width, height.
pub fn notes_text() -> [f32; 4] {
    let [x, y, w, h] = NOTES.screen();
    [x + 8.0, y + 6.0, w - 16.0, h - 12.0]
}

// ---------------------------------------------------------------- the menu

/// A line of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuLine {
    /// A choice, and the key that does the same.
    Choice(String, &'static str),
    /// One of several, and whether it is the one that holds.
    One(bool, String),
    /// What the menu is about.
    Info(String),
    Rule,
}

/// Where the TaskDeck menu hangs, under its key.
pub const MENU: [f32; 2] = [1660.0, 26.0];

/// A menu's box from its corner `at`, moved so that all of it is on the stage:
/// x, y, width, height.
pub fn menu_box(at: [f32; 2], lines: &[MenuLine], wide: impl Fn(&str) -> f32) -> [f32; 4] {
    let widest = lines.iter().map(|line| match line {
        MenuLine::Choice(text, "") | MenuLine::Info(text) => wide(text),
        // The cap stands at the end of the line.
        MenuLine::Choice(text, _) => wide(text) + 32.0,
        MenuLine::One(_, text) => 16.0 + wide(text),
        MenuLine::Rule => 0.0,
    });
    let (w, h) = ((widest.fold(0.0, f32::max) + 28.0).max(250.0).ceil(), 12.0 + lines.iter().map(menu_line).sum::<f32>());
    [at[0].min(super::SIZE.x - w - 4.0), at[1].min(super::SIZE.y - h - 4.0), w, h]
}

fn menu_line(line: &MenuLine) -> f32 {
    match line {
        MenuLine::Choice(..) | MenuLine::One(..) | MenuLine::Info(_) => 25.0,
        MenuLine::Rule => 8.0,
    }
}

/// Where each choice is in a box that starts at `top`: y and height, across
/// all of it.
pub fn menu_choices(top: f32, lines: &[MenuLine]) -> Vec<[f32; 2]> {
    let mut y = top + 6.0;
    let mut places = Vec::new();
    for line in lines {
        if let MenuLine::Choice(..) | MenuLine::One(..) = line {
            places.push([y, menu_line(line)]);
        }
        y += menu_line(line);
    }
    places
}

/// A menu, open.
pub fn menu(pen: &Pen, place: [f32; 4], lines: &[MenuLine], under_pointer: Option<usize>) {
    let [x, y, w, h] = place;
    pen.soften();
    pen.glow(x, y + 10.0, w, h, 14.0, ink(0, 0, 0, 0.6));
    pen.ring(x, y, w, h, 1.0, ink(200, 212, 224, 0.26));
    pen.fill(x, y, w, h, Color32::from_rgb(14, 17, 21));
    let (mut at, mut choices) = (y + 6.0, 0);
    // One that can be taken; a sign has a place of its own before the words.
    let mut choice = |at: f32, sign: Option<&str>, text: &str, key: &str| {
        let on = under_pointer == Some(choices);
        choices += 1;
        if on {
            pen.fill(x + 3.0, at, w - 6.0, 25.0, ink(184, 203, 224, 0.14));
        }
        let colour = if on { Color32::WHITE } else { TEXT };
        if let Some(sign) = sign {
            pen.text(x + 15.0, at + 17.0, sign, set(WORD, 12.0), colour);
        }
        pen.text(x + if sign.is_some() { 31.0 } else { 15.0 }, at + 17.0, text, words(12.0), colour);
        if !key.is_empty() {
            let wide = pen.width(key, set(MONO_SEMI, 10.0)) + 10.0;
            key_cap(pen, x + w - 13.0 - wide, at + 6.0, 14.0, 5.0, key);
        }
    };
    for line in lines {
        match line {
            MenuLine::Info(text) => drop(pen.text(x + 15.0, at + 17.0, text, words(12.0), FAINT)),
            MenuLine::One(holds, text) => choice(at, Some(if *holds { "✓" } else { "" }), text, ""),
            MenuLine::Choice(text, key) => match text.strip_prefix("★ ") {
                Some(rest) => choice(at, Some("★"), rest, key),
                None => choice(at, None, text, key),
            },
            MenuLine::Rule => {
                pen.fill(x + 5.0, at + 3.0, w - 10.0, 1.0, ink(0, 0, 0, 0.5));
                pen.fill(x + 5.0, at + 4.0, w - 10.0, 1.0, ink(254, 255, 255, 0.1));
            }
        }
        at += menu_line(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The column keeps the handover's places at rest, and gives the tasks what
    /// the windows above them do not need.
    #[test]
    fn the_side_column_fills_the_height() {
        let [taskdeck, load, tasks] = column(160.0, LOAD_AT_REST);
        assert_eq!((taskdeck.y, taskdeck.h), (2.0, 160.0));
        assert_eq!((load.y, load.h), (168.0, 110.0));
        assert_eq!((tasks.y, tasks.h), (284.0, 680.0));
        let [_, _, tasks] = column(200.0, 125.0);
        assert_eq!(tasks.y + tasks.h + 6.0, NOTES.y);
        assert_eq!(tasks.h, 625.0);
        assert_eq!(load_height(1), LOAD_AT_REST);
    }

    #[test]
    fn the_strips_keys_stand_from_the_right() {
        assert_eq!(key_at(0, 1, 100.0), [1413.0, 104.0]);
        assert_eq!([0, 1, 2].map(|at| key_at(at, 3, 734.0)[0]), [1373.0, 1393.0, 1413.0]);
        for (_, rows) in GLYPHS {
            assert!(rows.iter().all(|row| row.len() == 7));
        }
    }

    #[test]
    fn the_menus_choices_stand_in_its_box() {
        let choice = |text: &str| MenuLine::Choice(text.into(), "");
        let lines = [MenuLine::Info("Fri 18 Dec".into()), choice("Settings"), MenuLine::One(true, "Office day".into()), MenuLine::Rule, choice("Quit")];
        let narrow = |text: &str| text.len() as f32 * 5.0;
        let [_, y, _, h] = menu_box(MENU, &lines, narrow);
        let places = menu_choices(y, &lines);
        assert_eq!(places, [[57.0, 25.0], [82.0, 25.0], [115.0, 25.0]]);
        assert!(places.iter().all(|[top, tall]| *top >= y && top + tall <= y + h));
        assert_eq!(menu_box(MENU, &lines, |_| 300.0)[2], 344.0, "as wide as what is in it");
        let [x, y, w, h] = menu_box([1900.0, 1060.0], &lines, narrow);
        assert!(x + w <= 1920.0 && y + h <= 1080.0, "all of it is on the stage");
    }
}

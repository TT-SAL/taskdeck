//! The typed line (CONSOLE, DOCUMENTATION.md §14.19): one line of words that
//! makes a task, an event, an all-day event or a routine. The words may come
//! in any order; what is not understood is the name.
//!
//! | | |
//! |---|---|
//! | a day | `today` `tom` `fri` `+3d` `+2w` `14.1` `14.1.2027` `24.` `in 2 weeks` `next mon` `Dec 24` `perjantai` |
//! | hours, which make an event | `9-13` `1215-13` `14:00` `15.30` `3pm` `7-9pm` `noon` `at 14` `tomorrow 15` |
//! | a length | `30m` `2h` `1.5h` `1h30` `90 min` |
//! | a deadline | `by fri` `by 21.12 16:00` `due fri 15` |
//! | with hours, a routine | `daily` `weekdays` `weekly` `every tue` |
//! | the rest | `!4` `~week` `@work` `*` `allday` `26.12-28.12` `for:exam` |
//! | a name, as it is written | `"Read by Friday"` `\2.3` |
//!
//! It is the prototype's `parse.js` (branch `design/next-screen`), and the
//! handover's 93 lines with what each reads as are its test. Beyond them it
//! differs where the prototype guesses: a date or an hour that does not exist
//! (31.2, 25-26) is never read as another one, a weekday beside a date is that
//! date ("mon 11.01"), and commas, spaces around a dash and "7 - 9 pm" are read
//! as one would say them. What is left out the screen can say.

use chrono::{Datelike, NaiveDate};

use super::edit::Routine;
use super::{DAY, EVERY_DAY, Event, EventId, FARTHEST, Horizon, Plan, ROUTINES, Task};

const WEEKDAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const DAY_WORDS: [&str; 9] = ["today", "tomorrow", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const FINNISH: [(&str, &str); 10] = [
    ("maanantai", "mon"),
    ("tiistai", "tue"),
    ("keskiviikko", "wed"),
    ("torstai", "thu"),
    ("perjantai", "fri"),
    ("lauantai", "sat"),
    ("sunnuntai", "sun"),
    ("tänään", "today"),
    ("tanaan", "today"),
    ("huomenna", "tomorrow"),
];

/// How often a routine comes round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Daily,
    Weekdays,
    /// On the weekday of its day.
    Weekly,
}

/// What a line makes.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Task {
        estimate: Option<i32>,
        due: Option<(i32, i32)>,
        horizon: Option<Horizon>,
        severity: Option<u8>,
        /// The event it prepares for.
        prepares: Option<EventId>,
    },
    /// `off` is time that is spoken for: a routine if it repeats, else time
    /// off on that day. An end after midnight lies past `DAY`.
    Event { day: i32, start: i32, end: i32, off: bool, repeats: Option<Repeat> },
    AllDay { day: i32, days: i32 },
}

/// A line that was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Typed {
    pub title: String,
    pub what: What,
    /// Its calendar, as an index into `Plan::calendars`.
    pub calendar: Option<usize>,
    pub star: bool,
    /// Words that were read as a time or a date, though they may well belong
    /// into the name.
    pub took: Vec<String>,
    /// Words that look like a time or a date, but like none that exists.
    pub unread: Vec<String>,
    /// What else there is to say about the reading.
    pub notes: Vec<String>,
    /// What `for:` named, when no event is called that.
    pub unmatched: Option<String>,
    /// How long an event lasts was not said: it has an hour.
    pub open: bool,
}

/// The part of a word that is still to be read.
struct Word<'a>(&'a str);

impl<'a> Word<'a> {
    fn eat(&mut self, text: &str) -> bool {
        self.0.strip_prefix(text).is_some_and(|rest| {
            self.0 = rest;
            true
        })
    }

    /// The first of `any` that comes next.
    fn eat_any<'t>(&mut self, any: &[&'t str]) -> Option<&'t str> {
        any.iter().copied().find(|text| self.eat(text))
    }

    /// The digits that come next, at least `least`, at most `most`.
    fn digits(&mut self, least: usize, most: usize) -> Option<i32> {
        let count = self.0.bytes().take(most).take_while(u8::is_ascii_digit).count();
        if count < least {
            return None;
        }
        let (digits, rest) = self.0.split_at(count);
        self.0 = rest;
        digits.parse().ok()
    }

    fn ended(&self) -> bool {
        self.0.is_empty()
    }
}

/// One to three numbers with a dot or a colon between, as a time or a date
/// is: `9.75`, `25:99`, `9.70-10.20`, and `13pm`.
fn looks_like_a_time(word: &str) -> bool {
    let pair = |w: &mut Word| w.digits(1, 3).is_some() && w.eat_any(&[".", ":"]).is_some() && w.digits(1, 3).is_some();
    let mut w = Word(word);
    if pair(&mut w) {
        w.eat(".");
        if w.ended() || (w.eat("-") && pair(&mut w) && w.ended()) {
            return true;
        }
    }
    let mut w = Word(word);
    w.digits(1, 2).is_some() && (w.eat_any(&[".", ":"]).is_none() || w.digits(2, 2).is_some()) && w.eat_any(&["am", "pm"]).is_some() && w.ended()
}

/// One time of the clock: `14:00`, `3pm`, `3:30pm`; `15.30` only where `dot`
/// says that it cannot be a date.
fn time_of(word: &str, dot: bool) -> Option<i32> {
    let mut w = Word(word);
    let hour = w.digits(1, 2)?;
    let sign = w.eat_any(&[":", "."]);
    let minute = if sign.is_some() { w.digits(2, 2)? } else { 0 };
    if let Some(half) = w.eat_any(&["am", "pm"]) {
        return (w.ended() && (1..=12).contains(&hour) && minute < 60).then(|| twelve(hour, half) * 60 + minute);
    }
    let said = match sign {
        Some(":") => true,
        Some(_) => dot,
        None => false,
    };
    (said && w.ended() && hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// An hour of the twelve-hour clock.
fn twelve(hour: i32, half: &str) -> i32 {
    hour % 12 + if half == "pm" { 12 } else { 0 }
}

/// An hour with or without minutes: `9`, `9.30`, `930`, `1215`, up to 24.
fn clock(text: &str) -> Option<i32> {
    let mut w = Word(text);
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let (hour, minute) = match digits {
        1 | 2 => (w.digits(1, 2)?, if w.eat_any(&[":", "."]).is_some() { w.digits(2, 2)? } else { 0 }),
        3 | 4 => (w.digits(1, digits - 2)?, w.digits(2, 2)?),
        _ => return None,
    };
    (w.ended() && minute < 60 && hour * 60 + minute <= DAY).then_some(hour * 60 + minute)
}

/// Hours from and to: `9-13`, `1215-13`, `12:15-13:00`, `22-2` past midnight.
/// Small numbers, as in "3-4 pages", are no hours of a day; written as a clock
/// shows them, `03:00-04:00`, they are, and any end may lie on the next day.
/// The prototype has no hours before five.
fn hours_of(word: &str) -> Option<(i32, i32)> {
    let (from, to) = word.split_once('-')?;
    let (start, mut end) = (clock(from)?, clock(to)?);
    let plain = from.contains(':') && to.contains(':');
    if end <= start && (plain || (start >= 720 && end <= 600)) {
        end += DAY;
    }
    ((plain || (start >= 300 && end <= 2040)) && start < DAY && start < end).then_some((start, end))
}

/// A length: `30m`, `30min`, `2h`, `1.5h`, `1,5h`, `1h30`, `1h30m`.
fn length_of(word: &str) -> Option<i32> {
    let mut w = Word(word);
    let whole = w.digits(1, 4)?;
    if w.eat("m") {
        w.eat("in");
        return w.ended().then_some(whole);
    }
    let part = if w.eat_any(&[".", ","]).is_some() {
        let count = w.0.bytes().take_while(u8::is_ascii_digit).count();
        let part: f64 = format!("0.{}", w.0.get(..count).filter(|digits| !digits.is_empty())?).parse().ok()?;
        w.0 = &w.0[count..];
        part
    } else {
        0.0
    };
    if !w.eat("h") {
        return None;
    }
    let minutes = w.digits(1, 2).unwrap_or(0);
    if minutes > 0 {
        w.eat("m");
    }
    w.ended().then_some(whole * 60 + (part * 60.0).round() as i32 + minutes)
}

/// An amount of time alone, as an answer to "how long": `30`, `45 min`, `1h`,
/// `1h 30`, `1,5 h`. In minutes; `None` for anything else, and for none.
pub fn amount(text: &str) -> Option<i32> {
    let text = text.trim().to_lowercase();
    let (hours, rest) = match text.split_once('h') {
        Some((hours, rest)) => (length_of(&format!("{}h", hours.trim_end()))?, rest.trim()),
        None => (0, text.as_str()),
    };
    let minutes = rest.strip_suffix("min").or_else(|| rest.strip_suffix('m')).unwrap_or(rest).trim_end();
    let minutes = if rest.is_empty() { 0 } else { minutes.parse::<u16>().ok()? };
    Some(hours + i32::from(minutes)).filter(|minutes| *minutes > 0)
}

/// Whether the word counts minutes or hours: `min`, `hours`.
fn unit_of(word: &str) -> Option<&'static str> {
    match word {
        "min" | "mins" | "minute" | "minutes" => Some("m"),
        "h" | "hr" | "hrs" | "hour" | "hours" => Some("h"),
        _ => None,
    }
}

/// A number, with or without a fraction.
fn is_number(word: &str) -> bool {
    let mut parts = word.splitn(2, ['.', ',']);
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    parts.next().is_some_and(digits) && parts.next().is_none_or(digits)
}

/// The month a word names, from 1: `dec`, `Dec.`, `december`, `sept`.
fn month_of(word: &str) -> Option<i32> {
    let word = word.strip_suffix('.').unwrap_or(word);
    let word = if word == "sept" { "sep" } else { word };
    let at = MONTHS.iter().position(|month| word == *month || word == &month[..3])?;
    Some(at as i32 + 1)
}

/// The day of a month beside its name: `24`, `24th`, `24.`, and `24,` after it.
fn day_of_month(word: &str, comma: bool) -> Option<i32> {
    let mut w = Word(word);
    let day = w.digits(1, 2)?;
    w.eat_any(&["st", "nd", "rd", "th", "."]);
    if comma {
        w.eat(",");
    }
    w.ended().then_some(day)
}

fn weekday_of(word: &str) -> Option<i32> {
    let (at, rest) = WEEKDAYS.iter().enumerate().find_map(|(at, short)| Some((at, word.strip_prefix(short)?)))?;
    matches!(rest, "" | "day" | "sday" | "nesday" | "rsday" | "urday").then_some(at as i32)
}

/// Hours however they are written: `9-13`, `14:00–15:00`, `7-9pm`; for the
/// line's reader, as it writes them itself.
fn hours_written(word: &str) -> Option<String> {
    let word = word.replace(['–', '—'], "-");
    twelve_hours(&word).or_else(|| hours_of(&word).map(|_| word))
}

/// `am` or `pm`, also as `p.m.`.
fn half_of(word: &str) -> Option<&'static str> {
    match word {
        "am" | "a.m." | "a.m" => Some("am"),
        "pm" | "p.m." | "p.m" => Some("pm"),
        _ => None,
    }
}

/// `2027-01-14` as `14.1.2027`.
fn iso_date(word: &str) -> Option<String> {
    let mut w = Word(word);
    let year = w.digits(4, 4)?;
    let month = Some(w.eat("-")).filter(|dash| *dash).and_then(|_| w.digits(2, 2))?;
    let day = Some(w.eat("-")).filter(|dash| *dash).and_then(|_| w.digits(2, 2))?;
    (w.ended() && NaiveDate::from_ymd_opt(year, month as u32, day as u32).is_some()).then(|| format!("{day}.{month}.{year}"))
}

/// How many letters have to change to make one word the other.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let change = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(corner + 1);
        }
    }
    row[b.len()]
}

/// A word of the line, or a quoted name.
enum Token {
    Name(String),
    Word(String),
}

impl Token {
    /// In small letters, unless it is to be left as it is.
    fn low(&self) -> String {
        match self {
            Token::Word(word) if !word.starts_with('\\') => word.to_lowercase(),
            _ => String::new(),
        }
    }
}

/// A name as a line keeps it: in quotes, where `\"` is a quote in the name.
pub fn quoted(name: &str) -> String {
    let mut out = String::from("\"");
    let mut letters = name.chars().peekable();
    while let Some(letter) = letters.next() {
        if letter == '"' || letter == '\\' && matches!(letters.peek(), None | Some('"' | '\\')) {
            out.push('\\');
        }
        out.push(letter);
    }
    out + "\""
}

/// A quoted name up to its closing quote, and what comes after that.
fn unquoted(text: &str) -> Option<(String, &str)> {
    let mut name = String::new();
    let mut letters = text.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        match (letter, letters.peek()) {
            ('"', _) => return Some((name, &text[at + 1..])),
            ('\\', Some((_, kept @ ('"' | '\\')))) => {
                name.push(*kept);
                letters.next();
            }
            _ => name.push(letter),
        }
    }
    None
}

/// The line's words, with quoted names in one piece.
fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut rest = text;
    let words = |text: &str, out: &mut Vec<Token>| out.extend(text.split_whitespace().map(|word| Token::Word(word.into())));
    while let Some((before, after)) = rest.split_once('"') {
        let Some((name, after)) = unquoted(after) else { break };
        words(before, &mut out);
        out.push(Token::Name(name));
        rest = after;
    }
    words(rest, &mut out);
    out
}

/// The hours of a day window that is typed: `window 7-24`, `window
/// 07:00-23:00`, `window 7 to 21`. `Some(None)` is a line that begins like
/// one and is none.
pub fn window(text: &str) -> Option<Option<(i32, i32)>> {
    let text = text.trim().to_lowercase();
    let rest = text.strip_prefix("window").filter(|rest| rest.starts_with(char::is_whitespace))?.trim_start();
    if !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let hour = |text: &str| {
        let mut w = Word(text.trim());
        let hour = w.digits(1, 2)?;
        w.eat(":00");
        w.ended().then_some(hour)
    };
    Some(["-", "–", "to"].iter().find_map(|sign| rest.split_once(sign)).and_then(|(from, to)| Some((hour(from)?, hour(to)?))))
}

impl Plan {
    /// The day a word names, counted from today.
    fn day_named(&self, word: &str) -> Option<i32> {
        match word {
            "today" | "tod" => return Some(0),
            "tom" | "tomorrow" | "tmrw" => return Some(1),
            _ => {}
        }
        if let Some(weekday) = weekday_of(word) {
            // Today's own weekday is next week's.
            return Some((weekday - self.weekday(0) - 1).rem_euclid(7) + 1);
        }
        let mut w = Word(word);
        if w.eat("+") {
            let count = w.digits(1, 4)?;
            let days = if w.eat("d") { count } else if w.eat("w") { count * 7 } else { return None };
            return w.ended().then_some(days);
        }
        let from_today = |date: NaiveDate| i32::try_from((date - self.today).num_days()).ok().filter(|day| day.abs() <= FARTHEST);
        let day = w.digits(1, 2)? as u32;
        let sign = w.eat_any(&[".", "/"])?;
        if w.ended() {
            // `24.`: the next one there is.
            return if sign == "." { (0..62).find(|d| self.date(*d).day() == day) } else { None };
        }
        let month = w.digits(1, 2)? as u32;
        if w.ended() || w.0 == "." {
            // Without a year: the next one, this year or the one after.
            let year = self.today.year();
            let ahead = |year| NaiveDate::from_ymd_opt(year, month, day).filter(|date| *date >= self.today);
            return ahead(year).or_else(|| ahead(year + 1)).and_then(from_today);
        }
        w.eat_any(&[".", "/"])?;
        // With a year it is exactly that day, also a past one.
        let digits = w.0.len();
        let year = w.digits(2, 4).filter(|_| w.ended() && digits != 3)?;
        NaiveDate::from_ymd_opt(if digits == 2 { 2000 + year } else { year }, month, day).and_then(from_today)
    }

    /// The day a word was meant to name: `tomorow`, `wendesday`.
    fn day_meant(&self, word: &str) -> Option<&'static str> {
        if !(5..=10).contains(&word.len()) || !word.bytes().all(|b| b.is_ascii_lowercase()) || self.day_named(word).is_some() {
            return None;
        }
        DAY_WORDS.into_iter().find(|day| distance(word, day) <= if day.len() >= 7 { 2 } else { 1 })
    }

    /// Without the commas behind a date, an hour or a length, also one of
    /// several words: "21.12, 14:00", "24 Dec, 14:00", "klo 14, ota kortti".
    /// "Tom, Ann and Bob" are people, "mon, 14-15" is a day.
    fn without_commas(&self, mut tokens: Vec<Token>) -> Vec<Token> {
        for at in 0..tokens.len() {
            let low = |at: Option<usize>| at.and_then(|at| tokens.get(at)).map(Token::low).unwrap_or_default();
            let Token::Word(word) = &tokens[at] else { continue };
            let Some(bare) = word.strip_suffix(',').filter(|bare| !bare.starts_with('\\')) else { continue };
            let (l, next, before, sooner) = (bare.to_lowercase(), low(at.checked_add(1)), low(at.checked_sub(1)), low(at.checked_sub(2)));
            let digit = |word: &str| word.starts_with(|c: char| c.is_ascii_digit());
            let read = self.day_named(&l).is_some() || digit(&l) && (time_of(&l, true).is_some() || hours_written(&l).is_some() || length_of(&l).is_some() || iso_date(&l).is_some());
            let of_month = |word: &str| day_of_month(word, false).is_some();
            let ends = month_of(&l).is_some() && of_month(&before)
                || of_month(&l) && (month_of(&before).is_some() || matches!(before.as_str(), "at" | "klo" | "kello" | "-" | "–" | "—"))
                || digit(&l) && l.len() == 4 && (month_of(&before).is_some() || month_of(&sooner).is_some() && of_month(&before))
                || half_of(&l).is_some() && digit(&before);
            if ends || read && (digit(&l) || digit(&next)) {
                tokens[at] = Token::Word(bare.into());
            }
        }
        tokens
    }

    /// The ways people write things, turned into the short forms: "2 pm", "90
    /// min", "in 2 weeks", "next mon", "every tue", "for 2h", "klo 15.30".
    fn short_forms(&self, tokens: Vec<Token>, notes: &mut Vec<String>) -> Vec<Token> {
        let tokens = self.without_commas(tokens);
        let low = |at: usize| tokens.get(at).map(Token::low).unwrap_or_default();
        let digits = |word: &str, most: usize| (1..=most).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit());
        // A dash between spaces: "24.12 - 26.12" are days, and "7 pm - 9 pm",
        // "7.30 – 9.30" and "14:00 - 15:00" are hours. In short, and how many
        // words that was.
        let dash = |word: &str| matches!(word, "-" | "–" | "—");
        let hour = |at: usize| {
            let (word, half) = (low(at), half_of(&low(at + 1)));
            word.starts_with(|c: char| c.is_ascii_digit()).then(|| (format!("{word}{}", half.unwrap_or_default()), at + 1 + usize::from(half.is_some())))
        };
        let apart = |at: usize| {
            if dash(&low(at + 1)) && self.dates(&low(at), &low(at + 2)).is_some() {
                return Some((format!("{}-{}", low(at), low(at + 2)), 2));
            }
            let (from, between) = hour(at)?;
            let (to, end) = hour(between + 1).filter(|_| dash(&low(between)))?;
            Some((hours_written(&format!("{from}-{to}"))?, end - at - 1))
        };
        let mut out = Vec::with_capacity(tokens.len());
        let mut skip = 0;
        for (at, token) in tokens.iter().enumerate() {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let word = match token {
                Token::Name(name) => {
                    out.push(Token::Name(name.clone()));
                    continue;
                }
                Token::Word(word) if word.starts_with('\\') => {
                    out.push(Token::Word(word.clone()));
                    continue;
                }
                Token::Word(word) => word,
            };
            let word = word.clone();
            let (l, next, after) = (word.to_lowercase(), low(at + 1), low(at + 2));
            // The year behind a month's name, if it is one that is planned for.
            let year = |at: usize| Some(low(at)).filter(|word| digits(word, 4) && word.len() == 4).filter(|word| word.parse::<i32>().is_ok_and(|year| (self.today.year() - 1..=self.today.year() + 20).contains(&year)));
            let mut put = |text: String, words: usize| {
                out.push(Token::Word(text));
                skip = words;
            };
            let is_clock = || {
                let mut w = Word(&l);
                w.digits(1, 2).is_some() && (w.eat_any(&[":", "."]).is_none() || w.digits(2, 2).is_some()) && w.ended()
            };
            if let Some((short, words)) = apart(at) {
                put(short, words);
            } else if let Some(half) = half_of(&next).filter(|_| is_clock()) {
                put(format!("{l}{half}"), 1);
            } else if let Some(hours) = half_of(&next).and_then(|half| twelve_hours(&format!("{l}{half}"))) {
                put(hours, 1);
            } else if let (true, Some(unit)) = (is_number(&l), unit_of(&next)) {
                put(format!("{l}{unit}"), 1);
            } else if l == "in" && digits(&next, 3) && matches!(after.as_str(), "day" | "days" | "week" | "weeks") {
                put(format!("+{next}{}", &after[..1]), 2);
            } else if l == "next" && next == "week" {
                put(format!("+{}d", 7 - self.weekday(0)), 1);
            } else if matches!(l.as_str(), "next" | "on" | "this") && (self.day_named(&next).is_some() || self.day_meant(&next).is_some()) {
                // "on fri" is "fri".
            } else if l == "every" && matches!(next.as_str(), "day" | "weekday" | "weekdays" | "week") {
                put(match next.as_str() { "day" => "daily", "week" => "weekly", _ => "weekdays" }.into(), 1);
            } else if l == "every" && weekday_of(next.strip_suffix('s').unwrap_or(&next)).is_some() {
                out.push(Token::Word("weekly".into()));
                out.push(Token::Word(next.strip_suffix('s').unwrap_or(&next).into()));
                skip = 1;
            } else if l == "for" && (length_of(&next).is_some() || (is_number(&next) && unit_of(&after).is_some())) {
                // "for 2h" is "2h".
            } else if matches!(l.as_str(), "klo" | "kello") && (digits(&next, 4) && clock(&next).is_some() || time_of(&next, true).is_some() || hours_written(&next).is_some()) {
                put("at".into(), 0);
            } else if let Some((_, day)) = FINNISH.iter().find(|(finnish, _)| l == *finnish || l.strip_suffix("na") == Some(finnish)) {
                put((*day).into(), 0);
            } else if l == "noon" {
                put("12:00".into(), 0);
            } else if let (Some(month), Some(day)) = (month_of(&l), day_of_month(&next, true)) {
                // The dot after it marks a date that was written out.
                put(format!("{day}.{month}.{}", year(at + 2).unwrap_or_default()), if year(at + 2).is_some() { 2 } else { 1 });
            } else if let (Some(day), Some(month)) = (day_of_month(&l, false), month_of(&next)) {
                put(format!("{day}.{month}.{}", year(at + 2).unwrap_or_default()), if year(at + 2).is_some() { 2 } else { 1 });
            } else if let Some(hours) = hours_written(&l).filter(|hours| *hours != l) {
                put(hours, 0);
            } else if let Some(date) = iso_date(&l) {
                put(date, 0);
            } else if let Some((from, until)) = l.split_once(['–', '—']).filter(|(from, until)| self.dates(from, until).is_some()) {
                put(format!("{from}-{until}"), 0);
            } else if let Some(day) = self.day_meant(&l) {
                notes.push(format!("read “{word}” as {day}"));
                put(day.into(), 0);
            } else {
                put(word, 0);
            }
        }
        out
    }

    /// The calendar `@word` means: by its letters, or by a word of its name.
    fn calendar_named(&self, word: &str) -> Option<usize> {
        self.calendars.iter().position(|calendar| calendar.letters.to_lowercase().starts_with(word) || calendar.name.to_lowercase().split(' ').any(|part| part.starts_with(word)))
    }

    /// The event `for:exam-stat` means: all its parts are in the title. A
    /// landmark wins, then the soonest.
    fn event_meant(&self, word: &str) -> Option<&Event> {
        let word = word.to_lowercase();
        let parts: Vec<&str> = word.split(['-', '_', '+']).collect();
        self.events
            .iter()
            .filter(|event| {
                let title = event.title.to_lowercase();
                event.day >= 0 && !event.repeats && !event.is_zone() && parts.iter().all(|part| title.contains(part))
            })
            .min_by_key(|event| (!event.star, event.day))
    }

    /// Reads a typed line. `front` is the day an event without one is on;
    /// `prepares` the event a task is already known to prepare for. `None`
    /// while there is no name yet.
    pub fn read(&self, text: &str, front: i32, prepares: Option<EventId>) -> Option<Typed> {
        /// A word that says it repeats, and where it would stand in the name.
        struct Repeats {
            how: Repeat,
            word: String,
            before: usize,
            first: bool,
        }
        // A deadline without an hour is at the end of its day.
        let to = DAY;
        let mut notes = Vec::new();
        let tokens = self.short_forms(tokens(text), &mut notes);
        let number = |word: &str| (matches!(word.len(), 1 | 2) && word.bytes().all(|b| b.is_ascii_digit())).then(|| word.parse::<i32>().ok()).flatten();
        // "by 17" is an hour, "by 28" a day; "30 by 40" is neither.
        let is_when = |at: usize| {
            let word = tokens.get(at).map(Token::low).unwrap_or_default();
            self.day_named(&word).is_some() || number(&word).is_some_and(|number| number <= 31) || time_of(&word, true).is_some()
        };
        let is_hour = |word: &str| number(word).filter(|hour| *hour < 24);

        let mut title: Vec<String> = Vec::new();
        let (mut day, mut start, mut end, mut days, mut estimate) = (None, None, None, 1, 0i32);
        let (mut severity, mut horizon, mut calendar, mut star, mut all_day) = (None, None, None, false, false);
        let (mut repeats, mut wanted): (Option<Repeats>, Option<String>) = (None, None);
        // The deadline's day and minute, once `by` was read.
        let mut due: Option<(Option<i32>, i32)> = None;
        let (mut took, mut unread) = (Vec::new(), Vec::new());
        // Where the last day stood; the time it could have been instead; and a
        // date like 2.3 that may have been a number.
        let (mut day_at, mut dotted, mut bare_date) = (None, None, None);
        // The line begins with "off", as a word of its own: "Off-site meeting"
        // is a name, and so is whatever stands in quotes.
        let mut begins_off = false;
        // The day that counts was named as a weekday; and a time that could
        // have been a date, but one on another weekday.
        let (mut by_name, mut no_date) = (false, None::<String>);

        let mut skip = false;
        for (at, token) in tokens.iter().enumerate() {
            if std::mem::take(&mut skip) {
                continue;
            }
            let word = match token {
                Token::Name(name) => {
                    title.push(name.clone());
                    continue;
                }
                Token::Word(word) => word,
            };
            if let Some(kept) = word.strip_prefix('\\') {
                title.push(kept.into());
                continue;
            }
            let l = word.to_lowercase();
            let has_hours = start.is_some();
            // Of two times the later one counts, and that is said.
            let mut set_time = |minute: i32, due: &mut Option<(Option<i32>, i32)>| {
                let former = match due {
                    Some(due) => Some(std::mem::replace(&mut due.1, minute)).filter(|minute| *minute != to),
                    None => {
                        let former = start.replace(minute);
                        // Behind a span it moves that: it lasts as long as it did.
                        if let Some((from, until)) = former.zip(end) {
                            end = Some(minute + until - from);
                        }
                        former
                    }
                };
                match (former, no_date.take()) {
                    (Some(_), Some(date)) => notes.push(format!("“{date}” is another weekday and was left out")),
                    (Some(former), None) if former != minute => notes.push(format!("only {} counts, not {}", time(minute), time(former))),
                    _ => {}
                }
            };
            if matches!(l.as_str(), "by" | "due") && is_when(at + 1) {
                due.get_or_insert((None, to));
                continue;
            }
            if l == "at" {
                let next = tokens.get(at + 1).map(Token::low).unwrap_or_default();
                if due.is_none() && hours_of(&next).is_some() {
                    continue;
                }
                let digits = next.len() <= 4 && next.bytes().all(|b| b.is_ascii_digit());
                if let Some(minute) = time_of(&next, true).or_else(|| if digits { clock(&next).filter(|minute| *minute < DAY) } else { None }) {
                    set_time(minute, &mut due);
                    skip = true;
                    continue;
                }
            }
            let how = match l.as_str() {
                "daily" => Some(Repeat::Daily),
                "weekdays" => Some(Repeat::Weekdays),
                "weekly" => Some(Repeat::Weekly),
                _ => None,
            };
            if let Some(how) = how {
                // Only the last one can be meant; an earlier one is a word.
                if let Some(earlier) = repeats.take() {
                    title.insert(earlier.before, earlier.word);
                }
                repeats = Some(Repeats { how, word: word.clone(), before: title.len(), first: at == 0 });
                continue;
            }
            match l.as_str() {
                "*" => {
                    star = true;
                    continue;
                }
                "allday" | "all-day" => {
                    all_day = true;
                    continue;
                }
                "!1" | "!2" | "!3" | "!4" | "!5" => {
                    severity = Some(l.as_bytes()[1] - b'0');
                    continue;
                }
                "~days" | "~day" | "~d" => {
                    horizon = Some(Horizon::Days);
                    continue;
                }
                "~week" | "~w" => {
                    horizon = Some(Horizon::Week);
                    continue;
                }
                "~month" | "~m" => {
                    horizon = Some(Horizon::Month);
                    continue;
                }
                "~whenever" | "~any" => {
                    horizon = Some(Horizon::Whenever);
                    continue;
                }
                _ => {}
            }
            if let Some(of) = l.strip_prefix('@').filter(|name| !name.is_empty()).and_then(|name| self.calendar_named(name)) {
                calendar = Some(of);
                continue;
            }
            if let Some(minutes) = length_of(&l) {
                estimate = (estimate + minutes).min(100_000);
                continue;
            }
            if let Some((from, until)) = l.split_once('-').and_then(|(from, until)| self.dates(from, until)) {
                (day, days, all_day) = (Some(from), until - from + 1, true);
                continue;
            }
            if l.len() > 4 && l.starts_with("for:") {
                wanted = Some(word.get(4..).unwrap_or_default().into());
                continue;
            }
            // 15.30 is a time where it is no date, or the day is known. But of
            // "mon 21.12" the date says which Monday, and so it does in
            // "21.12 mon".
            let mut named = self.day_named(&l);
            let known = due.map_or(day, |due| due.0);
            let same_weekday = known.zip(named).is_some_and(|(known, named)| (known - named).rem_euclid(7) == 0);
            let dated = l.starts_with(|c: char| c.is_ascii_digit());
            if !dated && !by_name && same_weekday && weekday_of(&l).is_some() {
                named = known;
            }
            let which = dated && by_name && same_weekday;
            if let Some(minute) = time_of(&l, named.is_none() || known.is_some() && !which) {
                // A date, but on another weekday than the one that was named.
                let date = by_name && named.is_some();
                if date && due.map_or(has_hours, |due| due.1 != to) {
                    notes.push(format!("“{word}” is another weekday and was left out"));
                    continue;
                }
                set_time(minute, &mut due);
                no_date = Some(word.clone()).filter(|_| date);
                continue;
            }
            if let Some(named) = named {
                if let Some(known) = known.filter(|known| *known != named && !which && dotted.is_none()) {
                    let said = |day: i32| self.date(day).format("%a %-d %b").to_string();
                    notes.push(format!("only {} counts, not {}", said(named), said(known)));
                }
                by_name = weekday_of(&l).is_some() && known != Some(named);
                match &mut due {
                    Some(due) => due.0 = Some(named),
                    None => {
                        let bare = l.starts_with(|c: char| c.is_ascii_digit()) && l.ends_with(|c: char| c.is_ascii_digit()) && l.split(['.', '/']).count() == 2;
                        if bare {
                            bare_date = Some(word.clone());
                        }
                        // "15.05 fri": the first one was the time.
                        if start.is_none() {
                            start = dotted;
                        }
                        dotted = time_of(&l, true);
                        (day, day_at) = (Some(named), Some(at));
                    }
                }
                continue;
            }
            if let (None, Some((from, until))) = (due, hours_of(&l)) {
                let former = (start.replace(from), end.replace(until));
                match (former, no_date.take()) {
                    ((Some(_), _), Some(date)) => notes.push(format!("“{date}” is another weekday and was left out")),
                    ((Some(was), ended), None) if (was, ended) != (from, Some(until)) => notes.push(format!("only {}–{} counts, not {}", time(from), time(until % DAY), time(was))),
                    _ => {}
                }
                // An odd or a long span may be part of the name.
                let odd = l.split(|c: char| !c.is_ascii_digit()).any(|digits| digits.len() >= 3);
                if odd || (until - from > 360 && day_at.is_none_or(|day| day + 1 != at) && !l.contains([':', '.'])) {
                    took.push(word.clone());
                }
                continue;
            }
            if let (Some((None, _)), Some(number @ 24..=31)) = (due, number(&l)) {
                // "by 28": the next one there is.
                due = Some((self.day_named(&format!("{number}.")), to));
                continue;
            }
            if let Some(hour) = is_hour(&l) {
                match &mut due {
                    Some(due) if due.1 == to => {
                        due.1 = hour * 60;
                        continue;
                    }
                    // Right after the day: "tomorrow 15".
                    None if start.is_none() && day_at.is_some_and(|day| day + 1 == at) => {
                        start = Some(hour * 60);
                        continue;
                    }
                    _ => {}
                }
            }
            if looks_like_a_time(&l) {
                unread.push(word.clone());
            }
            begins_off |= title.is_empty() && l == "off";
            title.push(word.clone());
        }

        // "fri 15.05" is five past three; but nobody means twelve past ten by
        // "mon 22.12".
        if let Some(date) = no_date.filter(|date| time_of(date, true).is_some_and(|minute| minute % 5 != 0)) {
            notes.push(format!("read “{date}” as an hour: as a date it is another weekday"));
        }
        // Without hours "weekly review" is only a name.
        if start.is_none() && let Some(word) = repeats.take() {
            if !word.first {
                notes.push(format!("“{}” kept in the name: with hours, like 18-19, it would repeat", word.word));
            }
            title.insert(word.before, word.word);
        }
        let mut title = title.join(" ");
        if let (true, Some(word)) = (title.is_empty(), &repeats)
            && text.split_whitespace().any(|typed| typed.to_lowercase() == word.word.to_lowercase())
        {
            // "Daily 10.15-10.30" is a routine called Daily.
            title = word.word[..1].to_uppercase() + &word.word[1..];
        }
        if title.is_empty() {
            return None;
        }
        let off = begins_off && start.is_some();
        if off {
            // An earlier "daily" may stand before it by now.
            let rest = title.get(..3).filter(|word| word.eq_ignore_ascii_case("off")).map_or(title.as_str(), |_| title[3..].trim_start());
            title = if rest.is_empty() { "Off".into() } else { rest.into() };
        }

        let event = match (&wanted, prepares) {
            (Some(word), _) => self.event_meant(word),
            (None, Some(id)) => self.events.iter().find(|event| event.id == id),
            (None, None) => None,
        };
        let unmatched = wanted.filter(|_| event.is_none());
        // A date beside the deadline is not left out in silence.
        if let (Some(day), Some(_), None) = (day, due, start) {
            notes.push(format!("only the deadline counts, not {}", self.date(day).format("%a %-d %b")));
        }
        if let (Some(event), None, None, None) = (event, due, start, horizon) {
            // Due when the event starts, unless the line says otherwise.
            due = Some((Some(event.day), if event.all_day { to } else { event.start }));
        }

        let open = start.is_some() && end.is_none() && estimate == 0;
        // What an event has not is not left out in silence.
        let left_out: Vec<&str> = if start.is_none() { Vec::new() } else { [(due.is_some() && event.is_none(), "deadline"), (severity.is_some(), "severity"), (horizon.is_some(), "horizon"), (estimate > 0 && end.is_some(), "length beside its hours")].into_iter().filter_map(|(there, what)| there.then_some(what)).collect() };
        if !left_out.is_empty() {
            notes.push(format!("an event has no {}: left out", left_out.join(", no ")));
        }
        let what = if let Some(start) = start {
            // A length that was said goes on past midnight; an hour that is only
            // supposed does not.
            let end = end.unwrap_or_else(|| if estimate > 0 { start + estimate.min(DAY) } else { (start + 60).min(DAY) });
            if estimate > DAY {
                notes.push("an event lasts 24h at most".into());
            }
            if days > 1 {
                notes.push("hours are of one day: only the first counts".into());
            }
            // Whatever repeats at a time is time that is spoken for.
            What::Event { day: day.unwrap_or(front), start, end, off: off || repeats.is_some(), repeats: repeats.map(|word| word.how) }
        } else if all_day || (day.is_some() && estimate == 0 && due.is_none() && horizon.is_none() && severity.is_none()) {
            if days == 1 {
                took.extend(bare_date);
            }
            What::AllDay { day: day.unwrap_or(front), days }
        } else {
            // A date without `by` may have been a number of the name's.
            took.extend(bare_date.filter(|_| due.is_none()));
            let due = due.or(day.map(|day| (Some(day), to))).map(|(day, minute)| (day.unwrap_or(i32::from(minute <= self.now)), minute));
            What::Task { estimate: Some(estimate).filter(|minutes| *minutes > 0), due, horizon, severity, prepares: event.map(|event| event.id) }
        };
        Some(Typed { title, what, calendar, star, took, unread, notes, unmatched, open })
    }

    /// `26.12-28.12`: the first and the last day.
    fn dates(&self, from: &str, until: &str) -> Option<(i32, i32)> {
        let date = |text: &str| {
            let text = text.strip_suffix('.').unwrap_or(text);
            text.contains(['.', '/']).then(|| self.day_named(text)).flatten()
        };
        let pair = |text: &str| text.trim_end_matches('.').split(['.', '/']).count() == 2;
        let (first, last) = (date(from).filter(|_| pair(from))?, date(until).filter(|_| pair(until))?);
        (last >= first).then_some((first, last))
    }

    // ------------------------------------------------------------ and back

    /// A day as a line writes it: `24.12`, with its year where the date alone
    /// would be read as another day.
    pub fn day_written(&self, day: i32) -> String {
        let date = self.date(day);
        let short = format!("{}.{}", date.day(), date.month());
        if self.day_named(&short) == Some(day) { short } else { format!("{short}.{}", date.year()) }
    }

    /// The line that says all that is known of a task: typed again it is the
    /// same one.
    pub fn task_line(&self, task: &Task) -> String {
        let mut line = quoted(&task.name);
        if let Some(estimate) = task.estimate {
            line += &format!(" {}", length(estimate));
        }
        match task.due {
            Some((day, minute)) => {
                line += &format!(" by {}", self.day_written(day));
                if minute < DAY {
                    line += &format!(" {}", time(minute));
                }
            }
            None => {
                line += match task.horizon {
                    Horizon::Days => " ~days",
                    Horizon::Week => " ~week",
                    Horizon::Month => " ~month",
                    Horizon::Whenever => " ~whenever",
                }
            }
        }
        if let Some(severity) = task.severity {
            line += &format!(" !{severity}");
        }
        if task.job {
            line += " @work";
        }
        line + if task.star { " *" } else { "" }
    }
}

impl Plan {
    /// An event as a line: its name, its day or days, its hours, its calendar
    /// and its star.
    pub fn event_line(&self, event: &Event) -> String {
        let mut line = format!("{} {}", quoted(&event.title), self.day_written(event.day));
        if event.days > 1 {
            line += &format!("-{}", self.day_written(event.day + event.days - 1));
        }
        if event.all_day {
            line += " allday";
        } else if event.end == event.start {
            // One the board has no length for.
            line += &format!(" {}", time(event.start));
        } else {
            line += &format!(" {}", hours(event.start, event.end));
        }
        if let Some(calendar) = self.calendars.get(event.calendar) {
            line += &format!(" @{}", calendar.letters.to_lowercase());
        }
        line + if event.star { " *" } else { "" }
    }

    /// A routine as a line. The line knows every day, weekdays and one day a
    /// week; of other sets of days it says nothing, and they stay.
    pub fn routine_line(&self, routine: &Routine) -> String {
        let (name, hours) = (quoted(&routine.name), hours(routine.start, routine.end));
        match routine.weekdays {
            0 => format!("{name} {} {hours} @{}", self.day_written(routine.day), self.calendars.get(ROUTINES).map_or("rt".into(), |calendar| calendar.letters.to_lowercase())),
            EVERY_DAY => format!("{name} {hours} daily"),
            super::WEEKDAYS => format!("{name} {hours} weekdays"),
            days if days.is_power_of_two() => format!("{name} {hours} every {}", WEEKDAYS[days.trailing_zeros() as usize]),
            _ => format!("{name} {hours}"),
        }
    }
}

/// Hours as a line writes them: `09:00-13:00`, `22:00-02:00`, `19:00-24:00`.
pub fn hours(start: i32, end: i32) -> String {
    format!("{}-{}", time(start), time(if end > DAY { end - DAY } else { end }))
}

/// `7-9pm`, `9am-10am`, `11-1pm` by the clock of 24 hours.
fn twelve_hours(word: &str) -> Option<String> {
    let mut w = Word(word);
    let from = w.digits(1, 2)?;
    let minutes = |w: &mut Word| if w.eat_any(&[":", "."]).is_some() { w.digits(2, 2) } else { Some(0) };
    let from_minutes = minutes(&mut w)?;
    let from_half = w.eat_any(&["am", "pm"]);
    if !w.eat("-") {
        return None;
    }
    let to = w.digits(1, 2)?;
    let to_minutes = minutes(&mut w)?;
    let to_half = w.eat_any(&["am", "pm"])?;
    if !w.ended() || !(1..=12).contains(&from) || !(1..=12).contains(&to) {
        return None;
    }
    let (mut start, end) = (twelve(from, from_half.unwrap_or(to_half)), twelve(to, to_half));
    if from_half.is_none() && to_half == "pm" && start > end {
        start -= 12;
    }
    Some(format!("{start:02}:{from_minutes:02}-{end:02}:{to_minutes:02}"))
}

/// `45m`, `2h`, `1h30`.
fn length(minutes: i32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h{minutes:02}"),
    }
}

/// `09:30`.
fn time(minute: i32) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

#[cfg(test)]
mod tests {
    use super::super::{Calendar, Settings};
    use super::*;
    use serde_json::{Value, json};

    /// The handover's `planner/typed-lines.json`: lines, and what the
    /// prototype reads in each.
    fn lines() -> Value {
        serde_json::from_str(include_str!("typed-lines.json")).unwrap()
    }

    fn board(file: &Value) -> Plan {
        let now = chrono::NaiveDateTime::parse_from_str(file["now"].as_str().unwrap(), "%Y-%m-%dT%H:%M").unwrap();
        let mut plan = Plan::new(now.date(), 13 * 60 + 13, Settings::default());
        let calendars = file["calendars"].as_object().unwrap();
        plan.calendars = ["me", "wk", "le", "un", "gc", "ho"]
            .iter()
            .map(|letters| Calendar { name: calendars[*letters].as_str().unwrap().into(), letters: letters.to_uppercase(), colour: [0; 3], work: *letters == "wk" })
            .collect();
        for (n, e) in file["events"].as_array().unwrap().iter().enumerate() {
            let start = e["start"].as_i64().unwrap() as i32;
            let mut event = Event::new(EventId::Item(n as u64 + 1), e["day"].as_i64().unwrap() as i32, start, start + 180, e["title"].as_str().unwrap(), 2);
            event.star = e.get("starred").is_some();
            plan.events.push(event);
        }
        plan.index();
        plan
    }

    /// A reading as the file writes it.
    fn said(plan: &Plan, typed: &Typed) -> Value {
        let mut said = json!({ "title": typed.title });
        match &typed.what {
            What::Task { estimate, due, horizon, severity, prepares } => {
                said["kind"] = "task".into();
                said["minutes"] = json!(estimate);
                match due {
                    Some((day, minute)) => said["due"] = json!({ "day": day, "minute": minute }),
                    None => {
                        said["horizon"] = match horizon.unwrap_or(Horizon::Week) {
                            Horizon::Days => "days",
                            Horizon::Week => "week",
                            Horizon::Month => "month",
                            Horizon::Whenever => "whenever",
                        }
                        .into()
                    }
                }
                said["severity"] = severity.unwrap_or(3).into();
                if let Some(id) = prepares {
                    said["prepFor"] = plan.events.iter().find(|event| event.id == *id).unwrap().title.as_str().into();
                }
            }
            What::Event { day, start, end, off, repeats } => {
                said["kind"] = if repeats.is_some() { "routine" } else if *off { "off time" } else { "event" }.into();
                (said["day"], said["start"], said["end"]) = (json!(day), json!(start), json!(end));
                if let Some(repeats) = repeats {
                    said["repeats"] = match repeats {
                        Repeat::Daily => "daily".into(),
                        Repeat::Weekdays => "weekdays".into(),
                        Repeat::Weekly => format!("every {}", plan.date(*day).format("%a")).into(),
                    };
                }
            }
            What::AllDay { day, days } => {
                (said["kind"], said["day"]) = ("all-day".into(), json!(day));
                if *days > 1 {
                    said["days"] = json!(days);
                }
            }
        }
        if let Some(calendar) = typed.calendar {
            said["calendar"] = plan.calendars[calendar].letters.to_lowercase().into();
        }
        if typed.star {
            said["star"] = true.into();
        }
        let kind = if matches!(typed.what, What::Event { .. }) { "a time" } else { "a date" };
        let says: Vec<String> = (typed.took.iter().map(|word| format!("read “{word}” as {kind}")))
            .chain(typed.unread.iter().map(|word| format!("not read as a time or date: {word}")))
            .chain(typed.notes.iter().cloned())
            .chain(typed.unmatched.iter().map(|word| format!("nothing matches {word}")))
            .collect();
        if !says.is_empty() {
            said["says"] = json!(says);
        }
        said
    }

    /// Every line of the handover reads as it does there.
    #[test]
    fn every_line_reads_as_the_prototype_reads_it() {
        let file = lines();
        let plan = board(&file);
        let all = file["lines"].as_array().unwrap();
        assert_eq!(all.len(), 93);
        for line in all {
            let typed = line["typed"].as_str().unwrap();
            let ours = match window(typed) {
                Some(hours) => {
                    let (from, to) = hours.unwrap_or_else(|| panic!("{typed}: two hours"));
                    json!({ "kind": "day window", "from": from, "to": to })
                }
                None => plan.read(typed, 0, None).map_or(Value::Null, |read| said(&plan, &read)),
            };
            assert_eq!(ours, line["reads"], "{typed}");
        }
    }

    fn plan() -> Plan {
        board(&lines())
    }

    /// Whatever stands in quotes, or behind a `\`, is the name.
    #[test]
    fn a_quoted_name_is_never_read() {
        let plan = plan();
        for name in ["by fri 15", "24.12", "9-13 daily", "!4 * @work", "in 2 weeks", "off", "for:exam", "tomorow", "3 pm", "window 7-24"] {
            let read = plan.read(&format!("\"{name}\" 30m"), 0, None).unwrap();
            assert_eq!((read.title.as_str(), &read.what), (name, &What::Task { estimate: Some(30), due: None, horizon: None, severity: None, prepares: None }), "{name}");
            assert!(read.notes.is_empty() && read.took.is_empty() && read.unread.is_empty() && !read.star && read.calendar.is_none());
        }
        assert_eq!(plan.read("\\fri \\by \\!4 1h", 0, None).unwrap().title, "fri by !4");
        assert_eq!(plan.read("say \"hello", 0, None).unwrap().title, "say \"hello", "a quote that never ends is a letter");
        // Written out and read again a name is the same, whatever is in it.
        for name in ["Read \"Dune\"", "24\" monitor", "\"", "\\", "C:\\temp\\", "a\\\"b", "\\\\\"\"\\", "it's", "%s {} \\ /"] {
            assert_eq!(plan.read(&format!("{} 30m", quoted(name)), 0, None).unwrap().title, name, "{}", quoted(name));
        }
        assert_eq!((quoted("24\" monitor"), quoted("C:\\temp")), ("\"24\\\" monitor\"".into(), "\"C:\\temp\"".into()));
    }

    /// "off" is time off as a word of its own, at the start; not in a longer
    /// word, nor in quotes. The prototype takes "Off-site meeting" for time off
    /// called "-site meeting".
    #[test]
    fn only_the_word_off_is_time_off() {
        let plan = plan();
        let read = |line: &str| {
            let read = plan.read(line, 0, None).unwrap();
            (read.title, matches!(read.what, What::Event { off: true, .. }))
        };
        for (line, title, off) in [("off fri 19-24", "Off", true), ("Off gym 18-19", "gym", true), ("OFF 18-19", "Off", true), ("Off-site meeting 9-10", "Off-site meeting", false), ("Offä 9-10", "Offä", false), ("\"Off work\" 17-18", "Off work", false), ("day off 9-10", "day off", false), ("\\off 9-10", "off", false)] {
            assert_eq!(read(line), (title.into(), off), "{line}");
        }
    }

    /// A date or an hour that does not exist is no other one. The prototype
    /// read 31.2 as the third of March and 25-26 as one in the morning.
    #[test]
    fn what_does_not_exist_stays_in_the_name() {
        let plan = plan();
        let read = plan.read("essay by 31.2", 0, None).unwrap();
        assert_eq!((read.title.as_str(), read.unread.as_slice()), ("essay by 31.2", ["31.2".to_string()].as_slice()));
        for name in ["pages 25-26", "read 1299-13", "rows 22-30", "room 13pm", "essay 31.11.2027"] {
            let read = plan.read(name, 0, None).unwrap();
            assert_eq!(read.title, name);
            assert!(matches!(read.what, What::Task { due: None, .. }), "{name}: {read:?}");
        }
        assert_eq!(plan.day_named("29.2"), None, "neither this year nor the next has one");
        assert_eq!(plan.read("99999999999h of 99999999m work +99999d", 0, None).unwrap().title, "99999999999h of 99999999m work +99999d");
    }

    /// A line that says all of a task, typed again, is that task.
    #[test]
    fn a_task_written_out_reads_as_itself() {
        let mut plan = plan();
        let mut tasks = Vec::new();
        for (n, due) in [None, Some((0, 960)), Some((0, 1440)), Some((3, 720)), Some((13, 1439)), Some((74, 1440)), Some((-3, 900)), Some((-400, 1440)), Some((400, 1440))].into_iter().enumerate() {
            for horizon in [Horizon::Days, Horizon::Week, Horizon::Month, Horizon::Whenever] {
                let mut task = Task::new(n as u64, format!("name {n} \"by fri\" !2"));
                (task.due, task.horizon) = (due, horizon);
                task.estimate = [None, Some(15), Some(90), Some(120), Some(1200)][n % 5];
                task.severity = [None, Some(1), Some(5)][n % 3];
                (task.star, task.job) = (n % 2 == 0, n % 4 == 1);
                tasks.push(task);
            }
        }
        for window in [(480, 1440), (420, 1320)] {
            plan.settings.window = window;
            for task in &tasks {
                let line = plan.task_line(task);
                let read = plan.read(&line, 0, None).unwrap_or_else(|| panic!("{line}: nothing"));
                assert_eq!(read.title, task.name, "{line}");
                let What::Task { estimate, due, horizon, severity, .. } = read.what else { panic!("{line}: a task") };
                assert_eq!((estimate, due, severity), (task.estimate, task.due, task.severity), "{line}");
                assert_eq!(horizon, if due.is_none() { Some(task.horizon) } else { None }, "{line}");
                assert_eq!((read.star, read.calendar.is_some()), (task.star, task.job), "{line}");
            }
        }
        assert_eq!(plan.day_written(74), "2.3");
        assert_eq!(plan.day_written(-3), "15.12.2026", "alone it would be next year's");
    }

    /// The same for an event, past midnight and over days, too.
    #[test]
    fn an_event_written_out_reads_as_itself() {
        let plan = plan();
        let hours = [(480, 540), (1320, 1560), (1380, 1440), (0, 420), (75, 90), (1200, 2160), (540, 1980), (1425, 1440), (1425, 2865)];
        for (start, end, days, all_day) in hours.map(|(start, end)| (start, end, 1, false)).into_iter().chain([(480, 1440, 1, true), (480, 1440, 4, true)]) {
            for day in [0, 5, 13, 40] {
                let mut event = Event::new(EventId::Item(9), day, start, end, "tea at 5 \"sharp\"", 1);
                (event.days, event.all_day, event.star) = (days, all_day, day == 5);
                let line = plan.event_line(&event);
                let read = plan.read(&line, 0, None).unwrap_or_else(|| panic!("{line}: nothing"));
                let what = if all_day { What::AllDay { day, days } } else { What::Event { day, start, end, off: false, repeats: None } };
                assert_eq!((read.title.as_str(), read.what, read.calendar, read.star), (event.title.as_str(), what, Some(1), event.star), "{line}");
            }
        }
    }

    /// The same for a routine: the days of the week that the line has no word
    /// for it does not name.
    #[test]
    fn a_routine_written_out_reads_as_itself() {
        let plan = plan();
        for (weekdays, repeats, day) in [(EVERY_DAY, Some(Repeat::Daily), 0), (super::super::WEEKDAYS, Some(Repeat::Weekdays), 0), (0b10, Some(Repeat::Weekly), 4), (0b1_0000, Some(Repeat::Weekly), 7), (0b101, None, 0)] {
            for (start, end) in [(1080, 1170), (0, 420), (1320, 1440)] {
                let line = plan.routine_line(&Routine { id: 1, name: "Gym at 6".into(), weekdays, day: 0, start, end });
                let read = plan.read(&line, 0, None).unwrap();
                assert_eq!((read.title.as_str(), read.what), ("Gym at 6", What::Event { day, start, end, off: repeats.is_some(), repeats }), "{line}");
            }
        }
        let mut plan = plan;
        plan.calendars.insert(ROUTINES, Calendar { name: "Routines".into(), letters: "RT".into(), colour: [0; 3], work: false });
        let line = plan.routine_line(&Routine { id: 1, name: "Off".into(), weekdays: 0, day: 2, start: 1140, end: 1440 });
        assert_eq!(line, "\"Off\" 20.12 19:00-24:00 @rt");
        let read = plan.read(&line, 0, None).unwrap();
        assert_eq!((read.title.as_str(), read.calendar), ("Off", Some(ROUTINES)));
    }

    /// Days off from one to another, however the dash is written; and "off" is
    /// taken off the name, not what stands before it.
    #[test]
    fn days_off_have_any_dash() {
        let plan = plan();
        for line in ["off 24.12-26.12", "off 24.12 - 26.12", "off 24.12–26.12", "off 24.12 – 26.12"] {
            let read = plan.read(line, 0, None).unwrap();
            assert_eq!((read.title.as_str(), read.what), ("off", What::AllDay { day: 6, days: 3 }), "{line}");
        }
        assert_eq!(plan.read("off 20.12 - 22.12", 0, None).unwrap().what, What::AllDay { day: 2, days: 3 });
        assert_eq!(plan.read("daily off weekly 9-10", 0, None).unwrap().title, "daily off");
    }

    /// A line that names a horizon has no deadline, also where it prepares for
    /// an event: so the line of such a task makes the same task again.
    #[test]
    fn a_prep_task_may_have_no_deadline() {
        let mut plan = plan();
        let talk = EventId::Item(77);
        plan.events.push(Event::new(talk, 3, 840, 900, "Talk", 0));
        plan.index();
        let due = |line: &str| if let What::Task { due, prepares, .. } = plan.read(line, 0, Some(talk)).unwrap().what { (due, prepares) } else { panic!("{line}") };
        assert_eq!(due("slides 2h"), (Some((3, 840)), Some(talk)));
        assert_eq!(due("\"slides\" ~whenever !3"), (None, Some(talk)));
        assert_eq!(due("slides by 20.12"), (Some((2, DAY)), Some(talk)));
    }

    /// What people type besides, where the prototype reads something else
    /// without a word: a date in the wrong week, seven in the morning, a year
    /// too early. The line and what it makes, and what is said of it.
    #[test]
    fn what_people_type_is_what_they_get() {
        let plan = plan();
        let event = |day, start, end| What::Event { day, start, end, off: false, repeats: None };
        let task = |due: Option<(i32, i32)>, estimate: Option<i32>| What::Task { estimate, due, horizon: None, severity: None, prepares: None };
        let day = |year, month, date| (NaiveDate::from_ymd_opt(year, month, date).unwrap() - plan.today).num_days() as i32;
        let all: Vec<(&str, &str, What, &[&str])> = vec![
            // A weekday beside its date is that date, before it or after it.
            ("Exam mon 11.01 9:00", "Exam", event(24, 540, 600), &[]),
            ("Exam 11.1 mon 14-15", "Exam", event(24, 840, 900), &[]),
            ("Dentist 11.1.2027 mon 14-15", "Dentist", event(24, 840, 900), &[]),
            ("Exam fri 08.01 12-15", "Exam", event(21, 720, 900), &[]),
            ("Essay 2h by tue 12.01", "Essay", task(Some((25, DAY)), Some(120)), &[]),
            ("meeting tue 15.30", "meeting", event(4, 930, 990), &[]),
            ("call fri 15.05", "call", event(7, 905, 965), &[]),
            ("call 15.05 fri", "call", event(7, 905, 965), &[]),
            // Beside another weekday it is none, and that is said.
            ("Dentist mon 22.12 14:00", "Dentist", event(3, 840, 900), &["“22.12” is another weekday and was left out"]),
            ("Gym sat sun 10-12", "Gym", event(2, 600, 720), &["only Sun 20 Dec counts, not Sat 19 Dec"]),
            ("Gym mon 9:00 10:00", "Gym", event(3, 600, 660), &["only 10:00 counts, not 09:00"]),
            // Hours with spaces, with a long dash, with the half of the day apart.
            ("Dentist mon 14:00 - 15:00", "Dentist", event(3, 840, 900), &[]),
            ("Dentist mon 14:00–15:00", "Dentist", event(3, 840, 900), &[]),
            ("dinner mon 7-9 pm", "dinner", event(3, 1140, 1260), &[]),
            ("dinner mon 7pm - 9pm", "dinner", event(3, 1140, 1260), &[]),
            ("call mon 3 p.m.", "call", event(3, 900, 960), &[]),
            ("kokous klo 9-10", "kokous", event(0, 540, 600), &[]),
            ("Dentist at 14-15", "Dentist", event(0, 840, 900), &[]),
            // A length goes on past midnight.
            ("Film mon 23:15 2h", "Film", event(3, 1395, 1515), &[]),
            ("New Year party 31.12 21:00 6h", "New Year party", event(13, 1260, 1620), &[]),
            ("Film mon 23:15", "Film", event(3, 1395, 1440), &[]),
            // Commas, and dates as computers write them.
            ("Dentist 21.12, 14:00", "Dentist", event(3, 840, 900), &[]),
            ("Lunch tomorrow, 12-13", "Lunch", event(1, 720, 780), &[]),
            ("Milk, eggs, 30m", "Milk, eggs,", task(None, Some(30)), &[]),
            ("Call Tom, Ann and Bob 30m", "Call Tom, Ann and Bob", task(None, Some(30)), &[]),
            ("exam 2027-01-14 9-12", "exam", event(27, 540, 720), &[]),
            // The year behind a month.
            ("renew passport by 3 May 2029", "renew passport", task(Some((day(2029, 5, 3), DAY)), None), &[]),
            ("exam 14 Jan 2028 9-12", "exam", event(day(2028, 1, 14), 540, 720), &[]),
            ("report by 24. Jan", "report", task(Some((37, DAY)), None), &[]),
            ("walk 24 dec 2000 steps 1h", "walk 2000 steps", task(Some((6, DAY)), Some(60)), &[]),
            // Days of the month after "by"; more than that is a number.
            ("report by 28", "report", task(Some((10, DAY)), None), &[]),
            ("call by 17", "call", task(Some((0, 1020)), None), &[]),
            ("Order 30 by 40 frames 15m", "Order 30 by 40 frames", task(None, Some(15)), &[]),
            // An event has no deadline, and what may have been a number is said.
            ("Read chapters 9-10 by fri !4", "Read chapters", event(0, 540, 600), &["an event has no deadline, no severity: left out"]),
            ("Meeting 14-15 30m", "Meeting", event(0, 840, 900), &["an event has no length beside its hours: left out"]),
            // The same beside hours from one to another, and without any.
            ("Exam tue 11.01 9-12", "Exam", event(4, 540, 720), &["“11.01” is another weekday and was left out"]),
            ("Exam 9-12 thu 15.01", "Exam", event(6, 540, 720), &["“15.01” is another weekday and was left out"]),
            ("Dentist mon 22.12", "Dentist", event(3, 1332, 1392), &["read “22.12” as an hour: as a date it is another weekday"]),
            ("Essay 2h by mon 22.12", "Essay", task(Some((3, 1332)), Some(120)), &["read “22.12” as an hour: as a date it is another weekday"]),
            // Hours in several words, whatever stands between and after them.
            ("dinner mon 7 - 9 pm", "dinner", event(3, 1140, 1260), &[]),
            ("dinner mon 7:30 - 9:30 pm", "dinner", event(3, 1170, 1290), &[]),
            ("dinner mon 7.30-9.30 pm", "dinner", event(3, 1170, 1290), &[]),
            ("dinner mon 7 pm - 9 pm", "dinner", event(3, 1140, 1260), &[]),
            ("Film mon 9 pm - 1 am", "Film", event(3, 1260, 1500), &[]),
            ("dinner 7 – 9 p.m., at Tom's", "dinner at Tom's", event(0, 1140, 1260), &[]),
            ("Meeting 10:00 - 11:30, room 5", "Meeting room 5", event(0, 600, 690), &[]),
            ("Meeting 14:00 - 15:30, 21.12", "Meeting", event(3, 840, 930), &[]),
            // Commas behind a date or an hour of several words.
            ("Exam 24 Dec, 14:00", "Exam", event(6, 840, 900), &[]),
            ("Exam Dec 24 2026, 14:00", "Exam", event(6, 840, 900), &[]),
            ("Exam 24 Dec 2026, 14:00", "Exam", event(6, 840, 900), &[]),
            ("Exam 2027-01-14, 9-12", "Exam", event(27, 540, 720), &[]),
            ("Dentist mon klo 14, ota kortti", "Dentist ota kortti", event(3, 840, 900), &[]),
            ("Dentist at 14, bring card", "Dentist bring card", event(0, 840, 900), &[]),
            ("klo 14x", "klo 14x", task(None, None), &[]),
            // Of two spans the later one counts; an hour behind one moves it.
            ("Dentist 14:00-15:00 16-17", "Dentist", event(0, 960, 1020), &["only 16:00–17:00 counts, not 14:00"]),
            ("Dentist 14:00-15:30 16:00", "Dentist", event(0, 960, 1050), &["only 16:00 counts, not 14:00"]),
            ("Trip 24.12-26.12 9-10", "Trip", event(6, 540, 600), &["hours are of one day: only the first counts"]),
            ("Flight 23:00 26h", "Flight", event(0, 1380, 2820), &["an event lasts 24h at most"]),
            ("Notes 21.12 by fri", "Notes", task(Some((7, DAY)), None), &["only the deadline counts, not Mon 21 Dec"]),
        ];
        for (line, title, what, notes) in all {
            let read = plan.read(line, 0, None).unwrap();
            assert_eq!((read.title.as_str(), &read.what), (title, &what), "{line}");
            assert_eq!(read.notes, notes, "{line}");
            assert!(read.unread.is_empty(), "{line}: {:?}", read.unread);
        }
        assert_eq!(plan.read("Section 2.3 notes 1h", 0, None).unwrap().took, ["2.3"]);
        assert_eq!(plan.read("Section notes 1h by 2.3", 0, None).unwrap().took, [""; 0]);
    }

    #[test]
    fn an_amount_is_read_in_every_way() {
        for (text, minutes) in [("30", 30), (" 45 min", 45), ("20m", 20), ("1h", 60), ("1 h 30", 90), ("1h30m", 90), ("1,5h", 90), ("1.25 h 5 min", 80), ("90 m", 90)] {
            assert_eq!(amount(text), Some(minutes), "{text}");
        }
        for text in ["", "0", "0h", "h", "soon", "1h later", "-5", "30 pages", "99999999", "1:30"] {
            assert_eq!(amount(text), None, "{text}");
        }
    }

    /// The day in front takes an event that names none; the hour after `by`
    /// alone is the next one there is.
    #[test]
    fn what_is_left_out_is_the_nearest() {
        let plan = plan();
        assert_eq!(plan.read("lunch 12-13", 4, None).unwrap().what, What::Event { day: 4, start: 720, end: 780, off: false, repeats: None });
        assert_eq!(plan.read("festival allday", 4, None).unwrap().what, What::AllDay { day: 4, days: 1 });
        let due = |line: &str| match plan.read(line, 4, None).unwrap().what {
            What::Task { due, .. } => due,
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!((due("call by 17"), due("call by 9"), due("call by 13:13")), (Some((0, 1020)), Some((1, 540)), Some((1, 793))));
        // A prep task keeps its event, and is due when that starts.
        let read = plan.read("study 3h", 0, Some(EventId::Item(2))).unwrap();
        assert_eq!(read.what, What::Task { estimate: Some(180), due: Some((33, 720)), horizon: None, severity: None, prepares: Some(EventId::Item(2)) });
        let read = plan.read("study 3h by 2.1", 0, Some(EventId::Item(2))).unwrap();
        assert!(matches!(read.what, What::Task { due: Some((15, 1440)), .. }));
    }

    /// Months in every way they are written, on either side of the day.
    #[test]
    fn months_are_read_in_words() {
        let plan = plan();
        for (n, month) in MONTHS.iter().enumerate() {
            let date = plan.day_named(&format!("3.{}.", n + 1)).unwrap();
            for line in [format!("{month} 3"), format!("3 {}", &month[..3]), format!("{}. 3rd,", month[..3].to_uppercase()), format!("3rd {month}")] {
                assert_eq!(plan.read(&format!("visit {line}"), 0, None).unwrap().what, What::AllDay { day: date, days: 1 }, "{line}");
            }
        }
        assert_eq!(plan.read("visit Sept 3", 0, None).unwrap().what, What::AllDay { day: 259, days: 1 });
    }

    /// The day window is a line of its own.
    #[test]
    fn the_day_window_is_typed() {
        assert_eq!(window("window 7-24"), Some(Some((7, 24))));
        assert_eq!(window(" Window 08:00 – 22:00 "), Some(Some((8, 22))));
        assert_eq!(window("window 7"), Some(None), "one hour is not enough");
        assert_eq!(window("window 7:30-22"), Some(None), "whole hours");
        assert_eq!((window("window cleaning 2h"), window("windows 7-24"), window("window")), (None, None, None));
    }
}

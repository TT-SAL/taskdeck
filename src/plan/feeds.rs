//! What an entry of a subscribed calendar is about, read from what its file
//! says: the course and the kind of a timetable's endless names, a deadline
//! where it is only a moment, and the kind of thing it is, by which one
//! decision holds for all like it. How real timetables and course sites write
//! decided the rules; they are the handover's (`ics.js`).

use chrono::{Datelike, Days, NaiveDate};

/// The parts of a name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Named {
    /// The course's code, where the name has one.
    pub code: Option<String>,
    /// The course's name; without a code, the whole name.
    pub course: String,
    /// What of the course it is: "Lecture", "Assignment 3 is due".
    pub kind: String,
    pub room: String,
}

/// What calendars write before the name of something that is cancelled, where
/// they do not say it otherwise: a timetable "PERUTTU! ", a mail program
/// "Canceled: ", each in its own language.
const CALLED_OFF: [&str; 9] = ["peruttu", "peruutettu", "canceled", "cancelled", "inställt", "inställd", "inställda", "avbokat", "avbokad"];

/// What follows the word that calls it off, if the name begins with one. A
/// sign has to stand between them: "Cancelled flights" is a name.
fn after_called_off(name: &str) -> Option<&str> {
    let name = name.trim_start();
    CALLED_OFF.iter().find_map(|word| {
        // A letter can be of another length in small, so by characters.
        let at = name.char_indices().nth(word.chars().count())?.0;
        let rest = Some(&name[at..]).filter(|_| name[..at].to_lowercase() == **word)?;
        [":", "!", " -", " –", " —"].iter().find_map(|sign| rest.strip_prefix(sign)).filter(|rest| rest.starts_with(char::is_whitespace)).map(str::trim_start)
    })
}

/// Whether the name itself says that it is cancelled.
pub fn is_called_off(summary: &str) -> bool {
    after_called_off(summary).is_some_and(|name| !name.is_empty())
}

/// Two to six capitals, perhaps a dash and one more, two to five digits, and
/// perhaps a last capital: "CS-E4000", "KITE101A".
fn is_code(text: &str) -> bool {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_uppercase());
    let first = text.len() - rest.len();
    let (first_fits, rest) = match rest.strip_prefix('-') {
        Some(rest) => ((2..=6).contains(&first), rest.strip_prefix(|c: char| c.is_ascii_uppercase()).unwrap_or(rest)),
        None => ((2..=7).contains(&first), rest),
    };
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    first_fits && (2..=5).contains(&(rest.len() - after.len())) && (after.is_empty() || (after.len() == 1 && after.as_bytes()[0].is_ascii_uppercase()))
}

/// One or two digits and a dot at the start of `text`: how long they are.
fn short_number(text: &str) -> Option<usize> {
    let digits = text.bytes().take(3).take_while(u8::is_ascii_digit).count();
    ((1..=2).contains(&digits) && text[digits..].starts_with('.')).then_some(digits + 1)
}

/// Where a date like "12.1." begins, with the spaces before it.
fn date_in(text: &str) -> Option<usize> {
    let mut starts = text.char_indices().map(|(at, _)| at);
    starts.find(|at| {
        let from = text[*at..].trim_start();
        short_number(from).and_then(|day| short_number(&from[day..])).is_some()
    })
}

fn before_date(text: &str) -> &str {
    date_in(text).map_or(text, |at| &text[..at])
}

fn is_exam(text: &str) -> bool {
    let text = text.to_lowercase();
    ["tentti", "tentamen", "exam", "kuulustelu"].iter().any(|word| text.contains(word))
}

/// The parts of a name as a calendar writes it, whose entry is at `place`.
pub fn named(summary: &str, place: &str) -> Named {
    let (summary, place) = (super::one_line(summary), super::one_line(place));
    let (whole, place) = (summary.trim(), place.trim());
    let text = after_called_off(whole).filter(|name| !name.is_empty()).unwrap_or(whole);
    // A course site: "What / CODE - Course, mode, period".
    for (at, _) in text.match_indices(" / ") {
        let Some((code, rest)) = text[at + 3..].split_once(" - ") else { continue };
        let course = rest.split(',').next().unwrap_or("");
        if is_code(code) && !course.is_empty() {
            return Named { code: Some(code.into()), course: course.into(), kind: text[..at].into(), room: String::new() };
        }
    }
    // A timetable: "CODE, Course name, [mode] period - Kind - Group - Room". A
    // course's name may have commas, and often stands there twice.
    let parts: Vec<&str> = text.split(" - ").collect();
    let head: Vec<&str> = parts[0].split(", ").collect();
    if head.len() >= 2 && is_code(head[0]) {
        let period = (1..head.len()).find(|at| date_in(head[*at]).is_some()).unwrap_or(head.len());
        let mut names = &head[1..period.max(2)];
        let half = names.len() / 2;
        if names.len() == 2 * half && names[..half] == names[half..] {
            names = &names[..half];
        }
        let names = names.join(", ");
        let (course, period) = (before_date(&names).to_string(), before_date(head.get(period).unwrap_or(&"")).trim());
        let kind = match parts.len() {
            _ if is_exam(period) => period,
            3.. => parts[1],
            _ if period != course => period,
            _ => "",
        };
        let last = parts[parts.len() - 1];
        let room = match parts.len() {
            5.. => last,
            _ if !place.is_empty() => place,
            4 => last,
            _ => "",
        };
        return Named { code: Some(head[0].into()), course, kind: kind.into(), room: room.into() };
    }
    // Anything else: what stands before " / ", for some write a name in two or
    // three languages.
    let first = text.split(" / ").next().unwrap_or("").trim();
    Named { course: if first.is_empty() { text } else { first }.into(), ..Named::default() }
}

impl Named {
    /// What it is itself: the kind, or the name where there is none.
    pub fn what(&self) -> &str {
        if self.kind.is_empty() { &self.course } else { &self.kind }
    }
}

/// What a moment without a length says, as calendars in English, Finnish and
/// Swedish write it at the end of a name.
const OPENS: [&str; 3] = ["opens", "avautuu", "öppnas"];
const DUE: [&str; 7] = ["is due", "closes", "sulkeutuu", "erääntyy", "on palautettava viimeistään", "stängs", "ska lämnas in senast"];

/// `text` without one of `words` at its end, if one is there.
fn without_end<'a>(text: &'a str, words: &[&str]) -> Option<&'a str> {
    words.iter().find_map(|word| {
        // A letter can be of another length in small, so by characters.
        let cut = text.char_indices().rev().nth(word.chars().count().checked_sub(1)?)?.0;
        (text[cut..].to_lowercase() == **word).then(|| text[..cut].strip_suffix(char::is_whitespace)).flatten()
    })
}

/// What it is that opens.
pub fn opens(what: &str) -> Option<&str> {
    without_end(what, &OPENS)
}

/// What it is that is due.
pub fn is_due(what: &str) -> Option<&str> {
    without_end(what, &DUE)
}

/// What stays of a name when its numbers are ignored: "Quiz 1" and "Quiz 7"
/// are of one kind.
pub fn shape(name: &str) -> String {
    let mut out = String::new();
    for word in name.to_lowercase().split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut number = false;
        for c in word.chars() {
            if !c.is_ascii_digit() {
                out.push(c);
            } else if !number {
                out.push('#');
            }
            number = c.is_ascii_digit();
        }
    }
    out
}

/// The hours a deadline's name holds, "Seminar 20.1.2027 klo 9:30-12:30": the
/// day, from and to. Without a year it is the one of `due`, or the next where
/// that is long over by then.
pub fn meets(name: &str, due: NaiveDate) -> Option<(NaiveDate, i32, i32)> {
    let text: Vec<char> = name.chars().collect();
    let digit = |at: usize| text.get(at).and_then(|c| c.to_digit(10)).map(|digit| digit as i32);
    let number = |at: usize, digits: usize| (at..at + digits).try_fold(0, |number, at| Some(number * 10 + digit(at)?));
    let is = |at: usize, any: &str| text.get(at).is_some_and(|c| any.contains(*c));
    // "9:30": the minute of the day, and where it ends.
    let time = |at: usize| [2, 1].into_iter().find_map(|wide| Some((number(at, wide)? * 60 + number(at + wide + 1, 2)?, at + wide + 3)).filter(|_| is(at + wide, ":.")));
    let spaces = |at: usize| at + text[at.min(text.len())..].iter().take_while(|c| c.is_whitespace()).count();
    let span = |at: usize| {
        let (from, end) = time(at)?;
        let dash = spaces(end);
        let (to, _) = is(dash, "-–").then(|| time(spaces(dash + 1))).flatten()?;
        Some((from, to))
    };
    let hours = |from: usize| {
        // Up to twelve signs that are no digits, as few as will do.
        (0..=12).take_while(|gap| *gap == 0 || digit(from + gap - 1).is_none() && from + gap - 1 < text.len()).find_map(|gap| span(from + gap))
    };
    let of_day = |at: usize| {
        [2, 1].into_iter().find_map(|wide| {
            let (day, month_at) = (number(at, wide)?, at + wide + 1);
            is(at + wide, ".").then_some(())?;
            [2, 1].into_iter().find_map(|wide| {
                let (month, after) = (number(month_at, wide)?, month_at + wide + 1);
                is(month_at + wide, ".").then_some(())?;
                let year = number(after, 4);
                let with_year = year.and_then(|_| hours(after + 4));
                let (year, (from, to)) = if let Some(hours) = with_year { (year, hours) } else { (None, hours(after)?) };
                Some((day, month, year, from, to))
            })
        })
    };
    let (day, month, year, from, to) = (0..text.len()).find_map(of_day)?;
    let date = |year: i32| NaiveDate::from_ymd_opt(year, month as u32, day as u32);
    let on = match year {
        Some(year) => date(year)?,
        None => date(due.year()).filter(|on| *on + Days::new(60) >= due).or_else(|| date(due.year() + 1))?,
    };
    (from < to && to <= 1440).then_some((on, from, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Fifty invented names in the forms real calendars have, read as the
    /// handover's prototype reads them.
    #[test]
    fn names_are_read_as_in_the_prototype() {
        let all: Vec<Value> = serde_json::from_str(include_str!("feed-names.json")).unwrap();
        assert!(all.len() > 50);
        for one in &all {
            let text = |name: &str| one[name].as_str().unwrap_or("").to_string();
            let summary = text("summary");
            let is = named(&summary, &text("place"));
            let expected = Named { code: one["code"].as_str().map(String::from), course: text("course"), kind: text("kind"), room: text("room") };
            assert_eq!(is, expected, "{summary}");
            let what = is.what();
            assert_eq!((opens(what).is_some(), is_due(what).is_some()), (one["opens"].as_bool().unwrap(), one["due"].as_bool().unwrap()), "{summary}");
            let rest = opens(what).or(is_due(what)).unwrap_or(what);
            assert_eq!((rest, shape(what)), (text("what").as_str(), text("shape")), "{summary}");
            let near = NaiveDate::from_ymd_opt(2027, 1, 27).unwrap();
            let hours = meets(rest, near).map(|(day, from, to)| serde_json::json!([day.to_string(), from, to]));
            assert_eq!(hours.unwrap_or(Value::Null), one["meets"], "{summary}");
        }
    }

    /// A seminar in January that is due in December is the next January's.
    #[test]
    fn a_date_without_a_year_is_the_next_one() {
        let due = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        assert_eq!(meets("Seminar 20.1. klo 9.30–12.30", due), Some((NaiveDate::from_ymd_opt(2027, 1, 20).unwrap(), 570, 750)));
        assert_eq!(meets("Seminar 18.12. 9:30-12:30", due), Some((NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), 570, 750)));
        assert_eq!(meets("Seminar 29.2. 9:30-12:30", due), None, "no such day");
        assert!(is_called_off("PERUTTU! Lecture") && !is_called_off("PERUTTU"));
        for name in ["Canceled: Budget review", "CANCELLED - Lab", "Peruttu: Luento", "Peruutettu! Kokous", "Inställt: Möte", "inställd – Kurs", " Cancelled: x"] {
            assert!(is_called_off(name), "{name}");
        }
        for name in ["Cancelled flights talk", "Canceled:", "Cancelled:urgent", "Peruttujen lista: maanantai", "Not cancelled: Lab", "İnställt: x", ""] {
            assert!(!is_called_off(name), "{name}");
        }
        assert_eq!(named("Canceled: Budget review", "").course, "Budget review");
    }
}

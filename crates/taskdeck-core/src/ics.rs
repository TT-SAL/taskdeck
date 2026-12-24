//! Today's ICS parser with the zone parameter (core.md §14.6, §20).
//!
//! Ported from today's `src/ics.rs` (lines 1-1417). The changes, all of
//! brief c2: `parse` takes the caller's zone and converts every UTC and
//! `TZID` time with it where today's code used the process zone (CORE-READ-004);
//! `NAME_MAX_CHARS` and `days_in_month` are private copies; `detab` is
//! `crate::compile::detab`; the two zone tables are `BTreeMap`s, since a
//! `HashMap` seeds itself from the OS's random source (CORE-GEN-003). They
//! are only looked up, never walked, so nothing they return changes.
//!
//! Brief c3 (to be core.md §14.6 with spec change 5) bounds the cost of a
//! hostile file without changing what a real one parses to: a `BY…` list is
//! read without duplicates and holds at most `MAX_BY_VALUES`; a `VTIMEZONE`
//! holds at most `MAX_OBSERVANCES` observances and `MAX_TRANSITIONS` points,
//! found by binary search; an event keeps at most `max_occurrences_per_event`
//! `EXDATE`s, `RDATE`s and overrides, and its overrides count towards that
//! limit; span arithmetic is checked; a problem line never quotes the file;
//! ties in the sort are broken by every field.
//!
//! Version 2.0.2 (core.md §14.6, bounds 8 to 11) does the same for memory,
//! since running out of it is not a panic and no guard catches it: a line
//! keeps only the two parameters this reads, and its dates share one zone
//! name; a zone name is at most `MAX_TZID_BYTES`; the zones of one file yield
//! at most `MAX_FILE_TRANSITIONS` points; and the occurrences of one file
//! carry at most `MAX_OCCURRENCE_TEXT` bytes of text.
//!
//! Reading somebody else's calendar.
//!
//! The inverse of `phone::calendar_feed`, and deliberately not its equal. That
//! function writes a format this program controls; this one reads a file
//! fetched from an https URL a user pasted, which is to say **input nobody in
//! this repository wrote**. So it is built the other way round: everything is
//! bounded before it is read, an unreadable event is skipped and counted
//! rather than argued with, and only a file that is structurally not a
//! calendar is refused whole.
//!
//! Nothing here knows about egui, windows, threads or HTTP — the same rule
//! `board.rs` keeps, and for the same reason: it can be tested against a
//! `&str` and nothing else.
//!
//! ## Why a parser of our own
//!
//! The crates that read iCalendar read all of it. This needs a *tenth* of it,
//! and needs that tenth to be bounded, to refuse rather than guess, and to
//! resolve a `TZID` from the file's own `VTIMEZONE` rather than from a copy of
//! the IANA database — half the calendars in the world come out of Outlook,
//! whose `TZID`s (`W. Europe Standard Time`) are not IANA names and would not
//! be found in one. RFC 5545 §3.6.5 requires a file that uses a `TZID` to
//! carry its definition, so the answer is already in the file.
//!
//! What is deliberately left out is listed on `Recurrence`.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeDelta, TimeZone, Timelike, Utc, Weekday};
use serde::{Deserialize, Serialize};

use crate::planner;
use crate::time::{Instant, Zone};

/// Today's `board::NAME_MAX_CHARS`, as a private constant (brief c2).
const NAME_MAX_CHARS: usize = 200;

/* ────────────────────────────── What comes out ───────────────────────────── */

/// One occurrence of a subscribed event, already cut to a single day.
///
/// A span is cut at midnight on the way in rather than at every draw: the
/// calendar asks "what is on this day" once per cell, on an uncapped render
/// loop (§14.1), and the planner asks it again for every reflow. Neither
/// should have to know that an event can run past midnight. `start` and `end`
/// are minutes from midnight on `day`; `end` may be `planner::DAY_MINUTES` and
/// is never below `start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occurrence {
    pub day: NaiveDate,
    pub start: i32,
    pub end: i32,
    /// A `VALUE=DATE` event: no clock. Drawn as a band and **never** a reflow
    /// anchor — "we are away this week" is a fact about the week, not a reason
    /// to refuse to plan Tuesday.
    pub all_day: bool,
    /// `TRANSP:TRANSPARENT`: the owner said this does not occupy them. Drawn,
    /// never anchored. This app's own feed writes it on a due marker, and a
    /// household is quite likely to subscribe TaskDeck to a calendar TaskDeck
    /// feeds — reading our own politeness back as somebody's meeting would
    /// wall off the day with our own due dates.
    pub free: bool,
    pub name: String,
    /// `LOCATION` — where it is. Its own field in the file, and worth its own
    /// line on screen: a university feed writes a room here in a dozen
    /// characters while the summary runs to a hundred, so this is the part
    /// that survives being read at a glance.
    #[serde(default)]
    pub location: String,
    /// `DESCRIPTION`, bounded. Too long to draw in a calendar block, so it is
    /// what a hover or a long press says rather than something painted.
    #[serde(default)]
    pub description: String,
}

impl Occurrence {
    /// Whether this occurrence is a thing the day has to be planned around.
    ///
    /// An all-day band and a `TRANSPARENT` marker are shown and not obeyed;
    /// everything else is time somebody else has already taken.
    pub fn is_busy(&self) -> bool {
        !self.all_day && !self.free && self.end > self.start
    }
}

/// What one fetched file amounted to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// Every occurrence inside the window, sorted by `(day, start, end, name)`.
    /// Sorted so that two fetches of a calendar that did not change compare
    /// equal whatever order the file listed its events in — which is the whole
    /// of the rule that an unchanged refresh must not move the board version.
    pub occurrences: Vec<Occurrence>,
    /// `X-WR-CALNAME`, when the file gives one: what a new subscription is
    /// called before anyone names it.
    pub name: Option<String>,
    /// What was skipped, and why — **one line per reason, with a count**, never
    /// one per event. A calendar of three thousand things this parser does not
    /// read must produce one line, not three thousand.
    pub problems: Vec<String>,
}

/// The bounds a fetched file is read inside.
///
/// Not configuration. These are the line between "a calendar" and "a way to
/// spend this thread's afternoon", and nothing on the far end of a URL gets to
/// move them. Every one is a count the walk spends down, so the parser's cost
/// is a function of these numbers and the window, never of what the file
/// claims about itself.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Deepest `BEGIN:`/`END:` nesting read before the file is refused whole.
    /// A real calendar is three deep: VCALENDAR > VTIMEZONE > STANDARD.
    pub max_depth: usize,
    /// Most unfolded content lines read.
    pub max_lines: usize,
    /// Most `VEVENT`s read from one file.
    pub max_events: usize,
    /// Most occurrences one event may put in the window.
    pub max_occurrences_per_event: usize,
    /// Most occurrences one file may put in the window, everything together.
    pub max_occurrences: usize,
    /// Most candidate periods a rule is walked before the event is given up
    /// on. A `FREQ=DAILY` rule anchored in 1970 is twenty thousand steps from
    /// today; one anchored by a broken exporter is unbounded, and this is
    /// where that stops.
    pub max_rule_steps: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_depth: 8,
            max_lines: 200_000,
            max_events: 20_000,
            max_occurrences_per_event: 1_000,
            max_occurrences: 50_000,
            max_rule_steps: 100_000,
        }
    }
}

/// Most distinct values one `BY…` list of a rule holds (brief c3, bound 1).
///
/// A rule walks every value of its lists once per period, so the length of a
/// list is work on every one of up to `max_rule_steps` steps; it has to be a
/// number this parser chose. The longest list a calendar program writes is a
/// `BYMONTHDAY` of every day of a month counted both ways (62); a `BYDAY`
/// names seven weekdays with a few positions. A longer list is a rule the
/// parser cannot follow, read as today's parser reads one.
const MAX_BY_VALUES: usize = 64;

/// Most observances one `VTIMEZONE` holds (brief c3, bound 2).
///
/// Each observance's rule is walked over the zone's window, so the number of
/// them is work and memory per zone. A zone's whole recorded history (the
/// IANA tables at their longest) is a few hundred changes; Outlook writes two
/// observances with rules. A zone over this is read as an undefined zone.
const MAX_OBSERVANCES: usize = 512;

/// Most transition points one `VTIMEZONE` yields inside the window it is
/// worked out for (brief c3, bound 2).
///
/// The window is the parse window widened to whole years, a year either
/// side: a real zone changes twice a year, so a handful of points; 4,096
/// is that many times over and still a small table to search. A zone over
/// this is read as an undefined zone.
const MAX_TRANSITIONS: usize = 4_096;

/// Most transition points all the zones of one file yield inside the window
/// together (core.md §14.6, bound 10).
///
/// `MAX_TRANSITIONS` bounds one zone, and a file may define thousands. A
/// file that carries every zone of the IANA database asks for a few
/// thousand. A zone that would take the file over this is read as an
/// undefined zone, and so is every zone after it, whose rules are not walked.
const MAX_FILE_TRANSITIONS: usize = 65_536;

/// The longest `TZID`, in bytes, that names a zone (core.md §14.6, bound 9).
///
/// IANA names stay under 40 bytes and Outlook's display names under 100. A
/// longer one is a zone the file did not define, so looking a zone up costs
/// what this parser chose and not what the file wrote.
const MAX_TZID_BYTES: usize = 255;

/// Most bytes of text (names, places, descriptions) the occurrences of one
/// file carry together (core.md §14.6, bound 11).
///
/// Every day of an event has a copy of its texts, up to 2,480 bytes, so
/// `max_occurrences` alone allowed 120 MB from a file of 300 KB. A calendar
/// with 50,000 occurrences and 600 bytes of text on each stays inside; an
/// overlay shows 5,000 (`overlay::EVENTS_MAX`).
const MAX_OCCURRENCE_TEXT: usize = 32 * 1024 * 1024;

/// The steps all the rules of one file may take together, as a multiple of
/// `max_rule_steps` (brief c4, bound 7).
///
/// `max_rule_steps` bounds one rule, and a file holds up to `max_events`
/// events and `MAX_OBSERVANCES` observances per zone: 20,000 daily rules from
/// year 1 walked two billion steps, half a minute, against the 20 s a device
/// has for a fetch. So every rule of one `parse`, of events and of
/// observances alike, spends one counter, in the order the parser follows
/// them. A calendar of 5,000 daily events that began ten years ago needs 18
/// million steps; a hostile file can spend no more than the budget, about a
/// third of a second in a release build. A count of steps, never a time: the
/// parser reads no clock.
const RULE_BUDGET_FACTOR: usize = 200;

/// How often (in steps and in events) the caller's stop callback is asked:
/// every this many calls of `Watch::halted`, so that a clock read behind it
/// costs nothing next to the work between two asks.
const STOP_EVERY: u32 = 64;

/// The caller's stop callback (`parse_until`), asked now and then from inside
/// the expansion loops; once it said stop it keeps saying it (H17, review
/// finding L5).
struct Watch<'s> {
    stop: &'s dyn Fn() -> bool,
    ticks: u32,
    stopped: bool,
}

impl Watch<'_> {
    fn halted(&mut self) -> bool {
        if !self.stopped {
            self.ticks = self.ticks.wrapping_add(1);
            if self.ticks.is_multiple_of(STOP_EVERY) && (self.stop)() {
                self.stopped = true;
            }
        }
        self.stopped
    }
}

/// The steps left of one `parse`'s budget (brief c4, bound 7), and the
/// caller's watch.
struct StepBudget<'s> {
    left: usize,
    watch: Watch<'s>,
}

impl<'s> StepBudget<'s> {
    fn for_file(limits: &Limits, stop: &'s dyn Fn() -> bool) -> Self {
        StepBudget {
            left: limits.max_rule_steps.saturating_mul(RULE_BUDGET_FACTOR),
            watch: Watch { stop, ticks: 0, stopped: false },
        }
    }

    /// The most steps the next rule may take: its own limit, or what is
    /// left of the file's if that is less.
    fn allowed(&self, limits: &Limits) -> usize {
        limits.max_rule_steps.min(self.left)
    }

    fn spend(&mut self, steps: usize) {
        self.left = self.left.saturating_sub(steps);
    }
}

/// Most lines `Parsed::problems` holds (brief c3, bound 5).
///
/// One line per kind of problem, and the kinds are this module's own fixed
/// texts, fewer than this; the bound holds should a kind ever be added.
const MAX_PROBLEM_LINES: usize = 64;

/// Reasons things were skipped, each counted once however often it happened.
///
/// A reason is one of this module's fixed texts and never quotes the file:
/// not a `TZID`, not a name, not a value (CORE-GEN-010). That also keeps
/// noting cheap: comparing two fixed texts costs nothing the file decides.
#[derive(Debug, Default)]
struct Problems {
    counts: Vec<(&'static str, usize)>,
}

impl Problems {
    fn note(&mut self, reason: &'static str) {
        match self.counts.iter_mut().find(|(seen, _)| *seen == reason) {
            Some((_, count)) => *count = count.saturating_add(1),
            None => {
                if self.counts.len() < MAX_PROBLEM_LINES {
                    self.counts.push((reason, 1));
                }
            }
        }
    }

    fn lines(self) -> Vec<String> {
        self.counts
            .into_iter()
            .map(|(reason, count)| if count == 1 { reason.to_string() } else { format!("{reason} ({count} times)") })
            .collect()
    }
}

/* The kinds of problem, each one line of `Parsed::problems`. */

const NO_START: &str = "an event with no start; left out";
const UNREADABLE_START: &str = "an event whose start could not be read; left out";
const UNREADABLE_RULE: &str = "a repeat rule this cannot read; that event was left out";
const RULE_BUDGET: &str = "a repeat that goes back further than can be worked out; shown only in part";
const TOO_MANY_OCCURRENCES: &str = "more events than can be shown at once; the rest of the file was not read";
const UNDEFINED_ZONE: &str =
    "a time zone the file never defined, or defined past what can be read; read as this computer's";
const TOO_MANY_EXDATES: &str = "more excluded dates on one event than can be read; the rest were not applied";
const TOO_MANY_RDATES: &str = "more extra dates on one event than can be read; the rest were left out";
const TOO_MANY_OVERRIDES: &str = "more moved occurrences of one event than can be read; the rest were left out";
const NO_END: &str = "an occurrence whose end could not be worked out; left out";

/* ───────────────────────────── The one entry point ───────────────────────── */

/// Read one fetched iCalendar file, keeping what falls in `[from, until]`.
///
/// Both ends inclusive — `expand` stops at `until` rather than before it, and
/// `spread` gives up only once the cursor is past it. Worth being exact about:
/// the phone marks the far edge of the window from this span, and a day out
/// would have it greying out a day the calendars were in fact read for.
///
/// The window is days in local time, and it is deliberately not the calendar's
/// display range: the wall calendar shows up to ten years, and expanding a
/// daily rule across ten years for every subscription is hundreds of thousands
/// of occurrences to hold, to compare on every refresh, and to hand to a
/// client. Past the window the overlay is simply empty.
///
/// `Err` only for a file that is structurally not a calendar. Anything else —
/// an event with no `DTSTART`, a rule this parser does not read, a `TZID` the
/// file never defined — is a skipped event and a counted line in
/// `Parsed::problems`, because one bad `VEVENT` must not cost the other four
/// hundred.
///
/// Every UTC and `TZID` time is read in `zone`, the caller's zone, and never
/// in the process zone (CORE-READ-004, CORE-GEN-003). A floating time, and a
/// time in a `TZID` the file never defined, is read as wall time, as today.
pub fn parse(
    text: &str,
    from: NaiveDate,
    until: NaiveDate,
    limits: Limits,
    zone: &(impl Zone + ?Sized),
) -> Result<Parsed, String> {
    parse_until(text, from, until, limits, zone, &|| false)
}

/// The `Err` of [`parse_until`] when `stop` said stop (nothing of the file is
/// returned; a caller keeps what it had).
pub const PARSE_STOPPED: &str = "stopped";

/// [`parse`] that asks `stop` now and then from inside the loops that walk
/// the rules and the events, and gives up with `Err(PARSE_STOPPED)` as soon as
/// it says so (H17, review finding L5: the step budget counts steps, not
/// time). The parser still reads no clock: the clock, a deadline or a quit
/// flag is the caller's, behind `stop`.
pub fn parse_until(
    text: &str,
    from: NaiveDate,
    until: NaiveDate,
    limits: Limits,
    zone: &(impl Zone + ?Sized),
    stop: &dyn Fn() -> bool,
) -> Result<Parsed, String> {
    let lines = unfold(text, limits.max_lines)?;
    let lines: Vec<Line> = lines.iter().filter_map(|line| split_line(line)).collect();
    let harvest = harvest(lines, &limits)?;

    let mut problems = Problems::default();
    // One budget for every rule this call follows (core.md §14.6, bound 7):
    // the zones' observances first, wherever the file lists its VTIMEZONEs,
    // as the parser reads them; then the events in file order.
    let mut budget = StepBudget::for_file(&limits, stop);
    let zones = Zones::build(
        harvest.zones,
        from.year().saturating_sub(1),
        until.year().saturating_add(1),
        &limits,
        &mut budget,
        zone,
    );

    let cap = limits.max_occurrences_per_event;
    let mut raw: Vec<RawEvent> = Vec::with_capacity(harvest.events.len());
    for lines in &harvest.events {
        if budget.watch.halted() {
            return Err(PARSE_STOPPED.to_string());
        }
        raw.push(read_event(lines, cap));
    }
    let (series, overrides) = apply_overrides(raw, cap, &mut problems);
    let overrides: BTreeMap<String, Moved> = overrides
        .into_iter()
        .map(|(uid, list)| (uid, Moved::index(list, &zones, &mut problems)))
        .collect();

    let mut occurrences: Vec<Occurrence> = Vec::new();
    let mut text_held: usize = 0;
    for event in &series {
        if budget.watch.halted() {
            return Err(PARSE_STOPPED.to_string());
        }
        if occurrences.len() >= limits.max_occurrences || text_held >= MAX_OCCURRENCE_TEXT {
            problems.note(TOO_MANY_OCCURRENCES);
            break;
        }
        let room = limits.max_occurrences.saturating_sub(occurrences.len());
        let moved = event.uid.as_deref().filter(|uid| !uid.is_empty()).and_then(|uid| overrides.get(uid));
        occurrences.extend(
            occurrences_of(event, moved, &zones, from, until, &limits, &mut budget, &mut problems)
                .into_iter()
                .take(room)
                .inspect(|o| {
                    let bytes = o.name.len() + o.location.len() + o.description.len();
                    text_held = text_held.saturating_add(bytes);
                }),
        );
    }

    if budget.watch.stopped {
        return Err(PARSE_STOPPED.to_string());
    }

    // Sorted so a calendar that did not change parses equal however it was
    // listed. This is what makes `Parsed == Parsed` the answer to "did this
    // change", which is what keeps an unchanged refresh from waking every
    // phone and every client. Occurrences that tie on (day, start, end, name)
    // are ordered by their remaining fields (brief c3, bound 6), so the order
    // the file listed them in shows nowhere.
    occurrences.sort_by(|a, b| {
        (a.day, a.start, a.end, &a.name, &a.location, &a.description, a.all_day, a.free).cmp(&(
            b.day,
            b.start,
            b.end,
            &b.name,
            &b.location,
            &b.description,
            b.all_day,
            b.free,
        ))
    });

    Ok(Parsed { occurrences, name: harvest.calendar_name, problems: problems.lines() })
}

/* ──────────────────────────────── The lexer ──────────────────────────────── */

/// One unfolded content line, split where RFC 5545 says to split it.
///
/// Owned rather than borrowed: the body is capped long before it reaches here,
/// so the copy is bounded, and a lifetime threaded through every stage below
/// would buy nothing but noise.
#[derive(Debug, Clone)]
struct Line {
    /// Upper-cased, so `dtstart` and `DtStart` are the same property.
    name: String,
    /// `VALUE=DATE` was among its parameters.
    is_date: bool,
    /// The zone its first `TZID` names, shared by every date of the line
    /// (core.md §14.6, bound 8): a line may hold a thousand of them. `None`
    /// when the line names none. A name over `MAX_TZID_BYTES` is `""`, which
    /// no zone of a file is called.
    tzid: Option<Rc<str>>,
    /// Still escaped. Whether `\n` is a line break depends on whether the
    /// property is TEXT, and only the reader of a given property knows that.
    value: String,
}

/// Unfold `text` into logical content lines.
///
/// RFC 5545 §3.1 breaks a long line and starts the next with one space or tab;
/// the break *and* that one whitespace belong to the fold, not to the value.
/// The RFC says CRLF and a good half of the files in the wild use bare LF, so
/// both are accepted and a stray CR at the end of a line is dropped rather
/// than living on inside a value nothing can then match. A UTF-8 byte order
/// mark at the very start is dropped too: Outlook writes one, and
/// `\u{feff}BEGIN` is not `BEGIN`.
///
/// Refuses past `max_lines` rather than growing to fit.
fn unfold(text: &str, max_lines: usize) -> Result<Vec<String>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<String> = Vec::new();

    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        // A continuation carries exactly one space or tab of fold, and the
        // rest of the line is value — including any further spaces, which are
        // somebody's indentation inside a DESCRIPTION and not ours to trim.
        let folded = raw.strip_prefix(' ').or_else(|| raw.strip_prefix('\t'));
        match folded {
            Some(rest) => match out.last_mut() {
                Some(line) => line.push_str(rest),
                // A fold with nothing to fold into: a file that begins with a
                // space. Not worth refusing a calendar over.
                None => continue,
            },
            None => {
                if raw.is_empty() {
                    continue;
                }
                if out.len() >= max_lines {
                    return Err(format!("that calendar is longer than {max_lines} lines"));
                }
                out.push(raw.to_string());
            }
        }
    }
    Ok(out)
}

/// Split one content line into `NAME;PARAM=value:VALUE`.
///
/// The value begins at the first colon **outside** double quotes. Apple writes
/// `DTSTART;TZID="Europe/Helsinki":19980118T230000`, and a quoted parameter is
/// allowed to hold the colon that would otherwise have ended the name —
/// splitting on the first colon puts the meeting in a zone called `"Europe`
/// and the rest of the line in the value.
///
/// `None` for a line with no colon at all: a line this parser has nothing to
/// do with, not a reason to refuse the file.
fn split_line(line: &str) -> Option<Line> {
    let mut quoted = false;
    let mut split_at = None;
    for (index, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                split_at = Some(index);
                break;
            }
            _ => {}
        }
    }
    let at = split_at?;
    let head = line.get(..at)?;
    let value = line.get(at + 1..).unwrap_or_default().to_string();

    // The name runs to the first semicolon outside quotes; the parameters are
    // what follows, split the same way. Of those only `VALUE` and `TZID` are
    // ever read, and only they are kept: a line may hold millions.
    let mut out = Line { name: String::new(), is_date: false, tzid: None, value };
    let mut tzid_seen = false;
    let mut part = String::new();
    let mut named = false;
    let mut take = |part: &str| {
        if !named {
            named = true;
            out.name = part.trim().to_ascii_uppercase();
            return;
        }
        let Some((key, value)) = part.split_once('=') else { return };
        let (key, value) = (key.trim(), value.trim());
        if key.eq_ignore_ascii_case("VALUE") {
            out.is_date |= value.eq_ignore_ascii_case("DATE");
        } else if key.eq_ignore_ascii_case("TZID") && !tzid_seen {
            // The first one counts, and an empty one names no zone.
            tzid_seen = true;
            if !value.is_empty() {
                out.tzid = Some(Rc::from(if value.len() <= MAX_TZID_BYTES { value } else { "" }));
            }
        }
    };
    let mut quoted = false;
    for ch in head.chars() {
        match ch {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                take(&part);
                part.clear();
            }
            other => part.push(other),
        }
    }
    take(&part);

    (!out.name.is_empty()).then_some(out)
}

/// Reverse RFC 5545 §3.3.11 escaping in a TEXT value — the inverse of
/// `phone::escape_text`.
///
/// An unknown escape is kept exactly as written: a name is a label on a
/// calendar cell, and a stray backslash on it is better than a mangled word.
/// A trailing lone backslash is kept for the same reason.
fn unescape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') | Some('N') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(';') => out.push(';'),
            Some(',') => out.push(','),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// A `SUMMARY` as a name this app can paint.
///
/// Unescaped, then flattened and bounded like every other name that reaches
/// the board. The app is set in Fixedsys, which has no tab glyph and whose
/// missing-glyph box is what `utilities::detab` exists to prevent; an imported
/// summary can carry both tabs and — once `\n` is unescaped — real line
/// breaks, and a calendar cell is one line. Bounded at `NAME_MAX_CHARS`
/// because that is what a name is here, and a subscribed event's name is not
/// exempt from it.
/// A free-text field, flattened and bounded like a name but to its own length.
fn bounded_text(value: &str, max: usize) -> String {
    let text = crate::compile::detab(&unescape_text(value));
    let flat = text.replace(['\n', '\r'], " ");
    // Runs of space are what a folded, unescaped description turns into.
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(max).collect::<String>().trim().to_string()
}

fn imported_name(value: &str) -> String {
    let text = crate::compile::detab(&unescape_text(value));
    let flat = text.replace(['\n', '\r'], " ");
    // By characters, never by bytes: a name cut in the middle of a codepoint
    // is a panic, and this one came off the network.
    flat.trim().chars().take(NAME_MAX_CHARS).collect::<String>().trim().to_string()
}

/* ─────────────────────────── The component walk ──────────────────────────── */

/// One `STANDARD` or `DAYLIGHT` block of a `VTIMEZONE`.
#[derive(Debug, Clone)]
struct Observance {
    /// Its `DTSTART`: a floating wall time, in the offset that was in force
    /// just before it — which is `from`, not `to`.
    start: NaiveDateTime,
    from: TimeDelta,
    to: TimeDelta,
    rule: Option<Recurrence>,
}

/// A `VTIMEZONE`, as the file defined it.
#[derive(Debug, Clone)]
struct ZoneDefinition {
    tzid: String,
    observances: Vec<Observance>,
    /// It held more than `MAX_OBSERVANCES`: read as an undefined zone, and
    /// the observances past the bound were never kept.
    oversized: bool,
}

/// The `BEGIN:`/`END:` tree, flattened to the three things TaskDeck reads.
#[derive(Debug, Default)]
struct Harvest {
    events: Vec<Vec<Line>>,
    zones: Vec<ZoneDefinition>,
    calendar_name: Option<String>,
}

/// Walk the components with a `Vec` for a stack rather than with recursion.
///
/// A recursive walk is the obvious way to write this and exactly the reason
/// not to. Nothing stops a file from being a hundred thousand `BEGIN:X` lines,
/// and a recursive descent meets that with a stack overflow — which
/// `panic = "abort"` cannot catch, which no care in the caller can prevent,
/// and which is the one failure this module exists not to have. It is also
/// what decided against the obvious crate: `icalendar`'s component parser
/// recurses with no depth of any kind.
///
/// An `END:` naming something other than the innermost open component closes
/// the innermost one anyway: mismatched nesting is a broken exporter, not an
/// attack, and losing the rest of a calendar over it is the wrong trade.
fn harvest(lines: Vec<Line>, limits: &Limits) -> Result<Harvest, String> {
    let mut out = Harvest::default();
    let mut stack: Vec<String> = Vec::new();
    let mut saw_calendar = false;

    // Whatever component is being filled at the moment, if it is one we keep.
    let mut event: Option<Vec<Line>> = None;
    let mut zone: Option<ZoneDefinition> = None;
    let mut observance: Option<Vec<Line>> = None;

    for line in lines {
        match line.name.as_str() {
            "BEGIN" => {
                let kind = line.value.trim().to_ascii_uppercase();
                if stack.len() >= limits.max_depth {
                    return Err(format!("that calendar nests more than {} components deep", limits.max_depth));
                }
                match kind.as_str() {
                    "VCALENDAR" => saw_calendar = true,
                    "VEVENT" => {
                        if out.events.len() >= limits.max_events {
                            return Err(format!("that calendar holds more than {} events", limits.max_events));
                        }
                        event = Some(Vec::new());
                    }
                    "VTIMEZONE" => {
                        zone = Some(ZoneDefinition { tzid: String::new(), observances: Vec::new(), oversized: false })
                    }
                    "STANDARD" | "DAYLIGHT" => observance = Some(Vec::new()),
                    _ => {}
                }
                stack.push(kind);
            }
            "END" => {
                let kind = stack.pop().unwrap_or_default();
                match kind.as_str() {
                    "VEVENT" => {
                        if let Some(lines) = event.take() {
                            out.events.push(lines);
                        }
                    }
                    "VTIMEZONE" => {
                        if let Some(zone) = zone.take()
                            && !zone.tzid.is_empty()
                        {
                            out.zones.push(zone);
                        }
                    }
                    "STANDARD" | "DAYLIGHT" => {
                        if let Some(lines) = observance.take()
                            && let Some(zone) = zone.as_mut()
                            && let Some(read) = read_observance(&lines)
                        {
                            if zone.observances.len() < MAX_OBSERVANCES {
                                zone.observances.push(read);
                            } else {
                                zone.oversized = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            "CALSCALE" => {
                let scale = line.value.trim().to_ascii_uppercase();
                // The scale is the file's text and is not quoted back
                // (CORE-GEN-010; brief c3, bound 5).
                if !scale.is_empty() && scale != "GREGORIAN" {
                    return Err("that calendar is written in a calendar other than the Gregorian, which this cannot read"
                        .to_string());
                }
            }
            _ => {
                if let Some(lines) = observance.as_mut() {
                    lines.push(line);
                } else if let Some(lines) = event.as_mut() {
                    lines.push(line);
                } else if let Some(zone) = zone.as_mut() {
                    if line.name == "TZID" {
                        // A name longer than is read names no zone
                        // (`MAX_TZID_BYTES`): the definition is not kept.
                        let name = line.value.trim();
                        zone.tzid = if name.len() <= MAX_TZID_BYTES { name.to_string() } else { String::new() };
                    }
                } else if line.name == "X-WR-CALNAME" && out.calendar_name.is_none() {
                    let name = imported_name(&line.value);
                    if !name.is_empty() {
                        out.calendar_name = Some(name);
                    }
                }
            }
        }
    }

    if !saw_calendar {
        return Err("that address did not answer with a calendar".to_string());
    }
    Ok(out)
}

fn read_observance(lines: &[Line]) -> Option<Observance> {
    let mut start = None;
    let mut from = None;
    let mut to = None;
    let mut rule = None;
    for line in lines {
        match line.name.as_str() {
            "DTSTART" => {
                start = match line.time() {
                    Some(IcsTime::Floating(at)) => Some(at),
                    Some(IcsTime::Utc(at)) => Some(at.naive_utc()),
                    Some(IcsTime::Zoned { at, .. }) => Some(at),
                    Some(IcsTime::Date(day)) => day.and_hms_opt(0, 0, 0),
                    None => None,
                }
            }
            "TZOFFSETFROM" => from = read_utc_offset(&line.value),
            "TZOFFSETTO" => to = read_utc_offset(&line.value),
            "RRULE" => rule = read_recurrence(&line.value),
            _ => {}
        }
    }
    Some(Observance { start: start?, from: from?, to: to?, rule })
}

/* ─────────────────────────────── Value readers ───────────────────────────── */

/// A `DATE-TIME` or `DATE` as the file wrote it, before a zone is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum IcsTime {
    /// `19980118` — a whole day, no clock.
    Date(NaiveDate),
    /// `19980118T230000Z` — an instant, and the only unambiguous form.
    Utc(DateTime<Utc>),
    /// `19980118T230000` with no `TZID`: whatever the wall clock says wherever
    /// the calendar is read, which for TaskDeck is here.
    Floating(NaiveDateTime),
    /// `TZID=Europe/Helsinki:19980118T230000` — a wall time in a named zone.
    Zoned { at: NaiveDateTime, tzid: Rc<str> },
}

impl Line {
    /// The line's whole value as one time.
    fn time(&self) -> Option<IcsTime> {
        read_time(&self.value, self.is_date, self.tzid.as_ref())
    }
}

/// Read a `DTSTART`/`DTEND`/`EXDATE`/`RDATE`/`RECURRENCE-ID` value.
///
/// Strict about shape on purpose: eight digits, or eight, `T`, six, and an
/// optional `Z`. A value this parser half-understood would put a meeting at
/// the wrong hour, and a meeting at the wrong hour is worse than one the
/// overlay does not show — the overlay's whole job is to be believed.
fn read_time(value: &str, is_date: bool, tzid: Option<&Rc<str>>) -> Option<IcsTime> {
    let value = value.trim();
    if is_date || value.len() == 8 {
        return NaiveDate::parse_from_str(value, "%Y%m%d").ok().map(IcsTime::Date);
    }
    if let Some(body) = value.strip_suffix('Z') {
        let naive = NaiveDateTime::parse_from_str(body, "%Y%m%dT%H%M%S").ok()?;
        return Some(IcsTime::Utc(Utc.from_utc_datetime(&naive)));
    }
    let naive = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok()?;
    Some(match tzid {
        Some(tzid) => IcsTime::Zoned { at: naive, tzid: Rc::clone(tzid) },
        None => IcsTime::Floating(naive),
    })
}

/// A comma-separated list of them, as `EXDATE` and `RDATE` are allowed to be,
/// added to `out` while it holds fewer than `cap`. Whether the line held a
/// value past that, which is then not kept.
fn read_times_into(line: &Line, out: &mut Vec<IcsTime>, cap: usize) -> bool {
    for part in line.value.split(',') {
        let Some(time) = read_time(part, line.is_date, line.tzid.as_ref()) else { continue };
        if out.len() >= cap {
            return true;
        }
        out.push(time);
    }
    false
}

/// Read an RFC 5545 §3.3.6 `DURATION` into minutes.
///
/// `P2DT3H30M`, `PT45M`, `P1W`. Seconds round **up** to the minute the planner
/// works in, so a ninety-second event still takes a minute of the day rather
/// than none. A negative duration is refused: legal on a `TRIGGER`, meaningless
/// as an event's length. Every step is checked, so a file full of nines is a
/// `None` here rather than an overflow — and note the release profile leaves
/// overflow checks off, so an unchecked one would have wrapped in silence.
fn read_duration_minutes(value: &str) -> Option<i64> {
    let value = value.trim();
    let body = value.strip_prefix('P').or_else(|| value.strip_prefix("+P"))?;
    if value.starts_with('-') {
        return None;
    }
    let (date_part, time_part) = match body.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (body, None),
    };

    let mut minutes: i64 = 0;
    let mut digits = String::new();
    for ch in date_part.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
            continue;
        }
        let count: i64 = digits.parse().ok()?;
        digits.clear();
        let per = match ch {
            'W' => 7 * 24 * 60,
            'D' => 24 * 60,
            _ => return None,
        };
        minutes = minutes.checked_add(count.checked_mul(per)?)?;
    }
    if !digits.is_empty() {
        return None;
    }

    if let Some(time_part) = time_part {
        let mut seconds: i64 = 0;
        for ch in time_part.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch);
                continue;
            }
            let count: i64 = digits.parse().ok()?;
            digits.clear();
            match ch {
                'H' => minutes = minutes.checked_add(count.checked_mul(60)?)?,
                'M' => minutes = minutes.checked_add(count)?,
                'S' => seconds = seconds.checked_add(count)?,
                _ => return None,
            }
        }
        if !digits.is_empty() {
            return None;
        }
        // Rounded up: a ninety-second event takes a minute, not none.
        minutes = minutes.checked_add(seconds.checked_add(59)? / 60)?;
    }
    Some(minutes)
}

/// `+0200` / `-0530` / `+020000`, as `TZOFFSETFROM` and `TZOFFSETTO` write it.
fn read_utc_offset(value: &str) -> Option<TimeDelta> {
    let value = value.trim();
    let (sign, body) = match value.strip_prefix('-') {
        Some(body) => (-1i64, body),
        None => (1i64, value.strip_prefix('+').unwrap_or(value)),
    };
    if body.len() != 4 && body.len() != 6 {
        return None;
    }
    if !body.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let hours: i64 = body.get(..2)?.parse().ok()?;
    let minutes: i64 = body.get(2..4)?.parse().ok()?;
    let seconds: i64 = match body.get(4..6) {
        Some(text) => text.parse().ok()?,
        None => 0,
    };
    let total = hours.checked_mul(3600)?.checked_add(minutes.checked_mul(60)?)?.checked_add(seconds)?;
    TimeDelta::try_seconds(sign.checked_mul(total)?)
}

/* ─────────────────────────────── Time zones ──────────────────────────────── */

/// One zone's transitions: the wall time each offset takes effect at.
type Points = Vec<(NaiveDateTime, TimeDelta)>;

/// Every zone the file defined, and the transitions they work out to over the
/// years the window touches.
///
/// TaskDeck resolves a `TZID` from the file's own definition rather than from
/// a copy of the IANA database, for two reasons and not one. The database is
/// seven megabytes of generated tables for a wall calendar that needs one
/// household's zone — and it would not answer the question anyway, because
/// Outlook's `TZID`s are names like `W. Europe Standard Time` and are not in
/// it. RFC 5545 §3.6.5 requires a file that uses a `TZID` to define it, so the
/// answer is already in the file.
///
/// It also carries the caller's zone, the one every time is read in.
struct Zones<'z, Z: Zone + ?Sized> {
    /// Per zone, the wall time each offset takes effect at, ascending.
    transitions: BTreeMap<String, Points>,
    /// The offset in force before any of them.
    earliest: BTreeMap<String, TimeDelta>,
    /// The caller's zone (CORE-READ-004): today's process zone.
    zone: &'z Z,
}

impl<'z, Z: Zone + ?Sized> Zones<'z, Z> {
    fn build(
        definitions: Vec<ZoneDefinition>,
        first_year: i32,
        last_year: i32,
        limits: &Limits,
        budget: &mut StepBudget,
        zone: &'z Z,
    ) -> Self {
        let mut zones = Zones { transitions: BTreeMap::new(), earliest: BTreeMap::new(), zone };
        let from = NaiveDate::from_ymd_opt(first_year.clamp(1, 9999), 1, 1);
        let until = NaiveDate::from_ymd_opt(last_year.clamp(1, 9999), 12, 31);
        let (Some(from), Some(until)) = (from, until) else { return zones };
        // The points the file's zones may still yield (bound 10).
        let mut room = MAX_FILE_TRANSITIONS;

        for definition in definitions {
            // A zone over either bound is read as an undefined zone (brief c3,
            // bound 2). A later definition of a TZID replaces an earlier one,
            // as today, so an oversized one leaves the TZID undefined.
            let read = if definition.oversized || room == 0 {
                None
            } else {
                let most = room.min(MAX_TRANSITIONS);
                let (read, inside) = Self::points_of(&definition, from, until, most, limits, budget, zone);
                room = room.saturating_sub(inside);
                read
            };
            match read {
                Some((points, earliest)) => {
                    if let Some(offset) = earliest {
                        zones.earliest.insert(definition.tzid.clone(), offset);
                    }
                    zones.transitions.insert(definition.tzid, points);
                }
                None => {
                    zones.earliest.remove(&definition.tzid);
                    zones.transitions.remove(&definition.tzid);
                }
            }
        }
        zones
    }

    /// One zone's transition points, ascending with no two at the same wall
    /// time, and the offset before the earliest observance; `None` when the
    /// zone yields more than `most` points inside `[from, until]`. Beside it,
    /// how many of those the walk made, which `None` made too.
    ///
    /// Today's list, made the same way: every observance's start and the
    /// days its rule falls on, in observance order, and of two points at the
    /// same wall time the first one made. Kept in a map rather than sorted
    /// afterwards, so the count is known as it grows and the walk stops as
    /// soon as the bound is passed: what is held is bounded by the limits,
    /// never by what the file states.
    fn points_of(
        definition: &ZoneDefinition,
        from: NaiveDate,
        until: NaiveDate,
        most: usize,
        limits: &Limits,
        budget: &mut StepBudget,
        zone: &Z,
    ) -> (Option<(Points, Option<TimeDelta>)>, usize) {
        let mut points: BTreeMap<NaiveDateTime, TimeDelta> = BTreeMap::new();
        let mut inside: usize = 0;
        let mut earliest: Option<(NaiveDateTime, TimeDelta)> = None;
        let mut add = |at: NaiveDateTime, offset: TimeDelta| -> bool {
            if let std::collections::btree_map::Entry::Vacant(slot) = points.entry(at) {
                slot.insert(offset);
                if from <= at.date() && at.date() <= until {
                    inside += 1;
                }
            }
            inside <= most
        };

        for observance in &definition.observances {
            match &earliest {
                Some((at, _)) if *at <= observance.start => {}
                _ => earliest = Some((observance.start, observance.from)),
            }
            if !add(observance.start, observance.to) {
                return (None, inside);
            }

            let Some(rule) = &observance.rule else { continue };
            // A rule cut short, by its own limit or by the file's budget, keeps
            // what it found and is not noted, as today's observances were not:
            // core.md §14.6, bound 7, treats a rule the budget cuts short as
            // one that reached `max_rule_steps`.
            let expansion = expand(rule, observance.start.date(), from, until, limits, budget, zone);
            for day in expansion.days {
                if !add(day.and_time(observance.start.time()), observance.to) {
                    return (None, inside);
                }
            }
        }
        (Some((points.into_iter().collect(), earliest.map(|(_, offset)| offset))), inside)
    }

    /// The instant a wall time in `tzid` names, as the caller's zone reads it:
    /// the wall time there (today: as this machine's clock reads it).
    ///
    /// `None` when the file used a `TZID` it never defined — the one case this
    /// cannot answer. The caller then reads the wall time as local and says so
    /// in `problems`, because a meeting an hour out is much easier to live with
    /// when the calendar admits which meeting it is.
    fn resolve(&self, tzid: &str, at: NaiveDateTime) -> Option<NaiveDateTime> {
        let points = self.transitions.get(tzid)?;
        // The last point at or before `at`, found by binary search over the
        // ascending points (brief c3, bound 2): today's backward scan, at a
        // cost of log(points) rather than points per lookup.
        let after = points.partition_point(|(when, _)| *when <= at);
        let offset = after
            .checked_sub(1)
            .and_then(|last| points.get(last))
            .map(|(_, offset)| *offset)
            .or_else(|| self.earliest.get(tzid).copied())?;
        let utc = at.checked_sub_signed(offset)?;
        Some(wall_time(utc, self.zone))
    }
}

/// The wall time in `zone` of the UTC time `utc`: `utc` plus the zone's offset
/// at that instant (core.md §5.3). Today's conversion to the process zone, with the
/// caller's zone in place of the process zone (CORE-READ-004).
fn wall_time<Z: Zone + ?Sized>(utc: NaiveDateTime, zone: &Z) -> NaiveDateTime {
    // Lead ruling, spec change 5, §14.6: a UTC time outside the instant range
    // of core.md §5.1 (before 1970, say a birthday series from 1950) takes
    // the zone's offset at the nearer end of the range.
    let probe = Instant::from_chrono(utc.and_utc()).unwrap_or(if utc.and_utc().timestamp() < 0 {
        Instant::MIN
    } else {
        Instant::MAX
    });
    let offset = TimeDelta::try_seconds(i64::from(zone.offset_at(probe))).unwrap_or_default();
    utc.checked_add_signed(offset).unwrap_or(utc)
}

/* ──────────────────────────────── Recurrence ─────────────────────────────── */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Freq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// The part of `RRULE` (RFC 5545 §3.3.10) TaskDeck reads.
///
/// A restricted grammar, on purpose. Everything here turns up in calendars
/// people actually subscribe to — a weekly standup, a "last Friday of the
/// month", a school's term dates, a national holiday feed. What is left out
/// does not: `BYYEARDAY`, `BYWEEKNO`, `BYHOUR` and below, `EXRULE` (deprecated
/// in RFC 5545 itself), and `FREQ=SECONDLY|MINUTELY|HOURLY`. A rule using one
/// of those is skipped with a counted line rather than half-honoured: an event
/// drawn on the wrong day is worse than an event not drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Recurrence {
    freq: Freq,
    /// At least 1. `INTERVAL=0` is not a rule, it is a loop.
    interval: u32,
    count: Option<u32>,
    until: Option<IcsTime>,
    /// `(None, Mon)` for `MO`; `(Some(-1), Sun)` for `-1SU`.
    by_day: Vec<(Option<i32>, Weekday)>,
    /// Negative counts back from the end of the month, as the RFC says.
    by_month_day: Vec<i32>,
    by_month: Vec<u32>,
    by_set_pos: Vec<i32>,
}

fn read_recurrence(value: &str) -> Option<Recurrence> {
    let mut freq = None;
    let mut rule = Recurrence {
        freq: Freq::Daily,
        interval: 1,
        count: None,
        until: None,
        by_day: Vec::new(),
        by_month_day: Vec::new(),
        by_month: Vec::new(),
        by_set_pos: Vec::new(),
    };

    for part in value.split(';') {
        let Some((key, body)) = part.split_once('=') else { continue };
        let key = key.trim().to_ascii_uppercase();
        let body = body.trim();
        match key.as_str() {
            "FREQ" => {
                freq = match body.to_ascii_uppercase().as_str() {
                    "DAILY" => Some(Freq::Daily),
                    "WEEKLY" => Some(Freq::Weekly),
                    "MONTHLY" => Some(Freq::Monthly),
                    "YEARLY" => Some(Freq::Yearly),
                    // SECONDLY, MINUTELY, HOURLY: not read, and not guessed at.
                    _ => return None,
                }
            }
            "INTERVAL" => rule.interval = body.parse::<u32>().ok().filter(|n| *n > 0)?,
            "COUNT" => rule.count = body.parse::<u32>().ok(),
            "UNTIL" => rule.until = read_time(body, false, None),
            "BYDAY" => {
                for entry in body.split(',') {
                    let entry = entry.trim();
                    if entry.is_empty() {
                        continue;
                    }
                    let split = entry.len().saturating_sub(2);
                    let (nth, day) = (entry.get(..split)?, entry.get(split..)?);
                    let weekday = match day.to_ascii_uppercase().as_str() {
                        "MO" => Weekday::Mon,
                        "TU" => Weekday::Tue,
                        "WE" => Weekday::Wed,
                        "TH" => Weekday::Thu,
                        "FR" => Weekday::Fri,
                        "SA" => Weekday::Sat,
                        "SU" => Weekday::Sun,
                        _ => return None,
                    };
                    let nth = if nth.is_empty() { None } else { Some(nth.parse::<i32>().ok()?) };
                    push_distinct(&mut rule.by_day, (nth, weekday))?;
                }
            }
            "BYMONTHDAY" => {
                for entry in body.split(',') {
                    let day = entry.trim().parse::<i32>().ok()?;
                    if day == 0 || !(-31..=31).contains(&day) {
                        return None;
                    }
                    push_distinct(&mut rule.by_month_day, day)?;
                }
            }
            "BYMONTH" => {
                for entry in body.split(',') {
                    let month = entry.trim().parse::<u32>().ok().filter(|m| (1..=12).contains(m))?;
                    push_distinct(&mut rule.by_month, month)?;
                }
            }
            "BYSETPOS" => {
                for entry in body.split(',') {
                    push_distinct(&mut rule.by_set_pos, entry.trim().parse::<i32>().ok()?)?;
                }
            }
            "WKST" => {}
            // A rule part this parser does not read makes the whole rule
            // unreadable rather than partly obeyed.
            "BYYEARDAY" | "BYWEEKNO" | "BYHOUR" | "BYMINUTE" | "BYSECOND" => return None,
            _ => {}
        }
    }

    rule.freq = freq?;
    Some(rule)
}

/// Add `value` to a `BY…` list unless it is there already; `None` when that
/// would make more than `MAX_BY_VALUES` distinct values (brief c3, bound 1).
///
/// A duplicate changes nothing a rule falls on (every period is sorted and
/// deduplicated), so reading without them only drops work. The list is at
/// most `MAX_BY_VALUES` long, so the check costs at most that per entry.
fn push_distinct<T: PartialEq>(list: &mut Vec<T>, value: T) -> Option<()> {
    if list.contains(&value) {
        return Some(());
    }
    if list.len() >= MAX_BY_VALUES {
        return None;
    }
    list.push(value);
    Some(())
}

struct Expansion {
    days: Vec<NaiveDate>,
    exhausted_budget: bool,
}

/// The days a rule falls on inside `[from, until]`, walked forward from
/// `start`.
///
/// Walked rather than solved. The window is a few hundred days wide, so the
/// walk is a few thousand date additions on a background thread — nothing —
/// and it cannot be talked into a wrong answer the way a closed-form jump can.
/// `max_rule_steps` bounds it regardless: a rule whose `DTSTART` is in 1601
/// stops being expanded and says so rather than becoming the fetch thread's
/// afternoon. `COUNT` is counted from `start`, including occurrences before
/// the window, because that is what `COUNT` means.
///
/// **Every date step is checked.** `board.rs` already carries the scar of
/// chrono panicking past its last representable day, so the walk asks
/// `from_ymd_opt` and `checked_add_signed` and treats `None` as the end of the
/// walk rather than the end of the process.
///
/// Monthly and yearly step by *calendar position*, not by adding months: a
/// rule anchored on the 31st must **skip** February, and adding a month would
/// clamp it to the 28th and put a meeting on a day the rule never named.
fn expand<Z: Zone + ?Sized>(
    rule: &Recurrence,
    start: NaiveDate,
    from: NaiveDate,
    until: NaiveDate,
    limits: &Limits,
    budget: &mut StepBudget,
    zone: &Z,
) -> Expansion {
    // The walk proper, and what it took spent from the file's budget
    // (brief c4, bound 7). A rule the budget cuts short is a rule that ran
    // out of steps, as one that reached `max_rule_steps` on its own.
    let allowed = budget.allowed(limits);
    let (expansion, steps) = walk(rule, start, from, until, limits, allowed, zone, &mut budget.watch);
    budget.spend(steps);
    expansion
}

/// `expand`'s walk, taking at most `allowed` steps; also the steps it took.
#[allow(clippy::too_many_arguments)] // the rule, its window, the limits, the zone and the watch
fn walk<Z: Zone + ?Sized>(
    rule: &Recurrence,
    start: NaiveDate,
    from: NaiveDate,
    until: NaiveDate,
    limits: &Limits,
    allowed: usize,
    zone: &Z,
    watch: &mut Watch<'_>,
) -> (Expansion, usize) {
    let mut days: Vec<NaiveDate> = Vec::new();
    let mut produced: u32 = 0;
    let mut steps: usize = 0;
    let interval = rule.interval.max(1) as i64;

    let until_day = match &rule.until {
        Some(IcsTime::Date(day)) => Some(*day),
        Some(IcsTime::Utc(at)) => Some(wall_time(at.naive_utc(), zone).date()),
        Some(IcsTime::Floating(at)) => Some(at.date()),
        Some(IcsTime::Zoned { at, .. }) => Some(at.date()),
        None => None,
    };
    let last = match until_day {
        Some(day) => day.min(until),
        None => until,
    };

    // A rule that ends before the window has no day in it, whatever its COUNT
    // (H17, L5: a yearly rule with an UNTIL long ago was walked year by year).
    if last < from {
        return (Expansion { days, exhausted_budget: false }, 0);
    }

    // Where the walk stands: a day for daily and weekly, a (year, month) for
    // monthly and yearly.
    let mut cursor = start;
    let (mut year, mut month) = (start.year(), start.month());

    // Without a COUNT nothing before the window needs counting, so the walk
    // starts at the last period that ends before the window (H17, L5), always
    // a whole number of the rule's own intervals from `start`, and at least
    // one period early (a period reaches past its first day).
    if rule.count.is_none() {
        let behind = from.signed_duration_since(start).num_days();
        match rule.freq {
            Freq::Daily => {
                let skip = (behind / interval - 1).max(0);
                if let Some(next) = skip.checked_mul(interval).and_then(TimeDelta::try_days).and_then(|d| cursor.checked_add_signed(d)) {
                    cursor = next;
                }
            }
            Freq::Weekly => {
                let skip = (behind / (7 * interval) - 2).max(0);
                if let Some(next) = skip.checked_mul(7 * interval).and_then(TimeDelta::try_days).and_then(|d| cursor.checked_add_signed(d)) {
                    cursor = next;
                }
            }
            Freq::Monthly => {
                let step = interval.clamp(1, 1200);
                let months = (from.year() as i64 - year as i64) * 12 + (from.month() as i64 - month as i64);
                let skip = (months / step - 1).max(0);
                let total = year as i64 * 12 + (month as i64 - 1) + skip * step;
                year = total.div_euclid(12) as i32;
                month = (total.rem_euclid(12) + 1) as u32;
            }
            Freq::Yearly => {
                let step = interval.clamp(1, 1000);
                let years = from.year() as i64 - year as i64;
                let skip = (years / step - 1).max(0);
                year = (year as i64 + skip * step).clamp(1, 9999) as i32;
            }
        }
    }

    // The work of one period, in steps: the dates its lists make (H17, L5: a
    // yearly rule with twelve months and thirty-one days is 372 dates a step,
    // which the old count of one step hid).
    let cost = step_cost(rule);

    loop {
        if steps >= allowed || watch.halted() {
            return (Expansion { days, exhausted_budget: true }, steps);
        }
        steps = steps.saturating_add(cost);
        if let Some(count) = rule.count
            && produced >= count
        {
            break;
        }

        let period: Vec<NaiveDate> = match rule.freq {
            Freq::Daily => vec![cursor],
            Freq::Weekly => week_days(cursor, rule, start),
            Freq::Monthly => month_days(year, month, rule, start),
            Freq::Yearly => year_days(year, rule, start),
        };

        let period = apply_set_pos(period, rule);
        let mut past_the_end = false;
        for day in period {
            if day < start {
                continue;
            }
            if day > last {
                past_the_end = true;
                continue;
            }
            produced = produced.saturating_add(1);
            if let Some(count) = rule.count
                && produced > count
            {
                past_the_end = true;
                break;
            }
            if day >= from {
                days.push(day);
            }
            if days.len() >= limits.max_occurrences_per_event {
                return (Expansion { days, exhausted_budget: true }, steps);
            }
        }

        // Advance. The period start moving past the window ends the walk;
        // a single period whose days all fell past the end does not, because
        // BYSETPOS can put a later period's days earlier than this one's.
        match rule.freq {
            Freq::Daily => {
                let Some(next) = cursor.checked_add_signed(TimeDelta::try_days(interval).unwrap_or_default()) else {
                    break;
                };
                cursor = next;
                if cursor > last {
                    break;
                }
            }
            Freq::Weekly => {
                let Some(next) = cursor.checked_add_signed(TimeDelta::try_days(interval * 7).unwrap_or_default())
                else {
                    break;
                };
                cursor = next;
                if week_start_of(cursor) > last {
                    break;
                }
            }
            Freq::Monthly => {
                let step = interval.clamp(1, 1200) as u32;
                let total = year as i64 * 12 + (month as i64 - 1) + step as i64;
                year = (total.div_euclid(12)) as i32;
                month = (total.rem_euclid(12) + 1) as u32;
                let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else { break };
                if first > last {
                    break;
                }
            }
            Freq::Yearly => {
                let Some(next) = year.checked_add(interval.clamp(1, 1000) as i32) else { break };
                year = next;
                let Some(first) = NaiveDate::from_ymd_opt(year, 1, 1) else { break };
                if first > last {
                    break;
                }
            }
        }
        if past_the_end && rule.by_set_pos.is_empty() && matches!(rule.freq, Freq::Daily | Freq::Weekly) {
            break;
        }
    }

    (Expansion { days, exhausted_budget: false }, steps)
}

/// What one period of `rule` costs the walk, in steps: one, and one for each
/// date its `BY…` lists ask for (an `nth_weekday` is up to five).
fn step_cost(rule: &Recurrence) -> usize {
    let lists = |month_days: usize, days: usize| month_days.max(if days == 0 { 1 } else { 0 }) + days * 5;
    1 + match rule.freq {
        Freq::Daily => 0,
        Freq::Weekly => rule.by_day.len(),
        Freq::Monthly => lists(rule.by_month_day.len(), rule.by_day.len()),
        Freq::Yearly => rule.by_month.len().max(1) * lists(rule.by_month_day.len(), rule.by_day.len()),
    }
}

fn week_start_of(day: NaiveDate) -> NaiveDate {
    let back = day.weekday().num_days_from_monday() as i64;
    day.checked_sub_signed(TimeDelta::try_days(back).unwrap_or_default()).unwrap_or(day)
}

fn week_days(cursor: NaiveDate, rule: &Recurrence, start: NaiveDate) -> Vec<NaiveDate> {
    let base = week_start_of(cursor);
    let wanted: Vec<Weekday> = if rule.by_day.is_empty() {
        vec![start.weekday()]
    } else {
        rule.by_day.iter().map(|(_, day)| *day).collect()
    };
    let mut out: Vec<NaiveDate> = wanted
        .into_iter()
        .filter_map(|weekday| {
            let forward = weekday.num_days_from_monday() as i64;
            base.checked_add_signed(TimeDelta::try_days(forward)?)
        })
        .filter(|day| rule.by_month.is_empty() || rule.by_month.contains(&day.month()))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Today's `utilities::days_in_month`, as a private copy (brief c2).
fn days_in(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month >= 12 { (year + 1, 1) } else { (year, month + 1) };
    match (NaiveDate::from_ymd_opt(year, month, 1), NaiveDate::from_ymd_opt(next_year, next_month, 1)) {
        (Some(first), Some(next_first)) => next_first.signed_duration_since(first).num_days() as u32,
        _ => 31,
    }
}

fn month_days(year: i32, month: u32, rule: &Recurrence, start: NaiveDate) -> Vec<NaiveDate> {
    if !rule.by_month.is_empty() && !rule.by_month.contains(&month) {
        return Vec::new();
    }
    let length = days_in(year, month);
    let mut out: Vec<NaiveDate> = Vec::new();

    if !rule.by_month_day.is_empty() {
        for &wanted in &rule.by_month_day {
            // Negative counts back from the end, as the RFC says. Asking
            // `from_ymd_opt` rather than clamping is what makes a rule on the
            // 31st skip February instead of landing on the 28th.
            let day = if wanted > 0 { wanted } else { length as i32 + 1 + wanted };
            if day >= 1
                && let Some(date) = NaiveDate::from_ymd_opt(year, month, day as u32)
            {
                out.push(date);
            }
        }
    } else if !rule.by_day.is_empty() {
        for &(nth, weekday) in &rule.by_day {
            out.extend(nth_weekday(year, month, weekday, nth));
        }
    } else if let Some(date) = NaiveDate::from_ymd_opt(year, month, start.day()) {
        out.push(date);
    }

    out.sort_unstable();
    out.dedup();
    out
}

/// The days of `month` that are `weekday`, or just the `nth` of them.
fn nth_weekday(year: i32, month: u32, weekday: Weekday, nth: Option<i32>) -> Vec<NaiveDate> {
    // Today's filter of every day of the month, stepped a week at a time from
    // the first `weekday` instead: the same days, at a fifth of the work per
    // `BYDAY` value per period.
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else { return Vec::new() };
    let length = days_in(year, month);
    let skip = (weekday.num_days_from_monday() + 7 - first.weekday().num_days_from_monday()) % 7;
    let all: Vec<NaiveDate> =
        (skip + 1..=length).step_by(7).filter_map(|day| NaiveDate::from_ymd_opt(year, month, day)).collect();
    match nth {
        None => all,
        Some(n) if n > 0 => all.get(n as usize - 1).copied().into_iter().collect(),
        Some(n) if n < 0 => {
            let back = n.unsigned_abs() as usize;
            all.len().checked_sub(back).and_then(|index| all.get(index)).copied().into_iter().collect()
        }
        Some(_) => Vec::new(),
    }
}

fn year_days(year: i32, rule: &Recurrence, start: NaiveDate) -> Vec<NaiveDate> {
    let months: Vec<u32> = if rule.by_month.is_empty() { vec![start.month()] } else { rule.by_month.clone() };
    let mut out: Vec<NaiveDate> = Vec::new();
    for month in months {
        if !rule.by_month_day.is_empty() || !rule.by_day.is_empty() {
            let mut inner = rule.clone();
            inner.by_month = Vec::new();
            out.extend(month_days(year, month, &inner, start));
        } else if let Some(date) = NaiveDate::from_ymd_opt(year, month, start.day()) {
            // A yearly rule on the 29th of February recurs only in leap years,
            // which falls out of asking rather than clamping.
            out.push(date);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn apply_set_pos(period: Vec<NaiveDate>, rule: &Recurrence) -> Vec<NaiveDate> {
    if rule.by_set_pos.is_empty() {
        return period;
    }
    let mut out: Vec<NaiveDate> = Vec::new();
    for &position in &rule.by_set_pos {
        let picked = if position > 0 {
            period.get(position as usize - 1)
        } else if position < 0 {
            period.len().checked_sub(position.unsigned_abs() as usize).and_then(|index| period.get(index))
        } else {
            None
        };
        if let Some(day) = picked {
            out.push(*day);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/* ─────────────────────────────── One VEVENT ──────────────────────────────── */

/// One `VEVENT` as read, before the series is worked out.
#[derive(Debug, Clone, Default)]
struct RawEvent {
    uid: Option<String>,
    name: String,
    location: String,
    description: String,
    start: Option<IcsTime>,
    end: Option<IcsTime>,
    duration_minutes: Option<i64>,
    rule: Option<Recurrence>,
    rule_unreadable: bool,
    /// At most `max_occurrences_per_event`, the first ones in the file.
    exdates: Vec<IcsTime>,
    /// At most `max_occurrences_per_event`, the first ones in the file.
    rdates: Vec<IcsTime>,
    /// The file listed more `EXDATE` values than were kept.
    dropped_exdates: bool,
    /// The file listed more `RDATE` values than were kept.
    dropped_rdates: bool,
    /// Present on a single occurrence that was moved or cancelled.
    recurrence_id: Option<IcsTime>,
    cancelled: bool,
    /// `TRANSP:TRANSPARENT` — the owner said this does not occupy them.
    transparent: bool,
}

/// Read one `VEVENT`, keeping at most `cap` `EXDATE` and `cap` `RDATE`
/// values (brief c3, bound 3): what the file lists past them is not read.
fn read_event(lines: &[Line], cap: usize) -> RawEvent {
    let mut event = RawEvent::default();
    for line in lines {
        match line.name.as_str() {
            "UID" => event.uid = Some(line.value.trim().to_string()),
            "SUMMARY" => event.name = imported_name(&line.value),
            // Where it is, which in a course feed is the room — its own field,
            // and short, while the summary runs past a hundred characters.
            "LOCATION" => event.location = bounded_text(&line.value, 120),
            "DESCRIPTION" => event.description = bounded_text(&line.value, 300),
            "DTSTART" => event.start = line.time(),
            "DTEND" => event.end = line.time(),
            "DURATION" => event.duration_minutes = read_duration_minutes(&line.value),
            "RRULE" => match read_recurrence(&line.value) {
                Some(rule) => event.rule = Some(rule),
                None => event.rule_unreadable = true,
            },
            "EXDATE" => event.dropped_exdates |= read_times_into(line, &mut event.exdates, cap),
            "RDATE" => event.dropped_rdates |= read_times_into(line, &mut event.rdates, cap),
            "RECURRENCE-ID" => event.recurrence_id = line.time(),
            "STATUS" => event.cancelled = line.value.trim().eq_ignore_ascii_case("CANCELLED"),
            "TRANSP" => event.transparent = line.value.trim().eq_ignore_ascii_case("TRANSPARENT"),
            _ => {}
        }
    }
    event
}

/// The overrides of a file by `UID`: each with the instant it replaces.
type Overrides = BTreeMap<String, Vec<(IcsTime, RawEvent)>>;

/// Take the overrides out of the list of events.
///
/// Google and Outlook do not rewrite a series when one occurrence moves: they
/// emit a second `VEVENT` with the same `UID` and a `RECURRENCE-ID` naming the
/// instant it replaces. Without this the overlay draws the meeting twice, once
/// where it was and once where it went, which is the most visible way this
/// feature could be wrong and happens on the first real calendar anyone
/// subscribes to.
///
/// The overrides come back grouped by `UID`, at most `cap` to one `UID`, the
/// first ones in the file (brief c3, bound 3); the rest are dropped and noted
/// once per `UID`. So an event's overrides are held before anything is
/// expanded, and no more of them than one event may have occurrences.
fn apply_overrides(events: Vec<RawEvent>, cap: usize, problems: &mut Problems) -> (Vec<RawEvent>, Overrides) {
    let mut series = Vec::new();
    let mut overrides = Overrides::new();
    let mut full: BTreeSet<String> = BTreeSet::new();
    for event in events {
        match (event.recurrence_id.clone(), event.uid.clone()) {
            (Some(replaces), Some(uid)) => {
                let list = overrides.entry(uid.clone()).or_default();
                if list.len() < cap {
                    list.push((replaces, event));
                } else if full.insert(uid) {
                    problems.note(TOO_MANY_OVERRIDES);
                }
            }
            _ => series.push(event),
        }
    }
    (series, overrides)
}

/// One `UID`'s overrides, and which of them replaces which occurrence.
#[derive(Debug, Default)]
struct Moved {
    events: Vec<RawEvent>,
    /// The first override, in file order, naming each (day, minute).
    at: BTreeMap<(NaiveDate, i32), usize>,
    /// The first override, in file order, naming each day: what an all-day
    /// series matches on.
    on_day: BTreeMap<NaiveDate, usize>,
}

impl Moved {
    /// Work out once which instant each override replaces, so matching an
    /// occurrence is a lookup (brief c3, bound 3). Today's `find` took the
    /// first override in file order that matched; so does this.
    fn index<Z: Zone + ?Sized>(list: Vec<(IcsTime, RawEvent)>, zones: &Zones<'_, Z>, problems: &mut Problems) -> Moved {
        let mut moved = Moved::default();
        for (index, (replaces, event)) in list.into_iter().enumerate() {
            if let Some((day, minutes)) = instant_key(&replaces, zones, problems) {
                moved.at.entry((day, minutes)).or_insert(index);
                moved.on_day.entry(day).or_insert(index);
            }
            moved.events.push(event);
        }
        moved
    }

    /// The override replacing the occurrence on `day` at `minutes`.
    fn replacing(&self, day: NaiveDate, minutes: i32, all_day: bool) -> Option<&RawEvent> {
        let index = if all_day { self.on_day.get(&day) } else { self.at.get(&(day, minutes)) };
        index.and_then(|index| self.events.get(*index))
    }
}

/// The day and minute a time falls on, read in the caller's zone.
fn local_of<Z: Zone + ?Sized>(
    time: &IcsTime,
    zones: &Zones<'_, Z>,
    problems: &mut Problems,
) -> Option<(NaiveDate, Option<i32>)> {
    match time {
        IcsTime::Date(day) => Some((*day, None)),
        IcsTime::Utc(at) => {
            let local = wall_time(at.naive_utc(), zones.zone);
            Some((local.date(), Some(minutes_of(local))))
        }
        IcsTime::Floating(at) => Some((at.date(), Some(at.hour() as i32 * 60 + at.minute() as i32))),
        IcsTime::Zoned { at, tzid } => match zones.resolve(tzid, *at) {
            Some(local) => Some((local.date(), Some(minutes_of(local)))),
            None => {
                // The TZID is the file's text and is not quoted (CORE-GEN-010;
                // brief c3, bound 5): one line however many zones it was.
                problems.note(UNDEFINED_ZONE);
                Some((at.date(), Some(at.hour() as i32 * 60 + at.minute() as i32)))
            }
        },
    }
}

fn minutes_of(at: NaiveDateTime) -> i32 {
    at.hour() as i32 * 60 + at.minute() as i32
}

/// A key that identifies one occurrence across the forms a file may write it
/// in: an `EXDATE` may be written `Z` while its `DTSTART` carries a `TZID`.
fn instant_key<Z: Zone + ?Sized>(
    time: &IcsTime,
    zones: &Zones<'_, Z>,
    problems: &mut Problems,
) -> Option<(NaiveDate, i32)> {
    let (day, minutes) = local_of(time, zones, problems)?;
    Some((day, minutes.unwrap_or(0)))
}

/// One event's occurrences, cut to days and clipped to the window.
///
/// The length is `DTEND - DTSTART`, or `DURATION`, or — when the file gives
/// neither — `planner::SNAP_MINUTES`, which is what the outbound feed already
/// gives a length-less event. One span becomes one `Occurrence` per day it
/// touches, each clamped inside the day; a zero-length span still gets
/// `MIN_BLOCK_MINUTES` so it is something a person can see.
///
/// An all-day event covers each of its days, and RFC 5545's exclusive `DTEND`
/// for a `DATE` value means the last day is **not** included: a one-day event
/// is `DTSTART:20260907`, `DTEND:20260908`, and drawing two days there is the
/// other classic off-by-one in this format.
///
/// `max_occurrences_per_event` holds for the occurrences an override puts in
/// place of the series' own (brief c3, bound 3): an override is expanded with
/// only the room the event has left.
// The parser's state goes in as arguments, as in today's code: this is a port (core.md §14.6).
#[allow(clippy::too_many_arguments)]
fn occurrences_of<Z: Zone + ?Sized>(
    event: &RawEvent,
    moved: Option<&Moved>,
    zones: &Zones<'_, Z>,
    from: NaiveDate,
    until: NaiveDate,
    limits: &Limits,
    budget: &mut StepBudget,
    problems: &mut Problems,
) -> Vec<Occurrence> {
    if event.cancelled {
        return Vec::new();
    }
    if event.rule_unreadable {
        problems.note(UNREADABLE_RULE);
    }
    if event.dropped_exdates {
        problems.note(TOO_MANY_EXDATES);
    }
    if event.dropped_rdates {
        problems.note(TOO_MANY_RDATES);
    }
    let Some(start) = &event.start else {
        problems.note(NO_START);
        return Vec::new();
    };
    let Some((first_day, start_minutes)) = local_of(start, zones, problems) else {
        problems.note(UNREADABLE_START);
        return Vec::new();
    };
    let all_day = start_minutes.is_none();

    // How long it runs, in minutes for a timed event and in days for an
    // all-day one.
    let Some(length_minutes) = span_minutes(event, zones, problems, all_day) else {
        problems.note(NO_END);
        return Vec::new();
    };

    // Which days the series begins on.
    let mut starts: Vec<NaiveDate> = Vec::new();
    match &event.rule {
        Some(rule) => {
            let expansion = expand(rule, first_day, from, until, limits, budget, zones.zone);
            if expansion.exhausted_budget {
                problems.note(RULE_BUDGET);
            }
            starts.extend(expansion.days);
        }
        None => {
            if first_day >= from && first_day <= until {
                starts.push(first_day);
            }
        }
    }
    for rdate in &event.rdates {
        if let Some((day, _)) = local_of(rdate, zones, problems)
            && day >= from
            && day <= until
        {
            starts.push(day);
        }
    }
    starts.sort_unstable();
    starts.dedup();

    // Which of them were taken out again: a set, so each start is a lookup
    // (brief c3, bound 3). An all-day series matches on the day alone.
    let key = |day: NaiveDate, minutes: i32| if all_day { (day, 0) } else { (day, minutes) };
    let excluded: BTreeSet<(NaiveDate, i32)> = event
        .exdates
        .iter()
        .filter_map(|time| instant_key(time, zones, problems))
        .map(|(day, minutes)| key(day, minutes))
        .collect();

    let mut out: Vec<Occurrence> = Vec::new();
    for day in starts {
        let minutes = start_minutes.unwrap_or(0);
        if excluded.contains(&key(day, minutes)) {
            continue;
        }
        // An occurrence that was moved or cancelled is drawn where the
        // override put it, not where the rule did.
        if let Some(over) = moved.and_then(|moved| moved.replacing(day, minutes, all_day)) {
            if over.cancelled {
                continue;
            }
            let room = Limits {
                max_occurrences_per_event: limits.max_occurrences_per_event.saturating_sub(out.len()),
                ..*limits
            };
            out.extend(occurrences_of(over, None, zones, from, until, &room, budget, problems));
        } else {
            match spread(day, minutes, length_minutes, all_day, event, from, until) {
                Some(span) => out.extend(span),
                None => problems.note(NO_END),
            }
        }
        if out.len() >= limits.max_occurrences_per_event {
            break;
        }
    }
    out
}

/// How long one occurrence runs: minutes for a timed event, whole days for an
/// all-day one. `None` when the span cannot be computed in an `i64` (brief
/// c3, bound 4): every step is checked.
fn span_minutes<Z: Zone + ?Sized>(
    event: &RawEvent,
    zones: &Zones<'_, Z>,
    problems: &mut Problems,
    all_day: bool,
) -> Option<i64> {
    if let Some(minutes) = event.duration_minutes {
        return Some(minutes.max(0));
    }
    let (Some(start), Some(end)) = (&event.start, &event.end) else {
        // What the outbound feed gives a length-less event.
        return Some(if all_day { planner::DAY_MINUTES as i64 } else { planner::SNAP_MINUTES as i64 });
    };
    let (Some((start_day, start_min)), Some((end_day, end_min))) =
        (local_of(start, zones, problems), local_of(end, zones, problems))
    else {
        return Some(planner::SNAP_MINUTES as i64);
    };
    let days = (end_day - start_day).num_days();
    let minutes = days
        .checked_mul(planner::DAY_MINUTES as i64)?
        .checked_add(i64::from(end_min.unwrap_or(0)) - i64::from(start_min.unwrap_or(0)))?;
    Some(minutes.max(0))
}

/// Cut one span into one occurrence per day it touches.
///
/// `None` when the end of the span cannot be computed (brief c3, bound 4):
/// the start minute plus a length near `i64::MAX` overflowed here, which
/// panicked in a debug build and wrapped to an end before the start in a
/// release one. Every occurrence returned ends at or after its start.
// The parser's state goes in as arguments, as in today's code: this is a port (core.md §14.6).
#[allow(clippy::too_many_arguments)]
fn spread(
    day: NaiveDate,
    start_minutes: i32,
    length_minutes: i64,
    all_day: bool,
    event: &RawEvent,
    from: NaiveDate,
    until: NaiveDate,
) -> Option<Vec<Occurrence>> {
    let mut out = Vec::new();
    let day_minutes = planner::DAY_MINUTES as i64;
    // An all-day DTEND is exclusive, so a length of exactly one day covers one
    // day. A zero-length timed event still gets a minimum so it can be seen.
    let length = if all_day {
        length_minutes.max(day_minutes)
    } else {
        length_minutes.max(planner::MIN_BLOCK_MINUTES as i64)
    };

    let mut remaining = length;
    let mut cursor = day;
    let mut offset = start_minutes as i64;
    // Bounded by the window: a span longer than the window stops at its edge
    // rather than running to the end of the calendar.
    let mut guard = 0;
    while remaining > 0 && guard < 400 {
        guard += 1;
        let end = offset.checked_add(remaining)?.min(day_minutes);
        if cursor > until {
            break;
        }
        if cursor >= from {
            out.push(Occurrence {
                day: cursor,
                start: offset.clamp(0, day_minutes) as i32,
                end: end.clamp(0, day_minutes) as i32,
                all_day,
                free: event.transparent,
                name: event.name.clone(),
                location: event.location.clone(),
                description: event.description.clone(),
            });
        }
        remaining = remaining.checked_sub(end.checked_sub(offset)?)?;
        offset = 0;
        let Some(next) = cursor.checked_add_signed(TimeDelta::try_days(1).unwrap_or_default()) else { break };
        cursor = next;
    }
    Some(out)
}

#[cfg(test)]
mod tests;

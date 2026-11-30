//! Backup file names (device.md §15.3) and the writer tag (§2).
//!
//! - nightly: `TaskDeck-<YYYYMMDD>-<seq>-<tag>.tdbk`, the date being the
//!   writer's local date and `<seq>` decimal;
//! - segment: `TaskDeck-<YYYYMM>-seg-<first seq>-<last seq>-<tag>.tdbk`, the
//!   month being the UTC month of writing;
//! - `<tag>`: the first 4 bytes of the writer's `dev` in lowercase hex.
//!
//! Parsing is strict: a name this module would not write is no backup name
//! (`None`), so that the device never touches a file of another writer or a
//! file of the user's that merely looks like one (DEV-BKP-008).

use taskdeck_seal::DevId;

/// The writer tag of a device (device.md §2): the first 4 bytes of `dev` in
/// lowercase hex, 8 characters.
pub fn writer_tag(dev: &DevId) -> String {
    let mut s = String::with_capacity(8);
    for b in &dev.0[..4] {
        s.push(char::from(HEX[usize::from(b >> 4)]));
        s.push(char::from(HEX[usize::from(b & 15)]));
    }
    s
}

const HEX: &[u8; 16] = b"0123456789abcdef";
const PREFIX: &str = "TaskDeck-";
const SUFFIX: &str = ".tdbk";

/// A local calendar date (`YYYYMMDD` in a name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// A date of the Gregorian calendar, years 1 to 9999.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Date> {
        let leap =
            (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        ((1..=9999).contains(&year) && (1..=days).contains(&day)).then_some(Date {
            year,
            month,
            day,
        })
    }

    pub fn month(&self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }
}

/// A calendar month (`YYYYMM` in a segment's name; the month of a date).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    pub year: u16,
    pub month: u8,
}

impl Month {
    pub fn new(year: u16, month: u8) -> Option<Month> {
        ((1..=9999).contains(&year) && (1..=12).contains(&month)).then_some(Month { year, month })
    }
}

/// A parsed backup file name (device.md §15.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BackupName {
    Nightly {
        date: Date,
        seq: u64,
        tag: String,
    },
    Segment {
        month: Month,
        first_seq: u64,
        last_seq: u64,
        tag: String,
    },
}

impl BackupName {
    /// The writer tag in the name.
    pub fn tag(&self) -> &str {
        match self {
            BackupName::Nightly { tag, .. } | BackupName::Segment { tag, .. } => tag,
        }
    }

    /// The name as written (§15.3).
    pub fn file_name(&self) -> String {
        match self {
            BackupName::Nightly { date, seq, tag } => {
                format!(
                    "{PREFIX}{:04}{:02}{:02}-{seq}-{tag}{SUFFIX}",
                    date.year, date.month, date.day
                )
            }
            BackupName::Segment {
                month,
                first_seq,
                last_seq,
                tag,
            } => {
                format!(
                    "{PREFIX}{:04}{:02}-seg-{first_seq}-{last_seq}-{tag}{SUFFIX}",
                    month.year, month.month
                )
            }
        }
    }

    /// Parses a name this module writes; anything else is `None`.
    pub fn parse(name: &str) -> Option<BackupName> {
        let body = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
        let parts: Vec<&str> = body.split('-').collect();
        match parts.as_slice() {
            [date, seq, tag] if date.len() == 8 => {
                let date = Date::new(
                    digits(&date[..4])?,
                    digits(&date[4..6])?,
                    digits(&date[6..])?,
                )?;
                Some(BackupName::Nightly {
                    date,
                    seq: decimal(seq)?,
                    tag: tag_of(tag)?,
                })
            }
            [month, "seg", first, last, tag] if month.len() == 6 => {
                let month = Month::new(digits(&month[..4])?, digits(&month[4..])?)?;
                let (first_seq, last_seq) = (decimal(first)?, decimal(last)?);
                (first_seq >= 1 && first_seq <= last_seq).then_some(())?;
                Some(BackupName::Segment {
                    month,
                    first_seq,
                    last_seq,
                    tag: tag_of(tag)?,
                })
            }
            _ => None,
        }
    }
}

/// The nightly name of §15.3.
pub fn nightly_name(date: Date, seq: u64, writer: &DevId) -> String {
    BackupName::Nightly {
        date,
        seq,
        tag: writer_tag(writer),
    }
    .file_name()
}

/// The segment name of §15.3.
pub fn segment_name(month: Month, first_seq: u64, last_seq: u64, writer: &DevId) -> String {
    BackupName::Segment {
        month,
        first_seq,
        last_seq,
        tag: writer_tag(writer),
    }
    .file_name()
}

/// Fixed-width ASCII digits.
fn digits<T: TryFrom<u64>>(s: &str) -> Option<T> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    T::try_from(s.parse::<u64>().ok()?).ok()
}

/// A decimal `u64` as `format!` writes it: no sign, no leading zero.
fn decimal(s: &str) -> Option<u64> {
    if s.is_empty()
        || s.len() > 20
        || (s.len() > 1 && s.starts_with('0'))
        || !s.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    s.parse().ok()
}

fn tag_of(s: &str) -> Option<String> {
    (s.len() == 8 && s.bytes().all(|b| HEX.contains(&b))).then(|| s.to_string())
}

//! The desktop's clock: the system's, or a moment to test with.
//!
//! A picture of the screen is only worth comparing with another when both show
//! the same moment, so the app can be started at one:
//! `TASKDECK_NOW=2026-12-18T13:13` (this machine's local time, seconds
//! optional). The clock runs on from there. It counts only together with
//! `TASKDECK_HOME` (DOCUMENTATION.md §4), the folder such a run keeps its data
//! in: a stray variable must not file a finished task of the real board under
//! an invented day.
//!
//! Everything the window shows or files by the wall clock asks [`now`]; the
//! sync, the relay and the fetchers keep the system's.

use std::sync::OnceLock;

use chrono::{DateTime, Local, NaiveDateTime, TimeDelta, TimeZone};

/// How far the test clock is from the system's; `None` without one.
static AHEAD: OnceLock<Option<TimeDelta>> = OnceLock::new();

#[cfg(test)]
thread_local! {
    /// The moment a test has set, for its own thread.
    pub static SET: std::cell::Cell<Option<DateTime<Local>>> = const { std::cell::Cell::new(None) };
}

/// Now, by the desktop's clock.
pub fn now() -> DateTime<Local> {
    #[cfg(test)]
    if let Some(at) = SET.get() {
        return at;
    }
    let system = Local::now();
    let ahead = AHEAD.get_or_init(|| {
        let own_folder = std::env::var_os("TASKDECK_HOME").is_some_and(|home| !home.is_empty());
        start(own_folder, std::env::var("TASKDECK_NOW").ok().as_deref()).map(|start| start - system)
    });
    ahead.map_or(system, |ahead| system + ahead)
}

/// The moment to start at: `text` read as a local time, when the run has a
/// data folder of its own. Anything else is the system's clock.
fn start(own_folder: bool, text: Option<&str>) -> Option<DateTime<Local>> {
    let text = text.map(str::trim).filter(|_| own_folder)?;
    let naive = ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"].iter().find_map(|form| NaiveDateTime::parse_from_str(text, form).ok())?;
    // An hour the clocks skip has no local time; one they repeat has two, and
    // the first is as good as the second.
    Local.from_local_datetime(&naive).earliest()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minute or a second, in local time; nothing without a folder of the
    /// run's own, and nothing from text that is not a moment.
    #[test]
    fn the_test_clock_reads_a_local_moment() {
        let read = |own, text| start(own, text).map(|at| at.naive_local().to_string());
        assert_eq!(read(true, Some("2026-12-18T13:13")).as_deref(), Some("2026-12-18 13:13:00"));
        assert_eq!(read(true, Some(" 2026-12-18T13:13:45 ")).as_deref(), Some("2026-12-18 13:13:45"));
        assert_eq!(read(false, Some("2026-12-18T13:13")), None, "not on the real board");
        for text in ["", "13:13", "2026-12-18", "2026-13-01T10:00", "tomorrow"] {
            assert_eq!(read(true, Some(text)), None, "{text:?}");
        }
        assert_eq!(read(true, None), None);
    }
}

//! What the main screen does by itself (CONSOLE, DOCUMENTATION.md §14.19): it
//! draws the eye before a start and at a block's end, and at night it goes
//! quiet while nobody uses it. No window in here: the light is a number, and
//! what happened comes in as a word.

use chrono::{DateTime, Duration, Local};

/// How long a breath takes, in seconds: Next up before a start, a deadline in
/// its last quarter of an hour, and one pulse of something that has just begun.
pub const CALM: f32 = 2.6;
pub const URGENT: f32 = 1.6;
const PULSE: f32 = 1.1;
/// How often something that has just begun, or ended, pulses.
const PULSES: f32 = 6.0;

/// How long nobody has to touch the screen at night before it sleeps, and how
/// long it takes to fall asleep and to wake, in seconds.
pub const AWAKE: i64 = 120;
pub const FALLS_ASLEEP: f32 = 3.0;
pub const WAKES: f32 = 0.5;

/// How far the pointer moves, in points, before that is a hand and no shake of
/// the table.
const REAL_MOVE: f32 = 6.0;

/// The light of something that breathes once in `period` seconds: from nothing
/// to all of it and back.
pub fn breath(seconds: f64, period: f32) -> f32 {
    let at = (seconds / f64::from(period)).fract() as f32;
    0.5 - 0.5 * (at * std::f32::consts::TAU).cos()
}

/// The light of the pulses that begin with a minute, so many seconds into it;
/// `None` when they are over.
pub fn pulse(seconds: f32) -> Option<f32> {
    (0.0..PULSE * PULSES).contains(&seconds).then(|| breath(f64::from(seconds), PULSE))
}

/// The light on what someone else has just changed: all of it at first, and
/// gone after ten seconds.
pub fn afterglow(seconds: f32) -> Option<f32> {
    const FADES: f32 = 10.0;
    (0.0..FADES).contains(&seconds).then(|| (1.0 - seconds / FADES).powi(2))
}

/// Something that was done to the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Done {
    /// A key, a button of the mouse, or a turn of the wheel.
    Pressed,
    /// The pointer is here now.
    Moved(f32, f32),
}

/// When the screen was last used.
#[derive(Clone, Copy, Debug)]
pub struct Watch {
    last: DateTime<Local>,
    /// Where the pointer was when it last counted.
    pointer: Option<(f32, f32)>,
}

impl Watch {
    pub fn new(now: DateTime<Local>) -> Watch {
        Watch { last: now, pointer: None }
    }

    /// Whether the screen sleeps. A clock that was set back does not send it to
    /// sleep, nor keep it from it for longer than usual.
    pub fn asleep(&self, now: DateTime<Local>, night: bool) -> bool {
        night && now >= self.sleeps_at()
    }

    /// When it falls asleep, if it is night then and nobody touches it.
    pub fn sleeps_at(&self) -> DateTime<Local> {
        self.last + Duration::seconds(AWAKE)
    }

    /// Takes in what was done. `true` if it woke the screen and is to do nothing
    /// else: in the dark nobody sees what a key would do.
    pub fn take(&mut self, done: Done, now: DateTime<Local>, night: bool) -> bool {
        if let Done::Moved(x, y) = done {
            let far = self.pointer.is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) >= REAL_MOVE);
            if self.pointer.is_none() || far {
                self.pointer = Some((x, y));
            }
            if !far {
                return false;
            }
        }
        let woke = self.asleep(now, night);
        self.last = now;
        woke && done == Done::Pressed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(hour: u32, minute: u32, second: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 18, hour, minute, second).single().unwrap()
    }

    #[test]
    fn light_breathes_and_pulses() {
        assert_eq!([0.0, 1.3, 2.6, 3.9].map(|at| (breath(at, CALM) * 100.0).round()), [0.0, 100.0, 0.0, 100.0]);
        assert_eq!([0.0, 0.55, 1.1, 6.05].map(|at| pulse(at).map(|light| (light * 100.0).round())), [Some(0.0), Some(100.0), Some(0.0), Some(100.0)]);
        assert_eq!([6.7, 59.0, -0.1].map(pulse), [None; 3], "six of them, and then it is still");
        assert_eq!([0.0, 5.0, 10.0].map(afterglow), [Some(1.0), Some(0.25), None]);
    }

    /// Two minutes after the last touch the screen sleeps, but only at night.
    #[test]
    fn the_screen_sleeps_at_night() {
        let watch = Watch::new(at(22, 30, 0));
        assert!(!watch.asleep(at(22, 31, 59), true));
        assert!(watch.asleep(at(22, 32, 0), true));
        assert!(!watch.asleep(at(23, 59, 0), false));
        assert_eq!(watch.sleeps_at(), at(22, 32, 0));
        assert!(!watch.asleep(at(21, 0, 0), true), "the clock was set back");
        assert!(Watch::new(at(18, 0, 0)).asleep(at(22, 0, 0), true), "nobody was there when the night began");
    }

    /// What wakes it does nothing else, unless it is the pointer, which does
    /// nothing anyway; the next thing counts.
    #[test]
    fn what_wakes_the_screen_does_nothing_else() {
        let mut watch = Watch::new(at(22, 30, 0));
        assert!(!watch.take(Done::Pressed, at(22, 31, 0), true), "it was awake");
        assert!(watch.take(Done::Pressed, at(22, 40, 0), true), "this one only wakes it");
        assert!(!watch.take(Done::Pressed, at(22, 40, 1), true));
        assert!(!watch.asleep(at(22, 41, 59), true));
        assert!(watch.asleep(at(22, 42, 1), true));
    }

    /// A shake of the table is no hand on the mouse, however long it goes on;
    /// a real move wakes the screen.
    #[test]
    fn only_a_real_move_wakes_it() {
        let mut watch = Watch::new(at(22, 30, 0));
        assert!(!watch.take(Done::Moved(500.0, 500.0), at(22, 40, 0), true));
        for n in 0..20 {
            watch.take(Done::Moved(500.0 + (n % 4) as f32, 502.0), at(22, 40, n), true);
        }
        assert!(watch.asleep(at(22, 41, 0), true));
        assert!(!watch.take(Done::Moved(507.0, 500.0), at(22, 41, 0), true));
        assert!(!watch.asleep(at(22, 41, 0), true));
        // By day a press is a press.
        assert!(!watch.take(Done::Pressed, at(23, 0, 0), false));
    }
}

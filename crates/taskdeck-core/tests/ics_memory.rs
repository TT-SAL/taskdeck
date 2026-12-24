//! The calendar parser's memory is bounded by the length of the text and its
//! limits, never by what the text says of itself (core.md §14.6,
//! CORE-READ-007).
//!
//! Running out of memory is not a panic: no guard catches it, the feed is
//! never set aside, and the process dies again at its next start. So the
//! bound is measured, by an allocator that counts what this binary holds.
//! The counts are the process's, so this file has one test, which runs its
//! shapes one after the other.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::NaiveDate;
use taskdeck_core::ics::{Limits, Parsed, parse};
use taskdeck_core::overlay::{EVENTS_MAX, Gathered, OverlayEvent};
use taskdeck_core::time::FixedZone;

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn took(n: usize) {
    let now = HELD.fetch_add(n, Ordering::Relaxed) + n;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

// SAFETY: every call goes to the system allocator unchanged; the counters
// only watch the sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            took(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        HELD.fetch_sub(layout.size(), Ordering::Relaxed);
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

const MIB: usize = 1024 * 1024;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap_or(NaiveDate::MIN)
}

/// What parsing `text` held at its peak beyond the text itself, in MiB.
fn peak_of(text: &str) -> (usize, Parsed) {
    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let parsed = parse(text, day(2026, 10, 25), day(2028, 1, 28), Limits::default(), &FixedZone(0)).expect("a calendar");
    (PEAK.load(Ordering::Relaxed).saturating_sub(before) / MIB, parsed)
}

fn calendar(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n")
}

fn event(body: &str) -> String {
    format!("BEGIN:VEVENT\r\n{body}\r\nEND:VEVENT\r\n")
}

fn has(parsed: &Parsed, words: &str) -> bool {
    parsed.problems.iter().any(|p| p.contains(words))
}

// spec: CORE-READ-007
#[test]
fn a_feed_cannot_make_the_parser_hold_many_times_its_own_size() {
    // Every date of a line carried a copy of the line's zone name: 1,000
    // EXDATEs and 1,000 RDATEs in a zone with a name of 1 MB took 1.9 GB.
    let name = "Z".repeat(MIB);
    let dates = vec!["20261101T000000"; 1_000].join(",");
    let text = calendar(&event(&format!(
        "UID:a\r\nDTSTART:20261201T090000Z\r\nEXDATE;TZID={name}:{dates}\r\nRDATE;TZID={name}:{dates}"
    )));
    let (peak, parsed) = peak_of(&text);
    assert!(peak <= 16, "a long zone name: {peak} MiB for {} MiB of text", text.len() / MIB);
    // A zone whose name is past what is read is a zone the file did not define.
    assert!(has(&parsed, "a time zone the file never defined"), "{:?}", parsed.problems);
    assert!(!parsed.occurrences.is_empty());

    // Every parameter of a line was kept, though two are ever read.
    for unit in [";A=", ";=", ";"] {
        let text = calendar(&event(&format!("UID:a\r\nDTSTART:20261201T090000Z\r\nX-A{}:1", unit.repeat(2 * MIB / unit.len()))));
        let (peak, parsed) = peak_of(&text);
        assert!(peak <= 16, "parameters {unit:?}: {peak} MiB for {} MiB of text", text.len() / MIB);
        assert_eq!(parsed.occurrences.len(), 1);
    }

    // Each zone may yield 4,096 changes inside its window, and a file may
    // hold thousands of zones: 3 MB of them took 630 MiB.
    let mut zones = String::new();
    for i in 0..6_000 {
        zones.push_str(&format!("BEGIN:VTIMEZONE\r\nTZID:z{i}\r\n"));
        for hour in 0..4 {
            zones.push_str(&format!(
                "BEGIN:STANDARD\r\nDTSTART:20250101T0{hour}0000\r\nTZOFFSETFROM:+0000\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=DAILY\r\nEND:STANDARD\r\n"
            ));
        }
        zones.push_str("END:VTIMEZONE\r\n");
    }
    zones.push_str(&event("UID:first\r\nSUMMARY:first\r\nDTSTART;TZID=z0:20261201T090000"));
    zones.push_str(&event("UID:last\r\nSUMMARY:last\r\nDTSTART;TZID=z5999:20261201T090000"));
    let text = calendar(&zones);
    let (peak, parsed) = peak_of(&text);
    assert!(peak <= 48, "zones: {peak} MiB for {} MiB of text", text.len() / MIB);
    // The first zones are read; one past the bound is an undefined zone, and says so.
    let start = |name: &str| parsed.occurrences.iter().find(|o| o.name == name).map(|o| o.start);
    assert_eq!((start("first"), start("last")), (Some(8 * 60), Some(9 * 60)));
    assert!(has(&parsed, "a time zone the file never defined"), "{:?}", parsed.problems);

    // Every day of an event carries its texts: 300 KB of events took 128 MiB.
    let wide = |n: usize| "\u{1F600}".repeat(n);
    let mut events = String::new();
    for i in 0..120 {
        events.push_str(&event(&format!(
            "UID:{i}\r\nDTSTART;VALUE=DATE:20260101\r\nDURATION:P400D\r\nRRULE:FREQ=DAILY\r\nSUMMARY:{}\r\nLOCATION:{}\r\nDESCRIPTION:{}",
            wide(200),
            wide(120),
            wide(300)
        )));
    }
    let text = calendar(&events);
    let (peak, parsed) = peak_of(&text);
    assert!(peak <= 64, "texts: {peak} MiB for {} KiB of text", text.len() / 1024);
    assert!(has(&parsed, "more events than can be shown at once"), "{:?}", parsed.problems);
    // Still far more than an overlay ever shows.
    let each = parsed.occurrences.len();
    assert!(each > EVENTS_MAX, "{each}");

    // A round of eight such calendars holds of each what an overlay may show (CORE-OVL-003).
    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let mut gathered = Gathered::default();
    for subscription in 1..=8 {
        let of = |o: &taskdeck_core::ics::Occurrence| OverlayEvent {
            subscription,
            day: o.day,
            start: o.start,
            end: o.end,
            all_day: o.all_day,
            free: o.free,
            summary: o.name.clone(),
            location: o.location.clone(),
            description: o.description.clone(),
        };
        gathered.add(parsed.occurrences.iter().map(of).collect());
    }
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before) / MIB;
    // 5,000 events of 2.5 KB for each, and one calendar whole while it is taken in; all of them
    // whole would be 280 MiB.
    assert!(peak <= 170, "eight calendars: {peak} MiB");
    let overlay = gathered.sealed(Vec::new());
    assert_eq!(overlay.events.len(), EVENTS_MAX);
}

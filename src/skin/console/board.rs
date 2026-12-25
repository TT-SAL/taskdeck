//! CONSOLE's board, painted: the day rows and the weeks ahead, from where
//! `console` has put everything. The order within a row is the one the
//! handover gives, back to front.

use egui::Color32;

use super::soft::Halo;
use super::{AMBER, AMBER_LINE, AMBER_TEXT, DIM, HOURS, LEGEND, MONO, MONO_SEMI, Pen, TEXT, Type, WHITE, WORD, WORD_SEMI, ink, set, strong};
use crate::console::{
    Aside, BOARD_TOP, Backdrop, Band, Bar, CELL, CUT_BEFORE, Cell, CellFrame, Changed, DayRow, Free, Held, Item, LABEL, Label, LineKind, Lit, NowLine, Piece, PieceKind, Pin, Plate, Scale, State, TIME, Tag, Typed, Urgency, WeekRow, Zone, ZoneKind, rough,
};
use crate::plan::{Calendar, DayType};

const LEFT: f32 = LABEL as f32;
const WIDE: f32 = (LABEL + TIME) as f32;
/// The dark seam between two rows.
const SEAM: f32 = 3.0;

/// The planned work's white, and the grey at a block's left.
pub const PAPER: Color32 = Color32::from_rgb(230, 235, 239);
const SPINE: Color32 = Color32::from_rgb(102, 112, 120);
const HOUR: [u8; 3] = [193, 206, 217];
const READOUT: Color32 = Color32::from_rgb(227, 233, 239);
const LATE: Color32 = Color32::from_rgb(255, 159, 125);
/// Dark letters on a bright plate, and what is in hand: amber, or red where it
/// comes too late.
const PRINT: Color32 = Color32::from_rgb(16, 21, 25);
const HAND: [u8; 3] = [255, 200, 87];
const TOO_LATE: [u8; 3] = [255, 107, 107];
/// What is typed, and what a search has found.
const GO: [u8; 3] = [190, 222, 250];
/// The names of what is proposed.
const PROPOSED: Color32 = Color32::from_rgb(255, 225, 163);

fn of(colour: [u8; 3], a: f32) -> Color32 {
    ink(colour[0], colour[1], colour[2], a)
}

/// `part` of `colour` mixed into `ground`, as a page's `color-mix` does.
fn mixed(colour: [u8; 3], part: f32, ground: [u8; 3], strength: f32) -> Color32 {
    let alpha = part + (1.0 - part) * strength;
    let channel = |i: usize| ((f32::from(colour[i]) * part + f32::from(ground[i]) * strength * (1.0 - part)) / alpha).round() as u8;
    ink(channel(0), channel(1), channel(2), alpha)
}

/// A calendar's colour, or grey for one that is not there.
fn colour(calendars: &[Calendar], at: usize) -> [u8; 3] {
    calendars.get(at).map_or([165, 172, 178], |calendar| calendar.colour)
}

/// Its two letters' ink: two thirds its colour, one third white.
pub fn letters_ink(calendars: &[Calendar], at: usize) -> Color32 {
    mixed(colour(calendars, at), 0.66, [255, 255, 255], 1.0)
}

/// When a deadline is, as a colour.
pub fn urgent(urgency: Urgency) -> [u8; 3] {
    match urgency {
        Urgency::Far => [226, 236, 248],
        Urgency::Today => [255, 171, 102],
        Urgency::LastHour | Urgency::Final | Urgency::Missed => [255, 107, 127],
        Urgency::Past => [151, 161, 173],
    }
}

/// A severity in its box, `side` points wide: 1 to 3 the same grey, 4 amber,
/// 5 red; none is a dot.
pub fn severity(pen: &Pen, x: f32, y: f32, side: f32, level: Option<u8>) {
    let (line, text) = match level {
        Some(4) => (AMBER_LINE, AMBER_TEXT),
        Some(5) => {
            pen.fill(x, y, side, side, ink(255, 92, 92, 0.14));
            (Color32::from_rgb(255, 107, 107), Color32::from_rgb(255, 154, 154))
        }
        _ => (ink(205, 216, 228, 0.42), Color32::from_rgb(205, 214, 223)),
    };
    pen.inner_line(x, y, side, side, 1.0, line);
    let Some(level) = level else {
        pen.fill(x + (side - 2.0) / 2.0, y + (side - 2.0) / 2.0, 2.0, 2.0, text);
        return;
    };
    let (size, wide, down) = if side > 13.0 { (11.0, 6.6, 12.0) } else { (10.0, 6.0, 10.0) };
    pen.text(x + (side - wide) / 2.0, y + down, &level.to_string(), set(MONO_SEMI, size), text);
}

/// A tag before a name whose plate starts at `x`, `y`: the calendar's letters,
/// or the severity.
fn tag(pen: &Pen, calendars: &[Calendar], x: f32, y: f32, tag: Tag, large: bool, two: bool) {
    match tag {
        Tag::Calendar(at) => calendar_tag(pen, calendars, x, y, at, large, two, letters_ink(calendars, at)),
        Tag::Severity(level) => severity(pen, x, y + if large || two { 1.0 } else { 0.0 }, if large { 16.0 } else { 13.0 }, level),
    }
}

#[allow(clippy::too_many_arguments)]
fn calendar_tag(pen: &Pen, calendars: &[Calendar], x: f32, y: f32, at: usize, large: bool, two: bool, ink: Color32) {
    let letters = calendars.get(at).map_or("", |calendar| calendar.letters.as_str());
    let (size, down) = if large { (11.0, 13.0) } else if two { (10.0, 11.0) } else { (10.0, 10.0) };
    pen.text(x, y + down, letters, set(MONO_SEMI, size), ink);
}

/// A key's name on its cap, `tall` points high with its top at `y`; returns
/// where the cap ends.
pub fn key_cap(pen: &Pen, x: f32, y: f32, tall: f32, side: f32, name: &str) -> f32 {
    let set = set(MONO_SEMI, 10.0);
    let wide = pen.width(name, set) + 2.0 * side;
    pen.inner_line(x, y, wide, tall, 1.0, ink(215, 225, 236, 0.42));
    pen.text(x + side, y + tall / 2.0 + 3.0, name, set, Color32::from_rgb(223, 231, 239));
    x + wide
}

// ---------------------------------------------------------------- a day

/// The lights that do not stand still, and how strong they are at this moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lights<'a> {
    /// Around what begins at this minute.
    pub begins: f32,
    /// Along a deadline in its last quarter of an hour.
    pub last: f32,
    /// On what another device has just changed.
    pub changed: Option<(&'a Changed, f32)>,
}

/// The colour of that light.
pub const ELSEWHERE: [u8; 3] = [185, 168, 245];

/// A day's row (`renderDay`'s drawing). While a block is in hand the other
/// days step back: `strength` is how strong this one stays, but for what
/// belongs to the selected task.
pub fn day(pen: &Pen, row: &DayRow, calendars: &[Calendar], scale: &Scale, strength: f32, lights: Lights) {
    let (top, h) = ((BOARD_TOP + row.y) as f32, row.h as f32);
    let pen = &pen.within(pen.rect(0.0, top, WIDE, h + SEAM));
    let halo = if row.day == 0 { Halo::Primary } else { Halo::Screen };
    let hours = scale.width as f32;

    // The glass, and the hours on it.
    pen.fill(0.0, top, WIDE, h, if row.in_front { ink(12, 14, 18, 0.6) } else { ink(8, 10, 14, 0.22) });
    pen.fill(0.0, top + h, WIDE, SEAM, ink(6, 8, 10, 0.5));
    let lines = if row.in_front { [0.32, 0.07, 0.15, 0.07] } else { [0.17, 0.0, 0.06, 0.0] };
    for hour in scale.hours() {
        for (quarter, a) in lines.into_iter().enumerate().filter(|(_, a)| *a > 0.0) {
            pen.fill(LEFT + scale.x(hour * 60 + 15 * quarter as i32) as f32, top, 1.0, h, of(HOUR, a));
        }
    }
    // What belongs to the selected task stays at full strength.
    let full = pen;
    let pen = &pen.faded(strength);
    let of = |colour: [u8; 3], a: f32| self::of(colour, a);
    let strong_for = |lit: Lit| if lit == Lit::Selected { full } else { pen };
    label(pen, row, calendars, top, h);

    // Taken time is veiled, so that free time is where the picture is clearest.
    for (x, w) in &row.taken {
        pen.fill(LEFT + *x as f32, top, *w as f32, h, ink(7, 11, 14, 0.24));
    }
    if row.open {
        // All of it takes a block now.
        let (from, tall) = (top + row.scale as f32, h - row.scale as f32);
        for free in &row.free {
            pen.fill(LEFT + free.x as f32, from, free.w as f32, tall, of(HAND, 0.07));
            pen.inner_line(LEFT + free.x as f32, from, free.w as f32, tall, 1.0, of(HAND, 0.25));
        }
    }
    for zone in &row.zones {
        self::zone(pen, zone, calendars, top, h);
    }
    if let Some((x, _, _)) = row.quiet {
        pen.dashes(LEFT + x as f32, top, h, true, ink(206, 218, 230, 0.42));
    }
    if let Some((x, w)) = row.preview {
        let (x, y, w, tall) = (LEFT + x as f32, top + row.scale as f32, w as f32, h - row.scale as f32);
        pen.fill(x, y, w, tall, of(HAND, 0.07));
        dashed_box(pen, x, y, w, tall, of(HAND, 0.6));
        if row.mode != crate::console::Mode::Compact {
            key_cap(pen, x + 4.0, y + 4.0, 12.0, 4.0, "p");
        }
    }
    if row.scale > 0 {
        let down = row.scale as f32;
        pen.gradient(LEFT, top, hours, down, ink(160, 195, 210, 0.2), ink(160, 195, 210, 0.08));
        pen.fill(LEFT, top + down - 1.0, hours, 1.0, ink(178, 191, 200, 0.2));
        let large = row.in_front || row.at_rest;
        pen.soften();
        for hour in scale.hours() {
            let set = set(MONO_SEMI, if large { 12.0 } else { 11.0 });
            pen.glass(LEFT + scale.x(hour * 60) as f32 + 4.0, top + down - if large { 5.0 } else { 4.0 }, &format!("{hour:02}"), set, Color32::from_rgb(212, 220, 227), halo);
        }
    }
    if let Some(calendar) = row.all_day_line {
        pen.fill(LEFT, top, hours, 1.0, of(colour(calendars, calendar), 0.75));
    }

    // What stands above the lanes. The passed hours lie over it.
    pen.soften();
    if let Some((y, readings)) = &row.weather {
        let y = top + *y as f32;
        pen.fill(LEFT, y, hours, 19.0, ink(5, 7, 11, 0.36));
        pen.fill(LEFT, y + 18.0, hours, 1.0, ink(205, 216, 228, 0.1));
        for (x, reading) in readings {
            let x = pen.glass(LEFT + *x as f32 + 5.0, y + 14.0, &reading.sky.to_uppercase(), set(MONO_SEMI, 10.0).spaced(0.6), Color32::from_rgb(183, 195, 207), halo);
            let size = if row.at_rest { 13.0 } else { 12.0 };
            pen.glass(x + 6.0, y + 14.0, &format!("{}°", reading.degrees), set(MONO, size).spaced(-0.01 * size), Color32::from_rgb(223, 230, 237), halo);
        }
    }
    for band in &row.bands {
        self::band(pen, band, calendars, top, hours, row.day < 0, halo);
    }
    // One that is on now lies over the passed hours, with its words beside the
    // now line.
    let on = |backdrop: &&Backdrop| backdrop.words.is_some();
    for backdrop in row.backdrops.iter().filter(|backdrop| !on(backdrop)) {
        outline(&if row.day < 0 { pen.faded(0.82) } else { pen.clone() }, backdrop, calendars, top);
        words(pen, backdrop, calendars, top, hours, halo);
    }

    // Bars that are not over yet; those that are, and blocks that wait for an
    // answer, lie above the passed hours.
    let above = |bar: &&Bar| bar.over || bar.state == State::Waiting;
    pen.soften();
    for bar in row.bars.iter().filter(|bar| !above(bar)) {
        glow(&strong_for(bar.lit).faded(kept(bar)), bar, calendars, top, row.day);
        if bar.begins && lights.begins > 0.0 {
            let around = [LEFT + bar.x as f32 - 2.0, top + bar.y as f32 - 2.0, bar.w as f32 + 4.0, bar.h as f32 + 4.0];
            pen.shine(around, 3.0, 5.0, of(HAND, 0.95 * lights.begins));
        }
        if let Some((changed, light)) = lights.changed
            && let Item::Block(id) = bar.item
            && changed.blocks.contains(&id)
        {
            let [x, y, w, h] = [LEFT + bar.x as f32 - 2.0, top + bar.y as f32 - 2.0, bar.w as f32 + 4.0, bar.h as f32 + 4.0];
            pen.shine([x, y, w, h], 5.0, 9.0, of(ELSEWHERE, 0.75 * light));
            pen.ring(x, y, w, h, 2.0, of(ELSEWHERE, light));
        }
    }
    for bar in row.bars.iter().filter(|bar| !above(bar)) {
        self::bar(&strong_for(bar.lit).faded(kept(bar)), bar, calendars, top, row.day);
    }
    if row.passed > 0 {
        pen.hatch(LEFT, top, row.passed as f32, h, 5.0, ink(2, 3, 6, 0.62), ink(2, 3, 6, 0.5));
    }
    for backdrop in row.backdrops.iter().filter(on) {
        outline(pen, backdrop, calendars, top);
    }
    pen.soften();
    if let Some(now) = &row.now {
        now_line(pen, now, top, row.at_rest);
    }
    for pin in &row.pins {
        self::pin(strong_for(pin.lit), pin, top);
        if pin.urgency == Urgency::Final && lights.last > 0.0 {
            for (from, to) in &pin.pieces {
                pen.shine([LEFT + pin.x as f32 - 4.0, top + from, 8.0, to - from], 3.0, 6.0, ink(255, 107, 127, 0.85 * lights.last));
            }
        }
    }
    for bar in row.bars.iter().filter(above) {
        self::bar(&strong_for(bar.lit).faded(kept(bar)), bar, calendars, top, row.day);
    }
    for (x, w, _) in &row.was {
        pen.wide_dashes(LEFT + *x as f32, top, *w as f32, false, 2.0, of(HAND, 1.0));
    }

    // Over every line, the words.
    pen.soften();
    for (x, ..) in row.was.iter().filter(|(.., says)| *says) {
        pen.glass(LEFT + *x as f32 + 4.0, top + 12.0, "WAS HERE", strong(10.0).spaced(0.6), of(HAND, 1.0), halo);
    }
    for free in &row.free {
        self::free(pen, free, top + h, row.at_rest, halo);
    }
    let zone_type = set(WORD_SEMI, 10.0).spaced(0.8);
    for zone in &row.zones {
        let Some(name) = &zone.name else { continue };
        let edge = if zone.kind == ZoneKind::Job { 2.0 } else { 1.0 };
        let ink = if zone.kind == ZoneKind::Job { mixed(colour(calendars, zone.calendar), 0.55, [255, 255, 255], 1.0) } else { Color32::from_rgb(192, 202, 212) };
        pen.glass(LEFT + zone.x as f32 + edge + 7.0, top + h - 5.0, &name.to_uppercase(), zone_type, ink, halo);
    }
    if let Some((_, _, Some(x))) = row.quiet {
        pen.glass(LEFT + x as f32 + 4.0, top + h - 5.0, "QUIET", zone_type, Color32::from_rgb(192, 202, 212), halo);
    }
    for backdrop in row.backdrops.iter().filter(on) {
        words(pen, backdrop, calendars, top, hours, halo);
    }
    for bar in row.bars.iter().filter(|bar| bar.lit != Lit::Picked) {
        self::name(&strong_for(bar.lit).faded(kept(bar)), bar, calendars, top, halo);
    }
    for plate in row.plates.iter().filter(|plate| plate.lit != Lit::Selected) {
        self::plate(pen, plate, top);
    }
    for plate in row.plates.iter().filter(|plate| plate.lit == Lit::Selected) {
        self::plate(full, plate, top);
    }
    for bar in row.bars.iter().filter(|bar| bar.lit == Lit::Picked) {
        picked(full, bar, calendars, top);
    }
    // Neither a band nor a backdrop has a plate to turn over: a ring.
    for band in row.bands.iter().filter(|band| band.picked) {
        full.inner_line(LEFT, top + band.y as f32, hours, 15.0, 1.0, AMBER);
    }
    for backdrop in row.backdrops.iter().filter(|backdrop| backdrop.picked) {
        full.inner_line(LEFT + backdrop.x as f32, top + backdrop.y as f32, backdrop.w as f32, 15.0, 1.0, AMBER);
    }
    if let Some(more) = row.more {
        let text = format!("+{} more", more.count);
        let set = set(WORD_SEMI, 11.0);
        let wide = pen.width(&text, set) + 12.0;
        let (x, y) = (LEFT + (more.x + more.w) as f32 - wide, top + (row.scale + 2) as f32);
        pen.fill(x, y, wide, 16.0, ink(6, 8, 12, 0.9));
        pen.inner_line(x, y, wide, 16.0, 1.0, ink(205, 216, 228, 0.3));
        pen.text(x + 6.0, y + 12.0, &text, set, TEXT);
    }
    if scale.cap > 0 {
        cap(pen, row, calendars, top, h, LEFT + hours, scale.cap as f32, halo);
    }
    if let Some(held) = &row.held {
        self::held(full, held, top, h, top + row.scale as f32, hours);
    }
    if let Some(typed) = &row.typed {
        self::typed(full, typed, top);
    }

    let pen = full;
    pen.inner_line(0.0, top, WIDE, h, 1.0, of(HOUR, 0.15));
    pen.fill(1.0, top + 1.0, WIDE - 2.0, 1.0, ink(254, 255, 255, 0.06));
    if row.in_front {
        pen.fill(0.0, top, WIDE, 2.0, Color32::from_rgb(184, 203, 224));
        pen.fill(0.0, top + h - 2.0, WIDE, 2.0, Color32::from_rgb(184, 203, 224));
    }
}

/// How strong a bar and its name are: what is over is faint, and fainter still
/// is where a block is dragged from, and what a search goes past.
fn kept(bar: &Bar) -> f32 {
    (if bar.over { 0.62 } else { 1.0 }) * if matches!(bar.lit, Lit::Lifted | Lit::Faint) { 0.32 } else { 1.0 }
}

/// The ring around a name a search has found, under its plate.
fn found(pen: &Pen, x: f32, y: f32, w: f32, h: f32) {
    pen.soften();
    pen.glow(x, y, w, h, 4.0, ink(170, 215, 255, 0.4));
    pen.ring(x, y, w, h, 1.0, of(GO, 1.0));
}

/// A box of dashed lines a point wide.
fn dashed_box(pen: &Pen, x: f32, y: f32, w: f32, h: f32, line: Color32) {
    pen.dashes(x, y, w, false, line);
    pen.dashes(x, y + h - 1.0, w, false, line);
    pen.dashes(x, y, h, true, line);
    pen.dashes(x + w - 1.0, y, h, true, line);
}

/// How long a free stretch is, at its bottom, and its number while a block is
/// in hand on its day.
fn free(pen: &Pen, free: &Free, bottom: f32, at_rest: bool, halo: Halo) {
    let (size, tall) = if at_rest { (13.0, 17.0) } else { (11.0, 14.0) };
    let set = set(MONO, size).spaced(-0.01 * size);
    let number = free.number.map(|number| number.to_string());
    let digit = super::set(MONO_SEMI, 10.0).spaced(-0.01 * size);
    let cap = number.as_ref().map_or(0.0, |number| pen.width(number, digit) + 10.0);
    let words = free.text.as_ref().map_or(0.0, |text| pen.width(text, set));
    if cap + words == 0.0 {
        return;
    }
    let between = if cap > 0.0 && words > 0.0 { 5.0 } else { 0.0 };
    let wide = 10.0 + cap + between + words;
    // Before the first hour the now flag waits in the corner.
    let from = if free.after_flag { free.x + 72 } else { free.x } as f32;
    let x = LEFT + from + (((free.x + free.w) as f32 - from - wide) / 2.0).max(0.0);
    let y = bottom - 2.0 - tall;
    pen.fill(x, y, wide, tall, ink(4, 6, 10, 0.3));
    if let Some(number) = &number {
        pen.inner_line(x + 5.0, y + (tall - 14.0) / 2.0, cap, 14.0, 1.0, ink(215, 225, 236, 0.42));
        pen.text(x + 10.0, y + tall / 2.0 + 3.0, number, digit, Color32::from_rgb(223, 231, 239));
    }
    if let Some(text) = &free.text {
        pen.glass(x + 5.0 + cap + between, y + tall - if at_rest { 4.0 } else { 3.0 }, text, set, READOUT, halo);
    }
}

/// The block in hand: a column down the row, its times on the scale, the bar,
/// the distance to what is before and after it, and a plate that says what it
/// is.
fn held(pen: &Pen, held: &Held, top: f32, h: f32, scale: f32, hours: f32) {
    let c = if held.typed { GO } else if held.late { TOO_LATE } else { HAND };
    let (x, w) = (LEFT + held.x as f32, held.w as f32);
    pen.fill(x, top, w, h, of(c, 0.15));
    pen.fill(x, top, 2.0, h, of(c, 1.0));
    pen.fill(x + w - 2.0, top, 2.0, h, of(c, 1.0));
    let Some(words) = &held.words else {
        pen.fill(x, top + (h / 2.0 - 5.0).max(2.0), w, 10.0, of(c, 1.0));
        return;
    };
    let small = set(WORD_SEMI, 11.0);
    let [start, end] = &words.times;
    let wide = pen.width(start, small) + 10.0;
    pen.fill(x - wide, scale, wide, 15.0, of(c, 1.0));
    pen.text(x - wide + 5.0, scale + 12.0, start, small, PRINT);
    pen.fill(x + w, scale, pen.width(end, small) + 10.0, 15.0, of(c, 1.0));
    pen.text(x + w + 5.0, scale + 12.0, end, small, PRINT);

    let bar = top + h - 78.0;
    pen.soften();
    for (from, long, text) in &words.around {
        let (from, long, y) = (LEFT + *from as f32, *long as f32, bar + 5.0);
        pen.fill(from, y, 2.0, 11.0, WHITE);
        pen.fill(from + long - 2.0, y, 2.0, 11.0, WHITE);
        pen.fill(from + 2.0, y + 4.0, long - 4.0, 1.0, WHITE);
        let set = set(MONO, 11.0).spaced(-0.11);
        let wide = pen.width(text, set) + 8.0;
        let middle = from + (long - wide) / 2.0;
        pen.fill(middle, y - 1.0, wide, 14.0, ink(7, 11, 13, 0.95));
        pen.glass(middle + 4.0, y + 10.0, text, set, WHITE, Halo::Screen);
    }
    pen.soften();
    pen.glow(x, bar + 2.0, w, 21.0, 4.0, ink(0, 0, 0, 0.6));
    pen.glow(x, bar, w, 21.0, 7.0, of(c, 0.6));
    pen.round(x, bar, w, 21.0, 4, of(c, 1.0));

    let (plain, count) = (super::words(11.0), strong(12.0));
    let detail: f32 = words.detail.iter().map(|(text, strong)| pen.width(text, if *strong { count } else { plain })).sum();
    let wide = detail.max(pen.width(&words.name, count)) + 18.0;
    // Near the end of the hours it hangs from the block's end.
    let left = if held.x as f32 > hours - 330.0 { x + w - wide } else { x };
    let y = bar + 25.0;
    pen.fill(left, y, wide, 39.0, ink(7, 11, 13, 0.95));
    pen.inner_line(left, y, wide, 39.0, 1.0, of(c, 1.0));
    pen.text(left + 9.0, y + 16.0, &words.name, count, of(c, 1.0));
    let mut at = left + 9.0;
    for (text, strong) in &words.detail {
        at = if *strong { pen.text(at, y + 31.0, text, count, of(c, 1.0)) } else { pen.text(at, y + 31.0, text, plain, TEXT) };
    }
}

/// What is typed and has no length: a deadline at its minute, or an all-day
/// event.
fn typed(pen: &Pen, typed: &Typed, top: f32) {
    let (name, more) = (strong(12.0), super::words(11.0));
    let wide = pen.width(&typed.name, name) + pen.width(&typed.more, more) + 18.0;
    let x = LEFT + typed.x as f32 - if typed.ends { wide } else { 0.0 };
    let y = top + typed.y as f32;
    pen.fill(x, y, wide, 24.0, ink(7, 11, 13, 0.95));
    pen.inner_line(x, y, wide, 24.0, 1.0, of(GO, 1.0));
    let end = pen.text(x + 9.0, y + 16.0, &typed.name, name, of(GO, 1.0));
    pen.text(end, y + 16.0, &typed.more, more, TEXT);
}

/// The item the cursor is on: an inverted plate with an amber ring.
fn picked(pen: &Pen, bar: &Bar, calendars: &[Calendar], top: f32) {
    let (first, second) = name_types(bar);
    let (wide, most) = name_wide(pen, bar);
    let (x, y, h) = (LEFT + bar.name_x as f32, top + bar.name_y as f32, bar.name_h as f32);
    pen.soften();
    pen.glow(x, y, wide, h, 6.0, ink(255, 178, 56, 0.55));
    let boxes = [Some((x, y, wide, h)), matches!(bar.tag, Tag::Severity(_)).then_some((LEFT + bar.x as f32, top + bar.y as f32, bar.w as f32, bar.h as f32))];
    for (x, y, w, h) in boxes.into_iter().flatten() {
        pen.ring(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 2.0, AMBER);
        pen.ring(x, y, w, h, 2.0, PAPER);
    }
    if let Some((x, y, w, h)) = boxes[1] {
        pen.fill(x, y, w, h, PAPER);
        pen.fill(x, y, w.min(4.0), h, SPINE);
    }
    pen.fill(x, y, wide, h, PAPER);
    let (large, two) = (bar.size == 15.0, bar.second.is_some());
    let sink = if bar.size == 13.0 { 1.5 } else { 0.0 };
    match bar.tag {
        Tag::Calendar(at) => calendar_tag(pen, calendars, x + 2.0, y + sink, at, large, two, PRINT),
        Tag::Severity(level) => {
            let (side, y) = (if large { 16.0 } else { 13.0 }, y + sink + if large || two { 1.0 } else { 0.0 });
            pen.inner_line(x + 2.0, y, side, side, 1.0, PRINT);
            let (size, wide, down) = if side > 13.0 { (11.0, 6.6, 12.0) } else { (10.0, 6.0, 10.0) };
            match level {
                Some(level) => drop(pen.text(x + 2.0 + (side - wide) / 2.0, y + down, &level.to_string(), set(MONO_SEMI, size), PRINT)),
                None => pen.fill(x + 1.0 + side / 2.0, y + side / 2.0 - 1.0, 2.0, 2.0, PRINT),
            }
        }
    }
    let down = if large { 15.0 } else if two { 12.0 } else if bar.size == 13.0 { 13.0 } else { 11.0 };
    pen.cut(x + 2.0 + bar.tag.width(bar.size) as f32 + 5.0, y + down, most[0], &bar.name, first, PRINT, None);
    if let Some(detail) = &bar.second {
        pen.cut(x + 2.0, y + 26.0, most[1], detail, second, PRINT, None);
    }
}

/// Time that is spoken for: a fine hatch, never a bar.
fn zone(pen: &Pen, zone: &Zone, calendars: &[Calendar], top: f32, h: f32) {
    let (x, w) = (LEFT + zone.x as f32, zone.w as f32);
    let c = colour(calendars, zone.calendar);
    match zone.kind {
        ZoneKind::Unmarked => {}
        ZoneKind::Routine => {
            pen.hatch(x + 1.0, top, w - 1.0, h, 6.0, ink(190, 204, 218, 0.16), ink(190, 204, 218, 0.05));
            pen.fill(x, top, 1.0, h, ink(133, 170, 186, 0.4));
        }
        ZoneKind::Way => {
            pen.hatch(x + 1.0, top, w - 1.0, h, 7.0, of(c, 0.16), of(c, 0.05));
            pen.fill(x, top, 1.0, h, of(c, 0.5));
        }
        ZoneKind::Job => {
            pen.hatch(x + 2.0, top, w - 2.0, h, 6.0, of(c, 0.38), of(c, 0.15));
            pen.fill(x, top, w, 1.0, of(c, 0.7));
            pen.fill(x, top, 2.0, h, of(c, 0.92));
        }
    }
}

/// An all-day event: a tinted band across the row.
#[allow(clippy::too_many_arguments)]
fn band(pen: &Pen, band: &Band, calendars: &[Calendar], top: f32, wide: f32, past: bool, halo: Halo) {
    let (y, c) = (top + band.y as f32, colour(calendars, band.calendar));
    let faint = if past { pen.faded(0.82) } else { pen.clone() };
    faint.fill(LEFT, y, wide, 15.0, mixed(c, 0.13, [13, 18, 21], 0.4));
    faint.fill(LEFT, y, 3.0, 15.0, of(c, 1.0));
    tag(pen, calendars, LEFT + 8.0, y + 1.0, Tag::Calendar(band.calendar), false, false);
    pen.cut(LEFT + 27.0, y + 12.0, wide - CUT_BEFORE as f32 - 27.0, &band.text, super::words(11.0), TEXT, Some(halo));
}

/// A backdrop's outline, dashed and without filling.
fn outline(pen: &Pen, backdrop: &Backdrop, calendars: &[Calendar], top: f32) {
    let (x, y, w) = (LEFT + backdrop.x as f32, top + backdrop.y as f32, backdrop.w as f32);
    let line = of(colour(calendars, backdrop.calendar), 0.75);
    pen.dashes(x, y, w, false, line);
    pen.dashes(x, y + 14.0, w, false, line);
    pen.dashes(x + w - 1.0, y, 15.0, true, line);
    pen.fill(x, y, 4.0, 15.0, of(colour(calendars, backdrop.calendar), 1.0));
}

/// What a backdrop is called: beside the now line while it is on, so not under
/// the hours that are over.
fn words(pen: &Pen, backdrop: &Backdrop, calendars: &[Calendar], top: f32, hours: f32, halo: Halo) {
    let (x, y) = (LEFT + (backdrop.x + 4) as f32, top + backdrop.y as f32 + 1.0);
    let set = super::words(11.0);
    match backdrop.words {
        Some(on) => {
            let x = x + on as f32;
            let wide = pen.width(&backdrop.text, set);
            let room = LEFT + hours - x - 25.0;
            pen.fill(x, y, 21.0 + wide.min(room) + 4.0, 13.0, ink(4, 6, 10, 0.4));
            tag(pen, calendars, x + 2.0, y, Tag::Calendar(backdrop.calendar), false, false);
            pen.cut(x + 21.0, y + 11.0, if wide > room { room } else { f32::INFINITY }, &backdrop.text, set, TEXT, Some(halo));
        }
        None => {
            // A short one has its whole name, past its end; the row keeps room
            // for that. (The prototype cuts it.)
            let (whole, room) = (pen.width(&backdrop.text, set), hours - CUT_BEFORE as f32 - 28.0);
            let wide = whole.min(room);
            let x = x.min(LEFT + hours - 28.0 - wide).max(LEFT);
            if wide + 32.0 > backdrop.w as f32 {
                // Lines of the board are behind it there.
                pen.fill(x + 3.0, y, wide + 25.0, 13.0, ink(4, 6, 10, 0.4));
            }
            tag(pen, calendars, x + 5.0, y, Tag::Calendar(backdrop.calendar), false, false);
            pen.cut(x + 24.0, y + 11.0, if whole > room { room } else { f32::INFINITY }, &backdrop.text, set, DIM, Some(halo));
        }
    }
}

/// The light a bar gives off in its own colour; what is over gives none.
fn glow(pen: &Pen, bar: &Bar, calendars: &[Calendar], top: f32, day: i32) {
    let (x, y, w, h) = (LEFT + bar.x as f32, top + bar.y as f32, bar.w as f32, bar.h as f32);
    let (sigma, light) = match bar.state {
        State::Event => (2.5, of(colour(calendars, bar.calendar), 0.6)),
        // Most of a hatched bar is nearly clear, and gives as little light.
        State::Unsorted => (2.5, of(colour(calendars, bar.calendar), 0.25)),
        State::Planned | State::Done | State::Waiting => (2.5, ink(254, 255, 255, 0.5)),
        State::Running => (7.0, AMBER),
        State::Overlapped => (6.0, Color32::from_rgb(255, 93, 108)),
        State::Marked => (4.5, of(HAND, 0.55)),
        State::Cancelled | State::Proposed => return,
    };
    let light = if day < 0 && matches!(bar.state, State::Event | State::Unsorted) { light.gamma_multiply(0.82) } else { light };
    // The light falls from the bar and its dark outline together.
    pen.glow(x - 1.0, y - 1.0, w + 2.0, h + 2.0, sigma, light);
}

/// A bar of its exact length.
fn bar(pen: &Pen, bar: &Bar, calendars: &[Calendar], top: f32, day: i32) {
    let (x, y, w, h) = (LEFT + bar.x as f32, top + bar.y as f32, bar.w as f32, bar.h as f32);
    let c = colour(calendars, bar.calendar);
    let faint = if day < 0 && matches!(bar.state, State::Event | State::Unsorted) { pen.faded(0.82) } else { pen.clone() };
    let spine = |pen: &Pen| pen.fill(x, y, w.min(4.0), h, SPINE);
    match bar.state {
        State::Event => {
            faint.fill(x, y, w, h, of(c, 1.0));
            faint.round_line(x, y, w, h, 1.0, ink(2, 3, 6, 0.7));
        }
        State::Unsorted => {
            faint.hatch(x, y, w, h, 4.0, of(c, 1.0), of(c, 0.22));
            faint.round_line(x, y, w, h, 1.0, ink(2, 3, 6, 0.7));
        }
        State::Cancelled => pen.round_line(x, y, w, h, 1.0, ink(2, 3, 6, 0.7)),
        State::Planned | State::Running | State::Overlapped => {
            let (width, ring) = match bar.state {
                State::Running => (2.0, AMBER),
                State::Overlapped => (2.0, Color32::from_rgb(255, 93, 108)),
                _ => (1.0, Color32::from_rgb(11, 15, 17)),
            };
            pen.fill(x, y, w, h, PAPER);
            spine(pen);
            pen.round_line(x, y, w, h, width, ring);
            if bar.lit == Lit::Selected {
                // Outside its dark outline.
                pen.ring(x - width, y - width, w + 2.0 * width, h + 2.0 * width, 2.0, AMBER);
            }
        }
        State::Proposed => {
            pen.fill(x, y, w, h, of(HAND, 0.2));
            dashed_box(pen, x, y, w, h, AMBER);
        }
        State::Marked => {
            pen.fill(x, y, w, h, of(HAND, 0.38));
            pen.inner_line(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 2.0, AMBER);
        }
        State::Waiting => {
            pen.hatch(x, y, w, h, 4.0, AMBER, ink(10, 8, 4, 0.75));
            spine(pen);
            pen.round_line(x, y, w, h, 1.0, AMBER);
        }
        State::Done => {
            pen.ring(x, y, w, h, 1.0, ink(2, 3, 6, 0.6));
            pen.fill(x, y, w, h, ink(196, 208, 220, 0.32));
            pen.inner_line(x, y, w, h, 1.0, ink(196, 208, 220, 0.75));
            if day >= 0 {
                spine(pen);
            }
        }
    }
}

/// The line through what is cancelled.
const STRUCK: Color32 = Color32::from_rgb(255, 107, 127);

/// What a bar's name is set in, and the line under it.
pub fn name_types(bar: &Bar) -> (Type, Type) {
    (if bar.semibold() || bar.lit == Lit::Asked { strong(bar.size) } else { super::words(bar.size) }, set(WORD, 11.0))
}

/// How wide the plate behind its name is, and how wide its two lines may be: as
/// wide as they are, unless that is wider than the hours.
fn name_wide(pen: &Pen, bar: &Bar) -> (f32, [f32; 2]) {
    let (first, second) = name_types(bar);
    let needs = bar.plate_width(pen.width(&bar.name, first), bar.second.as_deref().map_or(0.0, |detail| pen.width(detail, second)));
    let most = bar.name_w as f32;
    if needs > most { (most, [most - bar.tag.width(bar.size) as f32 - 10.0, most - 5.0]) } else { (needs, [f32::INFINITY; 2]) }
}

/// A bar's whole name, on a plate just dark enough to read it on.
fn name(pen: &Pen, bar: &Bar, calendars: &[Calendar], top: f32, halo: Halo) {
    let (x, y) = (LEFT + bar.name_x as f32, top + bar.name_y as f32);
    let two = bar.second.is_some();
    let large = bar.size == 15.0;
    let colour = match bar.state {
        State::Cancelled => DIM,
        _ if bar.lit == Lit::Asked => AMBER,
        State::Event | State::Unsorted => TEXT,
        State::Done => DIM,
        State::Planned | State::Running | State::Marked => WHITE,
        State::Proposed => PROPOSED,
        State::Waiting => AMBER,
        State::Overlapped => Color32::from_rgb(255, 154, 164),
    };
    let (first, second) = name_types(bar);
    let (wide, most) = name_wide(pen, bar);
    if bar.lit == Lit::Found {
        found(pen, x, y, wide, bar.name_h as f32);
    }
    pen.fill(x, y, wide, bar.name_h as f32, ink(4, 6, 10, 0.34));
    // At 13 points a tag sits a point and a half lower than at 11.
    let sink = if bar.size == 13.0 { 1.5 } else { 0.0 };
    tag(pen, calendars, x + 2.0, y + sink, bar.tag, large, two);
    let words = x + 2.0 + bar.tag.width(bar.size) as f32 + 5.0;
    let down = if large { 15.0 } else if two { 12.0 } else if bar.size == 13.0 { 13.0 } else { 11.0 };
    let end = pen.cut(words, y + down, most[0], &bar.name, first, colour, Some(halo));
    let detail_end = bar.second.as_ref().map(|detail| pen.cut(x + 2.0, y + 26.0, most[1], detail, second, DIM, Some(halo)));
    if bar.state == State::Cancelled {
        let strike = |from: f32, to: f32, base: f32, size: f32| pen.fill(from, base - (0.36 * size + 0.5).round(), to - from, 1.0, STRUCK);
        strike(x + 2.0, x + bar.tag.width(bar.size) as f32, y + down, bar.size);
        strike(words, end, y + down, bar.size);
        if let Some(end) = detail_end {
            strike(x + 2.0, end, y + 26.0, 11.0);
        }
    }
}

/// The now line, and its flag.
fn now_line(pen: &Pen, now: &NowLine, top: f32, at_rest: bool) {
    let x = LEFT + now.x as f32 - 1.0;
    for (from, to) in &now.pieces {
        pen.glow(x, top + from, 2.0, to - from, 2.5, ink(255, 165, 40, 0.7));
        pen.glow(x, top + from, 2.0, to - from, 7.0, ink(255, 140, 20, 0.28));
    }
    for (from, to) in &now.pieces {
        pen.fill(x, top + from, 2.0, to - from, AMBER);
    }
    let Some((text, down, left)) = &now.flag else { return };
    let (size, tall, base) = if at_rest { (13.0, 17.0, 13.0) } else { (11.0, 14.0, 11.0) };
    let set = set(MONO, size);
    let wide = pen.width(text, set) + 8.0;
    let (x, y) = (if *left { x - 1.0 - wide } else if now.waits { x + 1.0 } else { x + 3.0 }, top + *down as f32);
    pen.glow(x, y, wide, tall, 4.0, ink(255, 150, 30, 0.35));
    pen.fill(x, y, wide, tall, ink(10, 8, 4, 0.72));
    pen.inner_line(x, y, wide, tall, 1.0, AMBER_LINE);
    pen.soften();
    pen.glass(x + 4.0, y + base, text, set, AMBER_TEXT, Halo::Flag);
}

/// A deadline's line at its exact minute, with a small triangle on top.
fn pin(pen: &Pen, pin: &Pin, top: f32) {
    let x = LEFT + pin.x as f32 - 1.0;
    let past = pin.urgency == Urgency::Past;
    let pen = &pen.faded((if past { 0.7 } else { 1.0 }) * if pin.lit == Lit::Faint { 0.2 } else { 1.0 });
    let c = urgent(pin.urgency);
    for (from, to) in &pin.pieces {
        if !past {
            pen.glow(x, top + from, 2.0, to - from, 3.5, of(c, 0.55));
        }
    }
    for (n, (from, to)) in pin.pieces.iter().enumerate() {
        pen.ring(x, top + from, 2.0, to - from, 1.0, ink(2, 4, 8, if past { 0.5 } else { 0.6 }));
        pen.fill(x, top + from, 2.0, to - from, of(c, 1.0));
        if n == 0 {
            pen.pointer(x + 1.0, top + from - 2.4, 12.0, 8.4, ink(2, 4, 8, 0.45));
            pen.pointer(x + 1.0, top + from - 1.0, 10.0, 7.0, of(c, 1.0));
        }
    }
}

/// A deadline's name: the one mark that is always solid.
fn plate(pen: &Pen, plate: &Plate, top: f32) {
    let pen = &if plate.lit == Lit::Faint { pen.faded(0.28) } else { pen.clone() };
    let (x, y, w, h) = (LEFT + plate.x as f32, top + plate.y as f32, plate.w as f32, plate.h as f32);
    let c = urgent(plate.urgency);
    const DARK: [u8; 3] = [4, 6, 10];
    let (ground, text) = match plate.urgency {
        Urgency::Far => (of(DARK, 0.9), Color32::from_rgb(244, 248, 252)),
        Urgency::Today => (mixed(c, 0.2, DARK, 0.92), Color32::from_rgb(244, 248, 252)),
        Urgency::LastHour | Urgency::Final | Urgency::Missed => (mixed(c, 0.34, DARK, 0.92), Color32::WHITE),
        Urgency::Past => (of(DARK, 0.82), Color32::from_rgb(170, 179, 190)),
    };
    match plate.lit {
        Lit::Selected => {
            pen.soften();
            pen.glow(x, y, w, h, 6.0, ink(255, 170, 50, 0.45));
            pen.ring(x, y, w, h, 2.0, AMBER);
        }
        Lit::Found => found(pen, x, y, w, h),
        _ => pen.ring(x, y, w, h, 1.0, ink(2, 4, 8, 0.6)),
    }
    pen.fill(x, y, w, h, ground);
    pen.fill(if plate.ends { x + w - 3.0 } else { x }, y, 3.0, h, of(c, 1.0));
    if plate.severity.is_none() {
        // Not a task yet: its far side is dashed.
        pen.dashes(if plate.ends { x } else { x + w - 1.0 }, y, h, true, Color32::from_rgb(159, 169, 177));
    }
    let set = strong(plate.size);
    let words = plate.text.replace("  ", " ");
    let side = if plate.size == 15.0 { 16.0 } else { 13.0 };
    let tag = if plate.severity.is_some() { side + 5.0 } else { 0.0 };
    let wide = pen.width(&words, set);
    // One wider than the hours is cut.
    let most = if wide > w - 15.0 - tag { w - 15.0 - tag } else { f32::INFINITY };
    let start = if plate.ends { x + w - 9.0 - wide.min(most) - tag } else { x + 9.0 };
    if let Some(level) = plate.severity {
        severity(pen, start, y + (h - side) / 2.0, side, level);
    }
    let down = match plate.size as i32 {
        15 => 17.0,
        11 => 12.0,
        _ => 14.0,
    };
    pen.cut(start + tag, y + down, most, &words, set, text, None);
}

/// What comes after the window's last hour, listed in the cap at its end.
#[allow(clippy::too_many_arguments)]
fn cap(pen: &Pen, row: &DayRow, calendars: &[Calendar], top: f32, h: f32, x: f32, w: f32, halo: Halo) {
    pen.fill(x, top, w, h, ink(5, 7, 9, 0.82));
    pen.fill(x, top, 1.0, h, ink(178, 191, 200, 0.2));
    pen.soften();
    let mut y = top + 4.0;
    for aside in &row.later {
        self::aside(pen, x + 5.0, y, w - 9.0, aside, calendars, halo);
        y += 15.0;
    }
}

/// A line for something outside the window.
fn aside(pen: &Pen, x: f32, y: f32, w: f32, aside: &Aside, calendars: &[Calendar], halo: Halo) {
    let w = if aside.more > 0 { and_more(pen, x + w, y, aside.more) - 4.0 - x } else { w };
    let c = colour(calendars, aside.calendar);
    pen.round(x, y, w, 13.0, 3, mixed(c, 0.26, [10, 14, 17], 0.9));
    let edge = pen.within(pen.rect(x, y, 3.0, 13.0));
    edge.round(x, y, w, 13.0, 3, of(c, 1.0));
    pen.cut(x + 8.0, y + 11.0, w - 13.0, &aside.text, super::words(11.0), TEXT, Some(halo));
}

/// "+2" in a box that ends at `right`: so many more there are. Returns where it
/// starts.
fn and_more(pen: &Pen, right: f32, y: f32, more: usize) -> f32 {
    let (text, set) = (format!("+{more}"), set(MONO_SEMI, 10.0));
    let x = right - pen.width(&text, set) - 6.0;
    pen.inner_line(x, y, right - x, 13.0, 1.0, ink(205, 216, 228, 0.42));
    pen.text(x + 3.0, y + 10.0, &text, set, DIM);
    x
}

// ---------------------------------------------------------------- the labels

/// How the kind of a day is written, in capitals in a box or as a word.
fn kind_type(boxed: bool) -> Type {
    if boxed { set(MONO_SEMI, 10.0).spaced(0.6) } else { set(WORD, 11.0) }
}

/// How wide it is, with its outline where it has one.
fn kind_wide(pen: &Pen, kind: DayType, boxed: bool) -> f32 {
    if boxed {
        return pen.width(&kind.long_name().to_uppercase(), kind_type(true)) + 12.0;
    }
    pen.width(&kind.name().to_lowercase(), kind_type(false)) + if kind == DayType::Office { 8.0 } else { 0.0 }
}

/// Where a large row's month and kind start, after its number.
fn beside_number(pen: &Pen, number: u32) -> f32 {
    13.0 + pen.width(&number.to_string(), set(MONO, 24.0).spaced(-0.96)) + 7.0
}

/// The day whose kind is written at a point of the stage, on its label or in
/// its cell: a press there changes it.
pub fn kind_at(pen: &Pen, board: &crate::console::Board, x: f32, y: f32) -> Option<i32> {
    let within = |left: f32, top: f32, wide: f32, tall: f32| (left..left + wide).contains(&x) && (top..top + tall).contains(&y);
    if let Some(row) = board.days.iter().find(|row| y >= (BOARD_TOP + row.y) as f32 && y < (BOARD_TOP + row.y + row.h) as f32) {
        let ((kind, _), top) = (row.label.kind?, (BOARD_TOP + row.y) as f32);
        let on = if row.mode == crate::console::Mode::Compact {
            within(56.0, top + 3.5, kind_wide(pen, kind, false), 13.0)
        } else {
            within(beside_number(pen, row.label.number), top + 20.0, kind_wide(pen, kind, true), 14.0)
        };
        return on.then_some(row.day);
    }
    let row = board.weeks.iter().find(|row| !row.short && y >= (BOARD_TOP + row.y) as f32 && y < (BOARD_TOP + row.y + 16) as f32)?;
    let (at, cell) = row.cells.iter().enumerate().find(|(at, _)| (cell_across(*at).0..cell_across(*at).0 + cell_across(*at).1).contains(&x))?;
    let (kind, _) = cell.kind?;
    within(cell_across(at).0 + 7.0 + pen.width(&cell.date, CELL_DATE) + 6.0, (BOARD_TOP + row.y) as f32 + 2.0, kind_wide(pen, kind, false), 13.0).then_some(cell.day)
}

/// The kind of a day on a large row: an outlined word, lit on an office day.
fn kind_box(pen: &Pen, x: f32, y: f32, (kind, switched): (DayType, bool), halo: Halo) {
    let (mut text, mut line, ground) = match kind {
        DayType::Office => (Color32::from_rgb(242, 247, 252), ink(226, 236, 248, 0.72), ink(226, 236, 248, 0.1)),
        DayType::Off => (Color32::from_rgb(232, 238, 245), ink(226, 236, 248, 0.5), ink(226, 236, 248, 0.05)),
        DayType::Remote | DayType::Free => (Color32::from_rgb(163, 178, 194), ink(205, 216, 228, 0.3), ink(5, 8, 12, 0.28)),
    };
    if switched {
        (text, line) = (Color32::WHITE, ink(236, 244, 252, 0.85));
    }
    let wide = kind_wide(pen, kind, true);
    pen.fill(x, y, wide, 14.0, ground);
    pen.inner_line(x, y, wide, 14.0, 1.0, line);
    pen.glass(x + 6.0, y + 10.0, &kind.long_name().to_uppercase(), kind_type(true), text, halo);
}

/// The same on a compact row and in a week's cell: a plain word, brighter with
/// `lit`, and only "office" outlined.
fn kind_word(pen: &Pen, x: f32, y: f32, baseline: f32, kind: DayType, lit: bool) {
    let name = kind.name().to_lowercase();
    if kind == DayType::Office {
        pen.inner_line(x, y, kind_wide(pen, kind, false), 13.0, 1.0, ink(226, 236, 248, 0.62));
        pen.glass(x + 4.0, baseline, &name, kind_type(false), Color32::from_rgb(244, 248, 252), Halo::Screen);
    } else {
        pen.glass(x, baseline, &name, kind_type(false), if lit { Color32::from_rgb(238, 244, 250) } else { DIM }, Halo::Screen);
    }
}

fn label(pen: &Pen, row: &DayRow, calendars: &[Calendar], top: f32, h: f32) {
    let label = &row.label;
    pen.fill(0.0, top, LEFT, h, if row.weekend { ink(28, 36, 42, 0.84) } else { ink(11, 13, 17, 0.54) });
    pen.fill(LEFT - 1.0, top, 1.0, h, ink(178, 191, 200, 0.2));
    if row.day == 0 {
        pen.fill(0.0, top, 7.0, h, AMBER);
    }
    let halo = if row.day == 0 { Halo::Primary } else { Halo::Screen };
    pen.soften();
    let (plain, bold) = (super::words(11.0), strong(11.0));
    if row.mode == crate::console::Mode::Compact {
        pen.glass(13.0, top + 15.0, &format!("{} {}", label.weekday, label.number), set(WORD_SEMI, 12.0), TEXT, halo);
        if let Some((kind, switched)) = label.kind {
            kind_word(pen, 56.0, top + 3.5, top + 14.5, kind, switched);
        }
        pen.glass_to(140.0, top + 14.0, &format!("{} free", label.free), set(WORD, 11.0), DIM, halo);
        let mut y = top + 17.0;
        if let Some((calendar, title, more)) = &label.all_day {
            tag(pen, calendars, 13.0, y + 0.5, Tag::Calendar(*calendar), false, false);
            let right = if *more > 0 { and_more(pen, 140.0, y + 0.5, *more) - 5.0 } else { 140.0 };
            pen.cut(32.0, y + 11.5, right - 32.0, title, plain, TEXT, Some(halo));
            y += 14.0;
        }
        for before in &label.before {
            aside(pen, 13.0, y + 1.0, 127.0, before, calendars, halo);
            y += 15.0;
        }
        return;
    }

    let x = beside_number(pen, label.number);
    pen.text(13.0, top + 27.5, &label.number.to_string(), set(MONO, 24.0).spaced(-0.96), if row.weekend { Color32::from_rgb(206, 220, 230) } else { WHITE });
    pen.glass(x, top + 16.0, &format!("{} · {}", label.weekday, label.month).to_uppercase(), bold.spaced(0.88), Color32::from_rgb(205, 213, 220), halo);
    if let (Some(ago), Some(worked)) = (&label.ago, &label.worked) {
        let set = set(MONO_SEMI, 10.0).spaced(0.6);
        let text = ago.to_uppercase();
        pen.inner_line(x, top + 20.0, pen.width(&text, set) + 8.0, 14.0, 1.0, ink(215, 225, 236, 0.34));
        pen.text(x + 4.0, top + 30.0, &text, set, Color32::from_rgb(205, 214, 223));
        let end = pen.glass(13.0, top + 46.0, worked, bold, TEXT, halo);
        pen.glass(end, top + 46.0, " worked", plain, TEXT, halo);
        pen.glass(13.0, top + 59.0, &format!("{} · read only", label.items), plain, DIM, halo);
        return;
    }
    if let Some(kind) = label.kind {
        kind_box(pen, x, top + 20.0, kind, halo);
    }
    meter(pen, label, top + 37.0);
    let line = top + 56.0;
    let mut end = pen.glass(13.0, line, &label.planned, bold, TEXT, halo);
    if let Some(share) = &label.share {
        end = pen.glass(end, line, " of ", plain, TEXT, halo);
        end = pen.glass(end, line, share, bold, AMBER, halo);
    }
    end = pen.glass(end, line, " planned", plain, TEXT, halo);
    if label.over_limit {
        pen.glass(end, line, " · over limit", plain, LATE, halo);
    }
    let line = if let Some(proposed) = &label.proposed {
        pen.glass(13.0, line + 13.0, &format!("+{proposed} proposed"), bold, AMBER, halo);
        line + 13.0
    } else {
        line
    };
    let ink = if label.tight { LATE } else { TEXT };
    let end = pen.glass(13.0, line + 13.0, &label.free, bold, ink, halo);
    let end = pen.glass(end, line + 13.0, " free ", plain, ink, halo);
    pen.glass(end, line + 13.0, &format!("· {}", label.items), plain, DIM, halo);
    for (n, before) in label.before.iter().enumerate() {
        aside(pen, 13.0, line + 17.0 + 15.0 * n as f32, 128.0, before, calendars, halo);
    }
}

/// How the rest of the day is spent: taken, planned, still to plan.
fn meter(pen: &Pen, label: &Label, y: f32) {
    const WIDTH: f32 = 128.0;
    pen.fill(13.0, y, WIDTH, 4.0, ink(178, 191, 200, 0.12));
    let mut x = 13.0;
    for (part, colour) in label.meter.into_iter().zip([Color32::from_rgb(99, 109, 117), PAPER, ink(255, 178, 56, 0.42)]) {
        let wide = (part * WIDTH).min(13.0 + WIDTH - x);
        pen.fill(x, y, wide, 4.0, colour);
        x += wide;
    }
}

// ---------------------------------------------------------------- the weeks

/// A week's row: its label, and a cell for each day. `strength` as for a day.
pub fn week(pen: &Pen, row: &WeekRow, calendars: &[Calendar], strength: f32) {
    let (top, h) = ((BOARD_TOP + row.y) as f32, row.h as f32 - SEAM);
    pen.fill(0.0, top + h, WIDE, SEAM, ink(6, 8, 10, 0.46));
    let full = &pen.within(pen.rect(0.0, top - 1.0, WIDE, h + 2.0));
    let pen = &full.within(full.rect(0.0, top, WIDE, h)).faded(strength);
    let strong_for = |cell: &Cell| if cell.frame == CellFrame::Selected { full } else { pen };
    pen.fill(0.0, top, LEFT, h, ink(11, 13, 17, 0.54));
    pen.inner_line(0.0, top, LEFT, h, 1.0, ink(178, 191, 200, 0.1));
    // One that is framed lies over its neighbours' edges.
    let framed = |cell: &Cell| matches!(cell.frame, CellFrame::Selected | CellFrame::Hand);
    for over in [false, true] {
        for (at, cell) in row.cells.iter().enumerate().filter(|(_, cell)| framed(cell) == over) {
            cell_ground(strong_for(cell), row, at, cell, calendars, top);
        }
    }
    pen.soften();
    let halo = Halo::Screen;
    let plain = super::words(11.0);
    let end = pen.glass(14.0, top + 18.0, &format!("W{}", row.number), set(LEGEND, 13.0).spaced(2.08), Color32::from_rgb(184, 203, 224), halo);
    pen.glass(end + 2.2, top + 18.0, &row.dates, plain, DIM, halo);
    if let Some(load) = &row.load {
        if load.needs == 0 {
            pen.glass(14.0, top + 32.0, &format!("{} capacity", rough(load.capacity)), plain, DIM, halo);
        } else {
            let end = pen.glass(14.0, top + 32.0, &rough(load.needs), set(MONO, 11.0).spaced(-0.11), if load.full { LATE } else { TEXT }, halo);
            let end = pen.glass(end, top + 32.0, &format!(" of {}", rough(load.capacity)), plain, if load.full { LATE } else { TEXT }, halo);
            let part = |minutes: i32| if load.capacity > 0 { (minutes as f32 / load.capacity as f32).min(1.0) } else { 0.0 };
            segments(pen, end + 7.0, top + 26.0, 54.0, 5.0, &[(part(load.placed), PAPER), (part(load.pace), ink(190, 204, 218, 0.3))], ink(178, 191, 200, 0.1));
        }
    } else if row.past_load {
        pen.glass(14.0, top + 32.0, "past the load horizon", plain, DIM, halo);
    }
    if !row.short {
        let end = pen.glass(14.0, top + 46.0, &if row.stars > 0 { format!("{} · {} ", row.items, row.stars) } else { row.items.clone() }, plain, DIM, halo);
        if row.stars > 0 {
            pen.glass(end, top + 45.5, "★", set(WORD, 10.0), DIM, halo);
        }
    }
    for (at, cell) in row.cells.iter().enumerate() {
        cell_words(strong_for(cell), row, at, cell, top);
    }
}

/// A bar in lit segments, four points on and two off, from its left edge.
pub fn segments(pen: &Pen, x: f32, y: f32, w: f32, h: f32, parts: &[(f32, Color32)], ground: Color32) {
    let mut from = 0.0;
    while from < w {
        let to = (from + 4.0).min(w);
        pen.fill(x + from, y, to - from, h, ground);
        let mut start = 0.0;
        for (part, colour) in parts {
            let end = start + part * w;
            let (a, b) = (from.max(start), to.min(end));
            if b > a {
                pen.fill(x + a, y, b - a, h, *colour);
            }
            start = end;
        }
        from += 6.0;
    }
}

/// Where the cell of the `at`th day starts, and how wide it is.
pub fn cell_across(at: usize) -> (f32, f32) {
    (LEFT + CELL * at as f32 + 2.0, CELL - 3.0)
}

fn cell_ground(pen: &Pen, row: &WeekRow, at: usize, cell: &Cell, calendars: &[Calendar], top: f32) {
    let ((x, w), h) = (cell_across(at), row.h as f32 - 4.0);
    let framed = matches!(cell.frame, CellFrame::Selected | CellFrame::Hand);
    if framed {
        pen.ring(x, top, w, h, 1.0, AMBER);
    } else {
        pen.ring(x, top, w, h, 2.0, ink(6, 8, 10, 0.46));
    }
    pen.fill(
        x,
        top,
        w,
        h,
        match (cell.weekend, cell.empty) {
            (false, false) => ink(26, 33, 39, 0.52),
            (false, true) => ink(26, 33, 39, 0.24),
            (true, false) => ink(30, 39, 45, 0.52),
            (true, true) => ink(30, 39, 45, 0.26),
        },
    );
    match cell.frame {
        CellFrame::Selected | CellFrame::Hand => pen.inner_line(x, top, w, h, 1.0, AMBER),
        CellFrame::Preview => dashed_box(pen, x, top, w, h, of(HAND, 0.75)),
        CellFrame::Plain => pen.inner_line(x, top, w, h, 1.0, of(HOUR, 0.2)),
    }
    // When things are.
    let (left, wide, y) = (x + 1.0, w - 2.0, top + h - 5.0);
    pen.fill(left, y, wide, 4.0, ink(178, 191, 200, 0.08));
    for Piece { from, to, kind } in &cell.strip {
        let (from, to) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
        let (w, colour) = match kind {
            PieceKind::Event(calendar) => ((to - from) * wide, of(colour(calendars, *calendar), 1.0)),
            PieceKind::Job(calendar) => ((to - from) * wide, of(colour(calendars, *calendar), 0.36)),
            PieceKind::Block => ((to - from) * wide, PAPER),
            PieceKind::Proposed => ((to - from) * wide, of(HAND, 0.9)),
            PieceKind::Due(Urgency::Far) => (2.0, Color32::from_rgb(159, 169, 177)),
            PieceKind::Due(urgency) => (2.0, of(urgent(*urgency), 1.0)),
        };
        pen.fill(left + from * wide, y, w, 4.0, colour);
    }
}

/// A cell's date.
const CELL_DATE: Type = set(WORD_SEMI, 11.0).spaced(0.11);

fn cell_words(pen: &Pen, row: &WeekRow, at: usize, cell: &Cell, top: f32) {
    let ((x, w), halo) = (cell_across(at), Halo::Screen);
    let (x, wide) = (x + 7.0, w - 14.0);
    let date = CELL_DATE;
    const DATE: Color32 = Color32::from_rgb(238, 243, 248);
    let mut y = top + 13.0;
    if !row.short {
        let end = pen.glass(x, y, &cell.date, date, DATE, halo);
        if let Some((kind, _)) = cell.kind {
            kind_word(pen, end + 6.0, top + 2.0, y, kind, false);
        }
        if let Some(free) = &cell.free {
            pen.glass_to(x + wide, y, free, set(WORD, 11.0), DIM, halo);
        }
        y += 13.0;
    }
    let whole = pen;
    for line in &cell.lines {
        let pen = &if line.lit == Lit::Faint { whole.faded(0.4) } else { whole.clone() };
        let (words, colour, halo) = match line.kind {
            _ if line.lit == Lit::Selected => (strong(11.0), AMBER, halo),
            _ if line.lit == Lit::Found => (strong(11.0), of(GO, 1.0), halo),
            LineKind::Star => (strong(11.0), WHITE, Halo::Star),
            LineKind::Plain => (super::words(11.0), TEXT, halo),
            LineKind::Dim => (super::words(11.0), DIM, halo),
            LineKind::Proposed => (super::words(11.0), PROPOSED, halo),
            LineKind::Marked => (strong(11.0), WHITE, halo),
        };
        let mut from = x;
        if let Some(text) = &line.date {
            let colour = if line.lit == Lit::Selected || matches!(line.kind, LineKind::Proposed | LineKind::Marked) { colour } else { DATE };
            from = pen.glass(x, y, text, Type { even: true, ..date }, colour, halo) + pen.width(" ", set(WORD, 11.0));
        }
        pen.cut(from, y, x + wide - from, &line.text, words, colour, Some(halo));
        y += 13.0;
    }
}

/// The hours on a board window's strip, and "22+" over the cap.
pub fn strip_hours(pen: &Pen, y: f32, scale: &Scale, lit: bool, cap: bool) {
    let colour = if lit { super::ETCHED_LIT } else { super::SCALE };
    for hour in scale.hours() {
        super::mark(pen, LEFT + scale.x(hour * 60) as f32, y, &format!("{hour:02}"), HOURS, 5.0, colour);
    }
    if cap && scale.cap > 0 {
        let small: Type = set(WORD_SEMI, 10.0).spaced(0.8);
        super::mark(pen, LEFT + scale.width as f32, y - 1.0, &format!("{:02}+", scale.to / 60), small, 7.0, colour);
    }
}

/// The weekdays on the far weeks' strip.
pub fn strip_weekdays(pen: &Pen, y: f32, lit: bool) {
    let colour = if lit { super::ETCHED_LIT } else { super::SCALE };
    for (at, day) in crate::console::WEEKDAYS.iter().enumerate() {
        super::mark(pen, LEFT + CELL * at as f32, y, &day.to_uppercase(), super::WEEKDAYS, 9.0, colour);
    }
}

/// Words on a strip in place of its scale.
pub fn strip_note(pen: &Pen, y: f32, text: &str, lit: bool) {
    super::mark(pen, LEFT, y, &text.to_uppercase(), super::WEEKDAYS, 9.0, if lit { super::ETCHED_LIT } else { super::SCALE });
}

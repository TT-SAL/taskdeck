//! What of the board is under the pointer (CONSOLE, DOCUMENTATION.md §14.19),
//! read off the places everything was given. Points are the stage's own.

use super::desk::{End, Hit, Under};
use super::{BOARD_TOP, Board, CELL, Item, LABEL, Mode, Scale, TIME, cap_line};
use crate::plan::EventId;

/// The side column starts here.
pub const SIDE: f32 = 1458.0;

/// How wide a bar's end is to the pointer, at most; a short bar keeps some of
/// itself to be moved by.
const GRAB: f32 = 9.0;

const LEFT: f32 = LABEL as f32;
const RIGHT: f32 = (LABEL + TIME) as f32;

/// The day whose row or cell is at a point, and whether that is its hours.
pub fn under(board: &Board, scale: &Scale, x: f32, y: f32) -> Under {
    if x >= SIDE {
        return Under::Side;
    }
    let down = y - BOARD_TOP as f32;
    if x < LEFT {
        return Under::Elsewhere;
    }
    let row = board.days.iter().find(|row| down >= row.y as f32 && down < (row.y + row.h + 3) as f32);
    if let Some(row) = row {
        return if x < LEFT + scale.width as f32 { Under::Row { day: row.day, compact: row.mode == Mode::Compact } } else { Under::Elsewhere };
    }
    let week = board.weeks.iter().find(|week| down >= week.y as f32 && down < (week.y + week.h) as f32);
    match week {
        Some(week) if x < RIGHT => week.cells.get(((x - LEFT) / CELL) as usize).map_or(Under::Elsewhere, |cell| Under::Cell { day: cell.day }),
        _ => Under::Elsewhere,
    }
}

/// What is at a point of the board: a bar with its name, above everything
/// else, then what stands over the lanes, then the day itself.
pub fn hit(board: &Board, scale: &Scale, x: f32, y: f32) -> Option<Hit> {
    let (across, down) = (x - LEFT, y - BOARD_TOP as f32);
    if !(0.0..RIGHT).contains(&x) {
        return None;
    }
    if let Some(week) = board.weeks.iter().find(|week| down >= week.y as f32 && down < (week.y + week.h) as f32) {
        // The week's own label stands for its first day.
        let cell = if across < 0.0 { week.cells.first() } else { week.cells.get((across / CELL) as usize) };
        return cell.map(|cell| Hit::Day(cell.day));
    }
    let row = board.days.iter().find(|row| down >= row.y as f32 && down < (row.y + row.h + 3) as f32)?;
    let down = down - row.y as f32;
    let compact = row.mode == Mode::Compact;
    if across < 0.0 || across >= scale.width as f32 {
        // An event outside the window is a line on the label or in the cap.
        let on = |top: i32| (top as f32..(top + 13) as f32).contains(&down);
        let listed = if across < 0.0 {
            // An earlier day's label shows none of them.
            row.label.before.iter().enumerate().find(|(n, _)| row.day >= 0 && on(row.label.line(compact, *n)))
        } else {
            row.later.iter().enumerate().find(|(n, _)| on(cap_line(*n)))
        };
        return Some(listed.and_then(|(_, aside)| aside.id).map_or(Hit::Day(row.day), |id| Hit::Listed { id, day: row.day, compact }));
    }
    let minute = scale.minute(across);
    let inside = |x: i32, y: i32, w: i32, h: i32| (x as f32..(x + w) as f32).contains(&across) && (y as f32..(y + h) as f32).contains(&down);
    for bar in row.bars.iter().rev() {
        let (left, right) = (bar.x.min(bar.name_x), (bar.x + bar.w).max(bar.name_x + bar.name_w));
        if !inside(left, bar.y - 1, right - left, bar.name_y + bar.name_h - bar.y + 1) {
            continue;
        }
        return Some(match bar.item {
            Item::Event(id) => Hit::Event { id, day: row.day, minute, compact },
            Item::Proposed(at) => Hit::Proposed(at),
            Item::Block(id) => {
                // The ends reach a little past the bar, up and down.
                let on_bar = inside(bar.x, bar.y - 5, bar.w, bar.h + 10);
                let grab = GRAB.min(bar.w as f32 / 3.0);
                let end = if !on_bar {
                    None
                } else if across < bar.x as f32 + grab {
                    Some(End::Start)
                } else if across >= (bar.x + bar.w) as f32 - grab {
                    Some(End::End)
                } else {
                    None
                };
                Hit::Block { id, minute, end }
            }
        });
    }
    if let Some(band) = row.bands.iter().find(|band| inside(0, band.y, scale.width, 15)) {
        return Some(Hit::Event { id: band.id, day: row.day, minute, compact });
    }
    let on = |backdrop: &&super::Backdrop| inside(backdrop.reach.0, backdrop.y, backdrop.reach.1 - backdrop.reach.0, 15);
    if let Some(backdrop) = row.backdrops.iter().find(on) {
        return Some(Hit::Event { id: backdrop.id, day: row.day, minute, compact });
    }
    if row.plates.iter().any(|plate| inside(plate.x, plate.y, plate.w, plate.h)) {
        // A deadline lies over the hours: a click on it plans nothing there.
        return Some(Hit::Open { day: row.day, minute, compact, free: None });
    }
    let free = row.free.iter().find(|free| (free.x as f32..(free.x + free.w) as f32).contains(&across)).map(|free| (row.day, free.span));
    Some(Hit::Open { day: row.day, minute, compact, free })
}

/// The routine, or the piece of the job's day, that is at a point of a day's
/// hours: time that is spoken for lies under everything else.
pub fn zone(board: &Board, x: f32, y: f32) -> Option<EventId> {
    let (across, down) = (x - LEFT, y - BOARD_TOP as f32);
    let row = board.days.iter().find(|row| down >= row.y as f32 && down < (row.y + row.h) as f32)?;
    row.zones.iter().rev().find(|zone| (zone.x as f32..(zone.x + zone.w) as f32).contains(&across)).map(|zone| zone.id)
}

#[cfg(test)]
mod tests {
    use super::super::demo::Demo;
    use super::super::desk::Acting;
    use super::super::{Input, Parts, View, board};
    use super::*;

    /// The other button finds a routine under the open hours.
    #[test]
    fn a_zone_is_found_under_the_hours() {
        let demo = Demo::read(None, (480, 1440));
        let measure = |text: &str, size: f32, _: bool| text.chars().count() as f32 * size * 0.45;
        let (view, acting) = (View { front: Some(2), ..View::default() }, Acting::default());
        let input = Input { plan: &demo.plan, view, parts: Parts { kinds: true, quiet: true, follow_up: true }, load: None, weather: [&[], &[]], measure: &measure, acting: &acting };
        let board = board(&input);
        let row = board.days.iter().find(|row| row.day == 2).unwrap();
        assert!(!row.zones.is_empty());
        for shown in &row.zones {
            let (x, y) = (LEFT + shown.x as f32 + shown.w as f32 / 2.0, (BOARD_TOP + row.y + row.h - 6) as f32);
            assert_eq!(zone(&board, x, y), Some(shown.id));
        }
        assert_eq!(zone(&board, LEFT + 700.0, 20.0), None);
    }

    /// Whatever is drawn is what the pointer finds there, on every row of the
    /// demo board with each of the first days in front.
    #[test]
    fn what_is_drawn_is_what_is_hit() {
        let demo = Demo::read(None, (480, 1440));
        let scale = Scale::new((480, 1440));
        let measure = |text: &str, size: f32, _: bool| text.chars().count() as f32 * size * 0.45;
        let (mut blocks, mut events, mut days) = (0, 0, 0);
        for front in [None, Some(0), Some(1), Some(3), Some(12)] {
            let view = View { front, ..View::default() };
            let input = Input { plan: &demo.plan, view, parts: Parts { kinds: true, quiet: true, follow_up: true }, load: None, weather: [&[], &[]], measure: &measure, acting: &Acting::default() };
            let board = board(&input);
            let at = |x: i32, y: i32| ((LABEL + x) as f32 + 0.5, (BOARD_TOP + y) as f32 + 0.5);
            for row in &board.days {
                for bar in &row.bars {
                    let (x, y) = at(bar.name_x + bar.name_w / 2, row.y + bar.name_y + bar.name_h / 2);
                    match (bar.item, hit(&board, &scale, x, y)) {
                        (Item::Block(id), Some(Hit::Block { id: found, end: None, .. })) if id == found => blocks += 1,
                        (Item::Event(id), Some(Hit::Event { id: found, day, .. })) if id == found && day == row.day => events += 1,
                        (item, found) => panic!("{item:?} on day {}: {found:?}", row.day),
                    }
                    if let Item::Block(_) = bar.item {
                        let (x, y) = at(bar.x + bar.w - 1, row.y + bar.y + 1);
                        assert!(matches!(hit(&board, &scale, x, y), Some(Hit::Block { end: Some(End::End), .. })), "its end");
                    }
                }
                let (x, y) = (20.0, (BOARD_TOP + row.y) as f32 + 5.0);
                assert_eq!(hit(&board, &scale, x, y), Some(Hit::Day(row.day)));
                assert_eq!(under(&board, &scale, 700.0, y), Under::Row { day: row.day, compact: row.mode == Mode::Compact });
            }
            for week in &board.weeks {
                for (n, cell) in week.cells.iter().enumerate() {
                    let (x, y) = (LEFT + CELL * n as f32 + 90.0, (BOARD_TOP + week.y) as f32 + 4.0);
                    assert_eq!(hit(&board, &scale, x, y), Some(Hit::Day(cell.day)));
                    assert_eq!(under(&board, &scale, x, y), Under::Cell { day: cell.day });
                    days += 1;
                }
            }
        }
        assert!(blocks >= 20 && events > 60 && days == 175, "{blocks} blocks, {events} events, {days} cells");
        let empty = Board { windows: vec![], days: vec![], weeks: vec![] };
        assert_eq!((hit(&empty, &scale, 700.0, 300.0), under(&empty, &scale, 1500.0, 300.0)), (None, Under::Side));
    }
}

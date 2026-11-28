//! The desktop's headless flows (stage `desktop`): each major flow driven
//! through `task_deck::deck`, the module the screens call, so the test runs
//! the code paths the window runs. Built only with the feature `test-trust`
//! (the test key store beside the data folder, `device.md` §12.6).
//!
//! This file starts with the `edit` flow in local-only mode (plan §6.9 task
//! 1); `create`, `pair` and `revoke` against the standby relay join it.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, TimeZone};
use task_deck::archive::Outcome;
use task_deck::board::{Board, Command};
use task_deck::deck::{self, Deck};

/// The made-up board every flow starts from, read from the path and never
/// edited (`fixtures/boards/small/`).
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/boards/small")
}

/// A copy of the fixture in a fresh temporary folder named as the app names
/// its data folder; the test key store goes beside it.
fn copy_of_fixture(root: &Path) -> PathBuf {
    let data = root.join("taskdeck_data");
    std::fs::create_dir_all(&data).expect("create the data folder");
    for entry in std::fs::read_dir(fixture()).expect("read the fixture") {
        let entry = entry.expect("a fixture entry");
        std::fs::copy(entry.path(), data.join(entry.file_name())).expect("copy a fixture file");
    }
    data
}

fn open(data: &Path) -> Deck {
    let (deck, messages) = Deck::open(deck::options(data));
    assert!(deck.device().is_some(), "the folder opens: {messages:?}");
    deck
}

fn apply(deck: &mut Deck, command: Command) -> task_deck::board::Reply {
    match deck.apply(command.clone()) {
        Ok(reply) => reply,
        Err(error) => panic!("{command:?} was refused: {} {}", error.status, error.message),
    }
}

/// What both readers of the folder must agree on, in a comparable shape.
#[derive(Debug, PartialEq)]
struct Picture {
    items: Vec<(u64, String, bool, Option<i64>, Vec<(i64, u32)>, Option<u32>)>,
    archive: Vec<(u64, i64, bool)>,
    notes: String,
    subscriptions: Vec<(u64, String, String, [u8; 4], bool)>,
}

fn picture(board: &Board) -> Picture {
    let mut items: Vec<_> = board
        .items
        .iter()
        .map(|a| {
            (
                a.id,
                a.name.clone(),
                a.is_event,
                a.deadline.map(|d| d.timestamp_millis()),
                a.sessions.iter().map(|s| (s.start.timestamp_millis(), s.minutes)).collect(),
                a.duration_minutes,
            )
        })
        .collect();
    items.sort();
    let mut archive: Vec<_> = board
        .archive
        .entries()
        .iter()
        .map(|r| (r.id, r.archived_at.timestamp_millis(), r.outcome == Outcome::Finished))
        .collect();
    archive.sort();
    let mut subscriptions: Vec<_> =
        board.subscriptions().iter().map(|s| (s.id, s.name.clone(), s.url.clone(), s.color, s.enabled)).collect();
    subscriptions.sort();
    Picture { items, archive, notes: board.notes.clone(), subscriptions }
}

/// The `edit` flow in local-only mode: the edits the screens make, through
/// `Deck`, then the folder read back by today's `Board::open` (the files are
/// still today's, DEV-LOCAL-003) and by a second `Deck::open` (the same
/// mirror).
#[test]
fn edit_in_local_only_mode() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let data = copy_of_fixture(root.path());
    let mut deck = open(&data);
    assert_eq!(deck.device().map(|d| d.mode()), Some(taskdeck_device::Mode::LocalOnly));
    let before = deck.items.len();

    let day = NaiveDate::from_ymd_opt(2026, 12, 3).expect("a day");
    let at = |h: u32, m: u32| Local.from_local_datetime(&day.and_hms_opt(h, m, 0).expect("a time")).single().expect("unambiguous");

    // New Task and New Event dialogs.
    let task = apply(
        &mut deck,
        Command::Add { name: "Headless task".into(), deadline: Some(at(17, 0)), importance: Some(2), is_event: false, time_importance: None },
    )
    .id
    .expect("an id for the task");
    let event = apply(
        &mut deck,
        Command::Add { name: "Headless event".into(), deadline: Some(at(9, 30)), importance: None, is_event: true, time_importance: None },
    )
    .id
    .expect("an id for the event");
    assert_eq!(deck.items.len(), before + 2);

    // The planner's title editor.
    apply(&mut deck, Command::Rename { id: task, name: "Headless task, renamed".into() });

    // Two blocks booked, the second moved by its session index.
    let first = apply(&mut deck, Command::AddBlock { id: task, day, start: 600, minutes: Some(60) });
    assert_eq!(first.session, Some(0));
    let second = apply(&mut deck, Command::AddBlock { id: task, day, start: 780, minutes: Some(30) });
    assert_eq!(second.session, Some(1));
    apply(&mut deck, Command::MoveBlock { id: task, session: Some(1), day, start: 900, minutes: 45 });
    let sessions: Vec<_> = deck.item(task).expect("the task").sessions.iter().map(|s| (s.start, s.minutes)).collect();
    assert_eq!(sessions, vec![(at(10, 0), 60), (at(15, 0), 45)]);
    // A session index past the end is today's "gone".
    let stale = deck.apply(Command::RemoveBlock { id: task, session: 5 });
    assert_eq!(stale.map_err(|e| e.status), Err(410));

    // The footer's due editor on an undated task.
    apply(&mut deck, Command::SetDeadline { id: 7, deadline: Some(at(12, 0)) });
    assert_eq!(deck.item(7).and_then(|a| a.deadline), Some(at(12, 0)));

    // Complete and delete: both leave the board for the archive.
    apply(&mut deck, Command::Complete { id: 1, at: None });
    apply(&mut deck, Command::Delete { id: 2, at: None });
    assert!(deck.item(1).is_none() && deck.item(2).is_none());
    let finished = deck.archive.entries().iter().find(|r| r.id == 1).expect("task 1 archived");
    assert_eq!(finished.outcome, Outcome::Finished);
    assert!(deck.archive.entries().iter().any(|r| r.id == 2 && r.outcome == Outcome::Dropped));

    // The archive window's restore.
    let row = deck.archive.entries().iter().find(|r| r.id == 24).expect("row 24 in the fixture").key();
    let restored = apply(&mut deck, Command::Restore { id: row.id, archived_at: row.archived_at }).id.expect("restored id");
    assert!(deck.item(restored).is_some());
    assert!(!deck.archive.entries().iter().any(|r| r.key() == row));

    // The CALENDARS settings section.
    let added = apply(
        &mut deck,
        Command::AddSubscription { name: "Headless calendar".into(), url: "https://example.invalid/headless.ics".into(), color: None },
    )
    .id
    .expect("a subscription id");
    apply(&mut deck, Command::RemoveSubscription { id: 32 });
    assert!(deck.subscriptions().iter().any(|s| s.id == added));
    assert!(!deck.subscriptions().iter().any(|s| s.id == 32));

    // The notepad edits a draft; losing focus saves it (device.md §17.6).
    deck.set_notes_draft("Headless notes.\nSecond line.".into()).expect("a draft");
    assert_eq!(deck.notes_text(), "Headless notes.\nSecond line.");
    assert!(deck.notes_unsaved());
    deck.flush_notes_draft().expect("the draft flushed");
    assert_eq!(deck.notes, "Headless notes.\nSecond line.");

    // The palette: a scheme of colorschemes.json chosen in Settings.
    let schemes: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.join("colorschemes.json")).expect("the schemes")).expect("json");
    let (scheme_id, colors) = scheme_other_than(&schemes, 100);
    deck.select_palette(scheme_id, Some(colors)).expect("the palette");
    assert_eq!(deck.palette(), Some(colors));

    // The home place, from the map picker.
    deck.set_home([51.5, -0.12]).expect("the home place");
    assert_eq!(deck.home(), Some([51.5, -0.12]));

    let mirrored = picture(deck.board());
    let palette = deck.palette();
    deck.shutdown().expect("a clean shutdown");

    // (a) Today's reader sees the edits: the files are still today's.
    let (mut legacy, problems) = Board::open(data.clone());
    assert!(problems.is_empty(), "{problems:?}");
    legacy.load_archive().expect("the archive reads");
    let read_back = picture(&legacy);
    assert_eq!(read_back, mirrored);
    let config = std::fs::read_to_string(data.join("userconfig.toml")).expect("the config");
    assert!(config.contains("coordinates = [51.5, -0.12]"), "{config}");
    assert!(config.contains(&format!("selected_colorscheme_id = {scheme_id}")), "{config}");
    assert!(config.contains("three_day_weather = false"), "every other line is kept: {config}");
    assert!(legacy.item(event).is_some_and(|a| a.is_event && a.deadline == Some(at(9, 30))));

    // (b) Reopened through the module: the same mirror.
    let mut again = open(&data);
    assert_eq!(picture(again.board()), mirrored);
    assert_eq!(again.palette(), palette);
    assert_eq!(again.home(), Some([51.5, -0.12]));
    assert_eq!(again.notes_text(), "Headless notes.\nSecond line.");
    again.shutdown().expect("a clean shutdown");
    // Nothing of the test key store is written inside the data folder.
    assert!(!data.join("taskdeck_data.testkeys").exists());
}

/// A scheme of `colorschemes.json` other than `not`, with its six colours.
fn scheme_other_than(schemes: &serde_json::Value, not: u32) -> (u32, [[u8; 4]; 6]) {
    let map = schemes.as_object().expect("an object of schemes");
    for (id, scheme) in map {
        let Ok(id) = id.parse::<u32>() else { continue };
        if id == not {
            continue;
        }
        let Some(list) = scheme.get("colors").and_then(|c| c.as_array()) else { continue };
        let colors: Vec<[u8; 4]> = list
            .iter()
            .filter_map(|c| {
                let c = c.as_array()?;
                let v: Vec<u8> = c.iter().filter_map(|x| x.as_u64().map(|x| x as u8)).collect();
                (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
            })
            .collect();
        if let Ok(colors) = <[[u8; 4]; 6]>::try_from(colors) {
            return (id, colors);
        }
    }
    panic!("the fixture has a second scheme");
}

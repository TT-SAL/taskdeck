//! The desktop's headless flows (stage `desktop`): each major flow driven
//! through `task_deck::deck`, the module the screens call, so the test runs
//! the code paths the window runs. Built only with the feature `test-trust`
//! (the test key store beside the data folder, `device.md` §12.6).
//!
//! The `edit` flow in local-only mode (plan §6.9 task 1), then `create`,
//! `pair`, `edit` and `revoke` against the standby relay (task 2), through
//! `task_deck::deck_sync`, the SYNC section's windowless flows; restore
//! (task 3); "Create board from this folder" and "Export legacy" (task 4).

mod standby;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

/* ───────────────────────── the synced flows (task 2) ───────────────────────── */

use standby::Standby;
use task_deck::deck_sync::{self, Approve, Done, PairState, SyncFlows, Unfinished};
use taskdeck_device::{Device, DeviceStatus, Mode};
use zeroize::Zeroizing;

/// How long one condition may take, in real time.
const SETTLE: Duration = Duration::from_secs(90);

/// How far a test device's clock may run ahead of real time while the test
/// waits on it. The standby relays keep real time, and a device whose clock
/// runs more than an hour ahead of its relay's composes nothing
/// (`engine/clock_unconfirmed`, engine.md §27.2). A turn of `settle` adds
/// its whole step, also while the device waits on the relay in real time:
/// turns come fast while the device changes, and on a slow machine they ran
/// the clock past that hour. Past this lead, the clock follows real time.
const LEAD_MS: i64 = 2_700_000;

/// The manual clock of a test device (`TestClock`): moved only by the test,
/// so the engine's 2 s pairing polls and 30 s `hello` polls run at once.
struct Clock(Mutex<(i64, u64)>);

impl Clock {
    fn advance(&self, ms: u64) {
        if let Ok(mut g) = self.0.lock() {
            g.0 += ms as i64;
            g.1 += ms;
        }
    }
    /// A step of a wait: `advance` by `ms` at most, the clock never more
    /// than `LEAD_MS` ahead of real time.
    fn step(&self, ms: u64) {
        let room = real_now_ms() + LEAD_MS - self.wall();
        self.advance(ms.min(u64::try_from(room).unwrap_or(0)));
    }
    fn wall(&self) -> i64 {
        self.0.lock().map_or(0, |g| g.0)
    }
}

impl taskdeck_device::TestClock for Clock {
    fn wall_ms(&self) -> i64 {
        self.0.lock().map_or(0, |g| g.0)
    }
    fn mono_ms(&self) -> u64 {
        self.0.lock().map_or(0, |g| g.1)
    }
}

fn real_now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970").as_millis() as i64
}

/// One desktop: its data folder opened through `Deck`, the SYNC section's
/// flows with the approving verifier, and its manual clock.
struct Node {
    deck: Deck,
    flows: SyncFlows,
    clock: Arc<Clock>,
    data: PathBuf,
    name: &'static str,
    /// What `Deck::open` reported (the startup messages).
    opened: Vec<String>,
}

impl Node {
    /// Opens `<root>/<name>/taskdeck_data` (created empty when missing) with
    /// the clock at `start_ms`.
    fn open(root: &Path, name: &'static str, start_ms: i64) -> Node {
        let data = root.join(name).join("taskdeck_data");
        std::fs::create_dir_all(&data).expect("the data folder");
        let clock = Arc::new(Clock(Mutex::new((start_ms, 1))));
        let mut options = deck::options(&data);
        options.clock = Some(clock.clone());
        options.default_device_name = name.to_string();
        let (deck, messages) = Deck::open(options);
        assert!(deck.device().is_some(), "{name} opens: {messages:?}");
        let flows = SyncFlows::new(Arc::new(Approve), Arc::new(|| {}));
        Node { deck, flows, clock, data, name, opened: messages }
    }

    fn device(&self) -> &Device {
        self.deck.device().expect("the device")
    }

    fn status(&self) -> DeviceStatus {
        self.device().status()
    }

    /// Stops the runtime and opens the folder again, the clock never going back.
    fn restart(&mut self) {
        let wall = self.clock.wall().max(real_now_ms());
        self.deck.shutdown().expect("a clean shutdown");
        let root = self.data.parent().and_then(Path::parent).expect("the root").to_path_buf();
        *self = Node::open(&root, self.name, wall);
    }

    fn has_item(&mut self, name: &str) -> bool {
        self.deck.refresh();
        self.deck.items.iter().any(|a| a.name == name)
    }

    fn add(&mut self, name: &str) {
        apply(
            &mut self.deck,
            Command::Add { name: name.into(), deadline: None, importance: Some(1), is_event: false, time_importance: None },
        );
    }
}

/// Live, nothing queued, the board at the relay's head, no halt and no stop.
fn synced(s: &DeviceStatus) -> bool {
    s.mode == Mode::Synced
        && s.engine.as_ref().is_some_and(|e| {
            e.session == taskdeck_sync::SessionState::Live
                && e.queued == 0
                && e.halt.is_none()
                && e.stops.is_empty()
                && e.board_seq == e.head.seq
        })
}

fn head(s: &DeviceStatus) -> u64 {
    s.engine.as_ref().map_or(0, |e| e.head.seq)
}

fn converged(a: &DeviceStatus, b: &DeviceStatus) -> bool {
    synced(a) && synced(b) && head(a) == head(b)
}

/// Advances every clock by `step_ms` and waits a little on the change
/// counters, until `done` holds.
fn settle(nodes: &mut [&mut Node], step_ms: u64, what: &str, mut done: impl FnMut(&mut [&mut Node]) -> bool) {
    let end = Instant::now() + SETTLE;
    loop {
        if done(nodes) {
            return;
        }
        if Instant::now() >= end {
            let statuses: Vec<String> = nodes.iter().map(|n| format!("{}: {:?} {:?}", n.name, n.status().mode, n.status().engine)).collect();
            panic!("{what}: not reached in {SETTLE:?}\n{}", statuses.join("\n"));
        }
        for n in nodes.iter_mut() {
            n.clock.step(step_ms);
            let since = n.device().changes().any;
            n.device().wait_for_change(since, 50);
        }
    }
}

/// A device row of `s` by name.
fn row<'a>(s: &'a DeviceStatus, name: &str) -> Option<&'a taskdeck_sync::DeviceRow> {
    s.engine.as_ref()?.devices.iter().find(|d| d.name == name)
}

/// The `create` flow of the SYNC section: "Create a board" with the relay
/// host, its create secret and this device's name; the sheet read through
/// the flow and typed back; `finish`; synced (device.md §18.1).
fn create(root: &Path, standby: &Standby) -> Node {
    create_with(root, standby, |_| {})
}

/// `create`, the flow's import report checked by `report` first: Create's
/// source is this folder exactly when the folder holds a board (the screen's
/// default, `device.md` §18.2).
fn create_with(root: &Path, standby: &Standby, report: impl FnOnce(Option<&taskdeck_core::legacy::ImportReport>)) -> Node {
    create_on(Node::open(root, "desk", real_now_ms()), standby, report)
}

/// The same create on a node already open in local-only mode (a create
/// after another in the same run, as after "Abandon").
fn create_on(mut a: Node, standby: &Standby, report: impl FnOnce(Option<&taskdeck_core::legacy::ImportReport>)) -> Node {
    assert_eq!(a.device().mode(), Mode::LocalOnly);
    let from_folder = deck_sync::folder_holds_board(a.device());
    a.flows.begin_create(a.device(), standby.url(), Zeroizing::new(standby.create_secret().to_string()), "desk", from_folder);
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::CreateBegun(Ok(flow))) => flow,
        other => panic!("begin_create: {other:?}"),
    };
    assert_eq!(flow.import_report().is_some(), from_folder);
    report(flow.import_report());
    let sheet = flow.sheet();
    assert!(sheet.relay_address.starts_with("127.0.0.1:"), "the sheet names the relay: {}", sheet.relay_address);
    // The release key's fingerprint of SYNC.md §5: the build's
    // TASKDECK_RELEASE_FP, "none" in every build but a signed tag's.
    assert_eq!(sheet.release_fp, option_env!("TASKDECK_RELEASE_FP").map_or("none", str::trim), "the sheet's release key");
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    a.flows.finish_create(flow);
    let address = match a.flows.wait(Duration::from_secs(120)) {
        Some(Done::Created(Ok(created))) => created.address,
        other => panic!("finish: {other:?}"),
    };
    assert_eq!(address, sheet.relay_address);
    drop(sheet);
    settle(&mut [&mut a], 30_000, "the genesis", |n| synced(&n[0].status()));
    a
}

/// The `pair` flow: "Pair a device" on A (device authentication, then
/// `pair_start`), "Join a board" on B with the address and code, the six
/// digits A shows typed on B, A confirms (device.md §18.3).
fn pair(a: &mut Node, b: &mut Node, name: &str) {
    pair_with(a, b, name, false);
}

/// `pair`, B typing the address and code into Join (`again: false`) or
/// into the key-lost section's "Pair this machine again" (`again: true`).
fn pair_with(a: &mut Node, b: &mut Node, name: &str, again: bool) {
    a.flows.pair_start(a.device());
    let sheet = match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::PairShown(Ok(sheet))) => sheet,
        other => panic!("pair_start: {other:?}"),
    };
    assert_eq!(a.status().pairing, PairState::ShowingCode);
    let code = Zeroizing::new(sheet.code_display.to_string());
    if again {
        deck_sync::re_pair(b.device(), &sheet.address_display, code, name).expect("Pair this machine again");
    } else {
        deck_sync::join(b.device(), &sheet.address_display, code, name).expect("join");
    }
    drop(sheet);
    let mut digits = String::new();
    settle(&mut [&mut *a, &mut *b], 2_000, "the six digits", |n| {
        if let (PairState::ShowSas { digits: d }, PairState::AskSas) = (n[0].status().pairing, n[1].status().pairing) {
            digits = d;
            true
        } else {
            false
        }
    });
    assert_eq!(digits.len(), 6);
    deck_sync::join_sas(b.device(), Zeroizing::new(digits)).expect("the digits");
    assert_eq!(b.status().pairing, PairState::Accepted);
    assert!(deck_sync::pairing_line(&b.status().pairing).contains("confirm on the other device"));
    deck_sync::pair_confirm(a.device()).expect("pair_confirm");
    settle(&mut [&mut *a, &mut *b], 2_000, "the join", |n| {
        n[0].status().pairing == PairState::Done && n[1].status().pairing == PairState::Done
    });
    assert_eq!(b.device().mode(), Mode::Synced);
    settle(&mut [&mut *a, &mut *b], 30_000, "both converge", |n| converged(&n[0].status(), &n[1].status()));
}

/// create: A creates a board on the standby from an empty folder; shut
/// down and reopened, it is still synced on that board.
#[test]
fn create_a_board_on_the_standby() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let address = a.status().relay_address.expect("the relay address");
    let board = a.device().identities().iter().find(|i| i.active).map(|i| i.board_id).expect("an active identity");
    let before = a.status().engine.expect("an engine status");
    assert!(!before.fingerprint.is_empty(), "the board's fingerprint shows");
    let me = before.devices.iter().find(|d| d.is_self).expect("this device in the list");
    assert_eq!(me.name, "desk");
    a.restart();
    assert_eq!(a.device().mode(), Mode::Synced);
    settle(&mut [&mut a], 30_000, "after the restart", |n| synced(&n[0].status()));
    let after = a.status().engine.expect("an engine status");
    assert_eq!(a.status().relay_address.as_deref(), Some(address.as_str()), "the same relay address");
    let again = a.device().identities().iter().find(|i| i.active).map(|i| i.board_id);
    assert_eq!(again, Some(board), "the same board");
    assert!(after.head.seq >= before.head.seq);
    a.deck.shutdown().expect("a clean shutdown");
}

/// create from this folder (`device.md` §18.1, §18.2; SYNC.md §9 step 6): a
/// copy of `fixtures/legacy-main/small` (a folder of the older `main` build)
/// is A's data folder; Create defaults to it, the report shows its counts
/// before the sheet, the board is created with the imported items, the
/// plain files are set aside untouched in `pre-sync-*`, and B pairs and
/// holds the imported items.
#[test]
fn create_from_this_folder() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let legacy = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/legacy-main/small");
    let data = root.path().join("desk").join("taskdeck_data");
    std::fs::create_dir_all(&data).expect("the data folder");
    for entry in std::fs::read_dir(&legacy).expect("read the fixture") {
        let entry = entry.expect("a fixture entry");
        std::fs::copy(entry.path(), data.join(entry.file_name())).expect("copy a fixture file");
    }
    let mut imported = 0;
    let mut a = create_with(root.path(), &standby, |r| {
        let r = r.expect("an import report");
        imported = r.items_task + r.items_event + r.items_routine;
        let line = task_deck::import_check::summary(r);
        assert!(line.starts_with(&format!("{} tasks, {} events", r.items_task, r.items_event)), "{line}");
    });
    assert_eq!(imported, 19, "MIGRATION.json: today's open of legacy-main/small gives 19 items");
    // After `finish`: where the files went, the SYNC section's "Local board"
    // row until acknowledged (device.md §18.2).
    let status = a.device().status();
    let folder = status.set_aside.clone().expect("a pre-sync folder");
    assert!(folder.starts_with("pre-sync-"), "{folder}");
    let aside = data.join(&folder);
    let line = deck_sync::set_aside_line(&status, a.deck.data_dir()).expect("the row");
    assert!(line.contains(&aside.display().to_string()), "the row shows the path: {line}");
    for name in ["read_at_startup.json", "archived.jsonl", "notepad_text.json"] {
        assert_eq!(std::fs::read(aside.join(name)).ok(), std::fs::read(legacy.join(name)).ok(), "{name} moved untouched");
        assert!(!data.join(name).exists(), "{name} no longer in the data folder");
    }
    assert!(aside.join("userconfig.toml").exists() && aside.join("colorschemes.json").exists(), "copied for an old build");
    deck_sync::ack_set_aside(a.device()).expect("acknowledged");
    assert!(deck_sync::set_aside_line(&a.device().status(), a.deck.data_dir()).is_none(), "the row is gone once acknowledged");
    assert_eq!(a.device().mode(), Mode::Synced);
    a.deck.refresh();
    let names = |deck: &Deck| {
        let mut v: Vec<String> = deck.items.iter().map(|i| i.name.clone()).collect();
        v.sort();
        v
    };
    let mine = names(&a.deck);
    assert_eq!(mine.len(), 19, "the imported items");
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");
    b.deck.refresh();
    assert_eq!(names(&b.deck), mine, "B holds the imported items");
    a.deck.shutdown().expect("A shuts down");
    b.deck.shutdown().expect("B shuts down");
}

/// export legacy (`device.md` §18.7, DEV-EXPORT-001): the synced board, with
/// an item and notes made after the create, exported through the SYNC
/// section's worker into a new folder; today's `Board::open` reads it back
/// with the same items and notes.
#[test]
fn export_legacy_from_a_synced_board() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    a.add("Exported item");
    a.deck.set_notes_draft("Exported notes.".into()).expect("a draft");
    a.deck.flush_notes_draft().expect("the draft flushed");
    settle(&mut [&mut a], 30_000, "the edits confirmed", |n| synced(&n[0].status()));
    a.deck.refresh();
    let mirrored = picture(a.deck.board());
    let target = root.path().join("exported").join("taskdeck_data");
    // A relative folder is refused, and nothing is written.
    a.flows.export_legacy(a.device(), "relative/folder");
    match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::Exported { result: Err(e), .. }) => assert_eq!(e.code, "device/export_target"),
        other => panic!("export_legacy: {other:?}"),
    }
    a.flows.export_legacy(a.device(), &target.to_string_lossy());
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::Exported { target: t, result: Ok(()) }) => assert_eq!(t, target),
        other => panic!("export_legacy: {other:?}"),
    }
    let (mut legacy, problems) = Board::open(target.clone());
    assert!(problems.is_empty(), "{problems:?}");
    legacy.load_archive().expect("the archive reads");
    let read_back = picture(&legacy);
    assert_eq!(read_back.items, mirrored.items, "the same items");
    assert_eq!(read_back.notes, "Exported notes.");
    assert_eq!(read_back, mirrored);
    a.deck.shutdown().expect("a clean shutdown");
}

/// The Backups rows (`device.md` §15, §17.11): a folder added through the
/// flow (after device authentication), "Back up now" writes a nightly file
/// there, the rows' lines show it; a wrong fingerprint is refused; the
/// folder removed again.
#[test]
fn backups_from_the_sync_section() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let b = a.status().backup;
    assert_eq!(b.off_reason, Some("device/backup_no_destination"));
    assert_eq!(deck_sync::backup_line(&b), "Add a folder to write backups to.");
    assert_eq!(b.pin_needed, None, "the creating desktop pinned its recovery key");
    let folder = root.path().join("OneDrive").join("TaskDeck backups");
    std::fs::create_dir_all(&folder).expect("the folder");
    let d = deck_sync::new_destination(&folder.to_string_lossy(), "", false).expect("a destination");
    assert_eq!(d.label, "TaskDeck backups");
    a.flows.set_backup_destinations(a.device(), vec![d.clone()]);
    match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::Backup { act: deck_sync::BackupAct::Destinations, result: Ok(_) }) => {}
        other => panic!("set_backup_destinations: {other:?}"),
    }
    assert_eq!(a.device().backup_destinations(), vec![d.clone()]);
    deck_sync::backup_now(a.device()).expect("backup_now");
    settle(&mut [&mut a], 1_000, "a nightly file", |n| n[0].status().backup.last_nightly_day.is_some());
    let b = a.status().backup;
    assert_eq!(b.off_reason, None);
    assert!(deck_sync::backup_line(&b).starts_with("On: the last nightly backup is of "), "{}", deck_sync::backup_line(&b));
    assert!(deck_sync::backup_alarm_lines(&b).is_empty());
    let files: Vec<String> = std::fs::read_dir(&folder).expect("the folder").map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned()).collect();
    assert!(files.len() == 1 && files[0].starts_with("TaskDeck-") && files[0].ends_with(".tdbk"), "{files:?}");
    let line = deck_sync::destination_line(&d, b.destinations.first(), a.clock.wall());
    assert!(line.contains("1 files") && line.contains("last written"), "{line}");
    a.flows.pin_recovery_fingerprint(a.device(), "0000-0000-0000-0000");
    match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::Backup { act: deck_sync::BackupAct::Pin, result: Err(e) }) => assert_eq!(e.code, "device/fingerprint_mismatch"),
        other => panic!("pin_recovery_fingerprint: {other:?}"),
    }
    a.flows.set_backup_destinations(a.device(), Vec::new());
    match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::Backup { result: Ok(_), .. }) => {}
        other => panic!("set_backup_destinations: {other:?}"),
    }
    assert!(a.device().backup_destinations().is_empty());
    assert_eq!(std::fs::read_dir(&folder).expect("the folder").count(), 1, "removing a folder deletes nothing in it");
    a.deck.shutdown().expect("a clean shutdown");
}

/// pair: B joins A's board with the code and the digits; both end `Done`;
/// B's mirror holds A's items; each device's list shows both.
#[test]
fn pair_a_second_desktop() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    a.add("Made before the pairing");
    settle(&mut [&mut a], 30_000, "A's item confirmed", |n| synced(&n[0].status()));
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");
    assert!(b.has_item("Made before the pairing"), "B's mirror holds A's items");
    for n in [&a, &b] {
        let s = n.status();
        assert!(row(&s, "desk").is_some() && row(&s, "laptop").is_some(), "{} lists both devices", n.name);
        assert_eq!(s.engine.as_ref().map(|e| e.devices.iter().filter(|d| d.is_self).count()), Some(1));
    }
    a.deck.shutdown().expect("A shuts down");
    b.deck.shutdown().expect("B shuts down");
}

/// pair again (rehearsal r-4): through the same open devices, A pairs a
/// second new device after its first pairing ended `Done`, and a pairing
/// both sides stopped (`Aborted`) is retried; no reopen in between. The
/// SYNC section offers "Pair a device" and the Join form at each step.
#[test]
fn pair_again_without_a_reopen() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");
    assert!(deck_sync::pairing_offers_new(&a.status().pairing), "A offers a new pairing after Done");

    // A second pairing, stopped from the joining side once it is under way.
    let mut c = Node::open(root.path(), "tablet", real_now_ms());
    a.flows.pair_start(a.device());
    let sheet = match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::PairShown(Ok(sheet))) => sheet,
        other => panic!("pair_start after Done: {other:?}"),
    };
    assert_eq!(a.status().pairing, PairState::ShowingCode);
    deck_sync::join(c.device(), &sheet.address_display, Zeroizing::new(sheet.code_display.to_string()), "tablet").expect("join");
    drop(sheet);
    assert!(!deck_sync::pairing_offers_new(&c.status().pairing), "C's join is live");
    deck_sync::pair_cancel(c.device()).expect("C cancels");
    deck_sync::pair_cancel(a.device()).expect("A cancels");
    settle(&mut [&mut a, &mut c], 2_000, "both stopped", |n| {
        matches!(n[0].status().pairing, PairState::Aborted { .. }) && matches!(n[1].status().pairing, PairState::Aborted { .. })
    });
    assert!(deck_sync::pairing_offers_new(&c.status().pairing) && deck_sync::pairing_offers_new(&a.status().pairing));
    assert!(deck_sync::ended_pairing_note(&c.status().pairing).is_some_and(|n| n.starts_with("The pairing stopped (")));

    // The retry, on the same open devices.
    pair(&mut a, &mut c, "tablet");
    let s = a.status();
    assert!(row(&s, "laptop").is_some() && row(&s, "tablet").is_some(), "A lists both new devices");
    for n in [&mut a, &mut b, &mut c] {
        n.deck.shutdown().expect("a clean shutdown");
    }
}

/// edit: an edit through the mirror's `apply` on each device reaches the
/// other, and A's notes draft, flushed, reaches B.
#[test]
fn edit_on_two_synced_desktops() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");

    a.add("From the desk");
    settle(&mut [&mut a, &mut b], 30_000, "A's edit on B", |n| n[1].has_item("From the desk"));
    b.add("From the laptop");
    settle(&mut [&mut a, &mut b], 30_000, "B's edit on A", |n| n[0].has_item("From the laptop"));

    a.deck.set_notes_draft("Notes from the desk.".into()).expect("a draft");
    a.deck.flush_notes_draft().expect("the draft flushed");
    settle(&mut [&mut a, &mut b], 30_000, "A's notes on B", |n| {
        n[1].deck.refresh();
        n[1].deck.notes == "Notes from the desk."
    });
    assert_eq!(b.deck.notes_text(), "Notes from the desk.");
    a.deck.shutdown().expect("A shuts down");
    b.deck.shutdown().expect("B shuts down");
}

/// revoke: A revokes B through the screen's path (device authentication by
/// the approving verifier, `revoke`, `wait_op` off the UI thread):
/// `wait_op` is `Ok`, A's list shows B revoked, B reports itself revoked,
/// and an edit on A after it still reaches the relay.
#[test]
fn revoke_the_second_desktop() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");

    let laptop = row(&a.status(), "laptop").expect("B in A's list").dev;
    a.flows.revoke(a.device(), laptop, false);
    let mut result = None;
    settle(&mut [&mut a, &mut b], 30_000, "the revocation", |n| {
        for done in n[0].flows.take() {
            match done {
                Done::Revoked { dev, replace: false, result: r } if dev == laptop => result = Some(r),
                other => panic!("unexpected {other:?}"),
            }
        }
        let b_revoked = n[1].status().engine.is_some_and(|e| deck_sync::stopped_for_good(&e));
        result.is_some() && b_revoked
    });
    assert_eq!(result.expect("wait_op answered").map_err(|e| e.code), Ok(()));
    let s = a.status();
    assert_eq!(row(&s, "laptop").map(|r| r.status), Some(taskdeck_sync::DeviceStatus::Revoked), "A shows B revoked");
    let b_stops = b.status().engine.expect("B's status").stops;
    assert!(b_stops.iter().any(|s| matches!(s.kind, taskdeck_sync::StopKind::Revoked { .. })), "B reports itself revoked: {b_stops:?}");

    let before = head(&a.status());
    a.add("After the revocation");
    settle(&mut [&mut a], 30_000, "A's edit at the relay", |n| {
        let s = n[0].status();
        synced(&s) && head(&s) > before
    });
    a.deck.shutdown().expect("A shuts down");
    b.deck.shutdown().expect("B shuts down");
}

/* ─────────────────────── the synced flows of part two (task 3) ─────────────────────── */

/// restore: A restores the board through the screen's path (the list of
/// `restore_targets()`, device authentication by the approving verifier,
/// `restore_to`, `wait_op` off the UI thread) to the point between A's edit
/// and B's; both devices converge on it (`device.md` §17.8, `engine.md`
/// §28.1, ENG-RESET-001).
#[test]
fn restore_to_a_point_on_two_desktops() {
    use deck_sync::SyncOp;
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = create(root.path(), &standby);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");

    a.add("Kept");
    settle(&mut [&mut a, &mut b], 30_000, "the first edit", |n| {
        converged(&n[0].status(), &n[1].status()) && n[1].has_item("Kept")
    });
    let kept_at = head(&a.status());
    b.add("Undone");
    settle(&mut [&mut a, &mut b], 30_000, "the second edit", |n| {
        converged(&n[0].status(), &n[1].status()) && n[0].has_item("Undone")
    });

    // The list the screen shows: dates in local time, newest first.
    let list = deck_sync::restore_list(&a.device().restore_targets());
    assert!(!list.is_empty(), "restore targets are offered");
    let (target, line) = list.iter().filter(|(seq, _)| *seq >= kept_at).min_by_key(|(seq, _)| *seq).cloned().unwrap_or_else(|| {
        panic!("a restore target at or after seq {kept_at}: {list:?}")
    });
    assert!(line.contains(&format!("entry {target}")), "{line}");

    a.flows.restore_to(a.device(), target);
    let mut result = None;
    settle(&mut [&mut a, &mut b], 30_000, "the restore", |n| {
        for done in n[0].flows.take() {
            match done {
                Done::OpEnded { op: SyncOp::Restore { seq }, result: r } if seq == target => result = Some(r),
                other => panic!("unexpected {other:?}"),
            }
        }
        result.is_some()
    });
    assert_eq!(result.expect("wait_op answered").map_err(|e| e.code), Ok(()));
    settle(&mut [&mut a, &mut b], 30_000, "the restored state on both", |n| {
        let both = converged(&n[0].status(), &n[1].status());
        both && n[0].has_item("Kept") && !n[0].has_item("Undone") && n[1].has_item("Kept") && !n[1].has_item("Undone")
    });
    // A restored-copy warning, where the status asks, is acknowledged.
    for n in [&a, &b] {
        let asks = n.status().engine.is_some_and(|e| e.warnings.iter().any(|w| matches!(w, taskdeck_sync::StatusWarning::RestoredCopy { .. })));
        if asks {
            deck_sync::ack_restored_copy(n.device()).expect("ack_restored_copy");
        }
    }
    let (sa, sb) = (a.status().engine.expect("A's status"), b.status().engine.expect("B's status"));
    assert_eq!(sa.fingerprint, sb.fingerprint, "both hold the same state");
    a.deck.shutdown().expect("A shuts down");
    b.deck.shutdown().expect("B shuts down");
}

/// The recovery-key row (`device.md` §18.5): "Change the recovery key"
/// after device authentication, the current sheet typed (a wrong one
/// refused), the new sheet shown and retyped, the change made; afterwards
/// the board's recovery key is the new sheet's and this desktop's backups
/// take it.
#[test]
fn change_the_recovery_key_from_the_sync_section() {
    let standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = Node::open(root.path(), "desk", real_now_ms());
    a.flows.begin_create(a.device(), standby.url(), Zeroizing::new(standby.create_secret().to_string()), "desk", false);
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::CreateBegun(Ok(flow))) => flow,
        other => panic!("begin_create: {other:?}"),
    };
    let current = Zeroizing::new(flow.sheet().seed_groups.to_string());
    deck_sync::confirm_sheet(&mut flow, current.clone()).expect("the sheet retyped");
    a.flows.finish_create(flow);
    assert!(matches!(a.flows.wait(Duration::from_secs(120)), Some(Done::Created(Ok(_)))));
    settle(&mut [&mut a], 30_000, "the genesis", |n| synced(&n[0].status()));

    a.flows.begin_recovery_change(a.device());
    let mut change = match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::ChangeBegun(Ok(c))) => c,
        other => panic!("begin_recovery_change: {other:?}"),
    };
    let wrong = deck_sync::confirm_current_sheet(&mut change, Zeroizing::new("0".repeat(56))).expect_err("not the sheet");
    assert!(wrong.code.starts_with("seal/sheet_") || wrong.code == "device/sheet_mismatch", "{}", wrong.code);
    deck_sync::confirm_current_sheet(&mut change, current).expect("the current sheet");
    let new = change.sheet();
    assert_ne!(new.seed_groups.as_str(), "");
    assert_eq!(new.release_fp, option_env!("TASKDECK_RELEASE_FP").map_or("none", str::trim), "the new sheet's release key");
    let new_fp = new.recovery_fp.clone();
    deck_sync::confirm_new_sheet(&mut change, Zeroizing::new(new.seed_groups.to_string())).expect("the new sheet retyped");
    drop(new);
    a.flows.finish_recovery_change(change);
    let mut done = None;
    for _ in 0..600 {
        a.clock.step(1_000);
        if let Some(d) = a.flows.wait(Duration::from_millis(100)) {
            done = Some(d);
            break;
        }
    }
    let seq = match done {
        Some(Done::KeyChanged(Ok(seq))) => seq,
        other => panic!("finish: {other:?}"),
    };
    assert!(deck_sync::key_changed_line(seq).contains("The recovery key was changed"));
    settle(&mut [&mut a], 1_000, "the new key in the status", |n| n[0].status().backup.pin_needed.is_none());
    assert_eq!(a.status().backup.pin_needed, None, "this desktop took the new key ({new_fp})");
    a.deck.shutdown().expect("a clean shutdown");
}

/* ─────────────── a create that failed halfway (H21-B) ─────────────── */

/// `fixtures/legacy-main/small` copied into `<root>/desk/taskdeck_data`, the
/// folder of a create from this folder.
fn legacy_desk(root: &Path) -> PathBuf {
    let legacy = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/legacy-main/small");
    let data = root.join("desk").join("taskdeck_data");
    std::fs::create_dir_all(&data).expect("the data folder");
    for entry in std::fs::read_dir(&legacy).expect("read the fixture") {
        let entry = entry.expect("a fixture entry");
        std::fs::copy(entry.path(), data.join(entry.file_name())).expect("copy a fixture file");
    }
    data
}

/// Every plain file of the folder (not `sync/`, not the lock) and its bytes.
fn plain_files(data: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(data)
        .expect("read the data folder")
        .map(|e| e.expect("an entry"))
        .filter(|e| e.path().is_file() && e.file_name() != ".lock")
        .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).expect("read a file")))
        .collect();
    v.sort();
    v
}

/// Create's first half on `a` (`begin_create`, the sheet retyped), then the
/// relay stops (a network that is down) and `finish` fails after the pending
/// identity was saved. The sheet's relay address, the board's.
fn create_that_fails_halfway(a: &mut Node, standby: &mut Standby) -> String {
    let from_folder = deck_sync::folder_holds_board(a.device());
    a.flows.begin_create(a.device(), standby.url(), Zeroizing::new(standby.create_secret().to_string()), "desk", from_folder);
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::CreateBegun(Ok(flow))) => flow,
        other => panic!("begin_create: {other:?}"),
    };
    let sheet = flow.sheet();
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    let address = sheet.relay_address.clone();
    drop(sheet);
    assert!(!deck_sync::create_pending(a.device()), "nothing waits before Create the board");
    standby.stop();
    a.flows.finish_create(flow);
    match a.flows.wait(Duration::from_secs(120)) {
        Some(Done::Created(Err(e))) => assert_eq!(e.code, "device/create_failed", "no relay answered"),
        other => panic!("finish: {other:?}"),
    }
    assert_eq!(a.device().mode(), Mode::LocalOnly);
    // `sync_local_only`'s branch: the Unfinished board row with both
    // buttons, in place of Create and Join.
    assert!(deck_sync::create_pending(a.device()), "the create waits: Finish creating and Abandon show");
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Create));
    assert_eq!(Unfinished::Create.finish_button(), Some("Finish creating"));
    address
}

/// A second press of Create while a create waits prints no sheet: the
/// flow is refused before the relay is asked (`device/create_pending`).
fn second_create_is_refused(a: &Node, standby: &Standby) {
    a.flows.begin_create(a.device(), standby.url(), Zeroizing::new(standby.create_secret().to_string()), "desk", true);
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::CreateBegun(Err(e))) => {
            assert_eq!(e.code, "device/create_pending");
            assert_eq!(deck_sync::create_refused_line(&e), deck_sync::CREATE_PENDING_LINE);
        }
        other => panic!("a second begin_create: {other:?}"),
    }
}

/// "Finish creating" or "Finish the new board" as the SYNC section runs it
/// (`SyncPending::FinishUnfinished`): the secret is taken out of the field,
/// which is empty at once; the answer, and the section's line for it.
fn finish_with(a: &mut Node, kind: Unfinished, secret: &str) -> (Result<String, &'static str>, String) {
    start_finish(a, kind, secret);
    finish_answer(a, kind).map_or_else(|| panic!("resume_create did not answer"), |(r, line)| (r.map_err(|e| e.code), line))
}

/// The click on Finish: the secret taken out of its field, the try running.
fn start_finish(a: &Node, kind: Unfinished, secret: &str) {
    let mut field = Zeroizing::new(secret.to_string());
    a.flows.resume_create(a.device(), kind, &mut field);
    assert!(field.is_empty(), "the secret field is emptied by the try");
}

/// The answer of a running Finish, its clock going on meanwhile (a reset's
/// close waits for the current board's `Fence`, at most 600,000 ms of it).
fn finish_answer(a: &mut Node, kind: Unfinished) -> Option<(Result<String, taskdeck_device::DeviceError>, String)> {
    let end = Instant::now() + Duration::from_secs(300);
    let done = loop {
        if let Some(done) = a.flows.wait(Duration::from_millis(200)) {
            break done;
        }
        if Instant::now() >= end {
            return None;
        }
        a.clock.step(2_000);
    };
    match done {
        Done::CreateResumed(k, result) => {
            assert_eq!(k, kind);
            let line = deck_sync::resumed_line(k, &result);
            Some((result.map(|c| c.address), line))
        }
        other => panic!("resume_create: {other:?}"),
    }
}

/// "Abandon" as the SYNC section runs it; its line.
fn abandon(a: &Node, kind: Unfinished) -> String {
    a.flows.abandon_create(a.device(), kind);
    match a.flows.wait(Duration::from_secs(30)) {
        Some(Done::CreateAbandoned(k, result)) => {
            assert_eq!(k, kind);
            assert_eq!(result.as_ref().err().map(|e| e.code), None, "abandon_create");
            deck_sync::abandoned_line(k, &result)
        }
        other => panic!("abandon_create: {other:?}"),
    }
}

/// "Finish creating" with the create secret typed again; the board of the
/// sheet printed before is created and this computer syncs it.
fn finish_creating(a: &mut Node, standby: &Standby, address: &str) {
    // A mistyped secret is refused by the relay; the create still waits.
    let (result, line) = finish_with(a, Unfinished::Create, &"0".repeat(64));
    assert_eq!(result, Err("relay/unauthorized"));
    assert!(line.starts_with("The board was not created") && line.contains("relay/unauthorized"), "{line}");
    assert!(deck_sync::create_pending(a.device()), "still waiting after a wrong secret");
    let (result, line) = finish_with(a, Unfinished::Create, &format!(" {}\n", standby.create_secret()));
    assert_eq!(result.as_deref(), Ok(address), "the board of the printed sheet");
    assert_eq!(line, format!("The board was created at {address}. This computer now syncs it."));
    assert!(!deck_sync::create_pending(a.device()));
    assert_eq!(deck_sync::unfinished(a.device()), None);
    settle(&mut [&mut *a], 30_000, "the genesis", |n| synced(&n[0].status()));
    assert_eq!(a.status().relay_address.as_deref(), Some(address));
}

/// H21-B: a create from this folder whose `create` fails after the pending
/// identity is saved (the relay is down); a second Create prints no sheet;
/// "Finish creating" with the create secret (once mistyped) creates the
/// board of the sheet printed before, with the folder's items, and sets the
/// plain files aside as a create that never failed does.
#[test]
fn a_create_that_failed_halfway_then_finish_creating() {
    let mut standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let data = legacy_desk(root.path());
    let before = plain_files(&data);
    let mut a = Node::open(root.path(), "desk", real_now_ms());
    let address = create_that_fails_halfway(&mut a, &mut standby);
    assert_eq!(plain_files(&data), before, "the folder's files were not moved");
    standby.start_again();
    second_create_is_refused(&a, &standby);
    finish_creating(&mut a, &standby, &address);
    let folder = a.status().set_aside.expect("a pre-sync folder");
    assert!(folder.starts_with("pre-sync-"), "{folder}");
    a.deck.refresh();
    assert_eq!(a.deck.items.len(), 19, "the imported items");
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B: the same failure, then "Abandon": the pending identity is gone,
/// the folder's files are as they were, and a new create in the same run
/// (no restart, as the runbook goes on) prints a new sheet and ends on the
/// same relay.
#[test]
fn a_create_that_failed_halfway_then_abandon() {
    let mut standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let data = legacy_desk(root.path());
    let before = plain_files(&data);
    let mut a = Node::open(root.path(), "desk", real_now_ms());
    let address = create_that_fails_halfway(&mut a, &mut standby);
    // While it waits, the board is not edited (its files are the import).
    let refused = a.deck.apply(Command::Add {
        name: "While waiting".into(),
        deadline: None,
        importance: Some(1),
        is_event: false,
        time_importance: None,
    });
    assert_eq!(refused.map(|_| ()).map_err(|e| e.status), Err(409));
    assert_eq!(abandon(&a, Unfinished::Create), deck_sync::ABANDONED_LINE);
    assert!(!deck_sync::create_pending(a.device()));
    assert_eq!(deck_sync::unfinished(a.device()), None, "Create and Join are offered again");
    assert!(!data.join("sync").join("pending.tds").exists(), "pending.tds removed");
    assert!(a.device().identities().is_empty(), "no identity left");
    assert_eq!(plain_files(&data), before, "the legacy folder is unchanged");
    assert_eq!(a.device().mode(), Mode::LocalOnly);
    // The runbook's way on (cutover.md step 23, item 2): a new create in
    // the same run, without a restart.
    standby.start_again();
    let mut b = create_on(a, &standby, |r| assert!(r.is_some(), "Create imports this folder again"));
    assert_ne!(b.status().relay_address.as_deref(), Some(address.as_str()), "a new board, from a new sheet");
    assert!(!deck_sync::create_pending(b.device()));
    b.deck.refresh();
    assert_eq!(b.deck.items.len(), 19, "the imported items");
    // And it opens synced after a restart, with the same items.
    b.restart();
    assert_eq!(b.device().mode(), Mode::Synced);
    assert!(!b.opened.iter().any(|m| m.contains("never finished")), "no warning: {:?}", b.opened);
    b.deck.refresh();
    assert_eq!(b.deck.items.len(), 19, "the imported items after a restart");
    b.deck.shutdown().expect("a clean shutdown");
}

/// H21-B: the same failure, then a restart before anything else: the open
/// says a board was never finished, the create still waits, a second Create
/// prints no sheet, and "Finish creating" ends it.
#[test]
fn a_create_that_failed_halfway_then_a_restart_then_finish_creating() {
    let mut standby = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let data = legacy_desk(root.path());
    let before = plain_files(&data);
    let mut a = Node::open(root.path(), "desk", real_now_ms());
    let address = create_that_fails_halfway(&mut a, &mut standby);
    a.restart();
    assert!(
        a.opened.iter().any(|m| m == Unfinished::Create.open_warning() && m.contains("Finish creating")),
        "the open names the way forward: {:?}",
        a.opened
    );
    assert_eq!(a.device().mode(), Mode::LocalOnly);
    assert!(deck_sync::create_pending(a.device()), "still waiting after the restart");
    assert_eq!(plain_files(&data), before, "the folder's files were not moved");
    standby.start_again();
    second_create_is_refused(&a, &standby);
    finish_creating(&mut a, &standby, &address);
    a.deck.shutdown().expect("a clean shutdown");
}

/* ─────────────── a Reset trust that failed halfway (H21-B) ─────────────── */

/// A board created on `old` with one item of its own, synced.
fn synced_with_an_item(root: &Path, old: &Standby) -> Node {
    let mut a = create(root, old);
    a.add("Before the reset");
    settle(&mut [&mut a], 30_000, "the item confirmed", |n| synced(&n[0].status()) && confirmed_holds(n[0], "Before the reset"));
    a
}

/// The board this node syncs now.
fn active_board(n: &Node) -> [u8; 16] {
    n.device().identities().iter().find(|i| i.active).map(|i| i.board_id).expect("an active identity")
}

/// A relay address's host and door (`relay.md` §5.4: `host/B`, `B` the
/// Crockford base32 of `board_id ‖ door`).
fn host_and_door(address: &str) -> (String, String) {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let (host, b) = address.split_once('/').expect("host/B");
    let (mut bytes, mut acc, mut n) = (Vec::new(), 0u32, 0u32);
    for c in b.bytes().filter(|c| *c != b'-') {
        let v = ALPHABET.iter().position(|x| *x == c.to_ascii_uppercase()).expect("a Crockford character") as u32;
        acc = (acc << 5) | v;
        n += 5;
        if n >= 8 {
            n -= 8;
            bytes.push((acc >> n) as u8);
            acc &= (1 << n) - 1;
        }
    }
    assert_eq!(bytes.len(), 21, "board id and door");
    (host.to_string(), bytes[16..].iter().map(|x| format!("{x:02x}")).collect())
}

/// H21-B, third review: the relay of the board a reset replaced holds a
/// Fence naming the new board's relay and door (read from its database).
fn assert_fenced_to(old: &Standby, board: &[u8; 16], address: &str) {
    assert_eq!(old.fence_of(board), Some(host_and_door(address)), "the old board's Fence names the new board");
}

/// Whether the board the relay confirmed (a reset's genesis) holds `name`.
fn confirmed_holds(n: &Node, name: &str) -> bool {
    n.device().view().confirmed_state().is_some_and(|(b, _)| String::from_utf8_lossy(b).contains(name))
}

/// Reset trust's first half on `a` towards the relay `new` (device
/// authentication, `reset_trust`, the sheet retyped), then `new` stops (a
/// network that is down) and `finish` fails at `create`, after the pending
/// identity was saved and before the current board was closed. The sheet's
/// relay address, the new board's.
fn reset_that_fails_halfway(a: &mut Node, new: &mut Standby) -> String {
    let current = a.status().relay_address.expect("the current board's address");
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => flow,
        other => panic!("reset_trust: {other:?}"),
    };
    let sheet = flow.sheet();
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    let address = sheet.relay_address.clone();
    drop(sheet);
    assert_eq!(deck_sync::unfinished(a.device()), None, "nothing waits before Create the new board");
    new.stop();
    a.flows.finish_create(flow);
    match a.flows.wait(Duration::from_secs(120)) {
        Some(Done::Created(Err(e))) => assert_eq!(e.code, "device/create_failed", "no relay answered"),
        other => panic!("finish: {other:?}"),
    }
    // The current board goes on: synced mode, its address, its items.
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!(a.status().relay_address.as_deref(), Some(current.as_str()));
    assert!(a.has_item("Before the reset"));
    // `sync_synced`'s row: Finish the new board and Abandon, and no Reset
    // trust in part two meanwhile.
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Reset));
    assert!(!deck_sync::create_pending(a.device()), "not the local-only row");
    assert_eq!(Unfinished::Reset.finish_button(), Some("Finish the new board"));
    address
}

/// A second Reset trust while one waits prints no sheet: it is refused
/// before the relay is asked (`device/create_pending`), as a second Create.
fn second_reset_is_refused(a: &Node, new: &Standby) {
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Err(e))) => {
            assert_eq!(e.code, "device/create_pending");
            assert_eq!(deck_sync::reset_refused_line(&e), deck_sync::RESET_PENDING_LINE);
        }
        other => panic!("a second reset_trust: {other:?}"),
    }
}

/// "Finish the new board": the new board of the sheet printed before is
/// created with the current board's items, the current board is closed, and
/// this computer syncs the new one; the old identity stays until forgotten.
fn finish_the_new_board(a: &mut Node, old: &Standby, new: &Standby, address: &str) {
    let old_board = active_board(a);
    assert_eq!(old.fence_of(&old_board), None, "the current board is open before Finish");
    let (result, line) = finish_with(a, Unfinished::Reset, new.create_secret());
    assert_eq!(result.as_deref(), Ok(address), "the board of the printed sheet: {line}");
    assert_eq!(line, format!("Trust was reset: the new board is at {address}. Pair the other devices with it again."));
    assert_eq!(deck_sync::unfinished(a.device()), None);
    settle(&mut [&mut *a], 30_000, "the new board", |n| synced(&n[0].status()));
    assert_eq!(a.status().relay_address.as_deref(), Some(address));
    assert!(a.has_item("Before the reset"), "the current board's items, carried");
    assert_eq!(a.device().identities().len(), 2, "the old identity stays until it is forgotten");
    assert_fenced_to(old, &old_board, address);
}

/// H21-B: a Reset trust whose `create` fails (the new relay is down), then
/// a second Reset trust refused, then "Finish the new board" ends it.
#[test]
fn a_reset_trust_that_failed_halfway_then_finish() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let address = reset_that_fails_halfway(&mut a, &mut new);
    new.start_again();
    second_reset_is_refused(&a, &new);
    finish_the_new_board(&mut a, &old, &new, &address);
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B: the same failure; the current board is edited meanwhile, so
/// Finish refuses (the new board would miss the edit); "Abandon" leaves the
/// current board as it was, synced and editable, and Reset trust begins again.
#[test]
fn a_reset_trust_that_failed_halfway_then_abandon() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let current = a.status().relay_address.expect("the current board's address");
    let address = reset_that_fails_halfway(&mut a, &mut new);
    new.start_again();
    second_reset_is_refused(&a, &new);
    a.add("After the sheet");
    settle(&mut [&mut a], 30_000, "the edit confirmed", |n| synced(&n[0].status()) && confirmed_holds(n[0], "After the sheet"));
    let (result, line) = finish_with(&mut a, Unfinished::Reset, new.create_secret());
    assert_eq!(result, Err(deck_sync::RESET_OUTDATED), "{line}");
    assert!(line.contains("Abandon the new board, then Reset trust again"), "{line}");
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Reset), "still waiting");
    assert_eq!(abandon(&a, Unfinished::Reset), Unfinished::Reset.abandoned_line());
    assert_eq!(deck_sync::unfinished(a.device()), None, "Reset trust is offered again");
    assert!(!a.data.join("sync").join("pending.tds").exists(), "pending.tds removed");
    assert_eq!(a.device().identities().len(), 1, "only the current identity");
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!(a.status().relay_address.as_deref(), Some(current.as_str()), "the current board, not the new one");
    assert_ne!(current, address);
    assert_eq!(old.fence_of(&active_board(&a)), None, "no Fence: the current board is open");
    assert!(a.has_item("Before the reset") && a.has_item("After the sheet"));
    a.add("After the abandon");
    settle(&mut [&mut a], 30_000, "the current board still syncs", |n| synced(&n[0].status()));
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => drop(flow),
        other => panic!("a Reset trust after the abandon: {other:?}"),
    }
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B: the same failure, then a restart: the open names "Finish the new
/// board" and "Abandon" (not Finish creating), the reset still waits beside
/// the current board, a second one is refused, and Finish ends it.
#[test]
fn a_reset_trust_that_failed_halfway_then_a_restart_then_finish() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let address = reset_that_fails_halfway(&mut a, &mut new);
    a.restart();
    assert!(a.opened.iter().any(|m| m == Unfinished::Reset.open_warning()), "the open names the way forward: {:?}", a.opened);
    assert!(!a.opened.iter().any(|m| m.contains("Finish creating")), "no button the synced section lacks: {:?}", a.opened);
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Reset), "still waiting after the restart");
    settle(&mut [&mut a], 30_000, "the current board after the restart", |n| synced(&n[0].status()));
    new.start_again();
    second_reset_is_refused(&a, &new);
    finish_the_new_board(&mut a, &old, &new, &address);
    a.deck.shutdown().expect("a clean shutdown");
}

/// This computer's key of the identity it syncs removed (as when the
/// system's key store lost it), then the folder opened again: key-lost mode.
/// The key file, to put back.
fn lose_the_key(a: &mut Node, root: &Path) -> (PathBuf, Vec<u8>) {
    let active = a.device().identities().into_iter().find(|i| i.active).expect("the active identity");
    let wall = a.clock.wall().max(real_now_ms());
    a.deck.shutdown().expect("a clean shutdown");
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let key = a.data.with_file_name("taskdeck_data.testkeys").join(format!("{}-{}.testkey", hex(&active.board_id), hex(&active.dev)));
    let bytes = std::fs::read(&key).expect("the current identity's key");
    std::fs::remove_file(&key).expect("the current identity's key removed");
    *a = Node::open(root, a.name, wall);
    assert_eq!(a.device().mode(), Mode::KeyLost);
    (key, bytes)
}

/// H21-B: the same failure, then this computer's key for the current board
/// is lost: the open says so and names only "Abandon", which the key-lost
/// section shows (a reset cannot close the board it replaces without it).
/// Third review, the owner's way on (lost-device.md section D): Abandon,
/// then "Pair this machine again" from a device on the board, which in
/// key-lost mode joins as a new device (it was `re_pair`, refused there
/// with `device/wrong_mode`), then Reset trust again from this computer,
/// which has a key again.
#[test]
fn a_reset_trust_that_failed_halfway_then_the_key_is_lost() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");
    let old_board = active_board(&a);
    reset_that_fails_halfway(&mut a, &mut new);
    lose_the_key(&mut a, root.path());
    assert!(a.opened.iter().any(|m| m == Unfinished::KeyLost.open_warning()), "{:?}", a.opened);
    assert!(!a.opened.iter().any(|m| m.contains("Finish")), "no Finish in key-lost mode: {:?}", a.opened);
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::KeyLost));
    assert_eq!(Unfinished::KeyLost.finish_button(), None);
    assert_eq!(abandon(&a, Unfinished::KeyLost), Unfinished::KeyLost.abandoned_line());
    assert_eq!(deck_sync::unfinished(a.device()), None);
    assert!(!a.data.join("sync").join("pending.tds").exists(), "pending.tds removed");
    assert_eq!(a.device().mode(), Mode::KeyLost, "the current identity is as it was");
    assert_eq!(old.fence_of(&old_board), None, "no Fence: the current board is open");
    // Pair this machine again, from the laptop, which is still on the board.
    pair_with(&mut b, &mut a, "desk", true);
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!(active_board(&a), old_board, "back on the current board, as a new device");
    assert!(a.has_item("Before the reset"));
    // Reset trust again, from this computer: it begins (a sheet is shown).
    new.start_again();
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => drop(flow),
        other => panic!("a Reset trust after pairing again: {other:?}"),
    }
    a.deck.shutdown().expect("a clean shutdown");
    b.deck.shutdown().expect("a clean shutdown");
}

/// H21-B, third review, note 1 (the first try, `finish`): the board edited
/// after a Reset trust's sheet was printed. "Create the new board" refuses
/// before anything is kept or sent (it created the new board and closed
/// the current one, whose edit the new board did not have); nothing waits,
/// the edit is on the current board, which stays open, and a new Reset
/// trust begins.
#[test]
fn a_reset_trust_whose_board_changed_after_its_sheet_is_refused_before_it_sends() {
    let old = Standby::start();
    let new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let old_board = active_board(&a);
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => flow,
        other => panic!("reset_trust: {other:?}"),
    };
    let sheet = flow.sheet();
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    drop(sheet);
    a.add("After the sheet");
    a.flows.finish_create(flow);
    let e = match a.flows.wait(Duration::from_secs(120)) {
        Some(Done::Created(Err(e))) => e,
        other => panic!("finish: {other:?}"),
    };
    assert_eq!(e.code, deck_sync::RESET_OUTDATED);
    assert_eq!(deck_sync::unfinished(a.device()), None, "nothing waits: nothing was kept");
    let line = deck_sync::reset_failed_line(&e, false);
    assert!(line.contains("Nothing was sent") && line.contains("Reset trust again"), "{line}");
    assert_eq!(old.fence_of(&old_board), None, "no Fence: the current board is open");
    settle(&mut [&mut a], 30_000, "the edit confirmed", |n| synced(&n[0].status()) && confirmed_holds(n[0], "After the sheet"));
    assert_eq!(active_board(&a), old_board);
    assert!(a.has_item("After the sheet"));
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => drop(flow),
        other => panic!("a Reset trust again: {other:?}"),
    }
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B, third review, notes 1, 2 and 5: "Finish the new board" while the
/// current board's relay is down. The new board is created, the close is
/// sent and cannot end: an edit made meanwhile is refused (it would be on
/// neither board), and after 600,000 ms Finish says the close may still
/// end. Once that relay is back the close ends; Finish again sends no
/// second close (before, it sent one, which the engine refused while the
/// first ran, `engine/op_busy`, and which never ended once the board was
/// fenced) and ends on the new board, which the old relay's Fence names.
#[test]
fn a_reset_trust_whose_close_timed_out_then_finish_again() {
    let mut old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let old_board = active_board(&a);
    let address = reset_that_fails_halfway(&mut a, &mut new);
    new.start_again();
    old.stop();
    start_finish(&a, Unfinished::Reset, new.create_secret());
    settle(&mut [&mut a], 2_000, "the close begun", |n| deck_sync::unfinished(n[0].device()) == Some(Unfinished::Closing));
    let during = Command::Add { name: "During the close".into(), deadline: None, importance: Some(1), is_event: false, time_importance: None };
    let refused = a.deck.apply(during.clone()).map(|_| ()).map_err(|e| (e.status, e.message));
    assert!(matches!(&refused, Err((409, m)) if m.contains("Reset trust")), "an edit during the close is refused: {refused:?}");
    let (result, line) = finish_answer(&mut a, Unfinished::Reset).expect("Finish answers after 600,000 ms");
    assert_eq!(result.as_ref().map_err(|e| e.code), Err("device/close_failed"), "{line}");
    assert!(line.contains("may still end"), "the close is said to be running: {line}");
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Closing), "Finish only, no Abandon");
    assert!(!Unfinished::Closing.abandon_offered());
    assert_eq!(a.deck.apply(during.clone()).map(|_| ()).map_err(|e| e.status), Err(409), "still refused");
    old.start_again();
    settle(&mut [&mut a], 2_000, "the close ended", |n| {
        n[0].status().engine.as_ref().is_some_and(|e| e.moving.is_some() && e.ops.is_empty())
    });
    assert_fenced_to(&old, &old_board, &address);
    assert_eq!(a.deck.apply(during.clone()).map(|_| ()).map_err(|e| e.status), Err(409), "refused until the new board is active");
    // Fourth review: a restart while the new board's key cannot be read
    // (the key store unavailable): what waits is not known, and edits are
    // still refused (before, they queued behind the Fence and were dropped
    // at step 10). With the key back, Finish goes on.
    let current = a.device().identities().into_iter().find(|i| i.active).expect("the current identity");
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let current_key = format!("{}-{}.testkey", hex(&current.board_id), hex(&current.dev));
    let keys = a.data.with_file_name("taskdeck_data.testkeys");
    let key = std::fs::read_dir(&keys)
        .expect("the test key store")
        .map(|e| e.expect("a key").path())
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy() != current_key))
        .expect("the new board's key");
    let bytes = std::fs::read(&key).expect("the new board's key");
    std::fs::remove_file(&key).expect("the key out of reach");
    a.restart();
    assert_eq!(a.device().pending_kind(), Some(taskdeck_device::PendingKind::Unreadable));
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Closing));
    assert_eq!(a.deck.apply(during).map(|_| ()).map_err(|e| e.status), Err(409), "refused with the key out of reach");
    let typed = a.device().set_notes_draft("Typed with the key out of reach".into());
    assert_eq!(typed.err().map(|e| e.code), Some("device/create_in_progress"));
    std::fs::write(&key, &bytes).expect("the key back");
    a.restart();
    assert_eq!(a.device().pending_kind(), Some(taskdeck_device::PendingKind::Reset));
    let (result, line) = finish_with(&mut a, Unfinished::Closing, new.create_secret());
    assert_eq!(result.as_deref(), Ok(address.as_str()), "{line}");
    assert!(line.starts_with("Trust was reset"), "{line}");
    assert_eq!(deck_sync::unfinished(a.device()), None);
    settle(&mut [&mut a], 30_000, "the new board", |n| synced(&n[0].status()));
    assert_eq!(a.status().relay_address.as_deref(), Some(address.as_str()));
    assert!(a.has_item("Before the reset"), "the current board's items, carried");
    assert!(!a.has_item("During the close"), "the refused edit is on no board");
    a.add("After the reset");
    settle(&mut [&mut a], 30_000, "an edit on the new board", |n| synced(&n[0].status()) && confirmed_holds(n[0], "After the reset"));
    a.deck.shutdown().expect("a clean shutdown");
}

/// A settle that runs long (on CI, the test above: its last edit refused
/// with `engine/clock_unconfirmed`): 130 turns of 30 s, more than the hour
/// a device's clock may run ahead of its relay's (engine.md §27.2). The
/// clock stays within `LEAD_MS` of real time, the relay's clock, and the
/// device still composes.
#[test]
fn a_long_settle_keeps_the_clock_within_an_hour_of_the_relays() {
    let relay = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &relay);
    let mut turns = 0;
    settle(&mut [&mut a], 30_000, "130 turns", |_| {
        turns += 1;
        turns > 130
    });
    let lead = a.clock.wall() - real_now_ms();
    assert!(lead < 3_600_000, "the clock runs {lead} ms ahead of real time");
    a.add("After a long settle");
    settle(&mut [&mut a], 30_000, "the edit confirmed", |n| synced(&n[0].status()) && confirmed_holds(n[0], "After a long settle"));
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B, third review, note 3: a Reset trust that waits after a key-lost
/// Forget (local-only mode) is offered as what it is: Abandon only (it was
/// "Finish creating", whose `resume_create` fails with `device/wrong_mode`).
#[test]
fn a_reset_trust_that_waits_with_no_board_is_only_abandoned() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    reset_that_fails_halfway(&mut a, &mut new);
    lose_the_key(&mut a, root.path());
    let active = a.device().identities().into_iter().find(|i| i.active).expect("the key-lost identity");
    a.device().forget_identity(active.board_id, active.dev).expect("Forget the old identity");
    assert_eq!(a.device().mode(), Mode::LocalOnly);
    assert_eq!(a.device().pending_kind(), Some(taskdeck_device::PendingKind::Reset));
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Stranded));
    assert_eq!(Unfinished::Stranded.finish_button(), None, "no Finish creating");
    assert!(!deck_sync::create_pending(a.device()), "not the create row");
    new.start_again();
    let refused = a.device().resume_create(Zeroizing::new(new.create_secret().to_string()));
    assert_eq!(refused.err().map(|e| e.code), Some("device/wrong_mode"), "what a Finish would have met");
    a.restart();
    assert!(a.opened.iter().any(|m| m == Unfinished::Stranded.open_warning()), "{:?}", a.opened);
    assert!(!a.opened.iter().any(|m| m.contains("Finish")), "{:?}", a.opened);
    assert_eq!(abandon(&a, Unfinished::Stranded), Unfinished::Stranded.abandoned_line());
    assert_eq!(deck_sync::unfinished(a.device()), None, "Create and Join are offered again");
    a.deck.shutdown().expect("a clean shutdown");
}

/// H21-B, third review, note 3: a create that waits while this computer
/// syncs a board (begun in key-lost mode, then the key came back) is
/// offered as what it is: Abandon only (it was "Finish the new board",
/// whose `resume_create` fails with `device/wrong_mode`); in key-lost mode
/// it is "Finish creating", which can finish it there.
#[test]
fn a_create_that_waits_in_synced_mode_is_only_abandoned() {
    let old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let (key, bytes) = lose_the_key(&mut a, root.path());
    let request = taskdeck_device::CreateRequest {
        relay_host: new.url().to_string(),
        create_secret: Zeroizing::new(new.create_secret().to_string()),
        source: taskdeck_device::CreateSource::Empty,
        device_name: "desk".into(),
    };
    let mut flow = a.device().begin_create(request).expect("a create in key-lost mode");
    let sheet = flow.sheet();
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    drop(sheet);
    new.stop();
    assert_eq!(flow.finish().err().map(|e| e.code), Some("device/create_failed"), "no relay answered");
    assert_eq!(a.device().pending_kind(), Some(taskdeck_device::PendingKind::Create));
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Create), "key-lost mode can finish a create");
    // The key comes back: synced mode, the create still waiting.
    a.deck.shutdown().expect("a clean shutdown");
    std::fs::write(&key, &bytes).expect("the key put back");
    let wall = a.clock.wall().max(real_now_ms());
    a = Node::open(root.path(), "desk", wall);
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Stranded));
    assert!(a.opened.iter().any(|m| m == Unfinished::Stranded.open_warning()), "{:?}", a.opened);
    new.start_again();
    let refused = a.device().resume_create(Zeroizing::new(new.create_secret().to_string()));
    assert_eq!(refused.err().map(|e| e.code), Some("device/wrong_mode"), "what a Finish would have met");
    assert_eq!(abandon(&a, Unfinished::Stranded), Unfinished::Stranded.abandoned_line());
    assert_eq!(deck_sync::unfinished(a.device()), None);
    settle(&mut [&mut a], 30_000, "the board still syncs", |n| synced(&n[0].status()));
    assert!(a.has_item("Before the reset"));
    a.deck.shutdown().expect("a clean shutdown");
}

/// A create whose activation was cut between its two writes: `active.tds`
/// names the new identity and `pending.tds` still does. The create is done.
/// Before, the app said it waited and offered only Abandon, which removed the
/// active board's folder and key.
#[test]
fn an_activation_cut_before_its_last_write_leaves_nothing_to_abandon() {
    let relay = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &relay);
    let id = a.device().identities().into_iter().find(|i| i.active).expect("the active identity");
    let wall = a.clock.wall().max(real_now_ms());
    a.deck.shutdown().expect("a clean shutdown");
    taskdeck_device::store::write_pending(&taskdeck_device::OsFiles, &a.data, &id.board_id, &id.dev).expect("pending.tds");
    a = Node::open(root.path(), "desk", wall);
    assert_eq!(a.device().mode(), Mode::Synced);
    assert_eq!((a.device().create_pending(), deck_sync::unfinished(a.device())), (false, None), "nothing waits");
    assert!(!a.data.join("sync").join("pending.tds").exists(), "the activation's last step, made up for");
    // The same with the folder open: an Abandon finds nothing to remove.
    taskdeck_device::store::write_pending(&taskdeck_device::OsFiles, &a.data, &id.board_id, &id.dev).expect("pending.tds");
    a.device().abandon_create().expect("nothing to abandon");
    assert_eq!(a.device().identities().iter().filter(|i| i.active).count(), 1, "the active identity is there");
    settle(&mut [&mut a], 30_000, "the board still syncs", |n| synced(&n[0].status()));
    assert!(a.has_item("Before the reset"));
    a.deck.shutdown().expect("a clean shutdown");
    // Without the key too: key-lost mode, and still nothing to abandon.
    a = Node::open(root.path(), "desk", a.clock.wall().max(real_now_ms()));
    let _ = lose_the_key(&mut a, root.path());
    assert!(!a.device().create_pending());
    a.deck.shutdown().expect("a clean shutdown");
}

/// Waits in real time, the node's clock standing still, until `done` holds
/// (a step of the sync thread that needs no timer, such as a sent close).
fn until_still(n: &Node, what: &str, mut done: impl FnMut(&Node) -> bool) {
    let end = Instant::now() + SETTLE;
    while !done(n) {
        assert!(Instant::now() < end, "{what}: not reached in {SETTLE:?}");
        let since = n.device().changes().any;
        n.device().wait_for_change(since, 50);
    }
}

/// H21-B, fourth review, blocking note 1: "Finish the new board" once the
/// current board's close has begun, after another device's edit reached the
/// old relay ahead of this computer's Fence. The close timed out (the old
/// relay was down); the laptop's edit then went in first and this computer
/// took it in, so its confirmed board is no longer the new board's genesis,
/// and the Fence was accepted after it. Before, every Finish then refused
/// with `device/reset_outdated` on the caller's thread, before the close's
/// own outcome was looked at, while the row offered no Abandon: nothing
/// could end the flow. Now the close decides, and Finish ends on the new
/// board (the laptop's edit stays on the old board only, as §18.6 says of
/// other devices' edits confirmed before the Fence). Blocking note 2, its
/// timer half: a notes draft typed and undone before Finish (so the board
/// is unchanged and Finish goes on) is flushed by the 30 s timer during the
/// close; before, that refused flush dropped its unflushed mark silently and
/// a later flush answered `None`; now each flush answers the refusal, and a
/// notepad edit during the close is refused rather than lost at step 10.
#[test]
fn a_reset_trust_whose_close_began_then_another_device_edits_then_finish_again() {
    let mut old = Standby::start();
    let mut new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let mut b = Node::open(root.path(), "laptop", real_now_ms());
    pair(&mut a, &mut b, "laptop");
    let old_board = active_board(&a);
    let address = reset_that_fails_halfway(&mut a, &mut new);
    new.start_again();
    old.stop();
    let notes = a.device().view().board().notes.clone();
    a.device().set_notes_draft(format!("{notes}Typed then undone")).expect("a notepad edit before Finish");
    a.device().set_notes_draft(notes.clone()).expect("the edit undone");
    start_finish(&a, Unfinished::Reset, new.create_secret());
    until_still(&a, "the close begun", |n| deck_sync::unfinished(n.device()) == Some(Unfinished::Closing));
    // The 30 s flush, during the close: refused, and the draft stays unflushed.
    a.clock.advance(31_000);
    let refused = |r: Result<Option<taskdeck_device::Submitted>, taskdeck_device::DeviceError>| r.err().map(|e| e.code);
    assert_eq!(refused(a.device().flush_notes_draft()), Some("device/create_in_progress"), "a flush during the close");
    assert_eq!(refused(a.device().flush_notes_draft()), Some("device/create_in_progress"), "and again: nothing was dropped");
    let typed = a.device().set_notes_draft(format!("{notes}Typed during the close"));
    assert_eq!(typed.err().map(|e| e.code), Some("device/create_in_progress"), "a notepad edit during the close");
    let (result, line) = finish_answer(&mut a, Unfinished::Reset).expect("Finish answers after 600,000 ms");
    assert_eq!(result.as_ref().map_err(|e| e.code), Err("device/close_failed"), "{line}");
    assert!(line.contains("may still end"), "{line}");
    // The old relay back: the laptop's edit goes in while this computer's
    // clock stands still (it reconnects on its own timers), then the close ends.
    old.start_again();
    b.add("From the laptop");
    settle(&mut [&mut b], 30_000, "the laptop's edit confirmed", |n| confirmed_holds(n[0], "From the laptop"));
    settle(&mut [&mut a], 2_000, "the close ended", |n| {
        n[0].status().engine.as_ref().is_some_and(|e| e.moving.is_some() && e.ops.is_empty())
    });
    assert_fenced_to(&old, &old_board, &address);
    assert!(confirmed_holds(&a, "From the laptop"), "the confirmed board changed ahead of the Fence");
    assert_eq!(deck_sync::unfinished(a.device()), Some(Unfinished::Closing), "Finish only, no Abandon");
    let (result, line) = finish_with(&mut a, Unfinished::Closing, new.create_secret());
    assert_eq!(result.as_deref(), Ok(address.as_str()), "{line}");
    assert_eq!(deck_sync::unfinished(a.device()), None);
    settle(&mut [&mut a], 30_000, "the new board", |n| synced(&n[0].status()));
    assert_eq!(a.status().relay_address.as_deref(), Some(address.as_str()));
    assert!(a.has_item("Before the reset"), "the current board's items, carried");
    assert!(!a.has_item("From the laptop"), "another device's edit before the Fence stays on the old board");
    assert!(!a.device().view().board().notes.contains("Typed"), "no notes text was taken in");
    a.deck.shutdown().expect("a clean shutdown");
    b.deck.shutdown().expect("a clean shutdown");
}

/// H21-B, fourth review, blocking note 2, its draft half: notes typed after
/// a Reset trust's sheet and not yet flushed are on neither board once the
/// new identity is activated (step 10 starts without the old one's draft).
/// "Create the new board" now refuses before anything is kept or sent, as
/// for any other change since the sheet; before, it went on and the text
/// was gone without a word. The notes are then saved to the current board.
#[test]
fn a_reset_trust_with_notes_not_yet_saved_is_refused_before_it_sends() {
    let old = Standby::start();
    let new = Standby::start();
    let root = tempfile::tempdir().expect("a temporary folder");
    let mut a = synced_with_an_item(root.path(), &old);
    let old_board = active_board(&a);
    a.flows.reset_trust(a.device(), new.url(), Zeroizing::new(new.create_secret().to_string()), "desk");
    let mut flow = match a.flows.wait(Duration::from_secs(60)) {
        Some(Done::ResetBegun(Ok(flow))) => flow,
        other => panic!("reset_trust: {other:?}"),
    };
    let sheet = flow.sheet();
    deck_sync::confirm_sheet(&mut flow, Zeroizing::new(sheet.seed_groups.to_string())).expect("the sheet retyped");
    drop(sheet);
    a.device().set_notes_draft("Notes typed after the sheet".into()).expect("a notepad edit");
    a.flows.finish_create(flow);
    let e = match a.flows.wait(Duration::from_secs(120)) {
        Some(Done::Created(Err(e))) => e,
        other => panic!("finish: {other:?}"),
    };
    assert_eq!(e.code, deck_sync::RESET_OUTDATED);
    assert_eq!(deck_sync::unfinished(a.device()), None, "nothing waits: nothing was kept");
    assert_eq!(old.fence_of(&old_board), None, "no Fence: the current board is open");
    assert_eq!(a.device().notes_draft().map(|d| d.text).as_deref(), Some("Notes typed after the sheet"), "the draft stays");
    a.device().flush_notes_draft().expect("the notes saved");
    settle(&mut [&mut a], 30_000, "the notes confirmed", |n| synced(&n[0].status()) && confirmed_holds(n[0], "Notes typed after the sheet"));
    assert_eq!(active_board(&a), old_board);
    a.deck.shutdown().expect("a clean shutdown");
}

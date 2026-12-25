//! Planning by hand, held to the prototype and to the handover's own list
//! (`1-board.md` §2, "Done when").

use serde_json::{Value, json};

use super::*;
use crate::plan::{Cadence, Calendar, Change, DayType, Event, Horizon, JobPiece, Settings};

const ALL: Parts = Parts { kinds: true, quiet: true, follow_up: true };

/// A board that is played on: the plan, what is done on it, and the one step
/// back.
struct Table {
    plan: Plan,
    order: Vec<u64>,
    desk: Desk,
    undo: Option<(Vec<Edit>, Plan, Option<u64>)>,
}

impl Table {
    fn new(plan: Plan) -> Table {
        let order = plan.tasks.iter().map(|task| task.id).collect();
        Table { plan, order, desk: Desk::default(), undo: None }
    }

    /// Does what the window does with what came of a key: carries the edits
    /// out, and keeps what takes them back.
    fn take(&mut self, act: Act, selected: Option<u64>) {
        match act {
            Act::Edit(edits) => {
                let before = self.plan.clone();
                self.plan.carry_out(&edits);
                self.undo = Some((edits, before, selected));
            }
            Act::Undo => match self.undo.take() {
                Some((_, before, selected)) => {
                    self.plan = before;
                    self.desk.selected = selected;
                    self.desk.say("Taken back");
                }
                None => self.desk.say("Nothing to take back"),
            },
            Act::Shown | Act::Nothing => {}
        }
        self.desk.follow(&Scene { plan: &self.plan, order: &self.order, parts: ALL });
    }

    fn press(&mut self, key: Press) {
        let selected = self.desk.selected;
        let act = self.desk.press(&Scene { plan: &self.plan, order: &self.order, parts: ALL }, key);
        self.take(act, selected);
    }

    fn keys(&mut self, keys: &[Press]) {
        keys.iter().for_each(|key| self.press(*key));
    }

    fn type_keys(&mut self, keys: &str) {
        keys.chars().for_each(|key| self.press(Press::Key(key)));
    }

    fn click(&mut self, on: Hit) {
        let selected = self.desk.selected;
        let act = self.desk.click(&Scene { plan: &self.plan, order: &self.order, parts: ALL }, on);
        self.take(act, selected);
    }

    fn choose(&mut self, item: Item, choice: Choice) {
        let selected = self.desk.selected;
        let act = self.desk.choose(&Scene { plan: &self.plan, order: &self.order, parts: ALL }, item, choice);
        self.take(act, selected);
    }

    /// Drags what is under the pointer to a minute of a day.
    fn drag(&mut self, on: Hit, minute: i32, under: Under) -> Drag {
        let scale = Scale::new(self.plan.window());
        let scene = Scene { plan: &self.plan, order: &self.order, parts: ALL };
        let mut drag = Drag::begin(&scene, on, self.desk.selected, &scale).expect("it can be dragged");
        drag.over(&scene, &scale, scale.across(minute as f32), under);
        let selected = self.desk.selected;
        let act = self.desk.release(&scene, &drag);
        self.take(act, selected);
        drag
    }

    fn said(&self) -> &str {
        self.desk.said.as_ref().map_or("", |said| &said.text)
    }

    /// Where the hand is: day, start and end.
    fn hand(&self) -> Option<(i32, i32, i32)> {
        self.desk.hand.as_ref().map(|hand| (hand.day, hand.start, hand.end))
    }

    /// The blocks of a task by their time.
    fn blocks(&self, task: u64) -> Vec<(i32, i32, i32)> {
        let mut blocks: Vec<_> = self.plan.blocks.iter().filter(|block| block.task == task && block.gone.is_none()).map(|block| (block.day, block.start, block.end)).collect();
        blocks.sort_unstable();
        blocks
    }

    fn block(&self, day: i32, start: i32) -> &Block {
        self.plan.blocks.iter().find(|block| (block.day, block.start) == (day, start)).unwrap_or_else(|| panic!("a block on day {day} at {}", clock(start)))
    }
}

/// Friday, 13:13. Tomorrow has a market from 12 to 14 and a film at 20; three
/// tasks, of which the first needs two hours and the second 45 minutes; the
/// third has no estimate.
fn table() -> Table {
    let mut plan = Plan::new(chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(), 793, Settings::default());
    let calendar = |name: &str, letters: &str, work| Calendar { name: name.into(), letters: letters.into(), colour: [0; 3], work };
    plan.calendars = vec![calendar("Mine", "ME", false), calendar("Routines", "RT", false), calendar("Work", "WK", true)];
    let task = |id, name: &str, estimate, due| Task { estimate, due, horizon: Horizon::Week, ..Task::new(id, name) };
    plan.tasks = vec![task(1, "report", Some(120), Some((1, 1260))), task(2, "letters", Some(45), None), task(3, "ideas", None, None)];
    plan.events = vec![Event::new(EventId::Item(11), 1, 720, 840, "market", 0), Event::new(EventId::Feed(12), 1, 1200, 1320, "film", 0)];
    let mut sleep = Event::new(EventId::Item(13), 1, 1380, 1440, "sleep", 1);
    (sleep.routine, sleep.repeats) = (Some(Cadence::Daily), true);
    plan.events.push(sleep);
    plan.key_blocks();
    Table::new(plan)
}

fn press_named(name: &str) -> Press {
    match name {
        "ArrowRight" => Press::Right,
        "ArrowLeft" => Press::Left,
        "ArrowUp" => Press::Up,
        "ArrowDown" => Press::Down,
        "Tab" => Press::Tab,
        "S-Tab" => Press::BackTab,
        "{" => Press::Shorter,
        "}" => Press::Longer,
        "Enter" | " " => Press::Enter,
        "Escape" => Press::Escape,
        "Delete" => Press::Remove,
        "PageDown" => Press::Further,
        "PageUp" => Press::Nearer,
        other => Press::Key(other.chars().next().expect("a key")),
    }
}

/// Twenty invented boards on which the prototype was played, 46 random keys
/// each, with its state after every key: the block in hand, the selection,
/// what is in view, the picked item, the question, and all blocks. Played here
/// it is the same.
#[test]
fn played_keys_do_what_they_do_in_the_prototype() {
    let played: Vec<Value> = serde_json::from_str(include_str!("played.json")).unwrap();
    let int = |value: &Value| value.as_i64().unwrap() as i32;
    for board in &played {
        let mut plan = crate::plan::tests::plan_of(board);
        // The file has the events by name; what it lists as busy has none.
        plan.events.retain(Event::is_zone);
        for (n, e) in board["events"].as_array().unwrap().iter().enumerate() {
            let mut event = Event::new(EventId::Item(100 + n as u64), int(&e["d"]), int(&e["s"]), int(&e["e"]), e["name"].as_str().unwrap(), usize::from(e["cal"] == "work"));
            event.backdrop = e.get("backdrop").is_some();
            plan.events.push(event);
        }
        plan.key_blocks();
        let ids: std::collections::HashMap<String, u64> = plan.tasks.iter().map(|task| (task.name.clone(), task.id)).collect();
        let names: std::collections::HashMap<u64, String> = ids.iter().map(|(name, id)| (*id, name.clone())).collect();
        let mut table = Table::new(plan);
        let mut state = serde_json::Map::new();
        let mut keys = Vec::new();
        for step in board["play"].as_array().unwrap() {
            let (key, last) = (step[0].as_str().unwrap(), state.clone());
            for (name, value) in step.get(6).and_then(Value::as_object).into_iter().flatten() {
                state.insert(name.clone(), value.clone());
            }
            table.order = state["order"].as_array().unwrap().iter().map(|name| ids[name.as_str().unwrap()]).collect();
            table.press(press_named(key));
            keys.push(key);
            let at = format!("{} after {keys:?}", board["id"]);
            let plan = &table.plan;
            let named = |id: u64| names[&id].as_str();
            let picked = table.desk.picked.map(|item| match item {
                Item::Event(id) => plan.event(id).map(|event| format!("{}@{}@{}", event.title, event.day, event.start)),
                Item::Block(id) => plan.block(id).map(|block| format!("{}@{}@{}", named(block.task), block.day, block.start)),
            });
            let view = table.desk.view;
            let ours = json!([
                table.desk.hand.as_ref().map(|hand| json!([named(hand.task), hand.day, hand.start, hand.end])),
                table.desk.selected.map(named),
                [json!(view.front), json!(view.back), json!(view.weeks_on)],
                picked,
                table.desk.asking,
            ]);
            assert_eq!(ours.as_array().unwrap()[..], step.as_array().unwrap()[1..6], "{at}");
            let mut blocks: Vec<&Block> = plan.blocks.iter().filter(|block| block.gone.is_none()).collect();
            blocks.sort_by_key(|block| (block.day, block.start, named(block.task).to_string(), block.end));
            let blocks: Vec<Value> = blocks
                .iter()
                .map(|b| json!([named(b.task), b.day, b.start, b.end, format!("{}{}{}", if b.done { "d" } else { "" }, if b.kept { "k" } else { "" }, if b.by_planner { "p" } else { "" })]))
                .collect();
            assert_eq!(json!(blocks), state["blocks"], "{at}: was {:?}", last.get("blocks"));
            let real = || plan.events.iter().filter(|event| !event.is_zone());
            let mut marks: Vec<String> = real().filter(|e| e.star || e.backdrop).map(|e| format!("{}@{}@{}{}{}", e.title, e.day, e.start, if e.star { "*" } else { "" }, if e.backdrop { "~" } else { "" })).collect();
            marks.sort();
            assert_eq!((json!(marks), json!(real().count())), (state["marks"].clone(), state["events"].clone()), "{at}");
        }
    }
}

/// `p` puts the selected task where the outline is; the rest of it comes in
/// hand at once, and when all of it is planned the next one is selected.
#[test]
fn a_task_is_planned_with_the_keys() {
    let mut t = table();
    t.type_keys("j");
    assert_eq!(t.desk.selected, Some(1));
    let scene = Scene { plan: &t.plan, order: &t.order, parts: ALL };
    assert_eq!(t.desk.preview(&scene), Some((0, (795, 915))));
    t.type_keys("p");
    assert_eq!((t.desk.mode(), t.hand()), (Mode::Hand, Some((0, 795, 915))));
    assert_eq!(t.desk.preview(&Scene { plan: &t.plan, order: &t.order, parts: ALL }), None, "it is in hand now");
    t.keys(&[Press::Shorter, Press::Shorter, Press::Shorter, Press::Shorter, Press::Enter]);
    assert_eq!(t.blocks(1), [(0, 795, 855)]);
    assert_eq!(t.said(), "Planned report · Fri 18 13:15–14:15");
    assert_eq!(t.hand(), Some((0, 870, 930)), "the other hour, with room to breathe");
    t.press(Press::Enter);
    assert_eq!(t.blocks(1), [(0, 795, 855), (0, 870, 930)]);
    assert_eq!((t.hand(), t.desk.selected, t.desk.view.front), (None, Some(2), Some(0)), "the day stays in front, the next task is up");
    // A task without an estimate gets an hour, and is planned with it.
    t.keys(&[Press::Down, Press::Enter]);
    assert_eq!(t.hand(), Some((0, 940 / 15 * 15 + 15, 1005)));
    t.press(Press::Enter);
    assert_eq!(t.desk.selected, Some(2), "past the last task is the first that needs time");
}

/// A week planned without the mouse, and all of it taken back, a step at a
/// time.
#[test]
fn a_week_is_planned_without_the_mouse() {
    let mut t = table();
    let mut steps = Vec::new();
    for keys in [
        vec![Press::Key('j'), Press::Key('p'), Press::Down, Press::Enter],
        vec![Press::Enter],
        vec![Press::Key('j'), Press::Key('p'), Press::Down, Press::Down, Press::Right, Press::Enter],
        vec![Press::Key('t'), Press::Key('l'), Press::Tab, Press::Key('b')],
        vec![Press::Key('b'), Press::Key('2'), Press::Longer, Press::Enter],
        vec![Press::Key('t'), Press::Key('k'), Press::Key('x')],
    ] {
        let before = t.plan.clone();
        let undo = t.undo.take();
        t.keys(&keys);
        if let Some((edits, _, _)) = &t.undo {
            steps.push((before, edits.clone(), t.plan.clone()));
        } else {
            t.undo = undo;
        }
    }
    assert!(steps.len() >= 4, "{} changes", steps.len());
    for (before, edits, after) in steps.iter().rev() {
        assert_ne!(before.blocks.len() + before.tasks.len(), 0);
        if edits.iter().any(|edit| matches!(edit, Edit::Finish(_))) {
            continue; // the archive's part of it is tested on a real board (`write`)
        }
        let mut back = after.clone();
        back.carry_out(&edits.iter().rev().map(Edit::inverse).collect::<Vec<_>>());
        assert!(back.block_edits(before).is_empty(), "{edits:?}");
        assert_eq!(back.events, before.events);
    }
}

/// `u` takes back the last change and what was selected, once.
#[test]
fn one_step_is_taken_back() {
    let mut t = table();
    let before = t.plan.clone();
    t.type_keys("jp");
    t.press(Press::Enter);
    assert_eq!(t.desk.selected, Some(2));
    t.type_keys("u");
    assert_eq!((t.said(), t.desk.selected), ("Taken back", Some(1)));
    assert_eq!(t.plan.blocks, before.blocks);
    t.type_keys("u");
    assert_eq!(t.said(), "Nothing to take back");
}

/// The keys of a block in hand: a quarter at a time, over an edge into the
/// next stretch, by its number, and from day to day.
#[test]
fn a_block_in_hand_moves_through_free_time() {
    let mut t = table();
    t.type_keys("jlp");
    assert_eq!(t.hand(), Some((1, 480, 600)));
    t.keys(&[Press::Right, Press::Right]);
    assert_eq!(t.hand(), Some((1, 510, 630)));
    t.press(Press::Tab);
    assert_eq!(t.hand(), Some((1, 840, 960)), "after the market; by hand it may touch");
    t.press(Press::Left);
    assert_eq!(t.hand(), Some((1, 600, 720)), "over the edge: at the end of the one before");
    t.type_keys("3");
    assert_eq!(t.hand(), Some((1, 1320, 1380)), "as long as the stretch allows");
    t.press(Press::Tab);
    assert_eq!(t.said(), "No later gap on this day · ↓ goes to the next day");
    t.type_keys("2");
    assert_eq!(t.hand(), Some((1, 840, 960)), "and its length again in a longer one");
    t.press(Press::Longer);
    t.press(Press::Down);
    assert_eq!(t.hand(), Some((2, 840, 975)), "the same time on the next day");
    t.keys(&[Press::Up, Press::Up]);
    assert_eq!(t.hand(), Some((0, 840, 975)));
    t.press(Press::Up);
    assert_eq!(t.hand(), Some((0, 840, 975)), "never into the past");
    t.press(Press::Escape);
    assert_eq!((t.hand(), t.plan.blocks.len()), (None, 0));
}

/// The numbers in the free stretches stay the same while a block is in hand,
/// also after part of it was dropped into one of them.
#[test]
fn the_gaps_keep_their_numbers() {
    let mut t = table();
    t.type_keys("jlp2");
    let numbers = |t: &Table| {
        let hand = t.desk.hand.clone().expect("a block in hand");
        stretches(&t.plan, &hand, 1).into_iter().map(|span| (t.desk.number_of(1, span).unwrap(), span)).collect::<Vec<_>>()
    };
    assert_eq!(numbers(&t), [(1, (480, 720)), (2, (840, 1200)), (3, (1320, 1380))]);
    t.keys(&[Press::Shorter; 5]);
    t.press(Press::Enter);
    assert_eq!(t.blocks(1), [(1, 840, 885)]);
    assert_eq!(t.hand(), Some((1, 900, 975)), "the rest is in hand");
    assert_eq!(numbers(&t), [(1, (480, 720)), (2, (885, 1200)), (3, (1320, 1380))], "3 is still 3");
    t.type_keys("1");
    t.press(Press::Enter);
    assert_eq!(t.desk.number_of(1, (840, 1200)), None, "forgotten with nothing in hand");
}

/// Two blocks of one task that touch become one; a pair made by "Split in two"
/// does not, until one of them is moved.
#[test]
fn blocks_of_one_task_that_touch_are_one() {
    let mut t = table();
    t.plan.blocks = vec![Block { by_planner: true, ..Block::new(1, 1, 1, 840, 900) }, Block { by_planner: true, ..Block::new(2, 1, 1, 960, 1020) }];
    t.plan.key_blocks();
    t.click(Hit::Block { id: t.block(1, 960).id, minute: 980.0, end: None });
    assert_eq!((t.hand(), t.desk.selected), (Some((1, 960, 1020)), Some(1)));
    t.keys(&[Press::Left, Press::Left, Press::Left, Press::Left, Press::Enter]);
    assert_eq!(t.blocks(1), [(1, 840, 960)]);
    assert!(!t.block(1, 840).by_planner, "moved by hand it is the user's");
    assert_eq!(t.undo.as_ref().unwrap().0.len(), 2, "one is taken back, the other moved");
    let item = Item::Block(t.block(1, 840).id);
    t.choose(item, Choice::Split);
    assert_eq!(t.blocks(1), [(1, 840, 900), (1, 900, 960)]);
    t.type_keys("u");
    assert_eq!(t.blocks(1), [(1, 840, 960)]);
}

/// The item cursor goes round events and blocks, today from what comes next,
/// and does with the picked one what its keys say.
#[test]
fn an_item_is_picked_and_worked_on() {
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 2, 0, 600, 645), Block::new(2, 1, 0, 900, 960), Block::new(3, 2, 1, 900, 945)];
    t.plan.key_blocks();
    t.press(Press::Tab);
    assert_eq!(t.desk.picked, Some(Item::Block(t.block(0, 900).id)), "not one that is over");
    t.press(Press::Tab);
    assert_eq!(t.desk.picked, Some(Item::Block(t.block(0, 600).id)), "and round");
    t.keys(&[Press::Escape, Press::Key('l'), Press::Tab]);
    assert_eq!(t.desk.picked, Some(Item::Event(EventId::Item(11))));
    t.type_keys("*");
    assert!(t.plan.event(EventId::Item(11)).unwrap().star);
    assert_eq!(t.desk.mode(), Mode::Picked, "it stays picked");
    t.type_keys("b");
    assert!(t.plan.event(EventId::Item(11)).unwrap().backdrop);
    // A calendar's event is only hidden, the user's own goes to the archive.
    t.keys(&[Press::Tab, Press::Tab, Press::Remove]);
    assert_eq!((t.said(), t.undo.as_ref().unwrap().0.clone()), ("Hidden on this desktop: film", vec![Edit::Hide(EventId::Feed(12), true)]));
    t.keys(&[Press::Tab, Press::Enter]);
    assert_eq!(t.hand(), Some((1, 900, 945)), "Enter lifts a block");
    t.keys(&[Press::Escape, Press::Tab, Press::Key('x')]);
    assert!(t.block(1, 900).done);
    assert_eq!(t.said(), "Done: letters · 45m");
    // Any other key lets go of the item and does what it always does.
    t.keys(&[Press::Tab, Press::Key('j')]);
    assert_eq!((t.desk.picked, t.desk.selected), (None, Some(3)), "the one after the block's");
}

/// A block whose time has passed is asked about until it is answered.
#[test]
fn an_ended_block_asks_what_happened() {
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 1, -1, 900, 960), Block::new(2, 1, 0, 600, 660), Block::new(3, 2, 0, 700, 745)];
    t.plan.key_blocks();
    t.type_keys("c");
    assert_eq!((t.desk.mode(), t.desk.asking), (Mode::Asking, Some(0)));
    t.type_keys("d");
    assert_eq!(t.said(), "Done: report · 1h");
    assert!(t.block(-1, 900).done);
    assert_eq!(t.desk.asking, Some(0), "the next one is up");
    t.type_keys("n");
    assert_eq!((t.blocks(1), t.hand()), (vec![(-1, 900, 960)], Some((0, 795, 855))), "not done: straight back in hand");
    t.press(Press::Enter);
    assert_eq!((t.blocks(1), t.hand()), (vec![(-1, 900, 960), (0, 795, 855)], None), "nothing follows it");
    t.type_keys("x");
    assert_eq!(t.said(), "Finished and archived: letters");
    assert!(t.plan.task(2).is_none());
    assert_eq!((t.desk.mode(), t.desk.asking), (Mode::Rest, None), "no more questions");
    t.type_keys("c");
    assert_eq!(t.said(), "No block is waiting for an answer");
}

/// A block an event has landed on is asked about, too: it can be planned
/// again, split around the event, or kept.
#[test]
fn an_overlapped_block_is_asked_about() {
    let overlapped = || {
        let mut t = table();
        t.plan.blocks = vec![Block { by_planner: true, ..Block::new(1, 1, 1, 690, 900) }];
        t.plan.key_blocks();
        t.type_keys("c");
        t
    };
    let mut t = overlapped();
    t.type_keys("s");
    assert_eq!(t.blocks(1), [(1, 690, 720), (1, 840, 900)]);
    assert_eq!(t.said(), "Split around it: 11:30–12:00 and 14:00–15:00 kept · 2h is back on report");
    assert!(t.plan.blocks.iter().all(|block| block.by_planner), "they are still the planner's");
    let mut t = overlapped();
    t.type_keys("d");
    assert_eq!((t.said(), t.desk.asking, t.blocks(1).len()), ("Kept where it is", None, 1));
    assert!(t.block(1, 690).kept);
    let mut t = overlapped();
    t.type_keys("n");
    assert_eq!(t.hand(), Some((1, 480, 690)), "on its own day");
    // A job task inside the job's hours is not overlapped by them.
    let mut t = table();
    let mut job = Event::new(EventId::Job(0), 1, 600, 960, "Office", 2);
    job.job = Some(JobPiece { of: DayType::Office, work: true });
    t.plan.events.push(job);
    t.plan.tasks[0].job = true;
    t.plan.blocks = vec![Block::new(1, 1, 1, 660, 780)];
    t.plan.key_blocks();
    t.type_keys("cs");
    assert_eq!(t.blocks(1), [(1, 660, 720)], "only the market is in the way");
}

/// The mouse: a click on a task selects it, on a free stretch plans it there,
/// on a block lifts it, on an event picks it, on a day brings it to the front.
#[test]
fn clicks_do_what_the_keys_do() {
    let mut t = table();
    let open = |day, minute: i32, compact, free| Hit::Open { day, minute: minute as f32, compact, free };
    t.click(open(1, 1000, false, Some((1, (840, 1200)))));
    assert!(t.plan.blocks.is_empty(), "nothing is selected");
    t.click(Hit::Task(1));
    t.click(open(1, 1000, false, Some((1, (840, 1200)))));
    assert_eq!(t.blocks(1), [(1, 840, 960)], "at the start of the stretch, as long as it needs");
    t.click(open(1, 1000, false, Some((1, (960, 1200)))));
    assert_eq!(t.said(), "All of report is planned · p moves its block, or drag across the hours to add time");
    t.click(Hit::Task(1));
    assert_eq!(t.desk.selected, None);
    t.click(Hit::Event { id: EventId::Item(11), day: 1, minute: 730.0, compact: false });
    assert_eq!(t.desk.picked, Some(Item::Event(EventId::Item(11))));
    t.click(Hit::Event { id: EventId::Item(11), day: 1, minute: 730.0, compact: false });
    assert_eq!(t.desk.picked, None);
    t.click(Hit::Event { id: EventId::Item(11), day: 1, minute: 730.0, compact: true });
    assert_eq!(t.desk.view.front, Some(1));
    t.click(open(5, 700, true, None));
    assert_eq!(t.desk.view.front, Some(5));
    // A block in hand goes where the click is, or says why not.
    t.click(Hit::Block { id: t.block(1, 840).id, minute: 850.0, end: None });
    t.click(open(1, 760, false, None));
    assert_eq!((t.said(), t.hand()), ("No free time there for it", Some((1, 840, 960))));
    t.click(open(2, 598, false, None));
    assert_eq!(t.blocks(1), [(2, 600, 720)]);
    t.click(Hit::Block { id: t.block(2, 600).id, minute: 650.0, end: None });
    t.click(Hit::Day(4));
    assert_eq!(t.hand(), Some((4, 600, 720)), "a click on another day takes it there");
}

/// Dragging: a block fits whole or not at all, a task takes what fits, ends
/// are pulled up to what is in the way, and over the list a block is unplanned.
#[test]
fn things_are_dragged() {
    let mut t = table();
    let drag = t.drag(Hit::Task(1), 1330, Under::Row { day: 1, compact: false });
    assert_eq!((t.blocks(1), drag.says.as_str()), (vec![(1, 1335, 1380)], "Sat 19 22:15–23:00 · 45m of 2h, rest stays in the list"));
    let grab = |t: &Table, day, start, minute: i32, end| Hit::Block { id: t.block(day, start).id, minute: minute as f32, end };
    let drag = t.drag(grab(&t, 1, 1335, 1350, None), 820, Under::Row { day: 1, compact: false });
    assert_eq!((drag.target, drag.says.as_str()), (None, "busy here"), "it would start in the market");
    assert_eq!(t.blocks(1), [(1, 1335, 1380)]);
    t.drag(grab(&t, 1, 1335, 1350, None), 915, Under::Row { day: 2, compact: false });
    assert_eq!(t.blocks(1), [(2, 900, 945)], "it keeps the place it was taken by");
    t.drag(grab(&t, 2, 900, 945, Some(End::End)), 1011, Under::Row { day: 2, compact: false });
    assert_eq!((t.blocks(1), t.said()), (vec![(2, 900, 1005)], "Now Sun 20 15:00–16:45, 1h45"));
    t.drag(grab(&t, 2, 900, 900, Some(End::Start)), 1300, Under::Row { day: 2, compact: false });
    assert_eq!(t.blocks(1), [(2, 990, 1005)], "never under a quarter of an hour");
    let drag = t.drag(grab(&t, 2, 990, 995, None), 1400, Under::Side);
    assert_eq!((t.blocks(1).len(), t.said(), drag.says.as_str()), (0, "Back in the list", "release to unplan"));
    // Across open time, for exactly that span and within the free stretch.
    t.desk.selected = Some(2);
    let open = Hit::Open { day: 1, minute: 1104.0, compact: false, free: Some((1, (840, 1200))) };
    t.drag(open, 1320, Under::Row { day: 1, compact: false });
    assert_eq!(t.blocks(2), [(1, 1110, 1200)]);
}

/// While an end is pulled the board shows the block as it would be.
#[test]
fn a_pulled_end_shows_at_once() {
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 1, 1, 840, 900)];
    t.plan.key_blocks();
    let scale = Scale::new(t.plan.window());
    let scene = Scene { plan: &t.plan, order: &t.order, parts: ALL };
    let mut drag = Drag::begin(&scene, Hit::Block { id: t.block(1, 840).id, minute: 899.0, end: Some(End::End) }, None, &scale).unwrap();
    drag.over(&scene, &scale, scale.across(1400.0), Under::Row { day: 1, compact: false });
    assert_eq!(drag.draft(&t.plan).unwrap().blocks[0].end, 1200, "up to the film");
    assert_eq!(drag.lifted(), None);
}

/// The small menu: what it offers for each kind of item, and what that does.
#[test]
fn the_small_menu_offers_what_can_be_done() {
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 1, 1, 855, 960), Block::new(2, 2, 0, 930, 945)];
    t.plan.key_blocks();
    let names = |t: &Table, item| Desk::choices(&t.plan, item).into_iter().map(|(_, name)| name).collect::<Vec<_>>();
    let item = Item::Block(t.block(1, 855).id);
    assert_eq!(names(&t, item), ["Split in two", "Move to Sun 20", "Remove block"]);
    assert_eq!(names(&t, Item::Block(t.block(0, 930).id)), ["Move to Sat 19", "Remove block"], "a quarter has no halves");
    assert_eq!(names(&t, Item::Event(EventId::Item(11))), ["★ Star as landmark", "Make it a backdrop", "Remove event"]);
    assert_eq!(names(&t, Item::Event(EventId::Feed(12))), ["★ Star as landmark", "Make it a backdrop", "Hide on this desktop"]);
    assert!(names(&t, Item::Event(EventId::Item(13))).is_empty(), "a routine is no single event");
    t.choose(item, Choice::Split);
    assert_eq!(t.blocks(1), [(1, 855, 915), (1, 915, 960)]);
    t.choose(Item::Block(t.block(1, 855).id), Choice::NextDay);
    assert_eq!(t.blocks(1), [(1, 915, 960), (2, 855, 915)]);
    t.choose(Item::Block(t.block(0, 930).id), Choice::NextDay);
    assert_eq!((t.blocks(2), t.said()), (vec![(1, 480, 495)], "Moved to Sat 19 08:00–08:15"), "its own time is taken there: the first stretch that holds it");
    t.choose(Item::Event(EventId::Item(11)), Choice::Star);
    assert!(t.plan.event(EventId::Item(11)).unwrap().star);
}

/// The board can change under the hand: what is gone is put away with a word,
/// and a place that was taken meanwhile is not dropped into.
#[test]
fn a_change_elsewhere_does_not_catch_the_hand() {
    let mut t = table();
    t.type_keys("jlp");
    let mut late = Event::new(EventId::Feed(20), 1, 540, 570, "a call", 0);
    late.change = Some(Change::Moved { day: 2, start: 540, end: 570 });
    t.plan.events.push(late);
    t.plan.index();
    t.press(Press::Enter);
    assert_eq!((t.said(), t.hand()), ("Something is there now · move it on, or Esc", Some((1, 480, 600))));
    t.plan.tasks.remove(0);
    t.desk.follow(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    assert_eq!((t.hand(), t.desk.selected), (None, None));
    assert!(t.desk.said.as_ref().unwrap().warns);
}

/// Midnight does not move what is in hand.
#[test]
fn the_hand_keeps_its_day_over_midnight() {
    let mut t = table();
    t.type_keys("jllp");
    assert_eq!(t.hand().unwrap().0, 2);
    t.desk.after_midnight(1);
    assert_eq!((t.hand().unwrap().0, t.desk.view.front), (1, Some(1)));
    t.desk.after_midnight(2);
    assert_eq!(t.hand(), None, "yesterday's cannot be placed");
}

/// The pointer reads all of an item, also what the board cut.
#[test]
fn the_pointer_reads_all_of_it() {
    let mut t = table();
    t.plan.blocks = vec![Block { why: Some(Why::Must), ..Block::new(1, 1, 1, 855, 960) }];
    t.plan.events[1].place = "Hall 2".into();
    t.plan.key_blocks();
    let scene = Scene { plan: &t.plan, order: &t.order, parts: ALL };
    let event = |id| Hit::Event { id, day: 1, minute: 0.0, compact: true };
    let told = |on| told_of(&scene, on);
    assert_eq!(told(Hit::Block { id: t.block(1, 855).id, minute: 0.0, end: None }).unwrap(), "report · 14:15–16:00 · 1h45 · needed on this day to make tomorrow 21:00");
    assert_eq!(told(event(EventId::Feed(12))).unwrap(), "film · Hall 2 · 20:00–22:00 · 2h");
    assert_eq!(told(Hit::Day(1)).unwrap(), "Sat 19 Dec · 4 items · 9h15 free");
    assert_eq!(told(Hit::Open { day: 1, minute: 500.0, compact: false, free: None }), None);
}

#[test]
fn a_deadline_is_said_plainly() {
    let mut t = table();
    let plan = &t.plan;
    assert_eq!([(-1, 600), (0, 960), (1, 1260), (3, 1440), (10, 600)].map(|due| due_said(plan, due)), ["yesterday 10:00", "today 16:00", "tomorrow 21:00", "Mon 21 by the end of the day", "Mon 28 Dec 10:00"]);
    assert!(too_late(plan, &plan.tasks[0], 1, 1275) && !too_late(plan, &plan.tasks[0], 1, 1260));
    t.plan.tasks[0].due = Some((0, 700));
    assert!(!too_late(&t.plan, &t.plan.tasks[0], 3, 1275), "it is overdue: nothing is left to miss");
}

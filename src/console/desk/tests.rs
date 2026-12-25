//! Planning by hand, held to the prototype and to the handover's own list
//! (`1-board.md` §2, "Done when").

use serde_json::{Value, json};

use super::*;
use crate::plan::{Cadence, Calendar, Change, DayType, Event, Horizon, JobPiece, Settings};

const ALL: Parts = Parts { kinds: true, quiet: true, follow_up: true };

/// What of a board has to be the same again when a change is taken back.
fn state(plan: &Plan) -> (Vec<String>, Vec<String>, String) {
    let sorted = |mut list: Vec<String>| {
        list.sort();
        list
    };
    let blocks = plan.blocks.iter().map(|block| format!("{:?}", Block { id: 0, ..block.clone() }));
    let days: Vec<ByHand> = (0..plan.days()).map(|day| plan.by_hand(day)).collect();
    let rest = format!("{:?} {days:?} {:?}", plan.tasks, plan.old_plans);
    (sorted(blocks.collect()), sorted(plan.events.iter().map(|event| format!("{event:?}")).collect()), rest)
}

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
                let (before, edits) = (self.plan.clone(), self.plan.numbered(&edits));
                self.plan.carry_out(&edits);
                if edits.iter().all(|edit| matches!(edit, Edit::Block { .. } | Edit::Day { .. } | Edit::Plans { .. })) {
                    let mut back = self.plan.clone();
                    back.carry_out(&edits.iter().rev().map(Edit::inverse).collect::<Vec<Edit>>());
                    assert_eq!(state(&back), state(&before), "{edits:?} can be taken back");
                }
                self.order.extend(self.plan.tasks.iter().map(|task| task.id).filter(|id| before.task(*id).is_none()));
                self.desk.carried_out(&edits);
                self.undo = Some((edits, before, selected));
            }
            Act::Undo => match self.undo.take() {
                Some((_, before, selected)) => {
                    let waited = self.plan.inbox.len();
                    self.plan = before;
                    self.desk.selected = selected;
                    self.desk.taken_back(&self.plan, waited);
                }
                None => self.desk.say("Nothing to take back"),
            },
            Act::Window(hours) => self.plan.settings.window = hours,
            Act::Shown | Act::Nothing | Act::Page(_) => {}
        }
        self.desk.follow(&Scene { plan: &self.plan, order: &self.order, parts: ALL });
    }

    fn press(&mut self, key: Press) {
        let selected = self.desk.returns_to();
        let act = self.desk.press(&Scene { plan: &self.plan, order: &self.order, parts: ALL }, key);
        self.take(act, selected);
    }

    fn keys(&mut self, keys: &[Press]) {
        keys.iter().for_each(|key| self.press(*key));
    }

    fn type_keys(&mut self, keys: &str) {
        keys.chars().for_each(|key| self.press(Press::Key(key)));
    }

    /// Writes in the line that is open, in place of what is in it.
    fn write(&mut self, text: &str) {
        assert_eq!(self.desk.mode(), Mode::Typing, "the line is open");
        self.desk.typed(&self.plan, text.into());
    }

    /// Opens a new line, writes in it, and presses Enter.
    fn add(&mut self, text: &str) {
        self.press(Press::Key('n'));
        self.write(text);
        self.press(Press::Enter);
    }

    /// The line under the typed line, without its inks.
    fn line_says(&self) -> String {
        self.desk.line_says(&Scene { plan: &self.plan, order: &self.order, parts: ALL }).into_iter().map(|(_, text)| text).collect()
    }

    fn event(&self, title: &str) -> &Event {
        self.plan.events.iter().find(|event| event.title == title).unwrap_or_else(|| panic!("an event called {title}"))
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
                Item::Proposed(_) => unreachable!("nobody picks a proposal"),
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

/// Ten invented boards on which previews were played with random keys on the
/// prototype: what is proposed and hidden, what the line says of it and which
/// keys it names, the days, this week's share, and every block, after each key.
#[test]
fn previews_are_what_they_are_in_the_prototype() {
    let played: Vec<Value> = serde_json::from_str(include_str!("previewed.json")).unwrap();
    for board in &played {
        let mut plan = crate::plan::tests::plan_of(board);
        // The job's hours from the settings, in place of the file's: they are
        // made anew when a day is switched.
        plan.calendars.push(Calendar { name: "Job".into(), letters: "JO".into(), colour: [0; 3], work: true });
        plan.events.retain(|event| event.job.is_none());
        plan.add_job_hours(0..plan.days(), JOB);
        plan.key_blocks();
        let ids: std::collections::HashMap<String, u64> = plan.tasks.iter().map(|task| (task.name.clone(), task.id)).collect();
        let mut table = Table::new(plan);
        // Each step has what is another than after the last.
        let (mut state, mut keys) = (serde_json::Map::new(), Vec::new());
        for step in board["play"].as_array().unwrap() {
            let key = step[0].as_str().unwrap();
            state.extend(step[1].as_object().unwrap().clone());
            table.order = state["order"].as_array().unwrap().iter().map(|name| ids[name.as_str().unwrap()]).collect();
            let of = table.desk.offer.as_ref().map(|offer| offer.of.clone());
            // Ctrl+Z puts any preview away there, and u only some; here u is
            // Ctrl+Z.
            if key == "u" && matches!(of, Some(Of::Day { .. })) {
                table.desk.said = None;
            } else {
                table.press(press_named(key));
            }
            keys.push(key);
            if key == "u" || (key == "Escape" && matches!(of, Some(Of::Reset { left: Some(_), .. }))) {
                // There it is what the preview's cursor was on, here what was
                // selected before the preview.
                table.desk.selected = state["sel"].as_str().map(|name| ids[name]);
            }
            let (plan, desk) = (&table.plan, &table.desk);
            let named = |id: u64| plan.task(id).map_or("?", |task| task.name.as_str());
            let offer = desk.offer.as_ref().map(|offer| {
                let of = match &offer.of {
                    Of::Day { fill: Fill::Room, .. } => "limit",
                    Of::Day { fill: Fill::Replan, .. } => "replan",
                    Of::Day { fill: Fill::Share, .. } => "share",
                    Of::Reset { redo: Redo::Planners, .. } => "reset-auto",
                    Of::Reset { redo: Redo::All, .. } => "reset-all",
                    Of::Switch { .. } => "switch",
                };
                let mut drop: Vec<(i32, i32, &str)> = offer.drops.iter().filter_map(|id| plan.block(*id)).map(|block| (block.day, block.start, named(block.task))).collect();
                drop.sort_unstable();
                json!({
                    "of": of,
                    "day": offer.day(),
                    "at": offer.at,
                    "list": offer.blocks.iter().map(|block| json!([named(block.task), block.day, block.start, block.end])).collect::<Vec<Value>>(),
                    "drop": drop.iter().map(|(day, start, task)| json!([task, day, start])).collect::<Vec<Value>>(),
                    "text": offer.says(plan).into_iter().map(|(_, text)| text).collect::<String>(),
                    "keys": offer.keys(plan).into_iter().map(|(key, does)| format!("|{key}|{does}")).collect::<String>(),
                })
            });
            let mut blocks: Vec<&Block> = plan.blocks.iter().collect();
            blocks.sort_by_key(|block| (block.day, block.start, named(block.task).to_string(), block.end));
            let theirs = state["says"].as_str().unwrap_or("").replace("‖", "·").replace('\'', "’");
            let ours = json!({
                "hand": desk.hand.as_ref().map(|hand| json!([named(hand.task), hand.day, hand.start, hand.end])),
                "sel": desk.selected.map(named),
                "front": desk.view.front,
                "back": desk.view.back,
                "on": desk.view.weeks_on,
                "says": Some(table.said()).filter(|said| !said.is_empty()),
                "offer": offer,
                "review": desk.review.as_ref().map(|review| json!([review.queue.iter().map(|(id, need)| json!([named(*id), need])).collect::<Vec<Value>>(), review.of])),
                // The prototype switches the days before it asks; here they are the preview's.
                "days": desk.draft(plan).as_ref().unwrap_or(plan).switched.iter().map(|(day, kind)| (day.to_string(), json!(kind))).collect::<serde_json::Map<String, Value>>(),
                "kept": plan.old_plans.iter().map(|old| old.blocks.len()).collect::<Vec<usize>>(),
                "blocks": blocks.iter().map(|b| json!([named(b.task), b.day, b.start, b.end, if b.by_planner { "p" } else { "" }])).collect::<Vec<Value>>(),
            });
            state.insert("says".into(), json!(Some(theirs).filter(|said| !said.is_empty())));
            for (what, value) in ours.as_object().unwrap() {
                assert_eq!(*value, state[what], "{}: {what} after {keys:?}", board["id"]);
            }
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
    let mut job = Event::new(EventId::Job(1, 0), 1, 600, 960, "Office", 2);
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
    assert_eq!(names(&t, Item::Event(EventId::Item(11))), ["Edit as text", "Add its prep task", "★ Star as landmark", "Make it a backdrop", "Remove event"]);
    assert_eq!(names(&t, Item::Event(EventId::Feed(12))), ["Add its prep task", "★ Star as landmark", "Make it a backdrop", "Hide on this desktop"]);
    assert_eq!(names(&t, Item::Event(EventId::Item(13))), ["Edit the routine, every day", "Remove the routine, every day"], "a routine is no single event");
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
    let told = |on| told_of(scene.plan, None, on);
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

// ---------------------------------------------------------------- previews and days

/// The same table with an office day usual on Mondays, and a day row's worth of
/// blocks on the Saturday: one by the planner, one by hand.
fn planned_table() -> Table {
    let mut t = table();
    let mut settings = Settings::default();
    settings.week[0] = DayType::Office;
    t.plan.settings = settings;
    let block = |task, day, start, end, by_planner| Block { by_planner, ..Block::new(0, task, day, start, end) };
    t.plan.blocks = vec![block(1, 1, 855, 915, true), block(2, 1, 930, 975, false)];
    t.plan.add_job_hours(0..t.plan.days(), JOB);
    t.plan.key_blocks();
    t
}

/// `Esc` leaves the board, the days and the step back exactly as they were,
/// whatever was looked at before it.
#[test]
fn a_preview_that_is_put_away_changes_nothing() {
    let looks: [(&str, &[Press]); 5] = [
        ("f", &[Press::Key('f'), Press::Tab, Press::Key('f'), Press::Tab, Press::Remove, Press::Key('f')]),
        ("g", &[Press::Key('g'), Press::Tab, Press::Tab, Press::Remove, Press::Key('g'), Press::Key('g')]),
        ("d", &[Press::Key('l'), Press::Key('d'), Press::Tab, Press::BackTab]),
        ("a trip", &[Press::Key('g'), Press::Key('a'), Press::Tab, Press::Key('g')]),
        ("w", &[Press::Key('w'), Press::Right, Press::Tab]),
    ];
    for (what, keys) in looks {
        let mut t = planned_table();
        if what == "a trip" {
            let mut trip = Event::new(EventId::Item(21), 1, 480, 1440, "cabin", 0);
            (trip.all_day, trip.days) = (true, 2);
            t.plan.events.push(trip);
            t.plan.key_blocks();
        }
        // Something to take back afterwards.
        t.type_keys("jx");
        t.type_keys("u");
        t.desk.selected = Some(2);
        t.type_keys("j");
        let star = |t: &mut Table| t.choose(Item::Event(EventId::Item(11)), Choice::Star);
        star(&mut t);
        let (before, selected) = (state(&t.plan), t.desk.selected);
        t.keys(keys);
        assert!(matches!(t.desk.mode(), Mode::Offered | Mode::Hand), "{what}: {}", t.said());
        t.press(Press::Escape);
        assert_eq!((t.desk.mode(), state(&t.plan)), (Mode::Rest, before), "{what}");
        if what != "w" {
            assert_eq!(t.desk.selected, selected, "{what}: what was selected is selected again");
        }
        assert!(t.plan.events.iter().any(|event| event.star), "{what}");
        t.type_keys("u");
        assert!(!t.plan.events.iter().any(|event| event.star), "{what}: the step back is the one from before it");
    }
}

/// A reset is one step: `u` brings the whole old plan back. The menu still has
/// it after other changes, and brings back what still can be.
#[test]
fn a_reset_can_be_taken_back_and_brought_back() {
    let mut t = planned_table();
    t.plan.tasks.push(Task { estimate: Some(300), due: Some((9, 900)), ..Task::new(4, "thesis") });
    t.order.push(4);
    let before = state(&t.plan);
    t.type_keys("g");
    let offer = t.desk.offer.clone().unwrap();
    assert_eq!((offer.drops.len(), offer.dropped), (1, 60), "only the planner's own is planned anew");
    assert_eq!(state(&t.plan), before, "nothing is written before Enter");
    t.press(Press::Enter);
    assert!(t.said().starts_with("Plan reset: "), "{}", t.said());
    assert!(t.said().ends_with(" · the menu keeps the old plan"));
    assert!(t.plan.blocks.iter().filter(|block| block.reset.is_some()).count() > 1);
    assert_eq!(t.plan.old_plans.iter().map(|old| (old.day, old.minute, old.blocks.len())).collect::<Vec<_>>(), [(0, 793, 1)]);
    t.type_keys("u");
    assert_eq!(state(&t.plan), before, "one step");

    // Again, and then more happens: the letters are moved by hand, the thesis
    // gets a block of the user's own, and everything is planned once more.
    t.type_keys("g");
    t.press(Press::Enter);
    let first = t.plan.old_plans[0].id;
    t.plan.blocks.push(Block::new(0, 4, 4, 1080, 1140));
    t.plan.key_blocks();
    t.type_keys("gg");
    t.press(Press::Enter);
    assert_eq!(t.plan.old_plans.len(), 2);
    assert!(t.plan.old_plans[0].id > first);
    let act = t.desk.bring_back(&t.plan, first);
    t.take(act, None);
    assert_eq!(t.said(), "The plan from before the reset is back: 3 blocks");
    assert_eq!((t.blocks(1), t.blocks(2), t.blocks(4)), (vec![(1, 855, 915)], vec![(1, 930, 975)], vec![(4, 1080, 1140)]), "the user's own that the later one took, too");
    assert_eq!(t.plan.old_plans, [], "there is nothing before it");
    t.type_keys("u");
    assert_eq!(t.plan.old_plans.len(), 2, "and that is one step as well");
}

/// Only the last three are kept.
#[test]
fn three_replaced_plans_are_kept() {
    let mut t = planned_table();
    let mut ids = Vec::new();
    for _ in 0..5 {
        t.type_keys("gg");
        t.press(Press::Enter);
        ids.push(t.plan.old_plans[0].id);
    }
    assert_eq!(t.plan.old_plans.iter().map(|old| old.id).collect::<Vec<_>>(), [ids[4], ids[3], ids[2]]);
    assert!(ids.is_sorted_by(|a, b| a < b), "each is known by a time of its own, also within one minute");
}

/// A preview means nothing on another board: it is put away with a word, and at
/// midnight, too. The minutes that pass do not matter.
#[test]
fn a_preview_does_not_outlive_its_board() {
    let mut t = planned_table();
    t.type_keys("g");
    t.plan.now += 1;
    t.take(Act::Nothing, None);
    assert_eq!(t.desk.mode(), Mode::Offered, "a minute later");
    // More days are gathered when the weeks are paged.
    t.plan.events.push(Event::new(EventId::Item(30), t.plan.days() + 3, 600, 660, "far away", 0));
    t.plan.key_blocks();
    t.take(Act::Nothing, None);
    assert_eq!(t.desk.mode(), Mode::Offered);
    t.plan.tasks[0].name = "the report".into();
    t.take(Act::Nothing, None);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Rest, "The board has changed meanwhile, so the preview was put away"));

    t.type_keys("f");
    assert_eq!(t.desk.mode(), Mode::Offered);
    t.desk.after_midnight(1);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Rest, "Midnight: the preview was put away · nothing was changed"));
}

/// A preview is decided before anything else changes; it can be walked through
/// with the mouse, and a reset's days looked at.
#[test]
fn the_mouse_leaves_an_open_preview_alone() {
    let mut t = planned_table();
    t.type_keys("lf");
    let before = state(&t.plan);
    let many = t.desk.offer.as_ref().unwrap().blocks.len();
    assert!(many > 0);
    for on in [Hit::Task(2), Hit::Event { id: EventId::Item(11), day: 1, minute: 730.0, compact: false }, Hit::Day(2), Hit::Open { day: 1, minute: 1000.0, compact: false, free: Some((1, (985, 1200))) }] {
        t.click(on);
        assert_eq!((t.desk.mode(), t.said()), (Mode::Offered, "Enter applies the preview, Esc puts it away"), "{on:?}");
    }
    t.click(Hit::Proposed(many - 1));
    assert_eq!((t.desk.offer.as_ref().unwrap().at, t.said()), (many - 1, ""));
    assert!(!t.desk.enter_line(), "nor is anything typed");
    t.press(Press::Escape);
    t.type_keys("g");
    assert_eq!(t.desk.shown(&t.plan).front, Some(1), "the day that was in front");
    t.click(Hit::Day(4));
    assert_eq!((t.desk.mode(), t.desk.shown(&t.plan).front, state(&t.plan)), (Mode::Offered, Some(4), before));
    assert!(t.desk.enter_line() || t.desk.offer.is_some());
}

/// Days get another kind from the keys and the menu; the job's hours follow,
/// and what is in their way asks where to go.
#[test]
fn a_day_gets_another_kind() {
    let mut t = planned_table();
    // Tuesday has nothing on it.
    let act = t.desk.switch(&t.plan, &[4], DayType::Remote);
    t.take(act, None);
    assert_eq!((t.said(), t.plan.day_type(4)), ("Tue 22 is now a remote day · 4h left for tasks", DayType::Remote));
    assert_eq!(t.plan.job_on(4).iter().map(|piece| (piece.title.as_str(), piece.start, piece.end)).collect::<Vec<_>>(), [("Daily, then job", 720, 900)]);
    let act = t.desk.switch(&t.plan, &[4], DayType::Remote);
    t.take(act, None);
    assert_eq!(t.said(), "Tue 22 is already a remote day");
    let act = t.desk.back_to_usual(&t.plan, 4);
    t.take(act, None);
    assert_eq!((t.said(), t.plan.switched.len()), ("Tue 22 is now a no-job day · 3h more for tasks, f fills it", 0));
    // On the Saturday the job's hours lie on both blocks.
    t.type_keys("ld");
    assert_eq!(t.desk.mode(), Mode::Offered);
    let says: String = t.desk.offer.as_ref().unwrap().says(&t.plan).into_iter().map(|(_, text)| text).collect();
    assert!(says.starts_with("REMOTE DAY Sat 19 · moves 1 block (1h) · report → Sat 19 "), "{says}");
    assert_eq!(t.plan.day_type(1), DayType::Free, "not yet");
    assert_eq!(t.desk.draft(&t.plan).unwrap().day_type(1), DayType::Remote, "but it shows");
    t.press(Press::Enter);
    assert_eq!((t.said(), t.plan.day_type(1)), ("Sat 19 is now a remote day · 1 block moved", DayType::Remote));
    assert!(t.block(1, t.blocks(1)[0].1).by_planner, "it stays whose it was");
    t.type_keys("u");
    assert_eq!((t.plan.day_type(1), t.blocks(1)), (DayType::Free, vec![(1, 855, 915)]), "the switch and the moves are one step");
}

/// The job runs longer on one day, what follows it moves along, and the day
/// keeps that until it is switched. Its hours can be typed, too.
#[test]
fn the_job_of_one_day_is_changed_by_hand() {
    let mut t = planned_table();
    let hours = |t: &Table| t.plan.job_on(3).iter().map(|piece| (piece.start, piece.end, piece.work)).collect::<Vec<_>>();
    assert_eq!(hours(&t), [(570, 600, false), (600, 960, true), (960, 1005, false)]);
    let office = Item::Event(EventId::Job(3, 1));
    let choices: Vec<String> = Desk::choices(&t.plan, office).into_iter().map(|(_, name)| name).collect();
    assert_eq!(choices, ["Edit this day only", "Half an hour longer", "Half an hour shorter", "Make Mon 21 another kind of day…", "Usual week and hours…", "No job on this day"]);
    t.choose(office, Choice::LongerJob);
    assert_eq!(hours(&t), [(570, 600, false), (600, 990, true), (990, 1035, false)]);
    assert_eq!(t.said(), "Office until 16:30 on Mon 21 · 30m of the limit left for tasks");
    // The usual hours change; this day keeps its own.
    let monday = |t: &Table, week: i32| t.plan.job_on(3 + 7 * week)[1].end;
    t.plan.settings.office.to = 900;
    t.plan.events.retain(|event| event.job.is_none());
    t.plan.add_job_hours(0..t.plan.days(), JOB);
    t.plan.key_blocks();
    assert_eq!((monday(&t, 0), monday(&t, 1)), (990, 900));
    t.choose(office, Choice::Edit);
    assert_eq!(t.desk.line.text, "\"Office\" 21.12 10:00-16:30 @wk");
    t.write("Office mon 11-15");
    assert_eq!(t.line_says(), "JOB Office · Mon 21 Dec 11:00–15:00 · Work · on this day only · replaces the original");
    t.press(Press::Enter);
    assert_eq!(hours(&t)[1], (660, 900, true));
    t.choose(office, Choice::NoJob);
    assert_eq!((hours(&t).len(), t.plan.day_type(3), t.said()), (0, DayType::Free, "Mon 21 is now a no-job day · 4h more for tasks, f fills it"));
    let act = t.desk.back_to_usual(&t.plan, 3);
    t.take(act, None);
    assert_eq!((hours(&t)[1], t.plan.own_job.len()), ((600, 900, true), 0), "by the usual hours again");
}

/// Off days: typed, or from an event over several days. Nothing is planned on
/// them, and what was goes elsewhere.
#[test]
fn off_days_are_left_empty() {
    let mut t = planned_table();
    t.type_keys("n");
    t.write("off 21.12-23.12");
    assert_eq!(t.line_says(), "OFF DAYS Mon 21 Dec to Wed 23 Dec · nothing is planned there");
    t.press(Press::Enter);
    assert_eq!((t.said(), [2, 3, 4, 5, 6].map(|day| t.plan.day_type(day))), ("3 days are now off, and nothing will be planned there", [DayType::Free, DayType::Off, DayType::Off, DayType::Off, DayType::Free]));
    let mut trip = Event::new(EventId::Item(21), 1, 480, 1440, "cabin", 0);
    (trip.all_day, trip.days) = (true, 2);
    t.plan.events.push(trip);
    t.plan.key_blocks();
    let choices = Desk::choices(&t.plan, Item::Event(EventId::Item(21)));
    assert!(choices.contains(&(Choice::OffDays, "Off days Sat 19–Sun 20: plan nothing".into())), "{choices:?}");
    t.choose(Item::Event(EventId::Item(21)), Choice::OffDays);
    let offer = t.desk.offer.clone().unwrap();
    assert_eq!(offer.drops.len(), 1, "the planner's block goes, the user's own stays");
    t.press(Press::Enter);
    assert_eq!([1, 2].map(|day| t.plan.day_type(day)), [DayType::Off; 2]);
    assert!(t.plan.blocks_on(1).all(|block| block.task == 2));
    t.type_keys("f");
    assert_eq!(t.desk.view.front, None);
    t.press(Press::Escape);
    t.type_keys("lf");
    assert_eq!(t.said(), "Sat 19 is an off day, so nothing is planned on it · its label changes that");
}

/// `?` opens the sheet with all keys and closes it, and so does Escape, before
/// it does anything else; `s` and `a` open the pages.
#[test]
fn the_sheet_and_the_pages_have_their_keys() {
    let mut t = planned_table();
    t.type_keys("jl?");
    assert!(t.desk.sheet);
    t.press(Press::Escape);
    assert_eq!((t.desk.sheet, t.desk.view.front, t.desk.selected.is_some()), (false, Some(1), true), "nothing else is put away with it");
    t.type_keys("??");
    assert!(!t.desk.sheet);
    let scene = Scene { plan: &t.plan, order: &t.order, parts: ALL };
    assert_eq!(['s', 'a'].map(|key| t.desk.clone().press(&scene, Press::Key(key))), [Act::Page(Page::Settings), Act::Page(Page::Archive)]);
}

/// `w` goes through this week's share, task by task, with each block in hand.
#[test]
fn the_weeks_share_is_gone_through() {
    let mut t = planned_table();
    t.plan.blocks.clear();
    t.plan.key_blocks();
    t.type_keys("w");
    assert_eq!((t.desk.mode(), t.desk.hand.as_ref().map(|hand| hand.task)), (Mode::Hand, Some(1)));
    let says = |t: &Table| t.desk.review.as_ref().and_then(|review| review.says(&t.plan)).unwrap_or_default();
    assert_eq!(says(&t), "This week’s share · 1 of 2 · report: 2h to plan this week");
    t.keys(&[Press::Shorter, Press::Shorter, Press::Shorter, Press::Shorter, Press::Enter]);
    assert_eq!(says(&t), "This week’s share · 1 of 2 · report: 1h to plan this week", "the rest of it");
    t.press(Press::Enter);
    assert_eq!(says(&t), "This week’s share · 2 of 2 · letters: 15m to plan this week");
    t.press(Press::Enter);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Rest, "This week’s share is planned · 2 tasks"));
    assert_eq!(t.plan.planned(t.plan.task(1).unwrap()), 120);
    t.type_keys("w");
    assert_eq!(t.said(), "This week is on pace: nothing more to plan");
}

// ---------------------------------------------------------------- the typed line

/// One line makes a task, an event, a routine or time off, and says so before
/// and after.
#[test]
fn a_line_makes_what_it_says() {
    let mut t = table();
    t.type_keys("n");
    assert_eq!((t.desk.mode(), t.line_says().as_str()), (Mode::Typing, "a task, or an event if it has hours"));
    t.write("Essay draft 3h by wed 12 !4 *");
    assert_eq!(t.line_says(), "TASK Essay draft · 3h · due Wed 23 Dec 12:00 · severity 4 · ★ landmark");
    t.press(Press::Enter);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Rest, "Added: Essay draft"));
    let task = t.plan.task(t.desk.selected.unwrap()).unwrap().clone();
    assert_eq!((task.name.as_str(), task.estimate, task.due, task.severity, task.star), ("Essay draft", Some(180), Some((5, 720)), Some(4), true));
    t.type_keys("u");
    assert_eq!((t.plan.tasks.len(), t.desk.selected), (3, None), "taken back");

    // Without a date it has no severity unless one is typed, as in the app's
    // own dialogs.
    t.add("read the news ~days @work");
    let task = t.plan.task(t.desk.selected.unwrap()).unwrap();
    assert_eq!((task.due, task.horizon, task.severity, task.job, task.estimate), (None, Horizon::Days, None, true, None));

    t.type_keys("n");
    t.write("Swim sun 9-10.30");
    assert_eq!(t.line_says(), "EVENT Swim · Sun 20 Dec 09:00–10:30 · Mine");
    assert_eq!(t.desk.shown(&t.plan).front, Some(2), "its day comes to the front");
    t.press(Press::Enter);
    assert_eq!((t.said(), t.desk.shown(&t.plan).front), ("Added: Swim · Sun 20 Dec", None));
    let swim = t.event("Swim");
    assert_eq!((swim.day, swim.start, swim.end, swim.calendar), (2, 540, 630, plan::OWN));

    t.type_keys("n");
    t.write("Gym 18-19 every tue");
    assert_eq!(t.line_says(), "ROUTINE Gym · Tue 22 Dec 18:00–19:00 · Routines · every Tue");
    t.press(Press::Enter);
    assert_eq!(t.said(), "Added: Gym · every Tue");
    let gym = t.plan.events.iter().filter(|event| event.title == "Gym").map(|event| event.day).take(3).collect::<Vec<_>>();
    assert_eq!((gym, t.event("Gym").routine), (vec![4, 11, 18], Some(Cadence::Weekly)));

    // `o` begins a line for time off on the day in front.
    t.type_keys("lo");
    assert_eq!(t.desk.line.text, "off 19.12 19-24 ");
    t.press(Press::Enter);
    let off = t.plan.events.iter().find(|event| event.title == "Off").unwrap();
    assert_eq!((off.day, off.start, off.end, off.routine, off.repeats), (1, 1140, 1440, Some(Cadence::Once), false));
}

/// A routine ends by midnight, so one that goes on is two, and the morning
/// after is on the next weekday.
#[test]
fn a_night_is_two_routines() {
    let mut t = table();
    t.type_keys("n");
    t.write("off 22-7 daily");
    assert_eq!(t.line_says(), "read “22-7” as a time · \"quote\" the name to keep it · kept as two, until midnight and after it · ROUTINE Off · today 22:00–07:00 next day · Routines · daily");
    t.press(Press::Enter);
    let hours = |t: &Table, day: i32, name: &str| t.plan.events_on(day).filter(|event| event.title == name).map(|event| (event.start, event.end)).collect::<Vec<_>>();
    assert_eq!(hours(&t, 3, "Off"), [(1320, 1440), (0, 420)]);
    t.type_keys("u");
    assert!(hours(&t, 3, "Off").is_empty(), "both go");
    t.add("Late shift 22-2 every sat");
    assert_eq!((hours(&t, 1, "Late shift"), hours(&t, 2, "Late shift")), (vec![(1320, 1440)], vec![(0, 120)]));
    t.add("Shift 22-2 weekdays");
    assert_eq!((hours(&t, 1, "Shift"), hours(&t, 3, "Shift")), (vec![(0, 120)], vec![(1320, 1440)]), "Saturday has Friday's morning after, Monday none");
}

/// What the board cannot keep is said while it is typed: as it will be, or
/// that it will not.
#[test]
fn what_the_board_cannot_keep_is_said() {
    let mut t = table();
    let calendar = Calendar { name: "Lectures".into(), letters: "LE".into(), colour: [0; 3], work: false };
    t.plan.calendars.push(calendar);
    let mut reads = |line: &str| {
        t.type_keys("n");
        t.write(line);
        let says = t.line_says();
        t.press(Press::Escape);
        says
    };
    assert_eq!(reads("trip 26.12-28.12"), "no all-day events yet: off 26.12-28.12 leaves those days empty · 3 DAYS trip · Sat 26 Dec to Mon 28 Dec");
    assert_eq!(reads("holiday mon"), "no all-day events yet: add hours, or by 21.12 · ALL-DAY holiday · Mon 21 Dec");
    assert_eq!(reads("thesis 30h"), "the board keeps at most 24h of a task · TASK thesis · 24h · within a week");
    assert_eq!(reads("mail 5m"), "the board counts from 15m · TASK mail · 15m · within a week");
    assert_eq!(reads("call 10:05-10:20"), "the board keeps quarters of an hour · EVENT call · today 10:00–10:15 · Mine");
    assert_eq!(reads("seminar mon 10-12 @lectures"), "“Lectures” is only read, so it is yours · EVENT seminar · Mon 21 Dec 10:00–12:00 · Mine");
    assert_eq!(reads("walk 8-9 daily *"), "a routine is no landmark · ROUTINE walk · today 08:00–09:00 · Routines · daily");
    assert_eq!(reads("meet 2.3 9.75 !4"), "read “2.3” as a date · \"quote\" the name to keep it · not read as a time or date: 9.75 · TASK meet 9.75 · no estimate · due Tue 2 Mar · severity 4 · the weeks ahead have moved to it");
    assert!(reads("pages 2.3").starts_with("read “2.3” as a date · \"quote\" the name to keep it · no all-day events yet"));
    // Enter does nothing with what cannot be kept, and the words stay.
    t.add("trip 26.12-28.12");
    assert_eq!((t.desk.mode(), t.desk.line.text.as_str(), t.undo.is_none()), (Mode::Typing, "trip 26.12-28.12", true));
    assert_eq!(t.said(), "The board keeps no all-day events yet: off 26.12-28.12 leaves those days empty");
    t.write("");
    t.press(Press::Enter);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Typing, ""), "an empty line waits");
    t.write("9-10");
    assert_eq!(t.line_says(), "needs a name");
}

/// `e` writes the selected task out; what is typed over it is saved, and only
/// what differs is changed.
#[test]
fn a_task_is_written_over() {
    let mut t = table();
    t.type_keys("je");
    assert_eq!(t.desk.line.text, "\"report\" 2h by 19.12 21:00");
    assert_eq!(t.line_says(), "TASK report · 2h · due tomorrow 21:00 · replaces the original");
    t.press(Press::Enter);
    assert_eq!((t.said(), t.undo.is_none()), ("Nothing has changed", true));
    t.type_keys("e");
    t.write("\"report\" 3h by mon 12 !5");
    t.press(Press::Enter);
    let task = t.plan.task(1).unwrap();
    assert_eq!((task.estimate, task.due, task.severity, t.said()), (Some(180), Some((3, 720)), Some(5), "Saved: report"));
    // A length cannot be cleared, and a date can.
    t.type_keys("e");
    t.write("\"report\" ~month !5");
    assert_eq!(t.line_says(), "its 3h stay: the board cannot clear a length yet · TASK report · 3h · within a month · severity 5 · replaces the original");
    t.press(Press::Enter);
    let task = t.plan.task(1).unwrap();
    assert_eq!((task.estimate, task.due, task.horizon), (Some(180), None, Horizon::Month));
    // `n` begins anew, and does not go on with a change that was left.
    t.type_keys("e");
    t.desk.leave_line();
    assert!(!t.desk.line.text.is_empty(), "what is half-typed stays");
    t.type_keys("n");
    assert_eq!((t.desk.line.text.as_str(), t.desk.line.purpose), ("", For::New));
    t.write("half a na");
    t.desk.leave_line();
    t.type_keys("n");
    assert_eq!(t.desk.line.text, "half a na", "a new one is gone on with");
}

/// An event of one's own is edited where it stands, a routine as its rule, and
/// a calendar's event not at all.
#[test]
fn events_and_routines_are_written_over() {
    let mut t = table();
    t.keys(&[Press::Key('l'), Press::Tab, Press::Enter]);
    assert_eq!(t.desk.line.text, "\"market\" 19.12 12:00-14:00 @me");
    t.write("\"market\" 19.12 13-15 @work *");
    t.press(Press::Enter);
    let market = t.event("market");
    assert_eq!((market.id, market.start, market.end, market.calendar, market.star), (EventId::Item(11), 780, 900, plan::JOB, true));
    assert_eq!(t.said(), "Saved: market · tomorrow");

    t.keys(&[Press::Tab, Press::Tab, Press::Key('e')]);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Picked, "film is its calendar's and cannot be edited here"));

    let sleep = Item::Event(EventId::Item(13));
    assert_eq!(Desk::choices(&t.plan, sleep), [(Choice::Edit, "Edit the routine, every day".to_string()), (Choice::RemoveEvent, "Remove the routine, every day".to_string())]);
    // The invented one is on a single day here; as a rule it is every Saturday's.
    t.choose(sleep, Choice::Edit);
    assert_eq!(t.desk.line.text, "\"sleep\" 23:00-24:00 every sat");
    t.write("\"sleep\" 22:30-24:00 daily");
    assert_eq!(t.line_says(), "ROUTINE sleep · tomorrow 22:30–24:00 · Routines · daily · replaces the original");
    t.press(Press::Enter);
    assert_eq!(t.said(), "Saved: sleep · daily, from today on");
    assert!((0..7).all(|day| t.plan.events_on(day).any(|event| (event.id, event.start) == (EventId::Item(13), 1350))));
    // Its days stay when the line names none.
    t.choose(sleep, Choice::Edit);
    t.write("\"nap\" 13-14");
    t.press(Press::Enter);
    assert_eq!((t.said(), t.plan.routine(13).unwrap().weekdays), ("Saved: nap · daily, from today on", plan::EVERY_DAY));
    t.choose(sleep, Choice::RemoveEvent);
    assert_eq!((t.said(), t.plan.event(EventId::Item(13))), ("Removed: nap, every day", None));
}

/// What is written over as something else takes the old one's place.
#[test]
fn a_task_with_hours_becomes_an_event() {
    let mut t = table();
    t.type_keys("je");
    t.write("\"report\" mon 9-11");
    assert_eq!(t.line_says(), "EVENT report · Mon 21 Dec 09:00–11:00 · Mine · replaces the original");
    t.press(Press::Enter);
    assert_eq!((t.plan.task(1), t.event("report").day), (None, 3));
    assert!(matches!(&t.undo.as_ref().unwrap().0[..], [Edit::Event { from: None, .. }, Edit::Drop(1)]), "the task goes to the archive when the event is there");
    // And an event into time off, a routine of one day.
    t.keys(&[Press::Key('l'), Press::Tab, Press::Enter]);
    t.write("off market 19.12 12-14");
    t.press(Press::Enter);
    assert_eq!((t.plan.event(EventId::Item(11)), t.event("market").routine), (None, Some(Cadence::Once)));
}

/// `t` on an event makes the task that prepares for it: due when it starts,
/// also when it is moved. What is prepared for is a landmark.
#[test]
fn a_prep_task_belongs_to_its_event() {
    let mut t = table();
    t.keys(&[Press::Key('l'), Press::Tab, Press::Key('t')]);
    assert_eq!((t.desk.line.text.as_str(), t.desk.line.purpose), ("\"Prepare for market\" ", For::Prepare(EventId::Item(11))));
    t.write("\"Prepare for market\" 45m");
    assert_eq!(t.line_says(), "TASK Prepare for market · 45m · due tomorrow 12:00 · severity 3 · prep for market · new");
    t.press(Press::Enter);
    let prep = t.desk.selected.unwrap();
    assert_eq!((t.plan.task(prep).unwrap().prepares, t.event("market").star), (Some(EventId::Item(11)), true));
    t.keys(&[Press::Tab, Press::Enter]);
    t.write("\"market\" 20.12 10-12 @me *");
    t.press(Press::Enter);
    assert_eq!(t.plan.task(prep).unwrap().due, Some((2, 600)), "it follows");
    // `for:` finds the event by a word, and says so when there is none.
    t.type_keys("n");
    t.write("popcorn for:film 15m");
    assert_eq!(t.line_says(), "TASK popcorn · 15m · due tomorrow 20:00 · severity 3 · prep for film");
    t.write("popcorn for:cinema 15m");
    assert_eq!(t.line_says(), "TASK popcorn · 15m · within a week · nothing matches cinema");
}

/// The arrow keys move what is typed, by days and by quarters; at today and at
/// the ends of the day they stop, and one press leads back.
#[test]
fn arrow_keys_move_what_is_typed() {
    let mut t = table();
    t.type_keys("n");
    t.write("Swim tom 9-10");
    let place = |t: &Table| {
        let would = t.desk.made(&t.plan).unwrap().shown.unwrap();
        (would.day, would.be)
    };
    t.keys(&[Press::Down, Press::Later, Press::Later]);
    assert_eq!(place(&t), (2, line::Be::Hours((570, 630))));
    t.keys(&[Press::Up; 5]);
    assert_eq!(place(&t).0, 0, "not into the past");
    t.press(Press::Down);
    assert_eq!(place(&t).0, 1, "and back with one");
    t.write("essay by tom");
    assert_eq!(place(&t), (1, line::Be::Due(1440)), "typing begins anew");
    t.press(Press::Sooner);
    assert_eq!(place(&t), (1, line::Be::Due(1425)));
    t.press(Press::Later);
    assert_eq!(place(&t), (1, line::Be::Due(1440)), "the end of the day again");
    t.write("essay by 15.12.2026");
    assert_eq!(place(&t).0, -3, "a day that was typed stays, also a past one");
    t.write("essay 2h");
    t.press(Press::Down);
    assert_eq!(t.desk.line.moved, (0, 0), "one without a date is nowhere");
}

/// A date beyond the weeks in view takes them there while it is typed, and
/// they stay there when something has landed.
#[test]
fn a_far_date_turns_the_page() {
    let mut t = table();
    t.press(Press::Further);
    let weeks = t.desk.view.weeks_on;
    assert_eq!(weeks, 5);
    t.type_keys("n");
    t.write("Concert 1.6");
    let far = t.desk.view.weeks_on;
    assert!(far > 15, "{far} weeks on");
    assert_eq!(t.desk.shown(&t.plan).front, None, "no row that far on");
    t.write("Concert 1.6.");
    t.press(Press::Escape);
    assert_eq!(t.desk.view.weeks_on, weeks, "back again");
    t.type_keys("n");
    t.write("Concert 1.6 19-22");
    t.write("Concert 1.6 19-23");
    t.press(Press::Enter);
    assert_eq!((t.desk.view.weeks_on, t.said()), (far, "Added: Concert · Tue 1 Jun"));
    t.type_keys("n");
    t.write("Concert 1.6 19-22");
    assert_eq!(t.line_says(), "EVENT Concert · Tue 1 Jun 19:00–22:00 · Mine · the weeks ahead have moved to it");
    t.type_keys("n");
    t.write("Concert 1.1.2040 19-22");
    assert_eq!(t.desk.view.weeks_on, 95, "as far as they go");
    assert!(t.line_says().contains("Sun 1 Jan 2040"));
}

/// The search goes through tasks and events by parts of their names and of
/// their calendars', and Enter goes there.
#[test]
fn a_search_goes_to_what_it_finds() {
    let mut t = table();
    let scene = |t: &Table| t.desk.found(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    t.type_keys("/");
    assert!(scene(&t).is_none());
    t.write("ma");
    assert_eq!(t.line_says(), "FIND 0 tasks · 1 event · Enter goes to market");
    assert_eq!(t.desk.acting(&Scene { plan: &t.plan, order: &t.order, parts: ALL }, None).finds, ["ma"]);
    t.write("e");
    let (found, _) = scene(&t).unwrap();
    assert_eq!((found.tasks.clone(), found.events.len()), (vec![1, 2, 3], 2), "routines are left out");
    t.keys(&[Press::Up]);
    assert_eq!(t.line_says(), "FIND 3 tasks · 2 events · Enter goes to film", "round from the first to the last");
    t.press(Press::Enter);
    assert_eq!((t.desk.view.front, t.desk.picked, t.said()), (Some(1), Some(Item::Event(EventId::Feed(12))), "film · tomorrow 20:00 · Esc goes back to today"));
    t.type_keys("/");
    t.write("LET ter");
    t.press(Press::Enter);
    assert_eq!((t.desk.selected, t.desk.line.open), (Some(2), false));
    t.type_keys("/");
    t.write("nowhere");
    assert_eq!(t.line_says(), "FIND nothing by that name");
    t.desk.leave_line();
    assert_eq!(t.desk.line.text, "", "a search is over when the line is left");
}

/// Part of a block was done: that much stays, and the rest is back in hand.
#[test]
fn a_block_was_partly_done() {
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 1, 0, 600, 690)];
    t.plan.key_blocks();
    t.type_keys("cp");
    assert_eq!((t.desk.mode(), t.desk.asking), (Mode::Typing, Some(0)));
    t.write("40");
    assert_eq!(t.line_says(), "MINUTES DONE 45m of 1h30 · 45m is back in hand · Enter");
    t.write("a while");
    t.press(Press::Enter);
    assert_eq!((t.desk.mode(), t.said()), (Mode::Typing, "A length, like 20 or 1h"));
    t.write("40 min");
    t.press(Press::Enter);
    assert_eq!((t.blocks(1), t.hand(), t.said()), (vec![(0, 600, 645)], Some((0, 795, 840)), "Done 45m of 1h30 on report"));
    assert!(t.block(0, 600).done);
    t.press(Press::Escape);
    t.type_keys("u");
    assert_eq!(t.blocks(1), [(0, 600, 690)]);
    t.type_keys("cp");
    t.write("3h");
    t.press(Press::Enter);
    assert_eq!((t.blocks(1), t.hand()), (vec![(0, 600, 690)], None), "no more than there was");
}

/// `r` alone moves what is behind to now; with an amount all that is left of
/// today goes that much later. Every block stays on whole quarters.
#[test]
fn a_late_day_is_moved_on() {
    let mut t = table();
    let odd = Event::new(EventId::Feed(20), 0, 885, 910, "call", 0);
    t.plan.events.push(odd);
    t.plan.blocks = vec![Block::new(1, 1, 0, 660, 720), Block::new(2, 2, 0, 840, 885), Block::new(3, 3, 0, 1380, 1440)];
    t.plan.key_blocks();
    t.type_keys("r");
    assert_eq!(t.line_says(), "REFLOW Enter moves what is behind to now · or type how far to push today, like 30");
    t.press(Press::Enter);
    let today = |t: &Table| {
        let mut all: Vec<_> = t.plan.blocks_on(0).map(|block| (block.task, block.start, block.end)).collect();
        all.sort_by_key(|block| block.1);
        all
    };
    assert_eq!(today(&t), [(1, 795, 855), (2, 915, 960), (3, 1380, 1440)], "behind the call, on a quarter");
    assert_eq!(t.said(), "Reflowed: 2 blocks moved");
    t.type_keys("r");
    t.press(Press::Enter);
    assert_eq!(t.said(), "Nothing is behind. To push the rest of today later, press r and type how far, like 30");
    t.type_keys("r");
    t.write("40m");
    assert_eq!(t.line_says(), "PUSH 45m 2 blocks move, the last ends 17:00 · 1 will not fit today · Enter");
    t.press(Press::Enter);
    assert_eq!(today(&t), [(1, 915, 975), (2, 975, 1020)]);
    assert_eq!(t.said(), "Pushed the rest of today by 45m: 2 blocks moved · 1 no longer fits today and went back to the list");
    assert!(t.plan.blocks.iter().all(|block| block.start % 15 == 0 && block.end % 15 == 0));
    t.type_keys("u");
    assert_eq!(today(&t).len(), 3);
}

/// The hours of the day rows are a line, too.
#[test]
fn the_day_window_is_a_line() {
    let mut t = table();
    t.type_keys("n");
    t.write("window 7-22");
    assert_eq!(t.line_says(), "SETTING the hours every day row shows · Enter applies");
    t.press(Press::Enter);
    assert_eq!((t.plan.window(), t.said()), ((420, 1320), "Day window is now 07:00–22:00"));
    for (line, why) in [("window 7", "The day window needs two whole hours, like  window 7-24"), ("window 20-24", "A day window needs at least six hours and ends by 24, like  window 7-24")] {
        t.type_keys("n");
        t.write(line);
        t.press(Press::Enter);
        assert_eq!((t.desk.mode(), t.said()), (Mode::Typing, why));
        t.press(Press::Escape);
    }
}

/// With nothing selected a drag across open time opens the line with the day
/// and the hours: only the name is left to type.
#[test]
fn a_drag_across_open_time_asks_for_a_name() {
    let mut t = table();
    let from = Hit::Open { day: 2, minute: 600.0, compact: false, free: None };
    let drag = t.drag(from, 750, Under::Row { day: 2, compact: false });
    assert_eq!(drag.says, "new · Sun 20 10:00–12:30 · 2h30");
    assert_eq!((t.desk.mode(), t.desk.line.text.as_str(), t.desk.line.name_first), (Mode::Typing, " 20.12 10:00-12:30", true));
    assert_eq!(t.line_says(), "needs a name");
    t.write("Brunch 20.12 10:00-12:30");
    t.press(Press::Enter);
    assert_eq!((t.event("Brunch").day, t.event("Brunch").start), (2, 600));
}

/// What is being written over may leave the board meanwhile; then the line
/// makes it anew.
#[test]
fn a_line_outlives_its_item() {
    let mut t = table();
    t.type_keys("je");
    t.write("\"report\" 2h by 19.12 21:00 !4");
    t.plan.carry_out(&[Edit::Finish(1)]);
    t.order.retain(|id| *id != 1);
    t.desk.follow(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    assert_eq!((t.desk.line.purpose, t.said()), (For::New, "It has left the board meanwhile · Enter adds it anew"));
    t.press(Press::Enter);
    assert_eq!((t.said(), t.plan.tasks.len()), ("Added: report", 3));
}

/// What a recorded calendar entry is here.
fn entry_of(e: &Value, plan: &Plan) -> crate::plan::sorting::Entry {
    use crate::plan::feeds::named;
    use crate::plan::sorting::{Entry, FeedEvent, OfEvent};
    let int = |value: &Value| value.as_i64().unwrap() as i32;
    let (summary, place) = (e["sum"].as_str().unwrap(), e["loc"].as_str().unwrap());
    let calendar = ["wk", "le", "un", "gc"].iter().position(|key| *key == e["c"]).unwrap() + JOB;
    let (day, start, length) = (int(&e["d"]), int(&e["s"]), int(&e["len"]));
    let named = named(summary, place);
    Entry {
        id: e["uid"].as_str().unwrap()[1..].parse().unwrap(),
        by: FeedEvent { calendar: calendar as u64, title: summary.into(), day: plan.date(day), start, nth: 0 },
        calendar,
        day,
        start,
        end: start + length.max(15),
        all_day: false,
        days: 1,
        frames: length >= 720,
        place: if named.room.is_empty() { place.into() } else { named.room.clone() },
        named,
        marked: OfEvent::default(),
        note: None,
        waited: false,
        gone: false,
    }
}

/// Invented calendar files that were put through the prototype's own import,
/// and random keys in its inbox: the events with what is known of them, the
/// tasks that were made, the inbox, the rules and every message are the same
/// after each key, also after another fetch that brings more.
#[test]
fn the_inbox_sorts_as_in_the_prototype() {
    use crate::plan::sorting::{Becomes, OfCalendar, Role, Sorting, Waits};
    use std::rc::Rc;
    let text = std::env::var("INBOX_PLAYED").ok().map(|path| std::fs::read_to_string(path).unwrap());
    let played: Vec<Value> = serde_json::from_str(text.as_deref().unwrap_or(include_str!("inbox.json"))).unwrap();
    for board in &played {
        let mut plan = crate::plan::tests::plan_of(board);
        plan.events.retain(Event::is_zone);
        let calendar = |name: &str, letters: &str, work| Calendar { name: name.into(), letters: letters.into(), colour: [0; 3], work };
        plan.calendars = [("Mine", "ME"), ("Routines", "RT"), ("Work", "WK"), ("Lectures", "LE"), ("Uni tasks", "UN"), ("Game club", "GC")].map(|(name, letters)| calendar(name, letters, name == "Work")).to_vec();
        let of = |role, stars: &str| OfCalendar { role, letters: String::new(), stars: stars.into() };
        let calendars = [(2, of(Role::Block, "")), (3, of(Role::Block, "exam, tentti")), (4, of(Role::Task, "")), (5, of(Role::Show, ""))].into();
        let entries = |plan: &Plan, names: &[&str]| {
            let mut all: Vec<_> = names.iter().flat_map(|name| board[*name].as_array().unwrap()).map(|e| entry_of(e, plan)).collect();
            // What was marked is kept by this desktop.
            for entry in &mut all {
                entry.marked = plan.entries.iter().find(|before| before.by == entry.by).map(|before| before.marked).unwrap_or_default();
            }
            all.sort_by_key(|entry| (entry.day, entry.start, entry.calendar));
            Rc::new(all)
        };
        (plan.entries, plan.sorting) = (entries(&plan, &["first"]), Rc::new(Sorting { calendars, ..Sorting::default() }));
        plan.sort_out();
        let mut table = Table::new(plan);
        // Each step has what is another than after the last.
        let (mut state, mut keys) = (serde_json::Map::new(), Vec::new());
        for step in board["play"].as_array().unwrap() {
            let key = step[0].as_str().unwrap();
            state.extend(step.get(1).and_then(Value::as_object).cloned().unwrap_or_default());
            keys.push(key);
            if let Some(text) = key.strip_prefix("type=") {
                table.write(text);
                continue;
            } else if let Some(text) = key.strip_prefix("type ") {
                let text = format!("{}{text}", table.desk.line.text);
                table.write(&text);
            } else if key == "FETCH" {
                let read = table.desk.inbox.map(|at| table.plan.inbox[at].first());
                table.plan.entries = entries(&table.plan, &["first", "then"]);
                table.plan.sort_out();
                if let Some((edits, _)) = table.plan.follow_rules() {
                    table.plan.carry_out(&edits);
                }
                (table.undo, table.desk.said) = (None, None);
                table.desk.follow(&Scene { plan: &table.plan, order: &table.order, parts: ALL });
                // The entry that is being read stays open. The prototype stays
                // at its place in the list, and goes on from there.
                let there = |at: usize| table.plan.inbox.get(at).map(Waiting::first);
                if let Some(id) = read.filter(|id| table.plan.inbox.iter().any(|waiting| waiting.first() == *id)) {
                    assert_eq!(table.desk.inbox.and_then(there), Some(id), "{keys:?}");
                }
                if let (Some(_), Some(at)) = (table.desk.inbox, state["at"].as_u64()) {
                    (table.desk.inbox, table.desk.reads) = (Some(at as usize), there(at as usize));
                }
            } else {
                let one = key.chars().next().unwrap();
                table.press(if key.len() == 1 && one.is_ascii_uppercase() { Press::Alone(one.to_ascii_lowercase()) } else { press_named(key) });
            }
            let (st, at) = (&state, format!("{} after {keys:?}", board["id"]));
            let (plan, desk) = (&table.plan, &table.desk);
            let mode = match desk.mode() {
                Mode::Typing => "type",
                Mode::Sorting => "inbox",
                Mode::Rest => "rest",
                other => panic!("{other:?} {at}"),
            };
            // What only one of two lists has.
            let same = |ours: Vec<Value>, theirs: Vec<Value>| {
                let mut only = theirs.clone();
                let more: Vec<Value> = ours.into_iter().filter(|one| only.iter().position(|other| other == one).map(|at| only.remove(at)).is_none()).collect();
                assert_eq!(json!(more), json!(only), "{at}");
            };
            assert_eq!((mode, json!(desk.inbox)), (st["mode"].as_str().unwrap(), st["at"].clone()), "{at}");
            assert_eq!(json!(desk.selected.and_then(|id| plan.task(id)).map(|task| task.name.as_str())), st["sel"], "{at}");
            let inbox: Vec<Value> = plan
                .inbox
                .iter()
                .map(|waiting| match (&waiting.of, plan.when(waiting).unwrap()) {
                    (Waits::Events(ids), (day, start, _)) => json!([waiting.title, ids.len(), day, start]),
                    (Waits::Due(_), (day, minute, _)) => json!([waiting.title.rsplit(": ").next(), "due", day, minute]),
                    (Waits::Changed(_), _) => panic!("nothing is changed here"),
                })
                .collect();
            if key == "FETCH" && text.is_some() && json!(inbox) != st["inbox"] {
                // There a fetch puts a series whose first was sorted alone where
                // the next of it is; here it keeps its place. (No board of the
                // file has that.)
                same(inbox, st["inbox"].as_array().unwrap().clone());
                break;
            }
            assert_eq!(json!(inbox), st["inbox"], "{at}");
            let real = plan.events.iter().filter(|event| !event.is_zone());
            // Until it is sorted, one of a calendar that is usually a backdrop is
            // one here.
            let backdrop = |event: &Event| event.backdrop && !(event.unsorted && event.calendar == 5 && event.end - event.start < 720);
            let ours = real.map(|e| json!([if matches!(e.id, EventId::Feed(_)) { ["wk", "le", "un", "gc"][e.calendar - 2] } else { "own" }, e.title, e.day, e.start, e.end, e.unsorted, backdrop(e), e.star]));
            // An event made of a deadline is the user's own; that calendar has
            // nothing but deadlines.
            let theirs = st["events"].as_array().unwrap().iter().map(|e| json!([if e[0] == "un" { "own" } else { e[0].as_str().unwrap() }, e[1], e[2], e[3], e[4], e[5], e[6], e[7]]));
            same(ours.collect(), theirs.collect());
            let ours = plan.tasks.iter().map(|t| json!([t.name, t.due.map(|(day, minute)| [day, minute]), t.estimate.unwrap_or(0), t.severity, t.star, t.prepares.and_then(|id| plan.event(id)).map(|event| format!("{}@{}", event.title, event.day))]));
            same(ours.collect(), st["tasks"].as_array().unwrap().clone());
            let rules = plan.sorting.rules.iter().map(|rule| {
                let becomes = match rule.how.becomes {
                    Becomes::Attend => "attend",
                    Becomes::Backdrop => "backdrop",
                    Becomes::Both => "both",
                    Becomes::Task => "task",
                    Becomes::Event => "event",
                    Becomes::Skip => "skip",
                };
                json!([becomes, rule.how.estimate, if rule.how.own_hours { 0 } else { rule.how.length }, rule.how.own_hours, rule.used])
            });
            // An event has no estimate, though one may have been typed.
            let theirs = st["rules"].as_array().unwrap().iter().map(|rule| if rule[0] == "event" { json!([rule[0], 0, rule[2], rule[3], rule[4]]) } else { rule.clone() });
            assert_eq!(rules.collect::<Vec<Value>>(), theirs.collect::<Vec<Value>>(), "{at}");
            // Two keys that do nothing say why here.
            let why = ["Nothing waits in the inbox", "Only a course with a code gets a short name"];
            let says = Some(table.said()).filter(|says| !why.contains(says)).unwrap_or("");
            assert_eq!(says, st["says"].as_str().unwrap_or("").replace('\'', "’"), "{at}");
        }
    }
}

/// "x archives it" is said only where the next `x` does that: not while the
/// card goes on to another block, and whatever was selected before.
#[test]
fn x_archives_the_task_it_was_offered_for() {
    let with = |blocks: Vec<Block>| {
        let mut t = table();
        t.plan.blocks = blocks;
        t.plan.key_blocks();
        t
    };
    // The letters are done with their one block; the report has one behind it.
    let mut t = with(vec![Block::new(1, 2, 0, 600, 645), Block::new(2, 1, 0, 660, 720)]);
    t.type_keys("cd");
    assert_eq!(t.said(), "Done: letters · 45m · all of its time is done");
    // The last one that waits, or one that was picked, with another selected.
    for keys in [vec![Press::Key('j'), Press::Key('c'), Press::Key('d')], vec![Press::Key('j'), Press::BackTab, Press::Key('x')]] {
        let mut t = with(vec![Block::new(1, 2, 0, 600, 645)]);
        t.keys(&keys);
        assert_eq!((t.said(), t.desk.selected), ("Done: letters · 45m · all of its time is done, x archives it", Some(1)));
        let mut later = t.desk.clone();
        t.type_keys("x");
        assert_eq!((t.said(), t.plan.task(2).is_none(), t.desk.selected), ("Done: letters", true, Some(1)));
        // The offer goes with its words.
        std::mem::swap(&mut t.desk, &mut later);
        t.press(Press::Escape);
        t.type_keys("jx");
        assert_eq!(t.said(), "Done: report");
    }
}

/// Earlier days are only looked at, with the mouse, too.
#[test]
fn a_click_changes_nothing_on_an_earlier_day() {
    let mut t = table();
    t.plan.blocks = vec![Block { done: true, ..Block::new(1, 1, -1, 600, 660) }];
    t.plan.events.push(Event::new(EventId::Item(77), -1, 900, 960, "dentist", 0));
    t.plan.key_blocks();
    t.type_keys("h");
    let id = t.block(-1, 600).id;
    for on in [Hit::Block { id, minute: 630.0, end: None }, Hit::Event { id: EventId::Item(77), day: -1, minute: 930.0, compact: false }] {
        t.click(on);
        assert_eq!((t.desk.mode(), t.hand(), t.desk.picked, t.desk.view.back), (Mode::Rest, None, None, 1), "{on:?}");
    }
}

/// A line that was left half written does not hold its day in front: the keys
/// would act on another day than the one that is seen.
#[test]
fn a_line_that_is_left_lets_go_of_its_day() {
    let mut t = table();
    t.type_keys("n");
    t.write("Dentist mon 14-15");
    assert_eq!(t.desk.shown(&t.plan).front, Some(3));
    t.desk.leave_line();
    assert_eq!((t.desk.line.text.as_str(), t.desk.shown(&t.plan).front), ("Dentist mon 14-15", None));
    t.press(Press::Right);
    assert_eq!(t.desk.shown(&t.plan).front, Some(1));
    // `n` goes on with it.
    t.type_keys("n");
    assert_eq!(t.desk.shown(&t.plan).front, Some(3));
}

/// A task that is written over as days off is still there, and that is said.
#[test]
fn days_off_replace_nothing() {
    let mut t = table();
    t.type_keys("je");
    t.write("off 22.12");
    assert!(t.line_says().ends_with("OFF DAY Tue 22 Dec · nothing is planned there · the original stays"), "{}", t.line_says());
    t.press(Press::Enter);
    assert_eq!((t.plan.task(1).is_some(), t.plan.day_type(4)), (true, DayType::Off));
}

/// What another device takes away is let go, and that is said, so that the next
/// key does not hit something else in its place.
#[test]
fn what_leaves_elsewhere_is_let_go() {
    let follow = |t: &mut Table| t.desk.follow(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    // The event that is picked, with a task selected under it.
    let mut t = table();
    t.plan.events.push(Event::new(EventId::Item(77), 0, 900, 960, "haircut", 0));
    t.type_keys("j");
    t.click(Hit::Event { id: EventId::Item(77), day: 0, minute: 930.0, compact: false });
    t.plan.events.retain(|event| event.id != EventId::Item(77));
    follow(&mut t);
    assert_eq!((t.said(), t.desk.picked, t.desk.selected), ("What was selected has changed elsewhere and was let go", None, None));
    let tasks = t.plan.tasks.len();
    t.press(Press::Remove);
    assert_eq!(t.plan.tasks.len(), tasks);
    // The block that is asked about: the question is not about the next one.
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 2, 0, 600, 645), Block::new(2, 1, 0, 660, 720)];
    t.plan.key_blocks();
    t.type_keys("c");
    t.plan.blocks.remove(0);
    follow(&mut t);
    assert_eq!((t.said(), t.desk.asking), ("The block that was asked about has changed elsewhere", None));
    // Another one that goes leaves it open, at its new place.
    let mut t = table();
    t.plan.blocks = vec![Block::new(1, 2, 0, 600, 645), Block::new(2, 1, 0, 660, 720)];
    t.plan.key_blocks();
    t.type_keys("cj");
    assert_eq!(t.desk.asking, Some(1));
    t.plan.blocks.remove(0);
    follow(&mut t);
    assert_eq!((t.said(), t.desk.asking), ("", Some(0)));
    // What was done here is no news.
    let mut t = table();
    t.type_keys("jx");
    assert_eq!(t.said(), "Done: report");
    t.type_keys("je");
    t.write("\"letters\" mon 9-10");
    t.press(Press::Enter);
    assert!(t.said().starts_with("Saved: letters"), "{}", t.said());
}

/// The events of the app's older dialogs have no length, only an hour. The
/// keys reach them like any other.
#[test]
fn an_event_without_a_length_is_picked_with_the_keys() {
    let mut t = table();
    t.plan.events = vec![Event::new(EventId::Item(21), 0, 900, 900, "optician", 0), Event::new(EventId::Item(22), 0, 1000, 1060, "call", 0)];
    t.plan.key_blocks();
    let picked = |t: &Table| t.desk.picked;
    t.press(Press::Tab);
    assert_eq!(picked(&t), Some(Item::Event(EventId::Item(21))));
    t.press(Press::Tab);
    assert_eq!(picked(&t), Some(Item::Event(EventId::Item(22))));
    t.press(Press::BackTab);
    t.press(Press::Enter);
    assert_eq!(t.desk.line.text, "\"optician\" 18.12 15:00 @me");
    t.keys(&[Press::Escape, Press::Key('/')]);
    t.write("opti");
    t.press(Press::Enter);
    assert_eq!(picked(&t), Some(Item::Event(EventId::Item(21))));
}

/// While a line is open another device changes the same item. Only what was
/// changed in the line is written then, and the line says that there is more.
#[test]
fn a_line_puts_nothing_back_that_changed_elsewhere() {
    const NEWS: &str = "changed elsewhere meanwhile: what you leave alone stays as it is there";
    let follow = |t: &mut Table| t.desk.follow(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    let mut t = table();
    t.type_keys("je");
    assert_eq!(t.desk.line.text, "\"report\" 2h by 19.12 21:00");
    let task = &mut t.plan.tasks[0];
    (task.due, task.estimate, task.star, task.severity) = (Some((6, 1200)), Some(180), true, Some(5));
    follow(&mut t);
    t.write("\"report, final\" 2h by 19.12 21:00");
    assert!(t.line_says().starts_with(NEWS) && t.line_says().contains("report, final · 3h · due Thu 24 Dec 20:00 · severity 5"), "{}", t.line_says());
    t.press(Press::Enter);
    let task = t.plan.task(1).unwrap();
    assert_eq!((task.name.as_str(), task.due, task.estimate, task.severity), ("report, final", Some((6, 1200)), Some(180), Some(5)));
    // What was changed on both is what this line says, for it is the last.
    t.type_keys("e");
    t.plan.tasks[0].estimate = Some(60);
    follow(&mut t);
    t.write(&t.desk.line.text.replace("3h", "4h"));
    t.press(Press::Enter);
    assert_eq!(t.plan.task(1).unwrap().estimate, Some(240));

    // An event that was moved elsewhere is only named anew.
    t.click(Hit::Event { id: EventId::Item(11), day: 1, minute: 750.0, compact: false });
    t.press(Press::Enter);
    let event = t.plan.events.iter_mut().find(|event| event.id == EventId::Item(11)).unwrap();
    (event.day, event.start, event.end) = (2, 600, 660);
    t.plan.index();
    follow(&mut t);
    t.write(&t.desk.line.text.replace("market", "flea market"));
    assert!(t.line_says().contains("flea market · Sun 20 Dec 10:00–11:00"), "{}", t.line_says());
    t.press(Press::Enter);
    let event = t.event("flea market");
    assert_eq!((event.day, event.start, event.end), (2, 600, 660));

    // The day and the hours are two things: what one device has done to the one
    // and this one to the other both holds. So it is with a deadline.
    t.press(Press::Escape);
    t.click(Hit::Event { id: EventId::Item(11), day: 2, minute: 610.0, compact: false });
    t.press(Press::Enter);
    let line = t.desk.line.text.clone();
    assert!(line.contains("20.12 10:00-11:00"), "{line}");
    let event = t.plan.events.iter_mut().find(|event| event.id == EventId::Item(11)).unwrap();
    event.day = 5;
    t.plan.index();
    follow(&mut t);
    t.write(&line.replace("10:00-11:00", "16:00-17:00"));
    t.press(Press::Enter);
    let event = t.event("flea market");
    assert_eq!((event.day, event.start, event.end), (5, 960, 1020));
    t.keys(&[Press::Escape, Press::Escape]);
    t.type_keys("j");
    while t.desk.selected != Some(1) {
        t.type_keys("j");
    }
    t.type_keys("e");
    let line = t.desk.line.text.clone();
    assert!(line.contains("by 24.12 20:00"), "{line}");
    t.plan.tasks[0].due = Some((10, 1200));
    follow(&mut t);
    t.write(&line.replace("20:00", "16:00"));
    t.press(Press::Enter);
    assert_eq!(t.plan.task(1).unwrap().due, Some((10, 960)));

    // Nobody has changed anything: there is nothing to say.
    t.type_keys("je");
    assert!(!t.line_says().contains("elsewhere"), "{}", t.line_says());
}

/// A line that is open over midnight means the same day as before: "18.12"
/// alone would be next year's then.
#[test]
fn a_line_that_is_open_over_midnight_keeps_its_day() {
    let mut t = table();
    t.plan.tasks[0].due = Some((0, 1440));
    t.plan.tasks[0].name = "work of 18.12".into();
    t.type_keys("je");
    assert_eq!(t.desk.line.text, "\"work of 18.12\" 2h by 18.12");
    t.write("\"work of 18.12\" 3h by 18.12");
    let midnight = |t: &mut Table| {
        t.plan.today = t.plan.today.succ_opt().unwrap();
        t.plan.now = 1;
        t.plan.tasks.iter_mut().filter_map(|task| task.due.as_mut()).for_each(|due| due.0 -= 1);
        t.plan.events.iter_mut().for_each(|event| event.day -= 1);
        t.plan.index();
        t.desk.after_midnight(1);
        t.desk.follow(&Scene { plan: &t.plan, order: &t.order, parts: ALL });
    };
    midnight(&mut t);
    assert_eq!(t.desk.line.text, "\"work of 18.12\" 3h by 18.12.2026");
    t.press(Press::Enter);
    let task = t.plan.task(1).unwrap();
    assert_eq!((task.due, task.estimate), (Some((-1, 1440)), Some(180)));
    // Nor is a day that was typed into it, or into a new line, another one now.
    t.type_keys("n");
    let today = t.plan.day_written(0);
    t.write(&format!("Party {today} 23-1"));
    midnight(&mut t);
    assert_eq!(t.desk.line.text, format!("Party {today}.2026 23-1"));
    t.press(Press::Escape);
    // One that is still to come is written as it was, and nothing is changed.
    t.type_keys("ke");
    let before = t.desk.line.text.clone();
    midnight(&mut t);
    assert_eq!(t.desk.line.text, before);
    t.press(Press::Enter);
    assert_eq!(t.said(), "Nothing has changed");
}

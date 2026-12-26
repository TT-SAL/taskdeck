//! What CONSOLE does by itself: the light that draws the eye before a start,
//! and the night, in which the screen goes quiet while nobody uses it. When
//! that is, and how strong, is `console::watch`'s; here it meets the window.

use std::sync::mpsc;

use super::*;
use crate::console::watch::{AWAKE, CALM, Done, FALLS_ASLEEP, URGENT, WAKES, Watch, afterglow, breath, pulse};
use crate::skin::console::picture;
use egui::{ColorImage, Event};

/// The chosen picture as it lies behind the glass: by day, at night, and
/// while the screen sleeps. By day only the day's is kept.
#[derive(Default)]
pub(super) struct Pictures {
    /// The file they were made from.
    of: String,
    day: Option<TextureHandle>,
    night: Option<TextureHandle>,
    asleep: Option<TextureHandle>,
    /// One that is being worked out beside the frames.
    making: Option<(picture::Look, mpsc::Receiver<ColorImage>)>,
}

/// How long before the night its pictures are made, in minutes.
const AHEAD: i32 = 2;

impl Pictures {
    fn slot(&mut self, look: picture::Look) -> &mut Option<TextureHandle> {
        match look {
            picture::Look::Day => &mut self.day,
            picture::Look::Night => &mut self.night,
            picture::Look::Asleep => &mut self.asleep,
        }
    }

    /// Which of the three are there.
    #[cfg(test)]
    pub(super) fn there(&self) -> [bool; 3] {
        [&self.day, &self.night, &self.asleep].map(Option::is_some)
    }

    fn put(&mut self, ctx: &Context, look: picture::Look, picture: ColorImage) {
        *self.slot(look) = Some(ctx.load_texture(format!("console picture {look:?}"), picture, egui::TextureOptions::LINEAR));
    }

    /// Takes what has been finished, and begins with the first of these that is
    /// missing. One takes half a second, for which the screen would stand still
    /// at ten in the evening, in the middle of a word.
    fn make(&mut self, ctx: &Context, dirs: &AppDirs, wanted: &[picture::Look]) {
        if let Some((look, made)) = &self.making {
            let look = *look;
            match made.try_recv() {
                Ok(picture) => self.put(ctx, look, picture),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => self.put(ctx, look, graded(dirs, &self.of, look)),
            }
            self.making = None;
        }
        let Some(look) = wanted.iter().copied().find(|look| self.slot(*look).is_none()) else { return };
        let (send, made) = mpsc::channel();
        let (dirs, name, ctx) = (dirs.clone(), self.of.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Nobody waits for it any more where another picture was chosen.
            let _ = send.send(graded(&dirs, &name, look));
            ctx.request_repaint();
        });
        self.making = Some((look, made));
    }
}

fn graded(dirs: &AppDirs, name: &str, look: picture::Look) -> ColorImage {
    let photo = read_background(dirs, name);
    picture::look(photo.width() as usize, photo.height() as usize, photo.as_raw(), look)
}

/// The night, and what the screen does about it.
pub(super) struct Night {
    watch: Watch,
    /// Something that was pressed in the dark is not let go yet: it woke the
    /// screen, and does nothing else. And whether it was still held when the
    /// last frame began.
    waking: bool,
    held: bool,
    /// How far the night's look and the sleep have come in, 0 to 1.
    dark: f32,
    asleep: f32,
    /// Something moves by itself, and needs the next frame.
    moves: bool,
}

impl Default for Night {
    fn default() -> Night {
        Night { watch: Watch::new(crate::clock::now()), waking: false, held: false, dark: 0.0, asleep: 0.0, moves: false }
    }
}

/// How strong the moving lights are in this frame.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Shines {
    /// Around Next up, and around the alert.
    pub(super) next_up: f32,
    pub(super) alert: f32,
    /// On the board: around what begins, and along a deadline that is close.
    pub(super) begins: f32,
    pub(super) last: f32,
    /// On what another device has changed.
    pub(super) changed: f32,
}

/// Whether an event is something that is pressed, typed or turned.
fn is_press(event: &Event) -> bool {
    matches!(event, Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) | Event::PointerButton { .. } | Event::MouseWheel { .. } | Event::Touch { .. })
}

impl Night {
    /// What happened to the window since the last frame. What woke the screen
    /// is taken out of `events`, until it is let go.
    fn take(&mut self, events: &mut Vec<Event>, held: bool, now: DateTime<Local>, night: bool) {
        let slept = self.watch.asleep(now, night);
        let mut woke = false;
        for event in events.iter() {
            woke |= match event {
                Event::PointerMoved(at) => self.watch.take(Done::Moved(at.x, at.y), now, night),
                // Something that is let go was pressed before.
                Event::Key { pressed: false, .. } | Event::PointerButton { pressed: false, .. } => false,
                event if is_press(event) => self.watch.take(Done::Pressed, now, night),
                _ => false,
            };
        }
        if slept && woke {
            self.waking = true;
        } else if !self.held {
            self.waking = false;
        }
        self.held = held;
        if self.waking {
            events.retain(|event| !is_press(event));
        }
    }

    /// How far it sleeps, 0 to 1.
    pub(super) fn asleep(&self) -> f32 {
        self.asleep
    }

    /// Whether nothing on the screen answers: it sleeps, or has just been woken.
    pub(super) fn is_deaf(&self) -> bool {
        self.waking || self.asleep > 0.5
    }
}

/// The minute of the day.
fn minute_of(now: DateTime<Local>) -> i32 {
    (now.hour() * 60 + now.minute()) as i32
}

impl TaskApp {
    /// Before anything reads a key: whether the screen sleeps, and what only
    /// wakes it, which nothing else in the app gets to see. A window over the
    /// board keeps it awake, for that waits for an answer.
    pub(in crate::ui) fn console_watch(&mut self, ctx: &Context) {
        let now = crate::clock::now();
        let night = layout::night_at(self.console.settings.night, minute_of(now));
        if self.any_modal_open() {
            self.console.night.watch = Watch::new(now);
        }
        ctx.input_mut(|i| {
            let held = i.pointer.any_down() || !i.keys_down.is_empty() || i.smooth_scroll_delta != egui::Vec2::ZERO;
            self.console.night.take(&mut i.events, held, now, night);
        });
        let asleep = self.console.night.watch.asleep(now, night);
        if asleep {
            // A page is put away; what was changed on it holds already.
            self.console.page = None;
        }
        let dark = ctx.animate_bool_with_time(egui::Id::new("console_dark"), night, FALLS_ASLEEP);
        let sleeps = ctx.animate_bool_with_time(egui::Id::new("console_sleeps"), asleep, if asleep { FALLS_ASLEEP } else { WAKES });
        let of = &mut self.console.night;
        (of.dark, of.asleep) = (dark, sleeps);
        of.moves = [(dark, night), (sleeps, asleep)].iter().any(|(at, on)| *at != f32::from(u8::from(*on)));
        if of.waking && ctx.memory(|memory| memory.focused().is_some()) && !self.console.desk.line.open && !self.notes_focused {
            // Nor does it put the keyboard anywhere.
            ctx.memory_mut(|memory| memory.stop_text_input());
        }
    }

    /// When the screen falls asleep, if it does: nobody asks for a frame then.
    pub(in crate::ui) fn console_falls_asleep(&self, now: DateTime<Local>) -> Option<DateTime<Local>> {
        let at = self.console.night.watch.sleeps_at();
        Some(at).filter(|at| self.skin().own_screen && *at > now && (*at - now).num_seconds() <= AWAKE && layout::night_at(self.console.settings.night, minute_of(*at)))
    }

    /// Whether something on the screen moves by itself, so that the app must
    /// not rest (`initialization::App`).
    pub(crate) fn in_motion(&self) -> bool {
        self.skin().own_screen && self.console.night.moves
    }

    /// The lights of this frame.
    pub(super) fn console_shines(&mut self, ctx: &Context, laid: &Laid) -> Shines {
        let cues = laid.shown().cues;
        let since = self.date.second() as f32 + self.date.nanosecond() as f32 / 1e9;
        let time = ctx.input(|i| i.time);
        let last = laid.board.days.iter().flat_map(|row| &row.pins).any(|pin| pin.urgency == layout::Urgency::Final);
        let next_up = if cues.begins { pulse(since) } else { cues.soon.then(|| breath(time, CALM)) };
        let (alert, last) = (pulse(since).filter(|_| cues.ended), last.then(|| breath(time, URGENT)));
        let changed = self.console.elsewhere.as_ref().and_then(|(_, when)| afterglow(when.elapsed().as_secs_f32()));
        if changed.is_none() {
            self.console.elsewhere = None;
        }
        self.console.night.moves |= next_up.is_some() || alert.is_some() || last.is_some() || changed.is_some();
        if self.console.night.moves {
            ctx.request_repaint();
        }
        Shines {
            next_up: next_up.unwrap_or(0.0),
            alert: alert.unwrap_or(0.0),
            begins: if cues.begins { next_up.unwrap_or(0.0) } else { 0.0 },
            last: last.unwrap_or(0.0),
            changed: changed.unwrap_or(0.0),
        }
    }

    /// The picture behind it all, as dark as the night has come.
    pub(super) fn console_behind(&mut self, ctx: &Context, ground: &egui::Painter, stage: Rect) {
        let (dark, asleep) = (self.console.night.dark, self.console.night.asleep);
        let name = self.background_options.get(self.selected_background_index).cloned().unwrap_or_default();
        if self.console.pictures.of != name {
            self.console.pictures = Pictures { of: name.clone(), ..Pictures::default() };
        }
        let near = layout::night_at(self.console.settings.night, (minute_of(self.date) + AHEAD) % plan::DAY);
        let of = &mut self.console.pictures;
        if of.day.is_none() && of.night.is_none() {
            // The first is needed at once.
            let look = if dark < 1.0 { picture::Look::Day } else { picture::Look::Night };
            of.put(ctx, look, graded(&self.dirs, &name, look));
        }
        let night_comes = near || layout::night_at(self.console.settings.night, minute_of(self.date));
        if night_comes {
            of.make(ctx, &self.dirs, &[picture::Look::Night, picture::Look::Asleep, picture::Look::Day]);
        } else {
            of.make(ctx, &self.dirs, &[picture::Look::Day]);
            if dark == 0.0 && of.day.is_some() {
                (of.night, of.asleep) = (None, None);
            }
        }
        // Until the other one is there, the one before it stays.
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let night = match (&of.day, &of.night) {
            (_, None) => 0.0,
            (None, Some(_)) => 1.0,
            (Some(_), Some(_)) => dark,
        };
        let sleeps = if of.asleep.is_some() { asleep } else { 0.0 };
        for (texture, strength) in [(&of.day, if night < 1.0 { 1.0 } else { 0.0 }), (&of.night, if sleeps < 1.0 { night } else { 0.0 }), (&of.asleep, sleeps)] {
            if let Some(texture) = texture.as_ref().filter(|_| strength > 0.0) {
                ground.image(texture.id(), stage, whole, Color32::WHITE.gamma_multiply(strength));
            }
        }
    }

    /// While the screen sleeps, everything but the top band sinks into the
    /// picture.
    pub(super) fn console_veil(&self, pen: &Pen) {
        let Some(picture) = self.console.pictures.asleep.as_ref().filter(|_| self.console.night.asleep > 0.0) else { return };
        let (over, size) = (Color32::WHITE.gamma_multiply(side::SLEEPS * self.console.night.asleep), look::SIZE);
        for [x, y, w, h] in side::sleeping() {
            let part = Rect::from_min_max(pos2(x / size.x, y / size.y), pos2((x + w) / size.x, (y + h) / size.y));
            pen.painter.image(picture.id(), pen.rect(x, y, w, h), part, over);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use egui::Modifiers;

    fn at(minute: u32, second: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 18, 22, minute, second).single().unwrap()
    }

    fn key(key: Key, pressed: bool, repeat: bool) -> Event {
        Event::Key { key, physical_key: None, pressed, repeat, modifiers: Modifiers::NONE }
    }

    fn click(pressed: bool) -> Event {
        Event::PointerButton { pos: pos2(700.0, 300.0), button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// A key that is pressed in the dark reaches nothing, however long it is
    /// held and whatever it writes; the next one does.
    #[test]
    fn a_key_pressed_in_the_dark_reaches_nothing() {
        let mut night = Night { watch: Watch::new(at(0, 0)), ..Night::default() };
        let mut frame = |events: &[Event], held: bool, now| {
            let mut events = events.to_vec();
            night.take(&mut events, held, now, true);
            (events.len(), night.waking)
        };
        assert_eq!(frame(&[key(Key::X, true, false), Event::Text("x".into())], true, at(1, 0)), (2, false), "the screen is awake");
        assert_eq!(frame(&[key(Key::X, false, false)], false, at(1, 1)), (1, false));
        assert_eq!(frame(&[key(Key::X, true, false), Event::Text("x".into())], true, at(9, 0)), (0, true));
        assert_eq!(frame(&[key(Key::X, true, true), Event::Text("x".into())], true, at(9, 1)), (0, true), "held down");
        assert_eq!(frame(&[key(Key::X, false, false)], false, at(9, 2)), (0, true), "let go");
        assert_eq!(frame(&[], false, at(9, 3)), (0, false));
        assert_eq!(frame(&[key(Key::X, true, false), Event::Text("x".into())], true, at(9, 4)), (2, false));
        // Pressed and let go within a frame, and the next key in the next.
        assert_eq!(frame(&[key(Key::X, true, false), key(Key::X, false, false)], false, at(20, 0)), (0, true));
        assert_eq!(frame(&[key(Key::J, true, false)], true, at(20, 0)), (1, false));
    }

    /// Nor does a click, or the wheel; and moving the pointer only wakes.
    #[test]
    fn a_click_in_the_dark_reaches_nothing() {
        let mut night = Night { watch: Watch::new(at(0, 0)), ..Night::default() };
        let mut events = vec![Event::PointerMoved(pos2(700.0, 300.0)), click(true)];
        night.take(&mut events, true, at(5, 0), true);
        assert_eq!((events.len(), night.waking), (1, true), "where the pointer is may be known");
        let mut events = vec![click(false)];
        night.take(&mut events, false, at(5, 1), true);
        assert_eq!((events.len(), night.waking), (0, true));
        let mut events = vec![click(true), click(false)];
        night.take(&mut events, false, at(5, 2), true);
        assert_eq!((events.len(), night.waking), (2, false));
        let mut events = vec![Event::PointerMoved(pos2(700.0, 300.0)), Event::PointerMoved(pos2(720.0, 300.0)), click(true)];
        night.take(&mut events, true, at(30, 0), true);
        assert_eq!(events.len(), 3, "the hand on the mouse had woken it before the click");
    }
}

//! The new main screen, CONSOLE (DOCUMENTATION.md §14.19): one board on which
//! the week is seen and planned, drawn whole for the skin of that name
//! (`skin::Skin::own_screen`). What stands where is `skin::console`'s; the
//! app's windows (Settings, the archive, the questions) open over it as over
//! the other skins.

use super::*;
use crate::skin::console::{self as look, Frame, Pen};

/// The windows whose place never changes, in the stage's points.
const LANDMARKS: Frame = Frame::new(993.0, 2.0, 456.0, 90.0, 20.0);
const TASKDECK: Frame = Frame::new(1455.0, 2.0, 463.0, 160.0, 20.0);
const LOAD: Frame = Frame::new(1455.0, 168.0, 463.0, 110.0, 20.0);
const TASKS: Frame = Frame::new(1455.0, 284.0, 463.0, 680.0, 20.0);
const NOTES: Frame = Frame::new(1455.0, 970.0, 463.0, 106.0, 20.0);

/// Where the day rows' time area starts on the board, and how wide it is.
const TIME_LEFT: f32 = 150.0;
const TIME_WIDTH: f32 = 1300.0;

impl TaskApp {
    /// The whole screen, in place of the top bar and the three columns.
    pub(super) fn show_console(&mut self, ui: &mut Ui, _modal_owned_frame: bool) {
        let ctx = ui.ctx().clone();
        let window = ctx.content_rect();
        let ground = ctx.layer_painter(egui::LayerId::background());
        ground.rect_filled(window, CornerRadius::ZERO, Color32::BLACK);
        let stage = look::stage(window, ctx.pixels_per_point());
        if let Some(picture) = self.background_image_texture.as_ref() {
            let uv = cover_uv(picture.size_vec2(), stage.size());
            ground.image(picture.id(), stage, uv, Color32::from_gray(176));
        }
        let pen = Pen::new(ground.with_clip_rect(stage), stage, ctx.pixels_per_point(), Default::default());
        self.console_top(&pen);
        self.console_board(&pen);
        self.console_side(&pen);
    }

    /// The top band: the clock, Next up and the landmarks.
    fn console_top(&self, pen: &Pen) {
        let mono = look::set(look::MONO_SEMI, 13.0).spaced(0.52);
        let day = self.date.format("%a %-d %b").to_string().to_uppercase();
        let week = format!(" · W{}", self.date.iso_week().week());
        // The clock's window is as wide as what stands in it: the figure (164
        // units at 58/60), the lines beside it, and their margins.
        let lines = pen.width(&day, mono) + pen.width(&week, mono);
        let clock = Frame::new(2.0, 2.0, 3.0 + 12.0 + 164.0 * 58.0 / 60.0 + 16.0 + lines + 16.0 + 3.0, 90.0, 0.0);
        look::plate(pen, &clock);
        let [x, y, w, h] = clock.screen();
        pen.fill(x, y, w, h, look::GLASS_TOP);
        look::clock(pen, 17.0, 18.0, &self.date.format("%H:%M").to_string());
        let end = pen.text(191.53, 32.5, &day, mono, Color32::from_rgb(227, 235, 242));
        pen.text(end, 32.5, &week, mono, look::FAINT);

        let left = clock.x + clock.w + 6.0;
        let next = Frame::new(left, 2.0, 987.0 - left, 90.0, 20.0);
        for (frame, legend, code) in [(next, "Next up", "M-02"), (LANDMARKS, "Landmarks", "M-03")] {
            self.console_window(pen, &frame, legend, code, look::GLASS_TOP);
        }
    }

    /// The side column: the typed line, load, the tasks and the notes.
    fn console_side(&self, pen: &Pen) {
        self.console_window(pen, &TASKDECK, "TaskDeck", "M-04", look::GLASS_SIDE);
        self.console_window(pen, &LOAD, "Load", "M-05", look::GLASS_SIDE);
        self.console_window(pen, &TASKS, "Tasks", "M-06", look::GLASS_SIDE);
        self.console_window(pen, &NOTES, "Notes", "M-07", look::GLASS_NOTES);
    }

    /// An empty window with its title strip.
    fn console_window(&self, pen: &Pen, frame: &Frame, legend: &str, code: &str, glass: Color32) {
        look::plate(pen, frame);
        let [x, y, w, h] = frame.screen();
        pen.fill(x, y, w, h, glass);
        let end = look::strip(pen, frame, legend, code, false);
        look::ticks(pen, frame.y + 10.0, end + 8.0, frame.x + frame.w - 62.0);
    }

    /// The board's four windows, empty: the hours over the days, the weekdays
    /// over the weeks.
    fn console_board(&self, pen: &Pen) {
        for (legend, y, h) in [("Today", 100.0, 116.0), ("Tomorrow", 220.0, 124.0), ("Days after", 348.0, 382.0), ("Weeks ahead", 734.0, 342.0)] {
            let frame = Frame::new(1.0, y, 1448.0, h, 16.0);
            look::plate(pen, &frame);
            let [x, top, w, height] = frame.screen();
            pen.fill(x, top, w, height, look::GLASS_TOP);
            let lit = legend == "Today";
            look::board_strip(pen, &frame, legend, lit);
            let colour = if lit { look::ETCHED_LIT } else { look::SCALE };
            if legend == "Weeks ahead" {
                for (i, day) in crate::tasks::WEEKDAY_NAMES.iter().enumerate() {
                    look::mark(pen, TIME_LEFT + TIME_WIDTH / 7.0 * i as f32, y, &day.to_uppercase(), look::WEEKDAYS, 9.0, colour);
                }
            } else {
                for hour in 8..24 {
                    let x = TIME_LEFT + ((hour - 8) as f32 * TIME_WIDTH / 16.0).round();
                    look::mark(pen, x, y, &format!("{hour:02}"), look::HOURS, 5.0, colour);
                }
            }
        }
    }
}

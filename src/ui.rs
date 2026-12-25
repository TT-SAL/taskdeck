use std::{collections::HashMap, error::Error, fs, path::PathBuf, process::{Command, exit}, sync::Arc, time::Instant};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Timelike, Weekday};
use egui::{self, Align, Button, Color32, ColorImage, ComboBox, Context, CornerRadius, Event, FontData, FontDefinitions, FontFamily, FontId, Grid, Key, Label, Layout, Margin, PointerButton, Pos2, Rect, RichText, Stroke, StrokeKind, TextureHandle, Ui, Vec2, ViewportCommand, pos2, vec2};
use image::{ImageBuffer, Rgba};
use winit::event_loop::EventLoopProxy;

use crate::{archive::{self, ArchiveKey, ArchiveLog, Archived, KindFilter, Outcome, OutcomeFilter}, board::{self}, deck::{self, Deck}, deck_sync, calendarwidgets, color::{self, ColorScheme}, initialization::{DESIGN_WIDTH_POINTS, FRAME_CAP_DEFAULT, FRAME_CAP_MAX, FRAME_CAP_MIN, FRAME_CAP_AUTO, FRAME_CAP_UNCAPPED, UI_SCALE_AUTO, UI_SCALE_FIT_MAX, UI_SCALE_MAX, UI_SCALE_MIN, clamp_frame_cap, clamp_ui_scale_percent, frame_cap_to_file}, paths::AppDirs, planner, subscriptions, utilities::{self, next_three_weekdays, resolve_colorscheme}, tasks::{self, Active}, weather};

/// The calendar's column headings. The same Monday-first list a `Recurrence`
/// bit indexes into, so there is one place a weekday is named.
const WEEK_DAYS: [&str; 7] = tasks::WEEKDAY_NAMES;

/// Labels for an undated task's **horizon** and a dated one's **severity**,
/// and the order a combo presents the horizons in. Defined next to the model
/// they describe (`tasks`).
const HORIZON: [&str; 4] = tasks::HORIZON_LABELS;
const HORIZON_DISPLAY_ORDER: [u8; 4] = tasks::HORIZON_DISPLAY_ORDER;
const IMPORTANCE: [&str; 5] = tasks::IMPORTANCE_LABELS;

/// How much accumulated error text the error window will hold before it stops
/// appending and says so. See `show_error`.
const ERROR_TEXT_CAP: usize = 1200;
const ERROR_TEXT_MORE: &str = "\n\n(more errors followed)";
/// Tallest the error window's text area gets before it scrolls.
const ERROR_TEXT_MAX_HEIGHT: f32 = 520.0;

/// The masthead's "behind" figure.
const PLANNER_BEHIND_COLOR: Color32 = Color32::from_rgb(240, 195, 107);

/* ─────────────────────────── Day planner layout ─────────────────────────── */

/// Height of one hour on the planner timeline.
///
/// The trade the whole window turns on: taller hours are easier to aim a
/// 15-minute block at, shorter ones put more of the day on screen at once. At
/// 48 the snap step is still a dozen points — a comfortable target — and a
/// full day is 1152, which fits inside the body of the window on an ordinary
/// screen with only the small hours left to scroll to.
const PLANNER_HOUR_HEIGHT: f32 = 48.0;
/// Width of the hour-label gutter down the left of the timeline.
const PLANNER_GUTTER_WIDTH: f32 = 52.0;
/// Width of the backlog tray.
const PLANNER_TRAY_WIDTH: f32 = 268.0;
/// Grab area at the bottom of a block for resizing it. Generous: this is the
/// only way to change a block's length with the pointer, and at eight points it
/// was under six pixels on a scaled-down window — a target you had to hunt for.
const PLANNER_RESIZE_HANDLE: f32 = 14.0;
/// A block at least this tall puts its name on a second line under the times.
/// Below it the name shares the row, right-aligned. Sized for the time line plus
/// a `PLANNER_NAME_SIZE` name plus the block's own vertical margins.
const PLANNER_TWO_LINE_BLOCK: f32 = 46.0;
/// Hour brought into view when opening a day that isn't today.
const PLANNER_DEFAULT_SCROLL_HOUR: f32 = 7.0;
/// Height of the footer. Reserved whether or not anything is selected, so
/// selecting doesn't shift the timeline under the pointer; it carries the day's
/// gesture hints when the selection is empty. Tall enough for the combo boxes,
/// which are the deepest things the row ever holds.
const PLANNER_INSPECTOR_HEIGHT: f32 = 46.0;
/// Point size of the weekday in the masthead — the day popup's headline size,
/// kept because it is the one thing worth carrying over from that window.
const PLANNER_WEEKDAY_SIZE: f32 = 50.0;
/// Gap between the masthead's outermost controls and the window edge. The
/// window frame's own margin is small enough that the day stepper and the ✕ sat
/// in the corners; this is what keeps them off it.
const PLANNER_EDGE_MARGIN: f32 = 14.0;
/// How much of the window the planner leaves showing around itself. Wider than
/// it is tall: a strip of calendar down each side says what is behind the
/// window, while every point of height is another few minutes of the day.
const PLANNER_WINDOW_INSET: Vec2 = Vec2::new(160.0, 64.0);

/* ─────────────────────────── Planner type scale ───────────────────────────
 *
 * Three sizes, used everywhere in the planner instead of a literal per call
 * site. The app sets Body at 18 points and Button at 22 (see `set_styles`)
 * because it is meant to be read from across the room; the planner had drifted
 * to 11–14, which is a different application's typography and looked it next to
 * a 22-point combo box. These sit under the body size — a timeline is denser
 * than a task card, and a 15-minute block has to fit its own name — without
 * dropping into the footnote range.
 */

/// Names: block titles, tray card titles, the selected item in the footer.
const PLANNER_NAME_SIZE: f32 = 17.0;
/// Everything that qualifies a name: times, deadlines, field labels, hints.
const PLANNER_META_SIZE: f32 = 15.0;
/// Section headings and the second line of a tray card.
const PLANNER_FINE_SIZE: f32 = 13.0;
/// Step the automatic UI scale quantizes points-per-pixel to. See
/// `apply_ui_scale` — a quarter step keeps the layout close to the size that
/// fits while giving text a much better chance of a whole-pixel height.
const PPP_QUANTUM: f32 = 0.25;

/// Severity seeded onto a task the moment the due editor gives it its first
/// deadline. Mid-scale: a dated task is scored by how bad missing the date is,
/// the user hasn't said yet, and the footer is right there to adjust it.
const PLANNER_NEW_TASK_IMPORTANCE: u8 = 2;

/// Horizon given to a task created on the timeline or in the quick-add:
/// "within a week", the middle of the road. Matches the New Task dialog's
/// default, so where a task was typed doesn't change what it is.
const PLANNER_NEW_TASK_HORIZON: u8 = 1;

/// Text size in the hover tip that names a day's items in full.
const CELL_TIP_SIZE: f32 = 14.0;

/// How many of a day's items the hover tip will name before it starts counting
/// them instead. The tip is a floating popup with the whole window to grow
/// into, so this is not about space — it is a ceiling so that a pathological
/// day cannot produce a tip taller than the screen.
const CELL_TIP_MAX_ROWS: usize = 14;

/* ──────────────────────────────── The archive ─────────────────────────────
 *
 * A ledger, and deliberately built like the planner rather than like the grid
 * it replaces: a masthead that says what the rows add up to, a body you read,
 * and a footer that acts on whatever is selected. The old window was a fixed
 * 500×800 three-column table in hardcoded Dracula colours with a "Show more"
 * button under it — it could tell you that a thing had happened and the date it
 * happened on, and nothing else at all.
 */

/// How much of the window the archive leaves showing around itself. Narrower
/// than the planner: a ledger is a column of lines, and a very wide one is
/// harder to read, not easier.
const ARCHIVE_WINDOW_INSET: Vec2 = Vec2::new(420.0, 96.0);
/// Bounds on its width. The floor is what the filter row needs before its two
/// ends meet; the ceiling is where a line of text stops being a line.
const ARCHIVE_MIN_WIDTH: f32 = 620.0;
const ARCHIVE_MAX_WIDTH: f32 = 1080.0;
/// Width of the date spine down the left of the ledger — "15 Aug" over
/// "Wed 21:04" in the mono face, which is what sets the number.
const ARCHIVE_DATE_COLUMN: f32 = 92.0;
/// Height of the footer. Reserved whether or not a row is selected, so
/// selecting one doesn't shift the ledger under the pointer — the same bargain
/// the planner's inspector makes.
const ARCHIVE_FOOTER_HEIGHT: f32 = 62.0;
/// The archive's type scale, one step under the planner's: this is a document
/// you read at the desk, not a timeline you aim a pointer at.
const ARCHIVE_NAME_SIZE: f32 = 16.0;
const ARCHIVE_META_SIZE: f32 = 14.0;
const ARCHIVE_FINE_SIZE: f32 = 12.0;
/// Month headings, in the same face the planner's tray headings use.
const ARCHIVE_MONTH_SIZE: f32 = 13.0;

/// Everything the archive window remembers between frames.
///
/// One struct rather than the four loose fields this replaces (`archive`,
/// `offset`, `display_archive_flag`, and a confirmation flag it would otherwise
/// have needed): `CODE_REVIEW.md` D6 asks for the modal booleans to stop
/// multiplying, and the honest way to do that is for a screen to own its own
/// state rather than scattering it across `TaskApp`.
#[derive(Default)]
struct ArchiveView {
    open: bool,
    filter: archive::Filter,
    /// The row the footer is editing.
    selected: Option<ArchiveKey>,
    /// Row awaiting a "forget this permanently" confirmation. Forgetting is the
    /// only genuinely irreversible thing in the app, so it asks — restoring
    /// does not, because it can simply be done again.
    confirm_forget: Option<ArchiveKey>,
    /// Set for the one frame after `/` is pressed, to put the caret in the
    /// search field. One frame, not every frame — see `planner_naming_focus`
    /// for what re-requesting focus every frame does to a text field.
    ///
    /// Deliberately **not** set on open. The archive is mostly read, not
    /// searched, and a field that grabs the keyboard the moment the window
    /// appears takes every letter shortcut with it — `A` would type an `a`
    /// instead of closing the window it just opened.
    focus_search: bool,
    /// The board is synced: the Forget dialog says where deleted text
    /// lingers (SYNC.md §4.7) and offers Purge history. Set each frame.
    synced: bool,
}

/* ─────────────────────────── The settings sheet ───────────────────────────
 *
 * One column of labelled rows in named sections, at a width the sheet chooses
 * rather than one it is cut off at. What was here before was a single-column
 * `Grid` used as a spacer — every row a `horizontal_centered` with a pair of
 * `end_row()`s after it for padding — inside a window pinned to 400×300 with
 * far more than that in it, so nothing lined up with anything and the last
 * rows fell out of the bottom.
 */

/// Width of the settings window, and of the colour-scheme manager beside it.
const SETTINGS_WIDTH: f32 = 660.0;
/// Width of the label column. Every section shares it, so the controls line up
/// down the whole sheet rather than per section.
const SETTINGS_LABEL_COLUMN: f32 = 200.0;
/// Width of a combo box or slider in the control column.
const SETTINGS_CONTROL_WIDTH: f32 = 240.0;
/// Height at which the body starts scrolling instead of growing.
const SETTINGS_MAX_BODY_HEIGHT: f32 = 660.0;
/// Row labels and control text. Under the 18-point body size: a settings sheet
/// is a dense form, not something read from across the room.
const SETTINGS_LABEL_SIZE: f32 = 16.0;
/// Units, ranges, and the notes that qualify a control.
const SETTINGS_FINE_SIZE: f32 = 13.0;
/// Section headings, in the same face the planner's tray headings use.
const SETTINGS_SECTION_SIZE: f32 = 13.0;

/* ─────────────────────────── The weather column ───────────────────────────
 *
 * The forecast is a 4×3 grid of two-hour slots per day, and the notepad sits
 * under it in the same column, so both are measured from the same numbers.
 */

/// Size of one forecast cell. Fixed, and painted rather than laid out — see
/// `display_stuff`.
const WEATHER_CELL: Vec2 = Vec2::new(80.0, 78.0);
/// Gap between cells, in both directions.
const WEATHER_CELL_GAP: f32 = 10.0;
/// Columns of cells in a day's grid.
const WEATHER_COLUMNS: f32 = 4.0;
/// Side of the sky icon inside a cell.
const WEATHER_ICON: f32 = 48.0;
/// Width of a day's grid, and therefore of the column the notepad shares with
/// it. Derived, so the notepad cannot drift wider than the forecast above it —
/// which is exactly what it had done.
const WEATHER_GRID_WIDTH: f32 =
    WEATHER_COLUMNS * WEATHER_CELL.x + (WEATHER_COLUMNS - 1.0) * WEATHER_CELL_GAP;

/* The column's two vertical gaps.
 *
 * These were both 75 points, and looked like nothing of the sort: the old cell
 * was a `Frame` laid out **bottom-up**, which anchored its content to the
 * bottom of an available rect the overflowing column had already exhausted, so
 * each grid was painted the better part of a cell-height *above* where the
 * layout had put it and swallowed most of the space above it. The numbers were
 * tuned against that, so making the cells honest (painting them at the rect
 * they are allocated) left all of it showing at once and pushed every grid down
 * the column. These are what the old arrangement actually measured. */

/// Between a weekday and its grid.
const WEATHER_LABEL_GAP: f32 = 6.0;
/// Between one day's grid and the next day's weekday.
const WEATHER_DAY_GAP: f32 = 16.0;

/// The weekday over a day's grid, centred on the grid rather than pushed into
/// place by an `add_space` guessed per call site — there were two different
/// guesses for what was supposed to be the same position.
fn weather_day_label(ui: &mut Ui, text: &str) {
    weather_label_over(ui, text, WEATHER_GRID_WIDTH);
}

/// The ground the weather tiles' halo is a shade of: about the frost's.
const TILE_GROUND: Color32 = Color32::from_rgb(60, 66, 76);
/// The dark wash over a weather tile's frost (black's alpha).
const TILE_WASH: u8 = 90;

/// What a weather tile stands on while the glow is on (§14.9): `frost`, the
/// blurred photograph, and a dark wash over it; nothing while it is off. It
/// had a shadow, which showed through the open tile as a dark smudge around
/// the sky (the owner: "doesn't look as clean as the other glow effects").
/// Over a light part of the photograph the frost alone left the readings
/// faint: the wash keeps them as legible as on the plain tile.
/// How light the photograph is in PASSE-PARTOUT's windows (§14.14): nearly
/// full, where the rest of the screen dims it to its tint.
const WINDOW_LIGHT: Color32 = Color32::from_gray(220);

fn paint_tile_ground(ui: &Ui, rect: Rect, frost: egui::Shape) {
    if crate::glow::level() == crate::initialization::TrialGlow::Off {
        return;
    }
    ui.painter().add(frost);
    ui.painter().rect_filled(rect, CornerRadius::same(15), Color32::from_black_alpha(TILE_WASH));
}

/// One two-hour slot of the forecast, `(hour, temperature, WMO code, day)`,
/// painted at `rect`: the hour along the top, the sky filling the bottom, the
/// temperature under the hour against the right edge. `now` is the slot the
/// clock is in, drawn brighter. `open`: on the weather pane (§14.12), the
/// slot has no tile of its own, the now slot a lit one, and the sky a halo.
fn paint_weather_tile(ui: &Ui, rect: Rect, slot: &(String, f64, i32, bool), now: bool, open: bool) {
    match crate::skin::current().weather {
        crate::skin::Weather::Pictograms => return paint_weather_slot_passe(ui, rect, slot, now),
        crate::skin::Weather::Sprites(sprites) => return paint_weather_slot_sprites(ui, rect, slot, now, sprites),
        crate::skin::Weather::Icons | crate::skin::Weather::Frieze(_) => {}
    }
    let (time, temp, wmo_code, is_day) = (slot.0.as_str(), slot.1, slot.2, slot.3);
    // The readings' halo is the frost's shade rather than black.
    let _ground = crate::glow::OnGround::new(TILE_GROUND);
    if !open {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(15),
            if now {
                Stroke::new(0.6, Color32::WHITE)
            } else {
                Stroke::new(0.5, Color32::from_white_alpha(150))
            },
            StrokeKind::Inside,
        );
    } else if now {
        ui.painter().rect_filled(rect, CornerRadius::same(12), Color32::from_white_alpha(18));
        ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, Color32::from_white_alpha(107)), StrokeKind::Inside);
    }

    let ink = if now { Color32::WHITE } else { Color32::from_white_alpha(120) };

    // The hour, along the top.
    crate::glow::text(
        ui.painter(),
        pos2(rect.left() + 10.0, rect.top() + 7.0),
        egui::Align2::LEFT_TOP,
        time,
        FontId::new(13.5, FontFamily::Name("space".into())),
        ink,
    );

    // The sky, filling the bottom of the cell: centred, and sitting on the
    // floor of it. The readings are laid over its top corners, which have very
    // little sky in them — that overlap is the arrangement, not an accident of
    // it.
    let sky = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - WEATHER_ICON * 0.5 - 2.0), Vec2::splat(WEATHER_ICON));
    if open {
        // On the pane the sky has the text's halo, in its own shape: the
        // frost square behind it was "kind of bad" (the owner).
        for &(dx, dy, alpha) in crate::glow::stamps(crate::glow::level()) {
            egui::Image::new(weather::icon_for_wmo(wmo_code, is_day))
                .tint(Color32::from_black_alpha(alpha / 2))
                .paint_at(ui, sky.translate(vec2(dx, dy)));
        }
    }
    egui::Image::new(weather::icon_for_wmo(wmo_code, is_day)).paint_at(ui, sky);

    // The temperature under the hour and against the right edge: it is the
    // one thing in the cell whose width isn't known in advance, so it grows
    // towards a fixed edge rather than pushing one.
    crate::glow::text(
        ui.painter(),
        pos2(rect.right() - 9.0, rect.top() + 20.0),
        egui::Align2::RIGHT_TOP,
        format!("{temp:.0}"),
        FontId::new(18.0, FontFamily::Monospace),
        ink,
    );
}

/// A forecast slot on PASSE-PARTOUT's mat (§14.14): the hour in Space Mono,
/// the temperature large in Instrument Serif under it, the sky an ivory line
/// pictogram beside it; the slot of now framed like a hung label.
fn paint_weather_slot_passe(ui: &Ui, rect: Rect, slot: &(String, f64, i32, bool), now: bool) {
    use crate::skin::{IVORY, ivory};
    let (time, temp, wmo, day) = (slot.0.as_str(), slot.1, slot.2, slot.3);
    let painter = ui.painter();
    if now {
        painter.rect_stroke(rect, CornerRadius::same(1), Stroke::new(1.5, ivory(230)), StrokeKind::Inside);
    }
    painter.text(pos2(rect.left() + 9.0, rect.top() + 6.0), egui::Align2::LEFT_TOP, time, FontId::new(12.0, FontFamily::Name("space".into())), if now { IVORY } else { ivory(140) });
    crate::glow::text(painter, pos2(rect.left() + 8.0, rect.top() + 22.0), egui::Align2::LEFT_TOP, format!("{temp:.0}°"), FontId::new(38.0, FontFamily::Name("display".into())), IVORY);
    crate::skin::paint_sky(painter, Rect::from_min_size(pos2(rect.left() + 56.0, rect.top() + 32.0), Vec2::splat(36.0)), crate::skin::sky(wmo), day, IVORY, 1.7);
}

/// A forecast slot from a skin's sprite sheets (BEVEL DELUXE's, §14.17): one
/// centred column, the hour over the sky over the temperature; the slot of
/// now a sunken well. A sky the sheets lack is the app's own icon.
fn paint_weather_slot_sprites(ui: &Ui, rect: Rect, slot: &(String, f64, i32, bool), now: bool, sprites: &crate::skin::Sprites) {
    let (time, temp, wmo, day) = (slot.0.as_str(), slot.1, slot.2, slot.3);
    let painter = ui.painter();
    let images = crate::skin::images::current();
    if now && let Some(images) = &images {
        painter.add(images.nine(&sprites.now, rect, Color32::WHITE));
    }
    let soft = match crate::skin::current().panels.framed() {
        Some(frame) => frame.soft(),
        None => Color32::from_white_alpha(170),
    };
    let x = rect.center().x.round();
    crate::glow::text(painter, pos2(x, rect.top() + 3.0), egui::Align2::CENTER_TOP, time, FontId::new(11.0, FontFamily::Name("space".into())), if now { Color32::WHITE } else { soft });
    let found = crate::skin::Sprites::find(sprites.large, weather::sky_symbol(wmo, day));
    let cell = Vec2::from(found.map_or([38.0, 38.0], |(sheet, _)| sheet.cell));
    let sky = Rect::from_min_size(pos2(x - cell.x / 2.0, rect.top() + 15.0), cell);
    match (&images, found) {
        (Some(images), Some((sheet, at))) => {
            painter.add(images.sprite(&sheet, at, 0, sky, Color32::WHITE));
        }
        _ => egui::Image::new(weather::icon_for_wmo(wmo, day)).paint_at(ui, sky.shrink(3.0)),
    }
    let (face, size) = sprites.temperature;
    crate::glow::text(painter, pos2(x, rect.bottom() - 2.0), egui::Align2::CENTER_BOTTOM, format!("{temp:.0}°"), FontId::new(size, FontFamily::Name(face.into())), Color32::WHITE);
}

/// A label centred over a column `width` wide (today's: the forecast grid's).
fn weather_label_over(ui: &mut Ui, text: &str, width: f32) {
    ui.scope(|ui| {
        ui.set_width(width);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(text)
                    .size(14.0)
                    .color(Color32::from_white_alpha(165)),
            );
        });
    });
}

/* ─────────────────────────── The notepad ─────────────────────────── */

/// Padding between the card's edge and the writing area.
const NOTEPAD_PADDING: f32 = 10.0;

/// The room inside a skin's window round the notes (§14.17).
const NOTE_WINDOW_PAD: f32 = 6.0;
/// Width of the writing area: the forecast grid's width, less the card's own
/// margins and its stroke, so the card ends exactly where the cells above it
/// do. It used to be a round number that happened to be wider, and the card
/// visibly overhung the column.
const NOTEPAD_WIDTH: f32 = WEATHER_GRID_WIDTH - 2.0 * NOTEPAD_PADDING - 3.0;
/// Gap left under the card, so it doesn't sit on the bottom edge of the window.
const NOTEPAD_BOTTOM_MARGIN: f32 = 14.0;
/// Bounds on the card's height, which is otherwise the column's own remaining
/// space. The floor keeps a usable box on a short window; the ceiling stops the
/// notes becoming the largest thing in the app on a very tall one.
const NOTEPAD_MIN_HEIGHT: f32 = 160.0;
const NOTEPAD_MAX_HEIGHT: f32 = 520.0;
/// Size of the notes themselves. A note is read from the desk, not from across
/// the room, so it sits under the 19 points this used to be — which cost two
/// characters of line width for nothing.
const NOTEPAD_TEXT_SIZE: f32 = 17.0;
/// The card's own heading, and the unsaved marker beside it.
const NOTEPAD_HEADING_SIZE: f32 = 12.0;
/// What the card spends on its heading and margins, subtracted from the card's
/// height to get the writing area's.
const NOTEPAD_CHROME_HEIGHT: f32 = 46.0;

/// How much of the window the coordinate picker leaves showing around itself.
const MAP_WINDOW_INSET: f32 = 200.0;
/// Ceiling on the map's width. Past this the picture (1920×960) is being
/// magnified rather than shown.
const MAP_MAX_WIDTH: f32 = 1500.0;
/// Floor on it: the width the footer row needs before its two ends meet.
const MAP_MIN_WIDTH: f32 = 720.0;

/// Width of the scheme list in the colour-scheme manager.
const SCHEME_LIST_WIDTH: f32 = 330.0;
/// Height of one row of that list.
const SCHEME_ROW_HEIGHT: f32 = 30.0;
/// Gap between rows, set explicitly so a list can be made exactly as tall as
/// the rows it holds. Sizing one by `rows × height` and letting egui's default
/// spacing pile up underneath is how the last scheme ended up below the fold of
/// a list nobody expects to scroll.
const SCHEME_ROW_GAP: f32 = 4.0;
/// Height one row costs a list, gap included.
const SCHEME_ROW_PITCH: f32 = SCHEME_ROW_HEIGHT + SCHEME_ROW_GAP;
/// Side of one palette swatch in a scheme row.
const SCHEME_SWATCH: f32 = 17.0;
/// Width of the scheme editor window.
const SCHEME_EDITOR_WIDTH: f32 = 460.0;
/// Side of one editable swatch in that window.
const SCHEME_EDIT_SWATCH: f32 = 46.0;
/// Height of its "on the calendar" preview strip.
const SCHEME_PREVIEW_HEIGHT: f32 = 44.0;

/// One editable swatch in the scheme editor.
///
/// egui's colour button is the swatch itself rather than something painted
/// under it, so what is shown is the colour over a checkerboard — alpha read as
/// alpha, which is what you need while editing and exactly what you cannot
/// judge the calendar from. The preview strip below the row answers that half.
///
/// A click opens the picker and a drag swaps two swatches: egui resolves click
/// and drag targets separately, so the colour button (which senses clicks only)
/// takes the click while the drag falls through to the rect underneath it.
fn colorscheme_swatch(
    ui: &mut Ui,
    color: &mut [u8; 4],
    index: usize,
    dragged: &mut Option<usize>,
    swap_with: &mut Option<usize>,
) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::splat(SCHEME_EDIT_SWATCH), egui::Sense::click_and_drag());

    if response.drag_started() {
        *dragged = Some(index);
    }
    if let Some(from) = *dragged {
        if from != index && response.hovered() {
            *swap_with = Some(index);
        }
    }

    // A ring around the swatch being carried, so a drag looks like one.
    if *dragged == Some(index) {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            CornerRadius::same(10),
            Stroke::new(1.5, Color32::from_white_alpha(160)),
            StrokeKind::Outside,
        );
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        // Makes egui's button exactly the swatch, rather than a small chip in
        // the corner of one.
        ui.spacing_mut().interact_size = rect.size();
        ui.color_edit_button_srgba_unmultiplied(color);
    });
}

/// A section title, in the face the planner's tray headings use.
fn settings_section_heading(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .font(FontId::new(SETTINGS_SECTION_SIZE, FontFamily::Name("space".into())))
            .color(Color32::from_white_alpha(125)),
    );
    ui.add_space(6.0);
}

/// A named group of settings rows.
///
/// The heading sits outside the grid and each section owns its own grid, so a
/// section can be moved or added without renumbering anything;
/// `SETTINGS_LABEL_COLUMN` is what keeps their columns agreeing.
fn settings_section(ui: &mut Ui, title: &str, id: &str, contents: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    settings_section_heading(ui, title);
    Grid::new(id)
        .num_columns(2)
        .min_col_width(SETTINGS_LABEL_COLUMN)
        .spacing([14.0, 10.0])
        .show(ui, contents);
}

/// One row: its label on the left, its controls on the right. An empty label
/// is a continuation of the row above it — a note, or the second half of a
/// control that needs two lines.
fn settings_row(ui: &mut Ui, label: &str, contents: impl FnOnce(&mut Ui)) {
    ui.label(RichText::new(label).size(SETTINGS_LABEL_SIZE));
    ui.horizontal(|ui| contents(ui));
    ui.end_row();
}

/// A dialog's window: centred, of a fixed `width`, as tall as its contents,
/// its text wrapping at that width. Left to size itself, a window grew to its
/// longest line (a long item name, a message with a folder path, a calendar's
/// status) and, egui keeping a window's size, stayed that wide after the text
/// was gone (the owner, v2.0.1).
fn dialog_window(title: &str, width: f32) -> Dialog {
    Dialog(
        egui::Window::new(title.to_owned())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(width)
            .max_width(width),
    )
}

/// A window from [`dialog_window`]. Its `show` makes every label in it wrap,
/// a label in a row too: egui lets one in a row run on (and the window grow
/// with it, past its maximum width) unless the style says to wrap.
struct Dialog(egui::Window<'static>);

impl Dialog {
    fn min_height(self, height: f32) -> Self {
        Dialog(self.0.min_height(height))
    }

    fn show<R>(self, ctx: &Context, contents: impl FnOnce(&mut Ui) -> R) -> Option<egui::InnerResponse<Option<R>>> {
        self.0.show(ctx, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            contents(ui)
        })
    }
}

/// The width of a dialog that asks or says one thing (`dialog_window`).
const DIALOG_WIDTH: f32 = 460.0;
/// The error window's width: its messages carry paths and causes.
const ERROR_WINDOW_WIDTH: f32 = 520.0;

/// The settings sheet's window: centred, of a fixed width. Answers where it
/// was drawn.
fn settings_window(ctx: &Context, contents: impl FnOnce(&mut Ui)) -> Option<Rect> {
    dialog_window("Settings", SETTINGS_WIDTH)
        .show(ctx, |ui| {
            ui.set_width(SETTINGS_WIDTH);
            // Sliders are the widest control on the sheet and egui's
            // default is a stub; set it once for all of them.
            ui.spacing_mut().slider_width = SETTINGS_CONTROL_WIDTH;
            contents(ui);
        })
        .map(|shown| shown.response.rect)
}

/// The sheet's sections, scrolling past a height.
fn settings_body(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .max_height(SETTINGS_MAX_BODY_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, contents);
}

/// A key of the top bar (the owner: "I want sort of a buttony design, for
/// the things at the top"): raised, with a gloss on its upper half and a drop
/// under it; pressed, it sinks. `active`, the view it opens is open: lit.
/// In PASSE-PARTOUT a matte key of the mat with an ivory hairline (§14.14);
/// in BEVEL DELUXE its pictures (§14.17).
fn top_button(ui: &mut Ui, text: &str, active: bool) -> egui::Response {
    top_key(ui, text, active, false)
}

/// Quit's key: in a skin drawn from pictures, its own face.
fn top_quit(ui: &mut Ui) -> egui::Response {
    top_key(ui, "Quit", false, true)
}

fn top_key(ui: &mut Ui, text: &str, active: bool, quit: bool) -> egui::Response {
    // The skin's keys (§14.16).
    let mat = match crate::skin::current().top_bar {
        crate::skin::TopBar::Mat => true,
        crate::skin::TopBar::Raised => false,
        crate::skin::TopBar::Images(bar) => return picture_key(ui, bar, text, active, quit),
        crate::skin::TopBar::Leaded(_) => return leaded_key(ui, text, active, quit),
    };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let ink = match (mat, active) {
        (true, true) => crate::skin::IVORY,
        (true, false) => crate::skin::ivory(215),
        (false, true) => Color32::from_rgb(255, 214, 120),
        (false, false) => Color32::from_white_alpha(235),
    };
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, ink);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 22.0, TOP_KEY_HEIGHT), egui::Sense::click());
    let painter = ui.painter();
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();
    let radius = CornerRadius::same(if mat { 2 } else { 6 });
    if mat {
        let body = if pressed {
            Color32::from_rgb(22, 18, 15)
        } else if hovered || active {
            Color32::from_rgb(52, 44, 38)
        } else {
            crate::skin::DEEP
        };
        painter.rect_filled(rect, radius, body);
        painter.rect_stroke(rect, radius, Stroke::new(1.0, crate::skin::ivory(if active { 200 } else { 90 })), StrokeKind::Inside);
    } else {
        let body = if pressed {
            Color32::from_rgb(30, 33, 38)
        } else if active {
            Color32::from_rgb(74, 62, 36)
        } else if hovered {
            Color32::from_rgb(72, 78, 88)
        } else {
            Color32::from_rgb(52, 56, 64)
        };
        if !pressed {
            painter.rect_filled(rect.translate(vec2(0.0, 1.5)), radius, Color32::from_black_alpha(130));
        }
        painter.rect_filled(rect, radius, body);
        let gloss = Rect::from_min_max(rect.min + vec2(1.0, 1.0), pos2(rect.right() - 1.0, rect.center().y));
        painter.rect_filled(gloss, CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }, Color32::from_white_alpha(if pressed { 5 } else { 20 }));
        painter.hline(rect.left() + 5.0..=rect.right() - 5.0, rect.top() + 1.5, Stroke::new(1.0, Color32::from_white_alpha(if pressed { 8 } else { 48 })));
        painter.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_black_alpha(210)), StrokeKind::Outside);
    }
    let at = rect.center() - galley.size() / 2.0 + vec2(0.0, if pressed { 1.0 } else { 0.0 });
    painter.galley(at, galley, ink);
    response
}

/// A key of LEADLIGHT's transom (§14.18): bevelled honey glass, Quit's ruby,
/// its label in tracked capitals, sized to it.
fn leaded_key(ui: &mut Ui, text: &str, active: bool, quit: bool) -> egui::Response {
    use crate::skin::leadlight as lead;
    let width = lead::key_width(ui.painter(), text);
    let (rect, response) = ui.allocate_exact_size(vec2(width, lead::KEY_HEIGHT), egui::Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let images = crate::skin::images::current();
    let kit = lead::Kit::new(images.as_deref(), &lead::no_frost);
    ui.painter().extend(lead::key_shapes(&kit, rect, quit, response.hovered(), pressed, active));
    lead::key_label(ui.painter(), rect, text, pressed);
    response
}

/// A key drawn from a skin's pictures: its face by its state (hovered,
/// pressed, active: its view open), the label in Fixedsys, a point lower when
/// sunken.
fn picture_key(ui: &mut Ui, bar: &crate::skin::Bar, text: &str, active: bool, quit: bool) -> egui::Response {
    let ink = if quit { bar.quit_ink } else { bar.ink };
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(16.0, FontFamily::Monospace), ink);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 2.0 * bar.pad, bar.height), egui::Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();
    let face = match (quit, pressed, active, hovered) {
        (true, true, _, _) => &bar.quit[2],
        (true, false, _, true) => &bar.quit[1],
        (true, false, _, false) => &bar.quit[0],
        (false, true, _, _) => &bar.key[2],
        (false, false, true, _) => &bar.key[3],
        (false, false, false, true) => &bar.key[1],
        (false, false, false, false) => &bar.key[0],
    };
    if let Some(images) = crate::skin::images::current() {
        ui.painter().add(images.nine(face, rect, Color32::WHITE));
    }
    let sunk = if pressed || active { 1.0 } else { 0.0 };
    let at = (rect.center() - galley.size() / 2.0 + vec2(0.0, sunk)).round();
    ui.painter().galley(at, galley, ink);
    response
}

/// The top bar's keys' height.
const TOP_KEY_HEIGHT: f32 = 26.0;

/// The top bar's date and clock: "WED 16 DEC" and "09:31".
fn top_clock_texts(now: DateTime<Local>) -> (String, String) {
    (now.format("%a %-d %b").to_string().to_uppercase(), now.format("%H:%M").to_string())
}

/// The top bar's line of trial keys, each with what it is on now.
fn trial_keys_hint(
    (skin, panes, neon, steady): (crate::initialization::TrialSkin, bool, bool, bool),
    layout: crate::initialization::TrialLayout,
    font: crate::initialization::TrialFont,
    glow: crate::initialization::TrialGlow,
    text: crate::initialization::TrialText,
) -> String {
    use crate::initialization as i;
    format!(
        "F4 skin {} · F5 panes {} · F6 neon {} · F7 cards {} · F8 layout {} · F9 {} · F10 glow {} · F12 text {}",
        i::trial_skin_to_file(skin),
        i::trial_switch_to_file(panes),
        i::trial_switch_to_file(neon),
        i::trial_card_motion_to_file(steady),
        i::trial_layout_to_file(layout),
        font.label(),
        i::trial_glow_to_file(glow),
        i::trial_text_to_file(text),
    )
}

/// What the notes merge view's buttons answered (`device.md` §17.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MergeAnswer {
    SaveMerged,
    KeepTheBoards,
}

/// The merged text of the notes merge view: it starts as this device's
/// version and follows it while it is not edited in the view, since the
/// notepad still takes typing while the merge waits. Once edited there, it
/// is the user's and stays.
fn follow_mine(merged: &mut Option<String>, from: &mut Option<String>, mine: &str) {
    let untouched = merged.is_none() || *merged == *from;
    if untouched && from.as_deref() != Some(mine) {
        *merged = Some(mine.to_owned());
        *from = Some(mine.to_owned());
    }
}

/// The tallest a box of the notes merge view grows; it scrolls inside.
const NOTES_MERGE_BOX_HEIGHT: f32 = 200.0;

/// The notes merge view's rows (`device.md` §17.6). Each box scrolls in a
/// bounded height, so long notes do not run behind the settings below (the
/// owner's conflict, 16 Dec 2026, drew 50,000 px of text); the two versions
/// are read-only but can be selected and copied.
fn notes_merge_rows(ui: &mut Ui, merge: &taskdeck_device::NotesMerge, merged: &mut String) -> Option<MergeAnswer> {
    settings_row(ui, "Notes changed elsewhere", |ui| {
        settings_note(ui, "Another device saved the notes after this one started. Until you choose here, the notepad is not saved to the board.");
    });
    settings_row(ui, "", |ui| {
        ui.vertical(|ui| {
            settings_note(ui, "On the board");
            notes_merge_box(ui, "notes_merge_theirs", &mut merge.theirs.as_str(), SETTINGS_CONTROL_WIDTH * 0.9);
        });
        ui.vertical(|ui| {
            settings_note(ui, "This device's version");
            notes_merge_box(ui, "notes_merge_mine", &mut merge.mine.as_str(), SETTINGS_CONTROL_WIDTH * 0.9);
        });
    });
    settings_row(ui, "Merged", |ui| {
        notes_merge_box(ui, "notes_merge_merged", merged, SETTINGS_CONTROL_WIDTH * 1.8);
    });
    let mut answer = None;
    settings_row(ui, "", |ui| {
        if settings_button(ui, "Save merged").clicked() {
            answer = Some(MergeAnswer::SaveMerged);
        }
        if settings_button(ui, "Keep the board's").clicked() {
            answer = Some(MergeAnswer::KeepTheBoards);
        }
    });
    answer
}

/// One box of the notes merge view: `width` wide, at most
/// `NOTES_MERGE_BOX_HEIGHT` tall and scrolling inside. A `&str` is
/// selectable and not editable.
fn notes_merge_box(ui: &mut Ui, id: &str, text: &mut dyn egui::TextBuffer, width: f32) {
    egui::ScrollArea::vertical().id_salt(id).max_height(NOTES_MERGE_BOX_HEIGHT).show(ui, |ui| {
        ui.add(egui::TextEdit::multiline(text).desired_width(width));
    });
}

/// A note beside a control: units, a range, what the setting costs. It wraps
/// within the sheet: a calendar's status line, with every problem its feed had
/// or its error, made the sheet as wide as the text (cutover finding 13).
fn settings_note(ui: &mut Ui, text: impl Into<String>) {
    ui.add(
        Label::new(
            RichText::new(text.into())
                .size(SETTINGS_FINE_SIZE)
                .color(Color32::from_white_alpha(120)),
        )
        .wrap(),
    );
}

/// The part of a calendar cell that takes the pointer: what the scroll area
/// shows of it (`clip`), `None` when it shows nothing. A row scrolled half out
/// of view reaches up under the top bar, and a click on Settings there opened
/// the planner on the day beneath it (the owner, v2.0.1).
fn shown_part(cell: Rect, clip: Rect) -> Option<Rect> {
    let shown = cell.intersect(clip);
    shown.is_positive().then_some(shown)
}

/// The automatic UI scale for a window the design fits `fits_at` times over,
/// on a display of `native` pixels per point: rounded down to a quarter step
/// of pixels per point (`TaskApp::apply_ui_scale` says why), from
/// `UI_SCALE_MIN` to the design size, `UI_SCALE_FIT_MAX`, as before v2.0.1.
/// Only a scale set on the slider goes past it.
fn fitted_ui_scale(fits_at: f32, native: f32) -> f32 {
    let step = PPP_QUANTUM / native;
    let quantized = (fits_at / step).floor() * step;
    quantized.clamp(UI_SCALE_MIN as f32 / 100.0, UI_SCALE_FIT_MAX as f32 / 100.0)
}

/// A button sized and set like everything else on the sheet.
fn settings_button(ui: &mut Ui, text: &str) -> egui::Response {
    // On one line: the sheet wraps its text (`dialog_window`), and a button's
    // label wrapped too was squeezed in a full row (the owner, v2.0.1).
    ui.add(
        Button::new(RichText::new(text).size(SETTINGS_LABEL_SIZE))
            .wrap_mode(egui::TextWrapMode::Extend)
            .min_size(vec2(0.0, 28.0)),
    )
}

/// The timeline gesture and the maths that interprets it live in `planner`;
/// this alias keeps the call sites here short.
use planner::Drag as PlannerDrag;

// The main screen's trial layouts (v2.0.1, §14.7): concepts A and B.
mod trial;
// The new main screen, CONSOLE (§14.19).
mod console;

/// One row on the planner timeline: an item, and where it sits on the day being
/// shown. Rebuilt each frame from `board.items` — the planner has no cached
/// model of its own, so it can't drift out of sync with the calendar.
struct PlannerEntry {
    id: u64,
    /// Which of the item's sessions this entry is, when it is a planned work
    /// block; `None` for an event's block and for due markers. Together with
    /// `id` this is the address a gesture edits.
    session: Option<usize>,
    name: String,
    color_id: usize,
    /// Whether this is a routine's generated block. It is drawn recessively and
    /// counted apart from planned work in the day summary — a routine is the
    /// backdrop a day is planned around, not something planned in it.
    routine: bool,
    placement: planner::Placement,
    /// An event's piece that begins the day before: drawn from 00:00, not
    /// dragged or resized; pressing it selects the event.
    continued: bool,
    /// An event's piece cut at 24:00 because the event runs on into the next day.
    continues: bool,
    /// For an event with a length, its real `(start, length)` — start in
    /// minutes into the day it begins on — whichever piece this is, so a piece
    /// can say the whole span (`22:00–02:00`).
    span: Option<(i32, u32)>,
}

/// One block of a day that has already been accounted for: time an archived
/// item was given, drawn on the timeline behind everything still live.
///
/// This is what the lossless archive buys the planner. A day used to show only
/// what was still *coming* — tick the morning's work off and the morning went
/// blank, as though it had never been spent. The record keeps the sessions now,
/// so the day can keep them too.
///
/// Blocks only, never due markers: a ghost answers "what did this day go on",
/// and the deadline of something already dealt with is not part of that answer.
/// Ghosts carry no id and take no gestures — they are not in the entry list the
/// pointer handling reads, only in the lane packing, so a live block still lays
/// out beside one instead of on top of it.
struct PlannerGhost {
    name: String,
    outcome: Outcome,
    color_id: usize,
    placement: planner::Placement,
}

/// One card in the planner's tray: a task with no time set aside for it yet.
struct BacklogCard {
    id: u64,
    name: String,
    color_id: usize,
    deadline: Option<DateTime<Local>>,
    /// How long the task is estimated to take, if the user has said.
    duration: Option<u32>,
    /// Minutes already booked in sessions. With an estimate, the difference is
    /// what the card is worth when dropped — a "2h" card with an hour planned
    /// lands the remaining hour.
    planned: u32,
    /// This card is being renamed *and* the task has nothing on the shown day,
    /// so the card hosts the title editor. Exactly one place ever does.
    hosts_name_editor: bool,
}

/// Screen rectangle for a placement in its lane.
///
/// Both kinds share the lane width with whatever overlaps them, so a deadline
/// that lands inside a block sits beside it rather than on top of it: `lay_out`
/// already gives markers a column, and drawing them full-width regardless meant
/// a due marker painted straight over the title of the block it fell in. Where
/// nothing overlaps, the cluster is one column wide and the marker spans the
/// timeline exactly as before.
///
/// A marker is short rather than tall whatever its column, because a deadline is
/// a line in the day rather than a claim on it.
fn planner_entry_rect(
    placement: planner::Placement,
    lane: planner::Lane,
    lane_area: Rect,
    geometry: &planner::TimelineGeometry,
) -> Rect {
    let column_width = (lane_area.width() - 8.0) / lane.columns.max(1) as f32;
    let left = lane_area.left() + 4.0 + column_width * lane.column as f32;

    match placement {
        planner::Placement::Marker { at, .. } => {
            let top = geometry.y_for(at as f32);
            Rect::from_min_max(
                pos2(left + 1.0, top),
                pos2(left + column_width - 2.0, top + 18.0),
            )
        }
        planner::Placement::Block { start, minutes } => {
            let top = geometry.y_for(start as f32);
            let bottom = geometry.y_for((start + minutes as i32) as f32);
            Rect::from_min_max(
                pos2(left + 1.0, top + 1.0),
                pos2(left + column_width - 2.0, (bottom - 1.0).max(top + 12.0)),
            )
        }
    }
}

/// Side of one weekday toggle in the routine footer. Square, and big enough to
/// aim at on a scaled-down window without the row of seven crowding the buttons
/// beside it.
const PLANNER_WEEKDAY_TOGGLE: f32 = 26.0;

/// A routine's one knob: which days it falls on.
///
/// It sits in the same slot a dated task's *severity* and an undated task's
/// *horizon* occupy, because it is the same kind of thing — the single question
/// that kind of item asks. Returns whether the rule changed.
///
/// Seven toggles rather than a combo of presets: "Mon Wed Fri" is as ordinary
/// as "every day", and a preset list either omits it or grows a "Custom…" that
/// opens the toggles anyway. **All** is there because the case this whole
/// feature exists for — sleeping, eating, the commute — is daily, and the
/// create gesture deliberately starts from one day (see `create_planned_item`).
fn planner_weekday_row(ui: &mut Ui, rule: &mut tasks::Recurrence, shown_day: NaiveDate) -> bool {
    let mut changed = false;

    ui.label(RichText::new("Repeats:").size(PLANNER_META_SIZE))
        .on_hover_text("Leave every day off and it happens once, on this day");

    for (index, name) in tasks::WEEKDAY_NAMES.iter().enumerate() {
        let on = rule.includes(index as u32);
        // The initial only — seven three-letter names is most of the footer,
        // and the row is in weekday order, which is what actually reads it.
        let initial = name.chars().next().unwrap_or('?').to_string();
        let button = Button::new(
            RichText::new(initial)
                .size(PLANNER_META_SIZE)
                .color(if on {
                    Color32::WHITE
                } else {
                    Color32::from_white_alpha(110)
                }),
        )
        .min_size(Vec2::splat(PLANNER_WEEKDAY_TOGGLE))
        .corner_radius(CornerRadius::same(6))
        .selected(on);

        if ui.add(button).on_hover_text(*name).clicked() {
            // Turning the last one off is allowed: that is a one-off, not a
            // broken rule. It re-anchors to the day being shown, so unticking
            // the last weekday leaves the block where you are looking rather
            // than sending it back to wherever it was first drawn.
            rule.toggle(index as u32, shown_day);
            changed = true;
        }
    }

    if ui
        .add_enabled(
            rule.days != tasks::EVERY_DAY,
            Button::new(RichText::new("All").size(PLANNER_META_SIZE)),
        )
        .on_hover_text("Every day")
        .clicked()
    {
        rule.days = tasks::EVERY_DAY;
        changed = true;
    }
    if ui
        .add_enabled(
            rule.repeats(),
            Button::new(RichText::new("Once").size(PLANNER_META_SIZE)),
        )
        .on_hover_text("Just this day")
        .clicked()
    {
        rule.days = 0;
        rule.anchor = shown_day;
        changed = true;
    }

    ui.label(
        RichText::new(rule.summary())
            .font(FontId::new(PLANNER_FINE_SIZE, FontFamily::Name("space".into())))
            .color(Color32::from_white_alpha(160)),
    );

    changed
}

/// Draw one ghost: an hour of this day that has already been accounted for.
///
/// Deliberately an outline over a dark wash rather than a filled block. A live
/// block is a solid object you can pick up and move; a ghost is a record, and
/// making it look grabbable would be a lie the pointer immediately exposes —
/// it takes no gestures at all. Painted before the live entries, so anything
/// still on the day covers it rather than the other way round.
/// Draw one subscribed calendar's event on the day's timeline.
///
/// Deliberately unlike a block of this board's: no fill of its own, a dashed
/// outline and a bar down the left in the calendar's own colour. It carries no
/// response and no gesture, so nothing about it invites the drag or the tap
/// that would do nothing. The colour is the subscription's rather than the
/// scheme's, because it says *which calendar*, not how urgent.
fn paint_subscribed_event(ui: &Ui, rect: Rect, color: Color32, name: &str, location: &str, background: bool) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(6), Color32::from_black_alpha(60));
    let weight = if background { 0.45 } else { 0.7 };
    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, color.gamma_multiply(weight)), StrokeKind::Inside);
    // The bar is what reads at a glance as "this one is not mine".
    painter.rect_filled(
        Rect::from_min_max(rect.left_top(), pos2(rect.left() + 3.0, rect.bottom())),
        CornerRadius::same(2),
        color,
    );
    // The block is as tall as the event is long, so the text uses that height
    // rather than being cut to one line: a course summary runs past a hundred
    // characters and the room is at the end of it.
    let font = FontId::new(PLANNER_FINE_SIZE, FontFamily::Monospace);
    let inner = rect.shrink2(vec2(9.0, 3.0));
    let line = ui.fonts_mut(|fonts| fonts.row_height(&font));
    let rows = ((inner.height() / line).floor() as usize).max(1);
    let widths = vec![inner.width(); rows];
    let wrapped = calendarwidgets::fit_text_rows(ui, name, &font, &widths);

    let clipped = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
    let mut y = inner.top();
    for row in &wrapped {
        clipped.text(pos2(inner.left(), y), egui::Align2::LEFT_TOP, row, font.clone(), Color32::from_white_alpha(150));
        y += line;
    }
    // Where it is, on the last line the block has room for, in the calendar's
    // own colour so it reads as the answer to a different question.
    if !location.is_empty() && wrapped.len() < rows {
        clipped.text(pos2(inner.left(), y), egui::Align2::LEFT_TOP, location, font, color.gamma_multiply(0.95));
    }
}

fn paint_planner_ghost(ui: &Ui, ghost: &PlannerGhost, rect: Rect, palette: &[Color32; 6]) {
    let accent = accent_for(palette, ghost.color_id);
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(90));
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        // Half the weight of a live block's outline, in a washed-out version of
        // the colour the item wore in life.
        Stroke::new(1.0, accent.gamma_multiply(0.55)),
        StrokeKind::Inside,
    );

    let clipped = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
    let text = format!("{}  {}", ghost.outcome.glyph(), ghost.name);
    clipped.text(
        rect.shrink2(vec2(8.0, 4.0)).left_top(),
        egui::Align2::LEFT_TOP,
        text,
        FontId::new(PLANNER_FINE_SIZE, FontFamily::Monospace),
        Color32::from_white_alpha(match ghost.outcome {
            Outcome::Finished => 165,
            // A block you abandoned is fainter than one you finished: the time
            // was set aside and then not spent, which is a quieter fact.
            Outcome::Dropped => 115,
        }),
    );
}

/// Accent colour for an item of a given palette index.
///
/// The palette drives it, exactly as on the calendar — but the default scheme
/// is six fully transparent entries (`ColorScheme::default_scheme`), because on
/// the calendar the background photo is meant to show through. Anything drawn
/// as a solid object — a planner block, an archive row's mark — has to stay
/// visible, so a transparent entry falls back to a neutral highlight.
fn accent_for(palette: &[Color32; 6], color_id: usize) -> Color32 {
    let color = palette[color_id.min(5)];
    if color.a() < 24 {
        Color32::from_white_alpha(85)
    } else {
        color
    }
}

/* ─────────────────────────── The archive window ───────────────────────────
 *
 * Built as a free function over `(&ArchiveLog, &mut ArchiveView)`: see
 * `TaskApp::show_archive` for why, and for where the returned intent is
 * carried out.
 */

/// The one thing a frame of the archive window can ask for. Everything the
/// window's buttons do is deferred into this, so nothing mutates the log while
/// its rows are still being drawn from.
enum ArchiveAction {
    Close,
    Restore(ArchiveKey),
    Forget(ArchiveKey),
    /// "Purge history…" from the Forget dialog: Settings → SYNC's purge.
    Purge,
}

fn archive_window(
    ctx: &Context,
    log: &ArchiveLog,
    view: &mut ArchiveView,
    palette: [Color32; 6],
    owns_keys: bool,
) -> Option<ArchiveAction> {
    // Sized from the viewport like the planner, and for the same reason: the
    // viewport is a different number of points on every machine. The old
    // window was pinned at 500×800 whatever it was opened on.
    let viewport = ctx.viewport_rect();
    let width =
        (viewport.width() - ARCHIVE_WINDOW_INSET.x).clamp(ARCHIVE_MIN_WIDTH, ARCHIVE_MAX_WIDTH);
    let height = (viewport.height() - ARCHIVE_WINDOW_INSET.y).clamp(360.0, 1400.0);

    // Filtering is one pass over rows that are already in the order they are
    // read in, and it borrows them rather than copying — which is the whole
    // reason the log lives in memory. Searching, grouping and the summary line
    // are all impossible against a fifteen-row window onto a file.
    let rows: Vec<&Archived> = log
        .entries()
        .iter()
        .filter(|row| view.filter.admits(row))
        .collect();
    let summary = archive::summarize(rows.iter().copied());
    let months = archive::group_by_month(&rows);

    // Captured before the body runs: the confirmation clears its own state the
    // instant it is answered, and the Escape that answered it is still in this
    // frame's input — so asking afterwards whether one was open answers "no" on
    // exactly the frame where it matters, and the key falls through and closes
    // the window underneath. The planner learned this the same way.
    let confirm_owned_frame = view.confirm_forget.is_some();
    let mut action = None;

    egui::Window::new("archive")
        // No title bar: the masthead names the window better than a caption,
        // and it carries the ✕ the way the planner's does.
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .default_size(vec2(width, height))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.set_height(height);

            archive_masthead(ui, &summary, &mut action);
            archive_filter_row(ui, view, rows.len(), log.entries().len(), log.unreadable());
            ui.separator();

            // Measured, not guessed: the masthead's height depends on font
            // metrics and the UI scale, and a constant that disagreed with
            // either would push the footer off the bottom of the window.
            let body_height = (ui.available_height() - ARCHIVE_FOOTER_HEIGHT - 12.0).max(120.0);
            archive_ledger(ui, &rows, &months, view, palette, body_height);

            ui.separator();
            archive_footer(ui, &rows, view, &mut action);
        });

    // Drawn after the window so it stacks on top of it.
    archive_forget_confirmation(ctx, &rows, view, &mut action);

    if owns_keys && !confirm_owned_frame {
        let typing = ctx.egui_wants_keyboard_input();

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            // Escape in two steps, so a search you are half way through is not
            // something the window closes over: it clears whatever the filter
            // is doing first, and only leaves once there is nothing to take
            // back.
            if view.filter.is_open() {
                action = Some(ArchiveAction::Close);
            } else {
                view.filter = archive::Filter::default();
            }
        } else if !typing && ctx.input(|i| i.key_pressed(Key::A)) {
            // The key that opened it closes it again.
            action = Some(ArchiveAction::Close);
        } else if !typing && ctx.input(|i| i.key_pressed(Key::Slash)) {
            view.focus_search = true;
        }
    }

    action
}

/// The title, and the one line that says what the rows below add up to.
fn archive_masthead(ui: &mut Ui, summary: &archive::Summary, action: &mut Option<ArchiveAction>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.add(
                Label::new(
                    RichText::new("ARCHIVE")
                        .font(FontId::new(34.0, FontFamily::Name("anton".into()))),
                )
                .selectable(false),
            );
            ui.add_space(-6.0);
            // The figure the old window could never have shown: a fifteen-row
            // page cannot tell you how many deadlines you have met.
            ui.label(
                RichText::new(summary.headline())
                    .size(ARCHIVE_META_SIZE)
                    .color(Color32::from_white_alpha(190)),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(14.0);
            if ui
                .add(
                    Button::new(RichText::new("✕").size(ARCHIVE_META_SIZE))
                        .min_size(vec2(30.0, 30.0))
                        .corner_radius(CornerRadius::same(8)),
                )
                .on_hover_text("Close  (Esc)")
                .clicked()
            {
                *action = Some(ArchiveAction::Close);
            }
        });
    });
    ui.add_space(6.0);
}

/// Search, and the two things worth narrowing by.
fn archive_filter_row(
    ui: &mut Ui,
    view: &mut ArchiveView,
    shown: usize,
    total: usize,
    unreadable: usize,
) {
    let label = |text: &str| {
        RichText::new(text.to_string())
            .font(FontId::new(ARCHIVE_FINE_SIZE, FontFamily::Name("space".into())))
            .color(Color32::from_white_alpha(120))
    };

    ui.horizontal(|ui| {
        ui.add_space(14.0);
        let search = ui.add(
            egui::TextEdit::singleline(&mut view.filter.query)
                .hint_text("search  (/)")
                .desired_width(200.0),
        );
        // One frame only. Re-requesting focus every frame is how a text field
        // becomes impossible to leave — see `planner_naming_focus`.
        if std::mem::take(&mut view.focus_search) {
            search.request_focus();
        }

        ui.add_space(18.0);
        ui.label(label("SHOW"));
        ui.selectable_value(
            &mut view.filter.outcome,
            OutcomeFilter::Any,
            RichText::new("Everything").size(ARCHIVE_META_SIZE),
        );
        ui.selectable_value(
            &mut view.filter.outcome,
            OutcomeFilter::Finished,
            RichText::new("Finished").size(ARCHIVE_META_SIZE),
        )
        .on_hover_text("Things you ticked off");
        ui.selectable_value(
            &mut view.filter.outcome,
            OutcomeFilter::Dropped,
            RichText::new("Dropped").size(ARCHIVE_META_SIZE),
        )
        .on_hover_text("Things you deleted");

        ui.add_space(18.0);
        ui.selectable_value(
            &mut view.filter.kind,
            KindFilter::Any,
            RichText::new("Both").size(ARCHIVE_META_SIZE),
        );
        ui.selectable_value(
            &mut view.filter.kind,
            KindFilter::Tasks,
            RichText::new("Tasks").size(ARCHIVE_META_SIZE),
        );
        ui.selectable_value(
            &mut view.filter.kind,
            KindFilter::Events,
            RichText::new("Events").size(ARCHIVE_META_SIZE),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(14.0);
            // Only worth saying when the filter is actually hiding something.
            let count = if shown == total {
                format!("{total} rows")
            } else {
                format!("{shown} of {total}")
            };
            ui.label(label(&count));

            // Said out loud rather than swallowed. Lines this build cannot
            // parse are kept in the file untouched, but a count that is not
            // zero is a fact about the user's own data and they should hear it
            // — the old reader dropped such lines silently and mis-paged the
            // ones around them.
            if unreadable > 0 {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!(
                        "{unreadable} line{} unreadable",
                        if unreadable == 1 { "" } else { "s" }
                    ))
                    .font(FontId::new(ARCHIVE_FINE_SIZE, FontFamily::Name("space".into())))
                    .color(Color32::from_rgb(255, 150, 120)),
                )
                .on_hover_text("Kept in the file exactly as they are, and left alone");
            }
        });
    });
    ui.add_space(6.0);
}

/// The ledger: the rows, under the month they fall in, newest first.
fn archive_ledger(
    ui: &mut Ui,
    rows: &[&Archived],
    months: &[archive::MonthRun],
    view: &mut ArchiveView,
    palette: [Color32; 6],
    body_height: f32,
) {
    if rows.is_empty() {
        ui.add_space(28.0);
        ui.vertical_centered(|ui| {
            let (headline, hint) = if view.filter.is_open() {
                (
                    "Nothing here yet.",
                    "Finish something, or delete it, and it is kept here.",
                )
            } else {
                ("Nothing matches.", "Widen the search, or show everything.")
            };
            ui.label(RichText::new(headline).size(ARCHIVE_NAME_SIZE));
            ui.label(
                RichText::new(hint)
                    .size(ARCHIVE_META_SIZE)
                    .color(Color32::from_white_alpha(130)),
            );
        });
        // The body still claims its height, so the footer does not float up the
        // window when a search happens to match nothing.
        ui.allocate_space(vec2(ui.available_width(), (body_height - 80.0).max(0.0)));
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("archive_ledger")
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .max_height(body_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let row_width = (ui.available_width() - 24.0).max(320.0);

            for month in months {
                archive_month_heading(ui, &month.label, month.rows.len(), row_width);
                for row in &rows[month.rows.clone()] {
                    let selected = view.selected == Some(row.key());
                    if archive_row(ui, row, selected, palette, row_width).clicked() {
                        // Clicking the selected row again clears it, so the
                        // footer can be put away without hunting for somewhere
                        // neutral to click.
                        view.selected = (!selected).then(|| row.key());
                    }
                }
                ui.add_space(10.0);
            }
        });
}

fn archive_month_heading(ui: &mut Ui, label: &str, count: usize, width: f32) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.set_width(width);
        ui.label(
            RichText::new(label.to_uppercase())
                .font(FontId::new(ARCHIVE_MONTH_SIZE, FontFamily::Name("space".into())))
                .color(Color32::from_white_alpha(150)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{count}"))
                    .font(FontId::new(ARCHIVE_MONTH_SIZE, FontFamily::Name("space".into())))
                    .color(Color32::from_white_alpha(90)),
            );
        });
    });
    ui.add_space(4.0);
}

/// One row: the date it left the board down the left, then what it was and how
/// it went.
fn archive_row(
    ui: &mut Ui,
    row: &Archived,
    selected: bool,
    palette: [Color32; 6],
    width: f32,
) -> egui::Response {
    let accent = accent_for(&palette, row.color_id());
    // Finished and merely-gone are told apart by the mark rather than by the
    // row's colour: the palette entry still says what *kind* of thing it was,
    // and overriding it would throw that away for a fact the glyph carries.
    let mark_color = if row.was_finished() {
        accent
    } else {
        Color32::from_white_alpha(110)
    };

    let response = egui::Frame::new()
        .fill(if selected {
            Color32::from_white_alpha(20)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::new(if selected { 1.4 } else { 0.0 }, accent))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(width - 16.0);
            ui.horizontal_top(|ui| {
                // The date spine. Monospace, so the column of dates reads as a
                // column rather than as ragged text.
                ui.vertical(|ui| {
                    ui.set_width(ARCHIVE_DATE_COLUMN);
                    ui.label(
                        RichText::new(row.archived_at.format("%-d %b").to_string())
                            .font(FontId::new(ARCHIVE_META_SIZE, FontFamily::Monospace))
                            .color(Color32::from_white_alpha(215)),
                    );
                    ui.add_space(-4.0);
                    ui.label(
                        RichText::new(row.archived_at.format("%a %H:%M").to_string())
                            .font(FontId::new(ARCHIVE_FINE_SIZE, FontFamily::Name("space".into())))
                            .color(Color32::from_white_alpha(115)),
                    );
                });

                ui.label(
                    RichText::new(row.mark())
                        .size(ARCHIVE_NAME_SIZE)
                        .color(mark_color),
                );
                ui.add_space(2.0);

                ui.vertical(|ui| {
                    ui.add(
                        Label::new(
                            RichText::new(&row.name)
                                .size(ARCHIVE_NAME_SIZE)
                                .color(Color32::from_white_alpha(if selected { 245 } else { 210 })),
                        )
                        .wrap()
                        .selectable(false),
                    );
                    ui.add_space(-2.0);
                    // The line the whole redesign exists to be able to write.
                    ui.add(
                        Label::new(
                            RichText::new(row.verdict())
                                .font(FontId::new(
                                    ARCHIVE_FINE_SIZE,
                                    FontFamily::Name("space".into()),
                                ))
                                .color(Color32::from_white_alpha(155)),
                        )
                        .wrap()
                        .selectable(false),
                    );
                });
            });
        })
        .response
        .interact(egui::Sense::click());

    // Painted after the frame rather than baked into its fill, because whether
    // the pointer is over a row is only known once the row has been laid out.
    if response.hovered() {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(8),
            Stroke::new(1.0, Color32::from_white_alpha(45)),
            StrokeKind::Inside,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.add_space(2.0);
    response
}

/// What the selected row is, in full, and the two things that can be done to
/// it. Reserved whether or not anything is selected, so selecting does not
/// shift the ledger under the pointer.
fn archive_footer(
    ui: &mut Ui,
    rows: &[&Archived],
    view: &mut ArchiveView,
    action: &mut Option<ArchiveAction>,
) {
    // A selection can survive its row: restoring or forgetting rebuilds the
    // list, and so does typing in the search field.
    let selected = view
        .selected
        .and_then(|key| rows.iter().copied().find(|row| row.key() == key));

    ui.horizontal(|ui| {
        ui.add_space(14.0);
        ui.set_height(ARCHIVE_FOOTER_HEIGHT - 10.0);

        let Some(row) = selected else {
            ui.label(
                RichText::new("Pick a row to put it back, or to forget it for good.")
                    .size(ARCHIVE_META_SIZE)
                    .color(Color32::from_white_alpha(130)),
            );
            return;
        };

        ui.vertical(|ui| {
            ui.add(
                Label::new(RichText::new(&row.name).size(ARCHIVE_NAME_SIZE).strong())
                    .truncate()
                    .selectable(false),
            );
            ui.add_space(-2.0);
            // The timestamps in full — the one thing the row above deliberately
            // does not spell out, because a column of them would be unreadable.
            let mut facts = vec![format!(
                "written {}",
                row.created.format("%-d %b %Y %H:%M")
            )];
            if let Some(deadline) = row.deadline {
                facts.push(format!(
                    "{} {}",
                    if row.is_event { "was set for" } else { "due" },
                    deadline.format("%-d %b %Y %H:%M")
                ));
            }
            facts.push(format!(
                "{} {}",
                if row.was_finished() { "finished" } else { "removed" },
                row.archived_at.format("%-d %b %Y %H:%M")
            ));
            ui.label(
                RichText::new(facts.join("  ·  "))
                    .font(FontId::new(ARCHIVE_FINE_SIZE, FontFamily::Name("space".into())))
                    .color(Color32::from_white_alpha(160)),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(14.0);
            if ui
                .button(RichText::new("Forget").size(ARCHIVE_META_SIZE))
                .on_hover_text("Remove it from the archive for good")
                .clicked()
            {
                view.confirm_forget = Some(row.key());
            }
            // Restoring asks nothing: it is undone by ticking the thing off
            // again, which is a button away. Forgetting is the one act in the
            // app with no way back, so it is the one that asks.
            if ui
                .button(RichText::new("↩ Put it back").size(ARCHIVE_META_SIZE))
                .on_hover_text("Return it to the board, with its plan and its dates")
                .clicked()
            {
                *action = Some(ArchiveAction::Restore(row.key()));
            }
        });
    });
}

fn archive_forget_confirmation(
    ctx: &Context,
    rows: &[&Archived],
    view: &mut ArchiveView,
    action: &mut Option<ArchiveAction>,
) {
    let Some(key) = view.confirm_forget else { return };
    // The row can vanish underneath the dialog (a search narrowing, a restore);
    // dismiss rather than act on something that is no longer there.
    let Some(row) = rows.iter().copied().find(|row| row.key() == key) else {
        view.confirm_forget = None;
        return;
    };

    dialog_window("Forget this?", DIALOG_WIDTH)
        .show(ctx, |ui| {
            ui.label(format!("Forget \"{}\"?", row.name));
            ui.label(
                RichText::new("This one is not kept. It leaves the archive for good.")
                    .size(ARCHIVE_META_SIZE)
                    .color(Color32::from_white_alpha(160)),
            );
            if view.synced {
                ui.label(RichText::new(deck_sync::RETENTION_LINE).size(ARCHIVE_META_SIZE).color(Color32::from_white_alpha(160)));
                if ui.small_button("Purge history…").clicked() {
                    *action = Some(ArchiveAction::Purge);
                }
            }
            let (accepted, dismissed) = confirmation_keys(ui.ctx());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(Button::new("Yes").min_size(CONFIRM_BUTTON)).clicked() || accepted {
                    *action = Some(ArchiveAction::Forget(key));
                }
                if ui.add(Button::new("No").min_size(CONFIRM_BUTTON)).clicked() || dismissed {
                    view.confirm_forget = None;
                }
                confirmation_key_hint(ui);
            });
        });
}

/// "14:30–15:15" for an event's footer, from its time and length; just the
/// time when it has no length yet.
fn item_anchor_text(deadline: Option<DateTime<Local>>, minutes: Option<u32>) -> Option<String> {
    let at = deadline?;
    Some(match minutes {
        Some(minutes) => format!(
            "{}–{}",
            at.format("%H:%M"),
            (at + Duration::minutes(minutes as i64)).format("%H:%M")
        ),
        None => at.format("%H:%M").to_string(),
    })
}

/// Whether a yes/no dialog was answered from the keyboard this frame, as
/// `(accepted, dismissed)`.
///
/// A confirmation is a question with an obvious answer key: reaching for the
/// mouse to click "Yes" on a dialog you raised with `Del` a moment ago is the
/// kind of thing that makes a keyboard-driven view stop being one. Enter agrees,
/// Escape backs out.
///
/// Dismissal wins if somehow both arrive in one frame — backing out of a
/// destructive action is the safe reading.
fn confirmation_keys(ctx: &Context) -> (bool, bool) {
    let (accepted, dismissed) = ctx.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    (accepted && !dismissed, dismissed)
}

/// Size for a yes/no button, so the pair reads as a choice rather than as two
/// words jammed against the bottom of the window.
const CONFIRM_BUTTON: Vec2 = Vec2::new(76.0, 32.0);

/// The line that tells you the keys exist. Without it `confirmation_keys` is a
/// shortcut nobody discovers, and the mouse trip it saves is the whole point.
fn confirmation_key_hint(ui: &mut Ui) {
    ui.add_space(10.0);
    ui.label(
        RichText::new("Enter · Esc")
            .size(13.0)
            .color(Color32::from_white_alpha(110)),
    );
}

/// The frame counter (Settings → Window → Diagnostics), v2.0.1: frames
/// *presented* (`App` reports each one after `present`), over the last second.
/// A gap of half a second or more (the idle lock's sleep, a stall) starts the
/// count again, and until a quarter second of frames has come the last value
/// is held: the old counter averaged a ten-second sleep in and read 5 or 0.1.
#[derive(Default)]
struct FrameCounter {
    presented: std::collections::VecDeque<Instant>,
    text: String,
}

impl FrameCounter {
    const WINDOW: std::time::Duration = std::time::Duration::from_secs(1);
    const GAP: std::time::Duration = std::time::Duration::from_millis(500);
    const SETTLED: std::time::Duration = std::time::Duration::from_millis(250);

    fn presented(&mut self, at: Instant) {
        if self.presented.back().is_some_and(|last| at.saturating_duration_since(*last) >= Self::GAP) {
            self.presented.clear();
        }
        self.presented.push_back(at);
        while self.presented.front().is_some_and(|first| at.saturating_duration_since(*first) > Self::WINDOW) {
            self.presented.pop_front();
        }
        let span = self.presented.front().map_or(std::time::Duration::ZERO, |first| at.saturating_duration_since(*first));
        if span >= Self::SETTLED {
            self.text = format!("FPS: {:.0}", (self.presented.len() - 1) as f64 / span.as_secs_f64());
        }
    }

    fn text(&self) -> &str {
        if self.text.is_empty() { "FPS: ..." } else { &self.text }
    }

    /// The loop goes to sleep after this frame: no frames at all, said as such
    /// until a quarter second of frames has come again.
    fn idle(&mut self) {
        self.presented.clear();
        self.text = "FPS: idle".to_string();
    }
}

struct PressState {
    idx: usize,
    press_pos: Pos2,
    cancelled: bool,
}

/// The colour a cell draws one preview item in.
///
/// A subscribed calendar's events carry their own colour rather than a palette
/// index: it says *which calendar*, not how urgent, so it deliberately does not
/// follow the colour scheme (§23).
fn preview_color(palette: &[Color32; 6], item: &PreviewItem) -> Color32 {
    match item.subscribed {
        // The calendar's own **hue** — which calendar this is — at the
        // **weight the active scheme gives an event**, which is slot 5.
        //
        // Not the colour as stored. A subscription's colour is authored as
        // opaque RGBA because that is what a swatch in the settings sheet has
        // to be, and painting it here as stored put a solid block among the
        // washes every other cell is drawn with: the schemes carry alpha 74–136
        // on purpose, so the background photo shows through, and COLORSCHEME
        // ZERO carries none at all. One opaque rectangle in that company does
        // not read as "somebody else's" — it reads as broken.
        //
        // Taking the alpha rather than the whole colour keeps both halves of
        // §23.5's rule: the hue still says *which calendar*, and the scheme
        // still decides how present anything on this wall is allowed to be.
        Some([r, g, b, _]) => Color32::from_rgba_unmultiplied(r, g, b, palette[5].a()),
        None => palette[item.color_id.min(5)],
    }
}

/// What the subscribed calendars put on each day of the month view: only the
/// calendars switched on, without what this desktop hides of them (v2.0.1),
/// and each carrying the colour it is drawn in.
fn subscribed_previews(
    overlay: &crate::subscriptions::Overlay,
    subscriptions: &[crate::subscriptions::Subscription],
    filters: &crate::subscriptions::FeedFilters,
) -> HashMap<NaiveDate, Vec<PreviewItem>> {
    let enabled: HashMap<u64, [u8; 4]> =
        subscriptions.iter().filter(|subscription| subscription.enabled).map(|subscription| (subscription.id, subscription.color)).collect();
    let mut by_day: HashMap<NaiveDate, Vec<PreviewItem>> = HashMap::new();
    for event in overlay.events.iter().filter(|event| !filters.hides(event)) {
        let Some(color) = enabled.get(&event.subscription).copied() else { continue };
        by_day.entry(event.day).or_default().push(PreviewItem {
            // The glyph is the cell's only room to say "this one is
            // not yours to tick off"; the colour says which calendar.
            name: format!("◇ {}", event.summary),
            time: if event.all_day {
                String::new()
            } else {
                format!("{:02}:{:02}", event.start / 60, event.start % 60)
            },
            color_id: 0,
            subscribed: Some(color),
        });
    }
    by_day
}

/// One item in a day cell's compact preview (at most 3 are shown in the cell).
#[derive(Clone)]
struct PreviewItem {
    name: String,
    /// "HH:MM", or empty for an undated item.
    time: String,
    /// Palette index (see `Active::calendar_item_color`).
    color_id: usize,
    /// Set when this came off a subscribed calendar (§23), carrying that
    /// calendar's own colour rather than a palette index — the colour says
    /// *which calendar*, not how urgent. `None` for the board's own things.
    subscribed: Option<[u8; 4]>,
}

/// One day cell of the calendar model, cached in `TaskApp::calendar_elements`
/// and consumed by `show_calendar`. Named fields replace what used to be an
/// opaque positional 6-tuple.
#[derive(Clone)]
struct DayCell {
    preview: Vec<PreviewItem>,
    /// How many items land on the day in total. The cell's layout is chosen by
    /// this (0/1/2/3/4+), and the 4+ case shows an overflow marker. This used to
    /// be a full second copy of the day's items, built for the day popup; the
    /// planner reads `board.items` directly, so only the count is still owed.
    item_count: usize,
    is_today: bool,
    date: NaiveDate,
    label: String,
}

pub struct TaskAppConfig {
    pub colorschemes: HashMap<u32, ColorScheme>,
    pub selected_colorscheme_id: u32,
    /// The open data folder and its display mirror (`deck.rs`).
    pub board: Deck,
    pub dirs: AppDirs,
    pub background: String,
    pub background_options: Vec<String>,
    pub coordinates: [f32; 2],
    pub start_in_fullscreen: bool,
    pub enable_fps_counter: bool,
    pub calendar_weeks_to_show: usize,
    pub selected_monitor_name: String,
    pub three_day_weather: bool,
    pub background_image_tint_percent: u32,
    pub background_blur_percent: u32,
    pub ui_scale_percent: u32,
    /// Message describing any non-fatal startup recovery (e.g. a corrupt data
    /// file that was quarantined), to surface in the error window once the UI is
    /// up. `None` when startup loaded cleanly.
    pub startup_error: Option<String>,
    /// Wakes the event loop from another thread.
    pub event_proxy: EventLoopProxy<()>,
    /// Frame cap while awake, `FRAME_CAP_AUTO` or `FRAME_CAP_UNCAPPED`.
    pub frame_cap_fps: u32,
    /// How frames reach the screen (v2.0.1).
    pub presentation: crate::initialization::Presentation,
    /// The main screen's layout while the owner tries the concepts (v2.0.1).
    pub trial_layout: crate::initialization::TrialLayout,
    /// The names' and the cards' faces while the owner tries others (v2.0.1).
    pub trial_font: crate::initialization::TrialFont,
    /// The glow while the owner tries it (v2.0.1).
    pub trial_glow: crate::initialization::TrialGlow,
    /// How text is drawn while the owner compares the faces (v2.0.1).
    pub trial_text: crate::initialization::TrialText,
    /// The cards painted steady in motion, while the owner compares (v2.0.1).
    pub trial_steady_cards: bool,
    /// The task column and the weather each one pane of glass (v2.0.1).
    pub trial_panes: bool,
    /// The cards lit from their edges in their own colour (v2.0.1).
    pub trial_neon: bool,
    /// Today's glass, or PASSE-PARTOUT (v2.0.1).
    pub trial_skin: crate::initialization::TrialSkin,
    /// The days of CONSOLE (§14.19).
    pub days: crate::plan::Settings,
}

/// Settings → SYNC's fields and sheets. The create secret, the code typed
/// on the joining device, the digits and the retyped sheet live in
/// `Zeroizing` from the text field on and are cleared when the call that
/// needs them is made.
#[derive(Default)]
struct SyncUi {
    relay_host: String,
    create_secret: zeroize::Zeroizing<String>,
    device_name: String,
    join_address: String,
    join_code: zeroize::Zeroizing<String>,
    sas: zeroize::Zeroizing<String>,
    sheet_typed: zeroize::Zeroizing<String>,
    sheet_checked: bool,
    /// A create in progress: the recovery sheet shows.
    flow: Option<taskdeck_device::CreateFlow>,
    /// A pairing started here: the code sheet shows.
    pair_sheet: Option<taskdeck_device::PairSheet>,
    /// A recovery-key change (`device.md` §18.5): the current sheet typed
    /// first (`change_current_ok`), then the new sheet shows and is retyped.
    change: Option<taskdeck_device::RecoveryChangeFlow>,
    change_current_ok: bool,
    /// A worker thread is running this.
    busy: Option<&'static str>,
    message: Option<String>,
    /// Asked "Are you sure?" (Linux test builds, `deck_sync::screen_confirms`).
    confirm: Option<SyncPending>,
    /// The notes merge view's merged text.
    merged: Option<String>,
    /// This device's version the merged text was last taken from.
    merged_from: Option<String>,
    /// The flow in `flow` is a trust reset, not a create (§18.6).
    resetting: bool,
    /// The purge dialog is open (SYNC.md §4.7 wording, `purge_preview`).
    purge_open: bool,
    /// "Adopt this state": the device chosen and the fingerprint typed.
    adopt_dev: Option<[u8; 16]>,
    adopt_fp: String,
    /// The restore target chosen in the list.
    restore_choice: Option<u64>,
    /// "Move board": the new relay and its create secret.
    move_host: String,
    move_secret: zeroize::Zeroizing<String>,
    /// The move code typed on a device that saw the `Fence`.
    move_code: zeroize::Zeroizing<String>,
    /// "Follow the board": the new address and the move code.
    follow_address: String,
    follow_code: zeroize::Zeroizing<String>,
    /// The part-two rows are shown (the section stays short otherwise).
    more: bool,
    /// "Start with an empty board instead": Create does not import this
    /// folder although it holds a board (`device.md` §18.2).
    create_empty: bool,
    /// The create in progress imports this folder (`CreateSource::ThisFolder`).
    from_folder: bool,
    /// "Export legacy": the folder typed (`device.md` §18.7).
    export_target: String,
    /// Backups (`device.md` §15.6, §17.11): the folder typed to add, its
    /// label, whether it is a removable drive, and the fingerprint typed.
    backup_path: String,
    backup_label: String,
    backup_removable: bool,
    backup_fp: String,
}

/// An "auth" call of Settings → SYNC waiting for device authentication.
#[derive(Clone)]
enum SyncPending {
    Create,
    CreateFromFolder,
    Pair,
    Revoke { dev: [u8; 16], replace: bool, name: String },
    Forget { board: [u8; 16], dev: [u8; 16] },
    Adopt { dev: [u8; 16], name: String },
    Skip { seq: u64 },
    UseThisCopy,
    Restore { seq: u64, line: String },
    Purge,
    Move,
    Reset,
    ChangeRecovery,
    /// "Finish creating" or "Finish the new board" for what waits
    /// (`resume_create`).
    FinishUnfinished(deck_sync::Unfinished),
    /// "Abandon" what waits (`abandon_create`).
    AbandonUnfinished(deck_sync::Unfinished),
}

impl SyncPending {
    fn question(&self) -> String {
        match self {
            SyncPending::Create => "Create a new board on this relay?".into(),
            SyncPending::CreateFromFolder => {
                "Create a board from this folder on this relay? Its files are then moved aside, untouched.".into()
            }
            SyncPending::Pair => "Pair a new device with this board?".into(),
            SyncPending::Revoke { name, replace: false, .. } => format!("Revoke '{name}'? It will no longer read or change the board."),
            SyncPending::Revoke { name, replace: true, .. } => {
                format!("Replace '{name}'? It is revoked, and that machine is to be paired again as a new device.")
            }
            SyncPending::Forget { .. } => "Forget the old identity? Its key is deleted from this computer.".into(),
            SyncPending::Adopt { name, .. } => format!("Adopt the state of '{name}'? This device's own state is replaced by it."),
            SyncPending::Skip { seq } => format!("Skip entry {seq}? Its change is left out of the board on every device."),
            SyncPending::UseThisCopy => "Use this device's copy of the board and go on from it?".into(),
            SyncPending::Restore { line, .. } => format!("Restore the board to {line}? Every change after it is undone on every device."),
            SyncPending::Purge => "Purge the board's old history now?".into(),
            SyncPending::Move => "Move the board to the new relay?".into(),
            SyncPending::Reset => "Reset trust? A new board starts from this one, and every other device must pair again.".into(),
            SyncPending::ChangeRecovery => "Change the recovery key? You need the current recovery sheet.".into(),
            SyncPending::FinishUnfinished(kind) => kind.finish_question().into(),
            SyncPending::AbandonUnfinished(kind) => kind.abandon_question().into(),
        }
    }
}

/// A facade error as the SYNC section says it.
fn sync_error(what: &str, e: &taskdeck_device::DeviceError) -> String {
    deck_sync::error_line(what, e)
}

pub struct TaskApp {
    /* ───────────────────────── Animation ───────────────────────── */
    row_anim: Vec<f32>,
    last_anim_time: f64,

    smoothed_scroll_velocity: f32,
    scroll_velocity_smoothing_tau: f32,
    animation_intensity: f32,
    smoothed_animation_intensity: f32,
    last_raw_scroll: f32,

    /* ───────────────────────── UI / Context ───────────────────────── */
    background_image_texture: Option<TextureHandle>,
    pending_initial_background: Option<String>,
    dirs: AppDirs,

    hovered_calendar_cell: Option<usize>,
    press_origin: Option<PressState>,

    userconfig_path: PathBuf,

    /* ───────────────────────── Time & Date ───────────────────────── */
    date: DateTime<Local>,
    next_three_weekdays: (String, String, String),
    /// What the notepad shows and the user edits: the facade's notes draft
    /// when there is one, else the board's notes (`device.md` §17.6). A
    /// board refresh never writes over it while the field has the keyboard.
    notes_input: String,
    notes_focused: bool,

    /* ───────────────────────── Tasks & Events ───────────────────────── */
    /// The data: the facade and the display mirror the UI reads every frame
    /// (`deck.rs`). Changed only through `apply`, which submits to the facade.
    board: Deck,
    list_tasks: Vec<Active>,
    archive_view: ArchiveView,

    calendar_elements: Vec<DayCell>,

    /* ────────────────── Subscribed calendars (§23) ────────────────── */
    /// What the CALENDARS settings section is typing.
    calendar_url_input: String,
    calendar_name_input: String,
    /// What this desktop hides of the subscribed calendars (v2.0.1), from its
    /// own `feed-filters.json`.
    feed_filters: crate::subscriptions::FeedFilters,
    /// Settings → Calendars: the "titles holding" field of each calendar.
    feed_filter_inputs: HashMap<u64, String>,
    calendar_add_error: Option<String>,

    /* ───────────────────────── Weather ───────────────────────── */
    weather_data_cache: Vec<Vec<(String, f64, i32, bool)>>,
    last_weather_version: u64,
    three_day_weather: bool,
    weather_is_broken_flag: bool,

    /* ───────────────────────── Inputs ───────────────────────── */
    /// Weeks the settings sheet is offering, which is not yet the number the
    /// calendar is drawing: applying rebuilds the whole calendar model, so the
    /// two only meet when the drag stops. See `set_calendar_weeks`.
    week_input: usize,
    task_name_input: String,
    task_importance_input: u8,
    time_importance_input: u8,
    event_name_input: String,

    year_input: i32,
    month_input: i32,
    day_input: i32,
    hour_input: i32,
    minute_input: i32,

    /* ───────────────────────── Flags ───────────────────────── */
    new_task_flag: bool,
    new_event_flag: bool,
    error_flag: bool,
    settings_flag: bool,

    user_wants_to_complete_task_flag: bool,
    user_wants_to_delete_task_flag: bool,
    /// Set for the one frame after a create dialog opens, to put the caret in
    /// its name field. A shortcut that opens a dialog you then have to reach
    /// for the mouse to type into is half a shortcut.
    dialog_wants_focus: bool,

    /* ───────────────────────── Day planner ───────────────────────── */
    /// Whether the planner window is open, and the day it is showing.
    ///
    /// The day is a date rather than a calendar cell index, so the planner can
    /// step forward past the end of the calendar's range — and so a calendar
    /// rebuild underneath it (a midnight rollover, a reduced week count) can't
    /// leave it pointing at the wrong day.
    planner_flag: bool,
    planner_day: NaiveDate,
    /// Item the user last clicked on the timeline or in the tray; the footer
    /// edits it.
    planner_selection: Option<u64>,
    /// Which of the selection's sessions was clicked, when a work block was —
    /// per-block controls (remove, and the gestures) act on this one. `None`
    /// when the selection came from the tray, a marker, or an event block.
    planner_selected_session: Option<usize>,
    /// Task whose deadline is being edited in the footer's due popup, if any.
    planner_due_edit: Option<u64>,
    /// The pointer gesture in progress, if any. One field, because the gestures
    /// are mutually exclusive — you can't resize one block while moving another.
    planner_drag: Option<PlannerDrag>,
    /// Item whose title is being typed. Set right after a create so the block
    /// can be named without leaving the timeline.
    planner_naming: Option<u64>,
    planner_name_input: String,
    /// Whether the item under the title editor was created by the gesture that
    /// opened it. Escape removes such an item outright; on a rename it only
    /// restores the old name. See `discard_planner_naming`.
    planner_naming_created: bool,
    /// Set for the one frame the title editor should claim keyboard focus.
    ///
    /// It must be *one* frame, not every frame. `Response::lost_focus` is a
    /// live query into egui's focus memory, so re-requesting focus each frame
    /// put it back the instant Enter made the field surrender it — the query
    /// then answered "no", and Enter could never finish the edit at all.
    planner_naming_focus: bool,
    /// What a drag (or double-click) on empty timeline creates.
    planner_create_kind: planner::CreateKind,
    /// The tray's quick-add field: a name typed here becomes an undated,
    /// unplanned task, ready to be dragged onto the timeline. Getting something
    /// out of your head and onto the day should not need a modal.
    planner_quick_add_input: String,
    /// Set for one frame after the planner opens or changes day, to scroll the
    /// timeline to a useful hour rather than to midnight.
    planner_scroll_to_hour: Option<f32>,
    /// What the shown day was actually spent on: the blocks of items that have
    /// since been finished or dropped, drawn behind what is still planned.
    ///
    /// Cached rather than derived each frame. Building it means walking the
    /// whole archive, and the planner redraws continuously — but the answer
    /// only changes when the day does or when something is archived, restored
    /// or forgotten. See `rebuild_planner_ghosts`.
    planner_ghosts: Vec<PlannerGhost>,

    /* ───────────────────────── Settings ───────────────────────── */
    start_in_fullscreen: bool,
    enable_fps_counter: bool,
    calendar_weeks_to_show: usize,

    selected_background_index: usize,
    background_options: Vec<String>,
    background_image_tint_percent: u32,
    background_blur_percent: u32,
    /// Percentage the whole UI is scaled by, or `UI_SCALE_AUTO` for the
    /// fit-to-window default. See `apply_ui_scale`.
    ui_scale_percent: u32,
    /// The explicit percentage the settings slider edits, kept while the scale
    /// is set to fit automatically — otherwise turning the automatic fit off
    /// would have no number to turn it off *to*.
    ui_scale_input: u32,
    /// Points-per-pixel the text styles were last snapped for. See
    /// `apply_ui_scale` and `snap_font_points`.
    last_font_ppp: f32,
    /// Frames per second the loop is held to while awake,
    /// `FRAME_CAP_AUTO` or `FRAME_CAP_UNCAPPED`. Read by `App::schedule_next_frame` every frame,
    /// so a change in Settings applies at once.
    frame_cap_fps: u32,
    /// The rate the settings slider edits, kept while the cap is off so
    /// switching it on has a number to switch on *to*.
    frame_cap_input: u32,
    /// How frames reach the screen (v2.0.1). Read by `App` every frame, which
    /// configures the surface again when it changed.
    presentation: crate::initialization::Presentation,
    /// What draws the window, as `App` last configured it: the API, the
    /// present mode and the GPU, for Settings → Window.
    gpu_summary: String,

    /* ──────────────── The trial layouts (v2.0.1, §14.7) ──────────────── */
    /// Today's main screen, concept A or concept B; F8 switches.
    trial_layout: crate::initialization::TrialLayout,
    /// The names' and the cards' faces: today's, Lexend or Atkinson; F9 switches (§14.8).
    trial_font: crate::initialization::TrialFont,
    /// Off, soft, medium or strong; F10 switches (§14.9). `glow` holds it for the cards.
    trial_glow: crate::initialization::TrialGlow,
    /// egui's hinting, light, or light with softer edges; F12 switches (§14.10).
    trial_text: crate::initialization::TrialText,
    /// The cards painted from whole pixels in motion; F7 switches (§14.11).
    /// `glow` holds it for the card widgets.
    trial_steady_cards: bool,
    /// The task column and the weather each one pane of "Next up"'s glass;
    /// F5 switches (§14.12).
    trial_panes: bool,
    /// The cards lit from their edges in their own colour; F6 switches
    /// (§14.13). `neon` holds it for the card widgets.
    trial_neon: bool,
    /// Today's glass or PASSE-PARTOUT; F4 switches (§14.14). `skin` holds it
    /// for the card widgets.
    trial_skin: crate::initialization::TrialSkin,
    /// PASSE-PARTOUT's mat board, a tile made once (`skin::mat_pixels`).
    mat_texture: Option<TextureHandle>,
    /// The photograph unblurred, for PASSE-PARTOUT's windows; made with the
    /// picture while the skin is on.
    crisp_photo: Option<TextureHandle>,
    /// This frame's free days in the calendar, each cell's rect and the
    /// calendar's clip: PASSE-PARTOUT's windows (§14.14).
    window_cells: Vec<(Rect, Rect)>,
    /// LEADLIGHT's days as laid this frame, and the calendar's view of them:
    /// its came is drawn once they all are (§14.18).
    leaded_panes: Vec<crate::skin::leadlight::PaneAt>,
    leaded_clip: Option<Rect>,
    /// The photograph again, smaller and much more blurred: the panels' ground
    /// while the glow is on (§14.9).
    background_frost: Option<TextureHandle>,
    /// The frost's lightness, for the panes' wash (§14.12).
    frost_levels: Option<FrostLevels>,
    /// Where the photograph was drawn this frame: the screen rect, its uv and
    /// its tint, for the frost to line up with it.
    backdrop: Option<(Rect, Rect, Color32)>,
    /// The month view's day under the pointer this frame, set by
    /// `show_calendar` for the day list (A, B).
    hovered_day: Option<NaiveDate>,
    /// The day list's day while the pointer crosses the gaps between cells.
    dock_day: Option<NaiveDate>,
    /// The month view's day cells this frame, gaps between them included:
    /// the day list keeps its day while the pointer is inside (A, B).
    days_area: Option<Rect>,
    /// The window's focus rule for `notify_resume` (rehearsal r-6).
    focus_resume: crate::resume_watch::Debounce,

    /* ───────────────────────── Errors & Confirmations ───────────────────────── */
    /// Id of the item awaiting a complete/delete confirmation. The dialog looks
    /// up the (cosmetic) name from this id for display.
    confirm_complete_task: Option<u64>,
    confirm_delete_task: Option<u64>,
    error_text: String,

    /* ───────────────────────── FPS / Monitor ───────────────────────── */
    fps_counter: FrameCounter,
    selected_monitor_name: String,
    pub monitor_options: Vec<String>, //this needs to be set as public because it is edited by the owner of the taskapp struct at runtime
    selected_monitor_index: usize,

    /* ───────────────────────── Map ───────────────────────── */
    coordinates_map_flag: bool,
    map_zoom: f32,
    map_offset: Vec2,
    /// Where the weather was pointed when the map picker opened, so Cancel has
    /// something to go back to. The map edits `coordinates` live — that is what
    /// makes the crosshair follow the click — so without this there is no way
    /// out of the window that isn't a change.
    coordinates_before_picker: Option<[f32; 2]>,
    /// Live, editable coordinates `[lat, lon]` — the single source of truth for
    /// the map picker. Pushed to the weather service (its own thread-local copy)
    /// and persisted only on confirm, via `set_weather_coordinates`.
    coordinates: [f32; 2],
    map_texture: Option<TextureHandle>,

    /* ───────────────────────── Color Schemes ───────────────────────── */
    color_picker_flag: bool,
    colorschemes: HashMap<u32, ColorScheme>,
    active_colorscheme: [Color32; 6],
    selected_colorscheme_id: u32,

    rename_colorscheme_flag: bool,
    colorscheme_rename_input: String,
    user_wants_to_delete_colorscheme_flag: bool,
    edit_colorscheme_flag: bool,
    colorscheme_being_edited: Option<ColorScheme>,
    dragged_color_index: Option<usize>,

    /* ───────────────────────── Calendar ───────────────────────── */
    row_contains_month_switch: Vec<Option<(String, String)>>,

    /* ───────────────────────── Sync ───────────────────────── */
    /// Settings → SYNC's worker threads (`deck_sync`): the long facade calls.
    sync_flows: deck_sync::SyncFlows,
    /// Settings → SYNC's fields, sheets and last message.
    sync_ui: SyncUi,
    /// Whether the window is excluded from capture now (DEV-PAIR-001).
    capture_excluded: bool,

    /* ───────────────────────── CONSOLE (§14.19) ───────────────────────── */
    /// What the new main screen keeps between frames (`ui/console.rs`).
    console: console::ConsoleState,

    /* ───────────────────────── Misc ───────────────────────── */
    use_date_for_addable: bool,
}

impl TaskApp {
    pub fn new(config: TaskAppConfig) -> Self {
        let now = crate::clock::now();
        // Settings → SYNC's worker threads wake the event loop when done.
        let sync_wake: deck_sync::Wake = {
            let proxy = config.event_proxy.clone();
            Arc::new(move || {
                let _ = proxy.send_event(());
            })
        };

        let active_colorscheme =
            resolve_colorscheme(&config.colorschemes, config.selected_colorscheme_id);

        let selected_background_index = config
            .background_options
            .iter()
            .position(|b| b == &config.background)
            .unwrap_or(0);

        let board = config.board;

        let userconfig_path = config.dirs.config_file();
        let feed_filters = crate::subscriptions::read_feed_filters(&config.dirs.data);

        let app = Self {
            /* Animation */
            // card animation: begin (the owner's numbers: see `show_calendar`)
            row_anim: Vec::new(),
            last_anim_time: 0.0,
            smoothed_scroll_velocity: 0.0,
            scroll_velocity_smoothing_tau: 0.12,
            animation_intensity: 1.0,
            smoothed_animation_intensity: 0.0,
            last_raw_scroll: 0.0,
            // card animation: end

            /* UI */
            background_image_texture: None,
            pending_initial_background: Some(config.background),
            dirs: config.dirs,
            hovered_calendar_cell: None,
            press_origin: None,
            userconfig_path,

            /* Time */
            date: now,
            next_three_weekdays: next_three_weekdays(now),
            notes_input: board.notes_text(),
            notes_focused: false,

            /* Tasks */
            list_tasks: board.items.iter().filter(|t| !t.is_event).cloned().collect(),
            board,
            archive_view: ArchiveView::default(),
            calendar_elements: Vec::new(),

            /* Weather */
            weather_data_cache: Vec::new(),
            last_weather_version: 0,
            calendar_url_input: String::new(),
            calendar_name_input: String::new(),
            feed_filters,
            feed_filter_inputs: HashMap::new(),
            calendar_add_error: None,
            three_day_weather: config.three_day_weather,
            weather_is_broken_flag: false,

            /* Inputs */
            week_input: config.calendar_weeks_to_show,
            task_name_input: String::new(),
            task_importance_input: 2,
            time_importance_input: 1,
            event_name_input: String::new(),

            year_input: now.year(),
            month_input: now.month() as i32,
            day_input: now.day() as i32,
            hour_input: now.hour() as i32,
            minute_input: now.minute() as i32,

            /* Flags */
            new_task_flag: false,
            new_event_flag: false,
            error_flag: config.startup_error.is_some(),
            settings_flag: false,
            user_wants_to_complete_task_flag: false,
            user_wants_to_delete_task_flag: false,
            dialog_wants_focus: false,

            /* Day planner */
            planner_flag: false,
            planner_day: now.date_naive(),
            planner_selection: None,
            planner_selected_session: None,
            planner_due_edit: None,
            planner_drag: None,
            planner_naming: None,
            planner_name_input: String::new(),
            planner_naming_created: false,
            planner_naming_focus: false,
            planner_create_kind: planner::CreateKind::default(),
            planner_quick_add_input: String::new(),
            planner_scroll_to_hour: None,
            planner_ghosts: Vec::new(),

            /* Settings */
            start_in_fullscreen: config.start_in_fullscreen,
            enable_fps_counter: config.enable_fps_counter,
            calendar_weeks_to_show: config.calendar_weeks_to_show,

            selected_background_index,
            background_options: config.background_options,
            background_image_tint_percent: config.background_image_tint_percent,
            background_blur_percent: config.background_blur_percent,
            ui_scale_percent: config.ui_scale_percent,
            // Fitting automatically leaves no percentage to show, so the slider
            // starts from the design size, the fit's top, rather than from zero.
            ui_scale_input: if config.ui_scale_percent == UI_SCALE_AUTO {
                UI_SCALE_FIT_MAX
            } else {
                config.ui_scale_percent
            },
            last_font_ppp: 0.0,
            frame_cap_fps: config.frame_cap_fps,
            presentation: config.presentation,
            gpu_summary: String::new(),
            trial_layout: config.trial_layout,
            trial_font: config.trial_font,
            trial_glow: config.trial_glow,
            trial_text: config.trial_text,
            trial_steady_cards: config.trial_steady_cards,
            trial_panes: config.trial_panes,
            trial_neon: config.trial_neon,
            trial_skin: config.trial_skin,
            mat_texture: None,
            crisp_photo: None,
            window_cells: Vec::new(),
            leaded_panes: Vec::new(),
            leaded_clip: None,
            background_frost: None,
            frost_levels: None,
            backdrop: None,
            hovered_day: None,
            dock_day: None,
            days_area: None,
            focus_resume: crate::resume_watch::Debounce::new(crate::resume_watch::FOCUS_EVERY),
            frame_cap_input: if config.frame_cap_fps == FRAME_CAP_UNCAPPED || config.frame_cap_fps == FRAME_CAP_AUTO {
                FRAME_CAP_DEFAULT
            } else {
                config.frame_cap_fps
            },

            /* Errors */
            confirm_complete_task: None,
            confirm_delete_task: None,
            error_text: config.startup_error.unwrap_or_default(),

            /* FPS / Monitor */
            fps_counter: FrameCounter::default(),
            selected_monitor_name: config.selected_monitor_name,
            monitor_options: Vec::new(),
            selected_monitor_index: 0,

            /* Map */
            coordinates_map_flag: false,
            map_zoom: 1.0,
            map_offset: Vec2::ZERO,
            coordinates: config.coordinates,
            coordinates_before_picker: None,
            map_texture: None,

            /* Colors */
            color_picker_flag: false,
            colorschemes: config.colorschemes,
            active_colorscheme,
            selected_colorscheme_id: config.selected_colorscheme_id,

            rename_colorscheme_flag: false,
            colorscheme_rename_input: String::new(),
            user_wants_to_delete_colorscheme_flag: false,
            edit_colorscheme_flag: false,
            colorscheme_being_edited: None,
            dragged_color_index: None,

            /* Calendar */
            row_contains_month_switch: Vec::new(),

            /* Sync */
            sync_flows: deck_sync::SyncFlows::new(deck_sync::platform_verifier(), sync_wake),
            sync_ui: SyncUi::default(),
            capture_excluded: false,

            /* Misc */
            console: console::ConsoleState::new(config.days),

            use_date_for_addable: true,
        };

        app
    }

    fn sync_calendar_caches(&mut self) {
        // card animation: begin (a row starts hidden and grows in)
        if self.row_anim.len() != self.calendar_weeks_to_show {
            self.row_anim.resize(self.calendar_weeks_to_show, 0.0);
        }
        // card animation: end
    }

    pub fn init_with_context(&mut self, ctx: &Context) {
        crate::skin::set(self.trial_skin);
        load_skin_pictures(ctx);
        load_fonts(ctx, self.trial_font, self.trial_text);
        crate::glow::set(self.glow());
        crate::glow::set_steady(self.trial_steady_cards);
        crate::neon::set(self.trial_neon);
        set_styles(ctx);
        apply_text_rendering(ctx, self.trial_text);

        if self.start_in_fullscreen {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
        }

        self.sync_calendar_caches();

        self.fix_and_cache_weather_data();

        egui_extras::install_image_loaders(ctx);

        self.map_texture = Some(set_world_map(ctx));
    }

    fn refilter_tasks(&mut self) {
        // Neither events nor routines belong in the ranked list: an event is
        // not work you owe, and a routine is a standing arrangement that would
        // sit there forever with no ✓ that could ever clear it.
        self.list_tasks = self
            .board.items
            .iter()
            .filter(|task| !task.is_event && !task.is_routine())
            .cloned()
            .collect();
    }

    fn show_tasks(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
        // egui 0.34+ changed the ScrollArea drag default to `DragScroll::OnTouch` (mouse drag no
        // longer scrolls). `ScrollSource::ALL` restores the 0.33 default (scrollbar + wheel +
        // mouse-drag) so click-drag scrolling works as before.
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .wheel_scroll_multiplier(vec2(1.0, 1.5))
        .show(ui, |ui| {
            ui.set_min_size(egui::Vec2 { x: 290.0, y: 50.0 });
            ui.set_width(300f32);
            ui.vertical(|ui| {
                for task in self.list_tasks.iter() {
                    // The glow's frost under the card (§14.9), put in once the card's size is known.
                    let under = ui.painter().add(egui::Shape::Noop);
                    let card = egui::Frame::new()
                        .shadow(crate::glow::panel_shadow(self.glow()))
                        .fill(Color32::from_black_alpha(60))
                        .stroke(egui::Stroke::new(1.5, Color32::from_white_alpha(55)))
                        .corner_radius(egui::CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(12, 12))
                        .show(ui, |ui| {
                            ui.set_width(245.0);
                            ui.set_min_size(egui::Vec2 { x: 258.0, y: 40.0 });
                            ui.set_max_size(egui::Vec2 { x: 245.0, y: 40.0 });
                            ui.horizontal(|ui| {
                                let task_font = FontId::new(17.0, FontFamily::Name("reading".into()));
                                ui.set_width(245.0);
                                ui.set_min_size(egui::Vec2 { x: 245.0, y: 40.0 });
                                ui.set_max_size(egui::Vec2 { x: 245.0, y: 40.0 });
                                ui.add(Label::new(RichText::new(&task.name).color(Color32::from_white_alpha(120)).font(task_font)).wrap().selectable(false));
                                
                                if ui.ui_contains_pointer() {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let min_button_size = Vec2::new(28.0, 28.0);

                                        let complete_button = egui::Button::new("✓").min_size(min_button_size).corner_radius(CornerRadius::same(8));
                                        let delete_button = egui::Button::new("x").min_size(min_button_size).corner_radius(CornerRadius::same(8));
                                        if ui.add(complete_button).clicked() {
                                            self.user_wants_to_complete_task_flag = true;
                                            self.confirm_complete_task = Some(task.id);
                                        }

                                        if ui.add(delete_button).clicked() {
                                            self.user_wants_to_delete_task_flag = true;
                                            self.confirm_delete_task = Some(task.id);
                                        }
                                    });
                                };
                            });
                        });
                    ui.painter().set(under, self.frost_shape(card.response.rect, 14));
                }
            });
        });
    }

    /// One day's forecast: twelve two-hour slots in a 4×3 grid.
    ///
    /// Every cell is **allocated at exactly `WEATHER_CELL`** and painted, rather
    /// than laid out from its contents. Laid out, the cell was as wide as its
    /// widest line — so a slot reading `-34` was twenty points wider than one
    /// reading `7`, the column grew to fit it, and the whole grid changed shape
    /// when the forecast did. A wall calendar that reflows because it got cold
    /// is not a wall calendar.
    fn display_stuff(&self, thing: &[(String, f64, i32, bool)], ui: &mut Ui, grid_id: String, upper_day: bool, cell: Vec2, open: bool) {
        // Sprites' columns stand close under each other (§14.17).
        let rows_apart = match crate::skin::current().weather {
            crate::skin::Weather::Sprites(_) => 2.0,
            crate::skin::Weather::Icons | crate::skin::Weather::Pictograms | crate::skin::Weather::Frieze(_) => WEATHER_CELL_GAP,
        };
        egui::Grid::new(grid_id)
            .spacing(Vec2::new(WEATHER_CELL_GAP, rows_apart))
            .min_col_width(cell.x)
            .max_col_width(cell.x)
            .show(ui, |ui| {
                let nth_cell_to_highlight = match self.date.hour() {
                    0..2 => 0,
                    2..4 => 1,
                    4..6 => 2,
                    6..8 => 3,
                    8..10 => 4,
                    10..12 => 5,
                    12..14 => 6,
                    14..16 => 7,
                    16..18 => 8,
                    18..20 => 9,
                    20..22 => 10,
                    _ => 11,
                };
                let mut row_left = 0.0;
                for (i, slot) in thing.iter().enumerate() {
                    let now = i == nth_cell_to_highlight && upper_day;
                    let (rect, _) = ui.allocate_exact_size(cell, egui::Sense::hover());
                    if i % 4 == 0 {
                        row_left = rect.left();
                    }
                    if !open {
                        paint_tile_ground(ui, rect, self.frost_shape(rect, 15));
                    }
                    paint_weather_tile(ui, rect, slot, now, open);

                    if (i + 1) % 4 == 0 {
                        // On the pane a hairline between the rows (§14.12).
                        let hairline = match crate::skin::current().weather {
                            crate::skin::Weather::Pictograms => Some(20),
                            crate::skin::Weather::Icons | crate::skin::Weather::Frieze(_) => Some(15),
                            crate::skin::Weather::Sprites(_) => None,
                        };
                        if open && i + 1 < thing.len() && let Some(alpha) = hairline {
                            let y = rect.bottom() + WEATHER_CELL_GAP / 2.0;
                            ui.painter().hline(row_left + 8.0..=rect.right() - 8.0, y, Stroke::new(1.0, crate::skin::ink(alpha)));
                        }
                        ui.end_row();
                    }
                }
            });
    }

    fn show_weather_forecast(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            if self.weather_is_broken_flag {
                // No usable forecast yet — either the first fetch hasn't completed
                // or the data arrived in an unexpected shape. Show a small notice in
                // place of the grids; the notepad below stays reachable regardless.
                ui.add_space(WEATHER_DAY_GAP);
                weather_day_label(ui, "WEATHER IS BROKEN");
            } else {
                weather_day_label(ui, &self.next_three_weekdays.0.clone());
                ui.add_space(WEATHER_LABEL_GAP);

                let day_1 = &self.weather_data_cache[0];
                self.display_stuff(day_1, ui, "firstweathergrid".to_string(), true, WEATHER_CELL, false);

                ui.add_space(WEATHER_DAY_GAP);
                weather_day_label(ui, &self.next_three_weekdays.1.clone());
                ui.add_space(WEATHER_LABEL_GAP);

                let day_2 = &self.weather_data_cache[1];
                self.display_stuff(day_2, ui, "secondweathergrid".to_string(), false, WEATHER_CELL, false);

                if self.three_day_weather {
                    ui.add_space(WEATHER_DAY_GAP);
                    weather_day_label(ui, &self.next_three_weekdays.2.clone());
                    ui.add_space(WEATHER_LABEL_GAP);

                    let day_3 = &self.weather_data_cache[2];
                    self.display_stuff(day_3, ui, "thirdweathergrid".to_string(), false, WEATHER_CELL, false);
                }
            }

            // The notepad occupies the right panel whenever 3-day weather is off.
            // It is deliberately decoupled from `weather_is_broken_flag` so a failed
            // or still-pending weather fetch can never hide the user's notes
            // (CODE_REVIEW A6).
            if !self.three_day_weather {
                self.show_notepad(ui, NOTEPAD_WIDTH, NOTEPAD_MAX_HEIGHT, NOTEPAD_TEXT_SIZE);
            }
        });
    }

    /// The notepad: the bottom of the right column whenever the third day of
    /// weather is switched off.
    ///
    /// It is drawn as one more cell of the weather column — the same hairline
    /// stroke, the same corner, no fill of its own — and it is exactly as wide
    /// as the grid above it. The first version of this card was a heavy dark
    /// slab, wider than the forecast it sat under, with generous padding eating
    /// the space the notes were supposed to have: three separate ways of
    /// announcing itself in a column whose whole manner is to be quiet.
    ///
    /// `width` is the writing area's (the column's, less the card's padding),
    /// `max_height` the card's at most and `text_size` the note's: today's
    /// layout gives `NOTEPAD_WIDTH`, `NOTEPAD_MAX_HEIGHT` and
    /// `NOTEPAD_TEXT_SIZE`; the trial layouts a wider, shorter card (§14.7).
    fn show_notepad(&mut self, ui: &mut Ui, width: f32, max_height: f32, text_size: f32) {
        ui.add_space(12.0);

        // What the column has left under the forecast, whatever the UI scale
        // has made of it — measured here, in the column's own vertical ui,
        // because that is the only place the answer is meaningful.
        let card_height = (ui.available_height() - NOTEPAD_BOTTOM_MARGIN)
            .clamp(NOTEPAD_MIN_HEIGHT.min(max_height), max_height);

        ui.horizontal(|ui| {
            let under = ui.painter().add(egui::Shape::Noop);
            // The notes as the skin's panels have them (§14.16): PASSE-PARTOUT's
            // a wall label, the glass's a hairline card.
            // In BEVEL DELUXE a window (§14.17), its title NOTES.
            let panels = self.skin().panels;
            let label = match panels {
                crate::skin::Panels::Mat => true,
                crate::skin::Panels::Glass | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
            };
            let window = panels.notes_framed();
            let card = notepad_card(panels).show(ui, |ui| {
                    ui.set_width(width);

                    // A `Frame` inherits the layout it is placed in, and this
                    // one is placed in a row — so without this the heading and
                    // the writing area were laid out *side by side*, and the
                    // note wrapped at two characters in what was left over.
                    ui.vertical(|ui| {
                    // PASSE-PARTOUT's label (§14.14): umber ink, the cursor too.
                    if label {
                        ui.visuals_mut().text_cursor.stroke.color = crate::skin::UMBER;
                    }
                    if let Some(frame) = window {
                        ui.visuals_mut().text_cursor.stroke = Stroke::new(3.0, frame.accent());
                    }
                    if let Some(frame) = window {
                        // In a window the title strip names the notes, and the
                        // saving's word stands in it, left of the controls.
                        let top = ui.max_rect().top() - NOTE_WINDOW_PAD - frame.margins()[0] + frame.title_top();
                        let strip = Rect::from_min_max(pos2(ui.max_rect().left(), top), pos2(ui.max_rect().right() - frame.title_end(), top + frame.title()));
                        let word = |text: &str| RichText::new(text).font(FontId::new(NOTEPAD_HEADING_SIZE, FontFamily::Name("space".into()))).color(Color32::WHITE);
                        // In a child of its own: placed, not laid out in the note.
                        let mut in_strip = ui.new_child(egui::UiBuilder::new().max_rect(strip).layout(Layout::right_to_left(Align::Center)));
                        if self.board.notes_merge_open() {
                            let link = in_strip
                                .add(egui::Label::new(word("not saved · Settings")).sense(egui::Sense::click()))
                                .on_hover_text("The notes changed on another device: choose in Settings → SYNC");
                            if link.clicked() {
                                self.settings_flag = true;
                            }
                        } else if self.board.notes_unsaved() {
                            in_strip.add(egui::Label::new(word("unsaved")));
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(if label {
                                RichText::new("Notes").font(FontId::new(21.0, FontFamily::Name("display-italic".into()))).color(crate::skin::LABEL_INK)
                            } else {
                                RichText::new("NOTES")
                                    .font(FontId::new(NOTEPAD_HEADING_SIZE, FontFamily::Name("space".into())))
                                    .color(Color32::from_white_alpha(120))
                            });
                            // Quiet reassurance rather than a status bar: the draft
                            // is saved 30 s after the first change and when the
                            // notepad loses focus (`device.md` §17.6), so there is
                            // a while where a keystroke is only here, and this is
                            // that while made visible. A notes merge stops the
                            // saving until it is resolved: then it says where.
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let heading = |text: &str| {
                                    RichText::new(text)
                                        .font(FontId::new(NOTEPAD_HEADING_SIZE, FontFamily::Name("space".into())))
                                        .color(if label { crate::skin::LABEL_INK.gamma_multiply(0.7) } else { Color32::from_white_alpha(85) })
                                };
                                if self.board.notes_merge_open() {
                                    let link = ui
                                        .add(egui::Label::new(heading("not saved · Settings")).sense(egui::Sense::click()))
                                        .on_hover_text("The notes changed on another device: choose in Settings → SYNC");
                                    if link.clicked() {
                                        self.settings_flag = true;
                                    }
                                } else if self.board.notes_unsaved() {
                                    ui.label(heading("unsaved"));
                                }
                            });
                        });
                    }
                    if label {
                        let at = ui.cursor().top() + 3.0;
                        ui.painter().hline(ui.max_rect().x_range(), at, Stroke::new(1.0, Color32::from_rgba_unmultiplied(43, 36, 31, 64)));
                    }
                    ui.add_space(8.0);

                    // The writing area is given the height, not the card: a
                    // `set_height` on the card's own ui makes the heading row
                    // inherit it and centre itself down the middle of the note.
                    //
                    // Both bounds of the scroll area, so it is exactly this tall
                    // whatever is in it — `max_height` alone lets it shrink to
                    // its content and the card closes up like a fan.
                    //
                    // The field then asks for as many rows as that fits, from
                    // the real row height of the face it is set in rather than a
                    // guessed line spacing, so the caret starts at the top of
                    // the card and an empty note is the same rectangle as a full
                    // one.
                    // A window's frame and title strip take more than the card's padding.
                    let chrome_height = window.map_or(NOTEPAD_CHROME_HEIGHT, |frame| {
                        let [top, _, bottom] = frame.margins();
                        top + bottom + 2.0 * NOTE_WINDOW_PAD + 8.0
                    });
                    let text_height = card_height - chrome_height;
                    let font = FontId::new(text_size, FontFamily::Monospace);
                    let row_height = ui
                        .ctx()
                        .fonts_mut(|fonts| fonts.row_height(&font))
                        .max(1.0);
                    let rows = ((text_height / row_height).floor() as usize).max(4);

                    egui::ScrollArea::vertical()
                        .id_salt("notepad")
                        .auto_shrink([false, false])
                        .min_scrolled_height(text_height)
                        .max_height(text_height)
                        .max_width(width)
                        .show(ui, |ui| {
                            let response = ui.add(
                                egui::TextEdit::multiline(&mut self.notes_input)
                                    // The card is the frame; a second one drawn
                                    // inside it is just a box in a box.
                                    .frame(egui::Frame::NONE)
                                    .margin(Margin::ZERO)
                                    .hint_text(RichText::new("anything worth keeping in front of you").color(match window {
                                        Some(frame) => frame.soft(),
                                        None if label => crate::skin::LABEL_INK.gamma_multiply(0.6),
                                        None => ui.visuals().weak_text_color(),
                                    }))
                                    .text_color_opt(match window {
                                        Some(frame) => Some(frame.ink()),
                                        None => label.then_some(crate::skin::UMBER),
                                    })
                                    // The card's width, less room for the
                                    // scrollbar to sit beside the text rather
                                    // than over the ends of the lines.
                                    .desired_width(width - 10.0)
                                    .desired_rows(rows)
                                    .font(font.clone()),
                            );

                            if response.changed() {
                                // Typed or pasted tabs would be painted as
                                // missing-glyph boxes (see `utilities::detab`).
                                // Nothing inserts one any more — the field is no
                                // longer a code editor, so Tab leaves it — but
                                // a paste still can.
                                if self.notes_input.contains('\t') {
                                    self.notes_input = utilities::detab(&self.notes_input);
                                }
                                // The facade holds the draft and saves it on
                                // its own schedule (30 s), at focus loss and
                                // at shutdown (device.md §17.6).
                                if let Err(error) = self.board.set_notes_draft(self.notes_input.clone()) {
                                    self.show_error(error.message);
                                }
                            }
                            self.notes_focused = response.has_focus();
                            if response.lost_focus() {
                                self.flush_notes();
                            }
                        });
                    });
                });
            let under_card = match window {
                Some(frame) => frame.shapes(ui.painter(), card.response.rect, crate::skin::WindowIcon::Notes, "Notes", true),
                None => self.glass_under(card.response.rect, 15),
            };
            ui.painter().set(under, egui::Shape::Vec(under_card));
        });
    }

    /// The calendar, its weekday headings in the skin's title face when it
    /// has one (§14.17, §14.18); the headings are the animation's code's.
    fn show_calendar_in_skin(&mut self, ui: &mut egui::Ui) {
        let heading = match self.skin().panels {
            crate::skin::Panels::Windows(chrome) => Some((chrome.title_face, Color32::from_rgb(232, 226, 245))),
            crate::skin::Panels::Sashes(_) => return self.show_calendar_leaded(ui),
            crate::skin::Panels::Glass | crate::skin::Panels::Mat => None,
        };
        match heading {
            Some(((face, size), ink)) => {
                ui.scope(|ui| {
                    ui.style_mut().text_styles.insert(egui::TextStyle::Body, FontId::new(size, FontFamily::Name(face.into())));
                    ui.visuals_mut().override_text_color = Some(ink);
                    self.show_calendar(ui);
                });
            }
            None => self.show_calendar(ui),
        }
    }

    /// LEADLIGHT's board (§14.18): the task list, the calendar and the
    /// right light, each a sash where `leadlight::Regions` puts it.
    fn show_leaded(&mut self, ui: &mut egui::Ui) {
        use crate::skin::leadlight as lead;
        let regions = lead::Regions::of(ui.ctx().content_rect());
        ui.scope_builder(egui::UiBuilder::new().max_rect(regions.tasks), |ui| self.show_tasks_compact(ui));
        // The calendar's view is 20 wider than its sash's inside, for the
        // scroll bar, as the calendar asks (`show_calendar`).
        let inside = lead::interior(regions.calendar);
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(inside.min, pos2(inside.right() + 10.0, inside.bottom()))), |ui| {
            self.show_calendar_in_skin(ui);
        });
        // The day held, once the calendar has said which is hovered.
        let held = self.held_day(&ui.ctx().clone());
        ui.scope_builder(egui::UiBuilder::new().max_rect(lead::interior(regions.right)), |ui| self.show_right_column_leaded(ui, held));
        let images = crate::skin::images::current();
        let kit = lead::Kit::new(images.as_deref(), &lead::no_frost);
        ui.painter().extend(lead::sash_frame(&kit, regions.calendar));
        ui.painter().extend(lead::sash_frame(&kit, regions.right));
    }

    /// LEADLIGHT's calendar (§14.18): the weather frieze across its head,
    /// the weekday band, the days, and the came between them once they are
    /// all laid. The weekday headings of the animation's code keep their
    /// room, unseen; the band is painted in it.
    fn show_calendar_leaded(&mut self, ui: &mut egui::Ui) {
        use crate::skin::leadlight as lead;
        let width = 7.0 * lead::CELL[0] + 6.0 * lead::LEAD.line;
        let (frieze, _) = ui.allocate_exact_size(vec2(width, lead::FRIEZE), egui::Sense::hover());
        {
            let images = crate::skin::images::current();
            let frost = |r: Rect| self.frost_shape(r, 0);
            let kit = lead::Kit::new(images.as_deref(), &frost);
            let none = Vec::new();
            let days = [
                lead::FriezeDay { weekday: &self.next_three_weekdays.0, word: "today", slots: self.weather_data_cache.first().unwrap_or(&none) },
                lead::FriezeDay { weekday: &self.next_three_weekdays.1, word: "tomorrow", slots: self.weather_data_cache.get(1).unwrap_or(&none) },
            ];
            let broken = self.weather_is_broken_flag || self.weather_data_cache.len() < 2;
            lead::frieze(&kit, ui.painter(), frieze, &days, Some((self.date.hour() / 2) as usize), broken);
        }
        self.leaded_panes.clear();
        self.leaded_clip = None;
        ui.scope(|ui| {
            ui.style_mut().text_styles.insert(egui::TextStyle::Body, FontId::new(11.0, FontFamily::Name("della".into())));
            ui.visuals_mut().override_text_color = Some(Color32::TRANSPARENT);
            ui.visuals_mut().widgets.active.fg_stroke.color = Color32::TRANSPARENT;
            self.show_calendar(ui);
        });
        let Some(clip) = self.leaded_clip else { return };
        let images = crate::skin::images::current();
        let kit = lead::Kit::new(images.as_deref(), &lead::no_frost);
        let today = self.calendar_elements.iter().position(|cell| cell.is_today).map(|i| i % 7);
        lead::weekday_band(&kit, ui.painter(), frieze.left(), frieze.bottom(), clip.top(), today);
        let painter = ui.painter().with_clip_rect(Rect::from_min_max(pos2(clip.left() - lead::LEAD.line, clip.top() - lead::LEAD.line), clip.max));
        painter.extend(lead::grid_shapes(&kit, &self.leaded_panes));
    }

    fn show_calendar(&mut self, ui: &mut egui::Ui) {
        // card animation: begin. The owner tuned the numbers from here to the
        // end mark by hand on the PC: "I spent a literal week on just the
        // animation of the cards on the deck. Don't change any magic values,
        // nor do anything that could negatively affect the animations on
        // windows" (v2.0.1). They are v2.0.0's, and the test
        // `the_card_animation_keeps_the_owners_numbers` holds them: change
        // one, or what they do, only on the owner's word.
        #[inline]
        fn ease_out_quintic(x: f32) -> f32 {
            let t = x.clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(5)
        }

        #[inline]
        fn ease_out_square(x: f32) -> f32 {
            let t = x.clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(2)
        }

        #[inline]
        fn exponential_smooth(prev: f32, sample: f32, tau: f32, dt: f32) -> f32 {
            if dt <= 0.0 { return prev; }
            let alpha = 1.0 - (-dt / tau).exp();
            prev + (sample - prev) * alpha
        }

        /// Map smoothed velocity (px/s) -> intensity factor.
        /// tune constants to taste: v_scale controls how quickly intensity falls off,
        /// min_i and max_i control range.
        #[inline]
        fn map_velocity_to_intensity(v_px_per_s: f32) -> f32 {
            // typical: small velocities < ~200 px/s => boosted intensity,
            // large velocities > ~1500 px/s => reduced intensity.
            let v = v_px_per_s.abs();
            // normalize
            let v_scale = 100.0; // px/s where intensity is near midpoint
            let t = (v / v_scale).clamp(0.0, 4.0); // normalized (0..4)
            // non-linear mapping: high intensity at small t, low intensity at big t
            let min_i = 0.1_f32;
            let max_i = 2.5_f32;
            // Use smoothstep-like curve inverted: intensity = max_i - (smoothstep) * (max_i - min_i)
            // Smoothstep approx: s = t*t*(3 - 2*t) but we scale t to [0,1] first.
            let t1 = (t / 1.5).min(1.0); // compress into 0..1 for smoothstep
            let s = t1 * t1 * (3.0 - 2.0 * t1);
            let intensity = max_i - s * (max_i - min_i);
            intensity.clamp(min_i, max_i)
        }
        
        #[inline]
        fn exp_decay(prev: f32, target: f32, rate_per_s: f32, dt: f32) -> f32 {
            if dt <= 0.0 { return prev; }
            if rate_per_s <= 0.0 { return target; }
            let factor = (-rate_per_s * dt).exp();
            target + (prev - target) * factor
        }

        let mut visible_cells: Vec<(usize, Rect)> = Vec::new();

        let pointer_pos = ui.input(|i| i.pointer.latest_pos());

        // CONFIG
        // The cells' size and gaps are the skin's (§14.18; the owner: "If a
        // skin messes up the rectangles then I simply won't use it"); the
        // glass's are v2.0.0's (`skin::V2_GRID`).
        let crate::skin::Grid { cell: [cell_w, cell_h], gap: [spacing_x, spacing_y] } = crate::skin::current().grid;
        let cell_size = Vec2::new(cell_w, cell_h);
        let base_inner_margin = 12.0_f32;
        let max_inner_margin = 22.0_f32;
        let main_animation_decay_speed = 4.0_f32; //3.0
        let rows_total: usize = self.calendar_weeks_to_show;
        let cols_per_row: usize = 7;

        self.sync_calendar_caches();

        // Time delta - this contributes to monitor refresh rate related lag if handled improperly
        let now = ui.ctx().input(|i| i.time);
        let dt = (now - self.last_anim_time).clamp(1e-8, 0.1) as f32;
        self.last_anim_time = now;

        let total_width = (cols_per_row as f32 * cell_size.x) + ((cols_per_row - 1) as f32 * spacing_x as f32);
        let daybox_width = ((total_width) / 7.5).round();

        ui.vertical(|ui| {
            egui::Grid::new("calendarday grid")
                .min_col_width(daybox_width)
                .max_col_width(daybox_width)
                .show(ui, |ui| {
                    let day_current = self.calendar_elements.iter().position(|c| c.is_today);

                    for (i, day) in WEEK_DAYS.iter().enumerate() {
                        ui.vertical_centered(|ui| {
                            if day_current.iter().any(|x| x == &i) {
                                ui.label(RichText::new(*day).strong());
                            } else {
                                ui.label(RichText::new(*day));
                            }
                        });
                    }
                });
            ui.add_space(5.0);

            // Scroll area
            egui::ScrollArea::vertical()
                .id_salt("calendar_scrollage_row_scale")
                // Restore mouse click-drag scrolling, lost when egui 0.34+ changed the ScrollArea
                // drag default to `DragScroll::OnTouch`. `ScrollSource::ALL` == the old 0.33 default.
                .scroll_source(egui::scroll_area::ScrollSource::ALL)
                .wheel_scroll_multiplier(Vec2::new(1.0, 2.0))
                .show(ui, |ui| {
                    ui.set_min_width(total_width + 20.0);
                    ui.vertical_centered(|ui| {
                        // Geometry
                        let row_height = cell_size.y + spacing_y as f32;
                        let top_y = ui.cursor().min.y;

                        // --- measure scroll delta and update smoothed velocity ---
                        let clip = ui.clip_rect();

                        // keep a smoothed_scroll_pos in self
                        let raw_scroll = clip.min.y;

                        let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);

                        let raw_velocity = if dt > 0.0 {
                            (scroll_delta) / dt
                        } else {
                            0.0
                        }.abs();
                        self.last_raw_scroll = raw_scroll;

                        // then apply exponential smoothing to speed if desired
                        self.smoothed_scroll_velocity =
                            exponential_smooth(self.smoothed_scroll_velocity, raw_velocity, self.scroll_velocity_smoothing_tau, dt);

                        // Compute animation intensity factor
                        self.animation_intensity = map_velocity_to_intensity(self.smoothed_scroll_velocity);

                        let intensity_rate = 8.0;
                        self.smoothed_animation_intensity = exp_decay(self.smoothed_animation_intensity, self.animation_intensity, intensity_rate, dt);
                        let smoothed_intensity = self.smoothed_animation_intensity;

                        let start_row_f = ((raw_scroll - top_y) / row_height).floor() as isize;
                        let end_row_f = ((clip.max.y - top_y) / row_height).ceil() as isize - 1;
                        let start_row = start_row_f.clamp(0, (rows_total as isize) - 1) as usize;
                        let end_row = end_row_f.clamp(0, (rows_total as isize) - 1) as usize;
                       
                        let visible_lo = start_row.saturating_sub(1);
                        let visible_hi = (end_row + 1).min(rows_total - 1);
                        let base_rate = main_animation_decay_speed;
                        
                        let eps = 1e-10;
                        for row in 0..rows_total {
                            if row >= visible_lo && row <= visible_hi {
                                if (self.row_anim[row] - 1.0).abs() < eps {
                                    self.row_anim[row] = 1.0;
                                } else {
                                    let delay = (row as f32 * 0.05).min(1.0);
                                    let speed_mult = 0.85 + 0.3 * (smoothed_intensity - 1.0).clamp(-1.0, 1.0);
                                    let show_rate = base_rate * (1.0 - 0.25 * delay) * speed_mult;
                                    self.row_anim[row] = exp_decay(self.row_anim[row], 1.0, show_rate, dt).clamp(0.0, 1.0);
                                }
                            } else {
                                if self.row_anim[row] < eps {
                                    self.row_anim[row] = 0.0;
                                } else {
                                    let decay_rate = base_rate * 0.6;
                                    self.row_anim[row] = exp_decay(self.row_anim[row], 0.0, decay_rate, dt).clamp(0.0, 1.0);
                                }
                            }
                        }

                        // Skip before
                        if start_row > 0 {
                            ui.add_space(row_height * start_row as f32);
                        }

                        // Visible rows
                        for row in start_row..=end_row {
                            // anim value
                            let t_avg: f32 = ease_out_quintic(self.row_anim[row].clamp(0.0, 1.0));
                            let scale_min = 0.8;

                            let eps = 1e-10;
                            
                            let scale = if t_avg < eps {
                                scale_min
                            } else if (1.0 - t_avg) < eps {
                                1.0
                            } else {
                                scale_min + (1.0 - scale_min) * t_avg
                            };

                            // Reserve layout height
                            let row_top = ui.cursor().min.y;
                            let row_rect = Rect::from_min_size(
                                Pos2::new(ui.available_rect_before_wrap().min.x, row_top),
                                Vec2::new(ui.available_width(), row_height),
                            );

                            ui.add_space(row_height);

                            let scaled_size = row_rect.size() * scale;

                            let scaled_row_rect = row_rect.shrink2(
                                (row_rect.size() - scaled_size).max(Vec2::ZERO) * 0.5
                            );

                            // Build child UI inside scaled rect
                            let mut row_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .id_salt(row)
                                    .max_rect(scaled_row_rect)
                                    .layout(Layout::left_to_right(Align::Center)),
                            );

                            // Render all cells
                            for col in 0..cols_per_row {
                                let idx = row * cols_per_row + col;
                                if idx >= self.calendar_elements.len() {
                                    row_ui.allocate_space(cell_size);
                                    row_ui.add_space(spacing_x as f32);
                                    continue;
                                }

                                let (_, rect) = row_ui.allocate_space(cell_size);

                                let animation_level = self.row_anim[row].clamp(0.0, 1.0);
                                let t = ease_out_quintic(animation_level);
                                let color_factor = ease_out_square(animation_level);

                                let minimum_fill = 5f32;
                                let normal_fill = 60f32;

                                let fill = (minimum_fill - (-normal_fill + minimum_fill) * color_factor) as u8;

                                // The cell's frame is the skin's (§14.16); the
                                // alpha it comes in with is the animation's.
                                crate::skin::paint_cell(row_ui.painter(), rect, fill, self.hovered_calendar_cell == Some(idx), self.calendar_elements[idx].is_today);

                                let eps = 1e-11;
                                let inner_margin_f = if (t - 1.0).abs() < eps {
                                    base_inner_margin
                                } else if t < eps {
                                    max_inner_margin
                                } else {
                                    base_inner_margin + (1.0 - t) * (max_inner_margin - base_inner_margin)
                                };

                                let inner_rect = rect.shrink(inner_margin_f);
                                // card animation: end

                                // Only the part of the cell the scroll area shows
                                // takes the pointer (`shown_part`).
                                let shown = shown_part(rect, row_ui.clip_rect());
                                if let Some(shown) = shown {
                                    visible_cells.push((idx, shown));
                                    // PASSE-PARTOUT: a free day is a window onto
                                    // the photograph (§14.14).
                                    if self.skin().backdrop.windows() && self.calendar_elements[idx].item_count == 0 {
                                        self.window_cells.push((rect, row_ui.clip_rect()));
                                    }
                                }

                                let hovered = pointer_pos.is_some_and(|p| shown.is_some_and(|s| s.contains(p)));
                                if hovered {
                                    self.hovered_calendar_cell = Some(idx);
                                }

                                row_ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
                                    ui.set_min_size(inner_rect.size());
                                    let cell = &self.calendar_elements[idx];
                                    // LEADLIGHT draws its days whole (§14.18):
                                    // a jewel and its band, then cards of two
                                    // pieces in fixed slots, on the whole pane.
                                    if let crate::skin::Cards::Leaded(_) = self.skin().cards {
                                        use crate::skin::leadlight as lead;
                                        let palette = self.palette();
                                        let items = cell
                                            .preview
                                            .iter()
                                            .map(|item| lead::DayItem {
                                                name: &item.name,
                                                time: &item.time,
                                                colour: match item.subscribed {
                                                    Some([r, g, b, _]) => Color32::from_rgb(r, g, b),
                                                    None => palette[item.color_id.min(5)],
                                                },
                                                feed: item.subscribed.is_some(),
                                            })
                                            .collect();
                                        let view = lead::DayView { label: &cell.label, date: cell.date, today: self.date.date_naive(), items, count: cell.item_count, hovered };
                                        let images = crate::skin::images::current();
                                        let frost = |r: Rect| self.frost_shape(r, 0);
                                        let kit = lead::Kit::new(images.as_deref(), &frost).faded((f32::from(fill.saturating_sub(5)) / 55.0).clamp(0.0, 1.0));
                                        lead::paint_day(&kit, ui.painter(), rect, &view);
                                        return;
                                    }
                                    let preview = &cell.preview;
                                    let is_strong = cell.is_today;
                                    let day_label = &cell.label;
                                    ui.vertical(|ui| {
                                        let num = cell.item_count;
                                        if num == 0 {
                                            ui.add(calendarwidgets::DayNumber::new(day_label, is_strong));
                                            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                                                ui.add(calendarwidgets::RotatedNumberOnly::new(day_label, is_strong));
                                            });
                                        } else if num == 1 {
                                            let first = &preview[0];
                                            ui.add(calendarwidgets::DayHeader::new(day_label, &first.name, is_strong, &first.time, preview_color(&self.palette(), first)));
                                            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                                                ui.add(calendarwidgets::RotatedNumberOnly::new(day_label, is_strong));
                                            });
                                        } else if num == 2 {
                                            let first = &preview[0];
                                            ui.add(calendarwidgets::DayHeader::new(day_label, &first.name, is_strong, &first.time, preview_color(&self.palette(), first)));
                                            let second = &preview[1];
                                            ui.add(calendarwidgets::MiddleHeader::new(&second.name, Some(&second.time), preview_color(&self.palette(), second)));
                                            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                                                ui.add(calendarwidgets::RotatedNumberOnly::new(day_label, is_strong));
                                            });
                                        } else if num == 3 {
                                            let first = &preview[0];
                                            ui.add(calendarwidgets::DayHeader::new(day_label, &first.name, is_strong, &first.time, preview_color(&self.palette(), first)));
                                            let second = &preview[1];
                                            ui.add(calendarwidgets::MiddleHeader::new(&second.name, None, preview_color(&self.palette(), second)));
                                            let third = &preview[2];
                                            ui.add(calendarwidgets::BottomHeaderRotated::new(day_label, &third.name, is_strong, &third.time, Some(&second.time), preview_color(&self.palette(), third)));
                                        } else {
                                            let first = &preview[0];
                                            ui.add(calendarwidgets::DayHeader::new(day_label, &first.name, is_strong, &first.time, preview_color(&self.palette(), first)));
                                            let second = &preview[1];
                                            ui.add(calendarwidgets::MiddleHeader::new(&second.name, None, preview_color(&self.palette(), second)));
                                            let third = &preview[2];
                                            ui.add(calendarwidgets::ButtonHeaderRotated::new(day_label, &third.name, is_strong, &third.time, Some(&second.time), preview_color(&self.palette(), third)));
                                        }
                                    });
                                });

                                // A cell is about thirteen characters to a
                                // row and a day's names are not, so a long one
                                // ends in an ellipsis however well it is
                                // fitted. Hovering is the cheap way to read the
                                // rest: the calendar is meant to be read from
                                // across the room, but when you are at the
                                // machine squinting at "Quarterly financial
                                // review…", this answers what it actually says.
                                //
                                // Registered *after* the cards so it wins the
                                // hit test against them — egui tests the most
                                // recently added widget first — and senses only
                                // hover, so the day click still belongs to the
                                // calendar's own press/drag handling.
                                if hovered && !self.any_modal_open() {
                                    let date = self.calendar_elements[idx].date;
                                    // The trial layouts' day list shows this
                                    // day whole, in a place of its own (A, B;
                                    // §14.7), so they have no tip.
                                    self.hovered_day = Some(date);
                                    // Built from the live set, not from the
                                    // cell's three-item preview: the tip exists
                                    // precisely to say what the cell had no room
                                    // for, and capping it at what the cell shows
                                    // would have it answer its own question with
                                    // "the same three, again".
                                    //
                                    // Everything the day holds, as the day list
                                    // has it (`daydock`): the feeds' events and
                                    // the planned blocks too. It listed only the
                                    // board's items due that day, so a day of
                                    // calendar events read as one line (the
                                    // owner, v2.0.1: "that popup only contains
                                    // one thing"). One build of one hovered day
                                    // costs nothing.
                                    let (lines, hidden) = if self.layout() == crate::initialization::TrialLayout::Current {
                                        let day = crate::daydock::build(
                                            &self.board.items,
                                            self.board.overlay(),
                                            self.board.subscriptions(),
                                            &self.feed_filters,
                                            date,
                                            self.date,
                                        );
                                        let all: Vec<(String, String)> = day
                                            .all_day
                                            .iter()
                                            .map(|(name, _)| (String::new(), format!("◇ {name}")))
                                            .chain(day.rows.iter().map(|row| {
                                                let time = if row.continued {
                                                    format!("–{}", planner::format_minutes(row.end.unwrap_or(0)))
                                                } else {
                                                    planner::format_minutes(row.start)
                                                };
                                                (time, row.name.clone())
                                            }))
                                            .collect();
                                        let lines: Vec<(String, String)> = all.iter().take(CELL_TIP_MAX_ROWS).cloned().collect();
                                        let hidden = all.len().saturating_sub(lines.len());
                                        (lines, hidden)
                                    } else {
                                        (Vec::new(), 0)
                                    };
                                    if !lines.is_empty() {
                                        let tip = row_ui.interact(
                                            rect,
                                            egui::Id::new(("calendar_cell_tip", idx)),
                                            egui::Sense::hover(),
                                        );
                                        tip.on_hover_ui(|ui| {
                                            for (time, name) in &lines {
                                                ui.horizontal(|ui| {
                                                    if !time.is_empty() {
                                                        ui.label(
                                                            RichText::new(time)
                                                                .font(FontId::new(
                                                                    CELL_TIP_SIZE,
                                                                    FontFamily::Name("space".into()),
                                                                ))
                                                                .color(Color32::from_white_alpha(150)),
                                                        );
                                                    }
                                                    ui.label(RichText::new(name).size(CELL_TIP_SIZE));
                                                });
                                            }
                                            // Only past the tip's own ceiling,
                                            // which a personal calendar will
                                            // essentially never reach — but
                                            // leaving the rest unaccounted for
                                            // is the same silence the ellipsis
                                            // was added to break.
                                            if hidden > 0 {
                                                ui.label(
                                                    RichText::new(format!("+{hidden} more"))
                                                        .size(CELL_TIP_SIZE)
                                                        .color(Color32::from_white_alpha(130)),
                                                );
                                            }
                                        });
                                    }
                                }

                                if !self.planner_flag {
                                    if hovered {
                                        self.hovered_calendar_cell = Some(idx);
                                    } else if self.hovered_calendar_cell == Some(idx) && !hovered {
                                        self.hovered_calendar_cell = None;
                                    }
                                }
                                // LEADLIGHT's came is drawn once all its days are laid (§14.18).
                                if let crate::skin::Cells::Leaded(_) = self.skin().cells {
                                    self.leaded_panes.push(crate::skin::leadlight::PaneAt {
                                        rect,
                                        date: self.calendar_elements[idx].date,
                                        fade: (f32::from(fill.saturating_sub(5)) / 55.0).clamp(0.0, 1.0),
                                        today: self.calendar_elements[idx].is_today,
                                        hovered: hovered && !self.planner_flag,
                                        last_column: col + 1 == cols_per_row,
                                    });
                                    self.leaded_clip = Some(row_ui.clip_rect());
                                }

                                row_ui.add_space(spacing_x as f32);
                            } // cols

                            // LEADLIGHT marks the month's edge in came instead (§14.18).
                            let month_label = !matches!(self.skin().cells, crate::skin::Cells::Leaded(_));
                            if let Some(Some((this, next))) = self.row_contains_month_switch.get(row).filter(|_| month_label) {
                                row_ui.vertical(|ui| {
                                    let font_id = FontId {
                                        size: 12.0,
                                        family: FontFamily::Name("space".into()),
                                    };

                                    let font_color = Color32::from_rgba_unmultiplied(211, 215, 211, 210);

                                    ui.label(RichText::new(this).font(font_id.clone()).color(font_color));
                                    ui.label(RichText::new("↓").font(font_id.clone()).color(font_color));
                                    ui.label(RichText::new(next).font(font_id).color(font_color));
                                });
                            }
                        } // rows

                        // After visible rows
                        if end_row + 1 < rows_total {
                            let rows_after = rows_total - (end_row + 1);
                            ui.add_space(row_height * rows_after as f32);
                        }
                        // The cells' area, the gaps between them included (the
                        // day list holds its day across them, A and B).
                        self.days_area = visible_cells.iter().map(|(_, shown)| *shown).reduce(|a, b| a.union(b));

                        const DRAG_THRESHOLD_POINTS: f32 = 6.0;

                        if !self.any_modal_open() {
                            // Inspect input events in place rather than cloning the
                            // whole event vector every frame (B5). The closure only
                            // mutates `self` fields and reads `visible_cells`; it must
                            // not call back into `ctx`/`ui` input (would re-lock).
                            ui.ctx().input(|i| {
                                for ev in &i.events {
                                    match ev {
                                        Event::PointerButton { pos, button, pressed, .. } => {
                                            if *button == PointerButton::Primary {
                                                if *pressed {
                                                    if let Some((idx, _)) = visible_cells.iter().find(|(_, r)| r.contains(*pos)) {
                                                        self.press_origin = Some(PressState {
                                                            idx: *idx,
                                                            press_pos: *pos,
                                                            cancelled: false,
                                                        });
                                                        #[cfg(debug_assertions)] {
                                                            println!("press_origin at {}", idx);
                                                        }
                                                    } else {
                                                        self.press_origin = None;
                                                    }
                                                } else {
                                                    if let Some(press) = self.press_origin.take() {
                                                        let release_idx_opt = visible_cells.iter().find(|(_, r)| r.contains(*pos)).map(|(i, _)| *i);

                                                        let dist = press.press_pos.distance(*pos);
                                                        let moved = dist > DRAG_THRESHOLD_POINTS;

                                                        if !press.cancelled && !moved {
                                                            if let Some(release_idx) = release_idx_opt {
                                                                // Tapping a day opens the planner on it.
                                                                // A popup used to sit here listing the
                                                                // day with a "Plan day" button on the
                                                                // bottom; the planner answers the same
                                                                // question with a timeline instead of a
                                                                // list, so the tap goes straight there.
                                                                if release_idx == press.idx {
                                                                    if let Some(date) = self.calendar_elements.get(release_idx).map(|cell| cell.date) {
                                                                        self.open_planner(date);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        Event::PointerMoved(pos) => if let Some(press) = &mut self.press_origin {
                                            let dist = press.press_pos.distance(*pos);
                                            if dist > DRAG_THRESHOLD_POINTS {
                                                press.cancelled = true;
                                            }
                                        },
                                        Event::MouseWheel { .. } => {
                                            if let Some(press) = &mut self.press_origin {
                                                press.cancelled = true;
                                            }
                                        },
                                        _ => (),
                                    }
                                }
                            });
                        }
                        ui.add_space(2.0);
                    });
                });
        });
    }

    /* ─────────────────────────── Changing the board ─────────────────────────── */

    /// Every change to the data goes through here: the board carries the
    /// command out and saves, the calendar and task list are rebuilt so they
    /// agree with it a frame later, and the planner's
    /// ghosts follow the archive when the archive moved. Nothing in the UI
    /// changes an item any other way — which is what lets the same command be
    /// sent to a server instead, or queued while one is unreachable.
    fn apply(&mut self, command: board::Command) -> Result<board::Reply, board::BoardError> {
        self.apply_with(command, false)
    }

    /// `apply` for a create the screen follows with the name the user is
    /// about to type (`Device::submit_named`); the naming editor releases
    /// the hold when it closes.
    fn apply_named(&mut self, command: board::Command) -> Result<board::Reply, board::BoardError> {
        self.apply_with(command, true)
    }

    fn apply_with(&mut self, command: board::Command, named: bool) -> Result<board::Reply, board::BoardError> {
        let touches_calendars = command.touches_calendars();
        let result = if named { self.board.apply_named(command) } else { self.board.apply(command) };
        self.after_board_change(touches_calendars);
        result
    }

    /// The mirror moved (a change made here, or one the facade published):
    /// the calendar and task list are rebuilt so they agree with it, the
    /// planner's ghosts follow the archive, the calendars
    /// service hears of a changed list, and the palette, the home place and
    /// the notepad follow the board.
    fn after_board_change(&mut self, touches_calendars: bool) {
        let changed = self.board.take_changes();
        if !changed.board {
            return;
        }
        self.summarize_calendar();
        if changed.archive {
            self.rebuild_planner_ghosts();
        }
        // A calendar added, removed or switched back on is fetched at once by
        // the device runtime's calendars thread, which follows the board
        // itself (`device.md` §13.1.1; desktop decision D5).
        let _ = touches_calendars;
        if let Some(palette) = self.board.palette() {
            self.active_colorscheme = palette.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
        }
        if !self.notes_focused {
            self.notes_input = self.board.notes_text();
        }
    }

    /// Whatever the facade published since the last look (its waker pokes the
    /// event loop, as the weather and calendar threads do).
    fn follow_device(&mut self) {
        self.after_board_change(false);
    }

    /// The notepad lost focus: the draft is saved now (`device.md` §17.6).
    fn flush_notes(&mut self) {
        if let Err(error) = self.board.flush_notes_draft() {
            self.show_error(error.message);
        }
        self.after_board_change(false);
    }

    /// Take in the overlay the device runtime published, if it moved
    /// (`device.md` §13.1.3; desktop decision D5): the mirror adopts it in
    /// `Deck::refresh`, and the device adopts a feed's own name itself, once,
    /// on the desk that added it (DEV-ICS-008).
    ///
    /// Polled here rather than beside the weather in the frame because
    /// `take_background_changes` also runs from `App::user_event`: a fetch that
    /// lands while the window is minimized or asleep is then taken in at once
    /// instead of waiting for a redraw.
    fn adopt_calendar_overlay(&mut self) {
        if self.board.take_overlay_change() {
            self.summarize_calendar();
        }
    }

    /// `apply`, with a failure shown in the error window. The reply when it
    /// worked.
    fn apply_or_report(&mut self, command: board::Command) -> Option<board::Reply> {
        match self.apply(command) {
            Ok(reply) => Some(reply),
            Err(error) => {
                self.show_error(error.message);
                None
            }
        }
    }

    /// A task or event as the New Task / New Event dialogs make one. Returns
    /// the new item's id.
    fn add_active_thing(&mut self, name: String, deadline: Option<DateTime<Local>>, importance: Option<u8>, is_event: bool, time_importance: Option<u8>) -> Option<u64> {
        self.apply_or_report(board::Command::Add { name, deadline, importance, is_event, time_importance })
            .and_then(|reply| reply.id)
    }

    /// Drop an item from the live set without recording anything.
    ///
    /// Deliberately *not* what the delete button does — that is
    /// `retire_active_thing`, which files the item as `Dropped`. This is for
    /// the one case where there is nothing worth recording: Escape on a block
    /// you have just dragged out and not yet named. It is seconds old, the only
    /// thing in it is the slot an accident gave it, and filing "untitled,
    /// dropped a moment after it was written down" in the ledger would be
    /// noise, not history. See `discard_planner_naming`.
    fn forget_active_thing(&mut self, id: u64) {
        // A silent undo stays silent when there is nothing left to undo: the
        // block was already removed from the phone, or a server board arrived
        // without it.
        if let Err(error) = self.apply(board::Command::Forget { id })
            && error.status != 410
        {
            self.show_error(error.message);
        }
        // A removed item must not stay selected on the planner.
        if self.planner_selection == Some(id) {
            self.planner_selection = None;
            self.planner_selected_session = None;
        }
    }

    /// Seed for the task list's tie-break jitter: **today's date**.
    ///
    /// Derived rather than stored, so there is no question of when to bump it.
    /// It was a counter bumped once per `summarize_calendar` — and
    /// `summarize_calendar` runs after every mutation, so booking a block,
    /// dragging a card or nudging a deadline reshuffled the whole task list
    /// under the user while they worked. The counter was itself a fix for a
    /// clock-keyed seed that reshuffled once a second; both had the same fault,
    /// which is that they answered "how often should this move" with "whenever
    /// something happens" rather than by asking what the jitter is *for*.
    ///
    /// What it is for is keeping a task that is perpetually fourth from being
    /// permanently ignored (§14.4). That is a fairness argument, and its
    /// natural period is a day, not a keystroke. So the list is fixed for as
    /// long as you are looking at it and turns over at midnight — which is also
    /// exactly what a calendar on a wall does.
    fn shuffle_seed(&self) -> u64 {
        self.date.date_naive().num_days_from_ce() as u64
    }

    pub fn summarize_calendar(&mut self) {
        // 1) Sort and separate active things
        let (mut events, tasks): (Vec<_>, Vec<_>) = self.board.items_mut()
            .drain(..)
            .partition(|a| a.is_event);

        // Sort events by deadline. Events are expected to always carry a deadline,
        // but a hand-edited / corrupted save could violate that. Sorting on the
        // `Option` (which orders `None` first) keeps this panic-free; the per-day
        // filtering below never places a deadline-less event on the grid, and such
        // items are still retained in `board.items` rather than dropped.
        // Ties by id, then by the first session: the mirror is a copy, so
        // this is the UI's own display order (CORE-READ-006).
        events.sort_by_key(|e| (e.deadline, e.id, e.sessions.first().map(|s| s.start)));

        // Sort tasks by importance score, highest first. The score is evaluated
        // exactly once per task here — capturing the intended per-rebuild random
        // shuffle a single time, which also keeps the comparator consistent — and
        // the resulting `f32` is compared directly. The old code cast the score to
        // `u16`, which saturated everything above 65535 (the high-importance
        // exponential curves and the 1e9 event/broken scores) to the same value
        // and flattened their ordering.
        let now = self.date;
        let mut scored_tasks: Vec<(f32, Active)> = tasks
            .into_iter()
            .map(|t| (t.importance_score(now, self.shuffle_seed()), t))
            .collect();
        scored_tasks.sort_by(|(a, _), (b, _)| {
            b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal)
        });
        let tasks: Vec<Active> = scored_tasks.into_iter().map(|(_, t)| t).collect();

        let deadline_tasks: Vec<Active> = tasks.iter().filter(|task| task.deadline.is_some()).cloned().collect();

        // 2) Bucket dated items by day once, so each calendar cell is an O(1) map
        // lookup instead of a linear scan over every event/task (the old
        // O(days × items) rebuild). Build the buckets before moving the vecs into
        // board.items; iterating the already-sorted vecs keeps each bucket in
        // order — events by deadline, tasks by importance score (which the "take
        // 3" preview selection below relies on).
        let events_by_date = tasks::bucket_by_deadline_day(&events);
        let tasks_by_date = tasks::bucket_by_deadline_day(&deadline_tasks);

        // 3) Rebuild board.items sorted (if you need to keep the order)
        let items = self.board.items_mut();
        items.clear();
        items.extend(events.iter().cloned());
        items.extend(tasks);

        // 4) Determine the starting Monday
        let today = self.date;
        let monday = today
            .date_naive()
            .week(Weekday::Mon)
            .first_day();

        // What the subscribed calendars put on each day (§23), gathered once
        // rather than looked up per cell: the grid is up to ten years of them.
        let subscribed_by_day = subscribed_previews(self.board.overlay(), self.board.subscriptions(), &self.feed_filters);

        let mut calendar = Vec::new();

        let mut last_days_vec: Vec<Option<(String, String)>> = vec![];

        let empty: Vec<&Active> = Vec::new();

        // 5) Iterate n weeks x 7 days
        for week in 0..self.calendar_weeks_to_show {
            let mut contains_first_day_of_month = None;
            for day in 0..7 {
                let current = monday + Duration::days((week * 7 + day) as i64);

                if current.day() == 1 {
                    let prev_month = current - Duration::days(2);
                    contains_first_day_of_month = Some((prev_month.month().to_string(), current.month().to_string()));
                }

                let is_current_day: bool = current == self.date.date_naive();

                // O(1) lookups for this date's items (already ordered per bucket).
                let day_events = events_by_date.get(&current).unwrap_or(&empty);
                let day_tasks = tasks_by_date.get(&current).unwrap_or(&empty);

                // 6) Pick up to 3: events first, then tasks
                let mut chosen: Vec<&Active> = Vec::new();
                for e in day_events.iter().take(3) {
                    chosen.push(e);
                }
                if chosen.len() < 3 {
                    for t in day_tasks.iter().take(3 - chosen.len()) {
                        chosen.push(t);
                    }
                }

                // 7) Sort chosen by exact deadline time. Every item here came from
                // `day_events`/`day_tasks`, which only retain dated items, so the
                // deadline is present; format defensively regardless.
                chosen.sort_by_key(|a| a.deadline);

                let mut preview: Vec<PreviewItem> = chosen
                    .into_iter()
                    .map(|a| PreviewItem {
                        name: a.name.clone(),
                        time: a.deadline
                            .map(|d| d.format("%H:%M").to_string())
                            .unwrap_or_default(),
                        color_id: a.calendar_item_color(),
                        subscribed: None,
                    })
                    .collect();

                // Then the subscribed calendars, in whatever room is left
                // (§23). After the board's own things and never instead of
                // them: a lecture is worth knowing about, and a task is worth
                // doing. Marked with a glyph and drawn in the calendar's own
                // colour, so a cell never claims somebody else's event is
                // yours to tick off.
                let subscribed_today = subscribed_by_day.get(&current).map(Vec::as_slice).unwrap_or(&[]);
                let room = 3usize.saturating_sub(preview.len());
                preview.extend(subscribed_today.iter().take(room).cloned());

                // 8) The cell's layout is chosen by how many items land on the
                // day, so the count is all that is needed here. This used to
                // build a second, fully-cloned copy of every dated item for the
                // day popup to list; the planner that replaced the popup reads
                // `board.items` directly, so the clones are gone.
                // Counts what the cell may draw, subscribed calendars
                // included: the count is what picks the cell's layout, so a
                // preview with three things in it must not be told there is
                // one.
                let item_count = day_events.len() + day_tasks.len() + subscribed_today.len();

                calendar.push(DayCell {
                    preview,
                    item_count,
                    is_today: is_current_day,
                    date: current,
                    label: current.day().to_string(),
                });
            }
            last_days_vec.push(contains_first_day_of_month);
        }

        self.row_contains_month_switch = last_days_vec;

        self.calendar_elements = calendar;
        self.refilter_tasks();
    }

    /* ─────────────────────────── Day planner ─────────────────────────── */

    /// Open the planner on `day`, scrolled to something useful: the current hour
    /// when planning today, the start of the working day otherwise.
    fn open_planner(&mut self, day: NaiveDate) {
        self.planner_flag = true;
        self.planner_day = day;
        self.planner_selection = None;
        self.planner_selected_session = None;
        self.planner_due_edit = None;
        self.planner_drag = None;
        self.commit_planner_naming();
        self.planner_scroll_to_hour = Some(self.planner_default_scroll_hour());
        // The first thing that reads the archive on most launches: opening a
        // day asks what that day was spent on.
        self.rebuild_planner_ghosts();
    }

    /// Hour to bring into view when the day changes.
    ///
    /// Today opens an hour before now, so what's next is on screen with a little
    /// context above it — on today, "what happens next" beats "what the day
    /// starts with". Any other day opens at the start of its own contents
    /// instead, falling back to the working day when it is empty: a day whose
    /// first event is at 06:00 should not open below it.
    fn planner_default_scroll_hour(&self) -> f32 {
        if self.planner_day == self.date.date_naive() {
            return (self.date.hour() as f32 - 1.0).max(0.0);
        }

        let earliest = self
            .planner_entries()
            .iter()
            .map(|entry| entry.placement.start())
            .min();

        match earliest {
            Some(minutes) => PLANNER_DEFAULT_SCROLL_HOUR.min((minutes as f32 / 60.0 - 1.0).max(0.0)),
            None => PLANNER_DEFAULT_SCROLL_HOUR,
        }
    }

    fn planner_go_to_day(&mut self, day: NaiveDate) {
        self.planner_day = day;
        self.planner_selection = None;
        self.planner_selected_session = None;
        self.planner_due_edit = None;
        self.planner_drag = None;
        // Leaving the day keeps the title, like clicking away from the field.
        // Only Escape throws an edit away.
        self.commit_planner_naming();
        self.planner_scroll_to_hour = Some(self.planner_default_scroll_hour());
        self.rebuild_planner_ghosts();
    }

    fn close_planner(&mut self) {
        // Committing first means a half-typed title isn't silently thrown away
        // by closing the window.
        self.commit_planner_naming();
        self.planner_flag = false;
        self.planner_drag = None;
        self.planner_selection = None;
        self.planner_selected_session = None;
        self.planner_due_edit = None;
        self.planner_ghosts.clear();
    }

    /// The items that appear on `planner_day`'s timeline, in a stable order.
    ///
    /// One item can produce several entries on one day — a session per block it
    /// has here, plus its due marker if it is owed here. Each entry remembers
    /// which session it is, so a gesture on a block edits that block and no
    /// other.
    fn planner_entries(&self) -> Vec<PlannerEntry> {
        let mut entries: Vec<PlannerEntry> = Vec::new();
        for item in &self.board.items {
            for placed in planner::placements_for(item, self.planner_day) {
                entries.push(PlannerEntry {
                    id: item.id,
                    session: placed.session,
                    name: item.name.clone(),
                    color_id: item.calendar_item_color(),
                    routine: item.is_routine(),
                    placement: placed.placement,
                    continued: placed.continued,
                    continues: placed.continues,
                    span: item.is_event.then_some(()).and_then(|()| {
                        let at = item.deadline?;
                        Some((at.hour() as i32 * 60 + at.minute() as i32, item.duration_minutes?))
                    }),
                });
            }
        }
        // Stable, time-ordered: the lane packer sorts its own copy, but a stable
        // input order keeps egui widget ids from shuffling between frames.
        entries.sort_by_key(|e| (e.placement.start(), e.id, e.session));
        entries
    }

    /// Tasks still wanting time on a timeline — the planner's tray.
    ///
    /// A task belongs here while it has no sessions, or while its estimate is
    /// not yet covered by the sessions it has: a two-hour task with one hour
    /// booked is still half a card, and dragging it out again plans the rest
    /// (`planner::drop_length_for`).
    ///
    /// Ordered by the same score as the main task list, so the most pressing
    /// thing to schedule is at the top of its group, and split into `(due by
    /// this day, everything else)` by `planner::backlog_group`. The split is
    /// the point of the tray: "owed today and not yet planned" is the one list
    /// a day planner should lead with.
    fn planner_backlog_items(&self) -> (Vec<BacklogCard>, Vec<BacklogCard>) {
        let now = crate::clock::now();
        let mut items: Vec<(f32, &Active)> = self
            .board.items
            .iter()
            .filter(|item| item.wants_planning())
            .map(|item| (item.importance_score(now, self.shuffle_seed()), item))
            .collect();
        items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut due = Vec::new();
        let mut later = Vec::new();
        for (_, item) in items {
            let card = BacklogCard {
                id: item.id,
                name: item.name.clone(),
                color_id: item.calendar_item_color(),
                deadline: item.deadline,
                duration: item.duration_minutes,
                planned: item.planned_minutes(),
                hosts_name_editor: self.planner_naming == Some(item.id)
                    && !planner::appears_on(item, self.planner_day),
            };
            match planner::backlog_group(item.deadline, self.planner_day) {
                planner::BacklogGroup::Due => due.push(card),
                planner::BacklogGroup::Later => later.push(card),
            }
        }
        (due, later)
    }

    /// Move or resize one existing block on the planner's current day: session
    /// `session` of task `id`, or the event's block when `session` is `None`.
    ///
    /// An event *is* its time, so its block moves its deadline. A task's
    /// deadline is when it is **due**, which planning must never touch — the
    /// gesture edits the addressed session and nothing else.
    fn plan_item(&mut self, id: u64, session: Option<usize>, start_minutes: i32, minutes: u32) {
        let day = self.planner_day;
        self.apply_or_report(board::Command::MoveBlock { id, session, day, start: start_minutes, minutes });
    }

    /// Minutes of `day`'s booked work already behind the now-line — the
    /// masthead's "behind" figure. Zero on any day but today, which has no now.
    fn planner_behind_minutes(&self, day: NaiveDate) -> i32 {
        self.board.behind_minutes(day, crate::clock::now())
    }

    /// Slide `day`'s remaining work past now, in order, around events and
    /// routines — the first move of §20.3. Returns how many blocks moved.
    /// Only today has a now to slide past; any other day is left alone.
    fn reflow_day(&mut self, day: NaiveDate) -> usize {
        // With this desk's own now, so a copy queued for a server slides the
        // day the way it slid here, however much later it is replayed.
        let from = planner::now_marker(day, crate::clock::now());
        self.apply_or_report(board::Command::Reflow { day, from })
            .and_then(|reply| reply.moved)
            .unwrap_or(0)
    }

    /// Add a fresh session to a task, dropped from the tray or the footer's
    /// ＋ block button. The deadline and the estimate are untouched: this books
    /// more time, it doesn't re-describe the task. The new block is selected,
    /// ready to be dragged where it belongs.
    fn add_session(&mut self, id: u64, start_minutes: i32, minutes: u32) {
        let day = self.planner_day;
        if let Some(index) = self
            .apply_or_report(board::Command::AddBlock { id, day, start: start_minutes, minutes: Some(minutes) })
            .and_then(|reply| reply.session)
        {
            self.planner_selected_session = Some(index);
        }
    }

    /// Remove one session from a task — the block-level undo of `add_session`.
    /// Cheap and unconfirmed: the task, its deadline and its estimate all stay,
    /// and the freed time goes back onto the card in the tray.
    fn remove_session(&mut self, id: u64, session: usize) {
        self.apply_or_report(board::Command::RemoveBlock { id, session });
        // Only the selection that pointed at this task's blocks is stale. The
        // phone can remove a block of a task the desktop isn't looking at, and
        // that should not disturb whatever the desktop *is* looking at.
        if self.planner_selection == Some(id) {
            self.planner_selected_session = None;
        }
    }

    /// Set or clear a task's deadline from the footer's due editor.
    ///
    /// This is the verb whose absence forced deadlines to be *created* — as
    /// their own items, on the right day, through a mode switch — rather than
    /// simply attached to the task they describe. A dated task is scored by
    /// severity, so setting a first deadline also seeds a middling importance
    /// for the footer to adjust (`Board::apply`).
    fn set_item_deadline(&mut self, id: u64, deadline: Option<DateTime<Local>>) {
        self.apply_or_report(board::Command::SetDeadline { id, deadline });
    }

    /// Return a task to the tray whole, dropping every session but keeping the
    /// task itself, its deadline, and its estimate. Only tasks can be unplanned
    /// — an event with no time isn't an event, so its block offers delete
    /// instead.
    fn unplan_item(&mut self, id: u64) {
        self.apply_or_report(board::Command::Unplan { id });
        if self.planner_selection == Some(id) {
            self.planner_selection = None;
            self.planner_selected_session = None;
        }
    }

    /// Create an item directly on the timeline and put its title into edit mode,
    /// so putting something on a day is one gesture and a few keystrokes rather
    /// than a trip through a modal's five date combo boxes.
    ///
    /// `kind` decides which time field the gesture fills, which is the whole
    /// due-versus-planned distinction: a task gets its first session and no due
    /// date of its own — the footer's due editor adds one when there is one to
    /// add — while an event *is* its time, so the slot is its deadline.
    fn create_planned_item(&mut self, start_minutes: i32, minutes: u32, kind: planner::CreateKind) {
        let day = self.planner_day;
        let command = board::Command::Create {
            kind: board::Kind::from_create_kind(kind),
            name: String::new(),
            day,
            start: start_minutes,
            minutes,
        };
        let created = match self.apply_named(command) {
            Ok(reply) => reply.id,
            Err(error) => {
                self.show_error(error.message);
                None
            }
        };
        let Some(id) = created else {
            self.board.release_hold();
            return;
        };

        let is_event = kind == planner::CreateKind::Event;
        let is_routine = kind == planner::CreateKind::Routine;
        self.planner_selection = Some(id);
        self.planner_selected_session = (!is_event && !is_routine).then_some(0);
        self.begin_planner_naming(id, true);
        // The board gave it a placeholder name; the editor starts empty so the
        // first keystroke is the name, not a correction.
        self.planner_name_input.clear();
    }

    /* ─────────────────────────── Background changes ─────────────────────────── */

    /// Take in whatever arrived since the last call: what the facade
    /// published and a freshly fetched calendars overlay.
    ///
    /// Called from `App::user_event` (the fetch threads and the facade poke the
    /// event loop, so this runs even while the window is minimized or asleep)
    /// and again at the top of each frame.
    pub fn take_background_changes(&mut self) {
        self.follow_device();
        self.adopt_calendar_overlay();
    }

    /// The calendars somebody else keeps (§23).
    ///
    /// Read-only everywhere they are drawn, so this is the only place they can
    /// be changed at all — and every change here is a `Command`, so a server
    /// and every other client hear about it like any other edit.
    fn settings_calendars(&mut self, ui: &mut Ui) {
        settings_section(ui, "CALENDARS", "settings_calendars", |ui| {
            let subscribed = self.board.subscriptions().to_vec();

            for subscription in &subscribed {
                let mut color = Color32::from_rgba_unmultiplied(
                    subscription.color[0],
                    subscription.color[1],
                    subscription.color[2],
                    255,
                );
                settings_row(ui, "", |ui| {
                    let mut enabled = subscription.enabled;
                    if ui.checkbox(&mut enabled, "").changed() {
                        self.apply_or_report(board::Command::SetSubscriptionEnabled {
                            id: subscription.id,
                            enabled,
                        });
                    }
                    // The colour says which calendar, not how urgent, so it is
                    // picked straight rather than off the scheme.
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        self.apply_or_report(board::Command::SetSubscriptionColor {
                            id: subscription.id,
                            color: [color.r(), color.g(), color.b(), 255],
                        });
                    }
                    let mut name = subscription.name.clone();
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut name).desired_width(SETTINGS_CONTROL_WIDTH * 0.7),
                    );
                    if field.changed() {
                        // Held only while typing; the command goes on blur, so
                        // one rename is one command rather than one per key.
                        self.calendar_name_input = name.clone();
                    }
                    if field.lost_focus() && !self.calendar_name_input.trim().is_empty() {
                        let name = std::mem::take(&mut self.calendar_name_input);
                        self.apply_or_report(board::Command::RenameSubscription { id: subscription.id, name });
                    }
                    if settings_button(ui, "Remove").clicked() {
                        self.apply_or_report(board::Command::RemoveSubscription { id: subscription.id });
                    }
                });
                settings_row(ui, "", |ui| settings_note(ui, self.calendar_status_line(subscription.id)));
                self.settings_feed_filter(ui, subscription.id);
            }

            if subscribed.is_empty() {
                settings_row(ui, "", |ui| settings_note(ui, "nothing subscribed to yet"));
            }

            if subscribed.len() < subscriptions::SUBSCRIPTIONS_MAX {
                settings_row(ui, "Add", |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.calendar_url_input)
                            .hint_text("https://…/basic.ics")
                            .desired_width(SETTINGS_CONTROL_WIDTH * 1.4),
                    );
                    if settings_button(ui, "Subscribe").clicked() {
                        let url = std::mem::take(&mut self.calendar_url_input);
                        let name = String::new();
                        match self.apply(board::Command::AddSubscription { name, url: url.clone(), color: None }) {
                            Ok(_) => self.calendar_add_error = None,
                            Err(error) => {
                                // Kept in the field so it can be corrected
                                // rather than retyped.
                                self.calendar_url_input = url;
                                self.calendar_add_error = Some(error.message);
                            }
                        }
                    }
                });
                if let Some(problem) = self.calendar_add_error.clone() {
                    settings_row(ui, "", |ui| settings_note(ui, problem));
                }
                settings_row(ui, "", |ui| {
                    settings_note(
                        ui,
                        "a secret https link from Google, Apple or a work calendar.\nRead-only: these are drawn beside your day, never edited here.",
                    );
                });
            }

        });
    }

    /// What one subscription's last fetch came to, in a line.
    /// What this desktop hides of calendar `id` (v2.0.1): its series, the
    /// titles it repeats, each with a box to hide it; and the titles holding a
    /// piece of text. Saved in this desktop's `feed-filters.json` at once, and
    /// the month view made again.
    fn settings_feed_filter(&mut self, ui: &mut Ui, id: u64) {
        let mut changed = false;
        let mut series = crate::subscriptions::recurring_titles(self.board.overlay(), id, FEED_SERIES_OFFERED);
        // A series hidden earlier stays in the list to be shown again, even
        // when the feed no longer repeats it as often.
        for title in self.feed_filters.feeds.get(&id).map(|f| f.titles.clone()).unwrap_or_default() {
            if !series.iter().any(|(t, _)| t.to_lowercase() == title.to_lowercase()) {
                series.push((title, 0));
            }
        }
        if !series.is_empty() {
            settings_row(ui, "", |ui| {
                ui.horizontal_wrapped(|ui| {
                    settings_note(ui, "Hide series:");
                    for (title, days) in &series {
                        let mut hidden = self.feed_filters.series_hidden(id, title);
                        let text = if *days > 0 { format!("{title} ({days})") } else { title.clone() };
                        if ui.checkbox(&mut hidden, RichText::new(text).size(SETTINGS_FINE_SIZE)).changed() {
                            self.feed_filters.set_series(id, title, hidden);
                            changed = true;
                        }
                    }
                });
            });
        }
        settings_row(ui, "", |ui| {
            let input = self.feed_filter_inputs.entry(id).or_default();
            let field = ui.add(
                egui::TextEdit::singleline(input).hint_text("hide titles holding…").desired_width(SETTINGS_CONTROL_WIDTH * 0.7),
            );
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if settings_button(ui, "Hide").clicked() || enter {
                let text = std::mem::take(input);
                changed |= self.feed_filters.add_containing(id, &text);
            }
            for text in self.feed_filters.feeds.get(&id).map(|f| f.containing.clone()).unwrap_or_default() {
                if ui.button(RichText::new(format!("{text}  ✕")).size(SETTINGS_FINE_SIZE)).on_hover_text("Show these again").clicked() {
                    self.feed_filters.remove_containing(id, &text);
                    changed = true;
                }
            }
        });
        if changed {
            self.feed_filters.keep_only(self.board.subscriptions());
            if let Err(e) = crate::subscriptions::save_feed_filters(&self.feed_filters, &self.dirs.data) {
                self.show_error(format!("Could not save what this desktop hides of the calendars:\n{e}"));
            }
            self.summarize_calendar();
        }
    }

    fn calendar_status_line(&self, id: u64) -> String {
        match self.board.overlay().status_for(id) {
            None => "not read yet".to_string(),
            Some(status) => {
                let at = status.at.format("%H:%M");
                match &status.outcome {
                    subscriptions::FetchOutcome::Ok { events, problems, .. } if problems.is_empty() => {
                        format!("{events} events, read at {at}")
                    }
                    subscriptions::FetchOutcome::Ok { events, problems, .. } => {
                        format!("{events} events, read at {at} — {}", problems.join("; "))
                    }
                    subscriptions::FetchOutcome::Failed { why } => format!("could not read at {at}: {why}"),
                }
            }
        }
    }

    /* ───────────────────────── Settings → SYNC ───────────────────────── */

    /// The results the SYNC section's worker threads sent back (each woke the
    /// event loop), taken in once per frame.
    fn take_sync_results(&mut self) {
        for done in self.sync_flows.take() {
            self.sync_ui.busy = None;
            match done {
                deck_sync::Done::CreateBegun(Ok(flow)) => {
                    // The create secret is not needed again: cleared now.
                    self.sync_ui.create_secret = zeroize::Zeroizing::new(String::new());
                    self.sync_ui.sheet_typed = zeroize::Zeroizing::new(String::new());
                    self.sync_ui.sheet_checked = false;
                    self.sync_ui.flow = Some(flow);
                }
                deck_sync::Done::CreateBegun(Err(e)) => {
                    self.sync_ui.from_folder = false;
                    self.sync_ui.message = Some(deck_sync::create_refused_line(&e));
                }
                // On an error what waits still waits: its buttons stay. The
                // secret field is empty either way (`resume_create` took it),
                // so it is typed again before a next try.
                deck_sync::Done::CreateResumed(kind, result) => self.sync_ui.message = Some(deck_sync::resumed_line(kind, &result)),
                deck_sync::Done::CreateAbandoned(kind, result) => self.sync_ui.message = Some(deck_sync::abandoned_line(kind, &result)),
                deck_sync::Done::Created(Ok(created)) => {
                    let message = if std::mem::take(&mut self.sync_ui.resetting) {
                        format!("Trust was reset: the new board is at {}. Pair the other devices with it again.", created.address)
                    } else {
                        format!("The board was created at {}. This computer now syncs it.", created.address)
                    };
                    // SYNC.md §9 step 6: where the plain files went is the
                    // "Local board" row's, until acknowledged.
                    self.sync_ui.from_folder = false;
                    self.sync_ui.message = Some(message);
                }
                deck_sync::Done::Exported { target, result: Ok(()) } => {
                    self.sync_ui.message = Some(format!(
                        "The board was exported to {}: today's files, which an old TaskDeck opens.",
                        target.display()
                    ));
                }
                deck_sync::Done::Exported { result: Err(e), .. } => {
                    let line = if e.code == "device/export_target" {
                        "Not exported: type the full path of a new or empty folder outside TaskDeck's data folder".to_string()
                    } else {
                        sync_error("The board was not exported", &e)
                    };
                    self.sync_ui.message = Some(line);
                }
                deck_sync::Done::Created(Err(e)) => {
                    self.sync_ui.from_folder = false;
                    self.sync_ui.message = Some(if std::mem::take(&mut self.sync_ui.resetting) {
                        // §18.6: a refusal before step 7 leaves nothing waiting.
                        let waits = self.board.device().is_some_and(|d| deck_sync::unfinished(d).is_some());
                        deck_sync::reset_failed_line(&e, waits)
                    } else {
                        sync_error("The board was not created", &e)
                    });
                }
                deck_sync::Done::PairShown(Ok(sheet)) => self.sync_ui.pair_sheet = Some(sheet),
                deck_sync::Done::PairShown(Err(e)) => self.sync_ui.message = Some(sync_error("Pairing did not start", &e)),
                deck_sync::Done::Revoked { replace, result: Ok(()), .. } => {
                    self.sync_ui.message = Some(if replace {
                        "The device was replaced: pair that machine again as a new device.".into()
                    } else {
                        "The device was revoked.".into()
                    });
                }
                deck_sync::Done::Revoked { result: Err(e), .. } => self.sync_ui.message = Some(sync_error("The device was not revoked", &e)),
                deck_sync::Done::Forgotten(Ok(())) => self.sync_ui.message = Some("The old identity was forgotten.".into()),
                deck_sync::Done::Forgotten(Err(e)) => self.sync_ui.message = Some(sync_error("The old identity was not forgotten", &e)),
                deck_sync::Done::ResetBegun(Ok(flow)) => {
                    self.sync_ui.create_secret = zeroize::Zeroizing::new(String::new());
                    self.sync_ui.sheet_typed = zeroize::Zeroizing::new(String::new());
                    self.sync_ui.sheet_checked = false;
                    self.sync_ui.flow = Some(flow);
                }
                deck_sync::Done::ChangeBegun(Ok(flow)) => {
                    self.sync_ui.sheet_typed = zeroize::Zeroizing::new(String::new());
                    self.sync_ui.sheet_checked = false;
                    self.sync_ui.change_current_ok = false;
                    self.sync_ui.change = Some(flow);
                }
                deck_sync::Done::ChangeBegun(Err(e)) => self.sync_ui.message = Some(sync_error("The recovery key change did not start", &e)),
                deck_sync::Done::KeyChanged(Ok(seq)) => self.sync_ui.message = Some(deck_sync::key_changed_line(seq)),
                deck_sync::Done::KeyChanged(Err(e)) => self.sync_ui.message = Some(sync_error("The recovery key was not changed", &e)),
                deck_sync::Done::ResetBegun(Err(e)) => {
                    self.sync_ui.resetting = false;
                    self.sync_ui.message = Some(deck_sync::reset_refused_line(&e));
                }
                deck_sync::Done::OpEnded { op, result: Ok(()) } => {
                    self.sync_ui.message = Some(op.done_line().into());
                    if op == deck_sync::SyncOp::Purge {
                        self.sync_ui.purge_open = false;
                    }
                }
                deck_sync::Done::OpEnded { op, result: Err(e) } => self.sync_ui.message = Some(sync_error(op.failed_line(), &e)),
                deck_sync::Done::Backup { act, result: Ok(line) } => {
                    if act == deck_sync::BackupAct::Destinations {
                        self.sync_ui.backup_path.clear();
                        self.sync_ui.backup_label.clear();
                    }
                    if act == deck_sync::BackupAct::Pin {
                        self.sync_ui.backup_fp.clear();
                    }
                    self.sync_ui.message = Some(line);
                }
                deck_sync::Done::Backup { act, result: Err(e) } => {
                    let line = match e.code {
                        "device/destination_invalid" => {
                            "Not added: type the full path of an existing folder you can write to, outside TaskDeck's data folder (at most 4)".to_string()
                        }
                        "device/fingerprint_mismatch" => {
                            "That is not this board's recovery key fingerprint: compare it with the printed recovery sheet again".to_string()
                        }
                        _ => sync_error(act.failed_line(), &e),
                    };
                    self.sync_ui.message = Some(line);
                }
            }
        }
        // A finished or stopped pairing closes the code sheet.
        if self.sync_ui.pair_sheet.is_some()
            && let Some(device) = self.board.device()
            && deck_sync::pairing_offers_new(&device.status().pairing)
        {
            self.sync_ui.pair_sheet = None;
        }
    }

    /// Whether a pairing code or a recovery seed is on screen (DEV-PAIR-001).
    pub fn wants_capture_excluded(&self) -> bool {
        self.sync_ui.flow.is_some() || self.sync_ui.pair_sheet.is_some() || self.sync_ui.change.is_some()
    }

    /// Excludes the window from capture while a code or seed shows, and lets
    /// it be captured again after (Windows `SetWindowDisplayAffinity`, macOS
    /// `NSWindow.sharingType`; Linux has no such call, notes.md b2-4).
    pub fn apply_capture_exclusion(&mut self, window: &winit::window::Window) {
        let wanted = self.wants_capture_excluded();
        if wanted == self.capture_excluded {
            return;
        }
        self.capture_excluded = wanted;
        #[cfg(any(windows, target_os = "macos"))]
        crate::platform_auth::exclude_from_capture(window, wanted);
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = window;
    }

    /// "Are you sure?" on Linux, where no system prompt asks (test builds only:
    /// release builds there keep no keys, so nothing here runs).
    fn sync_ask(&mut self, pending: SyncPending) {
        if deck_sync::screen_confirms() {
            self.sync_ui.confirm = Some(pending);
        } else {
            self.sync_run(pending);
        }
    }

    fn sync_run(&mut self, pending: SyncPending) {
        let Some(device) = self.board.device().cloned() else { return };
        self.sync_ui.message = None;
        match pending {
            SyncPending::Create | SyncPending::CreateFromFolder => {
                let from_folder = matches!(pending, SyncPending::CreateFromFolder);
                self.sync_ui.from_folder = from_folder;
                let secret = std::mem::replace(&mut self.sync_ui.create_secret, zeroize::Zeroizing::new(String::new()));
                self.sync_flows.begin_create(&device, &self.sync_ui.relay_host, secret, &self.sync_ui.device_name, from_folder);
                self.sync_ui.busy = Some(if from_folder { "Reading this folder and creating the board…" } else { "Creating the board…" });
            }
            SyncPending::Pair => {
                self.sync_flows.pair_start(&device);
                self.sync_ui.busy = Some("Starting the pairing…");
            }
            SyncPending::Revoke { dev, replace, .. } => {
                self.sync_flows.revoke(&device, dev, replace);
                self.sync_ui.busy = Some(if replace { "Replacing the device…" } else { "Revoking the device…" });
            }
            SyncPending::Forget { board, dev } => {
                self.sync_flows.forget_identity(&device, board, dev);
                self.sync_ui.busy = Some("Forgetting the old identity…");
            }
            SyncPending::Adopt { dev, .. } => {
                let typed = std::mem::take(&mut self.sync_ui.adopt_fp);
                self.sync_ui.adopt_dev = None;
                self.sync_flows.adopt(&device, dev, &typed);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Adopt.doing());
            }
            SyncPending::Skip { seq } => {
                self.sync_flows.skip(&device, seq);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Skip.doing());
            }
            SyncPending::UseThisCopy => {
                self.sync_flows.use_this_copy(&device);
                self.sync_ui.busy = Some(deck_sync::SyncOp::UseThisCopy.doing());
            }
            SyncPending::Restore { seq, .. } => {
                self.sync_ui.restore_choice = None;
                self.sync_flows.restore_to(&device, seq);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Restore { seq }.doing());
            }
            SyncPending::Purge => {
                self.sync_flows.purge(&device);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Purge.doing());
            }
            SyncPending::Move => {
                let secret = std::mem::replace(&mut self.sync_ui.move_secret, zeroize::Zeroizing::new(String::new()));
                self.sync_flows.move_board(&device, &self.sync_ui.move_host, secret);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Move.doing());
            }
            SyncPending::Reset => {
                let secret = std::mem::replace(&mut self.sync_ui.create_secret, zeroize::Zeroizing::new(String::new()));
                self.sync_ui.resetting = true;
                self.sync_flows.reset_trust(&device, &self.sync_ui.relay_host, secret, &self.sync_ui.device_name);
                self.sync_ui.busy = Some("Resetting trust…");
            }
            SyncPending::ChangeRecovery => {
                self.sync_flows.begin_recovery_change(&device);
                self.sync_ui.busy = Some("Starting the recovery-key change…");
            }
            SyncPending::FinishUnfinished(kind) => {
                self.sync_flows.resume_create(&device, kind, &mut self.sync_ui.create_secret);
                self.sync_ui.busy = Some(if kind.is_reset() {
                    "Creating the new board and closing the old one…"
                } else {
                    "Creating the board on the relay…"
                });
            }
            SyncPending::AbandonUnfinished(kind) => {
                self.sync_flows.abandon_create(&device, kind);
                self.sync_ui.busy = Some(if kind.is_reset() { "Abandoning the new board…" } else { "Abandoning the unfinished board…" });
            }
        }
    }

    /// Settings → SYNC, part one (plan §6.9 task 2): what shows depends on the
    /// mode and the status.
    fn settings_sync(&mut self, ui: &mut Ui) {
        settings_section(ui, "SYNC", "settings_sync", |ui| {
            let Some(device) = self.board.device().cloned() else {
                settings_row(ui, "", |ui| settings_note(ui, "the board is not open, so it cannot be synced"));
                return;
            };
            if let Some(busy) = self.sync_ui.busy {
                settings_row(ui, "", |ui| {
                    ui.spinner();
                    settings_note(ui, busy);
                });
            }
            if let Some(message) = self.sync_ui.message.clone() {
                settings_row(ui, "", |ui| {
                    settings_note(ui, message);
                    if settings_button(ui, "OK").clicked() {
                        self.sync_ui.message = None;
                    }
                });
            }
            if let Some(pending) = self.sync_ui.confirm.clone() {
                settings_row(ui, "Are you sure?", |ui| {
                    settings_note(ui, pending.question());
                    if settings_button(ui, "Yes").clicked() {
                        self.sync_ui.confirm = None;
                        self.sync_run(pending);
                    }
                    if settings_button(ui, "No").clicked() {
                        self.sync_ui.confirm = None;
                    }
                });
            }
            let status = device.status();
            let stopped = status.engine.as_ref().is_some_and(deck_sync::stopped_for_good);
            match status.mode {
                taskdeck_device::Mode::LocalOnly => self.sync_local_only(ui, &device, &status),
                taskdeck_device::Mode::Synced => {
                    self.sync_synced(ui, &device, &status);
                    if stopped {
                        self.sync_old_identity(ui, &device);
                    }
                }
                taskdeck_device::Mode::KeyLost => {
                    settings_row(ui, "Now", |ui| settings_note(ui, "this device's key is gone from the system's key store"));
                    // What waits first (lost-device.md section D): a join
                    // or a Forget meanwhile would leave it behind.
                    if let Some(kind) = deck_sync::unfinished(&device) {
                        self.sync_unfinished(ui, kind);
                        settings_row(ui, "Pair again", |ui| {
                            settings_note(ui, "offered here once the unfinished board is abandoned")
                        });
                    } else {
                        self.sync_old_identity(ui, &device);
                    }
                }
            }
            if status.mode != taskdeck_device::Mode::KeyLost {
                self.sync_export_legacy(ui, &device);
            }
        });
    }

    /// "Export legacy" (device.md §18.7): the board as today's files in a
    /// new or empty folder, typed (no folder dialog: no new dependency), on a
    /// worker thread.
    fn sync_export_legacy(&mut self, ui: &mut Ui, device: &taskdeck_device::Device) {
        settings_row(ui, "Export legacy", |ui| settings_note(ui, "today's files of the board, for an old TaskDeck"));
        settings_row(ui, "Folder", |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.sync_ui.export_target)
                    .hint_text("full path of a new or empty folder")
                    .desired_width(SETTINGS_CONTROL_WIDTH * 1.4),
            );
            let ready = self.sync_ui.busy.is_none() && !self.sync_ui.export_target.trim().is_empty();
            if ui.add_enabled(ready, Button::new(RichText::new("Export").size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                self.sync_ui.message = None;
                self.sync_flows.export_legacy(device, &self.sync_ui.export_target);
                self.sync_ui.busy = Some("Exporting the board…");
            }
        });
    }

    fn sync_local_only(&mut self, ui: &mut Ui, device: &taskdeck_device::Device, status: &taskdeck_device::DeviceStatus) {
        settings_row(ui, "Now", |ui| settings_note(ui, "the board is on this computer only"));
        if !deck::keys_kept() {
            settings_row(ui, "", |ui| settings_note(ui, "This build cannot keep keys on this system, so it cannot create or join a board."));
            return;
        }
        if self.sync_ui.device_name.is_empty() {
            self.sync_ui.device_name = deck::default_device_name();
        }
        // A create whose `create` failed after its sheet was printed waits
        // (device.md §18.1): only finishing or abandoning it is offered, so a
        // second Create never prints another sheet.
        if let Some(kind) = deck_sync::unfinished(device) {
            self.sync_unfinished(ui, kind);
            return;
        }
        // An ended pairing brings the forms back (r-4), its line above Join.
        let joining = !deck_sync::pairing_offers_new(&status.pairing);
        if !joining {
            settings_row(ui, "Create a board", |ui| settings_note(ui, "a new board on a relay, synced from this computer"));
            settings_row(ui, "Relay", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.sync_ui.relay_host).hint_text("relay.example.org").desired_width(SETTINGS_CONTROL_WIDTH * 1.4));
            });
            settings_row(ui, "Create secret", |ui| {
                crate::secret_field::show(ui, "create_secret", &mut self.sync_ui.create_secret, false, |e| {
                    e.password(true).hint_text("64 hex characters, pasted").desired_width(SETTINGS_CONTROL_WIDTH * 1.4)
                });
            });
            settings_row(ui, "This device", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.sync_ui.device_name).desired_width(SETTINGS_CONTROL_WIDTH));
            });
            // "Create board from this folder" is the default when the folder
            // holds a board (device.md §18.2); the import runs first and its
            // counts show before the recovery sheet.
            let holds = deck_sync::folder_holds_board(device);
            let from_folder = holds && !self.sync_ui.create_empty;
            settings_row(ui, "", |ui| {
                let ready = self.sync_ui.busy.is_none() && !self.sync_ui.relay_host.trim().is_empty() && !self.sync_ui.create_secret.trim().is_empty();
                let label = if from_folder { "Create board from this folder" } else { "Create board" };
                if ui.add_enabled(ready, Button::new(RichText::new(label).size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                    self.sync_ask(if from_folder { SyncPending::CreateFromFolder } else { SyncPending::Create });
                }
                if holds {
                    ui.checkbox(&mut self.sync_ui.create_empty, "start empty instead");
                } else {
                    settings_note(ui, "the board starts empty");
                }
            });
            if let Some(note) = self.joining_ended_note(&status.pairing) {
                settings_row(ui, "Pairing", |ui| settings_note(ui, note));
            }
            settings_row(ui, "Join a board", |ui| settings_note(ui, "the address and code another device shows"));
            settings_row(ui, "Address", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.sync_ui.join_address).hint_text("relay.example.org/…").desired_width(SETTINGS_CONTROL_WIDTH * 1.4));
            });
            settings_row(ui, "Code", |ui| {
                // Typed, not suggested: no autocomplete in egui's fields.
                crate::secret_field::show(ui, "join_code", &mut self.sync_ui.join_code, false, |e| e.desired_width(SETTINGS_CONTROL_WIDTH * 1.4));
            });
            settings_row(ui, "", |ui| {
                let ready = !self.sync_ui.join_address.trim().is_empty() && !self.sync_ui.join_code.trim().is_empty();
                if ui.add_enabled(ready, Button::new(RichText::new("Join").size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                    let code = std::mem::replace(&mut self.sync_ui.join_code, zeroize::Zeroizing::new(String::new()));
                    if let Err(e) = deck_sync::join(device, &self.sync_ui.join_address, code, &self.sync_ui.device_name) {
                        self.sync_ui.message = Some(sync_error("Joining did not start", &e));
                    }
                }
            });
            return;
        }
        self.sync_pairing_rows(ui, device, &status.pairing, false);
    }

    /// What waits (`deck_sync::unfinished`): a create, or a Reset trust, as
    /// this mode can end it. Finish (when the mode can finish it) with the
    /// create secret typed again (`resume_create`), and "Abandon"
    /// (`abandon_create`, not once a reset's close began), each after the
    /// same question or system prompt as the section's other actions, each
    /// with what it does to the board and the printed sheet.
    fn sync_unfinished(&mut self, ui: &mut Ui, kind: deck_sync::Unfinished) {
        settings_row(ui, kind.title(), |ui| settings_note(ui, kind.line()));
        let idle = self.sync_ui.busy.is_none() && self.sync_ui.confirm.is_none();
        if let Some(finish) = kind.finish_button() {
            settings_row(ui, "Create secret", |ui| {
                crate::secret_field::show(ui, "create_secret", &mut self.sync_ui.create_secret, false, |e| {
                    e.password(true).hint_text("64 hex characters, from the paper").desired_width(SETTINGS_CONTROL_WIDTH * 1.4)
                });
            });
            settings_row(ui, "", |ui| {
                let ready = idle && !self.sync_ui.create_secret.trim().is_empty();
                if ui.add_enabled(ready, Button::new(RichText::new(finish).size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                    self.sync_ask(SyncPending::FinishUnfinished(kind));
                }
                settings_note(ui, kind.finish_note());
            });
        }
        if !kind.abandon_offered() {
            return;
        }
        settings_row(ui, "", |ui| {
            if ui.add_enabled(idle, Button::new(RichText::new("Abandon").size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                self.sync_ask(SyncPending::AbandonUnfinished(kind));
            }
            settings_note(ui, kind.abandon_note());
        });
    }

    /// The pairing's progress on either side.
    fn sync_pairing_rows(&mut self, ui: &mut Ui, device: &taskdeck_device::Device, state: &deck_sync::PairState, existing: bool) {
        let line = deck_sync::pairing_line(state);
        settings_row(ui, "Pairing", |ui| {
            settings_note(ui, line);
            if !deck_sync::pairing_offers_new(state) && settings_button(ui, "Cancel").clicked() {
                let _ = deck_sync::pair_cancel(device);
                self.sync_ui.pair_sheet = None;
            }
        });
        match state {
            deck_sync::PairState::AskSas => settings_row(ui, "Six digits", |ui| {
                crate::secret_field::show(ui, "sas", &mut self.sync_ui.sas, false, |e| e.desired_width(120.0));
                if settings_button(ui, "Check").clicked() {
                    let digits = std::mem::replace(&mut self.sync_ui.sas, zeroize::Zeroizing::new(String::new()));
                    if let Err(e) = deck_sync::join_sas(device, digits) {
                        self.sync_ui.message = Some(sync_error("The digits were not accepted", &e));
                    }
                }
            }),
            deck_sync::PairState::ShowSas { .. } if existing => settings_row(ui, "", |ui| {
                if settings_button(ui, "The new device accepted the digits").clicked()
                    && let Err(e) = deck_sync::pair_confirm(device)
                {
                    self.sync_ui.message = Some(sync_error("The pairing was not confirmed", &e));
                }
            }),
            _ => {}
        }
    }

    /// The joining side's note on its last pairing, above the form it
    /// offers again (r-4): "Joined" (the Local board row names the set-aside folder), or the stop.
    fn joining_ended_note(&self, state: &deck_sync::PairState) -> Option<String> {
        match state {
            // The set-aside folder is named by the Local board row from `status().set_aside` until
            // the user acknowledges it (builder O, fit f4-14), so the note only says it joined.
            deck_sync::PairState::Done => Some("Joined.".into()),
            other => deck_sync::ended_pairing_note(other),
        }
    }

    fn sync_synced(&mut self, ui: &mut Ui, device: &taskdeck_device::Device, status: &taskdeck_device::DeviceStatus) {
        let now = chrono::Utc::now().timestamp_millis();
        let Some(engine) = status.engine.as_ref() else {
            settings_row(ui, "Now", |ui| settings_note(ui, "starting…"));
            return;
        };
        settings_row(ui, "Now", |ui| settings_note(ui, deck_sync::sync_line(engine, now)));
        // A Reset trust whose `create` failed after its sheet was printed
        // waits beside this board (device.md §18.6): its row comes first, and
        // part two offers no new Reset trust meanwhile.
        if let Some(kind) = deck_sync::unfinished(device) {
            self.sync_unfinished(ui, kind);
        }
        if deck_sync::move_waits_for_old_relay(&device.ops(), engine) {
            settings_row(ui, "Moving", |ui| {
                settings_note(
                    ui,
                    "The move waits for the relay the board leaves, which does not answer. If that relay is gone for good, \
                     say so: the move goes on without it (what reached it after this computer's last sync is not carried).",
                );
                if settings_button(ui, "The old relay is gone").clicked()
                    && let Err(e) = deck_sync::old_relay_gone(device)
                {
                    self.sync_ui.message = Some(sync_error("Not passed on", &e));
                }
            });
        }
        if let Some(line) = deck_sync::set_aside_line(status, self.board.data_dir()) {
            settings_row(ui, "Local board", |ui| {
                settings_note(ui, line);
                if settings_button(ui, "Got it").clicked()
                    && let Err(e) = deck_sync::ack_set_aside(device)
                {
                    self.sync_ui.message = Some(sync_error("Not saved", &e));
                }
            });
        }
        if let Some(address) = &status.relay_address {
            settings_row(ui, "Board", |ui| settings_note(ui, address.clone()));
        }
        settings_row(ui, "Fingerprint", |ui| settings_note(ui, engine.fingerprint.clone()));
        if let Some(line) = deck_sync::clock_line(engine) {
            settings_row(ui, "Clock", |ui| {
                settings_note(ui, line);
                if settings_button(ui, "Confirm the clock").clicked() {
                    let _ = deck_sync::confirm_clock(device);
                }
            });
        }
        if deck_sync::rejoin_pending(engine) {
            settings_row(ui, "", |ui| {
                settings_note(ui, deck_sync::REJOIN_LINE);
                if settings_button(ui, "Rebuild").clicked() {
                    let _ = deck_sync::confirm_rejoin(device);
                }
            });
        }
        for line in deck_sync::rules_blockers(engine) {
            settings_row(ui, "Rules", |ui| settings_note(ui, line));
        }
        for banner in engine.banners.iter().filter(|b| !b.acked) {
            let text = deck_sync::banner_line(banner);
            let subject = banner.subject.filter(|_| banner.kind == taskdeck_sync::BannerKind::DeviceAdded);
            settings_row(ui, "Notice", |ui| {
                settings_note(ui, text);
                if let Some(dev) = subject
                    && settings_button(ui, "Revoke").clicked()
                {
                    let name = banner.subject_name.clone().unwrap_or_default();
                    self.sync_ask(SyncPending::Revoke { dev, replace: false, name });
                }
                if settings_button(ui, "OK").clicked() {
                    let _ = deck_sync::ack_banner(device, banner.id);
                }
            });
        }
        let view = device.view();
        let items = &self.board.items;
        let name = |id: u64| items.iter().find(|a| a.id == id).map(|a| a.name.clone());
        for notice in deck_sync::open_notices(view.notices()) {
            let line = deck_sync::notice_line(&notice.record, &engine.devices, &name);
            settings_row(ui, "", |ui| {
                settings_note(ui, line);
                if settings_button(ui, "Dismiss").clicked() {
                    let _ = deck_sync::dismiss_notice(device, notice);
                }
            });
        }
        if let Some(merge) = self.board.notes_merge() {
            self.sync_notes_merge(ui, &merge);
        }
        // The device list (`status().engine.devices`).
        for row in &engine.devices {
            let revoked = row.status == taskdeck_sync::DeviceStatus::Revoked;
            let mut text = format!("key {}", row.key_fp);
            if row.is_self {
                text.push_str(" · this device");
            }
            text.push_str(if revoked { " · revoked" } else { " · current" });
            if !row.is_self {
                text.push_str(&format!(" · {}", deck_sync::last_seen(row.last_beat_ms, row.last_entry_ms, now)));
            }
            let (dev, name) = (row.dev, row.name.clone());
            settings_row(ui, &row.name, |ui| {
                settings_note(ui, text);
                if !row.is_self && !revoked && self.sync_ui.busy.is_none() {
                    if settings_button(ui, "Revoke").clicked() {
                        self.sync_ask(SyncPending::Revoke { dev, replace: false, name: name.clone() });
                    }
                    if settings_button(ui, "Replace").on_hover_text("Revoke it and pair that machine again as a new device").clicked() {
                        self.sync_ask(SyncPending::Revoke { dev, replace: true, name });
                    }
                }
            });
        }
        if deck_sync::pairing_offers_new(&status.pairing) {
            settings_row(ui, "", |ui| {
                if ui.add_enabled(self.sync_ui.busy.is_none(), Button::new(RichText::new("Pair a device").size(SETTINGS_LABEL_SIZE)).min_size(vec2(0.0, 28.0))).clicked() {
                    self.sync_ask(SyncPending::Pair);
                }
            });
            if let Some(note) = deck_sync::ended_pairing_note(&status.pairing) {
                settings_row(ui, "", |ui| settings_note(ui, note));
            }
        } else {
            self.sync_pairing_rows(ui, device, &status.pairing, true);
        }
        self.sync_backups(ui, device, &status.backup, now);
        self.sync_part_two(ui, device, engine);
    }

    /// Settings → SYNC, part two (plan §6.9 task 3): the halted view and Skip,
    /// alarm evidence and adopt, warnings, the move code, then behind "More":
    /// restore to a point, purge history, move board, reset trust, and what
    /// the facade does not offer yet.
    fn sync_part_two(&mut self, ui: &mut Ui, device: &taskdeck_device::Device, engine: &taskdeck_sync::Status) {
        let idle = self.sync_ui.busy.is_none();
        // The halted view (device.md §17.7): frozen since, the author, Skip.
        if let Some(halt) = &engine.halt {
            settings_row(ui, "Frozen", |ui| settings_note(ui, deck_sync::halt_line(halt)));
            let offer = halt.skip_offer;
            settings_row(ui, "", |ui| {
                if let Some(offer) = offer
                    && ui.add_enabled(idle, Button::new("Skip this entry")).clicked()
                {
                    self.sync_ask(SyncPending::Skip { seq: offer.seq });
                }
                if ui.add_enabled(idle, Button::new("Use this copy")).clicked() {
                    self.sync_ask(SyncPending::UseThisCopy);
                }
            });
        }
        for stop in &engine.stops {
            if matches!(stop.kind, taskdeck_sync::StopKind::Rejoin) {
                continue;
            }
            settings_row(ui, "Stopped", |ui| settings_note(ui, deck_sync::stop_line(stop)));
        }
        // Alarm evidence (engine.md §21.1); a stopping alarm ignores Dismiss.
        for alarm in engine.alarms.iter().filter(|a| !a.resolved) {
            let line = deck_sync::alarm_line(alarm, &engine.devices);
            let id = alarm.id;
            settings_row(ui, "Alarm", |ui| {
                settings_note(ui, line);
                if settings_button(ui, "Dismiss").clicked() {
                    let _ = deck_sync::dismiss_alarm(device, id);
                }
            });
        }
        // "Adopt this state": the device chosen, its fingerprint typed as read
        // on its own screen (V1-10).
        if deck_sync::offers_adopt(engine) || !engine.alarms.is_empty() {
            let candidates: Vec<([u8; 16], String)> =
                deck_sync::adopt_candidates(engine).iter().map(|d| (d.dev, d.name.clone())).collect();
            if !candidates.is_empty() {
                settings_row(ui, "Adopt", |ui| {
                    let chosen = self.sync_ui.adopt_dev.and_then(|d| candidates.iter().find(|c| c.0 == d)).map(|c| c.1.clone());
                    egui::ComboBox::from_id_salt("sync_adopt_dev")
                        .selected_text(chosen.unwrap_or_else(|| "choose a device".into()))
                        .show_ui(ui, |ui| {
                            for (dev, name) in &candidates {
                                ui.selectable_value(&mut self.sync_ui.adopt_dev, Some(*dev), name.as_str());
                            }
                        });
                    ui.add(egui::TextEdit::singleline(&mut self.sync_ui.adopt_fp).hint_text("its key, as its screen shows it").desired_width(SETTINGS_CONTROL_WIDTH));
                    let ready = idle && self.sync_ui.adopt_dev.is_some() && !self.sync_ui.adopt_fp.trim().is_empty();
                    if ui.add_enabled(ready, Button::new("Adopt this state")).clicked()
                        && let Some(dev) = self.sync_ui.adopt_dev
                    {
                        let name = candidates.iter().find(|c| c.0 == dev).map(|c| c.1.clone()).unwrap_or_default();
                        self.sync_ask(SyncPending::Adopt { dev, name });
                    }
                });
            }
        }
        for warning in &engine.warnings {
            let line = deck_sync::warning_line(warning);
            let warning = warning.clone();
            settings_row(ui, "Warning", |ui| {
                settings_note(ui, line);
                if settings_button(ui, "OK").clicked() {
                    let _ = match warning {
                        taskdeck_sync::StatusWarning::RestoredCopy { .. } => deck_sync::ack_restored_copy(device),
                        taskdeck_sync::StatusWarning::ContinuityUnchecked { .. } => deck_sync::ack_continuity(device),
                        taskdeck_sync::StatusWarning::BasedOnUnchecked { .. } => deck_sync::ack_based_on_unchecked(device),
                    };
                }
            });
        }
        // The move: the code on the device that moved it, the field on the others.
        if let Some(line) = deck_sync::move_code_line(&device.move_status()) {
            settings_row(ui, "Moved", |ui| settings_note(ui, line));
        }
        if let Some(moving) = &engine.moving {
            settings_row(ui, "Moved", |ui| {
                settings_note(ui, format!("The board moved to {}. Type the move code its device shows:", moving.host));
                crate::secret_field::show(ui, "move_code", &mut self.sync_ui.move_code, false, |e| e.desired_width(SETTINGS_CONTROL_WIDTH));
                if settings_button(ui, "Follow").clicked() {
                    let code = std::mem::replace(&mut self.sync_ui.move_code, zeroize::Zeroizing::new(String::new()));
                    if let Err(e) = deck_sync::enter_move_code(device, code) {
                        self.sync_ui.message = Some(sync_error("The move code was not accepted", &e));
                    }
                }
            });
        }

        settings_row(ui, "", |ui| {
            let label = if self.sync_ui.more { "Fewer options" } else { "More options" };
            if settings_button(ui, label).clicked() {
                self.sync_ui.more = !self.sync_ui.more;
            }
        });
        if !self.sync_ui.more && !self.sync_ui.purge_open {
            return;
        }

        // Restore to a point (§17.8): the targets as dates, local time.
        let targets = deck_sync::restore_list(&device.restore_targets());
        if targets.is_empty() {
            settings_row(ui, "Restore", |ui| settings_note(ui, "no earlier point to restore to yet"));
        } else {
            settings_row(ui, "Restore", |ui| {
                let chosen = self.sync_ui.restore_choice.and_then(|c| targets.iter().find(|t| t.0 == c)).map(|t| t.1.clone());
                egui::ComboBox::from_id_salt("sync_restore_to")
                    .selected_text(chosen.clone().unwrap_or_else(|| "choose a point".into()))
                    .show_ui(ui, |ui| {
                        for (seq, line) in targets.iter().take(200) {
                            ui.selectable_value(&mut self.sync_ui.restore_choice, Some(*seq), line.as_str());
                        }
                    });
                if ui.add_enabled(idle && chosen.is_some(), Button::new("Restore to this point")).clicked()
                    && let (Some(seq), Some(line)) = (self.sync_ui.restore_choice, chosen)
                {
                    self.sync_ask(SyncPending::Restore { seq, line });
                }
            });
        }

        // Purge history (§17.8) with the retention wording of SYNC.md §4.7.
        settings_row(ui, "History", |ui| {
            if settings_button(ui, "Purge history…").clicked() {
                self.sync_ui.purge_open = !self.sync_ui.purge_open;
            }
        });
        if self.sync_ui.purge_open {
            settings_row(ui, "", |ui| settings_note(ui, deck_sync::RETENTION_LINE));
            match device.purge_preview() {
                Ok(preview) => settings_row(ui, "", |ui| {
                    settings_note(ui, deck_sync::purge_line(&preview));
                    if ui.add_enabled(idle, Button::new("Purge history")).clicked() {
                        self.sync_ask(SyncPending::Purge);
                    }
                    if settings_button(ui, "Cancel").clicked() {
                        self.sync_ui.purge_open = false;
                    }
                }),
                Err(e) => settings_row(ui, "", |ui| {
                    settings_note(ui, sync_error("Nothing can be purged now", &e));
                    if settings_button(ui, "Close").clicked() {
                        self.sync_ui.purge_open = false;
                    }
                }),
            }
        }

        // Move board (§17.8): the new relay and its create secret.
        settings_row(ui, "Move board", |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.sync_ui.move_host).hint_text("new-relay.example.org").desired_width(SETTINGS_CONTROL_WIDTH));
            crate::secret_field::show(ui, "move_secret", &mut self.sync_ui.move_secret, false, |e| e.password(true).hint_text("its create secret").desired_width(SETTINGS_CONTROL_WIDTH));
            let ready = idle && !self.sync_ui.move_host.trim().is_empty() && !self.sync_ui.move_secret.trim().is_empty();
            if ui.add_enabled(ready, Button::new("Move")).clicked() {
                self.sync_ask(SyncPending::Move);
            }
        });
        // Follow a moved board, for a device that was away (§17.8).
        settings_row(ui, "Follow a move", |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.sync_ui.follow_address).hint_text("the new address").desired_width(SETTINGS_CONTROL_WIDTH));
            crate::secret_field::show(ui, "follow_code", &mut self.sync_ui.follow_code, false, |e| e.hint_text("the move code").desired_width(SETTINGS_CONTROL_WIDTH * 0.7));
            let ready = idle && !self.sync_ui.follow_address.trim().is_empty() && !self.sync_ui.follow_code.trim().is_empty();
            if ui.add_enabled(ready, Button::new("Follow")).clicked() {
                let code = std::mem::replace(&mut self.sync_ui.follow_code, zeroize::Zeroizing::new(String::new()));
                self.sync_flows.follow_address(device, &self.sync_ui.follow_address, code);
                self.sync_ui.busy = Some(deck_sync::SyncOp::Follow.doing());
            }
        });

        // Reset trust (§18.6): like Create, with the current board.
        if self.sync_ui.device_name.is_empty() {
            self.sync_ui.device_name = deck::default_device_name();
        }
        settings_row(ui, "Reset trust", |ui| {
            settings_note(ui, "a new board from this one, with a new recovery sheet; the other devices pair again");
        });
        if let Some(kind) = deck_sync::unfinished(device) {
            let note = if kind.abandon_offered() {
                "an unfinished reset waits: Finish the new board or Abandon it, above"
            } else {
                "an unfinished reset waits: Finish the new board, above"
            };
            settings_row(ui, "", |ui| settings_note(ui, note));
        } else {
            settings_row(ui, "", |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.sync_ui.relay_host).hint_text("relay.example.org").desired_width(SETTINGS_CONTROL_WIDTH));
                crate::secret_field::show(ui, "create_secret", &mut self.sync_ui.create_secret, false, |e| e.password(true).hint_text("its create secret").desired_width(SETTINGS_CONTROL_WIDTH));
                let ready = idle && !self.sync_ui.relay_host.trim().is_empty() && !self.sync_ui.create_secret.trim().is_empty();
                if ui.add_enabled(ready, Button::new("Reset trust")).clicked() {
                    self.sync_ask(SyncPending::Reset);
                }
            });
        }

        // The recovery-key change (§18.5): desktops only, behind device
        // authentication, with the current sheet.
        settings_row(ui, "Recovery key", |ui| {
            if ui.add_enabled(idle, Button::new("Change the recovery key")).clicked() {
                self.sync_ask(SyncPending::ChangeRecovery);
            }
            settings_note(ui, "needs the current recovery sheet; prints a new one");
        });
    }

    /// The Backups rows (`device.md` §15, §17.11): the overall line, the
    /// alarms, the recovery fingerprint to confirm when needed, the purge's
    /// prompt, each destination with its status and "Remove", a folder to
    /// add (typed: the app has no folder dialog), and "Back up now".
    fn sync_backups(&mut self, ui: &mut Ui, device: &taskdeck_device::Device, b: &taskdeck_device::BackupStatus, now: i64) {
        if b.off_reason == Some("device/backup_not_desktop") {
            return;
        }
        let idle = self.sync_ui.busy.is_none();
        settings_row(ui, "Backups", |ui| settings_note(ui, deck_sync::backup_line(b)));
        for line in deck_sync::backup_alarm_lines(b) {
            settings_row(ui, "", |ui| settings_note(ui, line));
        }
        if let Some(fp) = &b.pin_needed {
            // DEV-BKP-007: confirmed on this device's own screen only.
            settings_row(ui, "Recovery key", |ui| {
                settings_note(ui, format!("Compare with the fingerprint on the printed recovery sheet: {fp}"));
            });
            settings_row(ui, "", |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.sync_ui.backup_fp)
                        .hint_text("type it from the sheet")
                        .desired_width(SETTINGS_CONTROL_WIDTH),
                );
                if ui.add_enabled(idle && !self.sync_ui.backup_fp.trim().is_empty(), Button::new("Confirm")).clicked() {
                    self.sync_flows.pin_recovery_fingerprint(device, &self.sync_ui.backup_fp);
                    self.sync_ui.busy = Some("Confirming the recovery key…");
                }
                if ui.add_enabled(idle, Button::new("It matches the sheet")).clicked() {
                    self.sync_flows.pin_recovery_fingerprint(device, fp);
                    self.sync_ui.busy = Some("Confirming the recovery key…");
                }
            });
        }
        if let Some(before) = b.purge_before_ms {
            settings_row(ui, "", |ui| {
                settings_note(ui, deck_sync::purge_backups_line(before));
                if ui.add_enabled(idle, Button::new("Delete old backups")).clicked() {
                    self.sync_flows.delete_backups_before(device, before);
                    self.sync_ui.busy = Some("Deleting old backups…");
                }
            });
        }
        let list = device.backup_destinations();
        let mut remove = None;
        for (i, d) in list.iter().enumerate() {
            let st = b.destinations.iter().find(|s| s.path == d.path);
            settings_row(ui, if i == 0 { "Backup folders" } else { "" }, |ui| {
                settings_note(ui, deck_sync::destination_line(d, st, now));
                if ui.add_enabled(idle, Button::new("Remove")).clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            let mut rest = list.clone();
            rest.remove(i);
            self.sync_flows.set_backup_destinations(device, rest);
            self.sync_ui.busy = Some("Saving the backup folders…");
        }
        if list.len() < 4 {
            settings_row(ui, "Add a folder", |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.sync_ui.backup_path)
                        .hint_text("full path: OneDrive, iCloud Drive, a second disk")
                        .desired_width(SETTINGS_CONTROL_WIDTH * 1.2),
                );
                ui.add(egui::TextEdit::singleline(&mut self.sync_ui.backup_label).hint_text("name").desired_width(SETTINGS_CONTROL_WIDTH * 0.5));
                ui.checkbox(&mut self.sync_ui.backup_removable, "removable drive");
                let ready = idle && !self.sync_ui.backup_path.trim().is_empty();
                if ui.add_enabled(ready, Button::new("Add")).clicked()
                    && let Some(d) = deck_sync::new_destination(&self.sync_ui.backup_path, &self.sync_ui.backup_label, self.sync_ui.backup_removable)
                {
                    let mut all = list.clone();
                    all.push(d);
                    self.sync_flows.set_backup_destinations(device, all);
                    self.sync_ui.busy = Some("Saving the backup folders…");
                }
            });
        }
        if !list.is_empty() {
            settings_row(ui, "", |ui| {
                if ui.add_enabled(idle, Button::new("Back up now")).clicked() {
                    match deck_sync::backup_now(device) {
                        Ok(()) => self.sync_ui.message = Some("Backing up: the folders' status shows when it is written.".into()),
                        Err(e) => self.sync_ui.message = Some(sync_error("No backup was started", &e)),
                    }
                }
            });
        }
    }

    /// The notes merge view: mine and theirs side by side, the merged text
    /// editable (`device.md` §17.6).
    fn sync_notes_merge(&mut self, ui: &mut Ui, merge: &taskdeck_device::NotesMerge) {
        follow_mine(&mut self.sync_ui.merged, &mut self.sync_ui.merged_from, &merge.mine);
        let merged = self.sync_ui.merged.get_or_insert_with(|| merge.mine.clone());
        let answer = notes_merge_rows(ui, merge, merged);
        if answer.is_some() {
            self.sync_ui.merged_from = None;
        }
        let result = match answer {
            Some(MergeAnswer::SaveMerged) => {
                let text = self.sync_ui.merged.take().unwrap_or_default();
                self.board.resolve_notes(text)
            }
            Some(MergeAnswer::KeepTheBoards) => {
                self.sync_ui.merged = None;
                self.board.discard_notes_draft()
            }
            None => return,
        };
        if let Err(e) = result {
            self.show_error(e.message);
        }
        self.after_board_change(false);
    }

    /// The old identity, after a revocation, a stop for good or a lost key:
    /// "Pair this machine again" and "Forget the old identity".
    fn sync_old_identity(&mut self, ui: &mut Ui, device: &taskdeck_device::Device) {
        let old = device.identities().into_iter().find(|i| i.active).or_else(|| {
            self.board.identity().map(|i| taskdeck_device::StoredIdentity { board_id: i.board_id, dev: i.dev, key_store: 0, created_ms: 0, active: true })
        });
        if let Some(old) = &old {
            settings_row(ui, "Old identity", |ui| {
                settings_note(ui, format!("board {} · device {}", deck_sync::hex(&old.board_id[..4]), deck_sync::hex(&old.dev[..4])));
            });
        }
        if self.sync_ui.device_name.is_empty() {
            self.sync_ui.device_name = deck::default_device_name();
        }
        // A live pairing shows its progress and Cancel; an ended one brings
        // the form back, its line above it (r-4).
        let state = device.status().pairing;
        if !deck_sync::pairing_offers_new(&state) {
            self.sync_pairing_rows(ui, device, &state, false);
            return;
        }
        if let Some(note) = self.joining_ended_note(&state) {
            settings_row(ui, "Pairing", |ui| settings_note(ui, note));
        }
        settings_row(ui, "Pair again", |ui| settings_note(ui, deck_sync::pair_again_note(device.mode())));
        settings_row(ui, "Address", |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.sync_ui.join_address).desired_width(SETTINGS_CONTROL_WIDTH * 1.4));
        });
        settings_row(ui, "Code", |ui| {
            crate::secret_field::show(ui, "join_code", &mut self.sync_ui.join_code, false, |e| e.desired_width(SETTINGS_CONTROL_WIDTH * 1.4));
        });
        settings_row(ui, "", |ui| {
            if settings_button(ui, "Pair this machine again").clicked() {
                let code = std::mem::replace(&mut self.sync_ui.join_code, zeroize::Zeroizing::new(String::new()));
                if let Err(e) = deck_sync::re_pair(device, &self.sync_ui.join_address, code, &self.sync_ui.device_name) {
                    self.sync_ui.message = Some(sync_error("Pairing again did not start", &e));
                }
            }
            if let Some(old) = old
                && settings_button(ui, "Forget the old identity").clicked()
            {
                self.sync_ask(SyncPending::Forget { board: old.board_id, dev: old.dev });
            }
        });
    }

    /// The halted view (`device.md` §17.7): while `status().engine.halt` is
    /// set the board shown is frozen at the halt; its line stays over the
    /// board, with the way to the SYNC section's Skip and "Use this copy".
    fn show_halt_line(&mut self, ctx: &Context) {
        let Some(device) = self.board.device() else { return };
        if device.mode() != taskdeck_device::Mode::Synced {
            return;
        }
        let Some(halt) = device.status().engine.and_then(|e| e.halt) else { return };
        let line = deck_sync::halt_line(&halt);
        egui::Area::new(egui::Id::new("sync_halt_line"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 8.0])
            .show(ctx, |ui| {
                egui::Frame::default()
                    .fill(Color32::from_rgb(60, 24, 24))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(line).color(Color32::WHITE));
                            if ui.button("Skip or keep this copy…").clicked() {
                                self.settings_flag = true;
                            }
                        });
                    });
            });
    }

    /// The recovery sheet and the pairing code, full screen over everything,
    /// with the window excluded from capture while either shows.
    fn show_sync_sheets(&mut self, ctx: &Context) {
        if self.sync_ui.flow.is_none() && self.sync_ui.pair_sheet.is_none() && self.sync_ui.change.is_none() {
            return;
        }
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::new("sync_sheet"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.painter().rect_filled(screen, 0.0, Color32::from_rgb(12, 12, 14));
                ui.set_min_size(screen.size());
                ui.vertical_centered(|ui| {
                    ui.add_space(screen.height() * 0.12);
                    if self.sync_ui.change.is_some() {
                        self.recovery_change_sheet(ui);
                    } else if self.sync_ui.flow.is_some() {
                        self.recovery_sheet(ui);
                    } else {
                        self.pairing_sheet(ui);
                    }
                });
            });
    }

    fn recovery_sheet(&mut self, ui: &mut Ui) {
        let Some(flow) = self.sync_ui.flow.as_mut() else { return };
        let sheet = flow.sheet();
        let big = FontId::new(30.0, FontFamily::Name("space".into()));
        let title = if self.sync_ui.resetting { "Recovery sheet of the new board" } else { "Recovery sheet" };
        ui.label(RichText::new(title).size(22.0));
        ui.add_space(8.0);
        // The import report of "Create board from this folder", counts only
        // (device.md §18.1, §18.2; CORE-IMP-003).
        if let Some(summary) = deck_sync::import_summary(flow) {
            ui.label(format!("The new board starts with this folder's board: {summary}."));
            ui.add_space(8.0);
        }
        ui.label("Print it twice or write it down, and keep the copies apart. It is the only way back to the board if every device is lost.");
        ui.add_space(16.0);
        // Not selectable: the seed never reaches the clipboard (SYNC.md §5.5).
        ui.add(egui::Label::new(RichText::new(sheet.seed_groups.as_str()).font(big)).selectable(false));
        ui.add_space(12.0);
        ui.label(format!("Relay address: {}", sheet.relay_address));
        ui.label(format!("Recovery key: {}", sheet.recovery_fp));
        ui.label(format!("Release key: {}", sheet.release_fp));
        ui.label(format!("Date: {}", sheet.date));
        ui.add_space(12.0);
        // Printed from memory through the system's print dialog, never
        // through a file (SYNC.md §5.5, V3-15, DEV-SHEET-001).
        if crate::sheet_print::available() {
            if ui.button("Print…").clicked()
                && let Err(e) = crate::sheet_print::print(&sheet)
            {
                self.sync_ui.message = Some(e);
            }
        } else {
            ui.label(RichText::new("This system offers no print dialog to TaskDeck: copy the sheet by hand.").color(Color32::from_white_alpha(160)));
        }
        drop(sheet);
        ui.add_space(20.0);
        if !self.sync_ui.sheet_checked {
            ui.label("Type the sheet's groups back to check you have them:");
            crate::secret_field::show(ui, "sheet_typed", &mut self.sync_ui.sheet_typed, true, |e| e.desired_width(560.0).desired_rows(3));
            ui.horizontal(|ui| {
                if ui.button("Check").clicked() {
                    let typed = std::mem::replace(&mut self.sync_ui.sheet_typed, zeroize::Zeroizing::new(String::new()));
                    match self.sync_ui.flow.as_mut().map(|f| deck_sync::confirm_sheet(f, typed)) {
                        Some(Ok(())) => self.sync_ui.sheet_checked = true,
                        Some(Err(e)) => self.sync_ui.message = Some(sync_error("The typed sheet does not match", &e)),
                        None => {}
                    }
                }
                if ui.button("Cancel").clicked() {
                    self.sync_ui.flow = None;
                    self.sync_ui.resetting = false;
                }
            });
            if let Some(message) = &self.sync_ui.message {
                ui.label(RichText::new(message.clone()).color(PLANNER_BEHIND_COLOR));
            }
        } else {
            ui.label("The sheet matches.");
            ui.horizontal(|ui| {
                if ui.button(if self.sync_ui.resetting { "Create the new board" } else { "Create the board" }).clicked()
                    && let Some(flow) = self.sync_ui.flow.take()
                {
                    self.sync_ui.message = None;
                    self.sync_flows.finish_create(flow);
                    self.sync_ui.busy = Some(if self.sync_ui.resetting { "Creating the new board and closing the old one…" } else { "Creating the board on the relay…" });
                }
                if ui.button("Cancel").clicked() {
                    self.sync_ui.flow = None;
                    self.sync_ui.resetting = false;
                }
            });
        }
    }

    /// The recovery-key change (`device.md` §18.5): the current sheet typed
    /// and checked, then the new sheet shown (printed through the system's
    /// dialog, never a file) and retyped, then the change; the window is
    /// excluded from capture throughout (DEV-PAIR-001's rule).
    fn recovery_change_sheet(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Change the recovery key").size(22.0));
        ui.add_space(8.0);
        if !self.sync_ui.change_current_ok {
            ui.label("Type the groups of the current recovery sheet:");
            crate::secret_field::show(ui, "sheet_typed", &mut self.sync_ui.sheet_typed, true, |e| e.desired_width(560.0).desired_rows(3));
            ui.horizontal(|ui| {
                if ui.button("Check").clicked() {
                    let typed = std::mem::replace(&mut self.sync_ui.sheet_typed, zeroize::Zeroizing::new(String::new()));
                    match self.sync_ui.change.as_mut().map(|f| deck_sync::confirm_current_sheet(f, typed)) {
                        Some(Ok(())) => {
                            self.sync_ui.change_current_ok = true;
                            self.sync_ui.message = None;
                        }
                        Some(Err(e)) => self.sync_ui.message = Some(sync_error("This is not the current recovery sheet", &e)),
                        None => {}
                    }
                }
                if ui.button("Cancel").clicked() {
                    self.sync_ui.change = None;
                }
            });
            if let Some(message) = &self.sync_ui.message {
                ui.label(RichText::new(message.clone()).color(PLANNER_BEHIND_COLOR));
            }
            return;
        }
        let Some(flow) = self.sync_ui.change.as_ref() else { return };
        let sheet = flow.sheet();
        let big = FontId::new(30.0, FontFamily::Name("space".into()));
        ui.label("The new recovery sheet. Print it twice or write it down; the old sheet stops working once the change is done.");
        ui.add_space(16.0);
        ui.add(egui::Label::new(RichText::new(sheet.seed_groups.as_str()).font(big)).selectable(false));
        ui.add_space(12.0);
        ui.label(format!("Relay address: {}", sheet.relay_address));
        ui.label(format!("Recovery key: {}", sheet.recovery_fp));
        ui.label(format!("Date: {}", sheet.date));
        ui.add_space(12.0);
        if crate::sheet_print::available() {
            if ui.button("Print…").clicked()
                && let Err(e) = crate::sheet_print::print(&sheet)
            {
                self.sync_ui.message = Some(e);
            }
        } else {
            ui.label(RichText::new("This system offers no print dialog to TaskDeck: copy the sheet by hand.").color(Color32::from_white_alpha(160)));
        }
        drop(sheet);
        ui.add_space(20.0);
        if !self.sync_ui.sheet_checked {
            ui.label("Type the new sheet's groups back to check you have them:");
            crate::secret_field::show(ui, "sheet_typed", &mut self.sync_ui.sheet_typed, true, |e| e.desired_width(560.0).desired_rows(3));
            ui.horizontal(|ui| {
                if ui.button("Check").clicked() {
                    let typed = std::mem::replace(&mut self.sync_ui.sheet_typed, zeroize::Zeroizing::new(String::new()));
                    match self.sync_ui.change.as_mut().map(|f| deck_sync::confirm_new_sheet(f, typed)) {
                        Some(Ok(())) => self.sync_ui.sheet_checked = true,
                        Some(Err(e)) => self.sync_ui.message = Some(sync_error("The typed sheet does not match", &e)),
                        None => {}
                    }
                }
                if ui.button("Cancel").clicked() {
                    self.sync_ui.change = None;
                }
            });
        } else {
            ui.label("The sheet matches.");
            ui.horizontal(|ui| {
                if ui.button("Change the recovery key").clicked()
                    && let Some(flow) = self.sync_ui.change.take()
                {
                    self.sync_ui.message = None;
                    self.sync_ui.sheet_checked = false;
                    self.sync_flows.finish_recovery_change(flow);
                    self.sync_ui.busy = Some("Changing the recovery key…");
                }
                if ui.button("Cancel").clicked() {
                    self.sync_ui.change = None;
                    self.sync_ui.sheet_checked = false;
                }
            });
        }
        if let Some(message) = &self.sync_ui.message {
            ui.label(RichText::new(message.clone()).color(PLANNER_BEHIND_COLOR));
        }
    }

    fn pairing_sheet(&mut self, ui: &mut Ui) {
        let Some(device) = self.board.device().cloned() else { return };
        let state = device.status().pairing;
        let big = FontId::new(30.0, FontFamily::Name("space".into()));
        ui.label(RichText::new("Pair a device").size(22.0));
        ui.add_space(8.0);
        if let Some(sheet) = &self.sync_ui.pair_sheet {
            ui.label("On the new device, choose Join a board and type:");
            ui.add_space(12.0);
            pairing_codes(ui, &sheet.address_display, sheet.code_display.as_str(), &FontFamily::Name("space".into()));
        }
        ui.add_space(16.0);
        ui.label(deck_sync::pairing_line(&state));
        if let deck_sync::PairState::ShowSas { digits } = &state {
            ui.label(RichText::new(digits.clone()).font(big));
            if ui.button("The new device accepted the digits").clicked()
                && let Err(e) = deck_sync::pair_confirm(&device)
            {
                self.sync_ui.message = Some(sync_error("The pairing was not confirmed", &e));
            }
        }
        if ui.button("Cancel").clicked() {
            let _ = deck_sync::pair_cancel(&device);
            self.sync_ui.pair_sheet = None;
        }
    }

    /// The menu bar's word on sync, when the board is synced.
    fn sync_indicator(&mut self, ui: &mut Ui) {
        let Some(device) = self.board.device() else { return };
        let status = device.status();
        let Some(engine) = status.engine.as_ref().filter(|_| status.mode == taskdeck_device::Mode::Synced) else { return };
        let (text, color) = match engine.session {
            taskdeck_sync::SessionState::Live if engine.queued == 0 => ("● synced".to_string(), Color32::from_rgb(120, 190, 140)),
            taskdeck_sync::SessionState::Live => (format!("↑ {} sending…", engine.queued), PLANNER_BEHIND_COLOR),
            _ if engine.queued > 0 => (format!("○ offline · {} waiting", engine.queued), PLANNER_BEHIND_COLOR),
            _ => ("○ offline".to_string(), Color32::from_white_alpha(120)),
        };
        ui.add_space(12.0);
        ui.label(RichText::new(text).color(color)).on_hover_text(deck_sync::sync_line(engine, chrono::Utc::now().timestamp_millis()));
    }

    /// Add an undated, unplanned task from the tray's quick-add field. It lands
    /// in the tray ready to be dragged onto an hour, which is the fast way to
    /// plan: empty your head into the tray first, then place what you find.
    fn commit_planner_quick_add(&mut self) {
        let name = self.planner_quick_add_input.trim().to_string();
        if name.is_empty() {
            return;
        }
        self.planner_quick_add_input.clear();
        // Undated, with the middle horizon — the same shape the New Task
        // dialog's default makes, so where a task was typed doesn't change
        // what it is (`Board::apply`).
        self.apply_or_report(board::Command::QuickAdd { name, deadline: None });
    }

    /// Open the in-place title editor on `id`.
    ///
    /// `created` marks an item that was *just* made by the gesture opening the
    /// editor. It decides only what Escape means: for a fresh item Escape takes
    /// the item away with the edit, which is what "I dragged that out by
    /// accident" needs; for a rename it only puts the old name back.
    fn begin_planner_naming(&mut self, id: u64, created: bool) {
        self.planner_naming = Some(id);
        self.planner_naming_created = created;
        self.planner_naming_focus = true;
        self.planner_name_input = self
            .board.items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.name.clone())
            .unwrap_or_default();
    }

    /// Keep the typed title. Enter does this, and so does clicking away from
    /// the field or leaving the day — everything except Escape.
    ///
    /// An untitled block would be a mystery rectangle, so an empty name falls
    /// back to a placeholder rather than being stored blank. The block still
    /// holds a real decision — the slot it was dragged out on — so committing
    /// it unnamed keeps that; Escape is the way to say you meant neither.
    fn commit_planner_naming(&mut self) {
        let Some(id) = self.planner_naming.take() else { return };
        let typed = self.planner_name_input.trim().to_string();
        self.planner_name_input.clear();
        let created = std::mem::take(&mut self.planner_naming_created);

        // Nothing typed keeps what the item has — the placeholder the board
        // gave a fresh block, or the old name on a rename.
        let unchanged = typed.is_empty() || self.board.item(id).is_none_or(|item| item.name == typed);
        if !unchanged {
            self.apply_or_report(board::Command::Rename { id, name: typed });
        }
        if created {
            self.board.release_hold();
        }
    }

    /// Throw the title edit away — Escape.
    ///
    /// A rename goes back to the name the item already had. A *just-created*
    /// item goes away entirely, and without a confirmation: it is seconds old,
    /// the only thing in it is the slot an accidental drag gave it, and Escape
    /// is the key everyone reaches for to undo the last thing they did. Items
    /// any older than that are only ever deleted through the footer, which
    /// asks first.
    fn discard_planner_naming(&mut self) {
        let Some(id) = self.planner_naming.take() else { return };
        let created = std::mem::take(&mut self.planner_naming_created);
        self.planner_name_input.clear();

        if created {
            self.forget_active_thing(id);
            self.board.release_hold();
        }
    }

    /// The planner window: the day's masthead across the top, a tray of things
    /// still wanting a slot on the left, the day's timeline on the right, and a
    /// footer that reports the load and edits whatever is selected.
    ///
    /// This is the only per-day view. Clicking a calendar day used to raise a
    /// separate popup that listed the day and offered a "Plan day" button to
    /// hand over to *this* window — two views of one day, one of which could
    /// only read it. The list is now the timeline, the popup's per-item
    /// complete/delete is the footer, its `Task+`/`Event+` buttons are the
    /// create gesture, and its day text is the masthead.
    fn show_planner(&mut self, ctx: &Context) {
        if !self.planner_flag {
            return;
        }

        // Sized from the viewport rather than fixed: the planner wants as much of
        // the day on screen at once as it can get, and the viewport is a
        // different number of points on every machine (see `apply_ui_scale`).
        //
        // The insets are what is left of the window around it — enough to show
        // that something is behind it, and no more. They were three times this,
        // and the ceilings were low enough to bind on an ordinary screen, so the
        // planner sat in the middle of a large window showing two thirds of a
        // day with a wide margin of calendar around it.
        let viewport = ctx.viewport_rect();
        let width = (viewport.width() - PLANNER_WINDOW_INSET.x).clamp(640.0, 2000.0);
        let height = (viewport.height() - PLANNER_WINDOW_INSET.y).clamp(380.0, 1500.0);

        // Captured *before* the body runs. Both editors clear their own flag
        // the instant they finish, and the keystroke that finished them is
        // still in this frame's input — so asking "is an editor open?" after
        // the fact answers "no" on exactly the frame that matters, and the
        // Enter that closed one falls straight through to the shortcut that
        // re-opens it.
        let naming_owned_frame = self.planner_naming.is_some();
        let due_editor_owned_frame = self.planner_due_edit.is_some();

        // No title bar: the masthead names the day far better than a window
        // caption could, and it is the day popup's one keepsake. Closing is the
        // masthead's own ✕, or Escape.
        egui::Window::new("day_planner")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .default_size(vec2(width, height))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.set_height(height);

                self.planner_masthead(ui);
                ui.separator();

                // Measured rather than guessed: the masthead's height depends on
                // the font metrics of a 50-point face and on the UI scale, and a
                // constant that disagreed with either would push the footer off
                // the bottom of the window on someone else's display.
                let body_height = (ui.available_height() - PLANNER_INSPECTOR_HEIGHT - 14.0).max(160.0);

                ui.horizontal_top(|ui| {
                    self.planner_tray(ui, body_height);
                    ui.add_space(8.0);
                    self.planner_timeline(ui, body_height);
                });

                ui.separator();
                self.planner_footer(ui);
            });

        // Drawn after the planner so it stacks on top of it.
        self.show_due_editor(ctx);

        // The due editor answers Enter and Escape itself; the planner's keys
        // stand down for the whole frame it owned.
        if !due_editor_owned_frame {
            self.handle_planner_keys(ctx, naming_owned_frame);
        }

        // A drag released outside the timeline (or outside the window entirely)
        // must not leave a gesture stuck to the pointer.
        if self.planner_drag.is_some() && !ctx.input(|i| i.pointer.any_down()) {
            self.planner_drag = None;
        }
    }

    /* ───────────────────────── The keyboard ─────────────────────────
     *
     * One rule, and everything follows from it: **the topmost open thing owns
     * the keyboard.** With nothing open the menu keys below are live; open the
     * planner and its own keys take over (arrows, T, U, Del, 1–3); open
     * something over the planner and that owns them instead
     * (`modal_over_planner`). Each window closes on the key that opened it and
     * on Escape, so nothing is a one-way door.
     *
     * That is why `T` can mean "new task" out here and "today" inside the
     * planner without ambiguity: they are never live at the same time, and each
     * is the obvious mnemonic on its own screen.
     *
     * Plain letters mean a text field must never be able to see them — typing
     * "Plan the trip" into the notepad would otherwise open the planner — so
     * every one of these stands down for keyboard focus.
     */

    /// The menu bar's shortcuts: one letter per window, live only when nothing
    /// is open over the calendar.
    fn handle_menu_keys(&mut self, ctx: &Context, modal_owned_frame: bool) {
        // A focused text field owns every letter it can see: the notepad, and
        // any field inside a window that is already open.
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        // Something was open when the frame began, and it answers for itself —
        // including closing on its own letter again. `modal_owned_frame` rather
        // than a live check: the window that just closed on this very keypress
        // would otherwise be reopened by it a few lines below.
        if modal_owned_frame {
            return;
        }

        let (planner, archive, settings, task, event) = ctx.input(|i| {
            (
                i.key_pressed(Key::P),
                i.key_pressed(Key::A),
                i.key_pressed(Key::S),
                i.key_pressed(Key::T),
                i.key_pressed(Key::E),
            )
        });

        if planner {
            self.open_planner(self.planner_day);
        }
        if archive {
            self.toggle_archive();
        }
        if settings {
            self.settings_flag = true;
        }
        if task {
            self.new_task_flag = true;
            self.dialog_wants_focus = true;
        }
        if event {
            self.new_event_flag = true;
            self.dialog_wants_focus = true;
        }
    }

    /// Escape, and the letter that opened it, for the two windows that answer
    /// no keys of their own.
    ///
    /// Settings and the create dialogs used to be closable only by aiming at a
    /// button, which is a strange thing to be true of an app where every other
    /// overlay answers Escape.
    fn handle_overlay_close_keys(&mut self, ctx: &Context) {
        // The colour-scheme stack and the map picker live inside Settings and
        // have their own Cancel semantics; Escape must not pull the sheet out
        // from under them.
        if self.error_flag
            || self.color_picker_flag
            || self.coordinates_map_flag
            || self.user_wants_to_complete_task_flag
            || self.user_wants_to_delete_task_flag
        {
            return;
        }

        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        let typing = ctx.egui_wants_keyboard_input();

        if self.settings_flag && (escape || (!typing && ctx.input(|i| i.key_pressed(Key::S)))) {
            self.settings_flag = false;
        }
        // Escape only, and no toggle letter: these hold a half-typed name, and
        // the letter would be part of it. Escape abandons the draft, which is
        // what Cancel does and what Escape means everywhere else in the app.
        if escape {
            self.new_task_flag = false;
            self.new_event_flag = false;
        }
    }

    /// Keyboard shortcuts for the planner.
    ///
    /// Planning a week is a lot of "next day, look, next day", so the day
    /// stepper is on the arrow keys and the whole thing can be driven without
    /// aiming at a button. Everything here is suppressed while a text field has
    /// focus — the title editor and the tray's quick-add both want plain
    /// letters and arrows for themselves.
    fn handle_planner_keys(&mut self, ctx: &Context, naming_owned_frame: bool) {
        // Something is stacked on top of the planner — a confirmation, an error,
        // the settings window. The keys belong to it, not to the day underneath.
        if self.modal_over_planner() {
            return;
        }

        // The due editor is a mode of its own: it answers Enter/Escape itself
        // (see `show_due_editor`), and stepping the day underneath it with the
        // arrow keys would be edited-task roulette.
        if self.planner_due_edit.is_some() {
            return;
        }

        // Escape backs out one level at a time: first out of a title edit —
        // throwing it away, and taking a just-created item with it — then out
        // of the planner. Closing straight from the editor would be a surprise
        // mid-sentence, so this one runs even while typing.
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.planner_naming.is_some() {
                self.discard_planner_naming();
            } else {
                self.close_planner();
            }
            return;
        }

        // The title editor owns the keyboard for every frame it was open at the
        // start of: Enter belongs to it, and the letter shortcuts are letters
        // someone is typing. `naming_owned_frame` rather than a live check,
        // because Enter *commits* during the draw — by the time this runs the
        // flag is already clear, and the same Enter would re-open the editor
        // over the name just typed. (Escape is handled above, so backing out
        // still works while typing.)
        if naming_owned_frame || self.planner_naming.is_some() {
            return;
        }

        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let (previous, next, today, rename, delete, unplan, close, reflow) = ctx.input(|i| {
            (
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::T),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                i.key_pressed(Key::U),
                i.key_pressed(Key::P),
                i.key_pressed(Key::R),
            )
        });

        // The masthead's Reflow. A no-op on any day but today, and on a day
        // with nothing behind — so the key is safe to press on reflex.
        if reflow {
            self.reflow_day(self.planner_day);
        }

        // What a drag makes, on the number row — the switch is at the far right
        // of the masthead and choosing with it costs a round trip across the
        // window for something you change constantly while filling in a day.
        // In the order the switch reads, left to right.
        for (key, kind) in [
            (Key::Num1, planner::CreateKind::Task),
            (Key::Num2, planner::CreateKind::Event),
            (Key::Num3, planner::CreateKind::Routine),
        ] {
            if ctx.input(|i| i.key_pressed(key)) {
                self.planner_create_kind = kind;
            }
        }

        // The same key that opened it closes it, so `P` is a toggle from both
        // sides rather than a one-way door with Escape as the only way out.
        if close {
            self.close_planner();
            return;
        }

        if previous {
            let day = self.planner_day.pred_opt().unwrap_or(self.planner_day);
            self.planner_go_to_day(day);
        }
        if next {
            let day = self.planner_day.succ_opt().unwrap_or(self.planner_day);
            self.planner_go_to_day(day);
        }
        if today {
            self.planner_go_to_day(self.date.date_naive());
        }

        let Some(id) = self.planner_selection else { return };
        if rename {
            self.begin_planner_naming(id, false);
        }
        if unplan {
            // The same adaptive un-book as the footer's button: the clicked
            // block if one is selected, the whole plan otherwise.
            match self.planner_selected_session {
                Some(index) => self.remove_session(id, index),
                None => self.unplan_item(id),
            }
        }
        if delete {
            // Through the same confirmation the buttons raise: a keystroke is
            // easier to hit by accident than a button is.
            self.confirm_delete_task = Some(id);
            self.user_wants_to_delete_task_flag = true;
        }
    }

    /// The masthead: which day this is, how to get to another one, and what a
    /// new gesture on the timeline will make.
    ///
    /// The day text — the date in the body face over the weekday in 50-point
    /// Anton — is lifted unchanged from the calendar's day popup, negative
    /// spacing and all. It is the one piece of that window worth keeping: it
    /// names the day from across the room, which is the whole premise of an
    /// always-on calendar.
    fn planner_masthead(&mut self, ui: &mut Ui) {
        let today = self.date.date_naive();
        let (weekday, full_date) = utilities::format_date(self.planner_day);

        // One row, three groups, each free to be as tall as it needs: the row's
        // `Align::Center` puts them on a shared centre line. An earlier version
        // nudged each group down with its own `add_space` and they ended up on
        // three different heights — the arrows near the top, "Today" floating in
        // the middle of nothing, and the right-hand column lower than the date
        // it was supposed to sit beside.
        // The window frame's own margin is a few points, which put the stepper
        // and the ✕ hard into the corners of the window — a button whose edge
        // is the window's edge reads as an accident. The masthead pays for its
        // own margin instead, top and both sides.
        ui.add_space(PLANNER_EDGE_MARGIN * 0.5);
        ui.horizontal(|ui| {
            ui.add_space(PLANNER_EDGE_MARGIN);

            // The stepper stacks so it stands beside the two-line day text
            // rather than stretching the masthead.
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("◀").size(18.0)).on_hover_text("Previous day  (←)").clicked() {
                        let day = self.planner_day.pred_opt().unwrap_or(self.planner_day);
                        self.planner_go_to_day(day);
                    }
                    if ui.button(RichText::new("▶").size(18.0)).on_hover_text("Next day  (→)").clicked() {
                        let day = self.planner_day.succ_opt().unwrap_or(self.planner_day);
                        self.planner_go_to_day(day);
                    }
                });
                ui.add_space(4.0);
                let jump = ui.add_enabled(
                    self.planner_day != today,
                    Button::new(RichText::new("Today").size(PLANNER_META_SIZE)).min_size(vec2(74.0, 0.0)),
                );
                if jump.on_hover_text("Jump to today  (T)").clicked() {
                    self.planner_go_to_day(today);
                }
            });

            ui.add_space(18.0);

            // ── The day popup's headline, kept exactly as it was ──────────
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(full_date);
                    if self.planner_day == today {
                        ui.label(
                            RichText::new("· today")
                                .size(PLANNER_META_SIZE)
                                .color(Color32::from_white_alpha(150)),
                        );
                    }
                });
                ui.add_space(-9.0);
                ui.add(
                    Label::new(
                        RichText::new(weekday)
                            .font(FontId::new(PLANNER_WEEKDAY_SIZE, FontFamily::Name("anton".into()))),
                    )
                    .selectable(false),
                );
            });

            // Close, the create-kind toggle, and the day's load sit at the far
            // right, so the eye lands on the date first.
            //
            // One row, not a stacked pair. A column of two nested inside a
            // centred row does not centre as a block — egui aligns it from the
            // row's middle and it grows downwards from there, which put the
            // toggle below the bottom of the 50-point weekday it was supposed to
            // sit beside. All three fit on a line at any width the planner
            // opens at, so there is nothing to stack.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Space first: in a right-to-left row this is the gap between
                // the button and the window edge.
                ui.add_space(PLANNER_EDGE_MARGIN);
                if ui
                    .add(
                        Button::new(RichText::new("✕").size(PLANNER_META_SIZE))
                            .min_size(vec2(30.0, 30.0))
                            .corner_radius(CornerRadius::same(8)),
                    )
                    .on_hover_text("Close  (Esc)")
                    .clicked()
                {
                    self.close_planner();
                }

                ui.add_space(18.0);

                // Right-to-left, so Task reads first. The old third kind here
                // was Deadline; the footer's due editor made a due time an
                // attribute you set rather than a thing you draw, and the mode
                // went with it. Routine is a different third thing entirely —
                // not a time you record but a claim that repeats.
                ui.selectable_value(&mut self.planner_create_kind, planner::CreateKind::Routine, RichText::new("Routine").size(PLANNER_META_SIZE))
                    .on_hover_text("Time that is spoken for every week — sleep, meals, the commute  (3)");
                ui.selectable_value(&mut self.planner_create_kind, planner::CreateKind::Event, RichText::new("Event").size(PLANNER_META_SIZE))
                    .on_hover_text("Something that happens then  (2)");
                ui.selectable_value(&mut self.planner_create_kind, planner::CreateKind::Task, RichText::new("Task").size(PLANNER_META_SIZE))
                    .on_hover_text("Time set aside to work on something  (1)");
                ui.label(
                    RichText::new("New:")
                        .size(PLANNER_META_SIZE)
                        .color(Color32::from_white_alpha(150)),
                )
                .on_hover_text("What a drag makes  (1 · 2 · 3)");

                ui.add_space(24.0);

                ui.label(
                    RichText::new(self.planner_day_summary())
                        .size(PLANNER_META_SIZE)
                        .color(Color32::from_white_alpha(190)),
                )
                .on_hover_text("Overlapping blocks counted once");

                // An all-day thing off a subscribed calendar is named here
                // rather than drawn on the timeline: one drawn as a block
                // would claim the whole day and bury everything in it (§23).
                let bands = self.subscribed_all_day();
                if !bands.is_empty() {
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(bands)
                            .size(PLANNER_META_SIZE)
                            .color(Color32::from_white_alpha(140)),
                    )
                    .on_hover_text("All day, from a subscribed calendar");
                }

                // Work booked before the now-line and not ticked off is the
                // day running late, and it gets one verb: slide what is left
                // down past now, in order, around the events and routines.
                // Only today can be behind — no other day has a now.
                let behind = self.planner_behind_minutes(self.planner_day);
                if behind > 0 {
                    ui.add_space(18.0);
                    if ui
                        .add(Button::new(RichText::new("Reflow").size(PLANNER_META_SIZE)))
                        .on_hover_text("Push what is unfinished past now, in order, around events and routines  (R)")
                        .clicked()
                    {
                        self.reflow_day(self.planner_day);
                    }
                    ui.label(
                        RichText::new(format!("{} behind", planner::format_duration(behind as u32)))
                            .size(PLANNER_META_SIZE)
                            .color(PLANNER_BEHIND_COLOR),
                    )
                    .on_hover_text("Booked work that is already behind the now-line");
                }
            });
        });
    }

    /// "3h 30m planned · 4 blocks · 2 due" for the day being shown.
    fn planner_day_summary(&self) -> String {
        let entries = self.planner_entries();

        // Routines are counted apart from planned work, and this is the number
        // the whole feature exists to make honest. Folding nine hours of sleep
        // and meals into "planned" would make every day read as full; leaving
        // them out of the day altogether — which is what happened before there
        // was anywhere to put them — makes a day with four genuinely free hours
        // claim thirteen.
        let (routine, planned): (Vec<_>, Vec<_>) =
            entries.iter().partition(|entry| entry.routine);
        let placements: Vec<_> = planned.iter().map(|e| e.placement).collect();
        let summary = planner::summarize(&placements);
        let routine_placements: Vec<_> = routine.iter().map(|e| e.placement).collect();
        let routine_summary = planner::summarize(&routine_placements);

        // What the day has already been spent on, counted separately: it is
        // not "planned" any more, and adding it into that figure would make a
        // finished day look like a day with everything still ahead of it.
        let ghost_placements: Vec<_> =
            self.planner_ghosts.iter().map(|ghost| ghost.placement).collect();
        let done = planner::summarize(&ghost_placements);

        // One wording, shared with the phone view's masthead.
        planner::summary_text(summary, routine_summary, done)
    }

    /// The footer: controls for whatever is selected on the timeline, and the
    /// day's load when nothing is.
    ///
    /// The controls used to be a button strip drawn inside the block itself,
    /// which was wrong twice over: a 15-minute block has no room for three
    /// buttons, and the block's own drag target is registered over the same
    /// pixels and ate the clicks. A row of its own also gives importance
    /// somewhere to live — a task created by dragging on the timeline was
    /// previously stuck at the default with no way to change it without going
    /// through the task list.
    ///
    /// It sits below the timeline rather than above it because the row is only
    /// occupied some of the time: at the bottom, an empty one costs nothing and
    /// a full one doesn't push the day the user is aiming at.
    fn planner_footer(&mut self, ui: &mut Ui) {
        // While the title editor is open the footer says what the two keys that
        // close it will do, rather than offering controls that would take the
        // field's focus — and end the edit — the moment one was clicked. Escape
        // meaning "discard" is not guessable, so it is spelled out.
        if self.planner_naming.is_some() {
            let escape = if self.planner_naming_created {
                "Esc throws it away"
            } else {
                "Esc keeps the old name"
            };
            ui.horizontal(|ui| {
                ui.set_min_height(PLANNER_INSPECTOR_HEIGHT);
                ui.add_space(PLANNER_EDGE_MARGIN);
                ui.label(
                    RichText::new("Naming")
                        .size(PLANNER_FINE_SIZE)
                        .color(Color32::from_white_alpha(140)),
                );
                ui.label(
                    RichText::new(format!("Enter keeps it  ·  {escape}"))
                        .size(PLANNER_META_SIZE)
                        .color(Color32::from_white_alpha(190)),
                );
            });
            return;
        }

        let Some(id) = self.planner_selection else {
            self.planner_idle_footer(ui);
            return;
        };

        let Some(item) = self.board.items.iter().find(|item| item.id == id) else {
            // The selection outlived its item — completing or deleting one from
            // this very row is the usual way. Drop it and show the hints.
            self.planner_selection = None;
            self.planner_idle_footer(ui);
            return;
        };

        // A stale session index (the block was just removed or the selection
        // moved to another task) must not address someone else's session.
        let session = self
            .planner_selected_session
            .filter(|index| *index < item.sessions.len());
        self.planner_selected_session = session;

        // Copy out what the row needs; the closure below takes `&mut self`.
        let name = item.name.clone();
        let is_event = item.is_event;
        let mut recurrence = item.recurrence;
        let is_routine = recurrence.is_some();
        let is_planned = item.is_planned();
        let selected_session = session.and_then(|index| item.sessions.get(index).copied());
        let block_count = item.sessions.len();
        let planned_total = item.planned_minutes();
        let duration = item.duration_minutes;
        let deadline = item.deadline;
        let mut importance = item.importance;
        let mut time_importance = item.time_importance;

        let shown_day = self.planner_day;
        let mut complete = false;
        let mut delete = false;
        let mut unplan = false;
        let mut add_block = false;
        let mut rename = false;
        let mut changed = false;
        let mut new_duration: Option<u32> = None;
        let mut open_due_editor = false;

        ui.horizontal(|ui| {
            ui.set_min_height(PLANNER_INSPECTOR_HEIGHT);
            ui.add_space(PLANNER_EDGE_MARGIN);
            ui.label(
                RichText::new(match (is_routine, is_event) {
                    (true, _) => "Routine",
                    (_, true) => "Event",
                    _ => "Task",
                })
                .size(PLANNER_FINE_SIZE)
                .color(Color32::from_white_alpha(140)),
            );
            ui.label(RichText::new(&name).size(PLANNER_NAME_SIZE).strong());

            // When it runs: the clicked block's span, or the plan in aggregate.
            if let Some(rule) = recurrence {
                ui.label(
                    RichText::new(format!(
                        "{}–{}",
                        planner::format_minutes(rule.start_minutes),
                        planner::format_minutes(rule.start_minutes + rule.minutes as i32)
                    ))
                    .size(PLANNER_META_SIZE)
                    .color(Color32::from_white_alpha(180)),
                )
                .on_hover_text("Moving the block moves it on every day it falls on");
            } else if is_event {
                if let Some(anchor) = item_anchor_text(deadline, duration) {
                    ui.label(RichText::new(anchor).size(PLANNER_META_SIZE).color(Color32::from_white_alpha(180)));
                }
            } else if let Some(block) = selected_session {
                ui.label(
                    RichText::new(format!(
                        "{}–{}",
                        block.start.format("%H:%M"),
                        (block.start + Duration::minutes(block.minutes as i64)).format("%H:%M")
                    ))
                    .size(PLANNER_META_SIZE)
                    .color(Color32::from_white_alpha(180)),
                );
            } else if block_count > 1 {
                ui.label(
                    RichText::new(format!(
                        "{} in {} blocks",
                        planner::format_duration(planned_total),
                        block_count
                    ))
                    .size(PLANNER_META_SIZE)
                    .color(Color32::from_white_alpha(180)),
                );
            }

            // How long this takes, as a control rather than as text. For a task
            // it is the estimate — something you know about the work before you
            // know where it goes; each block's own length is set by dragging its
            // bottom edge. For an event it is simply the block's length.
            new_duration = self.planner_duration_picker(
                ui,
                recurrence.map_or(duration, |rule| Some(rule.minutes)),
                is_event || is_routine,
                // Only a routine's length is capped at midnight; an event may
                // run past it and is offered every length (the owner, v2.0.1).
                recurrence.map(|rule| rule.start_minutes),
            );
            // An event's end, next to its length: set it and the length follows.
            if let (true, Some(at), Some(length)) = (is_event, deadline, duration) {
                let start = at.hour() as i32 * 60 + at.minute() as i32;
                if let Some(minutes) = self.planner_ends_picker(ui, start, length) {
                    new_duration = Some(minutes);
                }
            }

            // The due editor's door. A planned slot is when you will *work on*
            // this; the deadline is when it is *owed* — and it is finally an
            // attribute you set, not a thing you had to create. The absence of
            // this one control is what used to force the create-a-deadline,
            // unplan, replan dance.
            if !is_event && !is_routine {
                let due_text = match deadline {
                    Some(deadline) => format!("due {} ▾", deadline.format("%a %d %b %H:%M")),
                    None => "no deadline ▾".to_string(),
                };
                let due_button = Button::new(
                    RichText::new(due_text)
                        .size(PLANNER_META_SIZE)
                        .color(if deadline.is_some() {
                            Color32::from_white_alpha(220)
                        } else {
                            Color32::from_white_alpha(130)
                        }),
                );
                if ui
                    .add(due_button)
                    .on_hover_text("When it's due. Click to change.")
                    .clicked()
                {
                    open_due_editor = true;
                }
            }

            if ui
                .button(RichText::new("✎").size(PLANNER_META_SIZE))
                .on_hover_text("Rename  (Enter, or double-click)")
                .clicked()
            {
                rename = true;
            }

            // The one knob a task's ranking asks for — and which question it is
            // depends on whether the task is dated. With a deadline, timing
            // comes from the date and the knob is *severity*: how bad is
            // missing it. Without one, the knob is the *horizon*: roughly how
            // soon this should happen. (Events take their colour from being
            // events and are ordered by time; neither question applies.)
            if is_routine {
                ui.add_space(10.0);
                if let Some(rule) = recurrence.as_mut() {
                    if planner_weekday_row(ui, rule, shown_day) {
                        changed = true;
                    }
                }
            } else if !is_event {
                ui.add_space(10.0);
                if deadline.is_some() {
                    let level = importance.get_or_insert(PLANNER_NEW_TASK_IMPORTANCE);
                    ui.label(RichText::new("Severity:").size(PLANNER_META_SIZE))
                        .on_hover_text("How bad is missing the deadline?");
                    ComboBox::from_id_salt("planner_importance")
                        .selected_text(
                            RichText::new(IMPORTANCE[(*level as usize).min(IMPORTANCE.len() - 1)])
                                .size(PLANNER_META_SIZE),
                        )
                        .show_ui(ui, |ui| {
                            for (index, label) in IMPORTANCE.iter().enumerate() {
                                if ui
                                    .selectable_value(level, index as u8, RichText::new(*label).size(PLANNER_META_SIZE))
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                } else {
                    let level = time_importance.get_or_insert(PLANNER_NEW_TASK_HORIZON);
                    ui.label(RichText::new("Horizon:").size(PLANNER_META_SIZE))
                        .on_hover_text("How soon should this happen?");
                    ComboBox::from_id_salt("planner_horizon")
                        .selected_text(
                            RichText::new(HORIZON[(*level as usize).min(HORIZON.len() - 1)])
                                .size(PLANNER_META_SIZE),
                        )
                        .show_ui(ui, |ui| {
                            for index in HORIZON_DISPLAY_ORDER {
                                if ui
                                    .selectable_value(
                                        level,
                                        index,
                                        RichText::new(HORIZON[index as usize]).size(PLANNER_META_SIZE),
                                    )
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(PLANNER_EDGE_MARGIN);
                if ui
                    .button(RichText::new("✗ Delete").size(PLANNER_META_SIZE))
                    .on_hover_text("Delete  (Del)")
                    .clicked()
                {
                    delete = true;
                }
                // Only a task can be completed. Completing means "this is done,
                // file it in the archive", and an event is not work you finish
                // — it is a time that arrives and passes on its own. Offering
                // the ✓ on one asked a question with no answer, and made the
                // archive read as if the user had *done* their dentist
                // appointment. An event that shouldn't be there is deleted.
                // Only a task can be completed. A routine has no ✓ for the
                // same reason an event has none, one step further along: there
                // is no state in which sleeping every night is *done*.
                if !is_event
                    && !is_routine
                    && ui
                        .button(RichText::new("✓ Complete").size(PLANNER_META_SIZE))
                        .on_hover_text("Finish it; it goes to the archive")
                        .clicked()
                {
                    complete = true;
                }
                // One un-book button that names what it will actually do: the
                // clicked block when one is selected, the whole plan otherwise.
                if !is_event && !is_routine && is_planned {
                    let (label, hover) = if session.is_some() {
                        ("↩ Remove block", "Free this block  (U)")
                    } else {
                        ("↩ Unplan", "Free every block  (U)")
                    };
                    if ui
                        .button(RichText::new(label).size(PLANNER_META_SIZE))
                        .on_hover_text(hover)
                        .clicked()
                    {
                        unplan = true;
                    }
                }
                if !is_event
                    && !is_routine
                    && ui
                        .button(RichText::new("+ Block").size(PLANNER_META_SIZE))
                        .on_hover_text("Another block on this day")
                        .clicked()
                {
                    add_block = true;
                }
            });
        });

        if let Some(minutes) = new_duration {
            self.set_item_duration(id, minutes);
        }

        if changed {
            // The row edited copies; say which knob moved. Importance drives
            // both the task order and the palette colour, and `apply` rebuilds
            // the calendar and task list for it.
            if let Some(rule) = recurrence {
                self.apply_or_report(board::Command::SetRepeat { id, days: rule.days, day: shown_day });
            } else if deadline.is_some() {
                if let Some(level) = importance {
                    self.apply_or_report(board::Command::SetSeverity { id, level });
                }
            } else if let Some(level) = time_importance {
                self.apply_or_report(board::Command::SetHorizon { id, level });
            }
        }
        if open_due_editor {
            self.open_due_editor(id);
        }
        if rename {
            self.begin_planner_naming(id, false);
        }
        if unplan {
            match session {
                Some(index) => self.remove_session(id, index),
                None => self.unplan_item(id),
            }
        }
        if add_block {
            self.add_block_on_shown_day(id);
        }
        if complete {
            self.confirm_complete_task = Some(id);
            self.user_wants_to_complete_task_flag = true;
        }
        if delete {
            self.confirm_delete_task = Some(id);
            self.user_wants_to_delete_task_flag = true;
        }
    }

    /// The "how long does this take" picker, returning a new length when the
    /// user chose one.
    ///
    /// For an event it is the block's length ("for"). For a task it is the
    /// **estimate** ("takes"), which is a fact about the work, not about any
    /// slot — each block's own length is set by dragging its bottom edge, and
    /// the tray card is worth the un-booked remainder of this number.
    fn planner_duration_picker(&self, ui: &mut Ui, current: Option<u32>, is_event: bool, block_start: Option<i32>) -> Option<u32> {
        let mut chosen = None;

        ui.label(
            RichText::new(if is_event { "for" } else { "takes" })
                .size(PLANNER_FINE_SIZE)
                .color(Color32::from_white_alpha(140)),
        );

        let label = match current {
            Some(minutes) => planner::format_duration(minutes),
            None => "—".to_string(),
        };
        ComboBox::from_id_salt("planner_duration")
            .selected_text(RichText::new(label).size(PLANNER_META_SIZE))
            .show_ui(ui, |ui| {
                // A routine's length is capped at midnight from its start, so
                // offer only what fits; an event or a task keeps every length.
                let options = match block_start {
                    Some(start) => planner::block_duration_options(current, start),
                    None => planner::duration_options(current),
                };
                for minutes in options {
                    if ui
                        .selectable_label(
                            current == Some(minutes),
                            RichText::new(planner::format_duration(minutes)).size(PLANNER_META_SIZE),
                        )
                        .clicked()
                    {
                        chosen = Some(minutes);
                    }
                }
            })
            .response
            .on_hover_text(if is_event {
                "How long it runs"
            } else {
                "How long the whole task takes"
            });

        chosen
    }

    /// The "Ends" field for an event: its end time, with "next day" after it
    /// when it falls after midnight. Choosing an end sets the length to
    /// `end − start` (`planner::length_to_end`): an end at or before the start
    /// means the next day, and the same time again is a whole day.
    fn planner_ends_picker(&self, ui: &mut Ui, start: i32, length: u32) -> Option<u32> {
        let mut chosen = None;

        ui.label(
            RichText::new("ends")
                .size(PLANNER_FINE_SIZE)
                .color(Color32::from_white_alpha(140)),
        );
        ComboBox::from_id_salt("planner_ends")
            .selected_text(RichText::new(planner::end_label(start, length)).size(PLANNER_META_SIZE))
            .show_ui(ui, |ui| {
                let step = planner::SNAP_MINUTES as u32;
                let mut minutes = planner::MIN_BLOCK_MINUTES;
                while minutes <= planner::DAY_MINUTES as u32 {
                    let end = (start + minutes as i32) % planner::DAY_MINUTES;
                    // The length this end gives, through the same arithmetic a
                    // typed end would use.
                    let length_here = planner::length_to_end(start, end);
                    if ui
                        .selectable_label(
                            length == length_here,
                            RichText::new(planner::end_label(start, length_here)).size(PLANNER_META_SIZE),
                        )
                        .clicked()
                    {
                        chosen = Some(length_here);
                    }
                    minutes += step;
                }
            })
            .response
            .on_hover_text("When it ends. Past midnight it runs into the next day.");

        chosen
    }

    /// Set how long an item takes, from the footer's picker: an event's block
    /// length, or a task's total estimate.
    ///
    /// For an event, the board keeps its start and its length up to a day, and
    /// the event may run past midnight (the owner, v2.0.1); a routine's length
    /// is capped at midnight, and the picker offers only lengths that fit. A
    /// task's estimate is not a block, so there is nothing to clamp.
    fn set_item_duration(&mut self, id: u64, minutes: u32) {
        self.apply_or_report(board::Command::SetEstimate { id, minutes });
    }

    /// Book another block for a task on the shown day, from the footer's
    /// ＋ Block button.
    ///
    /// It goes after the last block already on the day — or at the default
    /// morning hour on an empty one — for the task's remaining estimate, and
    /// lands selected, ready to be dragged where it belongs. This button exists
    /// so "split it over two days" never needs the card to leave the tray and
    /// come back.
    fn add_block_on_shown_day(&mut self, id: u64) {
        let day = self.planner_day;
        let start = self.board.next_free_start(day);
        if let Some(index) = self
            .apply_or_report(board::Command::AddBlock { id, day, start, minutes: None })
            .and_then(|reply| reply.session)
        {
            self.planner_selected_session = Some(index);
        }
    }

    /// The footer with nothing selected: what the timeline responds to.
    ///
    /// The row is reserved either way, so an empty selection costs a blank strip
    /// unless it is given something to say. The gestures are worth saying: none
    /// of drag-to-block, double-click, or drag-a-card-in announces itself.
    fn planner_idle_footer(&mut self, ui: &mut Ui) {
        let kind = match self.planner_create_kind {
            planner::CreateKind::Task => "a task",
            planner::CreateKind::Event => "an event",
            planner::CreateKind::Routine => "a routine, on this weekday",
        };

        ui.horizontal(|ui| {
            ui.set_min_height(PLANNER_INSPECTOR_HEIGHT);
            ui.add_space(PLANNER_EDGE_MARGIN);
            ui.label(
                RichText::new(format!(
                    "Drag for {kind}  ·  double-click for {}  ·  1 · 2 · 3 switch what a drag makes  \
                     ·  drag a card in from the tray  ·  click anything to edit it",
                    planner::format_duration(planner::DEFAULT_BLOCK_MINUTES)
                ))
                .size(PLANNER_META_SIZE)
                .color(Color32::from_white_alpha(130)),
            );
        });
    }

    /// Open the footer's due editor on `id`, seeding the shared date inputs
    /// from the task's current deadline — or, for a task without one, from the
    /// day being planned at the end of the working day. The seed is a
    /// suggestion in the editor, not a change to the task; nothing is written
    /// until **Set**.
    fn open_due_editor(&mut self, id: u64) {
        let deadline = self
            .board.items
            .iter()
            .find(|item| item.id == id)
            .and_then(|item| item.deadline);

        match deadline {
            Some(deadline) => {
                self.year_input = deadline.year();
                self.month_input = deadline.month() as i32;
                self.day_input = deadline.day() as i32;
                self.hour_input = deadline.hour() as i32;
                self.minute_input = deadline.minute() as i32;
            }
            None => {
                self.year_input = self.planner_day.year();
                self.month_input = self.planner_day.month() as i32;
                self.day_input = self.planner_day.day() as i32;
                self.hour_input = 17;
                self.minute_input = 0;
            }
        }
        self.planner_due_edit = Some(id);
    }

    /// The due editor: a small modal over the planner that sets, changes, or
    /// clears the selected task's deadline.
    ///
    /// This is the verb the old model was missing. A due date used to be fixed
    /// at creation — the only way to "due Friday, worked on Tuesday" was to
    /// *create* the task through a deadline gesture on Friday and then plan it
    /// from the tray, and there was no way at all to change a date later. Now
    /// it is an attribute of the task, edited where the task is.
    fn show_due_editor(&mut self, ctx: &Context) {
        let Some(id) = self.planner_due_edit else { return };
        let Some(name) = self
            .board.items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.name.clone())
        else {
            // The task vanished under the editor (completed or deleted).
            self.planner_due_edit = None;
            return;
        };

        let mut set = false;
        let mut clear = false;
        let mut cancel = false;

        egui::Window::new("due_editor")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("When is \"{name}\" due?")).size(PLANNER_NAME_SIZE));
                ui.add_space(8.0);
                self.display_date_entering(ui);
                ui.add_space(10.0);

                let (accepted, dismissed) = confirmation_keys(ui.ctx());
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Set").min_size(CONFIRM_BUTTON)).clicked() || accepted {
                        set = true;
                    }
                    if ui
                        .add(Button::new("No deadline").min_size(CONFIRM_BUTTON))
                        .on_hover_text("Clear the deadline")
                        .clicked()
                    {
                        clear = true;
                    }
                    if ui.add(Button::new("Cancel").min_size(CONFIRM_BUTTON)).clicked() || dismissed {
                        cancel = true;
                    }
                    confirmation_key_hint(ui);
                });
            });

        if set {
            match utilities::parse_time_input(
                self.day_input,
                self.month_input,
                self.year_input,
                self.hour_input,
                self.minute_input,
            ) {
                Ok(date) => {
                    self.set_item_deadline(id, Some(date));
                    self.planner_due_edit = None;
                }
                Err(_) => self.show_error("Problem with date".to_string()),
            }
        }
        if clear {
            self.set_item_deadline(id, None);
            self.planner_due_edit = None;
        }
        if cancel {
            self.planner_due_edit = None;
        }
    }

    /// The tray: every task with no time set aside for it, in two groups.
    ///
    /// Cards are draggable onto the timeline, which is the whole point —
    /// planning a day should be moving things into it, not retyping them. The
    /// top group is what is *owed* by this day and still has no slot, which is
    /// the question the calendar's day popup used to answer as a flat list with
    /// nothing to do about it. Here the answer is a stack of cards to drag.
    fn planner_tray(&mut self, ui: &mut Ui, body_height: f32) {
        let (due, later) = self.planner_backlog_items();
        let today = self.date.date_naive();
        let due_label = if self.planner_day == today {
            "DUE TODAY".to_string()
        } else {
            format!("DUE BY {}", self.planner_day.format("%a %-d %b").to_string().to_uppercase())
        };

        ui.vertical(|ui| {
            ui.set_width(PLANNER_TRAY_WIDTH);

            ui.label(RichText::new("Unplanned").size(PLANNER_NAME_SIZE).strong());
            ui.label(
                RichText::new("drag onto an hour")
                    .size(PLANNER_FINE_SIZE)
                    .color(Color32::from_white_alpha(130)),
            );
            ui.add_space(6.0);

            // The quick-add sits above the list so a new task appears right
            // under the field it was typed into.
            self.planner_tray_quick_add(ui);
            ui.add_space(8.0);

            if due.is_empty() && later.is_empty() {
                ui.add_space(12.0);
                ui.label(
                    RichText::new("Nothing waiting.")
                        .size(PLANNER_META_SIZE)
                        .color(Color32::from_white_alpha(120)),
                );
                return;
            }

            let now = crate::clock::now();
            egui::ScrollArea::vertical()
                .id_salt("planner_backlog")
                .max_height((body_height - 96.0).max(120.0))
                .show(ui, |ui| {
                    if !due.is_empty() {
                        self.planner_tray_heading(ui, &format!("{} ({})", due_label, due.len()), true);
                        for card in &due {
                            self.planner_tray_card(ui, card, now, true);
                        }
                        ui.add_space(6.0);
                    }
                    if !later.is_empty() {
                        // Only worth naming the second group when there is a
                        // first one to tell it apart from.
                        if !due.is_empty() {
                            self.planner_tray_heading(ui, &format!("BACKLOG ({})", later.len()), false);
                        }
                        for card in &later {
                            self.planner_tray_card(ui, card, now, false);
                        }
                    }
                });
        });
    }

    /// The tray's quick-add field: a name and Enter makes an undated task.
    fn planner_tray_quick_add(&mut self, ui: &mut Ui) {
        let response = ui.add(
            egui::TextEdit::singleline(&mut self.planner_quick_add_input)
                .hint_text("+ add a task")
                .desired_width(PLANNER_TRAY_WIDTH - 16.0),
        );
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.commit_planner_quick_add();
            // Keep the field hot: a brain-dump is several tasks, not one.
            response.request_focus();
        }
    }

    fn planner_tray_heading(&self, ui: &mut Ui, text: &str, urgent: bool) {
        ui.add_space(2.0);
        ui.label(
            RichText::new(text)
                .font(FontId::new(PLANNER_FINE_SIZE, FontFamily::Name("space".into())))
                .color(if urgent {
                    Color32::from_rgb(255, 150, 120)
                } else {
                    Color32::from_white_alpha(120)
                }),
        );
        ui.add_space(4.0);
    }

    /// One draggable card. `urgent` marks the "owed by this day" group, which is
    /// drawn a shade louder so the tray leads with what actually wants a slot.
    fn planner_tray_card(&mut self, ui: &mut Ui, card: &BacklogCard, now: DateTime<Local>, urgent: bool) {
        let being_dragged = matches!(
            self.planner_drag,
            Some(PlannerDrag::FromBacklog { id: dragged }) if dragged == card.id
        );
        let selected = self.planner_selection == Some(card.id);

        let accent = self.planner_accent(card.color_id);
        let frame = egui::Frame::new()
            .fill(if being_dragged {
                Color32::from_white_alpha(30)
            } else if urgent {
                Color32::from_black_alpha(90)
            } else {
                Color32::from_black_alpha(60)
            })
            .stroke(Stroke::new(if selected || urgent { 1.8 } else { 1.2 }, accent))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(10, 8));

        let response = frame
            .show(ui, |ui| {
                ui.set_width(PLANNER_TRAY_WIDTH - 40.0);
                // A task with nothing on the shown day has no block to type
                // into, so the card itself becomes the editor — otherwise
                // renaming one from the footer set the naming state and then
                // showed the field nowhere at all.
                if card.hosts_name_editor {
                    self.planner_name_field(ui, PLANNER_TRAY_WIDTH - 56.0);
                } else {
                    ui.label(RichText::new(&card.name).size(PLANNER_NAME_SIZE));
                }

                // Second line: how long it takes — and how much of that is
                // already booked, because the card is worth the *difference*
                // when dropped: a "2h · 1h booked" card lands the missing hour.
                // Then when it is owed.
                let mut meta = Vec::new();
                match (card.duration, card.planned) {
                    (Some(estimate), 0) => {
                        meta.push(format!("takes {}", planner::format_duration(estimate)));
                    }
                    (Some(estimate), booked) => {
                        meta.push(format!(
                            "takes {} · {} booked",
                            planner::format_duration(estimate),
                            planner::format_duration(booked.min(estimate))
                        ));
                    }
                    (None, _) => {}
                }
                let overdue = card.deadline.is_some_and(|deadline| deadline < now);
                if let Some(deadline) = card.deadline {
                    meta.push(format!(
                        "due {} · {}",
                        deadline.format("%a %H:%M"),
                        planner::relative_due(deadline, now)
                    ));
                }
                if !meta.is_empty() {
                    ui.label(
                        RichText::new(meta.join("  ·  "))
                            .font(FontId::new(PLANNER_FINE_SIZE, FontFamily::Name("space".into())))
                            .color(if overdue {
                                Color32::from_rgb(255, 120, 90)
                            } else {
                                Color32::from_white_alpha(170)
                            }),
                    );
                }
            })
            .response
            .interact(egui::Sense::click_and_drag());

        if response.drag_started() {
            self.planner_drag = Some(PlannerDrag::FromBacklog { id: card.id });
        }
        // Selecting from the tray puts the footer's controls — complete, delete,
        // due date, estimate, rename — on a task that has no block to click yet.
        if response.clicked() {
            self.planner_selection = Some(card.id);
            self.planner_selected_session = None;
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }

        ui.add_space(6.0);
    }

    /// The timeline: hour grid, blocks, and every pointer gesture that edits the
    /// day. Rebuilt from `board.items` each frame; the only persistent state is
    /// the in-flight drag.
    fn planner_timeline(&mut self, ui: &mut Ui, body_height: f32) {
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("planner_timeline")
            .max_height(body_height);
        if let Some(hour) = self.planner_scroll_to_hour.take() {
            scroll = scroll.vertical_scroll_offset(hour * PLANNER_HOUR_HEIGHT);
        }

        scroll.show(ui, |ui| {
            let width = ui.available_width().max(320.0);
            let geometry = planner::TimelineGeometry::new(0.0, PLANNER_HOUR_HEIGHT);

            // One allocation for the whole day. Sensing drags here (rather than
            // per-hour) is what makes "press on empty space and pull" work.
            let (rect, background) =
                ui.allocate_exact_size(vec2(width, geometry.full_height()), egui::Sense::click_and_drag());
            let geometry = planner::TimelineGeometry::new(rect.top(), PLANNER_HOUR_HEIGHT);
            let lane_area = Rect::from_min_max(
                pos2(rect.left() + PLANNER_GUTTER_WIDTH, rect.top()),
                rect.max,
            );

            self.paint_planner_grid(ui, rect, lane_area, &geometry);

            // Apply the in-flight gesture to the model *before* laying out, so
            // neighbours re-flow around the block being dragged as it moves.
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let mut entries = self.planner_entries();
            if let Some(drag) = self.planner_drag.clone() {
                if let Some((start, minutes)) = self.planner_drag_preview_for(&drag, pointer, &geometry) {
                    match drag.target() {
                        // Moving or resizing an existing block: re-place that
                        // block, addressed by (task, session) so a task's other
                        // blocks stay put.
                        Some((id, session)) => {
                            if let Some(entry) = entries
                                .iter_mut()
                                .find(|e| e.id == id && e.session == session && !e.continued && matches!(e.placement, planner::Placement::Block { .. }))
                            {
                                // An event dragged by its start-day piece may
                                // run past midnight; the day shows it to 24:00.
                                let minutes = minutes.min((planner::DAY_MINUTES - start).max(0) as u32);
                                entry.placement = planner::Placement::Block { start, minutes };
                            }
                        }
                        // A brand-new block — a create drag, or a tray card
                        // being dropped. It has no entry yet, so push a
                        // preview one; a dropped card previews in the task's
                        // own name and colour.
                        None => {
                            let (name, color_id) = match &drag {
                                PlannerDrag::FromBacklog { id } => self
                                    .board.items
                                    .iter()
                                    .find(|item| item.id == *id)
                                    .map(|item| (item.name.clone(), item.calendar_item_color()))
                                    .unwrap_or_default(),
                                _ => (String::new(), self.planner_new_item_color()),
                            };
                            entries.push(PlannerEntry {
                                id: u64::MAX,
                                session: None,
                                name,
                                color_id,
                                routine: self.planner_create_kind == planner::CreateKind::Routine
                                    && matches!(drag, PlannerDrag::Create { .. }),
                                placement: planner::Placement::Block { start, minutes },
                                continued: false,
                                continues: false,
                                span: None,
                            });
                        }
                    }
                }
            }

            // Ghosts are packed *with* the live entries and then split back
            // out. One `lay_out` over both is what makes an hour you already
            // spent behave like an hour that is booked: a new block dropped on
            // top of finished work lands beside it rather than over it, exactly
            // as it would beside a live one. They are split out again because
            // the pointer handling below indexes entries and rects in step, and
            // a ghost is not something you can grab.
            let mut placements: Vec<_> = entries.iter().map(|e| e.placement).collect();
            placements.extend(self.planner_ghosts.iter().map(|ghost| ghost.placement));
            let lanes = planner::lay_out(&placements);

            let block_rects: Vec<Rect> = entries
                .iter()
                .zip(lanes.iter())
                .map(|(entry, lane)| planner_entry_rect(entry.placement, *lane, lane_area, &geometry))
                .collect();
            let ghost_rects: Vec<Rect> = self
                .planner_ghosts
                .iter()
                .zip(lanes[entries.len()..].iter())
                .map(|(ghost, lane)| planner_entry_rect(ghost.placement, *lane, lane_area, &geometry))
                .collect();

            // Interactions are registered *before* anything is drawn on top of
            // them. egui hit-tests the most recently added widget first, so a
            // control painted afterwards — the in-place title editor — wins the
            // click, instead of being swallowed by the block-sized drag target
            // covering it.
            self.handle_planner_gestures(ui, &background, &block_rects, &entries, pointer, &geometry, lane_area);

            // Exactly one entry may host the title editor. A task can put
            // several things on one day — a block per session, plus its due
            // marker — and they all carry the task's id, so "is this the item
            // being named?" does not pick one of them: every match drew its own
            // editor, three widgets deep on the same id, and egui rightly
            // complained. Prefer the block that is actually selected; fall back
            // to the item's first placement on the day.
            let naming_host = self.planner_naming.and_then(|id| {
                let selected = self.planner_selected_session;
                entries
                    .iter()
                    .position(|entry| entry.id == id && entry.session == selected)
                    .or_else(|| entries.iter().position(|entry| entry.id == id))
            });

            // Somebody else's calendar is the ground everything else sits on:
            // it is not yours to move, and it is drawn behind even the ghosts
            // so it never hides a thing this board owns (§23).
            self.paint_subscribed(ui, lane_area, &geometry);

            // Ghosts first, so anything still live sits on top of the record of
            // what is already done.
            for (ghost, ghost_rect) in self.planner_ghosts.iter().zip(ghost_rects.iter()) {
                paint_planner_ghost(ui, ghost, *ghost_rect, &self.active_colorscheme);
            }

            for (index, (entry, block_rect)) in entries.iter().zip(block_rects.iter()).enumerate() {
                self.paint_planner_entry(ui, entry, *block_rect, naming_host == Some(index));
            }
        });
    }

    /// Hour lines, hour labels, the shaded night hours, and the now-line.
    fn paint_planner_grid(
        &self,
        ui: &Ui,
        rect: Rect,
        lane_area: Rect,
        geometry: &planner::TimelineGeometry,
    ) {
        let painter = ui.painter_at(rect);

        painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(70));

        // Shade the hours most people aren't planning into, so the working day
        // reads as the foreground without hiding anything.
        for (from_hour, to_hour) in [(0.0, PLANNER_DEFAULT_SCROLL_HOUR), (22.0, 24.0)] {
            let shade = Rect::from_min_max(
                pos2(lane_area.left(), geometry.y_for(from_hour * 60.0)),
                pos2(lane_area.right(), geometry.y_for(to_hour * 60.0)),
            );
            painter.rect_filled(shade, CornerRadius::ZERO, Color32::from_black_alpha(45));
        }

        for hour in 0..=24 {
            let y = geometry.y_for(hour as f32 * 60.0);
            let on_the_hour = hour % 6 == 0;
            painter.line_segment(
                [pos2(lane_area.left(), y), pos2(lane_area.right(), y)],
                Stroke::new(
                    if on_the_hour { 1.2 } else { 0.6 },
                    Color32::from_white_alpha(if on_the_hour { 60 } else { 26 }),
                ),
            );

            if hour < 24 {
                painter.text(
                    pos2(rect.left() + PLANNER_GUTTER_WIDTH - 10.0, y + 2.0),
                    egui::Align2::RIGHT_TOP,
                    format!("{hour:02}"),
                    FontId::new(PLANNER_META_SIZE, FontFamily::Monospace),
                    Color32::from_white_alpha(if on_the_hour { 190 } else { 110 }),
                );
                // Half-hour tick, to make a 30-minute block easy to read off.
                let half = geometry.y_for(hour as f32 * 60.0 + 30.0);
                painter.line_segment(
                    [pos2(lane_area.left(), half), pos2(lane_area.left() + 12.0, half)],
                    Stroke::new(0.6, Color32::from_white_alpha(40)),
                );
            }
        }

        if let Some(minutes) = planner::now_marker(self.planner_day, self.date) {
            let y = geometry.y_for(minutes as f32);
            let now_color = Color32::from_rgb(255, 120, 90);
            painter.line_segment(
                [pos2(lane_area.left(), y), pos2(lane_area.right(), y)],
                Stroke::new(1.6, now_color),
            );
            painter.circle_filled(pos2(lane_area.left(), y), 4.0, now_color);
        }
    }

    /// Palette index a freshly created item will take, so the preview under the
    /// pointer is already the colour the committed item gets. Mirrors
    /// `Active::calendar_item_color` for the fields `create_planned_item` fills.
    fn planner_new_item_color(&self) -> usize {
        match self.planner_create_kind {
            planner::CreateKind::Event => 5,
            planner::CreateKind::Routine => tasks::ROUTINE_COLOR_INDEX,
            planner::CreateKind::Task => PLANNER_NEW_TASK_HORIZON as usize,
        }
    }

    /// Accent colour for a planner item. See `accent_for`, which the archive
    /// window shares.
    fn planner_accent(&self, color_id: usize) -> Color32 {
        accent_for(&self.active_colorscheme, color_id)
    }

    /// Rebuild the shown day's ghosts — the blocks of archived items that fall
    /// on it.
    ///
    /// Called when the day changes and whenever the archive does, rather than
    /// per frame: it walks the whole log, and the planner redraws continuously
    /// while the answer stands still. Cheap to call — on a day with nothing
    /// archived it is one pass that finds nothing.
    ///
    /// Does nothing while the planner is closed, so opening the archive on a
    /// machine that has never opened the planner does not go looking for a day.
    /// The subscribed calendars on the day being planned.
    ///
    /// Full width of the lane area rather than in a column of its own: these
    /// are not competing with the day's blocks for room, they are the ground
    /// under them. An all-day band is left off the timeline entirely — one
    /// drawn as a block would fill the day and bury everything in it — and is
    /// named in the masthead instead.
    fn paint_subscribed(&self, ui: &Ui, lane_area: Rect, geometry: &planner::TimelineGeometry) {
        let day = self.planner_day;
        let showing: Vec<(&crate::subscriptions::OverlayEvent, Color32)> = self
            .board
            .overlay()
            .events_on(day)
            .filter(|event| !event.all_day && !self.feed_filters.hides(event))
            .filter_map(|event| {
                let subscription =
                    self.board.subscriptions().iter().find(|s| s.id == event.subscription && s.enabled)?;
                let color =
                    Color32::from_rgb(subscription.color[0], subscription.color[1], subscription.color[2]);
                Some((event, color))
            })
            .collect();

        // Laid out among *themselves* rather than with the day's own blocks:
        // two meetings that overlap split the width between them and stay
        // readable, but they never take room away from your own work, which is
        // what they are the ground under. Drawn full width before this, which
        // put two overlapping meetings in exactly the same rectangle.
        // A background span — a course period written as a twelve-hour block —
        // takes no part in the packing and is drawn behind at full width, or
        // one long marker would squeeze every real lecture into half a column.
        let placements: Vec<planner::Placement> = showing
            .iter()
            .map(|(event, _)| planner::Placement::Block {
                start: event.start,
                minutes: if event.is_background() { 0 } else { event.minutes().max(1) as u32 },
            })
            .collect();
        let lanes = planner::lay_out(&placements);

        let mut order: Vec<usize> = (0..showing.len()).collect();
        order.sort_by_key(|index| showing.get(*index).is_some_and(|(e, _)| !e.is_background()));
        for ((event, color), (placement, lane)) in order
            .iter()
            .filter_map(|index| Some((showing.get(*index)?, (placements.get(*index)?, lanes.get(*index)?))))
        {
            let rect = if event.is_background() {
                let top = geometry.y_for(event.start as f32);
                let bottom = geometry.y_for(event.end as f32);
                Rect::from_min_max(
                    pos2(lane_area.left() + 1.0, top),
                    pos2(lane_area.right() - 1.0, bottom.max(top + 16.0)),
                )
            } else {
                planner_entry_rect(*placement, *lane, lane_area, geometry)
            };
            paint_subscribed_event(ui, rect, *color, &event.summary, &event.location, event.is_background());
        }
    }

    /// The all-day bands on the day being planned, as one line for the
    /// masthead. Empty when there are none, so the row costs nothing.
    fn subscribed_all_day(&self) -> String {
        let names: Vec<&str> = self
            .board
            .overlay()
            .events_on(self.planner_day)
            .filter(|event| event.all_day && !self.feed_filters.hides(event))
            .filter(|event| {
                self.board.subscriptions().iter().any(|s| s.id == event.subscription && s.enabled)
            })
            .map(|event| event.summary.as_str())
            .collect();
        names.join("  ·  ")
    }

    fn rebuild_planner_ghosts(&mut self) {
        self.planner_ghosts.clear();
        if !self.planner_flag {
            return;
        }
        self.load_archive();

        let day = self.planner_day;
        for row in self.board.archive.entries() {
            // Blocks only, and so events — which have no sessions — never
            // appear. A deleted appointment is not something the day was spent
            // on; it is something that was taken off the calendar.
            // A dropped routine must not haunt every past day it ever fell on:
            // its rule would generate a ghost for years of Tuesdays. Passing no
            // recurrence is what keeps the archive's copy of the rule out of
            // the placement.
            let placeable = planner::Placeable {
                is_event: row.is_event,
                deadline: None,
                duration_minutes: None,
                sessions: &row.sessions,
                recurrence: None,
            };
            for placed in planner::placements_of(placeable, day) {
                self.planner_ghosts.push(PlannerGhost {
                    name: row.name.clone(),
                    outcome: row.outcome,
                    color_id: row.color_id(),
                    placement: placed.placement,
                });
            }
        }
        self.planner_ghosts
            .sort_by_key(|ghost| ghost.placement.start());
    }

    /// Draw one block or due marker, plus the controls it reveals on hover.
    fn paint_planner_entry(&mut self, ui: &mut Ui, entry: &PlannerEntry, rect: Rect, naming: bool) {
        let palette = self.active_colorscheme[entry.color_id.min(5)];
        let accent = self.planner_accent(entry.color_id);
        // The strong highlight follows the *clicked block*: a task planned
        // twice on one day lights up only the session the footer's controls
        // would act on. Its sibling blocks and its due marker still read as
        // selected, one notch quieter.
        let selected = self.planner_selection == Some(entry.id)
            && (self.planner_selected_session.is_none()
                || self.planner_selected_session == entry.session
                || entry.session.is_none());

        // Text is clipped to the item it belongs to. An item only gets a share of
        // the width when something overlaps it, and a long title spilling out of
        // its column lands on top of whatever it is sharing the hour with —
        // which is exactly the double-booking the side-by-side layout exists to
        // make readable.
        let clipped = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));

        match entry.placement {
            planner::Placement::Marker { at, due } => {
                let painter = ui.painter();
                // A due marker is deliberately flatter than a block: it marks a
                // line in the day rather than claiming time in it.
                painter.rect_filled(rect, CornerRadius::same(6), Color32::from_black_alpha(150));
                if !due {
                    painter.rect_filled(rect, CornerRadius::same(6), palette);
                }
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(6),
                    Stroke::new(if selected { 2.0 } else { 1.0 }, accent),
                    StrokeKind::Inside,
                );
                let prefix = format!("{}  {}", planner::format_minutes(at), if due { "due · " } else { "" });
                clipped.text(
                    pos2(rect.left() + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    if naming { prefix.clone() } else { format!("{prefix}{}", entry.name) },
                    FontId::new(PLANNER_META_SIZE, FontFamily::Monospace),
                    Color32::from_white_alpha(220),
                );

                // A marker created on the timeline — a deadline dropped onto the
                // day — needs naming just as a block does, and a marker is too
                // short to hold a text field inside it. Hang the editor off the
                // end of the time prefix, level with the moment it marks, and
                // keep a usable width for it however narrow the column is.
                if naming {
                    let after_prefix = rect.left() + 16.0 + prefix.len() as f32 * 7.0;
                    let field = Rect::from_min_max(
                        pos2(after_prefix.min(rect.right() - 90.0).max(rect.left()), rect.center().y - 13.0),
                        pos2(rect.right() - 4.0, rect.center().y + 13.0),
                    );
                    self.planner_name_editor(ui, field);
                }
            }
            planner::Placement::Block { start, minutes } => {
                let painter = ui.painter();
                // Base first, palette over it: the base guarantees the block is
                // legible under any scheme (including the transparent default),
                // and the palette still tints it the same colour the calendar
                // uses for this item.
                //
                // A routine is drawn a step back from all of that. It is the
                // backdrop the day is planned *around* — eight hours of sleep
                // rendered as loud as an hour of actual work would make every
                // day look full of nothing. Quieter fill, thinner outline; it
                // is still solid, because unlike a ghost it is live and you can
                // pick it up.
                let recessive = entry.routine;
                painter.rect_filled(
                    rect,
                    CornerRadius::same(8),
                    Color32::from_black_alpha(if recessive { 110 } else { 170 }),
                );
                painter.rect_filled(
                    rect,
                    CornerRadius::same(8),
                    if recessive { palette.gamma_multiply(0.45) } else { palette },
                );
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(8),
                    Stroke::new(
                        if selected { 2.2 } else { 1.2 },
                        match (selected, recessive) {
                            (true, _) => Color32::WHITE,
                            (false, true) => accent.gamma_multiply(0.6),
                            (false, false) => accent,
                        },
                    ),
                    StrokeKind::Inside,
                );

                let text_rect = rect.shrink2(vec2(8.0, 5.0));
                // Says the block is a rule, not a one-off, right where the
                // gesture that would move it every week happens.
                let rule_mark = if recessive {
                    "↻ "
                } else if entry.continued {
                    "↳ "
                } else {
                    ""
                };
                // An event that crosses midnight says its real span on both of
                // its pieces, not the part of it drawn on this day.
                let times = match entry.span.filter(|_| entry.continued || entry.continues) {
                    Some((from, length)) => {
                        format!("{}  ·  {}", planner::format_span(from, length), planner::format_duration(length))
                    }
                    None => format!(
                        "{}–{}  ·  {}",
                        planner::format_minutes(start),
                        planner::format_minutes(start + minutes as i32),
                        planner::format_duration(minutes)
                    ),
                };
                let times_color = Color32::from_white_alpha(if recessive { 155 } else { 200 });
                let one_row = !naming && rect.height() <= PLANNER_TWO_LINE_BLOCK;
                if !one_row {
                    clipped.text(
                        text_rect.left_top(),
                        egui::Align2::LEFT_TOP,
                        format!("{rule_mark}{times}"),
                        FontId::new(PLANNER_FINE_SIZE, FontFamily::Monospace),
                        times_color,
                    );
                }

                if naming {
                    // Type the title straight into the block.
                    self.planner_name_editor(ui, planner_block_name_field(rect));
                } else if rect.height() > PLANNER_TWO_LINE_BLOCK {
                    clipped.text(
                        pos2(text_rect.left(), text_rect.top() + 16.0),
                        egui::Align2::LEFT_TOP,
                        &entry.name,
                        FontId::new(PLANNER_NAME_SIZE, FontFamily::Monospace),
                        Color32::WHITE,
                    );
                } else {
                    // Too short for two lines: one row, centred on the block,
                    // the name first and the times after it where both fit
                    // (`one_row_label`).
                    let row = rect.shrink2(vec2(8.0, 0.0));
                    let name = format!("{rule_mark}{}", entry.name);
                    let name_font = FontId::new(one_row_name_size(rect.height()), FontFamily::Monospace);
                    let name_galley = painter.layout_no_wrap(name.clone(), name_font.clone(), Color32::WHITE);
                    let times_galley = painter.layout_no_wrap(times, FontId::new(PLANNER_FINE_SIZE, FontFamily::Monospace), times_color);
                    let label = one_row_label(row.width(), name_galley.size().x, times_galley.size().x);
                    let name_galley = if label.name_width < name_galley.size().x {
                        let mut job = egui::text::LayoutJob::single_section(name, egui::TextFormat::simple(name_font, Color32::WHITE));
                        job.wrap = egui::text::TextWrapping {
                            max_width: label.name_width,
                            max_rows: 1,
                            break_anywhere: true,
                            overflow_character: Some('…'),
                        };
                        painter.layout_job(job)
                    } else {
                        name_galley
                    };
                    let name_width = name_galley.size().x;
                    let name_top = row.center().y - name_galley.size().y / 2.0;
                    clipped.galley(pos2(row.left(), name_top), name_galley, Color32::WHITE);
                    if label.times {
                        let times_top = row.center().y - times_galley.size().y / 2.0;
                        clipped.galley(pos2(row.left() + name_width + ONE_ROW_GAP, times_top), times_galley, times_color);
                    }
                }

                // The resize grip. A single faint hairline read as decoration
                // rather than as a handle, which is most of why nobody found
                // it: two stacked bars centred in a shaded strip look like
                // something you pull, and the strip is the size of the target
                // you actually have to hit. It brightens under the pointer.
                if rect.height() >= 24.0 {
                    let strip = Rect::from_min_max(
                        pos2(rect.left() + 1.0, rect.bottom() - PLANNER_RESIZE_HANDLE),
                        pos2(rect.right() - 1.0, rect.bottom() - 1.0),
                    );
                    let hot = ui.rect_contains_pointer(strip);
                    let painter = ui.painter();
                    painter.rect_filled(
                        strip,
                        CornerRadius { nw: 0, ne: 0, sw: 7, se: 7 },
                        Color32::from_white_alpha(if hot { 34 } else { 12 }),
                    );
                    let bars = Color32::from_white_alpha(if hot { 235 } else { 165 });
                    let half = (rect.width() * 0.16).clamp(11.0, 26.0);
                    for offset in [-2.5_f32, 1.5] {
                        let y = strip.center().y + offset;
                        painter.line_segment(
                            [pos2(rect.center().x - half, y), pos2(rect.center().x + half, y)],
                            Stroke::new(1.6, bars),
                        );
                    }
                }
            }
        }

    }

    /// The in-place title editor, drawn into `field` on top of whatever it
    /// belongs to. Shared by blocks and markers so naming a deadline works the
    /// same way naming a block does, and Enter means the same thing in both.
    /// The title field itself. Both hosts use it — the block on the timeline
    /// and, for a task with nothing on the shown day, its card in the tray — so
    /// Enter and Escape mean the same thing wherever the editor happens to be.
    ///
    /// Only ever called once per frame: see `naming_host` in `planner_timeline`
    /// for who gets to call it.
    fn planner_name_field(&mut self, ui: &mut Ui, width: f32) {
        let Some(id) = self.planner_naming else { return };

        let response = ui.add(
            egui::TextEdit::singleline(&mut self.planner_name_input)
                // Keyed to the item, not to where the field happens to sit.
                // The block moves as neighbours re-flow around it, and an id
                // derived from its position would change with it — dropping
                // focus, and with it the edit, mid-word.
                .id(egui::Id::new(("planner_name_editor", id)))
                .hint_text("name it")
                .desired_width(width),
        );

        // Claim focus once, when the editor appears. This used to run every
        // frame, which is why Enter did nothing: `lost_focus` is a live query
        // into egui's focus memory, so putting focus straight back after Enter
        // made the field surrender it meant the query below always answered
        // "no" and the edit could never be finished.
        if self.planner_naming_focus {
            response.request_focus();
            self.planner_naming_focus = false;
        }

        // Enter ends the edit, and so does clicking anything else — both are
        // the field losing focus, and both mean "keep this". Escape drops focus
        // too but means the opposite, and `handle_planner_keys` has it; this
        // must not race it to the commit.
        if response.lost_focus() && !ui.input(|i| i.key_pressed(Key::Escape)) {
            let by_enter = ui.input(|i| i.key_pressed(Key::Enter));
            let created = self.planner_naming_created;
            self.commit_planner_naming();

            // Enter on a *just-made* item ends the whole gesture — drag it out,
            // name it, done — so the selection is dropped with the editor and
            // the footer goes back to the day. Leaving it selected left a block
            // lit up and a row of controls aimed at it that nobody asked for.
            //
            // Only for Enter, and only for a new item. A rename keeps its
            // selection (you picked that item deliberately), and losing focus by
            // *clicking* must not clear it: the click has already chosen what to
            // select, and this runs afterwards.
            if by_enter && created {
                self.planner_selection = None;
                self.planner_selected_session = None;
            }
        }
    }

    /// The title field laid over a block or marker on the timeline.
    fn planner_name_editor(&mut self, ui: &mut Ui, field: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
            self.planner_name_field(ui, field.width());
        });
    }

    /// Start, track, and commit the timeline gestures.
    fn handle_planner_gestures(
        &mut self,
        ui: &mut Ui,
        background: &egui::Response,
        block_rects: &[Rect],
        entries: &[PlannerEntry],
        pointer: Option<Pos2>,
        geometry: &planner::TimelineGeometry,
        lane_area: Rect,
    ) {
        // --- start a gesture -------------------------------------------------
        if self.planner_drag.is_none() {
            for (entry, rect) in entries.iter().zip(block_rects.iter()) {
                // The block being named has a text field inside it. These
                // interaction rects are registered after the field is drawn, so
                // they sit on top of it and would swallow every click meant for
                // the cursor — leave the block alone until the title is done.
                if self.planner_naming == Some(entry.id) {
                    continue;
                }
                // Every interaction id carries the session, so a task planned
                // twice on one day is two independently grabbable blocks.
                let widget_key = (entry.id, entry.session);

                let planner::Placement::Block { start, minutes } = entry.placement else {
                    // Due markers are not draggable: a deadline is a fact about
                    // the task, and rewriting it belongs to the footer's due
                    // editor, deliberately. Click still selects.
                    let response = ui.interact(*rect, egui::Id::new(("planner_marker", widget_key)), egui::Sense::click());
                    if response.clicked() {
                        self.planner_selection = Some(entry.id);
                        self.planner_selected_session = None;
                    }
                    continue;
                };

                // The piece of an event that began yesterday is not dragged or
                // resized from here: pressing it selects the event, so the
                // footer's controls act on the event as a whole.
                if entry.continued {
                    let response = ui.interact(*rect, egui::Id::new(("planner_continued", widget_key)), egui::Sense::click());
                    if response.clicked() {
                        self.planner_selection = Some(entry.id);
                        self.planner_selected_session = None;
                    }
                    continue;
                }

                // Body first, resize handle second. The handle sits *inside* the
                // body's rect, and egui gives a click to the most recently added
                // widget under the pointer — so registering the handle first, as
                // this once did, made it unreachable: every press on it was a
                // press on the body. When two interaction rects overlap, the one
                // that must win goes last.
                let body_response =
                    ui.interact(*rect, egui::Id::new(("planner_block", widget_key)), egui::Sense::click_and_drag());

                let handle = Rect::from_min_max(
                    pos2(rect.left(), rect.bottom() - PLANNER_RESIZE_HANDLE),
                    rect.max,
                );
                let handle_response =
                    ui.interact(handle, egui::Id::new(("planner_resize", widget_key)), egui::Sense::click_and_drag());

                if handle_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                } else if body_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }

                let select = |app: &mut Self| {
                    app.planner_selection = Some(entry.id);
                    app.planner_selected_session = entry.session;
                };

                if handle_response.drag_started() {
                    self.planner_drag = Some(PlannerDrag::Resize {
                        id: entry.id,
                        session: entry.session,
                        start,
                    });
                    select(self);
                    continue;
                }
                // A click on the handle that never became a drag is still a
                // click on the block: selecting by aiming slightly low should
                // not be a way to select nothing.
                if handle_response.clicked() || body_response.clicked() {
                    select(self);
                }
                if body_response.double_clicked() {
                    select(self);
                    self.begin_planner_naming(entry.id, false);
                }
                if body_response.drag_started() {
                    let grab = pointer
                        .map(|p| (geometry.minutes_at(p.y) - start as f32).round() as i32)
                        .unwrap_or(0)
                        .clamp(0, minutes as i32);
                    // An event is moved whole, not as the piece drawn here.
                    let minutes = entry.span.filter(|_| entry.continues).map_or(minutes, |(_, length)| length);
                    self.planner_drag = Some(PlannerDrag::Move {
                        id: entry.id,
                        session: entry.session,
                        grab_offset: grab,
                        minutes,
                    });
                    select(self);
                }
            }

            // Empty timeline: pressing and pulling blocks out new time.
            if self.planner_drag.is_none() && background.drag_started() {
                if let Some(pos) = pointer {
                    let on_a_block = block_rects.iter().any(|rect| rect.contains(pos));
                    if !on_a_block && pos.x >= lane_area.left() {
                        self.commit_planner_naming();
                        self.planner_drag = Some(PlannerDrag::Create {
                            anchor: planner::snap(geometry.minutes_at(pos.y)),
                        });
                    }
                }
            }

            // A click on bare timeline clears the selection and any title edit.
            if background.clicked() {
                if let Some(pos) = pointer {
                    if !block_rects.iter().any(|rect| rect.contains(pos)) {
                        self.commit_planner_naming();
                        self.planner_selection = None;
                        self.planner_selected_session = None;
                    }
                }
            }

            // Double-clicking bare timeline makes the same thing a drag would,
            // at the default length. Most of what goes on a day is half an hour
            // of something, and aiming a precise drag for it is work the app can
            // do instead. (The first click of the pair has already cleared the
            // selection above; creating sets it again.)
            if background.double_clicked() {
                if let Some(pos) = pointer {
                    let on_a_block = block_rects.iter().any(|rect| rect.contains(pos));
                    if !on_a_block && pos.x >= lane_area.left() {
                        let start = planner::snap(geometry.minutes_at(pos.y));
                        let kind = self.planner_create_kind;
                        self.create_planned_item(start, planner::DEFAULT_BLOCK_MINUTES, kind);
                    }
                }
            }
        }

        // --- commit on release ----------------------------------------------
        let released = !ui.input(|i| i.pointer.any_down());
        if !released {
            return;
        }
        let Some(drag) = self.planner_drag.take() else { return };
        let Some((start, minutes)) = self.planner_drag_preview_for(&drag, pointer, geometry) else {
            return;
        };

        // Dropping outside the lanes (on the hour gutter, or off the window) is
        // a cancel, not a plan at 00:00.
        let dropped_in_lanes = pointer.is_some_and(|p| {
            p.x >= lane_area.left() && p.x <= lane_area.right() && lane_area.y_range().contains(p.y)
        });

        match drag {
            PlannerDrag::Create { .. } => {
                if dropped_in_lanes {
                    let kind = self.planner_create_kind;
                    self.create_planned_item(start, minutes, kind);
                }
            }
            PlannerDrag::Move { id, session, .. } | PlannerDrag::Resize { id, session, .. } => {
                self.plan_item(id, session, start, minutes);
            }
            PlannerDrag::FromBacklog { id } => {
                if dropped_in_lanes {
                    // A drop from the tray *adds* a session — the card may
                    // already have time booked elsewhere.
                    self.add_session(id, start, minutes);
                    self.planner_selection = Some(id);
                }
            }
        }
    }

    /// Where the in-flight gesture currently puts its block, as
    /// `(start, minutes)`; which block that is, the gesture itself knows
    /// (`Drag::target`, or a new pending one).
    ///
    /// The arithmetic lives in `planner::preview`, which is unit-tested; this
    /// only supplies the two things it can't know: the pointer's position in
    /// minutes, and the length to give a tray card being dropped (the task's
    /// unplanned remainder, else the default).
    ///
    /// Taking the gesture as an argument rather than reading `self.planner_drag`
    /// lets the commit path call this *after* `take()`ing the gesture, so the
    /// live preview and the committed value come from one place and cannot
    /// disagree about where the block landed.
    fn planner_drag_preview_for(
        &self,
        drag: &PlannerDrag,
        pointer: Option<Pos2>,
        geometry: &planner::TimelineGeometry,
    ) -> Option<(i32, u32)> {
        let minutes_at_pointer = geometry.minutes_at(pointer?.y);

        let default_minutes = match drag {
            PlannerDrag::FromBacklog { id } => self
                .board.items
                .iter()
                .find(|item| item.id == *id)
                .map(planner::drop_length_for)
                .unwrap_or(planner::DEFAULT_BLOCK_MINUTES),
            _ => planner::DEFAULT_BLOCK_MINUTES,
        };

        let (start, minutes) = planner::preview(drag, minutes_at_pointer, default_minutes);
        // Moving an event keeps its whole length, even past midnight, where a
        // task's block is pulled back to end by it (the owner, v2.0.1).
        if let PlannerDrag::Move { id, grab_offset, minutes: whole, .. } = *drag
            && self.board.items.iter().any(|item| item.id == id && item.is_event)
        {
            return Some(planner::event_span(minutes_at_pointer - grab_offset as f32, whole as f32));
        }
        Some((start, minutes))
    }

    /// Show an error.
    ///
    /// A second error raised before the first has been read is **appended
    /// under it**, not written over it. There is one error window, and an
    /// unread error that quietly vanished — a failed save replaced by the
    /// failed config write that followed it — is the worst kind, because the
    /// first one is usually the explanation of the second. Bounded, so a
    /// failure that repeats every frame cannot grow the window past the
    /// screen; and the same message twice in a row is shown once.
    fn show_error(&mut self, errortext: String) {
        if self.error_flag && !self.error_text.is_empty() {
            if self.error_text.ends_with(&errortext) {
                return;
            }
            if self.error_text.len() >= ERROR_TEXT_CAP {
                if !self.error_text.ends_with(ERROR_TEXT_MORE) {
                    self.error_text.push_str(ERROR_TEXT_MORE);
                }
                return;
            }
            self.error_text.push_str("\n\n");
            self.error_text.push_str(&errortext);
            return;
        }
        self.error_flag = true;
        self.error_text = errortext;
    }

    /// True when any modal/overlay window is open. This is the single source of
    /// truth for "is the calendar covered" — used both to suppress the calendar
    /// tap/drag machine and to clear the hovered cell. It replaces two
    /// hand-maintained flag disjunctions that had drifted apart and *both* missed
    /// the map picker and colour-scheme editor (so calendar input leaked behind
    /// them). Adding a future modal means adding one line to `modal_over_planner`.
    fn any_modal_open(&self) -> bool {
        self.planner_flag || self.modal_over_planner()
    }

    /// The same list minus the planner itself — that is, "is something stacked
    /// on top of the planner". The planner's keyboard shortcuts stand down for
    /// it: a confirmation dialog raised from the footer must not have the day
    /// step out from under it when the user reaches for an arrow key, and Escape
    /// belongs to the topmost window.
    fn modal_over_planner(&self) -> bool {
        self.new_task_flag
            || self.new_event_flag
            || self.settings_flag
            || self.archive_view.open
            || self.error_flag
            || self.user_wants_to_complete_task_flag
            || self.user_wants_to_delete_task_flag
            || self.coordinates_map_flag
            || self.color_picker_flag
            || self.edit_colorscheme_flag
            || self.rename_colorscheme_flag
            || self.user_wants_to_delete_colorscheme_flag
    }

    /// Take an item off the board and file what became of it.
    ///
    /// Both endings come through here. Completing and deleting used to be
    /// different in kind — completing wrote an archive row, deleting simply
    /// dropped the item, so a task you gave up on left no trace that it had
    /// ever existed and the README's promise that deleted items are kept was
    /// untrue. They are the same act with a different `Outcome` now, and the
    /// ledger is what tells them apart.
    ///
    /// The item is removed from the live set whether or not the write
    /// succeeded: refusing to complete a task because the disk is full is the
    /// wrong trade, so the failure is reported and the removal stands.
    fn retire_active_thing(&mut self, id: u64, outcome: Outcome) {
        // The board files first and only removes if the filing worked: a ✓
        // that reports why it did nothing is a far better failure than one
        // that quietly eats the task. A stale confirmation for an item that
        // is already gone is simply dismissed, not reported.
        let command = match outcome {
            Outcome::Finished => board::Command::Complete { id, at: Some(crate::clock::now()) },
            Outcome::Dropped => board::Command::Delete { id, at: Some(crate::clock::now()) },
        };
        if let Err(error) = self.apply(command)
            && error.status != 410
        {
            self.show_error(error.message);
        }
        if self.planner_selection == Some(id) {
            self.planner_selection = None;
            self.planner_selected_session = None;
        }
        self.dismiss_retire_confirmations_for(id);
    }

    /// Close a complete/delete confirmation that is asking about `id` — and
    /// only that one. The phone retires items too now, and a ✓ tapped there
    /// must not answer a "delete this?" the desk is still looking at about
    /// something else.
    fn dismiss_retire_confirmations_for(&mut self, id: u64) {
        if self.confirm_complete_task == Some(id) {
            self.confirm_complete_task = None;
            self.user_wants_to_complete_task_flag = false;
        }
        if self.confirm_delete_task == Some(id) {
            self.confirm_delete_task = None;
            self.user_wants_to_delete_task_flag = false;
        }
    }

    /// Open or close the archive window.
    ///
    /// Opening reads the log if it has not been read yet, and that is the only
    /// time it is read: closing keeps it, so re-opening is free and the
    /// planner's ghosts can consult the same copy without touching the disk.
    /// The old version threw the loaded rows away on close and re-read the
    /// first page from the file on every open.
    fn toggle_archive(&mut self) {
        self.archive_view.open = !self.archive_view.open;

        if self.archive_view.open {
            self.load_archive();
        } else {
            self.archive_view.selected = None;
            self.archive_view.confirm_forget = None;
        }
    }

    /// Make sure the log is in memory, reporting a read failure rather than
    /// showing an empty archive as though nothing had ever been finished.
    fn load_archive(&mut self) {
        // The mirror holds the archive from the first refresh on (`deck.rs`).
    }

    /// Put an archived item back on the board.
    ///
    /// Only possible because the record keeps the whole item: its sessions, its
    /// estimate and its horizon come back with it, so a restored task lands
    /// exactly where it was rather than as a bare name the priority scorer
    /// treats as corrupt.
    ///
    /// The row leaves the archive. An archive is a record of what is *out of
    /// play*, and a task you are doing again is not out of play — leaving the
    /// row behind would have the ledger claim it was finished while it sat in
    /// the task list.
    /// Returns the id the item is live under — its old one when that was
    /// free, a fresh one otherwise.
    fn restore_archived(&mut self, key: ArchiveKey) -> Option<u64> {
        let restored = self
            .apply_or_report(board::Command::Restore { id: key.id, archived_at: key.archived_at })
            .and_then(|reply| reply.id);
        if self.archive_view.selected == Some(key) {
            self.archive_view.selected = None;
        }
        self.archive_view.confirm_forget = None;
        restored
    }

    /// Delete an archived row for good. The one irreversible act in the app,
    /// which is why it is the only one in the archive that asks first.
    fn forget_archived(&mut self, key: ArchiveKey) {
        self.apply_or_report(board::Command::ForgetArchived { id: key.id, archived_at: key.archived_at });
        if self.archive_view.selected == Some(key) {
            self.archive_view.selected = None;
        }
        self.archive_view.confirm_forget = None;
    }

    /// The archive window.
    ///
    /// The drawing itself is a free function over `(&ArchiveLog, &mut
    /// ArchiveView)` rather than a method, for a plain borrow reason with a
    /// pleasant consequence: the window reads hundreds of rows *and* offers
    /// buttons that mutate the log, which cannot both hold `&mut self`. Taking
    /// the two fields separately lets the rows be borrowed rather than cloned
    /// every frame, and forces the buttons to return an intent instead of
    /// acting mid-draw — so every change to the archive happens here, in one
    /// place, after the frame is laid out.
    fn show_archive(&mut self, ctx: &Context) {
        if !self.archive_view.open {
            return;
        }

        let palette = self.active_colorscheme;
        // The error window answers Escape itself and is drawn over everything;
        // the archive stands down for it rather than closing underneath the
        // message the key was meant to dismiss.
        let owns_keys = !self.error_flag;
        self.archive_view.synced = self.board.device().is_some_and(|d| d.mode() == taskdeck_device::Mode::Synced);
        let action = archive_window(ctx, &self.board.archive, &mut self.archive_view, palette, owns_keys);

        match action {
            Some(ArchiveAction::Close) => self.toggle_archive(),
            Some(ArchiveAction::Restore(key)) => {
                self.restore_archived(key);
            }
            Some(ArchiveAction::Forget(key)) => self.forget_archived(key),
            Some(ArchiveAction::Purge) => {
                self.archive_view.confirm_forget = None;
                self.sync_ui.purge_open = true;
                self.sync_ui.more = true;
                self.settings_flag = true;
            }
            None => {}
        }
    }

    fn display_date_entering(&mut self, ui: &mut Ui) {
        let space_font = FontId::new(14.0, FontFamily::Name("space".into()));

        egui::Frame::default()
            .stroke(Stroke::new(0.9, Color32::from_white_alpha(80)))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(Margin { left: 3, right: 3, top: 0, bottom: 2 })
            .show(ui, |ui| {
                ui.set_max_height(35.0);

                ui.horizontal_centered(|ui| {
                    // Constrain the day picker to the days that actually exist in
                    // the selected month/year (e.g. Feb has 28/29), and snap an
                    // already-selected day back into range when the month changes,
                    // so invalid dates like "Feb 31" can't be entered.
                    let max_day = utilities::days_in_month(self.year_input, self.month_input as u32) as i32;
                    self.day_input = self.day_input.clamp(1, max_day);

                    ComboBox::from_id_salt("day")
                        .width(40.0)
                        .selected_text(RichText::from(format!("{:02}", self.day_input)).font(space_font.clone()))
                        .show_ui(ui, |ui| {
                            for day in 1..=max_day {
                                ui.selectable_value(
                                    &mut self.day_input,
                                    day,
                                    RichText::from(format!("{:02}", day)).font(space_font.clone()),
                                );
                            }
                        });
                    ui.label(RichText::new(".").font(space_font.clone()));

                    ComboBox::from_id_salt("month")
                        .width(40.0)
                        .selected_text(RichText::from(format!("{:02}", self.month_input)).font(space_font.clone()))
                        .show_ui(ui, |ui| {
                            for month in 1..=12 {
                                ui.selectable_value(
                                    &mut self.month_input,
                                    month,
                                    RichText::from(format!("{:02}", month)).font(space_font.clone()),
                                );
                            }
                        });
                    ui.label(RichText::new(".").font(space_font.clone()));

                    ComboBox::from_id_salt("year")
                        .width(60.0)
                        .selected_text(RichText::from(format!("{}", self.year_input)).font(space_font.clone()))
                        .show_ui(ui, |ui| {
                            for year in 2000..=2100 {
                                ui.selectable_value(
                                    &mut self.year_input,
                                    year,
                                    RichText::from(year.to_string()).font(space_font.clone()),
                                );
                            }
                        });

                    ui.add_space(10.0);

                    ComboBox::from_id_salt("hour")
                        .width(35.0)
                        .selected_text(RichText::from(format!("{:02}", self.hour_input)).font(space_font.clone()))
                        .show_ui(ui, |ui| {
                            for hour in 0..=23 {
                                ui.selectable_value(
                                    &mut self.hour_input,
                                    hour,
                                    RichText::from(format!("{:02}", hour)).font(space_font.clone()),
                                );
                            }
                        });
                    ui.label(RichText::new(":").font(space_font.clone()));

                    ComboBox::from_id_salt("minute")
                        .width(35.0)
                        .selected_text(RichText::from(format!("{:02}", self.minute_input)).font(space_font.clone()))
                        .show_ui(ui, |ui| {
                            for minute in 0..=59 {
                                ui.selectable_value(
                                    &mut self.minute_input,
                                    minute,
                                    RichText::from(format!("{:02}", minute)).font(space_font.clone()),
                                );
                            }
                        });
                });
            });
    }

    /// Read the user config, set `key` to a typed value, and write it back.
    /// Single source of truth for the read-parse-set-write boilerplate every
    /// runtime setter used to duplicate. Values go in with their real TOML type
    /// (bool / integer / float-array / string) — never stringified numbers — so
    /// this agrees with the startup writer (`write_normalized_config`).
    fn write_config_value(
        &self,
        key: &str,
        value: impl Into<toml_edit::Value>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        crate::initialization::write_config_value(&self.userconfig_path, key, value)
    }

    /// As `write_config_value`, but routes any failure to the error window
    /// instead of silently dropping it (disk full, permissions, locked file).
    fn persist_config_value(&mut self, key: &str, value: impl Into<toml_edit::Value>) {
        if let Err(e) = self.write_config_value(key, value) {
            self.show_error(format!("Could not save setting \"{}\":\n{}", key, e));
        }
    }

    /// Apply the weeks the settings sheet is offering (`week_input`).
    ///
    /// Called when the number is *settled* — the drag stopped, or the field
    /// lost focus — never per step: each apply rebuilds the calendar model for
    /// up to ten years of days, and doing that on every tick of a drag would
    /// make the control feel like it was fighting back.
    fn set_calendar_weeks(&mut self) {
        let clamped = self.week_input.clamp(
            crate::initialization::CALENDAR_WEEKS_MIN,
            crate::initialization::CALENDAR_WEEKS_MAX,
        );
        self.week_input = clamped;

        if clamped == self.calendar_weeks_to_show {
            return;
        }

        self.calendar_weeks_to_show = clamped;
        self.persist_config_value("calendar_weeks_to_show", clamped as i64);
        // Apply immediately rather than only after a restart: rebuild the
        // calendar model and resize the per-row animation cache.
        self.summarize_calendar();
        self.sync_calendar_caches();
    }
    /// Keep the whole layout inside the window by scaling the UI.
    ///
    /// The three columns are laid out at fixed point sizes adding up to
    /// [`DESIGN_WIDTH_POINTS`], which fits a 1920×1080 monitor at 100% display
    /// scaling — the setup this was built on — and nothing narrower. A HiDPI
    /// display reports *half* as many points as pixels, so a 3024px Retina screen
    /// is 1512 points and silently pushed the weather/notepad column off the right
    /// edge; Windows at 125% or 150% scaling does the same thing.
    ///
    /// Rather than re-tuning the hand-fitted widget geometry, this adjusts egui's
    /// zoom factor, which changes how many points the window is worth. The
    /// automatic value is the largest scale (never above 100%) at which the design
    /// width still fits.
    ///
    /// The computation is a fixed point, not a feedback loop: the window's
    /// physical width and native scale factor are both independent of the zoom, so
    /// `points × zoom` is a constant and re-running this on the next frame yields
    /// the same answer.
    fn apply_ui_scale(&mut self, ctx: &Context) {
        let target = if self.skin().own_screen {
            // CONSOLE (§14.19) fits its whole screen, by width and height, as
            // it is: no quarter steps, no limit at 100 %, no scale by hand.
            let size = ctx.viewport_rect().size() * ctx.zoom_factor();
            if size.x <= 0.0 || size.y <= 0.0 {
                return;
            }
            crate::skin::console::fit(size)
        } else if self.ui_scale_percent == UI_SCALE_AUTO {
            let current_zoom = ctx.zoom_factor();
            let width_in_points = ctx.viewport_rect().width();
            if width_in_points <= 0.0 {
                return;
            }
            // width_in_points * current_zoom is the window's width in
            // native-scale points, which is what the design width is expressed in.
            let fits_at = width_in_points * current_zoom / DESIGN_WIDTH_POINTS;

            // Quantize so the resulting points-per-pixel lands on a quarter
            // step. The app is set in Fixedsys, a pixel font (see
            // `snap_font_points`): an arbitrary scale like 0.78125 gives a
            // points-per-pixel of 1.5625, at which almost no text size is a
            // whole number of pixels and everything looks slightly melted.
            // Rounding *down* to a step keeps the layout fitting — it only ever
            // makes the UI smaller than strictly required.
            let native = ctx
                .input(|i| i.viewport().native_pixels_per_point)
                .unwrap_or(1.0)
                .max(0.1);
            fitted_ui_scale(fits_at, native)
        } else {
            self.ui_scale_percent as f32 / 100.0
        };

        // egui rebuilds every cached galley when the zoom changes, so only write
        // when it actually moved. The epsilon also stops sub-pixel jitter in the
        // automatic value from re-laying out the UI every frame.
        if (ctx.zoom_factor() - target).abs() > 0.001 {
            ctx.set_zoom_factor(target);
        }

        // The text sizes are snapped to whole pixels *at the current scale*, so
        // they have to be recomputed whenever the scale actually changes —
        // otherwise they stay snapped to the scale the app started at.
        let pixels_per_point = ctx.pixels_per_point();
        if (pixels_per_point - self.last_font_ppp).abs() > 0.001 {
            self.last_font_ppp = pixels_per_point;
            set_styles(ctx);
        }
    }

    /// Apply a UI scale: the slider's percentage, or the automatic fit.
    ///
    /// The slider goes on to `UI_SCALE_MAX`, twice the design; the fit stops
    /// at the design size (`fitted_ui_scale`).
    ///
    /// Like the week count, this is called when the control settles rather than
    /// per step — the scale is what every point in the window is measured in,
    /// so changing it mid-drag moves the slider out from under the pointer.
    fn set_ui_scale(&mut self, automatic: bool) {
        self.ui_scale_input = self.ui_scale_input.clamp(UI_SCALE_MIN, UI_SCALE_MAX);
        let applied = if automatic {
            UI_SCALE_AUTO
        } else {
            clamp_ui_scale_percent(self.ui_scale_input)
        };

        if applied == self.ui_scale_percent {
            return;
        }
        self.ui_scale_percent = applied;
        self.persist_config_value("ui_scale_percent", applied as i64);
    }

    /// Persist the background brightness. The value itself is live — it is one
    /// multiply in the draw — so only the write to disk waits for the drag to
    /// stop.
    /// Reads the images folder's pictures again (the window has the focus
    /// back: one may have been added there), keeping the chosen one chosen.
    fn refresh_background_options(&mut self) {
        let options = self.dirs.background_options();
        if options == self.background_options {
            return;
        }
        self.selected_background_index = reselect(&self.background_options, self.selected_background_index, &options);
        self.background_options = options;
    }

    /// Applies the blur dial: the picture made again with it, and the dial
    /// written to the file.
    fn set_background_blur(&mut self, ctx: &Context) {
        self.background_blur_percent = self.background_blur_percent.min(100);
        if let Some(name) = self.background_options.get(self.selected_background_index).cloned() {
            self.load_backdrop(ctx, name);
        }
        self.persist_config_value("background_blur_percent", self.background_blur_percent as i64);
    }

    fn set_background_tint(&mut self) {
        let clamped = self.background_image_tint_percent.clamp(0, 100);
        self.background_image_tint_percent = clamped;
        self.persist_config_value("background_image_tint_percent", clamped as i64);
    }

    /* ─────────────────────── The settings sheet ─────────────────────── */

    /// What the window looks like: the picture behind it, how bright it is, and
    /// which palette tints the items on the calendar.
    fn settings_appearance(&mut self, ui: &mut Ui, ctx: &Context) {
        settings_section(ui, "APPEARANCE", "settings_appearance", |ui| {
            settings_row(ui, "Background", |ui| {
                if self.background_options.is_empty() {
                    settings_note(ui, "nothing in the images folder");
                } else {
                    // An index left over from a picture that has since been
                    // deleted would index off the end of the list — which is
                    // what the old sheet did, and it panicked.
                    self.selected_background_index =
                        self.selected_background_index.min(self.background_options.len() - 1);
                    let previous_index = self.selected_background_index;

                    ComboBox::from_id_salt("background_combo")
                        .width(SETTINGS_CONTROL_WIDTH)
                        .selected_text(
                            RichText::new(&self.background_options[previous_index])
                                .size(SETTINGS_LABEL_SIZE),
                        )
                        .show_ui(ui, |ui| {
                            for (index, name) in self.background_options.iter().enumerate() {
                                ui.selectable_value(
                                    &mut self.selected_background_index,
                                    index,
                                    RichText::new(name).size(SETTINGS_LABEL_SIZE),
                                );
                            }
                        });

                    // The recycling sign it had before the settings sheet was
                    // rebuilt (the owner, v2.0.1); a word squeezed into the row.
                    let reload = settings_button(ui, "♻")
                        .on_hover_text("Read the picture off disk again");

                    if previous_index != self.selected_background_index || reload.clicked() {
                        let name = self.background_options[self.selected_background_index].clone();
                        self.load_backdrop(ctx, name.clone());
                        self.persist_config_value("background", name);
                    }
                }
            });

            // The folder the pictures come from, opened in Finder or Explorer
            // (made if missing), so one can be dropped in without knowing where
            // the data folder lives; the list is read again when the window has
            // the focus back.
            settings_row(ui, "", |ui| {
                let open = settings_button(ui, "Open folder")
                    .on_hover_text("Show the images folder, to add or remove pictures");
                if open.clicked()
                    && let Err(e) = open_folder(&self.dirs.images)
                {
                    self.show_error(format!("Could not open the images folder {}:\n{e}", self.dirs.images.display()));
                }
                settings_note(ui, "drop a picture in, then choose it above");
            });

            settings_row(ui, "Picture brightness", |ui| {
                let slider = ui.add(
                    egui::Slider::new(&mut self.background_image_tint_percent, 0..=100)
                        .suffix("%")
                        .trailing_fill(true),
                );
                // The picture follows the slider live; only the write to disk
                // waits for the drag to end.
                if slider.drag_stopped() || slider.lost_focus() {
                    self.set_background_tint();
                }
            });

            // How soft the picture is (the owner: "a little bit of blur"). The
            // blur is baked into the texture on the CPU (about 26 ms a
            // megapixel), so the picture is made again only when the drag
            // ends, not at every step. The file's dial runs to 100; the slider
            // to 30, which is already very soft, and a larger number from the
            // file is shown, not cut, until the slider is moved.
            settings_row(ui, "Picture blur", |ui| {
                let slider = ui.add(
                    egui::Slider::new(&mut self.background_blur_percent, 0..=BACKGROUND_BLUR_SLIDER_MAX)
                        .clamping(egui::SliderClamping::Edits)
                        .trailing_fill(true),
                );
                if slider.drag_stopped() || slider.lost_focus() {
                    self.set_background_blur(ctx);
                }
            });

            settings_row(ui, "Colour scheme", |ui| {
                let name = self
                    .colorschemes
                    .get(&self.selected_colorscheme_id)
                    .map(|scheme| scheme.name.clone())
                    .unwrap_or_else(|| "none".to_string());
                ui.label(
                    RichText::new(name)
                        .size(SETTINGS_LABEL_SIZE)
                        .color(Color32::from_white_alpha(205)),
                );
                if settings_button(ui, "Manage").clicked() {
                    self.color_picker_flag = true;
                }
            });
        });
    }

    /// The window itself: how big everything is drawn, where it opens, and what
    /// it shows about itself.
    fn settings_window_section(&mut self, ui: &mut Ui, ctx: &Context) {
        settings_section(ui, "WINDOW", "settings_window", |ui| {
            settings_row(ui, "UI scale", |ui| {
                let mut automatic = self.ui_scale_percent == UI_SCALE_AUTO;
                if ui
                    .checkbox(
                        &mut automatic,
                        RichText::new("Fit to window").size(SETTINGS_LABEL_SIZE),
                    )
                    .changed()
                {
                    self.set_ui_scale(automatic);
                }
                if automatic {
                    settings_note(ui, format!("now {}%", (ctx.zoom_factor() * 100.0).round()));
                }
            });

            settings_row(ui, "", |ui| {
                let automatic = self.ui_scale_percent == UI_SCALE_AUTO;
                let slider = ui.add_enabled(
                    !automatic,
                    egui::Slider::new(&mut self.ui_scale_input, UI_SCALE_MIN..=UI_SCALE_MAX)
                        .suffix("%")
                        .trailing_fill(true),
                );
                // Applied when the drag ends, never during it: the scale is
                // what every point in the window is measured in, so applying it
                // live drags the slider out from under the pointer.
                if slider.drag_stopped() || slider.lost_focus() {
                    self.set_ui_scale(false);
                }
            });

            settings_row(ui, "Opens on", |ui| {
                if self.monitor_options.is_empty() {
                    // winit reports unnamed monitors as `None`, and some
                    // headless or remote setups report none at all.
                    settings_note(ui, "no monitors detected");
                } else {
                    // Sync the index to the saved name, falling back to the
                    // first monitor when the saved one is not plugged in.
                    let previous_index = self
                        .monitor_options
                        .iter()
                        .position(|name| name == &self.selected_monitor_name)
                        .unwrap_or(0);
                    self.selected_monitor_index = previous_index;

                    let selected_text = self
                        .monitor_options
                        .get(previous_index)
                        .cloned()
                        .unwrap_or_default();

                    ComboBox::from_id_salt("monitor_combo")
                        .width(SETTINGS_CONTROL_WIDTH)
                        .selected_text(RichText::new(selected_text).size(SETTINGS_LABEL_SIZE))
                        .show_ui(ui, |ui| {
                            for (index, name) in self.monitor_options.iter().enumerate() {
                                ui.selectable_value(
                                    &mut self.selected_monitor_index,
                                    index,
                                    RichText::new(name).size(SETTINGS_LABEL_SIZE),
                                );
                            }
                        });

                    if previous_index != self.selected_monitor_index {
                        self.set_selected_monitor_name();
                    }
                }
            });

            settings_row(ui, "", |ui| {
                // The window is bound to its monitor at startup, so this is the
                // one setting that cannot take effect where it is made.
                settings_note(ui, "takes effect at the next start");
                if settings_button(ui, "Restart now").clicked() {
                    self.restart_self();
                }
            });

            settings_row(ui, "On startup", |ui| {
                let previous = self.start_in_fullscreen;
                ui.checkbox(
                    &mut self.start_in_fullscreen,
                    RichText::new("Open fullscreen").size(SETTINGS_LABEL_SIZE),
                );
                if previous != self.start_in_fullscreen {
                    self.persist_config_value("start_in_fullscreen", self.start_in_fullscreen);
                }
                settings_note(ui, "F11 either way");
            });

            settings_row(ui, "Diagnostics", |ui| {
                let previous = self.enable_fps_counter;
                ui.checkbox(
                    &mut self.enable_fps_counter,
                    RichText::new("Show the frame rate").size(SETTINGS_LABEL_SIZE),
                );
                if previous != self.enable_fps_counter {
                    self.persist_config_value("enable_fps_counter", self.enable_fps_counter);
                }
            });

            // Auto by default (r-7, the owner's decision): twice the refresh
            // rate of the display the window is on. A fixed number is for a
            // laptop on battery; uncapped is the flat-out loop of §14.1.
            settings_row(ui, "Frame rate", |ui| {
                let mut choice = FrameCapChoice::of(self.frame_cap_fps);
                let before = choice;
                ui.radio_value(&mut choice, FrameCapChoice::Auto, RichText::new("Auto (twice the display)").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut choice, FrameCapChoice::Fixed, RichText::new("Fixed").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut choice, FrameCapChoice::Uncapped, RichText::new("Uncapped").size(SETTINGS_LABEL_SIZE));
                if choice != before {
                    self.set_frame_cap(choice);
                }
            });

            settings_row(ui, "", |ui| {
                let capped = FrameCapChoice::of(self.frame_cap_fps) == FrameCapChoice::Fixed;
                let slider = ui.add_enabled(
                    capped,
                    egui::Slider::new(&mut self.frame_cap_input, FRAME_CAP_MIN..=FRAME_CAP_MAX)
                        .suffix(" fps")
                        .trailing_fill(true),
                );
                if slider.drag_stopped() || slider.lost_focus() {
                    self.set_frame_cap(FrameCapChoice::Fixed);
                }
            });
            // On a row of its own: beside the slider it was cut short (the
            // owner, v2.0.1).
            settings_row(ui, "", |ui| {
                settings_note(
                    ui,
                    match FrameCapChoice::of(self.frame_cap_fps) {
                        FrameCapChoice::Auto => "twice the display's refresh rate (with vsync, the display's own)",
                        FrameCapChoice::Fixed => "easier on a laptop battery",
                        FrameCapChoice::Uncapped => "as fast as the GPU allows: a laptop runs hot",
                    },
                );
            });

            // How frames reach the screen (v2.0.1). Applied on the next frame:
            // `App` configures the surface again.
            settings_row(ui, "Presentation", |ui| {
                use crate::initialization::Presentation;
                let before = self.presentation;
                ui.radio_value(&mut self.presentation, Presentation::LowLatency, RichText::new("Low latency").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut self.presentation, Presentation::Vsync, RichText::new("Vsync").size(SETTINGS_LABEL_SIZE));
                if self.presentation != before {
                    self.persist_config_value("present_mode", crate::initialization::presentation_to_file(self.presentation));
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(
                    ui,
                    match self.presentation {
                        crate::initialization::Presentation::LowLatency => "the newest frame at each refresh, as fast as the cap allows",
                        crate::initialization::Presentation::Vsync => "every frame on the display's beat: even, but a frame of delay",
                    },
                );
            });
            if !self.gpu_summary.is_empty() {
                settings_row(ui, "", |ui| settings_note(ui, format!("now: {}", self.gpu_summary)));
            }

            // The trial layouts (v2.0.1, §14.7): the owner tries Michael's two
            // concepts on this desktop. F8 does the same from the main screen.
            settings_row(ui, "Layout (trial)", |ui| {
                use crate::initialization::TrialLayout;
                let mut chosen = self.trial_layout;
                for layout in [TrialLayout::Current, TrialLayout::A, TrialLayout::B] {
                    ui.radio_value(&mut chosen, layout, RichText::new(layout.label()).size(SETTINGS_LABEL_SIZE));
                }
                if chosen != self.trial_layout {
                    self.set_trial_layout(chosen);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F8 switches on the main screen; the calendar and its animation are the same in all three");
            });

            // The trial font (v2.0.1, §14.8): the names' and the cards' faces.
            settings_row(ui, "Font (trial)", |ui| {
                use crate::initialization::TrialFont;
                let mut chosen = self.trial_font;
                let named = |font: TrialFont| format!("{} · {}", font.label(), font.style());
                ComboBox::from_id_salt("trial_font")
                    .selected_text(RichText::new(named(chosen)).size(SETTINGS_LABEL_SIZE))
                    .show_ui(ui, |ui| {
                        for font in TrialFont::ALL {
                            ui.selectable_value(&mut chosen, font, RichText::new(named(font)).size(SETTINGS_LABEL_SIZE));
                        }
                    });
                if chosen != self.trial_font {
                    let ctx = ui.ctx().clone();
                    self.set_trial_font(&ctx, chosen);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F9 switches, Shift+F9 goes back: the names and the cards' text; times stay in Space Mono, the rest in Fixedsys");
            });

            // The glow trial (v2.0.1, §14.9).
            settings_row(ui, "Glow (trial)", |ui| {
                use crate::initialization::TrialGlow;
                let mut chosen = self.trial_glow;
                for glow in [TrialGlow::Off, TrialGlow::Soft, TrialGlow::Medium, TrialGlow::Strong] {
                    ui.radio_value(&mut chosen, glow, RichText::new(glow.label()).size(SETTINGS_LABEL_SIZE));
                }
                if chosen != self.trial_glow {
                    self.set_trial_glow(chosen);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F10 switches: a halo behind text (the cards' day numbers too), shadows and frost behind panels");
            });

            // How text is drawn (v2.0.1, §14.10).
            settings_row(ui, "Text (trial)", |ui| {
                use crate::initialization::TrialText;
                let mut chosen = self.trial_text;
                for text in [TrialText::Egui, TrialText::Light, TrialText::Soft] {
                    ui.radio_value(&mut chosen, text, RichText::new(text.label()).size(SETTINGS_LABEL_SIZE));
                }
                if chosen != self.trial_text {
                    let ctx = ui.ctx().clone();
                    self.set_trial_text(&ctx, chosen);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F12 switches: how the outline faces are fitted to the pixels; Fixedsys is the same in all three");
            });

            // The cards in motion (v2.0.1, §14.11).
            settings_row(ui, "Cards in motion (trial)", |ui| {
                let mut steady = self.trial_steady_cards;
                ui.radio_value(&mut steady, false, RichText::new("As before").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut steady, true, RichText::new("Steady").size(SETTINGS_LABEL_SIZE));
                if steady != self.trial_steady_cards {
                    self.set_trial_card_motion(steady);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F7 switches: steady paints each card from a whole pixel, so its shape, text and halo move as one; the animation is the same");
            });

            // The unified panes (v2.0.1, §14.12).
            settings_row(ui, "Panes (trial)", |ui| {
                let mut on = self.trial_panes;
                ui.radio_value(&mut on, false, RichText::new("Off").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut on, true, RichText::new("On").size(SETTINGS_LABEL_SIZE));
                if on != self.trial_panes {
                    self.set_trial_panes(on);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F5 switches: in layouts A and B, the tasks and the weather each one pane of Next up's glass, the rows and hours open on it");
            });

            // The neon cards (v2.0.1, §14.13).
            settings_row(ui, "Neon cards (trial)", |ui| {
                let mut on = self.trial_neon;
                ui.radio_value(&mut on, false, RichText::new("Off").size(SETTINGS_LABEL_SIZE));
                ui.radio_value(&mut on, true, RichText::new("On").size(SETTINGS_LABEL_SIZE));
                if on != self.trial_neon {
                    self.set_trial_neon(on);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F6 switches: each card dark glass lit from its edges in its own colour; the animation is the same");
            });

            // The skin (v2.0.1, §14.14).
            settings_row(ui, "Skin (trial)", |ui| {
                use crate::initialization::TrialSkin;
                let mut chosen = self.trial_skin;
                egui::ComboBox::from_id_salt("trial_skin")
                    .selected_text(RichText::new(chosen.label()).size(SETTINGS_LABEL_SIZE))
                    .show_ui(ui, |ui| {
                        for skin in TrialSkin::ALL {
                            ui.selectable_value(&mut chosen, skin, RichText::new(skin.label()).size(SETTINGS_LABEL_SIZE));
                        }
                    });
                if chosen != self.trial_skin {
                    let ctx = ui.ctx().clone();
                    self.set_trial_skin(&ctx, chosen);
                }
            });
            settings_row(ui, "", |ui| {
                settings_note(ui, "F4 goes through the skins, Shift+F4 back. PASSE-PARTOUT lays a mat board over the photograph, free days are windows onto it; its own faces, whatever F9 says");
            });
        });
    }

    /// The date and the clock at the top right, large; drawn once a minute
    /// while the app sleeps (`next_change`). Their faces and inks are the
    /// skin's (§14.16): PASSE-PARTOUT's clock in Instrument Serif and its date
    /// in ivory (§14.14).
    fn top_clock(&self, ui: &mut Ui) {
        let (date, time) = top_clock_texts(self.date);
        // On a plate (BEVEL DELUXE's) it hangs under the bar (`paint_clock_plate`).
        let crate::skin::Clock::InBar { face, size, ink, date: date_ink, nudge } = self.skin().clock else { return };
        let (time_font, time_ink) = (FontId::new(size, FontFamily::Name(face.into())), ink);
        let time = ui.painter().layout_no_wrap(time, time_font, time_ink);
        let date = ui.painter().layout_no_wrap(date, FontId::new(13.0, FontFamily::Name("space".into())), date_ink);
        let (rect, _) = ui.allocate_exact_size(vec2(date.size().x + 12.0 + time.size().x, TOP_KEY_HEIGHT), egui::Sense::hover());
        let date_at = pos2(rect.left(), rect.center().y - date.size().y / 2.0 + 1.0);
        let time_at = pos2(rect.right() - time.size().x, rect.center().y - time.size().y / 2.0 + nudge);
        crate::glow::galley(ui.painter(), date_at, date, date_ink);
        crate::glow::galley(ui.painter(), time_at, time, time_ink);
    }

    /// The clock on its plate, hanging from the top bar at the right of
    /// `screen` (BEVEL DELUXE's, §14.17): the time large and embossed, the
    /// weekday and the date beside it.
    fn paint_clock_plate(&self, painter: &egui::Painter, screen: Rect) {
        // LEADLIGHT's clock is a light of its own (§14.18).
        if let crate::skin::Clock::Leaded(_) = self.skin().clock {
            use crate::skin::leadlight as lead;
            let images = crate::skin::images::current();
            let frost = |r: Rect| self.frost_shape(r, 0);
            let kit = lead::Kit::new(images.as_deref(), &frost);
            let (_, time) = top_clock_texts(self.date);
            lead::paint_clock(&kit, painter, lead::Regions::of(screen).clock, &time, &self.date.format("%A").to_string(), &self.date.format("%-d %B %Y").to_string());
            return;
        }
        let crate::skin::Clock::Plate(plate) = self.skin().clock else { return };
        let Some(images) = crate::skin::images::current() else { return };
        let rect = Rect::from_min_size(pos2(screen.right() - plate.right - plate.size[0], screen.top()), vec2(plate.size[0], plate.size[1]));
        painter.add(images.nine(&plate.plate, rect, Color32::WHITE));
        let (_, time) = top_clock_texts(self.date);
        let font = |(face, size): (&str, f32)| FontId::new(size, FontFamily::Name(face.into()));
        let time = painter.layout_no_wrap(time, font(plate.time), plate.time_ink);
        let at = (rect.min + vec2(plate.time_at[0], plate.time_at[1])).round();
        painter.add(egui::Shape::galley_with_override_text_color(at + vec2(1.0, 1.0), time.clone(), plate.emboss));
        let right = at.x + time.size().x + plate.gap;
        painter.galley(at, time, plate.time_ink);
        let day = painter.layout_no_wrap(self.date.format("%A").to_string().to_uppercase(), font(plate.day), plate.time_ink);
        let day_height = day.size().y;
        painter.galley(pos2(right, at.y + 2.0), day, plate.time_ink);
        let date = painter.layout_no_wrap(self.date.format("%-d %B %Y").to_string(), font(plate.date), plate.date_ink);
        painter.galley(pos2(right, at.y + 2.0 + day_height + 2.0), date, plate.date_ink);
    }

    /// The skin's description (§14.16).
    pub(crate) fn skin(&self) -> &'static crate::skin::Skin {
        crate::skin::of(self.trial_skin)
    }

    /// The glow: the skin's when it sets one, else F10's (§14.16).
    pub(crate) fn glow(&self) -> crate::initialization::TrialGlow {
        self.skin().glow.unwrap_or(self.trial_glow)
    }

    /// Whether the unified panes are on (§14.12): F5's, on the glass panels
    /// they are made for.
    pub(crate) fn panes(&self) -> bool {
        self.trial_panes
            && match self.skin().panels {
                crate::skin::Panels::Glass => true,
                crate::skin::Panels::Mat | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => false,
            }
    }

    /// The cards' colours for the six colour slots: the skin's when it brings
    /// its own (§14.18), else the owner's colour scheme's.
    pub(crate) fn palette(&self) -> [Color32; 6] {
        self.skin().palette.unwrap_or(self.active_colorscheme)
    }

    /// The layout: the skin's when it is drawn for one, else F8's (§14.16).
    pub(crate) fn layout(&self) -> crate::initialization::TrialLayout {
        self.skin().layout.unwrap_or(self.trial_layout)
    }

    /// The skin (v2.0.1, §14.14, §14.16), saved for this desktop: its faces
    /// loaded at once, its glow set, and the photograph made again with its
    /// unblurred copy when the skin cuts windows onto it.
    fn set_trial_skin(&mut self, ctx: &Context, skin: crate::initialization::TrialSkin) {
        self.trial_skin = skin;
        crate::skin::set(skin);
        load_skin_pictures(ctx);
        load_fonts(ctx, self.trial_font, self.trial_text);
        apply_text_rendering(ctx, self.trial_text);
        crate::glow::set(self.glow());
        let windows = self.skin().backdrop.windows();
        if windows
            && self.crisp_photo.is_none()
            && let Some(name) = self.background_options.get(self.selected_background_index).cloned()
        {
            self.load_backdrop(ctx, name);
        }
        if !windows {
            self.crisp_photo = None;
        }
        if !self.skin().own_screen {
            self.console.rest();
        }
        self.persist_config_value("trial_skin", crate::initialization::trial_skin_to_file(skin));
    }

    /// The photograph `name`, with its frost, its frost's lightness, and when
    /// the skin cuts windows onto it (PASSE-PARTOUT's) its unblurred copy.
    fn load_backdrop(&mut self, ctx: &Context, name: String) {
        let (picture, frost, levels, crisp) = set_background(ctx, &self.dirs, name, self.background_blur_percent, self.skin().backdrop.windows());
        self.background_image_texture = Some(picture);
        self.background_frost = Some(frost);
        self.frost_levels = Some(levels);
        self.crisp_photo = crisp;
    }

    /// The unified panes (v2.0.1, §14.12), saved for this desktop.
    fn set_trial_panes(&mut self, on: bool) {
        self.trial_panes = on;
        self.persist_config_value("trial_panes", crate::initialization::trial_switch_to_file(on));
    }

    /// The neon cards (v2.0.1, §14.13), saved for this desktop.
    fn set_trial_neon(&mut self, on: bool) {
        self.trial_neon = on;
        crate::neon::set(on);
        self.persist_config_value("trial_neon", crate::initialization::trial_switch_to_file(on));
    }

    /// The cards in motion (v2.0.1, §14.11): steady or as before, saved for
    /// this desktop.
    fn set_trial_card_motion(&mut self, steady: bool) {
        self.trial_steady_cards = steady;
        crate::glow::set_steady(steady);
        self.persist_config_value("trial_card_motion", crate::initialization::trial_card_motion_to_file(steady));
    }

    /// How text is drawn (v2.0.1, §14.10), saved for this desktop and applied
    /// at once.
    fn set_trial_text(&mut self, ctx: &Context, text: crate::initialization::TrialText) {
        self.trial_text = text;
        load_fonts(ctx, self.trial_font, text);
        apply_text_rendering(ctx, text);
        self.persist_config_value("trial_text", crate::initialization::trial_text_to_file(text));
    }

    /// The glow (v2.0.1, §14.9), saved for this desktop.
    fn set_trial_glow(&mut self, glow: crate::initialization::TrialGlow) {
        self.trial_glow = glow;
        crate::glow::set(self.glow());
        self.persist_config_value("trial_glow", crate::initialization::trial_glow_to_file(glow));
    }

    /// The frost behind a panel at `rect` (§14.9): the matching piece of the
    /// more blurred photograph, with the photograph's tint, under whatever the
    /// panel paints. Nothing while the glow is off.
    fn frost_shape(&self, rect: Rect, radius: u8) -> egui::Shape {
        let (Some(frost), Some((screen, uv, tint))) = (self.background_frost.as_ref(), self.backdrop) else {
            return egui::Shape::Noop;
        };
        // The mat's panels have no glass (§14.14), nor have windows (§14.17);
        // LEADLIGHT's coloured glass lies over it (§14.18).
        match self.skin().panels {
            crate::skin::Panels::Mat | crate::skin::Panels::Windows(_) => return egui::Shape::Noop,
            crate::skin::Panels::Glass | crate::skin::Panels::Sashes(_) => {}
        }
        if self.glow() == crate::initialization::TrialGlow::Off || screen.width() <= 0.0 || screen.height() <= 0.0 {
            return egui::Shape::Noop;
        }
        let at = |p: Pos2| {
            pos2(
                uv.min.x + (p.x - screen.min.x) / screen.width() * uv.width(),
                uv.min.y + (p.y - screen.min.y) / screen.height() * uv.height(),
            )
        };
        egui::epaint::RectShape::filled(rect, CornerRadius::same(radius), tint)
            .with_texture(frost.id(), Rect::from_min_max(at(rect.min), at(rect.max)))
            .into()
    }

    /// A window cut in the mat at `rect` (§14.14): the photograph where it
    /// lies on the screen, unblurred and nearly at full light, the cut's
    /// shadow falling inward, and the bevel.
    pub(crate) fn photo_window(&self, rect: Rect, radius: u8) -> Vec<egui::Shape> {
        let (Some(photo), Some((screen, uv, _))) = (self.crisp_photo.as_ref().or(self.background_image_texture.as_ref()), self.backdrop) else {
            return Vec::new();
        };
        if screen.width() <= 0.0 || screen.height() <= 0.0 {
            return Vec::new();
        }
        let at = |p: Pos2| {
            pos2(
                uv.min.x + (p.x - screen.min.x) / screen.width() * uv.width(),
                uv.min.y + (p.y - screen.min.y) / screen.height() * uv.height(),
            )
        };
        let mut shapes: Vec<egui::Shape> = vec![
            egui::epaint::RectShape::filled(rect, CornerRadius::same(radius), WINDOW_LIGHT)
                .with_texture(photo.id(), Rect::from_min_max(at(rect.min), at(rect.max)))
                .into(),
        ];
        shapes.extend(crate::skin::window_frame(rect, radius));
        shapes
    }

    /// The frost at `rect` once more, added to itself `gain` times (0 to 1):
    /// a dark part of the photograph lifted to the panes' ground with its own
    /// colours, not greyed (§14.12). Nothing while the glow is off.
    fn frost_gain_shape(&self, rect: Rect, radius: u8, gain: f32) -> egui::Shape {
        match self.frost_shape(rect, radius) {
            egui::Shape::Rect(mut frost) => {
                let lift = |c: u8| (f32::from(c) * gain.clamp(0.0, 1.0)).round() as u8;
                let tint = frost.fill;
                frost.fill = Color32::from_rgba_premultiplied(lift(tint.r()), lift(tint.g()), lift(tint.b()), 0);
                frost.into()
            }
            other => other,
        }
    }

    /// The shadow and the frost under a panel at `rect`, painted now: for the
    /// panels painted by hand (the trial's), before their own fill.
    fn under_panel(&self, painter: &egui::Painter, rect: Rect, radius: u8) {
        painter.extend(self.glass_under(rect, radius));
    }

    /// What `under_panel` paints: the shadow and the frost, and with the
    /// panes on (§14.12) the wash that brings the frost to the panes' ground.
    fn glass_under(&self, rect: Rect, radius: u8) -> Vec<egui::Shape> {
        // PASSE-PARTOUT has no glass: its panels are the mat's (§14.14); a
        // window paints its own body (§14.17).
        match self.skin().panels {
            crate::skin::Panels::Mat | crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => return Vec::new(),
            crate::skin::Panels::Glass => {}
        }
        let mut glass = vec![
            crate::glow::panel_shadow(self.glow()).as_shape(rect, CornerRadius::same(radius)).into(),
            self.frost_shape(rect, radius),
        ];
        if self.trial_panes {
            glass.push(self.pane_wash_shape(rect, radius));
        }
        glass
    }

    /// The names' and the cards' faces (v2.0.1, §14.8), saved for this desktop
    /// and loaded at once.
    fn set_trial_font(&mut self, ctx: &Context, font: crate::initialization::TrialFont) {
        self.trial_font = font;
        load_fonts(ctx, font, self.trial_text);
        self.persist_config_value("trial_font", crate::initialization::trial_font_to_file(font));
    }

    /// The main screen's layout (v2.0.1, §14.7), saved for this desktop.
    fn set_trial_layout(&mut self, layout: crate::initialization::TrialLayout) {
        self.trial_layout = layout;
        self.dock_day = None;
        self.persist_config_value("trial_layout", crate::initialization::trial_layout_to_file(layout));
    }

    /// Apply the frame-rate setting: auto, the slider's value, or uncapped.
    /// Takes effect on the next frame — `App` reads it every time it
    /// schedules one.
    fn set_frame_cap(&mut self, choice: FrameCapChoice) {
        let value = match choice {
            FrameCapChoice::Auto => FRAME_CAP_AUTO,
            FrameCapChoice::Uncapped => FRAME_CAP_UNCAPPED,
            FrameCapChoice::Fixed => {
                let fixed = clamp_frame_cap(self.frame_cap_input.clamp(FRAME_CAP_MIN, FRAME_CAP_MAX));
                self.frame_cap_input = fixed;
                fixed
            }
        };
        if value == self.frame_cap_fps {
            return;
        }
        self.frame_cap_fps = value;
        let (mode, fps) = frame_cap_to_file(value);
        self.persist_config_value("frame_cap_mode", mode);
        self.persist_config_value("frame_cap_fps", fps);
    }

    /// The window gained focus: a synced board whose session is not live is
    /// told to reconnect now, at most once per 10 s (rehearsal r-6; the only
    /// hook on Linux, which has no network-change one here).
    pub fn on_focus_gained(&mut self) {
        self.refresh_background_options();
        let Some(device) = self.board.device() else { return };
        if device.mode() != taskdeck_device::Mode::Synced {
            return;
        }
        let live = device.status().engine.is_some_and(|e| e.session == taskdeck_sync::SessionState::Live);
        if crate::resume_watch::focus_wants_resume(&mut self.focus_resume, live, std::time::Instant::now()) {
            let device = device.clone();
            let _ = std::thread::Builder::new().name("notify-resume".into()).spawn(move || {
                let _ = device.notify_resume();
            });
        }
    }

    /// The frame cap setting: a number, `FRAME_CAP_AUTO` or
    /// `FRAME_CAP_UNCAPPED`. For `App`.
    pub fn frame_cap_fps(&self) -> u32 {
        self.frame_cap_fps
    }

    /// How frames reach the screen. For `App`, every frame.
    pub fn presentation(&self) -> crate::initialization::Presentation {
        self.presentation
    }

    /// `App` presented a frame at `at`: the frame counter counts it.
    pub fn frame_presented(&mut self, at: Instant) {
        self.fps_counter.presented(at);
    }

    /// The card animation's smoothed scroll speed (points a second) and its
    /// intensity after the last frame, for the frame log (v2.0.1). Read only:
    /// the animation's code is pinned (`the_card_animation_keeps_the_owners_code`).
    pub fn scroll_readings(&self) -> (f32, f32) {
        (self.smoothed_scroll_velocity, self.smoothed_animation_intensity)
    }

    /// `App` is about to sleep after the frame it is drawing (the idle lock).
    pub fn set_idle(&mut self, idle: bool) {
        if idle {
            self.fps_counter.idle();
        }
    }

    /// `App` configured the surface: what draws the window now.
    pub fn set_gpu_summary(&mut self, summary: String) {
        self.gpu_summary = summary;
    }

    /// One row of the colour-scheme list: the name, and the palette itself as
    /// six swatches.
    ///
    /// The list used to be names alone, which is guesswork: `DUSK` and
    /// `Scheme from "lake.jpg"` are evocative, not informative, and the only
    /// way to find out what either did to the calendar was to select it and
    /// look. The swatches are painted over a dark base because these are
    /// translucent tints meant to sit on a photograph — on nothing at all they
    /// read as nothing.
    fn colorscheme_row(&mut self, ui: &mut Ui, id: u32, name: &str, colors: [[u8; 4]; 6]) {
        let width = ui.available_width().min(SCHEME_LIST_WIDTH);
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, SCHEME_ROW_HEIGHT), egui::Sense::click());

        let selected = self.selected_colorscheme_id == id;
        let painter = ui.painter_at(rect);

        if selected || response.hovered() {
            painter.rect_filled(
                rect,
                CornerRadius::same(6),
                Color32::from_white_alpha(if selected { 34 } else { 14 }),
            );
        }

        let strip = 6.0 * SCHEME_SWATCH + 5.0 * 3.0;

        // The name gets the room the swatches leave and no more, cut with an
        // ellipsis where it doesn't fit. A generated scheme is named after the
        // picture it came from — `Scheme from "pexels-francesco-ungaro-…"` — and
        // painted as a plain string it ran straight under the palette it was
        // supposed to be labelling.
        let name_width = (rect.width() - strip - 26.0).max(40.0);
        let mut job = egui::text::LayoutJob::single_section(
            name.to_string(),
            egui::TextFormat {
                font_id: FontId::new(SETTINGS_LABEL_SIZE, FontFamily::Monospace),
                color: if selected { Color32::WHITE } else { Color32::from_white_alpha(190) },
                ..Default::default()
            },
        );
        job.wrap = egui::text::TextWrapping {
            max_width: name_width,
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        };
        let galley = painter.layout_job(job);
        painter.galley(
            pos2(rect.left() + 10.0, rect.center().y - galley.size().y * 0.5),
            galley,
            Color32::WHITE,
        );

        let mut x = rect.right() - 10.0 - strip;
        for color in colors {
            let cell = Rect::from_min_size(
                pos2(x, rect.center().y - SCHEME_SWATCH * 0.5),
                Vec2::splat(SCHEME_SWATCH),
            );
            painter.rect_filled(cell, CornerRadius::same(3), Color32::from_black_alpha(170));
            painter.rect_filled(
                cell,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]),
            );
            painter.rect_stroke(
                cell,
                CornerRadius::same(3),
                Stroke::new(0.8, Color32::from_white_alpha(45)),
                StrokeKind::Inside,
            );
            x += SCHEME_SWATCH + 3.0;
        }

        if response.clicked() {
            self.selected_colorscheme_id = id;
            self.set_colorscheme();
        }
    }

    /// How much of the calendar there is to scroll through.
    fn settings_calendar(&mut self, ui: &mut Ui) {
        settings_section(ui, "CALENDAR", "settings_calendar", |ui| {
            settings_row(ui, "Weeks shown", |ui| {
                let weeks = ui.add(
                    egui::DragValue::new(&mut self.week_input)
                        .range(
                            crate::initialization::CALENDAR_WEEKS_MIN
                                ..=crate::initialization::CALENDAR_WEEKS_MAX,
                        )
                        .speed(0.5),
                );
                // Applied when the number settles: every apply rebuilds the
                // calendar model for up to ten years of days.
                if weeks.drag_stopped() || weeks.lost_focus() {
                    self.set_calendar_weeks();
                }
                settings_note(
                    ui,
                    format!(
                        "{}–{}",
                        crate::initialization::CALENDAR_WEEKS_MIN,
                        crate::initialization::CALENDAR_WEEKS_MAX
                    ),
                );
            });
        });
    }

    /// Where the forecast is for, and how much of it there is.
    fn settings_weather(&mut self, ui: &mut Ui) {
        settings_section(ui, "WEATHER", "settings_weather", |ui| {
            settings_row(ui, "Location", |ui| {
                ui.add(
                    egui::DragValue::new(&mut self.coordinates[0])
                        .prefix("lat ")
                        .range(-90..=90)
                        .fixed_decimals(2)
                        .speed(0.0025),
                );
                ui.add(
                    egui::DragValue::new(&mut self.coordinates[1])
                        .prefix("lon ")
                        .range(-180..=180)
                        .fixed_decimals(2)
                        .speed(0.005),
                );
            });

            settings_row(ui, "", |ui| {
                if settings_button(ui, "Pick on a map").clicked() {
                    self.coordinates_before_picker = Some(self.coordinates);
                    self.coordinates_map_flag = true;
                }
                // Fetching is a network round trip, so it is asked for rather
                // than fired off after every nudge of a coordinate.
                if settings_button(ui, "Fetch forecast")
                    .on_hover_text("Load the forecast for these coordinates")
                    .clicked()
                {
                    self.set_weather_coordinates();
                }
            });

            settings_row(ui, "Forecast", |ui| {
                let previous = self.three_day_weather;
                ui.checkbox(
                    &mut self.three_day_weather,
                    RichText::new("Three days").size(SETTINGS_LABEL_SIZE),
                );
                if previous != self.three_day_weather {
                    self.persist_config_value("three_day_weather", self.three_day_weather);
                }
                settings_note(ui, "off: that space is the notepad");
            });
        });
    }
    fn set_weather_coordinates(&mut self) {
        let coords = self.coordinates;
        // The device's weather thread follows the board's home place
        // (`device.md` §13.2).
        // The home place is a board setting; the facade writes `coordinates`
        // to userconfig.toml, keeping every other line (device.md §9.3).
        if let Err(error) = self.board.set_home(coords) {
            self.show_error(error.message);
        }
        self.after_board_change(false);
    }
    fn set_selected_monitor_name(&mut self) {
        self.selected_monitor_name = self.monitor_options.get(self.selected_monitor_index).unwrap_or(&"".to_string()).to_string();
        let name: String = self.selected_monitor_name.chars().take(1000).collect();
        self.persist_config_value("selected_monitor_name", name);
    }
    fn fix_and_cache_weather_data(&mut self) {
        self.weather_is_broken_flag = false;
        let static_weather_data = self.board.weather_grid();

        // The reshape below indexes `static_weather_data[hour][day]` for all 24
        // hours and days 0..=2, so both the outer length (24 hours) and every
        // inner length (>= 3 days) must hold. A partial/short Open-Meteo response
        // (DST edge, API change, truncated payload) would otherwise panic here.
        if static_weather_data.len() != 24
            || static_weather_data.iter().any(|hour| hour.len() < 3)
        {
            self.weather_is_broken_flag = true;
            return ();
        }

        let mut weather_datas = vec![vec![], vec![], vec![]];

        for day in 0..=2 {
            for i in 0..12 {
                let index_first_hour = 2 * i;
                let index_second_hour = index_first_hour + 1;

                let data1 = static_weather_data[index_first_hour][day].clone();
                let data2 = static_weather_data[index_second_hour][day].clone();

                let mut temp_avg = (data1.temp + data2.temp) / 2_f64;

                temp_avg = temp_avg.round();

                let eps = 0.1;
                
                if (temp_avg.abs()) < eps {
                    temp_avg = 0.0;
                }

                //we set the weather code to be the greater one of the two
                let weather_code = data1.weather_code.max(data2.weather_code);

                //we maintain that the icon should contain the sun if the first or second hour is classified as being during the day
                weather_datas[day].push((data1.time, temp_avg, weather_code, data1.is_day == 1 || data2.is_day == 1));
            }
        }

        self.weather_data_cache = weather_datas;
    }
    fn restart_self(&mut self) {
        // Restart by spawning a fresh copy and exiting. Any failure is reported
        // and leaves the current process running rather than panicking — and
        // because we only `exit` on a successful spawn, a failed restart can't
        // tear down the running app or spin a respawn loop.
        let exe = match std::env::current_exe() {
            Ok(exe) => exe,
            Err(e) => {
                self.show_error(format!("Could not restart (couldn't find the executable):\n{}", e));
                return;
            }
        };

        match Command::new(exe).args(std::env::args().skip(1)).spawn() {
            Ok(_) => {
                self.shutdown();
                exit(0)
            }
            Err(e) => self.show_error(format!("Could not restart:\n{}", e)),
        }
    }
    /// On every way out: the facade flushes the notes draft and stops
    /// (`device.md` §17.2). Replaces today's `flush_pending_saves` and
    /// `shutdown_sync`.
    pub fn shutdown(&mut self) {
        if let Err(error) = self.board.shutdown() {
            eprintln!("TaskDeck: the data folder did not close cleanly: {error}");
        }
    }
    fn set_colorscheme(&mut self) {
        let selected_scheme = if let Some(scheme) = self.colorschemes.get(&self.selected_colorscheme_id) {
            scheme.colors.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
        } else {
            ColorScheme::default_scheme().colors.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
        };

        self.active_colorscheme = selected_scheme;
        // The palette is a board setting: the scheme's six colours go to the
        // board, and the selection and the schemes stay in today's two files
        // (local-only mode reads the palette back from them, device.md §9.3).
        let colors = self.colorschemes.get(&self.selected_colorscheme_id).map(|scheme| scheme.colors);
        if let Err(error) = self.board.select_palette(self.selected_colorscheme_id, colors) {
            self.show_error(error.message);
        }
        self.after_board_change(false);
    }
    fn rename_current_colorscheme(&mut self) {
        self.colorschemes.entry(self.selected_colorscheme_id).or_insert(ColorScheme::default_scheme()).rename(self.colorscheme_rename_input.clone());

        self.add_schemes_2_doc();
    }
    fn duplicate_current_colorscheme(&mut self) {
        let duplicate = self.colorschemes.get(&self.selected_colorscheme_id).unwrap_or(&ColorScheme::default_scheme()).duplicate();

        let new_id = self.colorschemes.keys().max().unwrap_or(&0) + 1;

        self.colorschemes.insert(new_id, duplicate);

        self.add_schemes_2_doc();
    }
    fn currently_selected_colorscheme_is_user_configurable(&self) -> bool {
        self.colorschemes.get(&self.selected_colorscheme_id).unwrap_or(&ColorScheme::default_scheme()).is_user_configurable
    }
    fn delete_current_colorscheme(&mut self) {
        if self.user_wants_to_delete_colorscheme_flag {
            let _ = self.colorschemes.remove_entry(&self.selected_colorscheme_id);

            let new_id = self.colorschemes.keys().max().unwrap_or(&0);
            self.selected_colorscheme_id = *new_id;

            self.set_colorscheme();

            self.add_schemes_2_doc();

            self.user_wants_to_delete_colorscheme_flag = false;
        }
    }
    fn add_schemes_2_doc(&self) {
        let _ = color::save_colorschemes(&self.colorschemes, &self.dirs.data);
    }
    fn save_colorscheme_edits(&mut self) {
        if let Some(scheme) = self.colorscheme_being_edited.take() {
            self.colorschemes.insert(self.selected_colorscheme_id, scheme);
        }
    }
    fn try_to_generate_colorscheme(&mut self) {
        // The images folder can be empty — it is, on a fresh install — and
        // the manager is drawn instead of the appearance row that would have
        // said so. Asking for the first of no pictures used to be a crash.
        let Some(name) = self.background_options.get(self.selected_background_index).cloned() else {
            self.show_error(
                "There is no picture to read: put one in the images folder, pick it under Appearance, and try again."
                    .to_string(),
            );
            return;
        };

        match color::generate_colorscheme(&self.dirs, name.clone()) {
            Some(scheme) => {
                let new_id = self.colorschemes.keys().max().unwrap_or(&0) + 1;
                self.colorschemes.insert(new_id, scheme);
                self.add_schemes_2_doc();
            }
            // A button that does nothing looks broken; say what happened.
            None => self.show_error(format!("Could not read {name} as a picture to build a palette from.")),
        }
    }
}

impl TaskApp {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // egui 0.35 is Ui-centric: the frame hands us a root `&mut Ui` (via `Context::run_ui`)
        // instead of a `&Context`. Bind an owned clone of the context to a local and reference it,
        // so every existing `ctx.*` / `Window::show(ctx, …)` call below stays unchanged while the
        // top-level panels can still borrow the root `ui` mutably (the clone doesn't borrow `ui`).
        let ctx_owned = ui.ctx().clone();
        let ctx = &ctx_owned;

        // At night CONSOLE sleeps while nobody uses it (§14.19). The key or the
        // click that wakes it does nothing else, so it is taken out before
        // anything reads the input.
        if self.skin().own_screen {
            self.console_watch(ctx);
        }

        // Captured **before** anything is drawn, and for the same reason
        // `naming_owned_frame` is: a window closes itself during its own draw,
        // so by the end of the frame it looks as though nothing was ever open —
        // and the very keypress that closed it is still in this frame's input.
        // Asking afterwards would have `P` close the planner and then reopen it
        // on the same press, forever. Whatever owned the keyboard when the
        // frame began owns it for all of the frame.
        let modal_owned_frame = self.any_modal_open();

        // Fit the fixed-width layout to whatever window we were given. Runs before
        // anything is drawn so the whole frame uses one consistent scale.
        self.apply_ui_scale(ctx);

        if self.background_image_texture.is_none() {
            if let Some(name) = self.pending_initial_background.take() {
                self.load_backdrop(ctx, name.clone());
            }
        }

        // F11 is the fullscreen key on Windows and Linux. macOS reserves it for
        // Mission Control's "show desktop" and never delivers it to the app, so
        // accept the platform's own Ctrl+Cmd+F there too.
        let toggle_fullscreen = ctx.input(|i| {
            i.key_pressed(Key::F11)
                || (cfg!(target_os = "macos")
                    && i.modifiers.mac_cmd
                    && i.modifiers.ctrl
                    && i.key_pressed(Key::F))
        });
        if toggle_fullscreen {
            let old_fullscreen = ctx.input(|i| i.viewport().fullscreen).unwrap_or(false);
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!old_fullscreen));
        }

        // On a screen of its own (CONSOLE, §14.19) the trial switches below
        // change nothing to be seen, so there they leave the other skins'
        // settings alone; F4 and F11 work everywhere.
        let trials = !self.skin().own_screen;
        // F8: the next trial layout (v2.0.1, §14.7), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F8)) {
            self.set_trial_layout(self.trial_layout.next());
        }
        // F9: the next trial font, Shift+F9 the one before (v2.0.1, §14.8),
        // saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F9)) {
            let font = if ctx.input(|i| i.modifiers.shift) { self.trial_font.prev() } else { self.trial_font.next() };
            self.set_trial_font(ctx, font);
        }
        // F10: the next glow (v2.0.1, §14.9), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F10)) {
            self.set_trial_glow(self.trial_glow.next());
        }
        // F7: the cards in motion, as before or steady (v2.0.1, §14.11), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F7)) {
            self.set_trial_card_motion(!self.trial_steady_cards);
        }
        // F4: the next skin, Shift+F4 the one before (v2.0.1, §14.14,
        // §14.16), saved for this desktop.
        if ctx.input(|i| i.key_pressed(Key::F4)) {
            let skin = if ctx.input(|i| i.modifiers.shift) { self.trial_skin.prev() } else { self.trial_skin.next() };
            self.set_trial_skin(ctx, skin);
        }
        // F5: the unified panes on or off (v2.0.1, §14.12), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F5)) {
            self.set_trial_panes(!self.trial_panes);
        }
        // F6: the neon cards on or off (v2.0.1, §14.13), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F6)) {
            self.set_trial_neon(!self.trial_neon);
        }
        // F12: the next way of drawing text (v2.0.1, §14.10), saved for this desktop.
        if trials && ctx.input(|i| i.key_pressed(Key::F12)) {
            self.set_trial_text(ctx, self.trial_text.next());
        }

        let current_weather = self.board.weather_version();
        if current_weather != self.last_weather_version {
            self.fix_and_cache_weather_data();
            self.last_weather_version = current_weather;
        }

        // LEADLIGHT's photograph lies under the whole window, the transom of
        // keys too, which is glass (§14.18): its place is kept first.
        let photo_under_all = matches!(self.skin().panels, crate::skin::Panels::Sashes(_)).then(|| ctx.layer_painter(egui::LayerId::background()).add(egui::Shape::Noop));

        let old_date = self.date;
        self.date = crate::clock::now();
        if self.date.day() != old_date.day() {
            self.summarize_calendar();
            self.next_three_weekdays = next_three_weekdays(self.date);
        }

        // Usually already taken in from `App::user_event`; this catches
        // anything that arrived since, before the frame draws it.
        self.take_background_changes();

        // A skin with a main screen of its own draws the whole window
        // (CONSOLE, §14.19); the app's windows below open over it as over any.
        'screen: {
        if self.skin().own_screen {
            self.show_console(ui, modal_owned_frame);
            break 'screen;
        }

        // In PASSE-PARTOUT the top bar is the mat a shade deeper (§14.14).
        // In BEVEL DELUXE the bar is its strip, drawn under it once its size
        // is known; the keys start after the strip's grip, close together.
        let bar = match self.skin().top_bar {
            crate::skin::TopBar::Images(bar) => Some(bar),
            crate::skin::TopBar::Raised | crate::skin::TopBar::Mat | crate::skin::TopBar::Leaded(_) => None,
        };
        // LEADLIGHT's transom (§14.18): clear glass in brass behind the keys.
        let transom = match self.skin().top_bar {
            crate::skin::TopBar::Leaded(lead) => Some(lead),
            crate::skin::TopBar::Raised | crate::skin::TopBar::Mat | crate::skin::TopBar::Images(_) => None,
        };
        let top_fill = match self.skin().top_bar {
            crate::skin::TopBar::Mat => Color32::from_rgb(25, 21, 18),
            crate::skin::TopBar::Raised => ui.style().visuals.panel_fill,
            crate::skin::TopBar::Images(_) | crate::skin::TopBar::Leaded(_) => Color32::TRANSPARENT,
        };
        let mut top_frame = egui::Frame::side_top_panel(ui.style()).fill(top_fill);
        if let Some(bar) = bar {
            top_frame = top_frame.inner_margin(Margin { left: bar.lead as i8, right: 8, top: 2, bottom: 2 }).stroke(Stroke::NONE);
        }
        if transom.is_some() {
            // The keys stand in the transom's frame, 6 in from its edge
            // (`leadlight::Regions`), and the sashes start under it at 50.
            top_frame = top_frame.inner_margin(Margin { left: 14, right: 10, top: 10, bottom: 12 }).stroke(Stroke::NONE);
        }
        let key_gap = bar.map_or(if transom.is_some() { crate::skin::leadlight::KEY_CAME } else { 12.0 }, |bar| bar.gap);
        let regions = crate::skin::leadlight::Regions::of(ui.ctx().content_rect());
        let mut keys: Vec<Rect> = Vec::new();
        let mut quit_key: Option<Rect> = None;
        let strip = (bar.is_some() || transom.is_some()).then(|| ui.painter().add(egui::Shape::Noop));
        let top = egui::Panel::top("menu_bar").frame(top_frame).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                if bar.is_some() || transom.is_some() {
                    ui.spacing_mut().item_spacing.x = 0.0;
                }
                let key = top_button(ui, "New Task", false).on_hover_text("New task  (T)");
                keys.push(key.rect);
                if key.clicked() {
                    self.new_task_flag = true;
                    self.dialog_wants_focus = true;
                }
                ui.add_space(key_gap);
                let key = top_button(ui, "New Event", false).on_hover_text("New event  (E)");
                keys.push(key.rect);
                if key.clicked() {
                    self.new_event_flag = true;
                    self.dialog_wants_focus = true;
                }
                ui.add_space(key_gap);

                // Opens on **the day it was last left**, not on today.
                //
                // Planning a Thursday is not one visit: you open the day, look
                // at the week, come back. Snapping to today each time made
                // every one of those a trip back through the calendar, and the
                // day is remembered anyway — it just wasn't used. Clicking a
                // calendar day still opens *that* day, which is the explicit
                // gesture, and `Today` / `T` are one press away inside.
                if self.planner_flag {
                    let key = top_button(ui, "Planner", true).on_hover_text("Close the planner  (P, Esc)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.close_planner();
                    }
                } else {
                    let key = top_button(ui, "Planner", false).on_hover_text("The day you were last on  (P)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.open_planner(self.planner_day);
                    }
                }
                ui.add_space(key_gap);

                if self.archive_view.open {
                    let key = top_button(ui, "Archive", true).on_hover_text("Close the archive  (A, Esc)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.toggle_archive();
                    }
                } else {
                    let key = top_button(ui, "Archive", false).on_hover_text("What became of everything  (A)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.toggle_archive();
                    }
                }

                ui.add_space(key_gap);

                if self.settings_flag {
                    let key = top_button(ui, "Settings", true).on_hover_text("Close settings  (S, Esc)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.settings_flag = false;
                    }
                } else {
                    let key = top_button(ui, "Settings", false).on_hover_text("Settings  (S)");
                    keys.push(key.rect);
                    if key.clicked() {
                        self.settings_flag = true;
                    }
                }

                // The trial switches and what each is on (the owner: "put some
                // text somewhere that says what the trial keys are").
                ui.add_space(24.0);
                ui.label(
                    RichText::new(trial_keys_hint((self.trial_skin, self.trial_panes, self.trial_neon, self.trial_steady_cards), self.layout(), self.trial_font, self.trial_glow, self.trial_text))
                        .text_style(egui::TextStyle::Small)
                        .color(Color32::from_white_alpha(120)),
                )
                .on_hover_text("The trial switches; each is also in Settings, Window");

                // Push a right-aligned layout for the Quit button
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // A clock plate hangs at the bar's right end: Quit stands
                    // left of it (§14.17).
                    if let Some(room) = self.skin().clock.bar_room() {
                        ui.add_space(room);
                    }
                    // LEADLIGHT's Quit ends the transom, the clock's light
                    // beyond it (§14.18).
                    if transom.is_some() {
                        ui.add_space((ui.max_rect().right() - (regions.transom.right() - crate::skin::leadlight::TRANSOM_FRAME)).max(0.0));
                    }
                    let quit = top_quit(ui);
                    quit_key = Some(quit.rect);
                    if quit.clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    self.sync_indicator(ui);
                    // The clock and the date, large (the owner: "moving the
                    // clock up top to the right ... the clock should have
                    // actually a pretty big font").
                    ui.add_space(14.0);
                    self.top_clock(ui);

                    ui.add_space(45.0);

                    if self.enable_fps_counter {
                        ui.label(self.fps_counter.text().to_owned());
                    }
                });
            });
        });
        if let (Some(slot), Some(bar), Some(images)) = (strip, bar, crate::skin::images::current()) {
            ui.painter().set(slot, images.nine(&bar.strip, top.response.rect, Color32::WHITE));
        }
        if let (Some(slot), Some(_)) = (strip, transom) {
            let images = crate::skin::images::current();
            let kit = crate::skin::leadlight::Kit::new(images.as_deref(), &crate::skin::leadlight::no_frost);
            let shapes = crate::skin::leadlight::transom_shapes(&kit, regions.transom, &keys, quit_key, &regions.day_lines());
            ui.painter().set(slot, egui::Shape::Vec(shapes));
        }

        //PUT THE BACKGROUND COLOR INSIDE THE DEFAULT IN A FRAME
        //THIS IS WHERE YOU CONTROL THE OVERALL PANEL VISUALS
        // `available_rect_before_wrap()` on the root ui — after the menu bar panel above has
        // reserved its space — is the central region: the exact value the removed
        // `ctx.available_rect()` returned (before the CentralPanel's own inner margin).
        let screen_rect = ui.available_rect_before_wrap();
        let mut central = egui::CentralPanel::default();
        // LEADLIGHT's photograph is under the panel: no fill over it (§14.18).
        if photo_under_all.is_some() {
            central = central.frame(egui::Frame::NONE);
        }
        central
        .show(ui, |ui| {

            // Skip the background draw if the texture hasn't been initialized yet
            // rather than unwrapping. In practice it's set from
            // `pending_initial_background` at the top of `ui()`, but guarding here
            // removes the latent crash if that ever fails to run.
            if let Some(background_texture) = self.background_image_texture.as_ref() {
                let tint = egui::Color32::WHITE.gamma_multiply((self.background_image_tint_percent as f32 / 100.0).clamp(0.0, 1.0));
                match photo_under_all {
                    Some(slot) => {
                        let screen = ctx.content_rect();
                        let uv = cover_uv(background_texture.size_vec2(), screen.size());
                        // The panel's fill under it, as the other skins have it
                        // under their photograph: its tint darkens it so.
                        let ground = egui::Shape::rect_filled(screen, CornerRadius::ZERO, ui.style().visuals.panel_fill);
                        let photo = egui::epaint::RectShape::filled(screen, CornerRadius::ZERO, tint).with_texture(background_texture.id(), uv);
                        ctx.layer_painter(egui::LayerId::background()).set(slot, egui::Shape::Vec(vec![ground, photo.into()]));
                        self.backdrop = Some((screen, uv, tint));
                    }
                    None => {
                        let uv = cover_uv(background_texture.size_vec2(), screen_rect.size());
                        ctx.layer_painter(egui::LayerId::background()).image(background_texture.id(), screen_rect, uv, tint);
                        self.backdrop = Some((screen_rect, uv, tint));
                    }
                }
            }
            // PASSE-PARTOUT: the mat board laid over the photograph (§14.14).
            match self.skin().backdrop {
                crate::skin::Backdrop::Photo => {}
                crate::skin::Backdrop::Mat => {
                    let tile = crate::skin::MAT_TILE;
                    let mat = self.mat_texture.get_or_insert_with(|| {
                        ctx.load_texture("mat", ColorImage::new([tile, tile], crate::skin::mat_pixels()), egui::TextureOptions::LINEAR_MIRRORED_REPEAT)
                    });
                    let uv = Rect::from_min_size(Pos2::ZERO, screen_rect.size() / tile as f32);
                    ctx.layer_painter(egui::LayerId::background())
                        .add(egui::epaint::RectShape::filled(screen_rect, CornerRadius::ZERO, Color32::WHITE).with_texture(mat.id(), uv));
                }
            }

            // The trial layouts (v2.0.1, §14.7): the task column and the right
            // column change; the calendar between them is the same in all three.
            self.hovered_day = None;
            // LEADLIGHT is one window of three sashes, each where Kai's spec
            // puts it (§14.18).
            if let crate::skin::Panels::Sashes(_) = self.skin().panels {
                self.show_leaded(ui);
                return;
            }
            ui.horizontal_top(|ui| {

                ui.add_space(5.0);

                match self.layout() {
                    crate::initialization::TrialLayout::Current => self.show_tasks(ui),
                    _ => self.show_tasks_compact(ui),
                }

                // PASSE-PARTOUT's windows go behind the calendar's cells
                // (§14.14): a place kept before it, filled once they are laid out.
                self.window_cells.clear();
                let windows = self.skin().backdrop.windows().then(|| ui.painter().add(egui::Shape::Noop));
                // A skin's windows set the weekday headings in their title
                // face (§14.17); the headings are the animation's code's.
                self.show_calendar_in_skin(ui);
                if let (Some(slot), Some(&(_, clip))) = (windows, self.window_cells.first()) {
                    let shapes: Vec<egui::Shape> = self.window_cells.iter().flat_map(|(rect, _)| self.photo_window(*rect, 14)).collect();
                    ui.painter().with_clip_rect(clip).set(slot, egui::Shape::Vec(shapes));
                }

                ui.add_space(-20.0);

                match self.layout() {
                    crate::initialization::TrialLayout::Current => self.show_weather_forecast(ui),
                    crate::initialization::TrialLayout::A => self.show_right_column_a(ui),
                    crate::initialization::TrialLayout::B => self.show_right_column_b(ui),
                }
            });
        });
        // BEVEL DELUXE's clock plate, over the photograph under the bar (§14.17).
        self.paint_clock_plate(ui.painter(), ui.max_rect());
        }

        if self.user_wants_to_complete_task_flag {
            if let Some(id) = self.confirm_complete_task {
                // Resolve the cosmetic name for display; if the item is gone
                // (e.g. removed underneath the dialog), dismiss instead of acting.
                if let Some(name) = self.board.items.iter().find(|x| x.id == id).map(|x| x.name.clone()) {
                    dialog_window("Confirm Complete", DIALOG_WIDTH)
                        .show(ctx, |ui| {
                            ui.label(format!("Are you sure you want to mark \"{}\" as complete?", name));
                            let (accepted, dismissed) = confirmation_keys(ui.ctx());
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui.add(Button::new("Yes").min_size(CONFIRM_BUTTON)).clicked() || accepted {
                                    self.retire_active_thing(id, Outcome::Finished);
                                }
                                if ui.add(Button::new("No").min_size(CONFIRM_BUTTON)).clicked() || dismissed {
                                    self.confirm_complete_task = None;
                                    self.user_wants_to_complete_task_flag = false;
                                }
                                confirmation_key_hint(ui);
                            });
                        });
                } else {
                    self.confirm_complete_task = None;
                    self.user_wants_to_complete_task_flag = false;
                }
            }
        }

        if self.user_wants_to_delete_task_flag {
            if let Some(id) = self.confirm_delete_task {
                if let Some(name) = self.board.items.iter().find(|x| x.id == id).map(|x| x.name.clone()) {
                    dialog_window("Confirm Delete", DIALOG_WIDTH)
                        .show(ctx, |ui| {
                            ui.label(format!("Are you sure you want to delete \"{}\"?", name));
                            // Deleting is no longer the end of the item: it is
                            // filed as dropped, and can be put back from the
                            // archive. Saying so is what makes the button
                            // something you can press without weighing it up.
                            ui.label(
                                RichText::new("It goes to the archive, where it can be restored.")
                                    .size(ARCHIVE_META_SIZE)
                                    .color(Color32::from_white_alpha(150)),
                            );
                            let (accepted, dismissed) = confirmation_keys(ui.ctx());
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui.add(Button::new("Yes").min_size(CONFIRM_BUTTON)).clicked() || accepted {
                                    self.retire_active_thing(id, Outcome::Dropped);
                                }
                                if ui.add(Button::new("No").min_size(CONFIRM_BUTTON)).clicked() || dismissed {
                                    self.confirm_delete_task = None;
                                    self.user_wants_to_delete_task_flag = false;
                                }
                                confirmation_key_hint(ui);
                            });
                        });
                } else {
                    self.confirm_delete_task = None;
                    self.user_wants_to_delete_task_flag = false;
                }
            }
        }

        if self.new_event_flag {
            egui::Window::new("Create new event")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_max_size(Vec2::new(300.0, 300.0));
                    ui.vertical(|ui| {
                        ui.add_space(5.0);
                        ui.label("Event Name:");
                        let name = ui.add(egui::TextEdit::singleline(&mut self.event_name_input).hint_text("Attend meeting"));
                        if std::mem::take(&mut self.dialog_wants_focus) {
                            name.request_focus();
                        }

                        ui.add_space(10.0);

                        ui.label("Date:");
                        self.display_date_entering(ui);

                        ui.add_space(15.0);
                        
                        ui.horizontal(|ui| {
                            if ui.button("Ok").clicked() {
                                // Names are cosmetic now (items are keyed by id),
                                // so duplicates are allowed.
                                match utilities::parse_time_input(self.day_input, self.month_input, self.year_input, self.hour_input, self.minute_input) {
                                    Ok(date) => {
                                        self.add_active_thing(self.event_name_input.clone(), Some(date), None, true, None);
                                        self.new_event_flag = false;
                                    },
                                    _ => {
                                        self.show_error("Problem with date".to_string());
                                    },
                                }
                            }

                            if ui.button("Cancel").clicked() {
                                self.new_event_flag = false;
                            }
                        });

                    });

                });
        }

        if self.new_task_flag {
            egui::Window::new("Create new task")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        //insert fields
                        ui.label("Task Name:");
                        let name = ui.add(egui::TextEdit::singleline(&mut self.task_name_input).hint_text("Complete assignment"));
                        // One frame only — see `planner_naming_focus` for what
                        // re-requesting focus every frame does to a field.
                        if std::mem::take(&mut self.dialog_wants_focus) {
                            name.request_focus();
                        }

                        ui.checkbox(&mut self.use_date_for_addable, "Has deadline");

                        // The one knob, and which question it asks depends on
                        // the checkbox above: dated tasks rank by severity
                        // (how bad is missing the date), undated ones by
                        // horizon (roughly how soon it should happen).
                        if self.use_date_for_addable {
                            ui.label("Severity:");
                            ComboBox::from_id_salt("importance combo")
                                .selected_text(IMPORTANCE[(self.task_importance_input as usize).min(IMPORTANCE.len() - 1)])
                                .show_ui(ui, |ui| {
                                    for (i, importance) in IMPORTANCE.iter().enumerate() {
                                        ui.selectable_value(
                                            &mut self.task_importance_input,
                                            i as u8,
                                            importance.to_string(),
                                        );
                                    }
                                });

                            ui.label("Date:");
                            self.display_date_entering(ui);
                        } else {
                            ui.label("Horizon:");
                            ComboBox::from_id_salt("urgency combo")
                                .selected_text(HORIZON[(self.time_importance_input as usize).min(HORIZON.len() - 1)])
                                .show_ui(ui, |ui| {
                                    for i in HORIZON_DISPLAY_ORDER {
                                        ui.selectable_value(
                                            &mut self.time_importance_input,
                                            i,
                                            HORIZON[i as usize].to_string(),
                                        );
                                    }
                                });
                        }
                        
                        ui.add_space(7.0);
                        
                        ui.horizontal(|ui| {
                            if ui.button("Ok").clicked() {
                                let importance = self.task_importance_input;
                                let date = utilities::parse_time_input(self.day_input, self.month_input, self.year_input, self.hour_input, self.minute_input);

                                // Names are cosmetic now (items are keyed by id),
                                // so duplicates are allowed.
                                if !self.use_date_for_addable {
                                    self.add_active_thing(self.task_name_input.clone(), None, None, false, Some(self.time_importance_input));
                                    self.new_task_flag = false;
                                } else {
                                    match date {
                                        Ok(date) => {
                                            self.add_active_thing(self.task_name_input.clone(), Some(date), Some(importance), false, None);
                                            self.new_task_flag = false;
                                        },
                                        _ => {self.show_error("Problem with date".to_string())},
                                    }
                                }
                            }

                            if ui.button("Cancel").clicked() {
                                self.new_task_flag = false;
                            }
                        });
                    });

                });
        }
        
        // The one per-day view. A separate popup used to be drawn after this,
        // listing the day the planner is already showing and offering a "Plan
        // day" button to hand over to it; clicking a calendar day now comes
        // straight here.
        self.show_planner(ctx);

        self.show_archive(ctx);

        // Settings → SYNC: what its worker threads finished, then the
        // recovery sheet or the pairing code over everything while one shows.
        self.take_sync_results();
        self.show_sync_sheets(ctx);
        self.show_halt_line(ctx);

        if self.settings_flag && !self.color_picker_flag {
            let _ = settings_window(ctx, |ui| {
                    // The sheet scrolls rather than being cut off. It used to be
                    // pinned to a fixed 400×300 with far more than that inside
                    // it, so the bottom rows simply fell out of the window.
                    settings_body(ui, |ui| {
                            self.settings_appearance(ui, ctx);
                            self.settings_window_section(ui, ctx);
                            self.settings_calendar(ui);
                            self.settings_weather(ui);
                            self.settings_calendars(ui);
                            self.settings_sync(ui);
                            ui.add_space(4.0);
                        });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("TaskDeck  ·  Timi Salonen")
                                .size(SETTINGS_FINE_SIZE)
                                .color(Color32::from_white_alpha(110)),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(RichText::new("Done").size(SETTINGS_LABEL_SIZE))
                                        .min_size(vec2(92.0, 32.0)),
                                )
                                .clicked()
                            {
                                self.settings_flag = false;
                            }
                        });
                    });
                });

            // Escape closes the sheet, the way it closes the planner. Not while
            // the map picker is stacked over it (Escape belongs to the topmost
            // window), and not while a field has the keyboard.
            if !self.coordinates_map_flag
                && !ctx.egui_wants_keyboard_input()
                && ctx.input(|i| i.key_pressed(Key::Escape))
            {
                self.settings_flag = false;
            }
        }

        if self.coordinates_map_flag {
            egui::Window::new("Pick a location")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    // Sized from the viewport, and the window then sizes itself
                    // to *this*. The old picker did the opposite: a window
                    // pinned to a fixed 1500×770 holding a 1440×712 map plus a
                    // footer laid out at absolute rects derived from
                    // `available_rect_before_wrap()`. The content came to a few
                    // points more than the window, so every frame the window
                    // tried to grow, `fixed_size` pulled it back, the available
                    // rect moved, and the map was drawn somewhere slightly
                    // different — which is what the shaking was.
                    let viewport = ctx.viewport_rect();
                    // The floor is what the footer needs — a coordinate, the
                    // nearest city, the pointer's own reading, and the buttons —
                    // rather than what the map could get away with.
                    let width = (viewport.width() - MAP_WINDOW_INSET)
                        .clamp(MAP_MIN_WIDTH, MAP_MAX_WIDTH)
                        .min((viewport.height() - MAP_WINDOW_INSET) * 2.0);
                    // The picture is equirectangular and 2:1; anything else
                    // stretches the world.
                    let map_size = vec2(width, width * 0.5);

                    let (rect, response) =
                        ui.allocate_exact_size(map_size, egui::Sense::click_and_drag());
                    let painter = ui.painter_at(rect);

                    // ── zoom, about the pointer ──────────────────────────
                    if response.hovered() {
                        let scroll = ui.input(|i| i.smooth_scroll_delta.y) * 2.0;
                        if scroll != 0.0 {
                            let old_zoom = self.map_zoom;
                            self.map_zoom = (self.map_zoom * (scroll * 0.001).exp()).clamp(1.0, 15.0);

                            if let Some(cursor) = response.hover_pos() {
                                let cursor_uv = egui::pos2(
                                    (cursor.x - rect.min.x) / rect.width(),
                                    (cursor.y - rect.min.y) / rect.height(),
                                );
                                let old_uv = Vec2::splat(1.0 / old_zoom);
                                let new_uv = Vec2::splat(1.0 / self.map_zoom);
                                self.map_offset += cursor_uv.to_vec2() * (old_uv - new_uv);
                            }
                        }
                    }

                    // ── pan ──────────────────────────────────────────────
                    // Either button. Left-dragging a map moves the map
                    // everywhere else; egui tells a drag from a click, so this
                    // costs the click-to-pick nothing.
                    if response.dragged() {
                        let delta = response.drag_delta();
                        self.map_offset.x -= delta.x / rect.width() / self.map_zoom;
                        self.map_offset.y -= delta.y / rect.height() / self.map_zoom;
                    }

                    let uv_size = Vec2::splat(1.0 / self.map_zoom);
                    self.map_offset.x = self.map_offset.x.clamp(0.0, 1.0 - uv_size.x);
                    self.map_offset.y = self.map_offset.y.clamp(0.0, 1.0 - uv_size.y);
                    let uv_min = pos2(self.map_offset.x, self.map_offset.y);
                    let uv_max = pos2(uv_min.x + uv_size.x, uv_min.y + uv_size.y);

                    // Where a point on the globe lands on screen, and back.
                    let to_screen = |lat: f32, lon: f32| -> Pos2 {
                        let u = ((lon + 180.0) / 360.0 - uv_min.x) / uv_size.x;
                        let v = ((90.0 - lat) / 180.0 - uv_min.y) / uv_size.y;
                        pos2(rect.left() + u * rect.width(), rect.top() + v * rect.height())
                    };
                    let to_globe = |at: Pos2| -> (f32, f32) {
                        let u = uv_min.x + (at.x - rect.left()) / rect.width() * uv_size.x;
                        let v = uv_min.y + (at.y - rect.top()) / rect.height() * uv_size.y;
                        (90.0 - v * 180.0, u * 360.0 - 180.0)
                    };

                    // ── the world ────────────────────────────────────────
                    if let Some(texture) = &self.map_texture {
                        painter.image(
                            texture.id(),
                            rect,
                            Rect::from_min_max(uv_min, uv_max),
                            Color32::WHITE,
                        );
                    }

                    // Graticule: every thirty degrees, with the equator and the
                    // prime meridian a shade brighter. It is what makes a
                    // picture of the Earth read as a map you can point at.
                    for lon in (-180..=180).step_by(30) {
                        let lon = lon as f32;
                        let top = to_screen(90.0, lon);
                        let bottom = to_screen(-90.0, lon);
                        painter.line_segment(
                            [pos2(top.x, rect.top()), pos2(bottom.x, rect.bottom())],
                            Stroke::new(0.6, Color32::from_white_alpha(if lon == 0.0 { 60 } else { 26 })),
                        );
                    }
                    for lat in (-90..=90).step_by(30) {
                        let lat = lat as f32;
                        let left = to_screen(lat, -180.0);
                        painter.line_segment(
                            [pos2(rect.left(), left.y), pos2(rect.right(), left.y)],
                            Stroke::new(0.6, Color32::from_white_alpha(if lat == 0.0 { 60 } else { 26 })),
                        );
                    }

                    // ── pick ─────────────────────────────────────────────
                    if response.clicked() {
                        if let Some(at) = response.interact_pointer_pos() {
                            let (lat, lon) = to_globe(at);
                            self.coordinates = [lat, lon];
                        }
                    }

                    // ── the chosen point ─────────────────────────────────
                    // A crosshair across the whole map rather than a dot: at
                    // this scale a dot is a pixel of noise over a photograph of
                    // a planet, and the lines say which latitude and which
                    // longitude, which is what was actually picked.
                    let marker = to_screen(self.coordinates[0], self.coordinates[1]);
                    let accent = Color32::from_rgb(255, 120, 90);
                    if rect.contains(marker) {
                        painter.line_segment(
                            [pos2(rect.left(), marker.y), pos2(rect.right(), marker.y)],
                            Stroke::new(0.8, accent.gamma_multiply(0.55)),
                        );
                        painter.line_segment(
                            [pos2(marker.x, rect.top()), pos2(marker.x, rect.bottom())],
                            Stroke::new(0.8, accent.gamma_multiply(0.55)),
                        );
                        painter.circle_stroke(marker, 7.0, Stroke::new(1.6, accent));
                        painter.circle_filled(marker, 2.5, accent);
                    }

                    // ── cities ───────────────────────────────────────────
                    // Two hundred of them, so they are dim until asked about:
                    // a dot to say a place is there, its name only under the
                    // pointer.
                    let hover = response.hover_pos();
                    for city in weather::CITIES {
                        let at = to_screen(city.latitude, city.longitude);
                        if !rect.contains(at) {
                            continue;
                        }
                        let near = hover.is_some_and(|pointer| at.distance(pointer) < 9.0);
                        painter.circle_filled(
                            at,
                            if near { 4.0 } else { 2.0 },
                            if near { Color32::WHITE } else { Color32::from_white_alpha(120) },
                        );
                        if near {
                            let label = painter.layout_no_wrap(
                                city.name.to_string(),
                                FontId::new(SETTINGS_FINE_SIZE, FontFamily::Monospace),
                                Color32::WHITE,
                            );
                            let box_rect = Rect::from_min_size(
                                at + vec2(8.0, -label.size().y - 8.0),
                                label.size() + vec2(10.0, 6.0),
                            );
                            painter.rect_filled(box_rect, CornerRadius::same(4), Color32::from_black_alpha(190));
                            painter.galley(box_rect.min + vec2(5.0, 3.0), label, Color32::WHITE);
                        }
                    }

                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(6),
                        Stroke::new(1.0, Color32::from_white_alpha(70)),
                        StrokeKind::Inside,
                    );

                    // ── footer ───────────────────────────────────────────
                    ui.add_space(8.0);
                    // The gestures go on their own line: in the row below they
                    // would be drawn under the buttons on a narrow window, that
                    // row being laid out from both ends at once.
                    settings_note(ui, "scroll to zoom  ·  drag to pan  ·  click to pick");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:.2}, {:.2}",
                                self.coordinates[0], self.coordinates[1]
                            ))
                            .size(SETTINGS_LABEL_SIZE),
                        );

                        // The nearest of the two hundred marked cities — a
                        // sanity check in words for a point picked by eye.
                        if let Some(city) = weather::nearest_city(self.coordinates[0], self.coordinates[1]) {
                            settings_note(ui, format!("near {}", city.name));
                        }

                        // What the pointer is over, so a coordinate can be read
                        // off the map without committing to it.
                        if let Some(pointer) = hover.filter(|at| rect.contains(*at)) {
                            let (lat, lon) = to_globe(pointer);
                            settings_note(ui, format!("·  pointer {lat:.2}, {lon:.2}"));
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(RichText::new("Use this").size(SETTINGS_LABEL_SIZE))
                                        .min_size(vec2(92.0, 32.0)),
                                )
                                .clicked()
                            {
                                // Picking a place on a map *is* choosing it —
                                // it used to leave the coordinates staged and
                                // the forecast still on the old ones until you
                                // found the Apply button behind this window.
                                self.set_weather_coordinates();
                                self.coordinates_map_flag = false;
                            }
                            if ui
                                .add(
                                    Button::new(RichText::new("Cancel").size(SETTINGS_LABEL_SIZE))
                                        .min_size(vec2(92.0, 32.0)),
                                )
                                .clicked()
                            {
                                if let Some(previous) = self.coordinates_before_picker {
                                    self.coordinates = previous;
                                }
                                self.coordinates_map_flag = false;
                            }
                            if self.map_zoom > 1.0
                                && ui
                                    .add(
                                        Button::new(RichText::new("Whole world").size(SETTINGS_LABEL_SIZE))
                                            .min_size(vec2(0.0, 32.0)),
                                    )
                                    .clicked()
                            {
                                self.map_zoom = 1.0;
                                self.map_offset = Vec2::ZERO;
                            }
                        });
                    });
                });
        }

        if self.color_picker_flag && !self.edit_colorscheme_flag {
            dialog_window("Colour schemes", SETTINGS_WIDTH)
                .show(ctx, |ui| {
                    ui.set_width(SETTINGS_WIDTH);

                    // Sorted, and taken as a list rather than iterated straight
                    // off the HashMap: map order is arbitrary *and differs
                    // between runs*, so the schemes reshuffled themselves at
                    // every launch. By id, the built-ins keep the order they
                    // are defined in and a new scheme lands at the bottom,
                    // where the user just made it.
                    let mut listed: Vec<(u32, String, [[u8; 4]; 6], bool)> = self
                        .colorschemes
                        .iter()
                        .map(|(id, scheme)| {
                            (*id, scheme.name.clone(), scheme.colors, scheme.is_builtin())
                        })
                        .collect();
                    listed.sort_unstable_by_key(|(id, ..)| *id);
                    let (builtin, mine): (Vec<_>, Vec<_>) =
                        listed.into_iter().partition(|(.., builtin)| *builtin);

                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(SCHEME_LIST_WIDTH);

                            // Both sections are labelled. They used to be an
                            // unlabelled pair split on a flag nothing ever set,
                            // so every scheme landed in the first list and the
                            // second was permanently empty.
                            settings_section_heading(ui, "BUILT IN");
                            // Tall enough for the built-ins there actually are:
                            // a constant here meant that adding one hid it
                            // below the fold of a list nobody expects to
                            // scroll.
                            egui::ScrollArea::vertical()
                                .scroll_source(egui::scroll_area::ScrollSource::ALL)
                                .max_height(SCHEME_ROW_PITCH * (builtin.len() as f32).min(9.0))
                                .id_salt("builtin_schemes")
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = SCHEME_ROW_GAP;
                                    for (id, name, colors, _) in &builtin {
                                        self.colorscheme_row(ui, *id, name, *colors);
                                    }
                                });

                            ui.add_space(10.0);
                            settings_section_heading(ui, "YOURS");
                            if mine.is_empty() {
                                settings_note(ui, "duplicate one to get a scheme you can edit");
                            }
                            egui::ScrollArea::vertical()
                                .scroll_source(egui::scroll_area::ScrollSource::ALL)
                                .max_height(SCHEME_ROW_PITCH * (mine.len() as f32).clamp(1.0, 8.0))
                                .id_salt("user_schemes")
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = SCHEME_ROW_GAP;
                                    for (id, name, colors, _) in &mine {
                                        self.colorscheme_row(ui, *id, name, *colors);
                                    }
                                });
                        });

                        ui.add_space(18.0);

                        ui.vertical(|ui| {
                            let mine = self.currently_selected_colorscheme_is_user_configurable();
                            let wide = vec2(230.0, 30.0);

                            if ui
                                .add(Button::new(RichText::new("Duplicate").size(SETTINGS_LABEL_SIZE)).min_size(wide))
                                .on_hover_text("Make an editable copy of the selected scheme")
                                .clicked()
                            {
                                self.duplicate_current_colorscheme();
                            }

                            // The three verbs a built-in doesn't answer to are
                            // shown disabled rather than hidden: a button column
                            // that grows and shrinks as the selection moves is
                            // harder to aim at than one that greys out.
                            let edit = ui.add_enabled(
                                mine,
                                Button::new(RichText::new("Edit").size(SETTINGS_LABEL_SIZE)).min_size(wide),
                            );
                            let rename = ui.add_enabled(
                                mine,
                                Button::new(RichText::new("Rename").size(SETTINGS_LABEL_SIZE)).min_size(wide),
                            );
                            let delete = ui.add_enabled(
                                mine,
                                Button::new(RichText::new("Delete").size(SETTINGS_LABEL_SIZE)).min_size(wide),
                            );

                            if !mine {
                                settings_note(ui, "built-in schemes stay as they are");
                            }

                            if edit.clicked() {
                                self.edit_colorscheme_flag = true;
                                self.colorscheme_being_edited = Some(
                                    self.colorschemes
                                        .get(&self.selected_colorscheme_id)
                                        .unwrap_or(&ColorScheme::default_scheme())
                                        .clone(),
                                );
                            }
                            if rename.clicked() {
                                self.rename_colorscheme_flag = true;
                                // Seeded with the current name, so renaming is
                                // an edit rather than a retype.
                                self.colorscheme_rename_input = self
                                    .colorschemes
                                    .get(&self.selected_colorscheme_id)
                                    .map(|scheme| scheme.name.clone())
                                    .unwrap_or_default();
                            }
                            if delete.clicked() {
                                self.user_wants_to_delete_colorscheme_flag = true;
                            }

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(10.0);

                            if ui
                                .add_enabled(
                                    !self.background_options.is_empty(),
                                    Button::new(
                                        RichText::new("Generate from the background")
                                            .size(SETTINGS_LABEL_SIZE),
                                    )
                                    .min_size(wide),
                                )
                                .on_hover_text("Read the background picture and build a palette out of it")
                                .on_disabled_hover_text("Nothing in the images folder to read")
                                .clicked()
                            {
                                self.try_to_generate_colorscheme();
                            }
                        });
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        settings_note(ui, "the ramp runs least to most urgent; the last swatch is events");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(RichText::new("Done").size(SETTINGS_LABEL_SIZE))
                                        .min_size(vec2(92.0, 32.0)),
                                )
                                .clicked()
                            {
                                self.color_picker_flag = false;
                            }
                        });
                    });
                });
        }

        if self.edit_colorscheme_flag && !self.rename_colorscheme_flag && !self.user_wants_to_delete_colorscheme_flag {
            let mut should_save = false;
            let mut should_cancel = false;

            if let Some(scheme) = &mut self.colorscheme_being_edited {
                egui::Window::new("Edit scheme")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .default_width(SCHEME_EDITOR_WIDTH)
                    .show(ctx, |ui| {
                        ui.set_width(SCHEME_EDITOR_WIDTH);

                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&scheme.name)
                                .size(SETTINGS_LABEL_SIZE)
                                .color(Color32::from_white_alpha(215)),
                        );
                        ui.add_space(12.0);

                        // The six swatches are not six of the same thing, and
                        // the window now says so: five are a ramp with a
                        // direction, the sixth is a different question
                        // altogether. Before, they were one anonymous row of
                        // squares and the only way to find out which was which
                        // was to change one and go and look at the calendar.
                        let mut swap_with: Option<usize> = None;

                        settings_section_heading(ui, "URGENCY");
                        ui.horizontal(|ui| {
                            for index in 0..5 {
                                colorscheme_swatch(
                                    ui,
                                    &mut scheme.colors[index],
                                    index,
                                    &mut self.dragged_color_index,
                                    &mut swap_with,
                                );
                                ui.add_space(8.0);
                            }
                            settings_note(ui, "least → most");
                        });

                        ui.add_space(14.0);
                        settings_section_heading(ui, "EVENTS");
                        ui.horizontal(|ui| {
                            colorscheme_swatch(
                                ui,
                                &mut scheme.colors[5],
                                5,
                                &mut self.dragged_color_index,
                                &mut swap_with,
                            );
                            ui.add_space(8.0);
                            settings_note(ui, "something that happens at a time");
                        });

                        // The swap lands after the row is drawn, so no swatch is
                        // painted from a palette that changed under it.
                        if let (Some(from), Some(to)) = (self.dragged_color_index, swap_with) {
                            scheme.colors.swap(from, to);
                            self.dragged_color_index = Some(to);
                        }
                        if ui.input(|i| i.pointer.any_released()) {
                            self.dragged_color_index = None;
                        }

                        ui.add_space(16.0);
                        settings_section_heading(ui, "ON THE CALENDAR");

                        // What the palette will actually look like: over a dark
                        // ground, as the items themselves are drawn. The
                        // swatches above are the honest editing view — colour
                        // over a checkerboard, so alpha is visible as alpha —
                        // which is exactly what you cannot judge the result
                        // from, these being translucent tints meant for a
                        // photograph.
                        let (strip, _) = ui.allocate_exact_size(
                            vec2(SCHEME_EDITOR_WIDTH, SCHEME_PREVIEW_HEIGHT),
                            egui::Sense::hover(),
                        );
                        let painter = ui.painter_at(strip);
                        painter.rect_filled(strip, CornerRadius::same(8), Color32::from_black_alpha(160));
                        let pill_width = (strip.width() - 7.0 * 6.0) / 6.0;
                        for (index, color) in scheme.colors.iter().enumerate() {
                            let left = strip.left() + 6.0 + index as f32 * (pill_width + 6.0);
                            let pill = Rect::from_min_size(
                                pos2(left, strip.top() + 6.0),
                                vec2(pill_width, strip.height() - 12.0),
                            );
                            painter.rect_filled(
                                pill,
                                CornerRadius::same(6),
                                Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]),
                            );
                            painter.rect_stroke(
                                pill,
                                CornerRadius::same(6),
                                Stroke::new(0.8, Color32::from_white_alpha(40)),
                                StrokeKind::Inside,
                            );
                        }

                        ui.add_space(14.0);
                        // On its own line: in the button row it was drawn
                        // underneath them, the row being laid out from both ends
                        // at once.
                        settings_note(ui, "click a swatch to change it, drag one onto another to swap");
                        ui.add_space(8.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        Button::new(RichText::new("Save").size(SETTINGS_LABEL_SIZE))
                                            .min_size(vec2(92.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    should_save = true;
                                }
                                if ui
                                    .add(
                                        Button::new(RichText::new("Cancel").size(SETTINGS_LABEL_SIZE))
                                            .min_size(vec2(92.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    should_cancel = true;
                                }
                            });
                        });
                    });

                    // The edit is live on the calendar behind the window, which
                    // is the only way to judge a palette meant for it.
                    self.active_colorscheme = scheme.colors.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
            }

            if should_save {
                self.save_colorscheme_edits();
                self.set_colorscheme();
                self.edit_colorscheme_flag = false;
            }
            if should_cancel {
                self.set_colorscheme();
                self.edit_colorscheme_flag = false;
            }
        }

        if self.rename_colorscheme_flag && !self.user_wants_to_delete_colorscheme_flag && self.currently_selected_colorscheme_is_user_configurable() {
            dialog_window("Rename selected colorscheme", DIALOG_WIDTH)
                .min_height(400.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {

                        ui.text_edit_singleline(&mut self.colorscheme_rename_input);

                        ui.add_space(5.0);

                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            let button = ui.add(Button::new("Cancel").min_size(Vec2::new(50.0, 30.0)));
                            if button.clicked() {
                                self.rename_colorscheme_flag = false;
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(10.0);
                                let button = ui.add(Button::new("Save").min_size(Vec2::new(50.0, 30.0)));
                                if button.clicked() {
                                    self.rename_current_colorscheme();
                                    self.rename_colorscheme_flag = false;
                                }
                            });
                        });
                    });
                });
        }

        if self.user_wants_to_delete_colorscheme_flag && self.currently_selected_colorscheme_is_user_configurable() && !self.rename_colorscheme_flag {
            dialog_window("Confirm Delete Scheme", DIALOG_WIDTH)
                .show(ctx, |ui| {
                    ui.label(format!("Are you sure you want to delete \"{}\"?", self.colorschemes.get(&self.selected_colorscheme_id).unwrap_or(&ColorScheme::default_scheme()).name));
                    ui.horizontal(|ui| {
                        if ui.button("Yes").clicked() {
                            self.delete_current_colorscheme();
                        }
                        if ui.button("No").clicked() {
                            self.user_wants_to_delete_colorscheme_flag = false;
                        }
                    });
                });
        }

        //this should be displayed last such that the error window is always on top
        if self.error_flag {
            dialog_window("error window", ERROR_WINDOW_WIDTH)
                .min_height(400.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(5.0);
                        // Scrolls rather than grows: errors accumulate here
                        // now (`show_error`), and a window taller than the
                        // screen has its Ok button somewhere off it.
                        egui::ScrollArea::vertical()
                            .max_height(ERROR_TEXT_MAX_HEIGHT)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.colored_label(Color32::from_white_alpha(180), &self.error_text);
                            });

                        ui.add_space(15.0);

                        let button = ui.add(Button::new("Ok").min_size(Vec2::new(50.0, 30.0)));

                        // Either key dismisses: there is only one thing to do
                        // with an error you have read.
                        let (accepted, dismissed) = confirmation_keys(ui.ctx());
                        if button.clicked() || accepted || dismissed {
                            self.error_flag = false;
                        }
                    });
                });
        }

    // Last, after every window has had its frame. Each one claims the keys it
    // owns while it is drawn (the planner's own handler, the archive's, the
    // confirmations'); these two pick up what is left — the menu bar's letters
    // when nothing is open, and Escape for the two windows that answer nothing
    // of their own.
    self.handle_overlay_close_keys(ctx);
    // The letters are the old top bar's; CONSOLE answers its own (§14.19).
    if !self.skin().own_screen {
        self.handle_menu_keys(ctx, modal_owned_frame);
    }
    // The secret fields not drawn this frame (their sheet or flow closed) leave egui's memory.
    crate::secret_field::sweep(ctx);

    if self.any_modal_open() {
        self.hovered_calendar_cell = None;
    }
    }
}

/// The pixel grid Fixedsys Excelsior is drawn on. Its outlines trace a bitmap
/// font's pixels, so a glyph is sharp when its em box lands on a whole number of
/// pixels — and sharpest at a multiple of this — and smeared across two pixels
/// when it doesn't. Rendering the same string at 16.00px and 17.19px side by
/// side makes the difference obvious.
const FIXEDSYS_GRID_PX: f32 = 16.0;
/// How far a requested size may be nudged to land on the grid. Beyond this the
/// size change would be more noticeable than the blur it fixes, so the size
/// settles for the nearest whole pixel instead.
const FIXEDSYS_GRID_TOLERANCE: f32 = 0.09;

/// Adjust a point size so Fixedsys renders on pixel boundaries at the current
/// scale.
///
/// Returns a *point* size, because that is what egui takes; the value is chosen
/// so `size × pixels_per_point` is a whole number of pixels, and a multiple of
/// [`FIXEDSYS_GRID_PX`] when one is close enough to be worth taking.
fn snap_font_points(points: f32, pixels_per_point: f32) -> f32 {
    if pixels_per_point <= 0.0 || points <= 0.0 {
        return points;
    }

    let requested_px = points * pixels_per_point;
    let nearest_grid_px = (requested_px / FIXEDSYS_GRID_PX).round().max(1.0) * FIXEDSYS_GRID_PX;

    let snapped_px = if (nearest_grid_px - requested_px).abs() / requested_px <= FIXEDSYS_GRID_TOLERANCE {
        nearest_grid_px
    } else {
        requested_px.round().max(1.0)
    };

    snapped_px / pixels_per_point
}

pub fn set_styles(ctx: &egui::Context) {
    let pixels_per_point = ctx.pixels_per_point();
    let font = |points: f32| {
        egui::FontId::new(snap_font_points(points, pixels_per_point), egui::FontFamily::Monospace)
    };

    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, font(30.0)),
        (egui::TextStyle::Body, font(18.0)),
        (egui::TextStyle::Button, font(22.0)),
        (egui::TextStyle::Small, font(11.0)),
        (egui::TextStyle::Monospace, font(11.0)),
    ]
    .into();
    ctx.set_global_style(style);
}

pub fn load_fonts(ctx: &egui::Context, trial: crate::initialization::TrialFont, text: crate::initialization::TrialText) {
    ctx.set_fonts(font_definitions(trial, text));
}

/// How glyph edges turn into alpha (§14.10): egui's dark-mode curve, or a
/// gentler one for "Light, softer edges".
fn apply_text_rendering(ctx: &egui::Context, text: crate::initialization::TrialText) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals.text_options.color_transfer_function = match text {
        // CONSOLE is drawn on egui's curve, whatever F12 says (§14.19).
        crate::initialization::TrialText::Soft if !crate::skin::current().own_screen => egui::epaint::FontColorTransferFunction::Gamma(TEXT_SOFT_GAMMA),
        _ => egui::epaint::FontColorTransferFunction::TwoCoverageMinusCoverageSq,
    };
    ctx.set_global_style(style);
}

/// The softer edges' curve: alpha = coverage^0.8.
const TEXT_SOFT_GAMMA: f32 = 0.8;

/// The hinting for the outline faces at `text` (§14.10): light snaps the
/// stems vertically only and keeps each face's widths and shapes. Fixedsys,
/// a face of whole pixels drawn at its own sizes, is left as egui draws it.
fn outline_tweak(text: crate::initialization::TrialText) -> egui::epaint::text::FontTweak {
    use egui::epaint::text::{FontTweak, HintingTarget, SmoothHinting};
    match text {
        crate::initialization::TrialText::Egui => FontTweak::default(),
        _ => FontTweak {
            hinting: Some(true),
            hinting_target: HintingTarget::Smooth(SmoothHinting { light: true, symmetric_rendering: false, preserve_linear_metrics: true }),
            ..FontTweak::default()
        },
    }
}

/// The fonts and the families the UI draws with: egui's own, the bundled ones
/// under `fonts/`, and each family's fallbacks.
///
/// `trial` (v2.0.1, §14.8) decides two families of their own: "reading", the
/// names (the task column, the day list), and "cards", the calendar cards'
/// text. Today's are Faculty Glyphic and Space Mono; the faces being tried
/// are Lexend and Atkinson Hyperlegible Next. The cards' times keep Space
/// Mono ("space"), and Fixedsys keeps everything else it has.
fn font_definitions(trial: crate::initialization::TrialFont, text: crate::initialization::TrialText) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "fixedsys".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/FSEX300.ttf"#))),
    );
    fonts.font_data.insert(
        "dejavu".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/DejaVuSans.ttf"#))),
    );
        fonts.font_data.insert(
        "anton".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/Anton-Regular.ttf"#))),
    );
        fonts.font_data.insert(
        "space".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/SpaceMono-Regular.ttf"#))),
    );
        fonts.font_data.insert(
        "spaceb".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/LexendGiga-Light.ttf"#))),
    );
        fonts.font_data.insert(
        "bungee".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/FacultyGlyphic-Regular.ttf"#))),
    );    
    fonts.font_data.insert(
        "lexend".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/Lexend-Regular.ttf"#))),
    );
    fonts.font_data.insert(
        "atkinson".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(r#"../fonts/AtkinsonHyperlegibleNext-Regular.ttf"#))),
    );

    fonts.families.get_mut(&egui::FontFamily::Monospace).unwrap().clear();

    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("fixedsys".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("dejavu".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("space".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .push("spaceb".to_owned());

    // A glyph a family's own font lacks is drawn from DejaVu Sans, which has
    // every glyph the UI draws (`every_ui_glyph_is_in_the_fonts`). Without the
    // fallback egui drew its replacement mark: the feeds' ◇ in the month view
    // read "?" (cutover finding 4), and the arrows and ticks were the same.
    for name in ["anton", "space", "spaceb", "bungee"] {
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.to_owned(), "dejavu".to_owned()]);
    }
    fonts.families.insert(FontFamily::Name("dejavu".into()), vec!["dejavu".to_owned()]);
    // The large words' faces, PASSE-PARTOUT's (§14.14): there always, so that
    // a family named anywhere exists.
    fonts.font_data.insert("instrument".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/InstrumentSerif-Regular.ttf"#))));
    fonts.font_data.insert("instrumentit".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/InstrumentSerif-Italic.ttf"#))));
    fonts.families.insert(FontFamily::Name("display".into()), vec!["instrument".to_owned(), "dejavu".to_owned()]);
    fonts.families.insert(FontFamily::Name("display-italic".into()), vec!["instrumentit".to_owned(), "dejavu".to_owned()]);
    // The skin's faces (§14.16): PASSE-PARTOUT's and BEVEL DELUXE's whatever F9 says.
    let faces = crate::skin::current().faces;
    let gallery = match faces {
        crate::skin::Faces::Gallery => true,
        crate::skin::Faces::Trial | crate::skin::Faces::Set(_) => false,
    };
    let own = match faces {
        crate::skin::Faces::Set(set) => Some(set),
        crate::skin::Faces::Trial | crate::skin::Faces::Gallery => None,
    };
    // BEVEL DELUXE's titles and the bold of its readings (§14.17): there
    // always, so that a family named anywhere exists.
    fonts.font_data.insert("silkscreen".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/Silkscreen-Bold.ttf"#))));
    fonts.font_data.insert("andikab".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/Andika-Bold.ttf"#))));
    fonts.families.insert(FontFamily::Name("title".into()), vec!["silkscreen".to_owned(), "dejavu".to_owned()]);
    fonts.families.insert(FontFamily::Name("heavy".into()), vec!["andikab".to_owned(), "dejavu".to_owned()]);
    // LEADLIGHT's inscriptions and its reading's bold (§14.18).
    fonts.font_data.insert("dellarespira".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/DellaRespira-Regular.ttf"#))));
    fonts.font_data.insert("newscycleb".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/NewsCycle-Bold.ttf"#))));
    fonts.font_data.insert("newscycler".to_owned(), Arc::new(FontData::from_static(include_bytes!(r#"../fonts/NewsCycle-Regular.ttf"#))));
    fonts.families.insert(FontFamily::Name("news".into()), vec!["newscycler".to_owned(), "dejavu".to_owned()]);
    fonts.families.insert(FontFamily::Name("della".into()), vec!["dellarespira".to_owned(), "dejavu".to_owned()]);
    fonts.families.insert(FontFamily::Name("newsb".into()), vec!["newscycleb".to_owned(), "dejavu".to_owned()]);
    // CONSOLE's five faces (§14.19).
    for (family, name, bytes) in crate::skin::console::FACES {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        fonts.families.insert(FontFamily::Name(family.into()), vec![name.to_owned(), "dejavu".to_owned()]);
    }
    // egui keeps the letters it has drawn while the definitions stay the same.
    // This family, there only while CONSOLE is on, makes them differ, so that
    // its letters go when it does and the glass is drawn from letters of its
    // own, to the pixel as when it starts.
    if crate::skin::current().own_screen {
        fonts.families.insert(FontFamily::Name("console".into()), vec!["dejavu".to_owned()]);
    }
    let (reading, cards) = if let Some(set) = own { (set.reading.0, set.cards.0) } else if gallery { ("sourceserif", "sourceserifsm") } else { match trial {
        crate::initialization::TrialFont::Current => ("bungee", "space"),
        crate::initialization::TrialFont::Lexend => ("lexend", "lexend"),
        crate::initialization::TrialFont::Atkinson => ("atkinson", "atkinson"),
        crate::initialization::TrialFont::Mixed => ("atkinson", "lexend"),
        crate::initialization::TrialFont::Plex => ("plex", "plexc"),
        crate::initialization::TrialFont::Barlow => ("barlow", "barlowsc"),
        crate::initialization::TrialFont::SpaceGrotesk => ("spacegrotesk", "spacegrotesk"),
        crate::initialization::TrialFont::Mona => ("mona", "monasc"),
        crate::initialization::TrialFont::Fira => ("fira", "firac"),
        crate::initialization::TrialFont::B612 => ("b612", "b612"),
        crate::initialization::TrialFont::ZillaSlab => ("zillaslab", "zillaslab"),
        crate::initialization::TrialFont::PtSerif => ("ptserif", "ptserif"),
        crate::initialization::TrialFont::VarelaRound => ("varelaround", "varelaround"),
        crate::initialization::TrialFont::Poppins => ("poppins", "poppins"),
        crate::initialization::TrialFont::ChakraPetch => ("chakrapetch", "chakrapetch"),
        crate::initialization::TrialFont::JetBrainsMono => ("jetbrainsmono", "jetbrainsmono"),
        crate::initialization::TrialFont::Vt323 => ("vt323", "vt323"),
        crate::initialization::TrialFont::CourierPrime => ("courierprime", "courierprime"),
        crate::initialization::TrialFont::PatrickHand => ("patrickhand", "patrickhand"),
        crate::initialization::TrialFont::SairaCondensed => ("sairacondensed", "sairacondensed"),
    } };
    // Michael's shortlist and the second batch (§14.8): only the faces
    // chosen are loaded. The second batch's are each scaled so that their
    // lowercase stands as tall as IBM Plex Sans' at the same size (x-height
    // 0.516 of the size): their own run from 0.40 (VT323) to 0.55, and at
    // one size a short face looked small rather than different.
    use crate::initialization::TrialFont as F;
    // PASSE-PARTOUT's own faces, whatever F9 says: Source Serif 4's text cut
    // at Ines's 16.5 for the names (15 here), its small-text cut at 12.5 in
    // the cards (11 here).
    let gallery_faces: &[(&str, &'static [u8], f32)] = &[
        ("sourceserif", include_bytes!(r#"../fonts/SourceSerif4-Regular.ttf"#), 1.10),
        ("sourceserifsm", include_bytes!(r#"../fonts/SourceSerif4SmText-Regular.ttf"#), 1.14),
    ];
    let own_faces = own.map(|set| [set.reading, set.cards]);
    let shortlist: &[(&str, &'static [u8], f32)] = if let Some(own) = &own_faces { own } else if gallery { gallery_faces } else { match trial {
        F::Plex => &[
            ("plex", include_bytes!(r#"../fonts/IBMPlexSans-Regular.ttf"#), 1.0),
            ("plexc", include_bytes!(r#"../fonts/IBMPlexSansCondensed-Regular.ttf"#), 1.0),
        ],
        F::Barlow => &[
            ("barlow", include_bytes!(r#"../fonts/Barlow-Regular.ttf"#), 1.0),
            ("barlowsc", include_bytes!(r#"../fonts/BarlowSemiCondensed-Regular.ttf"#), 1.0),
        ],
        F::SpaceGrotesk => &[("spacegrotesk", include_bytes!(r#"../fonts/SpaceGrotesk-Regular.ttf"#), 1.0)],
        F::Mona => &[
            ("mona", include_bytes!(r#"../fonts/MonaSans-Regular.ttf"#), 1.0),
            ("monasc", include_bytes!(r#"../fonts/MonaSansSemiCondensed-Regular.ttf"#), 1.0),
        ],
        F::Fira => &[
            ("fira", include_bytes!(r#"../fonts/FiraSans-Regular.ttf"#), 1.0),
            ("firac", include_bytes!(r#"../fonts/FiraSansCondensed-Regular.ttf"#), 1.0),
        ],
        F::B612 => &[("b612", include_bytes!(r#"../fonts/B612-Regular.ttf"#), 1.0)],
        F::ZillaSlab => &[("zillaslab", include_bytes!(r#"../fonts/ZillaSlab-Regular.ttf"#), 1.16)],
        F::PtSerif => &[("ptserif", include_bytes!(r#"../fonts/PT_Serif-Web-Regular.ttf"#), 1.03)],
        F::VarelaRound => &[("varelaround", include_bytes!(r#"../fonts/VarelaRound-Regular.ttf"#), 1.01)],
        F::Poppins => &[("poppins", include_bytes!(r#"../fonts/Poppins-Regular.ttf"#), 0.94)],
        F::ChakraPetch => &[("chakrapetch", include_bytes!(r#"../fonts/ChakraPetch-Regular.ttf"#), 1.04)],
        F::JetBrainsMono => &[("jetbrainsmono", include_bytes!(r#"../fonts/JetBrainsMono-Regular.ttf"#), 0.94)],
        F::Vt323 => &[("vt323", include_bytes!(r#"../fonts/VT323-Regular.ttf"#), 1.29)],
        F::CourierPrime => &[("courierprime", include_bytes!(r#"../fonts/CourierPrime-Regular.ttf"#), 1.14)],
        F::PatrickHand => &[("patrickhand", include_bytes!(r#"../fonts/PatrickHand-Regular.ttf"#), 1.10)],
        F::SairaCondensed => &[("sairacondensed", include_bytes!(r#"../fonts/SairaCondensed-Regular.ttf"#), 1.01)],
        _ => &[],
    } };
    for (name, bytes, scale) in shortlist {
        let tweak = egui::epaint::text::FontTweak { scale: *scale, ..Default::default() };
        fonts.font_data.insert((*name).to_owned(), Arc::new(FontData::from_static(bytes).tweak(tweak)));
    }
    fonts.families.insert(FontFamily::Name("reading".into()), vec![reading.to_owned(), "dejavu".to_owned()]);
    fonts.families.insert(FontFamily::Name("cards".into()), vec![cards.to_owned(), "dejavu".to_owned()]);
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .push("dejavu".to_owned());

    let tweak = outline_tweak(text);
    for (name, data) in fonts.font_data.iter_mut() {
        if name != "fixedsys" {
            let mut outline = (**data).clone();
            outline.tweak = egui::epaint::text::FontTweak { scale: outline.tweak.scale, ..tweak.clone() };
            // CONSOLE's lettering is drawn as its faces are, whatever F12 says (§14.19).
            if crate::skin::console::FACES.iter().any(|(_, own, _)| own == name) {
                outline.tweak = egui::epaint::text::FontTweak { hinting: Some(false), ..Default::default() };
            }
            *data = Arc::new(outline);
        }
    }

    fonts
}

fn attempt_background(path: PathBuf) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, Box<dyn Error>> {
    let image_bytes = fs::read(&path)?;
    let image = image::load_from_memory(&image_bytes)?
        .to_rgba8();

    Ok(image)
}

/// The default backdrop: Francesco Ungaro's photograph from Pexels (README,
/// credits). Embedded, so every build carries it, the Mac bundle and the
/// Windows release included: written into an images folder that holds no
/// picture (`AppDirs::seed_images`, at start), and drawn whenever the chosen
/// picture cannot be read (v2.0.1; a fresh Mac had no picture and drew a
/// 210-by-125 placeholder stretched to the window).
pub const DEFAULT_BACKGROUND_NAME: &str = "pexels-francesco-ungaro-1525041.jpg";
pub const DEFAULT_BACKGROUND_JPEG: &[u8] = include_bytes!("../images/pexels-francesco-ungaro-1525041.jpg");

/// How many of a calendar's repeated titles Settings → Calendars offers to
/// hide: the most repeated first.
const FEED_SERIES_OFFERED: usize = 8;

/// The blur slider's end (Settings, Appearance): the file's dial runs to 100,
/// but past about 30 the picture is a wash of colour.
const BACKGROUND_BLUR_SLIDER_MAX: u32 = 30;

/// Longest side a backdrop texture may have. Above 4K on purpose: this is a
/// guard against a photograph nobody meant to use as wallpaper, not a quality
/// setting, and a picture the window can actually show should never meet it.
const BACKDROP_MAX_SIDE: u32 = 4608;

/// The photograph as the window's ground, and its frost (§14.9): the same
/// picture a quarter wide and much more blurred, for the panels' ground while
/// the glow is on. Made once a picture, so it costs nothing a frame.
/// The frost's lightness, pixel by pixel (luma, 0 to 255): how light the
/// photograph is under each pane, for the panes' wash (§14.12).
#[derive(Clone, Debug, Default)]
pub(crate) struct FrostLevels {
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

impl FrostLevels {
    /// From the frost's pixels, `width` by `height`, RGBA.
    fn new(width: usize, height: usize, rgba: &[u8]) -> FrostLevels {
        let luma = rgba
            .chunks_exact(4)
            .map(|p| (0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])).round() as u8)
            .collect();
        FrostLevels { width, height, luma }
    }

    /// The mean lightness over `uv`, in the frost's own coordinates (0 to 1);
    /// none over nothing.
    pub(crate) fn mean(&self, uv: Rect) -> Option<f32> {
        let span = |lo: f32, hi: f32, n: usize| {
            let a = (lo.clamp(0.0, 1.0) * n as f32).floor() as usize;
            let b = ((hi.clamp(0.0, 1.0) * n as f32).ceil() as usize).min(n);
            (a, b)
        };
        let (x0, x1) = span(uv.min.x, uv.max.x, self.width);
        let (y0, y1) = span(uv.min.y, uv.max.y, self.height);
        if x1 <= x0 || y1 <= y0 || self.luma.len() < self.width * self.height {
            return None;
        }
        let sum: u64 = (y0..y1).map(|y| self.luma[y * self.width + x0..y * self.width + x1].iter().map(|&l| u64::from(l)).sum::<u64>()).sum();
        Some(sum as f32 / ((x1 - x0) * (y1 - y0)) as f32)
    }
}

/// The notepad's card, by the skin's panels (§14.16). On glass its hairline
/// and corners, and no shadow of its own. The shadow goes under the frost,
/// with it (`glass_under`): a frame paints its shadow over whatever was laid
/// under it, so the frame's own shadow covered the frost and darkened the
/// whole note (the owner: "the tasks and the notepad with their very dark
/// background stick out too much").
fn notepad_card(panels: crate::skin::Panels) -> egui::Frame {
    match panels {
        // PASSE-PARTOUT (§14.14): the wall label, an ivory card mounted on
        // the mat, with a small shadow; nothing under it shows through.
        crate::skin::Panels::Mat => egui::Frame::new()
            .fill(crate::skin::LABEL)
            .corner_radius(CornerRadius::same(1))
            .shadow(egui::Shadow { offset: [0, 6], blur: 16, spread: 0, color: Color32::from_black_alpha(110) })
            .inner_margin(Margin::same(NOTEPAD_PADDING as i8)),
        crate::skin::Panels::Glass => egui::Frame::new()
            .stroke(Stroke::new(0.5, Color32::from_white_alpha(150)))
            .corner_radius(CornerRadius::same(15))
            .inner_margin(Margin::same(NOTEPAD_PADDING as i8)),
        // BEVEL DELUXE (§14.17): room for the window's frame and title strip,
        // which are painted under it (`window_shapes`).
        crate::skin::Panels::Windows(_) | crate::skin::Panels::Sashes(_) => {
            let [top, side, bottom] = panels.notes_framed().map_or([0.0; 3], |frame| frame.margins());
            egui::Frame::new().inner_margin(Margin {
                left: (side + NOTE_WINDOW_PAD) as i8,
                right: (side + NOTE_WINDOW_PAD) as i8,
                top: (top + NOTE_WINDOW_PAD) as i8,
                bottom: (bottom + NOTE_WINDOW_PAD) as i8,
            })
        }
    }
}

/// The skin's pictures (§14.17), loaded as textures when it is chosen and
/// let go when another is: nothing for a skin without any.
fn load_skin_pictures(ctx: &Context) {
    let files = crate::skin::current().files;
    let images = (!files.is_empty()).then(|| Arc::new(crate::skin::images::Images::load(ctx, files)));
    crate::skin::images::set(images);
}

/// The picture `name` of the images folder. Falls back to the embedded default
/// photograph if the name is unusable or the file can't be loaded.
/// `image_path` keeps this confined to `images/`.
fn read_background(dirs: &AppDirs, name: &str) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    dirs.image_path(name)
        .and_then(|path| attempt_background(path).ok())
        .unwrap_or_else(|| {
            image::load_from_memory(DEFAULT_BACKGROUND_JPEG)
                .expect("the embedded default background decodes")
                .to_rgba8()
        })
}

fn set_background(ctx: &Context, dirs: &AppDirs, name: String, blur_percent: u32, crisp: bool) -> (TextureHandle, TextureHandle, FrostLevels, Option<TextureHandle>) {
    let image = read_background(dirs, &name);

    // `Context::load_texture` *panics* on an image wider or taller than the GPU's
    // limit, so an oversized picture dropped into `images/` would take the whole
    // app down. Shrink it to fit instead — this is a full-window backdrop, so
    // anything past the limit is detail nobody can see anyway. The limit comes
    // from the adapter (commonly 8192 or 16384), so this only bites on genuinely
    // huge photographs.
    //
    // A second, lower cap sits under that one for a different reason: the blur
    // below is a CPU pass whose cost is linear in pixels, measured at 26 ms per
    // megapixel on this machine. The desktop's own 3000x2000 picture is 155 ms,
    // which is a blink at startup; a fifty-megapixel photograph would be more
    // than a second of frozen window. `BACKDROP_MAX_SIDE` is set above 4K so
    // that ordinary pictures — including the one shipped here — pass through
    // untouched, and only genuinely enormous ones are brought down.
    let max_side = (ctx.input(|i| i.max_texture_side) as u32).min(BACKDROP_MAX_SIDE);
    let longest_side = image.width().max(image.height());
    let image = if longest_side > max_side {
        // Scale both axes by the same factor so the picture isn't stretched.
        let scale = max_side as f32 / longest_side as f32;
        image::imageops::resize(
            &image,
            ((image.width() as f32 * scale) as u32).max(1),
            ((image.height() as f32 * scale) as u32).max(1),
            image::imageops::FilterType::Triangle,
        )
    } else {
        image
    };

    // The radius is a fraction of the picture's own width — a pixel radius
    // that reads on a 720-pixel crop is invisible across three thousand — and
    // it is baked into the texture rather than done per frame, because this is
    // a backdrop that changes once in a session. The scale puts the default 3
    // near one to two pixels on a desktop screen.
    let frost = {
        let width = 480u32.min(image.width()).max(1);
        let height = ((image.height() as f32 * width as f32 / image.width() as f32) as u32).max(1);
        let small = image::imageops::resize(&image, width, height, image::imageops::FilterType::Triangle);
        let small = image::imageops::blur(&small, 7.0);
        let size = [small.width() as usize, small.height() as usize];
        let levels = FrostLevels::new(size[0], size[1], small.as_flat_samples().as_slice());
        (ctx.load_texture("background_frost", ColorImage::from_rgba_unmultiplied(size, small.as_flat_samples().as_slice()), Default::default()), levels)
    };
    let (frost, levels) = frost;

    // PASSE-PARTOUT's windows show the photograph unblurred (§14.14).
    let crisp = crisp.then(|| {
        let size = [image.width() as usize, image.height() as usize];
        ctx.load_texture("background_crisp", ColorImage::from_rgba_unmultiplied(size, image.as_flat_samples().as_slice()), Default::default())
    });

    let sigma = blur_sigma(image.width(), blur_percent);
    let image = if sigma >= 0.1 { image::imageops::blur(&image, sigma) } else { image };

    let size = [image.width() as usize, image.height() as usize];

    let texture = ColorImage::from_rgba_unmultiplied(size, image.as_flat_samples().as_slice());

    (ctx.load_texture("background", texture, Default::default()), frost, levels, crisp)
}

/// The blur's radius (the Gaussian's sigma) in the picture's own pixels for a
/// dial of `percent`: a fraction of the picture's width, so a number means the
/// same softness whatever the picture's size (DOCUMENTATION.md §10).
fn blur_sigma(picture_width: u32, percent: u32) -> f32 {
    picture_width as f32 * percent.min(100) as f32 * 0.0002
}

/// The chosen picture's place in a list read again: the same picture where
/// it still is, else the first.
fn reselect(old: &[String], index: usize, new: &[String]) -> usize {
    old.get(index).and_then(|name| new.iter().position(|n| n == name)).unwrap_or(0)
}

/// Opens `dir` in the platform's file manager (Finder, Explorer, or the
/// desktop's own opener on Linux), made first if missing. The opener is
/// waited for on a thread of its own, so it leaves no zombie behind.
fn open_folder(dir: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(opener).arg(dir).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The part of a picture of size `image` that covers a rect of size `screen`
/// without stretching it, as texture coordinates: the picture's middle, cut to
/// the screen's shape (v2.0.1). The whole picture used to be stretched to the
/// window, so a 3:2 photograph was drawn wide on a 16:9 screen.
fn cover_uv(image: Vec2, screen: Vec2) -> Rect {
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    if image.x <= 0.0 || image.y <= 0.0 || screen.x <= 0.0 || screen.y <= 0.0 {
        return whole;
    }
    let (picture, window) = (image.x / image.y, screen.x / screen.y);
    if window > picture {
        // A wider window: the whole width, the top and bottom cut evenly.
        let h = picture / window;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    } else {
        let w = window / picture;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    }
}

fn set_world_map(ctx: &Context) -> TextureHandle {
    let bytes = image::load_from_memory(include_bytes!("../1920px-Blue_Marble_2002.png")).expect("Did not get access to fallback background").to_rgba8();

    let size = [bytes.width() as usize, bytes.height() as usize];

    let texture = ColorImage::from_rgba_unmultiplied(size, &bytes.as_flat_samples().as_slice());

    ctx.load_texture("world_map", texture, Default::default())
}

/// The space between a one-row block's name and its times.
const ONE_ROW_GAP: f32 = 8.0;

/// What a planner block too short for two lines shows on its one row
/// (v2.0.1): its name first, and its times after it only where both fit in
/// `available`; a name wider than the row ends in "…" at its edge. Before, the
/// name was right-aligned over the times, so a long one ran into them, and on
/// a 15-minute block both were cut by the block's edges (the owner: "really
/// short events or tasks have their name cut off").
#[derive(Debug, PartialEq)]
struct OneRowLabel {
    /// The width the name is laid out in; it is cut with "…" past it.
    name_width: f32,
    /// Whether the times follow the name.
    times: bool,
}

fn one_row_label(available: f32, name: f32, times: f32) -> OneRowLabel {
    if name + ONE_ROW_GAP + times <= available {
        OneRowLabel { name_width: name, times: true }
    } else {
        OneRowLabel { name_width: name.min(available).max(0.0), times: false }
    }
}

/// The size of a one-row block's name: the meta size where the block is tall
/// enough for its row, else the fine size. The planner's font is one em tall
/// (FSEX300: ascent 130 and descent 30 of 160 units), so a 15-minute block, 11
/// points high, takes a 13-point row whole but for a point above and below,
/// none of it a capital.
fn one_row_name_size(block_height: f32) -> f32 {
    if block_height >= PLANNER_META_SIZE + 4.0 { PLANNER_META_SIZE } else { PLANNER_FINE_SIZE }
}

/// Where a block's name editor sits (rehearsal r-8). A block tall enough for
/// two lines takes it on its second line, under the times. A shorter one
/// (`PLANNER_TWO_LINE_BLOCK` or less) gets a fixed 26-point field over its own
/// row, centred on the block like the due marker's and allowed to overflow a
/// very short block: the second-line placement there was inverted below about
/// 25 points, so the field kept focus and keystrokes but drew nothing.
fn planner_block_name_field(rect: Rect) -> Rect {
    let text_rect = rect.shrink2(vec2(8.0, 5.0));
    let right = text_rect.right().max(text_rect.left() + 60.0);
    if rect.height() <= PLANNER_TWO_LINE_BLOCK {
        Rect::from_min_max(pos2(text_rect.left(), rect.center().y - 13.0), pos2(right, rect.center().y + 13.0))
    } else {
        Rect::from_min_max(pos2(text_rect.left(), text_rect.top() + 15.0), pos2(right, (text_rect.top() + 41.0).min(text_rect.bottom())))
    }
}

/// Settings → Window → Frame rate's three choices (r-7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FrameCapChoice {
    Auto,
    Fixed,
    Uncapped,
}

impl FrameCapChoice {
    fn of(setting: u32) -> Self {
        match setting {
            FRAME_CAP_AUTO => FrameCapChoice::Auto,
            FRAME_CAP_UNCAPPED => FrameCapChoice::Uncapped,
            _ => FrameCapChoice::Fixed,
        }
    }
}

/// The size the pairing sheet's address and code are drawn at when they fit.
const PAIRING_BIG: f32 = 30.0;

/// The largest font of `family`, at most [`PAIRING_BIG`], that sets `text`
/// on one line within `width`.
fn one_line_font(ui: &Ui, text: &str, family: &FontFamily, width: f32) -> FontId {
    let at_big = ui.ctx().fonts_mut(|f| f.layout_no_wrap(text.to_owned(), FontId::new(PAIRING_BIG, family.clone()), Color32::WHITE)).size().x;
    let size = if at_big > width && at_big > 0.0 { (PAIRING_BIG * width / at_big).floor().max(1.0) } else { PAIRING_BIG };
    FontId::new(size, family.clone())
}

/// The pairing sheet's two values (rehearsal r-5), each under the Join
/// form's own word for it, "Address" and "Code", with clear space between.
/// Both are hyphenated groups of four ending in a group of two, so the
/// address never wraps (its tail would read as the code's first line): its
/// font shrinks until it fits the sheet's width, and so does the code's.
fn pairing_codes(ui: &mut Ui, address: &str, code: &str, family: &FontFamily) {
    let width = (ui.available_width() - 4.0).max(1.0);
    let caption = |ui: &mut Ui, text: &str| {
        ui.label(RichText::new(text).size(16.0).color(Color32::from_gray(160)));
    };
    caption(ui, "Address");
    ui.add(Label::new(RichText::new(address).font(one_line_font(ui, address, family, width))).wrap_mode(egui::TextWrapMode::Extend));
    ui.add_space(28.0);
    caption(ui, "Code");
    ui.add(Label::new(RichText::new(code).font(one_line_font(ui, code, family, width))).wrap_mode(egui::TextWrapMode::Extend));
}

#[cfg(test)]
mod tests {
    use super::{preview_color, snap_font_points, Color32, PreviewItem, FIXEDSYS_GRID_PX};

    /// The text of the string and char literals of a Rust source, without its
    /// comments and without its test module (the part from
    /// `#[cfg(test)] mod tests` on): what the program itself can draw.
    fn literal_text(source: &str) -> String {
        // A Windows checkout has CRLF line ends (git's autocrlf), and the cut
        // below looks for LF ones.
        let source = source.replace("\r\n", "\n");
        let source = source.split("\n#[cfg(test)]\nmod tests").next().unwrap_or(&source);
        let b: Vec<char> = source.chars().collect();
        let (mut i, mut out) = (0, String::new());
        let at = |i: usize, s: &str| s.chars().enumerate().all(|(k, c)| b.get(i + k) == Some(&c));
        while i < b.len() {
            if at(i, "//") {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            } else if at(i, "/*") {
                while i < b.len() && !at(i, "*/") {
                    i += 1;
                }
                i += 2;
            } else if b[i] == 'r' && (at(i + 1, "\"") || at(i + 1, "#")) && !b.get(i.wrapping_sub(1)).is_some_and(|c| c.is_alphanumeric() || *c == '_') {
                let hashes = b[i + 1..].iter().take_while(|c| **c == '#').count();
                if b.get(i + 1 + hashes) != Some(&'"') {
                    i += 1;
                    continue;
                }
                let close: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                i += 2 + hashes;
                while i < b.len() && !at(i, &close) {
                    out.push(b[i]);
                    i += 1;
                }
                i += close.chars().count();
            } else if b[i] == '"' {
                i += 1;
                while i < b.len() && b[i] != '"' {
                    if b[i] == '\\' {
                        i += 1;
                    } else {
                        out.push(b[i]);
                    }
                    i += 1;
                }
                i += 1;
            } else if b[i] == '\'' && b.get(i + 2) == Some(&'\'') {
                out.push(b[i + 1]);
                i += 3;
            } else {
                i += 1;
            }
        }
        out
    }

    /// Whether a TrueType or OpenType font maps `c` to a glyph: its `cmap`
    /// table's format 4 and format 12 subtables, read directly. (epaint's own
    /// `has_glyph` says no for every glyph of the font that also holds the
    /// replacement mark, so a family of one font looked empty to it.)
    fn font_maps(font: &[u8], c: char) -> bool {
        let u16_at = |o: usize| font.get(o..o + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize);
        let u32_at = |o: usize| font.get(o..o + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
        let c = c as usize;
        let Some(cmap) = (0..u16_at(4)).map(|i| 12 + 16 * i).find(|&r| font.get(r..r + 4) == Some(b"cmap")).map(|r| u32_at(r + 8)) else {
            return false;
        };
        (0..u16_at(cmap + 2)).any(|i| {
            let sub = cmap + u32_at(cmap + 4 + 8 * i + 4);
            match u16_at(sub) {
                4 => {
                    let segs = u16_at(sub + 6) / 2;
                    let (ends, starts) = (sub + 14, sub + 16 + 2 * segs);
                    let (deltas, ranges) = (starts + 2 * segs, starts + 4 * segs);
                    (0..segs).any(|k| {
                        let (start, end) = (u16_at(starts + 2 * k), u16_at(ends + 2 * k));
                        if c < start || c > end || c == 0xFFFF {
                            return false;
                        }
                        let (delta, range) = (u16_at(deltas + 2 * k), u16_at(ranges + 2 * k));
                        let glyph = if range == 0 {
                            c + delta
                        } else {
                            match u16_at(ranges + 2 * k + range + 2 * (c - start)) {
                                0 => return false,
                                g => g + delta,
                            }
                        };
                        glyph & 0xFFFF != 0
                    })
                }
                12 => (0..u32_at(sub + 12)).any(|g| {
                    let group = sub + 16 + 12 * g;
                    (u32_at(group)..=u32_at(group + 4)).contains(&c) && u32_at(group + 8) + (c - u32_at(group)) != 0
                }),
                _ => false,
            }
        })
    }

    /// Cutover finding 13: a long note (a calendar's status line with every
    /// problem its feed had, or its error) wraps inside the settings sheet
    /// instead of widening it; the sheet keeps its width at the PC's scale.
    #[test]
    fn a_long_note_keeps_the_settings_sheet_its_width() {
        let ctx = egui::Context::default();
        super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0))),
            ..Default::default()
        };
        let long = format!("40 events, read at 12:00 — {}", "an RRULE with BYSETPOS is not read; ".repeat(12));
        let mut sheet = None;
        for _ in 0..3 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                super::set_styles(ui.ctx());
                sheet = super::settings_window(ui.ctx(), |ui| {
                    super::settings_body(ui, |ui| {
                        super::settings_section(ui, "CALENDARS", "test_calendars", |ui| {
                            super::settings_row(ui, "", |ui| super::settings_note(ui, long.clone()));
                            super::settings_row(ui, "Add", |ui| {
                                let _ = super::settings_button(ui, "Subscribe");
                            });
                        });
                    });
                });
            });
        }
        let sheet = sheet.expect("the sheet was drawn");
        assert!(sheet.width() <= super::SETTINGS_WIDTH + 40.0, "the sheet is {} wide", sheet.width());
    }

    /// The owner: "The fonts become very crunchy looking". egui hints the
    /// outline faces in its normal mode, which narrows them and makes their
    /// stems uneven at 100 %; light hinting keeps their shapes. Light is what
    /// a settings file without `trial_text` gets; Fixedsys, whole pixels at
    /// its own sizes, is left as egui draws it; "egui's" is 2.0.0's drawing.
    /// CONSOLE's five faces (§14.19) are drawn unhinted, whatever is chosen.
    #[test]
    fn the_outline_faces_are_hinted_lightly_and_fixedsys_is_left_alone() {
        use crate::initialization::{TrialFont, TrialText};
        use egui::epaint::text::{HintingTarget, SmoothHinting};
        let light = |t: &egui::epaint::text::FontTweak| {
            t.hinting == Some(true) && matches!(t.hinting_target, HintingTarget::Smooth(SmoothHinting { light: true, .. }))
        };
        let console = |name: &str| crate::skin::console::FACES.iter().any(|(_, own, _)| *own == name);
        let default_text = crate::initialization::trial_text_from(None);
        let fonts = super::font_definitions(TrialFont::Mixed, default_text);
        for (name, data) in fonts.font_data.iter().filter(|(name, _)| !console(name)) {
            if name == "fixedsys" {
                assert!(!light(&data.tweak) && data.tweak.hinting.is_none(), "fixedsys as egui draws it");
            } else {
                assert!(light(&data.tweak), "{name} is hinted lightly");
            }
        }
        let egui_own = super::font_definitions(TrialFont::Mixed, TrialText::Egui);
        assert!(egui_own.font_data.iter().filter(|(name, _)| !console(name)).all(|(_, d)| d.tweak.hinting.is_none() && !light(&d.tweak)), "egui's: 2.0.0's drawing");
        for text in [TrialText::Egui, TrialText::Light, TrialText::Soft] {
            let fonts = super::font_definitions(TrialFont::Mixed, text);
            assert_eq!(fonts.font_data.iter().filter(|(name, data)| console(name) && data.tweak.hinting == Some(false)).count(), 5, "CONSOLE's, with {text:?}");
        }
    }

    /// The owner's notes conflict (16 Dec 2026): with long notes the merge
    /// view's boxes grew with their text and ran behind the settings below.
    /// Each box now scrolls in a bounded height, so the whole view fits on
    /// the 1080p screen however long the notes are.
    #[test]
    fn the_notes_merge_view_fits_however_long_the_notes() {
        let ctx = egui::Context::default();
        super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0))),
            ..Default::default()
        };
        let long: String = (1..=400).map(|n| format!("line {n} of the notes, long enough to wrap once or twice in the box\n")).collect();
        let merge = taskdeck_device::NotesMerge { mine: long.clone(), theirs: format!("{long}and one more line"), base_rev: 3, current_rev: 4 };
        let mut merged = long.clone();
        let mut height = 0.0;
        for _ in 0..3 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                super::set_styles(ui.ctx());
                let _ = super::settings_window(ui.ctx(), |ui| {
                    super::settings_body(ui, |ui| {
                        let top = ui.cursor().top();
                        super::settings_section(ui, "SYNC", "test_notes_merge", |ui| {
                            let _ = super::notes_merge_rows(ui, &merge, &mut merged);
                        });
                        height = ui.cursor().top() - top;
                    });
                });
            });
        }
        assert!(height > 200.0, "the view was drawn: {height}");
        assert!(height < 820.0, "the merge view is {height} tall");
    }

    /// The owner: "put some text somewhere that says what the trial keys are
    /// so that I don't have to open the settings menu for it". The top bar's
    /// line names each key and what it is on.
    #[test]
    fn the_trial_keys_are_named_with_what_they_are_on() {
        use crate::initialization::{TrialFont, TrialGlow, TrialLayout, TrialText};
        use crate::initialization::TrialSkin;
        let hint = super::trial_keys_hint((TrialSkin::Glass, true, false, true), TrialLayout::A, TrialFont::Plex, TrialGlow::Strong, TrialText::Soft);
        assert_eq!(hint, "F4 skin glass · F5 panes on · F6 neon off · F7 cards steady · F8 layout a · F9 IBM Plex Sans · F10 glow strong · F12 text soft");
        let hint = super::trial_keys_hint((TrialSkin::PassePartout, false, true, false), TrialLayout::Current, TrialFont::Current, TrialGlow::Off, TrialText::Light);
        assert!(hint.starts_with("F4 skin passe-partout · F5 panes off · F6 neon on · F7 cards before · F8 layout current"), "{hint}");
    }

    /// The notepad's frame paints no shadow of its own: one painted over the
    /// frost laid under it darkened the whole note, to about half of "Next
    /// up"'s ground (16 against 24 on the default photograph). The shadow is
    /// laid under the frost instead (`glass_under`).
    #[test]
    fn the_notepads_frame_casts_no_shadow_over_its_frost() {
        assert_eq!(super::notepad_card(crate::skin::Panels::Glass).shadow, egui::Shadow::NONE);
    }

    /// The frost's lightness over a part of it, in its own coordinates.
    #[test]
    fn the_frosts_lightness_is_read_over_a_part_of_it() {
        use egui::{Rect, pos2};
        // Two by two: black and white on top, grey 100 twice under.
        let rgba = [0, 0, 0, 255, 255, 255, 255, 255, 100, 100, 100, 255, 100, 100, 100, 255];
        let levels = super::FrostLevels::new(2, 2, &rgba);
        let near = |got: Option<f32>, want: f32| got.is_some_and(|g| (g - want).abs() < 0.6);
        assert!(near(levels.mean(Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))), (255.0 + 200.0) / 4.0));
        assert!(near(levels.mean(Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 0.5))), 127.5));
        assert!(near(levels.mean(Rect::from_min_max(pos2(0.0, 0.5), pos2(1.0, 1.0))), 100.0));
        assert!(near(levels.mean(Rect::from_min_max(pos2(0.6, 0.0), pos2(0.9, 0.4))), 255.0), "a part inside one pixel reads that pixel");
        assert_eq!(levels.mean(Rect::from_min_max(pos2(0.5, 0.5), pos2(0.5, 0.9))), None, "nothing over nothing");
    }

    /// The merged text starts as this device's version and follows it while
    /// it is not edited in the view: the notepad still takes typing while
    /// the merge waits. Once edited there, it is the user's and stays.
    #[test]
    fn the_merged_text_follows_this_devices_version_until_edited() {
        let (mut merged, mut from) = (None, None);
        super::follow_mine(&mut merged, &mut from, "monday");
        assert_eq!(merged.as_deref(), Some("monday"));
        super::follow_mine(&mut merged, &mut from, "monday tuesday");
        assert_eq!(merged.as_deref(), Some("monday tuesday"), "typing in the notepad reaches the merged text");
        merged = Some("monday, merged by hand".to_owned());
        super::follow_mine(&mut merged, &mut from, "monday tuesday wednesday");
        assert_eq!(merged.as_deref(), Some("monday, merged by hand"), "an edit in the view is kept");
    }

    /// The owner, v2.0.1: a dialog keeps its width whatever its text, and the
    /// text wraps; once the long text is gone it is the same width again. Left
    /// to size itself, the same window grew to the long line and stayed so.
    #[test]
    fn a_dialog_keeps_its_width_and_wraps_its_text() {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, 1080.0))),
            ..Default::default()
        };
        let long = "Could not open the images folder C:\\Users\\someone\\OneDrive\\Pictures\\TaskDeck\\images: ".repeat(6);
        type Shown<'a> = &'a dyn Fn(&egui::Context, &mut dyn FnMut(&mut egui::Ui)) -> Option<egui::Rect>;
        let width_of = |window: Shown<'_>, texts: &[&str]| -> Vec<f32> {
            let ctx = egui::Context::default();
            super::load_fonts(&ctx, crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light);
            texts
                .iter()
                .map(|text| {
                    let mut rect = None;
                    for _ in 0..3 {
                        let _ = ctx.run_ui(input.clone(), |ui| {
                            // A row, as the sheets lay a label beside its
                            // control: a label there does not wrap by itself.
                            rect = window(ui.ctx(), &mut |ui: &mut egui::Ui| {
                                ui.horizontal(|ui| ui.label(*text));
                            });
                        });
                    }
                    rect.expect("drawn").width()
                })
                .collect()
        };
        let fixed = width_of(&|ctx, f| super::dialog_window("Probe", super::DIALOG_WIDTH).show(ctx, f).map(|r| r.response.rect), &[&long, "OK."]);
        assert!(fixed.iter().all(|w| (*w - fixed[0]).abs() < 1.0 && *w <= super::DIALOG_WIDTH + 40.0), "{fixed:?}");
        let free = width_of(
            &|ctx, f| {
                egui::Window::new("Probe")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, f)
                    .map(|r| r.response.rect)
            },
            &[&long, "OK."],
        );
        assert!(free[0] > super::DIALOG_WIDTH * 2.0 && free[1] > super::DIALOG_WIDTH * 2.0, "a window left to size itself grows, and stays so: {free:?}");
    }

    /// v2.0.1, the owner's feeds: the month view leaves out what this desktop
    /// hides of a calendar, and a calendar that is switched off.
    #[test]
    fn the_month_view_leaves_out_hidden_feed_events() {
        use crate::subscriptions::{FeedFilters, Overlay, OverlayEvent, Subscription};
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let event = |subscription: u64, summary: &str| OverlayEvent {
            subscription,
            day,
            start: 540,
            end: 555,
            all_day: false,
            free: false,
            summary: summary.to_string(),
            location: String::new(),
            description: String::new(),
        };
        let overlay = Overlay::sealed(vec![event(1, "Daily stand-up"), event(1, "Review"), event(2, "Off feed")], Vec::new());
        let feed = |id: u64, enabled: bool| Subscription { id, name: format!("f{id}"), url: format!("https://example.invalid/{id}"), color: [1, 2, 3, 255], enabled };
        let subscriptions = [feed(1, true), feed(2, false)];
        let names = |filters: &FeedFilters| -> Vec<String> {
            super::subscribed_previews(&overlay, &subscriptions, filters)[&day].iter().map(|p| p.name.clone()).collect()
        };
        assert_eq!(names(&FeedFilters::default()), vec!["◇ Daily stand-up".to_string(), "◇ Review".to_string()]);
        let mut filters = FeedFilters::default();
        filters.set_series(1, "Daily stand-up", true);
        assert_eq!(names(&filters), vec!["◇ Review".to_string()]);
    }

    /// v2.0.1: the backdrop keeps its shape: the middle of the picture, cut
    /// to the window's, and the whole picture when the shapes agree.
    #[test]
    fn the_backdrop_covers_the_window_without_stretching() {
        use egui::{pos2, vec2, Rect};
        let near = |a: Rect, b: Rect| (a.min - b.min).length() < 1e-5 && (a.max - b.max).length() < 1e-5;
        // A 3:2 photograph on a 16:9 window: the full width, a band cut from top and bottom.
        let uv = super::cover_uv(vec2(3000.0, 2000.0), vec2(1920.0, 1080.0));
        let h = 1.5 / (16.0 / 9.0);
        assert!(near(uv, Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))), "{uv:?}");
        // The same picture on a tall window: the full height, the sides cut.
        let uv = super::cover_uv(vec2(3000.0, 2000.0), vec2(800.0, 1000.0));
        let w = 0.8 / 1.5;
        assert!(near(uv, Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))), "{uv:?}");
        // Equal shapes, and a degenerate size: the whole picture.
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        assert!(near(super::cover_uv(vec2(3000.0, 2000.0), vec2(1500.0, 1000.0)), whole));
        assert!(near(super::cover_uv(vec2(0.0, 2000.0), vec2(1500.0, 1000.0)), whole));
        // The drawn part always has the window's shape.
        let uv = super::cover_uv(vec2(210.0, 125.0), vec2(2560.0, 1440.0));
        assert!(((uv.width() * 210.0) / (uv.height() * 125.0) - 2560.0 / 1440.0).abs() < 1e-4);
    }

    /// v2.0.1: the counter counts presented frames over the last second,
    /// holds its value over a sleep instead of averaging it in, and counts
    /// again once a quarter second of frames has come.
    #[test]
    fn the_frame_counter_counts_presents_and_holds_over_a_sleep() {
        let mut counter = super::FrameCounter::default();
        let t0 = std::time::Instant::now();
        let at = |ms: u64| t0 + std::time::Duration::from_millis(ms);
        assert_eq!(counter.text(), "FPS: ...");
        for n in 0..=240 {
            counter.presented(at(n * 5)); // 200 a second for 1.2 s
        }
        assert_eq!(counter.text(), "FPS: 200");
        // Ten seconds asleep, then a frame: the old counter read about 0.1 here.
        counter.presented(at(1200 + 10_000));
        assert_eq!(counter.text(), "FPS: 200", "the last value is held");
        for n in 1..=60 {
            counter.presented(at(11_200 + n * 10)); // 100 a second
        }
        assert_eq!(counter.text(), "FPS: 100");
        // The idle lock: the last frame before the sleep says so, and the first
        // frames after it do too, until a quarter second of them has come.
        counter.idle();
        assert_eq!(counter.text(), "FPS: idle");
        counter.presented(at(30_000));
        counter.presented(at(30_010));
        assert_eq!(counter.text(), "FPS: idle");
        for n in 2..=40 {
            counter.presented(at(30_000 + n * 10));
        }
        assert_eq!(counter.text(), "FPS: 100");
    }

    /// v2.0.1: the default blur is a little, on a desktop screen: the default
    /// photograph across a 1920-pixel and a 3024-pixel (Retina) window blurs
    /// by under two and a half pixels there (the dial of 11 it had was four and
    /// seven, which the owner found far too much).
    #[test]
    fn the_default_blur_is_gentle_on_a_desktop_screen() {
        let default = crate::initialization::BACKGROUND_BLUR_DEFAULT;
        for window in [1920.0_f32, 3024.0] {
            let on_screen = super::blur_sigma(3000, default) * window / 3000.0;
            assert!(on_screen > 0.5 && on_screen < 2.5, "{on_screen} pixels on a {window}-pixel window");
        }
        assert_eq!(super::blur_sigma(3000, 100), super::blur_sigma(3000, 250), "the dial ends at 100");
    }

    /// v2.0.1: the picture list read again keeps the chosen picture chosen
    /// where it still is, and falls back to the first.
    #[test]
    fn a_new_picture_list_keeps_the_chosen_one() {
        let v = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(super::reselect(&v(&["b.jpg", "c.jpg"]), 1, &v(&["a.png", "b.jpg", "c.jpg"])), 2);
        assert_eq!(super::reselect(&v(&["b.jpg", "c.jpg"]), 1, &v(&["a.png", "b.jpg"])), 0);
        assert_eq!(super::reselect(&v(&[]), 0, &v(&["a.png"])), 0);
    }

    /// v2.0.1: the embedded default picture is the photograph, whole: what a
    /// fresh desktop seeds its images folder with and falls back to.
    #[test]
    fn the_embedded_default_background_is_the_photograph() {
        let picture = image::load_from_memory(super::DEFAULT_BACKGROUND_JPEG).expect("decodes");
        assert_eq!((picture.width(), picture.height()), (3000, 2000));
        assert!(super::DEFAULT_BACKGROUND_NAME.ends_with(".jpg"));
    }

    /// Cutover finding 4: every character beyond ASCII that the desktop's own
    /// text holds (its literals, outside the tests) is in every font family the
    /// UI draws with, own font or fallback; the feeds' ◇ was in none of the
    /// month view's and drew as "?".
    #[test]
    fn every_ui_glyph_is_in_the_fonts() {
        let sources = [
            include_str!("archive.rs"), include_str!("board.rs"), include_str!("calendarwidgets.rs"),
            include_str!("color.rs"), include_str!("deck.rs"), include_str!("deck_sync.rs"),
            include_str!("import_check.rs"), include_str!("initialization.rs"), include_str!("paths.rs"),
            include_str!("planner.rs"), include_str!("resume_watch.rs"), include_str!("secret_field.rs"),
            include_str!("sheet_print.rs"), include_str!("subscriptions.rs"), include_str!("tasks.rs"),
            include_str!("ui.rs"), include_str!("utilities.rs"), include_str!("weather.rs"),
            include_str!("daydock.rs"), include_str!("ui/trial.rs"), include_str!("ui/console.rs"),
            include_str!("ui/console/hands.rs"), include_str!("ui/console/lights.rs"), include_str!("ui/console/typing.rs"), include_str!("console/line.rs"),
            include_str!("console/desk.rs"), include_str!("console/offer.rs"), include_str!("console/write.rs"), include_str!("plan/typed.rs"),
            include_str!("plan.rs"), include_str!("console.rs"), include_str!("console/gather.rs"),
            include_str!("skin/console.rs"), include_str!("skin/console/board.rs"), include_str!("skin/console/side.rs"),
        ];
        let mut glyphs: Vec<char> = sources.iter().flat_map(|s| literal_text(s).chars().collect::<Vec<_>>()).filter(|c| !c.is_ascii()).collect();
        glyphs.sort_unstable();
        glyphs.dedup();
        assert!(glyphs.contains(&'◇') && glyphs.contains(&'…'), "the scan finds the UI's own glyphs: {glyphs:?}");
        use crate::initialization::TrialFont;
        // Every face being tried too (v2.0.1, §14.8): a family is checked as each choice builds it.
        for trial in TrialFont::ALL {
            let fonts = super::font_definitions(trial, crate::initialization::TrialText::Light);
            // The reader against a known font: DejaVu Sans has ◇ and ä, and no U+0378 (unassigned).
            let dejavu = &fonts.font_data["dejavu"].font;
            assert!(font_maps(dejavu, '◇') && font_maps(dejavu, 'ä') && font_maps(dejavu, 'A') && !font_maps(dejavu, '\u{378}'));
            let mut missing = Vec::new();
            for (family, names) in &fonts.families {
                let lacking: String = glyphs.iter().filter(|c| !names.iter().any(|n| font_maps(&fonts.font_data[n].font, **c))).collect();
                if !lacking.is_empty() {
                    missing.push(format!("{family:?}: {lacking}"));
                }
            }
            assert!(missing.is_empty(), "{trial:?}: glyphs no font of the family has: {missing:?}");
        }
    }

    /// r-5: the sheet's text items at the window's smallest size (200 by
    /// 200 points, `initialization.rs`): both captions, and the address on
    /// one line inside the window.
    #[test]
    fn the_pairing_sheet_labels_both_and_keeps_the_address_on_one_line() {
        let address = "relay.example.org/ABCD-EFGH-JKMN-PQRS-TVWX-YZ01-2345-6789-AB";
        let code = "ABCD-EFGH-JKMN-PQRS-TV";
        for side in [200.0_f32, 1200.0] {
            let ctx = egui::Context::default();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(side, 200.0))), ..Default::default() };
            let mut texts = Vec::new();
            for _ in 0..2 {
                let out = ctx.run_ui(input.clone(), |ui| {
                    ui.vertical_centered(|ui| super::pairing_codes(ui, address, code, &egui::FontFamily::Monospace));
                });
                texts = out
                    .shapes
                    .iter()
                    .filter_map(|c| match &c.shape {
                        egui::Shape::Text(t) => Some((t.galley.text().to_string(), t.galley.rows.len(), t.visual_bounding_rect())),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
            }
            let find = |s: &str| texts.iter().find(|t| t.0 == s).unwrap_or_else(|| panic!("{s:?} drawn at {side}: {texts:?}"));
            find("Address");
            find("Code");
            let (_, rows, rect) = find(address);
            assert_eq!(*rows, 1, "the address on one line at {side}");
            assert!(rect.left() >= -0.5 && rect.right() <= side + 0.5, "the address inside the window at {side}: {rect:?}");
            let (_, rows, _) = find(code);
            assert_eq!(*rows, 1);
            let (_, _, a) = find("Address");
            let (_, _, c) = find("Code");
            assert!(c.top() - a.bottom() > 28.0, "clear space between the two");
        }
    }

    /// r-8: the block's name field is never inverted: 26 points high on a
    /// short block's own row and on a tall block's second line, and never
    /// thinner than a line in between.
    #[test]
    fn the_block_name_field_is_never_inverted() {
        use egui::{Rect, pos2};
        let block = |h: f32| Rect::from_min_max(pos2(100.0, 300.0), pos2(260.0, 300.0 + h));
        for h in [6.0, 12.0, 20.0, 24.0, 30.0, super::PLANNER_TWO_LINE_BLOCK] {
            let f = super::planner_block_name_field(block(h));
            assert_eq!(f.height(), 26.0, "a {h}-point block");
            assert!((f.center().y - block(h).center().y).abs() < 0.01, "centred on the block");
            assert!(f.width() > 100.0);
        }
        let tall = super::planner_block_name_field(block(80.0));
        assert_eq!(tall.height(), 26.0);
        assert_eq!(tall.top(), 320.0, "on the second line, under the times");
        for h in (1..200).map(|h| h as f32) {
            let f = super::planner_block_name_field(block(h));
            assert!(f.height() >= 20.0 && f.width() > 0.0, "a {h}-point block: {f:?}");
        }
        // A column too narrow for the text still gets a usable field.
        let narrow = super::planner_block_name_field(Rect::from_min_max(pos2(0.0, 0.0), pos2(12.0, 15.0)));
        assert!(narrow.width() >= 60.0 && narrow.height() == 26.0);
    }

    fn scheme(alpha: [u8; 6]) -> [Color32; 6] {
        std::array::from_fn(|i| Color32::from_rgba_unmultiplied(10 * i as u8, 20, 30, alpha[i]))
    }
    fn subscribed(color: [u8; 4]) -> PreviewItem {
        PreviewItem { name: "Lecture".into(), time: "10:15".into(), color_id: 0, subscribed: Some(color) }
    }

    #[test]
    fn a_subscribed_event_keeps_its_hue_and_takes_the_schemes_weight() {
        // Its colour is authored opaque, because the swatch in the settings
        // sheet has to be. Painted as stored it was a solid block among washes
        // the scheme deliberately keeps at a third of that.
        let palette = scheme([74, 88, 104, 120, 136, 104]);
        let drawn = preview_color(&palette, &subscribed([90, 140, 200, 255]));
        assert_eq!(drawn.a(), 104, "the weight is the scheme's, from the events slot");
        let bare = Color32::from_rgba_unmultiplied(90, 140, 200, 104);
        assert_eq!(drawn, bare, "the hue is still the calendar's own");
    }

    #[test]
    fn an_untinted_scheme_leaves_a_subscribed_event_untinted_too() {
        // COLORSCHEME ZERO is six transparent entries so the photo shows
        // through. A subscribed event has no more right to sit on top of it
        // than the board's own things do.
        let palette = scheme([0; 6]);
        assert_eq!(preview_color(&palette, &subscribed([90, 140, 200, 255])).a(), 0);
    }

    #[test]
    fn the_boards_own_items_still_come_straight_off_the_palette() {
        let palette = scheme([74, 88, 104, 120, 136, 104]);
        let own = PreviewItem { name: "Essay".into(), time: String::new(), color_id: 3, subscribed: None };
        assert_eq!(preview_color(&palette, &own), palette[3]);
        // And an out-of-range slot is clamped rather than panicking.
        let odd = PreviewItem { name: "?".into(), time: String::new(), color_id: 99, subscribed: None };
        assert_eq!(preview_color(&palette, &odd), palette[5]);
    }

    /// The whole point of the snap: whatever comes back must land on a whole
    /// number of pixels at the scale it was snapped for.
    fn assert_whole_pixels(points: f32, ppp: f32) {
        let px = snap_font_points(points, ppp) * ppp;
        assert!(
            (px - px.round()).abs() < 0.01,
            "{points}pt at ppp {ppp} gave {px}px, which is not a whole pixel"
        );
    }

    #[test]
    fn snaps_to_whole_pixels_at_any_scale() {
        for ppp in [1.0, 1.25, 1.5, 1.5625, 1.75, 2.0] {
            for points in [8.0, 11.0, 12.0, 14.0, 18.0, 22.0, 30.0] {
                assert_whole_pixels(points, ppp);
            }
        }
    }

    #[test]
    fn prefers_the_16px_grid_when_it_is_close() {
        // 11pt at 1.5625 is 17.19px — within tolerance of 16, the size Fixedsys
        // is actually drawn at, so it takes it.
        let px = snap_font_points(11.0, 1.5625) * 1.5625;
        assert!((px - FIXEDSYS_GRID_PX).abs() < 0.01, "got {px}px");

        // 30pt at 1x is 30px, near enough to 32 to be worth taking.
        assert!((snap_font_points(30.0, 1.0) - 32.0).abs() < 0.01);
    }

    #[test]
    fn leaves_sizes_alone_when_the_grid_is_far_away() {
        // 18pt at 1.5625 is 28.12px; the nearest grid multiple is 32, a 14%
        // jump — too big a change to make for sharpness, so it settles for the
        // nearest whole pixel instead.
        let px = snap_font_points(18.0, 1.5625) * 1.5625;
        assert!((px - 28.0).abs() < 0.01, "got {px}px");

        // At 1x the common sizes are already whole pixels and stay put.
        assert_eq!(snap_font_points(18.0, 1.0), 18.0);
        assert_eq!(snap_font_points(11.0, 1.0), 11.0);
    }

    #[test]
    fn degenerate_inputs_are_returned_unchanged() {
        assert_eq!(snap_font_points(12.0, 0.0), 12.0);
        assert_eq!(snap_font_points(0.0, 2.0), 0.0);
    }

    /// The numbers of the card animation (the deck's rows growing and filling
    /// in as they scroll into view) as the owner tuned them by hand on the PC,
    /// v2.0.0's: "I spent a literal week on just the animation of the cards on
    /// the deck. Don't change any magic values, nor do anything that could
    /// negatively affect the animations on windows" (v2.0.1). Every number of
    /// the code between each `card animation: begin` mark of this file and the
    /// `end` mark after it, in order, each beside its line. Change one here
    /// only on the owner's word. Later in v2.0.1 the owner let the skins draw
    /// the cells: "you can stop treating the animation as a holy grail. If a
    /// skin messes up the rectangles then I simply won't use it". The frames'
    /// corner, colours and edge went to `skin::cell_shapes` (§14.16); the
    /// motion's numbers stay here, so that none changes by accident. The
    /// cells' size and gaps went to the skin with LEADLIGHT (§14.18): the
    /// glass's are v2.0.0's 160 by 215, 14 and 10, held by
    /// `skin::tests::the_glass_keeps_the_owners_grid`.
    const CARD_ANIMATION_NUMBERS: &[&str] = &[
        "0.0", // last_anim_time: 0.0,
        "0.0", // smoothed_scroll_velocity: 0.0,
        "0.12", // scroll_velocity_smoothing_tau: 0.12,
        "1.0", // animation_intensity: 1.0,
        "0.0", // smoothed_animation_intensity: 0.0,
        "0.0", // last_raw_scroll: 0.0,
        "0.0", // self.row_anim.resize(self.calendar_weeks_to_show, 0.0);
        "0.0", "1.0", // let t = x.clamp(0.0, 1.0);
        "1.0", "1.0", "5", // 1.0 - (1.0 - t).powi(5)
        "0.0", "1.0", // let t = x.clamp(0.0, 1.0);
        "1.0", "1.0", "2", // 1.0 - (1.0 - t).powi(2)
        "0.0", // if dt <= 0.0 { return prev; }
        "1.0", // let alpha = 1.0 - (-dt / tau).exp();
        "100.0", // let v_scale = 100.0; // px/s where intensity is near midpoint
        "0.0", "4.0", // let t = (v / v_scale).clamp(0.0, 4.0); // normalized (0..4)
        "0.1_f32", // let min_i = 0.1_f32;
        "2.5_f32", // let max_i = 2.5_f32;
        "1.5", "1.0", // let t1 = (t / 1.5).min(1.0); // compress into 0..1 for smoothstep
        "3.0", "2.0", // let s = t1 * t1 * (3.0 - 2.0 * t1);
        "0.0", // if dt <= 0.0 { return prev; }
        "0.0", // if rate_per_s <= 0.0 { return target; }
        "12.0_f32", // let base_inner_margin = 12.0_f32;
        "22.0_f32", // let max_inner_margin = 22.0_f32;
        "4.0_f32", // let main_animation_decay_speed = 4.0_f32; //3.0
        "7", // let cols_per_row: usize = 7;
        "1e-8", "0.1", // let dt = (now - self.last_anim_time).clamp(1e-8, 0.1) as f32;
        "1", // let total_width = (cols_per_row as f32 * cell_size.x) + ((cols_per_row - 1) as f32 * spacing_x as f32);
        "7.5", // let daybox_width = ((total_width) / 7.5).round();
        "5.0", // ui.add_space(5.0);
        "1.0", "2.0", // .wheel_scroll_multiplier(Vec2::new(1.0, 2.0))
        "20.0", // ui.set_min_width(total_width + 20.0);
        "0.0", // let raw_velocity = if dt > 0.0 {
        "0.0", // 0.0
        "8.0", // let intensity_rate = 8.0;
        "1", // let end_row_f = ((clip.max.y - top_y) / row_height).ceil() as isize - 1;
        "0", "1", // let start_row = start_row_f.clamp(0, (rows_total as isize) - 1) as usize;
        "0", "1", // let end_row = end_row_f.clamp(0, (rows_total as isize) - 1) as usize;
        "1", // let visible_lo = start_row.saturating_sub(1);
        "1", "1", // let visible_hi = (end_row + 1).min(rows_total - 1);
        "1e-10", // let eps = 1e-10;
        "0", // for row in 0..rows_total {
        "1.0", // if (self.row_anim[row] - 1.0).abs() < eps {
        "1.0", // self.row_anim[row] = 1.0;
        "0.05", "1.0", // let delay = (row as f32 * 0.05).min(1.0);
        "0.85", "0.3", "1.0", "-1.0", "1.0", // let speed_mult = 0.85 + 0.3 * (smoothed_intensity - 1.0).clamp(-1.0, 1.0);
        "1.0", "0.25", // let show_rate = base_rate * (1.0 - 0.25 * delay) * speed_mult;
        "1.0", "0.0", "1.0", // self.row_anim[row] = exp_decay(self.row_anim[row], 1.0, show_rate, dt).clamp(0.0, 1.0);
        "0.0", // self.row_anim[row] = 0.0;
        "0.6", // let decay_rate = base_rate * 0.6;
        "0.0", "0.0", "1.0", // self.row_anim[row] = exp_decay(self.row_anim[row], 0.0, decay_rate, dt).clamp(0.0, 1.0);
        "0", // if start_row > 0 {
        "0.0", "1.0", // let t_avg: f32 = ease_out_quintic(self.row_anim[row].clamp(0.0, 1.0));
        "0.8", // let scale_min = 0.8;
        "1e-10", // let eps = 1e-10;
        "1.0", // } else if (1.0 - t_avg) < eps {
        "1.0", // 1.0
        "1.0", // scale_min + (1.0 - scale_min) * t_avg
        "0.5", // (row_rect.size() - scaled_size).max(Vec2::ZERO) * 0.5
        "0", // for col in 0..cols_per_row {
        "0.0", "1.0", // let animation_level = self.row_anim[row].clamp(0.0, 1.0);
        "5f32", // let minimum_fill = 5f32;
        "60f32", // let normal_fill = 60f32;
        "1e-11", // let eps = 1e-11;
        "1.0", // let inner_margin_f = if (t - 1.0).abs() < eps {
        "1.0", // base_inner_margin + (1.0 - t) * (max_inner_margin - base_inner_margin)
    ];

    /// The card animation's code, comments and spacing aside: FNV-1a over the
    /// marked regions (`card_animation_code`). Worked out from v2.0.0's
    /// source, where the same code has no marks (0xe70d_4f4d_c7fb_7a7c), then
    /// again when the cells' frames went to the skin on the owner's word,
    /// when the skin was told which cell is today's (BEVEL DELUXE's rim), and
    /// when the cells' size and gaps became the skin's (LEADLIGHT, §14.18).
    const CARD_ANIMATION_CODE_FNV: u64 = 0x7f9e_cb6e_4a6e_ef6c;

    /// The text of each region between the card animation's marks, in order,
    /// one line at a time: this file without its tests, line ends as on Linux.
    fn card_animation_lines(source: &str) -> Vec<String> {
        let source = source.replace("\r\n", "\n");
        let source = source.split("\n#[cfg(test)]\nmod tests").next().unwrap_or(&source).to_string();
        let (begin, end) = ("// card animation: begin", "// card animation: end");
        let mut lines = Vec::new();
        let mut rest = source.as_str();
        while let Some(at) = rest.find(begin) {
            let region = &rest[at..];
            let stop = region.find(end).expect("each card animation begin mark has an end mark after it");
            lines.extend(region[..stop].lines().map(str::to_string));
            rest = &region[stop..];
        }
        lines
    }

    /// The number literals of a line of code, comments and strings left out;
    /// a minus is kept when it is the number's own (`clamp(-1.0, 1.0)`).
    fn numbers_in(line: &str) -> Vec<String> {
        let code = line.split("//").next().unwrap_or("");
        let b = code.as_bytes();
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let (mut i, mut out) = (0, Vec::new());
        while i < b.len() {
            if b[i] == b'"' {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
                continue;
            }
            if !b[i].is_ascii_digit() || (i > 0 && word(b[i - 1])) {
                i += 1;
                continue;
            }
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                    i += 1;
                }
            }
            if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
                let mut j = i + 1;
                if j < b.len() && (b[j] == b'-' || b[j] == b'+') {
                    j += 1;
                }
                if j < b.len() && b[j].is_ascii_digit() {
                    i = j;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            while i < b.len() && word(b[i]) {
                i += 1;
            }
            let before = code[..start].trim_end();
            let negative = before.ends_with('-') && {
                let ahead = before[..before.len() - 1].trim_end();
                ahead.is_empty() || ahead.ends_with(['(', '[', ',', '=', '*', '/', '+', '<', '>', '{'])
            };
            out.push(format!("{}{}", if negative { "-" } else { "" }, &code[start..i]));
        }
        out
    }

    /// Each number of the card animation with the line it is on.
    fn card_animation_numbers(source: &str) -> Vec<(String, String)> {
        card_animation_lines(source)
            .iter()
            .flat_map(|line| numbers_in(line).into_iter().map(move |n| (n, line.trim().to_string())))
            .collect()
    }

    /// The card animation's code with comments left out and runs of spacing
    /// made one space, so only a change to the code itself shows.
    fn card_animation_code(source: &str) -> String {
        card_animation_lines(source)
            .iter()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn fnv1a(text: &str) -> u64 {
        text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    }

    /// v2.0.1, the owner: "make a unit test that checks if the values have
    /// been changed". Every number of the card animation is v2.0.0's.
    #[test]
    fn the_card_animation_keeps_the_owners_numbers() {
        let found = card_animation_numbers(include_str!("ui.rs"));
        let numbers: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
        if numbers != CARD_ANIMATION_NUMBERS {
            let at = numbers
                .iter()
                .zip(CARD_ANIMATION_NUMBERS)
                .position(|(now, was)| now != was)
                .unwrap_or(numbers.len().min(CARD_ANIMATION_NUMBERS.len()));
            panic!(
                "the card animation's number {at} is {:?} on `{}`, where the owner's is {:?} \
                 ({} numbers now, {} pinned). The owner tuned these by hand on the PC and \
                 said not to change them: put the code back, or change CARD_ANIMATION_NUMBERS \
                 only on the owner's word.",
                numbers.get(at),
                found.get(at).map_or("(past the last one)", |(_, line)| line.as_str()),
                CARD_ANIMATION_NUMBERS.get(at),
                numbers.len(),
                CARD_ANIMATION_NUMBERS.len(),
            );
        }
    }

    /// The owner also said: "nor do anything that could negatively affect the
    /// animations on windows". The code around the numbers is v2.0.0's too.
    #[test]
    fn the_card_animation_keeps_the_owners_code() {
        let code = card_animation_code(include_str!("ui.rs"));
        assert_eq!(
            fnv1a(&code),
            CARD_ANIMATION_CODE_FNV,
            "the card animation's code changed (its comments and spacing aside). The owner \
             tuned it by hand on the PC: put it back as v2.0.0 has it, or change \
             CARD_ANIMATION_CODE_FNV only on the owner's word. The code now:\n{code}"
        );
    }

    /// The pins themselves: a number changed, a sign dropped, a line taken out
    /// or a formula changed in the animation, each is seen.
    #[test]
    fn the_card_animation_pins_see_a_change() {
        let source = include_str!("ui.rs").replace("\r\n", "\n");
        let numbers = |s: &str| card_animation_numbers(s).into_iter().map(|(n, _)| n).collect::<Vec<_>>();
        let code = |s: &str| fnv1a(&card_animation_code(s));
        for (was, now) in [
            ("let main_animation_decay_speed = 4.0_f32;", "let main_animation_decay_speed = 3.0_f32;"),
            ("(smoothed_intensity - 1.0).clamp(-1.0, 1.0)", "(smoothed_intensity - 1.0).clamp(1.0, 1.0)"),
            ("let visible_lo = start_row.saturating_sub(1);", "let visible_lo = start_row;"),
            ("scroll_velocity_smoothing_tau: 0.12,", "scroll_velocity_smoothing_tau: 0.2,"),
        ] {
            let changed = source.replacen(was, now, 1);
            assert_ne!(changed, source, "{was} is in the animation");
            assert_ne!(numbers(&changed), numbers(&source), "{was} → {now}");
            assert_ne!(code(&changed), code(&source), "{was} → {now}");
        }
        let formula = source.replacen("target + (prev - target) * factor", "prev + (target - prev) * factor", 1);
        assert_ne!(formula, source);
        assert_eq!(numbers(&formula), numbers(&source), "no number changed");
        assert_ne!(code(&formula), code(&source), "but the code did");
        let comment = source.replacen("let main_animation_decay_speed = 4.0_f32; //3.0", "let main_animation_decay_speed = 4.0_f32; // was 3.0", 1);
        assert_ne!(comment, source);
        assert_eq!(code(&comment), code(&source), "a comment is not the code");
        assert_eq!(numbers(&comment), numbers(&source));
    }

    /// v2.0.1: a cell scrolled half under the top bar takes the pointer only
    /// where it shows. The owner: "when I am scrolled down pressing the
    /// settings button many times can cause the planner to open".
    #[test]
    fn a_calendar_cell_takes_the_pointer_only_where_it_shows() {
        use egui::{pos2, vec2, Rect};
        let clip = Rect::from_min_max(pos2(0.0, 100.0), pos2(1200.0, 900.0));
        let cell = Rect::from_min_size(pos2(10.0, 40.0), vec2(160.0, 215.0));
        let settings = pos2(60.0, 70.0);
        assert!(cell.contains(settings), "the whole cell, the hit area before, reached the button");
        let shown = super::shown_part(cell, clip).expect("its lower part shows");
        assert!(!shown.contains(settings));
        assert!(shown.contains(pos2(60.0, 200.0)));
        let gone = Rect::from_min_size(pos2(10.0, -300.0), vec2(160.0, 215.0));
        assert_eq!(super::shown_part(gone, clip), None, "scrolled out of view");
    }

    /// v2.0.1: a planner block too short for two lines shows its name first
    /// and its times only where both fit; a 15-minute block's name is set in
    /// a row that fits it, and a long name is cut with "…" inside its row.
    #[test]
    fn a_short_planner_block_shows_its_name_first() {
        use super::{one_row_label, one_row_name_size, OneRowLabel, PLANNER_FINE_SIZE, PLANNER_HOUR_HEIGHT, PLANNER_META_SIZE};
        assert_eq!(one_row_label(300.0, 90.0, 120.0), OneRowLabel { name_width: 90.0, times: true }, "room for both");
        assert_eq!(one_row_label(150.0, 90.0, 120.0), OneRowLabel { name_width: 90.0, times: false }, "room for the name alone");
        assert_eq!(one_row_label(60.0, 90.0, 120.0), OneRowLabel { name_width: 60.0, times: false }, "not even for the name");
        // A 15-minute block is 11 points between its margins
        // (`planner_entry_rect`); a 30-minute one, 22.
        let quarter = PLANNER_HOUR_HEIGHT / 4.0 - 1.0;
        assert_eq!(one_row_name_size(quarter), PLANNER_FINE_SIZE);
        assert_eq!(one_row_name_size(PLANNER_HOUR_HEIGHT / 2.0 - 2.0), PLANNER_META_SIZE);
        // Measured with the app's own fonts.
        let ctx = egui::Context::default();
        ctx.set_fonts(super::font_definitions(crate::initialization::TrialFont::Current, crate::initialization::TrialText::Light));
        let mut measured = None;
        for _ in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                let painter = ui.painter();
                let row = painter.layout_no_wrap("Dentist".into(), egui::FontId::monospace(PLANNER_FINE_SIZE), egui::Color32::WHITE);
                let mut job = egui::text::LayoutJob::single_section(
                    "Quarterly financial review with the board".into(),
                    egui::TextFormat::simple(egui::FontId::monospace(PLANNER_META_SIZE), egui::Color32::WHITE),
                );
                job.wrap = egui::text::TextWrapping { max_width: 120.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                let cut = painter.layout_job(job);
                let last = cut.rows.first().and_then(|r| r.glyphs.last()).map(|g| g.chr);
                measured = Some((row.size().y, cut.rows.len(), cut.size().x, last));
            });
        }
        let (row_height, rows, cut_width, last) = measured.expect("measured");
        assert!(row_height <= quarter + 2.0, "a fine row is {row_height} points, the block {quarter}");
        assert_eq!(rows, 1);
        assert!(cut_width <= 120.0, "the cut name is {cut_width} points wide");
        assert_eq!(last, Some('…'));
    }

    /// v2.0.1: the automatic fit stops at the design size however wide the
    /// window, as before; only a scale set on the slider goes past it.
    #[test]
    fn the_automatic_scale_stops_at_the_design_size() {
        assert_eq!(super::fitted_ui_scale(1.4, 1.0), 1.0, "a 2560-pixel window at 100%");
        assert_eq!(super::fitted_ui_scale(0.9, 1.0), 0.75, "rounded down to a quarter step");
        assert_eq!(super::fitted_ui_scale(0.1, 1.0), crate::initialization::UI_SCALE_MIN as f32 / 100.0);
    }
}

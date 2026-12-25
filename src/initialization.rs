#[cfg(feature = "desk")]
use egui::Context;
#[cfg(feature = "desk")]
use egui_wgpu::wgpu::{StoreOp};
#[cfg(feature = "desk")]
use egui_wgpu::{wgpu, Renderer, RendererOptions, ScreenDescriptor};
#[cfg(feature = "desk")]
use egui_winit::{ActionRequested, State};
use serde::{Deserialize, Serialize};
#[cfg(feature = "desk")]
use crate::ui::TaskApp;
#[cfg(feature = "desk")]
use wgpu::{Color, ExperimentalFeatures, LoadOp};
#[cfg(feature = "desk")]
use winit::event::{MouseScrollDelta, StartCause, TouchPhase, WindowEvent};
#[cfg(feature = "desk")]
use winit::event_loop::ControlFlow;
// The taskbar-icon extension trait only exists on Windows; see `window_attributes`.
#[cfg(windows)]
#[cfg(feature = "desk")]
use winit::platform::windows::WindowAttributesExtWindows;
#[cfg(feature = "desk")]
use winit::window::{Window, WindowId};
#[cfg(feature = "desk")]
use egui_wgpu::wgpu::CurrentSurfaceTexture;
use std::collections::HashMap;
use std::fs;
#[cfg(feature = "desk")]
use std::time;
use std::path::Path;
#[cfg(feature = "desk")]
use std::sync::Arc;
#[cfg(feature = "desk")]
use std::time::Instant;
#[cfg(feature = "desk")]
use winit::application::ApplicationHandler;
#[cfg(feature = "desk")]
use winit::dpi::{LogicalSize, PhysicalPosition};
#[cfg(feature = "desk")]
use winit::event_loop::ActiveEventLoop;
use toml::Value;

/// Reads a TOML config file and extracts all valid values, including arrays.
/// If parsing fails, falls back to line-by-line extraction.
fn read_config(path: &Path) -> HashMap<String, String> {
    let contents = match fs::read_to_string(path) {
        Ok(thing) => thing,
        Err(_) => {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::File::create(path);
            " ".to_string()
        },
    };
    parse_config_text(&contents)
}

/// The settings file's text as key → value, whether or not it is valid TOML.
fn parse_config_text(contents: &str) -> HashMap<String, String> {
    let mut config = HashMap::new();

    // Try parsing with the TOML crate first
    match contents.parse::<Value>() {
        Ok(toml_value) => {
            fn extract_values(value: &Value, prefix: &str, config: &mut HashMap<String, String>) {
                match value {
                    Value::Table(table) => {
                        for (k, v) in table {
                            let new_prefix = if prefix.is_empty() { k.clone() } else { format!("{}.{}", prefix, k) };
                            extract_values(v, &new_prefix, config);
                        }
                    }
                    Value::Array(arr) => {
                        let mut items = vec![];
                        for item in arr {
                            match item {
                                Value::String(s) => items.push(format!("\"{}\"", s)),
                                Value::Integer(i) => items.push(i.to_string()),
                                Value::Float(f) => items.push(f.to_string()),
                                Value::Boolean(b) => items.push(b.to_string()),
                                _ => {}
                            }
                        }
                        config.insert(prefix.to_string(), format!("[{}]", items.join(", ")));
                    }
                    Value::String(s) => { config.insert(prefix.to_string(), s.clone()); }
                    Value::Integer(i) => { config.insert(prefix.to_string(), i.to_string()); }
                    Value::Float(f) => { config.insert(prefix.to_string(), f.to_string()); }
                    Value::Boolean(b) => { config.insert(prefix.to_string(), b.to_string()); }
                    _ => {} // ignore datetime for simplicity
                }
            }

            extract_values(&toml_value, "", &mut config);
        }
        Err(_) => {
            // Fallback: line-by-line extraction
            for line in contents.lines() {
                let line = line.split('#').next().unwrap().trim(); // remove comments
                if let Some(pos) = line.find('=') {
                    let key = line[..pos].trim();
                    let value = line[pos + 1..].trim();

                    let parsed_value = if let Ok(i) = value.parse::<i64>() {
                        i.to_string()
                    } else if let Ok(f) = value.parse::<f64>() {
                        f.to_string()
                    } else if let Ok(b) = value.parse::<bool>() {
                        b.to_string()
                    } else if value.starts_with('"') && value.ends_with('"') && value.len() > 1 {
                        value[1..value.len() - 1].to_string()
                    } else if value.starts_with('[') && value.ends_with(']') {
                        value.to_string() // crude fallback: keep array as-is
                    } else if value.len() > 1
                        && ((value.starts_with('"') && value.ends_with('"'))
                            || (value.starts_with('\'') && value.ends_with('\'')))
                    {
                        // A lone quote — the unclosed string that broke the
                        // TOML and brought the file here — is one character
                        // that both starts and ends the value; it is skipped
                        // below rather than sliced as `1..0`.
                        value[1..value.len() - 1].to_string()
                    } else {
                        continue; // skip invalid
                    };

                    config.insert(key.to_string(), parsed_value);
                }
            }
        }
    }

    config
}

/// Parse a boolean config value. Accepts the canonical `true`/`false` written by
/// the config writer plus a few common variants (case-insensitive, surrounding
/// whitespace ignored); anything unrecognised defaults to `false`. The old
/// `contains("t")` heuristic treated e.g. `"east"` or `"set"` as `true`.
fn parse_config_bool(text: &str) -> bool {
    matches!(text.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
}

/// Allowed range for `calendar_weeks_to_show`. Shared by the startup loader and
/// the live setter (`TaskApp::set_calendar_weeks`) so both clamp identically.
/// The upper bound is ~10 years: enough for any realistic planning horizon while
/// keeping the calendar model rebuild (and `row_anim`) bounded.
pub const CALENDAR_WEEKS_MIN: usize = 6;
pub const CALENDAR_WEEKS_MAX: usize = 520;

/// Width, in egui points, that the three-column layout needs to show all of
/// itself: the 300pt task list, the 7×160pt calendar grid with its 14pt gutters,
/// and the weather/notepad column. `TaskApp::apply_ui_scale` keeps the window at
/// least this wide in points by scaling the UI down when it isn't.
pub const DESIGN_WIDTH_POINTS: f32 = 1920.0;

/// `ui_scale_percent = 0` means "fit the layout to the window automatically".
/// Any other value is an explicit scale the user picked.
pub const UI_SCALE_AUTO: u32 = 0;
/// Default blur: a fraction of the picture's width (`set_background`), gentle.
/// 3 is about one to two pixels on a desktop screen; the 11 it was, taken from
/// the phone's dial (a 720-pixel crop), was four to seven, which the owner
/// found far too much (v2.0.1).
pub const BACKGROUND_BLUR_DEFAULT: u32 = 3;
/// Default lightness ceiling, where text sits on the picture.
pub const BACKGROUND_LIGHT_DEFAULT: u32 = 39;
/// Bounds for an explicit `ui_scale_percent`, and for the automatic fit. The
/// lower bound keeps text legible in a small window. An explicit scale goes on
/// to twice the design: at 100% a 2560-pixel screen at 100% display scaling
/// left the weather well short of the window's edge (the owner, v2.0.1).
pub const UI_SCALE_MIN: u32 = 40;
pub const UI_SCALE_MAX: u32 = 200;
/// The automatic fit stops at the design size, as before v2.0.1: the layout is
/// tuned there, and a window that fits automatically looks as it did (the
/// owner: nothing that could change how the PC draws).
pub const UI_SCALE_FIT_MAX: u32 = 100;

/// Clamp a configured UI scale, preserving the `0` = automatic sentinel.
pub fn clamp_ui_scale_percent(percent: u32) -> u32 {
    if percent == UI_SCALE_AUTO {
        UI_SCALE_AUTO
    } else {
        percent.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
    }
}

/// The uncapped loop of `DOCUMENTATION.md` §14.1, chosen in Settings
/// (`frame_cap_mode = "uncapped"`).
pub const FRAME_CAP_UNCAPPED: u32 = 0;
/// The default (rehearsal r-7, the owner's decision): twice the refresh rate
/// of the display the window is on (`frame_cap_mode = "auto"`), see
/// [`auto_frame_cap`].
pub const FRAME_CAP_AUTO: u32 = u32::MAX;
/// The auto cap when the display does not say its refresh rate.
pub const FRAME_CAP_UNKNOWN_DISPLAY: u32 = 120;
/// Bounds for a cap that is set. The floor is where the row animations stop
/// reading as motion; the ceiling is past any display this runs on.
pub const FRAME_CAP_MIN: u32 = 15;
pub const FRAME_CAP_MAX: u32 = 360;
/// What the settings slider offers when the cap is first switched on.
pub const FRAME_CAP_DEFAULT: u32 = 60;

/// Clamp a configured frame cap, preserving the uncapped and auto sentinels.
pub fn clamp_frame_cap(fps: u32) -> u32 {
    if fps == FRAME_CAP_UNCAPPED || fps == FRAME_CAP_AUTO {
        fps
    } else {
        fps.clamp(FRAME_CAP_MIN, FRAME_CAP_MAX)
    }
}

/// The auto cap: twice the display's refresh rate (winit's
/// `refresh_rate_millihertz`), rounded, within `FRAME_CAP_MIN..=FRAME_CAP_MAX`;
/// [`FRAME_CAP_UNKNOWN_DISPLAY`] when the rate is unknown.
pub fn auto_frame_cap(refresh_millihertz: Option<u32>) -> u32 {
    match refresh_millihertz {
        Some(mhz) if mhz > 0 => (((mhz as u64 * 2 + 500) / 1000).min(u32::MAX as u64) as u32).clamp(FRAME_CAP_MIN, FRAME_CAP_MAX),
        _ => FRAME_CAP_UNKNOWN_DISPLAY,
    }
}

/// The cap the loop runs at: the setting, with auto resolved to `auto_fps`.
pub fn effective_frame_cap(setting: u32, auto_fps: u32) -> u32 {
    if setting == FRAME_CAP_AUTO { auto_fps } else { setting }
}

/// How frames reach the screen (v2.0.1; Settings → Window → Presentation,
/// `present_mode` in the file). The surface is configured again when it
/// changes, so it takes effect on the next frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Presentation {
    /// No waiting for the display: Mailbox where the driver offers it (at each
    /// refresh the newest finished frame, without tearing), else Immediate.
    /// The frame cap paces the loop. `"low_latency"` in the file.
    LowLatency,
    /// Every frame shown at a refresh (Fifo): an even beat, about one frame of
    /// delay; the display paces the loop. `"vsync"` in the file.
    Vsync,
}

/// The default: vsync on macOS, where Metal has no Mailbox and Immediate under
/// a timer's pacing put frames off the display's beat (the owner's jerky
/// scrolling there); low latency elsewhere, which the owner prefers.
pub const PRESENTATION_DEFAULT: Presentation = if cfg!(target_os = "macos") { Presentation::Vsync } else { Presentation::LowLatency };

/// The setting from the file's `present_mode`; missing or unknown is the
/// platform's default.
pub fn presentation_from(text: Option<&str>) -> Presentation {
    match text.map(str::trim) {
        Some("vsync") => Presentation::Vsync,
        Some("low_latency") => Presentation::LowLatency,
        _ => PRESENTATION_DEFAULT,
    }
}

/// The setting as the file spells it.
pub fn presentation_to_file(presentation: Presentation) -> &'static str {
    match presentation {
        Presentation::LowLatency => "low_latency",
        Presentation::Vsync => "vsync",
    }
}

/// The main screen's layout while the owner tries Michael's two concepts
/// (v2.0.1): today's, concept A or concept B. `trial_layout` in the file; F8
/// switches it, and so does Settings, Window (DOCUMENTATION.md §14.7). The
/// calendar's cells and their animation are the same in all three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrialLayout {
    /// Today's main screen. `"current"` in the file, and the default.
    Current,
    /// Compact task rows; the whole hovered day over the weather; "Next up".
    /// `"a"` in the file.
    A,
    /// Compact task rows; the next 24 hours of weather; the day list always
    /// in the right column, today at rest and the hovered day on hover.
    /// `"b"` in the file.
    B,
}

impl TrialLayout {
    /// The one F8 switches to: today's, A, B, then today's again.
    pub fn next(self) -> Self {
        match self {
            Self::Current => Self::A,
            Self::A => Self::B,
            Self::B => Self::Current,
        }
    }

    /// How Settings and the switch's note name it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Current => "Current",
            Self::A => "Concept A",
            Self::B => "Concept B",
        }
    }
}

/// The faces of the names and of the calendar cards' text while the owner
/// tries others (v2.0.1: "I don't like faculty glyphic", "I don't like space
/// mono in the cards, but it is actually quite decent as a time indicator").
/// `trial_font` in the file; F9 switches it, and so does Settings, Window
/// (DOCUMENTATION.md §14.8). Fixedsys (the menu, buttons, Settings, the note)
/// and Space Mono's times stay in all three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrialFont {
    /// Faculty Glyphic for names, Space Mono in the cards. `"current"`, the default.
    Current,
    /// Lexend. `"lexend"` in the file.
    Lexend,
    /// Atkinson Hyperlegible Next. `"atkinson"` in the file.
    Atkinson,
    /// Atkinson Hyperlegible Next for names, Lexend in the cards (the owner:
    /// "I kind of like atkinson on the tasks and lexend on the cards").
    /// `"mixed"` in the file.
    Mixed,
    /// Michael's shortlist (the owner: "we need to try out new fonts"), first
    /// to last: IBM Plex Sans, Condensed in the cards. `"plex"`.
    Plex,
    /// Barlow, Semi Condensed in the cards. `"barlow"`.
    Barlow,
    /// Space Grotesk, Space Mono's proportional sibling. `"space-grotesk"`.
    SpaceGrotesk,
    /// Mona Sans, SemiCondensed in the cards. `"mona"`.
    Mona,
    /// Fira Sans, Condensed in the cards. `"fira"`.
    Fira,
    /// B612, the cockpit-display face. `"b612"`.
    B612,
    /// The second batch, each a style of its own (the owner: "all of these
    /// fonts look extremely similar ... maybe we could try going with more
    /// options, more different options, different styles"): Zilla Slab, a
    /// slab serif. `"zilla-slab"`.
    ZillaSlab,
    /// PT Serif, a serif. `"pt-serif"`.
    PtSerif,
    /// Varela Round, rounded. `"varela-round"`.
    VarelaRound,
    /// Poppins, geometric. `"poppins"`.
    Poppins,
    /// Chakra Petch, squared techno. `"chakra-petch"`.
    ChakraPetch,
    /// JetBrains Mono, a monospace. `"jetbrains-mono"`.
    JetBrainsMono,
    /// VT323, an old terminal's. `"vt323"`.
    Vt323,
    /// Courier Prime, a typewriter's. `"courier-prime"`.
    CourierPrime,
    /// Patrick Hand, handwriting. `"patrick-hand"`.
    PatrickHand,
    /// Saira Condensed, condensed. `"saira-condensed"`.
    SairaCondensed,
}

impl TrialFont {
    /// Every choice, in F9's order.
    pub const ALL: [TrialFont; 20] = [
        Self::Current,
        Self::Lexend,
        Self::Atkinson,
        Self::Mixed,
        Self::Plex,
        Self::Barlow,
        Self::SpaceGrotesk,
        Self::Mona,
        Self::Fira,
        Self::B612,
        Self::ZillaSlab,
        Self::PtSerif,
        Self::VarelaRound,
        Self::Poppins,
        Self::ChakraPetch,
        Self::JetBrainsMono,
        Self::Vt323,
        Self::CourierPrime,
        Self::PatrickHand,
        Self::SairaCondensed,
    ];

    /// The one F9 switches to: the next of `ALL`, then today's again.
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    /// The one Shift+F9 switches to: the one before in `ALL`.
    pub fn prev(self) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0);
        Self::ALL[(at + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// Its style in a word or two, for Settings: the second batch is one face
    /// of each kind.
    pub fn style(self) -> &'static str {
        match self {
            Self::Current => "today's",
            Self::Mixed => "two faces",
            Self::ZillaSlab => "slab serif",
            Self::PtSerif => "serif",
            Self::VarelaRound => "rounded",
            Self::Poppins => "geometric",
            Self::ChakraPetch => "squared",
            Self::JetBrainsMono => "monospace",
            Self::Vt323 => "terminal",
            Self::CourierPrime => "typewriter",
            Self::PatrickHand => "handwritten",
            Self::SairaCondensed => "condensed",
            _ => "sans",
        }
    }

    /// How Settings names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Current => "Current",
            Self::Lexend => "Lexend",
            Self::Atkinson => "Atkinson Hyperlegible",
            Self::Mixed => "Atkinson + Lexend",
            Self::Plex => "IBM Plex Sans",
            Self::Barlow => "Barlow",
            Self::SpaceGrotesk => "Space Grotesk",
            Self::Mona => "Mona Sans",
            Self::Fira => "Fira Sans",
            Self::B612 => "B612",
            Self::ZillaSlab => "Zilla Slab",
            Self::PtSerif => "PT Serif",
            Self::VarelaRound => "Varela Round",
            Self::Poppins => "Poppins",
            Self::ChakraPetch => "Chakra Petch",
            Self::JetBrainsMono => "JetBrains Mono",
            Self::Vt323 => "VT323",
            Self::CourierPrime => "Courier Prime",
            Self::PatrickHand => "Patrick Hand",
            Self::SairaCondensed => "Saira Condensed",
        }
    }
}

/// How text is drawn while the owner compares the faces (v2.0.1: "The fonts
/// become very crunchy looking ... To be able to judge these fonts against
/// each other you need to first fix the rendering issue"). egui hints the
/// outline fonts in its "normal" mode, which at 100 % on a 1080p screen
/// narrows them and makes their stems uneven; "light" hinting snaps only
/// vertically and keeps each face's own shapes. `trial_text` in the file; F12
/// switches it, and so does Settings, Window (DOCUMENTATION.md §14.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrialText {
    /// egui's own hinting, as 2.0.0 drew. `"egui"` in the file.
    Egui,
    /// Light hinting. `"light"` in the file, and the default.
    Light,
    /// Light hinting and softer edges. `"soft"` in the file.
    Soft,
}

impl TrialText {
    /// The one F12 switches to: egui's, light, softer, then egui's again.
    pub fn next(self) -> Self {
        match self {
            Self::Egui => Self::Light,
            Self::Light => Self::Soft,
            Self::Soft => Self::Egui,
        }
    }

    /// How Settings names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Egui => "egui's",
            Self::Light => "Light hinting",
            Self::Soft => "Light, softer edges",
        }
    }
}

/// The cards in motion while the owner compares (v2.0.1, the owner: "The
/// animation causes a lot of jittering in the cards when they approach 0"):
/// as before, or steady, each card painted from a whole pixel so that its
/// shape, its text and its halo move as one (`glow::steady`,
/// DOCUMENTATION.md §14.11). `trial_card_motion` in the file: `"before"`,
/// the default, or `"steady"`; F7 switches it, and so does Settings, Window.
/// The animation's own code and numbers are the same in both.
pub fn trial_card_motion_from(text: Option<&str>) -> bool {
    matches!(text.map(str::trim), Some("steady"))
}

/// The cards in motion as the file spells it.
pub fn trial_card_motion_to_file(steady: bool) -> &'static str {
    if steady { "steady" } else { "before" }
}

/// The skin (v2.0.1, DOCUMENTATION.md §14.14, §14.16, §14.17): today's glass,
/// Ines's PASSE-PARTOUT (the owner: "I like it so much that I'd like to see
/// it implemented ... I want to sort of get a feel for it in the app"), or
/// her BEVEL DELUXE (the owner's favourite of the windows, grown), or Kai's
/// LEADLIGHT (§14.18), or CONSOLE, the new main screen (§14.19). `trial_skin`
/// in the file: `"glass"`, the default, `"passe-partout"`, `"bevel-deluxe"`,
/// `"leadlight"` or `"console"`; F4 goes through them, Shift+F4 back, and so does
/// Settings, Window. What each draws is its description, `skin::Skin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrialSkin {
    Glass,
    PassePartout,
    BevelDeluxe,
    Leadlight,
    Console,
}

impl TrialSkin {
    /// Every skin, in the order F4 goes through them.
    pub const ALL: [TrialSkin; 5] = [TrialSkin::Glass, TrialSkin::PassePartout, TrialSkin::BevelDeluxe, TrialSkin::Leadlight, TrialSkin::Console];

    /// The one F4 switches to: the next in `ALL`, the first after the last.
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|skin| *skin == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    /// The one Shift+F4 switches to: the one before in `ALL`.
    pub fn prev(self) -> Self {
        let at = Self::ALL.iter().position(|skin| *skin == self).unwrap_or(0);
        Self::ALL[(at + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// How Settings names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Glass => "Glass (today's)",
            Self::PassePartout => "PASSE-PARTOUT",
            Self::BevelDeluxe => "BEVEL DELUXE",
            Self::Leadlight => "LEADLIGHT",
            Self::Console => "CONSOLE (the new main screen)",
        }
    }
}

/// The hours CONSOLE's day rows show when the file does not say (§14.19).
pub const DAY_WINDOW_DEFAULT: [u32; 2] = [8, 24];

/// The day window from the file's `day_window`, two whole hours: it is at
/// least six hours long and ends by midnight. Anything else is the default.
fn day_window_from(text: Option<&str>) -> [u32; 2] {
    let hours = text.map(|text| text.trim_matches(['[', ']']).split(',').map(|hour| hour.trim().parse::<u32>().ok()).collect::<Vec<_>>());
    match hours.as_deref() {
        Some(&[Some(from), Some(to)]) if to <= 24 && from < to && to - from >= 6 => [from, to],
        _ => DAY_WINDOW_DEFAULT,
    }
}

/// The skin from the file's `trial_skin`; missing or unknown is glass.
pub fn trial_skin_from(text: Option<&str>) -> TrialSkin {
    match text.map(str::trim) {
        Some("passe-partout") => TrialSkin::PassePartout,
        Some("bevel-deluxe") => TrialSkin::BevelDeluxe,
        Some("leadlight") => TrialSkin::Leadlight,
        Some("console") => TrialSkin::Console,
        _ => TrialSkin::Glass,
    }
}

/// The skin as the file spells it.
pub fn trial_skin_to_file(skin: TrialSkin) -> &'static str {
    match skin {
        TrialSkin::Glass => "glass",
        TrialSkin::PassePartout => "passe-partout",
        TrialSkin::BevelDeluxe => "bevel-deluxe",
        TrialSkin::Leadlight => "leadlight",
        TrialSkin::Console => "console",
    }
}

/// An on/off trial switch from the file: `trial_panes` (F5, the unified
/// panes, DOCUMENTATION.md §14.12) and `trial_neon` (F6, the neon cards,
/// §14.13), v2.0.1. The owner: "at the very least, I want to try out the
/// style with the unified panels, as Michael had it, and the neon. That can
/// be on and off, the neon, so I can see different styles." Missing or
/// unknown is off.
pub fn trial_switch_from(text: Option<&str>) -> bool {
    matches!(text.map(str::trim), Some("on"))
}

/// An on/off trial switch as the file spells it.
pub fn trial_switch_to_file(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// The text drawing from the file's `trial_text`; missing or unknown is light.
pub fn trial_text_from(text: Option<&str>) -> TrialText {
    match text.map(str::trim) {
        Some("egui") => TrialText::Egui,
        Some("soft") => TrialText::Soft,
        _ => TrialText::Light,
    }
}

/// The text drawing as the file spells it.
pub fn trial_text_to_file(text: TrialText) -> &'static str {
    match text {
        TrialText::Egui => "egui",
        TrialText::Light => "light",
        TrialText::Soft => "soft",
    }
}

/// The glow while the owner tries it (v2.0.1: "the gaussation trick with the
/// text and components to make them pop better", and on the cards' day numbers):
/// a halo behind text, a shadow behind panels, the panels' ground a more blurred
/// photograph. `trial_glow` in the file; F10 switches it, and so does Settings,
/// Window (DOCUMENTATION.md §14.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrialGlow {
    /// None of it: today's look. `"off"` in the file, and the default.
    Off,
    /// `"soft"` in the file.
    Soft,
    /// Between the two, near Strong: `"medium"` in the file.
    Medium,
    /// `"strong"` in the file.
    Strong,
}

impl TrialGlow {
    /// The one F10 switches to: off, soft, medium, strong, then off again.
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Soft,
            Self::Soft => Self::Medium,
            Self::Medium => Self::Strong,
            Self::Strong => Self::Off,
        }
    }

    /// How Settings names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Soft => "Soft",
            Self::Medium => "Medium",
            Self::Strong => "Strong",
        }
    }
}

/// The glow from the file's `trial_glow`; missing or unknown is off.
pub fn trial_glow_from(text: Option<&str>) -> TrialGlow {
    match text.map(str::trim) {
        Some("soft") => TrialGlow::Soft,
        Some("medium") => TrialGlow::Medium,
        Some("strong") => TrialGlow::Strong,
        _ => TrialGlow::Off,
    }
}

/// The glow as the file spells it.
pub fn trial_glow_to_file(glow: TrialGlow) -> &'static str {
    match glow {
        TrialGlow::Off => "off",
        TrialGlow::Soft => "soft",
        TrialGlow::Medium => "medium",
        TrialGlow::Strong => "strong",
    }
}

/// The faces from the file's `trial_font`; missing or unknown is today's.
pub fn trial_font_from(text: Option<&str>) -> TrialFont {
    match text.map(str::trim) {
        Some("lexend") => TrialFont::Lexend,
        Some("atkinson") => TrialFont::Atkinson,
        Some("mixed") => TrialFont::Mixed,
        Some("plex") => TrialFont::Plex,
        Some("barlow") => TrialFont::Barlow,
        Some("space-grotesk") => TrialFont::SpaceGrotesk,
        Some("mona") => TrialFont::Mona,
        Some("fira") => TrialFont::Fira,
        Some("b612") => TrialFont::B612,
        Some("zilla-slab") => TrialFont::ZillaSlab,
        Some("pt-serif") => TrialFont::PtSerif,
        Some("varela-round") => TrialFont::VarelaRound,
        Some("poppins") => TrialFont::Poppins,
        Some("chakra-petch") => TrialFont::ChakraPetch,
        Some("jetbrains-mono") => TrialFont::JetBrainsMono,
        Some("vt323") => TrialFont::Vt323,
        Some("courier-prime") => TrialFont::CourierPrime,
        Some("patrick-hand") => TrialFont::PatrickHand,
        Some("saira-condensed") => TrialFont::SairaCondensed,
        _ => TrialFont::Current,
    }
}

/// The faces as the file spells them.
pub fn trial_font_to_file(font: TrialFont) -> &'static str {
    match font {
        TrialFont::Current => "current",
        TrialFont::Lexend => "lexend",
        TrialFont::Atkinson => "atkinson",
        TrialFont::Mixed => "mixed",
        TrialFont::Plex => "plex",
        TrialFont::Barlow => "barlow",
        TrialFont::SpaceGrotesk => "space-grotesk",
        TrialFont::Mona => "mona",
        TrialFont::Fira => "fira",
        TrialFont::B612 => "b612",
        TrialFont::ZillaSlab => "zilla-slab",
        TrialFont::PtSerif => "pt-serif",
        TrialFont::VarelaRound => "varela-round",
        TrialFont::Poppins => "poppins",
        TrialFont::ChakraPetch => "chakra-petch",
        TrialFont::JetBrainsMono => "jetbrains-mono",
        TrialFont::Vt323 => "vt323",
        TrialFont::CourierPrime => "courier-prime",
        TrialFont::PatrickHand => "patrick-hand",
        TrialFont::SairaCondensed => "saira-condensed",
    }
}

/// The layout from the file's `trial_layout`; missing or unknown is today's.
pub fn trial_layout_from(text: Option<&str>) -> TrialLayout {
    match text.map(str::trim) {
        Some("a") => TrialLayout::A,
        Some("b") => TrialLayout::B,
        _ => TrialLayout::Current,
    }
}

/// The layout as the file spells it.
pub fn trial_layout_to_file(layout: TrialLayout) -> &'static str {
    match layout {
        TrialLayout::Current => "current",
        TrialLayout::A => "a",
        TrialLayout::B => "b",
    }
}

/// The rate the loop paces to now, `FRAME_CAP_UNCAPPED` (0) for "as soon as
/// the last frame is presented" (v2.0.1: one pacing path for every state).
/// `cap` is the setting with auto resolved; `display_hz` the window's display
/// (0 when it does not say). Under vsync no more than the display's rate is
/// asked for, and at that rate the display keeps the beat itself (0). A window
/// with neither the focus nor the pointer runs at half its rate, at least 30:
/// slower, never faster, than one in use.
pub fn paced_fps(cap: u32, display_hz: u32, vsync: bool, attended: bool) -> u32 {
    let mut fps = cap;
    if vsync && display_hz > 0 && (fps == FRAME_CAP_UNCAPPED || fps > display_hz) {
        fps = display_hz;
    }
    if !attended {
        let base = if fps == FRAME_CAP_UNCAPPED { if display_hz > 0 { display_hz } else { FRAME_CAP_UNKNOWN_DISPLAY } } else { fps };
        fps = (base / 2).max(30).min(base);
    }
    if vsync && display_hz > 0 && fps >= display_hz {
        fps = FRAME_CAP_UNCAPPED;
    }
    fps
}

/// Whether a redraw that comes at `now` is left to the frame the pacing has
/// set for `redraw_at` (v2.0.1), at most a period away. Only on macOS
/// (`macos`), which asks for redraws of its own while the window is used: on
/// the owner's Mac a cap of 63 ran 380 to 440 frames a second while
/// interacting. Elsewhere every redraw is drawn, as before: the owner wants
/// nothing changed that could touch the animations on the PC.
pub fn leave_redraw_to_pacing(macos: bool, redraw_at: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    macos && redraw_at.is_some_and(|due| now < due)
}

/// When the frame after one presented at `now` is due, `None` for at once: a
/// fixed beat of `fps` from the last due time `previous` (so the frames come
/// evenly, not each a period after the last one happened to finish), and a
/// beat started again from `now` when the frame ran past its slot, rather than
/// a burst to catch up.
/// When an asleep app draws its next frame for the screen's sake: just after
/// `change`, the next moment the screen reads differently (the start of a
/// minute, for the trial's clock), so that the frame sees it; none without
/// one, or when it is not ahead.
pub fn change_wake(change: Option<chrono::DateTime<chrono::Local>>, wall: chrono::DateTime<chrono::Local>, now: std::time::Instant) -> Option<std::time::Instant> {
    let wait = (change? - wall).to_std().ok()?;
    Some(now + wait + CHANGE_MARGIN)
}

/// How long after a change its frame comes: enough for the clock to have
/// turned, little enough to read as on the minute.
const CHANGE_MARGIN: std::time::Duration = std::time::Duration::from_millis(50);

pub fn next_frame_due(previous: Option<std::time::Instant>, now: std::time::Instant, fps: u32) -> Option<std::time::Instant> {
    if fps == FRAME_CAP_UNCAPPED {
        return None;
    }
    let period = std::time::Duration::from_secs_f64(1.0 / fps as f64);
    match previous {
        Some(due) if due + period > now => Some(due + period),
        Some(_) => None,
        None => Some(now + period),
    }
}

/// The setting from the file's `frame_cap_mode` and `frame_cap_fps`. Before
/// r-7 there was no mode and `frame_cap_fps = 0`, uncapped, was the default
/// that `write_normalized_config` wrote into every file; so with no mode a
/// `0` or a missing or unreadable number is auto, and any other number is that
/// cap. An unknown mode reads as no mode.
pub fn frame_cap_from(mode: Option<&str>, fps: Option<&str>) -> u32 {
    let number = fps.and_then(|n| n.trim().parse::<u32>().ok()).filter(|&n| n != 0).map(clamp_frame_cap);
    match mode.map(str::trim) {
        Some("auto") => FRAME_CAP_AUTO,
        Some("uncapped") => FRAME_CAP_UNCAPPED,
        _ => number.unwrap_or(FRAME_CAP_AUTO),
    }
}

/// The setting as the file spells it: `(frame_cap_mode, frame_cap_fps)`. The
/// number is `0` unless the cap is fixed, so a build from before the mode
/// existed reads an auto or uncapped file as uncapped, as it always did.
pub fn frame_cap_to_file(setting: u32) -> (&'static str, i64) {
    match setting {
        FRAME_CAP_AUTO => ("auto", 0),
        FRAME_CAP_UNCAPPED => ("uncapped", 0),
        n => ("fixed", clamp_frame_cap(n) as i64),
    }
}

pub fn get_check_and_set_config(config_path: &Path) -> Config {
    let extracted = read_config(config_path);
    let config = config_from(&extracted);
    write_normalized_config(config_path, &config);
    config
}

/// Every setting, checked and defaulted, from the file's raw key → value.
fn config_from(extracted: &HashMap<String, String>) -> Config {
    Config {
        window_size_startup: extracted
            .get("window_size_startup")
            .and_then(|v| {
                v.trim_matches(|c| c == '[' || c == ']') // remove brackets if present
                    .split(',')
                    .map(|s| s.trim().parse::<f32>().ok())
                    .collect::<Option<Vec<_>>>() // only succeeds if both parse correctly
                    .and_then(|nums| {
                        if nums.len() == 2 {
                            Some([nums[0], nums[1]])
                        } else {
                            None
                        }
                    })
            })
            // `nan` is a float to TOML and to `parse`, and compares false
            // with everything — so the check is for what a size must be, not
            // for what it must not.
            .filter(|v| v.iter().all(|x| x.is_finite() && *x >= 200.0))
            .unwrap_or([1280.0, 720.0]),
        start_in_fullscreen: extracted
            .get("start_in_fullscreen")
            .map(|s| parse_config_bool(s))
            .unwrap_or(false),
        enable_fps_counter: extracted
            .get("enable_fps_counter")
            .map(|s| parse_config_bool(s))
            .unwrap_or(false),
        three_day_weather: extracted
            .get("three_day_weather")
            .map(|s| parse_config_bool(s))
            .unwrap_or(false),
        background: extracted
            .get("background")
            .unwrap_or(&"".to_string()).to_string(),
        coordinates: extracted
            .get("coordinates")
            .and_then(|v| {
                v.trim_matches(|c| c == '[' || c == ']') // remove brackets if present
                    .split(',')
                    .map(|s| s.trim().parse::<f32>().ok())
                    .collect::<Option<Vec<_>>>() // only succeeds if both parse correctly
                    .and_then(|nums| {
                        if nums.len() == 2 {
                            Some([nums[0], nums[1]])
                        } else {
                            None
                        }
                    })
            })
            .filter(|v| v.iter().all(|x| x.is_finite()))
            .unwrap_or([0.0, 0.0]),
        calendar_weeks_to_show: extracted
            .get("calendar_weeks_to_show")
            .and_then(|n| n.parse::<usize>().ok().map(|x| x.clamp(CALENDAR_WEEKS_MIN, CALENDAR_WEEKS_MAX)))
            .unwrap_or(100),
        background_image_tint_percent: extracted
            .get("background_image_tint_percent")
            .and_then(|n| n.parse::<u32>().ok().and_then(|x| Some(x.clamp(1, 100))))
            .unwrap_or(30),
        ui_scale_percent: extracted
            .get("ui_scale_percent")
            .and_then(|n| n.parse::<u32>().ok())
            .map(clamp_ui_scale_percent)
            .unwrap_or(UI_SCALE_AUTO),
        selected_monitor_name: extracted
            .get("selected_monitor_name")
            .unwrap_or(&"".to_string()).to_string(),
        selected_colorscheme_id: extracted
            .get("selected_colorscheme_id")
            .and_then(|n| n.parse::<u32>().ok().and_then(|x| Some(x.clamp(0, 200000))))
            .unwrap_or(0),
        background_blur_percent: extracted
            .get("background_blur_percent")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(BACKGROUND_BLUR_DEFAULT)
            .min(100),
        background_light_percent: extracted
            .get("background_light_percent")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(BACKGROUND_LIGHT_DEFAULT)
            .min(100),
        frame_cap_fps: frame_cap_from(extracted.get("frame_cap_mode").map(String::as_str), extracted.get("frame_cap_fps").map(String::as_str)),
        presentation: presentation_from(extracted.get("present_mode").map(String::as_str)),
        trial_layout: trial_layout_from(extracted.get("trial_layout").map(String::as_str)),
        trial_font: trial_font_from(extracted.get("trial_font").map(String::as_str)),
        trial_glow: trial_glow_from(extracted.get("trial_glow").map(String::as_str)),
        trial_text: trial_text_from(extracted.get("trial_text").map(String::as_str)),
        trial_steady_cards: trial_card_motion_from(extracted.get("trial_card_motion").map(String::as_str)),
        trial_panes: trial_switch_from(extracted.get("trial_panes").map(String::as_str)),
        trial_neon: trial_switch_from(extracted.get("trial_neon").map(String::as_str)),
        trial_skin: trial_skin_from(extracted.get("trial_skin").map(String::as_str)),
        day_window: day_window_from(extracted.get("day_window").map(String::as_str)),
    }
}

/// Write the settings file the way every other file here is written: whole,
/// through a temporary file renamed into place. A power cut mid-write used to
/// leave an empty file.
fn write_atomically(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file_mut().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    // And the directory entry, so the rename survives a power cut too (§4.1).
    crate::tasks::sync_directory(dir);
    Ok(())
}

/// Write one key into the settings file, leaving everything else in it —
/// comments, key order, keys we don't own — exactly as it was.
///
/// Public because startup needs it too: `main` can have to correct a setting
/// (a selected colour scheme that had to move id) before there is any `TaskApp`
/// to route it through, and one writer means the two paths cannot disagree
/// about how a value is spelled in TOML.
pub fn write_config_value(
    path: &Path,
    key: &str,
    value: impl Into<toml_edit::Value>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut doc = fs::read_to_string(path)?.parse::<toml_edit::DocumentMut>()?;
    doc[key] = toml_edit::value(value);
    write_atomically(path, &doc.to_string())?;
    Ok(())
}

/// Persist the normalized/clamped config back to disk using `toml_edit`, so the
/// runtime setters (also `toml_edit`) and this startup writer share one
/// mechanism and one set of value types. Unlike the old `toml::to_string`
/// rewrite, this preserves any comments, key ordering, and unknown keys already
/// in the file; it only updates the keys we own, and writes numbers as real
/// integers/float-arrays rather than strings. A missing or unparseable file
/// falls back to a fresh document (the same self-healing the old code did).
fn write_normalized_config(path: &Path, config: &Config) {
    use toml_edit::{value, DocumentMut};

    let mut doc = fs::read_to_string(path)
        .ok()
        .and_then(|c| c.parse::<DocumentMut>().ok())
        .unwrap_or_default();

    doc["start_in_fullscreen"] = value(config.start_in_fullscreen);
    doc["coordinates"] = value(crate::utilities::float_pair_array(config.coordinates));
    doc["background"] = value(config.background.clone());
    doc["enable_fps_counter"] = value(config.enable_fps_counter);
    doc["window_size_startup"] = value(crate::utilities::float_pair_array(config.window_size_startup));
    doc["calendar_weeks_to_show"] = value(config.calendar_weeks_to_show as i64);
    doc["selected_monitor_name"] = value(config.selected_monitor_name.clone());
    doc["selected_colorscheme_id"] = value(config.selected_colorscheme_id as i64);
    doc["three_day_weather"] = value(config.three_day_weather);
    doc["background_blur_percent"] = value(config.background_blur_percent as i64);
    doc["background_light_percent"] = value(config.background_light_percent as i64);
    doc["background_image_tint_percent"] = value(config.background_image_tint_percent as i64);
    doc["ui_scale_percent"] = value(config.ui_scale_percent as i64);
    let (mode, fps) = frame_cap_to_file(config.frame_cap_fps);
    doc["frame_cap_mode"] = value(mode);
    doc["frame_cap_fps"] = value(fps);
    doc["present_mode"] = value(presentation_to_file(config.presentation));
    doc["trial_layout"] = value(trial_layout_to_file(config.trial_layout));
    doc["trial_font"] = value(trial_font_to_file(config.trial_font));
    doc["trial_glow"] = value(trial_glow_to_file(config.trial_glow));
    doc["trial_text"] = value(trial_text_to_file(config.trial_text));
    doc["trial_card_motion"] = value(trial_card_motion_to_file(config.trial_steady_cards));
    doc["trial_panes"] = value(trial_switch_to_file(config.trial_panes));
    doc["trial_neon"] = value(trial_switch_to_file(config.trial_neon));
    doc["trial_skin"] = value(trial_skin_to_file(config.trial_skin));
    doc["day_window"] = value(toml_edit::Array::from_iter(config.day_window.map(i64::from)));

    let _ = write_atomically(path, &doc.to_string());
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub start_in_fullscreen: bool,
    pub coordinates: [f32; 2],
    pub background: String,
    pub enable_fps_counter: bool,
    pub window_size_startup: [f32; 2],
    pub calendar_weeks_to_show: usize,
    pub selected_monitor_name: String,
    pub selected_colorscheme_id: u32,
    pub three_day_weather: bool,
    pub background_image_tint_percent: u32,
    /// How blurred the background is, on a 0–100 dial.
    ///
    /// Not a pixel radius: a radius that reads well on a small crop is
    /// invisible on a 3000-pixel desktop picture. This is a fraction of the
    /// picture's own width, so one number means the same *look* at any size.
    pub background_blur_percent: u32,
    /// How bright the picture is allowed to get, on a 0–100 dial: a ceiling on
    /// relative luminance, for text that sits directly on the picture.
    /// The desktop's own `background_image_tint_percent` is a different control
    /// for a different problem — a wall calendar's type is a heading.
    pub background_light_percent: u32,
    /// Percentage the whole UI is scaled by, or `UI_SCALE_AUTO` (0) to fit the
    /// layout to the window automatically.
    pub ui_scale_percent: u32,
    /// Frames per second the render loop is held to while awake,
    /// `FRAME_CAP_AUTO` (the default: twice the display's refresh rate) or
    /// `FRAME_CAP_UNCAPPED` (0) for the flat-out loop of §14.1; see
    /// `App::schedule_next_frame` and [`frame_cap_from`].
    pub frame_cap_fps: u32,
    /// How frames reach the screen: `present_mode` in the file (v2.0.1).
    pub presentation: Presentation,
    /// The main screen's layout while the owner tries the concepts (v2.0.1).
    pub trial_layout: TrialLayout,
    /// The names' and the cards' faces while the owner tries others (v2.0.1).
    pub trial_font: TrialFont,
    /// The glow while the owner tries it (v2.0.1).
    pub trial_glow: TrialGlow,
    /// How text is drawn while the owner compares the faces (v2.0.1).
    pub trial_text: TrialText,
    /// The cards painted steady in motion, while the owner compares (v2.0.1).
    pub trial_steady_cards: bool,
    /// The task column and the weather each one pane of glass (v2.0.1).
    pub trial_panes: bool,
    /// The cards lit from their edges in their own colour (v2.0.1).
    pub trial_neon: bool,
    /// Today's glass, or PASSE-PARTOUT (v2.0.1).
    pub trial_skin: TrialSkin,
    /// The hours every day row of CONSOLE shows, from and to (§14.19).
    pub day_window: [u32; 2],
}

#[cfg(feature = "desk")]
pub struct AppState<'a> {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub surface: wgpu::Surface<'a>,
    pub egui_winit_state: State,
    /// What the frame log says of the GPU and its swapchain.
    gpu: String,
    /// The present modes the surface offers, and the API and GPU that draw
    /// (v2.0.1: the presentation is applied from these, and shown in Settings).
    present_modes: Vec<wgpu::PresentMode>,
    backend: wgpu::Backend,
    adapter_name: String,
    pub egui_wgpu_renderer: Renderer,
    /// Kept alive for as long as the surface it created. Declared last so it is
    /// dropped after the surface.
    _instance: wgpu::Instance,
}

#[cfg(feature = "desk")]
impl AppState<'_> {
    async fn new(
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        window: &Window,
        width: u32,
        height: u32,
    ) -> Self {
        let power_pref = wgpu::PowerPreference::HighPerformance; //Used to be on default
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: power_pref,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
            })
            .await
            .expect("Failed to find an appropriate adapter");

        let features = wgpu::Features::empty();
        
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: features,
                    required_limits: Default::default(),
                    memory_hints: Default::default(),
                    trace: Default::default(),
                    experimental_features: ExperimentalFeatures::disabled(),
                }
            )
            .await
            .expect("Failed to create device");

        let swapchain_capabilities = surface.get_capabilities(&adapter);

        // `Bgra8Unorm` is the format this app was tuned against and is what
        // Windows/DX12, macOS/Metal and most Vulkan drivers offer, so it stays the
        // first choice. It is not, however, guaranteed anywhere — some Linux GL
        // and software adapters expose only RGBA or only the sRGB variants — and
        // the old `expect` turned that into a startup panic. Fall back through the
        // near-equivalents and finally to whatever the surface does support;
        // `egui-wgpu` picks its sRGB-aware shader from the format we pass it, so
        // the colours stay right either way.
        let swapchain_format = [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ]
        .into_iter()
        .find(|preferred| swapchain_capabilities.formats.contains(preferred))
        .or_else(|| swapchain_capabilities.formats.first().copied())
        .expect("the surface reported no supported texture formats");

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: swapchain_format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoNoVsync,       //Should work on different devices
            desired_maximum_frame_latency: 2,                   //This may need adjusting
            alpha_mode: swapchain_capabilities.alpha_modes[0],
            view_formats: vec![],
        };

        surface.configure(&device, &surface_config);
        let info = adapter.get_info();
        let gpu = format!(
            "# gpu {} ({:?}, {:?}) format {:?} present {:?} offered {:?} latency {}",
            info.name, info.backend, info.device_type, surface_config.format, surface_config.present_mode,
            swapchain_capabilities.present_modes, surface_config.desired_maximum_frame_latency,
        );
        let present_modes = swapchain_capabilities.present_modes.clone();
        let (backend, adapter_name) = (info.backend, info.name.clone());

        let egui_context = Context::default();

        // Pin egui to a single pass per frame. 0.35's `run_ui` defaults to `max_passes = 2`
        // (a second pass on `request_discard`, e.g. first-frame Grid/window sizing), whereas
        // 0.33's begin_pass/end_pass loop was always single-pass. Staying single-pass preserves
        // behaviour and avoids re-running this app's non-idempotent click handlers (add task,
        // toggle archive, "show more") twice within one frame.
        egui_context.options_mut(|o| o.max_passes = std::num::NonZeroUsize::new(1).unwrap());

        let max_texture_side = device.limits().max_texture_dimension_2d as usize;

        #[cfg(debug_assertions)] {
            println!(
                "Adapter max texture size: {}",
                adapter.limits().max_texture_dimension_2d
            );

            println!(
                "Device max texture size: {}",
                device.limits().max_texture_dimension_2d
            );
        }

        let egui_winit_state = egui_winit::State::new(
            egui_context,
            egui::viewport::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            Some(max_texture_side), // default dimension is 2048
        );

        let renderer_options = RendererOptions {
            msaa_samples: 1,
            depth_stencil_format: None,
            dithering: false,
            predictable_texture_filtering: true,
        };

        let egui_wgpu_renderer = Renderer::new(
            &device,
            surface_config.format,
            renderer_options,
        );

        Self {
            device,
            queue,
            surface,
            surface_config,
            egui_wgpu_renderer,
            egui_winit_state,
            _instance: instance,
            gpu,
            present_modes,
            backend,
            adapter_name,
        }
    }

    /// What draws the window: the API, the present mode and the GPU.
    fn summary(&self) -> String {
        format!("{:?} · {:?} · {}", self.backend, self.surface_config.present_mode, self.adapter_name)
    }

    /// Configures the surface for `presentation` when it is not already
    /// (v2.0.1: a change in Settings applies on the next frame, no restart).
    /// `true` when it was configured again.
    fn present_as(&mut self, presentation: Presentation) -> bool {
        let mode = present_mode_for(presentation, &self.present_modes);
        if self.surface_config.present_mode == mode {
            return false;
        }
        self.surface_config.present_mode = mode;
        // Under vsync one frame in flight: the least delay the display's beat
        // allows. Two otherwise, so a frame can be built while one is shown.
        self.surface_config.desired_maximum_frame_latency = if mode == wgpu::PresentMode::Fifo { 1 } else { 2 };
        self.surface.configure(&self.device, &self.surface_config);
        true
    }

    fn resize_surface(&mut self, width: u32, height: u32) {
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.device, &self.surface_config);
    }

    pub fn context(&self) -> &Context {
        self.egui_winit_state.egui_ctx()
    }
}

#[cfg(feature = "desk")]
pub struct App<'a> {
    cursor_inside_window: bool,
    window_is_focused: bool,
    state: Option<AppState<'a>>,
    window: Option<Arc<Window>>,
    task_app: TaskApp,
    #[cfg(debug_assertions)]
    repaint_debugger_count: u32,
    last_active: Option<Instant>,
    in_sleep: bool,
    /// When the next frame is due under a frame cap, if one is set and the
    /// loop is waiting for it. See `schedule_next_frame`.
    redraw_at: Option<Instant>,
    /// Asleep: when the screen next reads differently (`change_wake`), for the
    /// one frame it needs then.
    sleep_wake_at: Option<Instant>,
    /// The beat: when the last frame was due (`next_frame_due`).
    last_due: Option<Instant>,
    /// The window is hidden (`WindowEvent::Occluded`): no frames until shown.
    occluded: bool,
    /// The refresh rate of the window's display, 0 when it does not say.
    display_hz: u32,
    /// The auto cap for the display the window is on, read again when the
    /// window moves or its scale changes (it may be on another display).
    auto_frame_cap: u32,
    window_size_startup: [f32; 2],
    selected_monitor_name: String,
    /// `TASKDECK_FRAME_LOG`: one line per presented frame, for measuring the
    /// pacing on a real machine (v2.0.1). `None` when the variable is unset.
    frame_log: Option<FrameLog>,
    /// Why the next `RedrawRequested` comes, for the frame log.
    redraw_cause: &'static str,
}

/// The present mode for `presentation` among the surface's `offered` modes:
/// vsync is Fifo, which every surface offers; low latency is Mailbox where
/// offered (at each refresh the newest finished frame, without tearing), else
/// Immediate, else Fifo.
#[cfg(feature = "desk")]
fn present_mode_for(presentation: Presentation, offered: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    match presentation {
        Presentation::Vsync => wgpu::PresentMode::Fifo,
        Presentation::LowLatency => [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Immediate]
            .into_iter()
            .find(|mode| offered.contains(mode))
            .unwrap_or(wgpu::PresentMode::Fifo),
    }
}

/// The intensity from which the card animation's rows slide in at their full
/// speed again (its speed factor is at its top from 2.0 on). The frame log's
/// summary counts a scroll as settled when the intensity is back there. Read
/// from the animation, not a part of it.
pub const SCROLL_SETTLED_INTENSITY: f32 = 2.0;
/// Wheel events closer together than this are one scroll gesture, for the
/// frame log's gaps.
const SCROLL_GESTURE_GAP_MS: f64 = 500.0;

/// One wheel event's line in the frame log (v2.0.1): when it came, its unit as
/// the system reports it (`line` for a notched wheel; `pixel` for a trackpad, a
/// Magic Mouse or a remote desktop's made-up scroll), the amount on each axis,
/// and its phase.
pub fn wheel_log_line(at_ms: f64, unit: &str, x: f64, y: f64, phase: &str) -> String {
    format!("{at_ms:.3} wheel {unit} x={x:.2} y={y:.2} phase={phase}")
}

/// One presented frame's line in the frame log: when, what asked for it,
/// whether the window had the focus and the pointer, how long the frame took
/// and how much of that was the egui pass (microseconds), and from v2.0.1 the
/// card animation's smoothed scroll speed `v` (points a second) and its
/// intensity `i` after the frame.
pub fn frame_log_line(at_ms: f64, cause: &str, (focused, cursor): (bool, bool), (took_us, pass_us): (u128, u128), (velocity, intensity): (f32, f32)) -> String {
    format!(
        "{at_ms:.3} {cause} focused={} cursor={} us={took_us} pass_us={pass_us} v={velocity:.0} i={intensity:.2}",
        focused as u8, cursor as u8
    )
}

/// What the frame log sums up when the app quits (v2.0.1), so that a run on
/// the Mac and one on the PC compare in a few lines: how the wheel's events
/// came, and for each scroll how fast the card animation read it and how long
/// after its last wheel event the rows slid in at full speed again.
#[derive(Debug, Default)]
pub struct ScrollSummary {
    frames: usize,
    in_lines: usize,
    in_pixels: usize,
    amounts: Vec<f64>,
    gaps_ms: Vec<f64>,
    last_wheel: Option<f64>,
    dipped: bool,
    peak: f32,
    peaks: Vec<f64>,
    settles_ms: Vec<f64>,
}

impl ScrollSummary {
    /// A wheel event at `at_ms`, in lines or in pixels, `amount` its vertical
    /// size in that unit.
    pub fn wheel(&mut self, at_ms: f64, in_lines: bool, amount: f64) {
        if in_lines {
            self.in_lines += 1;
        } else {
            self.in_pixels += 1;
        }
        self.amounts.push(amount.abs());
        if let Some(previous) = self.last_wheel
            && at_ms - previous < SCROLL_GESTURE_GAP_MS
        {
            self.gaps_ms.push(at_ms - previous);
        }
        self.last_wheel = Some(at_ms);
    }

    /// A frame at `at_ms`, with the animation's scroll speed and intensity
    /// after it. A scroll ends when the intensity, once under
    /// `SCROLL_SETTLED_INTENSITY`, is back there.
    pub fn frame(&mut self, at_ms: f64, velocity: f32, intensity: f32) {
        self.frames += 1;
        let Some(last) = self.last_wheel else { return };
        self.peak = self.peak.max(velocity);
        if intensity < SCROLL_SETTLED_INTENSITY {
            self.dipped = true;
        } else if self.dipped {
            self.settles_ms.push(at_ms - last);
            self.peaks.push(self.peak as f64);
            self.last_wheel = None;
            self.dipped = false;
            self.peak = 0.0;
        }
    }

    /// The summary, a line each, every one starting with `#`.
    pub fn lines(&self) -> Vec<String> {
        vec![
            format!(
                "# summary: {} frames; {} wheel events ({} in lines, {} in pixels)",
                self.frames,
                self.in_lines + self.in_pixels,
                self.in_lines,
                self.in_pixels
            ),
            format!("# wheel amount per event, in its unit: {}", spread(&self.amounts, 2)),
            format!("# gap between a scroll's wheel events (ms): {}", spread(&self.gaps_ms, 1)),
            format!("# scrolls: {}; top scroll speed (points a second): {}", self.peaks.len(), spread(&self.peaks, 0)),
            format!("# from a scroll's last wheel event to rows at full speed again (ms): {}", spread(&self.settles_ms, 0)),
        ]
    }
}

/// "median M, p90 P, max X" of `values`, with `decimals` places; "none" for
/// no values.
fn spread(values: &[f64], decimals: usize) -> String {
    if values.is_empty() {
        return "none".to_string();
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    format!(
        "median {:.*}, p90 {:.*}, max {:.*}",
        decimals,
        at(0.5),
        decimals,
        at(0.9),
        decimals,
        sorted[sorted.len() - 1]
    )
}

/// The frame log (`TASKDECK_FRAME_LOG=<file>`, v2.0.1): the GPU and the
/// swapchain once, then per presented frame its line (`frame_log_line`), each
/// wheel event as it comes (`wheel_log_line`), and when the app quits a
/// summary of the scrolls (`ScrollSummary`).
#[cfg(feature = "desk")]
struct FrameLog {
    out: std::io::BufWriter<fs::File>,
    start: Instant,
    /// Written at the end (`finish`), once.
    summary: Option<ScrollSummary>,
}

#[cfg(feature = "desk")]
impl FrameLog {
    fn from_env() -> Option<Self> {
        let path = std::env::var_os("TASKDECK_FRAME_LOG").filter(|p| !p.is_empty())?;
        let out = fs::File::create(path).ok()?;
        Some(Self { out: std::io::BufWriter::new(out), start: Instant::now(), summary: Some(ScrollSummary::default()) })
    }

    fn line(&mut self, text: std::fmt::Arguments) {
        use std::io::Write;
        let _ = writeln!(self.out, "{text}");
    }

    fn frame(&mut self, cause: &str, focused: bool, cursor_inside: bool, took: time::Duration, pass: time::Duration, scroll: (f32, f32)) {
        let at = self.start.elapsed().as_secs_f64() * 1000.0;
        if let Some(summary) = self.summary.as_mut() {
            summary.frame(at, scroll.0, scroll.1);
        }
        let line = frame_log_line(at, cause, (focused, cursor_inside), (took.as_micros(), pass.as_micros()), scroll);
        self.line(format_args!("{line}"));
    }

    /// A wheel event as the system reported it, before egui took it.
    fn wheel(&mut self, delta: MouseScrollDelta, phase: TouchPhase) {
        let at = self.start.elapsed().as_secs_f64() * 1000.0;
        let (unit, x, y) = match delta {
            MouseScrollDelta::LineDelta(x, y) => ("line", x as f64, y as f64),
            MouseScrollDelta::PixelDelta(p) => ("pixel", p.x, p.y),
        };
        let phase = match phase {
            TouchPhase::Started => "started",
            TouchPhase::Moved => "moved",
            TouchPhase::Ended => "ended",
            TouchPhase::Cancelled => "cancelled",
        };
        if let Some(summary) = self.summary.as_mut() {
            summary.wheel(at, unit == "line", y);
        }
        let line = wheel_log_line(at, unit, x, y, phase);
        self.line(format_args!("{line}"));
    }

    /// The summary at the end of the log, once, and the file flushed.
    fn finish(&mut self) {
        use std::io::Write;
        if let Some(summary) = self.summary.take() {
            for line in summary.lines() {
                self.line(format_args!("{line}"));
            }
        }
        let _ = self.out.flush();
    }
}

#[cfg(feature = "desk")]
impl Drop for FrameLog {
    fn drop(&mut self) {
        self.finish();
    }
}

#[cfg(feature = "desk")]
impl<'a> App<'a> {
    pub fn new(task_app: TaskApp, window_size_startup: [f32; 2], selected_monitor_name: String) -> Self {
        Self {
            cursor_inside_window: false,
            window_is_focused: false,
            state: None,
            window: None,
            task_app,
            #[cfg(debug_assertions)]
            repaint_debugger_count: 0,
            last_active: Some(std::time::Instant::now()),
            in_sleep: false,
            redraw_at: None,
            sleep_wake_at: None,
            auto_frame_cap: FRAME_CAP_UNKNOWN_DISPLAY,
            window_size_startup,
            selected_monitor_name,
            frame_log: FrameLog::from_env(),
            redraw_cause: "start",
            last_due: None,
            occluded: false,
            display_hz: 0,
        }
    }

    /// Ask for the frame after the one just presented: the one pacing path of
    /// every state (v2.0.1). The rate is `paced_fps`: the cap (auto: twice the
    /// display's rate), half of it for a window with neither the focus nor the
    /// pointer, and under vsync no more than the display's, which then keeps
    /// the beat itself. The time is `next_frame_due`: on a fixed beat. Frames
    /// still come continuously while awake (the hand-rolled animations advance
    /// by measured `dt`), and nothing else asks for one: input, the focus and
    /// the background threads only wake a loop that sleeps (`wake`).
    fn schedule_next_frame(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else { return };
        let cap = effective_frame_cap(self.task_app.frame_cap_fps(), self.auto_frame_cap);
        let vsync = self.task_app.presentation() == Presentation::Vsync;
        let attended = self.window_is_focused || self.cursor_inside_window;
        let fps = paced_fps(cap, self.display_hz, vsync, attended);
        let now = Instant::now();
        match next_frame_due(self.last_due, now, fps) {
            None => {
                self.last_due = Some(now);
                self.redraw_cause = "paced";
                window.request_redraw();
            }
            Some(due) => {
                self.last_due = Some(due);
                self.redraw_at = Some(due);
                event_loop.set_control_flow(ControlFlow::WaitUntil(due));
            }
        }
    }

    /// Input, the focus, or a window shown again (v2.0.1). It draws no frame
    /// of its own: that ran frames past the cap (a pointer moving over the
    /// window doubled the rate) and bunched them off the beat. The next paced
    /// frame, at most a period away, takes the input in; only a loop that
    /// sleeps (the idle lock) is started again.
    fn wake(&mut self, cause: &'static str) {
        self.last_active = None;
        if self.in_sleep && !self.occluded {
            self.in_sleep = false;
            self.redraw_cause = cause;
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    /// Asleep after a frame: the one wake the next change on the screen needs
    /// (the trial's clock: the start of the next minute), and no timer
    /// besides. The owner: "a clock that is synced up to the minute", at one
    /// frame a minute, without leaving the sleep.
    fn arm_change_wake(&mut self, event_loop: &ActiveEventLoop) {
        self.sleep_wake_at = change_wake(self.task_app.next_change(), crate::clock::now(), Instant::now());
        event_loop.set_control_flow(match self.sleep_wake_at {
            Some(at) => ControlFlow::WaitUntil(at),
            None => ControlFlow::Wait,
        });
    }

    /// Reads the auto cap again from the display the window is on now.
    fn read_display_rate(&mut self) {
        if let Some(window) = self.window.as_ref() {
            let refresh = window.current_monitor().and_then(|m| m.refresh_rate_millihertz());
            self.auto_frame_cap = auto_frame_cap(refresh);
            self.display_hz = refresh.map_or(0, |mhz| (mhz + 500) / 1000);
        }
    }

    async fn set_window(&mut self, window: Window) {
        let window = Arc::new(window);

        // The surface must be sized in *physical* pixels. Take the size the
        // platform actually gave the window rather than re-deriving it from the
        // (logical) configured size — on a HiDPI display those differ by the
        // scale factor, and a mismatched surface renders blurry/stretched until
        // the first resize event happens to correct it.
        let inner_size = window.inner_size();
        let initial_width = inner_size.width.max(1);
        let initial_height = inner_size.height.max(1);

        // wgpu 29 takes `InstanceDescriptor` by value and dropped its `Default` impl.
        // Building it from the window's *display* handle (rather than
        // `new_without_display_handle()`) is what lets the GL/EGL backend come up on
        // Linux, where enumerating adapters needs the X11 or Wayland display — that
        // is the fallback path on machines with no working Vulkan driver. On Windows
        // and macOS the backends work from the window handle alone, so this is
        // simply the same instance as before.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(window.clone()),
        ));

        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create surface!");

        let state = AppState::new(
            instance,
            surface,
            &window,
            initial_width,
            initial_height,
        )
        .await;

        if let Some(log) = self.frame_log.as_mut() {
            log.line(format_args!("{}", state.gpu));
        }
        self.task_app.set_gpu_summary(state.summary());
        self.window.get_or_insert(window);
        self.read_display_rate();

        let ctx = state.context();
        self.task_app.init_with_context(ctx);

        self.state.get_or_insert(state);
    }

    fn handle_resized(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.state.as_mut().unwrap().resize_surface(width, height);
        }
    }

    fn handle_redraw(&mut self, event_loop: &ActiveEventLoop) {
        let began = Instant::now();
        let window = match &self.window {
            Some(w) => w,
            None => return,
        };

        // Skip if minimized
        if window.is_minimized().unwrap_or(false) {
            return;
        }

        let state = match &mut self.state {
            Some(s) => s,
            None => return,
        };

        // --- Acquire next surface texture ---
        // This happens *before* the input is taken, and deliberately so: every arm
        // below abandons the frame, and `take_egui_input` is destructive — it hands
        // over the accumulated input and clears it. Taking input first meant an
        // abandoned frame silently swallowed whatever had accumulated: the user's
        // clicks and keystrokes, and — because it is delivered exactly once, on the
        // first take — the `max_texture_side` the GPU actually supports. egui then
        // kept its conservative 2048 default forever, and loading any background
        // image wider than that panicked. macOS reports `Outdated` on the first
        // acquire almost every launch, which is why this bit here and not on
        // Windows.
        if state.present_as(self.task_app.presentation()) {
            self.task_app.set_gpu_summary(state.summary());
            if let Some(log) = self.frame_log.as_mut() {
                log.line(format_args!("# present {}", state.summary()));
            }
        }

        let surface_texture = match state.surface.get_current_texture() {
            // wgpu 29 returns a `CurrentSurfaceTexture` enum instead of `Result`. A suboptimal
            // texture is still rendered, matching the old code which used `Ok(tex)` without
            // checking the `suboptimal` flag.
            CurrentSurfaceTexture::Success(tex) | CurrentSurfaceTexture::Suboptimal(tex) => tex,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                state.surface.configure(&state.device, &state.surface_config);
                self.window.as_ref().unwrap().request_redraw();
                return;
            }
            CurrentSurfaceTexture::Timeout => {
                eprintln!("Surface timed out!");
                return;
            }
            // `Occluded` (window hidden) and `Validation` are new variants; skip the frame.
            // The old `OutOfMemory => exit(1)` arm is gone — OOM is no longer a surface-acquire
            // variant in wgpu 29.
            CurrentSurfaceTexture::Occluded | CurrentSurfaceTexture::Validation => return,
        };

        let raw_input = state.egui_winit_state.take_egui_input(window);
        //When the window is both not active and not being interacted with for 10 seconds put the app into sleep
        if raw_input.events.is_empty() && !state.context().has_requested_repaint() &&!self.window_is_focused && !self.cursor_inside_window {
            match self.last_active {
                Some(time) => {
                    let elapsed = time.elapsed();
                    if elapsed > time::Duration::from_secs(10) {
                        self.in_sleep = true;
                    }
                }
                None => self.last_active = Some(Instant::now()),
            }
        } else {
            self.last_active = Some(Instant::now());
        }
        // This frame is the last before the sleep: the counter says so, rather
        // than hold the rate it had (the owner saw "60" at 0 fps).
        self.task_app.set_idle(self.in_sleep);

        let surface_view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        // --- Run one egui frame ---
        // Set the viewport's fullscreen flag before the pass runs (unchanged behaviour: this
        // mutates the persisted winit input, taking effect on the next input take).
        let is_fullscreen = self
            .window
            .as_ref()
            .and_then(|w| w.fullscreen().map(|_| true))
            .unwrap_or(false);

        let root_id = egui::viewport::ViewportId::ROOT;
        let info = state.egui_winit_state.egui_input_mut().viewports.entry(root_id).or_default();
        info.fullscreen = Some(is_fullscreen);

        // egui 0.35 replaces the `begin_pass` + `end_pass` pair with `run_ui`, which builds the
        // root `&mut Ui` the panels now attach to (and does the panel/hit-test bookkeeping the old
        // path did). `max_passes` is pinned to 1 in `AppState::new`, so this stays single-pass like
        // the old loop. The context is an `Arc` handle; cloning it frees the borrow of `state` so
        // the closure can take `&mut self.task_app`.
        let egui_ctx = state.context().clone();
        let task_app = &mut self.task_app;
        let pass_began = Instant::now();
        let full_output = egui_ctx.run_ui(raw_input, |ui| {
            task_app.ui(ui);
        });
        let pass = pass_began.elapsed();
        // Capture exclusion follows Settings → SYNC's sheets (DEV-PAIR-001): a
        // flag compared once a frame, applied before this frame is presented.
        if let Some(window) = self.window.as_ref() {
            self.task_app.apply_capture_exclusion(window);
        }

        // egui reports the points-per-pixel it actually laid the frame out with
        // (window scale factor × egui's zoom factor). Feeding that same value to
        // the renderer is what keeps the drawn size matched to the surface on a
        // HiDPI display; deriving it separately lets the two drift apart.
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [state.surface_config.width, state.surface_config.height],
            pixels_per_point: full_output.pixels_per_point,
        };

        let mut actions_requested: Vec<ActionRequested> = vec![];
        let egui_ctx = state.context().clone();
        let window = &self.window.as_ref().unwrap();

        for (id, output) in full_output.viewport_output.into_iter() {
            // First, let egui_winit process most commands (it mutates ViewportInfo and calls Window APIs).
            if let Some(viewport_info) = state.egui_winit_state.egui_input_mut().viewports.get_mut(&id) {
                egui_winit::process_viewport_commands(
                    &egui_ctx,
                    viewport_info,
                    output.commands,
                    &window,
                    &mut actions_requested,
                );
                if viewport_info.events.iter().any(|e| matches!(e, egui::ViewportEvent::Close)) {
                    event_loop.exit();
                }
            }
        }

        // Handle platform output first (mutable borrow)
        state.egui_winit_state.handle_platform_output(window, full_output.platform_output);

        // Tessellate shapes (immutable borrow). Tessellating at the same
        // points-per-pixel the frame was laid out with keeps glyph rasterization
        // and anti-aliasing sharp at any DPI.
        let ctx = state.context();
        let paint_jobs = ctx.tessellate(full_output.shapes, full_output.pixels_per_point);

        #[cfg(debug_assertions)]
        let repaint_reasons = {
            let causes = ctx.repaint_causes();
            let reasons = causes.clone();
            reasons
        };

        // Upload GPU textures
        for (id, delta) in &full_output.textures_delta.set {
            state.egui_wgpu_renderer.update_texture(&state.device, &state.queue, *id, delta);
        }

        // Update vertex/index buffers
        state.egui_wgpu_renderer.update_buffers(&state.device, &state.queue, &mut encoder, &paint_jobs, &screen_descriptor);

        // --- Scoped render pass ---
        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui main render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface_view,
                    resolve_target: None,
                    ops: egui_wgpu::wgpu::Operations {
                        load: LoadOp::Clear(Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }),
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            state.egui_wgpu_renderer.render(&mut rpass.forget_lifetime(), &paint_jobs, &screen_descriptor);
        } // rpass dropped here

        // --- Submit encoder and present ---
        state.queue.submit(Some(encoder.finish()));
        surface_texture.present();
        self.task_app.frame_presented(Instant::now());

        // Free old textures after submission
        for tex_id in full_output.textures_delta.free {
            state.egui_wgpu_renderer.free_texture(&tex_id);
        }

        if let Some(log) = self.frame_log.as_mut() {
            log.frame(self.redraw_cause, self.window_is_focused, self.cursor_inside_window, began.elapsed(), pass, self.task_app.scroll_readings());
        }
        self.redraw_cause = "other";

        #[cfg(debug_assertions)] {
            self.repaint_debugger_count += 1;
            if self.repaint_debugger_count >= 50 {
                self.repaint_debugger_count = 0;
                for reason in repaint_reasons {
                    println!("reason for repainting: {}", reason);
                }
            }
        }
    }

    /// Build the window attributes: title, icon, size, and the position that
    /// centres the window on the configured monitor.
    ///
    /// All the geometry here is done in **physical** pixels. `window_size_startup`
    /// is a logical size (that's what the Settings UI shows), so it is scaled by
    /// the target monitor's scale factor before being compared against the
    /// monitor's physical rect. Mixing the two — as the earlier version did —
    /// pushed the window off-screen on any HiDPI display (a 2× Retina monitor
    /// made the window twice as wide as the centring maths assumed).
    fn window_attributes(&mut self, event_loop: &ActiveEventLoop) -> winit::window::WindowAttributes {
        self.task_app.monitor_options = event_loop
            .available_monitors()
            .flat_map(|m| m.name())
            .collect();

        // Prefer the configured monitor, else the primary, else the first one
        // winit reports. All three can be absent (headless / Wayland without the
        // right protocol), in which case we simply don't set a position and let
        // the compositor place the window.
        let target_monitor = event_loop
            .available_monitors()
            .find(|m| m.name().as_deref() == Some(self.selected_monitor_name.as_str()))
            .or_else(|| event_loop.primary_monitor())
            .or_else(|| event_loop.available_monitors().next());

        let window_title = format!("TaskDeck    -   Ver.{}", env!("BUILD_DATE"));

        let icon_data = window_icon();

        let mut attributes = Window::default_attributes()
            .with_title(window_title)
            .with_window_icon(icon_data.clone())
            .with_inner_size(LogicalSize::new(
                self.window_size_startup[0],
                self.window_size_startup[1],
            ))
            .with_min_inner_size(LogicalSize::new(200.0, 200.0))
            .with_active(false);

        // Windows keeps a separate taskbar icon; every other platform takes the
        // window icon (or, on macOS, the bundle icon) and has no such setter.
        #[cfg(windows)]
        {
            attributes = attributes.with_taskbar_icon(icon_data);
        }

        if let Some(monitor) = target_monitor {
            let scale = monitor.scale_factor();
            let monitor_position = monitor.position();
            let monitor_size = monitor.size();

            let window_width = (self.window_size_startup[0] as f64 * scale) as i32;
            let window_height = (self.window_size_startup[1] as f64 * scale) as i32;

            attributes = attributes.with_position(PhysicalPosition::new(
                monitor_position.x + (monitor_size.width as i32 - window_width) / 2,
                monitor_position.y + (monitor_size.height as i32 - window_height) / 2,
            ));
        }

        attributes
    }
}

/// Decode the embedded PNG into a winit icon. A failure here is cosmetic — the
/// window just gets the platform default — so it must not abort startup the way
/// the old `unwrap()` pair did.
#[cfg(feature = "desk")]
fn window_icon() -> Option<winit::window::Icon> {
    let image = image::load_from_memory_with_format(
        include_bytes!("../icon.png"),
        image::ImageFormat::Png,
    )
    .ok()?
    .into_rgba8();
    let (width, height) = image.dimensions();
    winit::window::Icon::from_rgba(image.into_raw(), width, height).ok()
}

#[cfg(feature = "desk")]
impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = self.window_attributes(event_loop);
        let window = event_loop.create_window(attributes).unwrap();
        pollster::block_on(self.set_window(window));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        // The frame log's wheel lines (v2.0.1), taken before egui: it keeps a
        // wheel event over the window to itself, and the match below never
        // sees one.
        if let WindowEvent::MouseWheel { delta, phase, .. } = &event
            && let Some(log) = self.frame_log.as_mut()
        {
            log.wheel(*delta, *phase);
        }
        if let Some(state) = self.state.as_mut() {
            // let egui render to process the event first
            let resp = state
                .egui_winit_state
                .on_window_event(self.window.as_ref().unwrap(), &event);

            if resp.consumed {
                return;
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                #[cfg(debug_assertions)] {
                    eprintln!("The close button was pressed; stopping");
                }
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                self.handle_resized(new_size.width, new_size.height);
                self.wake("resized");
            }
            WindowEvent::Moved(_) => self.read_display_rate(),
            // Moving the window to a monitor with a different DPI (or changing the
            // display scale) only requires reconfiguring the surface to the new
            // physical size. egui's own points-per-pixel is re-read from the window
            // by `egui-winit` every frame, so it must *not* be pushed back into the
            // context here: `set_pixels_per_point` sets egui's zoom factor, which is
            // then multiplied by the native scale factor again — on a 2× display
            // that squared to 4×, and the UI was laid out for a quarter of the
            // window. (Invisible on a 1× Windows display, where the factor is 1 and
            // this event never fires.)
            WindowEvent::ScaleFactorChanged { mut inner_size_writer, .. } => {
                self.read_display_rate();
                let physical_size = self.window.as_ref().unwrap().inner_size();

                if let Some(state) = self.state.as_mut() {
                    state.resize_surface(physical_size.width, physical_size.height);
                }

                // Optionally, request the inner size (to affirm this size)
                let _ = inner_size_writer.request_inner_size(physical_size);
            }
            WindowEvent::Focused(focused) => {
                if focused && !self.window_is_focused {
                    self.task_app.on_focus_gained();
                }
                self.window_is_focused = focused;
                self.cursor_inside_window = focused;
                self.wake("focus");
            }
            WindowEvent::RedrawRequested => {
                if leave_redraw_to_pacing(cfg!(target_os = "macos"), self.redraw_at, Instant::now()) {
                    if let Some(log) = self.frame_log.as_mut() {
                        let at = log.start.elapsed().as_secs_f64() * 1000.0;
                        log.line(format_args!("{at:.3} early-redraw-left-to-the-pacing"));
                    }
                    return;
                }
                self.handle_redraw(event_loop);

                if !self.in_sleep && !self.occluded {
                    self.sleep_wake_at = None;
                    self.schedule_next_frame(event_loop);
                } else if self.in_sleep && !self.occluded {
                    self.arm_change_wake(event_loop);
                }
            }
            WindowEvent::CursorEntered { .. } | WindowEvent::CursorMoved { .. } => {
                self.cursor_inside_window = true;
                self.wake("input");
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor_inside_window = false;
                self.wake("input");
            }
            // Hidden (macOS says so; a hidden window there is given no
            // drawable, and asking for one waits up to a second): no frames
            // until it is shown again.
            WindowEvent::Occluded(hidden) => {
                self.occluded = hidden;
                if !hidden {
                    self.in_sleep = false;
                    self.last_active = None;
                    self.redraw_cause = "shown";
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                }
            }
            _ => (),
        }
    }

    // A frame cap's timer going off: the frame it deferred is due. Back to
    // plain waiting first, so a wake that turns out to be the last one (the
    // app fell asleep meanwhile) does not leave a stale deadline armed.
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if !matches!(cause, StartCause::ResumeTimeReached { .. }) {
            return;
        }
        if self.redraw_at.take().is_some() {
            event_loop.set_control_flow(ControlFlow::Wait);
            if !self.in_sleep {
                if let Some(window) = self.window.as_ref() {
                    self.redraw_cause = "timer";
                    window.request_redraw();
                }
            }
        }
        // Asleep, and the screen reads differently now: one frame, then the
        // sleep goes on (the frame arms the next change).
        if self.in_sleep && self.sleep_wake_at.is_some_and(|at| Instant::now() >= at) {
            self.sleep_wake_at = None;
            event_loop.set_control_flow(ControlFlow::Wait);
            if !self.occluded
                && let Some(window) = self.window.as_ref()
            {
                self.redraw_cause = "change";
                window.request_redraw();
            }
        }
    }

    // The weather and calendar threads and the device runtime all wake the UI
    // this way. What they bring is taken in *here* rather than only inside the
    // frame, so it lands while the window is minimized or asleep —
    // `handle_redraw` returns before running the frame in both of those
    // states. Nothing it does needs egui.
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: ()) {
        self.task_app.take_background_changes();
        // A paced loop shows it on its next frame. One asleep draws one frame
        // for it and sleeps on (v2.0.1: this asked for frames whatever the
        // loop was doing, past the cap).
        if self.in_sleep
            && !self.occluded
            && let Some(window) = self.window.as_ref()
        {
            self.redraw_cause = "wake";
            window.request_redraw();
        }
    }

    // Called once when the event loop is shutting down (Quit button, window close,
    // etc.). Flush any buffered state so notepad edits made right before exit are
    // not lost. Note: this does not run on a hard kill or on panic (panic = abort).
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.task_app.shutdown();
        if let Some(log) = self.frame_log.as_mut() {
            log.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> Config {
        Config {
            start_in_fullscreen: true,
            coordinates: [60.17, 24.94],
            background: "pic.png".to_string(),
            enable_fps_counter: false,
            window_size_startup: [1280.0, 720.0],
            calendar_weeks_to_show: 100,
            selected_monitor_name: "Main".to_string(),
            selected_colorscheme_id: 3,
            three_day_weather: true,
            background_image_tint_percent: 30,
            background_blur_percent: BACKGROUND_BLUR_DEFAULT,
            background_light_percent: BACKGROUND_LIGHT_DEFAULT,
            ui_scale_percent: UI_SCALE_AUTO,
            frame_cap_fps: FRAME_CAP_AUTO,
            presentation: PRESENTATION_DEFAULT,
            trial_layout: TrialLayout::Current,
            trial_font: TrialFont::Current,
            trial_glow: TrialGlow::Off,
            trial_text: TrialText::Light,
            trial_steady_cards: false,
            trial_panes: false,
            trial_neon: false,
            trial_skin: TrialSkin::Glass,
            day_window: DAY_WINDOW_DEFAULT,
        }
    }

    /// r-7: twice the display's rate, within the bounds; 120 when unknown.
    #[test]
    fn the_auto_cap_is_twice_the_display() {
        assert_eq!(auto_frame_cap(Some(60_000)), 120);
        assert_eq!(auto_frame_cap(Some(59_940)), 120);
        assert_eq!(auto_frame_cap(Some(144_000)), 288);
        assert_eq!(auto_frame_cap(Some(120_000)), 240);
        assert_eq!(auto_frame_cap(Some(240_000)), FRAME_CAP_MAX);
        assert_eq!(auto_frame_cap(Some(5_000)), FRAME_CAP_MIN);
        assert_eq!(auto_frame_cap(Some(0)), 120);
        assert_eq!(auto_frame_cap(None), 120);
        assert_eq!(effective_frame_cap(FRAME_CAP_AUTO, 288), 288);
        assert_eq!(effective_frame_cap(FRAME_CAP_UNCAPPED, 288), FRAME_CAP_UNCAPPED);
        assert_eq!(effective_frame_cap(90, 288), 90);
        assert_eq!(clamp_frame_cap(FRAME_CAP_AUTO), FRAME_CAP_AUTO);
    }

    /// r-7's cutover: every file today's and the older builds wrote reads on,
    /// an old `0` (the old default, written into every file) as auto.
    /// v2.0.1: one pacing path. The rate asked for: the cap, half of it (at
    /// least 30) for a window not in use, the display's own under vsync and,
    /// at that rate, nothing asked (the display keeps the beat).
    #[test]
    fn the_loop_paces_slower_unattended_and_leaves_vsync_to_the_display() {
        // Low latency, the owner's 144 Hz screen: the auto cap of 288.
        assert_eq!(paced_fps(288, 144, false, true), 288);
        assert_eq!(paced_fps(288, 144, false, false), 144, "half, unattended");
        assert_eq!(paced_fps(FRAME_CAP_UNCAPPED, 144, false, true), FRAME_CAP_UNCAPPED);
        assert_eq!(paced_fps(FRAME_CAP_UNCAPPED, 144, false, false), 72, "uncapped unattended: half the display's");
        assert_eq!(paced_fps(FRAME_CAP_UNCAPPED, 0, false, false), FRAME_CAP_UNKNOWN_DISPLAY / 2);
        assert_eq!(paced_fps(40, 60, false, false), 30, "at least 30");
        assert_eq!(paced_fps(20, 60, false, false), 20, "never more than in use");
        // Vsync, the Mac's 120 Hz: the display paces, unattended half of it by the timer.
        assert_eq!(paced_fps(240, 120, true, true), FRAME_CAP_UNCAPPED);
        assert_eq!(paced_fps(FRAME_CAP_UNCAPPED, 120, true, true), FRAME_CAP_UNCAPPED);
        assert_eq!(paced_fps(240, 120, true, false), 60);
        assert_eq!(paced_fps(60, 120, true, true), 60, "a cap under the display's rate is kept");
        assert_eq!(paced_fps(240, 0, true, true), 240, "a display that does not say: the cap, and Fifo blocks at its rate");
    }

    /// v2.0.1: a frame is due on a fixed beat from the last due time, at once
    /// when uncapped, and the beat starts again after a late frame instead of
    /// a burst.
    #[test]
    fn frames_come_on_a_fixed_beat() {
        let t0 = std::time::Instant::now();
        let ms = |n: u64| std::time::Duration::from_micros(n * 1000);
        let period = std::time::Duration::from_secs_f64(1.0 / 125.0);
        assert_eq!(next_frame_due(None, t0, 125), Some(t0 + period));
        // Finished 2 ms into an 8 ms slot: the next is due on the beat, not 8 ms from now.
        assert_eq!(next_frame_due(Some(t0), t0 + ms(2), 125), Some(t0 + period));
        // Finished past its slot: at once, and the beat starts again from there.
        assert_eq!(next_frame_due(Some(t0), t0 + ms(20), 125), None);
        assert_eq!(next_frame_due(Some(t0 + ms(5)), t0 + ms(20), 125), None);
        assert_eq!(next_frame_due(Some(t0), t0, FRAME_CAP_UNCAPPED), None, "uncapped: at once");
    }

    /// v2.0.1: the frame log's line for a wheel event, and the card
    /// animation's scroll speed and intensity on each frame's line.
    #[test]
    fn the_frame_log_has_the_wheel_and_the_animation_s_readings() {
        assert_eq!(wheel_log_line(12.5, "line", 0.0, -1.0, "moved"), "12.500 wheel line x=0.00 y=-1.00 phase=moved");
        assert_eq!(wheel_log_line(3.25, "pixel", 0.0, 37.5, "started"), "3.250 wheel pixel x=0.00 y=37.50 phase=started");
        assert_eq!(
            frame_log_line(8.0, "timer", (true, false), (900, 400), (1234.4, 0.1)),
            "8.000 timer focused=1 cursor=0 us=900 pass_us=400 v=1234 i=0.10"
        );
    }

    /// v2.0.1: the frame log's summary. Three notches 16 ms apart; the
    /// animation reads a speed of up to 3,200 points a second and drops its
    /// intensity, which is back at full speed 568 ms after the last notch.
    #[test]
    fn the_frame_log_sums_up_a_scroll() {
        assert_eq!(ScrollSummary::default().lines()[4], "# from a scroll's last wheel event to rows at full speed again (ms): none");
        let mut summary = ScrollSummary::default();
        let mut at = 0.0_f64;
        while at <= 800.0 {
            if [0.0, 16.0, 32.0].contains(&at) {
                summary.wheel(at, true, -1.0);
            }
            let velocity = if at <= 32.0 { 100.0 * at as f32 } else { 0.0 };
            let intensity = if at < 600.0 { 0.1 } else { 2.5 };
            summary.frame(at, velocity, intensity);
            at += 8.0;
        }
        assert_eq!(
            summary.lines(),
            [
                "# summary: 101 frames; 3 wheel events (3 in lines, 0 in pixels)",
                "# wheel amount per event, in its unit: median 1.00, p90 1.00, max 1.00",
                "# gap between a scroll's wheel events (ms): median 16.0, p90 16.0, max 16.0",
                "# scrolls: 1; top scroll speed (points a second): median 3200, p90 3200, max 3200",
                "# from a scroll's last wheel event to rows at full speed again (ms): median 568, p90 568, max 568",
            ]
        );
    }

    /// v2.0.1: on macOS a redraw that comes before the paced frame is left to
    /// that frame (the owner's Mac ran 380 to 440 frames a second at a cap of
    /// 63); on the other systems every redraw is drawn, as before.
    #[test]
    fn an_early_redraw_is_left_to_the_pacing_on_the_mac_only() {
        let t0 = std::time::Instant::now();
        let due = Some(t0 + std::time::Duration::from_millis(10));
        assert!(leave_redraw_to_pacing(true, due, t0), "macOS, before the paced frame");
        assert!(!leave_redraw_to_pacing(true, due, t0 + std::time::Duration::from_millis(10)), "macOS, at the paced frame");
        assert!(!leave_redraw_to_pacing(true, None, t0), "macOS, nothing paced");
        assert!(!leave_redraw_to_pacing(false, due, t0), "the PC and Linux draw it, as before");
    }

    /// v2.0.1: a scale set on the slider goes on to 200% (at most 100%, a
    /// 2560-pixel screen at 100% display scaling was not filled); the
    /// automatic fit still stops at 100%, so a window that fits itself looks
    /// as it did.
    #[test]
    fn a_set_scale_goes_to_twice_the_design_and_the_fit_to_the_design() {
        assert_eq!(clamp_ui_scale_percent(150), 150);
        assert_eq!(clamp_ui_scale_percent(250), 200);
        assert_eq!(clamp_ui_scale_percent(10), UI_SCALE_MIN);
        assert_eq!(clamp_ui_scale_percent(UI_SCALE_AUTO), UI_SCALE_AUTO);
        assert_eq!(UI_SCALE_FIT_MAX, 100);
    }

    /// v2.0.1: low latency takes Mailbox where offered, then Immediate, then
    /// Fifo; vsync is always Fifo.
    #[cfg(feature = "desk")]
    #[test]
    fn the_present_mode_follows_the_presentation_and_what_is_offered() {
        use wgpu::PresentMode::{Fifo, FifoRelaxed, Immediate, Mailbox};
        let all = [Immediate, Mailbox, Fifo, FifoRelaxed];
        assert_eq!(present_mode_for(Presentation::LowLatency, &all), Mailbox);
        assert_eq!(present_mode_for(Presentation::LowLatency, &[Immediate, Fifo]), Immediate, "Metal: no Mailbox");
        assert_eq!(present_mode_for(Presentation::LowLatency, &[Fifo]), Fifo);
        assert_eq!(present_mode_for(Presentation::Vsync, &all), Fifo);
    }

    /// v2.0.1: the file's `present_mode`, and the platform's default.
    #[test]
    fn the_presentation_reads_and_writes() {
        let read = |text: &str| config_from(&parse_config_text(text)).presentation;
        assert_eq!(read("present_mode = \"vsync\"\n"), Presentation::Vsync);
        assert_eq!(read("present_mode = \"low_latency\"\n"), Presentation::LowLatency);
        assert_eq!(read(""), PRESENTATION_DEFAULT);
        assert_eq!(read("present_mode = \"sideways\"\n"), PRESENTATION_DEFAULT);
        for p in [Presentation::Vsync, Presentation::LowLatency] {
            assert_eq!(presentation_from(Some(presentation_to_file(p))), p);
        }
        assert_eq!(PRESENTATION_DEFAULT == Presentation::Vsync, cfg!(target_os = "macos"));
    }

    /// v2.0.1: the trial layout; today's unless the file says otherwise, and F8's order.
    #[test]
    fn the_trial_layout_reads_writes_and_cycles() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_layout;
        assert_eq!(read(""), TrialLayout::Current, "no key: today's main screen");
        assert_eq!(read("trial_layout = \"a\"\n"), TrialLayout::A);
        assert_eq!(read("trial_layout = \"b\"\n"), TrialLayout::B);
        assert_eq!(read("trial_layout = \"z\"\n"), TrialLayout::Current);
        for layout in [TrialLayout::Current, TrialLayout::A, TrialLayout::B] {
            assert_eq!(trial_layout_from(Some(trial_layout_to_file(layout))), layout);
        }
        assert_eq!(TrialLayout::Current.next(), TrialLayout::A);
        assert_eq!(TrialLayout::A.next(), TrialLayout::B);
        assert_eq!(TrialLayout::B.next(), TrialLayout::Current);
    }

    /// v2.0.1: the trial font; today's faces unless the file says otherwise, and F9's order.
    #[test]
    fn the_trial_font_reads_writes_and_cycles() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_font;
        assert_eq!(read(""), TrialFont::Current, "no key: today's faces");
        assert_eq!(read("trial_font = \"lexend\"\n"), TrialFont::Lexend);
        assert_eq!(read("trial_font = \"atkinson\"\n"), TrialFont::Atkinson);
        assert_eq!(read("trial_font = \"comic\"\n"), TrialFont::Current);
        assert_eq!(read("trial_font = \"mixed\"\n"), TrialFont::Mixed);
        for font in TrialFont::ALL {
            assert_eq!(trial_font_from(Some(trial_font_to_file(font))), font);
        }
        assert_eq!(TrialFont::Current.next(), TrialFont::Lexend);
        assert_eq!(TrialFont::Lexend.next(), TrialFont::Atkinson);
        assert_eq!(TrialFont::Atkinson.next(), TrialFont::Mixed);
        assert_eq!(TrialFont::Mixed.next(), TrialFont::Plex);
        assert_eq!(TrialFont::B612.next(), TrialFont::ZillaSlab, "on to the second batch");
        assert_eq!(TrialFont::SairaCondensed.next(), TrialFont::Current, "round to today's");
        assert_eq!(read("trial_font = \"space-grotesk\"\n"), TrialFont::SpaceGrotesk);
        assert_eq!(read("trial_font = \"vt323\"\n"), TrialFont::Vt323);
        for font in TrialFont::ALL {
            assert_eq!(font.next().prev(), font, "Shift+F9 goes back: {font:?}");
        }
        let mut styles: Vec<&str> = TrialFont::ALL[10..].iter().map(|f| f.style()).collect();
        styles.sort_unstable();
        styles.dedup();
        assert_eq!(styles.len(), 10, "the second batch is one face of each kind");
    }

    /// Asleep, the app draws one frame just after the screen next reads
    /// differently, and none when nothing is coming.
    #[test]
    fn an_asleep_app_wakes_once_for_the_next_change() {
        use chrono::TimeZone;
        let wall = chrono::Local.with_ymd_and_hms(2026, 12, 16, 9, 30, 0).single().unwrap();
        let now = std::time::Instant::now();
        let at_ten = wall + chrono::Duration::minutes(30);
        assert_eq!(change_wake(Some(at_ten), wall, now), Some(now + std::time::Duration::from_secs(30 * 60) + CHANGE_MARGIN));
        assert_eq!(change_wake(None, wall, now), None, "nothing coming: no timer");
        assert_eq!(change_wake(Some(wall - chrono::Duration::minutes(1)), wall, now), None, "past: no timer");
    }

    #[test]
    fn the_card_motion_reads_and_writes() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_steady_cards;
        assert!(!read(""), "no key: as before");
        assert!(read("trial_card_motion = \"steady\"\n"));
        assert!(!read("trial_card_motion = \"before\"\n"));
        assert!(!read("trial_card_motion = \"wobbly\"\n"));
        for steady in [false, true] {
            assert_eq!(trial_card_motion_from(Some(trial_card_motion_to_file(steady))), steady);
        }
    }

    #[test]
    fn the_skin_reads_writes_and_switches() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_skin;
        assert_eq!(read(""), TrialSkin::Glass, "no key: today's glass");
        assert_eq!(read("trial_skin = \"passe-partout\"\n"), TrialSkin::PassePartout);
        assert_eq!(read("trial_skin = \"bevel-deluxe\"\n"), TrialSkin::BevelDeluxe);
        assert_eq!(read("trial_skin = \"leadlight\"\n"), TrialSkin::Leadlight);
        assert_eq!(read("trial_skin = \"console\"\n"), TrialSkin::Console);
        assert_eq!(read("trial_skin = \"velvet\"\n"), TrialSkin::Glass, "unknown: glass");
        for skin in TrialSkin::ALL {
            assert_eq!(trial_skin_from(Some(trial_skin_to_file(skin))), skin);
            assert_eq!(skin.next().prev(), skin, "Shift+F4 undoes F4");
            assert_eq!(TrialSkin::ALL.iter().filter(|s| **s == skin).count(), 1, "listed once");
        }
        // F4 goes through every skin and comes back to the first.
        let mut seen = vec![TrialSkin::Glass];
        for _ in 1..TrialSkin::ALL.len() {
            seen.push(seen[seen.len() - 1].next());
        }
        assert_eq!(seen, TrialSkin::ALL);
        assert_eq!(seen[seen.len() - 1].next(), TrialSkin::Glass, "and back to the first");
        assert_eq!(TrialSkin::Glass.next(), TrialSkin::PassePartout);
    }

    #[test]
    fn the_panes_and_the_neon_read_and_write() {
        let read = |text: &str| {
            let config = config_from(&parse_config_text(text));
            (config.trial_panes, config.trial_neon)
        };
        assert_eq!(read(""), (false, false), "no key: both off");
        assert_eq!(read("trial_panes = \"on\"\n"), (true, false));
        assert_eq!(read("trial_neon = \"on\"\n"), (false, true));
        assert_eq!(read("trial_panes = \"on\"\ntrial_neon = \"on\"\n"), (true, true));
        assert_eq!(read("trial_panes = \"bright\"\ntrial_neon = \"off\"\n"), (false, false), "unknown: off");
        for on in [false, true] {
            assert_eq!(trial_switch_from(Some(trial_switch_to_file(on))), on);
        }
    }

    #[test]
    fn the_trial_text_reads_writes_and_cycles() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_text;
        assert_eq!(read(""), TrialText::Light, "no key: light hinting, the fix");
        assert_eq!(read("trial_text = \"egui\"\n"), TrialText::Egui);
        assert_eq!(read("trial_text = \"soft\"\n"), TrialText::Soft);
        assert_eq!(read("trial_text = \"blurry\"\n"), TrialText::Light);
        for text in [TrialText::Egui, TrialText::Light, TrialText::Soft] {
            assert_eq!(trial_text_from(Some(trial_text_to_file(text))), text);
        }
        assert_eq!(TrialText::Egui.next(), TrialText::Light);
        assert_eq!(TrialText::Light.next(), TrialText::Soft);
        assert_eq!(TrialText::Soft.next(), TrialText::Egui);
    }

    /// v2.0.1: the glow trial; off unless the file says otherwise, and F10's order.
    #[test]
    fn the_trial_glow_reads_writes_and_cycles() {
        let read = |text: &str| config_from(&parse_config_text(text)).trial_glow;
        assert_eq!(read(""), TrialGlow::Off, "no key: no glow");
        assert_eq!(read("trial_glow = \"soft\"\n"), TrialGlow::Soft);
        assert_eq!(read("trial_glow = \"strong\"\n"), TrialGlow::Strong);
        assert_eq!(read("trial_glow = \"medium\"\n"), TrialGlow::Medium);
        assert_eq!(read("trial_glow = \"neon\"\n"), TrialGlow::Off);
        for glow in [TrialGlow::Off, TrialGlow::Soft, TrialGlow::Medium, TrialGlow::Strong] {
            assert_eq!(trial_glow_from(Some(trial_glow_to_file(glow))), glow);
        }
        assert_eq!(TrialGlow::Off.next(), TrialGlow::Soft);
        assert_eq!(TrialGlow::Soft.next(), TrialGlow::Medium);
        assert_eq!(TrialGlow::Medium.next(), TrialGlow::Strong);
        assert_eq!(TrialGlow::Strong.next(), TrialGlow::Off);
    }

    #[test]
    fn the_frame_cap_reads_old_and_new_files() {
        let read = |text: &str| config_from(&parse_config_text(text)).frame_cap_fps;
        assert_eq!(read("frame_cap_fps = 0\n"), FRAME_CAP_AUTO, "the old default");
        assert_eq!(read("frame_cap_fps = 90\n"), 90, "an old number is kept");
        assert_eq!(read("frame_cap_fps = 5000\n"), FRAME_CAP_MAX);
        assert_eq!(read("background = \"x\"\n"), FRAME_CAP_AUTO, "no key at all (the older main build)");
        assert_eq!(read(""), FRAME_CAP_AUTO);
        assert_eq!(read("frame_cap_mode = \"auto\"\nframe_cap_fps = 0\n"), FRAME_CAP_AUTO);
        assert_eq!(read("frame_cap_mode = \"auto\"\nframe_cap_fps = 90\n"), FRAME_CAP_AUTO);
        assert_eq!(read("frame_cap_mode = \"uncapped\"\nframe_cap_fps = 0\n"), FRAME_CAP_UNCAPPED);
        assert_eq!(read("frame_cap_mode = \"fixed\"\nframe_cap_fps = 75\n"), 75);
        assert_eq!(read("frame_cap_mode = \"fixed\"\nframe_cap_fps = 0\n"), FRAME_CAP_AUTO, "fixed with no number");
        assert_eq!(read("frame_cap_mode = \"sideways\"\nframe_cap_fps = 75\n"), 75, "an unknown mode reads as none");
        for setting in [FRAME_CAP_AUTO, FRAME_CAP_UNCAPPED, 15, 75, 360] {
            let (mode, fps) = frame_cap_to_file(setting);
            assert_eq!(read(&format!("frame_cap_mode = \"{mode}\"\nframe_cap_fps = {fps}\n")), setting, "{setting} round-trips");
        }
    }

    #[test]
    fn write_normalized_config_writes_the_frame_cap_mode() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("userconfig.toml");
        fs::write(&path, "frame_cap_fps = 0\n").unwrap();
        let config = get_check_and_set_config(&path);
        assert_eq!(config.frame_cap_fps, FRAME_CAP_AUTO);
        let doc = fs::read_to_string(&path).unwrap().parse::<toml_edit::DocumentMut>().unwrap();
        assert_eq!(doc["frame_cap_mode"].as_str(), Some("auto"));
        assert_eq!(doc["frame_cap_fps"].as_integer(), Some(0));
        assert_eq!(get_check_and_set_config(&path).frame_cap_fps, FRAME_CAP_AUTO, "and reads back as auto");
    }

    #[test]
    fn the_day_window_is_two_whole_hours_six_apart() {
        let read = |text: &str| config_from(&parse_config_text(text)).day_window;
        assert_eq!(read(""), [8, 24], "missing: 08 to 24");
        assert_eq!(read("day_window = [6, 22]\n"), [6, 22]);
        assert_eq!(read("day_window = [0, 24]\n"), [0, 24]);
        for wrong in ["[10, 15]", "[8, 25]", "[22, 6]", "[-1, 20]", "[8]", "[8.5, 20]", "\"early\"", "[4294967295, 24]"] {
            assert_eq!(read(&format!("day_window = {wrong}\n")), [8, 24], "{wrong}");
        }
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("userconfig.toml");
        fs::write(&path, "day_window = [7, 23]\n").unwrap();
        assert_eq!(get_check_and_set_config(&path).day_window, [7, 23]);
        assert_eq!(get_check_and_set_config(&path).day_window, [7, 23], "and is written back as it is");
    }

    #[test]
    fn frame_cap_keeps_the_uncapped_sentinel_and_clamps_the_rest() {
        assert_eq!(clamp_frame_cap(0), FRAME_CAP_UNCAPPED);
        assert_eq!(clamp_frame_cap(1), FRAME_CAP_MIN);
        assert_eq!(clamp_frame_cap(60), 60);
        assert_eq!(clamp_frame_cap(10_000), FRAME_CAP_MAX);
    }

    #[test]
    fn parse_config_bool_only_true_for_real_truthy_values() {
        for t in ["true", "TRUE", " True ", "1", "yes", "on"] {
            assert!(parse_config_bool(t), "{t:?} should parse true");
        }
        // The old contains("t") heuristic wrongly returned true for these.
        for f in ["false", "east", "set", "", "0", "no", "off"] {
            assert!(!parse_config_bool(f), "{f:?} should parse false");
        }
    }

    #[test]
    fn a_broken_file_with_a_lone_quote_is_read_not_a_crash() {
        // An unclosed string is the typo that breaks the TOML and sends the
        // file down the line-by-line fallback — where a value that is one
        // quote character used to be sliced as `1..0`. The rest of the file
        // is still read; the broken line is skipped.
        let broken = "three_day_weather = \"\nselected_colorscheme_id = 4\nbackground = '\n";
        let config = config_from(&parse_config_text(broken));
        assert_eq!(config.selected_colorscheme_id, 4);
        assert!(!config.three_day_weather);
        assert_eq!(config.background, "");
    }

    #[test]
    fn a_float_pair_that_is_not_a_number_falls_back() {
        // `nan` and `inf` are floats to TOML and to `parse::<f32>`, and a
        // window of no size or a place at no latitude is nothing to start
        // from.
        let text = "window_size_startup = [nan, 720.0]\ncoordinates = [inf, 24.94]\n";
        let config = config_from(&parse_config_text(text));
        assert_eq!(config.window_size_startup, [1280.0, 720.0]);
        assert_eq!(config.coordinates, [0.0, 0.0]);
    }

    #[test]
    fn write_normalized_config_preserves_comments_and_writes_typed_values() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("userconfig.toml");

        // A file with a user comment and a *stringified* number, as the old buggy
        // runtime setters used to write.
        fs::write(&path, "# keep me\ncalendar_weeks_to_show = \"100\"\n").unwrap();

        write_normalized_config(&path, &sample_config());

        let written = fs::read_to_string(&path).unwrap();
        // The comment survives (the old `toml::to_string` rewrite dropped it).
        assert!(written.contains("# keep me"), "comment lost:\n{written}");

        // Values come back with their real TOML types, not as quoted strings.
        let doc = written.parse::<toml_edit::DocumentMut>().unwrap();
        assert_eq!(doc["calendar_weeks_to_show"].as_integer(), Some(100));
        assert_eq!(doc["selected_colorscheme_id"].as_integer(), Some(3));
        assert_eq!(doc["background_image_tint_percent"].as_integer(), Some(30));
        assert_eq!(doc["start_in_fullscreen"].as_bool(), Some(true));
        assert!(doc["coordinates"].is_array(), "coordinates should be an array");
        assert!(doc["window_size_startup"].is_array(), "window size should be an array");
    }
}
pub mod archive;
// The desktop's clock: the system's, or a moment to test with.
pub mod clock;
pub mod tasks;
// The window and everything that only it needs. Behind `desk` so the library
// can be built and tested without a graphics toolkit — see Cargo.toml.
#[cfg(feature = "desk")]
pub mod ui;
// The text field every SYNC secret is typed into (no undo copies, no clipboard).
#[cfg(feature = "desk")]
pub mod secret_field;
pub mod utilities;
// The forecast. Not behind `desk`: the fetch, the report and the symbol table
// are plain data, and only the toolkit's own `ImageSource` inside it is
// feature-gated.
pub mod weather;
#[cfg(feature = "desk")]
pub mod calendarwidgets;
// The glow trial (v2.0.1): halos behind text, shadows behind panels.
#[cfg(feature = "desk")]
pub mod glow;
// The neon cards trial (v2.0.1): each card dark glass lit from its edges.
#[cfg(feature = "desk")]
pub mod neon;
// The skins (v2.0.1): today's glass, or Ines's PASSE-PARTOUT.
#[cfg(feature = "desk")]
pub mod skin;
pub mod initialization;
pub mod color;
pub mod paths;
pub mod planner;
// Everything one day holds, in time order: the day list of the desktop's trial
// layouts (v2.0.1). Plain data, so not behind `desk`.
pub mod daydock;
// The new main screen without its window: what the days hold and what of them
// is free, and where everything stands on the board. Plain data, too.
pub mod plan;
pub mod console;
pub mod board;
// The board on the device runtime, and the display mirror the window reads.
pub mod deck;
// Settings → SYNC without a window: the flows the screens and the headless
// tests call (create, join, pair, revoke, the notices and banners).
pub mod deck_sync;
// `TaskDeck --import-check <folder>`: the import's dry run, with no window.
pub mod import_check;
// Device authentication and capture exclusion, on the systems that have them.
#[cfg(any(windows, target_os = "macos"))]
pub mod platform_auth;
// `notify_resume` on a network change and on waking (device.md §17.9).
pub mod resume_watch;
// The recovery sheet through the system's print dialog, from memory (SYNC.md §5.5).
pub mod sheet_print;
/// The window handle types capture exclusion reads, as winit re-exports them.
#[cfg(all(feature = "desk", any(windows, target_os = "macos")))]
pub(crate) use winit::raw_window_handle as rwh;
pub mod subscriptions;
pub mod panic_abort;
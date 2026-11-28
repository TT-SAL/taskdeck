pub mod archive;
pub mod tasks;
// The window and everything that only it needs. Behind `desk` so the
// headless server can be built without a graphics toolkit — see Cargo.toml.
#[cfg(feature = "desk")]
pub mod ui;
pub mod utilities;
// The forecast. Not behind `desk`: the fetch, the report and the symbol table
// are plain data the headless server serves to the phone too, and only the
// toolkit's own `ImageSource` inside it is feature-gated.
pub mod weather;
#[cfg(feature = "desk")]
pub mod calendarwidgets;
pub mod initialization;
pub mod color;
pub mod paths;
pub mod planner;
pub mod phone;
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
// The recovery sheet through the system's print dialog, from memory (SYNC.md §5.5).
pub mod sheet_print;
/// The window handle types capture exclusion reads, as winit re-exports them.
#[cfg(all(feature = "desk", any(windows, target_os = "macos")))]
pub(crate) use winit::raw_window_handle as rwh;
pub mod ics;
pub mod subscriptions;
pub mod sync;
pub mod panic_abort;
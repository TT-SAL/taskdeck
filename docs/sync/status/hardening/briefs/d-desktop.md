# Brief D: the desktops' rehearsal fixes (task 2, milestone H3)

Agent D, `opus` at `medium`. Worktree `/home/user/taskdeck-d` (branch `hard-d`),
`CARGO_TARGET_DIR=/home/user/target-2`. Read `README.md` beside this file first. Commits: `desktop:`
for `src/` and the root package's tests, `release:` for DOCUMENTATION.md, the root `Cargo.toml` (and
`Cargo.lock` if it moves) in a commit of its own.

The owner ran the rehearsal on 2026-11-29 on a Mac (macOS 15, Apple silicon) and a PC (Windows 11).
The causes below were traced in `docs/sync/status/release/rehearsal-2026-11-29.md` (file and line
of `day-planner` at 5fae1c7, still valid; read its sections `desktop-*` for detail): do not trace them
again. Each fix comes with a CI test that would have caught it (CI runs the root package's tests on
Windows, macOS and Linux), so that no second rehearsal is needed. The owner's words: pairing must
work without restarts; the pairing code clearly marked; "the app is really crusty and needs to be
polished" (looks stay prototype grade: fix what is listed, nothing more).

DOCUMENTATION.md §14 is off-limits except for what the owner decided here (r-7, and r-8's
placement, the owner's own bug report).

## 1. r-4: every pairing needs a restart (confirmed)

The facade keeps an ended pairing `Done` or `Aborted` until the next `pair_start` or `join`
(`device.md` §18.3, and `pair_start`/`join` already accept a new attempt then); `src/ui.rs`'s SYNC
section offers "Pair a device" and Join only when it is `Idle` (about lines 3687, 3748, 3866, 4154 to
4157). **Fix, in `src/ui.rs` only:** treat `Done` and `Aborted` like `Idle` when deciding what to
offer (keep the last pairing's line as a note under the button); Cancel only for a live pairing (never
a button that does nothing); the Join form comes back after a failure, with the "stopped (code)"
line above it; the same in the re-pair view. **Tests:** a unit test of the gating (put it in one small
function the three places call); and in the headless flows (`tests/headless_flows*` or wherever the
`pair` flow is), a second pairing through the same open device after the first ended `Done`, and a
retry after an `Aborted`, both without a reopen.

## 2. r-5: the pairing code clearly marked (likely; the owner's decision)

`pairing_sheet` (`src/ui.rs` about lines 4287 to 4312) draws the address and the code unlabelled in
the same 30-point font; both are hyphenated groups of four ending in a group of two, and the address
wraps. **Fix (the owner decided):** label them "Address" and "Code", the Join form's own words, with
clear space between; never wrap the address (shrink its font to fit the sheet's width, or split it
deliberately at the slash with the host on its own line and a caption); on the joining side, a text
typed into Code with the address's shape (34 base32 characters) gets "That is the second half of the
address" instead of a generic code error. **Tests:** the sheet's layout carries both labels and the
address on one line at the window's smallest size (test the function that lays it out, or the text
items an egui test frame produces); the joining side's message for an address typed as a code.

## 3. r-6: about 20 s to go online after the network returns (confirmed)

The desktop never calls `Device::notify_resume()` (`device.md` §17.9: a desktop calls it on a network
change and on waking), so the reconnect waits out the full-jitter backoff. **Fix:** a small platform
module beside `src/platform_auth.rs`, started where the app opens the `Device` (`src/deck.rs`), that
calls `notify_resume()` on: Windows, `windows::Networking::Connectivity::NetworkInformation::
NetworkStatusChanged` (add the `windows` feature `Networking_Connectivity` in the root `Cargo.toml`:
the crate is already a dependency) and the resume from sleep; macOS, a network-path change
(Network.framework's `nw_path_monitor` through `extern "C"` and `block2`, both already direct
dependencies, or SystemConfiguration's reachability) and `NSWorkspaceDidWakeNotification` (the crates
in `Cargo.lock` only: `objc2-app-kit` 0.3.2 and `objc2-foundation` 0.3.2 are there; a crate that is not
is not allowed). Debounce to one call per 5 s (a flapping Wi-Fi must stay inside the request budget
of `device.md` §10.8). Also call it, at most once per 10 s, when the window gains focus while the
engine's session is not live: it helps on Linux, which has neither hook. **Tests:** the debounce and
the focus rule as pure logic; a test that a network-change event from a fake source reaches
`notify_resume` once. The platform code compiles only on CI's Windows and macOS runners: check what
you can here (`rustup target add x86_64-pc-windows-gnu` and `cargo check --target
x86_64-pc-windows-gnu`, and `cargo check --target aarch64-apple-darwin`, if they get past C build
scripts; if not, say so).

## 4. r-7: the frame cap (the owner's decision)

Today the default is uncapped (`FRAME_CAP_UNCAPPED = 0`, `src/initialization.rs` about lines 183,
292 and 1082), the surface is not paced (`AutoNoVsync`), and the loop renders flat out whenever the
window is focused or under the cursor. **The owner decided:** "it should by default find the refresh
rate of the monitor and set itself at twice that". **Fix:** a default "auto" cap of twice the current
monitor's refresh rate (`window.current_monitor()` and `MonitorHandle::refresh_rate_millihertz()`,
winit 0.30), clamped `FRAME_CAP_MIN..=FRAME_CAP_MAX` (15 to 360), 120 when the rate is unknown, kept
and read again on `WindowEvent::Moved` and `ScaleFactorChanged`; Settings → Window → Frame rate
(`src/ui.rs` about lines 7049 to 7081) offers "Auto (twice the display)" beside the fixed numbers and
uncapped. **The cutover matters:** `write_normalized_config` writes `frame_cap_fps` every time, so the
owner's existing `userconfig.toml` may hold `frame_cap_fps = 0` written as the old default: after the
change that file must run "auto". Choose the representation that does this (for example a new key
for the mode, with an old `0` or a missing key read as auto and an old number kept as that number),
and keep reading every file today's and the older `main` build write. Leave the render loop itself
alone (DOCUMENTATION.md §14.1 apart from the default). **Docs (`release:` commit):** DOCUMENTATION.md
§11's row, the state table's row (about line 1030) and §14.1's text about the default. **Tests:** the
resolution (60 Hz gives 120, 144 Hz gives 288, 240 Hz gives 360, unknown gives 120) and the config
reading of an old `0`, an old number, a missing key and each new value.

## 5. r-8: renaming on Windows shows no text box (likely; the owner's answers of 2026-11-30)

The block's editor (`src/ui.rs`, the naming branch about lines 6078 to 6101) is laid out in
`Rect::from_min_max(pos2(left, top + 15.0), pos2(right, (top + 41.0).min(bottom)))` where the text
area is the block less 5 points top and bottom: for a block shorter than about 25 points the
rectangle is inverted, so the field has focus and keystrokes but draws nothing (Enter still saves).
**Fix:** when the block is too short for two lines (`rect.height() <= PLANNER_TWO_LINE_BLOCK` or the
constant that rule already uses), lay the editor over the block's own row as a fixed 26-point field
like the due marker's (about line 6033), centred on the block and allowed to overflow a very short
block; keep today's placement for taller blocks. **Test:** the field's rectangle for a short and a tall
block (never inverted, 26 points high, its text area visible); put the rectangle's computation in a
function to test it.

## Done means

`cargo test --locked --lib` and `cargo test --locked --no-default-features --lib` of the root package,
`cargo clippy --locked --lib --all-targets` (no new warnings in files you touch), and the headless
flows (`cargo test --locked -p task_deck --features test-trust --test headless_flows`, Node 22 for the
standby) pass in your worktree; each new test fails without its fix. Change only `src/`, the root
package's tests, the root `Cargo.toml` (and `Cargo.lock` if it moves) and DOCUMENTATION.md.

# Stage `hardening`: status

**State (2026-12-03): #80 to #101 merged; `day-planner` is ready for the owner's cutover with tag
`v2.0.0` (`docs/sync/runbooks/cutover.md`). The agent work is paused at the owner's word; what is left
is in "Deferred, known". Not the exit.** Lead: the session on branch `claude/dreamy-goldberg-ptg7ya`. This file is the stage's
memory: rewritten as things change, not appended to.

## The v2.0.1 round (2026-12-09, the session on branch `claude/sweet-cori-j1pgz8`)

The owner's list for v2.0.1, taken from "Deferred, known" below; draft notes in
`hardening/v2.0.1-release-notes.md`.

- **Done, each with a test that failed before:** the import reads an importance above 4 as 4
  (finding 1; core.md §15.3 step 12); the backups e2e flake (a day's beat after the nightly file;
  the test starts at 22:00 UTC and the drill writes its file at a settled head); every UI glyph in
  the fonts (finding 4, a DejaVu fallback; a cmap test); the default photograph embedded, seeded
  and drawn uncut, a blur slider with default 3, "Open folder" (findings 2, 9, 12); dialogs of a
  fixed width that wrap (finding 13 and the owner's note; the PC is at 100 %); the phone panel's
  title (finding 6, bridge.md A-10); per-desktop feed filters (finding 5); one pacing path, the
  Presentation setting, the counter of presented frames and the frame log (findings 8, 10, 11, 14:
  measured under Xvfb, a moving pointer ran 214 fps under a cap of 120, now 120; the egui pass is
  0.4 ms, 1.2 ms with 960 feed events); `scripts/release/update-mac.sh` (one command for a
  release update on the Mac; tested with throwaway keys). After the owner tried the test builds:
  cells take the pointer only where they show (a click on Settings over a scrolled calendar opened
  the planner); the counter says "FPS: idle" while asleep (it held 60); ♻ for Reload again and
  buttons that do not wrap; a hand-set UI scale to 200% (the fit still to 100%); on macOS only, a
  redraw before the paced frame is left to it (a cap of 63 ran 380 to 440 fps there; unverified on
  the Mac yet). The CI trim (pull requests Linux and what changed, every system nightly and on
  release paths, quick Mac and PC builds for a pull request that changes how the desktop draws):
  the owner said yes on that condition (H19); it waits for the supply pull request, because a
  change under `.github/` runs the supply job, red until serde_json 1.0.157.
- **The owner's decisions:** serde_json waits for the 7-day rule (1.0.157 from 2026-12-14 03:08
  UTC; RUSTSEC-2026-0659 came on top of -0649 and -0650, none reachable here); feed filters per
  desktop; vsync on the Mac and low latency elsewhere by default (the owner prefers a high frame
  rate; Mailbox where offered; the owner's "vsync feels bad" was on the PC, asked for the Mac).
  **The card animation stays as v2.0.0 has it** ("Don't change any magic values, nor do anything
  that could negatively affect the animations on windows"): a speed-dependent look-ahead for the
  rows was taken out again, and `ui.rs` pins the animation's 101 numbers and its code between
  `card animation` marks (DOCUMENTATION.md §14.3). Changing them needs the owner's word.
- **After the owner's second tries (2026-12-11):** the cap holds on the Mac; scrolling there still
  reads too strong to the animation, less through a local mouse than through Jump Desktop, so the
  frame log now records each wheel event and the animation's speed and intensity per frame, and
  sums the scrolls up at quit (to compare the Mac and the PC; no animation change). Fixed, each with
  a test that failed before: on the phone, a new event reached the agenda only after a while (a
  load overtaken by the next one absorbed the day without drawing it; bridge.md A-11), three dots
  stood over the sync line after leaving the Day view (A-12), and a short Day-view block cut its
  name (A-13); on the desktop, a short planner block's name ran into its times or was cut by the
  block (one row, the name first). The phone test build to try is CI's rehearsal APK
  (`app.taskdeck.phone.rehearsal`, its own data), never the release APK signed with the owner's
  key.
- **The owner's rule (2026-12-11): lengthening never moves the start.** core.md §5.5 gains
  `fit_length` (the start kept, the length ending at midnight at the latest), taken by `create`,
  `set_estimate` and a `move_block` asked for at its own start; a move keeps `clamp_block`. The
  desktop's resize and drag-out ranges keep their start and its length chips offer only what fits;
  the phone's page does the same (A-14). Events spanning days: the owner is not sure a digital
  calendar wants them ("in a paper calendar I would just draw something like 'Christmas cabin'"); for
  now a several-day all-day event in a subscribed calendar shows on each day (core `ics::spread`),
  and the board's own all-day or multi-day items are for a later round. Events past midnight: below.
- **Asked by the owner: testing the phone fully offline.** Possible without a relay of the owner's:
  `relay/standby.js` on the PC or the Mac, the phone over USB (`adb reverse`), and builds with
  `test-trust` (plain HTTP to loopback only) under their own ids and data folders; today's debug
  APK has the real app's id. Done on the owner's word (2026-12-11, "a phone test build ASAP"): the
  `kit` build type (`app.taskdeck.phone.testkit`, label "TaskDeck test", CI's throwaway debug key,
  arm64 only) and `android/testkit/` (the standby, `taskdeck-devicectl` as the desk, `adb reverse`;
  bridge.md §12.1); CI artifacts `taskdeck-testkit-apk` and `taskdeck-testkit-<os>`. Each new
  build has a new key, so the old test app is uninstalled first and the phone pairs again (`p`).
- **No cable for the phone (the owner, 2026-12-14):** "Having to plug my phone by usb c and then
  using adb to get the app onto my phone is more of a problem", and "No wifi". The test app is
  signed with the test kit's own key, `android/app/testkit.p12`, public on purpose, so each build
  installs over the last and keeps its data (`android/ci.sh testkit` refuses another signer), and
  CI keeps it unzipped as `TaskDeck-test.apk`, downloaded and installed on the phone itself. A
  release's phone app goes through a draft release on GitHub that only the owner sees
  (`scripts/release/phone-draft.sh`, run by `update-mac.sh` unless `--cable`); Android installs it
  over the app only if the release key signed it. SYNC.md §8 still holds: register the app on a
  free limited-distribution account before Android's developer verification (January 2027), after
  which only `adb` installs would otherwise stay allowed. Tests: `test-release-phone-draft.sh`
  (new), `test-release-update-mac.sh` (`--cable`, `--adb`; both fail on the old script), and the
  signer check in CI (it fails on the old debug-key builds).
- **Events past midnight (the owner, 2026-12-11):** an event keeps its start and its length (15
  minutes to 24 hours, core.md §5.5 `event_span`, no midnight cap) and shows on each day it
  touches, as two pieces (§14.2; the owner: "just draw it as two events"); the desktop's "Ends"
  picker and the phone's "Ends" field (A-15).
- **The owner's tries of the test kit (2026-12-12):** the phone's title bar ("TaskDeck test") is
  gone (MainActivity's NoActionBar theme); the "Ends" field is no longer squeezed (A-16); each
  agenda day names its month (A-17); a denser agenda, to see more of the timeline (A-18); the
  Tasks tabs on one line (A-19). The two Android emulator jobs passed on them. The second try
  showed the screen "very clearly not using the whole screen": the shell padded the page clear of
  the bars (two dark bands) and the page padded itself by the same heights again, from the
  WebView's `env()`. Now the window is drawn under the bars from API 30, the shell pads only the
  sides and an open keyboard, and hands the page the bars' heights as `--shell-top` and
  `--shell-bottom`, which win over `env()` (bridge.md §5, A-20); tests: the inset arithmetic (JVM,
  the first case fails on the old padding), A-20's page test (fails on the old page), and
  `WholeScreenTest` on the API 36 emulator (the WebView at the window's top, each edge padded once).
- **The supply update moves to 2026-12-18 (found 2026-12-12).** CI's audit on this pull request also
  reports owned_ttf_parser 0.25.1 (egui's font stack) yanked; 0.25.2 and 0.25.3 came out on
  2026-12-11, so the 7-day rule allows them from 2026-12-18. One update then takes serde_json,
  pin-project-lite and owned_ttf_parser (PR comment 7639640712).
- **The desktop's trial layouts (the owner, 2026-12-16: "Do it.").** Michael, a designer agent,
  proposed two concepts for the 1080p main screen (2026-12-14; the owner: "the tasks take up way
  too much space", the hover tip "only contains one thing"). Both are in the app behind F8 and
  Settings, Window, "Layout (trial)" (`trial_layout`, today's by default; DOCUMENTATION.md §14.7):
  compact task rows; A lays the whole hovered day over the weather and adds "Next up"; B shows the
  next 24 hours of weather and keeps the day list in the column. The day list is `daydock.rs`
  (tested: the board's and the feeds' things in time order, past midnight, what comes next), and
  today's hover tip lists the same. The calendar's cells and animation are untouched (its pinned
  tests pass); Michael's "today" ring is left out. When the owner has chosen, the others go.
  Then the faces (the owner: "I don't like faculty glyphic", Space Mono "quite decent as a time
  indicator" but not in the cards, Lexend worth another try): F9 switches the names' and the
  cards' text between today's, Lexend and Atkinson Hyperlegible Next (§14.8); times stay in Space
  Mono and the rest in Fixedsys. And the glow (the owner: "the gaussation trick", and on the cards'
  day numbers, poorly legible on some colours): F10, off, soft or strong (§14.9), a halo behind the
  cards' text and numbers and the weather's, shadows and a frosted ground under panels; the cards'
  frames (inside the pinned code) are left as they are. After the owner's tries (2026-12-16: the
  strong glow loved, the frost under "Next up" "amazing", the popup "a great idea"): the task rows
  keep their size when hovered (two causes, each in a test that failed before); the hovered day
  goes at once off the days; B has the fixed two days of weather again; a Medium glow near Strong;
  the cards' halo a shade of the card and lighter; the weather tiles on frost instead of a shadow;
  text drawn with light hinting (F12, §14.10: egui's normal hinting narrowed the faces and made
  them "crunchy"); and "Atkinson + Lexend" in F9. Michael was asked about a larger popup over the
  note and proposed three options; the owner chose option 2 ("I like option 2"): in A the note
  moves under the weather and "Next up" to the bottom, and the hovered day covers the weather and
  the note with the day's weather strip, a third line a row and both routines (§14.7). The
  trial's clock is kept to the minute: asleep, the app draws one frame at the start of each
  minute and none besides (the owner: "a singular redraw is essentially free ... a clock that is
  synced up to the minute"; measured here with the frame log, which is buffered and is read after
  the app quits). The owner's old problem, "a lot of jittering in the cards when they approach 0":
  egui snaps text and rectangles to whole pixels and draws the cards' shapes where they fall, so
  in the slow end of a scroll or of the rows' animation the parts of a card moved apart by up to
  half a pixel; F7 paints each card from a whole pixel (§14.11). The pinned animation is untouched.
  The owner then chose Michael's unified panes with "Next up"'s glass, and his neon cards made
  "punchier ... deeper, darker, and more spread out", each on and off: F5, the task column and the
  weather each one pane, every pane brought to "Next up"'s ground both ways (§14.12); F6, each card
  dark glass lit from its edges in its own colour, the bent edge outlined and lit (§14.13). Found
  on the way: the note's frame painted its shadow over its frost, so the note was darker than any
  pane (16 against 24); fixed in every layout, with a test that failed before. On the faces ("all
  of these fonts look extremely similar ... more different options, different styles"): a second
  batch in F9, one face of each style, each scaled to Plex's x-height (§14.8); and type now comes
  with each design direction. The owner asked for exploration ("We have usage, that's not a
  problem ... we can try out extremely different designs"): Michael mocked up three original
  retro skins in round 4 (Machined, Phosphor, Pixel Forge), and a second designer, Ines, three
  radically different directions; mockups only, nothing built from them yet. The owner then asked
  for Ines's PASSE-PARTOUT in the app "to get a feel for it" (F4, §14.14), for raised keys and a
  big clock at the top right (§14.15), and for two more mockups before anything is built: a
  "bunker mainframe terminal" (Michael, round 5) and the panels as retro desktop windows (Ines),
  both see-through: the owner's backdrop is illustrated art that the panels must not cover.
- **The skin system (2026-12-17, the owner: "a system where I can easily rotate through all of
  these ... like a Winamp type thing").** The owner liked the round of terminals and windows ("a
  sort of uniform visual language"; Ines's BEVEL most) and asked for skins, and for more designs
  "along the lines of extravagant Winamp skins": Michael's round 6 (HI-FI STACK, SPECTRUM, HUD
  BEZEL) and Ines's round 3 (BEVEL DELUXE, CANDY, CARBON), each with a skin sheet of the same
  twelve parts and app-ready nine-slice images; mockups only. The groundwork (§14.16): one
  description a skin (`skin::Skin`), its parts the sheets' parts, each part's ways an enum
  matched in full where it is drawn; the glass and PASSE-PARTOUT moved onto it and draw what
  they drew before, to the pixel (fifteen screenshots under a frozen clock, before and after).
  The owner also loosened the card animation's pin: "you can stop treating the animation as a
  holy grail. If a skin messes up the rectangles then I simply won't use it", so the cells'
  frames are the skin's now (§14.3); the motion stays pinned.
- **BEVEL DELUXE (2026-12-17, the owner's pick of the round to build first, §14.17).** The first
  skin built on the system: Ines's exported pictures (25 nine-slices and sprite sheets, with the
  20 weather skies she drew after so that every sky the app shows has one), window chrome, a
  clock plate hanging from the bar, cells as wells, its own faces (Silkscreen, Andika; OFL 1.1),
  drawn for layout A. The glass and PASSE-PARTOUT still draw what they drew before, to the pixel
  (the fifteen screenshots again). The owner's references for a "bunker mainframe" console went to
  both designers meanwhile: Michael's round 7 (TEAL CONSOLE, AMBER CONSOLE, RACK) and Ines's round
  4 (BEZEL, CONSOLE DESK, HUD), mockups only.
- **LEADLIGHT (2026-12-17, the owner: "I actually kind of like leadlight. I want to see it
  implemented", §14.18).** From the bold round, where the owner found the designs not "grounded"
  enough (Michael's PLATFORM, Ines's PROOF, and Kai's LEADLIGHT, Kai a third designer): the app as
  one leaded-glass window. Built to Kai's build spec with his 25 exported parts (keys, jewels,
  chips, the clock's frame, 28 leaded skies, glass tiles anchored to the screen), its own card
  colours and its own cells (168 by 180, the skin's grid; the glass keeps v2.0.0's, now pinned by
  a test of its own), its photograph under the whole window, and its own board, popup and Next up.
  Its brightness is Kai's reference's to within a point of luma. The glass, PASSE-PARTOUT and
  BEVEL DELUXE draw what they drew before, to the pixel. Ines's round 6 (four tighter calendars for
  BEVEL DELUXE) and Michael's round 9 (PLATFORM's layout in a Starfield-like console look) went to
  the owner as mockups.
- **The notes stopped saving (the owner, 2026-12-16, on the 2.0.0 desktop, Windows 11).** The
  notepad said "unsaved" for good, and Settings showed "Notes changed elsewhere" with the owner's
  own notes on both sides, in boxes that ran behind the settings below. Cause, reproduced: typing
  on while a save was on its way (or before it was applied) left the draft on its first base, so
  the next save was this device's own `core/notes_stale`; from then on nothing was saved, and text
  typed while the merge was open lived in memory only and was gone at the next start. Fixed in the
  device crate (`device.md` §17.6, DEV-FACADE-012: one save on its way at a time, the typing kept
  meanwhile follows it, a held draft is written to `draft.tdk`; at open the draft's base decides,
  not an old refusal) and in the merge view (bounded, scrolling, the versions selectable; the
  notepad says "not saved · Settings"). Three end-to-end tests and two desktop tests failed before
  and pass after. The phone saves each sheet from a fresh snapshot and was not affected. One part
  of the owner's report is not explained yet: the owner saw the board's side as the edited one.
  Their notes were safe; the owner was told how to keep both versions before choosing.
- **CI on 2026-12-16, a desktop flow red on a commit of fonts and the top bar:** the headless
  flow `a_reset_trust_whose_close_timed_out_then_finish_again` had its last edit refused with
  `engine/clock_unconfirmed`. The flows' manual clocks are moved by `settle`, a whole step (30 s
  in most waits) each turn, also while the device waits on its relay in real time, and turns come
  fast while the device changes; on a slow machine the clock ran more than an hour ahead of the
  relay's, which keeps real time, and the guard blocked composing (`engine.md` §27.2). Here the
  flows peaked at 17 to 23 minutes ahead, also with the CPU loaded. A wait now moves a clock at
  most 45 minutes ahead of real time (`LEAD_MS`), past which it follows real time;
  `a_long_settle_keeps_the_clock_within_an_hour_of_the_relays` (130 turns of 30 s, under a second
  here) failed before, the clock 72 minutes ahead (without that check, its edit was refused as on
  CI), and passes after. The device crate's end-to-end
  harness keeps its own clock (one test moves it 200 days on purpose); its notes tests were paced
  earlier the same day (`settle_paced`).
- **CI on 2026-12-12, two jobs red in code this round does not change:** the desktop's headless
  flow `a_reset_trust_that_failed_halfway_then_a_restart_then_finish` got `relay/unauthorized`
  where no relay should answer. Its relay was stopped, and the OS gave the freed port to another
  test's relay starting meanwhile (a bind to port 0; here about 1 in 600 within the next 8 binds),
  whose create secret differs. The test relays, the Worker and the feed servers now hold their
  ports until dropped (`tests/e2e/harness/ports.rs`, in the desktop's and the device's harnesses),
  with a test that fails without it. The phone job failed on Maven Central answering 429 (too
  many requests) to Gradle and its retries; the push run of the same commit built the app.
- **The supply update (2026-12-23, #105 and #104).** serde_json 1.0.157 and owned_ttf_parser 0.25.3
  (with ab_glyph 0.2.33, without which the Linux desktop does not compile against it)
  went first in #105, a pull request of their own, with `deny.toml`'s `unused-ignored-advisory` at
  "warn" for that one step: the base commit's gate judges #104 by the rules on `day-planner`, where
  H29's entry matches nothing once pin-project-lite moves. #104 takes pin-project-lite 0.2.19,
  removes H29's entry, sets "deny" again and puts `"yanked"` back into `.cargo/audit.toml`: H29 is
  undone. #104 also takes back the CI trim (7f5bd62, 32de735) and is version 2.0.1 (Android
  `versionCode` 2).
- **The designs and the next main screen.** `docs/design/designbook.pdf` holds all 43 designs of
  the round. A new main screen comes next, in a session of its own; `docs/design/main-screen.md`
  is what that session should know.
- **Left:** seed 13982742149086140467 (F) not diagnosed; on the owner's
  devices: the Presentation setting by feel on 60 and 144 Hz screens, and the frame log on the
  Mac if the slowness stays. Asked of the owner: the Mac's cap at 63 again with the gate; the
  cards' slower slide-in on the Mac (likely macOS's wheel acceleration feeding the scroll speed the
  animation reads; nothing changed without the owner's word); "Uncapped" at 1500 fps on the Mac.
- **Seen once, not reproduced:** while mapping the old drill by start hour, five runs failed early
  elsewhere in the backups test (started at 03, 04, 11, 14 and 17 UTC) and passed when run again.

## The report (2026-11-30)

**Can the cutover go ahead? Yes, once H16 is merged.** Everything the stage was asked to build is
merged, each pull request green on every job. The follow-up review the owner asked for found relay
weaknesses that a later fix could reach only by redeploying the relay. The owner decided them (H16):
the high and outsider-reachable ones are fixed in H16 (AS-2 the login-nonce flood, AS-1 the recovery
identity, N-1 the register repeat, AS-3 a board-wide byte budget, AS-32 and AS-28), and the
member-only ones are accepted as known limits (README §8.1). Then follow
`docs/sync/runbooks/cutover.md`.

**What works, merged on `day-planner`:**
- **Task 1, the engine's seeds (H1, #83):** seven engine and simulator fixes, each with a test that
  fails without it and its seed as a regression file; at 1,000 seeds on each of three bases, 2, 1
  and 0 fail (from 3, 3, 3).
- **Task 2, the rehearsal's findings (H2 #81, H3 #82):** r-1 to r-8 and r-11 fixed with CI tests
  (r-9 and r-10 were done in stage `release`); the locked-phone background sync as emulator steps
  on API 26 and 36; the frame cap's "auto" at twice the display's refresh; the pairing sheet's
  Address and Code; the phone's Devices rows.
- **Task 3, backups and recovery (H4 #84, H5 #85, H6 #86):** `taskdeck-backup` and
  `taskdeck-recover` (verify, restore, check-sheet; top-up, fence, reinstate online); nightly files
  and monthly segments from any awake desktop, with retention and alarms; the desktop's Backups and
  recovery-key rows; the recovery-key change; a revoked device's login; the restore drill in CI.
- **Task 4, the open items that can lose or hide data (H7, #87):** a re-pair's resubmit durable,
  exactly once; the set-aside folder shown until acknowledged; local-only edits held during a create
  from this folder; a create's source durable for its resume; "The old relay is gone";
  `userconfig.toml` read as TOML; the last sync's time kept; `background_sync` synced only on a sync
  made during the run.
- **Task 5, the security pass:** S1, S2, S3 found four medium findings and no high, each fixed in its
  own pull request with its reproduction as the regression test: s2-1 (#88, the recovery seed in the
  UI's undo memory and clipboard), s3-1 (#89, a relay change: one device filling the free plan's
  storage), s3-2 (#90, a clock that ran ahead stopping backups), s1-1 (#93, the owner's tag check ran
  code from the tag it checked).
- **Task 6, the freeze (H9, #91):** this stage's spec text and nearly all the earlier stages' (builder
  F's first part, then the lead); the flagged readings L7, L8, DEV-GEN-003 and m3-2 settled; README
  §8.1 "Frozen at the cutover".
- **Task 7, the real release (H10, #92):** `release.yml` builds the non-rehearsal apps for a `v*` tag
  signed by the owner's key (it fails closed until the key is committed), with provenance
  attestations and its dry run kept on pull requests (green on #92); `nightly.yml`; the cutover
  runbook, whose container steps the lead ran literally ("The cutover runbook's container steps":
  they found two commands that would have stopped the owner, fixed).

**What does not work, or was not done:**
- **Q7's relay weaknesses** (above), and the follow-up review's other items: the owner holds the
  verified list (39 items: 2 high, 12 medium, the rest low); it is kept out of this public repository
  until the relay's are fixed.
- **Seeds still failing:** Q2 (its fix prepared), Q3, Q4, the E2 race (e-2), e-5 (the simulator's
  oracle) and e-6 (new, not diagnosed). The 1,000-seed step is not in CI, and **`nightly.yml` will
  report failing seeds every night** until they are settled. Decision H12 merged pull requests that
  met only these.
- **Task 4's items 7 and 8** (reset trust on one relay end to end; the compaction duty's e2e test
  with one clock): not done (H9). The harness's standby clock still runs in real time, which made
  the backup tests time-dependent (b2-6; the lead's fixes eaa5185 and 02c4d8a).
- **Spec text not written:** t1-4, j1-5 and lead-3 would narrow a MUST (Q5); t1-5 asks a reading
  (Q6); f5-6 is a defect (the file layer has no `remove_dir`); p1-1 and p2a-6 need the page's words
  changed with them; b1-4's vector file.
- **Not run in a container:** `apk-sign.sh` with a throwaway key (no APK builds here; the release dry
  run runs its self-test) and `gh attestation verify` (needs an attested release: the owner's step
  14).
- **Low findings:** below, left as they are.

**What it cost:** 5.00 M agent tokens, the whole budget (W1 to W10, by `device.md`'s method L5). After
the owner's word this morning, beyond it: the landing agent (Sonnet) 0.08 M, the follow-up review
(Haiku) 0.92 M. The lead's own session, which L5 does not book: about 2.2 M (input, cache writes and
output) and about 437 M cache reads, much of it on CI rounds that were red for reasons outside the
pull requests (Maven Central's 429, time-dependent e2e tests, the simulator's seeds).

**The owner's questions** (under "Open questions for the owner"): Q1 the recovery tool's hidden input
(`rpassword`); Q2, Q3, Q4 the simulator's invariants; Q5 three MUSTs the code does not keep as
written; Q6 the over-budget `Hello`; **Q7 the relay's weaknesses, before the cutover**.

## Where the stage is at 4 M (2026-11-30, about 03:50 UTC)

The owner's rule: at 4 million agent tokens the lead writes here where the stage is. Booked 3.88 M
(W1 to W6, W8), and builder O (W7) running at 0.28 M: about 4.16 M of 5 M.
- **Task 1:** seven engine and simulator fixes (H1, built, waiting for its pull request); 3 of 3,000
  seeds still fail (from 9), each the owner's question (Q2, Q3) or the E2 race the owner left open.
- **Task 2:** H2 merged (#81); H3 (the desktops) in CI as #82, with the `curve25519-dalek` advisory
  fix (H8) and two locked-phone harness fixes; the locked-phone step found a real device fault
  (`background_sync` could report synced before syncing), fixed by O as its item 0.
- **Task 3:** built in three milestones, H4 (B1), H5 (B2), H6 (B3), waiting for their pull requests.
- **Task 4:** O running (items 0, 1, 2 done; 3 to 6 and 9 to come; 7 and 8 dropped, H9).
- **Task 5:** S1, S2, S3 done: four medium findings (s1-1, s2-1, s3-1, s3-2), no high; their fixes
  next, one pull request each.
- **Task 6:** F not started (its brief is written). **Task 7:** R's work built (H10, waiting).
- **What the last 0.84 M must carry:** O's rest, the fixes of s2-1 and s3-1 by agents (s1-1 and
  s3-2 by the lead), and F. If the budget ends first, F's spec text is what stays undone.

## How this stage is run (the owner's decisions of 2026-11-30)

The owner's instructions, given when the stage started (the owner was asleep during the run and
reads the report in the morning). They override SYNC_PLAN.md where they differ; everything else of
plan §3.4 holds in full.

**The stage** is the owner's own, after plan §6.11: it takes in §6.8 (recovery), §6.7 task 11
(backups in the device) and §6.12's whole-system security pass, and it ends with the cutover ready.

**Goal:** TaskDeck fully usable every day on Windows, macOS and Android, and secure enough that the
owner sets up the Cloudflare account, the relay, wrangler, the Mac's signing identity and the APK
release key once, at the cutover, and never again (the identity and the key from the rehearsal are
reused if the owner kept them). Everything that would later force a new board, a re-pair, a relay
re-setup or a format migration is settled in this stage; updates after it are only download,
verify, sign, install. Prototype grade no longer applies to security, data safety and formats; it
still applies to looks and minor edge cases.

**In this order:**
1. **The engine's failing simulator seeds** (`release.md` e-1, `engine.md`): fix the engine so the
   seeds hold. An invariant that is itself wrong is a question for the owner, not a change.
2. **The rehearsal's findings r-1 to r-11** (causes and fixes in `release.md` and its working paper),
   each with a CI test that would have caught it, so that no second rehearsal is needed. The
   owner's decisions: the frame cap's default becomes twice the monitor's refresh rate (r-7;
   DOCUMENTATION.md §14.1 and §11 change with it); the pairing sheet labels Address and Code (r-5);
   the phone's Devices screen keeps "Join a board" and "Open Health" (m3-2; `bridge.md` §13.1 gets
   them). Then the rehearsal's untested steps (background sync with the phone locked) as emulator
   tests.
3. **Backups and recovery:** plan §6.8 and §6.7 task 11 (nightly files and monthly segments from any
   awake desktop, `taskdeck-recover`, the online steps, the recovery-key change), the desktop's
   backup and recovery-key rows, the restore drill in CI.
4. **The open items that can lose or hide data, or leave a device unable to recover** (`device.md`
   "Open" and L17, android's and desktop's limits): only those.
5. **The whole-system security pass of plan §6.12 item 2:** three agents, one per aim (get code onto
   a device, read the data, lose or corrupt the data), each counting only what it reproduces; the
   relay's deployed surface and the release artifacts' supply chain included. Fix every high and
   medium finding, one pull request each, its reproduction as a regression test; list the low.
6. **Freeze:** every "spec text due at the consolidation" written (`device/fit.md`, android's and
   desktop's notes, release m1-1), the flagged readings settled (device L7, L8, DEV-GEN-003; release
   m3-2), and the formats, the wire protocol and the relay's storage frozen. After this, no change
   may need a relay re-setup or a new board.
7. **Real release:** the release workflow builds the non-rehearsal apps (`TaskDeck`, the default
   data folder) for a `v*` tag the owner signs and pushes, with provenance attestations, and keeps
   its dry run on pull requests (plan §6.11 item 1); `nightly.yml` (the simulator at 10,000 seeds,
   the fuzz targets); the cutover runbook (the real relay deployed once, the signed builds
   installed, the board made from the owner's legacy folder, the Mac and the phone paired, both
   recovery sheets printed and retyped, the way back), its container steps run literally by an
   agent.

**Not now:** the measurement script; the owner's ideas (several notes, the password vault); the
phone extras of plan §6.13; any documentation rewrite beyond what the cutover needs.

**Rules:**
- Plan §3.4 in full; agents never deploy, never touch a real relay, never handle the owner's keys or
  real data.
- This stage may change any path: each change is a commit naming its area, recorded here and in one
  line in the owning stage's status file.
- Specs change for a format, protocol, crypto rule or cross-crate API, and in task 6 for all the
  text due.
- One pull request per milestone, merged by the lead when `gate` is green. Until task 1 lands, a
  pull request that is red only from the engine's known seeds, in a crate it does not touch, may be
  merged, the seed recorded.
- One builder per milestone (`opus`, `high` or `medium` by difficulty), `sonnet` (`high`) for
  mechanical work, never `max`; no separate verify or exit-review agents, except task 5's security
  pass. Briefs hand builders the known causes and fixes: nothing is investigated twice.
- **Budget: 5 million agent tokens,** booked by `device.md`'s ledger method (its decision L5: per
  workflow, the higher of the workflow's own report and the sum over its agents' transcripts of
  input, cache writes and output), planned across all seven tasks before the work starts so that
  the last three are not starved. At 4 million the lead writes here where the stage is; at 5
  million it stops and reports.
- The owner is asleep: the lead never waits. Anything that needs the owner (plan §3.5) is written
  under "Open questions for the owner", and the lead skips to work that does not depend on it and
  keeps going.
- The stage ends with a report here and in the lead's final message: what works, what does not,
  what it cost, the owner's questions, and whether the cutover can go ahead.

## The plan of work

Briefs: `docs/sync/status/hardening/briefs/` (rules common to all in its `README.md`). Each builder
works in a worktree of its own (`/home/user/taskdeck-<id>`, local branch `hard-<id>`) and never
pushes; the lead pushes (decision H1). Two agents run at a time (four CPUs, plan §5).

| Milestone | Task | Agent | What | Planned tokens | Pull request |
|---|---|---|---|---|---|
| H0 | — | the lead | this file and the briefs (status only) | — | "hardening: the owner's decisions of 2026-11-30 and the plan of work" |
| H1 | 1 | E (`opus`, `high`) | the failing seeds of e-1 and `engine.md`, diagnosed from the lead's baseline run; engine faults fixed, each seed a regression file; the simulated user's `begin_repair` (device L14, the owner's word) rebuilt; an invariant at fault written up for the owner, nothing changed; the 1,000-seed step back in `crates/taskdeck-sync/ci.sh` once it passes | 0.70 M | "engine: the simulator's seeds hold" |
| H2 | 2 | A (`opus`, `medium`), beside E | r-1, r-2 (the guard, the picture), r-3 and r-11 (the started-activity counter), each with its emulator or JVM test; the background sync with the phone locked as emulator tests | 0.35 M | "android: the rehearsal's fixes" |
| H3 | 2 | D (`opus`, `medium`), after A | r-4, r-5, r-6, r-7 (the owner's 2× refresh), r-8, each with a CI test; DOCUMENTATION.md §14.1 and §11 | 0.35 M | "desktop: the rehearsal's fixes" |
| H4 | 3 | B1 (`opus`, `high`) | stage `recovery` (plan §6.8): `taskdeck-backup` (nightly files and monthly segments over a state and a log, names, retention, the restore's chain and replay), `taskdeck-recover` offline (verify, restore a folder from a sheet and a backup, the sheet's retype check, the offline halves of the recovery signer's operations), the device's local-only writer made public, the restore drill in CI | 0.40 M | "recovery: backups and the recovery tool" |
| H5 | 3 | B2 (`opus`, `high`), after B1 | `device` task 11, first half: the backup thread (§15.1 to §15.7), the backup-read token, the pinned fingerprint, destinations, retention, status and alarms; the desktop's backup rows (`desktop:` commit); the drill end to end | 0.40 M | "device: backups from any awake desktop" |
| H6 | 3 | B3 (`opus`, `high`), after B2 | `device` task 11, second half: `RecoveryLink` and the tool's online steps (§15.8: top-up, fence, reinstate), a revoked device's login (§10.3 case 4), the recovery-key change (§18.5); the desktop's recovery-key row | 0.40 M | "device: the recovery tool online and the recovery-key change" |
| H7 | 4 | O (`opus`, `high`) | the open items that can lose or hide data, or leave a device unable to recover (the list in its brief) | 0.40 M | "device: the open items that can lose data" |
| H8… | 5 | S1, S2, S3 (`opus`, `high`), then one fixer per finding (`opus`, `medium`) | the security pass; each high and medium fix its own pull request with its reproduction as a test | 1.00 M | "<area>: <finding>" |
| H9 | 6 | F (`opus`, `medium`) | the spec consolidation and the freeze | 0.40 M | "spec: the consolidation and the freeze" |
| H10 | 7 | R (`opus`, `medium`), beside B2 or B3 (disjoint paths) | the signed-tag release with attestations, `nightly.yml`, the cutover runbook and its literal run; its pull request after the freeze | 0.50 M | "release: the real release, nightly and the cutover runbook" |
| — | — | — | reserve (continuations, CI fixes by an agent) | 0.10 M | — |
| | | | **total** | **5.00 M** | |

## Decisions (with reasons)

- **H1. One branch, pull requests in sequence; builders in worktrees, never pushing; the lead
  pushes** (as `release` R7, `device` L1 and L11, `android` D2, D3 and D5). The session may push only
  to its own branch, so one pull request is open at a time; the next milestone's builder works in a
  worktree while the last pull request is in CI. After a squash merge, `day-planner` is merged back
  into the branch instead of rewriting it.
- **H2. Spec text.** A builder changes a spec only for a format, protocol, crypto rule or
  cross-crate API, with its vectors and a line in `docs/sync/spec/CHANGES.md`, in the pull request
  that needs it. Every other text a builder finds due (a clause its fix makes wrong, as r-1 makes
  BRIDGE-DOC-001's) goes into its report and is listed here under "Spec text due (for H8)"; task 6
  writes it all, with the text already due from the earlier stages.
- **H3. Shared files ride in the milestone that needs them,** each as a commit of its own (the
  owner's "this stage may change any path" and "one pull request per milestone"). No new dependency
  that plan §3.4 does not pre-approve.
- **H4. Builds.** Each running agent has its own `CARGO_TARGET_DIR` (`/home/user/target-<slot>`,
  reused in turn by later builders, so that they start warm and the disk holds).
- **H5. The budget guard.** The lead books each workflow when it ends; while one runs, the lead
  reads its agents' transcripts (`tokens.py`) and stops an agent that passes 150% of its planned
  share, then integrates what it committed.
- **H6. A check relaxed until its data exists (a-1):** the locked-phone step accepts "Not synced
  yet" offline until the time of the last sync survives a restart (brief O, item 9), because the
  owner's rehearsal step 44 reads that line; the step still proves the rename came from the
  background job alone.
- **H9. Task 4 trimmed for the budget:** builder O takes items 0 to 6 and 9 of its brief; items 7
  (reset trust on the same relay end to end; the engine's own tests cover it, f7-5) and 8 (the
  compaction duty's e2e test, the harness clock) are not done this stage. Item 0 is the device's
  `background_sync` returning `synced` on a state from before its run (below, the locked-phone step).
- **H10. Integration fixes by the lead:** B2's two new `BackupStatus` fields broke an initializer in
  `taskdeck-android`'s tests (1b71271 on `hard-s23`; it goes into H5's pull request); `src/deck_sync.rs`
  (D's and B2's tests side by side) and the device's module list (B3's `recovery_change`, R's
  `release_key`) merged by hand.
- **H11. O's item 0 rides in H3 (#82).** The locked-phone step merged in H2 fails at random on any
  pull request that runs the emulators while `background_sync` can report synced on a state from
  before its run (three rounds of #82 showed `{"synced":true,"head":7}` with the relay at 8; two
  harness fixes of the lead, the naming hold and the step leaving the foreground, did not remove
  it). O's fix (546d2a3) is cherry-picked into #82 (73c5cc1) so that `day-planner` holds a test that
  passes; O's own pull request (H7) then carries the same change.
- **H8. A security fix of a locked crate inside the cooldown.** RUSTSEC-2026-0620 (published
  2026-11-29, `curve25519-dalek` 5.0.0's AVX-512 backend) failed `cargo deny` and `cargo audit` on
  every pull request that marks all areas (first on TT-SAL/taskdeck#82). TaskDeck never enables that
  backend, but the gate rightly refuses the version: `cargo update -p curve25519-dalek` to 5.1.0 (one
  package, the same dependencies) with a line in `scripts/cooldown-exemptions.txt`, the reason the
  lead's, expiring 2026-12-31 (5.1.0 is seven days old on 2026-12-06; the line is removed then, or it
  fails the cooldown from 2027-01-01). SYNC.md §8: "within a week of a relevant advisory".
- **H12. The engine's known seeds after task 1.** H1 landed with seeds still failing (the owner's
  questions Q2 to Q4, E2's family, and e-5 in the simulator's oracle). The simulator's default run
  takes its base from the commit id, so a pull request's run meets other seeds than the branch's,
  and a re-run meets the same ones. A later pull request red only from one of these seed families,
  in a crate it does not touch, is merged with the seed recorded, as the owner's rule allowed until
  task 1 landed: the reason holds (each is the owner's question or a fault of the check, none a
  fault the pull request brings).
- **H13. The branch's push run is cancelled when the pull request's run waits for runners.** Every
  push to the branch starts two runs of `ci.yml` (the `push` and the `pull_request` event), each of
  about 25 jobs, and the second waits in the queue for the first. Only the pull request's run gates
  the merge (#83 merged with its push run red), so the lead cancels the push run (first on #84).
- **H14. The landing handed to a Sonnet agent (the owner's word, about 10:00 UTC).** The owner chose to
  go on landing (option a), asked the lead to mind its own tokens (each wakeup re-reads its long
  context) and to prefer Sonnet for subagents: the lead wrote `land.sh` and `wait-ci.sh` and a
  Sonnet agent ran #88 to #93 by fixed rules (re-run a 429 or a runner's cancel; merge a run red only
  from a seed in code it does not touch; stop on anything else).
- **H15. The follow-up security review (the owner's word).** Two Haiku agents at `max`: a list of
  attack surfaces, then its verification and more (Q7).
- **H17. The second outsider review and the owner's go-ahead (2026-11-30, about 20:40 UTC).** At the
  owner's word, a second review for attackers with no access to the owner's devices (W14: twelve
  Haiku finders at `max`, two verifiers for each medium or high candidate, a gap round of four)
  confirmed 23 findings: 5 high, 9 medium, 9 low. The report stays out of this public repository;
  what each fix closes is written in the H17 section below. The owner's word: fix everything as the
  lead proposed, in three pull requests. **S**, the engine (`opus` at `high`): H1, a relay's
  `conflict` with seq 0 re-seals an own record the log may hold, so one command applies twice; M2,
  a relay's revocation claim and a wrap that does not open halt a device for good; M3, a resubmit
  after re-pair re-sends acknowledged commands; L4 and an unverified low, a relay's word alone stops
  the engine as `identity_clone`; M4, a relay keeping devices on separate forks, accepted and
  written in SYNC.md §7. **P**, the supply chain and the release tools (`sonnet` at `high`): H2, the
  Android build tools pinned by SHA-256 and the signed APK compared with the unsigned one; H5, the
  compiler's archives pinned; H4 and M8, a recorded review for every version of a crypto crate;
  M7, the supply gate also run from the base; M6, an age rule for npm; M9 and the rest written as
  accepted. **E**, the relay, the content paths and the phone (two `sonnet` builders at `high`, one
  pull request): H3, the vendored verifier AAR removed and bundled roots on every Android version;
  M1, slow bodies; M5, the overlay's cap; L3, L5, L7, L8, L9 and five cheap unverified lows. An
  independent `sonnet` reviewer per pull request, a fix round where it finds a blocking issue, the
  landing by a `sonnet` agent (H14). Left as they are: L1, L2, L6 (written with H3) and the other
  unverified lows. Estimate 3 to 4 M tokens; the lead reports at 5 M. Spent: 2.67 M (W15). The
  reviewers found one blocking issue each in S (a replayed own frame at another counter taken as the
  record's own) and P (the compiler's pin check ran the compiler it checks), both fixed in the fix
  round; E had none. The landing agent's merge of #98 was refused by the session's permission check;
  the lead merged it under the owner's rule (green gate).
- **H18. The H17 reviewers' notes (2026-11-30, about 23:40 UTC).** The cheap ones, by one `sonnet`
  builder at `high` in one pull request (the owner's rule for lows: sensible and cheap): a
  `restore_tail` refused with `429 relay/budget` waits for `until` instead of ending the restore with
  an alarm (E1's new budget made that path reachable); Q14's override for the recovery tool's epoch
  cap; `deploy.sh` parsing wrangler's secret list with node; the crypto-review baseline frozen; no
  tracked `.npmrc` may set the registry; the vacuous cooldown test; the margin of L5's timing test;
  M2's adapter test; and the text the reviewers asked for (the door share's residual, residual 11's
  files, M3's re-entry note, the requirement-map rows H3 made stale). Left: the backups e2e failure
  seen once on #96 (`backups.rs:328`, a re-run passed), watched.
- **H19. The owner's answers to Q8 to Q14 (2026-11-30, about 23:50 UTC): every one as recommended.**
  Q8, Q10, Q11, Q12 and Q13 change nothing; Q14's override is built in H18. **Q9** (the owner's
  GitHub account is `TT-SAL`): `.github/CODEOWNERS` names the owner for `.github/` and `scripts/ci/`,
  and the cutover runbook's step 10 adds a branch ruleset for `day-planner` (no deletion, no force
  push, a pull request required). One part of the recommendation does not work as written and is
  replaced: every agent's pull request is opened under the owner's own account (the session's token
  is `TT-SAL`'s, an admin), GitHub never asks a pull request's author to review it, and an author
  cannot approve their own pull request. So "require review from code owners" would hold every such
  pull request, or need an admin bypass that the agents' token holds as well; no GitHub setting can
  tell the owner from the agents here. The rule that does bind the agents is written in `CLAUDE.md`
  at the root, which every agent session in this repository reads: a pull request that changes those
  paths is merged only on the owner's word in the conversation, never on a green gate alone, and an
  agent merges only pull requests from its own branch, never from a fork. `CODEOWNERS` still asks
  the owner to review any such pull request someone else opens.
- **H20. The cutover runbooks checked against the code (2026-11-30, about 23:55 UTC).** #96 to #98
  changed scripts and behaviour the runbooks name (`deploy.sh`, `apk-sign.sh tools`, the toolchain
  check, the phone's trust roots, the recovery tool, the relay's limits). With ultracode on, a
  workflow audits each runbook step by step against the code (one auditor per runbook part, a
  skeptical verifier per finding, a completeness critic), then one builder fixes what is confirmed
  and a reviewer checks the fix. It lands with H18 in one pull request.
- **H21. Two of H20's skipped items built, as the lead recommends (2026-12-01, about 01:00 UTC).**
  The audit (W18: 89 confirmed, 5 of them blockers, among them a release-key pull request that could
  never go green and an APK signed from an unverified checkout) left two items to the owner, and the
  owner goes with the lead's recommendations: a runbook for losing every device at once
  (`total-loss.md`: a new relay, the recovery tool's `verify`, `top-up` and `fence`, the board made
  again from the restored folder), and the desktop's **Finish creating** and **Abandon** for a create
  that failed halfway (the facade's `resume_create` and `abandon_create`), so that a failed cutover
  step 23 has a way forward. One `opus` builder at `high` each, in its own worktree, an independent
  reviewer each, fix rounds until the reviewer finds nothing blocking.
- **H22. Three simulator seeds that fail before H18 too (2026-12-01, about 01:40 UTC).** A
  1,000-seed run at base 16043638606318057955 fails 16043638606318058319 and 16043638606318058932
  (invariant 2, never lost silently) and 16043638606318058504 (invariant 4), with byte-identical
  traces before H18 and after it. CI runs only the default seeds, so nothing is red, but invariant 2 is
  the promise that no edit is lost silently. With ultracode on: one diagnostician per seed (`opus` at
  `high`, read-only), a synthesis (engine fault, simulator oracle, or a spec question), then a fixer
  with the seeds as regression files, an independent reviewer and fix rounds, and two fresh 1,000-seed
  bases to see what remains.
- **H23. One pull request for H18 to H22 (2026-12-01, about 05:00 UTC).** The container restarted three
  times under parallel builds and long simulator sweeps (agents in flight were lost and re-run from the
  workflow journals; committed work was kept). Since then: `~/.cargo/config.toml` caps cargo at two
  jobs, one workflow runs at a time, and `/home/user/resmon.log` records memory every 15 s (peak 1.7 GB
  with one workflow). The release notes' heading fix (rel-A-1) is held out (Q16, `CLAUDE.md`);
  `.github/CODEOWNERS` goes in on the owner's Q9 answer. Before the pull request: the merged branch's
  device (156), desktop (213 and headless 24) and recovery suites pass. Still open after it: Q15 to Q19,
  two engine faults the last sweep found (seeds 9017200000000000042 and 4433221100000000011: after an
  `unechoed` stop ended by a move and a later rotation, a record with an ack and no seen holds the epoch
  gate, so the device sends nothing again; 9017200000000000787: a Skip sealed under the old epoch behind
  an unsent rotation), both failing before H18 too; they are H24.
- **H26 (planned). The sweep after H24.** 1,000 seeds at each of 5550000000000000000,
  1234500000000000000 and 8888000000000000000: four fail, all at H24's base too: 1234500000000000844 (a
  lost restore tail judged by the relay state when it was sent, kin to H22's 932: the check's),
  8888000000000000262 (re-seals accepted only on a fork's copy: the check's or a §31.7 question),
  8888000000000000268 (the known e-2 family: a move that ends `engine/move_tail` after fencing leaves
  every device on the fenced relay), 8888000000000000897 (the fault injector's made-up frame refused
  `relay/wrong_board`, which the check does not count). Each 1,000-seed base has shown 0 to 3 failures;
  of the eleven diagnosed in H22 and H24, three were engine faults (all fixed), the rest the check's or
  the owner's questions.
- **H27. The owner's pause and answers (2026-12-01 and 2026-12-03).** The owner paused all agent
  work on 2026-12-01 over usage (H26 was stopped at its first agent, before any commit). Answers:
  **Q15**, whether a device's disk is encrypted is the user's concern, not TaskDeck's: the runbooks
  recommend FileVault and Device encryption or BitLocker and never stop on them (cutover step 6,
  total-loss steps 3 and 25), SYNC.md §5.6 says so, and cutover step 34 now has the pre-sync copy
  deleted after its 30 days (the last plain copy of the board on the PC). Plaintext at rest, asked
  by the owner: the synced board is sealed on every device already (SYNC.md §5.6: the store sealed
  under `L_d`, which DPAPI, the Keychain or the Keystore holds); plain files remain only before sync
  (local-only mode), in the set-aside copy and in exports and restores the user makes. Sealing
  defeats copies of the files, not malware running as the user. Passwords, when TaskDeck gets them:
  never in plain text (a slow salted hash where only a check is needed, sealed where they must be
  read back). **Edge cases**: not severe or common and fixable later, so left for now with the
  knowledge kept (the list below). **Q20** kept as built (in #100). **Q16** still held for the
  owner's word (`rel-a-1.patch`).

- **H28. The owner's Q16 and the version (2026-12-03).** Q16: yes, the release notes' heading fix
  (rel-A-1) and its check applied, its patch file removed. The version: `TaskDeck v1.0.0` was the
  owner's release of 14 January 2026 (tag `1.0.0-release`), so this release is **v2.0.0**: a new
  major version for the sealed store, sync and the cutover's move of the plain files. The desktop's
  `Cargo.toml` (which the Mac bundle and the feeds' user agent read) and the Android `versionName`
  say 2.0.0 (`versionCode` stays 1, the phone app's first release); the runbooks' `v1.0.0` became
  `v2.0.0`, and cutover step 11 names the earlier release.

- **H29. A yanked crate kept, the owner's option C (2026-12-03).** #101's supply-chain job failed:
  every `pin-project-lite` before 0.2.19 was yanked on 2026-12-02, ours (0.2.17) included. The
  maintainer's changelog: 0.2.19 fixes parsing bugs that let a crate using the macro write unsound
  code; it only rejects more, and the tree builds the same under it, so no crate here writes that
  code. 0.2.19 was a day old (the 7-day rule). The owner chose to keep 0.2.17: `deny.toml` accepts that
  one yanked version (cargo-deny can name it; an unused entry fails, so it must go with the update),
  and `.cargo/audit.toml` no longer fails on yanked crates (cargo-audit cannot name one; it prints
  them). The base-commit gate refuses this relaxation by design, so #101 merges on the owner's word.
  Undo after 2026-12-09: update `pin-project-lite` to 0.2.19 (or later), remove the `deny.toml`
  entry, put `"yanked"` back into `.cargo/audit.toml`'s `deny`.

- **H30. CI's simulator seeds fixed (the owner's word, 2026-12-03).** #101's run met an older failing
  seed (13982742149086140467) that its change could not cause: the default 50 seeds start from each
  commit's id (ENG-SIM-004), so about one pull request in ten could meet one of the rare older
  failures, and cutover step 9 says Stop at any red check. `ci.yml` now sets `TD_SIM_BASE` to the base
  of #100's green run (16267224223486090354, its 50 seeds checked again on day-planner's code); the
  nightly workflow still starts from the date, so new failures are still found there. When the
  deferred seeds are fixed, the fixed base can go.

### Deferred, known (H27)

Each is recorded where it was found; none blocks the cutover; each can come in a later update.

- **Q17** (a dropped seq no durable log held counts as removed): merged in #99 as option 1, by the
  precedent of Q3 and Q4; revert ea88688, d03c74b and its regression file for the strict reading.
- **Q18** (a re-pair on the device's own `403 relay/revoked`, then a rollback that undoes the
  revocation): option 1 prepared, `docs/sync/status/hardening/q18-option1.patch`; seed
  11400714819323198886 fails until then.
- **Q19** (a carried Register or Fence whose frame the relay stored, cleared by a re-seal): a known
  limit; option 1, an engine change, recommended when it is built.
- **Seeds** 1234500000000000844, 8888000000000000262, 8888000000000000897 (first looks: the
  simulator's check or fault injector) and 8888000000000000268 (the e-2 family: an engine-side fix
  after the cutover, H1).
- **H21-B's leftovers**: `abandon_create` itself does not refuse once a reset's close began (the
  desktop hides Abandon then); a device-layer `join` while `pending.tds` exists drops it; other
  devices' edits confirmed before a Reset trust's `Fence` stay on the old board.
- **H24's limits**: an old relay's acknowledgement above `L` at a follow, and one below the chain
  floor, keep the old behaviour.
- **pin-project-lite** (H29): undone on 2026-12-23 (#104).
- **Seed 13982742149086140467** (invariants 1 and 2: devices' B at 318 while the reference head is
  225; two entries acknowledged at 197 and 198 accepted nowhere): found by #101's default seeds; fails
  the same at b21778e (before #100) and dc85003, so older than H24. Not diagnosed: the oracle losing
  a move (invariant 1) or a real lost acknowledged entry (invariant 2). Diagnose first in the next
  engine round.
- **Found during the cutover (2026-12-08), for v2.0.1:** (1) the legacy import refused the owner's
  real folder with `device/legacy_unreadable (field_range: 0)`: about 250 archived rows from the old
  app's earlier 1 to 10 importance scale, all with id 0; the old app clamps importance to 4 where it
  uses it (`src/tasks.rs` `weight_for`, `calendar_item_color`), the importer (core.md §15.3 step 12)
  refuses above 4. The owner's `archived.jsonl` was clamped to 4 at cutover step 19 (the original kept
  beside the backup zip); the importer should clamp as the old app does, with a test from such rows.
  (2) The desktop's background looks blurred on the PC at step 20 (scaling or DPI; to look at).
  (4) Subscribed events in the desktop's month view are named `◇ <summary>` (`src/ui.rs`, the
  month preview), and the desktop's font has no `◇`: every feed event shows as `? <summary>`. Use
  a glyph the font has, with a test that every marker glyph the UI draws is in the bundled fonts.
  (5) The owner's feeds flood the calendar with recurring events (a daily stand-up, weekly
  meetings): today a feed can only be shown, hidden (its checkbox) or removed; wanted: hiding one
  recurring series, or events whose title matches, per feed. (6) Usability and look in general
  (the owner, after the first day): the phone's unpaired screen has a large "TaskDeck" title; a
  polish round once the owner has used it daily.
  (7) **What the desktop's main cards show (the owner's idea, 2026-12-08).** The cards are always in
  view, so they should hold only what matters now; the desktop's planner and the phone keep showing
  everything. Wanted: a ranking that chooses the cards' items, as advanced as is worth it, all on the
  device. A staged plan: (a) rules on what is already known (importance, deadline pressure as
  `src/tasks.rs` scores it, own items before feed events, a recurring series' later occurrences
  ranked low, time of day); (b) explicit controls (pin to the cards, hide from the cards, never show
  this series there), which are also the training signal, synced with the board so every desktop
  ranks alike; (c) once there is enough of that feedback, a small model trained on the device from
  it (logistic regression or boosted trees over those features, plus a small local sentence
  embedding of titles so "Daily" and "Exam" are told apart), never a cloud service. A local large
  language model is possible but heavy for the gain.
  (8) **Performance on the Mac (the owner, 2026-12-08):** with the subscribed calendars' events on
  screen (dozens of cards in the month view), the desktop runs badly on the Mac. To measure before
  changing anything: frame time with that many cards (egui redraws every frame: the month grid's
  per-card layout and text shaping, the blurred background, the feeds' overlay gathered per frame,
  `subscribed_by_day` in `src/ui.rs`), then cache per-day layouts and repaint only on change.
  (9) **No background photo on a fresh Mac (the owner, 2026-12-08):** the desktop reads its backdrop
  from the data root's `images/` (`set_background` in `src/ui.rs`); `scripts/mac-bundle.sh` ships only
  the binary and the icon, so a new Mac has no `images/` and shows the embedded `noback.png`,
  stretched and blurred (the "smeared" look). The PC had the old app's `images/` with
  `pexels-francesco-ungaro-1525041.jpg`. Ship the default photo with the Mac bundle (and the Windows
  release, for a new PC) and seed `images/` from it on first start; make the embedded fallback look
  right at window size. Worked around on the owner's Mac by copying the photo from the repository.
  (10) **A possible leak (the owner, 2026-12-08, Mac):** with the frame rate set to uncapped (the
  default cap follows the display's refresh rate, found automatically), the desktop had fallen to
  about 80 frames a second after running a while; after a restart, over 300. Either something grows
  with time (textures from `set_background` or pictures not freed, the feeds' overlay or per-day
  caches growing, egui's text-layout cache filled with unique strings) or the restart changed the
  scene (the background photo was added just before). To find out: memory and frame time logged
  over hours, uncapped, with the same scene. Seen again the same evening: after a while the
  counter sits at about 80 whether scrolling or not (auto cap, about 210 when fresh). Suspects to
  rule out first: the feeds' overlay growing at each periodic refresh (events added rather than
  replaced), memory growth (Activity Monitor over time), the overlay rebuilt every frame. Then:
  switching to another app and back gives 360 for a few seconds before the slump returns. That
  points at macOS rather than a leak: on activation the system boosts the app, then App Nap, timer
  coalescing or a low thread QoS stretch the sleeps the frame pacing relies on. Test: App Nap off
  for the app (`defaults write app.taskdeck.desktop NSAppSleepDisabled -bool YES`). Fixes to weigh:
  pace by the display (vsync, a display link) instead of sleeping; mark the render thread
  user-interactive; hold an activity assertion while the window is visible and awake. The 360 bursts
  also show the pacing not applied at those moments. And: with Activity Monitor on top of TaskDeck (TaskDeck
  visible, not focused) the counter stays at 360. So the pacing depends on focus: unfocused, the
  cap is not applied at all (the ceiling); focused, it drifts down to about 80 over time. Both point
  at the app's own loop (how focus, occlusion and the idle lock pick the pacing path), not at macOS:
  one pacing path for every state, slower (never faster) when not focused, and the counter measuring
  presented frames.
  (11) **The frame cap and the counter (the owner, 2026-12-08, Mac):** the automatic cap is twice the
  display's refresh rate by design (`auto_frame_cap` in `src/initialization.rs`), so 240 on the
  MacBook Pro's 120 Hz screen; the counter still reads 240 to 380 when capped. Find out whether the
  pacing overshoots the cap or the counter counts something other than presented frames (egui can
  run more than one pass a frame), and whether twice the refresh rate is still wanted (it doubles
  the work over the display's own rate). When the 10-second idle lock puts the app to sleep, the
  counter reads 5 or 0.1: it should say idle, or hold its last value, instead of averaging the sleep
  in.
  (12) **A button that opens the images folder (the owner, 2026-12-08):** beside the background
  setting, open the data root's `images/` in Finder or Explorer (made if missing), so a picture can be
  dropped in without knowing where the folder lives.
  (13) **The settings screen turns fat on Windows (the owner, 2026-12-08):** oversized and too wide
  there, unlike on the Mac. Likely the same cause as the blurred background (2): Windows display
  scaling (125 or 150 %) against fixed sizes (`SETTINGS_CONTROL_WIDTH` and the rows' widths in
  `src/ui.rs`). Check egui's pixels-per-point on the PC and lay the settings out in points that
  follow it.
  (14) **Jerky scrolling on the Mac (the owner, 2026-12-08):** scrolling, at least in the settings,
  stutters in a way that looks like tearing. Possibly the frame pacing of (11) against the 120 Hz
  ProMotion display (a cap of twice the refresh rate, or frames presented off the display's beat),
  or the trackpad's many small scroll events each moving the view without smoothing. Check with the
  cap at the display's own rate and vsync on before changing the scroll handling. A clue (the owner, the
  same evening): while the card feed is scrolled the counter reads 360, exactly `FRAME_CAP_MAX`;
  still, about 100. So input events seem to run frames outside the cap's pacing, up to that ceiling,
  and the auto cap may follow the ProMotion screen's variable refresh (lower when still). Frames in
  bursts rather than on the display's beat would look like this tearing; look first at how input
  wakes the loop relative to the pacing. More (the owner): with the cap fixed at 120 the
  counter reads about 110 when still, with auto about 210; scrolling about doubles it under either
  cap (auto runs into 360). So something adds about one frame per paced frame while scrolling: most
  likely egui's second pass in a frame (a discard and re-run when the scrolled layout changes),
  counted by the counter as a frame, or each scroll event waking a frame between paced ones. First
  make the counter count presented frames, then measure what the extra passes cost.
  (3) `serde_json` RUSTSEC-2026-0649 and -0650 (2026-12-06): both need its `raw_value` feature, which
  nothing here enables (only `default`, `std`), so v2.0.0 is not affected; the supply gate fails until
  `serde_json` is 1.0.157 or later (the 7-day rule allows it from 2026-12-14), with `pin-project-lite`
  0.2.19 (H29) in the same update.
- **Down the road (the owner's ideas, 2026-12-08; not for the polish round):** (a) optional sets of
  public days (Finland's to start: New Year's Day, Mother's Day, Independence Day on 6 December and
  so on), shown on their days as a colour or a short label rather than as events, each set switched
  on or off in Settings; (b) the desktop's cards thought through again: the owner likes them, and
  they could be refined, together with what they show (polish item 7).
- **The backups e2e** (`backups.rs:328`, "a nightly file at the desk's head") failed on #96 and #101
  and passed on a re-run each time: a timing flake to fix.
- **H18's leftovers**: `repair_step` does not re-check a halt before a retry; no status line says a
  restore waits for its budget; the append pause reads the relay's `until` without the skew.
- **H16. The owner's threat model and answers (2026-11-30, about 12:00 UTC).** A stolen or compromised
  device of the owner's is not TaskDeck's focus (revoke, reset trust, the backups; such a device
  exposes far more than TaskDeck). The focus: an attacker with no access to the owner's devices.
  Spend no effort where it is not needed. Answers: **Q1** no change (a local terminal is trusted);
  **Q2** option 1 (applied in H16); **Q3, Q4** option 1, not implemented (they would clear two seeds
  only, so `nightly.yml` stays red either way); **Q5** option 1 (written in H16); **Q6** option 1 (as
  built); **Q7** the relay's high and outsider-reachable items fixed in H16 (AS-2, AS-1, N-1, AS-3,
  AS-32, AS-28; the page-injection path checked: none); the member-only items accepted as known
  limits (README §8.1); the other lows not worth their effort left.
- **H7. Status commits wait while a pull request is in CI.** A push to the branch restarts the pull
  request's CI (an emulator round is close to an hour), so while one runs the lead commits status on
  the local branch `hard-status` (worktree `/home/user/taskdeck-status`) and merges it into the branch
  with the next merge-back of `day-planner`.

## Open questions for the owner

- **Q1 (task 3, B1's b1-2): the recovery tool echoes the typed seed.** `taskdeck-recover` reads the
  sheet's seed from standard input into a zeroized buffer, but the terminal shows what is typed (and
  keeps it in its scrollback), and std's input buffer keeps a copy. Turning echo off needs a crate
  that is not in `Cargo.lock` (for example `rpassword`) or `unsafe` in a crate that forbids it, so it
  is the owner's (plan §3.5). **Recommended:** allow `rpassword` (one small crate, used by the tool
  only). Until then the recovery runbook says to clear the terminal and close it after a recovery.
- **Q2 (task 1, seed 15121885314429973714; asked on 2026-11-29 as `device.md` Q2, closed then as
  "later"): invariant 3 and a retired device's resubmitted edit.** With the simulated user fixed as
  the owner chose (L14, now 203003b and b146041), a sleeping device's held edit is exported and
  resubmitted by its replacing device under a new entry id, and the reference log holds it once; the
  check tracks the old id, and its "retired while cut off" outcome wants at least one relay
  acknowledgement (`check.rs`, `retired_cut_off`). Options: (1) invariant 3 gains the outcome "its
  device was retired after a `ReplaceReady` that named it, its unsent command was exported and
  resubmitted by the replacing device, and the reference log holds that command once"; (2) keep the
  text and the seed as a known failure. **Recommended: 1.** It is built and tested, not merged: the
  patch `docs/sync/status/hardening/q2-option1.patch` (builder E's 9898a78, on top of H1; `git am` it
  and it clears this seed).
- **Q3 (task 1, seed 15121885314429973668): an accepted purge, then a rollback to before it.** An
  accepted purge set every device's log floor at 88; the relay then rolled back to 74, a state from
  before the purge, and made up a frame at 75. Every device raised `RelayBehind`, but the frames of 75
  to 87 were deleted by the purge on every device, by design, so invariant 2's "a device that holds
  its frame raised an alarm" cannot hold; the entries survive in every device's board. Options: (1)
  invariant 2's "never lost silently" also accepts a frame that an accepted purge deleted from every
  device that held it, when a device raised an evidence alarm after the fault; (2) the simulator never
  rolls back to before an accepted purge (a relay restored from an old backup can); (3) an engine
  change so that this state offers a re-home (finding e-3). **Recommended: 1.** Not prepared.
- **Q4 (task 1, seed 9082504638601879953): an alarm raised before the rollback.** A device raised
  `RelayBehind` for its acknowledged entry at 178 (withheld) before the rollback dropped 178, and the
  alarm was still unresolved through the rollback; the check wants the alarm raised after the fault,
  which §31.7's text does not say. Options: (1) also accept an evidence alarm raised before the fault
  and still unresolved at it, by a device that held the frame; (2) keep the strict reading.
  **Recommended: 1.** Not changed (an invariant's reading is the owner's).

- **Q5 (task 6): three MUSTs the code does not keep as written.** The earlier stages built each
  deliberately and asked for the text at the consolidation, but writing it would narrow a MUST,
  which only the owner may do (plan §3.5):
  1. DEV-NET-013 (device t1-4): on Android no relay request outside the foreground except in a
     background run; the device also sends a flow's own requests (a pairing's, a create's, a
     move's, the recovery link's) started by a call of the visible app, when the app then leaves
     the foreground.
  2. BRIDGE-GEN-006 (android j1-5): no pairing code or relay door "in any reply"; §11.4 and §11.3
     return them to the native screens through `call`, which the page cannot reach.
  3. DEV-LOCK-001 (android lead-3): the data folder's lock is not an OS lock on Android
     (`File::try_lock` is unsupported there); one process holds the folder (BRIDGE-PROC-001).
  Options: (1) each clause names its exception as the code does it; (2) the code changes (flows
  held outside the foreground; another way for the screens; a lock through `libc`, which needs
  `unsafe` in a crate that forbids it). **Recommended: 1** for all three. Not done: none needs a
  format change. (The lead read BRIDGE-KEY-005 the other way: `jni` 0.22 has no daemon attachment
  and on Android the two are the same in effect, so the clause lost "as a daemon"; reverse it if
  you read it otherwise.)
- **Q6 (task 6, device t1-5): the request budget's one `Hello` per 900,000 ms.** §10.8 lets one
  `Hello` through every 900,000 ms after the 5,000 requests of a day; the device does so, but the
  engine's own pause wins in practice. Options: (1) keep it, for the runtime's own status refresh;
  (2) drop it. **Recommended: 1** (as built, nothing to change).

- **Q7 (the follow-up security review, 2026-11-30 morning): the relay's weaknesses, before the
  deploy.** At the owner's word, two Haiku agents (max effort) read the whole system: the first
  listed 33 attack surfaces, the second confirmed all 33 (11 corrected), refuted 16 of its own
  candidates and added 6; the lead checked the three highest against `relay/relay-core.js`. The
  owner holds the list. Those whose fix after the cutover would need a relay redeploy:
  1. AS-1 (high): `recovery_register` takes any member device's signature and checks only that a log
     row with the named hash exists, so one member installs its own key as the relay's recovery
     identity (and the role-2 operations through the door). Fix: only the current recovery identity
     signs it.
  2. N-1: `register`'s repeat path gives the caller a fresh token for another active device and
     raises its generation; repeated, a member locks that device out (`relay/gen_exhausted`). Fix:
     the repeat only for the signer's own device.
  3. AS-2 (high): one table of 64 login nonces per board, which anyone with the door fills (a
     revoked device keeps the door); logins fail while it lasts, and the door changes only with a
     re-home. Fix: per-device and per-purpose nonce quotas.
  4. AS-3: the 16 MiB a day of s3-1 is per device, and a member can register 16; the free plan's
     5 GB fills in about 20 days. Fix: a byte budget per board or per member.
  And readings: AS-4 (lifetime caps count revoked rows), AS-10 to AS-13 (one member alone can purge,
  fence, compact with a second device, or move the log clock): whether the relay trusts one member,
  as decision O1 has it. Options: (1) fix 1 to 4 before the cutover in one pull request and decide
  the readings; (2) accept them as known limits. **Recommended: 1.**

- **Answered (H19).** **Q8 (H17-S, H1): a command whose frame the relay no longer holds, after a rejoin you confirm.**
  It is sealed again, so it applies twice if it was sequenced in the part the device skipped
  (written in SYNC.md §7). The other choice drops such a record with a notice, which can lose an
  edit that a copy of the device displaced. **Recommended: keep it as built**: a duplicate shows on
  the board and is removed by hand; a dropped edit is gone.
- **Answered (H19).** **Q9 (H17-P): who may change `.github/workflows/` and `scripts/ci/`.** A pull request that edits
  `ci.yml` or `supply-chain-base.sh` runs its own copy, so the base-commit gate (M7) does not cover
  those files. A `CODEOWNERS` file naming your GitHub account and a branch rule on `day-planner`
  (pull request and the `ci` check required, code-owner review for those paths) would.
  **Recommended: yes, at the cutover**: the rule is a repository setting only you can make; the lead
  writes the `CODEOWNERS` file once you name the account.
- **Answered (H19).** **Q10 (H17-P, H4): a source review of the riskiest crypto crates at their current versions**
  (`hpke`, `ed25519-dalek`, `chacha20poly1305`, `ring`, `rustls-webpki`), or only the rule from now
  on (every new version reviewed before it lands). **Recommended: the rule alone**: the cooldown and
  the advisories already apply to these versions, and a source review of them is days of work.
- **Answered (H19).** **Q11 (H17-P): CI's Android build tools pinned too** (`dev-setup.sh` installs them with
  sdkmanager on runners, where nothing is signed). **Recommended: no**: the signing machine uses the
  pinned archive (H2).
- **Answered (H19).** **Q12 (H17-E1): the relay's new limits**: a request body ceiling of 48 MiB per isolate (16 MiB of
  it for door and create-secret requests), 256 login and 256 admin door nonces per board and UTC
  day, 16,384 frames and 64 MiB of `restore_tail` per board and UTC day, all far above SYNC.md
  §6.2's use. **Recommended: keep them; look again after the rehearsal's measurements.**
- **Answered (H19).** **Q13 (H17-E1, L7): a former member who knows the recovery identity's id can use up its door admin
  nonces until 00:00 UTC**, delaying a recovery's revoke, reinstate or restore by up to a day (before
  H17 it could stop the whole board's logins for the day). **Recommended: accept** (written in
  SYNC.md §7).
- **Answered (H19).** **Q14 (H17-E2, L3): the recovery tool's epoch cap.** Built strict: the tool signs no mint above the
  verified restore's membership epoch, so a backup older than the board's last revocation or
  reinstatement cannot be topped up (`device/recovery_token`). Slack would reopen L3 for any raise up
  to its size, since a raise of any size above a device's epoch stops that device's backup tokens.
  **Recommended, and done in H18 unless you say otherwise: strict, plus an explicit override**: the
  tool names the relay's value and signs it only when the user passes it back
  (`--accept-read-epoch <n>`), after checking that devices were revoked or reinstated since the backup.

- **Answered (H27).** **Q15 (H20, cutover step 6): a Windows Home PC with neither Device encryption nor BitLocker.** The
  design's protection at rest assumes an encrypted disk; step 6 now stops when the PC has neither and
  names this as your decision. **Recommended:** turn on Device encryption if Settings offers it;
  if the PC has neither, accept it for now (a stolen device is outside your threat model, H16) and
  write it in the renewal register.
- **Answered (H28): applied.** **Q16 (H20, CLAUDE.md): one change under `.github/`.** The release notes the `release` workflow
  writes point to a heading that does not exist (rel-A-1, one line of `release.yml`). Held out of the
  pull request until you say so: `docs/sync/status/hardening/rel-a-1.patch` (`git apply` it).
  **Recommended: approve.** (The second change asked earlier, push CI on `day-planner` only, is
  withdrawn: step 10's required `gate` check stays, and once that ruleset exists the lead stops
  cancelling push runs (H13 ends), so no failed `gate` sits beside a pull request's.)
- **Answered (H27).** **Q17 (H22, seed 16043638606318058319): taken as option 1 by the precedent of Q3 and Q4.** A dropped
  seq that no device's durable log ever held counts as removed relay state (§31.7): nothing could
  restore it, and its device raised `RelayBehind` naming it. **Confirm, or say otherwise:** reverting
  ea88688, d03c74b and `tests/regress/16043638606318058319.json` restores the strict reading.
- **Answered (H27).** **Q18 (H22, seed 11400714819323198886, extends Q7): a re-pair on the device's own `403 relay/revoked`,
  then a relay rollback that undoes the revocation.** The device's last edit, read only by itself, is
  lost and no alarm names it (it needs a relay that rolls back after a revocation). Options: (1) a known
  limit like Q7: §31.7's retired device also covers a re-pair on its own revoked state, and SYNC.md §11
  says so; (2) an engine change: while the relay is the revocation's only source, offer the re-pair
  only after the device saw the revoking entry or a second `403` an hour later; (3) keep the strict
  reading and the seed as a known failure. **Recommended: 1** (prepared, not merged:
  `docs/sync/status/hardening/q18-option1.patch`).
- **Answered (H27).** **Q19 (H22, review): a carried control record (a pairing's Register, a Fence) whose frame the relay
  already stored, cleared by a re-seal (§24.3).** Today it is carried again (a second `PairRegistered`).
  Options: (1) §24.3 clears only `cmd` records and carried records not yet sent; a stored control
  record keeps its frame and its entry decides; (2) clear as now but never carry again a record whose
  answer said stored; (3) keep as a known limit. **Recommended: 1** (an engine change, built after
  your answer).

- **Answered (H27).** **Q20 (H24): the follow by address now ends an evidence stop as a move code does.** H24's review
  found that following a moved board by its new address set the new relay without the move code's
  path, so a disproved acknowledgement was never cleared and an evidence stop never ended there; the
  follow now takes the same path (ENG-EVID-005 and §21.3 already say a follow ends the stop; the welcome
  on the new relay checks the chain). **Recommended: keep it.** (H24's optional question, a Skip made
  under a crash halt behind the device's own unsent rotation failing once before a second Skip
  succeeds: **recommended: leave it**; either change widens a MUST for a rare, self-healing case.)

## Spec text due (for H9)

Filled from the builders' reports, beside what the earlier stages left (`device/fit.md`,
`android/notes.md`, `desktop/notes.md`, `release.md` m1-1, m3-2).

- **From H2 (builder A):** BRIDGE-DOC-001 and §9.6 step 3 (r-1): the observer removes every added
  element of step 2's list and every `meta[http-equiv]`, added itself or inside an added element, and
  never the element that contains them; the page's own `<head>` holds §9.4's policy meta, which the
  observer removes after it applied (the header sends the same policy). BRIDGE-BG-003 and §14.1 (r-3,
  r-11): the app is in the foreground while any of its activities is started (a started-activity
  count: 0 to 1 `set_zone` then `set_foreground(true)`, 1 to 0 `set_foreground(false)` then the
  leaving job; at a core opened while the count is above 0, the 0-to-1 calls); "Provides" (about
  line 1507) the same. §13.1 (m3-2, the owner's decision): "Devices: join a board" while the phone is
  unpaired ("Join a board", opens Pair, all API levels) and "Devices: health" ("Open Health", all API
  levels); the Pair row: on `done` "Paired." and the screen closes, Cancel hidden once the join is
  persisted.
- **From H3 (builder D):** `device.md`'s "Stage `desktop`. Requires:" paragraph (about line 1971) adds:
  "calls `notify_resume` on a network change and on waking from sleep (§17.9), at most once per 5 s,
  and on window focus while the session is not live, at most once per 10 s". §18.3 (the pairing
  sheet): "each under its caption, "Address" and "Code" (the Join form's words), the address never
  wrapped; a Code with the address's shape (34 base32 characters) is answered with "That is the
  second half of the address"".

- **From H6 (builder B3):** §15.8 step 5: the tool shows the `Fence`'s move code
  (`taskdeck_seal::move_code`), without which the old board's devices cannot follow it (`engine.md`
  §28.3, §28.7). §18.5: "the test backup is sealed to the new key" cannot be read back
  (`read_backup` step 10 wants the projection's current recovery key, the old one until the K entry):
  built as a fresh root wrapped to the new key and unwrapped with the retyped seed. §18.5 and §21: the
  codes `device/recovery_change_refused` and `device/recovery_change_timeout` (600,000 ms without this
  device's classification). §10.3 and §10.5's `Connect` row: `MissedRoots` after every login whose
  answer carries wraps (a re-login on `token_stale` inside a request too; `engine.md` §24.4 already
  says "after each login"). §15.8 step 2, DEV-BKP-013: `top-up` stops with its code and writes
  nothing (`restore` gives the backup as it is), the same for `device/recovery_chain` and
  `device/recovery_token`. §15.8 steps 5 and 9: the tool's entries take `at_ms` from the relay's
  `relay_now` of the last page read. Step 10's "classifies the entry at s Accept": the replay's
  accepted control entries hold seq `s` with `DeviceReinstated{dev}`. §19.2: `finish_recovery_change`
  takes `clock_step_ms`; `confirm_sheet` acts on an open `RecoveryChangeFlow`. The tool's commands
  (`top-up`, `fence --new-address`, `reinstate --device`) and output get a table in §15.8, with the
  retry rule (repeatable requests retried with §10.7's waits, signed admin operations sent once) and
  the tool's own §10.8 budget.
- **From H5 (builder B2):** §15.6: whether an `offline` destination (a USB stick, often absent) may
  be set while absent (the code applies the text: it must exist when set). §17.11: `backup_now` starts
  the work on the backup thread and returns before the file is written. §15.1 condition 6: "or can
  mint now" read as "a token is held (for any epoch), or no mint for the current epoch has failed in
  this evaluation"; after a failed mint an older epoch's token is used. §20's restore drill: the state
  hash that `taskdeck-recover restore` prints is the one equal to the backed-up board's (the legacy
  folder carries no `notes_rev`, so `import_check`'s `genesis_sha256` differs); `import_check` only
  opens the folder with the same content. §19.2: `backup_destinations` beyond the table.
- **From H1 (builder E):** `engine.md` §11.2 step 3 and ENG-SESS-002: a welcome whose `last_seq` is
  above `head.seq` is evidence `relay_behind`; §21.3 step 5 and ENG-EVID-005 then want `last_seq` ≤
  head before the stop ends (§11.1's table assumes `q ≤ head.seq`). §10.2 step 3, ENG-SEND-001 and
  ENG-SEND-004: resends go in counter order, which equals `order` except for a Skip sealed under a
  crash halt (ENG-HALT-006) ahead of earlier unsealed records; ENG-SEND-004 names that exception.
  §28.3 stage 3: the seed's base at or below `first_seq − 1` is one above which the device holds every
  frame (log floor at most base + 1), and `C_S` is read from the chain index or from a base at `S`
  (§7.10), as `chain_before` already is. `api-simulator.md`: the simulated user's resubmissions are a
  queue carried across re-pairs, and a sleeping identity's process is started for the export.
- **From H4 (builder B1):** `device.md` §15.3: a segment over 200 MiB is split at bases, so that each
  part's membership and chain come from a base (DEV-BKP-005); one base interval over 200 MiB stays one
  segment (`seal.md` §23's 256 MiB still bounds it). §15.8 step 3: a Skip or `ResetTo` reaching before
  the start file stops the restore (`recovery/older_backup`, as `engine.md` §19.9), a Tamper frame
  stops it (`recovery/tamper`), a `ResetTo` hash mismatch stops it, and the restored folder's times
  are written in UTC (the instants kept). The error catalogue gains the tool's codes: `recovery/`
  `not_nightly`, `not_segment`, `segment_chain`, `tamper`, `older_backup`, `unknown_rules`,
  `reset_mismatch`, `local_fault`, `not_next`, `output_not_empty`, `output`, `read`, `usage`,
  `refused`, `not_current_recovery`; `backup/` `meta`, `segment_frames`. §15.6: an offline
  destination's "earliest nightly file of each month" is by the local month of the file name's date.
  §23 names a vector `device-backup-names.json` that does not exist (b1-4).

## H17: the second outsider review's fixes

Each builder filled its own part. Landed: P as TT-SAL/taskdeck#96 (538b10b), S as
TT-SAL/taskdeck#97 (23e123a), E as TT-SAL/taskdeck#98 (0e58f67); their rows are under Pull requests.

### H17-S: the engine (builder S, branch `h17-sync`)

- **H1 (high) and unverified low 20: a relay's `conflict` claim no longer re-seals an own record.**
  A `conflict` with seq 0, or with a frame that does not open as this device's own, is now a claim:
  the record keeps its frame and the claim counts toward no `identity_clone`. When the reconcile the
  conflict asks for is complete, the device's own log settles it (`settle_claims` in
  `engine/send.rs`, engine.md §11.4 "Claims", ENG-RECON-010): re-sealed only when its `last_ctr` in
  `M_K` has passed the record's counter without the frame (another own frame holds it, or a rejoin
  passed over it); a record the log holds is never sealed again; a claim its own welcome contradicts
  raises `relay_protocol` and the identical frame goes again after the next scheduled welcome. Only
  a frame that opens as its own (a copy of this device) counts toward the stop of three. No format
  change; receivers keep no entry-id set (the sender-side rule closes the relay-only paths; what is
  left is in SYNC.md §7). Tests: `outsider_tests::a_seq_zero_conflict_the_log_contradicts_seals_nothing_again`
  (the report's sequence over a lying hub: on the old code the record is sealed a second time and
  the other device applies it twice), `outsider_tests::a_seq_zero_claim_is_settled_by_the_devices_own_log`,
  and the conflict rows of `engine-reconcile.json` (regenerated by `gen_reconcile.py`).
- **H1, the reviewer's case: a replayed own frame is a claim too.** The independent reviewer found
  that a `conflict` whose frame opened as this device's own was trusted as the frame at the
  record's counter without checking that counter: the relay holds every earlier own frame and
  could answer with one at its own seq, so the engine raised `restored_copy`, re-sealed the record
  at once (the other device applied it twice) and counted toward `identity_clone` (three replays
  stopped the device). `on_conflict` now takes an opened frame as evidence only when its header
  counter (`Sealer::frame_author`, under the signature `open_own` checked) is the record's; any
  other own frame keeps the record's frame, raises `relay_protocol` with `relay/conflict`, counts
  nothing, and is settled by `settle_claims` like a seq-0 claim. No format or API change. Spec:
  ENG-RECON-005, ENG-RECON-006, ENG-RECON-010, §11.4 and SYNC.md §4.3 rule 4. Test:
  `outsider_tests::a_replayed_own_frame_at_another_counter_seals_nothing_again` (three rounds of
  the report's batch, each answered with the latest own frame the log holds at its real seq; it
  fails on 9ff6b53 and on fd4cd65 with `restored_copy` and, without that check, with a frame sealed
  a second time; it passes now with each command applied once and no stop).
- **M2 (medium): the relay's wraps never halt a device.** `on_missed_roots` (`engine/epoch.rs`)
  refuses a `first_epoch` below 2 or below `M_K`'s epoch, and treats `seal/commitment` from
  `take_missed_wraps` as the relay's fault (`relay_protocol` with `seal/commitment`, the wraps not
  kept) instead of the commitment halt; the sealers keep no wrap after such a failure, and a missed
  wrap that does not open at its rotation in `classify` is dropped, not a halt (`fake.rs`, and the
  device adapter `adapt/seal_sealer.rs` in its own commit). The commitment halt stays for a wrap
  inside a rotation in the log. Spec: ENG-EPOCH-006, SEAL-WRAP-003 and `engine.md` §16.1 and §24.4
  now agree with ENG-HALT-001. Not done as the review suggested: gating on the log's own revoked
  status. A reinstated device receives its wraps at the login after its reinstatement, before it has
  classified the revoking rotation, so its revoked state is then the relay's alone (§24.4), and
  that gate would break reinstatement; with no failure able to halt, the relay's claim gains nothing.
  A device already halted this way stays halted until re-pair (a `Commitment` halt is not cleared at
  `Start`, and the engine cannot tell it from one the log caused). Tests:
  `outsider_tests::relay_wraps_that_do_not_open_never_halt` (a relay-claimed revocation with an
  epoch-1 wrap; a device revoked at epoch 2 reinstated at the model relay with wraps that do not
  open: on the old code it halts with `Commitment`), `fake::tests::a_missed_wrap_that_does_not_open_is_dropped_on_the_rotation`,
  and e2e `recovery::top_up_reinstate_and_a_truncated_top_up` (the real reinstatement still works).
- **M3 (medium): a resubmit never queues an acknowledged command again.** `export_unsent`
  (`engine/outbox.rs`) exports only `cmd` records that hold no acknowledgement and are not `seen`;
  `403 relay/revoked` (`relay_revoked` in `engine/epoch.rs`, from both the request and the frame
  refusal paths) first raises `relay_behind` with `relay/revoked` when an acknowledged record is not
  yet in the log, as `401` already did, so an acknowledged edit the relay then lost is never lost
  silently (it resolves at the next welcome of a relay that holds it). Spec: ENG-EPOCH-007, §11.9,
  §24.5 step 1. Neither the desktop nor the phone page lists the exported items (both only say
  that unsent changes are sent after the re-pair), so no screen changed. Left as it is: a frame
  sent whose answer never came is still exported, because the device cannot tell whether the relay
  stored it (written in SYNC.md §7). Test: `outsider_tests::an_acknowledged_edit_is_never_exported_for_resubmit`
  (on the old code the export carries the acknowledged command and no alarm is raised).
- **L4 (low): a socket's `second` or `displaced` no longer stops the engine.** `on_second` and
  `on_displaced` (`engine/sess.rs`) raise `relay_protocol` with `relay/second` or `relay/displaced`,
  end the session and reconnect at most once an hour (`Sess::displaced`, cleared at the next
  `Connected`), as for the relay's revocation claim; `identity_clone` and `UseThisCopy` stay for
  the log's evidence (three conflicts whose frames open as this device's own). The device's socket
  reader is unchanged: it hands both on as before, and the engine decides. Spec: ENG-SESS-003,
  §11.1, §11.6, §21.1. Test: `sess_tests::a_second_or_displaced_socket_is_a_relay_claim_with_a_slow_reconnect`
  (it replaces the test of the old behaviour; on the old code the engine stops with `identity_clone`).
- **M4 (medium, accepted by the owner, no code).** Written as a residual in SYNC.md §7 (the row
  "Relay tampering, rollback, forking, withholding") and as a known limit in the spec README §8.1:
  a relay can keep devices on separate forks until their frames meet; `Fork` evidence then; the
  fingerprint in Settings and on the phone's sync line lets the owner compare by hand before. A
  re-home from one side seeds from that side's log: the other side's devices stop with `Fork`
  evidence and keep their log and board, but what they applied after the fork is not carried (no
  code carries it: the owner moves from the side whose edits matter, or enters them again; edits
  made after the stop go with re-pair and resubmit). The same cell names the two duplicate cases the
  changes above leave: a re-seal after a rejoin the user confirmed over the frame's seq (H1), and a
  resubmit of a frame whose answer never came (M3).
- **Lows met, not caused here (both also fail on 9ff6b53):** simulator seed 7008 (`gate`
  configuration, `SIM_SEEDS=300 TD_SIM_BASE=7000`; invariant 3, enqueued entries left in their
  outboxes that no relay acknowledged, after a run with a fork, a withhold and a move): the same
  violations on the base commit; and the e2e test `backups::nightly_files_segments_retention_and_the_restore_drill`
  fails now and then at "a nightly file at the desk's head" (1 of 4 runs on the base commit, 1 of 3
  here). The other 299 seeds of that run and every default run passed.
- **Question for the owner:** none needed for these fixes. One choice was made without you: after a
  rejoin you confirm, a command whose frame the relay no longer holds is still sealed again (the
  alternative, dropping it with a notice, would lose an edit a copy of the device had displaced),
  so it can apply twice when it had been sequenced in the skipped part; SYNC.md §7 says so.

### H17-P: the supply chain and the release tools (builder P, branch `h17-supply`)

- **H2 (high): the phone's signing tools.** `scripts/release/apk-sign.sh tools` no longer runs
  `sdkmanager` (which trusts a SHA-1 from the manifest it fetches over TLS): it downloads Google's
  build-tools 37.0.0 archive for the system (`build-tools_r37_linux.zip`, `build-tools_r37_macosx.zip`,
  from `dl.google.com`) and checks its SHA-256, pinned in the script (computed from the archive after
  its SHA-1 matched the one in Google's `repository2-3.xml`); the owner accepts Google's licence at
  a prompt. The pinned SHA-256 of each file `sign` runs (`apksigner`, `lib/apksigner.jar`,
  `zipalign`, `aapt2` and the libraries `zipalign` loads, `source.properties`) is checked before
  every signing, so a changed, missing or symlinked file stops the script before the keystore
  password is asked. After signing, `scripts/release/ApkCompare.java` (run by the owner's JDK, not a
  build-tools program) compares the signed APK with the unsigned input: the same entry names, the
  same bytes in every entry outside `META-INF/MANIFEST.MF` and `META-INF/*.SF|RSA|EC|DSA`, no
  doubled name; a difference deletes the output and fails. Test:
  `scripts/tests/test-release-apk-sign.sh` (run by `scripts/tests/run.sh`, the foundation job),
  with a fake build-tools folder whose apksigner alters, adds or removes an entry (each refused,
  output deleted), whose files are changed, deleted or replaced by a link (each refused with no
  build-tools program run), and an archive that is not the pinned one (`tools` installs nothing);
  35 of its 52 cases fail on the old script. `test-apk-sign.sh` (real tools, release.yml's android
  job) passes against the pinned archive's files here. The runbook
  `docs/sync/runbooks/install-android.md` says what the owner now sees. Not covered by a test: the
  macOS pins (taken from the macOS archive, which cannot run here) and the download from Google
  (run once here by hand). Residual: `scripts/dev-setup.sh` still installs build-tools through
  `sdkmanager` for CI builds (a throwaway runner; the signing happens only on the owner's machine,
  with the pinned files).

- **H5 (high): the release compiler.** `scripts/ci/rust-dist-pins.txt` pins the `xz_hash` and the gzip
  hash of every Rust archive that CI and the release jobs install: `rustc`, `cargo`, `clippy-preview`,
  `rustfmt-preview` and `rust-std` for the four hosts (Linux, Windows MSVC, Apple silicon, Intel Mac)
  and `rust-std` for the five targets of `rust-toolchain.toml`, for 1.97.0, and `rustc`, `cargo`
  and `rust-std` of the fuzz nightly (`nightly-2026-11-20`). They were written by
  `scripts/ci/rust-dist-pins.sh`, which fetches the distribution manifest from `static.rust-lang.org`
  and checks it against its `.sha256` file (1.97.0: `3804d266...`). After rustup installs, `scripts/ci/toolchain.sh`
  reads `<toolchain>/lib/rustlib/multirust-channel-manifest.toml` (the manifest rustup
  verified the archives against, read by `scripts/ci/dist-manifest.awk`, POSIX awk) and fails unless every
  installed component and target has a pin and the same hashes; `toolchain.sh --verify [channel]`
  checks without installing, and runs in `build-desktop.sh` just before a release compile and in
  `dev-setup.sh` after the fuzz nightly installs. Every CI and release job already calls
  `toolchain.sh`. Tests: `scripts/tests/test-ci-toolchain.sh` (a fake sysroot made of the pins:
  a changed `xz_hash` or gzip hash of `rustc`, an installed target without a pin, a component missing
  from the manifest, no stored manifest, a channel without pins, another channel's hashes; the old
  script passes none of them) and `test-release-features.sh` (a release build with a changed hash
  stops before `cargo` runs). Run here: the whole `toolchain.sh` against a fresh `RUSTUP_HOME` (9 components and
  targets match); `--verify` on this container's own toolchain fails closed on an extra
  `rust-std-x86_64-pc-windows-gnu` that no job installs. Not run: the Windows and macOS runners'
  shells (the script uses POSIX awk, `cygpath` when present and bash 3.2 syntax; no job there
  has been run). Reviewer finding H5-order, fixed: the first version ran `rustc --version` before the
  check and asked `rustc --print sysroot` for the directory, so a trojaned toolchain could print a
  decoy directory or rewrite its own manifest and pass. Now the check runs right after the
  `rustup toolchain install`, `component add` and `target add` steps, before any `rustc` or `cargo`,
  and the directory comes from `rustup which --toolchain <channel> rustc` (two levels up, through
  `cygpath` where present); `--verify` runs no compiler either. Tests: `test-ci-toolchain.sh` (a fake
  `rustc` that answers `--print sysroot` with the genuine directory, one that repairs the stored
  manifest when run, and a log that must stay empty: the install and `--verify` both fail with no
  compiler run; 15 cases fail on the old order) and `test-release-features.sh` (the stand-in `rustc`
  records any run; a release build with a wrong hash stops with none). Run here: the whole script
  against a fresh `RUSTUP_HOME` (the pins check prints before `rustc --version`). The check proves
  what rustup installed, not what runs later (SYNC.md §7 residual 7). SYNC.md §8 (the pinned container and the hash-compared rebuild did not exist) and
  `docs/sync/spec/README.md` (the requirement map) now say what exists; SYNC.md §7 residual 7:
  no second build, and the C compilers, linkers and SDKs come from the runner images.

- **M6 (medium): npm packages.** `scripts/npm-cooldown.py` (step 5 of the gate, for every
  `package-lock.json` the repository tracks, today `scripts/wrangler/package-lock.json`): every package version
  must have been published at least seven days before the reference time, the earlier of now and the
  commit date of HEAD (a commit date set in the future cannot age a version), from `registry.npmjs.org`'s
  `time`; the lockfile's `integrity` must be the registry's `dist.integrity`, `resolved` must be
  the npm registry; a package or time the registry does not give is a violation and a registry that cannot be read
  exits 2 (fail closed); exemptions in `scripts/npm-cooldown-exemptions.txt` (the format of the crates'
  file; empty, all 133 locked versions are old enough today); another lockfile format that is tracked fails.
  The runbook `deploy-relay.md` now says `npm ci --ignore-scripts` (esbuild, workerd and fsevents have
  install scripts; wrangler 4.166.0 runs and bundles the Worker without them: `relay/deploy.sh --dry-run` with
  the copy that `dev-setup.sh` installs that way, here) and what to do when it fails. SYNC.md section 7
  residual 9 says what stays: wrangler sees `TOKEN_KEY` and `CREATE_SECRET` while it uploads them. `relay/deploy.sh`
  is untouched. Tests: `scripts/tests/test-npm-cooldown.sh` (38 cases; offline, with made-up registry answers).
- **M9 (medium): accepted, no code.** SYNC.md section 7 residual 10: the Windows x86_64 build links `ring`'s
  prebuilt NASM objects, which nothing regenerates or checks.

- **H4 and M8 (high, medium): a review record for the crypto-closure crates, in place of the cargo-vet
  that never existed.** `supply-chain/crypto-closure.txt` lists 45 crates (the seal's signatures, key
  agreement, HPKE, AEAD, KDF, MAC, hashes and randomness with their crypto dependencies, and the TLS
  stack: rustls, ring, the verifiers, the root stores, `ureq`, `cc`), derived from `Cargo.lock`.
  `supply-chain/reviews.txt` has one line for each (crate, version) that the root lockfile or a fuzz
  workspace's pins: 48 `baseline` lines (adopted on 2026-11-30, when the rule began, without a source
  review; only that date is accepted for the kind) and one `delta` line for `curve25519-dalek` 5.1.0
  with its note `supply-chain/notes/curve25519-dalek-5.0.0-to-5.1.0.md`. `scripts/crypto-closure.py`
  (step 4 of `scripts/supply-chain.sh`) fails when a pinned version of a listed crate has no line, when a
  cooldown exemption names a listed crate and its exact version has no `source` or `delta` line, and
  when the record is malformed (bad kind or date, a missing or empty note file, a doubled line).
  The dalek review: the whole 5.0.0 to 5.1.0 difference read (2,854 lines; `src/` 2,015); no new
  `unsafe`, I/O or network, `build.rs` byte-identical, no changed constant (the two new ones, the
  basepoint times 2^128 and its table of odd multiples, were recomputed with independent integer
  arithmetic for both the u64 and the u32 limb layouts: equal), the squaring is the old loop moved out
  unchanged, the AVX-512 fix is in a backend TaskDeck does not compile; the lockfile is unchanged and
  5.1.0 stays. Tests: `scripts/tests/test-crypto-closure.sh` (54 cases: a new version without a line,
  a fuzz lockfile without one, an exemption without a delta review, the shipped record, and the
  shipped dalek exemption failing once its delta line is removed or replaced by a baseline line; it
  fails on the old tree, which has no record at all). SYNC.md section 7 residual 8 says the baseline
  is unreviewed and that cargo-vet was not adopted.

- **Low 32, and a hole found while doing M7: the fuzz lockfiles, and crate names in the cooldown.**
  `scripts/supply-chain.sh` now runs deny, audit and the cooldown on every `Cargo.lock` below the root
  as well (`crates/taskdeck-core/fuzz`, `crates/taskdeck-seal/fuzz`: `cargo-deny --manifest-path ...
  --config <deny.toml with unused-ignored-advisory allowed>`, `cargo-audit -f <lock>`, `cooldown.sh
  --lockfile <lock>`, whose base is that file at the base commit, or empty when the base has none),
  and `changes.sh` marks the `supply` area for a change to any `Cargo.lock`, `supply-chain/` or the new
  scripts (a fuzz lockfile change did not run the supply job before). Found on the way: a package
  name in a lockfile went unchecked into the configuration file that `cooldown.py` hands to curl, so
  a lockfile of a pull request could add an `output` option and make curl write a file on the runner
  (reproduced on the old script: a crafted name created a file of the attacker's choosing); a name outside
  `[A-Za-z0-9_-]` is now a violation and never reaches curl. This matters most for M7: the gate
  now reads a pull request's lockfiles inside a copy of the gate. Tests: `test-cooldown.sh` (a crate name that
  writes a file fails on the old script, passes now; a fuzz lockfile is compared with its own file at the
  base), `test-supply-chain.sh` (the fuzz workspaces' deny, audit and cooldown run and fail the run),
  `test-ci-changes.sh`. The base-commit gate of that pull request itself still ran the old script (no secrets, a
  read-only token); since #96 merged, the base runs the fixed one.

- **M7 (medium): the supply gate from the base commit.** `scripts/ci/supply-chain-base.sh`, run by a new
  step of the `supply-chain` job on pull requests only (after the tree's own gate, `!cancelled()`, so the job
  fails if either run fails): it makes a second copy of the checked-out tree in a separate directory,
  replaces in it every file of the gate and its policy (`scripts/supply-chain.sh`, `cooldown.sh`,
  `cooldown.py`, `cooldown-exemptions.txt`, `crypto-closure.py`, `npm-cooldown.py`, `npm-cooldown-exemptions.txt`,
  `dev-setup.sh` with the tool pins, `scripts/ci/supply-chain.sh`, `deny.toml`, `.cargo/audit.toml`,
  `supply-chain/`) by its version at `github.event.pull_request.base.sha` (a file the base lacks is
  removed from the copy), and runs the base's gate there on the pull request's lockfiles, manifests and
  sources as data; a failure says that a change to the gate or its policy must land on its own first. Push
  runs keep the tree's gate. This pull request passes the base's gate (run here: the old three-check gate, on
  this tree's lockfiles, all passed): it changes no lockfile and needs no policy relaxation, and
  `curve25519-dalek` stays at 5.1.0. Tests: `scripts/tests/test-ci-supply-chain-base.sh` (a scratch repository
  with a stand-in gate: a pull request that adds its own exemption, or rewrites the gate script, or deletes a
  policy file, passes its own gate and fails the base's; an exemption landed first passes; a policy file the
  base lacks is not in the copy; a bad base fails) and `test-ci-workflow.sh` (the step exists, runs on pull
  requests, gets the base sha). Not covered by a test: the step on GitHub itself (it needs a pull request). Left to
  the owner: a pull request that edits `ci.yml` or this script still runs its own workflow; CODEOWNERS and
  branch protection are what close that (SYNC.md section 7, residual 11; question below).

- **Low 34: fork pull requests and release-named artifacts.** The seven owner-facing uploads of `release.yml`
  (`taskdeck-windows` and the rest) and the two of `ci.yml`'s android job (`taskdeck-release-unsigned`,
  `taskdeck-rehearsal`) carry `if: github.event_name != 'pull_request' || the head repository is this one`; the builds
  and checks still run for a fork. Test: `scripts/tests/test-workflow-fork-uploads.sh` (fails on the old files).

**Questions for the owner (builder P).**
1. Who may change `.github/workflows/` and `scripts/ci/`? A pull request that edits `ci.yml` or
   `scripts/ci/supply-chain-base.sh` runs its own copy, so the base-commit gate (M7) does not protect those two
   files; a CODEOWNERS file for the gate, its policy, the workflows and `supply-chain/`, with branch protection
   that requires the owner's review of it, would. It needs the owner's GitHub name and a repository setting, so it is not done.
2. The review record is a baseline without a source review (SYNC.md section 7, residual 8). Does the owner want a
   source review of the highest-risk versions (`hpke`, `ed25519-dalek`, `chacha20poly1305`, `ring`, `rustls-webpki`)
   next, as `source` lines, or is the rule from now on enough?
3. `scripts/dev-setup.sh` still installs the build-tools for CI's Android build through `sdkmanager` (a throwaway
   runner; nothing is signed there). Pinning them too is a small change if the owner wants it.
4. The Windows and macOS runners' shells could not be run here: `toolchain.sh --verify` and the new pins are
   reasoned for them (POSIX awk, `cygpath` when present, bash 3.2 syntax) and run on Linux only. The first pull
   request run will show.

### H17-E: the relay, the content paths and the phone (builders E1 and E2)

#### The relay (builder E1, branch `h17-relay`)

Each item: the finding of the second outsider review (`outsider-review.md`, kept outside the
repository), what changed, the test.

- **M1 (medium): door holders pin Worker memory with slow 4 MiB bodies.** `relay/worker.js` and
  `relay/standby.js` reserve a request's `Content-Length` in a `BodyBudget` (`relay-core.js`) before they
  read a byte: 48 MiB per isolate or standby process, 16 MiB of it for door and create-secret requests
  (4 full appends; a few devices send one 4 MiB append each at a time, so normal use stays far below).
  A request that does not fit gets `503 relay/object_unavailable` from the gate, which clients already
  treat as unreachable (no new code, no client change). The reservation is given back when the answer is
  decided. The Worker now reads the body stream itself (`readStream`) and cancels it when the deadline
  wins or when more than `Content-Length` bytes arrive. RELAY-GATE-006's full read is kept; RELAY-GATE-012
  is new (CHANGES.md). Tests: `relay/test/worker.test.mjs` (a stalled append body is cancelled at its
  deadline; the fourth door append and the twelfth append in all are refused unread; the freed bytes are
  usable again) fail on the old code; `relay/test/standby.test.mjs` (the same refusal on raw sockets).
  The model relay has no front and no clock of bodies, so it is unchanged for this item.
- **L7 and L8 (low): the door's nonces had no count, and a fenced board stayed open to them.**
  `relay-core.js` counts the nonces the door asks for in three new columns of the board row
  (`nonce_day`, `nonce_login`, `nonce_admin`; an older board gains them by `ALTER`, RELAY-STORE-009,
  as `app_bytes` did): at most 256 login nonces and, apart, 256 admin nonces a board and UTC day, then
  `429 relay/budget` with `until`, nothing written (RELAY-BUDGET-006). Tokens' and the create secret's
  nonces are not counted. `login-nonce` still works on a fenced board (a device logs in there to read
  the Fence) and the count applies there as a count only. Separate counts mean a login-nonce flood
  never blocks the recovery identity's admin nonces (the reverse, a flood of admin nonces by someone
  who knows a recovery identity's id, pauses them until 00:00 UTC: accepted, written in SYNC.md §7's
  DoS row). Reused the code `relay/budget`, so no client changes. A door nonce now writes one more
  row (relay.md §16.1, the import's total 10,321). L8's runbook part: `lost-device.md` section D says
  that the old board stays alive after Reset trust or a move, to make the new board on a separate
  Worker, to delete the old Worker (never while the new board shares it: deleting a Worker deletes
  every board on it) or to revoke the devices before pressing Reset trust. Tests:
  `relay/test/vectors/cases-c.mjs` (the 257th door login nonce, the 257th admin nonce, the separate
  counts, the next day, the fenced board; fail on the old code), `relay/test/scan.test.mjs` (the
  migration), the rows families updated by one row. The model relay does not model nonces
  (`relay_conformance.rs` skips the nonce routes), so its code is unchanged and its comments say
  so. The runbook text cannot be driven by a test.
- **Unverified lows 3 and 6: `restore_tail` and `seed-tail` frames skip the budgets.** Checked who can
  call each. `restore_tail` takes the nonce and the signature of any current device, over a member's
  token or the door, with frames of any registered author at the head: a plain member can store its own
  frames through it without any budget. Now it has a budget of its own, by board and UTC day: 16,384
  frames and 64 MiB (twice the board's 32 MiB), `429 relay/budget` with `until` beyond, nothing
  stored (RELAY-BUDGET-007; three more columns of the board row, `restore_day`, `restore_frames`,
  `restore_bytes`, added to older boards with the nonce columns by RELAY-STORE-009). A separate
  budget, so that the engine's restore after a rollback is not refused by the day's normal appends.
  `seed-tail` is reachable only while a board is seeding, and a board is seeded only by `admin/seed`,
  which takes the create secret alone; so it stays uncounted, and relay.md §14.1 says why (next to the
  recovery identity's frames, which only its holder can author). The model relay has the same budget
  (`crates/taskdeck-sync/src/sim/relay/admin.rs`). Tests: the two new cases of `relay-restore.json`
  the byte limit as a case of `relay-restore.json` (`cases-c.mjs`: 64 requests of 1 MiB, then the
  65th; the next day), run by both the JavaScript suite and `relay_conformance.rs`, and the frame limit in
  `relay/test/restore-budget.test.mjs` (the day's count preset in the board row, because 256 requests of
  64 frames would make a 5 MB vector file: the 16,384th frame passes, the next is refused for a member
  and for the recovery identity, the next day starts again; the model relay's frame limit shares the
  condition with the byte limit but is not driven by a vector); they fail on the old code. The platform's
  rows-read counter also counts the board row the count updates, so §16.1's bounds read one more for a
  door nonce and for `restore_tail` (the Worker target's `relay-rows` cases found it). **Open for the engine:** `engine.md` §21.3's
  `restore_result` turns any refusal it does not know, a `429` too, into a `relay/protocol` alarm and
  drops the tail; a restore of more than 16,384 frames in a UTC day would meet it (a rollback of days
  of a busy board is a few thousand frames, so not in normal use). Not changed here (stage `engine`'s).
- **Unverified lows 1 and 31: `relay/deploy.sh` read a failed `wrangler secret list` as "no TOKEN_KEY".**
  `has_secret` hid wrangler's errors (`2>/dev/null | grep -q`), so a redeploy whose list failed (network,
  an expired login) wrote a new TOKEN_KEY, a new relay for every device. Now `list_secrets` requires
  wrangler's exit status 0 and a JSON array in its answer; otherwise the script says why (wrangler's last
  lines), changes no secret and exits 1, in the deploy (after the code upload, which is only the same
  code again; it says so), in `--open` and in `--close` (which now also reads the list, and says
  "nothing to delete" when the create secret is absent). Test: `relay/test/deploy.test.mjs`, a fake
  `wrangler` on the PATH (a failing list and a garbage list for each mode: no secret written or
  deleted; a readable list keeps TOKEN_KEY, writes it once when truly absent); it runs in the relay
  stage's `bash relay/test/run.sh core` and fails on the old script. `deploy-relay.md` step 13 says
  what the owner sees and does.
- **Unverified low 5: a closed create secret may still be accepted by isolates that cached it. Left as
  it is, documented.** The Worker's only copy of `CREATE_SECRET` is the decoded Config that `configOf`
  keeps in a `WeakMap` keyed by the isolate's `env` (RELAY-GEN-006 asks for exactly that); a secret
  change is a new version with a new `env`, so the entry cannot outlive the value the platform gave the
  isolate. Not caching would change nothing: an old isolate's `env.CREATE_SECRET` holds the old value
  itself, until the platform retires it. The window is the platform's roll-out time; it is recorded as
  residual 7 in SYNC.md §7 (what the secret can do: make or move a board, read nothing). No test: it
  depends on the platform's version roll-out, which no local test drives. On the standby the secret
  is an environment variable of the process, so closing it there means restarting the process
  (relay.md §17.2).

Questions for the owner: none that block. Two things to know: (1) the in-flight body ceiling (48 MiB, 16
MiB for door and create-secret requests) and the nonce and restore budgets (256 and 256 a day; 16,384
frames and 64 MiB a day) are set far above the use SYNC.md §6.2 describes; the owner may want other
figures once the rehearsal measures real use. (2) The engine's `restore_result` treats a `429` as a
protocol alarm (see above), a point for stage `engine`.

#### The content paths and the phone (builder E2, branch `h17-device`)

Each change is one commit on `h17-device`; the finding ids are the review's (decision H17).

- **H3 and L6, the phone's TLS (`android:`).** The vendored `rustls-platform-verifier` AAR is gone
  (`android/vendor/maven`, its Gradle repository, dependency, catalogue entry, ProGuard rule and
  verification-metadata entries, the `initPlatform` JNI entry and its Kotlin call). The shell passes
  `"bundled"` at every API level; `TrustRoots::Platform` resolves to `Bundled` in the Android build of
  `taskdeck-device` (`net::tls::resolve`), and `rustls-platform-verifier` and ureq's `platform-verifier`
  feature are non-Android dependencies, so the Android build graph holds neither (`cargo tree --target
  aarch64-linux-android -p taskdeck-android` shows none). `Cargo.lock` changes by one line (the
  dependency of `taskdeck-android`). The reason and the L6 residual (Android checks no revocation; the
  bundled roots arrive with app updates; pinning the relay's certificate is the stronger fix and is not
  done) are in `bridge.md` §12.6, `android/vendor/README.md` and `SYNC.md` §7 residual 7. Test:
  `scripts/tests/test-android-no-platform-verifier.sh` (fails on the old tree: six of six),
  `net::tls::tests::platform_is_the_platform_verifier_only_where_it_exists`, `OpenConfigTest`,
  `NativeSurfaceTest`. Run here: `bash android/ci.sh unit` (Gradle with dependency verification and the
  Kotlin tests, the crate's tests with `test-trust`, the page's Node tests) passed, and `bash android/ci.sh
  link` linked `libtaskdeck.so` for the three ABIs with 16 KB pages.
- **M5, the overlay cap (`core:`, `device:`).** `Overlay::sealed` shares the 5,000-event cap equally
  between the calendars (what a small one does not use goes to the larger ones, the same on every
  device); a calendar that lost events shows the count it holds and a problem line starting
  `Not all events are shown:`; `Overlay::is_cut` tells the planner, and Reflow refuses on a cut overlay
  with `core/overlay_cut` instead of planning over meetings it cannot see (desktop and phone both go
  through `compile`). The status count is what is shown, not what the feed held. Tests:
  `overlay::tests` (a big feed first, two big feeds, a failed feed, sealing twice),
  `tests/compile.rs::reflow_refuses_on_an_overlay_the_cap_cut`,
  `fetchers::tests::a_big_feed_does_not_push_the_later_calendars_out_and_says_what_it_lost` (the round
  with a 7,000-event feed ahead of two small ones; fails on the old code, which kept 5,000 of the first).
- **L5, the parse (`core:`, `device:`).** `ics::parse_until` asks a stop callback every 64 steps and
  events (the core still reads no clock); the device's callback is a 10 s deadline and the quit flag. A
  feed that runs out keeps its previous events and its status says `device/ics_parse_time`; a stop by
  the quit flag records nothing. In the walk: a rule that ends before the window has no day in it at
  once, a rule without COUNT starts one period before the window, and a period is charged by the dates
  its lists name (373 for a yearly rule of 12 months and 31 days). The step-budget tests now give their
  year-1 rules a COUNT (a COUNT is counted from DTSTART, so those cannot be skipped); what they assert is
  unchanged. Tests: `ics::tests` (ten thousand yearly and monthly rules with an UNTIL long ago, counted
  by stop-callback asks since the core may not read a clock; the skip-ahead against the walk from the
  start for 14 rules and 5 starts; the stop callback), `fetch::ics::tests::ten_thousand_hostile_rules_parse_within_the_deadline`
  (the report's file with a timer, in the device crate) and `a_parse_past_its_deadline_or_the_quit_flag_is_parse_time`,
  `fetchers::tests::a_parse_that_ran_out_of_time_keeps_the_earlier_events_and_says_so`. The old parser ran
  the ten-thousand-rule file for more than three minutes in a debug build without ending.
- **Unverified low 25, the address guard (`device:`).** The SIIT form `::ffff:0:a.b.c.d` is now read as
  the IPv4 address it carries; NAT64, 6to4 and Teredo already lie wholly in refused ranges. Test:
  `fetch::guard::tests::every_form_that_embeds_ipv4_is_checked_as_ipv4`.
- **Unverified lows 26 and 30, the page's HTML policy (`android:`).** `ttHtml` refuses an `on*`
  attribute after whitespace, a slash or a quote (`<svg/onload=…>`, `<b class="x"onclick=…>`); the
  script's hash in the page's CSP meta follows (Gradle recomputes it). Test: seven new vectors in
  `tt-policy.json`, run by `android/page/test/page-functions.test.mjs`.
- **Unverified low 28, the name lookup (`device:`).** Feed and weather hosts are resolved on a helper
  thread that is waited for until the fetch's deadline (`device/ics_timeout` past it; at most eight
  lookups out at once). Test: `fetch::guard::tests::a_lookup_that_never_answers_stops_at_the_deadline`
  (a resolver that sleeps; it returns in the deadline). A lookup the operating system never ends keeps
  its thread until it does; the cap bounds them.
- **L3, the recovery tool's mint (`device:`).** `RecoveryLink::read_token` takes an epoch cap: the start
  file's membership epoch for the top-up (`Restore::membership_epoch`), the replayed membership's for the
  token after a reinstatement. A `relay/stale_epoch` that names a higher `read_epoch` ends the step with
  `device/recovery_token` before anything is signed. Test:
  `recovery_online::tests::a_read_epoch_above_the_restores_is_never_signed` (the relay answering
  4294967295: one mint, at epoch 1), and the caps the steps pass in `taskdeck-recover` `tests/online.rs`.
  **A cost the owner should know:** an old backup of a board whose epoch has moved on since (a
  revocation or reinstatement after the backup, then a mint or purge at the new epoch) can no longer be
  topped up; the tool says `device/recovery_token` and the user restores the backup as it is or takes a
  newer one. The end-to-end recovery test showed it (after a reinstatement and a purge the old file's
  top-up used to meet the truncated page); it now expects `device/recovery_token`.
- **L9, pairing slot B (`desktop:`, `spec:`).** The desktop's default device name is `Desktop` (it read
  `COMPUTERNAME`, `HOSTNAME` and `/etc/hostname`); the phone starts with `Build.MODEL` and no longer
  reads `Settings.Global` `device_name`, the name its user gave it. The exposure (the name, the rules
  and the HPKE public key of a joining device are visible to the relay during pairing) is stated in
  `seal.md` §17.3 and `SYNC.md` §7 residual 8; the pairing format is unchanged. Tests:
  `deck::tests::the_default_device_name_is_not_the_computers`,
  `OpenConfigTest.aPhoneStartsWithItsModelNameAndNothingTheUserTyped`. The pairing screens' look is
  not driven by a test.
- **Specs (`spec:`).** `bridge.md` §9.5, §11.2, §11.3, §12.4, §12.6; `core.md` §13.4, §14.6 and the API
  (new `CORE-OVL-001`, `CORE-OVL-002`, `core/overlay_cut`); `device.md` §10.1, §13.1.2, §13.1.4, §15.8,
  §21, §25 (new code `device/ics_parse_time`); `seal.md` §17.3; one row each in `CHANGES.md`.

Not done, and why: nothing in this part waits on the owner except the question below. Not driven by a
test: a real Android handshake (no device).

Question for the owner: should the recovery tool's epoch cap stay at the restore's own membership epoch
(strict, as asked), or allow some slack (say 16 epochs above it) so that a backup a few rotations old
can still be topped up? With slack, a relay could still make the tool sign a raise of that size.


## H18: the H17 reviewers' notes

- **N1 (engine, closes the H17-E1 reviewer's note on the restore budget).** A `429` on a `RestoreTail`
  or on a repair call keeps the restore, raises no alarm and sends the same request again, unchanged,
  after `until` (the next 00:00 UTC when it is absent, and at least a second after the answer); the
  tick is armed for it. `repair_result`'s old 429 path dropped the repair and went on: it now waits and
  sends the repair again before the next restore request. A restart loses only the wait (the next
  welcome starts the restore as before). Spec: engine.md §21.3 step 4 and ENG-EVID-004, CHANGES.md.
  Tests (`engine/relay_tests.rs`, each fails on the old code): the first `RestoreTail` refused with
  `until` (no alarm, no request before `until`, the restore completes), the same without `until`
  (waits for midnight), a repair refused `429`, and a restart while waiting.
  Its reviewer found that `until`, a time of the relay's clock, was compared with the device's own: a
  device ten minutes ahead found it already past and sent its restore request (up to 1 MiB) again every
  second until the relay's midnight, 602 requests where one waits. `tail_wait` now reads `until` with
  the measured skew (`until + skew`), caps it at the relay clock's next 00:00 UTC plus a minute (so a
  relay naming the year 3000 delays a day, not until a restart), and waits a minute, doubling up to an
  hour, after a refusal whose `until` is already past here. Spec: §21.3 step 4, ENG-EVID-004, §27.3 and
  RELAY-STORE-006 (`relay_now` also reads that `until`), CHANGES.md. Tests (the test network gained a
  relay clock behind the devices'): `a_budget_refusal_is_waited_out_on_the_relays_clock_whatever_the_skew`
  (10 minutes ahead, 10 minutes behind, 3 hours ahead: one refusal, sent again within two minutes of the
  relay's midnight; 601 refusals before), `a_budget_refusal_whose_until_has_passed_backs_off_from_a_minute`
  and `a_budget_refusal_waits_at_most_until_the_relays_next_midnight`. The copy of a request kept for a
  `429` (up to 1 MiB) is dropped once the request is answered `Ok`, where it stayed until the next
  request replaced it (`a_restore_request_answered_ok_is_not_kept`).
  The recheck of the branch found that `tail_wait` took the relay's next midnight from `wall - skew`,
  which is the relay's own `relay_now`, and that `next_utc_midnight` overflowed for one in the last
  seven hours of the `i64` range: a relay could panic a debug build and wrap the wait in a release one.
  `next_utc_midnight` now saturates, every sum in `tail_wait` saturates, and the wait is capped at a
  day and a minute of the device's own clock, as step 4 already said (the skew measurement already
  saturated). An out-of-range `relay_now` is not refused: an in-range lie (the year 9000) does the same,
  and either only bounds this wait and moves the skew warning (§27.3). No other engine or device sum
  takes `relay_now` or the skew. Test: `a_relay_now_at_either_end_of_the_range_neither_overflows_nor_stretches_a_budget_wait`
  (`relay_now` of `i64::MAX - 1000` and of `i64::MIN + 1000`, `until` absent, at either end of the
  range or equal to `relay_now`: sent again within a day and two minutes; it panicked before).
  The recheck also found that an `until` in the future waited only until then, at least a second, and
  reset the backoff: a relay answering `until = relay_now + 1 s` had the restore request (up to 1 MiB)
  sent again about once a second. Every `429` now waits at least the backoff an already-passed `until`
  gets (a minute, doubling for each `429` in a row, up to an hour), whatever its `until`; a legitimate
  `until`, the relay's next midnight, is not delayed by it. Spec: §21.3 step 4 and ENG-EVID-004,
  CHANGES.md. Test: `a_budget_refusal_whose_until_is_a_second_away_backs_off_as_a_passed_one_does` (ten
  such refusals, spaced 1, 2, 4 ... 60 minutes; a second apart before). The count of `429`s in a row
  was reset by a restore answered `Ok` but not when a welcome showing the relay's head moved dropped
  the refused request; it now starts again there too (the wait already set stays: the relay's budget
  still holds). Spec: §21.3 step 4, CHANGES.md. Test:
  `a_welcome_that_drops_a_refused_restore_request_starts_the_backoff_again` (the first refusal from
  the new head waits a minute; 32 minutes before).
  The 1,000-seed simulator at base 16043638606318057955 fails three seeds (16043638606318058319 and
  16043638606318058932 on invariant 2, 16043638606318058504 on invariant 4). They predate H18: run one at a time (`TD_SIM_BASE=<seed> SIM_SEEDS=1`) on
  38971f8, before any H18 commit, they fail on the same invariants at the same trace lines with the
  same `trace_sha256`, as they do at c142d46 and after this round's fixes (997 of the 1,000 pass). They
  stay an open item of the simulator, with no regression file here.

- **N2 (recovery tool, the owner's Q14 as recommended; closes the H17-E2 reviewer's note).** The strict
  cap stays the default. The refusal's message now names the relay's `read_epoch` and says to run
  again with `--accept-read-epoch <n>` only if devices were revoked or reinstated, or the board was
  purged (its reviewer: a purge's rotation raises the relay's `read_epoch` too; the message, the usage
  text, device.md §15.8 and the runbook now say so), since the backup.
  With the flag the tool signs one mint at exactly the relay's value, never another value or above it.
  The flag is on `top-up`, `fence` and `reinstate` (the later tokens of a reinstatement stay capped by
  the replay); on any other command it is a usage error (its reviewer's note: it was silently ignored). `RecoveryLink::read_token` and `online::top_up` take the new parameter (device.md §15.8
  and §25, CHANGES.md). Tests: `an_accepted_read_epoch_is_signed_only_when_it_is_the_relays_value`
  (`recovery_online.rs`: refused without the flag, signed with the matching flag, refused when it
  differs), `the_accepted_read_epoch_reaches_the_first_token_only` and `the_read_epoch_override_is_one_number`
  (the tool), and the e2e `top_up_reinstate_and_a_truncated_top_up` against the real Worker (refused,
  refused with a wrong value, a token signed with the relay's value). Runbook: `lost-device.md` section
  G (no top-up step existed in the runbooks; the paragraph is new there; it was section E on its
  branch and became G when H20's sections E and F were merged before it).

- **N3 (relay, closes the H17-E1 reviewer's note on `deploy.sh`).** `list_secrets` now reads wrangler's
  stdout as a whole with node: it must parse as an array of objects that each have a string `name`,
  else the script fails closed as before (no secret changed, exit 1, wrangler's last lines printed;
  stderr is kept apart and shown only in that failure). `has_secret` matches a whole name, so a field
  that merely holds the string `TOKEN_KEY` no longer counts. Tests (`relay/test/deploy.test.mjs`, which
  fail on the old script): a fake wrangler that exits 0 and prints `[WARNING] something [x]`, an
  object without `name`, a non-array, a list followed by a warning line, each failing closed for
  deploy, `--open` and `--close`; and a decoy whose `type` is `TOKEN_KEY`.

- **N4 (supply chain, closes the H17-P reviewer's note on the baseline).** `scripts/crypto-closure.py`
  holds `FROZEN_BASELINE`, the 48 (crate, version) pairs of the baseline lines at 38971f8; a baseline
  line for another pair fails with "the baseline is frozen", so a new version needs a source or delta
  line (`--suggest`, which printed baseline lines, is gone). `--frozen <file>` replaces the list for the
  test's made-up records only; the gate never passes it. Test (`test-crypto-closure.sh`, fails on the
  old script): a baseline line added for a new version on top of the shipped record fails, the same
  version with a source line passes, and a made-up record's baseline line outside its frozen file fails.
  SYNC.md section 7's residual 8 says so in a sentence, and (its reviewer's note) that the list itself is
  reviewed like the record: a pull request that only extends it passes the check.

- **N5 (supply chain, closes the H17-P reviewer's note on `.npmrc`).** `scripts/npm-cooldown.py` lists
  the tracked files (`git ls-files`) and fails on any tracked `.npmrc`, at the root or below and its
  name in any letter case (`.NPMRC` is the same file on the owner's Mac), whatever it holds, with or
  without `--lockfile`. The first version failed only on a line that set `registry`, a
  `@scope:registry` or `replace-registry-host`; its reviewer showed that npm's ini parser also reads
  `registry #x=`, a key after a byte-order mark and `registry[]=` as the registry, which that check
  passed. The repository tracks none, so the simpler rule costs nothing. The commit that made it so
  also added a stray `scripts/__pycache__/npm-cooldown.cpython-313.pyc` (found by the recheck): it is
  removed, `.gitignore` now ignores `__pycache__/` and `*.pyc`, and `git diff --stat 38971f8..HEAD`
  shows no other unintended file. Tests in
  `test-npm-cooldown.sh`: the three settings, a spaced and capitalised one and a quoted key (the first
  version caught these too: it stripped quotes from the key; the recheck corrected this text and the
  script's docstring, which listed a quoted key among the forms it missed), then, each failing on the
  first version, a comment after the key, a byte-order mark, a trailing `[]`, a file without a registry
  setting and a `.NPMRC`; a root file and an explicit lockfile; the repository itself tracks none (in
  any letter case).

- **N6 (test hygiene, closes the H17-P reviewer's note on `test-cooldown.sh`).** The case "no file was
  written" used `--index-dir`, so curl never ran; it is renamed for what it checks, and a new case puts
  a stand-in `curl` on the PATH that logs its arguments and the `-K` file, with a lockfile holding one
  honest crate and the hostile name: https only and TLS 1.2, one `url` and one `output` (the honest
  crate at the index), nothing of the hostile name. Shown to be real: with the name check in
  `cooldown.py` disabled, three of its assertions fail.

- **N7 (CI flakes, closes the H17-E2 reviewer's note on L5's timing test).** The test is
  `fetch::ics::tests::ten_thousand_hostile_rules_parse_within_the_deadline` (in the device crate, not
  core). It now accepts a parse that finishes or one that the 8 s deadline stops (`ParseTime`, and then
  only at or after the deadline), refuses any other error, and bounds the time at the deadline plus 22 s
  (it took 0.25 s a case here), so a slow runner cannot fail it while minutes of work still do. It bounds
  the total time only: these files finish in a quarter of a second, so it passes with the deadline
  ignored (its reviewer checked; the first wording here and in its comment said otherwise, and both now
  say this). The deadline is pinned by `a_parse_past_its_deadline_or_the_quit_flag_is_parse_time`
  (100 ms on a file of minutes of work, under 3 s), which fails when the deadline is ignored.

- **N8 (test, closes the H17-S reviewer's note on M2's adapter branch).** Done, in 60 lines with the
  existing helpers: `seal_sealer::tests::a_missed_wrap_that_does_not_open_at_its_rotation_is_dropped_by_the_adapter`
  adds a second device with `AddDevice`, gives it a junk wrap for epoch 2 (kept, as the relay's wrap
  is, until the rotation records its commitment), then classifies a rotation that revokes it from its
  own view: accepted, no halt, no root learned, the wrap dropped. With the drop removed from
  `classify` the test fails.

- **N9 (docs, closes the H17-E1 reviewer's note on M1).** `relay.md` §6.2 (a paragraph after the
  deadline's) and `SYNC.md` §7 (the DoS row's residual) say that a holder of the relay address can
  fill an isolate's door and create-secret share of the body budget (16 MiB) with slow requests, so
  door-credentialed requests there (recovery's admin nonces, tokenless logins, a new device's pairing
  slots) get 503 while those requests last, and token requests are unaffected. Its reviewer: the holder
  can send a new slow request as each one reaches its deadline, so the refusal can be kept up; both
  texts now say so instead of reading as a one-off window. CHANGES.md has a row; no rule changed.

- **N10 (docs, closes the H17-P reviewer's note on residual 11).** `SYNC.md` §7, residual 11, adds
  `scripts/ci/changes.sh`, `scripts/ci/toolchain.sh` and `scripts/ci/rust-dist-pins.txt` to the files
  a pull request still changes under its own rules.

- **N11 (docs, closes the H17-S reviewer's note on M3).** `engine.md` §24.5 step 1 says that after a
  `403 relay/revoked` an acknowledged record that the relay truly lost is neither exported nor
  resubmitted, that the `relay_behind` alarm is its trace, and that the user enters the edit again.
  CHANGES.md has a row; no rule changed.

- **N12 (docs, closes the H17-E2 reviewer's note on the requirement map).** `spec-lint.sh` does not
  check the quoted text of a row: it checks the section reference, the order, that each leaf section
  has a row, and that the clause ids exist (`scripts/spec-lint.py`), so no quote has to match anything.
  The two stale rows (README, §7 row 10 "TLS verified from the OS trust store everywhere", and §8
  "the platform verifier's AAR is vendored by checksum") now say what is built and keep the old words
  in a parenthesis, and the second maps to `BRIDGE-TRUST-001` as well. `SYNC.md` §8's own sentence
  about the vendored AAR, which the row quoted, was stale for the same reason and is corrected.
  `SYNC_PLAN.md` is untouched. `spec-lint` passes (990 clauses, 502 rows). CHANGES.md has a row for the
  two map edits, as earlier map edits do (its reviewer's note).

## H20: the cutover runbooks' audit

Each bullet is one item id of the audit: what changed, and where. Code changes have their commits (`release:`, `relay:`, `device:`) and tests; every other change is in `docs/sync/runbooks/`.

- **cut-B-1.** fixed in code (`release:`): `scripts/tests/test-release-mode.sh` builds its "no key" fixtures from the committed `allowed_signers`' comment lines and accepts the file empty or with one key; run both ways (13 of 49 failed before).
- **and-1.** `install-android.md` (header, "A release" R1/R2 go to `~/taskdeck`, check the tag and a clean tree), `install-macos.md` (intro, R5 signs from `~/taskdeck`), `cutover.md` steps 16 and 18, `deploy-relay.md` step 5 and "What differs": a release is signed only from `~/taskdeck` at the verified tag. The clean-tree guard of `install-macos.md` R5 and `install-android.md` R1 is `git status --porcelain --untracked-files=no`: the `npm ci` of `deploy-relay.md` step 6 leaves an untracked `scripts/wrangler/node_modules/` that no `.gitignore` covers, so the plain `--porcelain` form stopped a correct release (checked in a clone after a real `npm ci`: plain form not clean, this form clean).
- **ld-D-2.** `deploy-relay.md` step 17 types the Worker's name from paper into `$OLD` (never `$NAME`) and has the owner read wrangler's question; step 18 checks the kept Worker is still listed; `lost-device.md` D item 6 says so.
- **reh-1.** `rehearsal.md` step 7 asks for the read of the scripts that receive a secret (and says the identity, the APK key and the Cloudflare login made in the rehearsal become the real ones); `cutover.md` step 11 then reads the diff from that commit; steps 50 to 52 keep the passwords in the password manager.
- **gap-create-halfway.** runbook part fixed: `cutover.md` step 21 (compare the typed secret with the paper) and step 23 (an error before the sheet: retry; after **Create the board**: Stop, never Create again, shred the sheet, the way back, a clean folder and a new Worker). Skipped, the code part: the desktop has no button for `resume_create`/`abandon_create` (a UI feature plus a harness that fails a create after `persist`; not built here). See notes.
- **cut-A-1.** `cutover.md` step 6: `gh auth login`, `gh auth status`, `gh auth setup-git` as the fallback, before the clone; `install-macos.md` R3 needs it and says so.
- **cut-B-2.** `cutover.md` step 6: `git config user.name/user.email/user.useConfigOnly` local to the clone with the noreply address; step 11 prints the tag's `tagger` line before the push.
- **cut-A-2.** `cutover.md` step 6: `ssh -V` (OpenSSH 8.2 or later) in place of `ssh-keygen -h`.
- **cut-E-1.** `install-macos.md` R5 and R6 (the release's signing, expected lines, `TaskDeck.app` data-folder check and its Stop rule); `cutover.md` step 16 points there, not to steps 7 to 9.
- **cut-F-1.** fixed in code (`relay:`) and in `deploy-relay.md` step 16 (wrangler's question, answer `y`, its `Success!` line, "still set" means run again; the new-window block reads the name with `read -r NAME`, not on the command line). `cutover.md` step 24 also accepts `has no create secret: nothing to delete` (a rerun).
- **cut-F-2.** `cutover.md` step 15 (keep the window open until step 24) and step 24; `deploy-relay.md` step 16 gives the new-window lines (`cd`, `export WRANGLER`, `NAME`, `--close`).
- **cut-F-3.** runbook: `cutover.md` step 3 checks LEGACY is not in a synced folder (all the names of the code's list, `store/folder.rs` `CLOUD_NAMES`) and gives the way out; step 23 sends `device/cloud_folder` back to step 3; code (`device:`): `begin_create` refuses a cloud folder before the sheet. Not built: a line in the SYNC local-only rows for a cloud folder (optional in the item).
- **cut-H-30a.** `cutover.md` step 30: first folder, wait, **Back up now**; the stick needs `removable drive` ticked and is copied at once; a second ordinary folder shows `nothing written yet` until the next 03:00; real line shapes.
- **cut-H-30b.** `cutover.md` steps 30 and 31: typed full path of an existing, writable folder outside the data folder, at most four, Hello/Touch ID per Add, `Not added: ...` and its causes, no `~`.
- **cut-I-32b.** `cutover.md` step 32: the check compares `items:`, `archive rows:`, `subscriptions:` with step 19's paper counts (allowing for later edits); the genesis hash is not compared.
- **cut-G-27.** `cutover.md` step 27 (and `rehearsal.md` step 23 for the PC): the synced view, `The last pairing finished.`, the `Local board` row and **Got it**; no `Joined.`.
- **dr-1.** as cut-F-1 (same fix, `deploy-relay.md` step 16, also quoted in `cutover.md` step 24 and `rehearsal.md` step 19).
- **dr-2.** `deploy-relay.md` step 7 is `cd "$(git rev-parse --show-toplevel)"` then `export WRANGLER="$PWD/scripts/wrangler/node_modules/.bin/wrangler"`, so it works from either folder; the new-window notes say step 5 then 7, not 6.
- **dr-4.** `deploy-relay.md` step 15 prints the body (`{"error":"relay/not_found"}`) and stops on anything else; step 13 compares the address wrangler printed under `Deployed <name> triggers` with ORIGIN (not the `RELAY_ORIGIN` binding line, which only echoes it).
- **dr-5.** `deploy-relay.md` step 19 and "What differs": log out as soon as step 16 is done; `cutover.md` step 24 and K step 38.
- **dr-6.** `deploy-relay.md` step 5 and the new "Which copy of the repository" and "Another real relay, or deleting a real Worker" paragraphs (tag check `install-macos.md` R1, then steps 4 to 16 in `~/taskdeck`); `lost-device.md` D points to them.
- **dr-7.** `deploy-relay.md` step 6: `npm ci --ignore-scripts --no-audit --no-fund` (as `scripts/dev-setup.sh` does), and never `npm audit fix`, `update` or `install`.
- **mac-A-1.** as and-1 (`install-macos.md` intro and R5; `cutover.md` step 16 names `~/taskdeck`).
- **mac-A-2.** as cut-E-1.
- **mac-A-3.** `cutover.md` step 6 and `install-macos.md` R3/R4: `gh auth status` first, R3 joined by `&&`, R4 checks `--source-digest` support and explains `unknown flag`/login messages.
- **and-2.** `install-android.md` R1 and R2 each `cd ~/taskdeck && TAG=vX.Y.Z` themselves; `cutover.md` step 18 says to put `v1.0.0` in both.
- **and-3.** code (`release:`): `keygen` removes the new keystore when the export fails; `install-android.md` step 4 says so, step 5 backs up the `.sha256` file too and gives the restore (paper value into the file; `sign` refuses a signer that is not it).
- **and-4.** `install-android.md` steps 7 and 14: move the previous build away (into a dated subfolder of `old-android-builds`, so a second update does not fail), the folder must be named exactly `taskdeck-android-unsigned`.
- **and-5.** `install-android.md` step 14 and "What never to do": from the cutover on never sign a build of a run; update through `install-macos.md` R1 to R4 and "A release".
- **and-6.** `install-android.md` step 10 lists the blank line and the `Install it over the app with:  adb install -r` line as the successful end, and the keystore prompt line.
- **ld-D-3.** as dr-6 (`lost-device.md` D item 2: `~/taskdeck` at the verified tag, a new random name).
- **ld-D-4.** `lost-device.md` D items 5 and 7 (backups again: folders, pin on every desktop that paired again, the drill with the new sheet; keep the old sheet if old restore points matter) and C item 3.
- **ld-D-5.** `lost-device.md` D item 3 gives the real screens (**More options**, **Reset trust**, the system prompt, `Recovery sheet of the new board`, **Create the new board**, `Trust was reset`/`not reset`) and item 4 the other desktops and the phone.
- **ld-A-1.** `lost-device.md` A step 3, `rehearsal.md` steps 14, 21, 33 and `cutover.md` step 21: no on-screen question on the PC and the Mac, the system prompt does not name the device (reh-3's item, same fix).
- **readme-1.** `README.md` "Secrets": the three key passwords go in the password manager, not on the shredded paper; `install-android.md` step 5 ("password manager only"); `rehearsal.md` steps 50 to 52.
- **reh-2.** `deploy-relay.md` steps 7 and 16 (new-window lines), `rehearsal.md` steps 19 and 48: do not shred the paper unless both lines appeared.
- **reh-3.** `rehearsal.md` steps 14, 21, 33; `cutover.md` step 21; `lost-device.md` A step 3.
- **reh-4.** `rehearsal.md` step 5: the four artifacts the rehearsal uses, the three recovery tools and the seven `build-` ones named.
- **reh-5.** `rehearsal.md` step 11: `install-android.md` steps 1 to 13, skipping "A release"; the section says a rehearsal skips it.
- **reh-6.** as cut-G-27 (`rehearsal.md` step 23).
- **gap-total-loss.** partly: `cutover.md` step 34 puts the three recovery tools and `SHA256SUMS` on an offline USB stick. Skipped, the new runbook (see skipped and notes): it must describe `top-up` and `fence`, which another change is altering (`--accept-read-epoch`).
- **gap-q9-required-check.** `cutover.md` step 10: **Require status checks to pass** with the check `gate`.
- **gap-lost-mac-signing.** `lost-device.md` new section E; E.3 gives the commands that replace the release key's line (`cutover.md` step 8 appends, and `release-mode.sh fingerprint` refuses two keys).
- **gap-lost-sheet.** `lost-device.md` new section F.
- **gap-release-run-red.** `cutover.md` step 13: Re-run failed jobs for a flake; never move a tag, `v1.0.1` otherwise.
- **gap-later-releases-relay.** `cutover.md` new part L (steps 39 to 42; `install-macos.md` R6 has an update variant, which starts the app): review, sign, update the three devices, redeploy the relay with the same name and origin and the expected output.
- **gap-android-verification-2027.** `install-android.md` step 11 and `cutover.md` step 34 (a dated to-do); adb stays the route.
- **cut-A-3.** `cutover.md` step 6 (a missing APK key: steps 4 to 6 first), step 7 (stick holds the key's backup), step 18.
- **cut-C-1.** `cutover.md` step 11 lists everything the release workflow runs.
- **cut-C-2.** `install-macos.md` R2: no quotes around `taskdeck-release`.
- **cut-C-3.** `cutover.md` step 13 lists the ten files and the two GitHub `Source code` entries.
- **cut-C-4.** `cutover.md` step 11: "step 9's pull request".
- **cut-F-4.** `cutover.md` steps 19 and 22: three lines to write down, five counts on the sheet.
- **cut-F-5.** `cutover.md` steps 21 and 27, `rehearsal.md` steps 13, 22 and 26: the name field opens filled; replace it.
- **cut-F-6.** `cutover.md` step 23: the `The board was created at` message, the `Local board` row and its folder name.
- **cut-D-1.** `cutover.md` step 15 and `deploy-relay.md` "What differs": the secret is opened by the first deploy and stays open until step 24.
- **cut-D-2.** `cutover.md` step 24 (logout), as dr-5.
- **cut-F-7.** `cutover.md` steps 25 and 32: the relay address is read by `read -rs`, not typed into the command line (zsh history).
- **cut-E-2.** as cut-A-3 (`cutover.md` step 18).
- **cut-F-8.** `cutover.md` steps 17 and 19: LEGACY from paper, `$LEGACY` set again in a new window.
- **cut-I-32a.** as cut-F-7.
- **cut-I-32c.** `cutover.md` step 32: how the file gets to the Mac, exactly one nightly (no `-seg-`) file, `ls` check.
- **cut-H-31.** `cutover.md` step 31: the real row and button words; never **It matches the sheet**; type what follows `Recovery key:`.
- **cut-G-names.** as cut-F-5 (`cutover.md` step 28: the phone's name opens as its model).
- **cut-J-34.** `cutover.md` step 34: the old app's phone view, feed, Google Calendar subscription, home-screen page and Tailscale, after step 33.
- **dr-3.** `deploy-relay.md` step 4 (22.12 or later) and step 8 (a Stop with the Node message); `cutover.md` step 6 asks for the same (`v22.12` or a later `v22.`).
- **dr-8.** `deploy-relay.md` step 13: the printed `then run: ... --close` line (not yet) and the indent.
- **dr-9.** `deploy-relay.md` step 13: after an error following `TOKEN_KEY is set on`, `--open`, not a second deploy.
- **dr-10.** all runbooks' "Written for" line: the release you sign, and builds from #98 on (its commit on `day-planner` is `0e58f67`; the earlier text named `0b824d0`, a merge on another branch).
- **dr-11.** `deploy-relay.md` steps 12 and 17: `read -r` for the subdomain and the name (shell history).
- **mac-A-4.** as cut-C-2.
- **win-A-1.** `install-windows.md` steps 6 and 7 list `images`.
- **rel-A-1.** fixed in code (`release:`), with a test. The change is in `.github/workflows/release.yml`: per CLAUDE.md it merges only on the owner's word, so it is held out of the pull request as `docs/sync/status/hardening/rel-a-1.patch` (Q16).
- **win-A-2.** `install-windows.md` R3: names step 17 of part E, says to close TaskDeck first, gives the LEGACY `Copy-Item` and `--data-folder` lines.
- **and-7.** as cut-A-3 and cut-E-2; `install-android.md` "A release" says to run `status` and do steps 4 to 6 when there is no key.
- **and-8.** `install-android.md` step 11: platform-tools unzipped in Downloads, `adb` named in full, `adb devices` first.
- **and-9.** as dr-10.
- **ld-D-1.** `lost-device.md` D: seven numbered steps in the order of action (revoke, new Worker, Reset trust, pair, backups, delete old, shred); the opening paragraph no longer points at `--open`; revoking first is unconditional. The secrecy claim of the item was not adopted (the Fence carries no board id).
- **ld-names.** `lost-device.md` A step 2: `this device` and the last-seen time tell two `Desktop` rows apart.
- **ld-D-6.** `lost-device.md` D last paragraph: the daily allowance is Cloudflare's, per account; a separate Worker does not shield the new board from it.
- **ld-C-1.** `lost-device.md` C: verified release, a distinct name, `cutover.md` step 31 on a replacement desktop.
- **readme-2.** `README.md` (scope, Stop on paper after the cutover, the table), `lost-device.md` (paper, not "the report"), `deploy-relay.md` section G's title.
- **reh-7.** code part as cut-F-1; `rehearsal.md` step 19 and `deploy-relay.md` step 16 carry the runbook part.
- **reh-8.** `rehearsal.md` step 21: the `Address` and `Code` captions, one-line address, retry without a restart.
- **reh-9.** `rehearsal.md` step 49: the Stop comes before the delete, by `LastWriteTime`, not "today".
- **gap-renewal-register.** `cutover.md` step 34: what the register holds.
- **gap-account-recovery.** `deploy-relay.md` step 2 (a second passkey or backup codes, a second factor on the email) and `cutover.md` step 6 (GitHub's two-factor and recovery codes).
- **gap-disk-encryption.** `cutover.md` step 6: FileVault and Device encryption/BitLocker must be on (Stop); a Windows Home PC without either is named as the owner's decision (see the owner's questions).
- **gap-usb-debugging-off.** `install-android.md` step 13: revoke the authorizations and turn Developer options off.

Skipped or partly done, and why: `gap-create-halfway` (the desktop's **Finish creating** and **Abandon** buttons: a UI feature whose test needs a relay that fails a create after the pending identity is saved, not built here; the runbook now gives the safe path, and `device:` now stops a cloud folder before the sheet), `gap-total-loss` (a new runbook around `taskdeck-recover top-up` and `fence`, which another change alters in the same days; written after it lands), `cut-F-3`'s optional line in the SYNC rows for a cloud folder. The rest of the list is done. Open for the owner: a Windows Home PC with no Device encryption or BitLocker (`cutover.md` step 6 stops and names it the owner's decision: upgrade the PC, or accept an unencrypted PC).

## H21: two of the audit's skipped items

### H21-A: losing every device (builder A, branch `h21-total-loss`)

Docs only (three `docs:` commits: the runbook and two review rounds); no code, spec or API changed, so no test and no
CHANGES.md row.

- **`docs/sync/runbooks/total-loss.md`, new** (the audit's `gap-total-loss`, the part H20 skipped). Parts A to K, 29 steps:
  what you need (a sheet copy, a backup on the offline stick or the second destination, the recovery tool, a Mac of your own,
  the accounts' recovery codes); a recovery tool you can trust without the lost Mac: `allowed_signers` rebuilt from
  `origin/day-planner` and its `ssh-keygen -l -E sha256` fingerprint compared with the sheet's `Release key:` (run here with a
  throwaway key: the same `SHA256:` as `release-mode.sh fingerprint`), then `install-macos.md` R1 to R4; a borrowed Mac only for
  `check-sheet` and `verify`/`restore`, with what it sees said plainly and the weaker check it allows (the stick's `SHA256SUMS`
  against the release page's, no attestation); `check-sheet`; every `.tdbk` file verified (`verify`), the start chosen by the
  highest head seq of a verified nightly file, `restore` into `~/taskdeck-restore/backup`; the old relay probed with `curl`
  (`relay/not_found` means it answers) and `top-up` into `~/taskdeck-restore/topped-up`, with each refusal's way on
  (`device/recovery_token` points to `lost-device.md` section G for `--accept-read-epoch`, which lands with H18;
  `device/recovery_truncated`, `device/recovery_chain`); a new Worker (`deploy-relay.md`, "Another real relay"); the Mac's app
  installed unstarted, the chosen folder copied with `ditto` into its empty data folder, `--import-check`, then `cutover.md`
  steps 21 to 23 on the Mac with a new sheet; the old board fenced (`fence --address OLD --new-address NEW`, the old sheet's
  groups), what it prints, what the move code is for, `relay/fenced` on a rerun, and that a lost device reads the new address
  through the fence (step 24 follows at once); a new PC in `C:\TaskDeck` and a new phone paired, backups again
  (`cutover.md` steps 30 and 31 with the roles turned round), the tool back on the stick, a drill with the new sheet; what is
  lost (unsent edits with a top-up; everything after the backup's `written_ms` without the relay, read with `date -r`).
  Every printed line it quotes was read in `crates/taskdeck-recover/src/main.rs` and `online.rs` and
  `crates/taskdeck-device/src/recovery_online.rs` as on `h18-notes`, `crates/taskdeck-recover/src/lib.rs`,
  `crates/taskdeck-backup/src/{names,retention,restore}.rs`, `src/paths.rs`, `src/import_check.rs` and `src/ui.rs`.
- **One deviation from the order asked**: the fence comes after the new board is made, not before the new relay. `fence`
  takes `--new-address`, which `address::parse` reads as host, board id and door, so the new board's sheet must exist first
  (device.md §15.8: "Fencing the old board, once the new board exists").
- **`cutover.md` part J**: the paragraph H20 added (tool and `SHA256SUMS` on an offline stick) now names the backups' stick of
  step 30 and gives the copy and check commands (`cp`, then `shasum -a 256 -c` on the three `taskdeck-recover-` lines; run here
  with stand-in files), repeated at every release.
- **`README.md`**: a row "every device is lost at once ..., or the relay is gone"; the "Not here yet" line no longer names it.
  **`lost-device.md`**: one line at the top sends a loss with no device left to `total-loss.md`.

Left open: nothing ran against a real relay or a real backup (the owner's rule); the commands of parts C to H were checked by
reading the tool's code, not by running it on a made-up backup, and the H20 container run of `verify` and `restore` is the
nearest test. The Mac's system prompt for a create on the Mac, the Local board row's folder and the fenced device's follow and
re-pair screens are marked "(check the words)". The page gives Mac commands only; a borrowed Windows PC is not covered.

**Review round** (a second `docs:` commit; still docs only, so no test):

- **Blocking, fixed: the offline stick lived in the PC.** Part J ended "Then put the stick back in the PC", so a fire or
  burglary that took the PC took the stick with the tool and the monthly backups, against SYNC.md §6.6 and device.md §15.6
  (`offline`: "present only now and then"). Part J now ejects it and keeps it away from the computers (another room or place,
  never with a sheet copy or the encrypted stick), and once a month plugs it into the PC for 15 minutes (`backup.rs`
  `EVERY_MS` is 600,000; `offline_catch_up` copies the month's first nightly file and the segments), reading its
  `removable drive` row (`deck_sync.rs` `destination_line`); the renewal register's monthly line names it; step 30 says the
  stick is exFAT and stays in only until part J; part J stops at any copy error (`Read-only file system`: not exFAT).
  total-loss.md steps 1 and 28 say the same.
- **total-loss.md, from the non-blocking notes, all checked in the code on `h18-notes` first.** Step 14 picks `topped-up`
  only when step 13 ended with `Open this folder in TaskDeck ...` (`main.rs` prints `topped up from seq` before
  `replay_to_folder`, which can still fail); step 13 handles `recovery/older_backup` as step 11 does and a partly written
  folder (`recovery/output_not_empty`), and `device/recovery_truncated` now says no other file helps (step 10 took the
  newest) and that the fence fails the same way (`fence` runs `online::top_up` and `replay` first), so go to step 24. Step 23
  fences with the start of the step 13 run that ended well; on a `relay/fenced` rerun the move code is gone (it is
  `move_code(board, seq, frame_hash)` of the first run's frame), so a found device pairs as new; deleting the old Worker only
  keeps devices that have not read the fence from reading it, so step 24 follows at once; a device that may have been in
  someone's hands is erased first, then paired by `lost-device.md` section C. FileVault (step 3) and Device encryption or
  BitLocker (step 25) come before the board lands in plain files. Part J takes `written_ms` from the last `segment:` line
  when a segment was used. README.md's long line is rewrapped.
- **Checked, nothing to change**: merging `h18-notes` conflicts in `lost-device.md` and three status files, but the same
  conflicts come from base `56cfe89`; this branch adds none.

**Second review round** (a third `docs:` commit; still docs only, so no test; every point checked in the code first, and all
eight were right):

- **Blocking, fixed: after a recovery the stick got no more backups.** total-loss.md step 27 added the stick as a
  `removable drive` on the Mac only, while step 28 and `cutover.md` part J give it its monthly copy on the PC. Only a desktop's
  own `DestinationKind::Offline` destinations are written (`backup.rs` `offline_catch_up`, and the tick's `offline_present`),
  so the PC copied nothing. Step 27 now adds the stick on the PC, `removable drive` ticked, as `cutover.md` step 30, and not on
  the Mac; it says why, and has the stick's path written on the renewal register.
- **Blocking, fixed: step 9 named a code `verify` never prints.** `recovery/not_current_recovery` comes only from
  `recovery_signer` (`fence`, `reinstate`); `verify` refuses a file sealed to another recovery key per file as
  `seal/backup_recipient` (`read_backup` step 4). Step 9 now says so, and **Stops** when a file refused that way is newer than
  every verified nightly file (an older sheet after `lost-device.md` section F), so that step 10 never picks a pre-change file;
  with the newest sheet, older files refused that way are fine. `seal/backup_board` is named too.
- **Non-blocking, fixed**: step 11 says a `segment:` line comes for every segment given, plus a `not needed ...` line for one
  that added nothing (`main.rs` prints `r.segments`, then `r.unused`); part J takes the `written_ms` of the `segment:` line
  whose last seq equals S. Step 26 checks `apk-sign.sh status` (and restores or makes the APK key) before R1 and R2, in
  `~/taskdeck`. `cutover.md` part J's monthly check compares the stick's drive letter with its row's path
  (`destination_line` prints the path; `present()` is false at another letter, so the row keeps its old time), and says to
  remove and add it again at a new letter. `lost-device.md` section D's closing paragraph no longer says deleting the old
  Worker "ends the risk" and agrees with total-loss.md step 23. Step 6: the sheet **and** one backup file can fence or
  reinstate (`fence` and `reinstate` take `--start`). Step 9: "you type the groups again".
- **Left open**: `lost-device.md` section F's first lines still say the sheet "alone" can revoke devices and fence the board
  (the tool's `fence` and `reinstate` take a backup file too, and it has no revoke command); this branch did not touch
  section F (fixed in the third round below).

**Third review round** (a fourth `docs:` commit; docs only, so no test and no spec or CHANGES.md row; each note checked in the
code first, four of the five were right; the fifth, on section F, was wrong, see the fourth round below):

- **Part J's estimate for a segment was wrong.** A segment ends at the writer's newest base (`build_segments`: `last =
  bases.last()`; the frames run from the start base `+ 1` to it), not at the moment of writing. A base is written only at a
  seq that is a multiple of 64 (`STRIDE`) and only when the newest base is 604,800,000 ms of log clock old or a snapshot is
  due (`engine.md` §18.2, `board.rs` `aligned`), so the restore stops a week or more before the segment's `written_ms`, and far
  more on a quiet board; the tool prints no moment for it. Part J keeps `written_ms` for a nightly start with no segment. For
  a segment it gives an interval: the start's `written_ms` (held for certain) to the segment's (nothing after it; the last
  week or more before it may be missing).
- **Step 13 lists every line `top-up` prints, in order** (`main.rs` `load`, then `top_up`, then `report`): `start:`, a
  `segment:` line per segment given, `topped up from seq` S `to the relay head` H (S is the start's head, or the last
  segment's last seq), a `not needed (nothing after the start):` line per unused segment, `restored to seq` H `with state
  hash`, `N items and M archive rows written to`, and the `Open this folder ...` line. It also says to add the segment's path
  to the command. Step 23 names the `segment:` lines that `fence` prints after `start:` (the same `load`).
- **Step 23 points at the right paragraph** of `lost-device.md` section D: the bold "The old board stays alive after Reset
  trust, and after any move of a board." (the last paragraph is now "Whatever you did, also: ...").
- **`lost-device.md` section F** (wrong; corrected in the fourth round below): this bullet said the sheet without a file does
  none of revoke, fence and reinstate. Only the recovery tool lacks a revoke command and needs `--start` for fence and
  reinstate; the sheet itself signs those requests at the relay.
- **The stick must be plugged in before any Add or Remove** (`cutover.md` part J, `total-loss.md` step 27, `lost-device.md`
  section D item 5). `check_destinations` (`backup.rs`) runs over the whole new list on every `set_backup_destinations` and
  refuses with `device/destination_invalid` when any listed path is not an existing, writable folder; the desktop shows `Not
  added: type the full path of an existing folder you can write to, outside TaskDeck's data folder (at most 4)` for a Remove
  as for an Add. Part J says what that means: no change between monthly visits while the stick is away; after a drive-letter
  change the old row is removed first (while it stays, an Add is refused); a lost stick's row is removed before anything else
  can change.
- **The owner's decision, kept**: the offline stick holds the backups and the recovery tool together (as `cutover.md` part J
  and `total-loss.md` step 1 already say); it is not split in two. The stick never lives with a sheet copy (the sheet is what
  opens the sealed backups), and `cutover.md` part J says so.

**Fourth review round** (a fifth `docs:` commit; docs only, so no test and no spec or CHANGES.md row; each note checked in the
code and the specs first):

- **`lost-device.md` section F was wrong about the sheet, and the third round's note 4 was only right about the tool.** The
  relay accepts admin requests signed by the recovery identity and sent with the door, both of which come from the sheet alone
  (`relay.md` §12.1: `revoke`, `fence`, `mint_read_token`; §12.4; `RecoveryLink::revoke` and `read_token` in
  `taskdeck-device` `recovery_online.rs`; the sim relay's `admin.rs`; SYNC.md §5.5 "Alone it can disrupt sync"). Section F again
  says that whoever holds a seen sheet can revoke devices and fence the board, and adds that the recovery tool itself has no
  revoke command and needs a backup file as `--start` for fence and reinstate. The third round's header no longer says all five
  notes were right.
- **`total-loss.md` step 27** and **`cutover.md` part J**: the PC refuses every Add, and every Remove of another folder, while
  the stick is away (`check_destinations` checks only the new list, so removing the stick's own row works; part J relies on it).
- **Steps 11 and 13**: `not needed (nothing after the start):` is printed only for a segment that met no chain and ends at or
  below the start's head (`Restore::unused`); a segment that chains but adds nothing gets no line. Step 13 says S is the last
  seq of the last segment that was used.
- **Part J**: the segment interval applies only when a `segment:` line's last seq equals S; otherwise the nightly rule
  applies. Bases are no longer said to be written "only" at multiples of 64: the first base and the join bases can fall at any
  seq, and only make a segment end later, so the interval stays safe.
- **Not done**: no code changed, so no new test; `changes.sh` classes these paths as no-CI.

### H21-B: a create that failed halfway (builder B, branch `h21-create-resume`)

The audit's gap-create-halfway, its code part (H20 wrote the runbook's safe path). Commits `device:`, `spec:`, `desktop:`, `docs:`.

- **What changed.** The facade publishes whether `sync/pending.tds` exists (`Device::create_pending()`, a read call; the runtime refreshes it at open, after the persist and the activation of a create, and after `forget_identity` and `abandon_create`). `begin_create` from local-only mode (any source but `CurrentBoard`) refuses with `device/create_pending` while it does, before any request and before the seed is drawn (DEV-CREATE-008, `device.md` §17.10, §18.1, §21, §25; a `CHANGES.md` row): a second Create could print another sheet and then fail at step 7 (`device/wrong_mode`, same run) or write a second pending identity over the first (after a restart). The desktop's Settings, SYNC shows, while a create waits (`deck_sync::create_pending`: after a failed **Create the board** in the same run, or the open warning `PendingCreate`), a row **Unfinished board** with what happened, a **Create secret** field (the existing secret field, `create_secret`) and **Finish creating** (device authentication `finish creating the board`, then `resume_create`; the sheet printed before stays the board's) and **Abandon** (the section's question on Linux test builds or the system prompt `abandon the unfinished board`, then `abandon_create`), each with a line on what it does; Create and Join are not offered meanwhile. Abandon's line says the sheet belongs to no board and must be shredded, and that the folder's files were not moved. A Create met by `device/create_pending` says to use the two buttons. The startup warning and the `device/create_in_progress` line name them. `cutover.md` steps 21 and 23 and part K name the row and the two buttons (the way back stays the last resort).
- **Tests.** `a_pending_create_refuses_a_new_create_until_it_is_abandoned` (`taskdeck-device` `local_tests.rs`: fails before the change with `device/create_failed` in place of `device/create_pending`). Headless (`tests/desktop/headless_flows.rs`, the standby relay, which can now stop and start again on its address with its keys and data): `a_create_that_failed_halfway_then_finish_creating` (a create from a legacy folder whose `create` fails with the relay down, the folder's files unchanged, a second Create refused, **Finish creating** once with a wrong secret (`relay/unauthorized`, still waiting) then right: the board of the printed sheet, 19 imported items, the files set aside), `a_create_that_failed_halfway_then_abandon` (edits refused while waiting, **Abandon**: no pending identity, the legacy files byte for byte as before, then a new create from the folder ends on the same relay with a new board), `a_create_that_failed_halfway_then_a_restart_then_finish_creating` (the open's message names the way forward, still waiting, a second Create refused, **Finish creating**). Run: `cargo test --features test-trust --lib --test headless_flows` (211 and 14 passed), `cargo test -p taskdeck-device --lib` (154 passed), `cargo clippy -p taskdeck-device --all-targets -D warnings` (with and without `test-trust`) clean; the root package's clippy reports only findings outside the lines changed here (`build.rs`, `archive.rs`, `tasks.rs`, older parts of `ui.rs`), none in the changed code; `bash scripts/spec-lint.sh` ok.
- **Review round (blocking finding fixed).** `cutover.md` part K's new sentence and step 23's **Stop** sent you to step 37 with LEGACY while the new app still ran on LEGACY: step 37 copies the old `TaskDeck.exe` over LEGACY's, which is the running new one (step 17), and Windows refuses to replace a running exe; the old app would also start on a folder the new one holds. Both places now say to quit TaskDeck on the PC first (step 35, the PC only; see the second review round for which devices have started it by then) and wait until its window is gone (the desktop has no tray: closing its window quits it). Cheap notes taken: step 23 item 1 says the **Create secret** field is empty after a failed try (`FinishCreating` takes it) and that `(relay/unauthorized)` means the secret does not match the paper; item 2 says LEGACY's *own files* are as they were (an empty `sync` folder can remain, as the reviewer saw; the test's `plain_files` compares the files); step 21 says that after an **Abandon** in the same run **Relay** and **This device** may still be filled and are compared with the paper, not typed into. An earlier commit of this round (332c2d8): `a_create_that_failed_halfway_then_abandon` now makes its new create in the same run after **Abandon** (the runbook's way, `create_on`), then restarts and opens synced with 19 items and no "never finished" warning; the `ui.rs` comment on a failed **Finish creating** corrected (no behaviour change). Docs only otherwise, so no new test; the three `a_create_that_failed_halfway_*` tests pass.
- **Left open (first round; the Reset trust part is done in the second round below).** A failed **Reset trust** (`CurrentBoard`) also leaves `pending.tds`, in synced mode: `resume_create` refuses it (`device/wrong_mode`, as before), a second Reset trust in the same run still prints a sheet and fails at step 7, and after a restart it writes over the pending one; the desktop offers no Abandon there. The facade's `join` refuses during a pending create only within the run that made it (`rt.pending_create`), not after a restart; the desktop hides Join while one waits. The egui rows themselves are not drawn in a test (the SYNC section's tests drive `deck_sync`, as before). From the review: after a failed **Reset trust** the open warning `PendingCreate` names **Finish creating** and **Abandon**, which the synced SYNC section does not show (part of the Reset trust gap above); the root package's clippy with `-D warnings` still fails on older findings outside the changed lines, so `tests/desktop/*.rs` were not linted by it; `device.md`'s paragraph after §18.1 step 10 says "from local-only mode" where step 1 and DEV-CREATE-008 say "every source but `CurrentBoard`" (the same in practice, left as is).
- **Second review round (the owner's answer: a failed Reset trust gets the same way forward as a create).** Commits `device:`, `spec:`, `desktop:`, `docs:`. `begin_create` now refuses `device/create_pending` for `CurrentBoard` too (DEV-CREATE-008); `resume_create` finishes a pending reset in synced mode (steps 8 and 9, the old board's `CloseBoard`, step 10), after checking before any request that the confirmed board and the pending view are still the genesis board, else the new code `device/reset_outdated` (the change would be lost once the old board is closed; the first test run met exactly that: a reset begun before an edit was confirmed); `open` reports `PendingCreate` in every mode (`device.md` §5.4, §17.10, §18.1, §18.6, DEV-CREATE-006, §21; a `CHANGES.md` row; `spec-lint` ok). The desktop's `deck_sync::Unfinished` follows the mode: local-only **Unfinished board** (**Finish creating**, **Abandon**), synced **Unfinished reset** first in the section (**Finish the new board**, **Abandon**; part two offers no Reset trust meanwhile), key-lost **Unfinished board** with **Abandon** only (a reset cannot close the old board without its key); each says what it does to the current board and the printed sheet; a second Reset trust says to use them; the startup warning names only the buttons of the open mode. The review's notes, re-checked: (1) part K's "the Mac and the phone have not started it" was wrong about the phone, which is opened at step 18 (`install-android.md` step 12) but not paired until step 28; the Mac starts at step 27; now said so. (2) Partly right: before this round the open reported `PendingCreate` only in local-only mode, so a synced open said nothing rather than naming wrong buttons; but the synced and key-lost sections had no buttons, and after a key-lost **Forget** the local-only row offered a **Finish creating** that could only fail (it now gets a line saying to abandon it). Fixed as above. (3) Right: the egui arms' logic moved into `deck_sync` (`resume_create` takes the secret out of its field, `Done::CreateResumed` and `Done::CreateAbandoned` carry the kind, `resumed_line`, `abandoned_line`, `create_refused_line`, `reset_refused_line`), which the headless tests check; the egui rows themselves are still not drawn in a test (`TaskApp` needs a window's event loop). (4) Right, no change. `lost-device.md` section D item 3 says what to do when Reset trust fails after its sheet. Tests: headless `a_reset_trust_that_failed_halfway_then_finish`, `..._then_abandon` (an edit meanwhile: Finish refused with `device/reset_outdated`; **Abandon** leaves the current board synced with its items; Reset trust begins again), `..._then_a_restart_then_finish`, `..._then_the_key_is_lost` (all four fail with the previous device crate: a second Reset trust printed a sheet, the open said nothing); the three create tests check the kind, the emptied field and the lines; `deck` unit test `a_waiting_create_names_only_the_buttons_its_mode_shows`. Run: `cargo test --features test-trust --lib --test headless_flows` (212 and 18 passed), `cargo test -p taskdeck-device --lib` (154 passed), device clippy `-D warnings` (with and without `test-trust`) clean, the root package's clippy without findings in the changed lines (its `-D warnings` still stops at `build.rs`). Left open: a reset that crashed after its `CloseBoard` ended but before step 10 would send `CloseBoard` again on resume (not tested; at worst `device/close_failed`, then only **Abandon**); a Reset trust that is not pending still takes the confirmed board at its start, so an edit not yet confirmed then is not carried (as before).
- **Third review round (the last independent review's six notes, each re-checked against the code first; all six were right).** Commits `device:`, `spec:`, `desktop:`, `docs:`. (1) Right, and `finish()` (the first try) had no check at all: an edit of this device made after the sheet went to the old board ahead of the `Fence`. Both paths now check again in the sync thread's turn that sends the `CloseBoard` (`create::reset_close`; refused with `device/reset_outdated`, nothing closed), `finish()` also before step 7 (nothing kept or sent), and `submit` is refused with `device/create_in_progress` from that `CloseBoard` until step 10 (`create::reset_closing`: a pending reset whose close runs or whose `Fence` was accepted). (2) Right: a retry sent a second `CloseBoard`, refused (`engine/op_busy`) while the first ran and never ending once the board was fenced. The retry now waits for the running close, or takes an accepted `Fence` naming the new board's host and door (the membership's home) as done; `device/close_failed` says whether the close was refused or may still end; the 600,000 ms wait counts the device's monotonic clock (the same in production; the tests drive it). This also settles the crash after the close that the second round left open. (3) Right: new read call `Device::pending_kind()` (the pending identity's `create_source`, read once from its `device.tdk` without changing anything); `deck_sync::Unfinished` follows it: `Create` (Finish creating, also in key-lost mode, where `resume_create` can finish it), `Reset`, `Closing` (the close began: Finish only, no Abandon), `KeyLost` (a reset: Abandon only), `Stranded` (a reset in local-only mode, a create in synced mode: Abandon only); the startup warning names the same buttons. (4) Right: `lost-device.md` section D item 3 now gives the next step per code Finish can return (`relay/unauthorized`, `device/create_secret`, `device/create_failed`, `relay/create_disabled`, `device/close_failed` in its two cases, `device/reset_outdated`, the key-store codes, the rest Stop), and the `Nothing was sent` case of the first try. (5) Done: the four reset tests read the old relay's board row (`Standby::fence_of`, its sqlite file through Node): a Fence naming the new board's host and door after Finish, none after Abandon. (6) Checked against the code, and the path did not work: the key-lost section's **Pair this machine again** called `re_pair`, which needs the old identity running (`device/wrong_mode` in key-lost mode); it is now a `join` there (`deck_sync::re_pair`), and the key-lost section hides that form and Forget while something waits, so Abandon comes first; the runbook says Abandon, pair again (section C), revoke the old row (section A), Reset trust again. `device.md` §17.4, §17.10, §18.6, DEV-CREATE-006, §21 (`create_in_progress` listed), §25; a `CHANGES.md` row; `spec-lint` ok. Tests (headless): `a_reset_trust_whose_board_changed_after_its_sheet_is_refused_before_it_sends`, `a_reset_trust_whose_close_timed_out_then_finish_again` (old relay down: an edit during the close refused, `close_failed` "may still end" after 600,000 ms, Finish only; relay back, the close ends, Finish again ends on the new board without the refused edit), `a_reset_trust_that_waits_with_no_board_is_only_abandoned` (named so to stay out of the Windows and macOS jobs' `local_only` filter), `a_create_that_waits_in_synced_mode_is_only_abandoned`, and `..._then_the_key_is_lost` now pairs again from a second desktop and begins a new Reset trust; each was run failing with its fix taken out (the check before step 7, the submit hold, the retry's wait, `re_pair`'s join, the variant by mode). Run: `cargo test --features test-trust --lib --test headless_flows` (212 and 22 passed), `cargo test -p taskdeck-device --lib` (154 passed), device clippy `-D warnings` with and without `test-trust` clean, the root package's clippy without findings in the changed lines. Left open: `abandon_create` itself does not refuse once a reset's close began (only the desktop hides Abandon); a `join` while `pending.tds` exists still drops it at activation (the desktop hides Join and Pair again meanwhile); a Reset trust begun while an edit is unconfirmed is now refused at Finish (`device/reset_outdated`) rather than refused at its start; other devices' edits confirmed before the `Fence` stay on the old board (they pair again), as before.
- **Fourth review round (two blocking notes, re-checked against the code first; both were right).** Commits `device:`, `spec:`, `desktop:`, `docs:`. (1) Right, and reproduced: `resume_create` ran its board check on the caller's thread before `reset_close` could see a running close or an accepted `Fence`, so after a close that timed out (or a crash after the close) and another device's entry taken in ahead of the `Fence`, every **Finish the new board** failed with `device/reset_outdated` while the row (`Closing`) offered no Abandon. The prepare step now reports whether an earlier try's close has begun (`create::close_begun`, shared with `reset_close`), and the check is skipped then; the close decides. `resumed_line` for `Closing` no longer names Abandon (it says Stop), and `lost-device.md` D item 3 says Abandon only while the row offers it. (2) Right: a notes draft is not in the pending view and step 10 starts without it. `reset_unchanged` and `reset_close`'s check now count a draft holding text the pending view lacks (`device/reset_outdated`, nothing sent); `set_notes_draft` and `resolve_notes` are refused with `device/create_in_progress` during the close, and a refused flush keeps the draft unflushed and answers the refusal (re-armed for 30 s, not dropped). Cheap notes taken: the edit hold also applies while the pending identity is `Unreadable`; the key-lost **Pair again** row no longer says unsent changes are sent after (`deck_sync::pair_again_note`); the runbook says Stop for a key lost after the close began. Not taken: a test of `reset_close`'s own in-thread refusal (it needs an edit between the caller's check and the close, a timing no test here can force; the device crate's tests have no synced runtime); `abandon_create` itself still does not refuse once the close began. `device.md` §17.6, §18.6, DEV-CREATE-006, §21; a `CHANGES.md` row; `spec-lint` ok. Tests (headless): `a_reset_trust_whose_close_began_then_another_device_edits_then_finish_again` (a laptop's edit ahead of the `Fence`; Finish ends on the new board; with the skip taken out it fails with `device/reset_outdated`; its notes part, a second flush during the close answering `None`, fails with the previous device crate), `a_reset_trust_with_notes_not_yet_saved_is_refused_before_it_sends` (fails before: Finish went on), and `a_reset_trust_whose_close_timed_out_then_finish_again` now restarts with the new board's key out of reach (`Unreadable`: an edit and a notepad change refused; with the hold for `Reset` only it fails), then with it back; `deck` unit test `a_finish_line_names_only_what_the_row_offers`. Run: `cargo test --features test-trust --lib --test headless_flows` (213 and 24 passed), `cargo test -p taskdeck-device --lib` (154 passed), device clippy `-D warnings` with and without `test-trust` clean, the root package's clippy without findings in the changed lines.

## H22: three simulator seeds

Each seed was reproduced at 90cea1c (the H18 traces, the same `trace_sha256`) and its diagnosis checked against
the code before any change. The engine (`src/engine/`) does not change: in all three it keeps the spec.

- **16043638606318058932 (invariants 2 and 3, 16 entries): the simulator's oracle, fixed (a810373).** A
  rollback from 89 to 61 went below the retained logs of devices 1 to 3 (floor 71), which raised `RelayBehind`
  and could not restore (§21.3: they hold no `C_61`). Dev 0, asleep with its whole log, restored 62..73, ended
  its stop (§21.3 step 5) and appended at 74, 4.4 s later. The page at 73 was pushed to devices 1 to 3, which
  the evidence stop has reading nothing (§12.2, ENG-RECV-001); `World::owe_from` still opened a restore-tail
  debt for each from that head, never judged it again, and pushed it at session end with the relay at 73, so
  `could_restore` said 74..89 "a restore tail could have brought back". The devices raised `Fork` at their
  next welcome: nothing was lost silently. `api-simulator.md` and `World::owed` already said an owed restore
  tail is judged "by the relay's state when it fell due". Now an open debt is judged again after each of its
  device's calls and each change of relay 0's head until it falls due (`owe_recheck`): it lapses once its
  condition no longer holds (another device's entry at the head, the race) and otherwise takes the relay's head
  and the device's log then; and a debt opens only from a head the engine was shown (`Conn::shown`: a welcome,
  or a page it reads), not from a page pushed under a stop, which also closes the gap between `RESTORE_DUE`
  (20 s) and the stop's 900 s Hello. Test (fails on the old code):
  `a_debt_whose_relay_head_another_entry_takes_before_it_falls_due_is_not_owed`;
  `a_restore_tail_is_owed_when_none_is_sent_in_time` also checks the shown head. Regression file
  `16043638606318058932.json`. The `gate` seed 3996381313176634032 of `engine.md` had the same symptom and
  passes since H1; its cause was never confirmed.
- **16043638606318058504 (invariant 4): the simulator's oracle, fixed (6ec450a), with an editorial spec change
  (4f4d133).** Dev 0 crash-halted on 182, the relay forked at 182, and dev 0's Skip of 182 took 183 on the
  fork's copy; its board moved to 182 with 182 skipped (§17.3 step 1, ENG-HALT-004). Seq 182 is the last one
  both logs share, so the check judged the state on the reference log, which holds no Skip of 182. A state at
  `B` is fixed by `M_K` as well as by the rows up to `B`, so the log a device followed at `B` holds both `B`
  and the class head `K` it held when its board reached `B`; the check now judges such a sample on the branch
  that holds both when `K` is off the reference log, and as before otherwise (D8 read invariant 5 the same
  way). §31.7 invariant 4 spells out "on the branch it followed" and says "the log it followed replayed with
  `t` left out" (CHANGES.md row; `spec-lint` clean). Test (fails on the old code with the seed's message):
  `a_skip_of_a_forks_last_shared_seq_on_the_forks_copy_is_judged_there`. Regression file
  `16043638606318058504.json`.
- **16043638606318058319 (invariant 2): the owner's question Q17, nothing changed.** A withholding relay
  acknowledged dev 0's entry at 266 and never served it back; dev 0 raised `RelayBehind` (the ack as evidence)
  and stopped, its durable log ending at 265; devices 1, 3 and 4 were on a fork and never took main's 266; a
  rollback from 266 to 265 then dropped it. No device's durable log ever held the frame, so no restore tail can
  bring it back (§21.3, ENG-EVID-007), and the stop can never end (§21.3 step 5; e-3: a re-home is the way
  out). §31.7 counts such a seq neither as removed nor as one "a restore tail could have brought back" (the
  check's `seq_removed`, the `None` arm), and `alarmed` wants an alarm raised after the fault, where dev 0's
  came before it and was unresolved at it (Q4, answered option 1 in H16, not implemented). The diagnosis
  checked both parts are needed. **Q17:** (1) §31.7's removed relay state also covers a dropped seq the
  reference log holds none at because no device's log held its frame, so no restore tail could bring it back
  (as Q8), and with Q4 option 1 the device's earlier, unresolved alarm meets "never lost silently"; (2)
  invariant 2 gains invariant 3's outcome "still in the outbox of a device stopped with evidence naming this
  acknowledgement"; (3) an engine change: §21.3 also restores the device's own acknowledged outbox records
  just above `L` whose ack chain extends `C_L` (widens ENG-EVID-007); (4) keep the strict reading and the
  seed as a known failure. **Recommended: 1**, with Q4 option 1 landed with it. Not prepared, and no
  regression file until the owner answers. Another instance of e-3.
- **Sweeps** (`gate`, 1,000 seeds each, 90cea1c against this branch, every violation line compared): base
  16043638606318057955: 3 fail before (the three above), 1 after (16043638606318058319, unchanged); fresh base
  2026120100000000000: 3 fail before and after, identically (2026120100000000194 and 2026120100000000529,
  invariant 2 "acknowledged … by a relay state no rollback or fork removed"; 2026120100000000231, invariant 2
  "lost to a removed relay state … and no device that held its frame raised an alarm … after it"); fresh
  base 11400714819323198485: 1 fails before and after, identically (11400714819323198886, invariants 2 and 3,
  as 231). No other verdict changed. Those four are new and not diagnosed.
- Run: `cargo test --locked -p taskdeck-sync` (280 unit tests, regressions with the two new files,
  conformance, the default seeds), `crates/taskdeck-sync/ci.sh`, clippy with `--features sim -D warnings`,
  `scripts/spec-lint.sh`.

**Second round (the four new seeds, and Q3, Q4, Q17).** One diagnostician per seed, read-only, then a
synthesis; each diagnosis was checked again against the code and the traces before any change (every seed
reproduced at 47650af with its recorded `trace_sha256`). Q3 and Q4, answered option 1 by the owner in H16
and not implemented until now, **are now implemented**; **Q17 is taken as option 1 by the precedent of Q3,
Q4 and Q8** ("count it as removed"), and is reverted if the owner answers otherwise. One family is an
engine fault; one seed is the owner's question Q18. Two corrections to the first round: 11400714819323198886
is not "as 231" (each one's fix leaves the other failing), and in it dev 2 was retired after the rollback
(line 7577 > 7548), not before; nothing changes, since dev 2 ran nothing in between.

- **Q4 option 1 (2026120100000000231, 9082504638601879953; invariant 2): the simulator's oracle (75f54c4),
  spec (fff5674).** A withholding relay acknowledged dev 3's entry and served only the seq below it; dev 3
  raised `RelayBehind` with the ack as evidence before the rollback that removed that state, and kept it
  unresolved through it; §21.3 step 5 and ENG-SESS-008 rightly raise no second alarm, and `alarmed` wanted
  one after the fault. `EvidenceAlarm` now carries the engine's alarm id and the line of the first durable
  `WriteMeta` that marks it resolved or no longer lists it (`Staged::Unresolved`, applied with the write);
  `alarmed` accepts an alarm raised after the fault, or before it and still unresolved at it. §31.7
  invariant 2 says so (CHANGES.md row). Tests: the check's cases (unresolved, or resolved after the fault,
  counts; resolved before it or at its line does not), the resolution's durability. Regression files
  `2026120100000000231.json`, `9082504638601879953.json`. The engine keeps §11.2, §21.2, §21.3, §24.5.
- **Q3 option 1 (15121885314429973668; invariants 2 and 3, 13 entries): the simulator's oracle (2f4e50b),
  spec (57f24a7).** An accepted purge moved every device's log floor to 88; the relay rolled back to 74 and
  made up a frame at 75; every device raised `RelayBehind` after the rollback, but none held the frames of
  75..87 any more. A rollback now records what every identity's durable log and outbox held then
  (`World::held_at_rollback`), and `IdentFacts::logged` every frame an identity's log ever held. `purged`
  accepts an alarm with evidence after the rollback by a device whose log held the frame and lost it, before
  the rollback, to a durable `TruncateLogBelow(p)` above its seq that an accepted purge rotation with
  `purge_before = p` explains, when no identity held the frame at the rollback. Nothing wider (a fork, a
  frame some device still held, a truncation for retention or a join). §31.7 invariant 2 says so (CHANGES.md
  row). Test: the purge case and five that stay violations. Regression file `15121885314429973668.json`.
- **Q17, taken as option 1 by precedent (16043638606318058319; invariant 2): the simulator's oracle
  (ea88688), spec (d03c74b).** `seq_removed`'s `None` arm also counts a dropped seq removed when no
  identity's durable log ever held its frame (a restore tail carries only rows of its sender's log, §21.3,
  ENG-EVID-007); with Q4 option 1, dev 0's earlier, unresolved alarm meets "never lost silently". §31.7's
  removed relay state says so (CHANGES.md row naming the precedent). Test: held by a log, not removed; by no
  log, removed and excused by the alarm; with no alarm, silent. Regression file `16043638606318058319.json`.
  **The owner can overrule it:** reverting ea88688 and d03c74b and the regression file restores the strict
  reading.
- **The engine: an `Append` answer after the push (2026120100000000194, 2026120100000000529; invariant 2):
  b690a03 and 36145a9 (a type name for clippy), spec 3f5aa93 (ENG-ECHO-003).** The engine broke §24.3 (ENG-RESEAL-001) and §11.5
  (ENG-ECHO-001) against an honest relay. An own `cmd` frame sealed one or more rotations behind was stored;
  the read page showed it refused `seal/old_epoch` before the `Append`'s HTTP answer arrived (different
  connections); §24.3 cleared the record; then `acknowledge`, matching by entry id, put `ack` on the cleared
  record and, `seen` being cleared, raised `unechoed` (all-zero frame hashes) although the log held exactly
  the acknowledged frame and chain value (194: one entry, line 8929; 529: nine, lines 12441-12449). The
  acknowledged, frameless record was out of the send loop (§10.2 step 1) and of `ExportUnsent`: never sealed
  again, sent or exported, behind a false stop only a re-home ends. A real user can meet it: a device behind
  a rotation reconnecting on a slow network. `Send.append` now keeps each sent frame's hash; a `new`/`dup`
  result for a record that left the outbox or no longer holds that frame records no ack, and where the log
  holds the seq a chain value other than the answer's is `unechoed` (as ENG-ECHO-002 does for admin
  answers); `carried_result` acknowledges only a record that still holds the frame it carried. §10.4 gains
  "An answer after the push", §11.5 ENG-ECHO-003, ENG-RESULT-001 points to it (CHANGES.md row); this
  restores §24.3 and narrows no rule. Test (fails on the old code with the seeds' false `unechoed`):
  `an_append_answer_after_the_push_cleared_its_record_records_no_acknowledgement` (no alarm, no ack,
  sealed again under a new counter, sent, applied once; a lying chain is still `unechoed`). Both seeds pass,
  529's nine entries accepted once at 289..297. Regression files `2026120100000000194.json`,
  `2026120100000000529.json`. The `carried_result` guard has no test of its own (the sweeps only).
- **11400714819323198886 (invariants 2 and 3): the owner's question Q18, nothing changed on the branch.**
  Dev 2's entry was stored at 147, read into dev 2's durable log and applied, so its outbox record was
  dropped. Dev 7, withheld at 144, revoked dev 2 with replace; the rotation was acknowledged at 148, but dev
  7 never saw it accepted, so §28.5 step 3's `ReplaceReady` never came. Dev 2 got `403 relay/revoked`
  (source: relay; ENG-EPOCH-007 owed no alarm, b250 being seen). The relay rolled back from 148 to 129
  (line 7548), undoing the edit and the revocation itself (dev 7 raised `unechoed` at 148, line 7903); at
  line 7577 the simulated user followed §24.4's "re-pair and resubmit"; dev 1 later took 147. `retired_cut_off`
  rejects the case only because §31.7 says "(§24.5, after `ReplaceReady` of §28.5 step 3)", task D7's spec
  question (a) in `engine.md`. **Q18:** does "retired while cut off" also cover a device the user re-paired
  on its own `403 relay/revoked` (source: relay) when a relay rollback later undid that revocation? (1) Yes,
  as a known limit like Q7: §31.7's retired device (and invariant 3's resubmitted outcome) also accepts a
  re-pair the device's own revoked state of §24.4 offered, and SYNC.md §11 risk 7 says so; (2) an engine
  change: while the revocation's only source is the relay, §24.4 offers the re-pair only after the device
  has seen the revoking entry or the relay answered `403` again an hour later (delays V2-21's offer; Q7
  declined holding the export); (3) keep the strict reading and the seed as a known failure.
  **Recommended: 1** (Q7's "accept as known limit" and §24.4's immediate offer; the loss needs a relay that
  rolls back after a revocation, and only edits no other device had read are lost). Option 1 is prepared,
  not merged: `docs/sync/status/hardening/q18-option1.patch` (`git apply`; `begin_repair` sets `retired_at`
  on the identity's own `Revoked` stop, read after a sleeping identity starts; the spec, SYNC.md and
  CHANGES.md text; test `a_re_pair_on_the_devices_own_revoked_state_is_a_retirement`; the regression file).
  With it the seed passes all six invariants and spec-lint is clean.
- **Low, not verified, no fix:** in 2026120100000000194, a pushed page of head 174 arrived after the ack at
  175 and gave a false `relay_behind` against an honest relay (§11.5, §12.3 step 3 require it; it heals at
  the next welcome). It is why dev 2 sealed two epochs behind. A possible later spec question, like §11.7's
  admin rule.
- **Sweeps** (`gate`, 1,000 seeds each, every violation line compared with 47650af): base
  16043638606318057955: 1 failed before (…319), none after; base 2026120100000000000: 3 before (194, 231,
  529), none after; base 11400714819323198485: 1 before and after (11400714819323198886, Q18), its lines
  the same but for the reworded "after it, or before it and still unresolved at it". No other verdict
  changed.
- Run: `cargo test --locked -p taskdeck-sync` (all suites: unit tests, the regression files with the six
  new ones, relay conformance, the default seeds), `crates/taskdeck-sync/ci.sh`, clippy with
  `--features sim -D warnings`, `scripts/spec-lint.sh`, `scripts/spec-coverage.sh engine` (250 of 250).
  a810373, 6ec450a, 4f4d133 and 47650af (the first round) are still unreviewed, as is this round.

**Third round (the independent review of both rounds at 4fc93ba).** One blocking note, confirmed and fixed;
the non-blocking notes checked one by one. Every comparison of this round was made in this worktree on its own
target directory, the older oracles read from the review's logs (the review's process note: worktrees that
share a target directory share the crate's artifacts, so a before/after across worktrees needs `cargo clean -p
taskdeck-sync` or a target directory each).

- **The owed restore tail's lapse, narrowed (ec73cb5, sim).** Confirmed: a810373 let an open debt lapse on
  anything that made its condition fail before `RESTORE_DUE`, a frame the relay made up at the seq above the
  debt's head included, though its message named two reasons only (another device's entry at the head, the
  race; the relay reaching the log head). The review's mutation (repair.rs's prefix branch with `may` false,
  env-gated, not committed) reproduced: gate seed 2026120100000000105 passed at 4fc93ba and fails again now,
  invariants 2 and 3 for dev 2's entries at 90..93, "its device owed one while the relay was at 89 … and sent
  none in time" (welcome 89 at t=23123148, nothing sent, the relay's made-up frame at 90 12.9 s later).
  `World::owe_recheck` now keeps the debt, with the head and log it last held, when the relay's frame at the
  debt's first seq is in `World::made_up` and the device is still in session, with no restore tail on its way,
  and not halted (`World::may_owe`); every other lapse is as before. It reads the frame at the debt's first
  seq rather than at the relay's newest head (the review's wording): a device's entry above a made-up frame
  took no seq that restore tail would have brought back first, so it ends no debt either. `api-simulator.md`
  says so. Test (fails on a810373's code):
  `a_debt_whose_relay_head_a_made_up_frame_takes_before_it_falls_due_is_owed`. With the mutation, 300 `gate`
  seeds at base 2026120100000000000 fail exactly the 154 seeds they fail at 90cea1c (only 231's count differs,
  by Q4), and 300 `rollback` seeds from 100 agree with 90cea1c line for line. With the real engine: 1,000
  `gate` seeds at base 16043638606318057955, 500 at 2026120100000000000 and the 300 `rollback` seeds pass;
  16043638606318058932 and its test pass. No regression file: seed 105 passes with the real engine under
  every oracle, so the unit test carries the case. **For the owner (the review's counterpoint):**
  `could_restore` already excuses a device that sends its restore tail late (within 20 s) and meets a made-up
  frame, so a device that never sends is now judged more strictly than one that sends late. That is the
  conservative direction, and a correct engine sends within milliseconds.
- **`carried_result` (ENG-ECHO-003's guard for a carried `Register` or `Fence`): a real gap, not fixed, the
  owner's question Q19.** A probe against the model relay (not committed): a pairing's `register` sent,
  §24.3's `reseal_from` clears its record while the answer travels, then the answer `Ok` at 4. The engine
  reports `PairRegistered` at once (`carried_done` runs for the cleared record), seals the record again and
  carries it in a second `register`; the model relay answers that one as a `dup` at 4, and the ticket gets
  `PairRegistered` twice. A frame sealed again under a new counter would get `relay/duplicate_key` instead,
  and with the pairing still open `carried_done(Err)` would report `PairFailed` and revoke the new device, for
  a ticket already reported registered. The race is not needed: §24.3 clears "every later own record that has
  been sealed and is not yet accepted", so an acknowledged `Register` record behind an own `cmd` record
  refused `seal/old_epoch` takes the same path by the code (not probed; that path predates b690a03, where the
  race left the record stuck instead), and a `register` cannot be repeated with another frame. **Q19:** what does §24.3 do with a later carried control record whose frame
  the relay has stored (acknowledged, or answered while the record was cleared)? (1) §24.3 clears `cmd`
  records and carried records not yet sent; a stored control record keeps its frame and its entry decides
  (refused: §28.8 fails its stage, as §24.3's second paragraph says for a refused control entry, and §28.4
  step 4 for a pairing); (2) clear it as now, but never carry again a record whose answer said stored; (3)
  keep the current behaviour as a known limit. **Recommended: 1.** Not prepared.
- **Q4 as built (no change).** As the owner worded option 1, an alarm raised before the fault and resolved
  after it counts. An engine that ended the `RelayBehind` stop after the fault and also broke ENG-ECHO-001
  would pass invariant 2; invariant 6 is the backstop (the acknowledged, unseen record stays in a Live
  device's outbox). `resolved` takes the line of the durable `WriteMeta`, so a stop ended in memory but not yet
  written counts as unresolved for the write's latency (the durable state is what a crash keeps). The
  review's separate coverage gap stays open: with `echo_entry` made to raise nothing, no oracle (47650af or
  4fc93ba) fails any of 300 `gate` seeds.
- **Q3 as built (no change).** §31.7 and `purged` accept only an alarm by a device whose own purge deleted the
  frame, stricter than option 1's words ("when a device raised an evidence alarm after the fault"). It hides
  nothing; the owner can widen it.
- **Q17 by precedent (no change).** Besides the seed, it drops the old oracle's verdict for a dropped seq no
  durable log ever held, so an engine that applied rows without logging them durably would no longer show
  through invariant 2 (it would elsewhere). Reverting ea88688, d03c74b and the regression file restores the
  strict reading.
- **ENG-RESULT-001, named for the owner.** It now reads "except as ENG-ECHO-003 states": this restores §24.3,
  and it is still a change to a MUST's literal scope.
- **Pre-existing, no test yet.** An `Append` answer with seq > `L` for a later record that §24.3 cleared
  because an earlier record was refused: the record is sealed again at once while its old frame at that seq
  is unread (the path the answer-first order already takes). If that old frame is refused `seal/stale_epoch`
  after being opened (`seal.md` step 14), `settle_own` matches it by entry id to the newer frame and seals it
  again. Worth a test with Q19's answer.
- **Model names in committed patches.** `hardening/q18-option1.patch` and the earlier `q2-option1.patch` kept
  their commits' trailers; both are stripped (q18's still applies with `git apply --check`).
- Run: `cargo test --locked -p taskdeck-sync` (all suites), `crates/taskdeck-sync/ci.sh`, clippy with
  `--features sim -D warnings`, `scripts/spec-lint.sh`. This round is not independently reviewed.

## H24: two engine faults the sweep found

Both diagnoses were checked against the code at c6f7131 before any change, and each fault was first shown by a
unit test that fails on the old code. Both are engine faults that need no owner decision: the spec already
meant the outcome (§28.3 step 3, §16.2, §17.1, §24.3, §28.8), and each gains a clarifying clause on the
precedent of ENG-ECHO-003 (decision H2); no rule narrows. One cargo command at a time, in
`/home/user/taskdeck-h24` with its own target directory.

- **9017200000000000042 and 4433221100000000011 (invariants 3 and 6): a follow kept an acknowledgement the
  log disproved (spec c0c49b3, engine 6610753).** A relay acknowledged one of dev 2's frames (epoch 2) from a
  state a rollback (042) or a fork (011) then removed, and another device's entry took that seq. Dev 2's echo
  check raised `unechoed`; a revoke rotated the epoch to 3; the user typed the move code, and `switch_relay`
  ended the stop (ENG-EVID-005). The record kept its ack, so the send loop left it out (§10.2 step 1), while
  its old-epoch frame, never seen, kept the epoch gate of ENG-EPOCH-001 closed: dev 2 sealed and sent nothing
  for the rest of the run, Live, with no stop and no alarm shown (61 and 58 records queued). Now
  `switch_relay` (the move code, the mover's stage 5, and since the review round below the follow by address)
  clears the ack of every record that is
  not seen, holds a frame, and whose ack `(s, c)` has `s ≤ L` with `C_s` known and not `c`; counter, frame,
  epoch and re-seal count stay, in one `Outbox` write. The identical frame is resent after the reconcile on
  the new relay, which stores it or answers `dup`; the log settles it once, the gate opens, and later records
  are sealed under the new epoch. No new counter: if any relay held the old frame, the edit could apply twice.
  ENG-MOVE-013 and a sentence in §28.3 step 3 and §11.5 (CHANGES.md row). Test (fails on the old code: Live,
  no stop, one edit queued for good): `a_followed_move_resends_a_frame_whose_acknowledgement_the_log_disproved`.
  Regression files `9017200000000000042.json`, `4433221100000000011.json`. Not covered, the limits of the
  rule: an old-relay ack above `L` at the follow (an old relay that did not sequence the `Fence`); and an ack
  whose seq the log holds but below the device's chain floor (`retained`, `chain_first`: a disproved ack the
  device has since compacted past), where `chain_at` gives no value, so the ack stays and the old deadlock
  with it. Each waits for a seed of its own.
- **9017200000000000787 (invariant 2): a Skip refused under a crash halt never ended (spec e832424, engine
  b1bb7d2, simulator 414769b).** Dev 1's revoke sealed its rotation (epoch 2 to 3) and the `Append` was
  lost; dev 1 then crash-halted on the poison entry at 132. The halted send path resent the rotation and
  sealed the Skip behind it under epoch 2 (§16.4; the gate was open), so 133 was accepted and 134 refused
  `seal/stale_epoch`. A refusal was handled only at the board apply (`settle_own`), which the halt held at
  131: the operation never ended, and `skip_allowed` counted the refused Skip as on its way, so the halt
  screen never offered Skip again. Now `commit_entry` ends a Skip operation at the membership commit of its
  refused entry above the halting seq (`Ok(())` on `seal/ctl_target` with the target in the committed
  membership's skips, ENG-SKIP-006, else the refusal's code); the record stays until the board reaches it,
  and `settle_own` then finds no operation. §17.1 check 2 counts only a Skip record not yet seen. ENG-SKIP-007
  and a passage in §16.2 (CHANGES.md row). Test (fails on the old code: no `OpDone` for the Skip):
  `a_skip_refused_under_a_crash_halt_ends_its_operation_and_may_be_made_again` (a second Skip clears the
  halt; the revoke then ends `Ok`). Regression file `9017200000000000787.json`. The simulated user now takes
  the Skip offer again after a Skip's `OpDone` with an error (414769b): in this seed dev 1's second
  Skip clears the halt and its revoke ends.
- **The independent review of 4a554b1 (one blocking finding, four notes).** *Blocking, confirmed:* the
  follow by address (§28.3 step 4) did not run `switch_relay`: `follow_end` set `meta.relay` itself, so
  neither ENG-MOVE-013's clearing nor the ENG-EVID-005 resolution ran there (the second older than H24), and
  the sentence above said otherwise. `follow_end`'s success now calls `switch_relay` (engine 5d45cd8; spec
  59d861d says in step 4 what a successful follow does: as a move code, the stop ends, as §21.3's re-home
  already says). Test (fails on the old code: one stop, `Connecting`, one edit queued):
  `a_follow_by_address_resends_a_frame_whose_acknowledgement_the_log_disproved`. *Notes:* (1) a refused
  Skip's record keeps its ticket after ENG-SKIP-007 ended the operation, and a ticket given again could end
  a later operation with that refusal; the device runtime never gives one twice
  (`crates/taskdeck-device/src/runtime.rs`, tickets above the wall clock and the resumed operations), and §28
  now says so (59d861d); clearing the record's ticket in the same write was not done (a second write beside
  the meta write, with its own crash window). (2) The simulated user retried a Skip after any error,
  `engine/not_eligible` under a stop included, at every poll; it now retries only after a `seal/` refusal
  (sim f3f1443). (3) The ack below the chain floor: recorded above as a limit. (4) For anyone re-running
  these checks: two worktrees sharing one `CARGO_TARGET_DIR` and checked out before a build can run each
  other's test binaries (cargo goes by mtime); build each worktree right after creating it, or use a target
  directory of its own, as this round did (`/home/user/target-lead`).
- **Not changed, for the owner if wanted.** Two options from diagnosis B would spare the user the
  predictable failed first Skip, each changing a MUST: (a) extend the §24.2 gate to wait for the device's own
  unseen rotation before sealing a Skip under a halt (ENG-EPOCH-001, §16.4); (b) have a Skip compose again after
  `seal/stale_epoch` or `seal/old_epoch`, as a Revoke does (ENG-OPS-002, §28.8's default). Recommendation:
  neither for now; reconsider (a) if rotations behind unsent frames cost re-seals in normal operation. A
  related minor point: a halted device's own Revoke whose target is already revoked in `M_K` still ends only
  at the board apply (after the halt clears, or after 30 days with `engine/op_timeout`).
- **Checks.** Each seed passes alone at the head (again after the review round, at f3f1443);
  `cargo test --locked -p taskdeck-sync` (all suites, 46 regression files; 288 unit tests after the review
  round), `bash crates/taskdeck-sync/ci.sh`, `cargo clippy -p taskdeck-sync --all-targets
  --features sim -- -D warnings`, `bash scripts/spec-lint.sh` and `bash scripts/spec-coverage.sh engine`
  (252 of 252) are clean. 1,000 `gate` seeds at base 9017200000000000000 (490 s) and at base
  4433221100000000000 (460 s): no failure; after the review round, 1,000 at base 9017200000000000000
  again (497 s): no failure.

## H25: the runbooks' cross-references after #99

A re-check of the runbooks' cross-references and quoted words against the files at `83d90ef` (after #99), read only: no
build, no run. Every item below was checked against the code or the page it names before it was changed. Only
`docs/sync/runbooks/*.md` changed (and this section and one line of `release.md`).

- **The version stamp (two reports, one fix).** The line "Written for ... #98 (commit `0e58f67`)" was wrong for
  pages that describe #99's **Finish creating**, **Finish the new board**, **Abandon**, the `Unfinished board` row and
  `--accept-read-epoch`. `README.md` now names #99 (commit `b21778e`, the squash commit; its merge is `aca26e1`) once,
  says the pages follow the latest merged hardening pull request, and says that paragraph is the one to change next time.
  The other pages' line 3 (deploy-relay, install-windows, install-macos, install-android, rehearsal, lost-device,
  total-loss, and the blank form `rehearsal-report.md`) points to it and names no number. `cutover.md` step 1 says the
  release candidate must contain #99 and step 6 checks it (`git merge-base --is-ancestor b21778e COMMIT`). Left as they are,
  because this section is the only place of this file that changed: the old anchor in the dr-10 and and-9 lines of the
  earlier audit (history), and Q1's "Until then" paragraph (the owner answered Q1 in H16).
- **cutover.md.** Step 3 said the synced-folder refusal comes at the end of part F, after the sheet; the code refuses before
  any request and before the sheet (`create.rs`, `begin`), as step 23 says. Step 3 now says so and points to step 23. Step 25
  no longer cites Q1 as open and no longer quotes `recovery/usage: --address is required` (the command always passes the
  flag; an empty prompt gives `relay/address: the relay address does not parse`); step 32 got the same note. Steps 21 and 23
  say what the masked create-secret field shows.
- **The create secret's "first and last eight characters".** The fields are password fields with no reveal, so the owner
  cannot compare what was typed. One wording now, in `cutover.md` steps 21 and 23, `lost-device.md` section D and
  `total-loss.md` step 19: the field shows only dots, read the paper's first and last eight characters aloud while
  typing. No reveal toggle was added (it would put a secret on screen).
- **total-loss.md.** Step 19 pointed at cutover step 23's pre-#99 shredding. It now says in Mac words what to do: before
  the sheet nothing was made; after **Create the board** never click Create again, **Finish creating** (Touch ID or password,
  `TaskDeck: finish creating the board`), **Abandon** only if Finish keeps failing (then shred that sheet and start again at
  step 19), and that part K, step 37 and LEGACY do not apply. Step 7 keeps its window open until step 14 (which closes it).
  Step 23's `relay/fenced` bullet is the bare `taskdeck-recover: relay/fenced: HTTP 403` (the "after `device/recovery_token`"
  form is reachable only in a race). The last paragraph of step 23 (part H) cites `lost-device.md` section C steps 1 and 2 (3 is step 27's).
- **lost-device.md.** Section C item 3 splits by machine: the Mac does step 31; the PC pins the key, then does step 30's
  folder, **Back up now**, the line check and, if the lost device was the PC and the stick is at hand, the stick with
  `removable drive` ticked. Section D item 3: the **Unfinished reset** row is right under the **Now** line, not first.
- **deploy-relay.md.** Step 12 says where the subdomain is when the paper is gone (the dashboard, **Workers & Pages**), so
  cutover step 15 and the rehearsal need no change (the rehearsal shreds the paper on purpose). Section F cites
  `rehearsal.md`'s real heading, "The made-up board and Create", step 13; `README.md` quotes the same heading.
- **README.md.** The closing paragraph no longer says the cutover is "the one runbook" on the real board: `deploy-relay.md`
  and the `install-*.md` pages serve both; only `rehearsal-report.md` is for the rehearsal alone (`cutover.md` steps 5, 27
  and 28 and `lost-device.md` section D use some steps of `rehearsal.md`, so the paragraph says to keep it).
- **After review.** `README.md` no longer calls `rehearsal.md` rehearsal-only, and says `cutover.md` steps 1 and 6 repeat the
  commit. `lost-device.md` section C names `cutover.md` part J. `cutover.md` step 32 and step 21 and `total-loss.md` step 19:
  which lines to rerun after a failed `read`, and that `device/create_secret` wants exactly 64 characters of 0 to 9 and a to f.
  Left as is: the pre-prompt wording of step 3 (step 21 describes the prompt); step 6's check assumes a candidate cut from
  `day-planner` (it cannot pass wrongly).
- Run: `bash scripts/spec-lint.sh`. Not independently reviewed; no runbook step was tried.


## Token ledger

Booked by `device.md`'s decision L5. At 4 M the owner is told where the stage is; at 5 M it stops.

| Workflow | Agents | Report | Transcripts | Booked | Running total |
|---|---|---|---|---|---|
| W1 (wf_b2d9d864-7f4): E 0.89 M (`high`) ∥ A 0.31 M (`medium`), then D 0.24 M (`medium`) (cache writes 1.15 M) | 3 | 0.88 M | 1.43 M | 1.43 M | 1.43 M |
| W2 (wf_e76abb60-0a9): B1 alone, `opus` at `high`, beside W1's E (cache writes 0.32 M) | 1 | 0.38 M | 0.47 M | 0.47 M | 1.90 M |
| W3 (wf_208b790b-91a): B2 alone, `opus` at `high`, beside E then R (cache writes 0.39 M) | 1 | 0.44 M | 0.53 M | 0.53 M | 2.43 M |
| W4 (wf_87830642-3f1): R alone, `opus` at `medium`, beside B2 and B3 (cache writes 0.26 M; ended before its report) | 1 | 0.32 M | 0.38 M | 0.38 M | 2.81 M |
| W6 (wf_41301fe3-0f9): S1 alone, `opus` at `high`, beside B3 (cache writes 0.13 M) | 1 | 0.13 M | 0.15 M | 0.15 M | 2.96 M |
| W5 (wf_c633766f-ea5): B3 alone, `opus` at `high`, beside R then S1 (cache writes 0.39 M) | 1 | 0.44 M | 0.53 M | 0.53 M | 3.49 M |
| W8 (wf_651b4441-63a): S2 0.23 M then S3 0.16 M, `opus` at `high`, beside O (cache writes 0.33 M) | 2 | 0.38 M | 0.39 M | 0.39 M | 3.88 M |
| W9 (wf_dd3552a4-1dd): X2 0.10 M ∥ X3 0.12 M, `opus` at `medium`, beside O (cache writes 0.17 M) | 2 | 0.25 M | 0.22 M | 0.25 M | 4.13 M |
| W7 (wf_645c2a7b-b38): O alone, `opus` at `high` (cache writes 0.58 M), stopped by the guard at 0.71 M | 1 | — | 0.71 M | 0.71 M | 4.84 M |
| W10 (wf_42ca3bc0-b0c): F alone, `sonnet` at `high` (cache writes 0.14 M), stopped by the lead at the budget | 1 | — | 0.16 M | 0.16 M | **5.00 M** |

| W11: the landing agent (`sonnet`), after the owner's word (H14) | 1 | — | 0.08 M | 0.08 M | (beyond the budget) |
| W12 (wf_037b1360-61b): the follow-up review, two Haiku at `max`, at the owner's word (Q7) | 2 | — | 0.92 M | 0.92 M | (beyond the budget) |
| W13 (wf_cc72eb71-510): H16, a Sonnet builder and an independent Sonnet reviewer (no blocking finding, no fix round) | 2 | — | 0.67 M | 0.67 M | (beyond the budget) |
| W14 (wf_fe893e98-728): the second outsider review, 81 Haiku agents at `max` (12 finders, the verifiers, a gap round), at the owner's word (H17) | 81 | — | 21.84 M | 21.84 M | (beyond the budget) |
| W15 (wf_c2e8af85-683): H17's fixes: builders S (`opus`), P, E1, E2 (`sonnet`), three `sonnet` reviewers, two fix rounds, three landing agents | 12 | — | 2.67 M | 2.67 M | (beyond the budget) |
| W16: H18's builder (`sonnet`) | 1 | — | 0.33 M | 0.33 M | (beyond the budget) |
| W17 (wf_66230d20-599): H18's review, three lenses, a fix round, a recheck | 5 | — | 0.79 M | 0.79 M | (beyond the budget) |
| W18 (wf_692e3abe-4ac): H20, the runbooks' audit (8 auditors, 77 verifiers, a critic, a builder, a reviewer, a fix round) | 89 | — | 8.27 M | 8.27 M | (beyond the budget) |
| W19 (wf_6c7935c5-c40): H18's second fix round and its recheck | 2 | — | 0.31 M | 0.31 M | (beyond the budget) |
| W20 (wf_184989cf-fcc): H21, builders A and B, reviews and fix rounds (resumed after a restart) | 12 | — | 0.76 M (resumed run) | 0.76 M | (beyond the budget) |
| W21 (wf_73207ca4-7ef): H21's follow-up (resumed twice) | 7 | — | 0.17 M (resumed run; the agents before the restarts uncounted) | 0.17 M | (beyond the budget) |
| W22 (wf_923858c9-484): H21-B's third round (resumed) | 5 | — | 0.93 M | 0.93 M | (beyond the budget) |
| W23 (wf_4caddef6-cd9): H22's first run (stopped by two restarts; its results reused by W24) | 7 | — | not reported | — | (beyond the budget) |
| W24 (wf_e4c3e2ba-875): H22 continued: diagnoses, synthesis, fixer, review, a fix round, the sweep (resumed) | 11 | — | 1.55 M (resumed run) | 1.55 M | (beyond the budget) |
| W25 (wf_f66cc0ac-514): H24, two diagnosticians, a fixer, a review, a fix round, the sweep | 7 | — | 1.41 M | 1.41 M | (beyond the budget) |
| W26 (wf_bc9e225a-5b6): H25, four checkers, the verifiers, a fixer, two reviews | 24 | — | 2.47 M | 2.47 M | (beyond the budget) |

**The budget is spent: 5.00 M of 5 M** (2026-11-30, about 04:50 UTC). No agent runs after this; the
lead finishes alone what needs no agent: the pull requests, the integration, the rest of the freeze
text where it is short, and the report.

## Workflows

| Run | Workflow | State | Result |
|---|---|---|---|
| wf_c2e8af85-683 | W15: H17's fixes (four builders in worktrees, a reviewer per pull request, fix rounds, landing one at a time) | done (2 h 49 min, 908 tool uses) | #96 (P) and #97 (S) merged by the landing agents after one re-run each (a cancelled macOS job; P also the backups e2e, `backups.rs:328`); #98 (E) green at once, its merge refused to the landing agent by the session's permission check and done by the lead (0e58f67). Blocking review findings: S's replayed own frame (fixed, 44dc2b7), P's H5 order (fixed, 43e8bfa) |
| wf_fe893e98-728 | W14: the second outsider review (twelve surfaces, two-lens verification, a gap round of four) | done (7 h 11 min, 2,946 tool uses) | 69 candidates: 23 confirmed (5 high, 9 medium, 9 low), 5 dropped, 39 unverified lows; the report kept outside the repository; the fixes: H17 |
| wf_42ca3bc0-b0c | W10: F (worktree `taskdeck-f`: every branch merged), the cut brief: this stage's list, the flagged readings, the freeze | stopped by the lead at 0.16 M (the budget) before it committed | its edits kept by the lead as 400c9d4 (`bridge.md` §9.6, §13.1, §14.1 for r-1, r-3, r-11, m3-2; `device.md` §15.1, §15.3, §15.8, §18.5, §19.2, §21, §24 for B1, B2, B3, D); the lead wrote a17e15e (DEV-GEN-001 and DEV-GEN-003 settled, SEAL-FRAME-005 stands, README §8.1 "Frozen at the cutover", `CHANGES.md`); `spec-lint` ok |
| wf_dd3552a4-1dd | W9: X2 (s2-1) ∥ X3 (s3-1), beside O | done (13 min, 85 tool uses) | **X2:** f589f04 (desktop: `src/secret_field.rs`, one field for every SYNC secret: a fixed id per field, its undo history cleared every frame, its egui state removed when its sheet or flow closes, copy and cut dropped, paste dropped except for the create secret; all 11 secret fields of `src/ui.rs` through it, their look unchanged; the reproduction script replaced by the lib tests `the_seed_leaves_no_undo_copy_and_never_reaches_the_clipboard` and `the_pairing_code_field_takes_no_paste`, both failing without the fix); its checks: the root package's 210 and 190 lib tests, headless 11. **X3:** adb1303 (spec: `relay.md` RELAY-BUDGET-004, 16 MiB of frames per author per UTC day, RELAY-STORE-008 and §7.1's `app_bytes` column with its migration, RELAY-BUDGET-002 resets the bytes too; `CHANGES.md`), 13e1805 (relay: `decide` refuses past 16 MiB with the frame budget's `429 relay/budget`; `migrate` adds the column to an old board; a vector case in `relay-budget.json`; scan and worker tests; the reproduction now `relay/test/storage-fill.test.mjs`: 5 GB lasts about 298 days), caa10cb (engine: the model relay keeps the same rule; `relay_conformance` compares `app_bytes`); its checks: the relay suite on core 169, standby 109, worker 120 (pinned wrangler, nothing deployed), `relay_conformance` 16, the simulator's unit tests 87 |
| wf_651b4441-63a | W8: S2 then S3 (worktree `taskdeck-s23`: every branch merged), beside O | done (16 min, 127 tool uses) | **S2:** one finding, **s2-1 (medium)**: the recovery seed retyped at create, reset trust or a recovery-key change stays in egui's undo memory for the rest of the run after the zeroized string is wiped, Ctrl+C or Ctrl+X puts it on the system clipboard, and the pairing code field takes a paste and keeps undo copies (plan §3.4, SYNC.md §5.5, §5.3 step 3; worse than desktop notes b2-5); reproduction `tests/security/s2/repro-egui-secret-fields.sh` (b2ea8ba). Covered and sound: the relay's logging (none) and `wrangler.toml` (observability off, preview URLs off); the token gate, the create secret and the door; the pairing slots and the pairing cryptography; the device's network (no redirects, no proxy, tokens only in `Authorization`); data at rest on the desktop (every identity file sealed, `L_d` under DPAPI or the Keychain); backups sealed to the pinned key; the recovery tool's seed handling; capture exclusion and printing; Android at rest and on screen; the release artifacts against test-trust. **S3:** two findings, **s3-1 (medium)**: one member device can append 3,000 frames of 262,144 bytes a day (the only append limit counts frames), about 750 MiB a day, filling the free plan's 5 GB in about 6.4 days, an outage of weeks (compaction keeps a year, purge 5,000 rows a day); a relay change (`tests/security/s3/relay-storage-fill.test.mjs`, 2b9cb2a). **s3-2 (medium)**: a desktop clock that once ran ahead (to 2027-06-18) stops nightly backups until that date comes round, and `backup_stale` never fires (`tests/e2e/s3_backup_clock.rs`, f984b72). Covered and sound: the relay's gate, sequencing, compaction, purge, blob retention and admin operations; the backup writer's write-and-check; the restore's chain; the store's replace procedure |
| wf_645c2a7b-b38 | W7: O (brief `o-open-items.md`, worktree `taskdeck-o` on B3's commits), first item 0 | **stopped by the lead's budget guard** at 0.71 M (H5: 150% of its 0.40 M share), every item committed, before its report | 546d2a3 (item 0: `background_sync` synced only on a sync confirmed during the run; a session welcomed before the run ends for a fresh one; e2e `transport::background_run_on_a_live_session`), 850ec20 (item 1: a re-pair's resubmit durable in the new identity and resumed at `open`, exactly once; devicectl `--abort-at`), a60ca2e and d19218b (item 2: the set-aside folder in `status().set_aside` until `ack_set_aside`, durable; the desktop's Local board row names it), 9649bf2 and 5867c24 (item 3: local-only submits held during a create from this folder, `device/create_in_progress`; the desktop says why), 8ae1716 (item 4: a create's source durable at step 7, `resume_create` sets the files aside from it), 755ecbb and 379b9aa (item 5: `old_relay_gone()`, e2e of a move whose old standby is stopped; the desktop's Moving row), 26e05b9 and 083982a (item 6: `toml` 0.9 for reading `userconfig.toml` as the desktop reads it, the line reader as fallback, a coordinates rewrite that never breaks TOML), 92037d4 and 24a8953 (item 9: the last sync's time kept in `device.tdk`, served until the engine has a newer one; `lockedSync` wants "Not synced since" again), f7b0a1c (spec: `device.md` §16, §18.4, §25 and `CHANGES.md` for the new calls and fields). Items 7 and 8 not done (H9). Its last runs are unknown (no report): the lead runs the device suites when its pull request goes up |
| wf_c633766f-ea5 | W5: B3 (brief `b3-online.md`, worktree `taskdeck-b3` on B2's commits) | done (39 min, 174 tool uses) | f7772ea (device: `RecoveryLink` over the transport, one path for the tool and the desktop's change; a revoked device logs in at every `Connect`; the recovery-key change, `src/recovery_change.rs`), 962fb91 and 75c005e (recovery: the tool's `top-up --out`, `fence --new-address`, `reinstate --device`, over a `Relay` trait with scripted-relay tests of the chain check, the truncated page and the undo), 927f506 (device: the login's missed roots after every login; the change's sheet test as a wrap to the new key; e2e of the change, top-up, reinstate, truncated top-up, fence), d101561 (recovery: `fence` prints the move code for the old board's devices), 8866685 (desktop: "Change the recovery key" behind device authentication, the current sheet typed, the new one printed and retyped, capture excluded), 25e2302 (spec: `device.md` §25 `RecoveryLink<'k>`, `recovery_online::home_gen`; §4.1 the tool's `test-trust` feature), 03826d4. Its checks: the device crate's 138 and 148 tests, clippy clean, the recovery crates (the new `online` 3 of 3, failing without the truncated check), the root package's 198, headless 10 (`change_the_recovery_key_from_the_sync_section`), `tests/e2e/ci.sh` 33 of 34 (the known `first_sync` flake; it passed alone), every row of `recovery.gate`; `spec-coverage recovery` 32 of 36 |
| wf_41301fe3-0f9 | W6: S1, aim "get code onto a device" (worktree `taskdeck-s1`: the branch, B1 and B2, R) | done (4 min, 33 tool uses) | one finding, **s1-1 (medium)**: the owner's tag check (`release-mode.sh verify-tag`, run from the checked-out tag) runs code from the tag it checks, so anyone with push access but without the release key can push an unsigned tag whose own script prints every line the runbook asks for, and `release.yml` (which also runs that script at the tag's commit) builds, attests and publishes it; the owner's later runbook steps would then hand that checkout's scripts the APK key's passphrase, the signing keychain's password and the Cloudflare token. Reproduction `tests/security/s1/repro-tag-self-verify.sh` (3de7eb8 on `hard-s1`, throwaway keys and origin): 3 reproduced, the trusted copy of the script refuses the same tag. Fix: verify with typed commands and an `allowed_signers` copy kept outside the repository before any checkout; a tag ruleset for `v*` as defence in depth; the runbooks say what the attestation proves. Covered and sound: `release.yml`'s permissions, pins and artifact flow; `release-mode.sh` run honestly; `assets.sh`; Gradle's verification and wrapper; Cargo sources; Android's exported components, `PendingIntent`s, backup and cleartext; the WebView's settings, origin, bridge and policy; the fetchers' body caps |
| wf_87830642-3f1 | W4: R (brief `r-release.md`, worktree `taskdeck-r`), beside B2 and B3 | ended early (21 min, 138 tool uses): its last message waited for two background runs instead of reporting | 089f1b7 (device: the release key's fingerprint on the sheet, from the build), 56195eb (desktop: the headless create flow checks the sheet's release key), 1dd59f9 (scripts: dev-setup installs the fuzz toolchain and cargo-fuzz), 3d14219 (release: the real release on a signed `v*` tag, and `nightly.yml`), b5e880b (release: release mode names `day-planner`'s `allowed_signers` in its refusals), 37ccd03 (release: the cutover runbook, verifying a release in the install runbooks). No report: the lead ran its "Done means" in its worktree (`scripts/tests/run.sh`: all 23 suites passed) and reviews it at integration (H10) |
| wf_208b790b-91a | W3: B2 (brief `b2-backups.md`, worktree `taskdeck-b2` on B1's commits) | done (42 min, 163 tool uses) | 7afae5c (device: `src/backup.rs`, the backup thread of §15.1 to §15.7 reading the log and bases through `store::StoreReader`, never blocking the sync thread, stopped by `shutdown`; the backup-read token through `Job::MintReadToken`, kept zeroizing; the pinned fingerprint and `pin_needed`; the purge prompt; the facade's backup calls; devicectl's backup commands and `import-check`; e2e `tests/e2e/backups.rs` and the harness's `recover.rs`), a757e2d (spec: `BackupStatus` gains `purge_before_ms` and `segment_gap`, `device.tdk`'s backup two optional fields, devicectl's forms), b4bedb3 (desktop: the Backups rows of Settings → SYNC, a typed folder path), 83d49ab (device: the e2e test measures the relay's skew again; `ci.sh` builds `taskdeck-recover` first). Its checks: the device crate's 134 and 144 tests, clippy clean, `tests/e2e/ci.sh` 31 passed (fourth run; two earlier runs met `engine/clock_unconfirmed` in the new test, fixed, and one `first_sync` flake, b2-1), the recovery crates, the root package's 198 and headless 9. **The drill end to end:** nightly files and segments verified by `taskdeck-recover verify`, retention over 45 days exactly §15.6's set, an offline stick, foreign files untouched, a paired laptop pinning and writing its own tag, `restore` printing the desk's state hash, a restore chained through segments from an older nightly, the purge's deletion by `written_ms`, `backup_failed` raised and cleared |
| wf_e76abb60-0a9 | W2: B1 (brief `b1-recovery.md`, worktree `taskdeck-b1`) | done (27 min, 127 tool uses) | 0bd6717 (device: `store::write_legacy_files` writes a restored board as a local-only folder), 4d12729 (spec: its line in `device.md` §25 and `CHANGES.md`), e960385 (recovery: `Cargo.lock`, `sha2` for the backup crate, `zeroize` and `tempfile` for the tool: all already locked), f401976 (recovery: `taskdeck-backup`'s `write`, `names`, `meta`, `retention`, `restore`; `taskdeck-recover`'s `address`, `sheet`, `verify`, `restore_to_folder`, `ops` and the commands `check-sheet`, `verify`, `restore`; tests `restore` 9, `forged` 8, `drill` 2, `ops` 2, `sheet` 4). Its checks: the two crates' 30 tests, `stage.sh recovery` passed, clippy clean, the device crate's 122 and 132 tests; `spec-coverage recovery` 30 of 36 (the 6 left are the online steps and the device's). Findings b1-1 to b1-5; Q1 |
| wf_b2d9d864-7f4 | W1: E ∥ A, then D | done (100 min, 426 tool uses) | A: 5d683d4, e4c1f16 (H2, merged #81). D: 362c820, 1b67bfc, 6a62814 (H3). **E (H1):** 203003b and b146041 (the simulated user: a sleeping identity's process started for its export, L14; the exports not yet resubmitted carried across a re-pair), 804bcb4 (an acknowledgement is put in the next `Persist` whatever it holds, §10.4), 0a9351d (a welcome whose `last_seq` is above its head is `RelayBehind`, §11.2 step 3), 853c872 (resends in counter order, a Skip sealed under a halt first, §10.2, ENG-HALT-006: without it a device appended every 10 ms and met `gap` to the end), fedacdc and 45d25d6 (a move's seed from a base whose frames above it the device holds; `C_S` from the base, §28.3 stage 3); each with a test that fails without it and regression files 15121885314429973672, 2026113481, 2026113558, 14940337513401812398, 2026113319, 179, 15121885314429973459. The older seeds of e-1 and `engine.md` (5629730191618204898, 11128315989682063640, 3996381313176633862, 17731659848299532453, 2626537340951043349, 3996381313176634032, 3996381313176634077, 2626537340951043333) and 512 pass now. **1,000 seeds at each of the lead's three bases: 2, 1 and 0 fail** (before: 3, 3, 3): 15121885314429973714 (Q2, its fix ready), 15121885314429973668 (Q3), 522 (E2, below). Q4 is an older seed. Unit tests 261, regressions, conformance, clippy, wasm pass. The 1,000-seed CI step not added (they do not all pass) |

## Pull requests

| Pull request | What | On day-planner |
|---|---|---|
| TT-SAL/taskdeck#101 | H28 (version 2.0.0; Q16, the release notes name a real heading) and H29 (`pin-project-lite` 0.2.17 kept after its yank, the owner's option C). Merged on the owner's decisions with two jobs red: the supply-chain job's base-commit gate, which refuses H29's relaxation by design (the tree's own five checks passed), and the engine's default seeds, whose one failure, 13982742149086140467, fails the same before #100 (H12); the backups e2e flake passed on a re-run | 21d75a3 |
| TT-SAL/taskdeck#100 | H24 (two engine faults the sweep found: a disproved acknowledgement after a move, a Skip refused under a crash halt), H25 (the runbooks' cross-references after #99), H27 (disk encryption the user's choice, the pre-sync copy deleted after 30 days, the deferred list). Round 1: the Android jobs red on Maven Central's `429`; round 2 (with H27's commit): green | dc85003 |
| TT-SAL/taskdeck#105 | The supply update's first half (v2.0.1): serde_json 1.0.157, owned_ttf_parser 0.25.3 with ab_glyph 0.2.33; an unused ignore warns until #104 | 4cf413e |
| TT-SAL/taskdeck#99 | H18 to H22: the reviewers' notes (H18), code owners and the owner's answers (H19), the audited runbooks (H20), the total-loss runbook and a halfway create or Reset trust (H21), the simulator's seeds and a late Append answer (H22); the release notes' heading fix held (Q16). Round 1: the foundation job red on the held line's own check, and the Windows desktop job on a new reset test whose name matched the `local_only` filter (both fixed in c239b0f); round 2: the supply-chain job red on a GitHub download (HTTP 618, a re-run: green on all 29 jobs and the release dry run) | b21778e |
| TT-SAL/taskdeck#98 | H17-E, "relay, content and phone: the second outsider review's fixes": builder E1's M1, L7, L8 and unverified lows 1, 3, 6 and 31 (5 written); builder E2's H3 (L6 written), M5, L5, L3, L9 and unverified lows 25, 26, 28 and 30. No blocking review finding. Round 1: green; the landing agent's merge call refused by the session's permission check, merged by the lead | 0e58f67 |
| TT-SAL/taskdeck#97 | H17-S, "engine: a relay's word alone no longer re-seals, halts or duplicates": builder S's H1, M2, M3, L4 and unverified low 20 (M4 written); the reviewer's blocking finding (a replayed own frame at another counter taken as the record's own) fixed in the fix round. Round 1: the macOS device job cancelled after 18 minutes with no failing step (re-run: green) | 23e123a |
| TT-SAL/taskdeck#96 | H17-P, "supply: the release tools and the compiler pinned, a review record for crypto crates, the gate also run from the base": builder P's H2, H5, H4, M8, M7, M6 and lows 32 and 34 (M9 written); the reviewer's blocking finding (the pin check ran the compiler it checks) fixed in the fix round. Round 1: the device job red on the backups e2e (`backups.rs:328`, "a nightly file at the desk's head") and the macOS desktop job cancelled, in code the pull request does not touch (re-run: green, the release dry run too) | 538b10b |
| TT-SAL/taskdeck#95 | H16, "relay: the follow-up review's fixes, and the owner's decisions Q2 and Q5": the `sonnet` builder's relay fixes, checked by an independent `sonnet` reviewer (no blocking finding) | 47e6366 |
| TT-SAL/taskdeck#94 | "hardening: the stage's report" (status only) | 943c196 |
| TT-SAL/taskdeck#93 | s1-1's fix, "release: a release is checked with git alone": the lead's, with its regression test. Round 1: green on every job (landed by the Sonnet agent, H14) | ff20b7b |
| TT-SAL/taskdeck#92 | H10, "release: the real release, nightly and the cutover runbook": builder R's, and the lead's fix of the runbook's recovery-tool steps. Round 1: the android stage on macOS cancelled by its runner before any step (re-run: green); the release dry run green. | bd8456d |
| TT-SAL/taskdeck#91 | H9, "spec: the consolidation and the freeze": builder F's first part, the flagged readings settled, README §8.1's freeze, and the lead's spec text (H1's, H5's, release m1-1, the device, android and desktop notes). Round 1: green on every job. | 51f6182 |
| TT-SAL/taskdeck#90 | s3-2's fix, "device: a nightly day recorded while the clock ran ahead is due again": the lead's, with S3's e2e reproduction. Round 1: green on every job. | f8605d8 |
| TT-SAL/taskdeck#89 | s3-1's fix, "relay: a byte budget of 16 MiB per author per UTC day": builder X3's RELAY-BUDGET-004 and RELAY-STORE-008 (spec), the relay with its migration, and the model relay. Round 1: green on every job. | dec23c2 |
| TT-SAL/taskdeck#88 | s2-1's fix, "desktop: one secret field for every SYNC secret": builder X2's `src/secret_field.rs` with its two lib tests, and S2's reproduction it replaced. Round 1: green on every job. | 70a5a18 |
| TT-SAL/taskdeck#87 | H7, "device: the open items that can lose data": builder O's items 0 to 6 and 9 (the resubmit durable, the set-aside folder shown, local-only edits held during a create, the create's source durable, `old_relay_gone()`, `userconfig.toml` read as TOML, the last sync's time kept), the lead's single e2e copy and the joining note. Rounds 1 and 2: the device job red on e2e timing (the drill's second segment one entry short, then `clock_unconfirmed` after eight days of steps; H7's genesis hash read): the lead's 02c4d8a. Round 3: the device job green; the engine jobs red only from a new seed, 2272887291742555867 (e-6), in code #87 does not touch: merged under H12 | 3acd2a4 |
| TT-SAL/taskdeck#86 | H6, "device: the recovery tool online and the recovery-key change": builder B3's `RecoveryLink`, the tool's top-up, fence and reinstate, the revoked device's login, the recovery-key change and its desktop row. Round 1 and its re-run: the device job red on H5's backups e2e wait, the desk at 01:27 local before §15.2's 03:00, where a day's step had ended (the lead's fix eaa5185 in this pull request; the lead's experiment moved the day loop to 01:00 UTC and reproduced the failure with the old helper); round 2 green | baf4fa2 |
| TT-SAL/taskdeck#85 | H5, "device: backups from any awake desktop": builder B2's backup thread, its spec text and the desktop's Backups rows; the lead's android test fix (4dde914). Round 1: green on every job (the branch's push run cancelled, H13) | e572e43 |
| TT-SAL/taskdeck#84 | H4, "recovery: backups and the recovery tool": builder B1's `taskdeck-backup` and `taskdeck-recover` offline, the device's `store::write_legacy_files`, and the lead's e2e retry of the live-session background run. Round 1: the android stage red from Maven Central's 429 during Gradle's resolution, again (the job re-run: green; H5 gives `android/ci.sh` a bounded retry); the branch's push run cancelled (H13) | 5b5c5f6 |
| TT-SAL/taskdeck#83 | H1, "engine: the simulator's seeds hold": builder E's seven fixes with their regression files. Round 1: the android stage red from Maven Central's `429 Too Many Requests` during Gradle's dependency resolution (the job re-run: green); the branch's push run red at its own base (the commit id 7374383034038109481) from a new seed, 7374383034038109496 (e-5: the simulator's oracle, not the engine) | 6d71f40 |
| TT-SAL/taskdeck#82 | H3, "desktop: the rehearsal's fixes": builder D's r-4 to r-8; the lead's `curve25519-dalek` 5.1.0 in both lockfiles (H8); O's item 0 cherry-picked (H11) with the lead's test fix; the lead's locked-phone harness fixes (the naming hold, the step leaving the foreground, the job re-forced below the desk's head, the job's debug trace with its status, the 30 s wait for a fresh core's view). Seven rounds: supply chain red on the new advisory; seal red on its fuzz lockfile; the engine's default seeds red once (a known family); `lockedSync` red in five rounds until the job's own status showed the rename stored and the step reading a freshly opened core too early; round 7 green on all 29 jobs | 479b32e |
| TT-SAL/taskdeck#81 | H2, "android: the rehearsal's fixes": builder A's r-1, r-2, r-3, r-11 and the locked-phone steps, and the lead's three driver commits. Round 1: Kotlin compiled at first, 28 instrumented tests green at API 36, `pairOnScreen` and `ownPicture` passing; both emulators red at `lockedSync` (the forced job carried nothing). Round 2 (the job in a maintenance window): the same, the job made no request. Round 3 (the job's debug trace): green. Round 4 (the driver waits for the trace, since the first two failures were the next `am instrument` cutting the run short): green | c99c41a |
| TT-SAL/taskdeck#80 | H0: the owner's decisions and the plan (status only) | dd8bb3f |

## Changes in other stages' paths (this session)

Each a commit of its own, its subject naming the area, noted in one line in that stage's status
file.

- **`android:`** 5d683d4, e4c1f16 (builder A), 58e5a27, 508bd23, 2aa9c0a (the lead), in #81: noted in
  `android.md`.
- **`desktop:`** 362c820 (the root `Cargo.toml`'s `windows` features, noted in `foundation.md`),
  1b67bfc (builder D), in H3: noted in `desktop.md`.
- **`release:`** 6a62814 (DOCUMENTATION.md, the auto frame cap), in H3: noted in `release.md`.
- **`device:`** 73c5cc1 (O's item 0, `background_sync`), 47f6b7d (the e2e naming hold), in #82;
  0bd6717 (builder B1, `store::write_legacy_files`), 123815f (the lead: the e2e live-session run
  retries its precondition), in H4: noted in `device.md`.
- **`engine:`** builder E's commits, in #83: noted in `engine.md`.
- **`android:`** 4dde914 (B2's `BackupStatus` fields in the android test) and 8b3dbfd (`android/ci.sh`'s
  Gradle run again on Maven's 429), in H5; **`desktop:`** b4bedb3 (builder B2), in H5; **`device:`**
  7afae5c and 83d49ab (builder B2), in H5: each noted in its stage's file.
- **The lead's e2e fixes:** eaa5185 (`backup_until`, in #86) and 02c4d8a (the drill, the clock guard,
  the genesis re-read, in #87): noted in `device.md`.
- **H6:** builder B3's `device:` (f7772ea, 927f506, 03826d4) and `desktop:` (8866685) commits;
  **H7:** builder O's `device:`, `desktop:` and `android:` (24a8953) commits and the lead's two: each
  noted in its stage's file.

## The cutover runbook's container steps

Builder R ended before its report (W4), so the lead ran literally, on 2026-11-30 at the top of the
stack (H10 and s1-1 on H4 to H9), every step of `docs/sync/runbooks/cutover.md` that needs none of
the owner's machines, accounts or keys. What each printed, shortened:

- **`deploy-relay.md` steps 4, 6 to 9** (cutover step 15 before the login): `node --version` →
  `v22.23.5`; `npm ci` in `scripts/wrangler` → `found 0 vulnerabilities`; `"$WRANGLER" --version` →
  `4.166.0`; `bash relay/deploy.sh --dry-run` → `Total Upload: 86.45 KiB / gzip: 23.02 KiB`, the
  binding `env.BOARD (Board) Durable Object`, `--dry-run: exiting now.`, then `README.md`,
  `worker.js`, `worker.js.map`: what the runbook says to expect. Nothing was uploaded and no login
  was made. Wrangler also printed its notice that it collects anonymous usage telemetry (low
  finding l-1).
- **Step 19's import check**, twice, on a copy of `fixtures/legacy-main/small` with the Linux build
  (`TaskDeck --import-check <folder>`): both times `import check passed`, `items: 16 tasks, 3
  events, 0 routines`, `warnings: none`, `genesis sha256: 8a7d7287…ec425023`; the folder unchanged
  (`diff -r`). (`legacy-main/dst-edges` is refused with `instant_range`, as
  `tests/desktop/import_check.rs` expects of it.)
- **Step 14's tag check** (`install-macos.md` R1, the block between its `verify-tag` markers): run by
  `scripts/tests/test-release-verify-tag.sh` with a throwaway key and a throwaway origin: the
  owner's signed tag on `day-planner` passes and is checked out; an unsigned tag with a forged
  script, a tag signed by another key and a signed tag off `day-planner` are refused and nothing is
  checked out; no script of a tag ran.
- **The recovery tool** (steps 25 and 32), the Linux build: `taskdeck-recover` lists its commands,
  each with `--address`; **step 25's `check-sheet` and step 32's `verify`, written without
  `--address`, stopped at once with `recovery/usage: --address is required`**: the owner would
  have stopped at step 25 of the cutover. Fixed in H10 (the commit "the cutover runbook's
  recovery-tool steps give --address"); with the address both commands ask for the sheet (`Type the
  56 characters of the recovery sheet (spaces allowed), then Enter:`). The restore itself, from a
  made-up board's nightly file and segments to a folder `import_check` opens with the board's state
  hash, is what `tests/e2e/backups.rs` runs through the same binary (green in #85 and locally).
- **Not run here:** `apk-sign.sh` with a throwaway key needs an APK, and Gradle cannot reach Maven
  Central from this container (a-2): `release.yml`'s dry run runs `scripts/release/test-apk-sign.sh`
  on the APK it builds, on the H10 pull request. `gh attestation verify` needs a release that was
  attested (only a pushed `v*` tag is), so its first run is the owner's, in step 14.

## Low findings

Left as they are (plan §7), unless the line says otherwise.

- **h16-1 (H16's reviewer).** `recovery_register` now takes the current recovery identity's
  signature only (AS-1). After a relay rollback that loses an accepted recovery-key change, a device
  restoring the tail cannot register the new key: it raises `engine/restore_incomplete`, and the
  relay keeps the old recovery identity until someone registers the new key with the OLD sheet (no
  tool command does that yet) or the board moves. Rare: it needs a Cloudflare rollback across a
  recovery-key change.
- **h16-2 (H16's reviewer).** A register answer lost and retried more than 600,000 ms after the
  device was added fails the pairing (`relay/target`); the user pairs again, and the orphan row
  counts toward the device cap until revoked.
- **h16-3 (H16's reviewer).** A door holder can still race the door pool of one device or of the
  recovery signer, but only with that device's 16-byte id, which the address does not carry; it can
  no longer fail a token holder's login (AS-2).

- **l-1 (seen by the lead in the literal run of the cutover's container steps).** `relay/deploy.sh`
  leaves wrangler's anonymous usage telemetry on (it printed `Cloudflare collects anonymous telemetry
  about your usage of Wrangler`), so the owner's deploy reports command usage to Cloudflare; no
  board data, token or secret is in it. `WRANGLER_SEND_METRICS=false` in `deploy.sh` turns it off: a
  script change, needing no relay redeploy.

- **a-1 (H2; taken into brief O as item 9).** The engine keeps `last_synced_ms` only in its session,
  so after the process dies the phone's sync line says "Not synced yet" although a background job
  synced it. `E2eSteps.lockedSync` accepts either text offline and reports which it saw, until O
  keeps the time across a restart and tightens the check (decision H6).
- **a-2.** Gradle cannot resolve Maven Central in this container (404 with a 12-hour retry-after
  from repo.maven.apache.org): every Kotlin change is first compiled by CI.
- **a-3.** The network callback lives only in `MainActivity`: while a native screen is on top, a
  network's return waits for the backoff instead of `notify_resume`.
- **a-4.** `set_zone` runs on the foreground edge, not at every `MainActivity.onStart`; a zone change
  while the app is open relies on `SystemReceiver`.
- **a-5.** A likely stale comment in `E2eSteps.waitFor` ("a join reopens the facade"; DEV-FACADE-009
  changes the mode in place).
- **a-6.** Cancel hidden after the join is persisted is reported by the E2E step, not asserted (the
  window can be shorter than one poll).
- **s1-1 fixed by the lead** (1d33dab on `hard-r`, its own pull request after H10): the release is
  checked with `git verify-tag` against `~/.taskdeck-signing/allowed_signers`, a copy kept outside the
  repository, before anything of the tag is checked out or run; a `v*` tag ruleset; regression test
  `scripts/tests/test-release-verify-tag.sh` runs the runbook's own block (the signed tag passes; an
  unsigned tag with a forged script, another key's signature and a signed tag off `day-planner` are
  refused with nothing checked out; 6 failures on the old commands).
- **s3-2 fixed by the lead** (ea8739a on `hard-x4`, its own pull request after H5): a nightly day
  recorded after tomorrow counts as before today (tomorrow's, a clock moved back by a day, still
  writes no second file, B2's rule); `backup_stale` also fires when the last nightly instant is more
  than 25 hours ahead; S3's e2e test kept as `tests/e2e/backup_clock.rs` (it failed before), a unit
  case beside B2's.
- **x2-1.** egui's galley cache and the accessibility tree may hold a secret field's text for a frame
  or two after its sheet closes; egui gives no hook to wipe them.
- **x2-2 (decided by the lead).** The create secret fields still take a paste (copy, cut and undo are
  blocked there too): the secret comes from the relay's deploy output and is on the clipboard already,
  and its hint says "pasted"; blocking it would protect nothing.
- **b2-1 (H5).** `tests/e2e/first_sync.rs:222` failed once on "the same state hash" in a full run and
  passed 3 of 3 alone: likely the test reads the two boards separately after `converged`.
- **b2-2.** The root package's `cargo clippy --all-targets -- -D warnings` fails on `build.rs:1`
  (`single_component_path_imports`), as before; not a CI step.
- **b2-3.** The app has no folder picker (Export legacy says why: no new dependency): a destination
  is a typed path.
- **b2-4.** `shutdown` cancels the backup job between files, not inside one: a very large write could
  take it past 10,000 ms.
- **b2-5.** A panic on the backup thread drops its answer, so that attempt is not marked failed.
- **b2-6 (seen by the lead).** `backups::nightly_files_segments_retention_and_the_restore_drill`
  failed once with `engine/clock_unconfirmed` on a machine loaded by two simulator builds beside it,
  and passed alone: the standby's clock runs in real time while the devices' do not (83d49ab's
  cause). Brief O's item 8 (one clock the test drives for the standby and the devices) would remove
  it. On #86's CI, `purge_prompt_delete_before_and_the_failure_alarm` waited 90 s for a nightly file
  that was not due before 03:00 local (§15.2), the day's step having ended at 01:27: #86's eaa5185
  steps the clocks past 03:00 and asks `backup_now` again. #87's two rounds met two more: the drill's
  second segment one entry short of its base (191), and `engine/clock_unconfirmed` on a submit after
  eight days of steps: 02c4d8a (the drill passes days until the newest base has its segment; a
  refused submit is settled and sent again, at most five times). The root cause, one clock for the
  standby and the devices, is O's item 8, not done.
- **e-1 (H1).** The 1,000-seed step is not in `crates/taskdeck-sync/ci.sh`: three seeds of 3,000 still
  fail (Q2, Q3, E2).
- **e-2 (H1; the E2 family, left open by the owner on 2026-11-28).** Seed 522: device 1 fenced the old
  relay at 55 before it had read 54, a frame the relay made up that a lost push hid from it; classified
  afterwards, it took the seed's `first_seq` above `S`, and the move ended `engine/move_tail`; every
  device stays on a fenced relay with no move. ENG-MOVE-010 checks only frames classified before stage
  2. The root is E2's (the relay's `fence` has no head condition); an engine-side fix (the mover goes
  on as for a relay that is gone, the followers follow by address) needs no relay change, so it can
  come in an app update after the cutover.
- **e-3.** A `RelayBehind` stop offers `RestoreTail` when the relay's head is below every device's
  log floor, where no restore tail is possible (`status.rs` `stop_action`); a re-home is the way out.
- **e-4 (not reproduced).** `send.rs` `on_conflict` clears one record's frame and leaves later sealed
  records: the counter-order resend now covers it, untested for this case.
- **e-5 (H1; found by CI's push run of #83).** Seed 7374383034038109496 (`gate`, base
  7374383034038109481): invariant 1 "dev 0: the oracle never reached B = 226" and invariant 4 "dev 0:
  confirmed state at 156 between a Skip's target and the Skip at 157, where no replay of the
  reference log without [156], which it never applied, reaches". The lead's reading (a debug print
  of the oracle, not committed): the oracle's fault-free engine stops at 139 with `Rebootstrap
  { after: 139 }`: the frame at 139 is a `ResetTo` that dev 0 composed, and no base of the oracle's
  store reaches back to its target (§19.9, `begin_reset`), so the oracle confirms nothing above 138;
  invariant 1 follows, and invariant 4's replay without the poison frame 156 (followed by dev 0's
  Skip at 157) finds no oracle state to be checked against. The devices agree with one another and
  all reach 226. A fault of the simulator's oracle (it keeps no base that a `ResetTo` can need), not
  of the engine, a format or the relay; not fixed (no agent budget). `TD_SIM_SEED=7374383034038109496
  cargo test --release -p taskdeck-sync --test simulator one_seed` reproduces it.
- **e-6 (found by #87's CI).** Seed 2272887291742555867 (`gate`, base 2272887291742555848): invariant 3,
  16 violations ("dev 4: enqueued entry … is accepted 0 times and not held or refused (in its outbox:
  true): no relay acknowledged it"), and invariant 6 (an outbox record still queued at the end). The run
  had a rollback, a fork (`fork` alarms at 97 and 98), injected frames and `relay_protocol` alarms near
  its end. Not diagnosed (no agent budget); #87 does not touch the engine, so it merged under H12.
- **b1-1 (H4).** A restore cannot cross a recovery-key change: the old sheet cannot unwrap later
  rotations (`seal/missing_root`) and the new sheet cannot open files sealed before it
  (`seal/backup_recipient`); the user restores from a nightly file written after the change. By
  design of `seal.md` §21.
- **b1-2 (H4; Q1).** The typed seed is echoed by the terminal, and std's input buffer keeps a copy.
- **b1-3 (H4).** The drill's original state hash comes from the test's own fold (seal's
  classification and core's apply), not from the engine: the tool does not link the engine (§4.1).
- **b1-4 (H4).** No `device-backup-names.json` vector; the names and retention unit tests stand in.
- **b1-5 (H4).** rustfmt was installed and run on the new files only (no repository rustfmt config).
- **b1-6 (decided by the lead).** The restored folder's times are written in UTC (the instants kept;
  the desktop shows them in its zone); the printed sheet stays `src/sheet_print.rs`.
- **D-1 (H3).** The root package's cross-target checks stop at `ring`'s C build script here (no
  mingw, no Apple SDK); `resume_watch`'s platform modules were checked alone in a scratch crate for
  `x86_64-pc-windows-gnu` and `aarch64-apple-darwin`. CI's Windows and macOS jobs are the compile
  check.
- **D-2.** r-4's gating is `deck_sync::pairing_offers_new` (testable without a window); the headless
  flow `pair_again_without_a_reopen` shows the facade takes a second pairing; the unit test is the one
  that fails without the fix.
- **D-3.** `Win32_System_Power` added beside `Networking_Connectivity` for the resume from sleep (the
  same crate; `Cargo.lock` unchanged).
- **D-4.** The cursor and focus events still draw twice per event, outside the cap
  (`initialization.rs`): the render loop is DOCUMENTATION.md §14.1's, untouched.
- **D-5.** At the 200 × 200 minimum window the shrunk address is a few points high (one line).
- **D-6.** Windows' `NetworkStatusChanged` also fires on a loss (debounced; one early `Connect` at
  most).
- **D-7 (decided by the lead, H3).** An older build that rewrites `userconfig.toml` keeps the new
  `frame_cap_mode` key (toml_edit keeps unknown keys), so a fixed rate chosen there later reads as
  auto in the new build; and a deliberate "uncapped" of today's build (`frame_cap_fps = 0`, the old
  default's value) reads as auto after the cutover, as the owner asked. Neither is a plan §3.5 item;
  the owner picks Uncapped again in Settings if wanted.
- **a-7.** If a job forced in forced idle cannot reach the relay through `adb reverse`, the cause is
  the emulator's Doze firewall; the step would then leave idle before running the job.

## Commands

- The clause index: `python3 docs/sync/status/foundation/tools/clause-index.py docs/sync/spec <file
  outside the repository>`
- Tokens of a workflow (finished or running): `python3 docs/sync/status/foundation/tools/tokens.py
  <transcript dir>/journal.jsonl`
- The simulator at 1,000 seeds: `SIM_SEEDS=1000 cargo test --locked --release -p taskdeck-sync --test
  simulator seeds_hold_every_invariant -- --nocapture` (`TD_SIM_BASE=<n>` sets the start)

# Phone test kit

A test board on your own computer, to try the phone app without anything real. The kit runs a small
relay and a "desk" on your computer, and the phone talks to them over the USB cable. It never uses
your real relay, your real keys or your real data. The test app, "TaskDeck test"
(`app.taskdeck.phone.testkit`), installs beside the real TaskDeck and does not touch it.

**Only to look at a new build, you need none of the kit.** Install the test app on the phone (step
2) and use it on its own: it keeps a board on the phone only. The kit, its cable and `adb` are for
trying sync and pairing.

## What you need

- Node 22 or later, from nodejs.org (`node --version` shows it).
- `adb`. The kit looks on the PATH, then in `~/Downloads/platform-tools` (where the Android guide
  had you unzip Google's platform-tools on the Mac) and Android Studio's folder; anywhere else,
  name it: `ADB=/path/to/adb node testkit.mjs`.
- The phone on a USB cable, with USB debugging on, and "Allow USB debugging" accepted on its screen.

## Steps

1. From the CI run, download the kit for your computer: `taskdeck-testkit-macos-latest` (Mac) or
   `taskdeck-testkit-windows-latest` (PC), and unzip it. It holds the folder `taskdeck-testkit/`.
2. Install the app, on the phone itself: open the run's page in the phone's browser, logged in to
   GitHub, tap the artifact `TaskDeck-test.apk` (the APK itself, not a zip), and when it has
   downloaded, tap it and **Install**; allow the browser to install apps when Android asks (once).
   (From the computer instead: `adb install -r TaskDeck-test.apk`.)

   Every build is signed with the test kit's own key, so a later build installs **over** the test
   app and keeps its board and its pairing. Only a test app from before that (a build of 12 December
   2026 or earlier, each signed with a throwaway key) must be removed first: Settings → Apps →
   TaskDeck test → Uninstall.
3. Mac only: allow the downloaded program to run:
   `xattr -dr com.apple.quarantine taskdeck-testkit`
4. In a terminal, in the `taskdeck-testkit` folder: `node testkit.mjs`
   (Windows: PowerShell or cmd, same command).
5. The first run makes the test board, then prints what to type on the phone. On the phone, open
   "TaskDeck test", choose "Join a board" (Devices), and fill in the Address and the Code exactly
   as printed, then press Join. They are as long as the real app's, because the test pairs the
   real way; the kit can type them for you: tap the Address field on the phone and press `a` then
   Enter in the kit, tap the Code field and press `c` then Enter.
6. The kit then prints six digits. Type them on the phone, or tap the digits field and press `d` then
   Enter in the kit, and press "Check the digits" (the phone does not compare them, you type them). When the phone says "The digits match. Confirm on the other
   device.", press Enter in the terminal. The kit says that pairing is done, and the phone says "Paired."

Keep the terminal open while the phone syncs. Every 30 seconds it prints a status line (synced or
not, the devices). If you replug the cable, press `r` then Enter, or wait a minute: the kit runs
`adb reverse` again.

**Away from the computer.** The computer is needed for pairing, and for syncing. Once the phone is
paired you can unplug it and keep using "TaskDeck test" on its own: it keeps everything you do and
shows that it is not synced; the next time it is on the cable with the kit running, it syncs.

**A new test build.** Install it over the old one (step 2): it keeps its board and its pairing.
After you removed the test app, press `p` then Enter in the kit's window: it starts a new pairing
on the same test board, and you pair as the first time.

## Stop and start again

Press Ctrl+C: the kit stops the desk and the relay. Run `node testkit.mjs` again to carry on with the
same test board; the phone stays paired. The port (default 8787) must stay the same; `--port <n>`
chooses another on the first run only.

## Start over

`node testkit.mjs --reset` deletes the test board (the folder `testkit-data/` next to the script)
after you type `yes`. Then also remove the test app from the phone:
`adb uninstall app.taskdeck.phone.testkit`. The next run makes a new board and you pair again.

## Options

`--port <n>`, `--data <folder>` (instead of `testkit-data/`), `--no-adb` (no phone attached; run
`adb reverse tcp:<port> tcp:<port>` yourself), `--reset`. Environment: `ADB` (path to adb),
`TD_DEVICECTL` (path to the desk program).

The test board's secrets are in `testkit-data/secrets.json`; they only protect this test board.

## Developers

`node --test android/testkit/testkit.test.mjs`. From the repository the script finds
`../../relay/standby.js` and `taskdeck-devicectl` in `target/release` or `target/debug`
(build: `cargo build --locked -p taskdeck-device --features test-trust --bin taskdeck-devicectl`).

# Phone test kit

A test board on your own computer, to try the phone app without anything real. The kit runs a small
relay and a "desk" on your computer, and the phone talks to them over the USB cable. It never uses
your real relay, your real keys or your real data. The test app, "TaskDeck test"
(`app.taskdeck.phone.testkit`), installs beside the real TaskDeck and does not touch it.

## What you need

- Node 22 or later, from nodejs.org (`node --version` shows it).
- `adb` (on the Mac you have it; on the PC, the Android "platform-tools").
- The phone on a USB cable, with USB debugging on, and "Allow USB debugging" accepted on its screen.

## Steps

1. From the CI run, download two artifacts: `taskdeck-testkit-apk`, and `taskdeck-testkit-macos-latest`
   (Mac) or `taskdeck-testkit-windows-latest` (PC). Unzip both. The second holds the folder
   `taskdeck-testkit/`.
2. Install the app: `adb install <the .apk in the first zip>`.
   If a later build is signed with a new key, first run `adb uninstall app.taskdeck.phone.testkit`
   (this deletes the test app's data, so pair again afterwards).
3. Mac only: allow the downloaded program to run:
   `xattr -dr com.apple.quarantine taskdeck-testkit`
4. In a terminal, in the `taskdeck-testkit` folder: `node testkit.mjs`
   (Windows: PowerShell or cmd, same command).
5. The first run makes the test board, then prints what to type on the phone. On the phone, open
   "TaskDeck test", choose "Join a board" (Devices), and fill in the Address and the Code exactly
   as printed, then press Join.
6. The kit then prints six digits. Type them on the phone ("Check the digits"; the phone does not
   compare them, you type them). When the phone says "The digits match. Confirm on the other
   device.", press Enter in the terminal. The kit says that pairing is done, and the phone says "Paired."

Keep the terminal open while you use the phone. Every 30 seconds it prints a status line (synced or
not, the devices). If you replug the cable, press `r` then Enter, or wait a minute: the kit runs
`adb reverse` again.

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

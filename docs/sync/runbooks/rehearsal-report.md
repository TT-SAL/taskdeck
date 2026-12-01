# The rehearsal's report

**NOTHING SECRET GOES IN THIS FORM.** Not the create secret, not the recovery sheet's words, not a
pairing code or the six digits, not a password, not the relay's address, the Worker's name, your
Cloudflare account, your calendar's address, or anything from a real board. Write "the relay
address", "the Worker name" and so on instead. If you are not sure, leave it out. Screenshots of a
recovery sheet, a code or an address are not allowed either.

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs. The steps
are the numbers of `rehearsal.md`. Fill it in as you go, and hand it back at the end.

## The run and the builds

Copy these from the run's summary page (they are not secret).

- Commit of the run:
- SHA-256 of `TaskDeck.exe` (PC):
- SHA-256 of `TaskDeck-Rehearsal-macos.zip` (Mac):
- SHA-256 of `TaskDeck-unsigned.apk` (phone, before signing):
- SHA-256 of `TaskDeck-signed.apk` (the file you installed):
- SHA-256 of the signing key's certificate (`apk-sign.sh status`, public):

## The devices

| | Model | System version | Other |
|---|---|---|---|
| The Mac | | macOS | |
| The PC | | Windows | |
| The phone | | Android | WebView version (from Health, step 45): |

## Time

- Started (time), finished (time):
- Of which waiting for the 40 minutes of step 42 to 44:

## The steps

For each step write one of: **done** (it ran, nothing to say), **fine** (you checked what the step
says you should see, and you saw it), or **what happened**: what was on the screen, **word for word
where you can** (not secrets), and what you did next. For a **Stop**, write what made you stop.
"skipped" and why, when you could not do a step.

| Step | What | Result |
|---|---|---|
| 1 | What you need | |
| 2 | Check the Mac has no `TASKDECK_HOME` | |
| 3 | Check the PC has no `TASKDECK_HOME` | |
| 4 | Leave the old TaskDeck alone | |
| 5 | Open the run | |
| 6 | Paper | |
| 7 | Get the repository on the Mac, and read the scripts that receive a secret | |
| 8 | Deploy the test relay | |
| 9 | Install on the PC | |
| 10 | Install on the Mac | |
| 11 | Install on the phone | |
| 12 | Make a made-up board on the Mac | |
| 13 | Fill in Create board | |
| 14 | Create | |
| 15 | The recovery sheet appears | |
| 16 | Print the test sheet | |
| 17 | Type the groups back | |
| 18 | Create the board | |
| 19 | Close the create secret at once | |
| 20 | Pair the PC: start on the PC | |
| 21 | Pair the PC: the code on the Mac | |
| 22 | Pair the PC: join | |
| 23 | Pair the PC: the six digits | |
| 24 | Pair the phone: the code on the Mac | |
| 25 | Pair the phone: open the way | |
| 26 | Pair the phone: join | |
| 27 | Mac to PC | |
| 28 | PC to Mac | |
| 29 | Mac and PC to the phone | |
| 30 | Phone to Mac and PC | |
| 31 | The phone offline | |
| 32 | The PC offline | |
| 33 | Revoke the PC | |
| 34 | See it on the PC | |
| 35 | Pair the PC again | |
| 36 | Add the feed on the PC | |
| 37 | See it on the Mac and the phone | |
| 38 | Set a place on the PC | |
| 39 | See it on the Mac and the phone | |
| 40 | Set it on the phone | |
| 41 | The desktops do not get it | |
| 42 | Lock the phone | |
| 43 | Edit on the Mac while it sleeps | |
| 44 | Airplane mode before the app | |
| 45 | The Health screen | |
| 46 | Airplane mode off | |
| 47 | Finish the report | |
| 48 | Delete the test relay | |
| 49 | Clean the PC | |
| 50 | Clean the Mac | |
| 51 | Clean the phone | |
| 52 | Shred the paper | |
| 53 | Hand back the report | |

## Numbers to write down

- Step 15, the counts the new board starts with (words as shown):
- Steps 27 to 30, seconds until the edit showed: Mac to PC, PC to Mac, to the phone, phone to Mac and
  PC:
- Step 37, which devices showed the feed, and after how long:
- Step 44, was the rename there (yes or no), and the phone's top line:
- Step 45, Health's lines (Notifications, Exact alarms from Android 12 on, Battery optimisation, Standby bucket,
  WebView) and the Android version:

## What went wrong, or looked odd

(Anything, in your own words. Nothing secret.)

## Left over

- Did the test relay get deleted and gone from the dashboard (step 48)?
- Did every device's test data get deleted (steps 49 to 51)?
- Was the paper shredded (step 52)?

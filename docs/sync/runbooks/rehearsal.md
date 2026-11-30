# The rehearsal

Written for the builds of `day-planner` from commit `2902aa2` on (TT-SAL/taskdeck#76, "release: the signing scripts").

TaskDeck's new sync, tried once on your own machines (the Mac, the PC, the phone) against a test
relay of your own, with a **made-up board only**. At the end you delete the test relay and every
test file. While you go, you fill in `rehearsal-report.md`, step by step, using these step numbers.

Read `README.md` first (the words, "Stop", and what never goes in the report). Boxes with a command
say which system they run on in the sentence before them.

Time: about three hours, plus 40 minutes of waiting in "Background sync".

## Before you start

1. **What you need.** The Mac (Apple silicon), the PC, the phone (Android 11 or later for the
   phone's device list to offer Remove), a printer that both the Mac and your hands can reach, paper
   and a pen, a way to move one file to the phone, your GitHub sign-in that can open the repository's
   Actions page, and a new email address for a free Cloudflare account (`deploy-relay.md`). Have a
   public calendar address ready (a public `https://…` link ending in `.ics`; not one of your own
   private ones).

2. **Check the Mac has no `TASKDECK_HOME`.** On the Mac, in Terminal:

```sh
echo "TASKDECK_HOME=[$TASKDECK_HOME]"
launchctl getenv TASKDECK_HOME
grep -s TASKDECK_HOME ~/.zshenv ~/.zprofile ~/.zshrc ~/.bash_profile ~/.profile
```

   You should see exactly `TASKDECK_HOME=[]` and nothing else. **Stop** if anything else is printed:
   `TASKDECK_HOME` would send the rehearsal's app to a folder you did not choose. Write "TASKDECK_HOME
   is set on the Mac" in the report (not its value) and do not go on.

3. **Check the PC has no `TASKDECK_HOME`.** On the PC, in PowerShell:

```powershell
"User:    [" + [Environment]::GetEnvironmentVariable("TASKDECK_HOME", "User") + "]"
"Machine: [" + [Environment]::GetEnvironmentVariable("TASKDECK_HOME", "Machine") + "]"
"Process: [" + $env:TASKDECK_HOME + "]"
```

   You should see three lines with nothing between the brackets. **Stop** if any has a value: write
   "TASKDECK_HOME is set on the PC" (not its value).

4. **Leave the old TaskDeck alone.** Do not start the old TaskDeck (the legacy app) on either
   computer during the rehearsal, do not open, move or delete its folders, and do not unzip
   anything into them. The rehearsal's apps are named `TaskDeck Rehearsal` and keep their data
   elsewhere.

5. **Open the run.** In the browser, open the repository's **Actions** tab, workflow **release**,
   and the newest run on `day-planner` with a green tick. On its page you should see four
   artifacts: `taskdeck-windows`, `taskdeck-macos`, `taskdeck-android-unsigned`, `taskdeck-relay`,
   and a summary that lists the commit and each file's SHA-256. **Stop** if the run is red or an
   artifact is missing. Copy the commit and the SHA-256s into the report's first page (they are
   not secret).

6. **Paper.** Put paper and a pen beside you. The Worker's name, the relay's address, the create
   secret and the sheet's groups go on paper only, never into a file or the report.

7. **Get the repository on the Mac.** The scripts and the relay's deploy script come from it. On the
   Mac, in Terminal, put the commit from step 5 in place of `COMMIT`:

```sh
git clone https://github.com/TT-SAL/taskdeck.git ~/taskdeck-rehearsal
cd ~/taskdeck-rehearsal
git checkout COMMIT
git log -1 --format=%H
```

   You should see git's note about a "detached HEAD" and, on the last line, the same commit as the
   run's. If macOS offers to install the "command line developer tools", accept; it is only git.
   **Stop** if the clone fails or the last line differs from the run's commit.

## The test relay

8. **Deploy the test relay.** Do `deploy-relay.md`, sections A to E (steps 1 to 15), on the Mac. At
   the end you have, **on paper**: the Worker's name, the relay's address, and the create secret.
   Do **not** close the create secret yet. **Stop** if the deploy fails.

## Install the three apps

9. **Install on the PC.** Do `install-windows.md`, steps 1 to 7. At step 5 the two lines must name
   `C:\TaskDeckRehearsal\TaskDeck Rehearsal`. Leave the app open at its empty board.

10. **Install on the Mac.** Do `install-macos.md`, steps 1 to 9 (the identity once, then each build).
    At step 8 the two lines must name `TaskDeck Rehearsal`. Leave the app open at its empty board.

11. **Install on the phone.** Do `install-android.md`, the whole page up to "Updating" (the tools and
    the key once, then sign and install). Open the app on the phone: an empty day and "Not synced — this phone is
    not paired" in the top line.

## The made-up board and Create

12. **Make a made-up board on the Mac.** In the Mac's app, starting from its empty board (`taskdeck_data`
    is new and empty), make: three tasks named `Rehearsal task 1`, `Rehearsal task 2` and
    `Rehearsal task 3` (**New Task** in the top bar, or press `T`; type the name, press Enter); one
    event named `Rehearsal event` today (**New Event**, or press `E`; fill in what it asks); and a
    note: on the right of the screen is the notepad (if you see a forecast instead, open
    **Settings**, section **WEATHER**, and untick **Three days**), type `Rehearsal note` into it. Use
    **made-up names only**, nothing from your real life. You should see the three tasks, the event
    and the note on the board.

13. **Fill in Create board.** On the Mac: **Settings**, section **SYNC**. You should see `Now: the
    board is on this computer only`. Fill in: **Relay** with the relay's address from paper
    **without** `https://` (for example `NAME.SUBDOMAIN.workers.dev`; with `https://` also works);
    **Create secret** with the secret from paper (it shows dots); **This device** with
    `Rehearsal Mac`. You should see the button read **Create board from this folder** (because the
    folder holds your made-up board), and a tick box "start empty instead" that you leave **unticked**.

14. **Create.** Click **Create board from this folder**. It asks `Create a board from this folder on
    this relay? Its files are then moved aside, untouched.` Click **Yes**. The Mac asks you to
    confirm with Touch ID or your password: do. **Stop** if it shows an error: write it word for
    word (without the relay's address).

15. **The recovery sheet appears** on a full screen: `Recovery sheet`, a line `The new board starts
    with this folder's board:` followed by counts (write the counts in the report: three tasks, one
    event, a note, as you made them), a text `Print it twice or write it down, and keep the copies
    apart.`, and big groups of words. **Do not take a screenshot.** The groups are the recovery sheet:
    secret.

16. **Print the test sheet.** Click **Print…**. The Mac's print dialog opens; print **one** copy on
    your printer (two for a real board). You should see the paper with the same groups, the relay
    address, the date. **Stop** and write it in the report if there is no **Print…** button (the
    screen then says "This system offers no print dialog to TaskDeck") or the print fails or is not
    readable. With no printer, saving the **test** sheet as a PDF is fine for the rehearsal only
    (delete it at step 52); a real sheet is never saved as a file.

17. **Type the groups back.** In the box under "Type the sheet's groups back to check you have
    them:" type all the groups **from the paper**, then click **Check**. You should see `The sheet
    matches.` If it says `The typed sheet does not match`, look at the paper, type again; **Stop**
    after three tries and write it.

18. **Create the board.** Click **Create the board**. You should see `Creating the board on the
    relay…` and then the SYNC section with `Now:` `in sync`, a `Board` row, a `Fingerprint`, and the
    device list with `Rehearsal Mac` marked `this device`, `current`. In the top bar you should see
    `● synced`. **Stop** if it ends in an error: write it word for word.

19. **Close the create secret at once.** On the Mac, in the Terminal window where `deploy-relay.md`
    left `NAME` set (or after its steps 5 and 7 again, and typing the name from paper in place of
    `"$NAME"`), do `deploy-relay.md` step 16. You should see `The create secret is deleted`.
    Then **shred the paper's create secret**.

## Pair the PC and the phone

20. **Pair the PC: start on the PC.** Click **Settings**, section **SYNC**. You should see `Now: the
    board is on this computer only`, and rows `Join a board`, `Address`, `Code`.

21. **Pair the PC: the code on the Mac.** On the Mac: **Settings**, **SYNC**, click **Pair a device**.
    It asks `Pair a new device with this board?` Click **Yes** and confirm with Touch ID or your
    password. You should see a full screen `Pair a device` with the line `On the new device, choose
    Join a board and type:` and an **address** and a **code** in big letters. The **code** is the
    **last** line: five groups, `XXXX-XXXX-XXXX-XXXX-XX`. Everything above it, from the relay's name
    and a `/` on, is the **address**, even where it wraps onto a second line (the rehearsal of
    2026-11-29 found the two easy to mix up; labels on the sheet come with the hardening stage).
    If a pairing fails, close TaskDeck on both machines and open it again before the next try (the
    hardening stage lets you retry without that).

22. **Pair the PC: join.** On the PC, in **Address** and **Code** type exactly what the Mac shows;
    set **This device** to `Rehearsal PC`; click **Join**. You should see `Joining the board…`, then
    `Type the six digits the other device shows.` and a field `Six digits`.

23. **Pair the PC: the six digits.** The Mac now shows `The new device asks for these digits:` and
    six digits. Type them on the PC and click **Check**. The PC says `Accepted, confirm on the other
    device.` On the Mac, click **The new device accepted the digits**. You should see the PC say
    `Joined.`, and the PC's board now holds `Rehearsal task 1` to `3`, the event and the note. On the
    Mac a notice may say the PC was added; click **OK** on it. **Stop** if the digits are refused or
    the pairing stops (`The pairing stopped (...)`): write the code in the brackets.

24. **Pair the phone: the code on the Mac.** Repeat step 21 on the Mac (a new address and code).

25. **Pair the phone: open the way.** On the phone open TaskDeck, tap **Tray**, then **Devices and
    sync**. You should see a section **Sync** with `This phone holds a board of its own and syncs
    with nothing.`, and a section **Join a board** with a button **Join a board**. Tap it. **Stop**
    for the phone if the button is not there: write "no Join a board on the phone" and what the
    screen shows, and skip every step below that needs the phone (write "skipped: no phone" for
    each).

26. **Pair the phone: join.** On the phone's screen `Pair this phone`: type the **address** into
    `Relay address` and the **code** into `Pairing code` exactly as the Mac shows, `This phone's
    name` as `Rehearsal phone`, tap **Join**. Type the six digits that the Mac shows into `Six
    digits`, tap **Check the digits**, and on the Mac click **The new device accepted the digits**.
    You should see the phone say `Paired.` and, after a moment, the Mac's tasks on the phone's day or
    in its Tray, and the top line `Synced` and a time. **Stop** on an error and write it.

## An edit each way

27. **Mac to PC.** On the Mac rename `Rehearsal task 1` to `Rehearsal task 1 (Mac)`. Within a minute
    it should show on the PC. Write how long it took.

28. **PC to Mac.** On the PC rename `Rehearsal task 2` to `Rehearsal task 2 (PC)`. Within a minute it
    should show on the Mac. Write how long it took.

29. **Mac and PC to the phone.** With TaskDeck open on the phone, you should see both renames within a
    minute (look in the Tray, or the day). Write how long it took.

30. **Phone to Mac and PC.** On the phone tap **＋ New**, choose **Task**, name it `Rehearsal task 4
    (phone)`, tap **Create**. Within a minute it should show on the Mac and on the PC. Write how
    long it took on each.

If an edit has not arrived after **two minutes**, write which pair (from, to) and what each side's
sync line says (the desktop's: Settings, SYNC, `Now:`; the phone's: its top line), then go on.

## Offline edits

31. **The phone offline.** On the phone turn on **airplane mode** (swipe down from the top). Add a task
    `Rehearsal offline phone` (**＋ New**, **Task**). You should see the top line say `Not synced
    since` and a time, and `1 waiting`. Meanwhile on the Mac add a task `Rehearsal offline Mac`.
    Then turn airplane mode **off** on the phone. Within two minutes both tasks should be on all
    three devices, each once. **Stop** and write it if one is missing or doubled.

32. **The PC offline.** On the PC turn the network **off** (the Wi-Fi switch in the taskbar's quick
    settings, or unplug the cable). The top bar should change to `○ offline`. Add a task `Rehearsal
    offline PC`; the bar should say `○ offline · 1 waiting`. Meanwhile on the Mac add a task
    `Rehearsal offline Mac 2`. Turn the PC's network **on**. Within two minutes the top bar should say
    `● synced` and both tasks should be on all three devices, each once. **Stop** and write it
    otherwise.

## Revoke the PC and pair it again

33. **Revoke the PC.** On the Mac: **Settings**, **SYNC**, in the device list find `Rehearsal PC`, click
    **Revoke**. It asks `Revoke 'Rehearsal PC'? It will no longer read or change the board.` Click
    **Yes** and confirm. You should see the row say `revoked`.

34. **See it on the PC.** On the PC, within a minute or two, **Settings**, **SYNC** should say `This
    device was revoked` and offer **Pair again** with `Address`, `Code` and **Pair this machine
    again**. Try adding a task on the PC meanwhile and write whether it was refused or kept.

35. **Pair the PC again.** On the Mac click **Pair a device** again (as step 21). On the PC type the
    address and the code into the **Pair again** fields, click **Pair this machine again**, type the
    six digits the Mac shows, click **Check**, and on the Mac click **The new device accepted the
    digits**. You should see the PC in sync again with the board, and on the Mac the list shows
    the old `Rehearsal PC` as `revoked` and a new current one. **Stop** and write if it does not.

## A public calendar feed

36. **Add the feed on the PC.** On the PC: **Settings**, section **CALENDARS**, click in the field
    with the hint `https://…/basic.ics`, paste your public `.ics` address (**never write it in the
    report**), click **Subscribe**. You should see a line with the feed's name and, after a few
    seconds, `events, read at` and a time, for example `37 events, read at 14:05`. If it says
    `could not read at`, write the words after it (they never include the address).

37. **See it on the Mac and the phone.** Within ten minutes the same feed should be listed on the Mac
    (**Settings**, **CALENDARS**, with its own `events, read at` line) and its events show on the
    calendar; on the phone (open) its events show in the day and the agenda. Write which of the
    three show it, and after how long.

## The weather

38. **Set a place on the PC.** On the PC: **Settings**, section **WEATHER**. Set `lat` to `48.86` and
    `lon` to `2.35` (a place that is **not** where you live: double-click a number to type), and
    click **Fetch forecast**. If the right of the screen shows the notepad, tick **Three days** to
    see the forecast. You should see a forecast.

39. **See it on the Mac and the phone.** Within ten minutes the Mac shows the forecast for the same
    place (**Settings**, **WEATHER**, the same numbers; tick **Three days**). On the phone, tap the
    mode button under the scrubber until the **weather** view shows. Write whether each shows a
    forecast, and for which place (the same).

## The phone's own picture

40. **Set it on the phone.** On the phone: **Tray**, **Look**, tap **Choose picture…**, choose a plain
    picture that is not a private photo, move and pinch it into the frame, tap **Save**. You should
    see `Background changed`, and the picture behind the phone's day.

41. **The desktops do not get it.** Look at the Mac and the PC for two minutes: their backgrounds
    stay as they were, and the phone's picture does not appear. Write what you see.

## Background sync with the phone locked

42. **Lock the phone.** On the phone open TaskDeck and check the top line says `Synced` and a time
    (write the time). Press the power button to lock it, put it down, **do not touch it for 40
    minutes**. Write the start time.

43. **Edit on the Mac while it sleeps.** About five minutes after step 42, on the Mac rename
    `Rehearsal task 3` to `Rehearsal task 3 (Mac, phone locked)`. Write the time you did it.

44. **Airplane mode before the app.** After the 40 minutes, unlock the phone but **do not open
    TaskDeck**. Turn on **airplane mode**. Now open TaskDeck. With no network, what it shows came
    from a background sync. Write: is the rename of step 43 there (yes or no), and the top line
    (`Not synced since` and a time).

45. **The Health screen.** On the phone tap **Tray**, **Devices and sync**, scroll to the end, and
    in the section **Health** tap **Open Health**. You should see lines `Notifications:`,
    `Battery optimisation:`, `Standby bucket:` and `WebView:` with a name and a version, and from
    Android 12 on also `Exact alarms:` (before Android 12 exact alarms need no permission, so that
    line is not shown).
    Write each line and the phone's Android version (the phone's Settings, About phone). **Stop** if
    there is no **Open Health**: write it and write the Android version.

46. **Airplane mode off.** Turn airplane mode **off** on the phone. You should see the top line go
    to `Synced` and a time within a minute.

## Write what went wrong

47. **Finish the report.** Open `rehearsal-report.md` and fill in what is still empty: the devices
    (model, system version; the phone's Android and WebView versions from step 45), the time it all
    took, and anything that went wrong or looked odd that you did not write yet. Nothing secret.

## Delete the test relay and the test data

Do these **after** step 47, in this order.

48. **Delete the test relay.** On the Mac do `deploy-relay.md`, section G (steps 17 to 20). You should
    see the Worker deleted and gone from the dashboard.

49. **Clean the PC.** Quit TaskDeck on the PC. In PowerShell:

```powershell
Remove-Item -Recurse -Force C:\TaskDeckRehearsal
```

    The rehearsal's keys are Windows' files under `%LOCALAPPDATA%\TaskDeck\keys\`. Look at them
    first; the old TaskDeck keeps nothing there, so everything in it is the rehearsal's:

```powershell
Get-ChildItem "$env:LOCALAPPDATA\TaskDeck\keys"
```

    You should see only files from this rehearsal (made today). Then delete the folder and look for a
    data folder the app may have made in your roaming profile (only if it existed):

```powershell
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\TaskDeck\keys"
Remove-Item -Recurse -Force "$env:APPDATA\TaskDeck Rehearsal" -ErrorAction SilentlyContinue
```

    Never touch `%APPDATA%\TaskDeck` (without `Rehearsal`): that is the old app's. **Stop** if the key
    folder holds files that are not from today.

50. **Clean the Mac.** Quit TaskDeck Rehearsal. In Terminal, delete the app and its data folder:

```sh
rm -rf "$HOME/Applications/TaskDeck Rehearsal.app" "$HOME/Library/Application Support/TaskDeck Rehearsal"
```

    Then delete **every** Keychain item named `TaskDeck storage key` (macOS may ask for your login
    password; click **Allow** once for each). This loop deletes them one at a time until none is left:

```sh
while security delete-generic-password -s "TaskDeck storage key" >/dev/null 2>&1; do echo "deleted one"; done
security find-generic-password -s "TaskDeck storage key"
```

    You should see one `deleted one` per item and then, from the last command, `The specified item
    could not be found in the keychain.` **Keep:** the signing identity `TaskDeck Local` (the keychain
    `taskdeck-signing.keychain-db`) and `~/.taskdeck-signing`: later builds need both. Remove the
    repository copy only if you wish (`rm -rf ~/taskdeck-rehearsal`); the next rehearsal clones it
    again.

51. **Clean the phone.** Uninstall TaskDeck (press and hold the app, **Uninstall**). That deletes its
    data and its Keystore keys. **Keep** the release key on the Mac and its backup: the next build must
    be signed with it.

52. **Shred the paper.** Shred the printed sheet, and the paper with the Worker's name, the relay's
    address and anything else you wrote. If you saved the test sheet as a PDF (step 16), delete it
    and empty the Trash. Delete the downloaded files from the PC's and the Mac's Downloads folders
    (the signed APK on any place you copied it).

53. **Hand back the report.** Give `rehearsal-report.md` back as it is, with nothing secret in it.

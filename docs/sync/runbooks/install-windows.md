# Installing and updating the app on the PC

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

The PC's app is one file, `TaskDeck.exe`, from the run's artifact `taskdeck-windows`. It is **not
signed**, so Windows will warn you; that is expected (below). It keeps its data in a folder **of its
own**, next to the `.exe`. Everything here runs on **the PC, in PowerShell**.

**The rule:** the app goes into a **new, empty folder** that nothing else uses. **Never** unzip it
into the old TaskDeck's folder, never into a folder that holds an old `taskdeck_data` or `images`.

## Install

1. In the browser, open the run (`README.md`, "The words"). Under **Artifacts** download
   `taskdeck-windows`. It arrives as `taskdeck-windows.zip` in your Downloads folder.

2. On the run's **summary page**, under `taskdeck-windows`, find the SHA-256 listed for
   `TaskDeck Rehearsal/TaskDeck.exe`. Keep the page open.

3. Make a new folder and unzip into it. `New-Item` stops with an error if the folder already exists:
   then pick another name, never an existing folder:

```powershell
New-Item -ItemType Directory C:\TaskDeckRehearsal
Expand-Archive "$env:USERPROFILE\Downloads\taskdeck-windows.zip" -DestinationPath C:\TaskDeckRehearsal
```

You should see the new folder listed, and no error. Use a folder that is **not** inside OneDrive,
Dropbox or another synced folder (`C:\TaskDeckRehearsal` is fine; your Desktop and Documents may be
synced).

4. Check the file's SHA-256:

```powershell
(Get-FileHash "C:\TaskDeckRehearsal\TaskDeck Rehearsal\TaskDeck.exe" -Algorithm SHA256).Hash
```

You should see 64 letters and digits that equal the page's value from step 2 (capitals or small
letters do not matter). **Stop** if they differ: delete the folder and do not start the app.

5. Check where the app will keep its data **before the first start**. This starts nothing and
   creates nothing:

```powershell
& "C:\TaskDeckRehearsal\TaskDeck Rehearsal\TaskDeck.exe" --data-folder | Out-String
```

You should see exactly two lines:

```
root: C:\TaskDeckRehearsal\TaskDeck Rehearsal
data folder: C:\TaskDeckRehearsal\TaskDeck Rehearsal\taskdeck_data
```

**Stop** if either line names another folder, in particular one ending in `\TaskDeck` (without
`Rehearsal`) or the old app's folder: do not start the app. Write the two lines in the report (the
folder names are not secret). The usual cause is a `TASKDECK_HOME` set for your account
(`rehearsal.md` step 3).

6. Start it by double-clicking `C:\TaskDeckRehearsal\TaskDeck Rehearsal\TaskDeck.exe`.

   Windows may show **Windows protected your PC** (SmartScreen). That is expected for an unsigned
   app you built yourself. Click **More info**, then **Run anyway**. If your antivirus program
   blocks it instead, **Stop** and write what it says.

   You should see TaskDeck open with an empty board and a top bar with **New Task**, **New Event**,
   **Settings**. The folders `taskdeck_data` and `images` appear next to the `.exe`.

7. Check again that it is the rehearsal's folder, now it exists:

```powershell
Get-ChildItem "C:\TaskDeckRehearsal\TaskDeck Rehearsal"
```

You should see `TaskDeck.exe`, `taskdeck_data` and `images`.

## A release

From the cutover on, the PC's app comes from a **release** (`cutover.md`): the file `TaskDeck.exe`
of the release's page, checked on the Mac first.

R1. On the Mac, do `install-macos.md`, "A release: verify every file first" (steps R1 to R4). Then,
    on the Mac, in the same Terminal window (`TAG` is set there), show the PC's line:

```sh
grep ' TaskDeck.exe$' ~/Downloads/taskdeck-$TAG/SHA256SUMS
```

You should see 64 letters and digits and `TaskDeck.exe`. Write the first and last eight on paper
(or keep the Mac's window in sight).

R2. On the PC, in the browser, open the repository's **Releases** page, the release of that tag, and
    download `TaskDeck.exe` from its files. Check it in PowerShell:

```powershell
(Get-FileHash "$env:USERPROFILE\Downloads\TaskDeck.exe" -Algorithm SHA256).Hash
```

You should see the same 64 letters and digits as the Mac's line (capitals or small letters do not
matter). **Stop** if they differ: delete the file and do not start it.

R3. Where it goes is the cutover's (`cutover.md` part E, step 17, the step titled "The PC"): a
    release's `TaskDeck.exe` opens the folder it is put in, or the old app's `%APPDATA%\TaskDeck`,
    exactly as the old app did. For a later release **close TaskDeck first** (Windows will not
    replace a running `.exe`), then, with your LEGACY from paper in place of `C:\Tools\TaskDeck`
    (a new PowerShell window forgets the variable):

```powershell
$LEGACY = "C:\Tools\TaskDeck"
Copy-Item "$env:USERPROFILE\Downloads\TaskDeck.exe" "$LEGACY\TaskDeck.exe" -Force
& "$LEGACY\TaskDeck.exe" --data-folder | Out-String
```

    Step 5's command names the rehearsal's folder; this one must name LEGACY (`root: ` LEGACY and
    `data folder: ` LEGACY`\taskdeck_data`). **Stop** at any other folder, before the first start.

## Update

The data folder and the keys stay as they are when you replace the `.exe` (the keys are not in the
data folder; Windows keeps them for your account under `%LOCALAPPDATA%\TaskDeck\keys\`).

8. **Close TaskDeck.** Download the new run's `taskdeck-windows` and unzip it into **another new
   folder**, and check its SHA-256 (steps 1 to 4, with `C:\TaskDeckUpdate` in place of
   `C:\TaskDeckRehearsal`).

9. Replace the `.exe`:

```powershell
Copy-Item "C:\TaskDeckUpdate\TaskDeck Rehearsal\TaskDeck.exe" "C:\TaskDeckRehearsal\TaskDeck Rehearsal\TaskDeck.exe" -Force
```

10. Check the data folder again (step 5), then start it (step 6). You should see your board and the
    same pairing as before. Then remove the update folder:

```powershell
Remove-Item -Recurse C:\TaskDeckUpdate
```

## What never to do

- Never unzip or copy the app into the old TaskDeck's folder, and never start the old TaskDeck during
  the rehearsal.
- Never run two copies on the same folder.
- Never delete `taskdeck_data` while the board is not on another device: it is the board.
- Never set `TASKDECK_HOME` for your account; it would move the app to wherever it points.

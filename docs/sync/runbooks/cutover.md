# The cutover

Your real board moves from the old TaskDeck (the legacy app) to the new one, once, in one sitting:
the real relay deployed once, the release you sign built and installed on the PC, the Mac and the
phone, the board made on the PC from its legacy folder, both recovery sheets printed and checked,
the Mac and the phone paired, backups written, a restore tried, and the way back kept ready. Read
`README.md` first (the words, "Stop", what never goes in a file). The rehearsal (`rehearsal.md`)
is the model: the same screens, now with your real board.

**Stop** here means: stop, do not go on, and keep the old app's folders as they are. Until step 20
nothing in the PC's old folder changes but its `TaskDeck.exe` (kept in step 4's zip); up to then,
the way back is "put the old `TaskDeck.exe` back and start it" (part K, step 37).

Time: about three hours. Have paper, a pen and a printer the PC can reach.

Marked "(check the words)": words of a screen that this runbook's writer could not read in the code
when it was written; if the screen says something close, go on; if it says something else, Stop.

## A. Before

1. **Pick the release candidate.** Stage `rc` names one commit and the hashes its dry run produced
   (SYNC_PLAN.md §6.12 item 4). Write the commit on paper. Nothing below runs before that.

2. **Drain the old app.** If the phone page of the old app is in use, keep it open until it shows
   nothing waiting; on any client desktop, wait for `↑ 0` (SYNC.md §9 step 1). Then quit the old
   TaskDeck on the PC and the Mac, and any `taskdeck-server`.

3. **Find the PC's old folder.** On the PC, find the old `TaskDeck.exe` (right-click its shortcut,
   **Open file location** (check the words)). If that folder holds a folder `taskdeck_data`, that is
   the PC's old folder; write its path on paper as **LEGACY** (for example `C:\Tools\TaskDeck`). If
   it holds no `taskdeck_data`, the old app keeps its data in `%APPDATA%\TaskDeck\taskdeck_data`:
   **Stop** and ask (this runbook covers the folder beside the `.exe`, the old README's portable
   install).

4. **Back up the PC's old folder**, as a dated zip on two disks (SYNC.md §9 step 2). In PowerShell,
   with LEGACY from paper, and `D:` and `E:` your two disks (a USB stick is fine):

```powershell
$LEGACY = "C:\Tools\TaskDeck"
$STAMP = Get-Date -Format yyyyMMdd-HHmm
Compress-Archive -Path "$LEGACY\*" -DestinationPath "D:\taskdeck-before-cutover-$STAMP.zip"
Copy-Item "D:\taskdeck-before-cutover-$STAMP.zip" "E:\"
Get-ChildItem "D:\taskdeck-before-cutover-$STAMP.zip", "E:\taskdeck-before-cutover-$STAMP.zip"
```

   You should see both zips, of the same size. Never delete them. The zip holds the old
   `TaskDeck.exe` too: that is the way back.

5. **Back up the Mac's old folder.** On the Mac, in Terminal (quit the old app first):

```sh
STAMP=$(date +%Y%m%d-%H%M)
mkdir -p ~/TaskDeck-before-cutover
ditto -c -k --keepParent "$HOME/Library/Application Support/TaskDeck" ~/TaskDeck-before-cutover/mac-data-$STAMP.zip
ls -l ~/TaskDeck-before-cutover
```

   You should see the zip. Copy it to the same two disks. If the old `TaskDeck.app` is in
   `~/Applications` or `/Applications`, move it into `~/TaskDeck-before-cutover` (drag it in
   Finder): the new `TaskDeck.app` takes its place, and the way back starts the old one from there.
   Check `TASKDECK_HOME` on both computers: `rehearsal.md` steps 2 and 3. **Stop** if it is set.

6. **The tools, on the Mac.** The repository at the release candidate, and the tools:

```sh
git clone https://github.com/TT-SAL/taskdeck.git ~/taskdeck
cd ~/taskdeck
git checkout --detach COMMIT
node --version
gh --version
java -version
ssh-keygen -h 2>&1 | head -1
```

   with the commit from step 1 in place of `COMMIT`. You should see `v22` or later, a `gh version`
   line, a Java 17 or later, and ssh-keygen's usage line. **Stop** at "command not found" (gh comes
   from `cli.github.com`; Java from a JDK of your choice). Then the pinned wrangler:
   `deploy-relay.md` steps 5 to 9 (in `~/taskdeck`), and the APK tools: `install-android.md` steps 2
   and 3. Keep the rehearsal's "TaskDeck Local" identity and APK release key if you kept them:
   `bash scripts/release/mac-sign.sh status` and `bash scripts/release/apk-sign.sh status` show them.

## B. The release key, once (your own steps)

The release key signs the tags that the `release` workflow builds. It is yours alone: made on the
Mac, never in a session or CI.

7. **Make it.** It asks for a passphrase twice: a long new one, kept in your password manager.

```sh
mkdir -p ~/.taskdeck-signing && chmod 700 ~/.taskdeck-signing
ssh-keygen -t ed25519 -C taskdeck-release -f ~/.taskdeck-signing/taskdeck-release-tag
```

   You should see `Your identification has been saved` and a `SHA256:` fingerprint. Copy
   `~/.taskdeck-signing/taskdeck-release-tag` (the private key) to the encrypted stick that holds the
   APK key (`install-android.md` step 5).

8. **Put its public key into the repository**, and write its fingerprint on paper (it is public; it
   is printed on every recovery sheet as `Release key:`):

```sh
cd ~/taskdeck
git switch -c release-key origin/day-planner
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 ~/.taskdeck-signing/taskdeck-release-tag.pub)" >>scripts/release/allowed_signers
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 ~/.taskdeck-signing/taskdeck-release-tag.pub)" >~/.taskdeck-signing/allowed_signers
bash scripts/release/release-mode.sh fingerprint
```

   The second line keeps a copy of the key's line outside the repository: every later release is
   checked against that copy (`install-macos.md` R1), never against the repository's own files.

   You should see one line, `SHA256:` and 43 letters, digits, `+` or `/`: the same as step 7's.
   Write it on paper as **RELEASE KEY**.

9. **Commit it through a pull request**, and merge it after its checks pass (the pull request's
   `release` dry run builds everything again):

```sh
git commit -am "release: the release key"
git push origin release-key
```

   Open the pull request on GitHub, wait for green, merge it. **Stop** if a check fails.

10. **Releases cannot change, and only you make tags.** In the repository's **Settings**, **General**,
    **Releases**, turn on **release immutability** (check the words) (SYNC.md §8: immutable
    releases). Then **Settings**, **Rules**, **Rulesets**, **New ruleset**, **New tag ruleset** (check
    the words): name it `release tags`, enforcement **Active**, target tags matching `v*`, and tick
    **Restrict creations**, **Restrict updates** and **Restrict deletions**, with yourself (the
    repository's admin role) as the only bypass. Save. A pushed tag still proves nothing until
    `install-macos.md` R1 has checked its signature; the ruleset only keeps others from making one.

    Then a second ruleset, for the branch: **New ruleset**, **New branch ruleset** (check the words):
    name it `day-planner`, enforcement **Active**, target the branch `day-planner`, and tick
    **Restrict deletions**, **Block force pushes** and **Require a pull request before merging**
    (required approvals 0), with no bypass. Save. Leave **Require review from Code Owners** off: the
    agents open their pull requests under your account, and GitHub never lets an author approve their
    own pull request, so it would hold every one of them. What keeps the agents from merging a change
    to CI on their own is `CLAUDE.md`: a change to `.github/` or `scripts/ci/` (the paths
    `.github/CODEOWNERS` gives you) merges only when you say so.

## C. The tag and the release

11. **Review and sign.** Review what goes into the release (SYNC.md §8): the first time, at least
    `.github/workflows/release.yml`, `scripts/release/` and `Cargo.lock`. Then sign the tag on the
    release candidate's commit, `v1.0.0` for the first. It asks for the key's passphrase:

```sh
cd ~/taskdeck
git fetch origin
git checkout --detach COMMIT
git -c gpg.format=ssh -c user.signingkey="$HOME/.taskdeck-signing/taskdeck-release-tag" tag -s v1.0.0 -m "TaskDeck v1.0.0"
bash scripts/release/release-mode.sh verify-tag v1.0.0 origin/day-planner
```

   You should see `Good "git" signature for taskdeck-release with ED25519 key` and RELEASE KEY, then
   `release-mode: the tag v1.0.0 is signed by the release key`, `tag=`, `commit=` (your commit) and
   `release_fp=` RELEASE KEY. **Stop** at `release-mode: STOP` (step 8's pull request must be merged
   first).

12. **Push the tag:**

```sh
git push origin v1.0.0
```

13. **Read the run.** On GitHub, **Actions**, workflow **release**, the run for `v1.0.0`. You should
    see every job green: `Release or rehearsal`, the Windows, macOS, APK, relay and Linux recovery
    tool builds, `Scan, controls, and the owner's artifacts`, and `Attest and publish`. Its summary
    starts `Release v1.0.0` and names RELEASE KEY. On **Releases** you should see `TaskDeck v1.0.0`
    with ten files. **Stop** if a job is red: nothing was published, and the old app is untouched.

14. **Verify it**, on the Mac: `install-macos.md`, "A release: verify every file first", R1 to R4,
    with `TAG=v1.0.0`. **Stop** at any `STOP`.

## D. The real relay, deployed once

15. Do `deploy-relay.md` sections C to E (steps 10 to 15) from `~/taskdeck` at the tag
    (`git checkout --detach v1.0.0`), with a **new** random name (never the test relay's).
    Write the address on paper and keep that paper with the sheets (part F). Write the create
    secret on paper; it is closed in step 24, as soon as the board exists.

## E. Install the release

16. **The Mac.** `install-macos.md` steps 7 and 8 with `~/Downloads/taskdeck-v1.0.0/TaskDeck-macos.zip`
    and its SHA-256 (`grep TaskDeck-macos.zip ~/Downloads/taskdeck-v1.0.0/SHA256SUMS`). If you kept
    the rehearsal's "TaskDeck Local", it signs with it (no `identity` again); else do step 2 once.
    You should see `bundle TaskDeck.app, app.taskdeck.desktop, arm64`, `installed` and the last line
    `mac-sign: its data folder: .../Library/Application Support/TaskDeck`. **Do not start it yet.**

17. **The PC.** `install-windows.md`, "A release", R1 and R2. Then put the new `TaskDeck.exe` where
    the old one was, the old one being in step 4's zip:

```powershell
$LEGACY = "C:\Tools\TaskDeck"
Copy-Item "$env:USERPROFILE\Downloads\TaskDeck.exe" "$LEGACY\TaskDeck.exe" -Force
& "$LEGACY\TaskDeck.exe" --data-folder | Out-String
```

    You should see `root: ` LEGACY and `data folder: ` LEGACY`\taskdeck_data`. **Stop** if it names
    another folder (put the old `TaskDeck.exe` back from the zip). **Do not start it yet.**

18. **The phone.** `install-android.md`, "A release", R1 and R2, then steps 11 to 13. If you kept
    the rehearsal's APK key, `apk-sign.sh` signs with it. If the phone still has an app
    `TaskDeck` of another key, uninstall it first (it holds no real data).

## F. The board, made on the PC from its legacy folder

19. **The dry run.** On the PC, check the old folder imports cleanly (it changes nothing):

```powershell
& "$LEGACY\TaskDeck.exe" --import-check "$LEGACY\taskdeck_data" | Out-String
& "$LEGACY\TaskDeck.exe" --import-check "$LEGACY\taskdeck_data" | Out-String
```

    You should see, twice, `import check passed`, the counts of your tasks, events and notes, and the
    same `genesis sha256:` line both times. Write the counts on paper. **Stop** at anything else
    (an error, `warnings:` other than `none`, two different hashes).

20. **Start the new app on the PC** (double-click `TaskDeck.exe` in LEGACY; SmartScreen as in
    `install-windows.md` step 6). You should see your real board. **Settings**, section **SYNC**:
    `Now: the board is on this computer only`.

21. **Fill in Create board:** **Relay** the address from paper (step 15), **Create secret** from
    paper, **This device** `PC`. The button reads **Create board from this folder**; leave "start
    empty instead" unticked. Click it; to `Create a board from this folder on this relay? Its files
    are then moved aside, untouched.` click **Yes**, and confirm with Windows Hello or your PIN (check
    the words).

22. **The recovery sheet** appears: `Recovery sheet`, `The new board starts with this folder's
    board:` and counts (they must equal step 19's: **Stop** if not), and the groups. Never take a
    screenshot. Click **Print…** and print **two** copies. Each shows the groups, `Relay address:`,
    `Recovery key:`, `Release key:` (it must be RELEASE KEY: **Stop** if it says `none`) and `Date:`.
    Never save the sheet as a file.

23. **Retype the first copy.** In the box under "Type the sheet's groups back to check you have
    them:" type every group **from copy 1**, click **Check**: `The sheet matches.` Then click
    **Create the board**: `Creating the board on the relay…`, then `Now:` `in sync`, `PC` marked
    `this device`, `current`, and `● synced` in the top bar. **Stop** at an error: write it word for
    word (without the relay's address). The old files are now in
    LEGACY`\taskdeck_data\pre-sync-<date>-<time>\`, untouched: that is part K's way back.

24. **Close the create secret at once** (`deploy-relay.md` step 16, on the Mac), and shred its paper.

25. **Retype the second copy**, on the Mac, offline, with the release's recovery tool. The groups
    appear on the screen as you type (an open question for the owner, Q1), so clear the terminal and
    close the window afterwards:

```sh
cd ~/Downloads/taskdeck-v1.0.0
chmod +x taskdeck-recover-macos-arm64
./taskdeck-recover-macos-arm64 check-sheet --address 'RELAY ADDRESS'
```

    with copy 2's `Relay address:` in place of `RELAY ADDRESS` (the tool refuses to start without it:
    `recovery/usage: --address is required`). Type the groups **from copy 2**, then Enter, as the
    tool's prompt says. You should see `The sheet reads back: its check characters match.`, then
    `recovery key fingerprint:`, `relay:` and `board id:`; the fingerprint equal to copy 2's
    `Recovery key:`.
    **Stop** and ask if it refuses the groups or the fingerprint differs. Then:

```sh
clear && printf '\033[3J'
```

    and close the Terminal window (**Terminal**, **Quit Terminal**).

26. **Store the copies apart**, each with the relay address: one at home, one elsewhere (SYNC.md
    §5.5). Write the date in your renewal register.

## G. Pair the Mac and the phone

27. **The Mac.** Start `TaskDeck` from `~/Applications` (the first time, **Open Anyway** as in
    `install-macos.md` step 9). Its SYNC section says `Now: the board is on this computer only`.
    Pair it as `rehearsal.md` steps 20 to 23 with the PC and the Mac swapped: the PC shows the
    code (**Pair a device** on the PC), the Mac joins with **This device** `Mac`. You should see on the Mac `Joined. This
    folder's own files were set aside in local-<date>-<time>.` (its old board, kept in its data
    folder), and your real board.

28. **The phone.** As `rehearsal.md` steps 24 to 26, the code from the PC, **This phone's name**
    `Phone`. You should see `Paired.` and your board on the phone.

29. **Compare.** On the PC, the Mac and the phone, the same tasks; on the desktops the SYNC section
    lists `PC`, `Mac` and `Phone`, `current`. Spot-check three items you know.

## H. Backups

Backups are written by the desktops (device.md §15), sealed to the recovery key: a cloud folder is
fine for them.

30. **The PC.** **Settings**, **SYNC**, the backup destinations (check the words): **Add a folder**
    (check the words) and pick a folder on a second disk or a synced folder (OneDrive); add a second
    one, a USB stick (check the words). Click **Back up now** (check the words). Each destination
    should then show a last good time of now (check the words), and its files `TaskDeck-<date>-<seq>-<tag>.tdbk`
    in the folder. **Stop** if a destination shows an error.

31. **The Mac.** The Mac did not create the board, so it first pins the recovery key: in the SYNC
    section, the recovery fingerprint field (check the words), type the `Recovery key:` line from a
    sheet copy, and confirm. **Stop** at `fingerprint_mismatch` (check the words). Then add a
    destination (a folder on the Mac, or iCloud Drive) and click **Back up now** as on the PC.

## I. A restore drill

32. **Restore into a scratch folder, on the Mac.** Copy the newest `TaskDeck-...tdbk` of the PC's
    first destination into `~/taskdeck-drill/` (a new, empty folder), then:

```sh
cd ~/Downloads/taskdeck-v1.0.0
./taskdeck-recover-macos-arm64 verify --address 'RELAY ADDRESS' ~/taskdeck-drill/TaskDeck-*.tdbk
./taskdeck-recover-macos-arm64 restore --address 'RELAY ADDRESS' --out ~/taskdeck-drill/restored --start ~/taskdeck-drill/TaskDeck-*.tdbk
```

    with the sheet's `Relay address:` in place of `RELAY ADDRESS`, both times. `verify` and `restore`
    each read the groups as `check-sheet` did (type them from a copy; the screen shows them). You
    should see `verify` print the file's name and `verified:`, and `restore` print `restored to seq`
    with a state hash. Then check what it wrote (if it made
    a `taskdeck_data` folder inside `restored`, give that one):

```sh
"$HOME/Applications/TaskDeck.app/Contents/MacOS/TaskDeck" --import-check ~/taskdeck-drill/restored
```

    You should see `import check passed` and counts equal to the board's now. **Stop** if not.

33. **Delete the drill**: it holds your board in plain files. Then clear the terminal as in step 25.

```sh
rm -rf ~/taskdeck-drill
```

## J. After

34. Keep LEGACY`\taskdeck_data\pre-sync-<date>-<time>\` and the zips of steps 4 and 5 for at least 30
    days (SYNC.md §9 step 7). Never start the old app on those folders while the new one is in use.

## K. The way back

If the new system must be left. Before step 20 the old folder is unchanged: do step 37 with LEGACY
in place of `C:\TaskDeckBack` and stop there.

35. **Stop the new app** on the PC, the Mac and the phone (quit it; on the phone close it and leave
    it closed). From now on edit nowhere until step 37 is done.

36. **The board as today's files.** On the PC, in the new app's **Settings**, **SYNC**, **Export
    legacy**: **Folder** `C:\TaskDeckBack\taskdeck_data` (a new folder), click **Export**. Then quit
    it. (Without the new app: take LEGACY`\taskdeck_data\pre-sync-<date>-<time>\`, the board as it
    was at step 23, and copy its files into `C:\TaskDeckBack\taskdeck_data` instead.)

37. **The old app on it.** Copy the old `TaskDeck.exe` from step 4's zip into `C:\TaskDeckBack\`,
    with step 4's stamp in place of `STAMP`:

```powershell
Expand-Archive "D:\taskdeck-before-cutover-STAMP.zip" -DestinationPath C:\TaskDeckOld
Copy-Item C:\TaskDeckOld\TaskDeck.exe C:\TaskDeckBack\TaskDeck.exe
Get-ChildItem C:\TaskDeckBack
```

    You should see `TaskDeck.exe` and `taskdeck_data`. Start it by double-clicking
    `C:\TaskDeckBack\TaskDeck.exe` (the old app keeps its data beside it). You should see your board
    as exported. Never give the old build `--data-folder`: it does not know it.

38. **The Mac's old app**, if you want it back: quit the new `TaskDeck.app` and move it to the
    Trash, move the old `TaskDeck.app` back from `~/TaskDeck-before-cutover`, and put step 5's
    folder back (the new app's folder is kept aside as `TaskDeck-new`), with step 5's stamp:

```sh
mv "$HOME/Library/Application Support/TaskDeck" "$HOME/Library/Application Support/TaskDeck-new"
ditto -x -k ~/TaskDeck-before-cutover/mac-data-STAMP.zip "$HOME/Library/Application Support"
```

    The old app then shows the Mac's board as it was at step 5; the PC's exported board is the
    current one. The relay can stay or go (`deploy-relay.md` section G).

## What only your machines can do

Every step above runs on your PC, your Mac and your phone, with your accounts: deploying the relay,
your release key and its tag, installing and signing, the sheet and the pairing. What needs none
of them was run literally in a container on 2026-11-30 (`docs/sync/status/hardening.md`, "The
cutover runbook's container steps"): `deploy-relay.md` steps 4 and 6 to 9 (`deploy.sh --dry-run`
ended with `--dry-run: exiting now.` and its three files), step 19's `--import-check` twice on a
copy of a made-up folder (the same `genesis sha256:` both times, the folder unchanged), step 14's
tag check (`install-macos.md` R1, by `scripts/tests/test-release-verify-tag.sh` with a throwaway
key), and the recovery tool's commands, which found that steps 25 and 32 lacked `--address` (fixed
here). `apk-sign.sh` with a throwaway key runs in the release workflow's dry run, after it builds
the APK; `gh attestation verify` needs a release that was attested, so its first run is yours, in
step 14.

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
   (SYNC_PLAN.md §6.12 item 4). Write the commit on paper. Nothing below runs before that. The
   commit must contain the hardening pull request #99 (`README.md` says why): step 23's way on
   after a halfway create and `lost-device.md` section G are not in an earlier build. Step 6
   checks it.

2. **Drain the old app.** If the phone page of the old app is in use, keep it open until it shows
   nothing waiting; on any client desktop, wait for `↑ 0` (SYNC.md §9 step 1). Then quit the old
   TaskDeck on the PC and the Mac, and any `taskdeck-server`.

3. **Find the PC's old folder.** On the PC, find the old `TaskDeck.exe` (right-click its shortcut,
   **Open file location** (check the words)). If that folder holds a folder `taskdeck_data`, that is
   the PC's old folder; write its path on paper as **LEGACY** (for example `C:\Tools\TaskDeck`). If
   it holds no `taskdeck_data`, the old app keeps its data in `%APPDATA%\TaskDeck\taskdeck_data`:
   **Stop** and ask (this runbook covers the folder beside the `.exe`, the old README's portable
   install). Then check that LEGACY is **not in a synced folder**, in PowerShell, with LEGACY from
   paper in place of `C:\Tools\TaskDeck`:

```powershell
$LEGACY = "C:\Tools\TaskDeck"
(Resolve-Path $LEGACY).Path
"OneDrive: [$env:OneDrive] [$env:OneDriveConsumer] [$env:OneDriveCommercial]"
```

   **Stop** if the path printed first starts with one of the folders printed in the second line, or
   has a folder named `OneDrive` (also `OneDrive - <name>`), `Dropbox` (also `Dropbox (<name>)`),
   `iCloud Drive`, `iCloudDrive`, `Mobile Documents`, `CloudStorage`, `Google Drive`,
   `GoogleDrive`, `My Drive`, `Box`, `Box Sync`, `Sync`, `pCloud Drive`, `Nextcloud`, `ownCloud`,
   `MEGA`, `MEGAsync`, `SynologyDrive` or `Tresorit` (Windows 11 often backs up your Desktop and
   Documents to OneDrive).
   The app refuses to make a board in such a folder: right after you click **Create board from this
   folder** in step 21, before any recovery sheet is printed and before anything is made, it says
   `The board was not created` with `device/cloud_folder` (step 23 says what to do). The way out: do
   step 4's backup first, then copy the whole folder out of the synced one (`Copy-Item -Recurse
   $LEGACY C:\Tools\TaskDeck`), write that new folder as LEGACY from now on, and run this check again. The old
   folder stays where it is, untouched, as one more copy.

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

6. **The tools, on the Mac.** First sign `gh` in to GitHub (gh comes from `cli.github.com`). The
   repository is public, so cloning needs no sign-in, but the pushes of steps 9 and 12 and the
   downloads of step 14 do (GitHub takes no account password for them):

```sh
gh --version
gh auth login --hostname github.com --git-protocol https --web
gh auth status
```

   A browser opens: sign in as `TT-SAL` and allow it; if it asks `Authenticate Git with your GitHub
   credentials?` answer **Yes**. Never paste a token anywhere. You should see `Logged in to
   github.com account TT-SAL`. **Stop** if not. (If a later `git push` still asks for a password,
   run `gh auth setup-git` and try again.) Then the repository at the release candidate, with the
   commit from step 1 in place of `COMMIT`, and the identity git puts on your commit and your tag:

```sh
git clone https://github.com/TT-SAL/taskdeck.git ~/taskdeck
cd ~/taskdeck
git checkout --detach COMMIT
git config user.name TT-SAL
git config user.email ID+TT-SAL@users.noreply.github.com
git config user.useConfigOnly true
git config user.email
git merge-base --is-ancestor b21778e COMMIT && echo "has #99"
```

   with your numeric GitHub id in place of `ID`: it is the address GitHub shows under **Settings**,
   **Emails** (with "Keep my email addresses private" on). The `git config user.email` line must print that address:
   the commit of step 9 and the tag of step 11 go into a public repository with it, and
   `user.useConfigOnly` makes git refuse to guess a name or an address from this Mac's login and
   hostname. The configuration is local to this folder. The last command must print `has #99`:
   **Stop** if it prints nothing, the commit is older than #99 (go back to step 1). Then the tools:

```sh
node --version
java -version
ssh -V
gh attestation verify --help | grep -e --source-digest
```

   You should see `v22.12` or a later `v22.` (the same as `deploy-relay.md` step 4: another major version does not do), a Java 17 or later, `OpenSSH_` and a version number of 8.2 or
   later (macOS has 9), and one line with `--source-digest` (if that line is empty, update gh).
   **Stop** at "command not found" (Java from a JDK of your choice). Then the pinned wrangler:
   `deploy-relay.md` steps 5 to 9 (in `~/taskdeck`), and the APK tools: `install-android.md` steps 2
   and 3. Keep the rehearsal's "TaskDeck Local" identity and APK release key if you kept them:
   `bash scripts/release/mac-sign.sh status` and `bash scripts/release/apk-sign.sh status` show them.
   If `apk-sign.sh status` prints `keystore: none at`, you have no APK key: do `install-android.md`
   steps 4 to 6 now, from `~/taskdeck`, before step 7 (it makes the key and its encrypted backup).

   Two things for the whole cutover. Disk encryption is your choice; TaskDeck does not need it. From
   step 23 on, TaskDeck keeps the board sealed on every device, its key held by the Keychain (Mac),
   DPAPI (PC) or the Keystore (phone) (SYNC.md §5.6). Until then, and in the copies step 34 keeps for
   30 days, the board is in plain files on the PC, and the Mac holds your release and APK keys behind
   their passphrases. **FileVault** on the Mac (**System Settings**, **Privacy & Security**,
   **FileVault**, On) and **Device encryption** or **BitLocker** on the PC (**Settings**, **Privacy &
   security**, **Device encryption**, On, with its recovery key kept on paper) protect those too, so
   turn them on where you can; a PC on Windows Home may have neither.
   And your accounts need a way back: GitHub's two-factor sign-in with its
   recovery codes, and the second passkey or backup codes of `deploy-relay.md` step 2, all kept on
   paper with the sheets.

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
   APK key's backup (`install-android.md` step 5).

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

   Open the pull request on GitHub, wait for green, merge it. **Stop** if a check fails. (The
   script tests pass with the file empty and with this one key in it.)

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
    (required approvals 0), and **Require status checks to pass** with the one check `gate`
    (source: GitHub Actions; **Require branches to be up to date** left off; check the words), with
    no bypass. A pull request then merges only when CI's `gate` is green. Save. Leave **Require review from Code Owners** off: the
    agents open their pull requests under your account, and GitHub never lets an author approve their
    own pull request, so it would hold every one of them. What keeps the agents from merging a change
    to CI on their own is `CLAUDE.md`: a change to `.github/` or `scripts/ci/` (the paths
    `.github/CODEOWNERS` gives you) merges only when you say so.

## C. The tag and the release

11. **Review and sign.** Review what goes into the release (SYNC.md §8). The first time, read
    everything the `release` workflow runs: `.github/workflows/release.yml`, `scripts/release/`,
    `scripts/ci/` (`toolchain.sh`, `rust-dist-pins.txt`), `scripts/mac-bundle.sh`, `android/ci.sh`,
    `scripts/dev-setup.sh`, `scripts/wrangler/package-lock.json`, `relay/deploy.sh`, the `build.rs`
    files and `Cargo.lock`. The rehearsal's step 7 read the scripts that receive your keys at its
    commit, so for those read only `git diff REHEARSAL_COMMIT..COMMIT -- scripts/release relay
    scripts/wrangler` (the commit you wrote on paper there). For every later release read
    `git diff <last signed tag>..COMMIT`, starting with `Cargo.lock`, the `build.rs` files and
    `.github`. Then sign the tag on the release candidate's commit, `v2.0.0` for this one (`TaskDeck
    v1.0.0`, tag `1.0.0-release`, was the release of 14 January 2026). It asks
    for the key's passphrase:

```sh
cd ~/taskdeck
git fetch origin
git checkout --detach COMMIT
git -c gpg.format=ssh -c user.signingkey="$HOME/.taskdeck-signing/taskdeck-release-tag" tag -s v2.0.0 -m "TaskDeck v2.0.0"
bash scripts/release/release-mode.sh verify-tag v2.0.0 origin/day-planner
git cat-file -p v2.0.0 | sed -n 1,5p
```

   You should see `Good "git" signature for taskdeck-release with ED25519 key` and RELEASE KEY, then
   `release-mode: the tag v2.0.0 is signed by the release key`, `tag=`, `commit=` (your commit) and
   `release_fp=` RELEASE KEY. **Stop** at `release-mode: STOP` (step 9's pull request must be merged
   first; the `git fetch origin` above brings it in). The last command shows the tag itself: its
   `tagger` line must hold `TT-SAL` and your noreply address of step 6, and nothing of this Mac's
   login name or hostname. **Stop** if it does, before the next step: the tag is not pushed yet, so
   `git tag -d v2.0.0`, fix step 6's `git config` lines and sign again. After step 12 it cannot be
   changed.

12. **Push the tag:**

```sh
git push origin v2.0.0
```

13. **Read the run.** On GitHub, **Actions**, workflow **release**, the run for `v2.0.0`. You should
    see every job green: `Release or rehearsal`, the Windows, macOS, APK, relay and Linux recovery
    tool builds, `Scan, controls, and the owner's artifacts`, and `Attest and publish`. Its summary
    starts `Release v2.0.0` and names RELEASE KEY. On **Releases** you should see `TaskDeck v2.0.0`
    with ten files (`TaskDeck.exe`, `TaskDeck-macos.zip`, `TaskDeck-unsigned.apk`, three
    `taskdeck-recover-...`, three `taskdeck-relay-...`, `SHA256SUMS`), and GitHub's own two `Source
    code` entries, which you do not use. **Stop** if a job is red: nothing was published, and the old
    app is untouched. If it is red because a runner was cancelled, lost the network or got a `429`,
    click **Re-run failed jobs** on that run, within a day (its intermediate files are kept a day),
    and read it again. If a build or check step itself failed, never delete, move or push `v2.0.0`
    again (the ruleset forbids it): the fix goes through a pull request, and the release is then
    `v1.0.1`, signed on the new commit (steps 11 to 14).

14. **Verify it**, on the Mac: `install-macos.md`, "A release: verify every file first", R1 to R4,
    with `v2.0.0` in place of `vX.Y.Z`, in one Terminal window. **Stop** at any `STOP`.

## D. The real relay, deployed once

15. Do `deploy-relay.md` sections C to E (steps 10 to 15) from `~/taskdeck` at the tag (step 14's
    R1 checked it out; its step 5 is `cd ~/taskdeck` here; in a new window do its steps 5 and 7 first, and `echo "$WRANGLER"` must print
    a path), with a **new** random name (never the test relay's). **Keep this Terminal window
    open until step 24**; do the other steps in a second window. Write the address and the Worker's
    name on paper and keep that paper with the sheets (part F). Write the create secret on paper:
    the first deploy opens it, and it stays open, with that paper its only copy, until step 24 closes
    it as soon as the board exists.

## E. Install the release

16. **The Mac.** `install-macos.md`, "A release", R5 and R6 (in `~/taskdeck` at the tag, with the
    zip `~/Downloads/taskdeck-v2.0.0/TaskDeck-macos.zip` and its SHA-256 from `grep
    TaskDeck-macos.zip ~/Downloads/taskdeck-v2.0.0/SHA256SUMS`); not its steps 7 to 9, which are the
    rehearsal's. If you kept the rehearsal's "TaskDeck Local", it signs with it (no `identity`
    again); else do its step 2 once, in `~/taskdeck`. You should see `bundle TaskDeck.app,
    app.taskdeck.desktop, arm64`, `installed` and the last line `mac-sign: its data folder:
    .../Library/Application Support/TaskDeck`, and R6's `root:` the same. **Stop** at any other
    folder. **Do not start it yet.**

17. **The PC.** `install-windows.md`, "A release", R1 and R2. Then put the new `TaskDeck.exe` where
    the old one was, the old one being in step 4's zip, with your LEGACY from paper in place of
    `C:\Tools\TaskDeck`:

```powershell
$LEGACY = "C:\Tools\TaskDeck"
Copy-Item "$env:USERPROFILE\Downloads\TaskDeck.exe" "$LEGACY\TaskDeck.exe" -Force
& "$LEGACY\TaskDeck.exe" --data-folder | Out-String
```

    You should see `root: ` LEGACY and `data folder: ` LEGACY`\taskdeck_data`. **Stop** if it names
    another folder (put the old `TaskDeck.exe` back from the zip). **Do not start it yet.**

18. **The phone.** `install-android.md`, "A release", R1 and R2 (both go to `~/taskdeck` by
    themselves; put `v2.0.0` in place of `vX.Y.Z` in both), then steps 11 to 13. If you kept the
    rehearsal's APK key, `apk-sign.sh` signs with it; if `sign` stops with `no keystore at`, you have
    none: do `install-android.md` steps 4 to 6 first. If the phone still has an app `TaskDeck` of
    another key, uninstall it first (it holds no real data).

## F. The board, made on the PC from its legacy folder

19. **The dry run.** On the PC, check the old folder imports cleanly (it changes nothing):

```powershell
& "$LEGACY\TaskDeck.exe" --import-check "$LEGACY\taskdeck_data" | Out-String
& "$LEGACY\TaskDeck.exe" --import-check "$LEGACY\taskdeck_data" | Out-String
```

    (A new PowerShell window forgets `$LEGACY`: set it again first, from paper, as in step 17.) You
    should see, twice, `import check passed`, the lines `items:` (tasks, events, routines), `archive
    rows:` and `subscriptions:`, and the same `genesis sha256:` line both times. Write those three
    lines' counts on paper. **Stop** at anything else (an error, `warnings:` other than `none`, two
    different hashes).

20. **Start the new app on the PC** (double-click `TaskDeck.exe` in LEGACY; SmartScreen as in
    `install-windows.md` step 6). You should see your real board. **Settings**, section **SYNC**:
    `Now: the board is on this computer only`.

21. **Fill in Create board:** **Relay** the address from paper (step 15), **Create secret** from
    paper, **This device**: it opens filled with `Desktop`; select it and type `PC`, so that it holds
    only that. The create secret field shows only dots: as you type, read the paper's first eight and
    last eight characters aloud against what your fingers type; do not expect to see them on the
    screen. A wrong secret is refused before the sheet (`relay/unauthorized`, or `device/create_secret`
    when it is not exactly 64 characters of 0 to 9 and a to f) and nothing is made: type it again. The button reads **Create board from this folder**; leave
    "start empty instead" unticked. Click it. On the PC nothing is asked on the screen: Windows asks
    at once for Windows Hello or your PIN (`TaskDeck: create a board`). If it says to set up Windows
    Hello, set up a PIN in Windows **Settings** and click again. If **SYNC** shows **Unfinished
    board** in place of Create board, an earlier try stopped halfway: do the end of step 23
    (**Finish creating** or **Abandon**), not this step. After an **Abandon**, **Relay** and **This
    device** may still hold what you typed before: compare them with the paper and with `PC`, and
    correct them; do not type the address into a filled field.

22. **The recovery sheet** appears: `Recovery sheet`, `The new board starts with this folder's
    board:` and five counts (tasks, events, routines, archive rows, subscriptions: they must equal
    step 19's: **Stop** if not), and the groups. Never take a
    screenshot. Click **Print…** and print **two** copies. Each shows the groups, `Relay address:`,
    `Recovery key:`, `Release key:` (it must be RELEASE KEY: **Stop** if it says `none`) and `Date:`.
    Never save the sheet as a file.

23. **Retype the first copy.** In the box under "Type the sheet's groups back to check you have
    them:" type every group **from copy 1**, click **Check**: `The sheet matches.` Then click
    **Create the board**: `Creating the board on the relay…`, then a message `The board was created at`
    and the board's address, `This computer now syncs it.` (click **OK**), `Now:` `in sync`, `PC` marked
    `this device`, `current`, and `● synced` in the top bar. A row **Local board** says `This folder's
    own files were moved aside, untouched, into` LEGACY`\taskdeck_data\pre-sync-<date>-<time>;
    an old TaskDeck can open that folder.`: write that exact folder name on paper (part K needs it),
    then click **Got it** (check the words). The old files are there, untouched: that is part K's way
    back.

    If a message `The board was not created` comes **before** the sheet (right after you clicked
    Create), nothing was made: check the relay address and the create secret you typed, and try
    again (if the message is `device/cloud_folder`, LEGACY is in a synced folder: go back to step 3's
    check and its way out). If it comes **after** **Create the board**, do **not** click Create
    again (TaskDeck no longer offers it: the half-made board waits on this computer). Write the
    message word for word (without the relay's address). Your old files were not moved (they are
    set aside only once the board is made), and nothing is lost; the board cannot be edited until
    you finish or abandon it. **SYNC** now shows a row **Unfinished board**, a **Create secret**
    field and two buttons, **Finish creating** and **Abandon** (also after a restart of TaskDeck,
    which then says at start `A board created here earlier was never finished.`):

    1. **Finish creating**, with the sheets you have. Type the create secret from paper again (the
       field shows only dots: as you type, read the paper's first eight and last eight characters
       aloud against what your fingers type), click **Finish creating**, then Windows Hello or your PIN (`TaskDeck: finish creating the board`). You should see `The board
       was created at` and the address, `This computer now syncs it.`: go on with this step's
       lines above (`Now:` `in sync`, the **Local board** row and its folder name). If it says `The
       board was not created` again, the **Create secret** field is empty: if the message names
       `relay/unauthorized`, the secret you typed does not match the paper; otherwise check the
       PC's network and run `deploy-relay.md` step 15's `curl` again in step 15's Terminal window
       on the Mac (`{"error":"relay/not_found"}` is right). Then type the create secret again and
       try once more.
    2. **Abandon**, if it still fails or you want to start over: click **Abandon**, then Windows
       Hello or your PIN (`TaskDeck: abandon the unfinished board`). You should see `The unfinished
       board was abandoned.` Shred both copies of this sheet: they belong to no board. LEGACY's own
       files are as they were, and the create secret is still open: start again at step 21 (step
       22 prints a new sheet).

    **Stop** if neither works (`The unfinished board was not abandoned`, or **Unfinished board**
    still shows): take the way back. First quit TaskDeck on the PC (step 35, the PC only) and wait
    until its window is gone: Windows cannot replace a `TaskDeck.exe` that is running. Then part K
    step 37 with LEGACY (the old `TaskDeck.exe` from step 4's zip back into LEGACY, started on the
    files as they are), and ask before anything else. To
    try again later you need a clean folder (expand step 4's zip into a new empty one and make that
    LEGACY) and a **new** Worker: step 15 again, and delete the failed one (`deploy-relay.md` step
    17).

24. **Close the create secret at once**: `deploy-relay.md` step 16, on the Mac, in the Terminal
    window of step 15 (in a new window, use the lines `deploy-relay.md` step 16 gives for one, with
    the Worker's name from paper, in `~/taskdeck`). Answer `y` when wrangler asks. You should see
    `Success! Deleted secret CREATE_SECRET` and `The create secret is deleted`, or, on a rerun after
    an earlier try already deleted it, `has no create secret: nothing to delete`: **Stop** and do
    not shred anything if none of these is there. Then log wrangler out (`"$WRANGLER" logout`, the command of
    `deploy-relay.md` step 19), so no Cloudflare login stays on the Mac; log in again (its step 10)
    only for a later `--open`, `--close` or Worker deletion. Then shred the create secret's paper.

25. **Retype the second copy**, on the Mac, offline, with the release's recovery tool. The groups
    appear on the screen as you type (the tool does not hide them), so clear the terminal and close
    the window afterwards. The relay address is read by a prompt, not typed into the command,
    so that it does not stay in the shell's history file:

```sh
cd ~/Downloads/taskdeck-v2.0.0
chmod +x taskdeck-recover-macos-arm64
read -rs "ADDR?Relay address (copy 2): "; echo
./taskdeck-recover-macos-arm64 check-sheet --address "$ADDR"
```

    Paste copy 2's `Relay address:` at the prompt (nothing shows while you paste) and press Enter. If
    the tool says `relay/address: the relay address does not parse`, the prompt got nothing or a typo:
    run the `read` line again (and then the line that failed). Type the
    groups **from copy 2**, then Enter, as the tool's prompt says. You should see `The sheet reads back: its check characters match.`, then
    `recovery key fingerprint:`, `relay:` and `board id:`; the fingerprint equal to copy 2's
    `Recovery key:`.
    **Stop** and ask if it refuses the groups or the fingerprint differs. Then:

```sh
unset ADDR; clear && printf '\033[3J'
```

    and close the Terminal window (**Terminal**, **Quit Terminal**).

26. **Store the copies apart**, each with the relay address: one at home, one elsewhere (SYNC.md
    §5.5). Write the date in your renewal register (step 34).

## G. Pair the Mac and the phone

27. **The Mac.** Start `TaskDeck` from `~/Applications` (the first time, **Open Anyway** as in
    `install-macos.md` step 9, for `TaskDeck` instead of `TaskDeck Rehearsal`). Its SYNC section says
    `Now: the board is on this computer only`.
    Pair it as `rehearsal.md` steps 20 to 23 with the PC and the Mac swapped: the PC shows the
    code (**Pair a device** on the PC), the Mac joins. **This device** is in the rows under
    **Create a board**, above **Join a board** (Join uses it too): it opens filled with `Desktop`;
    select it and type `Mac`. You should see your real board on the Mac, and in SYNC `Now:` `in sync`,
    the device list with `Mac` marked `this device`, and under **Pair a device** the note `The last
    pairing finished.` (it never says `Joined.` after a fresh join). If the Mac's old folder held
    tasks, also a row **Local board**: `This folder's own files were moved aside, untouched, into
    <data folder>/local-<date>-<time>; an old TaskDeck can open that folder.` (its old board, kept
    in `~/Library/Application Support/TaskDeck/taskdeck_data`); click **Got it** (check the words).

28. **The phone.** As `rehearsal.md` steps 24 to 26, the code from the PC, **This phone's name**
    (it opens filled with the phone's model: clear it and type `Phone`). You should see `Paired.`
    and your board on the phone.

29. **Compare.** On the PC, the Mac and the phone, the same tasks; on the desktops the SYNC section
    lists `PC`, `Mac` and `Phone`, `current`. Spot-check three items you know.

## H. Backups

Backups are written by the desktops (device.md §15), sealed to the recovery key: a cloud folder is
fine for them.

30. **The PC.** Plug the USB stick in first (formatted **exFAT**, which both the PC and the Mac
    read and write; a stick formatted NTFS is read-only on the Mac). **Settings**, **SYNC**, the
    **Backups** rows. The app has no folder dialog: you type the full path of a folder that
    **already exists**, that you can write to and that is outside TaskDeck's data folder (at most
    four folders in all). In the row **Add a folder** (hint `full path: OneDrive, iCloud Drive, a
    second disk`) type the path of a folder on a second disk or in OneDrive, leave `removable drive`
    unticked, and click **Add**; confirm with Windows Hello or your PIN each time (`TaskDeck: change
    where backups are written`). If it says
    `Not added: type the full path of an existing folder ...`, look for a typo or a folder that does
    not exist yet, make it, and add again. After a minute or two click **Back up now**. The row
    **Backup folders** should then say `<name> (folder, <path>): 1 files, 0.x MB; last written just
    now`, and the folder holds `TaskDeck-<date>-<seq>-<tag>.tdbk`. Then add the stick the same way,
    with `removable drive` **ticked**: it is given a copy of that file at once (`<name> (removable
    drive, <path>): 1 files, ...; last written just now`). A second ordinary folder added after
    the first backup says `nothing written yet` until the nightly file after 03:00 the next day: that
    is not an error. **Stop** if a line says `the last attempt failed (...)`. Keep the stick in for
    step 32 and part J; after part J it lives unplugged, away from the computers.

31. **The Mac.** The Mac did not create the board, so it first pins the recovery key. In the **Backups**
    rows it says `Confirm the recovery key from the printed sheet to start backups here.` and a row
    **Recovery key** shows `Compare with the fingerprint on the printed recovery sheet:`. In the
    field (hint `type it from the sheet`) type what follows `Recovery key:` on a sheet copy (not
    the label), and click **Confirm**; approve with Touch ID or your password. Do **not** click `It
    matches the sheet`: it copies the screen's own value and checks nothing against the paper.
    **Stop** at `That is not this board's recovery key fingerprint: compare it with the printed
    recovery sheet again` if typing it again from the sheet does not help. Then add a
    destination the same way as on the PC, with the full path (it starts with `/Users/YOU`; a path
    starting with `~` is refused; iCloud Drive's is `/Users/YOU/Library/Mobile Documents/com~apple~CloudDocs/` and a
    folder you made in it), and click **Back up now**.

## I. A restore drill

32. **Restore into a scratch folder, on the Mac.** Bring one backup file to the Mac on the USB stick
    of step 30 (or from the OneDrive folder). Make `~/taskdeck-drill/` (a new, empty folder) and copy
    **exactly one** file into it: the newest `TaskDeck-<YYYYMMDD>-<seq>-<tag>.tdbk` whose name has no
    `-seg-` (a `-seg-` file is a segment and cannot be the start; and a second file there would be
    read as a segment by the `*` below):

```sh
mkdir ~/taskdeck-drill
```

    Copy the file in, then check that `ls ~/taskdeck-drill` shows exactly one `.tdbk` file, and run:

```sh
cd ~/Downloads/taskdeck-v2.0.0
read -rs "ADDR?Relay address (the sheet's): "; echo
./taskdeck-recover-macos-arm64 verify --address "$ADDR" ~/taskdeck-drill/TaskDeck-*.tdbk
./taskdeck-recover-macos-arm64 restore --address "$ADDR" --out ~/taskdeck-drill/restored --start ~/taskdeck-drill/TaskDeck-*.tdbk
unset ADDR
```

    Paste the sheet's `Relay address:` at the prompt (if a command says `relay/address: the relay
    address does not parse`, the prompt got nothing or a typo: run the `read` line again, then the `verify` and `restore` lines). `verify`
    and `restore` each read the
    groups as `check-sheet` did (type them from a copy; the screen shows them). You
    should see `verify` print the file's name and `verified:`, and `restore` print `restored to seq`
    with a state hash. Then check what it wrote (if it made
    a `taskdeck_data` folder inside `restored`, give that one):

```sh
"$HOME/Applications/TaskDeck.app/Contents/MacOS/TaskDeck" --import-check ~/taskdeck-drill/restored
```

    You should see `import check passed`, `warnings: none`, and the `items:`, `archive rows:` and
    `subscriptions:` lines equal to the counts you wrote at step 19, unless you added, deleted or
    archived something since step 23 or the backup file is older than that: then the difference must
    be exactly that. **Stop** if they differ in any other way. (Do not compare the `genesis sha256:`
    line with step 19's; it does not have to match.)

33. **Delete the drill**: it holds your board in plain files. Then clear the terminal as in step 25.

```sh
rm -rf ~/taskdeck-drill
```

## J. After

34. Keep LEGACY`\taskdeck_data\pre-sync-<date>-<time>\` and the zips of steps 4 and 5 for at least 30
    days (SYNC.md §9 step 7). Never start the old app on those folders while the new one is in use.
    After those 30 days, once you will not take the way back (part K), delete them and empty the
    Recycle Bin: they are the last plain copies of the board on the PC.

    If you used the old app's phone view or its calendar feed (SYNC.md §9 step 5), do this only
    after step 33, since part K starts the old app again: in the old app turn off the phone view and
    the feed; in Google Calendar remove any subscription to the old feed (its address holds the old
    read and write token); remove the old page from the phone's home screen; uninstall Tailscale if
    nothing else uses it. If you ever start the old app again (part K), redo this with a new token.

    **Your renewal register** is a sheet of paper kept with the recovery sheets. Write on it: where
    each key and its backup lives (the release tag key, the APK key and its `.sha256` file, `TaskDeck
    Local`, the encrypted stick); where the sheet copies are; the GitHub and Cloudflare accounts and
    where their recovery codes are; the date of the next restore drill (step 32, every six months)
    and of the next re-home rehearsal (yearly); and, monthly, to look at each backup destination's
    last good time, to give the offline stick its monthly copy (below) and to look for a new release.

    Put the recovery tool on the **offline USB stick** of step 30, beside the backups (never on the
    stick with the encrypted keys, and never with a sheet copy): the three `taskdeck-recover-...`
    files of the release and its `SHA256SUMS`. If every device is ever lost, they are what reads a
    backup (SYNC.md §5.5, `total-loss.md`). Plug the stick into the Mac (a stick formatted exFAT is
    read and written by both the PC and the Mac) and run, with the stick's name in Finder in place of
    `STICK`. **Stop** at any error (`Read-only file system` means the stick is not exFAT):

```sh
TAG=v2.0.0
mkdir "/Volumes/STICK/taskdeck-recover-$TAG"
cp ~/Downloads/taskdeck-$TAG/taskdeck-recover-* ~/Downloads/taskdeck-$TAG/SHA256SUMS "/Volumes/STICK/taskdeck-recover-$TAG/"
cd "/Volumes/STICK/taskdeck-recover-$TAG" && grep ' taskdeck-recover-' SHA256SUMS | shasum -a 256 -c
```

    You should see three lines, each ending in `OK`. **Stop** at `FAILED` or a missing file. Do the
    same at every later release (part L, after step 41, with its tag), and delete the older folder
    only after the new one shows its three `OK`.

    Then eject the stick (Finder, the eject button beside its name) and **keep it away from the
    computers**: in another room or another place, never with a sheet copy and never with the
    encrypted stick, so that what takes the PC and the Mac (a fire, a burglary) does not take it
    too. It is the copy that survives them (SYNC.md §6.6; `total-loss.md` counts on it). **Once a
    month** give it its copy: plug it into the PC while TaskDeck runs and leave it there for 15
    minutes (the backups look every 10 minutes). First, in Explorer, look at the stick's drive
    letter: its row in **Backups** (`removable drive`) names the path you added in step 30, and it
    must start with that same letter. If Windows gave the stick another letter, the PC does not see
    it there and copies nothing, while the row keeps its old time: click **Remove** on that row and
    add the stick again with its new path, `removable drive` ticked (as step 30). After the 15
    minutes the row should say `last written` a few minutes ago, or an earlier time if it already
    had this month's file. **Stop** if it says `the last attempt failed (...)`. Then eject it
    (Explorer, right-click it, **Eject**) and put it back in its place.

    **Plug the stick in before you change any backup folder.** Each time you click **Add** or
    **Remove**, the app checks the list of folders as it would be after the change and refuses the
    change while any folder in it is missing, the unplugged stick's included. You see `Not added: type
    the full path of an existing folder you can write to, outside TaskDeck's data folder (at most 4)`,
    also after a **Remove** of another folder, and nothing changes. So between monthly visits, with the stick away, do not add or
    remove a folder; when you need to (a new OneDrive folder, a second disk that changed), do it
    during the monthly visit, with the stick plugged in at the path of its row. That is also why,
    after a letter change, you click **Remove** on the old row first: while it stays in the list,
    **Add** is refused. If the stick is lost or broken, click **Remove** on its row first (that
    works while every other folder in the list is present); only then change anything else and, at
    last, add a new stick as step 30 says.

    **Dated to-do, January 2027:** Android's developer verification may then refuse a sideloaded
    app of an unregistered developer. Installs by `adb install -r` stay exempt, so keep installing
    and updating the phone with `adb` (`install-android.md` step 11) and test it once more that
    month; or register `app.taskdeck.phone` with the APK key's certificate SHA-256 on Android's free
    limited-distribution account.

## K. The way back

If the new system must be left. Before step 20 the old folder is unchanged: do step 37 with LEGACY
in place of `C:\TaskDeckBack` and stop there. The same holds while step 23 shows **Unfinished
board** (its old files were not moved): click **Abandon** first when you can, then quit TaskDeck on
the PC (step 35, the PC only: the Mac has not started it yet, step 16, and the phone's, opened at
step 18, is not paired and holds nothing of the board) and wait until its window is gone, because step 37 replaces LEGACY's `TaskDeck.exe` and Windows cannot replace one that
is running; then step 37 with LEGACY.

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
    current one. The relay can stay or go (`deploy-relay.md` section G, which needs the login of its step 10 again).

## L. The next release, and a change to the relay

After the cutover every update is a release you sign and verify, never a build of a run.

39. **Review.** `git diff vPREV..COMMIT` (SYNC.md §8), starting with `Cargo.lock`, the `build.rs`
    files, `.github`, `scripts/ci` and `scripts/release`. **Stop** at anything you do not understand.
40. **Sign and read the run**: steps 11 to 14 with the new tag (`v1.0.1`, ...), signed on the new
    commit; never reuse or move a tag.
41. **Update the three devices** from the verified folder: the PC (`install-windows.md`, "A
    release", R3: close TaskDeck first), the Mac (`install-macos.md`, R5 and R6: quit it first) and
    the phone (`install-android.md`, "A release", R1 and R2, then step 11 with `adb install -r`).
    Each keeps its board and its keys. From v2.0.1 on, the Mac's and the phone's part, with R1 to
    R4 before it, is one command on the Mac: `install-macos.md`, "Update", "A release update in
    one command"; then the PC.
42. **Only if `relay/` changed**, redeploy the relay from `~/taskdeck` at the verified tag, with the
    Worker's name and the address from the paper of step 15 (the name is the first part of the
    address's host; never retype it from memory), after `deploy-relay.md` steps 5, 7 and 10:

```sh
bash relay/deploy.sh --name "$NAME" --origin "$ORIGIN"
```

    with `NAME` and `ORIGIN` set from paper as `deploy-relay.md` steps 11 and 12 do (type the name,
    not a new random one). You should see `TOKEN_KEY is already set on` your name `and stays as it
    is`, `Deployed. The relay origin is` your address, and **no** create secret. **Stop** if a create
    secret is printed: the name was wrong and a new Worker was made; delete **that** one (the name
    you just typed, never the real relay's) with `deploy-relay.md` step 17, and start again. Log
    wrangler out afterwards (its step 19).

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

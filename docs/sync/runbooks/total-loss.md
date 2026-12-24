# Every device lost, or the relay gone

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

Use this page when **no device of yours is on the board any more**: a fire, a burglary, the PC and the
Mac both dead and the phone gone too. Use it too when the **relay is gone** (the Cloudflare account is
lost, or the Worker was deleted) and your devices can no longer sync. If even one device is still on
the board, this is the wrong page: use `lost-device.md`.

What you do here (SYNC.md §5.5): get a recovery tool you can trust, check the recovery sheet with it,
read the newest backup, top it up from the old relay if it still answers, deploy a **new relay**, make
the board again from the restored folder (as `cutover.md` part F made it from the legacy folder, with
a **new** recovery sheet), fence the old board, pair new devices and set up backups again. At the
end you know what was lost.

**Stop** here means: stop, do not go on, and write what you saw on paper (never the relay address,
never the sheet's groups). Nothing below deletes a backup file or changes the recovery sheet, so a
Stop loses nothing.

Marked "(check the words)": words of a screen or a message that this page's writer could not read in
the code; if it says something close, go on; if it says something else, Stop.

Time: about half a day, with a new Mac at hand. Have paper, a pen and a printer the Mac can reach.

## A. What you need

1. **Check you have these.**
   - **A recovery sheet**, one of the two copies (`cutover.md` step 26): its groups, its `Relay
     address:`, `Recovery key:` and `Release key:` lines. **Stop** if both copies are gone too: then
     nobody can read the backups, by design (SYNC.md §5.5), and the board is lost. If you changed the
     recovery key (`lost-device.md` section F), only the newest sheet works.
   - **A backup on a medium that survived**: the offline USB stick of `cutover.md` step 30 (the
     **removable drive**, kept away from the computers, `cutover.md` part J), or the second
     destination (the OneDrive or iCloud Drive folder, reached through its website, or the second
     disk). Backup files are named `TaskDeck-<date>-<seq>-<tag>.tdbk`;
     they are sealed to the recovery key and safe to download anywhere. The stick holds only the first
     nightly file of each month (and the segments), and only what was written while it was plugged
     in, so the newest file is usually in the second destination.
   - **The recovery tool**: on that stick, in a folder `taskdeck-recover-vX.Y.Z` (`cutover.md` part J),
     or on the repository's **Releases** page. Part B makes it trustworthy.
   - **A Mac of your own** (Apple silicon), new or repaired. These runbooks deploy a relay and sign
     the Mac's and the phone's apps only on a Mac, so you need one anyway. A new PC and a phone come
     later (part I). A borrowed computer can do parts C and D only; step 6 says what it sees.
   - **The ways back into your accounts**, kept on paper with the sheets: GitHub's recovery codes
     (`cutover.md` step 6) and Cloudflare's second passkey or backup codes (`deploy-relay.md` step 2).
   - If it survived: the **encrypted stick** with the release tag key and the APK key (`cutover.md`
     step 7). Not needed to recover the board; part K says when it matters.

2. **Your accounts first.** The lost Mac held your GitHub and Cloudflare logins. On the new Mac, sign
   in to both with the recovery codes from paper, then do `lost-device.md` section E items 1 and 2
   (sign out every other session, revoke wrangler's and the GitHub CLI's access). If the Cloudflare
   account cannot be recovered, go on: part F makes a new one. Change the passwords and passkeys of
   every account that was open on a lost device.

## B. A recovery tool you can trust

The Mac that held the verified release folder (`~/Downloads/taskdeck-v2.0.0`) and the release key's
trust file (`~/.taskdeck-signing/allowed_signers`) is gone. The anchor you still have is the paper:
the sheet's `Release key:` line is the fingerprint of the key that signs every release tag.

3. **The tools and the repository, on the new Mac**, in Terminal. Do the first block of
   `cutover.md` step 6 (`gh --version`, `gh auth login ...`, `gh auth status`: `Logged in to
   github.com account TT-SAL`). If macOS offers to install the command line developer tools for `git`,
   accept and run the line again. **FileVault** is your choice but worth turning on (**System
   Settings**, **Privacy & Security**, **FileVault**, On; `cutover.md` step 6): until step 19 seals the
   board again, this Mac holds your whole board in plain files, and later your keys. Then clone:

```sh
git clone https://github.com/TT-SAL/taskdeck.git ~/taskdeck
cd ~/taskdeck
```

4. **Make the trust file again, from the repository, and check it against the sheet.** The
   repository's copy of the key could be anyone's; the fingerprint on your paper decides:

```sh
mkdir -p ~/.taskdeck-signing && chmod 700 ~/.taskdeck-signing
git show origin/day-planner:scripts/release/allowed_signers | grep '^taskdeck-release ' >~/.taskdeck-signing/allowed_signers
wc -l <~/.taskdeck-signing/allowed_signers
cut -d' ' -f3,4 ~/.taskdeck-signing/allowed_signers >/tmp/release-pub.txt
ssh-keygen -l -E sha256 -f /tmp/release-pub.txt; rm /tmp/release-pub.txt
```

   You should see `1`, then a line with `256 SHA256:` and 43 letters, digits, `+` or `/`. That
   `SHA256:...` must equal the sheet's `Release key:` exactly. **Stop** if the count is not `1` or the
   fingerprint differs: do not use any file of the repository or its releases, and ask.

5. **Download and verify the release**: `install-macos.md`, "A release: verify every file first", R1
   to R4, with the newest release's tag (the top of the **Releases** page) in place of `vX.Y.Z`, in one
   Terminal window. R1 now checks the tag against the file of step 4. **Stop** at any `STOP` or
   `FAILED`. The files are in `~/Downloads/taskdeck-vX.Y.Z`; this page uses
   `taskdeck-recover-macos-arm64` from there. (The stick's copy is not needed when this works.)

6. **Only if you have no Mac of your own yet: a borrowed computer.** Say it plainly to yourself
   first: the computer you type into sees **everything** this page handles. It sees the sheet's 56
   characters as you type them (the tool shows them on the screen), the relay address, every backup
   file you copy onto it, and, after a restore, **your whole board in plain files**. Anyone who
   copied the sheet and one backup file reads the whole board, and with the same two can also fence
   the old board or reinstate a revoked device on it. So use only a computer of someone you trust
   completely, sign in to **no** account on it (no GitHub, no Cloudflare, no OneDrive or iCloud: use
   the backup files on the stick), and do only parts C and D there, to learn early that the sheet and
   a backup work, with the stick's folder in place of `~/Downloads/taskdeck-vX.Y.Z`. Never parts E
   to I.

   Without your GitHub login R3 and R4 cannot run, so the check is weaker: in the browser, without
   signing in, download `SHA256SUMS` from the **Releases** page of the tag on the stick, then in
   Terminal (a borrowed Mac; with the stick's name in Finder in place of `STICK` and the tag):

```sh
cd /Volumes/STICK/taskdeck-recover-vX.Y.Z
diff SHA256SUMS ~/Downloads/SHA256SUMS && echo "the two lists agree"
grep ' taskdeck-recover-macos-arm64$' SHA256SUMS | shasum -a 256 -c
```

   You should see `the two lists agree` and `taskdeck-recover-macos-arm64: OK`. **Stop** if not.
   This shows only that your stick and GitHub's immutable release agree, not that your signed tag
   built them (R1 and R4 show that, on your own Mac). If macOS refuses to open the tool because it
   cannot check the developer (check the words), run `xattr -d com.apple.quarantine
   taskdeck-recover-macos-arm64` in that folder. This page gives the commands for a Mac only: borrow
   a Mac (Apple silicon), not a PC.

   Afterwards delete everything you put on it (the backup files, `~/taskdeck-restore`), empty the
   Trash, and count the old sheet as **seen**: this page ends with a new board and a new sheet, which
   closes that for everything after; the old backups stay readable with the old sheet.

## C. Check the sheet

7. **Read the sheet back with the tool**, on the Mac, with the tag of step 5 in place of `vX.Y.Z`.
   The relay address is read by a prompt, so it stays out of the shell's history; keep this Terminal
   window open until step 14, which closes it (it holds `ADDR`):

```sh
cd ~/Downloads/taskdeck-vX.Y.Z
chmod +x taskdeck-recover-macos-arm64
read -rs "ADDR?Relay address (the sheet's): "; echo
./taskdeck-recover-macos-arm64 check-sheet --address "$ADDR"
```

   Paste or type the sheet's `Relay address:` at the prompt (nothing shows) and press Enter. The tool
   says `Type the 56 characters of the recovery sheet (spaces allowed), then Enter:`: type the groups
   from your copy. You should see `The sheet reads back: its check characters match.`, `Compare with
   the printed sheet:`, then `recovery key fingerprint:`, `relay:` and `board id:`. The fingerprint must
   equal the sheet's `Recovery key:`. If it says `relay/address: the relay address does not parse`,
   the prompt got nothing or a typo: run the `read` line again. **Stop** if it refuses the groups
   twice (`taskdeck-recover:` and a code), or if the fingerprint differs.

## D. The newest backup: find it, verify it, restore it

8. **Bring every backup file to one folder.** Make the folder:

```sh
mkdir -p ~/taskdeck-restore/files
```

   Copy into it every `TaskDeck-*.tdbk` file you have, from the stick and from the second
   destination, of every writer (the last eight characters before `.tdbk` say which desktop wrote it).
   Copy, never move: the originals stay where they are. Then:

```sh
ls ~/taskdeck-restore/files
```

9. **Verify them all**, in the window of step 7 (you type the sheet's groups again):

```sh
./taskdeck-recover-macos-arm64 verify --address "$ADDR" ~/taskdeck-restore/files/TaskDeck-*.tdbk
```

   One line per file: its path, then `verified: nightly, head seq` N (or `segment, seqs` F `to` L),
   `writer` and its name (`"PC"`, `"Mac"`), `written_ms` and `last control entry at seq`; or
   `refused:` and a code. When any file is refused the last line is `taskdeck-recover:
   recovery/refused: ... file(s) refused`: that is fine as long as the file you choose in step 10
   verified. `refused: seal/backup_recipient` means that file was sealed to another recovery key than
   this sheet's: the board's recovery key was changed (`lost-device.md` section F) between this sheet
   and that file. Compare the dates in the names: if a file refused this way is **newer** than every
   verified nightly file, you hold an older sheet. **Stop**: find the newer sheet and start again at
   step 7 with it; never choose an older file because of it (a restore from it silently loses
   everything after the key change). With the newest sheet, files from **before** the change are
   refused this way; that is fine. `refused: seal/backup_board` means the file is of another board.
   **Stop** if no nightly file verifies.

   After the files' own lines, a tool of v2.0.2 or later says what they show together: `start from:`
   and a file, or a line that begins `STOP: these files tell`. Step 10 is about those lines.

10. **Choose the start: the file the tool names, if you still trust the device that wrote it.** The
    head seq in a file is its writer's word, and a computer that was lost or revoked can still write
    files with your board's key. So never take a file for its high number alone.
    - `start from:` FILE `: head seq` N `, written by` the device: that is the start. Ask yourself one
      thing: **was that device ever lost, stolen, sold or revoked?** If so, **Stop**: move its files
      (the same last eight characters before `.tdbk`) out of `~/taskdeck-restore/files` into another
      folder and do step 9 again.
    - `adds to it:` FILE: a segment that goes on after the start. Note it for step 11.
    - `not for a start:` FILE: its writer was revoked, and the board says so. Leave it.
    - `STOP: these files tell` ... `different histories`: at most one is true, and somebody made the
      others. Under each `history` the tool lists which device was revoked, by which, and the files
      that say so. The true one revokes the devices **you** revoked, and no device you did not. Move
      the files of every other history into another folder and do step 9 again. **Stop** if you cannot
      tell which is yours.

    An older tool (the one on the stick may be) prints none of these lines. Then take a newer one from
    the **Releases** page (part B), or choose by hand: only among the files of a device that was never
    lost or revoked, the nightly file (no `-seg-` in the name) with the highest head seq, and any of
    its segments whose last seq (the second number after `seg`) is higher than that.

    Write the start's name and its head seq on paper, and set it (the file's name in place of
    `TaskDeck-...tdbk`):

```sh
START="$HOME/taskdeck-restore/files/TaskDeck-...tdbk"
ls -l "$START"
```

11. **Restore it into a new folder.** This needs no network and changes nothing anywhere else:

```sh
./taskdeck-recover-macos-arm64 restore --address "$ADDR" --out ~/taskdeck-restore/backup --start "$START"
```

    If step 10 found a segment, add its path at the end of the line, after a space. Type the groups
    again. You should see `start: nightly, head seq` and the start's seq, a `segment:` line for each
    segment you gave, and for a segment that fits no chain and ends at or below the start's head also
    a `not needed (nothing after the start):` line (one that chains but adds nothing gets no such
    line), then
    `restored to seq` S `with state hash` and 64 hex characters, `N items and M archive rows written to`
    the folder, and `Open this folder in TaskDeck on a desktop and choose "Create board from this
    folder".` (part G does that). Write S, N and M on paper. A refused restore writes nothing. If it
    ends with `recovery/older_backup`, set `START` to the next older nightly file and run it again;
    with `recovery/segment_chain`, again without the segment. **Stop** at any other code.

## E. Top it up from the old relay, if it still answers

The old relay holds every edit your devices sent after the backup. If it still answers, `top-up`
reads them with the sheet, so you lose almost nothing.

12. **Does the old relay answer?**

```sh
HOST="${ADDR#https://}"; curl -s "https://${HOST%%/*}/"; echo
```

    `{"error":"relay/not_found"}` means it still answers (the Worker refusing a request for nothing):
    go on to step 13. Anything else (`Could not resolve host`, an HTML page, nothing; check the words)
    means it is gone: skip to step 14 and use `~/taskdeck-restore/backup`. (If you deleted the Worker
    yourself, or someone did with your account, secure the account first: step 2.)

13. **Top up**, in the same window, with the same start (and, when step 10 found a segment, its
    path at the end of the line, after a space, as in step 11):

```sh
./taskdeck-recover-macos-arm64 top-up --address "$ADDR" --out ~/taskdeck-restore/topped-up --start "$START"
```

    Type the groups again. You should see, in this order: the `start:` line; a `segment:` line for
    each segment you gave (none for a start without one); `topped up from seq` S `to the relay
    head` H (S is the start's head seq, or the last seq of the last segment that was used; a segment
    printed as `not needed` does not move it); a `not needed (nothing after the start):` line for
    each segment that fits no chain and ends at or below the start's head (you may see fewer lines
    than segments you gave, never an unlisted one); then `restored to
    seq` H `with state hash` and 64 hex characters, `N items and M archive rows written to` the
    folder and the same last line as step 11. Write H, N and M on paper. When it refuses, `top-up`
    writes nothing and `~/taskdeck-restore/backup` stays what you have:
    - `device/recovery_token` with a message naming the relay's read epoch: read `lost-device.md`
      section G ("Topping up an old backup with the recovery tool") before anything else. If it applies
      (a device was revoked or reinstated, or the board was purged, after the backup), run the same
      line again with `--accept-read-epoch` and that number at the end.
    - `device/recovery_truncated`: the relay no longer holds the entries right after this backup,
      and step 10 already took the newest nightly file, so no other file helps. Use
      `~/taskdeck-restore/backup`. The old board then cannot be fenced either (step 23 reads the
      same entries and fails the same way): skip step 23 and do step 24.
    - `recovery/older_backup` (after the `topped up` line: the relay holds a restore to a point
      before this backup): as step 11, set `START` to the next older nightly file and run this step
      again. Keep `~/taskdeck-restore/backup` as it is.
    - a network or HTTP error: wait a while and run it again.
    - `recovery/output_not_empty` on a rerun: an earlier run stopped while writing the folder.
      Delete it (`rm -rf ~/taskdeck-restore/topped-up`; it is only this step's output) and run again.
    - **Stop** at `device/recovery_chain` (the relay serves entries that do not follow the backup) or
      any other code: use `~/taskdeck-restore/backup`, and write the code on paper.

    The `topped up from seq` line comes **before** the folder is written, so it alone does not mean
    the top-up worked: only the last line, `Open this folder in TaskDeck ...`, does. Write on paper
    the start file (and segment) of the run that ended with it; step 23 uses the same.

14. **The folder you use**: `~/taskdeck-restore/topped-up` if step 13 ended with the `Open this
    folder in TaskDeck ...` line, else `~/taskdeck-restore/backup`. Write which on paper. Then clear
    the window, and quit Terminal (**Terminal**, **Quit Terminal**):

```sh
unset ADDR START HOST; clear && printf '\033[3J'
```

## F. A new relay

15. **Deploy a new Worker with a new random name**, never the old board's name and never a test
    relay's: `deploy-relay.md`, "What differs for the real relay" and "Another real relay", that is
    steps 4 to 15 in `~/taskdeck` at the tag of step 5 (R1 checked it out). If the Cloudflare account
    is lost, make a new one first (`deploy-relay.md` steps 1 to 3, with a new email address). Write
    the new address and the Worker's new name on new paper, and the create secret on paper too. Keep
    that Terminal window open until step 21, and do steps 16 to 20 in a second window.

## G. Make the board again, on the Mac

16. **Install the Mac's app, without starting it.** First check that this Mac has no TaskDeck data
    folder yet:

```sh
ls "$HOME/Library/Application Support/TaskDeck"
```

    You should see `No such file or directory`. **Stop** if it lists anything (the app was started
    before): quit it and rename that folder to `TaskDeck-unused`. Then `install-macos.md`, "A release",
    R5 and R6, in `~/taskdeck` at the tag (a new Mac first makes its signing identity: "Once: the
    signing identity" step 2, from `~/taskdeck`). R6 must show `root:` ending in `/Library/Application
    Support/TaskDeck`. **Do not start the app yet.**

17. **Put the restored board where the app reads it**, with the folder of step 14 (`backup` in
    place of `topped-up` in the second line if step 14 says so), then check it:

```sh
mkdir -p "$HOME/Library/Application Support/TaskDeck"
ditto ~/taskdeck-restore/topped-up "$HOME/Library/Application Support/TaskDeck/taskdeck_data"
"$HOME/Applications/TaskDeck.app/Contents/MacOS/TaskDeck" --import-check "$HOME/Library/Application Support/TaskDeck/taskdeck_data"
```

    You should see `import check passed`, `warnings: none`, `items:` with tasks, events and routines
    that add up to the tool's N, and `archive rows:` equal to its M. Write the `items:`, `archive
    rows:` and `subscriptions:` counts on paper. **Stop** at anything else.

18. **Start it**: in Finder, `Applications` in your home folder, double-click **TaskDeck** (the first
    time, **Open Anyway** as `install-macos.md` step 9, for `TaskDeck`). You should see the restored
    board. **Settings**, section **SYNC**: `Now: the board is on this computer only`.

19. **Create the board on the new relay**, as `cutover.md` steps 21 to 23, on the Mac: **Relay** the
    new address (step 15), **Create secret** from paper, **This device** `Mac`. The create secret
    field shows only dots: as you type, read the paper's first eight and last eight characters aloud
    against what your fingers type; do not expect to see them on the screen. A wrong secret is
    refused before the sheet (`relay/unauthorized`, or `device/create_secret` when it is not exactly 64
    characters of 0 to 9 and a to f) and nothing is made: type it again. Click **Create board from this folder**,
    with "start empty instead" unticked. The Mac asks at once for Touch ID or your password
    (`TaskDeck: create a board`). If **SYNC** shows **Unfinished board** in place of Create board, an
    earlier try stopped halfway: do the end of this step (**Finish creating** or **Abandon**), not a
    new Create. The **new** recovery sheet shows five counts: they must equal step 17's (**Stop** if
    not). Print **two** copies; `Release key:` must equal the old sheet's (**Stop** if it differs or
    says `none`). Type copy 1's groups back, **Check** (`The sheet matches.`), then **Create the
    board**. You should see `The board was created at` and the new address, `Now:` `in sync`, `Mac`
    marked `this device`, and a row **Local board** naming the folder the restored files were set
    aside in (inside the data folder; check the words); click **Got it**.

    If a message `The board was not created` comes **before** the sheet (right after you clicked
    Create), nothing was made: check the new address and the create secret you typed, and try again.
    If it comes **after** **Create the board**, do **not** click Create again (TaskDeck no longer
    offers it: the half-made board waits on this computer). Write the message word for word
    (without the relay's address). Your restored files were not moved, `~/taskdeck-restore` is
    untouched, and nothing is lost; the board cannot be edited until you finish or abandon it.
    **SYNC** now shows a row **Unfinished board**, a **Create secret** field and two buttons,
    **Finish creating** and **Abandon** (also after a restart of TaskDeck, which then says at start
    `A board created here earlier was never finished.`):

    1. **Finish creating**, with the sheets you have. Type the create secret from paper again (the
       field shows only dots: read the paper's first eight and last eight characters aloud against
       what your fingers type), click **Finish creating**, then Touch ID or your password
       (`TaskDeck: finish creating the board`). You should see `The board was created at` and the
       address: go on with this step's lines above (`Now:` `in sync`, the **Local board** row).
       If it says `The board was not created` again, the **Create secret** field is empty: if the
       message names `relay/unauthorized`, the secret you typed does not match the paper; otherwise
       check the Mac's network and run `deploy-relay.md` step 15's `curl` again with the new address
       (`{"error":"relay/not_found"}` is right). Then type the create secret again and try once
       more.
    2. **Abandon**, only if Finish keeps failing: click **Abandon**, then Touch ID or your password
       (`TaskDeck: abandon the unfinished board`). You should see `The unfinished board was
       abandoned.` Only then shred both copies of **this** sheet (the one just printed, not the old
       sheet you marked `OLD` in step 20): they belong to no board. The restored files are as they
       were, and the create secret is still open (step 21 closes it): start again at this step, not
       at step 21, with a new sheet. **Relay** and **This device** may still hold what you typed
       before: compare them with the paper and with `Mac`, and correct them.

    **Stop** if neither works (`The unfinished board was not abandoned`, or **Unfinished board**
    still shows): ask before anything else. `cutover.md` part K, step 37 and LEGACY do not apply
    here: there is no legacy folder to go back to, and `~/taskdeck-restore` is untouched. To try
    again later you need a clean data folder (quit TaskDeck, rename the data folder as step 16 says,
    then do step 16's check and step 17 again) and a **new** Worker: step 15 again, and delete the
    failed one (`deploy-relay.md` step 17).

20. **Keep the two sheets apart in your head and on paper.** Write `OLD` in pen across the old sheet
    copy. From now on the board's sheet is the new one; the old one is needed once more, in step 23.

21. **Close the create secret**: `deploy-relay.md` step 16 in the window of step 15, with the **new**
    Worker's name; answer `y`; `Success! Deleted secret CREATE_SECRET` and `The create secret is
    deleted`. Then log wrangler out (its step 19) and shred the create secret's paper.

22. **Retype the new sheet's copy 2** with the tool, as `cutover.md` step 25, in
    `~/Downloads/taskdeck-vX.Y.Z`, with the **new** sheet's `Relay address:`. Then store the two new
    copies apart, each with its relay address (`cutover.md` step 26).

## H. Fence the old board (only if step 12 found it)

A fenced board answers reads only: no device can add, change or pair anything on it any more, so a
lost device that someone opens can no longer use your old board. Skip this part if the old relay was
gone at step 12.

23. **Fence it**, pointing at the new board, and do step 24 right after it. In a new Terminal
    window, with the tag of step 5 and the start file (and segment, if any, at the end of the last
    line) of the step 13 run that ended with `Open this folder in TaskDeck ...`. The fence reads the
    old relay as step 13 did, so if step 13 never ended with that line, it fails the same way: run
    it once anyway with step 10's start, and if it gives step 13's code, the old board cannot be
    fenced: go on to step 24.

```sh
cd ~/Downloads/taskdeck-vX.Y.Z
read -rs "ADDR?OLD relay address (the OLD sheet's): "; echo
read -rs "NEWADDR?NEW relay address (the new sheet's): "; echo
START="$HOME/taskdeck-restore/files/TaskDeck-...tdbk"
./taskdeck-recover-macos-arm64 fence --address "$ADDR" --new-address "$NEWADDR" --start "$START"
```

    At the prompt type the **OLD** sheet's groups: the tool acts on the old board, as its recovery
    identity. You should see the `start:` line, a `segment:` line for each segment you gave, then
    `the old board is fenced at seq` and a number,
    `(home_gen` and a number`), pointing at` the new relay's host, then `move code:` and the code, and
    `Type this move code on each of the old board's devices: ...`. You have no device on the old board,
    so you type it nowhere now: write the move code on paper (it only lets a device of the old board
    follow the fence; it reads nothing and pairs nothing).
    - `relay/fenced` (the tool ends with `taskdeck-recover: relay/fenced: HTTP 403`): an earlier run
      fenced it already (its answer was lost); that is done. Its move code cannot be printed again (it comes
      from that run's Fence entry), so a device of the old board that turns up later never follows:
      it pairs as a new device (below).
    - `recovery/usage: the new board is the old one`: you gave the old address twice; run again.
    - `device/recovery_token` with a message naming the relay's read epoch: as step 13
      (`lost-device.md` section G), with `--accept-read-epoch` and that number at the end.
    - **Stop** at any other code, and write it on paper.

    Then clear the window and quit Terminal:

```sh
unset ADDR NEWADDR START; clear && printf '\033[3J'
```

    What the fence cannot do: a lost device that someone opens reads the fence, and with it the new
    relay's address. It cannot read or join the new board, but it can knock on its door and pause sync
    until 00:00 UTC (as the bold paragraph "The old board stays alive after Reset trust, and after
    any move of a board." of `lost-device.md` section D says of a moved board). Deleting
    the old Worker (step 24) does not undo that for a device that has already read the fence; it
    only keeps the devices that have not read it yet from ever reading it. So do step 24 at once.

    If a device you thought lost turns up and you know nobody else had it, its **SYNC** section says
    `The board moved to` and asks for the move code: typing it there and clicking **Follow** brings it
    to the new board, which offers to pair it again and send the edits it had not sent (check the
    words); after step 24 it cannot read the fence any more and pairs as a new device instead. A
    device that may have been in someone's hands never follows: erase it first (a Mac or PC: reinstall
    its system; the phone: **Settings**, **System**, **Reset options**, **Erase all data**; check the
    words), then install the app and pair it as a new device (`lost-device.md` section C, steps 1 and
    2; its backups are step 27 below). Shred the move code after a month.

24. **Delete the old Worker**, if you still have the Cloudflare account it is on: `deploy-relay.md`
    section G, steps 17 to 19 (with the tag check and steps 5, 7 and 10 first). Its name is the old
    address's first part, before the first `.` (`td-` and twelve letters and digits), or the old
    paper's. Step 17 shows the name before wrangler asks: it must **not** be the new Worker's name of
    step 15. If the account is lost, you cannot delete it; the fence is then what closes it.

## I. New devices, and backups again

25. **A new PC.** On the Mac, `install-windows.md`, "A release", R1 (the window of step 5, or R1 of
    `install-macos.md` again), then R2 on the PC. **Device encryption** or **BitLocker** is your choice
    (`cutover.md` step 6); the board reaches this PC sealed, by pairing. Not R3: put the app in a new
    folder of its own, outside OneDrive, in PowerShell:

```powershell
New-Item -ItemType Directory C:\TaskDeck
Copy-Item "$env:USERPROFILE\Downloads\TaskDeck.exe" C:\TaskDeck\TaskDeck.exe
& C:\TaskDeck\TaskDeck.exe --data-folder | Out-String
```

    You should see `root: C:\TaskDeck` and `data folder: C:\TaskDeck\taskdeck_data`. **Stop** at any
    other folder. Start it (double-click; SmartScreen as `install-windows.md` step 6) and pair it as
    `cutover.md` step 27 with the roles turned round: the **Mac** shows the code (**Pair a device**),
    the PC joins with **This device** `PC`. You should see the board on the PC and `PC` in the Mac's
    device list, `current`.

26. **A new phone.** On the Mac, in `~/taskdeck` at the tag (never `~/taskdeck-rehearsal`),
    `install-android.md` steps 2 and 3 (the tools). Then, **before** signing, look for the APK key:

```sh
cd ~/taskdeck && bash scripts/release/apk-sign.sh status
```

    If it prints `keystore: none at`, the APK key went with the Mac: restore it from the encrypted
    stick (`lost-device.md` section E item 4) and run `status` again (it must show `certificate
    SHA-256:` equal to the key's SHA-256 on your paper; **Stop** if not), or make a new one
    (`install-android.md` steps 4 to 6; a new phone has no app of the old key, so that is fine).
    Only then "A release" R1 and R2, steps 11 to 13, and pair as `cutover.md` step 28 with the code
    from the Mac.

27. **Backups again.** Nothing of the old devices' backup settings came back. On the **Mac**, which
    made the board and has its recovery key pinned already: `cutover.md` step 30, on the Mac (Touch ID
    or your password; full paths starting `/Users/YOU`), a folder in iCloud Drive or on a second disk,
    and **Back up now**; not the stick. On the **PC**: `cutover.md` step 31 with the roles turned
    round (it pins the **new** sheet's `Recovery key:` first), then a folder in OneDrive or on a
    second disk and **Back up now**, then the offline stick with `removable drive` **ticked**, as
    `cutover.md` step 30 says: its row should say `(removable drive, ` and the stick's path, `1 files`
    and `last written just now`. The stick belongs to the PC, as in the cutover, because part J's
    monthly copy is made on the PC: only a desktop that has the stick as its own `removable drive`
    copies anything onto it. Write the stick's path (its drive letter, as in `E:\`) on the renewal
    register. Plug the stick into the PC for this step. From the moment its row is in the list, the PC
    refuses every **Add**, and every **Remove** of another folder, while the stick is not plugged in at
    that path (`Not added: type the full path of an existing folder ...`): plug the stick in
    first, as `cutover.md` part J says.

28. **The recovery tool on the stick again**: `cutover.md` part J, the offline stick paragraphs, with
    this release's tag (on the Mac; the stick is exFAT). Then eject the stick and keep it away from
    the computers, and give it its monthly copy on the PC, as that part says (step 27 made it the
    PC's `removable drive`).

29. **A restore drill on the new board**: `cutover.md` steps 32 and 33, with the **new** sheet's
    relay address and groups and a backup file written after step 19, never an old file. Then delete
    the restored folders of this page (they are your board in plain files):

```sh
rm -rf ~/taskdeck-restore
```

## J. What is lost, and how to tell

- **The old relay answered and step 13 topped up**: you lost only what a lost device had made and
  **not sent** yet (a phone that was offline, a desktop without network), as `lost-device.md`
  section B says. Edits someone made on the old board after step 13 and before the fence are not
  carried either, which is what you want.
- **The relay was gone (or the top-up failed)**: you lost **every edit made after the backup** of step
  10, on every device. For a **nightly start with no segment**, the `written_ms` of step 11's
  `start:` line is the moment the restore reaches (the file holds the board as it was when it was
  written), in milliseconds. On the Mac, with that number in place of `WRITTEN_MS`:

```sh
date -r $(( WRITTEN_MS / 1000 ))
```

  It prints that moment in your time zone. A nightly file is written at the first chance after 03:00,
  so it is usually the night before the loss; a desktop that was off for days wrote none.

  When step 11 added a **segment** (a `segment:` line whose last seq, after `to`, equals step 11's S;
  if none does, because the segment printed `not needed` or added nothing, the nightly rule above
  applies and the rest of this paragraph does not), the segment's `written_ms` is **not** the moment
  the restore reaches. A segment ends at the newest base its writer held when it wrote the segment,
  not at the moment of writing; a regular base is written at a seq that is a multiple of 64, and when
  the newest base is a week old or a snapshot is due (other bases, such as the first one or one
  written when a desktop joins, can be written at any seq, and only make a segment end later). So the
  restore stops at a moment that can lie a week or more before the segment's `written_ms`, and much
  more on a quiet board; the tool does not print that moment. Take two numbers from step 11's lines,
  run the command above on each, and treat the time between them as unsure: the start's `written_ms`
  (the `start:` line; the restore holds everything up to it) and the segment's `written_ms` (the
  `segment:` line whose last seq, after `to`, equals step 11's S; nothing after it is held, and the
  last week or more before it may be missing).
- **How to tell what is missing**: open the board and look for the last things you remember doing
  after the moment (for a segment, after the start's moment); enter them again by hand. No device
  is left to compare with, so that moment is your measure.
- **Not in the restored folder**: whatever was only on a device: its backup folders and pinned key
  (step 27 sets them up again) and its pairing.

## K. Afterwards

- **The signing keys**, before the next release: `lost-device.md` section E items 3 and 4 (the
  release tag key and the APK key: restored from the encrypted stick, or new ones). If the tag key
  changes, a new `allowed_signers` line goes into the repository and into
  `~/.taskdeck-signing/allowed_signers` (section E item 3 does both); the old sheets' `Release key:`
  then names the old key, and only the new sheets carry the new one.
- **The old sheet and the old backups.** They read the board as it was up to the loss, nothing after.
  Keep them together only if you want those old restore points; otherwise shred the old sheet once
  step 29 has passed (`lost-device.md` section D item 7 says the same for a reset).
- **Your renewal register** (`cutover.md` part J): write it again, with the new relay, the new sheet's
  places, the new Worker's name's paper, the keys and the date of the next drill.
- **The old backup files** in the second destination and on the stick: the new desktops never touch
  them (they delete only files with their own writer tag), so they stay until you delete them. Delete
  them when you shred the old sheet, not before.

# A lost or stolen device

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

Do this as soon as you know a device with TaskDeck on it is lost or stolen. You need **another
device that is still on the board** (the Mac, the PC, or the phone from Android 11). Nothing here
needs the lost device. If no device of yours is left on the board, or the relay is gone, use
`total-loss.md` instead.

## A. Revoke the lost device, from another device

On a **desktop** (the Mac or the PC):

1. Open TaskDeck, click **Settings**, and find the section **SYNC**.
2. In the list of devices, find the row of the lost device (its name, `key` and a few characters,
   and `current`). A desktop that paired again after a Replace or a Reset trust may be called
   `Desktop`, so two rows can share a name: the row marked `this device` is the machine you are
   on, and the lost device's last-seen time is the old one. Click **Revoke** on that row.
3. On the PC and the Mac **nothing is asked on the screen**: the system asks at once, `TaskDeck:
   revoke a device`, for Windows Hello or your PIN (the Mac: Touch ID or your password), and that
   text does not name the device. So check the row's name and key **before** you click. (On a
   system that does show the app's own question, `Revoke '<name>'? ...`, click **Yes**.) The
   **Replace** button on a row behaves the same way, with `TaskDeck: replace a device`.
4. Wait. You should see the row say `revoked`, and a notice that the device was revoked. Click
   **OK** on the notice.

On the **phone** (Android 11 or later; an older phone says "This needs Android 11 or later. Use a
desktop."):

1. Open TaskDeck, tap **Tray**, then **Devices and sync**.
2. Find the lost device's section (its name and key), tap **Remove**, and confirm with your
   fingerprint or the phone's lock when it asks.
3. The device list should now show it as `revoked`.

**Stop** if the revoke does not finish (the screen keeps saying it is working, or shows an error):
write what it says on paper (not the relay's address; there is no report for a real loss), and try
again from another device.

## B. What the revocation does

- The board's keys are **rotated**: the remaining devices get new keys, and the lost device's old
  ones open nothing new.
- The **relay refuses the lost device**: it can no longer read or change the board.
- What the lost device already held on its own disk (the board as it was) is not taken back; that is
  why section D matters when it may be unlocked.
- **What is lost:** edits made on the lost device that had **not been sent** yet. Nothing else is.

## C. Replace it

1. Install the app on the replacement from a **verified release** (`install-windows.md` or
   `install-macos.md`, "A release"; the phone: `install-android.md`, "A release").
2. On a device that is still on the board, click **Pair a device** (the phone: **Add a device**).
   On the replacement pair as in `cutover.md` steps 27 (a desktop) and 28 (the phone): the device on
   the board shows the address and the code, the replacement types them. Give it a name that
   differs from the lost device's (`PC 2`, `Mac 2`); the revoked row stays in the list as
   `revoked`. A desktop row's **Replace** button revokes a device and offers to pair that machine
   again as a new device, if the machine itself is safe; that form has no name field, so the
   machine comes back as `Desktop`.
3. A replacement **desktop** is a new identity: it has no backup folders and has not pinned the
   recovery key, so it writes no backups yet. (A Replace does not carry the machine's old folders or
   pin over.) Do `cutover.md` step 31 on it with the roles turned round, as `total-loss.md` step 27
   does:
   - A replacement **Mac**: step 31 as it stands. Pin the recovery key from a sheet copy (type what
     follows `Recovery key:`), add a folder with a path starting `/Users/YOU`, click **Back up
     now**, and check the line.
   - A replacement **PC**: pin the recovery key as step 31 says (Windows Hello or your PIN in place
     of Touch ID or your password), then do step 30's folder on a second disk or in OneDrive (a
     Windows path), click **Back up now**, and check the line: `<name> (folder, <path>): 1 files,
     ... last written just now`. If the lost device was the PC and you still have the offline stick,
     plug it in first and add it as step 30 does, with `removable drive` **ticked**, so `cutover.md` part J's
     monthly copy keeps working (its row says `(removable drive, ` and the stick's path). Without
     the stick, the offline copy has no home until you have it again.

   A replacement phone needs nothing more: backups are the desktops'.

## D. If the device may be in someone's hands and unlocked: Reset trust

If the lost device was **unlocked**, or you cannot be sure nobody got into it, a revoke may not be
enough. **Reset trust** makes a **new board** from this device's state, with a **new recovery
sheet**, on a **separate Worker** of yours (a new relay), and **every other device must pair
again**. This is the heavy step: **Stop** and write on paper if anything here is unclear. Do these
in this order:

1. **Revoke first.** From a device that is still on the board, revoke every device that may be in
   someone's hands (section A), while the old board is open: once it is fenced nothing can be
   revoked on it any more, and a device that is not revoked can still read the notice that points
   to the new relay. The last valid device of a board cannot be revoked.
2. **The new relay.** On the Mac, deploy a **new Worker with a new random name** (never the old
   board's, never a test relay's), from `~/taskdeck` at the release tag you run:
   `deploy-relay.md`, "Another real relay", its steps 4 to 15. Step 13 prints the new Worker's
   **create secret**: write it on paper with the new address. Never use `--open` on the old Worker
   for this.
3. **Reset trust**, on a desktop that is still on the board: **Settings**, **SYNC**, click **More
   options**, find the row **Reset trust**. Type the new relay (the host, `https://` may lead) and
   the create secret, click **Reset trust**. On the PC and the Mac nothing is asked on the screen:
   the system asks at once `TaskDeck: reset the board's trust`. Then the screen `Recovery sheet of
   the new board` appears: print **two** copies, type the groups back from copy 1 in the box
   under `Type the sheet's groups back to check you have them:`, click **Check** (`The sheet
   matches.`), then click **Create the new board** (`Creating the new board and closing the old
   one…`). You should see `Trust was reset: the new board is at` and the address; click **OK**.
   (This sheet has no line of counts: a reset starts from the board as it is, not from a folder.)
   If `Trust was not reset` comes **before** the sheet, nothing was made: check the relay and the
   create secret you typed, and try again. If, after **Create the new board**, it says `Nothing was
   sent` (`device/reset_outdated`), the board was edited after the sheet was printed: nothing waits
   and the current board is as it was; shred both copies of that sheet and do this item again, with
   no edit on any device until it ends. If it comes after **Create the new board** with any other
   message, do **not** look for **Reset trust** again (TaskDeck no longer offers it: the new board
   waits on this computer). Write the message on paper, without the address. Nothing is lost: the
   current board is not closed unless the message says its close may still end, and this computer
   still syncs it. **SYNC** now shows, right under the **Now** line, a row **Unfinished reset**, a **Create secret** field
   and the button **Finish the new board**, with **Abandon** beside it until the current board's
   close has begun (also after a restart of TaskDeck, which then says at start `A Reset trust started
   here earlier was never finished`). Do not edit the board meanwhile, on any device, and do not type
   in the notepad: the new board starts from the board as it was when the sheet was printed, so an
   edit made after it (notes not yet saved count too) makes Finish refuse. While Finish closes the
   current board, an edit or a notepad change on this computer is refused (`Not changed: a new board
   is being created here`); that is expected, and the text is not kept.
   - **Finish the new board**: type the new Worker's create secret from paper again (the field
     shows only dots: as you type, read the paper's first eight and last eight characters aloud
     against what your fingers type), click **Finish the new board**, then the
     system's prompt (`TaskDeck: finish the new board`). You should see `Creating the new board and
     closing the old one…`, then `Trust was reset: the new board is at` and the address; click
     **OK** and go on below. Otherwise the **Create secret** field is empty; the message ends with a
     code in brackets. What to do, by that code:
     - `relay/unauthorized` or `device/create_secret`: the secret typed is not the paper's; type it
       again and click **Finish the new board** again.
     - `device/create_failed`: the new Worker did not answer. Check the network and the new Worker
       (`deploy-relay.md` step 15's `curl` with the new Worker's address: `{"error":"relay/not_found"}`
       is right), then try again. **Stop** if it repeats while that check is right.
     - `relay/create_disabled`: the new Worker's create secret is already closed (step 16 done too
       early). **Stop** and ask; do not open it again on your own.
     - `device/close_failed`: the new board **is** on its relay; what failed is the close of the
       current board, on the **old** Worker. If the message says `may still end`, the old Worker did
       not answer within 10 minutes: check the network and the old Worker (step 15's `curl` with the
       old Worker's address, from the old sheet), wait a few minutes, then click **Finish the new
       board** again: it waits for that close and sends no second one. If it says `was not closed`,
       the old Worker refused it and the current board stays open: check the same, then try again.
       From then on the row may offer only **Finish the new board**, without **Abandon**: do **not**
       abandon then (the current board would stay closed towards a board nobody holds); keep trying
       Finish, and **Stop** and ask if it fails three times.
     - `Not finished: the current board changed after the new board's sheet was printed`
       (`device/reset_outdated`), while the row offers **Abandon**: do **Abandon**, then this item
       again from the start. Once the current board's close has begun (the row offers only **Finish
       the new board**), Finish no longer refuses for a change: it waits for that close. If it says
       `Not finished: the current board changed, and its close has begun` all the same, do not edit
       the board and do not abandon: **Stop** and ask.
     - `device/keystore_unavailable`: the system's key store is locked; log in to the computer again
       and try once more. `device/keystore_failed`, `device/wrong_mode`, any `relay/` code not named
       here, or no code: **Stop** and ask.
   - **Abandon**, while the row offers it, if Finish still fails or the board changed: click
     **Abandon**, then the system's prompt (`TaskDeck: abandon the new board`). You should see `The
     new board was abandoned.` Shred both copies of the new sheet: they belong to no board. The
     current board is as it was, and this computer goes on syncing it. Then this item again from the
     start (a new sheet).

   **Stop** if neither works (`The new board was not abandoned`, or **Unfinished reset** still
   shows), and ask. If SYNC says `this device's key is gone`, the row is **Unfinished board** with
   **Abandon** only: a reset cannot close the current board without this computer's key, and there
   is no **Pair again** form until it is gone. Then, in this order: (a) click **Abandon**, then the
   system's prompt (`TaskDeck: abandon the unfinished board`); you should see `The unfinished board
   was abandoned.`; shred both copies of the new sheet. (b) Pair this computer again as section C
   says: on a device still on the board click **Pair a device**; here, in **SYNC**, the **Pair
   again** row now shows **Address** and **Code**: type them, click **Pair this machine again**, type
   the six digits, and confirm on the other device. This computer joins the current board as a new
   device; revoke its old row (the one whose key was lost) from the other device as section A says.
   (c) Do this item again from the start, on this computer (it has a key again) or on another
   desktop that is still on the board (check the words). This way is only for a key lost **before**
   the current board's close began. If a Finish had answered `may still end`, or the row had offered
   only **Finish the new board**, before the key was lost, the current board may already be closed
   towards the new one, which this computer can no longer finish, and pairing again on it will not
   work: do not click **Abandon**; **Stop** and ask.
   Then close the create secret: `deploy-relay.md` step 16 with the **new** Worker's name, and shred
   its paper. Store the two copies apart (`cutover.md` step 26).
4. **Pair every device you keep again.** On another desktop, **Settings**, **SYNC**, **Pair again**
   (its form appears once the old board is closed; check the words). On the device that now holds the
   new board click **Pair a device**; on the other type **Address** and **Code**, click **Pair this
   machine again**, type the six digits, and confirm on the first (as `rehearsal.md` steps 34 and
   35). The phone: **Tray**,
   **Devices and sync**, join the new board as `cutover.md` step 28. A desktop that pairs again is
   named `Desktop`.
5. **Backups again.** Reset trust does not carry the backup folders or the pinned recovery key over:
   the new board has none. On the desktop that reset trust the new key is already pinned: add the
   folders and click **Back up now** (`cutover.md` step 30). Every desktop that paired again pins
   the new sheet's `Recovery key:` line first, then adds a folder and clicks **Back up now** (step
   31). Plug the offline stick in before you add it, and before any later **Add** or **Remove** of
   a backup folder: the app refuses the change while a listed folder is missing (`cutover.md` part
   J). Then run the restore drill (steps 32 and 33), with the **new** sheet's `Relay address:` and
   a file written after the reset, never an old file or the old address.
6. **Delete the old board's Worker**, only when every device you keep is paired to the new board and
   the new sheet is checked: `deploy-relay.md` section G, steps 17 to 19. Step 17 has you type the
   **old** Worker's name from its paper: it must not be the new Worker's. Deleting a Worker deletes
   **every board on it**: never delete the Worker that holds the new board.
7. Only then shred the old recovery sheet. (If you want to keep the option of restoring to a point
   before the reset, keep the old sheet and the old backup files; shred them only when you accept
   that those points are gone.)

**The old board stays alive after Reset trust, and after any move of a board.** The old board is
only fenced: its relay address still works, and a device you thought you had left behind can still
log in on it and ask for logins. Cloudflare's free daily request allowance belongs to the whole
**account**, not to one Worker, so a flood on the old Worker can pause the new board too, until
00:00 UTC, even on a separate Worker of the same account. A separate Worker still keeps the old
board's own limits off the new board, and keeps the new address unknown to a device that has not
read the fence (a revoked device cannot read it, item 1). Deleting the old Worker (item 6) ends the
flood on the old Worker and keeps a device that has not read the fence yet from ever reading it; it
does not end the risk: a device that read it already knows the new address and can still pause the
new board until 00:00 UTC (`total-loss.md` step 23 says the same).

Whatever you did, also: change the passwords and passkeys of accounts that were open on the lost
device.

## E. If the lost device is the Mac (the signing machine)

The Mac holds what signs your releases: the release tag key (`~/.taskdeck-signing/taskdeck-release-tag`),
the APK key and its `.sha256` file, the trust file `~/.taskdeck-signing/allowed_signers`, the signing
identity `TaskDeck Local`, and wrangler's Cloudflare login. Do section A first (revoke the Mac), then:

1. **Cloudflare.** In the dashboard sign out of every other session and revoke wrangler's access
   (your profile, API tokens or authorised applications; check the words): a stored login can
   redeploy the relay and replace its keys.
2. **GitHub.** Sign out of every other session, and revoke the GitHub CLI's authorisation (Settings,
   Applications).
3. **The keys.** If the encrypted stick went with the Mac, or you cannot tell the keys are safe, treat
   them as exposed. The **release tag key**: make a new one (`cutover.md` step 7, after moving the old
   key's two files, `taskdeck-release-tag` and its `.pub`, out of `~/.taskdeck-signing/`: ssh-keygen
   would ask to overwrite them), then put it
   in place of the old one (not `cutover.md` step 8, which appends and leaves two keys, and
   `release-mode.sh fingerprint` refuses two):

```sh
cd ~/taskdeck
git switch -c release-key-2 origin/day-planner
grep -v '^taskdeck-release ' scripts/release/allowed_signers >/tmp/signers-new && mv /tmp/signers-new scripts/release/allowed_signers
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 ~/.taskdeck-signing/taskdeck-release-tag.pub)" >>scripts/release/allowed_signers
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 ~/.taskdeck-signing/taskdeck-release-tag.pub)" >~/.taskdeck-signing/allowed_signers
bash scripts/release/release-mode.sh fingerprint
```

   The last line must print one fingerprint: the new `RELEASE KEY`, which goes on every new sheet.
   Then `cutover.md` step 9 (with `release-key-2` in place of `release-key`), and sign the next
   release with it. The **APK key**: nobody can install an update
   signed by a different key over the app, so the phone would have to uninstall it (its local copy is
   lost: pair it again from another device, and only if the board is on another device). Keep the old
   key only if its password is safe.
4. **A new Mac.** Restore both keys and the APK key's `.sha256` file from the encrypted stick into
   `~/.taskdeck-signing/` (`chmod 700` the folder, `chmod 600` the keys). Rebuild the trust file from
   the tag key and compare its fingerprint with `RELEASE KEY` on the sheet (it asks the key's
   passphrase):

```sh
ssh-keygen -y -f ~/.taskdeck-signing/taskdeck-release-tag >/tmp/release-pub.txt
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 /tmp/release-pub.txt)" >~/.taskdeck-signing/allowed_signers
ssh-keygen -l -E sha256 -f /tmp/release-pub.txt; rm /tmp/release-pub.txt
```

   **Stop** if the `SHA256:` fingerprint differs from the sheet's `Release key:`. Then clone and verify
   as `cutover.md` step 6 and `install-macos.md` R1, run `bash scripts/release/apk-sign.sh status`
   (its SHA-256 must be the one on paper), make the signing identity again (`mac-sign.sh identity`; it is
   a new identity, so the Mac pairs again), and pair the Mac and its backups as `cutover.md` steps 27 and 31.

## F. A recovery-sheet copy is lost, damaged or may have been seen

The sheet with any backup reads the whole board. Alone, it signs recovery requests at the relay, so
whoever has it can revoke devices and fence the board, which disrupts sync (SYNC.md §5.5). The recovery
tool itself has no revoke command, and its fence and reinstate also need a backup file as `--start`.

- If the copy **may be in someone's hands**: do section D. Backups already written are sealed to the
  old key, so only a new board closes that door.
- If it was only **destroyed** and you still hold the other copy: **Settings**, **SYNC**, **More
  options**, the row **Recovery key**, **Change the recovery key** (it needs the current recovery sheet and
  prints a new one; check the words). Type the current sheet's groups, print two new copies, type the
  new groups back and check them. Then every desktop that writes backups pins the new sheet's
  `Recovery key:` line (`cutover.md` step 31). Store the new copies apart (`cutover.md` step 26), and shred
  the old copy last, only after the new sheet is checked.

## G. Topping up an old backup with the recovery tool

`taskdeck-recover top-up` (also `fence` and `reinstate`) reads the entries the backup lacks from the
relay. It signs a read token for the recovery identity only up to the epoch of the backup itself. If a
device was revoked or reinstated, or the board's history was purged, after the backup was taken, the
relay's epoch is higher, and the tool stops with `device/recovery_token` and a message that names the
relay's value `n`. Take a newer backup if you have one. Otherwise, if you know devices were revoked or
reinstated, or the board was purged, since the backup, run the same command again with
`--accept-read-epoch n` (that exact number; any other is refused). Do not use
it for any other reason: a relay that lies about the value can make the tool raise the board's read
epoch once, which stops the backup tokens of the devices that write backups until the board is moved.

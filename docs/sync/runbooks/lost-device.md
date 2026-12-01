# A lost or stolen device

Written for the builds of `day-planner` from commit `2902aa2` on (TT-SAL/taskdeck#76, "release: the signing scripts").

Do this as soon as you know a device with TaskDeck on it is lost or stolen. You need **another
device that is still on the board** (the Mac, the PC, or the phone from Android 11). Nothing here
needs the lost device.

## A. Revoke the lost device, from another device

On a **desktop** (the Mac or the PC):

1. Open TaskDeck, click **Settings**, and find the section **SYNC**.
2. In the list of devices, find the row of the lost device (its name, `key` and a few characters,
   and `current`). Click **Revoke** on that row.
3. It asks `Revoke '<name>'? It will no longer read or change the board.` Click **Yes**, and
   confirm with Windows Hello or Touch ID (or your password) when the system asks.
4. Wait. You should see the row say `revoked`, and a notice that the device was revoked. Click
   **OK** on the notice.

On the **phone** (Android 11 or later; an older phone says "This needs Android 11 or later. Use a
desktop."):

1. Open TaskDeck, tap **Tray**, then **Devices and sync**.
2. Find the lost device's section (its name and key), tap **Remove**, and confirm with your
   fingerprint or the phone's lock when it asks.
3. The device list should now show it as `revoked`.

**Stop** if the revoke does not finish (the screen keeps saying it is working, or shows an error):
write what it says in the report (not the relay's address), and try again from another device.

## B. What the revocation does

- The board's keys are **rotated**: the remaining devices get new keys, and the lost device's old
  ones open nothing new.
- The **relay refuses the lost device**: it can no longer read or change the board.
- What the lost device already held on its own disk (the board as it was) is not taken back; that is
  why section D matters when it may be unlocked.
- **What is lost:** edits made on the lost device that had **not been sent** yet. Nothing else is.

## C. Replace it

1. On a device that is still on the board, click **Pair a device** (the phone: **Add a device**) and
   pair the replacement as in `rehearsal.md` ("Pair the PC and the phone"). A desktop row's
   **Replace** button revokes a device and offers to pair that machine again as a new device, if
   the machine itself is safe.

## D. If the device may be in someone's hands and unlocked: Reset trust

If the lost device was **unlocked**, or you cannot be sure nobody got into it, a revoke may not be
enough. Use **Reset trust**, on a desktop that is still on the board: Settings, **SYNC**, scroll to
the end ("More"), **Reset trust**. It makes a **new board** from this device's state, with a **new
recovery sheet**, on a relay of yours (type the relay and a **create secret**: open one first with
`deploy-relay.md`, step 14). **Every other device must pair again** to the new board. Read
`deploy-relay.md` for the create secret and close it afterwards. **Stop** and write in the report
if anything here is unclear: this is the heavy step.

**The old board stays alive after Reset trust, and after any move of a board.** The old board is only
fenced: its relay address still works, and a device you thought you had left behind can still log in
on it and ask for logins, which can use up the old Worker's daily allowance. If the new board is on
the same Worker as the old one, that pauses the new board too until 00:00 UTC. So:

1. Make the new board on a **separate Worker** (a new relay, `deploy-relay.md`), not on the Worker
   of the old board.
2. When every device you keep is paired to the new board and the new sheet is checked, **delete the
   old board's Worker** (`deploy-relay.md` section G, step 17, with the old Worker's name). Deleting
   a Worker deletes **every board on it**, so never do this while the new board is on the same
   Worker: then you must first make the new board on a separate Worker and pair again.
3. If you cannot delete the old Worker yet, **before** you press Reset trust, revoke the devices
   that may be in someone's hands from another device (section A) while the old board is still open:
   once it is fenced, nothing can be revoked on it any more. The last valid device of a board
   cannot be revoked.

Whatever you did, also: change the passwords and passkeys of accounts that were open on the lost
device, and shred the old recovery sheet only after the new board's sheet is printed and checked.

## E. Topping up an old backup with the recovery tool

`taskdeck-recover top-up` (also `fence` and `reinstate`) reads the entries the backup lacks from the
relay. It signs a read token for the recovery identity only up to the epoch of the backup itself. If a
device was revoked or reinstated, or the board's history was purged, after the backup was taken, the
relay's epoch is higher, and the tool stops with `device/recovery_token` and a message that names the
relay's value `n`. Take a newer backup if you have one. Otherwise, if you know devices were revoked or
reinstated, or the board was purged, since the backup, run the same command again with
`--accept-read-epoch n` (that exact number; any other is refused). Do not use
it for any other reason: a relay that lies about the value can make the tool raise the board's read
epoch once, which stops the backup tokens of the devices that write backups until the board is moved.

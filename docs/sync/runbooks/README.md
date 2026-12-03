# Runbooks

Written for the release you sign in the cutover, and for the builds of `day-planner` from
TT-SAL/taskdeck#99 (commit `b21778e`, 2026-12-01) on: the scripts and screens these pages name
changed in #96 to #99, so an earlier commit differs (for example, `lost-device.md` section G,
`total-loss.md` and `cutover.md` step 23's **Finish creating** need #99). These pages follow the
latest merged hardening pull request: the number and commit in this paragraph are the place to change
when a later one changes a screen or script they name (`cutover.md` steps 1 and 6 repeat the commit for the
check); the other pages point here. A
run of a later commit may differ in small things; if a step does not match what you see, that is a
finding: Stop and write it down.

These are first for the owner's rehearsal: TaskDeck's new sync, tried on your own machines with a
**made-up board only**. Nothing of your real board, your real calendars or your legacy app is
used. The cutover (`cutover.md`) and, after it, a lost device (`lost-device.md`), losing every
device (`total-loss.md`) and the next release act on your real board, relay and keys, and send
you back to the pages of the rehearsal. Each runbook is short and literal: numbered steps, one
action each, every command in its own box for the system it runs on, what you should see after
it, and where to Stop.

## The words

- **The Mac**: your Mac (Apple silicon). Commands for it go in **Terminal**.
- **The PC**: your Windows computer. Commands for it go in **PowerShell** (not Command Prompt).
- **The phone**: your Android phone.
- **The test relay**: the little server you put on your own free Cloudflare account for this
  rehearsal, and delete at the end. The real relay is the same, made once in the cutover.
- **The run**: the newest green run of the `release` workflow on `day-planner`, on the repository's
  Actions tab. Its summary page lists the commit and the SHA-256 of every file you download.
- **Stop** means: stop there, do not go on, and write what you saw in the report
  (`rehearsal-report.md`); after the cutover there is no report, so write it on paper. Never write
  a secret in the report or anywhere else but paper (below).

## Which runbook when

| You want to | Open |
|---|---|
| do the whole rehearsal, from start to the clean-up | `rehearsal.md` (it sends you to the others in turn) |
| write down what happened | `rehearsal-report.md` |
| put a relay on Cloudflare (a test one, or the real one), or delete a Worker | `deploy-relay.md` |
| install or update the app on the PC | `install-windows.md` |
| install or update the app on the Mac | `install-macos.md` |
| install or update the app on the phone | `install-android.md` |
| a device, the Mac (the signing machine) or a recovery-sheet copy is lost or stolen | `lost-device.md` |
| every device is lost at once (no device left on the board), or the relay is gone | `total-loss.md` |
| move your real board to the new TaskDeck (once, after the rehearsal) | `cutover.md` |
| check a release's files (a signed `v*` tag) before using them | `install-macos.md`, "A release" |
| make the next release, or change the relay (after the cutover) | `cutover.md`, part L |

## The order for the rehearsal

1. `rehearsal.md`, "Before you start".
2. `deploy-relay.md`, up to "The create secret".
3. `install-windows.md`, `install-macos.md`, `install-android.md`.
4. `rehearsal.md` from "The made-up board and Create" to the end; it tells you when to close the
   create secret (`deploy-relay.md`) and, at the end, to delete the test relay (`deploy-relay.md`)
   and the test data.
5. `rehearsal-report.md`, filled in as you go and handed back at the end.

## Secrets and what never goes in the report

Some things you will see are secret or identify you: the **create secret**, the **recovery sheet**
(its groups of words), the **pairing code and the six digits**, the **passwords** you choose, the
**relay's address**, the **Worker's name**, your **Cloudflare account**, and anything from a real
board. Write the ones you must keep **on paper**, shred the paper at the end, and never put any of
them in a file, a message, a screenshot or the report. In the report write "the relay address" or
"the Worker name", not the value.

One exception, and a different list: the **passwords** of the signing keychain, of the APK release
key and of the release tag key's passphrase are **not** written on that paper and not shredded.
They go in your **password manager**, because the cutover reuses those keys and a lost password
cannot be recovered (a lost APK key means the phone can never be updated). The keys themselves
and their backups are files you keep on encrypted media; they never go into the report, a
repository, a cloud folder or a message.

## What these runbooks leave alone

The old TaskDeck (the legacy app) and its folders. The rehearsal's apps use data folders of their
own, checked before the first start. Do not start the old app during the rehearsal, and do not move
or delete anything of it.

The cutover (`cutover.md`) is the first runbook that uses your real board, the real relay and the
release you sign. `lost-device.md`, `total-loss.md` and `cutover.md` part L are for after it.
`deploy-relay.md` and the `install-*.md` pages serve both the rehearsal and the cutover.
`rehearsal-report.md` is for the rehearsal only. `cutover.md` and `lost-device.md` send you into some
steps of `rehearsal.md` (its `TASKDECK_HOME` check, its pairing steps), so keep it after the rehearsal. Not here yet: measuring, and other runbooks.

# Runbooks

Written for the builds of `day-planner` from commit `2902aa2` on (TT-SAL/taskdeck#76, "release: the
signing scripts"). A run of an earlier or later commit may differ in small
things; if a step does not match what you see, that is a finding: Stop and write it down.

These are for the owner's rehearsal: TaskDeck's new sync, tried on your own machines with a
**made-up board only**. Nothing of your real board, your real calendars or your legacy app is
used. Each runbook is short and literal: numbered steps, one action each, every command in its own
box for the system it runs on, what you should see after it, and where to Stop.

## The words

- **The Mac**: your Mac (Apple silicon). Commands for it go in **Terminal**.
- **The PC**: your Windows computer. Commands for it go in **PowerShell** (not Command Prompt).
- **The phone**: your Android phone.
- **The test relay**: the little server you put on your own free Cloudflare account for this
  rehearsal, and delete at the end.
- **The run**: the newest green run of the `release` workflow on `day-planner`, on the repository's
  Actions tab. Its summary page lists the commit and the SHA-256 of every file you download.
- **Stop** means: stop there, do not go on, and write what you saw in the report
  (`rehearsal-report.md`). Never write a secret in the report (below).

## Which runbook when

| You want to | Open |
|---|---|
| do the whole rehearsal, from start to the clean-up | `rehearsal.md` (it sends you to the others in turn) |
| write down what happened | `rehearsal-report.md` |
| put a test relay on Cloudflare, or delete it | `deploy-relay.md` |
| install or update the app on the PC | `install-windows.md` |
| install or update the app on the Mac | `install-macos.md` |
| install or update the app on the phone | `install-android.md` |
| a device is lost or stolen | `lost-device.md` |
| move your real board to the new TaskDeck (once, after the rehearsal) | `cutover.md` |
| check a release's files (a signed `v*` tag) before using them | `install-macos.md`, "A release" |

## The order for the rehearsal

1. `rehearsal.md`, "Before you start".
2. `deploy-relay.md`, up to "The create secret".
3. `install-windows.md`, `install-macos.md`, `install-android.md`.
4. `rehearsal.md` from "The made-up board" to the end; it tells you when to close the create secret
   (`deploy-relay.md`) and, at the end, to delete the test relay (`deploy-relay.md`) and the test
   data.
5. `rehearsal-report.md`, filled in as you go and handed back at the end.

## Secrets and what never goes in the report

Some things you will see are secret or identify you: the **create secret**, the **recovery sheet**
(its groups of words), the **pairing code and the six digits**, the **passwords** you choose, the
**relay's address**, the **Worker's name**, your **Cloudflare account**, and anything from a real
board. Write the ones you must keep **on paper**, shred the paper at the end, and never put any of
them in a file, a message, a screenshot or the report. In the report write "the relay address" or
"the Worker name", not the value.

## What these runbooks leave alone

The old TaskDeck (the legacy app) and its folders. The rehearsal's apps use data folders of their
own, checked before the first start. Do not start the old app during the rehearsal, and do not move
or delete anything of it.

The cutover (`cutover.md`) is the one runbook that uses your real board, the real relay and the
release you sign; everything above it is for the rehearsal. Not here yet: measuring, and other
runbooks.

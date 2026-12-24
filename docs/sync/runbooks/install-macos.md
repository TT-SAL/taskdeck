# Installing and updating the app on the Mac

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

The Mac's app is `TaskDeck Rehearsal.app`, from the run's artifact `taskdeck-macos` (a build for
**Apple silicon** Macs; an Intel Mac cannot use it: **Stop**). The run's build is only signed "ad
hoc". You sign it with a **local signing identity** that you make once on this Mac, called
**TaskDeck Local**. Why: the app keeps its key in the Keychain, and macOS lets only the same
signer's app use that key; if every build were signed differently, every update would lose the key.
The identity never leaves the Mac.

Everything here runs on **the Mac, in Terminal**. The rehearsal's steps 1 to 9 run in the repository's
folder `~/taskdeck-rehearsal` (made in `rehearsal.md` step 7). A **release** is verified, signed and
installed only from `~/taskdeck`, at the tag R1 checked out ("A release", R1 to R6): never from
`~/taskdeck-rehearsal`, whose scripts nothing has verified for a release. The rehearsal's app is named `TaskDeck Rehearsal` and has its own identifier, so
it never replaces the old TaskDeck, and its data goes to `~/Library/Application Support/TaskDeck
Rehearsal`, not to the old app's `~/Library/Application Support/TaskDeck`.

## A release: verify every file first

From the cutover on, the builds you keep come from a **release**: a `v*` tag you signed, built by
the `release` workflow, on the repository's **Releases** page (`cutover.md`). Before you use any
file of a release, check here, on the Mac, that it is what that workflow built from your signed tag
(SYNC.md §8). This checks **every** file of the release, the PC's and the phone's too. The
rehearsal's runs have no attestation; for them skip to step 1.

R1. In the repository's folder (`~/taskdeck`, `cutover.md` step 6), put the release's tag (for
    example `v2.0.0`) in place of `vX.Y.Z`. R1 to R6 run in **one Terminal window**: `TAG` and
    `COMMIT` are variables of that window, so in a new one run R1 again. Check the tag **before anything of the tag runs**: with
    `git` alone and the copy of the release key's line you keep outside the repository
    (`~/.taskdeck-signing/allowed_signers`, `cutover.md` step 8), never with a script of the
    repository (a tag's own script can print anything; security finding s1-1). Only then check it
    out:

<!-- verify-tag: begin -->
```sh
cd ~/taskdeck && TAG=vX.Y.Z && git fetch origin --tags &&
git -c gpg.format=ssh -c gpg.ssh.allowedSignersFile="$HOME/.taskdeck-signing/allowed_signers" verify-tag "$TAG" &&
git merge-base --is-ancestor "$TAG^{commit}" origin/day-planner && echo "on day-planner" &&
COMMIT="$(git rev-parse "$TAG^{commit}")" && echo "$COMMIT" &&
git checkout --detach "$TAG"
```

<!-- verify-tag: end -->

    The lines are one command joined by `&&`: it stops at the first check that fails, so nothing is
    checked out unless every check passed.

R2. Read what it printed. You should see `Good "git" signature for taskdeck-release with ED25519
    key SHA256:` and the release key's fingerprint you wrote on paper (`cutover.md` step 8, RELEASE
    KEY), then `on day-planner`, then the commit's 40 letters and digits. **Stop**, and check out
    nothing more, if `verify-tag` says anything else (`no signature found`, `Could not verify`,
    another key), if the fingerprint differs from the paper, or if `on day-planner` is missing.
    What the release workflow's own check and the attestation of R4 show is only that the workflow
    ran at that commit, not that you signed it: this step is what proves it.

R3. Download the release into a new folder, and check every file against `SHA256SUMS`. `gh` must
    be signed in (`cutover.md` step 6: `gh auth status` says `Logged in to github.com`); the
    lines are joined by `&&`, so nothing is checked in a folder that did not download:

```sh
gh auth status && mkdir ~/Downloads/taskdeck-$TAG &&
gh release download "$TAG" --repo TT-SAL/taskdeck --dir ~/Downloads/taskdeck-$TAG &&
cd ~/Downloads/taskdeck-$TAG &&
shasum -a 256 -c SHA256SUMS
```

You should see one line per file, each ending in `OK` (nine files: `TaskDeck.exe`,
`TaskDeck-macos.zip`, `TaskDeck-unsigned.apk`, three `taskdeck-recover-...`, three
`taskdeck-relay-...`). **Stop** at any `FAILED`, and at a gh message (not signed in: `gh auth
login`). GitHub's release page also lists two `Source code` entries of its
own: they are not downloaded and not used.

R4. Check each file's provenance: built by `.github/workflows/release.yml` from your tag's commit, on
    GitHub's own runners. First check that your `gh` is recent enough (the line this prints must
    not be empty; if it is, update gh from `cli.github.com` and **Stop** here):

```sh
gh attestation verify --help | grep -e --source-digest
```

Then:

```sh
for f in *; do
  gh attestation verify "$f" --repo TT-SAL/taskdeck \
    --signer-workflow TT-SAL/taskdeck/.github/workflows/release.yml \
    --source-ref "refs/tags/$TAG" --source-digest "$COMMIT" \
    --deny-self-hosted-runners || echo "STOP: $f did not verify"
done
```

You should see, for each of the ten files (`SHA256SUMS` too), `Verification succeeded!`. **Stop**
at any `STOP:` line: do not use that release; write which file. Read the lines above a `STOP:`
first: `unknown flag` means your gh is too old, and a login message means `gh auth login`; neither
is a failed attestation, but nothing is verified until it passes.

What you then use from that folder: `TaskDeck-macos.zip` here (R5), `TaskDeck.exe` on the PC
(`install-windows.md`, "A release"), `TaskDeck-unsigned.apk` for the phone (`install-android.md`,
"A release"). A release's Mac app is **`TaskDeck.app`** (`app.taskdeck.desktop`), not `TaskDeck
Rehearsal.app`, and keeps its data in `~/Library/Application Support/TaskDeck`: the old app's
folder, which is what the cutover wants.

R5. Sign and install the Mac's app, from `~/taskdeck` at the verified tag. First check that it is
    still at the tag and untouched (in a new window, put the tag in `TAG=vX.Y.Z` first):

```sh
cd ~/taskdeck && [ "$(git rev-parse HEAD)" = "$(git rev-parse "$TAG^{commit}")" ] && [ -z "$(git status --porcelain --untracked-files=no)" ] && echo "at $TAG, clean"
```

    You should see `at` and your tag. **Stop** otherwise. Then the signing identity: if you kept
    the rehearsal's `TaskDeck Local`, `bash scripts/release/mac-sign.sh status` shows it (still run
    from `~/taskdeck`); else do "Once: the signing identity" step 2 here, from `~/taskdeck`. Close
    the app first if it is running (an update). Sign and install, with the zip's SHA-256
    (`grep TaskDeck-macos.zip ~/Downloads/taskdeck-$TAG/SHA256SUMS`) in place of
    `PASTE_THE_SHA256_HERE`; the keychain's password is asked twice as in step 7:

```sh
bash scripts/release/mac-sign.sh sign ~/Downloads/taskdeck-$TAG/TaskDeck-macos.zip --sha256 PASTE_THE_SHA256_HERE
```

    You should see, in order: `SHA-256 matches`; `the release` and your tag, `signed by the release key,
    and its file` (from v2.0.2: the script checks the tag and the zip's attestation again, and signs
    the real app for nothing else); `bundle TaskDeck.app, app.taskdeck.desktop, arm64`;
    the `valid on disk` lines and `signed: designated =>`; `installed` (or `replaced`) and
    `.../Applications/TaskDeck.app`; two indented lines, `root:` and `data folder:`; and the last
    line `mac-sign: its data folder:` and the folder. That folder must end in
    `/Library/Application Support/TaskDeck`. **Stop** if it ends in anything else (`TaskDeck
    Rehearsal` included): do not start the app. (Step 7's `the rehearsal's data folder` and
    `STOP: the rehearsal's app` lines do not apply to a release: this script checks nothing for
    one, so the line above is your check.)

R6. Check the data folder once more, by itself, before the first start:

```sh
"$HOME/Applications/TaskDeck.app/Contents/MacOS/TaskDeck" --data-folder
```

    You should see `root: /Users/YOU/Library/Application Support/TaskDeck` and `data folder:` that
    folder and `/taskdeck_data`, with your own user name for `YOU`. **Stop** at any other folder.
    Do not start the app here on the first install: the first start is the cutover's (`cutover.md`
    step 27), and steps 7 to 9 are the rehearsal's. When this is an **update** (`cutover.md` part L
    step 41), the board is already on this Mac: start the app after R6 and check that it opens
    with `● synced` in the top bar and your board's tasks, and the same `TaskDeck.app` root as
    before.

## Once: the signing identity

1. Go to the repository (the rehearsal's copy; for a release see R5):

```sh
cd ~/taskdeck-rehearsal
```

2. Make the identity. **Read this first:** `security` asks for a **new password for the signing
   keychain**, twice (not your login password: a long, new one, kept in your password manager; never
   in the report). Then macOS opens a **window** asking to let `codesign` use the key: type that
   keychain's password and click **Allow**, never **Always Allow**. That is all: three times the same
   new password (twice at the terminal, once in the window); the script numbers them "1 of 2" and
   "2 of 2". It should not need your **login password**; if it asks for it, that is for a trust
   setting for code signing only. Run:

```sh
bash scripts/release/mac-sign.sh identity
```

You should see lines starting `mac-sign:`, ending with `made "TaskDeck Local" in` and a file
`taskdeck-signing.keychain-db`, `locked now`, then `SHA-1` and `SHA-256` and 40 and 64 hex digits.
**Write the SHA-256 on paper** (it is public, but keep it with your notes, not in the report).
If it says `exists`, the identity was made before: skip to step 3. **Stop** at any other error.

3. Check:

```sh
bash scripts/release/mac-sign.sh status
```

You should see the two fingerprints from step 2 and `signing keychain` with `locked`.

## Each build: download, check, sign, install

4. In the browser, open the run (`README.md`, "The words"). Under **Artifacts** download
   `taskdeck-macos`. Your browser may unzip it into a folder `taskdeck-macos` in Downloads; if it
   did not, double-click the zip. Inside are `TaskDeck-Rehearsal-macos.zip` and `SHA256SUMS`. **Do
   not open `TaskDeck-Rehearsal-macos.zip`**: the script opens it.

5. On the run's **summary page**, under `taskdeck-macos`, find the SHA-256 listed for
   `TaskDeck-Rehearsal-macos.zip` and copy it (64 letters and digits).

6. Check the file:

```sh
shasum -a 256 ~/Downloads/taskdeck-macos/TaskDeck-Rehearsal-macos.zip
```

You should see the same 64 letters and digits as on the page. **Stop** if they differ.

7. Sign and install it. Put the page's value in place of `PASTE_THE_SHA256_HERE` (the script checks
   it again). Close the app first if it is running (an update). `security` asks for the **signing
   keychain's password**; then the macOS window "codesign wants to sign using key" asks again:
   type it and click **Allow**, never **Always Allow**. Twice in all, the same password, numbered
   "1 of 2" and "2 of 2":

```sh
bash scripts/release/mac-sign.sh sign ~/Downloads/taskdeck-macos/TaskDeck-Rehearsal-macos.zip --sha256 PASTE_THE_SHA256_HERE
```

You should see, in order: `SHA-256 matches`; `bundle TaskDeck Rehearsal.app,
app.taskdeck.desktop.rehearsal, arm64`; a few indented lines with `valid on disk`; `signed:
designated =>` and the identifier and certificate; `installed` (or `replaced`) and
`.../Applications/TaskDeck Rehearsal.app` in your own home folder; two indented lines, `root:` and
`data folder:`; and the last line `the rehearsal's data folder:`. That `root:` must end in
`/Library/Application Support/TaskDeck Rehearsal`.

**Stop** if the last line is `STOP: the rehearsal's app would use ... not a folder named TaskDeck
Rehearsal`: do not start the app; write the `root:` line in the report. Also **Stop** at `is running:
quit it` (quit the app and run it again; nothing was changed) and at any other error.

8. (The rehearsal's app; a release has R6.) Check the data folder once more, by itself, before the
   first start (this starts nothing and creates nothing):

```sh
"$HOME/Applications/TaskDeck Rehearsal.app/Contents/MacOS/TaskDeck" --data-folder
```

You should see:

```
root: /Users/YOU/Library/Application Support/TaskDeck Rehearsal
data folder: /Users/YOU/Library/Application Support/TaskDeck Rehearsal/taskdeck_data
```

with your own user name for `YOU`. **Stop** if a line names `/TaskDeck/` without `Rehearsal` (that is
the old app's folder) or any other folder.

9. (The rehearsal's app.) Start it: in Finder open the folder `Applications` inside your home folder, and double-click
   **TaskDeck Rehearsal**. The first time macOS may say it **cannot verify** the app. That is
   expected for a build you signed yourself. If it shows, open **System Settings, Privacy &
   Security**, scroll to the message about "TaskDeck Rehearsal", click **Open Anyway**, and confirm
   with your password. **Stop** if the app does not open after that, and write what macOS says.

   You should see TaskDeck open with an empty board.

## Update

An update of the rehearsal's app is steps 4 to 9 again with the new run (after the cutover, an update
is a release: R1 to R6). **Quit the app first.** `mac-sign.sh sign`
replaces only the same app (`app.taskdeck.desktop.rehearsal`), only when it is not running, and
signs it with the **same** TaskDeck Local identity, so the Keychain's key still belongs to it.

An update keeps: the data folder (`~/Library/Application Support/TaskDeck Rehearsal`) and the
Keychain's key (the item `TaskDeck storage key`), so you stay paired.

**A release update in one command (from v2.0.1 on).** `scripts/release/update-mac.sh` does R1 to R6
here and the phone's "A release" R1, R2 and step 11 (`install-android.md`), in that order, and
stops at the first check that fails. Run it in `~/taskdeck` **at the release you verified last
time**, with the release key's fingerprint from your paper (`cutover.md` step 8), and the phone at
hand, signed in to GitHub in its browser (no cable: the phone's app comes through a draft release
that only you see):

```sh
cd ~/taskdeck && bash scripts/release/update-mac.sh vX.Y.Z --fingerprint SHA256:PASTE_FROM_PAPER
```

It verifies the tag with `git` alone and your own `~/.taskdeck-signing/allowed_signers` before
anything of the new tag runs (the copy of the script that runs is the last verified release's,
which you reviewed with it), checks the tag out, downloads the release, checks every file's
SHA-256 and provenance, quits TaskDeck, signs and installs `TaskDeck.app` (the keychain's password,
and macOS's window: **Allow**, never "Always Allow"), checks its data folder, signs the APK (the
release key's password) and puts it in a **draft release** on GitHub, which only you can see
(`scripts/release/phone-draft.sh`): it prints the draft's link; open it on the phone, tap
`TaskDeck-signed.apk` under Assets, then **Install** (`install-android.md` step 11), and press
Enter on the Mac, which deletes the draft. Android installs it over TaskDeck only if your release
key signed it, so the app keeps its board and its pairing. It prints the SHA-256 of `TaskDeck.exe`
for the PC (`install-windows.md`, "A release"). `--cable` installs the phone's app with
`adb install -r` instead (the phone on its cable with USB debugging on; `--adb <path>` names the
`adb`); `--no-phone` skips the phone; `--verify-only` stops after the tag (R1, R2). Every line it prints
that starts `update: STOP:` means what **Stop** means in these runbooks.

The update **to** v2.0.1 is the exception: `~/taskdeck` at v2.0.0 has no such script, so do R1
and R2 by hand first; then, at the verified v2.0.1, run the command above with `v2.0.1` (it
verifies the tag again, which does no harm).

After an update, TaskDeck reads its key in the Keychain **without asking**: to the Keychain, a build
signed with the same TaskDeck Local identity is the same app (measured on a Mac in CI: the next build
read the key with no prompt, and a build signed by another identity was refused). **If macOS ever
asks** whether TaskDeck may use "TaskDeck storage key", that build was not signed with your
identity: click **Deny**, quit the app, and write it in the report.

## What never to do

- Never click **Always Allow** in a Keychain or signing window.
- Never make a second identity "TaskDeck Local" or sign a build with anything else: macOS would then
  treat the app as a stranger to its old key, and the Mac would have to pair again.
- Never start the old TaskDeck during the rehearsal, and never run the rehearsal's app with
  `TASKDECK_HOME` set.
- Never delete `~/Library/Application Support/TaskDeck Rehearsal` while the board is not on another
  device: it is the board.

# Installing and updating the phone app

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

The run's build for the phone is **unsigned**: a phone refuses it. You sign it on the Mac with your
own **release key**, which you make once. Every later build must be signed with the **same** key,
or the phone refuses the update. The key never leaves the Mac and never goes in the repository.

Everything below runs on **the Mac, in Terminal**, except where it says the phone. Steps 1 to 14
(the rehearsal) run in the rehearsal's copy of the repository (`~/taskdeck-rehearsal`, made in
`rehearsal.md` step 7). "A release" runs only in `~/taskdeck`, at the tag that `install-macos.md` R1
verified: the signing script receives your key's password, so it must be the verified one.

## Once: the tools

1. Go to the repository (the rehearsal's copy; for a release see "A release"):

```sh
cd ~/taskdeck-rehearsal
```

2. Check that a JDK (Java 17 or later) is installed:

```sh
java -version
```

You should see `version "17` or a higher number. If it says there is no Java, install a JDK
(Temurin 21 from `adoptium.net`), open a new Terminal window, and run it again. **Stop** if it still
fails.

3. Install Android's signing tools (a few minutes, a download of about 65 MB on Linux and 80 MB on
   the Mac):

```sh
bash scripts/release/apk-sign.sh tools
```

You should see `JDK` and a number, then Google's licence address and `type y and press Return to
accept`: read it, type `y` and press Return. Then `downloading` the build-tools archive from
`dl.google.com`, `SHA-256 matches the pinned` and a line of 64 letters and digits, `every pinned
file inside matches`, and at the end `tools ready:` and a folder. **Stop** if it says the SHA-256 is
not the pinned one: nothing is installed; write the message in the report. If you run this again
later it says the tools match the pinned SHA-256s; that is fine. (The archive's SHA-256 and the
SHA-256 of each file the signing runs are written in the script itself; every `sign` checks the
files again before it asks for the key's password, and `sign` also compares the signed APK with the
unsigned one. An older folder made by Android's `sdkmanager` is accepted if its files match, and
replaced by the pinned archive if they do not.)

## Once: the release key

4. Make the key. It asks for a password **three times** (twice to set it, once to read the
   certificate's fingerprint). Choose a long one and keep it in your password manager; **never
   write it in the report**:

```sh
bash scripts/release/apk-sign.sh keygen
```

You should see `making the release key in` and `/.taskdeck-signing/taskdeck-release.p12`, the
password prompts, then `its certificate's SHA-256` and a line of 64 letters and digits, and then a
note to back the key up. **Stop** if it says the file exists or that the place is not allowed (it
refuses folders inside a git repository and synced folders such as iCloud, OneDrive, Dropbox). If
the third password is mistyped, it says `keytool -exportcert failed` and removes the new key
(nothing was signed with it): run `keygen` again.

5. **Back the key up now:** copy `~/.taskdeck-signing/taskdeck-release.p12` **and**
   `~/.taskdeck-signing/taskdeck-release.p12.sha256` to a second place that is **encrypted** (an
   encrypted USB stick or disk image), and keep the password apart from it, **in your password
   manager only** (never on the paper you shred at the end of the rehearsal). A lost key means no
   update can ever be installed over the app: the phone would have to uninstall it, and its data
   with it. Write the key's SHA-256 (step 4's long line; it is public) on paper too: it is the
   check of every later build, and it must outlive the rehearsal's paper. To restore the key on a
   new Mac, copy both files back to `~/.taskdeck-signing/`; if only the `.p12` survived, write
   the paper's SHA-256 into the second file (`printf '%s\n' THE_64_CHARACTERS
   >~/.taskdeck-signing/taskdeck-release.p12.sha256`): `sign` refuses a signer that is not that
   value, so a wrong line cannot sign.

6. Check:

```sh
bash scripts/release/apk-sign.sh status
```

You should see `keystore:` and the file with `-rw-------`, `certificate SHA-256:` the same long
line as in step 4, and `this is the default place`.

## Each build: download, check, sign

7. In the browser, open the run (`README.md`, "The words"). On the run's page, under **Artifacts**,
   download `taskdeck-android-unsigned`. Your browser may unzip it into a folder in Downloads; if
   it did not, double-click the zip. You get a folder with `TaskDeck-unsigned.apk` and
   `SHA256SUMS`, and it must be named exactly `taskdeck-android-unsigned` (not `... 2`): **Stop**
   and move the older folder away if it is not (step 14).

8. On the run's **summary page**, find the SHA-256 listed for `TaskDeck-unsigned.apk` under
   `taskdeck-android-unsigned`. Copy it (64 letters and digits).

9. Check the file against it:

```sh
shasum -a 256 ~/Downloads/taskdeck-android-unsigned/TaskDeck-unsigned.apk
```

You should see the same 64 letters and digits as on the page. **Stop** if they differ: do not use
the file.

10. Sign it. Again put the copied value in place of `PASTE_THE_SHA256_HERE` (the script checks it
    itself, a second time). It asks for the key's password once:

```sh
bash scripts/release/apk-sign.sh sign ~/Downloads/taskdeck-android-unsigned/TaskDeck-unsigned.apk --sha256 PASTE_THE_SHA256_HERE
```

You should see, in order: `SHA-256 matches`, `package app.taskdeck.phone`, `unsigned`, `aligned`,
the password prompt, `the signed APK holds the unsigned APK's entries, byte for byte`, `signed and
verified: the signer is` and your key's SHA-256 from step 4 (the same line), `signed APK:` and a path ending in `TaskDeck-signed.apk`, and `its SHA-256:`, then a blank line and
`Install it over the app with:  adb install -r` and the path of the signed file: that last line
is the successful end, not an error. Before the password prompt it says `apksigner asks for the
keystore's password`, and apksigner asks `Keystore password for signer #1:`. A file
`TaskDeck-signed.apk.idsig` beside it is harmless; ignore it.
**Stop** if you see anything else; if it says `not the build the run lists; nothing signed`, you
downloaded another build than the page lists. If it says a build-tools file has a SHA-256 that is
not the pinned one, it stopped **before** the password prompt: do not type the password anywhere;
remove the folder it names and run step 3 again, and write the message in the report. If it says
the signed APK is not the unsigned APK plus its signature, it deleted the output: do not install
anything; write the message in the report.

## A release

From the cutover on, the phone's APK comes from a **release** (`cutover.md`), verified on the Mac
first: do `install-macos.md`, "A release: verify every file first" (steps R1 to R4). A rehearsal
run skips this section and goes on to step 11. Then sign it with the same release key (steps 4 to
6 are once only; reuse the rehearsal's key if you kept it; if `bash scripts/release/apk-sign.sh
status` prints `keystore: none at`, you have no key: do steps 4 to 6 now, and a phone that holds
an app signed by another key uninstalls it first, since it holds no real data yet).

Sign **only from `~/taskdeck`, at the tag R1 checked out**: never from `~/taskdeck-rehearsal` (it
may be gone, or an older commit whose `apk-sign.sh` nothing verified, and that script receives the
key's password), and not from the folder R3 left you in. Each block below goes to `~/taskdeck`
itself and sets `TAG` itself, so it works in any Terminal window: put the release's tag (for the
cutover `v2.0.0`) in place of `vX.Y.Z`, in both.

R1. Check that `~/taskdeck` is at the tag and untouched, and show the APK's SHA-256 from the
    verified list:

```sh
cd ~/taskdeck && TAG=vX.Y.Z && [ "$(git rev-parse HEAD)" = "$(git rev-parse "$TAG^{commit}")" ] && [ -z "$(git status --porcelain --untracked-files=no)" ] && echo "at $TAG, clean" && grep ' TaskDeck-unsigned.apk$' ~/Downloads/taskdeck-$TAG/SHA256SUMS
```

You should see `at`, your tag and `clean`, then 64 letters and digits and `TaskDeck-unsigned.apk`.
**Stop** otherwise.

R2. Sign it, with that value in place of `PASTE_THE_SHA256_HERE`:

```sh
cd ~/taskdeck && TAG=vX.Y.Z && bash scripts/release/apk-sign.sh sign ~/Downloads/taskdeck-$TAG/TaskDeck-unsigned.apk --sha256 PASTE_THE_SHA256_HERE
```

You should see what step 10 says; the signed file is
`~/Downloads/taskdeck-$TAG/TaskDeck-signed.apk`. Install it with steps 11 to 13, using that path
(with the tag typed in) in place of `~/Downloads/taskdeck-android-unsigned/TaskDeck-signed.apk`.

## Install on the phone

Before the first install on a **Samsung** phone: open **Settings, Security and privacy, Auto
Blocker** and turn it **off**. Turn it **on again** right after the install (step 13). Without that
Samsung refuses the install.

11. Get the signed file onto the phone. Pick one. From January 2027 Android may refuse to install
    an app from a developer that is not registered with it, except by `adb install -r` (SYNC.md
    §8: register the app and its certificate on a free limited-distribution account before then,
    and the ways without a cable keep working). Never turn on **Advanced Protection** on the phone
    before you have installed once with `adb`.

    - Without a cable, through GitHub (v2.0.1): the signed file goes to a **draft release** that
      only you see, and the phone downloads it, signed in to GitHub in its browser. On the Mac:

```sh
cd ~/taskdeck && TAG=vX.Y.Z && bash scripts/release/phone-draft.sh $TAG ~/Downloads/taskdeck-$TAG/TaskDeck-signed.apk
```

    It prints the draft's link. On the phone open it (or the repository's **Releases**), tap
    `TaskDeck-signed.apk` under **Assets**, and when it has downloaded, tap it and **Install**.
    Allow the browser to **install unknown apps** when the phone asks (once). If Play Protect says
    the app is not checked, tap **Install anyway** (this is your own build). Then press Enter on
    the Mac: the draft is deleted. Android installs it over TaskDeck only if your release key
    signed it, so nobody can put another app in its place. `update-mac.sh` does this for you.

    - With a cable and `adb`: download **SDK Platform-Tools for Mac** from `developer.android.com`
      and unzip it (double-click it) in Downloads, so you have a folder `~/Downloads/platform-tools`
      (`adb` is not on your PATH, so the commands name it in full). In the phone's developer
      options turn on USB debugging, allow the Mac when the phone asks, and run:

```sh
~/Downloads/platform-tools/adb devices
~/Downloads/platform-tools/adb install -r ~/Downloads/taskdeck-android-unsigned/TaskDeck-signed.apk
```

    `adb devices` should list your phone as `device` (not `unauthorized`: allow the Mac on the
    phone). You should see `Success`.

    - Without `adb`: copy `TaskDeck-signed.apk` to the phone by a cable (Android File Transfer, or
      the phone's own USB mode "File transfer") or by any private way you trust. On the phone open
      the **Files** app, find the file, and tap it. Allow the Files app to **install unknown apps**
      when the phone asks (once), and tap **Install**. If Play Protect says the app is not checked,
      tap **Install anyway** (this is your own build).

12. Open **TaskDeck** on the phone. You should see an empty day and, in the top line, "Not synced
    — this phone is not paired". It uses its own data on the phone; nothing is shared yet.

13. On a Samsung phone, turn **Auto Blocker** back **on**. If you used `adb`: in the phone's
    **Developer options** choose **Revoke USB debugging authorizations**, then turn **Developer
    options** off (check the words).

## Updating

14. **In the rehearsal** (a build of a run): first move the previous build away, so that nothing old
    is picked up (Finder would name a new unzip `... 2`, and step 9 would hash the old file):

```sh
OLD=~/Downloads/old-android-builds/$(date +%Y%m%d-%H%M%S) && mkdir -p "$OLD" && mv ~/Downloads/taskdeck-android-unsigned* "$OLD"/
```

    Then do steps 7 to 10 with the new run, and 11 again. **From the cutover on, never sign a
    build of a run**: a run on `day-planner` is not built from a signed tag, but its APK is the
    same app (`app.taskdeck.phone`), so the phone would take it. Do `install-macos.md` R1 to R4 with
    the new tag, then "A release" R1 and R2 above, then step 11 with R2's path. In both cases use
    the draft release, `adb install -r` or the file opened on the phone (step 11); **the same
    release key** signs every build. You should see `Success` (or the phone says "Updated"), and
    the app **keeps its board and its pairing**. If you used `adb`, do step 13's last sentence
    again. From v2.0.1 on, a release's update of the phone is part of one command on the Mac,
    through the draft release unless you give `--cable`: `install-macos.md`, "Update", "A release
    update in one command".

## What never to do

- **Never uninstall the phone app while it has data that is on no other device.** Uninstalling
  deletes the board on the phone and the keys it holds in the phone's Keystore; the app can then
  only pair again from another device.
- **Never sign or install a build of a run** once the phone holds the real board: only a release you
  verified (`install-macos.md` R1 to R4).
- **Never sign an update with another key.** If the phone says the update conflicts with the
  installed app, or the install fails with `INSTALL_FAILED_UPDATE_INCOMPATIBLE`, you used another key:
  **Stop**, do not uninstall, and write it in the report. Step 10 shows the signing key's SHA-256: it must be the line you wrote on paper in step 5, every
  time. (`apk-sign.sh` only checks the APK against the key file it was given; it cannot know that an
  earlier build used another key.)
- **Never lose the key or its password,** and never put the key in a repository, a cloud folder, an
  email, a screenshot or the report.

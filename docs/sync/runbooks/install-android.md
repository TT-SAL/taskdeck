# Installing and updating the phone app

Written for the builds of `day-planner` from commit `2902aa2` on (TT-SAL/taskdeck#76, "release: the signing scripts").

The run's build for the phone is **unsigned**: a phone refuses it. You sign it on the Mac with your
own **release key**, which you make once. Every later build must be signed with the **same** key,
or the phone refuses the update. The key never leaves the Mac and never goes in the repository.

Everything below runs on **the Mac, in Terminal**, in the repository's folder (`~/taskdeck-rehearsal`,
made in `rehearsal.md` step 7), except where it says the phone.

## Once: the tools

1. Go to the repository:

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
refuses folders inside a git repository and synced folders such as iCloud, OneDrive, Dropbox).

5. **Back the key up now:** copy `~/.taskdeck-signing/taskdeck-release.p12` to a second place that
   is **encrypted** (an encrypted USB stick or disk image), and keep the password apart from it
   (paper, or the password manager). A lost key means no update can ever be installed over the app:
   the phone would have to uninstall it, and its data with it. Write the key's SHA-256 (step 4's
   long line) on paper too.

6. Check:

```sh
bash scripts/release/apk-sign.sh status
```

You should see `keystore:` and the file with `-rw-------`, `certificate SHA-256:` the same long
line as in step 4, and `this is the default place`.

## Each build: download, check, sign

7. In the browser, open the run (`README.md`, "The words"). On the run's page, under **Artifacts**,
   download `taskdeck-android-unsigned`, and unzip it (double-click it in Finder). You get a folder
   with `TaskDeck-unsigned.apk` and `SHA256SUMS`.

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
verified: the signer is` and your key's SHA-256 from step 4 (the same line), `signed APK:` and a path ending in `TaskDeck-signed.apk`, and `its SHA-256:`. A file `TaskDeck-signed.apk.idsig` beside it is harmless; ignore it.
**Stop** if you see anything else; if it says `not the build the run lists; nothing signed`, you
downloaded another build than the page lists. If it says a build-tools file has a SHA-256 that is
not the pinned one, it stopped **before** the password prompt: do not type the password anywhere;
remove the folder it names and run step 3 again, and write the message in the report. If it says
the signed APK is not the unsigned APK plus its signature, it deleted the output: do not install
anything; write the message in the report.

## A release

From the cutover on, the phone's APK comes from a **release** (`cutover.md`), verified on the Mac
first: do `install-macos.md`, "A release: verify every file first" (steps R1 to R4). Then sign it
with the same release key (steps 4 to 6 are once only; reuse the rehearsal's key if you kept it):

R1. Show the APK's SHA-256 from the verified list:

```sh
grep ' TaskDeck-unsigned.apk$' ~/Downloads/taskdeck-$TAG/SHA256SUMS
```

R2. Sign it, with that value in place of `PASTE_THE_SHA256_HERE`:

```sh
bash scripts/release/apk-sign.sh sign ~/Downloads/taskdeck-$TAG/TaskDeck-unsigned.apk --sha256 PASTE_THE_SHA256_HERE
```

You should see what step 10 says; the signed file is
`~/Downloads/taskdeck-$TAG/TaskDeck-signed.apk`. Install it with steps 11 to 13, using that path.

## Install on the phone

Before the first install on a **Samsung** phone: open **Settings, Security and privacy, Auto
Blocker** and turn it **off**. Turn it **on again** right after the install (step 13). Without that
Samsung refuses the install.

11. Get the signed file onto the phone. Pick one:

    - With a cable and `adb` (Android's platform-tools, from `developer.android.com`): in the phone's
      developer options turn on USB debugging, allow the Mac when the phone asks, and run:

```sh
adb install -r ~/Downloads/taskdeck-android-unsigned/TaskDeck-signed.apk
```

    You should see `Success`.

    - Without `adb`: copy `TaskDeck-signed.apk` to the phone by a cable (Android File Transfer, or
      the phone's own USB mode "File transfer") or by any private way you trust. On the phone open
      the **Files** app, find the file, and tap it. Allow the Files app to **install unknown apps**
      when the phone asks (once), and tap **Install**. If Play Protect says the app is not checked,
      tap **Install anyway** (this is your own build).

12. Open **TaskDeck** on the phone. You should see an empty day and, in the top line, "Not synced
    — this phone is not paired". It uses its own data on the phone; nothing is shared yet.

13. On a Samsung phone, turn **Auto Blocker** back **on**.

## Updating

14. Do steps 7 to 10 with the new run, and 11 again. Use `adb install -r` or open the file on the
    phone; **the same release key** signs every build. You should see `Success` (or the phone says
    "Updated"), and the app **keeps its board and its pairing**.

## What never to do

- **Never uninstall the phone app while it has data that is on no other device.** Uninstalling
  deletes the board on the phone and the keys it holds in the phone's Keystore; the app can then
  only pair again from another device.
- **Never sign an update with another key.** If the phone says the update conflicts with the
  installed app, or the install fails with `INSTALL_FAILED_UPDATE_INCOMPATIBLE`, you used another key:
  **Stop**, do not uninstall, and write it in the report. Step 10 shows the signing key's SHA-256: it must be the line you wrote on paper in step 5, every
  time. (`apk-sign.sh` only checks the APK against the key file it was given; it cannot know that an
  earlier build used another key.)
- **Never lose the key or its password,** and never put the key in a repository, a cloud folder, an
  email, a screenshot or the report.

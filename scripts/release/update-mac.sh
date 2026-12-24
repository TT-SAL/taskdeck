#!/bin/bash
# A release update from the Mac in one command (cutover.md part L step 41; the owner's item E of
# v2.0.1, about fifteen minutes): the signed tag verified with git alone and checked out, the
# release downloaded, every file's SHA-256 and provenance checked, the Mac app signed and
# installed, the phone's APK signed and handed to the phone: by default through a draft release on
# GitHub that only the owner sees, opened on the phone (phone-draft.sh; no cable, v2.0.1), or with
# adb over USB (--cable). It runs, in order, install-macos.md R1 to R6 and install-android.md
# "A release" R1, R2 and step 11, and stops at the first check that fails. The PC's TaskDeck.exe is
# checked with the rest; install it on the PC (install-windows.md, "A release").
#
#   bash scripts/release/update-mac.sh vX.Y.Z [--fingerprint SHA256:...] [--verify-only]
#                                            [--no-phone] [--cable] [--adb <path>]
#
# Run it in ~/taskdeck at the release you verified last time: its copy of this script is the one
# you reviewed with that release, never the new tag's. Nothing of the new tag runs before
# `git verify-tag`, with your own ~/.taskdeck-signing/allowed_signers outside the repository,
# has passed and its key's fingerprint matched your paper (security finding s1-1). The script
# runs from a copy of itself in a temporary folder, so checking the tag out cannot change it
# mid-run. After that it runs the verified tag's own mac-sign.sh and apk-sign.sh, as the
# runbooks do.
#
#   --fingerprint   the release key's fingerprint from your paper (cutover.md step 8): compared
#                   for you; without it you are shown git's and asked to type yes
#   --verify-only   stop once the tag is verified and checked out (R1 and R2)
#   --no-phone      the Mac app only
#   --cable         the phone by USB with adb, instead of the draft release on GitHub
#   --adb <path>    the adb to use, with --cable (default: adb on PATH, else
#                   ~/Downloads/platform-tools/adb); it implies --cable
#
# What it asks of you: the fingerprint (unless given), the signing keychain's password and
# macOS's "codesign wants to sign" window (mac-sign.sh), the release key's password
# (apk-sign.sh), and on the phone to install the app from the draft's link (or, with --cable, to
# allow the Mac for USB debugging). Plain bash that runs
# under macOS's own /bin/bash 3.2.
set -euo pipefail

if [ -z "${TD_UPDATE_COPY:-}" ]; then
    copy="$(mktemp "${TMPDIR:-/tmp}/taskdeck-update.XXXXXX")"
    cp "$0" "$copy"
    TD_UPDATE_COPY="$copy" exec /bin/bash "$copy" "$@"
fi
trap 'rm -f "$TD_UPDATE_COPY"' EXIT

REPO_SLUG="TT-SAL/taskdeck"
SIGNERS="$HOME/.taskdeck-signing/allowed_signers"
die() { echo "update: STOP: $*" >&2; exit 1; }
say() { echo "update: $*"; }
step() { printf '\n==== update: %s ====\n' "$*"; }
usage() {
    echo "usage: bash scripts/release/update-mac.sh vX.Y.Z [--fingerprint SHA256:...] [--verify-only] [--no-phone] [--cable] [--adb <path>]" >&2
    exit 2
}

main() {
    local tag="" fingerprint="" verify_only=0 phone=1 cable=0 adb=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --fingerprint) [ $# -ge 2 ] || usage; fingerprint="$2"; shift 2 ;;
            --verify-only) verify_only=1; shift ;;
            --no-phone) phone=0; shift ;;
            --cable) cable=1; shift ;;
            --adb) [ $# -ge 2 ] || usage; adb="$2"; cable=1; shift 2 ;;
            v[0-9]*) [ -z "$tag" ] || usage; tag="$1"; shift ;;
            *) usage ;;
        esac
    done
    case "$tag" in
        v[0-9]*.[0-9]*.[0-9]*) ;;
        *) usage ;;
    esac

    step "1. the tag $tag, with git alone (install-macos.md R1, R2)"
    git rev-parse --git-dir >/dev/null 2>&1 || die "run this in the repository's folder, ~/taskdeck"
    [ -f "$SIGNERS" ] || die "no $SIGNERS: the copy of the release key's line (cutover.md step 8)"
    [ -z "$(git status --porcelain --untracked-files=no)" ] || die "this checkout has changes: it must be the release you verified last time, untouched"
    git fetch -q origin --tags || die "git fetch failed"
    local verified
    if ! verified="$(git -c gpg.format=ssh -c gpg.ssh.allowedSignersFile="$SIGNERS" verify-tag "$tag" 2>&1)"; then
        printf '%s\n' "$verified" >&2
        die "the tag $tag is not signed by the release key in $SIGNERS; nothing was checked out"
    fi
    printf '%s\n' "$verified"
    local seen
    seen="$(printf '%s\n' "$verified" | grep -o 'SHA256:[A-Za-z0-9+/=]*' | head -1 || true)"
    [ -n "$seen" ] || die "git named no key fingerprint"
    if [ -n "$fingerprint" ]; then
        [ "$seen" = "$fingerprint" ] || die "the key is $seen, not the $fingerprint you gave"
        say "the release key's fingerprint is the one you gave: $seen"
    else
        printf 'update: is %s the RELEASE KEY on your paper (cutover.md step 8)? Type yes: ' "$seen"
        local answer=""
        read -r answer || true
        [ "$answer" = yes ] || die "not confirmed"
    fi
    git merge-base --is-ancestor "$tag^{commit}" origin/day-planner || die "the tag's commit is not on day-planner"
    local commit
    commit="$(git rev-parse "$tag^{commit}")"
    git -c advice.detachedHead=false checkout -q --detach "$tag"
    say "at $tag, $commit, on day-planner, signed by the release key"
    [ "$verify_only" = 0 ] || return 0

    local dir="$HOME/Downloads/taskdeck-$tag"
    step "2. the release's files (R3)"
    command -v gh >/dev/null || die "gh is needed (cutover.md step 6)"
    gh auth status >/dev/null 2>&1 || die "gh is not signed in: gh auth login"
    gh attestation verify --help 2>/dev/null | grep -q -e --source-digest || die "your gh is too old for --source-digest: update it from cli.github.com"
    if [ -e "$dir" ]; then
        local aside
        aside="$HOME/Downloads/old-taskdeck-releases/$tag-$(date +%Y%m%d-%H%M%S)"
        mkdir -p "$(dirname "$aside")" && mv "$dir" "$aside"
        say "an earlier download moved aside to $aside"
    fi
    mkdir -p "$dir"
    gh release download "$tag" --repo "$REPO_SLUG" --dir "$dir" || die "the download failed"
    (cd "$dir" && shasum -a 256 -c SHA256SUMS) || die "a file does not match SHA256SUMS"
    local f listed=0 present=0
    for f in TaskDeck.exe TaskDeck-macos.zip TaskDeck-unsigned.apk; do
        [ -f "$dir/$f" ] || die "the release has no $f"
    done
    listed="$(wc -l <"$dir/SHA256SUMS" | tr -d ' ')"
    present="$(find "$dir" -type f ! -name SHA256SUMS | wc -l | tr -d ' ')"
    [ "$listed" = "$present" ] || die "SHA256SUMS lists $listed files and the folder holds $present"

    step "3. each file's provenance (R4)"
    for f in "$dir"/*; do
        gh attestation verify "$f" --repo "$REPO_SLUG" \
            --signer-workflow "$REPO_SLUG/.github/workflows/release.yml" \
            --source-ref "refs/tags/$tag" --source-digest "$commit" \
            --deny-self-hosted-runners >/dev/null || die "$(basename "$f") did not verify: do not use this release"
        say "provenance verified: $(basename "$f")"
    done

    step "4. the Mac app (R5, R6)"
    [ "$(git rev-parse HEAD)" = "$commit" ] && [ -z "$(git status --porcelain --untracked-files=no)" ] || die "the checkout moved"
    local app="$HOME/Applications/TaskDeck.app"
    if pgrep -x TaskDeck >/dev/null 2>&1; then
        say "quitting TaskDeck"
        osascript -e 'tell application "TaskDeck" to quit' >/dev/null 2>&1 || true
        local n=0
        while pgrep -x TaskDeck >/dev/null 2>&1; do
            n=$((n + 1))
            [ "$n" -le 30 ] || die "TaskDeck is still running: quit it, then run this again"
            sleep 1
        done
    fi
    local zip_sha signed
    zip_sha="$(awk '$2 == "TaskDeck-macos.zip" || $2 == "*TaskDeck-macos.zip" { print $1 }' "$dir/SHA256SUMS")"
    signed="$(bash scripts/release/mac-sign.sh sign "$dir/TaskDeck-macos.zip" --sha256 "$zip_sha" | tee /dev/stderr)" || die "mac-sign.sh failed"
    case "$(printf '%s\n' "$signed" | tail -1)" in
        "mac-sign: its data folder: $HOME/Library/Application Support/TaskDeck") ;;
        *) die "the app's data folder is not $HOME/Library/Application Support/TaskDeck: do not start it" ;;
    esac
    "$app/Contents/MacOS/TaskDeck" --data-folder | grep -qx "root: $HOME/Library/Application Support/TaskDeck" \
        || die "$app --data-folder names another folder: do not start it"
    say "the Mac app is installed and uses $HOME/Library/Application Support/TaskDeck"

    if [ "$phone" = 1 ]; then
        step "5. the phone (install-android.md, A release R1, R2, step 11)"
        local apk_sha
        apk_sha="$(awk '$2 == "TaskDeck-unsigned.apk" || $2 == "*TaskDeck-unsigned.apk" { print $1 }' "$dir/SHA256SUMS")"
        bash scripts/release/apk-sign.sh sign "$dir/TaskDeck-unsigned.apk" --sha256 "$apk_sha" || die "apk-sign.sh failed"
        [ -f "$dir/TaskDeck-signed.apk" ] || die "no $dir/TaskDeck-signed.apk"
        if [ "$cable" = 0 ]; then
            bash scripts/release/phone-draft.sh "$tag" "$dir/TaskDeck-signed.apk" || die "phone-draft.sh failed"
            say "the phone app is updated; it keeps its board and its pairing"
        else
            if [ -z "$adb" ]; then
                adb="$(command -v adb || echo "$HOME/Downloads/platform-tools/adb")"
            fi
            [ -x "$adb" ] || die "no adb at $adb: unzip Google's SDK Platform-Tools into ~/Downloads, or give --adb"
            say "on a Samsung phone, turn Auto Blocker off now (Settings, Security and privacy)"
            local tries=0 devices
            while :; do
                devices="$("$adb" devices | awk 'NR > 1 && $2 == "device"' | wc -l | tr -d ' ')"
                [ "$devices" != 1 ] || break
                tries=$((tries + 1))
                [ "$tries" -le 3 ] || die "adb sees $devices phones ready; it needs exactly one"
                printf 'update: connect the phone with USB debugging on, allow this Mac on it, then press Enter: '
                read -r _ || true
            done
            "$adb" install -r "$dir/TaskDeck-signed.apk" | tee /dev/stderr | grep -q '^Success' || die "adb install failed"
            say "the phone app is updated; it keeps its board and its pairing"
            say "now on the phone: Developer options, Revoke USB debugging authorizations, then Developer options off; on a Samsung phone, Auto Blocker back on"
        fi
    fi

    step "done"
    say "the PC: install $dir/TaskDeck.exe with install-windows.md, \"A release\"; its SHA-256:"
    awk '$2 == "TaskDeck.exe" || $2 == "*TaskDeck.exe" { print "  " $1 }' "$dir/SHA256SUMS"
    say "start TaskDeck on the Mac and check \"● synced\" in the top bar and your board's tasks"
}

main "$@"

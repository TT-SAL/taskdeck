#!/bin/bash
# The phone's update without a cable (v2.0.1, the owner: "Having to plug my phone by usb c and then
# using adb to get the app onto my phone is more of a problem", and not over Wi-Fi). The APK signed
# with the release key goes to a draft release on GitHub, which only people with write access to
# the repository see; the owner opens it on the phone, signed in to GitHub, and installs it; then
# the draft is deleted. Android installs it over TaskDeck only if the same release key signed it,
# so the board and its pairing stay, and an APK signed by anyone else cannot replace the app. The
# public release is never touched: its files stay the release workflow's own (with provenance).
#
#   bash scripts/release/phone-draft.sh vX.Y.Z <TaskDeck-signed.apk>
#
# update-mac.sh runs it for the phone step (install-android.md, "A release"); it can also be run
# alone after apk-sign.sh. It needs gh signed in (cutover.md step 6). Plain bash 3.2 (macOS).
set -uo pipefail

REPO_SLUG="TT-SAL/taskdeck"
die() { echo "phone: STOP: $*" >&2; exit 1; }
say() { echo "phone: $*"; }

main() {
    if [ $# -ne 2 ]; then
        echo "usage: bash scripts/release/phone-draft.sh vX.Y.Z <TaskDeck-signed.apk>" >&2
        exit 2
    fi
    local tag="$1" apk="$2"
    case "$tag" in
        v[0-9]*.[0-9]*.[0-9]*) ;;
        *) die "$tag is not a release tag (vX.Y.Z)" ;;
    esac
    case "$apk" in
        *.apk) ;;
        *) die "$apk is not an APK" ;;
    esac
    [ -f "$apk" ] || die "no $apk"
    command -v gh >/dev/null || die "gh is needed (cutover.md step 6)"
    gh auth status >/dev/null 2>&1 || die "gh is not signed in: gh auth login"

    local draft="phone-$tag" state
    # An earlier run's draft is replaced; a published release of that name is never touched.
    if state="$(gh release view "$draft" --repo "$REPO_SLUG" --json isDraft --jq .isDraft 2>/dev/null)"; then
        [ "$state" = true ] || die "a published release named $draft exists, which this script never made: look at it on GitHub"
        gh release delete "$draft" --repo "$REPO_SLUG" --yes >/dev/null || die "the earlier draft $draft was not deleted"
        say "an earlier draft $draft was deleted"
    fi

    local url name sum
    name="$(basename "$apk")"
    url="$(gh release create "$draft" --repo "$REPO_SLUG" --draft \
        --title "TaskDeck $tag for your phone" \
        --notes "The phone app of TaskDeck $tag, signed with your release key. A draft: only you see it. Install it on the phone; phone-draft.sh then deletes it." \
        "$apk")" || die "the draft release was not made"
    sum="$(shasum -a 256 "$apk" | awk '{ print $1 }')"
    say "a draft release only you can see holds $name (SHA-256 $sum):"
    say "  $url"
    say "on the phone, signed in to GitHub: open that link (or the repository's Releases), tap $name under Assets, then Install"
    say "the first time, Android asks to let the browser install apps: allow it, then go back and tap Install"
    say "Android installs it over TaskDeck only if your release key signed it; the board and its pairing stay"
    printf 'phone: once the phone has installed it, press Enter here; the draft is then deleted: '
    read -r _ || true
    gh release delete "$draft" --repo "$REPO_SLUG" --yes >/dev/null ||
        die "the draft was not deleted: delete it with  gh release delete $draft --repo $REPO_SLUG --yes"
    say "the draft is deleted"
}

main "$@"

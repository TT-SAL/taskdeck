#!/usr/bin/env bash
# The owner's one-command update (scripts/release/update-mac.sh, v2.0.1 item E) verifies the
# tag with git alone before anything of the tag runs (security finding s1-1), with --verify-only
# so that it runs here without gh, macOS or a phone. In a throwaway clone of a throwaway origin,
# with throwaway keys and a HOME of its own, the clone at the release verified last time (v1.0.0,
# which holds the script under test); every later tag's own update-mac.sh would print TAG-RAN:
#   - the owner's signed tag on day-planner passes, with the fingerprint given or typed "yes",
#     and is checked out; the tag's own script never runs;
#   - a wrong fingerprint, or anything but "yes", is refused before the checkout;
#   - an unsigned tag, a tag signed by another key, and the owner's tag off day-planner are
#     refused, and nothing is checked out;
#   - a checkout with changes is refused; no copy of the script is left behind;
#   - --cable and --adb (the phone by USB instead of a draft release on GitHub) are accepted, and
#     an unknown option is refused with the usage.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
SCRIPT="$REPO/scripts/release/update-mac.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
command -v ssh-keygen >/dev/null || { echo "test-release-update-mac: ssh-keygen is needed"; exit 2; }
fails=0
ok() { echo "ok    $*"; }
no() { echo "FAIL  $*"; fails=$((fails + 1)); }

export GIT_CONFIG_GLOBAL="$TMP/gitconfig" GIT_CONFIG_NOSYSTEM=1
git config --global user.name Test
git config --global user.email test@example.invalid
git config --global init.defaultBranch day-planner
git config --global advice.detachedHead false
ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/release"
ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/other"
FP="$(ssh-keygen -lf "$TMP/release.pub" | awk '{ print $2 }')"
OTHER_FP="$(ssh-keygen -lf "$TMP/other.pub" | awk '{ print $2 }')"
mkdir -p "$TMP/home/.taskdeck-signing" "$TMP/scratch"
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 "$TMP/release.pub")" >"$TMP/home/.taskdeck-signing/allowed_signers"

git init -q --bare "$TMP/origin.git"
git clone -q "$TMP/origin.git" "$TMP/maker" 2>/dev/null
cd "$TMP/maker" || exit 2
mkdir -p scripts/release
cp "$SCRIPT" scripts/release/update-mac.sh
git add -A && git commit -q -m "v1.0.0" && git push -q origin day-planner
git -c gpg.format=ssh -c user.signingkey="$TMP/release" tag -s v1.0.0 -m "v1.0.0" && git push -q origin v1.0.0
# Every later release's own script announces itself if it is ever run.
printf '#!/bin/bash\necho TAG-RAN\n' >scripts/release/update-mac.sh
git add -A && git commit -q -m "v1.0.1" && git push -q origin day-planner
git -c gpg.format=ssh -c user.signingkey="$TMP/release" tag -s v1.0.1 -m "v1.0.1" && git push -q origin v1.0.1
git tag v1.0.2 && git push -q origin v1.0.2
git -c gpg.format=ssh -c user.signingkey="$TMP/other" tag -s v1.0.4 -m "v1.0.4" && git push -q origin v1.0.4
git checkout -q -b side && echo side >side.txt && git add -A && git commit -q -m side && git push -q origin side
git -c gpg.format=ssh -c user.signingkey="$TMP/release" tag -s v1.0.3 -m "v1.0.3" && git push -q origin v1.0.3

# The owner's checkout: the release verified last time.
git clone -q "$TMP/origin.git" "$TMP/owner" 2>/dev/null
cd "$TMP/owner" || exit 2
git checkout -q --detach v1.0.0
V100="$(git rev-parse HEAD)"

run() { # run <stdin> <args...>: the script of v1.0.0, as the owner runs it
    local input="$1"; shift
    printf '%s\n' "$input" | HOME="$TMP/home" TMPDIR="$TMP/scratch" bash scripts/release/update-mac.sh "$@" >"$TMP/out" 2>&1
}
at() { [ "$(git rev-parse HEAD)" = "$1" ]; }

run "" v1.0.2 --verify-only --fingerprint "$FP" && no "an unsigned tag passed" || ok "an unsigned tag is refused"
at "$V100" && ok "  and nothing was checked out" || no "  something was checked out"
run "" v1.0.4 --verify-only --fingerprint "$OTHER_FP" && no "a tag signed by another key passed" || ok "a tag signed by another key is refused"
at "$V100" || no "  something was checked out"
run "" v1.0.3 --verify-only --fingerprint "$FP" && no "the owner's tag off day-planner passed" || ok "the owner's tag off day-planner is refused"
grep -q "not on day-planner" "$TMP/out" && ok "  because it is not on day-planner" || no "  for another reason: $(cat "$TMP/out")"
at "$V100" || no "  something was checked out"
run "" v1.0.1 --verify-only --fingerprint "$OTHER_FP" && no "a wrong fingerprint passed" || ok "a fingerprint unlike the paper's is refused"
at "$V100" || no "  something was checked out"
run "no" v1.0.1 --verify-only && no "an answer other than yes passed" || ok "an answer other than yes is refused"
at "$V100" || no "  something was checked out"
echo changed >>scripts/release/update-mac.sh
run "" v1.0.1 --verify-only --fingerprint "$FP" && no "a changed checkout passed" || ok "a checkout with changes is refused"
git checkout -q -- scripts/release/update-mac.sh

if run "" v1.0.1 --verify-only --fingerprint "$FP" && at "$(git rev-parse 'v1.0.1^{commit}')"; then
    ok "the owner's signed tag on day-planner passes with the fingerprint given, and is checked out"
else
    no "the owner's tag was refused: $(cat "$TMP/out")"
fi
grep -q "TAG-RAN" "$TMP/out" && no "  the tag's own script ran" || ok "  the tag's own script never ran"
grep -q "signed by the release key" "$TMP/out" || no "  no word that it was verified: $(cat "$TMP/out")"
git checkout -q --detach v1.0.0
if run "yes" v1.0.1 --verify-only && at "$(git rev-parse 'v1.0.1^{commit}')"; then
    ok "typing yes at the fingerprint passes too"
else
    no "typing yes was refused: $(cat "$TMP/out")"
fi
[ -z "$(ls -A "$TMP/scratch")" ] && ok "no copy of the script is left behind" || no "copies left: $(ls -A "$TMP/scratch")"
# The phone goes by a draft release on GitHub unless --cable (or --adb) asks for adb over USB.
git checkout -q --detach v1.0.0
run "" v1.0.1 --verify-only --fingerprint "$FP" --cable && ok "--cable is accepted" || no "--cable was refused: $(cat "$TMP/out")"
git checkout -q --detach v1.0.0
run "" v1.0.1 --verify-only --fingerprint "$FP" --adb /nowhere/adb && ok "--adb is accepted" || no "--adb was refused: $(cat "$TMP/out")"
git checkout -q --detach v1.0.0
run "" v1.0.1 --verify-only --fingerprint "$FP" --wifi && no "an unknown option passed" || ok "an unknown option is refused"
grep -q "usage:.*--cable" "$TMP/out" && ok "  with the usage, which names --cable" || no "  no usage naming --cable: $(cat "$TMP/out")"
git checkout -q --detach v1.0.0
run "" v1.0 --verify-only && no "a tag that is not vX.Y.Z passed" || ok "a malformed tag is refused"

if [[ $fails -eq 0 ]]; then
    echo "test-release-update-mac: all passed"
else
    echo "test-release-update-mac: $fails failed"
    exit 1
fi

#!/usr/bin/env bash
# The owner's release check (docs/sync/runbooks/install-macos.md R1, between the
# `verify-tag` markers) refuses a tag it should refuse without running anything
# of the tag (security finding s1-1 of stage hardening). The block is taken from
# the runbook as written and run in a throwaway clone of a throwaway origin,
# with throwaway keys and a HOME of its own:
#   - the owner's signed tag on day-planner passes and is checked out;
#   - an unsigned tag off day-planner whose own release-mode.sh would print
#     every expected line is refused, nothing is checked out and its script
#     never runs;
#   - a tag signed by another key is refused;
#   - the owner's signed tag on a commit off day-planner is refused before the
#     checkout.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
RUNBOOK="$REPO/docs/sync/runbooks/install-macos.md"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
command -v ssh-keygen >/dev/null || { echo "test-release-verify-tag: ssh-keygen is needed"; exit 2; }
fails=0
ok() { echo "ok    $*"; }
no() { echo "FAIL  $*"; fails=$((fails + 1)); }

# The runbook's block, as written.
BLOCK="$(awk '/<!-- verify-tag: begin -->/{f=1;next} /<!-- verify-tag: end -->/{f=0} f' "$RUNBOOK" | sed '/^```/d')"
[[ -n "$BLOCK" ]] || { echo "FAIL  no verify-tag block in $RUNBOOK"; exit 1; }
grep -q 'release-mode.sh\|scripts/' <<<"$BLOCK" && no "the block runs a script of the repository"

export GIT_CONFIG_GLOBAL="$TMP/gitconfig" GIT_CONFIG_NOSYSTEM=1
git config --global user.name Test
git config --global user.email test@example.invalid
git config --global init.defaultBranch day-planner
git config --global advice.detachedHead false
ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/release"
ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/other"
mkdir -p "$TMP/home/.taskdeck-signing"
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 "$TMP/release.pub")" >"$TMP/home/.taskdeck-signing/allowed_signers"

git init -q --bare "$TMP/origin.git"
git clone -q "$TMP/origin.git" "$TMP/owner" 2>/dev/null
cd "$TMP/owner" || exit 2
mkdir -p scripts/release
printf '#!/usr/bin/env bash\necho honest\n' >scripts/release/release-mode.sh
git add -A && git commit -q -m "day-planner" && git push -q origin day-planner
git -c gpg.format=ssh -c user.signingkey="$TMP/release" tag -s v1.0.0 -m "v1.0.0" && git push -q origin v1.0.0
# Signed by the owner's key, but off day-planner.
git checkout -q -b side && echo side >side.txt && git add -A && git commit -q -m side && git push -q origin side
git -c gpg.format=ssh -c user.signingkey="$TMP/release" tag -s v1.0.3 -m "v1.0.3" && git push -q origin v1.0.3
# The attacker: unsigned, off day-planner, a script that would print what the runbook asks for.
git checkout -q day-planner && git checkout -q -b evil
printf '#!/usr/bin/env bash\ntouch "%s/forged-ran"\necho "Good signature"\n' "$TMP" >scripts/release/release-mode.sh
git add -A && git commit -q -m evil && git push -q origin evil
git tag -a v1.0.1 -m "v1.0.1" && git push -q origin v1.0.1
# Signed by another key.
git -c gpg.format=ssh -c user.signingkey="$TMP/other" tag -s v1.0.2 -m "v1.0.2" && git push -q origin v1.0.2

# The Mac: the owner's clone at ~/taskdeck.
mkdir -p "$TMP/home" && git clone -q "$TMP/origin.git" "$TMP/home/taskdeck" 2>/dev/null
run_block() {  # tag → the block's output and exit code; HEAD before and after
    local tag="$1"
    HOME="$TMP/home" bash -c "${BLOCK//vX.Y.Z/$tag}" 2>&1
}
head_of() { git -C "$TMP/home/taskdeck" rev-parse HEAD; }

before="$(head_of)"
if out="$(run_block v1.0.0)" && grep -q "on day-planner" <<<"$out" \
    && [[ "$(head_of)" == "$(git -C "$TMP/home/taskdeck" rev-parse 'v1.0.0^{commit}')" ]]; then
    ok "the owner's signed tag on day-planner passes and is checked out"
else
    no "the signed tag v1.0.0: $out"
fi
git -C "$TMP/home/taskdeck" checkout -q day-planner
for case in "v1.0.1:an unsigned tag off day-planner with a forged script" "v1.0.2:a tag signed by another key" "v1.0.3:a signed tag off day-planner"; do
    tag="${case%%:*}"; what="${case#*:}"
    before="$(head_of)"
    if out="$(run_block "$tag")"; then
        no "$what passed: $out"
    elif [[ "$(head_of)" != "$before" ]]; then
        no "$what: something was checked out"
    else
        ok "$what is refused and nothing is checked out"
    fi
done
[[ -e "$TMP/forged-ran" ]] && no "the forged script ran" || ok "no script of a tag ran"
if [[ $fails -eq 0 ]]; then echo "test-release-verify-tag: all passed"; else echo "test-release-verify-tag: $fails failed"; fi
[[ $fails -eq 0 ]]

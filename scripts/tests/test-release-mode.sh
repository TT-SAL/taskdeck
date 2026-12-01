#!/usr/bin/env bash
# scripts/release/release-mode.sh, the release key's checks of release.yml
# (SYNC.md §8): on a throwaway repository with throwaway SSH keys (made in a
# temporary folder, deleted at the end), a v* tag signed by the committed key
# and on the branch passes and yields its commit and the key's fingerprint;
# every other tag (another key, no signature, a lightweight tag, a commit off
# the branch, a key removed at the branch's tip, no key committed) fails
# closed and says why; a run that is not a pushed tag is the rehearsal's; and
# the build environments of both kinds are what the apps need.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MODE="$REPO_DIR/scripts/release/release-mode.sh"
command -v ssh-keygen >/dev/null || { echo "FAIL  ssh-keygen is needed (OpenSSH)"; exit 1; }

export GIT_CONFIG_GLOBAL="$TMP/gitconfig" GIT_CONFIG_NOSYSTEM=1
git config --global user.name "Test"
git config --global user.email "test@example.invalid"
git config --global init.defaultBranch day-planner
git config --global gpg.format ssh

ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/release"
ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/other"
ssh-keygen -q -t rsa -b 2048 -N '' -C '' -f "$TMP/rsa"
want_fp="$(ssh-keygen -l -E sha256 -f "$TMP/release.pub" | awk '{print $2}')"
signer_line() { echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 "$1")"; }

# fingerprint
# The committed file is in one of two states: no key yet (before the cutover's step 8), or the
# owner's one key (after its pull request merged). Both must pass this test, so every fixture
# below is built from the file's comment lines only, never from its key line.
state="$(cd "$REPO_DIR" && bash "$MODE" fingerprint 2>&1)"; state_rc=$?
if [[ "$state_rc" -eq 1 && "$state" == *"holds no release key yet"* ]]; then
    PASSES=$((PASSES + 1)); echo "ok    the committed file holds no key yet: fails closed and says what the owner does"
elif [[ "$state_rc" -eq 0 && "$state" =~ ^SHA256:[A-Za-z0-9+/]{43}$ ]]; then
    PASSES=$((PASSES + 1)); echo "ok    the committed file holds one key: its fingerprint is $state"
else
    FAILS=$((FAILS + 1)); echo "FAIL  the committed file is neither empty nor one release key: exit $state_rc"
    sed 's/^/        /' <<<"$state"
fi
grep -E '^[[:space:]]*(#|$)' "$REPO_DIR/scripts/release/allowed_signers" >"$TMP/as-committed"
expect "a file of comments only holds no key: fails closed" 1 bash "$MODE" fingerprint "$TMP/as-committed"
output_has "  and says what the owner does" "holds no release key yet"
{ cat "$TMP/as-committed"; signer_line "$TMP/release.pub"; } >"$TMP/as-one"
expect "one key: its fingerprint" 0 bash "$MODE" fingerprint "$TMP/as-one"
[[ "$OUT" == "$want_fp" ]] && { PASSES=$((PASSES + 1)); echo "ok    the fingerprint is ssh-keygen's"; } \
    || { FAILS=$((FAILS + 1)); echo "FAIL  the fingerprint: '$OUT', wanted '$want_fp'"; }
{ signer_line "$TMP/release.pub"; signer_line "$TMP/other.pub"; } >"$TMP/as-two"
expect "two keys are refused" 1 bash "$MODE" fingerprint "$TMP/as-two"
signer_line "$TMP/rsa.pub" >"$TMP/as-rsa"
expect "an RSA key is refused" 1 bash "$MODE" fingerprint "$TMP/as-rsa"
echo "taskdeck-release $(cut -d' ' -f1,2 "$TMP/release.pub")" >"$TMP/as-nons"
expect "a key without namespaces=\"git\" is refused" 1 bash "$MODE" fingerprint "$TMP/as-nons"
echo 'taskdeck-release namespaces="git" ssh-ed25519 AAAAnotakey' >"$TMP/as-bad"
expect "a damaged key is refused" 1 bash "$MODE" fingerprint "$TMP/as-bad"
expect "a missing file is refused" 1 bash "$MODE" fingerprint "$TMP/nothing-here"

# A throwaway repository: day-planner holds the key; v1.0.0 is signed by it.
R="$TMP/repo"
git init -q "$R"
mkdir -p "$R/scripts/release"
cp "$TMP/as-one" "$R/scripts/release/allowed_signers"
echo one >"$R/file"
git -C "$R" add -A && git -C "$R" commit -q -m one
git -C "$R" -c user.signingkey="$TMP/release" tag -s v1.0.0 -m v1.0.0
git -C "$R" -c user.signingkey="$TMP/other" tag -s v1.0.1 -m v1.0.1
git -C "$R" tag -a -m unsigned v1.0.2
git -C "$R" tag v1.0.3
git -C "$R" -c user.signingkey="$TMP/release" tag -s release-1 -m release-1
git -C "$R" switch -q -c elsewhere
echo two >"$R/file" && git -C "$R" commit -q -am two
git -C "$R" -c user.signingkey="$TMP/release" tag -s v2.0.0 -m v2.0.0
git -C "$R" switch -q day-planner
git -C "$R" checkout -q v1.0.0

vt() { (cd "$R" && bash "$MODE" verify-tag "$@"); }
expect "a tag signed by the release key, on the branch: passes" 0 vt v1.0.0 day-planner
output_has "  its commit" "commit=$(git -C "$R" rev-parse v1.0.0^{commit})"
output_has "  the key's fingerprint" "release_fp=$want_fp"
expect "a tag signed by another key fails" 1 vt v1.0.1 day-planner
output_has "  and says so" "is not signed by the release key"
expect "an unsigned annotated tag fails" 1 vt v1.0.2 day-planner
expect "a lightweight tag fails" 1 vt v1.0.3 day-planner
output_has "  and says so" "not an annotated tag"
expect "a tag whose name is not v<n>.<n>.<n> fails" 1 vt release-1 day-planner
expect "a branch that does not exist fails" 1 vt v1.0.0 nonexistent-branch
git -C "$R" checkout -q v2.0.0
expect "a signed tag whose commit is not on the branch fails" 1 vt v2.0.0 day-planner
output_has "  and says so" "is not on day-planner"
expect "a tag that is not HEAD fails" 1 vt v1.0.0 day-planner
output_has "  and says so" "is not the checked-out"
git -C "$R" checkout -q v1.0.0

# The key as the branch's tip holds it: replaced there, the old tag fails.
git -C "$R" switch -q day-planner
signer_line "$TMP/other.pub" >"$R/scripts/release/allowed_signers"
git -C "$R" commit -q -am "another key"
git -C "$R" checkout -q v1.0.0
expect "a key replaced at the branch's tip is no longer trusted" 1 vt v1.0.0 day-planner
git -C "$R" switch -q day-planner
cp "$TMP/as-committed" "$R/scripts/release/allowed_signers"
git -C "$R" commit -q -am "no key"
git -C "$R" checkout -q v1.0.0
expect "no key at the branch's tip: fails closed" 1 vt v1.0.0 day-planner
output_has "  and says what the owner does" "holds no release key yet"
git -C "$R" switch -q day-planner
cp "$TMP/as-one" "$R/scripts/release/allowed_signers"
git -C "$R" commit -q -am "the key again"
git -C "$R" checkout -q v1.0.0

# mode
md() { (cd "$R" && env EVENT_NAME="$1" GIT_REF="$2" BRANCH_REF=day-planner bash "$MODE" mode); }
expect "a pushed signed tag is a release" 0 md push refs/tags/v1.0.0
output_has "  kind=release" "kind=release"
output_has "  with its fingerprint" "release_fp=$want_fp"
expect "a pushed tag of another key builds nothing" 1 md push refs/tags/v1.0.1
expect "a tag not pushed (dispatched on a tag) builds nothing" 1 md workflow_dispatch refs/tags/v1.0.0
expect "a pull request is the rehearsal's build" 0 md pull_request refs/pull/7/merge
output_has "  kind=rehearsal" "kind=rehearsal"
grep -qx 'release_fp=' <<<"$OUT" && { PASSES=$((PASSES + 1)); echo "ok    a rehearsal's release_fp is empty"; } \
    || { FAILS=$((FAILS + 1)); echo "FAIL  a rehearsal's release_fp is not empty"; }
expect "a push to the branch is the rehearsal's build" 0 md push refs/heads/day-planner
output_has "  kind=rehearsal" "kind=rehearsal"

# names
expect "a rehearsal's names" 0 bash "$MODE" names rehearsal
output_has "  its own data folder" "TASKDECK_USER_DIR_NAME=TaskDeck Rehearsal"
output_has "  its own bundle identifier" "APP_ID=app.taskdeck.desktop.rehearsal"
output_lacks "  no release key" "TASKDECK_RELEASE_FP"
expect "a release's names" 0 bash "$MODE" names release "$want_fp"
output_has "  the release key on the sheet" "TASKDECK_RELEASE_FP=$want_fp"
output_has "  the app TaskDeck" "APP_NAME=TaskDeck"
output_has "  app.taskdeck.desktop" "APP_ID=app.taskdeck.desktop"
output_lacks "  the default data folder" "TASKDECK_USER_DIR_NAME"
expect "a release without a fingerprint is refused" 1 bash "$MODE" names release ""
expect "a fingerprint with a second line is refused" 1 bash "$MODE" names release "$want_fp"$'\nTASKDECK_USER_DIR_NAME=x'
expect "a rehearsal with a fingerprint is refused" 1 bash "$MODE" names rehearsal "$want_fp"
expect "an unknown kind is refused" 1 bash "$MODE" names nightly

# The pointer the release's notes give the owner names a heading that exists (cutover.md step 13).
notes_line="$(grep -F 'echo "Verify ' "$REPO_DIR/.github/workflows/release.yml" | head -1)"
heading="$(sed -n 's/.*install-macos\.md, \\"\([^\\]*\)\\".*/\1/p' <<<"$notes_line")"
if [[ -n "$heading" ]] && grep -qxF "## $heading" "$REPO_DIR/docs/sync/runbooks/install-macos.md"; then
    PASSES=$((PASSES + 1)); echo "ok    the release notes name a heading of install-macos.md: $heading"
else
    FAILS=$((FAILS + 1)); echo "FAIL  the release notes name no heading of install-macos.md (found '$heading')"
fi

finish

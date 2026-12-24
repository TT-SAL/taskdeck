#!/usr/bin/env bash
# scripts/release/mac-sign.sh signs the app that opens the real board only as a release (the
# security review of v2.0.1, H3): its check, run here without a Mac. verify_release is taken out
# of the script and run in a throwaway checkout with throwaway keys and a stand-in gh that
# accepts one file, tag and commit. The signing itself is scripts/release/test-mac-sign.sh's.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
command -v ssh-keygen >/dev/null || { echo "test-release-mac-sign: ssh-keygen is needed"; exit 2; }
SIGN="$SCRIPTS_DIR/release/mac-sign.sh"

export GIT_CONFIG_GLOBAL="$TMP/gitconfig" GIT_CONFIG_NOSYSTEM=1 HOME="$TMP/home"
mkdir -p "$HOME/.taskdeck-signing" "$TMP/bin" "$TMP/repo/scripts/release"
git config --global user.name Test
git config --global user.email test@example.invalid
for k in release other; do ssh-keygen -q -t ed25519 -N '' -C '' -f "$TMP/$k"; done
SIGNERS="$HOME/.taskdeck-signing/allowed_signers"
echo "taskdeck-release namespaces=\"git\" $(cut -d' ' -f1,2 "$TMP/release.pub")" >"$SIGNERS"

# The function alone, called by a script that stands where mac-sign.sh does.
{
    echo 'set -euo pipefail'
    grep -E '^(die|say)\(\)' "$SIGN"
    sed -n '/^verify_release() {$/,/^}$/p' "$SIGN"
    echo 'verify_release "$1"'
} >"$TMP/repo/scripts/release/check.sh"
cd "$TMP/repo" || exit 2
git init -q . && git add -A && git commit -q -m one
echo the-release >"$TMP/TaskDeck-macos.zip"
echo another-build >"$TMP/other.zip"
cat >"$TMP/bin/gh" <<GH
#!/bin/bash
echo "\$*" >>"$TMP/gh.log"
[ "\$1 \$2" = "attestation verify" ] && cmp -s "\$3" "$TMP/TaskDeck-macos.zip" || exit 1
case "\$*" in *"--source-ref refs/tags/v9.0.0 --source-digest \$(git -C "$TMP/repo" rev-parse v9.0.0^{commit}) --deny-self-hosted-runners"*) exit 0 ;; esac
exit 1
GH
chmod +x "$TMP/bin/gh"
check() { PATH="$TMP/bin:$PATH" bash "$TMP/repo/scripts/release/check.sh" "$@"; }
sign_tag() { git -c gpg.format=ssh -c user.signingkey="$TMP/$1" tag -s "$2" -m "$2"; }

expect "a checkout at no tag is refused" 1 check "$TMP/TaskDeck-macos.zip"
output_has "  and says what to take" "at no release tag of your key"
git tag v8.0.0
expect "an unsigned tag is no release" 1 check "$TMP/TaskDeck-macos.zip"
sign_tag other v8.0.1
expect "nor is a tag of another key" 1 check "$TMP/TaskDeck-macos.zip"
expect "  gh was not asked about either" 1 test -e "$TMP/gh.log"
sign_tag release v9.0.0
expect "the release key's tag and the workflow's file pass, beside the other tags" 0 check "$TMP/TaskDeck-macos.zip"
output_has "  and names the tag" "the release v9.0.0, signed by the release key"
expect "another build at that tag is refused" 1 check "$TMP/other.zip"
output_has "  by its attestation" "is not the file the release workflow built from v9.0.0"
expect "a folder is refused" 1 check "$TMP/bin"
git commit -q --allow-empty -m two
expect "a commit after the tag is refused" 1 check "$TMP/TaskDeck-macos.zip"
git checkout -q --detach v9.0.0
mv "$SIGNERS" "$SIGNERS.away"
expect "without the owner's own signers file nothing passes" 1 check "$TMP/TaskDeck-macos.zip"
mv "$SIGNERS.away" "$SIGNERS"
expect "sign asks for it before codesign, for the real app outside the test mode" 0 \
    awk '/verify_release "\$src"/ && /"\$ident" = "\$ID_PREFIX"/ && /"\$TEST" = 0/ { seen = NR } /limited codesign --force/ { last = NR } END { exit !(seen && seen < last) }' "$SIGN"

finish

#!/usr/bin/env bash
# The phone's update without a cable (scripts/release/phone-draft.sh, v2.0.1). With a stand-in gh
# that records what it is asked:
#   - the signed APK goes to a draft release named phone-<tag>, its link is shown, and the draft
#     is deleted only once Enter was pressed;
#   - an earlier run's draft is deleted first and made again;
#   - a published release of that name is refused and never deleted;
#   - a missing APK, a file that is not an APK and a malformed tag stop before gh is asked
#     anything, and so does gh not being signed in.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
SCRIPT="$REPO/scripts/release/phone-draft.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fails=0
ok() { echo "ok    $*"; }
no() { echo "FAIL  $*"; fails=$((fails + 1)); }

mkdir -p "$TMP/bin"
cat >"$TMP/bin/gh" <<'EOF'
#!/bin/bash
echo "$*" >>"$GH_LOG"
case "$1 $2" in
    "auth status") [ "${GH_SIGNED_IN:-yes}" = yes ] ;;
    "release view")
        case "${GH_EXISTING:-none}" in
            draft) echo true ;;
            published) echo false ;;
            *) echo "release not found" >&2; exit 1 ;;
        esac ;;
    "release create") echo "https://github.com/TT-SAL/taskdeck/releases/tag/untagged-0123abcd" ;;
    "release delete") exit 0 ;;
    *) echo "unexpected: gh $*" >&2; exit 3 ;;
esac
EOF
chmod +x "$TMP/bin/gh"
APK="$TMP/TaskDeck-signed.apk"
printf 'not really an apk' >"$APK"

run() { # run <existing release> <stdin> <args...>
    local existing="$1" input="$2"; shift 2
    : >"$TMP/gh.log"
    printf '%s' "$input" | PATH="$TMP/bin:$PATH" GH_LOG="$TMP/gh.log" GH_EXISTING="$existing" \
        bash "$SCRIPT" "$@" >"$TMP/out" 2>&1
}
asked() { grep -c "^$1" "$TMP/gh.log"; }

if run none $'\n' v2.0.2 "$APK"; then
    ok "the signed APK goes to a draft and the draft is deleted after Enter"
else
    no "the plain run failed: $(cat "$TMP/out")"
fi
grep -qx "release create phone-v2.0.2 --repo TT-SAL/taskdeck --draft --title TaskDeck v2.0.2 for your phone --notes .* $APK" "$TMP/gh.log" &&
    ok "  a draft named phone-v2.0.2 in TT-SAL/taskdeck holding the APK" || no "  not that draft: $(cat "$TMP/gh.log")"
[ "$(sed -n '$p' "$TMP/gh.log")" = "release delete phone-v2.0.2 --repo TT-SAL/taskdeck --yes" ] &&
    ok "  deleted last" || no "  the last thing asked was not the delete: $(cat "$TMP/gh.log")"
grep -q "releases/tag/untagged-0123abcd" "$TMP/out" && ok "  its link is shown" || no "  no link: $(cat "$TMP/out")"
grep -q "Install" "$TMP/out" && ok "  with what to do on the phone" || no "  no steps for the phone"

# Without Enter (the input ends), the draft is still deleted: read fails and the script goes on.
run none "" v2.0.2 "$APK" && [ "$(asked "release delete")" = 1 ] &&
    ok "the draft is deleted when the input ends too" || no "no delete at the input's end: $(cat "$TMP/gh.log")"

run draft $'\n' v2.0.2 "$APK" &&
    [ "$(sed -n 2p "$TMP/gh.log")" = "release view phone-v2.0.2 --repo TT-SAL/taskdeck --json isDraft --jq .isDraft" ] &&
    [ "$(sed -n 3p "$TMP/gh.log")" = "release delete phone-v2.0.2 --repo TT-SAL/taskdeck --yes" ] &&
    [ "$(asked "release create")" = 1 ] && [ "$(asked "release delete")" = 2 ] &&
    ok "an earlier draft is deleted first and made again" || no "an earlier draft: $(cat "$TMP/gh.log") $(cat "$TMP/out")"

run published $'\n' v2.0.2 "$APK" && no "a published release of that name was accepted" ||
    ok "a published release named phone-<tag> is refused"
[ "$(asked "release delete")" = 0 ] && [ "$(asked "release create")" = 0 ] &&
    ok "  and nothing is deleted or made" || no "  gh was asked: $(cat "$TMP/gh.log")"

run none $'\n' v2.0.2 "$TMP/missing.apk" && no "a missing APK was accepted" || ok "a missing APK is refused"
[ ! -s "$TMP/gh.log" ] && ok "  before gh is asked anything" || no "  gh was asked: $(cat "$TMP/gh.log")"
run none $'\n' v2.0.2 "$TMP/gh.log" && no "a file that is not an APK was accepted" || ok "a file that is not an APK is refused"
run none $'\n' 2.0.2 "$APK" && no "a malformed tag was accepted" || ok "a malformed tag is refused"
[ ! -s "$TMP/gh.log" ] && ok "  before gh is asked anything" || no "  gh was asked: $(cat "$TMP/gh.log")"
: >"$TMP/gh.log"
printf '\n' | PATH="$TMP/bin:$PATH" GH_LOG="$TMP/gh.log" GH_SIGNED_IN=no bash "$SCRIPT" v2.0.2 "$APK" >"$TMP/out" 2>&1 &&
    no "gh not signed in was accepted" || ok "gh not signed in is refused"
[ "$(asked "release")" = 0 ] && ok "  before any release is asked for" || no "  gh was asked: $(cat "$TMP/gh.log")"

if [[ $fails -eq 0 ]]; then
    echo "test-release-phone-draft: all passed"
else
    echo "test-release-phone-draft: $fails failed"
    exit 1
fi

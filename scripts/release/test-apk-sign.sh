#!/bin/bash
# The self-test of scripts/release/apk-sign.sh (stage `release`), on a copy of
# an unsigned release APK, with throwaway keys only:
#
#   bash scripts/release/test-apk-sign.sh <unsigned.apk>
#
# Run by release.yml's android job after the APK is built, and in a cloud
# session. It needs CI=true or CLAUDE_CODE_REMOTE=true (apk-sign.sh's test
# mode), a JDK 17 or later and the build-tools apk-sign.sh uses. Every key it
# makes lives in a temporary folder outside the repository, its password only
# in the environment, and the folder is removed at the end.
#
# Checks: keygen makes the keystore (mode 600 in a folder of mode 700) and its
# fingerprint; sign signs the copy and the result verifies with that
# fingerprint; keygen refuses an existing keystore, a path inside the
# repository and a synced folder; sign refuses a wrong --sha256, a signed APK,
# another package, and a keystore whose recorded fingerprint is another key's.
set -uo pipefail

[ "$#" -eq 1 ] || { echo "usage: bash scripts/release/test-apk-sign.sh <unsigned.apk>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd -P)"
script="$root/scripts/release/apk-sign.sh"
apk_in="$1"
[ -f "$apk_in" ] || { echo "test-apk-sign: no file at $apk_in" >&2; exit 2; }

fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

work="$(mktemp -d "${TMPDIR:-/tmp}/test-apk-sign.XXXXXX")"
work="$(cd "$work" && pwd -P)"
case "$work/" in "$root"/*) echo "test-apk-sign: the temporary folder lies inside the repository" >&2; rm -rf "$work"; exit 1 ;; esac
chmod 700 "$work"
# shellcheck disable=SC2064 # expanded now on purpose
trap "rm -rf '$work'" EXIT

export TASKDECK_SIGN_TEST=1
TASKDECK_SIGN_PASSWORD="$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export TASKDECK_SIGN_PASSWORD
run() { bash "$script" "$@" >"$work/out.txt" 2>&1; }
said() { grep -q "$1" "$work/out.txt"; }
show() { sed 's/^/     | /' "$work/out.txt"; }

cp "$apk_in" "$work/TaskDeck-unsigned.apk"
apk="$work/TaskDeck-unsigned.apk"
sum="$(sha256sum "$apk" 2>/dev/null | awk '{ print $1 }')"
[ -n "$sum" ] || sum="$(shasum -a 256 "$apk" | awk '{ print $1 }')"
ks="$work/keys/taskdeck-release.p12"

# The test mode is refused outside CI and a cloud session.
if env -u CI -u CLAUDE_CODE_REMOTE bash "$script" status --keystore "$ks" >"$work/out.txt" 2>&1; then
    bad "the test mode runs outside CI"; show
elif said "runs only in CI"; then ok "the test mode is refused outside CI and a cloud session"
else bad "the test mode's refusal says something else"; show; fi

# keygen.
if run keygen --keystore "$ks" && [ -f "$ks" ] && [ -f "$ks.sha256" ]; then
    ok "keygen makes the keystore and $(basename "$ks").sha256"
else
    bad "keygen"; show
fi
fp="$(cat "$ks.sha256" 2>/dev/null)"
if echo "$fp" | grep -Eq '^[0-9a-f]{64}$' && said "$fp"; then ok "keygen writes and prints the fingerprint (lowercase hex)"; else bad "the fingerprint '$fp'"; show; fi
case "$(ls -ld "$ks" | cut -c1-10)/$(ls -ld "$(dirname "$ks")" | cut -c1-10)" in
    -rw-------/drwx------) ok "the keystore is mode 600, its folder mode 700" ;;
    *) bad "modes: $(ls -ld "$ks" "$(dirname "$ks")")" ;;
esac
if run keygen --keystore "$ks"; then bad "keygen replaces an existing keystore"; show
elif said "exists"; then ok "keygen refuses an existing keystore"
else bad "keygen's refusal of an existing keystore says something else"; show; fi
if [ "$(cat "$ks.sha256")" = "$fp" ]; then ok "the refused keygen left the fingerprint alone"; else bad "the fingerprint changed"; fi
inrepo="$root/scripts/release/test-key-$$.p12"
if run keygen --keystore "$inrepo"; then bad "keygen makes a key inside the repository"; show
elif said "git work tree" && [ ! -e "$inrepo" ]; then ok "keygen refuses a path inside the repository and creates nothing"
else bad "keygen's refusal of the repository"; show; fi
rm -f "$inrepo" "$inrepo.sha256"
if run keygen --keystore "$work/Dropbox/k.p12"; then bad "keygen makes a key in a Dropbox folder"; show
elif said "Dropbox" && [ ! -e "$work/Dropbox" ]; then ok "keygen refuses a synced folder"
else bad "keygen's refusal of a synced folder"; show; fi

# sign.
signed="$work/TaskDeck-signed.apk"
if run sign "$apk" --keystore "$ks" --sha256 "$sum" && [ -f "$signed" ]; then
    ok "sign signs the copy (--sha256 checked, default name $(basename "$signed"))"
else
    bad "sign"; show
fi
bt="${TASKDECK_SIGN_SDK:-${TASKDECK_TOOLS_HOME:-$HOME/.taskdeck-tools}/android-sdk}/build-tools/37.0.0"
if v="$("$bt/apksigner" verify --min-sdk-version 26 --print-certs "$signed" 2>&1)" &&
    [ "$(printf '%s\n' "$v" | sed -n 's/^.*[Ss]igner.* certificate SHA-256 digest: //p' | sort -u)" = "$fp" ]; then
    ok "apksigner verifies the signed APK, its signer the keystore's fingerprint"
else
    bad "the signed APK does not verify with the fingerprint"; printf '%s\n' "$v" | head -5
fi
if "$bt/zipalign" -c -P 16 -v 4 "$signed" >/dev/null 2>&1; then ok "the signed APK is aligned for 16 KB pages"; else bad "the signed APK is not aligned"; fi
if said "adb install -r" && said "$(sha256sum "$signed" | awk '{ print $1 }')"; then ok "sign prints the install command and the signed file's SHA-256"; else bad "sign's last lines"; show; fi
if grep -rqaF "$TASKDECK_SIGN_PASSWORD" "$work" --exclude=out.txt 2>/dev/null; then bad "the password is written in a file"; else ok "the password is in no file"; fi

if run sign "$apk" --keystore "$ks" --sha256 "$(printf '%064d' 0)" --out "$work/x.apk"; then bad "sign takes a wrong --sha256"; show
elif said "not the build the run lists" && [ ! -e "$work/x.apk" ]; then ok "sign refuses a wrong --sha256 first"
else bad "sign's refusal of a wrong --sha256"; show; fi
if run sign "$signed" --keystore "$ks" --out "$work/x.apk"; then bad "sign signs a signed APK"; show
elif said "already signed" && [ ! -e "$work/x.apk" ]; then ok "sign refuses a signed APK"
else bad "sign's refusal of a signed APK"; show; fi
# Another package: the same APK's bytes under the rehearsal's name is not
# makeable here, so a zip that is no APK stands for it.
(cd "$work" && printf 'x' >not.txt && zip -q other.apk not.txt)
if run sign "$work/other.apk" --keystore "$ks" --out "$work/x.apk"; then bad "sign signs a file that is not app.taskdeck.phone"; show
elif said "not an APK\|is not app.taskdeck.phone" && [ ! -e "$work/x.apk" ]; then ok "sign refuses what is not app.taskdeck.phone"
else bad "sign's refusal of another package"; show; fi

# A fingerprint that is another key's: a second key, with the first key's
# fingerprint recorded beside it.
ks2="$work/keys2/other.p12"
if run keygen --keystore "$ks2"; then ok "a second throwaway key"; else bad "keygen of a second key"; show; fi
cp "$ks.sha256" "$ks2.sha256"
if run sign "$apk" --keystore "$ks2" --out "$work/x.apk"; then bad "sign accepts a signer that is not the recorded fingerprint"; show
elif said "not the key of" && [ ! -e "$work/x.apk" ]; then ok "sign refuses a fingerprint that is another key's and removes its output"
else bad "sign's refusal of another key's fingerprint"; show; fi

if run status --keystore "$ks" && said "$fp"; then ok "status prints the fingerprint"; else bad "status"; show; fi

rm -rf "$work"
if [ -e "$work" ]; then bad "the temporary folder is still there"; else ok "the keys and their folder are deleted"; fi
trap - EXIT
if [ "$fails" -eq 0 ]; then echo "test-apk-sign: all passed"; else echo "test-apk-sign: $fails FAILED"; exit 1; fi

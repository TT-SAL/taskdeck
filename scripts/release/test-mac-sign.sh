#!/bin/bash
# The CI self-test of scripts/release/mac-sign.sh (stage `release`), on a copy
# of the macOS zip, with throwaway identities in temporary keychains:
#
#   bash scripts/release/test-mac-sign.sh <TaskDeck-Rehearsal-macos.zip>
#   bash scripts/release/test-mac-sign.sh <zip> <app name> <bundle identifier>
#       (a release's build: TaskDeck-macos.zip TaskDeck app.taskdeck.desktop)
#
# Run by release.yml's macos job after the bundle is zipped; CI only
# (mac-sign.sh's test mode needs CI=true). It checks `identity` and `sign`,
# the signed bundle (hardened runtime: its binary must still start), and then
# measures what the Keychain does after an update (device.md §12.4; the
# runbook needs it): a small C program uses a generic password item of the
# default keychain through the legacy SecKeychain API the app uses, with user
# interaction off, as
#   build N         signed by "TaskDeck Local": creates the item and reads it;
#   build N+1       other contents (another cdhash), the same identity: reads;
#   another signer  build N+1's program signed by a second throwaway identity: reads.
# It prints the three results, one line each. It fails on a broken step, or
# when the other signer reads the item silently (OSStatus 0); N+1's result is
# recorded, not judged (0: no prompt after an update; -25308: macOS would ask
# once).
set -euo pipefail

[ "$#" -eq 1 ] || [ "$#" -eq 3 ] || { echo "usage: bash scripts/release/test-mac-sign.sh <zip> [<app name> <bundle identifier>]" >&2; exit 2; }
APP_NAME="${2:-TaskDeck Rehearsal}"
APP_ID="${3:-app.taskdeck.desktop.rehearsal}"
[ "$(uname -s)" = Darwin ] || { echo "test-mac-sign: macOS only" >&2; exit 2; }
[ "${CI:-}" = true ] || { echo "test-mac-sign: CI only (CI=true)" >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd -P)"
script="$root/scripts/release/mac-sign.sh"
zip_in="$1"
[ -f "$zip_in" ] || { echo "test-mac-sign: no file at $zip_in" >&2; exit 2; }

step() { echo; echo "== $*"; }
fail() { echo "test-mac-sign: FAIL: $*" >&2; exit 1; }

work="$(mktemp -d "${TMPDIR:-/tmp}/test-mac-sign.XXXXXX")"
work="$(cd "$work" && pwd -P)"
chmod 700 "$work"
old_default="$(security default-keychain -d user | sed -e 's/^ *"//' -e 's/"$//')"
cleanup() {
    [ -z "$old_default" ] || security default-keychain -d user -s "$old_default" || true
    local k
    for k in "$work/one.keychain-db" "$work/two.keychain-db" "$work/measure.keychain-db"; do
        [ ! -e "$k" ] || security delete-keychain "$k" || true
    done
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

rnd() { head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n'; }
export TASKDECK_SIGN_TEST=1
export TASKDECK_SIGN_KEYCHAIN="$work/one.keychain-db"
TASKDECK_SIGN_KEYCHAIN_PASSWORD="$(rnd)"
export TASKDECK_SIGN_KEYCHAIN_PASSWORD
pw1="$TASKDECK_SIGN_KEYCHAIN_PASSWORD"

cp "$zip_in" "$work/copy.zip"
sum="$(shasum -a 256 "$work/copy.zip" | awk '{ print $1 }')"
into="$work/Applications"

step "identity (the first throwaway identity)"
bash "$script" identity
sha1="$(sed -n 's/^SHA-1 *//p' "$work/one.fingerprint" | tr -d ':' | tr '[:upper:]' '[:lower:]')"
echo "$sha1" | grep -Eq '^[0-9a-f]{40}$' || fail "no SHA-1 in one.fingerprint"
security find-identity -p codesigning "$TASKDECK_SIGN_KEYCHAIN" || true
if bash "$script" identity >"$work/out.txt" 2>&1; then fail "identity ran twice"; fi
grep -q 'exists' "$work/out.txt" || fail "identity's refusal: $(cat "$work/out.txt")"
echo "ok: identity refuses an existing keychain"

step "the keychain's settings and lock"
# status reads the lock state without unlocking or asking anything (osascript):
# after identity the signing keychain must be locked.
st_out="$(perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 bash "$script" status 2>&1)" \
    || fail "status: $st_out"
printf '%s\n' "$st_out"
printf '%s\n' "$st_out" | grep -q "^mac-sign: signing keychain .*: locked\$" \
    || fail "status does not show the signing keychain locked after identity"
echo "ok: locked after identity"
# Its settings, read unlocked: show-keychain-info asks for the password of a
# locked keychain, which a CI runner cannot type (the run on 1ffe8ae waited there).
security unlock-keychain -p "$pw1" "$TASKDECK_SIGN_KEYCHAIN"
perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 30 \
    security show-keychain-info "$TASKDECK_SIGN_KEYCHAIN" 2>&1 || true
security lock-keychain "$TASKDECK_SIGN_KEYCHAIN"

step "sign: a wrong --sha256 is refused first"
if bash "$script" sign "$work/copy.zip" --sha256 "$(printf '%064d' 0)" --into "$into" >"$work/out.txt" 2>&1; then
    fail "sign took a wrong --sha256"
fi
grep -q 'not the build the run lists' "$work/out.txt" || fail "the refusal: $(cat "$work/out.txt")"
[ ! -e "$into" ] || fail "the refused sign installed something"
echo "ok: refused"

step "sign the copy"
bash "$script" sign "$work/copy.zip" --sha256 "$sum" --into "$into"
app="$into/$APP_NAME.app"
codesign --verify --strict --verbose=2 "$app"
codesign -d --verbose=2 "$app" 2>&1 | grep -E '^(Identifier|CodeDirectory|Authority|TeamIdentifier|Signature)'
codesign -d -r- "$app" 2>&1 | grep '^designated'
codesign --verify --strict -R "=identifier \"$APP_ID\" and certificate leaf = H\"$sha1\"" "$app"
spctl --assess --type execute -vv "$app" 2>&1 || echo "(spctl rejects it, as it does any app not signed by an Apple-issued certificate)"

step "the signed binary runs (hardened runtime)"
data="$HOME/Library/Application Support/$APP_NAME"
"$app/Contents/MacOS/TaskDeck" --data-folder
(cd "$root" && "$app/Contents/MacOS/TaskDeck" --import-check fixtures/legacy-main/small)
[ ! -e "$data" ] || fail "the runs created $data"

step "sign again: the same app is replaced"
bash "$script" sign "$work/copy.zip" --into "$into"

step "sign refuses to replace another app of the same name"
mkdir -p "$work/other/$APP_NAME.app/Contents"
cat >"$work/other/$APP_NAME.app/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>com.example.other</string></dict></plist>
EOF
if bash "$script" sign "$work/copy.zip" --into "$work/other" >"$work/out.txt" 2>&1; then fail "sign replaced another app"; fi
grep -q 'left untouched' "$work/out.txt" || fail "the refusal: $(cat "$work/out.txt")"
grep -q com.example.other "$work/other/$APP_NAME.app/Contents/Info.plist" || fail "the other app was touched"
echo "ok: refused, left untouched"

step "status"
perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 bash "$script" status "$app"

step "a second throwaway identity"
export TASKDECK_SIGN_KEYCHAIN="$work/two.keychain-db"
TASKDECK_SIGN_KEYCHAIN_PASSWORD="$(rnd)"
pw2="$TASKDECK_SIGN_KEYCHAIN_PASSWORD"
bash "$script" identity
sha1b="$(sed -n 's/^SHA-1 *//p' "$work/two.fingerprint" | tr -d ':' | tr '[:upper:]' '[:lower:]')"
[ "$sha1b" != "$sha1" ] || fail "the two identities have one certificate"

step "the measurement: build N, build N+1 (same identity), another signer"
cat >"$work/probe.c" <<'EOF'
/* Uses a generic password item of the default keychain through the legacy
   SecKeychain API (as the app's security-framework calls do), with user
   interaction off, and prints the OSStatus. */
#include <Security/Security.h>
#include <stdio.h>
#include <string.h>

static const char build[] = "build " BUILD;
static const char service[] = "TaskDeck storage key (measurement)";
static const char account[] = "probe";
static const char secret[32] = "0123456789abcdef0123456789abcdef";

int main(int argc, char **argv) {
    if (argc != 2 || (strcmp(argv[1], "create") != 0 && strcmp(argv[1], "read") != 0)) {
        fprintf(stderr, "usage: probe create|read\n");
        return 2;
    }
    SecKeychainSetUserInteractionAllowed(false);
    SecKeychainRef kc = NULL;
    OSStatus st = SecKeychainCopyDefault(&kc);
    if (st != errSecSuccess) {
        printf("%s: SecKeychainCopyDefault OSStatus %d\n", build, (int)st);
        return 1;
    }
    if (strcmp(argv[1], "create") == 0) {
        st = SecKeychainAddGenericPassword(kc, (UInt32)strlen(service), service, (UInt32)strlen(account), account,
                                           sizeof secret, secret, NULL);
        printf("%s create: OSStatus %d\n", build, (int)st);
    } else {
        UInt32 len = 0;
        void *data = NULL;
        st = SecKeychainFindGenericPassword(kc, (UInt32)strlen(service), service, (UInt32)strlen(account), account,
                                            &len, &data, NULL);
        int same = st == errSecSuccess && len == sizeof secret && memcmp(data, secret, sizeof secret) == 0;
        printf("%s read: OSStatus %d%s\n", build, (int)st, st == errSecSuccess ? (same ? " (the data matches)" : " (OTHER data)") : "");
        if (data) SecKeychainItemFreeContent(NULL, data);
    }
    CFRelease(kc);
    return 0;
}
EOF
for b in N N+1; do
    clang -Wall -Wno-deprecated-declarations -O1 -DBUILD="\"$b\"" -framework Security -framework CoreFoundation \
        -o "$work/probe-$b" "$work/probe.c"
done
signp() { # <keychain> <password> <sha1> <binary>
    security unlock-keychain -p "$2" "$1"
    perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 120 \
        codesign --force --options runtime --timestamp=none --sign "$3" --keychain "$1" \
        --identifier app.taskdeck.desktop.probe "$4"
    security lock-keychain "$1"
}
signp "$work/one.keychain-db" "$pw1" "$sha1" "$work/probe-N"
signp "$work/one.keychain-db" "$pw1" "$sha1" "$work/probe-N+1"
cp "$work/probe-N+1" "$work/probe-other"
signp "$work/two.keychain-db" "$pw2" "$sha1b" "$work/probe-other"
for b in N N+1 other; do
    printf '%s: ' "$b"
    codesign -d --verbose=4 "$work/probe-$b" 2>&1 | sed -n 's/^CDHash=/cdhash /p' | head -1
done
cdn="$(codesign -d --verbose=4 "$work/probe-N" 2>&1 | sed -n 's/^CDHash=//p' | head -1)"
cdn1="$(codesign -d --verbose=4 "$work/probe-N+1" 2>&1 | sed -n 's/^CDHash=//p' | head -1)"
[ -n "$cdn" ] && [ "$cdn" != "$cdn1" ] || fail "builds N and N+1 do not have two cdhashes"

mpw="$(rnd)"
security create-keychain -p "$mpw" "$work/measure.keychain-db"
security set-keychain-settings "$work/measure.keychain-db"
security unlock-keychain -p "$mpw" "$work/measure.keychain-db"
security default-keychain -d user -s "$work/measure.keychain-db"
[ "$(security default-keychain -d user | sed -e 's/^ *"//' -e 's/"$//')" = "$work/measure.keychain-db" ] \
    || fail "the measurement keychain is not the default"

r_create="$(perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 "$work/probe-N" create)"
r_n="$(perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 "$work/probe-N" read)"
r_n1="$(perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 "$work/probe-N+1" read)"
r_other="$(perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 60 "$work/probe-other" read)"
echo "$r_create"; echo "$r_n"; echo "$r_n1"; echo "$r_other"
st() { printf '%s\n' "$1" | sed -n 's/.*OSStatus \(-\{0,1\}[0-9]*\).*/\1/p'; }

step "the item's ACL and partition list"
perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 30 security dump-keychain -a "$work/measure.keychain-db" 2>&1 || true

step "results (for the lead to record)"
echo "measure: build N creates and reads the item: create OSStatus $(st "$r_create"), read OSStatus $(st "$r_n")"
case "$(st "$r_n1")" in
    0) note="no prompt after an update" ;;
    -25308) note="errSecInteractionNotAllowed: macOS would ask once after an update" ;;
    *) note="neither 0 nor -25308" ;;
esac
echo "measure: build N+1, same identity, new cdhash, reads: OSStatus $(st "$r_n1") ($note)"
echo "measure: another identity's build reads: OSStatus $(st "$r_other") ($([ "$(st "$r_other")" = 0 ] && echo "READ SILENTLY" || echo "refused, as it must be"))"
[ "$(st "$r_create")" = 0 ] && [ "$(st "$r_n")" = 0 ] || fail "build N could not create and read its own item"
case "$r_n" in *"the data matches"*) ;; *) fail "build N read other data" ;; esac
[ "$(st "$r_other")" != 0 ] || fail "another identity's build read the item without a prompt"
echo
echo "test-mac-sign: all passed"

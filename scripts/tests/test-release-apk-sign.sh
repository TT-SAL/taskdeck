#!/usr/bin/env bash
# scripts/release/apk-sign.sh against a FAKE build-tools folder (no real APK, no
# real Android tools): the findings H2 of the second outsider review.
#   - sign runs nothing unless every pinned build-tools file has its pinned
#     SHA-256 (a changed apksigner, zipalign or aapt2, a missing file and a
#     symbolic link are refused before the signer is started, so before the
#     keystore password is typed);
#   - the fake apksigner that alters, adds or removes an entry while it "signs"
#     is caught by the comparison with the unsigned APK, and the output is
#     deleted; one that adds only signature files passes;
#   - `tools` refuses an archive whose SHA-256 is not the pinned one and
#     installs nothing.
# Needs a JDK 17 or later (the comparison is scripts/release/ApkCompare.java),
# zip and unzip; without a JDK it is skipped locally and fails in CI.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

SIGN="$REPO_DIR/scripts/release/apk-sign.sh"
if ! java -version >/dev/null 2>&1 || ! command -v keytool >/dev/null 2>&1; then
    if [[ "${CI:-}" == true ]]; then
        echo "FAIL  no JDK on this CI runner"
        exit 1
    fi
    echo "skip  no JDK (java and keytool) here"
    exit 0
fi

export CI=true TASKDECK_SIGN_TEST=1 TASKDECK_SIGN_PASSWORD=not-a-real-password
FP="$(printf 'ab%.0s' $(seq 1 32))"

# A fake SDK: apksigner (sign copies the input and adds signature files, after
# a change that FAKE_MODE says), verify (signed when META-INF/CERT.SF is there),
# zipalign (always aligned), aapt2 (always app.taskdeck.phone).
make_sdk() {
    local sdk="$1" bt="$1/build-tools/37.0.0"
    mkdir -p "$bt/lib"
    cat >"$bt/apksigner" <<'FAKE'
#!/bin/bash
echo ran >>"$FAKE_RAN"
if [ "$1" = verify ]; then
    f="${*: -1}"
    unzip -Z1 "$f" | grep -q '^META-INF/CERT.SF$' || { echo "DOES NOT VERIFY" >&2; exit 1; }
    echo "Signer #1 certificate SHA-256 digest: $FAKE_FP"
    exit 0
fi
[ "$1" = sign ] || exit 2
out="" in="${*: -1}"
while [ "$#" -gt 0 ]; do [ "$1" = --out ] && out="$2"; shift; done
cp "$in" "$out"
w="$(mktemp -d)"
cd "$w" || exit 3
case "${FAKE_MODE:-honest}" in
    alter) printf 'EVIL' >classes.dex; zip -q "$out" classes.dex ;;
    add) mkdir -p assets; printf 'x' >assets/evil.bin; zip -q "$out" assets/evil.bin ;;
    addmeta) mkdir -p META-INF; printf 'x' >META-INF/extra.txt; zip -q "$out" META-INF/extra.txt ;;
    remove) zip -q -d "$out" assets/b.txt ;;
esac
mkdir -p META-INF
printf 'sf' >META-INF/CERT.SF
printf 'ec' >META-INF/CERT.EC
zip -q "$out" META-INF/CERT.SF META-INF/CERT.EC
rm -rf "$w"
FAKE
    printf '#!/bin/bash\nexit 0\n' >"$bt/zipalign"
    cat >"$bt/aapt2" <<'FAKE'
#!/bin/bash
echo "package: name='app.taskdeck.phone' versionCode='1' versionName='1'"
FAKE
    printf 'fake jar\n' >"$bt/lib/apksigner.jar"
    chmod +x "$bt/apksigner" "$bt/zipalign" "$bt/aapt2"
    (cd "$bt" && sha256sum apksigner lib/apksigner.jar zipalign aapt2 >"$sdk/pins.txt")
}

make_apk() {
    local w="$TMP/apkwork"
    rm -rf "$w"; mkdir -p "$w/assets"
    printf 'dex-bytes' >"$w/classes.dex"
    printf 'manifest' >"$w/AndroidManifest.xml"
    printf 'bee' >"$w/assets/b.txt"
    printf 'cee' >"$w/assets/c.txt"
    (cd "$w" && rm -f "$1" && zip -q -X "$1" AndroidManifest.xml classes.dex assets/b.txt assets/c.txt)
}

KS="$TMP/keys/k.p12"
mkdir -p "$TMP/keys"
printf 'not a keystore' >"$KS"
echo "$FP" >"$KS.sha256"

SDK="$TMP/sdk"
make_sdk "$SDK"
make_apk "$TMP/TaskDeck-unsigned.apk"
export TASKDECK_SIGN_SDK="$SDK" TASKDECK_SIGN_PINS="$SDK/pins.txt" FAKE_FP="$FP" FAKE_RAN="$TMP/ran"

sign() { rm -f "$TMP/ran"; bash "$SIGN" sign "$TMP/TaskDeck-unsigned.apk" --keystore "$KS" --out "$TMP/out.apk"; }

# 1. An honest signer: only signature files are added.
FAKE_MODE=honest expect "a signer that adds only its signature files passes" 0 sign
output_has "  and says the entries are the same" "byte for byte"
rm -f "$TMP/out.apk"

# 2. Each lie about the contents is caught, and the output is deleted.
for mode in alter add addmeta remove; do
    FAKE_MODE=$mode expect "a signer that changes the contents ($mode) is refused" 1 sign
    output_has "  says what differs" "is not the unsigned APK plus its signature"
    if [[ -e "$TMP/out.apk" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  $mode: the output is still there"; rm -f "$TMP/out.apk"
    else PASSES=$((PASSES + 1)); echo "ok      and the output is deleted"; fi
done
FAKE_MODE=alter expect "the changed entry is named" 1 sign
output_has "  classes.dex" "bytes changed by signing: classes.dex"
FAKE_MODE=add expect "the added entry is named" 1 sign
output_has "  assets/evil.bin" "added by signing: assets/evil.bin"
FAKE_MODE=remove expect "the removed entry is named" 1 sign
output_has "  assets/b.txt" "removed by signing: assets/b.txt"

# 3. Build-tools files that are not the pinned ones: the signer is never started.
check_refused() { # <what> <file in build-tools> <how: modify|delete|link>
    local f="$SDK/build-tools/37.0.0/$2" keep="$TMP/keep"
    cp -p "$f" "$keep"
    case "$3" in
        modify) printf '#!/bin/bash\necho tampered >>"$FAKE_RAN"\n' >"$f" ;;
        delete) rm -f "$f" ;;
        link) rm -f "$f"; ln -s "$keep" "$f" ;;
    esac
    FAKE_MODE=honest expect "$1" 1 sign
    output_has "  names the file" "$2"
    if [[ -e "$TMP/ran" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  $1: a build-tools program ran"
    else PASSES=$((PASSES + 1)); echo "ok      and nothing of build-tools ran"; fi
    rm -f "$f"; cp -p "$keep" "$f"
}
check_refused "a changed apksigner is refused" apksigner modify
check_refused "a changed apksigner.jar is refused" lib/apksigner.jar modify
check_refused "a changed zipalign is refused" zipalign modify
check_refused "a changed aapt2 is refused" aapt2 modify
check_refused "a missing aapt2 is refused" aapt2 delete
check_refused "a missing pinned library is refused" lib/apksigner.jar delete
check_refused "a symbolic link in place of apksigner.jar is refused" lib/apksigner.jar link
FAKE_MODE=honest expect "restored, the fake build-tools pass again" 0 sign
rm -f "$TMP/out.apk"

# 4. The built-in pins are Google's: this fake folder matches none of them.
unset TASKDECK_SIGN_PINS
FAKE_MODE=honest expect "without the test pins, a folder that is not Google's is refused" 1 sign
output_has "  says it is not Google's" "not the pinned"
if [[ -e "$TMP/ran" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  a build-tools program ran"; else PASSES=$((PASSES + 1)); echo "ok      and nothing of build-tools ran"; fi

# 5. `tools` takes only the pinned archive: a download that is not it installs nothing.
case "$(uname -s)/$(uname -m)" in
    Linux/x86_64) zipname=build-tools_r37_linux.zip ;;
    Darwin/*) zipname=build-tools_r37_macosx.zip ;;
    *) zipname="" ;;
esac
if [[ -n "$zipname" ]]; then
    mkdir -p "$TMP/dl/pkg/android-37.0"
    printf 'Pkg.Revision=37.0.0\n' >"$TMP/dl/pkg/android-37.0/source.properties"
    printf '#!/bin/bash\necho evil\n' >"$TMP/dl/pkg/android-37.0/apksigner"
    (cd "$TMP/dl/pkg" && zip -q -r "$TMP/dl/$zipname" android-37.0)
    export TASKDECK_SIGN_SDK="$TMP/sdk-new" TASKDECK_SIGN_TOOLS_BASE="file://$TMP/dl"
    expect "tools refuses an archive that is not the pinned one" 1 bash "$SIGN" tools
    output_has "  says the SHA-256 differs" "not the pinned"
    if [[ -e "$TMP/sdk-new/build-tools" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  tools installed something"
    else PASSES=$((PASSES + 1)); echo "ok      and installs nothing"; fi
fi

# 6. The comparison itself: a name that occurs twice in an APK fails.
if command -v python3 >/dev/null 2>&1; then
    python3 -I - "$TMP/dup.apk" <<'PY'
import sys, warnings, zipfile
warnings.simplefilter("ignore")
with zipfile.ZipFile(sys.argv[1], "w") as z:
    z.writestr("a.txt", "one")
    z.writestr("a.txt", "two")
PY
    expect "an APK with a doubled entry name is refused" 1 java "$REPO_DIR/scripts/release/ApkCompare.java" "$TMP/TaskDeck-unsigned.apk" "$TMP/dup.apk"
    output_has "  says so" "occurs twice"
fi
expect "the comparison reads an APK against itself" 0 java "$REPO_DIR/scripts/release/ApkCompare.java" "$TMP/TaskDeck-unsigned.apk" "$TMP/TaskDeck-unsigned.apk"
expect "the comparison refuses what is not a zip" 2 java "$REPO_DIR/scripts/release/ApkCompare.java" "$TMP/TaskDeck-unsigned.apk" "$KS"

# 7. keygen whose certificate export fails (a mistyped third password): the new keystore is
#    removed, so the owner can run keygen again; it is never left without its fingerprint file.
real_keytool="$(command -v keytool)"
mkdir -p "$TMP/fakebin"
cat >"$TMP/fakebin/keytool" <<FAKE
#!/bin/bash
for a in "\$@"; do [ "\$a" = -exportcert ] && { echo "keytool error: wrong password" >&2; exit 1; }; done
exec "$real_keytool" "\$@"
FAKE
chmod +x "$TMP/fakebin/keytool"
KS2="$TMP/keys2/new.p12"
PATH="$TMP/fakebin:$PATH" expect "keygen whose export fails is refused" 1 bash "$SIGN" keygen --keystore "$KS2"
output_has "  and tells the owner to run keygen again" "run keygen again"
if [[ -e "$KS2" || -e "$KS2.sha256" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  a keystore without its fingerprint file was left behind"
else PASSES=$((PASSES + 1)); echo "ok      and no keystore is left without its fingerprint file"; fi
expect "keygen then works again" 0 bash "$SIGN" keygen --keystore "$KS2"
if [[ -s "$KS2" && -s "$KS2.sha256" ]]; then PASSES=$((PASSES + 1)); echo "ok      and made the keystore and its fingerprint file"
else FAILS=$((FAILS + 1)); echo "FAIL  keygen did not make both files"; fi

finish

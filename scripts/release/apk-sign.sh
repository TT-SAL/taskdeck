#!/bin/bash
# Signs the phone's unsigned release APK with the owner's own release key
# (stage `release`, the owner's item 3, decisions R3 and R10). The owner runs
# it on their own computer (the Mac; Linux works too); the key never enters a
# session, CI or the repository.
#
#   bash scripts/release/apk-sign.sh tools
#       once: checks for a JDK 17 or later (installs none), downloads Google's
#       build-tools 37.0.0 archive for this system (the SHA-256 pinned below,
#       and the SHA-1 of Google's repository manifest it matched when it was
#       pinned), checks it, and unpacks it to ~/.taskdeck-tools/android-sdk/
#       build-tools/37.0.0 after you accept Google's SDK licence. No sdkmanager.
#   bash scripts/release/apk-sign.sh keygen [--keystore <file>]
#       once: makes the release key, by default ~/.taskdeck-signing/taskdeck-release.p12
#       (folder mode 700, file 600); keytool asks for its password. Writes the
#       certificate's SHA-256 beside it as <file>.sha256 (public).
#   bash scripts/release/apk-sign.sh sign <unsigned.apk> [--keystore <file>] [--sha256 <hex>] [--out <file>]
#       each build: checks the download's SHA-256 (when given), the SHA-256 of
#       every build-tools file it runs (apksigner and its jar, zipalign, aapt2,
#       their libraries) against the values pinned below, that the APK is
#       app.taskdeck.phone, unsigned and aligned for 16 KB pages, signs it
#       (apksigner asks for the password), checks that the signer is this key,
#       and that the signed APK holds exactly the unsigned APK's entries with
#       the same bytes (only the signature files are new). Any failure deletes
#       the output. Default output: the input's name with -unsigned replaced by
#       -signed.
#   bash scripts/release/apk-sign.sh status [--keystore <file>]
#       the key's fingerprint, and whether the keystore is where it should be.
#
# Environment:
#   TASKDECK_SIGN_SDK      the Android SDK to use (default ~/.taskdeck-tools/android-sdk,
#                          or $TASKDECK_TOOLS_HOME/android-sdk when that is set)
#   TASKDECK_SIGN_TEST=1   test mode, refused unless CI=true or CLAUDE_CODE_REMOTE=true:
#                          the password from TASKDECK_SIGN_PASSWORD (passed to
#                          keytool and apksigner by the variable's name, never its
#                          value), the SDK licence accepted, --keystore
#                          required and never the default. Only for throwaway keys
#                          (scripts/release/test-apk-sign.sh). The tests may also
#                          set TASKDECK_SIGN_PINS (a file of pins in the format
#                          of bt_pins below, for a fake build-tools folder) and
#                          TASKDECK_SIGN_TOOLS_BASE (where `tools` downloads from,
#                          file: allowed); neither is read outside the test mode.
#
# Plain bash that runs under macOS's own /bin/bash 3.2 and on Linux.
set -euo pipefail

die() { echo "apk-sign: $*" >&2; exit 1; }
say() { echo "apk-sign: $*"; }

# Google's build-tools 37.0.0, one archive per system, from the official
# repository (https://dl.google.com/android/repository/repository2-3.xml). The
# SHA-1s are the manifest's; each archive matched its SHA-1 when its SHA-256 was
# computed and pinned here. sdkmanager (which trusts the manifest it fetches
# over TLS) is not used. The archive holds one folder, android-37.0, which
# becomes build-tools/37.0.0 (macOS: one universal archive for arm64 and x86_64).
BUILD_TOOLS_REVISION="37.0.0"
BUILD_TOOLS_BASE="https://dl.google.com/android/repository"
BUILD_TOOLS_LINUX_ZIP="build-tools_r37_linux.zip"
BUILD_TOOLS_LINUX_SHA1="70954e99f4c3d9d46ee70fa32624672fe7cd6ebe"
BUILD_TOOLS_LINUX_SHA256="01af179347cbcd9c208b7f8171f7b21f6dd1d2f85bcd15e88caa51d5d7b86060"
BUILD_TOOLS_MAC_ZIP="build-tools_r37_macosx.zip"
BUILD_TOOLS_MAC_SHA1="eb080751b2b2028eb3604f571027d6f7b3c46321"
BUILD_TOOLS_MAC_SHA256="b5b1ac529028a49f11b596b89d9b34252e0f39388ee7dbd16ae3110f1c9c5722"

# The files `sign` runs (and what they load), with the SHA-256 each has in the
# archive above, checked before every signing. Linux and macOS differ.
bt_pins() {
    if [ "$TEST" = 1 ] && [ -n "${TASKDECK_SIGN_PINS:-}" ]; then
        cat "$TASKDECK_SIGN_PINS"
        return
    fi
    case "$(uname -s)" in
        Linux) cat <<'EOF'
b47549e373b895ce6ca620d0c7887e674d9615ffa837a86ac601dcfd04adb0f0  apksigner
2defad215d7ff52968a409cde528cdaef7918b115e276b8e3378ca7a178e4180  lib/apksigner.jar
0859ed6e59d3ded7519cd6e6409c0d9ce914af0e09dadc2dce7965ee2e991852  zipalign
0f1c0e560f99db510a76ebc99ad5c3e68438f62e8e8617018a716ca4a589a699  aapt2
9d4c9036e8eca07cb7cf161128c362e8e5550ede7cd7f99078d559c14a5fdf9a  lib64/libc++.so
7eb2812ec39ab5c31f2fc9f906f412c713e76e0d07d6a6911108c7f886e24945  lib64/libc++.so.1
fbd87c8567afbc6dc78e140097fcde234f4a61fa7065e85081d43e442ccd3d24  source.properties
EOF
            ;;
        Darwin) cat <<'EOF'
b47549e373b895ce6ca620d0c7887e674d9615ffa837a86ac601dcfd04adb0f0  apksigner
2defad215d7ff52968a409cde528cdaef7918b115e276b8e3378ca7a178e4180  lib/apksigner.jar
6d99a9d16c7116850414910b04cffd5ba3aaff86db7a6346179d678abe6d25d1  zipalign
13a206c0b022ba3b92f21b6f142f3a4b2d0f3bb1ac0bddfa820ee2c6b00c4c99  aapt2
d705b7475847239f2bf724a77a136e3b2952583d843fac9bd59f03523eb1849a  lib64/libc++.dylib
81d595a293590993f35921b2c19713d94715187cfb5a97af25cc06528b3dbcd7  lib64/libc++.1.dylib
0748497f1df6e6e34e2450a00fbd29327cfcdd59d19aeac4f3b148c73af822f9  lib64/libc++abi.1.dylib
fbd87c8567afbc6dc78e140097fcde234f4a61fa7065e85081d43e442ccd3d24  source.properties
EOF
            ;;
        *) die "no pinned build-tools for $(uname -s) (macOS or Linux only)" ;;
    esac
}

PACKAGE="app.taskdeck.phone"
ALIAS="taskdeck-release"
MIN_SDK=26
DEFAULT_KEYSTORE="$HOME/.taskdeck-signing/taskdeck-release.p12"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd -P)"
SDK="${TASKDECK_SIGN_SDK:-${TASKDECK_TOOLS_HOME:-$HOME/.taskdeck-tools}/android-sdk}"
BT="$SDK/build-tools/$BUILD_TOOLS_REVISION"

TEST=0
if [ "${TASKDECK_SIGN_TEST:-}" = 1 ]; then
    [ "${CI:-}" = true ] || [ "${CLAUDE_CODE_REMOTE:-}" = true ] \
        || die "the test mode runs only in CI or a cloud session (CI=true or CLAUDE_CODE_REMOTE=true)"
    [ -n "${TASKDECK_SIGN_PASSWORD:-}" ] || die "the test mode needs TASKDECK_SIGN_PASSWORD"
    TEST=1
fi

sha256_of() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{ print $1 }'
    else
        sha256sum "$1" | awk '{ print $1 }'
    fi
}
lower() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }
check_hex64() { echo "$1" | grep -Eq '^[0-9a-fA-F]{64}$' || die "$2 is not a SHA-256 (64 hex digits): '$1'"; }

# An absolute path with every symbolic link of its existing part resolved
# (`readlink -f` differs between macOS and Linux). The file itself need not exist.
abspath() {
    local p="$1" rest="" base
    case "$p" in /*) ;; *) p="$PWD/$p" ;; esac
    while [ ! -d "$p" ]; do
        base="$(basename "$p")"
        rest="/$base$rest"
        p="$(dirname "$p")"
    done
    p="$(cd "$p" && pwd -P)"
    [ "$p" = / ] && p=""
    echo "$p$rest"
}

# The JDK: java and keytool, version 17 or later.
need_jdk() {
    local text major
    if ! text="$(java -version 2>&1)"; then
        die "no JDK found (java -version failed). Install a JDK 17 or later, e.g. Temurin from https://adoptium.net, then run this again; this script installs none"
    fi
    major="$(printf '%s\n' "$text" | sed -n 's/.* version "\([0-9][0-9]*\)\(\.\([0-9][0-9]*\)\)\{0,1\}.*/\1 \3/p' | head -1)"
    case "$major" in
        "1 "*) major="${major#1 }" ;;
        *) major="${major%% *}" ;;
    esac
    echo "$major" | grep -Eq '^[0-9]+$' || die "cannot read the JDK's version from: $(printf '%s\n' "$text" | grep -m1 version)"
    [ "$major" -ge 17 ] || die "the JDK is version $major; 17 or later is needed (e.g. Temurin from https://adoptium.net)"
    command -v keytool >/dev/null 2>&1 || die "keytool is not on PATH (it comes with the JDK)"
    JDK_MAJOR="$major"
}

# Every file bt_pins lists, in the folder $1, hashed and compared; fails closed.
check_pins() {
    local root="$1" sum rel got n=0
    while read -r sum rel; do
        [ -n "$sum" ] || continue
        check_hex64 "$sum" "a pinned SHA-256"
        { [ -f "$root/$rel" ] && [ ! -L "$root/$rel" ]; } \
            || die "$root/$rel is missing or not a plain file: remove $root and run 'bash scripts/release/apk-sign.sh tools' again"
        got="$(sha256_of "$root/$rel")"
        [ "$got" = "$sum" ] \
            || die "$root/$rel has SHA-256 $got, not the pinned $sum: these are not Google's build-tools $BUILD_TOOLS_REVISION. Nothing was run; do not use this folder. Remove it and run 'bash scripts/release/apk-sign.sh tools' again"
        n=$((n + 1))
    done <<EOF
$(bt_pins)
EOF
    [ "$n" -gt 0 ] || die "no pinned build-tools files"
}

need_build_tools() {
    local t
    for t in apksigner zipalign aapt2; do
        [ -x "$BT/$t" ] || die "$BT/$t is missing: run 'bash scripts/release/apk-sign.sh tools' first"
    done
    [ ! -L "$BT" ] || die "$BT is a symbolic link: the build-tools must be a plain folder"
    check_pins "$BT"
}

# The keystore's path, refused where it must not be.
keystore_path() {
    local ks="$1" p dir low
    if [ "$TEST" = 1 ]; then
        [ -n "$ks" ] || die "the test mode needs --keystore"
    fi
    [ -n "$ks" ] || ks="$DEFAULT_KEYSTORE"
    p="$(abspath "$ks")"
    if [ "$TEST" = 1 ] && [ "$p" = "$(abspath "$DEFAULT_KEYSTORE")" ]; then
        die "the test mode never uses the default keystore"
    fi
    echo "$p"
}

refuse_bad_place() {
    local p="$1" d low home
    # Inside a git work tree (a .git folder or file in any parent).
    d="$(dirname "$p")"
    while :; do
        [ ! -e "$d/.git" ] || die "$p is inside a git work tree ($d): the key never goes into a repository"
        [ "$d" != / ] && [ -n "$d" ] || break
        d="$(dirname "$d")"
    done
    # The usual synced folders.
    low="$(lower "$p")"
    case "$low" in
        */library/mobile\ documents/*) die "$p is in iCloud Drive: keep the key out of synced folders" ;;
        */library/cloudstorage/*) die "$p is in ~/Library/CloudStorage (a synced folder)" ;;
        *onedrive*) die "$p is in a OneDrive folder (a synced folder)" ;;
        *dropbox*) die "$p is in a Dropbox folder (a synced folder)" ;;
        *google\ drive*|*googledrive*) die "$p is in a Google Drive folder (a synced folder)" ;;
    esac
    return 0
}

# ---------------------------------------------------------------------------
cmd_tools() {
    [ "$#" -eq 0 ] || die "usage: apk-sign.sh tools"
    need_jdk
    say "JDK $JDK_MAJOR found"
    local zip sha256 sha1
    case "$(uname -s)" in
        Darwin) zip="$BUILD_TOOLS_MAC_ZIP" sha256="$BUILD_TOOLS_MAC_SHA256" sha1="$BUILD_TOOLS_MAC_SHA1" ;;
        Linux)
            [ "$(uname -m)" = x86_64 ] || die "no pinned build-tools for Linux $(uname -m) (x86_64 only)"
            zip="$BUILD_TOOLS_LINUX_ZIP" sha256="$BUILD_TOOLS_LINUX_SHA256" sha1="$BUILD_TOOLS_LINUX_SHA1" ;;
        *) die "no pinned build-tools for $(uname -s) (macOS or Linux x86_64 only)" ;;
    esac
    local base="$BUILD_TOOLS_BASE" protos="=https"
    if [ "$TEST" = 1 ] && [ -n "${TASKDECK_SIGN_TOOLS_BASE:-}" ]; then
        base="$TASKDECK_SIGN_TOOLS_BASE"
        protos="=https,file"
    fi
    if [ -d "$BT" ] && [ ! -L "$BT" ] && ( check_pins "$BT" ) >/dev/null 2>&1; then
        say "the build-tools $BUILD_TOOLS_REVISION in $BT match the pinned SHA-256s"
        return 0
    fi
    command -v curl >/dev/null 2>&1 || die "curl is needed"
    command -v unzip >/dev/null 2>&1 || die "unzip is needed"
    if [ "$TEST" = 1 ]; then
        say "test mode: Google's SDK licence accepted"
    else
        say "the build-tools are Google's, under the Android Software Development Kit License Agreement:"
        say "  https://developer.android.com/studio/terms"
        printf 'apk-sign: read it, then type y and press Return to accept (anything else stops here): '
        local answer=""
        read -r answer || true
        [ "$answer" = y ] || [ "$answer" = Y ] || die "the licence was not accepted: nothing installed"
    fi
    local work
    work="$(mktemp -d "${TMPDIR:-/tmp}/apk-sign-tools.XXXXXX")"
    # shellcheck disable=SC2064 # expanded now on purpose
    trap "rm -rf '$work'" EXIT
    say "downloading $base/$zip"
    curl -fL --proto "$protos" --tlsv1.2 -o "$work/$zip" "$base/$zip" || die "the download failed"
    local got
    got="$(sha256_of "$work/$zip")"
    [ "$got" = "$sha256" ] || die "the archive's SHA-256 is $got, not the pinned $sha256: nothing installed"
    say "SHA-256 matches the pinned $sha256 (Google's manifest lists SHA-1 $sha1)"
    unzip -q "$work/$zip" -d "$work/x" || die "the archive does not unpack"
    local top="$work/x/android-${BUILD_TOOLS_REVISION%.0}"
    [ -d "$top" ] || die "the archive has no android-${BUILD_TOOLS_REVISION%.0} folder"
    check_pins "$top"
    say "every pinned file inside matches"
    grep -q "^Pkg.Revision=$BUILD_TOOLS_REVISION\$" "$top/source.properties" \
        || die "the archive is not revision $BUILD_TOOLS_REVISION"
    mkdir -p "$SDK/build-tools"
    rm -rf "$BT"
    mv "$top" "$BT"
    rm -rf "$work"
    trap - EXIT
    need_build_tools
    say "installed the build-tools $BUILD_TOOLS_REVISION in $BT"
    say "tools ready: $BT"
}

cmd_keygen() {
    local ks=""
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --keystore) [ "$#" -ge 2 ] || die "--keystore needs a file"; ks="$2"; shift 2 ;;
            *) die "usage: apk-sign.sh keygen [--keystore <file>]" ;;
        esac
    done
    need_jdk
    ks="$(keystore_path "$ks")"
    [ ! -e "$ks" ] && [ ! -L "$ks" ] || die "$ks exists: a release key is made once, and never replaced (no update could be installed over the app)"
    [ ! -e "$ks.sha256" ] || die "$ks.sha256 exists without its keystore: move it away first"
    refuse_bad_place "$ks"
    local dir
    dir="$(dirname "$ks")"
    if [ ! -d "$dir" ]; then
        mkdir -p "$dir"
        chmod 700 "$dir"
    elif [ "$ks" = "$(abspath "$DEFAULT_KEYSTORE")" ]; then
        chmod 700 "$dir"
    fi
    umask 077
    say "making the release key in $ks (EC P-256, 30 years)"
    if [ "$TEST" = 1 ]; then
        keytool -genkeypair -noprompt -keystore "$ks" -storetype PKCS12 -storepass:env TASKDECK_SIGN_PASSWORD \
            -alias "$ALIAS" -keyalg EC -groupname secp256r1 -sigalg SHA256withECDSA -validity 10950 \
            -dname "CN=TaskDeck release" >/dev/null 2>&1 || { rm -f "$ks"; die "keytool -genkeypair failed"; }
    else
        say "keytool asks for the new password twice: choose a long one and keep it in your password manager"
        keytool -genkeypair -keystore "$ks" -storetype PKCS12 \
            -alias "$ALIAS" -keyalg EC -groupname secp256r1 -sigalg SHA256withECDSA -validity 10950 \
            -dname "CN=TaskDeck release" || { rm -f "$ks"; die "keytool -genkeypair failed"; }
    fi
    chmod 600 "$ks"
    local der fp
    der="$(mktemp "${TMPDIR:-/tmp}/apk-sign-cert.XXXXXX")"
    if [ "$TEST" = 1 ]; then
        keytool -exportcert -keystore "$ks" -storetype PKCS12 -storepass:env TASKDECK_SIGN_PASSWORD \
            -alias "$ALIAS" -file "$der" >/dev/null 2>&1 || { rm -f "$der" "$ks"; die "keytool -exportcert failed; the new keystore was removed (nothing was signed with it): run keygen again"; }
    else
        say "keytool asks for the password once more, to read the certificate's fingerprint"
        keytool -exportcert -keystore "$ks" -storetype PKCS12 -alias "$ALIAS" -file "$der" >/dev/null \
            || { rm -f "$der" "$ks"; die "keytool -exportcert failed (a mistyped password, most often); the new keystore was removed, nothing was signed with it: run keygen again"; }
    fi
    fp="$(lower "$(sha256_of "$der")")"
    rm -f "$der"
    umask 022
    echo "$fp" >"$ks.sha256"
    chmod 644 "$ks.sha256"
    say "the keystore: $ks"
    say "its certificate's SHA-256 (also in $ks.sha256, public): $fp"
    echo
    echo "  Back the keystore up now, to a second, encrypted place (an encrypted USB stick or disk image),"
    echo "  with its password kept apart from it. A lost key means no update can ever be installed over"
    echo "  the app: the phone would have to uninstall it, and its data with it."
}

cmd_sign() {
    local apk="" ks="" want="" out=""
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --keystore) [ "$#" -ge 2 ] || die "--keystore needs a file"; ks="$2"; shift 2 ;;
            --sha256) [ "$#" -ge 2 ] || die "--sha256 needs a value"; want="$2"; shift 2 ;;
            --out) [ "$#" -ge 2 ] || die "--out needs a file"; out="$2"; shift 2 ;;
            -*) die "unknown option $1" ;;
            *) [ -z "$apk" ] || die "one APK at a time"; apk="$1"; shift ;;
        esac
    done
    [ -n "$apk" ] || die "usage: apk-sign.sh sign <unsigned.apk> [--keystore <file>] [--sha256 <hex>] [--out <file>]"
    [ -f "$apk" ] || die "no file at $apk"
    # The download first: it is what the run's summary page lists.
    if [ -n "$want" ]; then
        check_hex64 "$want" "--sha256"
        local got
        got="$(sha256_of "$apk")"
        [ "$got" = "$(lower "$want")" ] || die "$apk has SHA-256 $got, not $(lower "$want"): not the build the run lists; nothing signed"
        say "SHA-256 matches: $got"
    fi
    need_jdk
    need_build_tools
    ks="$(keystore_path "$ks")"
    [ -f "$ks" ] || die "no keystore at $ks (keygen makes it, once)"
    [ -f "$ks.sha256" ] || die "no $ks.sha256 beside the keystore"
    local pinned
    pinned="$(lower "$(tr -d ' \n\r' <"$ks.sha256")")"
    check_hex64 "$pinned" "$ks.sha256"

    local badging
    badging="$("$BT/aapt2" dump badging "$apk" 2>/dev/null)" || die "aapt2 cannot read $apk: not an APK"
    printf '%s\n' "$badging" | grep -q "^package: name='$PACKAGE' " \
        || die "$apk is not $PACKAGE ($(printf '%s\n' "$badging" | sed -n "s/^package: name='\([^']*\)'.*/\1/p" | head -1))"
    say "package $PACKAGE"
    # Unsigned: no v1 signature files, no APK Signing Block, and apksigner finds nothing to verify.
    if unzip -l "$apk" 2>/dev/null | grep -Eiq ' META-INF/[^/]*\.(RSA|DSA|EC|SF)$' ||
        LC_ALL=C grep -aqF 'APK Sig Block 42' "$apk" ||
        "$BT/apksigner" verify "$apk" >/dev/null 2>&1; then
        die "$apk is already signed: sign the unsigned APK the run built"
    fi
    say "unsigned"
    "$BT/zipalign" -c -P 16 -v 4 "$apk" >/dev/null 2>&1 || die "zipalign -c -P 16 -v 4 fails: $apk is not aligned for 16 KB pages"
    say "aligned (zipalign -c -P 16 -v 4)"

    if [ -z "$out" ]; then
        case "$apk" in
            *-unsigned.apk) out="${apk%-unsigned.apk}-signed.apk" ;;
            *.apk) out="${apk%.apk}-signed.apk" ;;
            *) out="$apk-signed.apk" ;;
        esac
    fi
    [ ! -e "$out" ] || die "$out exists: move it away or name another with --out"
    if [ "$TEST" = 1 ]; then
        "$BT/apksigner" sign --ks "$ks" --ks-type PKCS12 --ks-key-alias "$ALIAS" --ks-pass env:TASKDECK_SIGN_PASSWORD \
            --min-sdk-version "$MIN_SDK" --out "$out" "$apk" >/dev/null 2>&1 || { rm -f "$out" "$out.idsig"; die "apksigner sign failed"; }
    else
        say "apksigner asks for the keystore's password"
        "$BT/apksigner" sign --ks "$ks" --ks-type PKCS12 --ks-key-alias "$ALIAS" \
            --min-sdk-version "$MIN_SDK" --out "$out" "$apk" || { rm -f "$out" "$out.idsig"; die "apksigner sign failed"; }
    fi
    local text n signer
    if ! text="$("$BT/apksigner" verify --min-sdk-version "$MIN_SDK" --print-certs "$out" 2>&1)"; then
        rm -f "$out" "$out.idsig"
        die "apksigner verify fails on the signed APK: $(printf '%s\n' "$text" | head -3)"
    fi
    # "Signer #1 certificate SHA-256 digest: ..." or, from build-tools 37 on,
    # "V3.0 Signer: certificate SHA-256 digest: ...": every signer named must be one key.
    signer="$(printf '%s\n' "$text" | sed -n 's/^.*[Ss]igner.* certificate SHA-256 digest: \([0-9a-fA-F]*\)$/\1/p' |
        tr '[:upper:]' '[:lower:]' | sort -u)"
    n="$(printf '%s\n' "$signer" | grep -c . || true)"
    if [ "$n" != 1 ] || [ "$(lower "$signer")" != "$pinned" ]; then
        rm -f "$out" "$out.idsig"
        die "the signed APK's signer is $(echo ${signer:-unknown}) ($n distinct), not the key of $ks.sha256 ($pinned): removed"
    fi
    # The signer's own verify is no proof that it signed what it was given: compare the
    # entries with the unsigned input, with a program of this repository (not of build-tools).
    local cmp
    if ! cmp="$(java "$SCRIPT_DIR/ApkCompare.java" "$apk" "$out" 2>&1 | grep -v '^Picked up ')" ||
        ! printf '%s\n' "$cmp" | grep -q 'all identical'; then
        rm -f "$out" "$out.idsig"
        die "the signed APK is not the unsigned APK plus its signature; removed it. $(printf '%s\n' "$cmp" | head -6 | tr '\n' ';')"
    fi
    say "the signed APK holds the unsigned APK's entries, byte for byte ($cmp)"
    "$BT/zipalign" -c -P 16 -v 4 "$out" >/dev/null 2>&1 || { rm -f "$out" "$out.idsig"; die "the signed APK is not aligned for 16 KB pages: removed"; }
    say "signed and verified: the signer is $pinned"
    say "signed APK: $out"
    say "its SHA-256: $(sha256_of "$out")"
    echo
    echo "  Install it over the app with:  adb install -r \"$out\""
}

cmd_status() {
    local ks=""
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --keystore) [ "$#" -ge 2 ] || die "--keystore needs a file"; ks="$2"; shift 2 ;;
            *) die "usage: apk-sign.sh status [--keystore <file>]" ;;
        esac
    done
    ks="$(keystore_path "$ks")"
    if [ -f "$ks" ]; then
        say "keystore: $ks ($(ls -l "$ks" | awk '{ print $1 }'))"
    else
        say "keystore: none at $ks"
    fi
    if [ -f "$ks.sha256" ]; then
        say "certificate SHA-256: $(tr -d ' \n\r' <"$ks.sha256")"
    else
        say "certificate SHA-256: no $ks.sha256"
    fi
    if [ "$ks" = "$(abspath "$DEFAULT_KEYSTORE")" ]; then
        say "this is the default place"
    else
        say "this is not the default place ($DEFAULT_KEYSTORE): pass --keystore to every command"
    fi
    if [ -x "$BT/apksigner" ]; then say "build-tools: $BT"; else say "build-tools: not installed (run tools)"; fi
}

[ "$#" -ge 1 ] || die "usage: apk-sign.sh tools | keygen | sign | status (see the head of this script)"
command="$1"
shift
case "$command" in
    tools) cmd_tools "$@" ;;
    keygen) cmd_keygen "$@" ;;
    sign) cmd_sign "$@" ;;
    status) cmd_status "$@" ;;
    *) die "unknown command $command (tools, keygen, sign, status)" ;;
esac

#!/bin/bash
# Signs the phone's unsigned release APK with the owner's own release key
# (stage `release`, the owner's item 3, decisions R3 and R10). The owner runs
# it on their own computer (the Mac; Linux works too); the key never enters a
# session, CI or the repository.
#
#   bash scripts/release/apk-sign.sh tools
#       once: checks for a JDK 17 or later (installs none), installs Android's
#       command-line tools (the revision scripts/dev-setup.sh pins, checked
#       against the SHA-256 below) and build-tools;37.0.0 into
#       ~/.taskdeck-tools/android-sdk. sdkmanager shows the licence to accept.
#   bash scripts/release/apk-sign.sh keygen [--keystore <file>]
#       once: makes the release key, by default ~/.taskdeck-signing/taskdeck-release.p12
#       (folder mode 700, file 600); keytool asks for its password. Writes the
#       certificate's SHA-256 beside it as <file>.sha256 (public).
#   bash scripts/release/apk-sign.sh sign <unsigned.apk> [--keystore <file>] [--sha256 <hex>] [--out <file>]
#       each build: checks the download's SHA-256 (when given), that the APK
#       is app.taskdeck.phone, unsigned and aligned for 16 KB pages, signs it
#       (apksigner asks for the password) and checks that the signer is this
#       key. Default output: the input's name with -unsigned replaced by -signed.
#   bash scripts/release/apk-sign.sh status [--keystore <file>]
#       the key's fingerprint, and whether the keystore is where it should be.
#
# Environment:
#   TASKDECK_SIGN_SDK      the Android SDK to use (default ~/.taskdeck-tools/android-sdk,
#                          or $TASKDECK_TOOLS_HOME/android-sdk when that is set)
#   TASKDECK_SIGN_TEST=1   test mode, refused unless CI=true or CLAUDE_CODE_REMOTE=true:
#                          the password from TASKDECK_SIGN_PASSWORD (passed to
#                          keytool and apksigner by the variable's name, never its
#                          value), sdkmanager's licence accepted, --keystore
#                          required and never the default. Only for throwaway keys
#                          (scripts/release/test-apk-sign.sh).
#
# Plain bash that runs under macOS's own /bin/bash 3.2 and on Linux.
set -euo pipefail

die() { echo "apk-sign: $*" >&2; exit 1; }
say() { echo "apk-sign: $*"; }

# The command-line tools of scripts/dev-setup.sh (CMDLINE_TOOLS_VERSION, build
# 15859902), for each system. Google publishes these SHA-256s on
# developer.android.com/studio ("Command line tools only"); each archive
# matched its value, and the SHA-1 of Google's repository manifest
# (repository2-3.xml), when it was pinned here.
CMDLINE_TOOLS_VERSION="22.0"
CMDLINE_TOOLS_BASE="https://dl.google.com/android/repository"
CMDLINE_TOOLS_LINUX="commandlinetools-linux-15859902_latest.zip"
CMDLINE_TOOLS_LINUX_SHA256="4e4c464f145a7512b57d088ac6c278c03c9eea610886b35a5e0804e74eedf583"
CMDLINE_TOOLS_MAC_ARM64="commandlinetools-mac_arm64-15859902_latest.zip"
CMDLINE_TOOLS_MAC_ARM64_SHA256="835b62a26162b229b441d1f6d4680383815a270809eb33522c0d480fa5002c4e"
CMDLINE_TOOLS_MAC_X86_64="commandlinetools-mac_x86_64-15859902_latest.zip"
CMDLINE_TOOLS_MAC_X86_64_SHA256="c5a6378ab5cf7e0d5701921405115befff13e9ff7417fb588389338f8bd050f3"
BUILD_TOOLS_PACKAGE="build-tools;37.0.0"
BUILD_TOOLS_REVISION="37.0.0"

PACKAGE="app.taskdeck.phone"
ALIAS="taskdeck-release"
MIN_SDK=26
DEFAULT_KEYSTORE="$HOME/.taskdeck-signing/taskdeck-release.p12"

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

need_build_tools() {
    local t
    for t in apksigner zipalign aapt2; do
        [ -x "$BT/$t" ] || die "$BT/$t is missing: run 'bash scripts/release/apk-sign.sh tools' first"
    done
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
    local os arch zip sum
    os="$(uname -s)" arch="$(uname -m)"
    case "$os/$arch" in
        Darwin/arm64) zip="$CMDLINE_TOOLS_MAC_ARM64" sum="$CMDLINE_TOOLS_MAC_ARM64_SHA256" ;;
        Darwin/x86_64) zip="$CMDLINE_TOOLS_MAC_X86_64" sum="$CMDLINE_TOOLS_MAC_X86_64_SHA256" ;;
        Linux/x86_64) zip="$CMDLINE_TOOLS_LINUX" sum="$CMDLINE_TOOLS_LINUX_SHA256" ;;
        *) die "no pinned command-line tools for $os $arch (macOS or Linux x86_64 only)" ;;
    esac
    local ct="$SDK/cmdline-tools/$CMDLINE_TOOLS_VERSION"
    if [ -x "$ct/bin/sdkmanager" ]; then
        say "the command-line tools $CMDLINE_TOOLS_VERSION are already in $ct"
    else
        command -v curl >/dev/null 2>&1 || die "curl is needed"
        command -v unzip >/dev/null 2>&1 || die "unzip is needed"
        local work
        work="$(mktemp -d "${TMPDIR:-/tmp}/apk-sign-tools.XXXXXX")"
        # shellcheck disable=SC2064 # expanded now on purpose
        trap "rm -rf '$work'" EXIT
        say "downloading $CMDLINE_TOOLS_BASE/$zip"
        curl -fL --proto '=https' --tlsv1.2 -o "$work/$zip" "$CMDLINE_TOOLS_BASE/$zip" || die "the download failed"
        local got
        got="$(sha256_of "$work/$zip")"
        [ "$got" = "$sum" ] || die "the archive's SHA-256 is $got, not the pinned $sum: nothing installed"
        say "SHA-256 matches the pinned $sum"
        unzip -q "$work/$zip" -d "$work/x"
        [ -x "$work/x/cmdline-tools/bin/sdkmanager" ] || die "the archive has no cmdline-tools/bin/sdkmanager"
        mkdir -p "$SDK/cmdline-tools"
        rm -rf "$ct"
        mv "$work/x/cmdline-tools" "$ct"
        rm -rf "$work"
        trap - EXIT
        say "installed the command-line tools $CMDLINE_TOOLS_VERSION in $ct"
    fi
    local sdkm="$ct/bin/sdkmanager"
    if [ -f "$BT/source.properties" ] && grep -q "^Pkg.Revision=$BUILD_TOOLS_REVISION\$" "$BT/source.properties"; then
        say "$BUILD_TOOLS_PACKAGE is already in $BT"
    else
        if [ "$TEST" = 1 ]; then
            say "test mode: accepting the SDK licences"
            (set +o pipefail; yes 2>/dev/null | "$sdkm" --sdk_root="$SDK" --licenses >/dev/null) || die "sdkmanager --licenses failed"
        else
            say "sdkmanager shows Google's licences: read them and answer y to accept (n stops here)"
            "$sdkm" --sdk_root="$SDK" --licenses || die "sdkmanager --licenses failed"
        fi
        say "installing $BUILD_TOOLS_PACKAGE (sdkmanager checks Google's SHA-1 of the archive)"
        "$sdkm" --sdk_root="$SDK" --install "$BUILD_TOOLS_PACKAGE" </dev/null >/dev/null || die "sdkmanager --install failed"
        grep -q "^Pkg.Revision=$BUILD_TOOLS_REVISION\$" "$BT/source.properties" 2>/dev/null \
            || die "after sdkmanager, $BT is not revision $BUILD_TOOLS_REVISION"
        say "installed $BUILD_TOOLS_PACKAGE in $BT"
    fi
    need_build_tools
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
            -alias "$ALIAS" -file "$der" >/dev/null 2>&1 || { rm -f "$der"; die "keytool -exportcert failed"; }
    else
        say "keytool asks for the password once more, to read the certificate's fingerprint"
        keytool -exportcert -keystore "$ks" -storetype PKCS12 -alias "$ALIAS" -file "$der" >/dev/null \
            || { rm -f "$der"; die "keytool -exportcert failed (the keystore is made; rerun 'status' to write its fingerprint)"; }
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

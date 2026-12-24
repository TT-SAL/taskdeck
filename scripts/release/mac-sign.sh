#!/bin/bash
# Signs the macOS app with the owner's own local identity, "TaskDeck Local",
# so that every build is the same signer to the Keychain and the app's storage
# key (docs/sync/spec/device.md §12.4) keeps working across updates (stage
# `release`, the owner's item 2, decision R10; SYNC.md §8, V1-8). The owner
# runs it on their Mac; the identity never leaves it.
#
#   bash scripts/release/mac-sign.sh identity
#       once: makes "TaskDeck Local", a self-signed code-signing certificate of
#       20 years and its RSA 3072 key, in a keychain of its own,
#       ~/Library/Keychains/taskdeck-signing.keychain-db. `security` asks for
#       that keychain's new password at the terminal; it locks after 5 minutes
#       and on sleep, and no application is pre-authorised (never click
#       "Always Allow"). Writes the certificate's SHA-1 and SHA-256 beside it,
#       taskdeck-signing.fingerprint (public), and prints them.
#   bash scripts/release/mac-sign.sh sign <zip or .app> [--sha256 <hex>] [--into <folder>]
#       each build: checks the zip's SHA-256 (when given: the run's summary page
#       lists it), opens it, checks the bundle, signs it with "TaskDeck Local"
#       (hardened runtime), verifies that it names this identity, installs it
#       into <folder> (default ~/Applications) and prints the data folder the
#       app will use. `security` asks for the signing keychain's password, and
#       macOS asks once more in a window ("codesign wants to sign using key"):
#       type it and click "Allow", never "Always Allow".
#       The app that opens the real board (app.taskdeck.desktop) is signed only as a release:
#       from the downloaded zip, with this checkout at a v* tag that the release key signed
#       (your own ~/.taskdeck-signing/allowed_signers), and with GitHub's attestation that
#       the release workflow built this very file from that tag. Any other build of it, a
#       pull request's among them, is refused: its code would run beside the signing keys,
#       under the name the board's storage key is given to.
#   bash scripts/release/mac-sign.sh status [<app>...]
#       the fingerprints, whether the signing keychain is locked, and for each
#       installed bundle (default: ~/Applications' TaskDeck apps) its designated
#       requirement and whether it is this identity's.
#
# A test mode for CI only (scripts/release/test-mac-sign.sh): TASKDECK_SIGN_TEST=1,
# refused unless CI=true. The keychain is $TASKDECK_SIGN_KEYCHAIN (a path
# ending in .keychain-db) and its password $TASKDECK_SIGN_KEYCHAIN_PASSWORD;
# nothing prompts, the key's partition list lets codesign run without a
# window, and `sign` needs --into.
#
# macOS only, with its own tools (security, codesign, ditto, xattr, PlistBuddy,
# /usr/bin/openssl, which is LibreSSL); plain bash that runs under macOS's own
# /bin/bash 3.2. Nothing here needs Xcode or its command-line tools.
set -euo pipefail

die() { echo "mac-sign: $*" >&2; exit 1; }
say() { echo "mac-sign: $*"; }

[ "$(uname -s)" = Darwin ] || die "macOS only"

NAME="TaskDeck Local"
ID_PREFIX="app.taskdeck.desktop"
REHEARSAL_ID="app.taskdeck.desktop.rehearsal"
OPENSSL=/usr/bin/openssl
PLISTBUDDY=/usr/libexec/PlistBuddy

TEST=0
if [ "${TASKDECK_SIGN_TEST:-}" = 1 ]; then
    [ "${CI:-}" = true ] || die "the test mode runs only in CI (CI=true)"
    KC="${TASKDECK_SIGN_KEYCHAIN:-}"
    [ -n "$KC" ] || die "the test mode needs TASKDECK_SIGN_KEYCHAIN"
    [ -n "${TASKDECK_SIGN_KEYCHAIN_PASSWORD:-}" ] || die "the test mode needs TASKDECK_SIGN_KEYCHAIN_PASSWORD"
    TEST=1
else
    KC="$HOME/Library/Keychains/taskdeck-signing.keychain-db"
fi
case "$KC" in
    /*.keychain-db) ;;
    *) die "the signing keychain must be an absolute path ending in .keychain-db: $KC" ;;
esac
FP_FILE="${KC%.keychain-db}.fingerprint"

lower() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }

# The pinned SHA-1 (as codesign names a certificate, lowercase, no colons).
pinned_sha1() {
    [ -f "$FP_FILE" ] || die "no $FP_FILE: run 'identity' first (once)"
    local h
    h="$(sed -n 's/^SHA-1 *//p' "$FP_FILE" | tr -d ': ' | tr '[:upper:]' '[:lower:]')"
    echo "$h" | grep -Eq '^[0-9a-f]{40}$' || die "$FP_FILE holds no SHA-1"
    echo "$h"
}

# The signing keychain on the user's keychain search list. codesign finds a
# signing identity only in a keychain of that list, --keychain or not (the
# first CI run: "no identity found" with and without a trust setting; GitHub's
# own recipe for signing on its runners adds the keychain the same way). The
# keychain stays locked outside signing.
search_list_add() {
    local line found=0
    local list=()
    while IFS= read -r line; do
        line="${line#"${line%%[![:space:]]*}"}"
        line="${line#\"}"
        line="${line%\"}"
        [ -n "$line" ] || continue
        [ "$line" = "$KC" ] && found=1
        list+=("$line")
    done <<EOF
$(security list-keychains -d user)
EOF
    [ "$found" = 1 ] && return 0
    if [ "${#list[@]}" -eq 0 ]; then
        security list-keychains -d user -s "$KC"
    else
        security list-keychains -d user -s "${list[@]}" "$KC"
    fi || die "the signing keychain could not be put on the keychain search list"
}

# What codesign could see, when it refused an identity: the search list and
# the identities of the signing keychain (public: names and certificate hashes).
codesign_seen() {
    say "the keychain search list:"
    security list-keychains -d user 2>&1 | sed 's/^/    /'
    say "code-signing identities in $KC (valid or not):"
    security find-identity -p codesigning "$KC" 2>&1 | sed 's/^/    /'
}

unlock() {
    search_list_add
    if [ "$TEST" = 1 ]; then
        security unlock-keychain -p "$TASKDECK_SIGN_KEYCHAIN_PASSWORD" "$KC"
    else
        say "1 of 2: security asks, here, for the signing keychain's password, to unlock it"
        say "2 of 2: then a window asks for it once more, to let codesign use the key: click Allow (never Always Allow)"
        security unlock-keychain "$KC"
    fi
}
lock() { security lock-keychain "$KC" >/dev/null 2>&1 || true; }

# In the test mode a command that waits for a window nobody can click (CI has
# no screen) is stopped after 120 s, so the run fails and says so instead of
# hanging to the job's timeout. In the owner's mode the command runs as it is.
limited() {
    if [ "$TEST" = 1 ]; then
        perl -e 'alarm shift @ARGV; exec @ARGV or die "exec: $!\n"' 120 "$@"
    else
        "$@"
    fi
}

# Whether a keychain is locked, without unlocking it or asking anything:
# SecKeychainGetStatus through JavaScript for Automation (osascript).
kc_state() {
    osascript -l JavaScript - "$1" 2>/dev/null <<'EOF' || echo "unknown (osascript failed)"
ObjC.import('Security');
function run(argv) {
    var kc = Ref();
    var r = $.SecKeychainOpen(argv[0], kc);
    if (r !== 0) return 'unknown (SecKeychainOpen ' + r + ')';
    var st = Ref();
    r = $.SecKeychainGetStatus(kc[0], st);
    if (r !== 0) return 'unknown (SecKeychainGetStatus ' + r + ')';
    return (st[0] & 1) ? 'unlocked' : 'locked';
}
EOF
}

# Every H"..." of a bundle's designated requirement must be the pinned SHA-1,
# and it must name the identifier: "the same identity as every earlier build".
dr_of() { codesign -d -r- "$1" 2>&1 | sed -n 's/^designated => //p'; }
dr_is_ours() {
    local dr="$1" ident="$2" sha1="$3" hashes
    case "$dr" in *"identifier \"$ident\""*) ;; *) return 1 ;; esac
    hashes="$(printf '%s\n' "$dr" | grep -o 'H"[0-9a-fA-F]*"' | tr -d 'H"' | tr '[:upper:]' '[:lower:]' | sort -u)"
    [ "$hashes" = "$sha1" ]
}

bundle_id() { "$PLISTBUDDY" -c 'Print :CFBundleIdentifier' "$1/Contents/Info.plist" 2>/dev/null; }

# ---------------------------------------------------------------------------
cmd_identity() {
    [ "$#" -eq 0 ] || die "usage: mac-sign.sh identity"
    [ ! -e "$KC" ] || die "$KC exists: the identity is made once (status shows it)"
    [ ! -e "${KC%-db}" ] || die "${KC%-db} exists: the identity is made once"
    [ ! -e "$FP_FILE" ] || die "$FP_FILE exists without its keychain: move it away first"
    [ -x "$OPENSSL" ] || die "$OPENSSL is missing"
    mkdir -p "$(dirname "$KC")"

    local work
    work="$(mktemp -d "${TMPDIR:-/tmp}/taskdeck-identity.XXXXXX")"
    chmod 700 "$work"
    # shellcheck disable=SC2064 # expanded now on purpose
    trap "rm -rf '$work'; security lock-keychain '$KC' >/dev/null 2>&1 || true" EXIT
    trap 'exit 130' INT TERM HUP
    umask 077

    cat >"$work/req.cnf" <<'EOF'
[req]
distinguished_name = dn
prompt = no
x509_extensions = ext
[dn]
CN = TaskDeck Local
[ext]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
subjectKeyIdentifier = hash
EOF
    local serial
    serial="0x$(head -c 8 /dev/urandom | od -An -tx1 | tr -d ' \n' | sed 's/^./7/')"
    "$OPENSSL" req -x509 -new -newkey rsa:3072 -nodes -sha256 -days 7305 -set_serial "$serial" \
        -config "$work/req.cnf" -keyout "$work/key.pem" -out "$work/cert.pem" >/dev/null 2>&1 \
        || die "openssl req failed"
    local text
    text="$("$OPENSSL" x509 -in "$work/cert.pem" -noout -text)"
    case "$text" in *"Code Signing"*) ;; *) die "the certificate lacks the code-signing usage" ;; esac
    # The key goes into the keychain through a PKCS#12 file with a throwaway
    # passphrase. `security import` takes that passphrase only as an argument
    # (-P); it protects a file in this mode-700 folder for a few seconds.
    local p12pass
    p12pass="$(head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    TASKDECK_P12_PASS="$p12pass" "$OPENSSL" pkcs12 -export -inkey "$work/key.pem" -in "$work/cert.pem" \
        -name "$NAME" -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -passout env:TASKDECK_P12_PASS \
        -out "$work/id.p12" || die "openssl pkcs12 failed"
    rm -f "$work/key.pem"

    if [ "$TEST" = 1 ]; then
        security create-keychain -p "$TASKDECK_SIGN_KEYCHAIN_PASSWORD" "$KC"
    else
        say "1 of 2: security asks, here, for the new signing keychain's password, twice: a long one,"
        say "kept in your password manager (not your login password: this keychain is only for signing TaskDeck)"
        security create-keychain "$KC"
    fi
    [ -f "$KC" ] || die "security create-keychain made no $KC"
    security set-keychain-settings -l -u -t 300 "$KC"
    # A keychain just made is unlocked: the owner's mode asks for its password no
    # third time here (the rehearsal of 2026-11-29: "asked for keychain password
    # multiple times"). The test mode unlocks it as before.
    search_list_add
    if [ "$TEST" = 1 ]; then unlock; fi
    # No -T and no -A: no application is pre-authorised, so macOS asks before
    # each signature (click Allow, never Always Allow). -x: the key cannot be
    # exported. The test mode alone pre-authorises codesign: a CI runner shows
    # no window to click, and codesign would wait for it to the job's timeout.
    if [ "$TEST" = 1 ]; then
        security import "$work/id.p12" -k "$KC" -f pkcs12 -x -P "$p12pass" -T /usr/bin/codesign >/dev/null \
            || die "security import failed"
    else
        security import "$work/id.p12" -k "$KC" -f pkcs12 -x -P "$p12pass" >/dev/null || die "security import failed"
    fi
    rm -f "$work/id.p12"
    if [ "$TEST" = 1 ]; then
        security set-key-partition-list -S apple-tool:,apple: -s -k "$TASKDECK_SIGN_KEYCHAIN_PASSWORD" "$KC" >/dev/null
    fi

    local sha1 sha256
    sha1="$("$OPENSSL" x509 -in "$work/cert.pem" -noout -fingerprint -sha1 | sed 's/^[^=]*=//')"
    sha256="$("$OPENSSL" x509 -in "$work/cert.pem" -noout -fingerprint -sha256 | sed 's/^[^=]*=//')"
    local hash
    hash="$(lower "$(printf '%s' "$sha1" | tr -d ':')")"

    # A trial signature on a copy of /usr/bin/true: whether codesign takes a
    # self-signed identity that has no trust setting.
    cp /usr/bin/true "$work/trial"
    [ "$TEST" = 1 ] || say "2 of 2: a window asks to let codesign use the key: type the signing keychain's password again and click Allow (never Always Allow)"
    if limited codesign --force --timestamp=none --sign "$hash" --keychain "$KC" "$work/trial" >"$work/trial.log" 2>&1; then
        say "codesign takes the identity without a trust setting"
    else
        say "codesign refused the identity without a trust setting: $(head -1 "$work/trial.log")"
        codesign_seen
        if [ "$TEST" = 1 ]; then
            sudo -n security add-trusted-cert -d -r trustRoot -p codeSign -k "$KC" "$work/cert.pem" \
                || die "the trust setting could not be added"
            say "test mode: added an admin trust setting for code signing only"
        else
            say "adding a trust setting for code signing only (macOS asks for your login password to confirm)"
            security add-trusted-cert -r trustRoot -p codeSign -k "$KC" "$work/cert.pem" \
                || die "the trust setting was not added"
            say "added a user trust setting for \"$NAME\", for code signing only"
        fi
        if ! limited codesign --force --timestamp=none --sign "$hash" --keychain "$KC" "$work/trial" >"$work/trial.log" 2>&1; then
            codesign_seen
            die "codesign still refuses the identity: $(cat "$work/trial.log")"
        fi
        say "codesign takes the identity with the trust setting"
    fi
    lock

    umask 022
    {
        echo "# The certificate of \"$NAME\" (public), made $(date -u '+%Y-%m-%d')."
        echo "SHA-1 $sha1"
        echo "SHA-256 $sha256"
    } >"$FP_FILE"
    chmod 644 "$FP_FILE"
    say "made \"$NAME\" in $KC, locked now"
    say "SHA-1   $sha1"
    say "SHA-256 $sha256"
    say "(also in $FP_FILE: keep them somewhere of your own too)"
}

# A release's zip (install-macos.md R1, R2, R4), checked here too, whoever calls: the tag at this
# checkout is the release key's, and the release workflow built this file from it.
verify_release() {
    local zip="$1" repo signers="$HOME/.taskdeck-signing/allowed_signers" commit tag="" t
    [ -f "$zip" ] || die "the real app is signed from the release's zip, not from a folder"
    [ -f "$signers" ] || die "no $signers: the copy of the release key's line (cutover.md step 8)"
    repo="$(cd "$(dirname "$0")/../.." && pwd -P)"
    commit="$(git -C "$repo" rev-parse --verify --quiet 'HEAD^{commit}')" || die "$repo is no git checkout"
    for t in $(git -C "$repo" tag --points-at HEAD --list 'v[0-9]*'); do
        if git -C "$repo" -c gpg.format=ssh -c gpg.ssh.allowedSignersFile="$signers" verify-tag "$t" >/dev/null 2>&1; then
            tag="$t"
        fi
    done
    [ -n "$tag" ] || die "this is the app that opens your real board, and this checkout is at no release tag of your key: nothing signed. Take a release (install-macos.md, \"A release\"); a build to try is TaskDeck Rehearsal"
    command -v gh >/dev/null || die "gh is needed to check that the release workflow built this file (cutover.md step 6)"
    gh attestation verify "$zip" --repo TT-SAL/taskdeck \
        --signer-workflow TT-SAL/taskdeck/.github/workflows/release.yml \
        --source-ref "refs/tags/$tag" --source-digest "$commit" --deny-self-hosted-runners >/dev/null \
        || die "$(basename "$zip") is not the file the release workflow built from $tag: nothing signed"
    say "the release $tag, signed by the release key, and its file"
}

cmd_sign() {
    local src="" want="" into=""
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --sha256) [ "$#" -ge 2 ] || die "--sha256 needs a value"; want="$2"; shift 2 ;;
            --into) [ "$#" -ge 2 ] || die "--into needs a folder"; into="$2"; shift 2 ;;
            -*) die "unknown option $1" ;;
            *) [ -z "$src" ] || die "one zip or bundle at a time"; src="$1"; shift ;;
        esac
    done
    [ -n "$src" ] || die "usage: mac-sign.sh sign <zip or .app> [--sha256 <hex>] [--into <folder>]"
    src="${src%/}"
    if [ "$TEST" = 1 ] && [ -z "$into" ]; then die "the test mode needs --into"; fi
    [ -n "$into" ] || into="$HOME/Applications"

    # The download first: it is what the run's summary page lists.
    if [ -n "$want" ]; then
        echo "$want" | grep -Eq '^[0-9a-fA-F]{64}$' || die "--sha256 is not 64 hex digits"
        [ -f "$src" ] || die "--sha256 is for the downloaded zip, not a folder"
        local got
        got="$(shasum -a 256 "$src" | awk '{ print $1 }')"
        [ "$got" = "$(lower "$want")" ] || die "$src has SHA-256 $got, not $(lower "$want"): not the build the run lists; nothing signed"
        say "SHA-256 matches: $got"
    fi
    [ -f "$KC" ] || die "no signing keychain at $KC: run 'identity' first (once)"
    local sha1
    sha1="$(pinned_sha1)"

    local work
    work="$(mktemp -d "${TMPDIR:-/tmp}/taskdeck-sign.XXXXXX")"
    chmod 700 "$work"
    # Whatever happens from here, the signing keychain ends locked.
    # shellcheck disable=SC2064 # expanded now on purpose
    trap "security lock-keychain '$KC' >/dev/null 2>&1 || true; rm -rf '$work'" EXIT
    trap 'exit 130' INT TERM HUP
    mkdir "$work/x"
    if [ -d "$src" ]; then
        case "$src" in *.app) ;; *) die "$src is not a .app bundle" ;; esac
        ditto "$src" "$work/x/$(basename "$src")"
    elif [ -f "$src" ]; then
        ditto -x -k "$src" "$work/x" || die "ditto cannot open $src as a zip"
    else
        die "no zip or bundle at $src"
    fi

    # Exactly one bundle, TaskDeck's, its binary an arm64 Mach-O.
    local apps n
    apps="$(find "$work/x" -name '*.app' -type d -prune)"
    n="$(printf '%s\n' "$apps" | grep -c . || true)"
    [ "$n" = 1 ] || die "$src holds $n app bundles, not one"
    local app="$apps"
    local ident
    ident="$(bundle_id "$app")" || die "$(basename "$app") has no CFBundleIdentifier"
    case "$ident" in
        "$ID_PREFIX"|"$ID_PREFIX".*) ;;
        *) die "$(basename "$app") is $ident, not TaskDeck's ($ID_PREFIX...)" ;;
    esac
    echo "$ident" | grep -Eq '^[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$' || die "the identifier '$ident' is not plain"
    local bin="$app/Contents/MacOS/TaskDeck"
    [ -f "$bin" ] && [ ! -L "$bin" ] || die "$(basename "$app") has no Contents/MacOS/TaskDeck"
    [ "$(file -b "$bin")" = "Mach-O 64-bit executable arm64" ] || die "Contents/MacOS/TaskDeck is $(file -b "$bin"), not an arm64 Mach-O"
    if [ "$ident" = "$ID_PREFIX" ] && [ "$TEST" = 0 ]; then verify_release "$src"; fi
    say "bundle $(basename "$app"), $ident, arm64"

    xattr -cr "$app"
    unlock
    limited codesign --force --options runtime --timestamp=none --sign "$sha1" --keychain "$KC" \
        --identifier "$ident" "$app" || die "codesign failed"
    lock
    codesign --verify --strict --verbose=2 "$app" 2>&1 | sed 's/^/  /'
    codesign --verify --strict -R "=identifier \"$ident\" and certificate leaf = H\"$sha1\"" "$app" \
        || die "the signature does not satisfy: identifier $ident and certificate $sha1"
    local dr
    dr="$(dr_of "$app")"
    dr_is_ours "$dr" "$ident" "$sha1" || die "the designated requirement is not this identity's: $dr"
    local info
    info="$(codesign -d --verbose=2 "$app" 2>&1)"
    printf '%s\n' "$info" | grep -q '^CodeDirectory .*flags=0x[0-9a-f]*([^)]*runtime' \
        || die "the signature has no hardened runtime"
    say "signed: designated => $dr"

    # Install: replace only the same app, and only when it is not running.
    mkdir -p "$into"
    into="$(cd "$into" && pwd -P)"
    local dest
    dest="$into/$(basename "$app")"
    if [ -e "$dest" ] || [ -L "$dest" ]; then
        [ -d "$dest" ] && [ ! -L "$dest" ] || die "$dest exists and is not a bundle: left untouched"
        local old
        old="$(bundle_id "$dest" || true)"
        [ "$old" = "$ident" ] || die "$dest is ${old:-no app} , not $ident: left untouched"
        local running
        running="$(ps -axo command= | grep -F "$dest/Contents/MacOS/" | grep -v grep || true)"
        if [ -n "$running" ]; then
            die "$dest is running: quit it, then run this again (it was left untouched)"
        fi
        ditto "$app" "$into/.taskdeck-new.$$"
        mv "$dest" "$into/.taskdeck-old.$$"
        mv "$into/.taskdeck-new.$$" "$dest"
        rm -rf "$into/.taskdeck-old.$$"
        say "replaced $dest"
    else
        ditto "$app" "$dest"
        say "installed $dest"
    fi
    codesign --verify --strict "$dest" || die "the installed bundle does not verify"

    local text root
    text="$("$dest/Contents/MacOS/TaskDeck" --data-folder)" || die "$dest --data-folder failed"
    printf '%s\n' "$text" | sed 's/^/  /'
    root="$(printf '%s\n' "$text" | sed -n 's/^root: //p')"
    if [ "$ident" = "$REHEARSAL_ID" ]; then
        case "$root" in
            *"/TaskDeck Rehearsal") say "the rehearsal's data folder: $root" ;;
            *) echo "mac-sign: STOP: the rehearsal's app would use '$root', not a folder named TaskDeck Rehearsal. Do not start it; ask before going on." >&2
               exit 1 ;;
        esac
    else
        say "its data folder: $root"
    fi
}

cmd_status() {
    if [ -f "$FP_FILE" ]; then
        sed -n 's/^\(SHA-[0-9]* .*\)/mac-sign: \1/p' "$FP_FILE"
    else
        say "no fingerprint file at $FP_FILE (identity not made)"
    fi
    if [ -f "$KC" ]; then
        say "signing keychain $KC: $(kc_state "$KC")"
    else
        say "no signing keychain at $KC"
    fi
    local sha1=""
    [ -f "$FP_FILE" ] && sha1="$(pinned_sha1)"
    local apps="" a
    if [ "$#" -gt 0 ]; then
        for a in "$@"; do apps="$apps${apps:+
}${a%/}"; done
    else
        for a in "$HOME/Applications"/*.app; do
            [ -d "$a" ] || continue
            case "$(bundle_id "$a" || true)" in "$ID_PREFIX"|"$ID_PREFIX".*) apps="$apps${apps:+
}$a" ;; esac
        done
    fi
    [ -n "$apps" ] || { say "no TaskDeck bundle in $HOME/Applications"; return 0; }
    local ident dr
    printf '%s\n' "$apps" | while IFS= read -r a; do
        ident="$(bundle_id "$a" || true)"
        dr="$(dr_of "$a")"
        say "$a ($ident)"
        say "  designated => ${dr:-none (not signed?)}"
        if [ -n "$sha1" ] && [ -n "$ident" ] && dr_is_ours "$dr" "$ident" "$sha1" &&
            codesign --verify --strict "$a" >/dev/null 2>&1; then
            say "  this identity's (\"$NAME\" $sha1), and it verifies"
        else
            say "  NOT this identity's, or it does not verify"
        fi
    done
}

[ "$#" -ge 1 ] || die "usage: mac-sign.sh identity | sign | status (see the head of this script)"
command="$1"
shift
case "$command" in
    identity) cmd_identity "$@" ;;
    sign) cmd_sign "$@" ;;
    status) cmd_status "$@" ;;
    *) die "unknown command $command (identity, sign, status)" ;;
esac

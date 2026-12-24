#!/usr/bin/env bash
# `bash android/ci.sh signer-digests`: the distinct signer certificate SHA-256 digests in `apksigner
# verify --print-certs` output, which `android/ci.sh testkit` compares with the test kit's key. CI's
# first run of that check read only the format of build-tools before 37 ("Signer #1 certificate
# SHA-256 digest: ...") and found nothing in build-tools 37's ("V2 Signer: certificate SHA-256
# digest: ..."), so it refused a correctly signed test app. Both formats are read here; the 37 lines
# are build-tools 37.0.0's own, from a CI-built test APK.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
fails=0
ok() { echo "ok    $*"; }
no() { echo "FAIL  $*"; fails=$((fails + 1)); }
digests() { CI_OS=linux bash "$REPO/android/ci.sh" signer-digests; }
is() { # is <what> <wanted> <got>
    if [[ "$3" == "$2" ]]; then ok "$1"; else no "$1"; echo "        got: $3"; echo "        wanted: $2"; fi
}

DEBUG=de5d43c2ac4b132df6a66ae1a559fee46f18ee8242a3dafccf10d22bdd50c7dd
KIT=f7391d93d58720be4a72e0cb98c502b5a4e74efb9641779b7a482e3548245804

is "build-tools 37: the V2 signer's SHA-256 digest" "$DEBUG" "$(digests <<EOF
V2 Signer: certificate DN: C=US, O=Android, CN=Android Debug
V2 Signer: certificate SHA-256 digest: $DEBUG
V2 Signer: certificate SHA-1 digest: 9daa37f8c085ba17999e888f31e43c67f56aee16
V2 Signer: certificate MD5 digest: a67244645fabd48232f8c3eaf93e2d30
EOF
)"

is "before build-tools 37: Signer #1's SHA-256 digest" "$KIT" "$(digests <<EOF
Signer #1 certificate DN: CN=TaskDeck test - a public test key - never for a real board
Signer #1 certificate SHA-256 digest: $KIT
Signer #1 certificate SHA-1 digest: 0123456789abcdef0123456789abcdef01234567
EOF
)"

is "one key named by two schemes is one digest" "$KIT" "$(digests <<EOF
V2 Signer: certificate SHA-256 digest: $KIT
V3.0 Signer: certificate SHA-256 digest: $KIT
EOF
)"

is "two keys are two digests, so the test app's check refuses them" "$(printf '%s\n%s' "$DEBUG" "$KIT")" "$(digests <<EOF
V2 Signer: certificate SHA-256 digest: $KIT
V3.0 Signer: certificate SHA-256 digest: $DEBUG
EOF
)"

is "upper-case hex is read as lower case" "$KIT" "$(digests <<<"Signer #1 certificate SHA-256 digest: ${KIT^^}")"

is "no signer, no digest" "" "$(digests <<<"DOES NOT VERIFY")"

if [[ $fails -eq 0 ]]; then
    echo "test-android-signer: all passed"
else
    echo "test-android-signer: $fails failed"
    exit 1
fi

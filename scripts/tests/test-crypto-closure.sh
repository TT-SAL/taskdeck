#!/usr/bin/env bash
# scripts/crypto-closure.py, the review record of the crypto-closure crates (the second
# outsider review's findings H4 and M8): every pinned version of a listed crate, in the root
# lockfile and in each fuzz workspace's, has a line in supply-chain/reviews.txt; a cooldown
# exemption for a listed crate has a source or delta review of that exact version; a baseline
# line is only for what was pinned when the rule began, and only for the frozen set (H18, N4); a note file exists. Also the shipped
# record: it passes, it lists the crates under the seal and TLS, and without its delta
# review of curve25519-dalek 5.1.0 the shipped exemption fails.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CC="$SCRIPTS_DIR/crypto-closure.py"
REG="registry+https://github.com/rust-lang/crates.io-index"

# lock <file> <name version>...
lock() {
    local f="$1"
    shift
    printf 'version = 4\n' >"$f"
    while [[ $# -ge 2 ]]; do
        printf '\n[[package]]\nname = "%s"\nversion = "%s"\nsource = "%s"\nchecksum = "%064d"\n' "$1" "$2" "$REG" 0 >>"$f"
        shift 2
    done
    printf '\n[[package]]\nname = "taskdeck-seal"\nversion = "0.1.0"\n' >>"$f"
}
S="$TMP/rec"
mkdir -p "$S/notes"
printf '# closure\nhpke\nring\n' >"$S/crypto-closure.txt"
printf 'x' >"$S/notes/note.md"
EX="$TMP/exemptions.txt"
: >"$EX"
# The baseline these cases may use (the shipped record's frozen list is the shipped record's, below).
FROZEN="$TMP/frozen.txt"
printf 'hpke 0.15.1\nring 0.17.14\n' >"$FROZEN"
run() { python3 -I "$CC" --repo "$TMP" --dir "$S" --exemptions "$EX" --frozen "$FROZEN" "$@"; }

lock "$TMP/Cargo.lock" hpke 0.15.1 ring 0.17.14 serde 1.0.0
printf 'hpke 0.15.1 baseline 2026-11-30 owner - adopted before the rule\nring 0.17.14 baseline 2026-11-30 owner - adopted before the rule\n' >"$S/reviews.txt"
expect "every pinned version of a listed crate has a line" 0 run --lockfile "$TMP/Cargo.lock"
output_has "  only listed crates are counted" "2 pinned versions checked in 1 lockfile(s), 2 review entries, 0 violation(s)"

echo "-- a pinned version without a line"
lock "$TMP/new.lock" hpke 0.15.2 ring 0.17.14
expect "a new version of a listed crate fails" 1 run --lockfile "$TMP/new.lock"
output_has "  names it" "hpke 0.15.2 is pinned and has no entry in supply-chain/reviews.txt"
lock "$TMP/fuzz.lock" hpke 0.15.1 ring 0.17.15
expect "a fuzz workspace's lockfile is held to the same record" 1 run --lockfile "$TMP/Cargo.lock" --lockfile "$TMP/fuzz.lock"
output_has "  names its version" "ring 0.17.15 is pinned"
lock "$TMP/other.lock" serde 9.9.9
expect "a version of an unlisted crate needs no line" 0 run --lockfile "$TMP/other.lock"
mkdir -p "$TMP/crates/a/fuzz"
lock "$TMP/crates/a/fuzz/Cargo.lock" hpke 7.7.7
cp "$TMP/Cargo.lock" "$TMP/Cargo.lock.keep"
expect "every Cargo.lock of the repository is found without --lockfile" 1 run
output_has "  the fuzz lockfile is named" "crates/a/fuzz/Cargo.lock: hpke 7.7.7 is pinned"
rm -rf "$TMP/crates"

echo "-- a cooldown exemption for a listed crate"
printf 'hpke 0.15.1 2099-01-01 a reason\n' >"$EX"
expect "an exemption with only a baseline line fails" 1 run --lockfile "$TMP/Cargo.lock"
output_has "  says what is missing" "the cooldown exemption for hpke 0.15.1 names a crypto-closure crate and the version has no source or delta review"
printf 'hpke 0.15.1 baseline 2026-11-30 owner - adopted before the rule\nhpke 0.15.2 delta 2026-12-01 someone notes/note.md read the 0.15.1 to 0.15.2 diff\nring 0.17.14 baseline 2026-11-30 owner - adopted\n' >"$S/reviews.txt"
printf 'hpke 0.15.2 2099-01-01 a reason\n' >"$EX"
expect "an exemption whose version has a delta review passes" 0 run --lockfile "$TMP/new.lock"
printf 'hpke 0.15.3 2099-01-01 a reason\n' >"$EX"
lock "$TMP/new3.lock" hpke 0.15.3 ring 0.17.14
expect "an exemption of another version fails" 1 run --lockfile "$TMP/new3.lock"
printf 'serde 1.0.0 2099-01-01 a reason\n' >"$EX"
expect "an exemption of an unlisted crate is not this check's" 0 run --lockfile "$TMP/Cargo.lock"
: >"$EX"

echo "-- the record itself"
rec() { printf '%s\n' "$1" >"$S/reviews.txt"; printf 'ring 0.17.14 baseline 2026-11-30 owner - adopted\n' >>"$S/reviews.txt"; }
rec "hpke 0.15.1 baseline 2026-12-05 owner - adopted before the rule"
expect "a baseline line after the rule began fails" 1 run --lockfile "$TMP/Cargo.lock"
output_has "  says why" "a baseline entry is only for what was pinned when the rule began"
rec "hpke 0.15.2 baseline 2026-11-30 owner - adopted"
lock "$TMP/frozen2.lock" hpke 0.15.2 ring 0.17.14
expect "a baseline line for a version outside the frozen set fails" 1 run --lockfile "$TMP/frozen2.lock"
output_has "  says it is frozen" "the baseline is frozen: hpke 0.15.2 was not in it when the rule began and needs a source or delta review"
rec "hpke 0.15.1 baseline 2026-11-30 owner x.md adopted"
expect "a baseline line with a note file fails" 1 run --lockfile "$TMP/Cargo.lock"
rec "hpke 0.15.1 source 2026-12-01 someone notes/none.md read the source"
expect "a source line whose note file is missing fails" 1 run --lockfile "$TMP/Cargo.lock"
output_has "  names the note" "the note file 'notes/none.md' must be a non-empty file"
: >"$S/notes/empty.md"
rec "hpke 0.15.1 source 2026-12-01 someone notes/empty.md read the source"
expect "a source line whose note file is empty fails" 1 run --lockfile "$TMP/Cargo.lock"
rec "hpke 0.15.1 source 2026-12-01 someone ../../etc/hostname read the source"
expect "a note file outside supply-chain/ fails" 1 run --lockfile "$TMP/Cargo.lock"
rec "hpke 0.15.1 source 2026-12-01 someone notes/note.md"
expect "a line without a text fails" 1 run --lockfile "$TMP/Cargo.lock"
rec "hpke 0.15.1 other 2026-12-01 someone notes/note.md read"
expect "an unknown kind fails" 1 run --lockfile "$TMP/Cargo.lock"
rec "hpke 0.15.1 source 2026-13-45 someone notes/note.md read"
expect "a bad date fails" 1 run --lockfile "$TMP/Cargo.lock"
printf 'hpke 0.15.1 source 2026-12-01 someone notes/note.md read\nhpke 0.15.1 source 2026-12-02 someone notes/note.md read again\nring 0.17.14 baseline 2026-11-30 owner - adopted\n' >"$S/reviews.txt"
expect "the same version twice fails" 1 run --lockfile "$TMP/Cargo.lock"
output_has "  says so" "is entered twice"
rm "$S/crypto-closure.txt"
expect "a missing closure list is an error, not a pass" 2 run --lockfile "$TMP/Cargo.lock"
printf '# nothing\n' >"$S/crypto-closure.txt"
expect "an empty closure list fails" 1 run --lockfile "$TMP/Cargo.lock"
printf 'not a name!\n' >"$S/crypto-closure.txt"
expect "a bad name in the closure list fails" 1 run --lockfile "$TMP/Cargo.lock"

echo "-- the shipped record"
SHIP="$REPO_DIR/supply-chain"
expect "the shipped record passes for every lockfile of the repository" 0 python3 -I "$CC" --repo "$REPO_DIR"
for c in hpke ed25519-dalek curve25519-dalek x25519-dalek chacha20poly1305 chacha20 poly1305 aead hkdf hmac sha2 digest getrandom rand_core ring rustls rustls-webpki subtle zeroize; do
    if grep -qx "$c" "$SHIP/crypto-closure.txt"; then PASSES=$((PASSES + 1)); echo "ok    the closure lists $c"
    else FAILS=$((FAILS + 1)); echo "FAIL  the closure lacks $c"; fi
done
# M8: the cooldown exemption of curve25519-dalek 5.1.0 stands on a delta review. Without
# that line the gate fails; with only a baseline line it fails too.
cp -r "$SHIP" "$TMP/ship"
grep -v '^curve25519-dalek 5.1.0 ' "$SHIP/reviews.txt" >"$TMP/ship/reviews.txt"
expect "without its delta review, the dalek exemption fails" 1 python3 -I "$CC" --repo "$REPO_DIR" --dir "$TMP/ship"
output_has "  the exemption is named" "the cooldown exemption for curve25519-dalek 5.1.0"
echo "curve25519-dalek 5.1.0 baseline 2026-11-30 owner - adopted" >>"$TMP/ship/reviews.txt"
expect "with only a baseline line, it still fails" 1 python3 -I "$CC" --repo "$REPO_DIR" --dir "$TMP/ship"
# H4: a version nobody reviewed
grep -v '^hpke ' "$SHIP/reviews.txt" >"$TMP/ship/reviews.txt"
expect "without a line for hpke 0.15.1 the gate fails" 1 python3 -I "$CC" --repo "$REPO_DIR" --dir "$TMP/ship"
output_has "  names it" "hpke 0.15.1 is pinned and has no entry"

# H18 (N4): the baseline is frozen. A new baseline line for a new version of a listed crate fails,
# with the dated 2026-11-30 line that the old check accepted, even in a pull request that also
# changes the lockfile.
cp "$SHIP/reviews.txt" "$TMP/ship/reviews.txt"
echo "hpke 9.9.9 baseline 2026-11-30 owner - adopted before the review rule, no source review" >>"$TMP/ship/reviews.txt"
lock "$TMP/newver.lock" hpke 9.9.9
expect "a newly added baseline line for a new version fails" 1 python3 -I "$CC" --repo "$REPO_DIR" --dir "$TMP/ship" --lockfile "$TMP/newver.lock"
output_has "  names it" "the baseline is frozen: hpke 9.9.9 was not in it when the rule began"
cp "$SHIP/reviews.txt" "$TMP/ship/reviews.txt"
echo "hpke 9.9.9 source 2026-12-01 someone notes/note.md read the source of 9.9.9" >>"$TMP/ship/reviews.txt"
cp "$S/notes/note.md" "$TMP/ship/notes/note.md" 2>/dev/null || { mkdir -p "$TMP/ship/notes"; printf 'x' >"$TMP/ship/notes/note.md"; }
expect "the same version with a real review line passes" 0 python3 -I "$CC" --repo "$REPO_DIR" --dir "$TMP/ship" --lockfile "$TMP/newver.lock"

finish

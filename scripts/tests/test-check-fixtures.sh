#!/usr/bin/env bash
# scripts/check-fixtures.sh passes on the committed fixtures and fails on a
# changed, a stray, a symlinked and a missing file, and on a missing manifest;
# an autocrlf checkout keeps the bytes.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

expect "check-fixtures passes on the committed fixtures" 0 bash "$SCRIPTS_DIR/check-fixtures.sh"
output_has "it says so" "fixtures/ is exactly what MANIFEST.sha256 lists"

cp -R "$REPO_DIR/fixtures" "$TMP/changed"
printf 'x' >>"$TMP/changed/transcripts/europe-berlin/seeded-01.jsonl"
expect "a changed file fails" 1 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/changed"
output_has "and is named" "fixtures/transcripts/europe-berlin/seeded-01.jsonl differs"

cp -R "$REPO_DIR/fixtures" "$TMP/stray"
printf '{}\n' >"$TMP/stray/boards/small/stray.json"
expect "a file the manifest does not list fails" 1 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/stray"
output_has "and is named" "fixtures/boards/small/stray.json is not in the manifest"

cp -R "$REPO_DIR/fixtures" "$TMP/link"
ln -s ../small/read_at_startup.json "$TMP/link/boards/empty/stray.json"
expect "an extra symlink fails" 1 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/link"
output_has "and is named" "fixtures/boards/empty/stray.json is not in the manifest"

cp -R "$REPO_DIR/fixtures" "$TMP/swapped"
mv "$TMP/swapped/boards/small/notepad_text.json" "$TMP/swapped/notepad-copy"
ln -s ../../notepad-copy "$TMP/swapped/boards/small/notepad_text.json"
expect "a file replaced by a symlink to the same bytes fails" 1 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/swapped"
output_has "and is named" "fixtures/boards/small/notepad_text.json is not a regular file"

cp -R "$REPO_DIR/fixtures" "$TMP/missing"
rm "$TMP/missing/boards/unreadable/archived.jsonl"
expect "a missing file fails" 1 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/missing"
output_has "and is named" "fixtures/boards/unreadable/archived.jsonl is missing"

cp -R "$REPO_DIR/fixtures" "$TMP/nomanifest"
rm "$TMP/nomanifest/MANIFEST.sha256"
expect "a folder without its manifest fails" 2 bash "$SCRIPTS_DIR/check-fixtures.sh" "$TMP/nomanifest"

# fixtures/.gitattributes keeps the bytes on a checkout that converts line
# endings (core.autocrlf=true, Git's default on Windows).
mkdir "$TMP/crlf"
cp -R "$REPO_DIR/fixtures" "$TMP/crlf/"
expect "an autocrlf checkout gives the committed bytes" 0 bash -c '
    cd "$1" && git init -q && git add -A && rm -rf fixtures &&
    git -c core.autocrlf=true checkout-index -a && diff -r "$2/fixtures" fixtures' _ "$TMP/crlf" "$REPO_DIR"

finish

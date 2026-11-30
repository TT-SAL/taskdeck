#!/usr/bin/env bash
# scripts/release/assets.sh, the flat list of a release's files (release.yml's
# `publish`): from artifacts laid out as `verify` uploads them, exactly the
# named files and their SHA256SUMS; a file that does not match its artifact's
# SHA256SUMS, an extra file or artifact, or a missing one is an error.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

ASSETS="$REPO_DIR/scripts/release/assets.sh"

# make <in>: the seven artifacts of a release, each with its SHA256SUMS
# written the way verify writes it.
make() {
    local in="$1"
    mkdir -p "$in/taskdeck-windows/TaskDeck" "$in/taskdeck-macos" "$in/taskdeck-android-unsigned" \
        "$in/taskdeck-relay" "$in/taskdeck-recover-windows" "$in/taskdeck-recover-macos" "$in/taskdeck-recover-linux"
    echo pe >"$in/taskdeck-windows/TaskDeck/TaskDeck.exe"
    echo zip >"$in/taskdeck-macos/TaskDeck-macos.zip"
    echo apk >"$in/taskdeck-android-unsigned/TaskDeck-unsigned.apk"
    echo js >"$in/taskdeck-relay/worker.js"
    echo map >"$in/taskdeck-relay/worker.js.map"
    echo readme >"$in/taskdeck-relay/README.md"
    echo rw >"$in/taskdeck-recover-windows/taskdeck-recover.exe"
    echo rm >"$in/taskdeck-recover-macos/taskdeck-recover"
    echo rl >"$in/taskdeck-recover-linux/taskdeck-recover"
    sums "$in"
}
sums() {
    local d
    for d in "$1"/*/; do
        (cd "$d" && rm -f SHA256SUMS && find . -type f | sed 's|^\./||' | LC_ALL=C sort |
            while IFS= read -r f; do sha256sum "$f"; done >"$TMP/sums" && mv "$TMP/sums" SHA256SUMS)
    done
}

make "$TMP/a"
expect "a release's artifacts give its files" 0 bash "$ASSETS" "$TMP/a" "$TMP/a-out"
expect "  exactly these" 0 diff - <(cd "$TMP/a-out" && ls -1 | LC_ALL=C sort) <<'EOF'
SHA256SUMS
TaskDeck-macos.zip
TaskDeck-unsigned.apk
TaskDeck.exe
taskdeck-recover-linux-x86_64
taskdeck-recover-macos-arm64
taskdeck-recover-windows-x86_64.exe
taskdeck-relay-README.md
taskdeck-relay-worker.js
taskdeck-relay-worker.js.map
EOF
expect "  and SHA256SUMS checks" 0 bash -c "cd '$TMP/a-out' && sha256sum --strict -c SHA256SUMS"
output_has "  every file" "taskdeck-recover-windows-x86_64.exe: OK"
expect "  SHA256SUMS lists nine files" 0 test "$(wc -l <"$TMP/a-out/SHA256SUMS")" -eq 9
expect "an existing output folder is refused" 1 bash "$ASSETS" "$TMP/a" "$TMP/a-out"

make "$TMP/b" && echo changed >"$TMP/b/taskdeck-macos/TaskDeck-macos.zip"
expect "a file that does not match its artifact's SHA-256 is refused" 1 bash "$ASSETS" "$TMP/b" "$TMP/b-out"
make "$TMP/c" && echo extra >"$TMP/c/taskdeck-macos/extra" && sums "$TMP/c"
expect "an extra file in an artifact is refused" 1 bash "$ASSETS" "$TMP/c" "$TMP/c-out"
make "$TMP/d" && echo unlisted >"$TMP/d/taskdeck-macos/unlisted"
expect "a file SHA256SUMS does not list is refused" 1 bash "$ASSETS" "$TMP/d" "$TMP/d-out"
make "$TMP/e" && mkdir -p "$TMP/e/taskdeck-other" && echo x >"$TMP/e/taskdeck-other/x" && sums "$TMP/e"
expect "an extra artifact is refused" 1 bash "$ASSETS" "$TMP/e" "$TMP/e-out"
make "$TMP/f" && rm -rf "$TMP/f/taskdeck-recover-linux"
expect "a missing artifact is refused" 1 bash "$ASSETS" "$TMP/f" "$TMP/f-out"
make "$TMP/g" && mkdir -p "$TMP/g/taskdeck-relay/sub" && echo x >"$TMP/g/taskdeck-relay/sub/x" && sums "$TMP/g"
expect "a folder in the relay's artifact is refused" 1 bash "$ASSETS" "$TMP/g" "$TMP/g-out"
make "$TMP/h" && rm "$TMP/h/taskdeck-relay/worker.js" && sums "$TMP/h"
expect "a relay artifact without worker.js is refused" 1 bash "$ASSETS" "$TMP/h" "$TMP/h-out"

finish

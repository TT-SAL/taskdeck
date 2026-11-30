#!/usr/bin/env bash
# The files of a release (release.yml's `publish` job; SYNC.md §8): the
# artifacts `verify` uploaded, renamed to one flat folder, with SHA256SUMS.
#
#   bash scripts/release/assets.sh <in> <out>
#
# <in> holds one folder per artifact, as actions/download-artifact writes
# them; each folder's SHA256SUMS is checked first. <out> must not exist. It
# receives exactly:
#   TaskDeck.exe                           taskdeck-windows: TaskDeck/TaskDeck.exe
#   TaskDeck-macos.zip                     taskdeck-macos
#   TaskDeck-unsigned.apk                  taskdeck-android-unsigned
#   taskdeck-relay-<file>                  taskdeck-relay, each file (worker.js among them)
#   taskdeck-recover-windows-x86_64.exe    taskdeck-recover-windows: taskdeck-recover.exe
#   taskdeck-recover-macos-arm64           taskdeck-recover-macos: taskdeck-recover
#   taskdeck-recover-linux-x86_64          taskdeck-recover-linux: taskdeck-recover
#   SHA256SUMS                             of every file above, sorted by name
# Anything else in <in> (another artifact, another file, a folder in the
# relay's) is an error: what is published is exactly what was scanned.
set -euo pipefail
die() { echo "assets: $*" >&2; exit 1; }
[[ $# -eq 2 ]] || { echo "usage: bash scripts/release/assets.sh <in> <out>" >&2; exit 2; }
in="$1" out="$2"
[[ -d "$in" ]] || die "no folder $in"
[[ ! -e "$out" ]] || die "$out exists"

want="taskdeck-android-unsigned taskdeck-macos taskdeck-recover-linux taskdeck-recover-macos taskdeck-recover-windows taskdeck-relay taskdeck-windows"
got="$(find "$in" -mindepth 1 -maxdepth 1 -printf '%f\n' | LC_ALL=C sort | tr '\n' ' ' | sed 's/ $//')"
[[ "$got" == "$want" ]] || die "the artifacts are '$got', wanted '$want'"

# Each artifact's own list: exactly its files, each with its hash.
for d in $want; do
    [[ -f "$in/$d/SHA256SUMS" ]] || die "$d has no SHA256SUMS"
    listed="$(awk '{print $2}' "$in/$d/SHA256SUMS" | LC_ALL=C sort)"
    present="$(cd "$in/$d" && find . -type f ! -name SHA256SUMS | sed 's|^\./||' | LC_ALL=C sort)"
    [[ "$listed" == "$present" ]] || die "$d: SHA256SUMS lists other files than it holds"
    (cd "$in/$d" && sha256sum --quiet --strict -c SHA256SUMS) || die "$d: a file does not match its SHA-256"
    if find "$in/$d" -mindepth 1 ! -type f ! -type d | grep -q .; then die "$d holds something that is not a file"; fi
done

# one <source file> <published name>: the file must be its artifact's only one.
mkdir -p "$out"
take() {
    local dir="$1" file="$2" name="$3"
    [[ "$(cd "$in/$dir" && find . -type f ! -name SHA256SUMS | sed 's|^\./||')" == "$file" ]] \
        || die "$dir must hold exactly $file"
    cp "$in/$dir/$file" "$out/$name"
}
take taskdeck-windows TaskDeck/TaskDeck.exe TaskDeck.exe
take taskdeck-macos TaskDeck-macos.zip TaskDeck-macos.zip
take taskdeck-android-unsigned TaskDeck-unsigned.apk TaskDeck-unsigned.apk
take taskdeck-recover-windows taskdeck-recover.exe taskdeck-recover-windows-x86_64.exe
take taskdeck-recover-macos taskdeck-recover taskdeck-recover-macos-arm64
take taskdeck-recover-linux taskdeck-recover taskdeck-recover-linux-x86_64
if find "$in/taskdeck-relay" -mindepth 1 -type d | grep -q .; then die "taskdeck-relay holds a folder"; fi
[[ -f "$in/taskdeck-relay/worker.js" ]] || die "taskdeck-relay has no worker.js"
while IFS= read -r f; do
    [[ "$f" =~ ^[A-Za-z0-9._-]+$ ]] || die "taskdeck-relay: the name '$f' is not plain"
    cp "$in/taskdeck-relay/$f" "$out/taskdeck-relay-$f"
done < <(cd "$in/taskdeck-relay" && find . -type f ! -name SHA256SUMS | sed 's|^\./||' | LC_ALL=C sort)

sums="$(cd "$out" && find . -type f | sed 's|^\./||' | LC_ALL=C sort | while IFS= read -r f; do sha256sum "$f"; done)"
printf '%s\n' "$sums" >"$out/SHA256SUMS"
cat "$out/SHA256SUMS"

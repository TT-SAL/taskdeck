#!/usr/bin/env bash
# Runs every fuzz target of one crate for a bounded time (the fuzz job of
# .github/workflows/nightly.yml; SYNC_PLAN.md §6.11 item 2):
#
#   bash scripts/release/fuzz-nightly.sh <crate folder> <seconds for the crate>
#
# <crate folder> holds fuzz/ (crates/taskdeck-core, crates/taskdeck-seal). The
# targets are what `cargo fuzz list` names there; each runs for <seconds> /
# <number of targets> (at least 30) with `cargo +<toolchain> fuzz run <target>
# -- -max_total_time=<s>`, the toolchain being scripts/dev-setup.sh's
# FUZZ_TOOLCHAIN (a nightly pinned by date, used nowhere else). Every target
# runs even after one fails.
#
# A crash prints what a regression test needs: the crate, the target, the
# input's file under fuzz/artifacts/<target>/, its size, SHA-256 and base64,
# and the command that replays it (`cargo fuzz run <target> <file>`). Exit 0
# when every target ran clean, 1 when one crashed or failed, 2 on an error
# (no target found: never a pass).
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"

[[ $# -eq 2 && "$2" =~ ^[0-9]+$ ]] || { echo "usage: bash scripts/release/fuzz-nightly.sh <crate folder> <seconds>" >&2; exit 2; }
crate="$1" budget="$2"
[[ -d "$crate/fuzz" ]] || { echo "fuzz-nightly: $crate has no fuzz/ folder" >&2; exit 2; }
# shellcheck source=../dev-setup.sh
source "$root/scripts/dev-setup.sh"
# dev-setup.sh sets -e; a failing target must not stop the others.
set +e
toolchain="${TASKDECK_FUZZ_TOOLCHAIN:-$FUZZ_TOOLCHAIN}"
cd "$crate" || exit 2
name="$(basename "$PWD")"

# cargo fuzz has no --locked: the lockfile is checked first (a fuzz package
# whose Cargo.lock would change is an error) and compared after the runs.
if ! out="$(cargo "+$toolchain" metadata --locked --format-version 1 --manifest-path fuzz/Cargo.toml 2>&1 >/dev/null)"; then
    printf '%s\n' "$out" | sed 's/^/  /'
    echo "fuzz-nightly: $name: ERROR fuzz/Cargo.lock is not up to date (cargo metadata --locked; an error is never a pass)"
    exit 2
fi
lock_before="$(sha256sum fuzz/Cargo.lock)"
if ! list="$(cargo "+$toolchain" fuzz list 2>&1)"; then
    printf '%s\n' "$list" | sed 's/^/  /'
    echo "fuzz-nightly: $name: ERROR cargo fuzz list failed (an error is never a pass)"
    exit 2
fi
targets=()
while IFS= read -r t; do
    [[ "$t" =~ ^[A-Za-z0-9_]+$ ]] && targets+=("$t")
done <<<"$list"
[[ ${#targets[@]} -gt 0 ]] || { echo "fuzz-nightly: $name: ERROR no fuzz target listed (an error is never a pass)"; exit 2; }
each=$((budget / ${#targets[@]}))
[[ $each -ge 30 ]] || each=30
echo "fuzz-nightly: $name: ${#targets[@]} targets, $each s each, toolchain $toolchain"

status=0
for t in "${targets[@]}"; do
    echo "::group::$name $t"
    before="$(find fuzz/artifacts/"$t" -type f 2>/dev/null | LC_ALL=C sort)"
    cargo "+$toolchain" fuzz run "$t" -- -max_total_time="$each"
    code=$?
    echo "::endgroup::"
    if [[ $code -eq 0 ]]; then
        echo "fuzz-nightly: $name $t: clean ($each s)"
        continue
    fi
    status=1
    echo "fuzz-nightly: $name $t: FAILED (exit $code)"
    new="$(comm -13 <(printf '%s\n' "$before") <(find fuzz/artifacts/"$t" -type f 2>/dev/null | LC_ALL=C sort) | sed '/^$/d')"
    if [[ -z "$new" ]]; then
        echo "  no input was saved under fuzz/artifacts/$t (a build or tool failure; its output is above)"
        continue
    fi
    while IFS= read -r f; do
        echo "  regression input for crates/$name/fuzz, target $t:"
        echo "    file:    crates/$name/$f ($(wc -c <"$f") bytes)"
        echo "    sha256:  $(sha256sum "$f" | cut -d' ' -f1)"
        echo "    base64:  $(base64 -w0 "$f")"
        echo "    replay:  (cd crates/$name && cargo +$toolchain fuzz run $t $f)"
    done <<<"$new"
done
if [[ "$(sha256sum fuzz/Cargo.lock)" != "$lock_before" ]]; then
    echo "fuzz-nightly: $name: ERROR the runs changed fuzz/Cargo.lock (an error is never a pass)"
    exit 2
fi
exit "$status"

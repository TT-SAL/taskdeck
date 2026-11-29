#!/usr/bin/env bash
# The feature check of docs/sync/spec/device.md §11.2 item 1 (DEV-TRUST-003):
# the feature resolution of a release build must not hold test-only trust.
#
#   bash scripts/release/feature-check.sh <build>...     (builds.sh names them; `all` is every one)
#
# For each build, with the build's own arguments from builds.sh:
#   1. cargo tree -e features --locked <arguments>
#   2. cargo tree -e features --locked <arguments> -i <crate>, for each of
#      taskdeck-device, taskdeck-seal and taskdeck-sync
# and the check fails when an output holds
#   taskdeck-device feature "test-trust"
#   taskdeck-seal feature "test-entropy"
#   taskdeck-sync feature "sim"
# It is an error (never a pass) when cargo tree fails, when tree 1 prints no
# root line for the build's package, or when an inverted tree prints no root
# line for its crate. An inverted tree of a crate the build does not hold at
# all (cargo: "did not match any packages") is clean for that crate: what is
# not built cannot carry a feature.
#
# Why the inverted trees: tree 1 shows a dependency's feature only where a
# dependency declaration turns it on. A feature the root package turns on
# through its own [features] table (task_deck's `test-trust =
# ["taskdeck-device/test-trust"]`, were it ever in `default`) is not in tree 1
# at all; `-i <crate>` lists every feature of <crate> the build resolves, and
# what turned it on (checked with cargo 1.97.0 on 2026-11-29: `-p task_deck
# --features test-trust` prints the forbidden line in tree 2 and not in 1).
#
# `-e features` walks every edge kind, the package's dev-dependencies too,
# which a release build never compiles: stricter than the build, and no
# dev-dependency puts one of the three into a tree today (every build of
# builds.sh, 2026-11-29).
#
# Exit 0 when every build is clean, 1 when one holds a forbidden feature, 2 on
# an error. Runs on Linux, macOS and Windows (Git Bash) runners; `cargo` is the
# one on PATH.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=builds.sh
source "$here/builds.sh"

FORBIDDEN=(
    'taskdeck-device feature "test-trust"'
    'taskdeck-seal feature "test-entropy"'
    'taskdeck-sync feature "sim"'
)
CRATES=(taskdeck-device taskdeck-seal taskdeck-sync)

[[ $# -gt 0 ]] || { echo "usage: bash scripts/release/feature-check.sh <build>... | all" >&2; exit 2; }
builds=("$@")
if [[ "$*" == all ]]; then
    # shellcheck disable=SC2206 # a list of plain words
    builds=($RELEASE_BUILDS)
fi

cd "$here/../.." || exit 2
status=0
error() { echo "feature-check: $build: ERROR $* (an error is never a pass)"; status=2; }

# Here-strings, never `printf | grep -q`: under pipefail, grep -q leaving at the
# first match of a long tree kills printf with SIGPIPE, and the pipe's failure
# would read as "not found" (a forbidden feature passed).
# forbidden_in <what> <output>: prints the forbidden lines of an output; fails if any.
forbidden_in() {
    local f n=0
    for f in "${FORBIDDEN[@]}"; do
        if grep -qF -- "$f" <<<"$2"; then
            echo "feature-check: $build: FORBIDDEN $f is in $1"
            grep -F -- "$f" <<<"$2" | head -n 3 | sed 's/^/    /'
            n=$((n + 1))
        fi
    done
    [[ $n -eq 0 ]]
}

for build in "${builds[@]}"; do
    args=()
    lines="$(release_args "$build")" || exit 2
    while IFS= read -r a; do args+=("$a"); done <<<"$lines"
    pkg="$(release_package "$build")"
    bad=0

    out="$(cargo tree -e features --locked "${args[@]}" 2>&1)"
    code=$?
    if [[ $code -ne 0 ]]; then
        error "cargo tree ${args[*]} exited $code"
        tail -n 20 <<<"$out" | sed 's/^/    /'
        continue
    fi
    # The root line of the tree: the package itself, unindented, with its version.
    if ! grep -Eq "^${pkg} v[0-9]" <<<"$out"; then
        error "cargo tree ${args[*]} printed no line for $pkg"
        head -n 5 <<<"$out" | sed 's/^/    /'
        continue
    fi
    forbidden_in "the feature resolution of: cargo build --release ${args[*]}" "$out" || bad=1
    lines_seen="$(wc -l <<<"$out" | tr -d ' ')"

    for crate in "${CRATES[@]}"; do
        inv="$(cargo tree -e features --locked "${args[@]}" -i "$crate" 2>&1)"
        code=$?
        if [[ $code -ne 0 ]]; then
            if grep -qF "package ID specification \`$crate\` did not match any packages" <<<"$inv"; then
                echo "feature-check: $build: $crate is not in the build"
                continue
            fi
            error "cargo tree ${args[*]} -i $crate exited $code"
            tail -n 20 <<<"$inv" | sed 's/^/    /'
            continue 2
        fi
        if ! grep -Eq "^${crate} v[0-9]" <<<"$inv"; then
            error "cargo tree ${args[*]} -i $crate printed no line for $crate"
            head -n 5 <<<"$inv" | sed 's/^/    /'
            continue 2
        fi
        forbidden_in "the features of $crate in: cargo build --release ${args[*]}" "$inv" || bad=1
    done

    if [[ $bad -eq 0 ]]; then
        echo "feature-check: $build: clean ($lines_seen lines of cargo tree ${args[*]}, and the features of ${CRATES[*]})"
    elif [[ $status -eq 0 ]]; then
        status=1
    fi
done
exit "$status"

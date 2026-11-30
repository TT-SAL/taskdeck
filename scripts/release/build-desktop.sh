#!/usr/bin/env bash
# Builds a desktop release binary with the arguments of builds.sh, the ones the
# feature check resolved (device.md §11.2 item 1):
#
#   bash scripts/release/build-desktop.sh windows|macos|linux
#   bash scripts/release/build-desktop.sh recover-windows|recover-macos|recover-linux
#
# cargo build --release --locked <builds.sh arguments> --bin TaskDeck (the
# app) or --bin taskdeck-recover (the recovery tool). The environment carries
# the rest (TASKDECK_USER_DIR_NAME or TASKDECK_RELEASE_FP, SOURCE_DATE_EPOCH;
# release-mode.sh names). The binary is target/<triple>/release/TaskDeck[.exe]
# or taskdeck-recover[.exe].
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=builds.sh
source "$here/builds.sh"
case "${1:-}" in
    windows | macos | linux) bin=TaskDeck ;;
    recover-windows | recover-macos | recover-linux) bin=taskdeck-recover ;;
    *) echo "usage: bash scripts/release/build-desktop.sh windows|macos|linux|recover-windows|recover-macos|recover-linux" >&2; exit 2 ;;
esac
args=()
while IFS= read -r a; do args+=("$a"); done < <(release_args "$1")
cd "$here/../.."
# The compiler is the pinned one (H5): rustc, cargo and every installed target against
# the archive hashes of scripts/ci/rust-dist-pins.txt, just before it compiles the release.
bash scripts/ci/toolchain.sh --verify
echo "build-desktop: cargo build --release --locked ${args[*]} --bin $bin"
exec cargo build --release --locked "${args[@]}" --bin "$bin"

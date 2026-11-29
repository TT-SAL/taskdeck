#!/usr/bin/env bash
# Builds a desktop release binary with the arguments of builds.sh, the ones the
# feature check resolved (device.md §11.2 item 1):
#
#   bash scripts/release/build-desktop.sh windows|macos|linux
#
# cargo build --release --locked <builds.sh arguments> --bin TaskDeck. The
# environment carries the rest (TASKDECK_USER_DIR_NAME, SOURCE_DATE_EPOCH).
# The binary is target/<triple>/release/TaskDeck[.exe].
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=builds.sh
source "$here/builds.sh"
case "${1:-}" in
    windows | macos | linux) ;;
    *) echo "usage: bash scripts/release/build-desktop.sh windows|macos|linux" >&2; exit 2 ;;
esac
args=()
while IFS= read -r a; do args+=("$a"); done < <(release_args "$1")
cd "$here/../.."
echo "build-desktop: cargo build --release --locked ${args[*]} --bin TaskDeck"
exec cargo build --release --locked "${args[@]}" --bin TaskDeck

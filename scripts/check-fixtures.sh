#!/usr/bin/env bash
# The fixtures check (a CI check of the foundation area): fixtures/ holds
# exactly the files of fixtures/MANIFEST.sha256, each with the hash the
# manifest gives — no file changed, missing, stray or a symlink. The README
# and .gitattributes of fixtures/ are not listed in the manifest and are
# the only files outside it.
#
#   bash scripts/check-fixtures.sh [<fixtures dir>]    default: this repository's fixtures/
#
# Exit 0 when they match, 1 when they do not (each difference is named), 2 when
# there is no fixtures directory or no manifest in it.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fixtures="$(cd "${1:-$here/../fixtures}" && pwd)" || { echo "check-fixtures: no fixtures directory" >&2; exit 2; }
manifest="$fixtures/MANIFEST.sha256"
[[ -f $manifest ]] || { echo "check-fixtures: fixtures/MANIFEST.sha256 is missing" >&2; exit 2; }

hash_of() {
    if command -v sha256sum >/dev/null; then sha256sum -- "$1" | cut -d' ' -f1; else shasum -a 256 -- "$1" | cut -d' ' -f1; fi
}

bad=0
listed="$(mktemp)"
trap 'rm -f "$listed"' EXIT

# Every manifest line: a regular file (not a symlink, even to identical
# bytes), present, with the listed hash.
while IFS= read -r line || [[ -n $line ]]; do
    [[ -z $line ]] && continue
    want="${line%% *}"
    rel="${line#*  }"
    printf '%s\n' "$rel" >>"$listed"
    file="$fixtures/$rel"
    if [[ ! -e $file && ! -L $file ]]; then
        echo "check-fixtures: fixtures/$rel is missing"
        bad=1
    elif [[ -L $file || ! -f $file ]]; then
        echo "check-fixtures: fixtures/$rel is not a regular file"
        bad=1
    elif [[ "$(hash_of "$file")" != "$want" ]]; then
        echo "check-fixtures: fixtures/$rel differs from the manifest"
        bad=1
    fi
done <"$manifest"

# Every entry that is not a directory must be listed (or be one of the three
# files that are not data).
while IFS= read -r -d '' file; do
    rel="${file#"$fixtures"/}"
    case "$rel" in
        README.md|.gitattributes|MANIFEST.sha256) continue ;;
    esac
    if ! grep -qxF -- "$rel" "$listed"; then
        echo "check-fixtures: fixtures/$rel is not in the manifest"
        bad=1
    fi
done < <(find "$fixtures" ! -type d -print0 | sort -z)

if [[ $bad -ne 0 ]]; then
    echo "check-fixtures: FAILED: fixtures/ is not what MANIFEST.sha256 lists"
    exit 1
fi
echo "check-fixtures: fixtures/ is exactly what MANIFEST.sha256 lists"

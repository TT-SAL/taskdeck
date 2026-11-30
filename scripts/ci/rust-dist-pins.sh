#!/usr/bin/env bash
# Writes the pin lines of scripts/ci/rust-dist-pins.txt for one Rust channel,
# from the distribution manifest on static.rust-lang.org, whose own SHA-256
# (the .sha256 file beside it) it checks first:
#
#   bash scripts/ci/rust-dist-pins.sh 1.97.0
#   bash scripts/ci/rust-dist-pins.sh nightly-2026-11-20
#
# A pin line is `<channel> <package> <target> <xz_hash> <gz hash>`, for rustc,
# cargo, clippy-preview and rustfmt-preview on each host CI and the release
# builds run on, and rust-std for each host and for each target of
# rust-toolchain.toml (a dated nightly: rustc, cargo and rust-std of the hosts
# only). scripts/ci/toolchain.sh compares them with the manifest rustup stored in the
# installed toolchain. Review the output against the manifest, then put it
# into rust-dist-pins.txt (the channel's old lines out). Needs curl.
#
# The hosts: GitHub's ubuntu-latest, windows-latest and macos-latest (Apple
# silicon), and Intel macs for the owner's own machines.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOSTS="x86_64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-apple-darwin"

die() { echo "rust-dist-pins: $*" >&2; exit 1; }
[[ "$#" -eq 1 ]] || die "usage: bash scripts/ci/rust-dist-pins.sh <channel: 1.97.0 or nightly-2026-11-20>"
channel="$1"
case "$channel" in
    nightly-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9])
        url="https://static.rust-lang.org/dist/${channel#nightly-}/channel-rust-nightly.toml"
        packages="rustc cargo" targets="" ;;
    [0-9]*.[0-9]*.[0-9]*)
        url="https://static.rust-lang.org/dist/channel-rust-$channel.toml"
        packages="rustc cargo clippy-preview rustfmt-preview"
        # shellcheck source=toolchain.sh
        source "$here/toolchain.sh"
        parse_toolchain_file "$here/../../rust-toolchain.toml"
        targets="${TC_TARGETS[*]+${TC_TARGETS[*]}}" ;;
    *) die "channel '$channel' is neither a version (1.97.0) nor a dated nightly (nightly-2026-11-20)" ;;
esac
command -v curl >/dev/null || die "curl is needed"
sha256_of() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{ print $1 }'; else sha256sum "$1" | awk '{ print $1 }'; fi; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/m.toml" "$url" || die "cannot fetch $url"
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/m.sha256" "$url.sha256" || die "cannot fetch $url.sha256"
want="$(awk '{ print $1; exit }' "$work/m.sha256")"
got="$(sha256_of "$work/m.toml")"
[[ "$want" == "$got" ]] || die "the manifest's SHA-256 is $got, its .sha256 file says $want"
echo "# $channel: $url (manifest SHA-256 $got)"
awk -f "$here/dist-manifest.awk" "$work/m.toml" >"$work/all"
want_pairs=""
for h in $HOSTS; do
    for p in $packages rust-std; do want_pairs+="$p $h"$'\n'; done
done
for t in $targets; do want_pairs+="rust-std $t"$'\n'; done
printf '%s' "$want_pairs" | sort -u | while read -r p t; do
    line="$(awk -v p="$p" -v t="$t" '$1 == p && $2 == t { print; exit }' "$work/all")"
    [[ -n "$line" ]] || die "the manifest has no $p for $t"
    echo "$channel $line"
done

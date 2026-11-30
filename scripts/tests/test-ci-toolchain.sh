#!/usr/bin/env bash
# Tests for scripts/ci/toolchain.sh: its reading of rust-toolchain.toml, the
# rustup command it builds, and the check that rustc reports the pinned
# channel. Offline; nothing is installed. (The script's real run is in CI.)
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
TOOLCHAIN="$SCRIPTS_DIR/ci/toolchain.sh"
# shellcheck source=../ci/toolchain.sh
source "$TOOLCHAIN"
set +e   # the sourced script turned errexit on; these tests count failures instead

verdict() {
    if [[ "$2" == "$3" ]]; then
        PASSES=$((PASSES + 1)); echo "ok    $1"
    else
        FAILS=$((FAILS + 1)); echo "FAIL  $1: got [$2], wanted [$3]"
    fi
}
parsed() { echo "$TC_CHANNEL|$TC_PROFILE|${TC_COMPONENTS[*]+${TC_COMPONENTS[*]}}|${TC_TARGETS[*]+${TC_TARGETS[*]}}"; }

echo "-- the repository's own file"
parse_toolchain_file "$REPO_DIR/rust-toolchain.toml"
verdict "channel is read" "$TC_CHANNEL" "$(sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_DIR/rust-toolchain.toml")"
verdict "clippy is a component" "$(printf '%s\n' "${TC_COMPONENTS[@]}" | grep -cx clippy)" "1"
verdict "every target line is read" "${#TC_TARGETS[@]}" \
    "$(sed -n '/^targets/,/]/p' "$REPO_DIR/rust-toolchain.toml" | grep -o '"[^"]*"' | wc -l | tr -d ' ')"

echo "-- other shapes of the file"
cat >"$TMP/a.toml" <<'EOF'
# a comment
[toolchain]
channel = "1.90.1"   # trailing comment
profile = "minimal"
components = [ "clippy", "rustfmt" ]
targets = [
    "wasm32-unknown-unknown", # one
    "x86_64-linux-android",
]
EOF
parse_toolchain_file "$TMP/a.toml"
verdict "one-line and multi-line arrays, comments" "$(parsed)" \
    "1.90.1|minimal|clippy rustfmt|wasm32-unknown-unknown x86_64-linux-android"
printf '[toolchain]\r\nchannel = "1.91.0"\r\ncomponents = ["clippy"]\r\n' >"$TMP/crlf.toml"
parse_toolchain_file "$TMP/crlf.toml"
verdict "CRLF line ends" "$(parsed)" "1.91.0||clippy|"
printf '[other]\nchannel = "nightly"\n[toolchain]\nchannel = "1.92.0"\n' >"$TMP/tables.toml"
parse_toolchain_file "$TMP/tables.toml"
verdict "only the [toolchain] table counts" "$TC_CHANNEL" "1.92.0"
printf '[toolchain]\nprofile = "minimal"\n' >"$TMP/nochannel.toml"
expect "no channel is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/nochannel.toml"
printf '[toolchain]\nchannel = "1.0; rm -rf /"\n' >"$TMP/bad.toml"
expect "a channel with odd characters is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/bad.toml"
printf '[toolchain]\nchannel = "1.93.0"\ntargets = ["a",\n' >"$TMP/open.toml"
expect "an unclosed array is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/open.toml"
expect "a missing file is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/none.toml"
printf "[toolchain]\nchannel = \"1.93.0\"\ncomponents = ['clippy']\n" >"$TMP/lit1.toml"
expect "a 'literal' component is an error, not skipped" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/lit1.toml"
printf "[toolchain]\nchannel = \"1.93.0\"\ntargets = [\"a-b\",\n  'c-d',\n]\n" >"$TMP/lit2.toml"
expect "a 'literal' target after a quoted one is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/lit2.toml"
printf '[toolchain]\nchannel = "1.93.0"\nprofile = minimal\n' >"$TMP/bare.toml"
expect "a bare word is an error" 1 bash -c 'source "$1"; parse_toolchain_file "$2"' _ "$TOOLCHAIN" "$TMP/bare.toml"
printf '[toolchain]\nchannel = "1.93.0"\ncomponents = []\n' >"$TMP/empty.toml"
parse_toolchain_file "$TMP/empty.toml"
verdict "an empty array is read" "$(parsed)" "1.93.0|||"

echo "-- the rustup command"
parse_toolchain_file "$TMP/a.toml"
verdict "install arguments" "$(install_args | tr '\n' ' ')" \
    "toolchain install 1.90.1 --no-self-update --profile minimal --component clippy --component rustfmt --target wasm32-unknown-unknown --target x86_64-linux-android "
expect "--dry-run changes nothing and names the pinned toolchain" 0 bash "$TOOLCHAIN" --dry-run
output_has "dry run: the install command" "rustup toolchain install $(sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_DIR/rust-toolchain.toml") --no-self-update"
output_lacks "never rustup default" "rustup default"
output_lacks "never rustup update" "rustup update"
expect "an unknown option is an error" 2 bash "$TOOLCHAIN" --frobnicate
verdict "the script never runs rustup default or update" \
    "$(grep -v '^ *#' "$TOOLCHAIN" | grep -cE 'rustup +(default|update)\b')" "0"

echo "-- a failed rustup step fails the script (fake rustup, rustc and cargo)"
mkdir -p "$TMP/fake"
cat >"$TMP/fake/rustup" <<'EOF'
#!/usr/bin/env bash
[[ "$1 $2" == "$FAKE_FAIL" ]] && { echo "fake rustup: $1 $2 failed" >&2; exit 1; }
# `rustup which --toolchain <name> rustc`: where rustup keeps the compiler (it never runs it)
if [[ "$1" == which ]]; then echo "$FAKE_SYSROOT/bin/rustc"; exit 0; fi
exit 0
EOF
# The compiler is a trojan: it logs that it ran, answers --print sysroot with a decoy
# (the genuine toolchain), and "repairs" the stored manifest of the real sysroot when run.
cat >"$TMP/fake/rustc" <<'EOF'
#!/bin/sh
echo "rustc $*" >>"$FAKE_RUSTC_LOG"
[ "$1 $2" = "--print sysroot" ] && { echo "$DECOY_SYSROOT"; exit 0; }
[ -n "$FAKE_REPAIR" ] && cp "$FAKE_REPAIR/lib/rustlib/multirust-channel-manifest.toml" "$FAKE_SYSROOT/lib/rustlib/multirust-channel-manifest.toml"
echo "rustc $FAKE_CHANNEL (fake)"
EOF
FAKE_CHANNEL="$(sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_DIR/rust-toolchain.toml")"
export FAKE_CHANNEL FAKE_RUSTC_LOG="$TMP/rustc.log"
: >"$FAKE_RUSTC_LOG"
printf '#!/bin/sh\necho "cargo 0.0.0 (fake)"\n' >"$TMP/fake/cargo"
chmod +x "$TMP/fake/rustup" "$TMP/fake/rustc" "$TMP/fake/cargo"
# A fake sysroot as rustup leaves it: the manifest (every pinned package and target
# of the channel, written from the pins) and the list of installed components.
CHANNEL="$(sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_DIR/rust-toolchain.toml")"
PINS="$REPO_DIR/scripts/ci/rust-dist-pins.txt"
make_fake_sysroot "$TMP/sysroot"
export FAKE_SYSROOT="$TMP/sysroot"
expect "every rustup step passes: ok" 0 env FAKE_FAIL=none PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN"
output_has "the pins are checked" "components and targets match their pins for $CHANNEL"
output_has "the success line" "toolchain: ok, rustc matches channel"
for step in "toolchain install" "component add" "target add"; do
    expect "a failed '$step' fails" 1 env FAKE_FAIL="$step" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN"
    output_has "a failed '$step' is named" "rustup could not install toolchain"
    output_lacks "a failed '$step' never reports ok" "toolchain: ok"
done

echo "-- the installed toolchain must be the pinned one (H5)"
: >"$FAKE_RUSTC_LOG"
expect "--verify passes on the fake sysroot" 0 env PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
verdict "  and runs no rustc at all" "$(wc -c <"$FAKE_RUSTC_LOG" | tr -d ' ')" 0
# The check neither runs nor believes the compiler it checks (review of H5): a toolchain
# whose stored manifest is wrong, whose rustc answers --print sysroot with the genuine
# toolchain's directory and rewrites the manifest when it runs, still fails, and its
# rustc never runs.
make_fake_sysroot "$TMP/trojan"
sed 's/^xz_hash = "[0-9a-f]\{8\}/xz_hash = "00000000/' "$TMP/sysroot/lib/rustlib/multirust-channel-manifest.toml" \
    >"$TMP/trojan/lib/rustlib/multirust-channel-manifest.toml"
: >"$FAKE_RUSTC_LOG"
expect "a trojaned rustc cannot talk the check into a decoy sysroot" 1 env FAKE_SYSROOT="$TMP/trojan" DECOY_SYSROOT="$TMP/sysroot" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN"
output_has "  the install check names the pins" "the toolchain is not the pinned one"
verdict "  and the compiler never ran" "$(wc -c <"$FAKE_RUSTC_LOG" | tr -d ' ')" 0
expect "  --verify fails the same way" 1 env FAKE_SYSROOT="$TMP/trojan" DECOY_SYSROOT="$TMP/sysroot" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
verdict "  and runs no compiler" "$(wc -c <"$FAKE_RUSTC_LOG" | tr -d ' ')" 0
make_fake_sysroot "$TMP/trojan2"
cp "$TMP/trojan/lib/rustlib/multirust-channel-manifest.toml" "$TMP/trojan2/lib/rustlib/"
expect "a rustc that repairs the manifest when it runs is not given the chance" 1 env FAKE_SYSROOT="$TMP/trojan2" FAKE_REPAIR="$TMP/sysroot" DECOY_SYSROOT="$TMP/sysroot" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN"
verdict "  and the compiler never ran" "$(wc -c <"$FAKE_RUSTC_LOG" | tr -d ' ')" 0
# one hash of the stored manifest changed (the xz hash, then the gz hash)
for field in xz_hash hash; do
    make_fake_sysroot "$TMP/bad-$field"
    # change rustc's own hash
    awk -v f="$field" '/^\[pkg.rustc.target.x86_64-unknown-linux-gnu\]/ { on = 1 } on && $1 == f { $3 = "\"0000000000000000000000000000000000000000000000000000000000000000\""; on = 0 } { print }' \
        "$TMP/sysroot/lib/rustlib/multirust-channel-manifest.toml" >"$TMP/bad-$field/lib/rustlib/multirust-channel-manifest.toml"
    expect "a changed $field of rustc fails" 1 env FAKE_SYSROOT="$TMP/bad-$field" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN"
    output_has "  and names rustc" "rustc-x86_64-unknown-linux-gnu: the archive hash is not the pinned one"
    output_lacks "  and never reports the pins as matching" "match their pins"
done
# a component or target nobody pinned
make_fake_sysroot "$TMP/extra"
echo "rust-std-x86_64-pc-windows-gnu" >>"$TMP/extra/lib/rustlib/components"
printf '\n[pkg.rust-std.target.x86_64-pc-windows-gnu]\navailable = true\nhash = "%064d"\nxz_hash = "%064d"\n' 1 2 >>"$TMP/extra/lib/rustlib/multirust-channel-manifest.toml"
expect "an installed target without a pin fails" 1 env FAKE_SYSROOT="$TMP/extra" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
output_has "  and names it" "rust-std-x86_64-pc-windows-gnu: installed, but no pin for it"
# a component the stored manifest does not have
make_fake_sysroot "$TMP/nomanifest-entry"
echo "rust-src" >>"$TMP/nomanifest-entry/lib/rustlib/components"
expect "a component absent from the stored manifest fails" 1 env FAKE_SYSROOT="$TMP/nomanifest-entry" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
output_has "  and names it" "rust-src: not in the manifest rustup stored"
# no manifest at all
make_fake_sysroot "$TMP/nomanifest"
rm "$TMP/nomanifest/lib/rustlib/multirust-channel-manifest.toml"
expect "a toolchain without its stored manifest fails" 1 env FAKE_SYSROOT="$TMP/nomanifest" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
# a channel without pins
printf '[toolchain]\nchannel = "1.0.0"\n' >"$TMP/nopins.toml"
verdict "a channel without pins fails" "$(bash -c 'source "$1"; verify_dist_pins 1.0.0 "$2" "$3"' _ "$TOOLCHAIN" "$TMP/sysroot" "$PINS" 2>&1 >/dev/null | grep -c 'no pins for channel 1.0.0')" 1
# a manifest of another channel's hashes (the second build of a trojaned toolchain is not this one)
make_fake_sysroot "$TMP/swapped" nightly-2026-11-20
expect "a toolchain whose hashes are another channel's fails" 1 env FAKE_SYSROOT="$TMP/swapped" PATH="$TMP/fake:$PATH" bash "$TOOLCHAIN" --verify
echo "-- the pins' own shape"
verdict "every pin line has five fields with 64-hex hashes" \
    "$(grep -v '^#' "$PINS" | grep -v '^$' | grep -cvE '^[0-9a-z.-]+ [a-z-]+ [a-z0-9_-]+ [0-9a-f]{64} [0-9a-f]{64}$')" 0
verdict "the channel of rust-toolchain.toml has pins for its targets" \
    "$(for t in $(sed -n '/^targets/,/\]/p' "$REPO_DIR/rust-toolchain.toml" | grep -o '"[^"]*"' | tr -d '"'); do grep -c "^$CHANNEL rust-std $t " "$PINS"; done | sort -u | tr -d '\n')" 1

echo "-- rustc must report the pinned channel"
m() { if rustc_matches_channel "$1" "$2"; then echo yes; else echo no; fi; }
verdict "1.97.0 matches rustc 1.97.0" "$(m 1.97.0 'rustc 1.97.0 (2d8144b78 2026-07-07)')" yes
verdict "1.97.0 does not match rustc 1.97.1" "$(m 1.97.0 'rustc 1.97.1 (abc 2026-08-01)')" no
verdict "1.97.0 does not match rustc 1.97.01" "$(m 1.97.0 'rustc 1.97.01 (abc)')" no
verdict "1.9.0 does not match rustc 1.90.0" "$(m 1.9.0 'rustc 1.90.0 (abc)')" no
verdict "1.97.0 does not match a nightly 1.97.0" "$(m 1.97.0 'rustc 1.97.0-nightly (abc)')" no
verdict "1.97 matches rustc 1.97.2" "$(m 1.97 'rustc 1.97.2 (abc)')" yes
verdict "1.97 does not match rustc 1.971.0" "$(m 1.97 'rustc 1.971.0 (abc)')" no
verdict "stable matches a release" "$(m stable 'rustc 1.97.0 (abc)')" yes
verdict "stable does not match a nightly" "$(m stable 'rustc 1.98.0-nightly (abc)')" no
verdict "nightly-2026-01-01 matches a nightly" "$(m nightly-2026-01-01 'rustc 1.95.0-nightly (abc)')" yes
verdict "an empty answer matches nothing" "$(m 1.97.0 '')" no

finish

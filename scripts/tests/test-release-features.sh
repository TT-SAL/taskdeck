#!/usr/bin/env bash
# scripts/release/feature-check.sh, the feature check of docs/sync/spec/device.md
# §11.2 item 1 (DEV-TRUST-003), against a stand-in `cargo` on PATH: a tree with
# any of the three forbidden features fails; a clean tree passes; cargo tree
# failing, printing nothing, or printing no line for the package is an error
# (exit 2), never a pass; and cargo tree gets exactly the arguments of
# builds.sh, the ones the desktop build takes.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CHECK="$REPO_DIR/scripts/release/feature-check.sh"
mkdir -p "$TMP/bin"
# The stand-in: FAKE_TREE says what the tree prints, FAKE_INV what an inverted
# tree (-i <crate>) prints; it records its arguments.
cat >"$TMP/bin/cargo" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$FAKE_LOG"
pkg="" inv=""
while [[ $# -gt 0 ]]; do [[ "$1" == -p ]] && pkg="$2"; [[ "$1" == -i ]] && inv="$2"; shift; done
root() { echo "$pkg v1.0.0 (/somewhere)"; }
if [[ -n "$inv" ]]; then
    case "${FAKE_INV:-clean}" in
        clean) echo "$inv v0.1.0 (/somewhere/$inv)"; echo "└── $inv feature \"default\""; echo "    └── $pkg v1.0.0 (/somewhere)" ;;
        rootfeature) echo "$inv v0.1.0 (/x)"
            [[ "$inv" == taskdeck-device ]] && { echo '└── taskdeck-device feature "test-trust"'; echo "    └── $pkg feature \"default\" (command-line)"; } ;;
        nosync) [[ "$inv" == taskdeck-sync ]] && { echo "error: package ID specification \`taskdeck-sync\` did not match any packages" >&2; exit 101; }
            echo "$inv v0.1.0 (/x)" ;;
        fails) echo "error: something else" >&2; exit 101 ;;
        noroot) echo "└── $inv feature \"default\"" ;;
    esac
    exit 0
fi
case "$FAKE_TREE" in
    clean) root; echo '├── taskdeck-device feature "default"'; echo '│   └── taskdeck-seal feature "std"' ;;
    trust) root; echo '├── taskdeck-device feature "default"'; echo '│   └── taskdeck-device feature "test-trust"' ;;
    entropy) root; echo '│   │   ├── taskdeck-seal feature "test-entropy"' ;;
    sim) root; echo '└── taskdeck-sync feature "sim" (*)' ;;
    longtrust) echo '├── taskdeck-device feature "test-trust"'
        for ((i = 0; i < 20000; i++)); do echo "│   ├── filler-$i feature \"default\""; done; root ;;
    longclean) for ((i = 0; i < 20000; i++)); do echo "│   ├── filler-$i feature \"default\""; done; root ;;
    nothing) ;;
    norootline) echo '├── taskdeck-device feature "default"' ;;
    otherroot) echo 'some-other-package v1.0.0 (/x)'; echo '├── serde feature "std"' ;;
    fails) echo "error: the lock file needs to be updated but --locked was passed" >&2; exit 101 ;;
esac
EOF
chmod +x "$TMP/bin/cargo"
export FAKE_LOG="$TMP/log"
fc() { FAKE_TREE="$1" PATH="$TMP/bin:$PATH" bash "$CHECK" "${@:2}"; }
fci() { FAKE_INV="$1" FAKE_TREE=clean PATH="$TMP/bin:$PATH" bash "$CHECK" "${@:2}"; }

expect "a clean tree passes" 0 fc clean windows
output_has "  and says so" "feature-check: windows: clean"
expect "test-trust fails" 1 fc trust windows
output_has "  and names the feature and the build" 'windows: FORBIDDEN taskdeck-device feature "test-trust"'
expect "test-entropy fails" 1 fc entropy macos
output_has "  and names the feature" 'macos: FORBIDDEN taskdeck-seal feature "test-entropy"'
expect "sim fails" 1 fc sim android-x86_64
output_has "  and names the feature" 'android-x86_64: FORBIDDEN taskdeck-sync feature "sim"'
# A long tree, the feature (or the root line) near its top: a check that reads
# the output through `printf | grep -q` under pipefail misses it.
expect "test-trust at the top of a long tree fails" 1 fc longtrust windows
expect "a long tree with its root line last passes" 0 fc longclean windows
expect "cargo tree failing is an error" 2 fc fails linux
output_has "  and says it is not a pass" "exited 101 (an error is never a pass)"
expect "cargo tree printing nothing is an error" 2 fc nothing linux
output_has "  and says what is missing" "printed no line for task_deck"
expect "a tree without the package's root line is an error" 2 fc norootline android-arm64-v8a
output_has "  and names the package" "printed no line for taskdeck-android"
expect "a tree of another package is an error" 2 fc otherroot windows
# The inverted trees: a feature the root turns on through its own [features]
# table is only there (cargo tree -e features does not show it).
expect "test-trust seen only in the inverted tree fails" 1 fci rootfeature windows
output_has "  and names the crate" 'windows: FORBIDDEN taskdeck-device feature "test-trust" is in the features of taskdeck-device'
expect "a crate the build does not hold is clean" 0 fci nosync android-x86_64
output_has "  and says so" "android-x86_64: taskdeck-sync is not in the build"
expect "an inverted tree failing otherwise is an error" 2 fci fails linux
output_has "  and says it is not a pass" "-i taskdeck-device exited 101 (an error is never a pass)"
expect "an inverted tree without its crate's line is an error" 2 fci noroot macos
output_has "  and names the crate" "printed no line for taskdeck-device"
expect "an unknown build is an error" 2 fc clean nosuchbuild
expect "no build at all is an error" 2 fc clean

: >"$FAKE_LOG"
expect "all: every build is checked" 0 fc clean all
expect "  with exactly the builds' arguments" 0 diff - <(grep -v -- ' -i ' "$FAKE_LOG") <<'EOF'
tree -e features --locked -p task_deck --target x86_64-pc-windows-msvc
tree -e features --locked -p task_deck --target aarch64-apple-darwin
tree -e features --locked -p task_deck --target x86_64-unknown-linux-gnu
tree -e features --locked -p taskdeck-android --target aarch64-linux-android
tree -e features --locked -p taskdeck-android --target armv7-linux-androideabi
tree -e features --locked -p taskdeck-android --target x86_64-linux-android
tree -e features --locked -p taskdeck-recover --target x86_64-pc-windows-msvc
tree -e features --locked -p taskdeck-recover --target aarch64-apple-darwin
tree -e features --locked -p taskdeck-recover --target x86_64-unknown-linux-gnu
EOF
expect "  and the three inverted trees of each" 0 diff - <(grep -F -- ' -i ' "$FAKE_LOG" | sed -n '1,3p;16,18p') <<'EOF'
tree -e features --locked -p task_deck --target x86_64-pc-windows-msvc -i taskdeck-device
tree -e features --locked -p task_deck --target x86_64-pc-windows-msvc -i taskdeck-seal
tree -e features --locked -p task_deck --target x86_64-pc-windows-msvc -i taskdeck-sync
tree -e features --locked -p taskdeck-android --target x86_64-linux-android -i taskdeck-device
tree -e features --locked -p taskdeck-android --target x86_64-linux-android -i taskdeck-seal
tree -e features --locked -p taskdeck-android --target x86_64-linux-android -i taskdeck-sync
EOF
: >"$FAKE_LOG"
expect "one forbidden build among clean ones fails the run" 1 fc trust linux

# The desktop build takes the same arguments (builds.sh): one place, no drift. It first
# checks the compiler against the pins (toolchain.sh --verify): a stand-in rustc names a
# fake toolchain made of the pinned hashes, so the test does not depend on this machine's.
make_fake_sysroot "$TMP/sysroot"
# rustup says where the compiler is; the compiler is never asked (review of H5).
printf '#!/bin/sh\n[ "$1" = which ] && { echo "%s/bin/rustc"; exit 0; }\nexit 1\n' "$TMP/sysroot" >"$TMP/bin/rustup"
printf '#!/bin/sh\necho "rustc ran" >>"%s/rustc.ran"\nexit 1\n' "$TMP" >"$TMP/bin/rustc"
chmod +x "$TMP/bin/rustc" "$TMP/bin/rustup"
: >"$FAKE_LOG"
expect "the desktop build runs with the stand-in" 0 env FAKE_TREE=clean PATH="$TMP/bin:$PATH" \
    bash "$REPO_DIR/scripts/release/build-desktop.sh" macos
expect "  with the feature check's package, target and features" 0 diff - "$FAKE_LOG" <<'EOF'
build --release --locked -p task_deck --target aarch64-apple-darwin --bin TaskDeck
EOF
: >"$FAKE_LOG"
expect "the recovery tool's build runs with the stand-in" 0 env FAKE_TREE=clean PATH="$TMP/bin:$PATH" \
    bash "$REPO_DIR/scripts/release/build-desktop.sh" recover-linux
expect "  with the feature check's package and target, and its own binary" 0 diff - "$FAKE_LOG" <<'EOF'
build --release --locked -p taskdeck-recover --target x86_64-unknown-linux-gnu --bin taskdeck-recover
EOF
# A compiler that is not the pinned one is never used (H5): the build stops before cargo runs.
make_fake_sysroot "$TMP/badroot"
sed 's/^xz_hash = "[0-9a-f]\{8\}/xz_hash = "00000000/' "$TMP/sysroot/lib/rustlib/multirust-channel-manifest.toml" \
    >"$TMP/badroot/lib/rustlib/multirust-channel-manifest.toml"
printf '#!/bin/sh\n[ "$1" = which ] && { echo "%s/bin/rustc"; exit 0; }\nexit 1\n' "$TMP/badroot" >"$TMP/bin/rustup"
: >"$FAKE_LOG"
expect "a release build with a compiler that is not the pinned one stops" 1 env FAKE_TREE=clean PATH="$TMP/bin:$PATH" \
    bash "$REPO_DIR/scripts/release/build-desktop.sh" macos
output_has "  and says so" "the toolchain is not the pinned one"
expect "  and cargo never ran" 0 test ! -s "$FAKE_LOG"
expect "  and no rustc ran in any of these runs" 0 test ! -e "$TMP/rustc.ran"
expect "the desktop build refuses an Android build" 2 bash "$REPO_DIR/scripts/release/build-desktop.sh" android-x86_64

finish

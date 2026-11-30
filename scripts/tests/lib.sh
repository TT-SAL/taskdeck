# Shared helpers for scripts/tests/test-*.sh. Source it; call `finish` last.
TESTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCRIPTS_DIR="$(dirname "$TESTS_DIR")"
REPO_DIR="$(dirname "$SCRIPTS_DIR")"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
FAILS=0
PASSES=0

# expect <case name> <expected exit code> <command...>
# Runs the command, keeps its combined output in $OUT, and checks the exit code.
expect() {
    local name="$1" want="$2"
    shift 2
    OUT="$("$@" 2>&1)"
    local got=$?
    if [[ "$got" -eq "$want" ]]; then
        PASSES=$((PASSES + 1))
        echo "ok    $name"
    else
        FAILS=$((FAILS + 1))
        echo "FAIL  $name: exit $got, wanted $want"
        sed 's/^/        /' <<<"$OUT"
    fi
}

# output_has <case name> <fixed string>: the last command's output contains it.
output_has() {
    if grep -qF -- "$2" <<<"$OUT"; then
        PASSES=$((PASSES + 1))
        echo "ok    $1"
    else
        FAILS=$((FAILS + 1))
        echo "FAIL  $1: output lacks: $2"
        sed 's/^/        /' <<<"$OUT"
    fi
}

# output_lacks <case name> <fixed string>
output_lacks() {
    if grep -qF -- "$2" <<<"$OUT"; then
        FAILS=$((FAILS + 1))
        echo "FAIL  $1: output has: $2"
        sed 's/^/        /' <<<"$OUT"
    else
        PASSES=$((PASSES + 1))
        echo "ok    $1"
    fi
}

finish() {
    echo "   $PASSES passed, $FAILS failed"
    [[ "$FAILS" -eq 0 ]]
}

# make_fake_sysroot <dir> [<channel>]: a toolchain directory as rustup leaves it, for the
# pins check of scripts/ci/toolchain.sh: the stored manifest (every package and target
# that scripts/ci/rust-dist-pins.txt pins for the channel, default the channel of
# rust-toolchain.toml, with the pinned hashes) and the list of installed components
# (rustc, cargo, clippy and rust-std of the Linux host, and every target of rust-toolchain.toml).
make_fake_sysroot() {  # <dir> [<channel of the pins>]
    local d="$1" ch="${2:-}" host=x86_64-unknown-linux-gnu t PINS="$REPO_DIR/scripts/ci/rust-dist-pins.txt"
    [ -n "$ch" ] || ch="$(sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_DIR/rust-toolchain.toml")"
    mkdir -p "$d/lib/rustlib"
    {
        echo 'manifest-version = "2"'
        awk -v ch="$ch" '$1 == ch { printf "\n[pkg.%s.target.%s]\navailable = true\nurl = \"u\"\nhash = \"%s\"\nxz_url = \"u\"\nxz_hash = \"%s\"\n", $2, $3, $5, $4 }' "$PINS"
    } >"$d/lib/rustlib/multirust-channel-manifest.toml"
    {
        echo "rustc-$host"; echo "cargo-$host"; echo "clippy-preview-$host"; echo "rust-std-$host"
        for t in $(sed -n '/^targets/,/\]/p' "$REPO_DIR/rust-toolchain.toml" | grep -o '"[^"]*"' | tr -d '"'); do echo "rust-std-$t"; done
    } >"$d/lib/rustlib/components"
}

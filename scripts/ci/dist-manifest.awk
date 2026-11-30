# Reads a Rust distribution manifest (channel-rust-*.toml, or the copy rustup
# stores in a toolchain as lib/rustlib/multirust-channel-manifest.toml) and
# prints one line for each [pkg.<name>.target.<triple>] table that has an
# xz_hash:
#
#   <name> <triple> <xz_hash> <gz hash, or - when the table has none>
#
# POSIX awk only (macOS's, Git Bash's and Linux's all run it). Used by
# scripts/ci/toolchain.sh (the check of an installed toolchain) and
# scripts/ci/rust-dist-pins.sh (the pins' generator).
function flush() {
    if (name != "" && xz != "") {
        print name, triple, xz, (gz == "" ? "-" : gz)
    }
    name = ""; triple = ""; xz = ""; gz = ""
}
/^\[/ {
    flush()
    h = $0
    if (h ~ /^\[pkg\.[A-Za-z0-9_-]+\.target\.[A-Za-z0-9_-]+\][ \t\r]*$/) {
        sub(/^\[pkg\./, "", h)
        sub(/\][ \t\r]*$/, "", h)
        i = index(h, ".target.")
        name = substr(h, 1, i - 1)
        triple = substr(h, i + 8)
    }
    next
}
name != "" && $1 == "xz_hash" { v = $3; gsub(/["\r]/, "", v); xz = v }
name != "" && $1 == "hash" { v = $3; gsub(/["\r]/, "", v); gz = v }
END { flush() }

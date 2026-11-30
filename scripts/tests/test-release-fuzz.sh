#!/usr/bin/env bash
# scripts/release/fuzz-nightly.sh, the nightly job's fuzz runs, against a
# stand-in `cargo` on PATH: every target runs for its share of the time on the
# pinned nightly, even after one crashed; a crash prints what a regression
# test needs (the input's base64 and SHA-256, the replay command) and fails
# the run; no target, a stale lockfile or a lockfile the runs changed is an
# error (exit 2), never a pass.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

FUZZ="$REPO_DIR/scripts/release/fuzz-nightly.sh"
mkdir -p "$TMP/bin"
cat >"$TMP/bin/cargo" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$FAKE_LOG"
tc="$1"; shift
case "$1" in
    metadata) [[ "${FAKE:-}" == stale ]] && { echo "error: the lock file needs to be updated" >&2; exit 101; }; echo '{}' ;;
    fuzz)
        case "$2" in
            list) [[ "${FAKE:-}" == none ]] || printf 'alpha\nbeta\n' ;;
            run)
                [[ "${FAKE:-}" == relock ]] && echo changed >>fuzz/Cargo.lock
                if [[ "$3" == alpha && "${FAKE:-}" == crash ]]; then
                    mkdir -p fuzz/artifacts/alpha
                    printf 'boom' >fuzz/artifacts/alpha/crash-0123
                    exit 77
                fi ;;
        esac ;;
esac
exit 0
EOF
chmod +x "$TMP/bin/cargo"
export FAKE_LOG="$TMP/log"

crate() { rm -rf "$TMP/crates/demo"; mkdir -p "$TMP/crates/demo/fuzz"; echo lock >"$TMP/crates/demo/fuzz/Cargo.lock"; }
run() { FAKE="$1" PATH="$TMP/bin:$PATH" bash "$FUZZ" "$TMP/crates/demo" "$2"; }

crate; : >"$FAKE_LOG"
expect "clean targets pass" 0 run clean 600
output_has "  each target its share" "2 targets, 300 s each, toolchain nightly-"
output_has "  alpha ran" "demo alpha: clean (300 s)"
output_has "  beta ran" "demo beta: clean (300 s)"
expect "  on the pinned nightly, the lockfile checked first" 0 grep -qE '^\+nightly-[0-9]{4}-[0-9]{2}-[0-9]{2} metadata --locked' "$FAKE_LOG"
expect "  with -max_total_time" 0 grep -qF 'fuzz run beta -- -max_total_time=300' "$FAKE_LOG"

crate; : >"$FAKE_LOG"
expect "a crash fails the run" 1 run crash 60
output_has "  at least 30 s each" "30 s each"
output_has "  names the target" "demo alpha: FAILED (exit 77)"
output_has "  prints the input's base64" "base64:  $(printf boom | base64)"
output_has "  and its SHA-256" "sha256:  $(printf boom | sha256sum | cut -d' ' -f1)"
output_has "  and how to replay it" "fuzz run alpha fuzz/artifacts/alpha/crash-0123"
output_has "  the other target still ran" "demo beta: clean"

crate
expect "no target listed is an error" 2 run none 60
crate
expect "a stale lockfile is an error" 2 run stale 60
crate
expect "a lockfile the runs changed is an error" 2 run relock 60
expect "a folder without fuzz/ is an error" 2 bash "$FUZZ" "$TMP" 60
expect "seconds must be digits" 2 bash "$FUZZ" "$TMP/crates/demo" 1m

finish

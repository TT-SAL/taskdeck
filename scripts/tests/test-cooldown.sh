#!/usr/bin/env bash
# Tests for scripts/cooldown.sh, offline: made-up lockfiles and index files,
# a fixed --now. No network.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

COOL="$SCRIPTS_DIR/cooldown.sh"
NOW="2026-11-21T12:00:00Z"
REG="registry+https://github.com/rust-lang/crates.io-index"
SPARSE="sparse+https://index.crates.io/"
NO_EXEMPTIONS="$TMP/no-exemptions.txt"
: >"$NO_EXEMPTIONS"

# pkg <name> <version> [source] [checksum]: one [[package]] table. An empty
# source writes a path package (no source line). The checksum defaults to 64
# zeros, the made-up index's cksum; "none" writes no checksum line.
pkg() {
    printf '\n[[package]]\nname = "%s"\nversion = "%s"\n' "$1" "$2"
    local src="${3-$REG}"
    if [[ -n "$src" ]]; then
        printf 'source = "%s"\n' "$src"
        if [[ "$src" != git+* && "${4-}" != none ]]; then
            printf 'checksum = "%s"\n' "${4:-$(printf '%064d' 0)}"
        fi
    fi
}

# lock <file> <pkg lines...>: write a lockfile from pkg outputs given on stdin.
lock() { { echo 'version = 4'; cat; } >"$1"; }

# index_line <name> <version> <pubtime> [yanked]
index_line() {
    printf '{"name":"%s","vers":"%s","deps":[],"cksum":"%064d","features":{},"yanked":%s,"pubtime":"%s"}\n' \
        "$1" "$2" 0 "${4:-false}" "$3"
}

# index_put <dir> <name> <lines on stdin>: write <dir>/<sparse path of name>.
index_put() {
    local dir="$1" name="$2" n path
    n="$(tr '[:upper:]' '[:lower:]' <<<"$name")"
    case ${#n} in
        1) path="1/$n" ;;
        2) path="2/$n" ;;
        3) path="3/${n:0:1}/$n" ;;
        *) path="${n:0:2}/${n:2:2}/$n" ;;
    esac
    mkdir -p "$dir/$(dirname "$path")"
    cat >"$dir/$path"
}

run_cool() { bash "$COOL" --now "$NOW" --exemptions "$NO_EXEMPTIONS" "$@"; }

# The base lockfile every case starts from: one old crate that is not in any
# index directory below, so looking it up would fail.
BASE="$TMP/base.lock"
pkg oldie 0.1.0 | lock "$BASE"

# --- a new crate younger than 7 days fails ---------------------------------
d="$TMP/idx-young"
index_put "$d" alpha <<<"$(index_line alpha 1.0.0 2025-01-01T00:00:00Z; index_line alpha 1.1.0 2026-11-18T12:00:00Z)"
{ pkg oldie 0.1.0; pkg alpha 1.1.0; } | lock "$TMP/young.lock"
expect "young crate fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "young crate is named" "VIOLATION: alpha 1.1.0: published 2026-11-18T12:00:00Z, 3.0 days"
output_has "summary counts one violation" "1 violation(s)"

# --- one second short of 7 days fails; exactly 7 days passes ----------------
d="$TMP/idx-edge"
index_put "$d" alpha <<<"$(index_line alpha 1.1.0 2026-11-14T12:00:01Z)"
expect "7 days minus one second fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
d="$TMP/idx-seven"
index_put "$d" alpha <<<"$(index_line alpha 1.1.0 2026-11-14T12:00:00Z)"
expect "exactly 7 days passes" 0 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "summary counts one check" "1 crates.io package(s) checked"

# --- an unchanged old crate is not looked up ---------------------------------
# oldie is in both lockfiles and in no index file: a lookup would report it.
expect "unchanged crate not looked up" 0 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_lacks "unchanged crate not reported" "oldie"
# ... but --all checks it, and there it is missing.
expect "--all looks up unchanged crates" 1 run_cool --all --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "--all reports the missing crate" "VIOLATION: oldie 0.1.0: crate not found"

# --- a new version of an existing crate is checked ---------------------------
{ pkg oldie 0.2.0; } | lock "$TMP/bump.lock"
d="$TMP/idx-bump"
index_put "$d" oldie <<<"$(index_line oldie 0.1.0 2020-01-01T00:00:00Z; index_line oldie 0.2.0 2026-11-20T00:00:00Z)"
expect "new version of a known crate is checked" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/bump.lock" --index-dir "$d"
output_has "the new version is named" "VIOLATION: oldie 0.2.0"

# --- a yanked version fails, however old ------------------------------------
d="$TMP/idx-yanked"
index_put "$d" alpha <<<"$(index_line alpha 1.1.0 2024-01-01T00:00:00Z true)"
expect "yanked version fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "yanked is reported" "VIOLATION: alpha 1.1.0: yanked"

# --- a missing version, or a missing crate, fails ----------------------------
d="$TMP/idx-missing"
index_put "$d" alpha <<<"$(index_line alpha 1.0.0 2024-01-01T00:00:00Z)"
expect "missing version fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "missing version is reported" "VIOLATION: alpha 1.1.0: version not found"
mkdir -p "$TMP/idx-empty"
expect "missing crate fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$TMP/idx-empty"
output_has "missing crate is reported" "VIOLATION: alpha 1.1.0: crate not found"

# --- a version without a publish time fails ----------------------------------
d="$TMP/idx-nopub"
index_put "$d" alpha <<<"{\"name\":\"alpha\",\"vers\":\"1.1.0\",\"deps\":[],\"cksum\":\"$(printf '%064d' 0)\",\"yanked\":false}"
expect "no publish time fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "no publish time is reported" "no publish time"

# --- the lockfile checksum must be the crates.io index's -----------------------
# A cargo configuration that replaces crates.io (a mirror, a vendored
# directory) leaves the lockfile's source saying crates.io; the checksum shows
# where the code came from.
OTHER_SUM="$(printf 'ab%.0s' {1..32})"
{ pkg oldie 0.1.0; pkg alpha 1.1.0 "$REG" "$OTHER_SUM"; } | lock "$TMP/sum.lock"
expect "a new crate with another checksum fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/sum.lock" --index-dir "$TMP/idx-seven"
output_has "the checksum is reported" "VIOLATION: alpha 1.1.0: lockfile checksum $OTHER_SUM is not the crates.io index's"
{ pkg oldie 0.1.0; pkg alpha 1.1.0 "$REG" none; } | lock "$TMP/nosum.lock"
expect "a new crate without a checksum fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/nosum.lock" --index-dir "$TMP/idx-seven"
output_has "the missing checksum is reported" "VIOLATION: alpha 1.1.0: lockfile checksum None"
# oldie 0.1.0 is in the base with the zero checksum: a changed checksum makes it new.
{ pkg oldie 0.1.0 "$REG" "$OTHER_SUM"; } | lock "$TMP/resum.lock"
d="$TMP/idx-oldie"
index_put "$d" oldie <<<"$(index_line oldie 0.1.0 2020-01-01T00:00:00Z)"
expect "a known version whose checksum changed is checked" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/resum.lock" --index-dir "$d"
output_has "the changed checksum is reported" "VIOLATION: oldie 0.1.0: lockfile checksum $OTHER_SUM"
expect "--all checks every checksum" 1 run_cool --all --lockfile "$TMP/resum.lock" --index-dir "$d"
expect "the matching checksum passes" 0 run_cool --all --lockfile "$BASE" --index-dir "$d"
ex="$TMP/ex-sum.txt"
printf 'alpha 1.1.0 2026-12-01 does not cover a checksum\n' >"$ex"
expect "an exemption does not cover a checksum" 1 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/sum.lock" --index-dir "$TMP/idx-young"

# --- exemptions --------------------------------------------------------------
d="$TMP/idx-young"
ex="$TMP/ex-valid.txt"
printf '# comment\n\nalpha 1.1.0 2026-12-01 advisory fix, approved by the lead (made-up)\n' >"$ex"
expect "valid exemption passes" 0 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "exemption is noted" "note: alpha 1.1.0: exempt (advisory fix, approved by the lead (made-up))"
ex="$TMP/ex-today.txt"
printf 'alpha 1.1.0 2026-11-21 holds through its expiry day\n' >"$ex"
expect "exemption on its expiry day passes" 0 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
ex="$TMP/ex-other.txt"
printf 'alpha 1.0.0 2026-12-01 a different version\n' >"$ex"
expect "exemption for another version does not apply" 1 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
ex="$TMP/ex-expired.txt"
printf 'alpha 1.1.0 2026-11-20 expired yesterday\n' >"$ex"
expect "expired exemption is an error" 2 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "expiry is reported" "expired on 2026-11-20"
ex="$TMP/ex-noreason.txt"
printf 'alpha 1.1.0 2026-12-01\n' >"$ex"
expect "exemption without a reason is an error" 2 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
output_has "missing field is reported" "needs name, version, expiry date and a reason"
ex="$TMP/ex-baddate.txt"
printf 'alpha 1.1.0 01-12-2026 date in the wrong order\n' >"$ex"
expect "exemption with a bad date is an error" 2 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$d"
ex="$TMP/ex-yanked.txt"
printf 'alpha 1.1.0 2026-12-01 does not cover yanked\n' >"$ex"
expect "exemption does not cover a yanked version" 1 bash "$COOL" --now "$NOW" --exemptions "$ex" --base-lockfile "$BASE" --lockfile "$TMP/young.lock" --index-dir "$TMP/idx-yanked"
expect "the shipped exemptions file is clean" 0 bash "$COOL" --now "$NOW" --base-lockfile "$BASE" --lockfile "$BASE" --index-dir "$TMP/idx-empty"

# --- git and path packages are ignored; the sparse source counts -------------
d="$TMP/idx-sources"
index_put "$d" xyz <<<"$(index_line xyz 2.0.0 2025-06-01T00:00:00Z)"
index_put "$d" ab <<<"$(index_line ab 0.3.0 2025-06-01T00:00:00Z)"
index_put "$d" q <<<"$(index_line q 1.0.0 2025-06-01T00:00:00Z)"
{
    pkg oldie 0.1.0
    pkg fromgit 0.1.0 "git+https://example.invalid/fromgit?rev=abc#0123456789abcdef"
    pkg local-crate 0.1.0 ""
    pkg xyz 2.0.0 "$SPARSE"
    pkg ab 0.3.0
    pkg q 1.0.0
} | lock "$TMP/sources.lock"
expect "git and path packages are ignored" 0 run_cool --base-lockfile "$BASE" --lockfile "$TMP/sources.lock" --index-dir "$d"
output_has "three registry packages checked, two skipped" "3 crates.io package(s) checked (new since $BASE), 0 violation(s), 0 exempted, 2 git or path package(s) skipped"

# --- a crates.io URL that cargo accepts but does not write is a violation ----
# cargo and cargo-deny take these as crates.io; the cooldown must not skip them.
for src in "registry+https://github.com/rust-lang/crates.io-index/" \
    "registry+https://github.com/rust-lang/crates.io-index.git" \
    "registry+https://github.com/Rust-Lang/crates.io-index" \
    "sparse+https://index.crates.io" "registry+https://example.invalid/index"; do
    { pkg oldie 0.1.0; pkg alpha 1.1.0 "$src"; } | lock "$TMP/variant.lock"
    expect "source $src fails" 1 run_cool --base-lockfile "$BASE" --lockfile "$TMP/variant.lock" --index-dir "$TMP/idx-seven"
    output_has "source $src is reported" "VIOLATION: alpha 1.1.0: source '$src' is not crates.io"
    expect "source $src fails with --all" 1 run_cool --all --lockfile "$TMP/variant.lock" --index-dir "$TMP/idx-bump"
    output_has "source $src is reported with --all" "VIOLATION: alpha 1.1.0: source '$src'"
done

# --- the git base path, read-only: HEAD against a copy of HEAD's lockfile ----
git -C "$REPO_DIR" show HEAD:Cargo.lock >"$TMP/head.lock"
expect "--base HEAD with HEAD's lockfile looks up nothing" 0 run_cool --base HEAD --lockfile "$TMP/head.lock" --index-dir "$TMP/idx-empty"
output_has "nothing new since HEAD" "0 crates.io package(s) checked"
expect "an unknown base revision is an error" 2 run_cool --base no-such-rev-xyz --lockfile "$TMP/head.lock" --index-dir "$TMP/idx-empty"

# --- a fuzz workspace's lockfile is compared with its own file at the base ------
# (finding 32 of the second outsider review: the fuzz lockfiles had no gate.) A scratch
# repository: Cargo.lock and crates/a/fuzz/Cargo.lock committed, then the fuzz lockfile
# gains a young crate; and a second fuzz lockfile that the base does not have at all.
R="$TMP/gitrepo"
mkdir -p "$R/crates/a/fuzz" "$R/crates/b/fuzz"
pkg oldie 0.1.0 | lock "$R/Cargo.lock"
pkg oldie 0.1.0 | lock "$R/crates/a/fuzz/Cargo.lock"
git -C "$R" init -q . && git -C "$R" add -A \
    && git -C "$R" -c user.name=t -c user.email=t@example.invalid commit -q -m base
{ pkg oldie 0.1.0; pkg alpha 1.1.0; } | lock "$R/crates/a/fuzz/Cargo.lock"
{ pkg alpha 1.1.0; } | lock "$R/crates/b/fuzz/Cargo.lock"
d="$TMP/idx-fuzz"
index_put "$d" alpha <<<"$(index_line alpha 1.1.0 2026-11-18T12:00:00Z)"
expect "a young crate in a fuzz lockfile fails against that file at the base" 1 \
    run_cool --repo "$R" --base HEAD --lockfile "$R/crates/a/fuzz/Cargo.lock" --index-dir "$d"
output_has "  and is named" "VIOLATION: alpha 1.1.0: published 2026-11-18T12:00:00Z"
expect "a fuzz lockfile that the base does not have is all new" 1 \
    run_cool --repo "$R" --base HEAD --lockfile "$R/crates/b/fuzz/Cargo.lock" --index-dir "$d"
output_has "  its crate is checked" "1 crates.io package(s) checked"
expect "the main lockfile is still compared with the main one" 0 \
    run_cool --repo "$R" --base HEAD --lockfile "$R/Cargo.lock" --index-dir "$d"

# --- a crate name from a lockfile never reaches curl's configuration -----------
# The lockfile of a pull request is data. A name with a quote and a newline would add
# an `output` option to the configuration curl reads and make it write a file.
evil="$TMP/evil.lock"
victim="$TMP/pwned-by-a-crate-name"
python3 -I - "$evil" "$victim" "$REG" <<'PYEOF'
import sys
path, victim, reg = sys.argv[1:]
name = 'ab"\noutput = "%s"\nurl = "https://index.crates.io/ab' % victim
esc = name.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n')
with open(path, "w") as f:
    f.write('version = 4\n\n[[package]]\nname = "%s"\nversion = "1.0.0"\nsource = "%s"\nchecksum = "%s"\n' % (esc, reg, "0" * 64))
PYEOF
expect "a crate name with a quote and a newline is a violation" 1 run_cool --base-lockfile "$BASE" --lockfile "$evil"
output_has "  that is named, not looked up" "not a crates.io crate name; not looked up"
if [[ -e "$victim" ]]; then FAILS=$((FAILS + 1)); echo "FAIL  the crate name made curl write a file"; else PASSES=$((PASSES + 1)); echo "ok    and the offline run wrote no file (curl's configuration is checked below)"; fi

# The configuration curl is given (load_index_curl), read through a stand-in `curl` that logs its
# arguments and the file of `-K` and answers 404 for every output: the one honest crate is in it
# once, over https and TLS 1.2, with its output in curl's own temporary folder, and nothing of the
# evil name (its output option, its second url) is.
FAKE="$TMP/fakebin"
mkdir -p "$FAKE"
cat >"$FAKE/curl" <<'SHEOF'
#!/usr/bin/env bash
echo "ARGS: $*" >>"$CURL_LOG"
cfg=""
while [[ $# -gt 0 ]]; do case "$1" in -K) cfg="$2"; shift 2 ;; *) shift ;; esac; done
cat "$cfg" >>"$CURL_LOG"
sed -n 's/^output = "\(.*\)"$/404 \1/p' "$cfg"
SHEOF
chmod +x "$FAKE/curl"
mixed="$TMP/mixed.lock"
{ pkg alpha 1.1.0; } | lock "$mixed"
python3 -I - "$evil" "$mixed" <<'PYEOF'
import sys
evil, mixed = sys.argv[1:]
body = open(evil).read().split("\n\n[[package]]\n", 1)[1]
open(mixed, "a").write("\n[[package]]\n" + body)
PYEOF
CURL_LOG="$TMP/curl.log"
: >"$CURL_LOG"
export CURL_LOG
PATH="$FAKE:$PATH" run_cool --base-lockfile "$BASE" --lockfile "$mixed" >"$TMP/curl.out" 2>&1
log="$(cat "$CURL_LOG")"
check() { if grep -qE -- "$2" <<<"$log"; then PASSES=$((PASSES + 1)); echo "ok    $1"; else FAILS=$((FAILS + 1)); echo "FAIL  $1"; sed 's/^/        /' <<<"$log"; fi; }
check_not() { if grep -qE -- "$2" <<<"$log"; then FAILS=$((FAILS + 1)); echo "FAIL  $1"; sed 's/^/        /' <<<"$log"; else PASSES=$((PASSES + 1)); echo "ok    $1"; fi; }
check "curl runs over https only and TLS 1.2" "ARGS: --proto =https --tlsv1.2 "
check "curl reads its configuration from a file" "-K "
check "the honest crate is looked up at the index" '^url = "https://index.crates.io/al/ph/alpha"$'
check_not "no output option names the evil file" "pwned-by-a-crate-name"
if [[ "$(grep -c '^url = ' <<<"$log")" == 1 && "$(grep -c '^output = ' <<<"$log")" == 1 ]]; then PASSES=$((PASSES + 1)); echo "ok    one url and one output for one crate"; else FAILS=$((FAILS + 1)); echo "FAIL  one url and one output for one crate"; sed 's/^/        /' <<<"$log"; fi

# --- bad input -----------------------------------------------------------------
expect "--now without an offset is an error" 2 bash "$COOL" --now 2026-11-21T12:00:00 --exemptions "$NO_EXEMPTIONS" --all --lockfile "$BASE" --index-dir "$TMP/idx-empty"
expect "a missing lockfile is an error, not a violation" 2 run_cool --all --lockfile "$TMP/no-such.lock" --index-dir "$TMP/idx-empty"
output_has "the missing lockfile is named" "no-such.lock"

finish

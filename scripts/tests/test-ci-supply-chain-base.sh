#!/usr/bin/env bash
# scripts/ci/supply-chain-base.sh (the second outsider review's finding M7): on a pull
# request the base commit's gate and policy run on the pull request's lockfiles. A scratch
# repository with a stand-in gate: scripts/ci/supply-chain.sh fails when lock.txt names a
# crate that scripts/cooldown-exemptions.txt (policy) does not exempt. A pull request that
# adds its own exemption, rewrites the gate script, or deletes a policy file passes its own
# gate and fails the base's; a pull request that touches no policy and no bad lock passes.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

R="$TMP/repo"
mkdir -p "$R/scripts/ci" "$R/supply-chain" "$R/.cargo"
cp "$SCRIPTS_DIR/ci/supply-chain-base.sh" "$R/scripts/ci/supply-chain-base.sh"
cat >"$R/scripts/ci/supply-chain.sh" <<'GATE'
#!/usr/bin/env bash
# stand-in: policy is scripts/cooldown-exemptions.txt and supply-chain/closure.txt; data is lock.txt
cd "$(dirname "$0")/../.." || exit 2
echo "gate: version $(cat scripts/gate-version.txt), base ${CI_PR_BASE:0:7}"
bad=0
while read -r crate; do
    [ -n "$crate" ] || continue
    grep -qx "$crate" scripts/cooldown-exemptions.txt || { echo "gate: $crate is young and not exempt"; bad=1; }
done < <(grep '^young' lock.txt)
[ -f supply-chain/closure.txt ] && grep -qx "$(grep '^crypto' lock.txt | head -1)" supply-chain/closure.txt && echo "gate: closure ok"
exit $bad
GATE
chmod +x "$R/scripts/ci/supply-chain.sh"
: >"$R/scripts/cooldown-exemptions.txt"
echo 1 >"$R/scripts/gate-version.txt"
printf 'old\n' >"$R/lock.txt"
printf 'x\n' >"$R/supply-chain/closure.txt"
printf '[advisories]\n' >"$R/.cargo/audit.toml"
git -C "$R" init -q . && git -C "$R" add -A \
    && git -C "$R" -c user.name=t -c user.email=t@example.invalid commit -q -m base
BASE="$(git -C "$R" rev-parse HEAD)"

gc() { git -C "$R" -c user.name=t -c user.email=t@example.invalid commit -q -a -m "$1" "${@:2}"; }
reset_to_base() { git -C "$R" checkout -q --detach "$BASE" && git -C "$R" clean -fdq; }
base_gate() { env CI_PR_BASE="$BASE" bash "$R/scripts/ci/supply-chain-base.sh"; }
own_gate() { (cd "$R" && CI_PR_BASE="$BASE" bash scripts/ci/supply-chain.sh); }

echo "-- a pull request that changes no policy and no lockfile passes the base's gate"
reset_to_base
expect "the base commit itself passes" 0 base_gate
output_has "  it ran the base's gate" "gate: version 1"

echo "-- a young crate the pull request exempts itself is refused"
reset_to_base
echo "young-crate" >>"$R/lock.txt"
echo "young-crate" >>"$R/scripts/cooldown-exemptions.txt"
git -C "$R" add -A && gc "bump and exempt"
expect "its own gate passes (the exemption is its own)" 0 own_gate
expect "the base's gate refuses it" 1 base_gate
output_has "  names the crate" "gate: young-crate is young and not exempt"
output_has "  says a policy change lands first" "that change must land on"
echo "-- the same crate with the exemption landed first passes"
git -C "$R" checkout -q --detach "$BASE"
echo "young-crate" >>"$R/scripts/cooldown-exemptions.txt"
git -C "$R" add -A && gc "the exemption alone"
BASE="$(git -C "$R" rev-parse HEAD)"
echo "young-crate" >>"$R/lock.txt"
git -C "$R" add -A && gc "the bump"
expect "a bump whose exemption is in the base passes" 0 base_gate
BASE0="$(git -C "$R" rev-parse HEAD~2)"

echo "-- a pull request that rewrites the gate script itself is run by the base's script"
git -C "$R" checkout -q --detach "$BASE0"
BASE="$BASE0"
echo "young-crate" >>"$R/lock.txt"
printf '#!/usr/bin/env bash\necho "gate: version 99 (the pull request'"'"'s own)"\nexit 0\n' >"$R/scripts/ci/supply-chain.sh"
echo 99 >"$R/scripts/gate-version.txt"
git -C "$R" add -A && gc "a gate that passes"
expect "its own gate passes" 0 own_gate
expect "the base's gate still refuses" 1 base_gate
output_has "  it ran the base's script, not the pull request's" "gate: young-crate is young and not exempt"
output_lacks "  the pull request's script never ran" "the pull request's own"

echo "-- a pull request that deletes a policy file gets it back"
git -C "$R" checkout -q --detach "$BASE0"
echo "young-crate" >>"$R/lock.txt"
git -C "$R" rm -q scripts/cooldown-exemptions.txt && git -C "$R" add -A && gc "no policy file, a bad lock"
expect "the base's file is in the copy, so the crate is refused" 1 base_gate
output_has "  by the base's rule" "gate: young-crate is young and not exempt"

echo "-- a policy file the base does not have is not in the copy"
git -C "$R" checkout -q --detach "$BASE0"
printf 'crypto-a\n' >>"$R/lock.txt"
printf 'crypto-a\n' >"$R/supply-chain/closure.txt"
git -C "$R" add -A && gc "a closure list that names the crate"
expect "a changed policy file is the base's version in the copy" 0 base_gate
output_lacks "  the pull request's list never counted" "closure ok"
git -C "$R" checkout -q --detach "$BASE0"
git -C "$R" rm -q -r supply-chain && gc "base lacks it" && BASE1="$(git -C "$R" rev-parse HEAD)"
printf 'crypto-a\n' >>"$R/lock.txt"
mkdir -p "$R/supply-chain" && printf 'crypto-a\n' >"$R/supply-chain/closure.txt"
git -C "$R" add -A && gc "adds the directory"
expect "a policy directory the base lacks is removed from the copy" 0 env CI_PR_BASE="$BASE1" bash "$R/scripts/ci/supply-chain-base.sh"
output_lacks "  so it never counted" "closure ok"
output_has "  and says so" "supply-chain: the base commit has none; the copy has none"

echo "-- data stays the pull request's"
git -C "$R" checkout -q --detach "$BASE0"
echo "young-crate" >>"$R/lock.txt"
git -C "$R" add -A && gc "a lock change"
expect "the lockfile of the pull request is what the base's gate reads" 1 base_gate

echo "-- nothing the pull request adds runs in the base's gate"
# A gate that starts what the real one starts: Python with a helper beside it, the toolchain
# the tree names, the program the cargo configuration names.
git -C "$R" checkout -q --detach "$BASE0"
mkdir -p "$R/scripts/wrangler"
echo '{"lock": "base"}' >"$R/scripts/wrangler/package-lock.json"
cat >"$R/scripts/ci/toolchain.sh" <<'TC'
#!/usr/bin/env bash
cd "$(dirname "$0")/../.." || exit 2
echo "toolchain: $(cat rust-toolchain.toml)"
TC
echo 'channel = "base"' >"$R/rust-toolchain.toml"
cat >"$R/scripts/ci/supply-chain.sh" <<'GATE'
#!/usr/bin/env bash
cd "$(dirname "$0")/../.." || exit 2
echo "gate: scripts holds $(ls scripts | tr '\n' ' ')"
echo "gate: configuration $(cat .cargo/config.toml crates/x/.cargo/config.toml 2>/dev/null | tr '\n' ' ')"
echo "gate: toolchain $(cat rust-toolchain rust-toolchain.toml crates/x/rust-toolchain 2>/dev/null | tr '\n' ' ')"
echo "gate: npm lock $(cat scripts/wrangler/package-lock.json)"
GATE
git -C "$R" add -A && gc "a base with a toolchain and an npm lock" && BASE2="$(git -C "$R" rev-parse HEAD)"
base2_gate() { env CI_PR_BASE="$BASE2" bash "$R/scripts/ci/supply-chain-base.sh"; }
echo 'raise SystemExit("PLANTED")' >"$R/scripts/tomllib.py"
printf '[build]\nrustc-wrapper = "./PLANTED"\n' >"$R/.cargo/config.toml"
mkdir -p "$R/crates/x/.cargo"
printf '[build]\nrustc = "./PLANTED"\n' >"$R/crates/x/.cargo/config.toml"
printf '[toolchain]\npath = "PLANTED"\n' >"$R/rust-toolchain"
printf '[toolchain]\npath = "PLANTED"\n' >"$R/crates/x/rust-toolchain"
printf '[toolchain]\npath = "PLANTED"\n' >"$R/rust-toolchain.toml"
printf '#!/usr/bin/env bash\necho PLANTED\n' >"$R/scripts/ci/toolchain.sh"
git -C "$R" add -A && gc "programs in every place the gate would start one"
expect "the base's gate runs" 0 base2_gate
output_lacks "  with none of them in reach" "PLANTED"
output_lacks "  nor a module beside the scripts" "tomllib.py"
output_has "  on the base's toolchain" 'toolchain: channel = "base"'
output_has "  and says what it left out" ".cargo/config.toml is not the base commit's"

echo "-- a lockfile under scripts/ is the pull request's, whatever its attributes say"
git -C "$R" checkout -q --detach "$BASE2"
echo '{"lock": "changed"}' >"$R/scripts/wrangler/package-lock.json"
echo 'scripts/wrangler/package-lock.json export-ignore' >"$R/.gitattributes"
git -C "$R" add -A && gc "an npm lock that hides from git archive"
expect "the gate runs" 0 base2_gate
output_has "  on the changed lockfile" 'gate: npm lock {"lock": "changed"}'

echo "-- a cargo configuration that replaces crates.io is refused before it is left out"
for k in '[source.crates-io]' '[patch.crates-io]' 'paths = ["x"]' 'include = "y"'; do
    git -C "$R" checkout -q --detach "$BASE2"
    mkdir -p "$R/.cargo" && printf '%s\n' "$k" >"$R/.cargo/config.toml"
    git -C "$R" add -A && gc "cargo configuration: $k"
    expect "refused: $k" 1 base2_gate
    output_has "  and named" "crates.io replaced or overridden: .cargo/config.toml: sets"
done
git -C "$R" checkout -q --detach "$BASE2"
printf 'not toml =\n' >"$R/.cargo/config.toml"
git -C "$R" add -A && gc "a configuration that does not parse"
expect "one that does not parse is refused" 1 base2_gate
git -C "$R" checkout -q --detach "$BASE0"

echo "-- the base commit must be a commit"
expect "no base commit is a failure" 1 env CI_PR_BASE= bash "$R/scripts/ci/supply-chain-base.sh"
expect "a base that is not a commit id is a failure" 1 env CI_PR_BASE='abc; rm -rf /' bash "$R/scripts/ci/supply-chain-base.sh"
expect "an unknown base commit is a failure" 1 env CI_PR_BASE=0123456789abcdef0123456789abcdef01234567 bash "$R/scripts/ci/supply-chain-base.sh"
expect "no worktree is left behind" 0 test "$(git -C "$R" worktree list | wc -l)" -eq 1

echo "-- the policy list names what the real gate reads"
verdict() { if [[ "$2" == "$3" ]]; then PASSES=$((PASSES + 1)); echo "ok    $1"; else FAILS=$((FAILS + 1)); echo "FAIL  $1: got '$2', wanted '$3'"; fi; }
missing=""
for p in scripts deny.toml .cargo supply-chain rust-toolchain.toml; do
    grep -qx "    $p" "$SCRIPTS_DIR/ci/supply-chain-base.sh" || missing+=" $p"
    [[ -e "$REPO_DIR/$p" ]] || missing+=" (absent: $p)"
done
grep -qx "    rust-toolchain" "$SCRIPTS_DIR/ci/supply-chain-base.sh" || missing+=" rust-toolchain"
verdict "every file of the gate is on the policy list and exists" "$missing" ""

finish

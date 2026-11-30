#!/usr/bin/env bash
# The base commit's supply-chain gate, run on a pull request's lockfiles (the second outsider
# review's finding M7). The `supply-chain` job runs it after the tree's own gate, on
# pull_request events only (scripts/ci/README.md).
#
#   bash scripts/ci/supply-chain-base.sh
#
# Environment (set by the job through `env:`):
#   CI_PR_BASE  the pull request's base commit (github.event.pull_request.base.sha)
#
# The tree's own gate (scripts/ci/supply-chain.sh) runs the scripts and policy files of the
# pull request, so a pull request can exempt itself: add the young crate it bumps to
# scripts/cooldown-exemptions.txt, add an advisory to an ignore list, replace a pinned tool's
# hash, drop a crate from the crypto-closure list. This script makes a second copy of the
# checked-out tree in a separate directory and replaces, in that copy, every file of the gate
# and its policy (the list below) by its version at the base commit (a file the base does not
# have is removed from the copy). The base's gate then runs there on the pull request's lockfiles,
# manifests and sources as data, and the job fails if either run fails.
#
# So a change to the gate or its policy is judged by the old rules: it must land on its own
# first, in a pull request that changes no lockfile in a way the old rules refuse, and the
# next pull request is judged by the new rules. A pull request that changes this script or
# ci.yml is not protected by this: only a rule on who may change those files is (CODEOWNERS and
# branch protection, the owner's to set; SYNC.md section 7).
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$root" || exit 2

say() { echo "ci/supply-chain-base: $*"; }

# The gate and its policy: the scripts that run, the files they read as rules, and the
# pinned tools they install. Lockfiles, manifests, .cargo/config.toml and the sources are
# the pull request's data and stay as they are.
POLICY=(
    scripts/supply-chain.sh
    scripts/cooldown.sh
    scripts/cooldown.py
    scripts/cooldown-exemptions.txt
    scripts/crypto-closure.py
    scripts/npm-cooldown.py
    scripts/npm-cooldown-exemptions.txt
    scripts/dev-setup.sh
    scripts/ci/supply-chain.sh
    deny.toml
    .cargo/audit.toml
    supply-chain
)

base="${CI_PR_BASE:-}"
if [[ ! "$base" =~ ^[0-9a-f]{40}([0-9a-f]{24})?$ ]] || ! git rev-parse --verify --quiet "${base}^{commit}" >/dev/null; then
    say "FAILED: the pull request's base commit '${base}' is not a commit of this clone (the job checks out the full history)"
    exit 1
fi
base="$(git rev-parse "${base}^{commit}")"

work="$(mktemp -d "${TMPDIR:-/tmp}/supply-chain-base.XXXXXX")"
cleanup() {
    git -C "$root" worktree remove --force "$work/tree" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT

git worktree add --detach "$work/tree" HEAD >/dev/null 2>&1 || { say "FAILED: cannot make a copy of the tree"; exit 1; }
for p in "${POLICY[@]}"; do
    rm -rf "${work:?}/tree/$p"
    if [[ -n "$(git ls-tree --name-only "$base" -- "$p")" ]]; then
        git archive "$base" -- "$p" | tar -x -C "$work/tree" || { say "FAILED: cannot take $p from the base commit"; exit 1; }
    else
        say "$p: the base commit has none; the copy has none"
    fi
done
say "the base commit's gate (${base:0:12}) on this pull request's lockfiles, in a copy of the tree"

if [[ ! -f "$work/tree/scripts/ci/supply-chain.sh" ]]; then
    say "FAILED: the base commit has no scripts/ci/supply-chain.sh"
    exit 1
fi
(
    cd "$work/tree" || exit 2
    export CI_EVENT=pull_request CI_PR_BASE="$base"
    bash scripts/ci/supply-chain.sh
)
status=$?
if [[ $status -ne 0 ]]; then
    cat <<MSG
ci/supply-chain-base: FAILED (exit $status): the base commit's gate refuses this pull request.
ci/supply-chain-base: if this pull request changes the gate or its policy (the scripts, deny.toml,
ci/supply-chain-base: .cargo/audit.toml, scripts/*cooldown-exemptions.txt, supply-chain/), that change must land on
ci/supply-chain-base: its own first, in a pull request that needs no relaxation; this one is then judged by the new rules.
MSG
    exit 1
fi
say "the base commit's gate passed"

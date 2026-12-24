#!/usr/bin/env bash
# The base commit's supply-chain gate, run on a pull request's lockfiles (the second outsider
# review's finding M7). The `supply-chain-base` job runs it, on pull_request events only and
# in a job of its own: the tree's own gate runs the pull request's code, which could leave
# another cargo or another PATH behind for a later step (scripts/ci/README.md).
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
# checked-out tree in a separate directory and replaces, in that copy, everything the gate runs
# or takes as a rule (the list below) by its version at the base commit (a file the base does not
# have is removed from the copy). The base's gate then runs there on the pull request's lockfiles,
# manifests and sources as data, and the pull request fails if either gate does.
#
# "Everything it runs" is all of scripts/, not only the files the gate names: a file added there
# under a standard module's name was imported by the gate's Python. It is also what cargo and
# rustup start by themselves: a rust-toolchain file can name a compiler inside the tree, and a
# cargo configuration a program to run in the compiler's place. What such a configuration may not
# say (another source for crates.io's code) is checked here first, since the copy loses it.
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

# The gate and its policy: the scripts that run, the files they read as rules, the pinned
# tools they install, and the toolchain. Lockfiles, manifests and the sources are the pull
# request's data and stay as they are, those under scripts/ too (DATA).
POLICY=(
    scripts
    deny.toml
    .cargo
    supply-chain
    rust-toolchain
    rust-toolchain.toml
)
DATA='(^|/)(package\.json|package-lock\.json|npm-shrinkwrap\.json|yarn\.lock|pnpm-lock\.yaml|Cargo\.toml|Cargo\.lock)$'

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

# The cargo configurations and toolchain files anywhere in the pull request's tree, in any case
# (a macOS or Windows file system reads them so): read as data, then gone from the copy unless
# they are the base's to the byte.
odd=()
while IFS= read -r -d '' f; do odd+=("$f"); done < <(
    git ls-tree -r -z --name-only HEAD | grep -ziE '(^|/)(\.cargo/config(\.toml)?|rust-toolchain(\.toml)?)$'
)
bad="$(cd "$work/tree" && python3 -I -c '
import sys, tomllib
for p in sys.argv[1:]:
    if "config" not in p.rsplit("/", 1)[-1].lower():
        continue
    try:
        with open(p, "rb") as f:
            config = tomllib.load(f)
    except Exception as e:
        print(f"{p}: cannot read: {e}")
        continue
    for k in ("source", "patch", "paths", "include"):
        if k in config:
            print(f"{p}: sets {k}")
' ${odd[@]+"${odd[@]}"})" || { say "FAILED: cannot check the cargo configurations (python3 3.11 or later is needed)"; exit 1; }
if [[ -n "$bad" ]]; then
    sed 's/^/ci\/supply-chain-base: crates.io replaced or overridden: /' <<<"$bad"
    say "FAILED: only crates.io code may be built"
    exit 1
fi
for f in ${odd[@]+"${odd[@]}"}; do
    if [[ "$(git rev-parse --verify --quiet "$base:$f")" != "$(git rev-parse --verify --quiet "HEAD:$f")" ]]; then
        rm -rf "${work:?}/tree/$f"
        say "$f is not the base commit's: not in the copy"
    fi
done
for p in "${POLICY[@]}"; do
    rm -rf "${work:?}/tree/$p"
    if [[ -n "$(git ls-tree --name-only "$base" -- "$p")" ]]; then
        git archive "$base" -- "$p" | tar -x -C "$work/tree" || { say "FAILED: cannot take $p from the base commit"; exit 1; }
    else
        say "$p: the base commit has none; the copy has none"
    fi
done
# The pull request's own lockfiles and manifests under scripts/ (scripts/wrangler/). Written by
# git from its objects, not by `git archive`, which an export-ignore attribute of the pull
# request would make leave one out, and the base's file would stand in for it.
while IFS= read -r -d '' f; do
    rm -rf "${work:?}/tree/$f"
    git -C "$work/tree" checkout -q HEAD -- "$f" || { say "FAILED: cannot copy $f"; exit 1; }
done < <(git ls-tree -r -z --name-only HEAD -- scripts | grep -zE "$DATA")
say "the base commit's gate (${base:0:12}) on this pull request's lockfiles, in a copy of the tree"

if [[ ! -f "$work/tree/scripts/ci/supply-chain.sh" ]]; then
    say "FAILED: the base commit has no scripts/ci/supply-chain.sh"
    exit 1
fi
if [[ -f "$work/tree/scripts/ci/toolchain.sh" ]]; then
    bash "$work/tree/scripts/ci/toolchain.sh" || { say "FAILED: the base commit's toolchain did not install"; exit 1; }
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
ci/supply-chain-base: if this pull request changes the gate or its policy (scripts/, deny.toml, .cargo/,
ci/supply-chain-base: rust-toolchain.toml, supply-chain/), that change must land on
ci/supply-chain-base: its own first, in a pull request that needs no relaxation; this one is then judged by the new rules.
MSG
    exit 1
fi
say "the base commit's gate passed"

#!/usr/bin/env bash
# The release key's checks and the two kinds of build of release.yml (SYNC.md
# §8 and §5; stage `hardening`, task 7).
#
#   bash scripts/release/release-mode.sh fingerprint [<allowed_signers file>]
#       the release key's fingerprint, `SHA256:` and 43 base64 characters, as
#       `ssh-keygen -l` prints it, of the one key in the file (default
#       scripts/release/allowed_signers). It fails when the file holds no key
#       (the owner commits it at the cutover), more than one, or a key that is
#       not ed25519 (`ssh-ed25519` or `sk-ssh-ed25519@openssh.com`) limited to
#       `namespaces="git"`.
#   bash scripts/release/release-mode.sh verify-tag <tag> <branch ref>
#       the tag must be an annotated `v*` tag signed by that key, the key as
#       the branch's tip holds it (`git show <branch ref>:scripts/release/
#       allowed_signers`: a key removed there is no longer trusted); the tag's
#       commit must be HEAD (the checked-out tree is what gets built) and on
#       <branch ref>. Prints `tag=`, `commit=` and `release_fp=` lines.
#   bash scripts/release/release-mode.sh mode
#       for the workflow's first job, from EVENT_NAME (github.event_name),
#       GIT_REF (github.ref) and BRANCH_REF (default
#       refs/remotes/origin/day-planner): a pushed tag runs verify-tag and
#       prints `kind=release` with its lines; anything else prints
#       `kind=rehearsal`, an empty `release_fp=` and `commit=` HEAD.
#   bash scripts/release/release-mode.sh names <kind> [<release fp>]
#       the environment of a build job (lines for $GITHUB_ENV): the app's name,
#       bundle identifier and zip name, and either TASKDECK_USER_DIR_NAME (a
#       rehearsal: `TaskDeck Rehearsal`, decision R2) or TASKDECK_RELEASE_FP
#       (a release: the default data folder, and the fingerprint on the
#       recovery sheet; crates/taskdeck-device/src/release_key.rs).
#
# Status goes to standard error; standard output carries only the lines named.
# Exit 0 on success, 1 when a check fails, 2 on a usage error. Needs git and
# ssh-keygen (OpenSSH 8.2 or later; the runners and macOS have them).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SIGNERS_PATH="scripts/release/allowed_signers"

say() { echo "release-mode: $*" >&2; }
stop() { echo "release-mode: STOP: $*" >&2; exit 1; }
usage() { sed -n '4,30p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' >&2; exit 2; }

SIGNERS_TMP=""
trap 'rm -f "$SIGNERS_TMP"' EXIT

FP_RE='^SHA256:[A-Za-z0-9+/]{43}$'

# fingerprint <file> [<name in messages>]: the one key's fingerprint, on standard output.
fingerprint() {
    local file="$1" shown="${2:-$1}" entries line principal opts type blob tmp out fp
    [[ -f "$file" ]] || stop "$shown does not exist"
    # Comment and blank lines aside, exactly one entry.
    entries="$(grep -Ev '^[[:space:]]*(#|$)' "$file" || true)"
    [[ -n "$entries" ]] || stop "$shown holds no release key yet: the owner commits the public key first (docs/sync/runbooks/cutover.md, part B)"
    [[ "$(wc -l <<<"$entries")" -eq 1 ]] || stop "$shown holds more than one key; it must hold exactly one"
    line="$entries"
    # <principal> namespaces="git" <type> <base64> [comment]
    read -r principal opts type blob _ <<<"$line"
    [[ "$principal" =~ ^[A-Za-z0-9._@-]{1,64}$ ]] || stop "$shown: the principal '$principal' is not a plain name"
    [[ "$opts" == 'namespaces="git"' ]] || stop "$shown: the key must be limited to namespaces=\"git\" (found '$opts')"
    case "$type" in
        ssh-ed25519 | sk-ssh-ed25519@openssh.com) ;;
        *) stop "$shown: the key type '$type' is not ed25519" ;;
    esac
    [[ "$blob" =~ ^[A-Za-z0-9+/]+={0,2}$ ]] || stop "$shown: the key is not base64"
    tmp="$(mktemp)"
    printf '%s %s\n' "$type" "$blob" >"$tmp"
    if ! out="$(ssh-keygen -l -E sha256 -f "$tmp" 2>&1)"; then
        rm -f "$tmp"
        stop "$shown: ssh-keygen cannot read the key: $out"
    fi
    rm -f "$tmp"
    fp="$(awk '{print $2}' <<<"$out")"
    [[ "$fp" =~ $FP_RE ]] || stop "$shown: unexpected fingerprint '$fp'"
    printf '%s\n' "$fp"
}

verify_tag() {
    local tag="$1" branch="$2" signers fp kind out commit head
    [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] \
        || stop "the tag '$tag' is not a release tag (v<major>.<minor>.<patch>, optionally -<suffix>)"
    git rev-parse --verify --quiet "$branch^{commit}" >/dev/null || stop "no branch $branch to check the tag against"
    signers="$(mktemp)"
    SIGNERS_TMP="$signers"
    git show "$branch:$SIGNERS_PATH" >"$signers" 2>/dev/null \
        || stop "$branch has no $SIGNERS_PATH: the owner commits the release key's public key first (docs/sync/runbooks/cutover.md, part B)"
    fp="$(fingerprint "$signers" "$SIGNERS_PATH on $branch")"
    kind="$(git cat-file -t "refs/tags/$tag" 2>/dev/null || true)"
    [[ "$kind" == tag ]] || stop "refs/tags/$tag is not an annotated tag (git cat-file -t: '${kind:-none}'); sign it with git tag -s"
    # The signature must be an SSH one by the committed key: git picks the
    # verifier from the signature, and only ssh-keygen is given a trust file.
    if ! out="$(git -c gpg.ssh.allowedSignersFile="$signers" -c gpg.ssh.program=ssh-keygen \
        -c gpg.program=/nonexistent-gpg -c gpg.x509.program=/nonexistent-gpgsm \
        verify-tag "refs/tags/$tag" 2>&1)"; then
        printf '%s\n' "$out" | sed 's/^/  /' >&2
        stop "the tag $tag is not signed by the release key $fp"
    fi
    printf '%s\n' "$out" | sed 's/^/  /' >&2
    grep -qF 'Good "git" signature' <<<"$out" && grep -qF "$fp" <<<"$out" \
        || stop "git verify-tag passed without naming the release key $fp"
    commit="$(git rev-parse --verify "refs/tags/$tag^{commit}")"
    head="$(git rev-parse --verify HEAD)"
    [[ "$commit" == "$head" ]] || stop "the tag's commit $commit is not the checked-out $head"
    git merge-base --is-ancestor "$commit" "$branch" || stop "the tag's commit $commit is not on $branch"
    say "the tag $tag is signed by the release key $fp; its commit $commit is on $branch"
    printf 'tag=%s\ncommit=%s\nrelease_fp=%s\n' "$tag" "$commit" "$fp"
}

cmd_mode() {
    local event="${EVENT_NAME:-}" ref="${GIT_REF:-}" branch="${BRANCH_REF:-refs/remotes/origin/day-planner}" lines
    [[ -n "$event" && -n "$ref" ]] || stop "mode needs EVENT_NAME and GIT_REF"
    if [[ "$ref" == refs/tags/* ]]; then
        [[ "$event" == push ]] || stop "a tag builds only when it is pushed (event '$event')"
        lines="$(verify_tag "${ref#refs/tags/}" "$branch")"
        printf 'kind=release\n%s\n' "$lines"
        return
    fi
    say "not a tag ($event, $ref): the rehearsal's build, nothing published"
    printf 'kind=rehearsal\ntag=\ncommit=%s\nrelease_fp=\n' "$(git rev-parse --verify HEAD)"
}

cmd_names() {
    local kind="${1:-}" fp="${2:-}"
    case "$kind" in
        rehearsal)
            [[ -z "$fp" ]] || stop "a rehearsal's build carries no release key"
            printf '%s\n' "APP_NAME=TaskDeck Rehearsal" "APP_ID=app.taskdeck.desktop.rehearsal" \
                "MAC_ZIP=TaskDeck-Rehearsal-macos.zip" "TASKDECK_USER_DIR_NAME=TaskDeck Rehearsal" ;;
        release)
            [[ "$fp" =~ $FP_RE ]] || stop "a release needs the release key's fingerprint (got '$fp')"
            printf '%s\n' "APP_NAME=TaskDeck" "APP_ID=app.taskdeck.desktop" \
                "MAC_ZIP=TaskDeck-macos.zip" "TASKDECK_RELEASE_FP=$fp" ;;
        *) stop "the kind must be rehearsal or release (got '$kind')" ;;
    esac
}

case "${1:-}" in
    fingerprint) [[ $# -le 2 ]] || usage; fingerprint "${2:-$here/allowed_signers}" ;;
    verify-tag) [[ $# -eq 3 ]] || usage; verify_tag "$2" "$3" ;;
    mode) [[ $# -eq 1 ]] || usage; cmd_mode ;;
    names) [[ $# -ge 2 && $# -le 3 ]] || usage; cmd_names "$2" "${3:-}" ;;
    *) usage ;;
esac

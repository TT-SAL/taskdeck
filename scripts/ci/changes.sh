#!/usr/bin/env bash
# Decides which areas of the repository a CI run must test (the `changes` job
# of .github/workflows/ci.yml; SYNC_PLAN.md §3.2 and §6.1; scripts/ci/README.md).
#
#   bash scripts/ci/changes.sh                       CI mode: the changed paths come from git
#   bash scripts/ci/changes.sh --paths-from <file>   test mode: one changed path per line
#   bash scripts/ci/changes.sh --paths-from -        test mode: the paths on standard input
#
# Inputs are environment variables, never shell text built from event data:
#   CI_EVENT         push, pull_request, schedule or workflow_dispatch (github.event_name)
#   CI_BEFORE        push only: the commit before the push (github.event.before)
#   CI_AFTER         push only: the commit after the push (github.sha); default HEAD
#   CI_HEAD_MESSAGE  push only: the head commit's message (may be empty)
#   CI_PR_TITLE      pull_request only: the pull request's title (may be empty)
#
# Outputs, one key=value per line on standard output, and appended to
# $GITHUB_OUTPUT when that is set:
#   root supply foundation core seal engine device recovery relay android
#                    true or false: does that area need CI
#   wide             true on schedule and workflow_dispatch (the nightly run, and
#                    one asked for); on a pull_request that changes a release
#                    path (is_release_path), or whose title contains "[ci full]",
#                    or whose changes cannot be worked out; and on a push whose
#                    head commit message contains "[ci full]". Otherwise Linux
#                    only: the owner's decision of v2.0.1, Windows, macOS and the
#                    emulator nightly and on release paths
#   oses             the JSON array the per-stage matrices run on
# A human-readable account of the decision goes to standard error.
#
# Changed paths in CI mode:
#   pull_request  git diff HEAD^1 HEAD: the default checkout is the merge
#                 commit, whose first parent is the base. If HEAD does not have
#                 two parents, "everything".
#   push          git diff <before> <after>. If <before> is all zeros, is not a
#                 commit id in the clone, or the diff fails for any reason,
#                 "everything".
#   other events  "everything".
# A head commit message containing "[ci full]", in any case, means "everything" too.
# "Everything" sets every area true. So does a changed path that no rule below
# knows, or that holds a control character such as a newline (fail safe).
# In test mode git is not used at all.
set -euo pipefail

AREAS=(root supply foundation core seal engine device recovery relay android)
ALL_OSES='["ubuntu-latest","windows-latest","macos-latest"]'
LINUX_OS='["ubuntu-latest"]'

declare -A ON=()
for a in "${AREAS[@]}"; do ON[$a]=false; done
EVERYTHING=""   # the reason, once "everything" has been decided
HIT=0           # did the path being classified match an area rule
RELEASE=0       # does a changed path need every system (is_release_path)

# The runner reads workflow commands ("::add-mask::...") from any line of a
# step's output, and a changed path can hold a newline: never print a control
# character.
say() { local m="$*"; echo "changes: ${m//[[:cntrl:]]/?}" >&2; }

everything() {
    if [[ -z "$EVERYTHING" ]]; then
        EVERYTHING="$1"
        say "everything: $1"
    fi
}

mark() { ON[$1]=true; HIT=1; }

# Paths that set every area true, because every job reads them. Under .cargo/,
# only audit.toml is the supply area's alone: any other file there (a
# .cargo/config.toml) changes every build. scripts/dev-setup.sh installs the
# tools of the supply-chain job and of every stage's ci.sh hook (stage.sh), and
# scripts/wrangler/ is its data (the pinned wrangler and its lockfile).
# A file directly under crates/ (crates/clippy.toml) is read by tools from
# every crate below it, whatever the crate's area.
is_shared() {
    case "$1" in
        .cargo/audit.toml | crates/*/*) return 1 ;;
        crates/*) return 0 ;;
        Cargo.lock | Cargo.toml | rust-toolchain.toml | .github/workflows/* | scripts/ci/* | .cargo/* \
            | scripts/dev-setup.sh | scripts/wrangler/*) return 0 ;;
    esac
    return 1
}

# Paths whose change runs a pull request on every system (wide): what every
# system's build reads (the manifests and lockfiles, the toolchain, cargo's
# configuration, the build script and the Windows resources), the CI's and the
# release's own scripts and workflows, the Mac bundle's script, and the phone's
# build files. Anything else runs on Linux; Windows, macOS and the emulator run
# nightly (the owner's decision of v2.0.1). Matched in any case, as the areas are.
is_release_path() {
    shopt -s nocasematch
    case "$1" in
        Cargo.toml | Cargo.lock | */Cargo.toml | */Cargo.lock | rust-toolchain.toml | .cargo/* \
            | build.rs | resources.rc | icon.ico | icon.png \
            | .github/workflows/* | scripts/ci/* | scripts/release/* | scripts/mac-bundle.sh \
            | android/build.gradle.kts | android/app/build.gradle.kts | android/settings.gradle.kts \
            | android/gradle.properties | android/gradle/*)
            shopt -u nocasematch; return 0 ;;
    esac
    shopt -u nocasematch
    return 1
}

# Paths that need no CI at all, when no area rule matched them first. Matched
# case-sensitively, unlike the area rules.
is_no_ci() {
    shopt -u nocasematch
    case "$1" in
        docs/sync/status/* | docs/sync/research/* | docs/sync/runbooks/*) return 0 ;;
        LICENSE | .gitignore) return 0 ;;
        */*) return 1 ;;          # below: files at the repository root only
        *.md | *.png) return 0 ;;
    esac
    return 1
}

# classify <path>: marks the areas the path belongs to.
classify() {
    local p="$1"
    if [[ "$p" == *[[:cntrl:]]* ]]; then
        everything "a path holds a control character: $p"
        return
    fi
    # The area rules ignore case: on Windows and macOS file systems a case
    # variant (ICON.png) is the same file as the path a rule names (icon.png).
    shopt -s nocasematch
    if is_shared "$p"; then
        shopt -u nocasematch
        everything "shared file $p"
        return
    fi
    HIT=0
    # root: what the root package compiles, embeds (include_bytes!, include_str!,
    # egui::include_image!, resources.rc) or reads in its tests.
    # Also the release-panic check and its probe: the desktop job runs that
    # check on every OS. And tests/desktop/, the root package's own test
    # targets (`[[test]] path`, the headless flows).
    case "$p" in
        src/* | tests/desktop/* | build.rs | resources.rc | icon.ico | icon.png | noback.png | 1920px-Blue_Marble_2002.png \
            | fonts/* | images/* | weather_svgs_2/* \
            | scripts/check-release-panic.sh | crates/panic-probe/*) mark root ;;
    esac
    case "$p" in
        Cargo.lock | Cargo.toml | */Cargo.toml | */Cargo.lock | deny.toml | .cargo/audit.toml \
            | scripts/supply-chain.sh | scripts/cooldown* | scripts/crypto-closure.py \
            | scripts/npm-cooldown* | supply-chain/*) mark supply ;;
    esac
    case "$p" in
        # build.rs too: the foundation job's check-build-date.sh checks it.
        # SYNC.md and SYNC_PLAN.md too: the foundation job's spec lint checks
        # the requirement map against their sections, stages and §2 rows.
        docs/sync/spec/* | fixtures/* | scripts/* | crates/* | build.rs | SYNC.md | SYNC_PLAN.md) mark foundation ;;
    esac
    case "$p" in crates/taskdeck-core/* | fixtures/*) mark core ;; esac
    case "$p" in crates/taskdeck-seal/* | docs/sync/vectors/*) mark seal ;; esac
    case "$p" in crates/taskdeck-sync/*) mark engine ;; esac
    # What the engine's tests read from elsewhere: the relay's published cases
    # (tests/relay_conformance.rs runs the model relay against them) and the
    # relay's error catalogue (a test compares the engine's table of codes with
    # relay.md §19). Every area a change under crates/taskdeck-sync marks.
    case "$p" in relay/test/vectors/* | docs/sync/spec/relay.md) mark foundation; mark engine; mark recovery ;; esac
    # relay too: the relay's suite takes seal's published vectors.
    case "$p" in relay/* | docs/sync/vectors/*) mark relay ;; esac
    case "$p" in crates/taskdeck-device/* | tests/e2e/*) mark device ;; esac
    # The device crate's test target `e2e` has its source under tests/e2e
    # (crates/taskdeck-device/Cargo.toml, `[[test]] path`): every area a change
    # under crates/taskdeck-device marks (scripts/ci/reads.sh).
    case "$p" in tests/e2e/*) mark foundation; mark recovery ;; esac
    # The device too, and the engine it links: the recovery tool's online steps
    # link the device runtime (device.md §15.8).
    case "$p" in
        crates/taskdeck-backup/* | crates/taskdeck-recover/* | crates/taskdeck-device/* | crates/taskdeck-sync/*) mark recovery ;;
    esac
    # The android job's hook runs scripts/check-android-targets.sh.
    case "$p" in android/* | crates/taskdeck-android/* | scripts/check-android-targets.sh) mark android ;; esac
    shopt -u nocasematch

    if [[ $HIT -eq 0 ]]; then
        if is_no_ci "$p"; then
            say "no CI needed: $p"
        else
            everything "no rule knows $p"
        fi
    fi
}

PATHS=()

paths_from_git() {
    local event="${CI_EVENT:-}" before after list
    # -z output in a file: NUL-separated (bash drops NULs from $(...)), so no
    # path is quoted, split or joined.
    list="$(mktemp)"
    # shellcheck disable=SC2064
    trap "rm -f '$list'" EXIT
    case "$event" in
        pull_request)
            if ! git rev-parse --verify --quiet 'HEAD^2^{commit}' >/dev/null; then
                everything "HEAD is not a merge commit with two parents"
                return
            fi
            if ! git -c core.quotepath=off diff --no-renames --name-only -z 'HEAD^1' HEAD >"$list"; then
                everything "git diff HEAD^1 HEAD failed"
                return
            fi
            ;;
        push)
            before="${CI_BEFORE:-}"
            after="${CI_AFTER:-HEAD}"
            if [[ -z "$before" || "$before" =~ ^0+$ ]]; then
                everything "the push has no previous commit (before is ${before:-empty})"
                return
            fi
            # Commit ids only: nothing that git could read as an option or a ref.
            if [[ ! "$before" =~ ^[0-9a-f]{40}([0-9a-f]{24})?$ ]] \
                || ! git rev-parse --verify --quiet "${before}^{commit}" >/dev/null; then
                everything "the previous commit $before is not in the clone"
                return
            fi
            if [[ "$after" != HEAD && ! "$after" =~ ^[0-9a-f]{40}([0-9a-f]{24})?$ ]] \
                || ! git rev-parse --verify --quiet "${after}^{commit}" >/dev/null; then
                everything "the pushed commit $after is not in the clone"
                return
            fi
            if ! git -c core.quotepath=off diff --no-renames --name-only -z "$before" "$after" >"$list"; then
                everything "git diff $before $after failed"
                return
            fi
            ;;
        *)
            everything "event '${event}' is neither push nor pull_request"
            return
            ;;
    esac
    local p
    while IFS= read -r -d '' p; do
        if [[ -n "$p" ]]; then PATHS+=("$p"); fi
    done <"$list"
}

paths_from_file() {
    local src="$1" p
    if [[ "$src" == - ]]; then
        src=/dev/stdin
    elif [[ ! -r "$src" ]]; then
        echo "changes: error: cannot read $src" >&2
        exit 2
    fi
    while IFS= read -r p || [[ -n "$p" ]]; do
        p="${p%$'\r'}"
        if [[ -n "$p" ]]; then PATHS+=("$p"); fi
    done <"$src"
}

main() {
    local paths_from=""
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --paths-from)
                [[ $# -ge 2 ]] || { echo "changes: error: --paths-from needs a file or -" >&2; exit 2; }
                paths_from="$2"
                shift
                ;;
            -h | --help) sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
            *) echo "changes: error: unknown argument $1" >&2; exit 2 ;;
        esac
        shift
    done

    local wide=false
    case "${CI_EVENT:-}" in
        schedule | workflow_dispatch) wide=true ;;
    esac
    # In any case, as GitHub's contains() matched it before: [CI full] too.
    local msg="${CI_HEAD_MESSAGE:-}"
    if [[ "${msg,,}" == *"[ci full]"* ]]; then
        wide=true
        everything "the head commit message asks for [ci full]"
    fi
    local title="${CI_PR_TITLE:-}"
    if [[ "${CI_EVENT:-}" == pull_request && "${title,,}" == *"[ci full]"* ]]; then
        wide=true
        say "the pull request's title asks for [ci full]: every system"
    fi

    if [[ -z "$EVERYTHING" ]]; then
        if [[ -n "$paths_from" ]]; then
            paths_from_file "$paths_from"
        else
            paths_from_git
        fi
    fi

    if [[ "${CI_EVENT:-}" == pull_request ]]; then
        local r
        for r in "${PATHS[@]}"; do
            if is_release_path "$r"; then RELEASE=1; break; fi
        done
        # A release path, or changes that could not be worked out: every system.
        if [[ $RELEASE == 1 || ( -n "$EVERYTHING" && ${#PATHS[@]} -eq 0 ) ]]; then
            wide=true
            say "a release path changed, or the changes are not known: every system"
        fi
    fi

    if [[ -z "$EVERYTHING" ]]; then
        say "${#PATHS[@]} changed path(s) (event ${CI_EVENT:-unset})"
        local p
        for p in "${PATHS[@]}"; do
            classify "$p"
            if [[ -n "$EVERYTHING" ]]; then break; fi
        done
    fi

    local a
    if [[ -n "$EVERYTHING" ]]; then
        for a in "${AREAS[@]}"; do ON[$a]=true; done
    else
        # What builds on what (SYNC_PLAN.md §4), in this order: recovery reads
        # core's board and seal's files; the device runtime links core, seal,
        # the engine and the backup crate, and its end-to-end tests run against
        # the relay; the phone and the desktop app (the root package) link the
        # device runtime.
        if [[ ${ON[core]} == true || ${ON[seal]} == true ]]; then ON[recovery]=true; fi
        local d
        for d in core seal engine relay recovery; do
            if [[ ${ON[$d]} == true ]]; then ON[device]=true; fi
        done
        if [[ ${ON[device]} == true ]]; then ON[android]=true; ON[root]=true; fi
    fi

    local oses="$LINUX_OS"
    if [[ "$wide" == true ]]; then oses="$ALL_OSES"; fi

    local out=""
    for a in "${AREAS[@]}"; do out+="$a=${ON[$a]}"$'\n'; done
    out+="wide=$wide"$'\n'
    out+="oses=$oses"$'\n'
    printf '%s' "$out"
    if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
        printf '%s' "$out" >>"$GITHUB_OUTPUT"
    fi
    local on_list=""
    for a in "${AREAS[@]}"; do if [[ ${ON[$a]} == true ]]; then on_list+=" $a"; fi; done
    say "areas that need CI:${on_list:- none}; wide=$wide"
}

main "$@"

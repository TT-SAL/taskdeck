#!/usr/bin/env bash
# Deploys the relay to the owner's own Cloudflare account. For the owner, on the
# owner's machine: cloud sessions, agents and CI run only --dry-run, which uploads nothing and
# needs no account; CI's release workflow keeps that bundle (SYNC_PLAN.md §3.4).
# The runbook that goes with it is stage `release`'s (docs/sync/runbooks/).
#
#   bash relay/deploy.sh --name <worker name> --origin https://<worker host>      deploy
#   bash relay/deploy.sh --name <worker name> --open                              set a new create secret
#   bash relay/deploy.sh --name <worker name> --close                             delete the create secret
#   bash relay/deploy.sh --dry-run [--outdir <dir>]                               build the bundle, upload nothing
#
# --dry-run keeps the bundle in <dir> with --outdir (relative to where you are; the release
# workflow's relay artifact); without it, in a temporary folder, listed and deleted.
#
# - <worker name> is a random name of your own (SYNC.md §6.1); it is not written into the repository.
# - TOKEN_KEY is drawn once, on the first deploy of a name, and never again: a new key is a new
#   relay (docs/sync/spec/relay.md §5.3). It is never shown. A list of secrets that cannot be read
#   stops the script with the reason and changes no secret (it is never read as "no TOKEN_KEY").
# - The create secret is shown once, for the device that creates or seeds the board. Run --close
#   as soon as the board exists.
# Needs: wrangler (the version of relay/package.json), logged in to your account, and openssl.
set -euo pipefail
caller="$PWD"
cd "$(dirname "${BASH_SOURCE[0]}")"

name="" origin="" mode="deploy" outdir=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --name) name="${2:-}"; shift 2 ;;
        --origin) origin="${2:-}"; shift 2 ;;
        --open|--close) mode="${1#--}"; shift ;;
        --dry-run) mode="dry-run"; shift ;;
        --outdir) outdir="${2:-}"; [[ -n "$outdir" ]] || { echo "deploy.sh: --outdir <dir> needs a folder" >&2; exit 2; }; shift 2 ;;
        *) echo "deploy.sh: unknown argument $1" >&2; exit 2 ;;
    esac
done
wrangler="${WRANGLER:-wrangler}"
command -v "$wrangler" >/dev/null || { echo "deploy.sh: wrangler is not on PATH (set WRANGLER)" >&2; exit 2; }

[[ -z "$outdir" || "$mode" == dry-run ]] || { echo "deploy.sh: --outdir is for --dry-run only" >&2; exit 2; }
if [[ "$mode" == dry-run ]]; then
    if [[ -n "$outdir" ]]; then
        [[ "$outdir" == /* ]] || outdir="$caller/$outdir"
        "$wrangler" deploy --dry-run --outdir "$outdir" --name taskdeck-relay-dry-run
        ls -l "$outdir"
        exit 0
    fi
    out="$(mktemp -d)"
    "$wrangler" deploy --dry-run --outdir "$out" --name taskdeck-relay-dry-run
    ls -l "$out"
    rm -rf "$out"
    exit 0
fi

[[ "$name" =~ ^[a-z0-9][a-z0-9-]{2,62}$ ]] || { echo "deploy.sh: --name <worker name> is needed (lowercase letters, digits, hyphens)" >&2; exit 2; }
if [[ "${CI:-}" == true || "${CLAUDE_CODE_REMOTE:-}" == true ]]; then
    echo "deploy.sh: this is CI or a cloud session; the relay is deployed by its owner only" >&2
    exit 2
fi
command -v openssl >/dev/null || { echo "deploy.sh: openssl is needed" >&2; exit 2; }
command -v node >/dev/null || { echo "deploy.sh: node is needed (wrangler runs on it)" >&2; exit 2; }
# `wrangler secret list` fails closed: a list that could not be read is not "no secret". A redeploy
# that took it for "no TOKEN_KEY" would write a new one and cut off every device (relay.md §5.3).
# list_secrets prints the names, one JSON string a line; on any failure it says why on stderr, changes
# nothing and returns 1. The answer must be one JSON array of objects that each have a string `name`
# (wrangler's stdout as a whole, parsed by node, which wrangler needs anyway): a line that looks like a
# list, a warning or a page is not one.
list_secrets() {
    local out err status=0 names
    err="$(mktemp)"
    out="$("$wrangler" secret list --name "$name" 2>"$err")" || status=$?
    if [[ "$status" -eq 0 ]]; then
        names="$(printf '%s' "$out" | node -e '
            let v;
            try { v = JSON.parse(require("fs").readFileSync(0, "utf8")); } catch { process.exit(1); }
            if (!Array.isArray(v) || !v.every((x) => x !== null && typeof x === "object" && !Array.isArray(x) && typeof x.name === "string")) process.exit(1);
            for (const x of v) console.log(JSON.stringify(x.name));
        ')" || status=$?
        [[ "$status" -eq 0 ]] || status=65
    fi
    if [[ "$status" -ne 0 ]]; then
        {
            echo "deploy.sh: could not read the list of secrets of $name (wrangler secret list, status $status)."
            echo "deploy.sh: nothing was changed and no secret was written. Fix the cause and run it again. Wrangler said:"
            { printf '%s\n' "$out"; cat "$err"; } | tail -n 15 | sed 's/^/    /'
        } >&2
        rm -f "$err"
        return 1
    fi
    rm -f "$err"
    printf '%s\n' "$names"
}
has_secret() { grep -qxF "\"$1\"" <<<"$secrets"; }
new_create_secret() {
    local secret
    secret="$(openssl rand -hex 32)"
    printf '%s' "$secret" | "$wrangler" secret put CREATE_SECRET --name "$name" >/dev/null
    echo "The create secret, shown once. Give it to the device that creates or seeds the board,"
    echo "then run: bash relay/deploy.sh --name $name --close"
    echo "  $secret"
}

case "$mode" in
    close)
        secrets="$(list_secrets)" || exit 1
        if ! has_secret CREATE_SECRET; then
            echo "$name has no create secret: nothing to delete, no board can be created or seeded on it."
            exit 0
        fi
        "$wrangler" secret delete CREATE_SECRET --name "$name"
        # wrangler asks "Are you sure ...?" and, answered no, deletes nothing and still exits 0:
        # the line below is printed only when the list, read again, no longer holds the secret.
        secrets="$(list_secrets)" || { echo "deploy.sh: could not check that CREATE_SECRET is gone; run the same command again." >&2; exit 1; }
        if has_secret CREATE_SECRET; then
            echo "deploy.sh: CREATE_SECRET is still set on $name: it was not deleted (did you answer n?). Run the same command again and answer y." >&2
            exit 1
        fi
        echo "The create secret is deleted: no board can be created or seeded on $name."
        ;;
    open)
        secrets="$(list_secrets)" || exit 1
        has_secret TOKEN_KEY || { echo "deploy.sh: $name has no TOKEN_KEY: deploy it first" >&2; exit 1; }
        new_create_secret
        ;;
    deploy)
        [[ "$origin" =~ ^https://[a-z0-9.-]+(:[0-9]+)?$ ]] || { echo "deploy.sh: --origin https://<worker host> is needed (lowercase, no path)" >&2; exit 2; }
        "$wrangler" deploy --name "$name" --var "RELAY_ORIGIN:$origin"
        # The code is deployed (it is the same code again on a redeploy); no secret is touched unless the list was read.
        secrets="$(list_secrets)" || { echo "deploy.sh: the code is deployed, TOKEN_KEY was not touched." >&2; exit 1; }
        if has_secret TOKEN_KEY; then
            echo "TOKEN_KEY is already set on $name and stays as it is."
        else
            openssl rand -hex 32 | tr -d '\n' | "$wrangler" secret put TOKEN_KEY --name "$name" >/dev/null
            echo "TOKEN_KEY is set on $name. It is not shown and must never be replaced."
            new_create_secret
        fi
        echo "Deployed. The relay origin is $origin"
        ;;
esac

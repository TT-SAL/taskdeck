#!/usr/bin/env bash
# The artifacts the owner downloads (named taskdeck-*, in ci.yml and release.yml) are not
# uploaded by a pull request from a fork (low 34 of the second outsider review): every such
# upload step carries the condition on the pull request's head repository. The intermediate
# build-* artifacts are not the owner's and are not held to it.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

check() { # <workflow file> <expected count of owner-facing uploads at least>
    python3 -I - "$REPO_DIR/.github/workflows/$1" "$2" <<'PYEOF'
import re, sys
path, least = sys.argv[1], int(sys.argv[2])
steps = re.split(r"(?m)^(?=      - )", open(path).read())
owner, bad = 0, []
for s in steps:
    m = re.search(r"uses: actions/upload-artifact@[^\n]*\n(?:[^\n]*\n)*?\s+with:\n\s+name: (taskdeck-[a-z-]+)\n", s)
    if not m:
        continue
    owner += 1
    if "github.event.pull_request.head.repo.full_name == github.repository" not in s or "github.event_name != 'pull_request'" not in s:
        bad.append(m.group(1))
if bad or owner < least:
    print("owner-facing uploads: %d (at least %d wanted); without the fork condition: %s" % (owner, least, ", ".join(bad) or "none"))
    sys.exit(1)
print("%d owner-facing uploads, each with the fork condition" % owner)
PYEOF
}
expect "release.yml: every taskdeck-* upload skips fork pull requests" 0 check release.yml 7
expect "ci.yml: every taskdeck-* upload skips fork pull requests" 0 check ci.yml 2

# The check itself: a workflow without the condition fails it.
mkdir -p "$TMP/wf"
sed 's/ || github.event.pull_request.head.repo.full_name == github.repository//' "$REPO_DIR/.github/workflows/release.yml" >"$TMP/wf/release.yml"
REPO_DIR="$TMP" expect "a release.yml without the condition fails the check" 1 bash -c "
    mkdir -p '$TMP/.github' && rm -rf '$TMP/.github/workflows' && ln -s '$TMP/wf' '$TMP/.github/workflows'
    $(declare -f check); REPO_DIR='$TMP'; check release.yml 7"
finish

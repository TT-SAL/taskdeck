#!/usr/bin/env bash
# scripts/npm-cooldown.py, the seven-day rule for npm packages (the second outsider review's
# finding M6), offline: made-up lockfiles and registry answers, a fixed --now.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

NPM="$SCRIPTS_DIR/npm-cooldown.py"
NOW="2026-11-21T12:00:00Z"
INT="sha512-$(printf 'A%.0s' $(seq 1 86))=="
OTHER="sha512-$(printf 'B%.0s' $(seq 1 86))=="
NO_EX="$TMP/no-exemptions.txt"
: >"$NO_EX"
REGD="$TMP/registry"
mkdir -p "$REGD"

# lockfile <file> <name version [resolved [integrity]]>... ; written by python for the JSON
lockfile() {
    python3 -I - "$@" <<'PYEOF'
import json, sys
path, rest = sys.argv[1], sys.argv[2:]
pk = {"": {"name": "t", "version": "0.0.0"}}
for spec in rest:
    f = spec.split("|")
    name, version = f[0], f[1]
    resolved = f[2] if len(f) > 2 and f[2] else "https://registry.npmjs.org/%s/-/x-%s.tgz" % (name, version)
    integrity = f[3] if len(f) > 3 else "sha512-" + "A" * 86 + "=="
    entry = {"version": version, "resolved": resolved, "integrity": integrity}
    if resolved == "-":
        del entry["resolved"]
    pk["node_modules/" + name] = entry
json.dump({"name": "t", "lockfileVersion": 3, "packages": pk}, open(path, "w"))
PYEOF
}
# packument <name> <version> <time> [integrity]
packument() {
    local file="$REGD/${1//\//%2f}.json" integrity="${4:-$INT}"
    printf '{"name":"%s","versions":{"%s":{"dist":{"integrity":"%s"}}},"time":{"%s":"%s"}}' "$1" "$2" "$integrity" "$2" "$3" >"$file"
}
run() { python3 -I "$NPM" --repo "$TMP" --now "$NOW" --commit-date "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD" "$@"; }

lockfile "$TMP/ok.json" "alpha|1.0.0" "@scope/beta|2.0.0"
packument alpha 1.0.0 2026-10-01T00:00:00.000Z
packument @scope/beta 2.0.0 2026-11-14T12:00:00.000Z
expect "old versions, one exactly 7 days old, pass" 0 run --lockfile "$TMP/ok.json"
output_has "  both are checked" "2 package version(s) checked"

echo "-- age"
packument alpha 1.0.0 2026-11-18T12:00:00.000Z
expect "a version 3 days old fails" 1 run --lockfile "$TMP/ok.json"
output_has "  is named" "alpha 1.0.0: published 2026-11-18T12:00:00.000Z, 3.0 days"
packument alpha 1.0.0 2026-11-14T12:00:01.000Z
expect "7 days minus a second fails" 1 run --lockfile "$TMP/ok.json"
echo "alpha 1.0.0 2026-12-01 the lead's reason" >"$TMP/ex.txt"
expect "an exemption covers it" 0 run --lockfile "$TMP/ok.json" --exemptions "$TMP/ex.txt"
output_has "  and is printed" "alpha 1.0.0: exempt"
echo "alpha 1.0.1 2026-12-01 another version" >"$TMP/ex.txt"
expect "an exemption of another version does not" 1 run --lockfile "$TMP/ok.json" --exemptions "$TMP/ex.txt"
echo "alpha 1.0.0 2026-11-01 expired" >"$TMP/ex.txt"
expect "an expired exemption is an error" 2 run --lockfile "$TMP/ok.json" --exemptions "$TMP/ex.txt"
packument alpha 1.0.0 2026-10-01T00:00:00.000Z

echo "-- the reference time is the earlier of now and the commit date"
packument alpha 1.0.0 2026-11-18T12:00:00.000Z
expect "a commit date in the future does not age a young version" 1 run --lockfile "$TMP/ok.json" --commit-date 2027-06-01T00:00:00Z
packument alpha 1.0.0 2026-11-13T12:00:00.000Z
expect "published 8 days before now" 0 run --lockfile "$TMP/ok.json"
expect "but 5 days before an older commit date" 1 run --lockfile "$TMP/ok.json" --commit-date 2026-11-18T12:00:00Z
packument alpha 1.0.0 2026-10-01T00:00:00.000Z

echo "-- the lockfile must be the registry's"
lockfile "$TMP/bad.json" "alpha|1.0.0||$OTHER"
expect "an integrity that is not the registry's fails" 1 run --lockfile "$TMP/bad.json"
output_has "  says so" "the lockfile's integrity is not the registry's"
lockfile "$TMP/git.json" "alpha|1.0.0|https://example.invalid/alpha.tgz"
expect "a package resolved from elsewhere fails" 1 run --lockfile "$TMP/git.json"
output_has "  says so" "resolved from 'https://example.invalid/alpha.tgz'"
lockfile "$TMP/noresolved.json" "alpha|1.0.0|-"
expect "a package with no resolved address fails" 1 run --lockfile "$TMP/noresolved.json"
lockfile "$TMP/missing.json" "gamma|1.0.0"
expect "a package the registry does not know fails" 1 run --lockfile "$TMP/missing.json"
output_has "  says so" "package not found on the registry"
lockfile "$TMP/nover.json" "alpha|9.9.9"
expect "a version the registry does not list fails" 1 run --lockfile "$TMP/nover.json"
printf '{"name":"alpha","versions":{"1.0.0":{"dist":{"integrity":"%s"}}},"time":{}}' "$INT" >"$REGD/alpha.json"
expect "a registry answer without a publish time fails" 1 run --lockfile "$TMP/ok.json"
output_has "  says so" "the registry gives no publish time"
packument alpha 1.0.0 2026-10-01T00:00:00.000Z
lockfile "$TMP/evil.json" 'x"|1.0.0'
expect "a package name that is not an npm name is not looked up" 1 run --lockfile "$TMP/evil.json"
output_has "  says so" "not an npm package name and version; not looked up"

echo "-- fail closed"
printf '{"name":"alpha","versions":' >"$REGD/alpha.json"
expect "a registry answer that is not JSON is an error" 2 run --lockfile "$TMP/ok.json"
packument alpha 1.0.0 2026-10-01T00:00:00.000Z
expect "a registry that cannot be read is an error, not a pass" 2 env HTTPS_PROXY=http://127.0.0.1:1 https_proxy=http://127.0.0.1:1 NO_PROXY= no_proxy= \
    python3 -I "$NPM" --repo "$TMP" --now "$NOW" --commit-date "$NOW" --exemptions "$NO_EX" --lockfile "$TMP/ok.json"
output_has "  says the fetch failed" "registry fetch for"
expect "an unreadable lockfile is an error" 2 run --lockfile "$TMP/none.json"
echo '{"lockfileVersion":1,"dependencies":{}}' >"$TMP/v1.json"
expect "a lockfile of version 1 is an error" 2 run --lockfile "$TMP/v1.json"
mkdir -p "$TMP/empty-repo"
expect "a repository with no package-lock.json is an error" 2 python3 -I "$NPM" --repo "$TMP/empty-repo" --now "$NOW" --commit-date "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"

echo "-- every tracked lockfile, and no other format"
R="$TMP/gitrepo"
mkdir -p "$R/scripts/wrangler" "$R/other"
cp "$TMP/ok.json" "$R/scripts/wrangler/package-lock.json"
cp "$TMP/ok.json" "$R/other/package-lock.json"
git -C "$R" init -q . && git -C "$R" add -A && git -C "$R" -c user.name=t -c user.email=t@example.invalid commit -q -m x
expect "every tracked package-lock.json is checked" 0 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
output_has "  both of them" "in 2 lockfile(s)"
cp "$TMP/bad.json" "$R/other/package-lock.json"
expect "a second lockfile with a bad entry fails the run" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
output_has "  and is named" "other/package-lock.json"
cp "$TMP/ok.json" "$R/other/package-lock.json"
echo "# yarn" >"$R/yarn.lock"
git -C "$R" add -A
expect "a tracked yarn.lock fails: nothing reads it" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
output_has "  says so" "a lockfile format this check does not read"

echo "-- no .npmrc may be tracked"
rm "$R/yarn.lock"
git -C "$R" add -A
# Each of these points npm 10 at another registry; the last is a file with no registry setting.
for setting in "registry=https://registry.example.invalid/" "@scope:registry=https://registry.example.invalid/" \
    "replace-registry-host=example.invalid" "  Registry = https://registry.example.invalid/" \
    '"registry"=https://registry.example.invalid/' "registry #x=https://registry.example.invalid/" \
    $'\xef\xbb\xbfregistry=https://registry.example.invalid/' "registry[]=https://registry.example.invalid/" \
    "save-exact=true"; do
    printf '# a comment\nsave-exact=true\n%s\n' "$setting" >"$R/other/.npmrc"
    git -C "$R" add -A
    expect "a tracked .npmrc with '${setting# }' fails" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
    output_has "  names the file" "other/.npmrc: a tracked .npmrc"
done
git -C "$R" rm -q --cached other/.npmrc && rm "$R/other/.npmrc"
printf 'registry=https://registry.example.invalid/\n' >"$R/other/.NPMRC"
git -C "$R" add -A
expect "a tracked .NPMRC fails (the same file on macOS)" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
output_has "  names the file" "other/.NPMRC: a tracked .npmrc"
git -C "$R" rm -q --cached other/.NPMRC && rm "$R/other/.NPMRC"
printf 'registry=https://registry.example.invalid/\n' >"$R/.npmrc"
git -C "$R" add -A
expect "a root .npmrc is checked too" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
expect "it fails with an explicit lockfile as well" 1 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD" --lockfile "$TMP/ok.json"
git -C "$R" rm -q --cached .npmrc && rm "$R/.npmrc"
git -C "$R" add -A
expect "without it the same repository passes" 0 python3 -I "$NPM" --repo "$R" --now "$NOW" --exemptions "$NO_EX" --registry-dir "$REGD"
verdict() { if [[ "$2" == "$3" ]]; then PASSES=$((PASSES + 1)); echo "ok    $1"; else FAILS=$((FAILS + 1)); echo "FAIL  $1: got '$2', wanted '$3'"; fi; }
verdict "the repository tracks no .npmrc" "$(git -C "$REPO_DIR" ls-files | grep -Eic '(^|/)\.npmrc$')" "0"

echo "-- the shipped files"
verdict "the repository tracks the one lockfile the deploy tool installs" \
    "$(git -C "$REPO_DIR" ls-files | grep -c 'package-lock.json$')" "1"
expect "the shipped exemptions file reads (no line past its expiry)" 0 python3 -I - "$SCRIPTS_DIR" <<'PYEOF'
import sys, datetime as dt
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import cooldown
cooldown.read_exemptions(sys.argv[1] + "/npm-cooldown-exemptions.txt", dt.datetime.now(dt.timezone.utc))
PYEOF

echo "-- a file beside the script under a standard module's name is not run"
mkdir -p "$TMP/beside"
cp "$SCRIPTS_DIR/npm-cooldown.py" "$SCRIPTS_DIR/cooldown.py" "$TMP/beside/"
for m in tomllib json datetime re subprocess tempfile argparse; do echo 'print("PLANTED")' >"$TMP/beside/$m.py"; done
expect "the script starts" 0 python3 -I "$TMP/beside/npm-cooldown.py" --help
output_lacks "  and none of them ran" "PLANTED"

finish

"""The seven-day cooldown for npm packages (SYNC.md section 8, "Supply chain"; the
second outsider review's finding M6). Run with `python3 -I`; scripts/supply-chain.sh does.

Every package version in a package-lock.json that the repository tracks (today
scripts/wrangler/package-lock.json, the tree that relay deploys and CI install)
must have been published at least seven days before the reference time, read from
the publish times (`time`) that registry.npmjs.org gives for the package. The
reference time is the earlier of now and the commit date of HEAD: a commit
date a pull request sets in the future cannot make a young version look old, and
an old commit is judged by its own date. The lockfile's `integrity` must be the
registry's `dist.integrity` for that version (a lockfile that names another
tarball than the registry's fails), and its `resolved` address must be
https://registry.npmjs.org/. The check fails closed: a package the registry does
not list, a publish time it does not give, or a registry that cannot be read
is a violation or an error (exit 2), never a pass.

Exemptions: scripts/npm-cooldown-exemptions.txt, in the format of
scripts/cooldown-exemptions.txt (`<package> <exact version> <expiry YYYY-MM-DD>
<reason>`; a scoped name is written as is, `@scope/name`). An exemption covers only
the age rule, and a line past its expiry fails the check.

No `.npmrc` may be tracked (`git ls-files`, at the root or below, its name in any
letter case, as a macOS file system reads it): npm can be told there to fetch from
another registry than the lockfile's `resolved` address names (`registry`,
`@scope:registry`, `replace-registry-host`), and its ini parser accepts these keys
in forms a line-by-line check misses (a comment after the key, a byte-order mark,
a trailing `[]`), so any such file fails, whatever it holds (H18, N5).

Other lockfile formats (npm-shrinkwrap.json, yarn.lock, pnpm-lock.yaml) that the
repository tracks fail the check: nothing here reads them.

Network access goes through curl (the proxy environment is honoured). Standard
library only.
"""

import argparse
import datetime as dt
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
from urllib.parse import quote

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # no __pycache__ in scripts/


def beside(name):
    """scripts/<name>.py by its path. The folder never joins sys.path: a file
    put there under a standard module's name (scripts/tomllib.py) would be
    imported in its place and run inside this check, whose answer it could change."""
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


cooldown = beside("cooldown")  # the exemption file's reader

REGISTRY = "https://registry.npmjs.org/"
COOLDOWN_SECONDS = cooldown.COOLDOWN_SECONDS
# npm's own rule for a name, lowercase, with an optional scope. A lockfile is data
# from a pull request: nothing else goes into a URL or curl's configuration.
NPM_NAME = re.compile(r"^(@[a-z0-9][a-z0-9._~-]*/)?[a-z0-9][a-z0-9._~-]*$")
VERSION = re.compile(r"^[0-9A-Za-z.+-]+$")
Fatal = cooldown.Fatal


def package_name(key):
    """The package a `packages` key of lockfile version 2 or 3 stands for."""
    marker = "node_modules/"
    i = key.rfind(marker)
    return key[i + len(marker):] if i >= 0 else None


def lock_packages(path):
    """[(name, version, resolved, integrity)] and the count of entries not checked
    (links, and packages bundled inside another's tarball)."""
    try:
        with open(path, encoding="utf-8") as f:
            lock = json.load(f)
    except (OSError, ValueError) as e:
        raise Fatal(f"{path}: cannot read: {e}")
    if lock.get("lockfileVersion") not in (2, 3) or not isinstance(lock.get("packages"), dict):
        raise Fatal(f"{path}: not a lockfile of version 2 or 3 with a `packages` table")
    found, skipped = [], 0
    for key, entry in lock["packages"].items():
        if key == "":
            continue
        if not isinstance(entry, dict):
            raise Fatal(f"{path}: entry {key!r} is not an object")
        if entry.get("link") or entry.get("inBundle"):
            skipped += 1
            continue
        found.append((package_name(key), entry.get("version"), entry.get("resolved"), entry.get("integrity"), key))
    return found, skipped


def tracked_names(repo):
    r = subprocess.run(["git", "-C", repo, "ls-files", "-z"], capture_output=True)
    if r.returncode == 0:
        return [p for p in r.stdout.decode().split("\0") if p]
    names = []
    for d, dirs, files in os.walk(repo):
        dirs[:] = [x for x in dirs if x not in (".git", "node_modules", "target")]
        for f in files:
            names.append(os.path.relpath(os.path.join(d, f), repo))
    return names


def npmrc_violations(names):
    """Every tracked .npmrc (its name in any letter case): npm reads registry settings from it in
    forms no simple parse here follows, and the repository needs none."""
    return [
        f"{n}: a tracked .npmrc: npm could be pointed at another registry than the lockfile names; the repository tracks none"
        for n in sorted(x for x in names if os.path.basename(x).lower() == ".npmrc")
    ]


def tracked_lockfiles(repo, names):
    npm = sorted(os.path.join(repo, n) for n in names if os.path.basename(n) == "package-lock.json")
    other = sorted(n for n in names if os.path.basename(n) in ("npm-shrinkwrap.json", "yarn.lock", "pnpm-lock.yaml"))
    return npm, other


def commit_time(repo):
    r = subprocess.run(["git", "-C", repo, "log", "-1", "--format=%cI", "HEAD"], capture_output=True, text=True)
    if r.returncode != 0 or not r.stdout.strip():
        return None
    return cooldown.parse_time(r.stdout, "the commit date")


def registry_url(name):
    return REGISTRY + quote(name, safe="@").replace("/", "%2f")


def load_registry_local(directory, names):
    files = {}
    for name in names:
        p = os.path.join(directory, name.replace("/", "%2f") + ".json")
        files[name] = open(p, encoding="utf-8").read() if os.path.isfile(p) else None
    return files


def load_registry_curl(names):
    """The packument of each name by one parallel curl run; None means 404."""
    files = {}
    names = sorted(names)
    if not names:
        return files
    with tempfile.TemporaryDirectory() as tmp:
        cfg_lines, outputs = [], {}
        for i, name in enumerate(names):
            out = os.path.join(tmp, f"{i}.json")
            outputs[name] = out
            cfg_lines.append(f'url = "{registry_url(name)}"')
            cfg_lines.append(f'output = "{out}"')
        cfg = os.path.join(tmp, "curl.cfg")
        with open(cfg, "w", encoding="utf-8") as f:
            f.write("\n".join(cfg_lines) + "\n")
        r = subprocess.run(
            [
                "curl", "--proto", "=https", "--tlsv1.2", "-sS", "--retry", "3",
                "--parallel", "--parallel-max", "8",
                "-A", "taskdeck-npm-cooldown", "-H", "Accept: application/json",
                "-w", "%{http_code} %{filename_effective}\\n",
                "-K", cfg,
            ],
            capture_output=True, text=True,
        )
        codes = {}
        for line in r.stdout.splitlines():
            code, _, fname = line.partition(" ")
            codes[fname] = code
        for name, out in outputs.items():
            code = codes.get(out)
            if code == "200" and os.path.isfile(out):
                with open(out, encoding="utf-8") as f:
                    files[name] = f.read()
            elif code in ("404", "410"):
                files[name] = None
            else:
                raise Fatal(f"registry fetch for {name} failed (HTTP {code or 'none'}): {r.stderr.strip()}")
    return files


def main(argv):
    ap = argparse.ArgumentParser(prog="npm-cooldown.py", description=__doc__.split("\n\n")[0])
    ap.add_argument("--repo", help="repository root (default: the one this script is in)")
    ap.add_argument("--lockfile", action="append", help="a package-lock.json to check (default: every one the repository tracks)")
    ap.add_argument("--exemptions", help="exemptions file (default: scripts/npm-cooldown-exemptions.txt)")
    ap.add_argument("--now", help="the time of the check, RFC 3339 (default: now)")
    ap.add_argument("--commit-date", help="the commit date, RFC 3339 (default: HEAD's)")
    ap.add_argument("--registry-dir", help="read <name>.json packuments from this directory (scoped: @s%%2fn.json), for tests")
    args = ap.parse_args(argv)

    repo = args.repo or os.path.dirname(HERE)
    now = cooldown.parse_time(args.now, "--now") if args.now else dt.datetime.now(dt.timezone.utc)
    commit = cooldown.parse_time(args.commit_date, "--commit-date") if args.commit_date else commit_time(repo)
    reference = min(now, commit) if commit else now
    exemptions = cooldown.read_exemptions(args.exemptions or os.path.join(HERE, "npm-cooldown-exemptions.txt"), now)

    tracked = tracked_names(repo)
    if args.lockfile:
        lockfiles, other = args.lockfile, []
    else:
        lockfiles, other = tracked_lockfiles(repo, tracked)
        if not lockfiles:
            raise Fatal("no package-lock.json is tracked: nothing to check (the gate expects scripts/wrangler/package-lock.json)")

    violations, exempted, checked, skipped_total = [], [], 0, 0
    for n in other:
        violations.append(f"{n}: a lockfile format this check does not read")
    violations += npmrc_violations(tracked)

    entries = []
    for lock in lockfiles:
        found, skipped = lock_packages(lock)
        skipped_total += skipped
        rel = os.path.relpath(lock, repo) if lock.startswith(repo) else lock
        for name, version, resolved, integrity, key in found:
            where = f"{rel}: {name} {version}"
            if not name or not NPM_NAME.match(name) or not isinstance(version, str) or not VERSION.match(version):
                violations.append(f"{rel}: entry {key!r}: not an npm package name and version; not looked up")
                continue
            if not isinstance(resolved, str) or not resolved.startswith(REGISTRY):
                violations.append(f"{where}: resolved from {resolved!r}, not {REGISTRY}")
                continue
            if not isinstance(integrity, str) or not integrity.startswith("sha512-"):
                violations.append(f"{where}: no sha512 integrity in the lockfile")
                continue
            entries.append((where, name, version, integrity))

    names = {e[1] for e in entries}
    packuments = load_registry_local(args.registry_dir, names) if args.registry_dir else load_registry_curl(names)
    parsed = {}
    for name, text in packuments.items():
        if text is None:
            parsed[name] = None
            continue
        try:
            parsed[name] = json.loads(text)
        except ValueError:
            raise Fatal(f"the registry's answer for {name} is not JSON")

    for where, name, version, integrity in sorted(set(entries)):
        checked += 1
        doc = parsed.get(name)
        if doc is None:
            violations.append(f"{where}: package not found on the registry")
            continue
        info = (doc.get("versions") or {}).get(version)
        if not isinstance(info, dict):
            violations.append(f"{where}: version not listed by the registry")
            continue
        reg_integrity = (info.get("dist") or {}).get("integrity")
        if reg_integrity != integrity:
            violations.append(f"{where}: the lockfile's integrity is not the registry's ({reg_integrity})")
            continue
        published = (doc.get("time") or {}).get(version)
        if not published:
            violations.append(f"{where}: the registry gives no publish time")
            continue
        when = cooldown.parse_time(published, f"publish time of {name} {version}")
        age = (reference - when).total_seconds()
        if age < COOLDOWN_SECONDS:
            if (name, version) in exemptions:
                exempted.append(f"{name} {version}: exempt ({exemptions[(name, version)]})")
                continue
            violations.append(f"{where}: published {published}, {age / 86400:.1f} days before {reference.strftime('%Y-%m-%dT%H:%M:%SZ')}; needs 7")

    for line in exempted:
        print(f"npm-cooldown: note: {line}")
    for line in violations:
        print(f"npm-cooldown: VIOLATION: {line}")
    print(
        f"npm-cooldown: {checked} package version(s) checked in {len(lockfiles)} lockfile(s), "
        f"{len(violations)} violation(s), {len(exempted)} exempted, {skipped_total} link or bundled entries skipped; "
        f"reference time {reference.strftime('%Y-%m-%dT%H:%M:%SZ')}"
    )
    return 1 if violations else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (Fatal, OSError) as e:
        print(f"npm-cooldown: error: {e}", file=sys.stderr)
        sys.exit(2)

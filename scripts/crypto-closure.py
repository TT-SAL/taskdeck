"""The review record of the crypto-closure crates (SYNC.md section 8, "Supply
chain"; the second outsider review's findings H4 and M8). Run with `python3 -I`
(scripts/supply-chain.sh does).

supply-chain/crypto-closure.txt lists the crates whose code runs under the
seal's signatures, HPKE, AEAD, KDF, hashes and randomness, and under TLS.
supply-chain/reviews.txt has one line for each (crate, version) that a lockfile
pins. The check fails when

  * a version of a listed crate that any Cargo.lock in the repository pins (the
    main one and the fuzz workspaces') has no line, or
  * a cooldown exemption (scripts/cooldown-exemptions.txt) names a listed crate
    and its exact version has no line of kind `source` or `delta`, that is, no
    review of what that version changed or contains, or
  * a file of the record is malformed.

A line of the record: `<crate> <version> <kind> <date> <who> <note file or -> <text>`

  baseline  adopted when the rule began (BASELINE_DATE), without a source
            review; the note file is `-`. No other date is accepted, and only
            the (crate, version) pairs of FROZEN_BASELINE below: the set of
            baseline lines is fixed, so a new version needs a source or delta
            review, never another baseline line (H18, N4).
  source    the version's source was read; the note file says what was read and
            found.
  delta     the difference from an earlier reviewed version was read; the note
            file says which and what was found.

The note file is a path below supply-chain/ and must exist. Standard library only.
"""

import argparse
import datetime as dt
import os
import re
import subprocess
import sys
import tomllib

BASELINE_DATE = "2026-11-30"
# The (crate, version) pairs that the baseline lines of supply-chain/reviews.txt name, as they were
# when the rule began (commit 38971f8). A baseline line for any other pair fails the check; this
# list is not extended: a version that is not in it needs a source or delta review.
FROZEN_BASELINE = """
    aead 0.6.1
    block-buffer 0.12.1
    cc 1.2.65
    chacha20 0.10.2
    chacha20poly1305 0.11.0
    cipher 0.5.2
    cmov 0.5.4
    const-oid 0.10.3
    cpufeatures 0.3.0
    crypto-common 0.2.2
    ctutils 0.4.8
    curve25519-dalek-derive 0.1.1
    digest 0.11.3
    ed25519 3.0.0
    ed25519-dalek 3.0.0
    fiat-crypto 0.3.0
    getrandom 0.2.17
    getrandom 0.3.4
    getrandom 0.4.3
    hkdf 0.13.0
    hmac 0.13.0
    hpke 0.15.1
    hybrid-array 0.4.15
    inout 0.2.6
    openssl-probe 0.2.2
    poly1305 0.9.1
    rand_core 0.10.1
    rand_core 0.6.4
    rand_core 0.9.5
    ring 0.17.14
    rustls 0.23.46
    rustls-native-certs 0.8.5
    rustls-pki-types 1.15.1
    rustls-platform-verifier 0.7.1
    rustls-platform-verifier-android 0.2.0
    rustls-webpki 0.103.17
    sha2 0.11.1
    signature 3.0.0
    subtle 2.6.1
    typenum 1.20.1
    universal-hash 0.6.1
    untrusted 0.9.0
    ureq 3.5.2
    webpki-root-certs 1.0.12
    webpki-roots 1.0.12
    x25519-dalek 3.0.0
    zeroize 1.9.2
    zeroize_derive 1.5.0
"""
KINDS = ("baseline", "source", "delta")
NAME = re.compile(r"^[A-Za-z0-9_-]+$")
VERSION = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.+-]+)?$")


class Fatal(Exception):
    pass


def data_lines(path):
    with open(path, encoding="utf-8") as f:
        for n, raw in enumerate(f, 1):
            line = raw.strip()
            if line and not line.startswith("#"):
                yield n, line


def read_closure(path):
    names, errors = set(), []
    for n, line in data_lines(path):
        if not NAME.match(line):
            errors.append(f"{path}:{n}: not a crate name: {line!r}")
        else:
            names.add(line)
    if not names:
        errors.append(f"{path}: lists no crate")
    return names, errors


def read_frozen(path=None):
    """The frozen baseline pairs: the built-in list, or (tests) the pairs of a file."""
    if path is None:
        text = FROZEN_BASELINE
    else:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    return {tuple(line.split()[:2]) for line in text.splitlines() if line.strip() and not line.startswith("#")}


def read_reviews(path, notes_dir, frozen):
    """{(crate, version): kind}, and the errors."""
    entries, errors = {}, []
    for n, line in data_lines(path):
        where = f"{path}:{n}"
        parts = line.split(None, 6)
        if len(parts) < 7 or not parts[6].strip():
            errors.append(f"{where}: needs crate, version, kind, date, who, note file and a text")
            continue
        crate, version, kind, date, who, note, _text = parts
        if not NAME.match(crate) or not VERSION.match(version):
            errors.append(f"{where}: bad crate or version: {crate} {version}")
            continue
        if kind not in KINDS:
            errors.append(f"{where}: kind {kind!r} is not one of {', '.join(KINDS)}")
            continue
        try:
            dt.date.fromisoformat(date)
        except ValueError:
            errors.append(f"{where}: {date!r} is not a date (YYYY-MM-DD)")
            continue
        if not re.match(r"^[A-Za-z0-9_.@-]+$", who):
            errors.append(f"{where}: who is one word: {who!r}")
            continue
        if kind == "baseline":
            if date != BASELINE_DATE:
                errors.append(
                    f"{where}: a baseline entry is only for what was pinned when the rule "
                    f"began ({BASELINE_DATE}); {crate} {version} needs a source or delta review"
                )
                continue
            if (crate, version) not in frozen:
                errors.append(
                    f"{where}: the baseline is frozen: {crate} {version} was not in it when the rule "
                    f"began and needs a source or delta review"
                )
                continue
            if note != "-":
                errors.append(f"{where}: a baseline entry has no note file (write -)")
                continue
        else:
            full = os.path.normpath(os.path.join(notes_dir, note))
            inside = os.path.commonpath([os.path.abspath(full), os.path.abspath(notes_dir)]) == os.path.abspath(notes_dir)
            if note == "-" or not inside or not os.path.isfile(full) or os.path.getsize(full) == 0:
                errors.append(f"{where}: the note file {note!r} must be a non-empty file below {notes_dir}")
                continue
        if (crate, version) in entries:
            errors.append(f"{where}: {crate} {version} is entered twice")
            continue
        entries[(crate, version)] = kind
    return entries, errors


def lock_packages(path):
    try:
        with open(path, "rb") as f:
            lock = tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise Fatal(f"{path}: cannot read: {e}")
    return sorted({(p["name"], p["version"]) for p in lock.get("package", []) if p.get("source")})


def find_lockfiles(repo):
    r = subprocess.run(
        ["git", "-C", repo, "ls-files", "-z", "--", ":(glob)**/Cargo.lock"],
        capture_output=True,
    )
    if r.returncode == 0 and r.stdout:
        return sorted(os.path.join(repo, p) for p in r.stdout.decode().split("\0") if p)
    found = []
    for d, dirs, files in os.walk(repo):
        dirs[:] = [x for x in dirs if x not in (".git", "target", "node_modules")]
        if "Cargo.lock" in files:
            found.append(os.path.join(d, "Cargo.lock"))
    return sorted(found)


def exemptions(path):
    out = []
    if os.path.exists(path):
        for n, line in data_lines(path):
            parts = line.split(None, 3)
            if len(parts) >= 2:
                out.append((parts[0], parts[1], f"{path}:{n}"))
    return out


def main(argv):
    ap = argparse.ArgumentParser(prog="crypto-closure.py", description=__doc__.split("\n\n")[0])
    ap.add_argument("--repo", help="repository root (default: the one this script is in)")
    ap.add_argument("--dir", help="the record's directory (default: <repo>/supply-chain)")
    ap.add_argument("--lockfile", action="append", help="a lockfile to check (default: every Cargo.lock of the repository)")
    ap.add_argument("--exemptions", help="cooldown exemptions (default: scripts/cooldown-exemptions.txt)")
    ap.add_argument("--frozen", help="a file of `crate version` lines to use as the frozen baseline (tests only; default: FROZEN_BASELINE)")
    args = ap.parse_args(argv)
    here = os.path.dirname(os.path.abspath(__file__))
    repo = args.repo or os.path.dirname(here)
    rec = args.dir or os.path.join(repo, "supply-chain")
    lockfiles = args.lockfile or find_lockfiles(repo)
    ex_path = args.exemptions or os.path.join(here, "cooldown-exemptions.txt")
    if not lockfiles:
        raise Fatal("no Cargo.lock found")
    for needed in ("crypto-closure.txt", "reviews.txt"):
        if not os.path.isfile(os.path.join(rec, needed)):
            raise Fatal(f"{os.path.join(rec, needed)} is missing")

    closure, errors = read_closure(os.path.join(rec, "crypto-closure.txt"))
    reviews, more = read_reviews(os.path.join(rec, "reviews.txt"), rec, read_frozen(args.frozen))
    errors += more

    missing, checked = [], 0
    for lock in lockfiles:
        rel = os.path.relpath(lock, repo) if lock.startswith(repo) else lock
        for name, version in lock_packages(lock):
            if name not in closure:
                continue
            checked += 1
            if (name, version) not in reviews:
                missing.append((rel, name, version))
    for rel, name, version in missing:
        errors.append(
            f"{rel}: {name} {version} is pinned and has no entry in supply-chain/reviews.txt "
            f"(read its source or its difference from a reviewed version, and record it first)"
        )
    for name, version, where in exemptions(ex_path):
        if name in closure and reviews.get((name, version)) not in ("source", "delta"):
            errors.append(
                f"{where}: the cooldown exemption for {name} {version} names a crypto-closure crate "
                f"and the version has no source or delta review in supply-chain/reviews.txt"
            )
    unlisted = sorted({n for n, _ in reviews if n not in closure})
    for n in unlisted:
        print(f"crypto-closure: note: {n} has review entries but is not in crypto-closure.txt")
    for e in errors:
        print(f"crypto-closure: VIOLATION: {e}")
    print(
        f"crypto-closure: {len(closure)} listed crates, {checked} pinned versions checked in "
        f"{len(lockfiles)} lockfile(s), {len(reviews)} review entries, {len(errors)} violation(s)"
    )
    return 1 if errors else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (Fatal, OSError) as e:
        print(f"crypto-closure: error: {e}", file=sys.stderr)
        sys.exit(2)

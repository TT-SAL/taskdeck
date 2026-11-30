#!/usr/bin/env python3
"""The marker scan of docs/sync/spec/device.md §11.2 items 2 and 3 (DEV-TRUST-003).

    python3 -I scripts/release/scan-markers.py absent <path>...
        Every file must lack both markers: the release artifacts. Exit 0 when
        none holds either, 1 when one does.
    python3 -I scripts/release/scan-markers.py present trust|entropy <path>...
        Every file must hold the named marker: the positive controls. Exit 0
        when each does, 1 when one does not.
    python3 -I scripts/release/scan-markers.py shape windows|macos|android|recover-<os> <path>...
        The artifact holds the binary the scan is for: TaskDeck.exe (a PE
        file); <name>.app/Contents/MacOS/TaskDeck (a Mach-O file) inside a
        zip; an APK whose lib/ holds exactly the three ABIs, each with its
        libtaskdeck.so (an ELF file); for recover-windows, recover-macos and
        recover-linux, exactly one file, taskdeck-recover.exe (PE) or
        taskdeck-recover (Mach-O, ELF). Exit 0 when it does, 1 when not.

A <path> is a file or a folder; a folder stands for every file under it. Each
file is searched as bytes, and when its content (not its name) is a zip archive
(an .apk, a zip in a zip) every member is searched the same way, to a depth of
eight archives. The report names the file and the member (file!member!member).

An error is never a pass (exit 2): no file at all, an empty file, a file that
cannot be read, a symbolic link, a damaged zip (bad central directory, a
member whose CRC does not match, an unsupported compression, an encrypted
member), a zip nested deeper than eight, or a file whose content is an archive
of a kind this scan cannot open (gzip, bzip2, xz, zstd, 7z, tar). Python 3's
standard library only, so it runs on the Linux and macOS runners and on a Mac.
"""

import io
import os
import stat
import sys
import zipfile

MARKERS = {
    # device.md §11.1 item 7, taskdeck_device::TEST_TRUST_MARKER
    "trust": b"taskdeck-test-trust-enabled-6f1c2a",
    # seal.md SEAL-GEN-014, taskdeck_seal::TEST_ENTROPY_MARKER
    "entropy": b"taskdeck-test-entropy-enabled-3b9e5d",
}
MAX_DEPTH = 8
ABIS = ("arm64-v8a", "armeabi-v7a", "x86_64")
# The recovery tool's artifacts: the one file each holds, and its kind.
RECOVER = {
    "recover-windows": ("taskdeck-recover.exe", "pe"),
    "recover-macos": ("taskdeck-recover", "macho"),
    "recover-linux": ("taskdeck-recover", "elf"),
}

# Archives this scan cannot open, by their first bytes (tar by its magic at 257).
OTHER_ARCHIVES = (
    (b"\x1f\x8b", "gzip"),
    (b"BZh", "bzip2"),
    (b"\xfd7zXZ\x00", "xz"),
    (b"\x28\xb5\x2f\xfd", "zstd"),
    (b"7z\xbc\xaf\x27\x1c", "7z"),
)


class ScanError(Exception):
    """Something the scan could not do: never a pass."""


def is_zip(data):
    if data[:4] in (b"PK\x03\x04", b"PK\x05\x06"):
        return True
    return zipfile.is_zipfile(io.BytesIO(data))


def other_archive(data):
    for magic, kind in OTHER_ARCHIVES:
        if data.startswith(magic):
            return kind
    if data[257:262] == b"ustar":
        return "tar"
    return None


def scan_bytes(data, where, depth, found, counts):
    """Adds to found[where] the names of the markers in data and its members."""
    counts["files"] += 1
    if not data:
        raise ScanError(f"{where}: empty")
    for name, marker in MARKERS.items():
        if marker in data:
            found.setdefault(where, set()).add(name)
    if is_zip(data):
        if depth >= MAX_DEPTH:
            raise ScanError(f"{where}: a zip nested deeper than {MAX_DEPTH} archives")
        counts["archives"] += 1
        try:
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                # read() checks each member's CRC and raises BadZipFile on a
                # mismatch.
                for info in archive.infolist():
                    if info.is_dir():
                        continue
                    if info.flag_bits & 0x1:
                        raise ScanError(f"{where}!{info.filename}: encrypted zip member")
                    member = archive.read(info)
                    if not member:
                        # An empty member holds nothing to find; it is not the
                        # scan's input, so it is counted and passed over.
                        counts["files"] += 1
                        continue
                    scan_bytes(member, f"{where}!{info.filename}", depth + 1, found, counts)
        except ScanError:
            raise
        except (zipfile.BadZipFile, zipfile.LargeZipFile, NotImplementedError, RuntimeError,
                EOFError, OSError, ValueError) as err:
            raise ScanError(f"{where}: damaged zip: {err}") from err
        return
    kind = other_archive(data)
    if kind:
        raise ScanError(f"{where}: a {kind} archive, which this scan cannot open")


def files_of(paths):
    """Every file the paths stand for, in a stable order."""
    out = []
    for path in paths:
        try:
            st = os.lstat(path)
        except OSError as err:
            raise ScanError(f"{path}: cannot be read: {err}") from err
        if stat.S_ISLNK(st.st_mode):
            raise ScanError(f"{path}: a symbolic link")
        if stat.S_ISDIR(st.st_mode):
            under = []
            for top, dirs, names in os.walk(path, onerror=_walk_error):
                for d in dirs:
                    if os.path.islink(os.path.join(top, d)):
                        raise ScanError(f"{os.path.join(top, d)}: a symbolic link")
                under.extend(os.path.join(top, n) for n in names)
            if not under:
                raise ScanError(f"{path}: a folder with no file in it")
            out.extend(files_of(sorted(under)))
        elif stat.S_ISREG(st.st_mode):
            out.append(path)
        else:
            raise ScanError(f"{path}: not a regular file")
    return out


def _walk_error(err):
    raise ScanError(f"{err.filename}: cannot be read: {err}")


def read(path):
    try:
        with open(path, "rb") as handle:
            return handle.read()
    except OSError as err:
        raise ScanError(f"{path}: cannot be read: {err}") from err


def scan(paths):
    files = files_of(paths)
    if not files:
        raise ScanError("no file given")
    results = []
    for path in files:
        found, counts = {}, {"files": 0, "archives": 0}
        scan_bytes(read(path), path, 0, found, counts)
        results.append((path, found, counts))
    return results


def cmd_absent(paths):
    bad = 0
    for path, found, counts in scan(paths):
        if found:
            bad = 1
            for where in sorted(found):
                for name in sorted(found[where]):
                    print(f"FOUND the {name} marker ({MARKERS[name].decode()}) in {where}")
        else:
            print(f"clean: {path} ({counts['files']} files, {counts['archives']} archives searched)")
    if bad:
        print("scan-markers: a release artifact holds a test-only marker (DEV-TRUST-003)")
    return bad


def cmd_present(name, paths):
    if name not in MARKERS:
        raise ScanError(f"unknown marker '{name}' (trust or entropy)")
    bad = 0
    for path, found, counts in scan(paths):
        holders = sorted(where for where, names in found.items() if name in names)
        if holders:
            for where in holders:
                print(f"control: the {name} marker is in {where}")
        else:
            bad = 1
            print(f"MISSING the {name} marker in {path} ({counts['files']} files searched): "
                  f"the scan cannot be trusted")
    return bad


def magic_ok(kind, data):
    if kind == "pe":
        return data[:2] == b"MZ"
    if kind == "macho":
        return data[:4] in (b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe")
    return data[:4] == b"\x7fELF"


def cmd_shape(kind, paths):
    files = files_of(paths)
    if not files:
        raise ScanError("no file given")
    if kind == "windows":
        exes = [f for f in files if os.path.basename(f) == "TaskDeck.exe"]
        if len(exes) != 1:
            print(f"shape: wanted exactly one TaskDeck.exe, found {len(exes)}")
            return 1
        if not magic_ok("pe", read(exes[0])):
            print(f"shape: {exes[0]} is not a PE file")
            return 1
        print(f"shape: {exes[0]} ({os.path.getsize(exes[0])} bytes, PE)")
        return 0
    if kind in RECOVER:
        name, magic = RECOVER[kind]
        if len(files) != 1 or os.path.basename(files[0]) != name:
            print(f"shape: wanted exactly one file, {name}; found {[os.path.basename(f) for f in files]}")
            return 1
        if not magic_ok(magic, read(files[0])):
            print(f"shape: {files[0]} is not a {magic} file")
            return 1
        print(f"shape: {files[0]} ({os.path.getsize(files[0])} bytes, {magic})")
        return 0
    if kind not in ("macos", "android"):
        raise ScanError(f"unknown shape '{kind}' (windows, macos, android, recover-windows, "
                        f"recover-macos or recover-linux)")
    if len(files) != 1:
        print(f"shape: wanted exactly one {'zip' if kind == 'macos' else 'APK'}, found {len(files)} files")
        return 1
    data = read(files[0])
    if not is_zip(data):
        print(f"shape: {files[0]} is not a zip archive")
        return 1
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            names = [i.filename for i in archive.infolist() if not i.is_dir()]
            if kind == "macos":
                exes = [n for n in names if n.count("/") == 3 and n.split("/")[0].endswith(".app")
                        and n.split("/", 1)[1] == "Contents/MacOS/TaskDeck"]
                if len(exes) != 1:
                    print(f"shape: wanted one <name>.app/Contents/MacOS/TaskDeck, found {exes}")
                    return 1
                if not magic_ok("macho", archive.read(exes[0])):
                    print(f"shape: {files[0]}!{exes[0]} is not a Mach-O file")
                    return 1
                print(f"shape: {files[0]}!{exes[0]} (Mach-O)")
                return 0
            abis = sorted({n.split("/")[1] for n in names if n.startswith("lib/") and n.count("/") >= 2})
            if abis != sorted(ABIS):
                print(f"shape: the APK's lib/ holds {abis}, wanted exactly {sorted(ABIS)}")
                return 1
            for abi in ABIS:
                lib = f"lib/{abi}/libtaskdeck.so"
                if lib not in names:
                    print(f"shape: the APK lacks {lib}")
                    return 1
                if not magic_ok("elf", archive.read(lib)):
                    print(f"shape: {files[0]}!{lib} is not an ELF file")
                    return 1
                print(f"shape: {files[0]}!{lib} (ELF)")
            return 0
    except (zipfile.BadZipFile, zipfile.LargeZipFile, NotImplementedError, RuntimeError,
            EOFError, OSError, ValueError) as err:
        raise ScanError(f"{files[0]}: damaged zip: {err}") from err


USAGE = ("usage: scan-markers.py absent <path>... | present trust|entropy <path>... | "
         "shape windows|macos|android|recover-windows|recover-macos|recover-linux <path>...")


def main(argv):
    try:
        if len(argv) >= 1 and argv[0] == "absent":
            return cmd_absent(argv[1:])
        if len(argv) >= 2 and argv[0] == "present":
            return cmd_present(argv[1], argv[2:])
        if len(argv) >= 2 and argv[0] == "shape":
            return cmd_shape(argv[1], argv[2:])
        print(USAGE, file=sys.stderr)
        return 2
    except ScanError as err:
        print(f"scan-markers: ERROR {err} (an error is never a pass)")
        return 2
    except RecursionError:
        print("scan-markers: ERROR archives nested too deep (an error is never a pass)")
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

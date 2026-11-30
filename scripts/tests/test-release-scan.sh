#!/usr/bin/env bash
# scripts/release/scan-markers.py, the marker scan of docs/sync/spec/device.md
# §11.2 items 2 and 3 (DEV-TRUST-003): it finds both markers in a plain file, in
# a zip member and in a zip inside a zip, by content and not by name; a control
# without its marker fails; an empty input, an unreadable file and a damaged
# archive are errors (exit 2), never a pass; the shape check refuses an APK
# without one of its three ABIs.
set -uo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

SCAN="$REPO_DIR/scripts/release/scan-markers.py"
scan() { python3 -I "$SCAN" "$@"; }
TRUST="taskdeck-test-trust-enabled-6f1c2a"
ENTROPY="taskdeck-test-entropy-enabled-3b9e5d"

# mkzip <out> <name=file>...: a zip (deflated) of the given files under the given names.
mkzip() {
    python3 -I - "$@" <<'EOF'
import sys, zipfile
out, pairs = sys.argv[1], sys.argv[2:]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    for pair in pairs:
        name, path = pair.split("=", 1)
        z.write(path, name)
EOF
}

d="$TMP/in"
mkdir -p "$d"
printf 'an ordinary binary\0\1\2 with nothing to find' >"$d/clean.bin"
printf 'xx\0%s\0yy' "$TRUST" >"$d/trust.bin"
printf 'xx\0%s\0yy' "$ENTROPY" >"$d/entropy.bin"
mkzip "$d/clean.zip" "a/clean.bin=$d/clean.bin" "b.txt=$d/clean.bin"
mkzip "$d/trust.zip" "lib/x86_64/libtaskdeck.so=$d/trust.bin"
mkzip "$d/entropy.zip" "a/entropy.so=$d/entropy.bin"
mkzip "$d/inner-trust.zip" "deep/thing=$d/trust.bin"
mkzip "$d/inner-entropy.zip" "deep/thing=$d/entropy.bin"
# By content, not by name: the outer archives are named like plain files.
mkzip "$d/nested-trust.dat" "x/inner.bin=$d/inner-trust.zip" "c.bin=$d/clean.bin"
mkzip "$d/nested-entropy.dat" "x/inner.bin=$d/inner-entropy.zip"

expect "a clean file passes" 0 scan absent "$d/clean.bin"
output_has "it says it is clean" "clean: $d/clean.bin"
expect "a clean zip passes" 0 scan absent "$d/clean.zip"
output_has "its members were searched" "(3 files, 1 archives searched)"

expect "the trust marker in a plain file fails" 1 scan absent "$d/clean.bin" "$d/trust.bin"
output_has "  and the file is named" "FOUND the trust marker ($TRUST) in $d/trust.bin"
expect "the entropy marker in a plain file fails" 1 scan absent "$d/entropy.bin"
output_has "  and the file is named" "FOUND the entropy marker ($ENTROPY) in $d/entropy.bin"
expect "the trust marker in a zip member fails" 1 scan absent "$d/trust.zip"
output_has "  and the member is named" "in $d/trust.zip!lib/x86_64/libtaskdeck.so"
expect "the entropy marker in a zip member fails" 1 scan absent "$d/entropy.zip"
output_has "  and the member is named" "FOUND the entropy marker ($ENTROPY) in $d/entropy.zip!a/entropy.so"
expect "the trust marker in a zip inside a zip fails" 1 scan absent "$d/nested-trust.dat"
output_has "  and the path through both is named" "FOUND the trust marker ($TRUST) in $d/nested-trust.dat!x/inner.bin!deep/thing"
expect "the entropy marker in a zip inside a zip fails" 1 scan absent "$d/nested-entropy.dat"
output_has "  and the path through both is named" "FOUND the entropy marker ($ENTROPY) in $d/nested-entropy.dat!x/inner.bin!deep/thing"
mkdir -p "$d/tree/sub"
cp "$d/clean.bin" "$d/tree/a"
cp "$d/nested-trust.dat" "$d/tree/sub/b"
expect "a folder stands for every file under it" 1 scan absent "$d/tree"
output_has "  and the file under it is found" "in $d/tree/sub/b!x/inner.bin!deep/thing"

expect "the trust control holds its marker" 0 scan present trust "$d/trust.bin"
output_has "  and says where" "control: the trust marker is in $d/trust.bin"
expect "the entropy control holds its marker, in a member too" 0 scan present entropy "$d/nested-entropy.dat"
expect "a trust control without its marker fails" 1 scan present trust "$d/entropy.bin"
output_has "  and says the scan cannot be trusted" "MISSING the trust marker"
expect "an entropy control without its marker fails" 1 scan present entropy "$d/clean.zip"
expect "every control file must hold it" 1 scan present trust "$d/trust.bin" "$d/clean.bin"
expect "an unknown marker is an error" 2 scan present other "$d/trust.bin"

expect "no file at all is an error" 2 scan absent
mkdir -p "$d/empty-dir"
expect "an empty folder is an error" 2 scan absent "$d/empty-dir"
: >"$d/empty.bin"
expect "an empty file is an error" 2 scan absent "$d/empty.bin"
expect "a control with no file is an error" 2 scan present trust
expect "a missing file is an error" 2 scan absent "$d/no-such-file"
ln -s "$d/clean.bin" "$d/link.bin"
expect "a symbolic link is an error" 2 scan absent "$d/link.bin"
if [[ "$(id -u)" -ne 0 ]]; then
    cp "$d/clean.bin" "$d/locked.bin"
    chmod 000 "$d/locked.bin"
    expect "an unreadable file is an error" 2 scan absent "$d/locked.bin"
    chmod 600 "$d/locked.bin"
fi

# A damaged archive: a member's bytes changed (its CRC no longer matches), a
# truncated zip, a zip in a zip that is cut short.
python3 -I - "$d/clean.zip" "$d/crc.zip" <<'EOF'
import sys
data = bytearray(open(sys.argv[1], "rb").read())
# The first member's data starts after its local header (30 bytes + name + extra).
name_len = int.from_bytes(data[26:28], "little")
extra_len = int.from_bytes(data[28:30], "little")
start = 30 + name_len + extra_len
data[start + 2] ^= 0xFF
open(sys.argv[2], "wb").write(bytes(data))
EOF
expect "a member whose CRC does not match is an error" 2 scan absent "$d/crc.zip"
output_has "  and says the zip is damaged" "damaged zip"
head -c 40 "$d/clean.zip" >"$d/truncated.zip"
expect "a truncated zip is an error" 2 scan absent "$d/truncated.zip"
head -c "$(($(wc -c <"$d/inner-trust.zip") - 30))" "$d/inner-trust.zip" >"$d/cut.zip"
mkzip "$d/outer-cut.zip" "inner.zip=$d/cut.zip"
expect "a damaged zip inside a zip is an error" 2 scan absent "$d/outer-cut.zip"
python3 -I -c 'import gzip, sys; open(sys.argv[1], "wb").write(gzip.compress(sys.argv[2].encode()))' \
    "$d/marker.gz" "$TRUST"
expect "an archive the scan cannot open is an error" 2 scan absent "$d/marker.gz"
output_has "  and says which kind" "a gzip archive"
cp "$d/clean.bin" "$d/n0"
for i in 1 2 3 4 5 6 7 8 9; do mkzip "$d/n$i" "n=$d/n$((i - 1))"; done
expect "zips nested deeper than eight are an error" 2 scan absent "$d/n9"
expect "eight are searched" 0 scan absent "$d/n8"

# The shape checks.
printf 'MZ\x90\0 a PE file' >"$d/pe.bin"
printf '\x7fELF an ELF file' >"$d/elf.bin"
printf '\xcf\xfa\xed\xfe a Mach-O file' >"$d/macho.bin"
mkdir -p "$d/win/TaskDeck Rehearsal"
cp "$d/pe.bin" "$d/win/TaskDeck Rehearsal/TaskDeck.exe"
expect "shape: the Windows artifact holds TaskDeck.exe" 0 scan shape windows "$d/win"
cp "$d/elf.bin" "$d/win/TaskDeck Rehearsal/TaskDeck.exe"
expect "shape: a TaskDeck.exe that is not a PE file is refused" 1 scan shape windows "$d/win"
mkzip "$d/mac.zip" "TaskDeck Rehearsal.app/Contents/MacOS/TaskDeck=$d/macho.bin" \
    "TaskDeck Rehearsal.app/Contents/Info.plist=$d/clean.bin"
expect "shape: the macOS zip holds the bundle's binary" 0 scan shape macos "$d/mac.zip"
mkzip "$d/mac-bad.zip" "TaskDeck Rehearsal.app/Contents/Info.plist=$d/clean.bin"
expect "shape: a macOS zip without the bundle's binary is refused" 1 scan shape macos "$d/mac-bad.zip"
libs=()
for abi in arm64-v8a armeabi-v7a x86_64; do libs+=("lib/$abi/libtaskdeck.so=$d/elf.bin"); done
mkzip "$d/app.apk" "classes.dex=$d/clean.bin" "${libs[@]}"
expect "shape: an APK with the three ABIs passes" 0 scan shape android "$d/app.apk"
mkzip "$d/two.apk" "classes.dex=$d/clean.bin" "${libs[0]}" "${libs[2]}"
expect "shape: an APK without one of the ABIs is refused" 1 scan shape android "$d/two.apk"
output_has "  and says what it holds" "wanted exactly ['arm64-v8a', 'armeabi-v7a', 'x86_64']"
mkzip "$d/four.apk" "${libs[@]}" "lib/x86/libtaskdeck.so=$d/elf.bin"
expect "shape: an APK with a fourth ABI is refused" 1 scan shape android "$d/four.apk"
mkzip "$d/nolib.apk" "${libs[0]}" "${libs[1]}" "lib/x86_64/libother.so=$d/elf.bin"
expect "shape: an APK whose ABI lacks libtaskdeck.so is refused" 1 scan shape android "$d/nolib.apk"
expect "shape: an empty input is an error" 2 scan shape android "$d/empty-dir"
mkdir -p "$d/rw" "$d/rm" "$d/rl" "$d/rl2"
cp "$d/pe.bin" "$d/rw/taskdeck-recover.exe"
cp "$d/macho.bin" "$d/rm/taskdeck-recover"
cp "$d/elf.bin" "$d/rl/taskdeck-recover"
expect "shape: the recovery tool for Windows (PE)" 0 scan shape recover-windows "$d/rw"
expect "shape: the recovery tool for macOS (Mach-O)" 0 scan shape recover-macos "$d/rm"
expect "shape: the recovery tool for Linux (ELF)" 0 scan shape recover-linux "$d/rl"
expect "shape: a Linux tool that is a Mach-O file is refused" 1 scan shape recover-linux "$d/rm"
expect "shape: a Windows tool without .exe is refused" 1 scan shape recover-windows "$d/rl"
cp "$d/elf.bin" "$d/rl2/taskdeck-recover" && cp "$d/elf.bin" "$d/rl2/extra"
expect "shape: a second file beside the tool is refused" 1 scan shape recover-linux "$d/rl2"
expect "shape: an unknown kind is an error" 2 scan shape recover-plan9 "$d/rl"

finish

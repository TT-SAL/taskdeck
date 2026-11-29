#!/bin/bash
# Makes the macOS app bundle from a built binary (stage `release`; the release
# workflow's macos job runs it on CI's macOS runner):
#
#   bash scripts/mac-bundle.sh <binary> <out dir> <name> <identifier> <build number>
#
#   e.g. bash scripts/mac-bundle.sh target/aarch64-apple-darwin/release/TaskDeck out \
#            "TaskDeck Rehearsal" app.taskdeck.desktop.rehearsal 42
#
# makes <out dir>/<name>.app:
#   Contents/Info.plist        CFBundleIdentifier <identifier>, CFBundleName and
#                              CFBundleDisplayName <name>, CFBundleExecutable TaskDeck,
#                              CFBundlePackageType APPL, CFBundleShortVersionString
#                              from Cargo.toml's version, CFBundleVersion <build number>,
#                              LSMinimumSystemVersion the binary's own deployment
#                              target (its LC_BUILD_VERSION minos), NSHighResolutionCapable
#   Contents/MacOS/TaskDeck    the binary
#   Contents/Resources/TaskDeck.icns   from icon.png, with sips and iconutil
# then checks the plist (plutil -lint), signs the bundle ad hoc (codesign --force
# --sign -) and verifies it (codesign --verify --strict). Signing with the owner's
# own identity is a later step on the owner's Mac, not this script's.
#
# macOS only (sips, iconutil, plutil, codesign, otool); plain bash that runs
# under macOS's own /bin/bash 3.2.
set -euo pipefail

die() { echo "mac-bundle: $*" >&2; exit 1; }

[ "$#" -eq 5 ] || { echo "usage: bash scripts/mac-bundle.sh <binary> <out dir> <name> <identifier> <build number>" >&2; exit 2; }
bin="$1" outdir="$2" name="$3" ident="$4" build="$5"

root="$(cd "$(dirname "$0")/.." && pwd)"
[ -f "$bin" ] || die "no binary at $bin"
# Plain names only: they go into the plist unescaped and into a path.
echo "$name" | grep -Eq '^[A-Za-z0-9][A-Za-z0-9 ._-]{0,62}[A-Za-z0-9]$' || die "the name '$name' is not a plain name"
echo "$ident" | grep -Eq '^[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$' || die "the identifier '$ident' is not a reverse-DNS identifier"
echo "$build" | grep -Eq '^[0-9]{1,9}(\.[0-9]{1,9}){0,2}$' || die "the build number '$build' is not numeric"
for tool in sips iconutil plutil codesign otool; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is needed (macOS only)"
done

version="$(awk '/^\[package\]/ { p = 1; next } /^\[/ { p = 0 } p && /^version[ ]*=/ { gsub(/.*=[ ]*"|".*/, ""); print; exit }' "$root/Cargo.toml")"
echo "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || die "Cargo.toml's [package] version '$version' is not x.y.z"

# The deployment target the binary was built for, as the loader reads it.
minos="$(otool -l "$bin" | awk '/cmd LC_BUILD_VERSION/ { f = 1 } f && $1 == "minos" { print $2; exit }')"
[ -n "$minos" ] || minos="$(otool -l "$bin" | awk '/cmd LC_VERSION_MIN_MACOSX/ { f = 1 } f && $1 == "version" { print $2; exit }')"
echo "$minos" | grep -Eq '^[0-9]+(\.[0-9]+){0,2}$' || die "cannot read the binary's deployment target (got '$minos')"

app="$outdir/$name.app"
[ ! -e "$app" ] || die "$app already exists"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/TaskDeck"
chmod 755 "$app/Contents/MacOS/TaskDeck"

work="$(mktemp -d "${TMPDIR:-/tmp}/mac-bundle.XXXXXX")"
trap 'rm -rf "$work"' EXIT
iconset="$work/TaskDeck.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" "$root/icon.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" "$root/icon.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/TaskDeck.icns"

cat >"$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>en</string>
	<key>CFBundleDisplayName</key>
	<string>$name</string>
	<key>CFBundleExecutable</key>
	<string>TaskDeck</string>
	<key>CFBundleIconFile</key>
	<string>TaskDeck</string>
	<key>CFBundleIdentifier</key>
	<string>$ident</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleName</key>
	<string>$name</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>$version</string>
	<key>CFBundleVersion</key>
	<string>$build</string>
	<key>LSMinimumSystemVersion</key>
	<string>$minos</string>
	<key>NSHighResolutionCapable</key>
	<true/>
</dict>
</plist>
EOF
plutil -lint "$app/Contents/Info.plist"

codesign --force --sign - "$app"
codesign --verify --strict --verbose=2 "$app"
echo "mac-bundle: $app ($ident, version $version build $build, macOS $minos or later), signed ad hoc"

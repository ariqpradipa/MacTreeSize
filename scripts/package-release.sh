#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version=$(./scripts/bundle-macos.sh --version)
license="$PWD/LICENSE"
archive="MacTreeSize-$version-macOS-universal.zip"
cd dist

# Only the archive and its checksum belong in the release upload.
mkdir -p release
work=$(mktemp -d "$PWD/.package.XXXXXX")
trap 'rm -rf "$work"' EXIT
ditto -c -k --keepParent MacTreeSize.app "$work/$archive"

# Verify exactly what a user extracts, including executable permissions.
cd "$work"
ditto -x -k "$archive" .
app=MacTreeSize.app
binary="$app/Contents/MacOS/mactreesize"
plist="$app/Contents/Info.plist"
plutil -lint "$plist"
[[ "$(plutil -extract CFBundleShortVersionString raw -o - "$plist")" == "$version" ]]
[[ "$(plutil -extract CFBundleExecutable raw -o - "$plist")" == mactreesize ]]
[[ -x "$binary" && -s "$app/Contents/Resources/AppIcon.icns" ]]
cmp "$license" "$app/Contents/Resources/LICENSE.txt"
if ! lipo "$binary" -verify_arch arm64 x86_64; then
    echo "Missing a required architecture. Rebuild with ./scripts/bundle-macos.sh --universal." >&2
    exit 1
fi
codesign --verify --strict --all-architectures --verbose=2 "$app"

shasum -a 256 "$archive" > SHA256SUMS
shasum -a 256 -c SHA256SUMS
mv "$archive" SHA256SUMS ../release/

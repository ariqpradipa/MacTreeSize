#!/usr/bin/env bash
set -euo pipefail

APP_NAME="MacTreeSize"
BIN_NAME="mactreesize"
BUNDLE_ID="com.mactreesize.app"
export MACOSX_DEPLOYMENT_TARGET=13.0

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
APP_DIR="$DIST_DIR/${APP_NAME}.app"

cd "$ROOT_DIR"
metadata=$(cargo metadata --format-version 1 --no-deps --locked)
VERSION=$(plutil -extract packages.0.version raw -o - - <<< "$metadata")
TARGET_DIR=$(plutil -extract target_directory raw -o - - <<< "$metadata")
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Expected a numeric macOS version (X.Y.Z), found $VERSION" >&2
    exit 1
fi

case "${1:-}" in
    --version) echo "$VERSION"; exit 0 ;;
    --universal)
        cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin
        ;;
    "") cargo build --release --locked ;;
    *) echo "Usage: $0 [--universal | --version]" >&2; exit 2 ;;
esac

echo "==> Assembling $APP_NAME $VERSION..."
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "$ROOT_DIR/LICENSE" "$APP_DIR/Contents/Resources/LICENSE.txt"
binary="$APP_DIR/Contents/MacOS/$BIN_NAME"
if [[ "${1:-}" == --universal ]]; then
    lipo -create "$TARGET_DIR/aarch64-apple-darwin/release/$BIN_NAME" \
        "$TARGET_DIR/x86_64-apple-darwin/release/$BIN_NAME" -output "$binary"
else
    cp "$TARGET_DIR/release/$BIN_NAME" "$binary"
fi
chmod +x "$binary"

ICONSET_DIR="$DIST_DIR/AppIcon.iconset"
rm -rf "$ICONSET_DIR"
mkdir -p "$ICONSET_DIR"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ROOT_DIR/assets/icon.png" --out "$ICONSET_DIR/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$ROOT_DIR/assets/icon.png" --out "$ICONSET_DIR/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET_DIR"

cat > "$APP_DIR/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright © 2026 Ariq Pradipa Santoso. Licensed under GPL-3.0-only.</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>${MACOSX_DEPLOYMENT_TARGET}</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
PLIST

plutil -lint "$APP_DIR/Contents/Info.plist"
codesign --force --sign - "$APP_DIR"
codesign --verify --strict --all-architectures "$APP_DIR"

echo "==> Done! Bundle created at: $APP_DIR"
echo "    Launch with: open \"$APP_DIR\""

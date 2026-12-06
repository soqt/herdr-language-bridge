#!/bin/sh
# Wraps a release binary in "Herdr Language Bridge.app" and a
# drag-to-Applications disk image, then checks the image.
# Usage: scripts/package-macos.sh <release binary> <output.dmg>
#
# The bundle matches the one install-macos.command creates (executable name,
# bundle id, marker file, Info.plist), so each recognises the other's copy:
# keep the two in step.
set -eu
BIN=$1
DMG=$2
ROOT=$(CDPATH= cd "$(dirname "$0")/.." && pwd)
NAME="Herdr Language Bridge"
VERSION=$("$BIN" --version | awk '{print $2}')

STAGE=$(mktemp -d)
MOUNT=$(mktemp -d)
cleanup() {
  hdiutil detach "$MOUNT" -quiet 2>/dev/null || true
  rm -rf "$STAGE" "$MOUNT"
}
trap cleanup EXIT

APP="$STAGE/$NAME.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/HerdrBridge"
cp "$ROOT/assets/brand/AppIcon.icns" "$APP/Contents/Resources/AppIcon.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleIdentifier</key><string>local.herdrbridge.desktop</string>
  <key>CFBundleExecutable</key><string>HerdrBridge</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
printf '{"app":"HerdrBridge","version":"%s"}\n' "$VERSION" > "$APP/Contents/Resources/herdr-bridge.json"
# Ad-hoc signature, last: a file written into the bundle after signing makes
# macOS report the app as damaged. There is no Developer ID, so no notarization.
codesign --force --sign - "$APP"
codesign --verify --deep --strict "$APP"

ln -s /Applications "$STAGE/Applications"
mkdir -p "$(dirname "$DMG")"
rm -f "$DMG"
hdiutil create -quiet -volname "$NAME" -srcfolder "$STAGE" -fs HFS+ -format UDZO "$DMG"

# Check what people will get: the image mounts, the app keeps its signature
# and the executable inside it runs.
hdiutil verify -quiet "$DMG"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$MOUNT" "$DMG"
codesign --verify --deep --strict "$MOUNT/$NAME.app"
test "$("$MOUNT/$NAME.app/Contents/MacOS/HerdrBridge" --version)" = "herdr-zh-bridge $VERSION"
test -L "$MOUNT/Applications"
echo "Built $DMG ($NAME $VERSION)"

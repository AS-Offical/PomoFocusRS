#!/usr/bin/env bash
# Builds an unsigned .app inside a dmg from target/release/pomofocus.
# Usage, from the repository root: packaging/macos/build.sh <version> <outfile.dmg>
set -euo pipefail
VERSION="$1"
WORK="$(mktemp -d)"
APP="$WORK/dmg/PomoFocus.app/Contents"
mkdir -p "$APP/MacOS" "$APP/Resources" "$WORK/icon.iconset"
cp target/release/pomofocus "$APP/MacOS/"
cp LICENSE assets/fonts/OFL-*.txt "$APP/Resources/"
for s in 16 32 128 256 512; do
  cp "packaging/icons/hicolor/${s}x${s}/apps/pomofocus.png" "$WORK/icon.iconset/icon_${s}x${s}.png"
done
iconutil -c icns "$WORK/icon.iconset" -o "$APP/Resources/pomofocus.icns"
cat > "$APP/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>PomoFocus</string>
  <key>CFBundleIdentifier</key><string>io.github.as-offical.pomofocus</string>
  <key>CFBundleExecutable</key><string>pomofocus</string>
  <key>CFBundleIconFile</key><string>pomofocus</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
ln -s /Applications "$WORK/dmg/Applications"
hdiutil create -volname PomoFocus -srcfolder "$WORK/dmg" -ov -format UDZO "$2"
rm -rf "$WORK"

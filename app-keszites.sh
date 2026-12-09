#!/bin/sh
# Lefordítja a számológépet, és elkészíti belőle a Számológép.app alkalmazást.
set -e
cd "$(dirname "$0")"

echo "Fordítás... (az első alkalommal több percig is tarthat)"
cargo build --release

APP="Számológép.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cp target/release/szamologep "$APP/Contents/MacOS/szamologep"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Számológép</string>
    <key>CFBundleDisplayName</key>
    <string>Számológép</string>
    <key>CFBundleExecutable</key>
    <string>szamologep</string>
    <key>CFBundleIdentifier</key>
    <string>hu.sajat.szamologep</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleVersion</key>
    <string>1.0</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

# helyi (ad-hoc) aláírás, hogy a macOS gond nélkül elindítsa
codesign --force --deep -s - "$APP" 2>/dev/null || true

echo ""
echo "Kész: $(pwd)/$APP"
echo "Húzd át a Finderben az Alkalmazások mappába, vagy indítsd el dupla kattintással."

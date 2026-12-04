#!/usr/bin/env bash
# Installs the page engine runtime into a macOS Frameworks folder: the framework itself and the
# helper app that runs every one of its child processes.
# Usage: cef-macos.sh <frameworks-dir> <rollive-browser-helper> <bundle-id> <version>
# The runtime is the one the cef crate downloaded: under $CEF_PATH when set, else in target/.
set -euo pipefail

frameworks="$1"
helper_bin="$2"
bundle_id="$3"
version="$4"
root="$(cd "$(dirname "$0")/../../.." && pwd)"
helper="Rollive Helper"
framework_name="Chromium Embedded Framework.framework"

framework="$(find "${CEF_PATH:-$root/target}" -maxdepth 6 -type d -name "$framework_name" \
  -print -quit)"
if [[ -z "$framework" ]]; then
  echo "page engine runtime not found; build with --features browser first" >&2
  exit 1
fi

mkdir -p "$frameworks"
# A development bundle has no app around it; helpers find this process through its identifier.
if [[ ! -f "$frameworks/../Info.plist" ]]; then
  cat >"$frameworks/../Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>$bundle_id</string>
  <key>CFBundleName</key><string>Rollive</string>
  <key>CFBundlePackageType</key><string>APPL</string>
</dict>
</plist>
PLIST
fi
rm -rf "${frameworks:?}/$framework_name"
cp -R "$framework" "$frameworks/"

contents="$frameworks/$helper.app/Contents"
rm -rf "${frameworks:?}/$helper.app"
mkdir -p "$contents/MacOS"
cp "$helper_bin" "$contents/MacOS/$helper"
cat >"$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>$helper</string>
  <key>CFBundleIdentifier</key><string>$bundle_id.helper</string>
  <key>CFBundleName</key><string>$helper</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>LSUIElement</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
</dict>
</plist>
PLIST

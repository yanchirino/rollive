#!/usr/bin/env bash
# Makes the Tauri .app self-contained on macOS and packs it as a .dmg.
# libav comes from Homebrew as shared libraries, so they and every non-system library they pull
# in are copied into Contents/Frameworks and relinked; cloudflared is bundled for guest tunnels.
# With a third argument, the browser helper built with the `browser` feature, the page engine
# runtime and its helper app are installed next to them.
set -euo pipefail

app="$(cd "$1" && pwd)"
dmg="$2"
browser_helper="${3:-}"
frameworks="$app/Contents/Frameworks"
resources="$app/Contents/Resources"
binary="$app/Contents/MacOS/$(defaults read "$app/Contents/Info" CFBundleExecutable)"
mkdir -p "$frameworks"

foreign_libs() {
  otool -L "$1" | tail -n +2 | awk '{print $1}' | grep -E '^/(opt|usr/local)/' || true
}

relink() {
  local file="$1" dep name
  for dep in $(foreign_libs "$file"); do
    name="$(basename "$dep")"
    if [[ ! -f "$frameworks/$name" ]]; then
      cp -L "$dep" "$frameworks/$name"
      chmod u+w "$frameworks/$name"
      install_name_tool -id "@rpath/$name" "$frameworks/$name"
      relink "$frameworks/$name"
    fi
    install_name_tool -change "$dep" "@rpath/$name" "$file"
  done
}

relink "$binary"
install_name_tool -add_rpath "@executable_path/../Frameworks" "$binary" 2>/dev/null || true
if [[ -n "$browser_helper" ]]; then
  version="$(defaults read "$app/Contents/Info" CFBundleShortVersionString)"
  bundle_id="$(defaults read "$app/Contents/Info" CFBundleIdentifier)"
  "$(dirname "$0")/cef-macos.sh" "$frameworks" "$browser_helper" "$bundle_id" "$version"
  helper="$frameworks/Rollive Helper.app/Contents/MacOS/Rollive Helper"
  relink "$helper"
  install_name_tool -add_rpath "@executable_path/../../.." "$helper" 2>/dev/null || true
fi
for lib in "$frameworks"/*.dylib; do
  install_name_tool -add_rpath "@loader_path" "$lib" 2>/dev/null || true
done

cloudflared="${CLOUDFLARED:-$(command -v cloudflared || true)}"
if [[ ! -x "$cloudflared" ]]; then
  echo "cloudflared not found: install it or set CLOUDFLARED" >&2
  exit 1
fi
cp -L "$cloudflared" "$resources/cloudflared"
chmod 755 "$resources/cloudflared"

# Ad-hoc signature until a Developer ID certificate exists (task 16.2).
codesign --force --deep --sign - "$app"
codesign --verify --deep "$app"

rm -f "$dmg"
stage="$(mktemp -d)"
mount=""
trap '[[ -n "$mount" ]] && hdiutil detach "$mount" -quiet 2>/dev/null; rm -rf "$stage"' EXIT
mkdir "$stage/content"
cp -R "$app" "$stage/content/"
ln -s /Applications "$stage/content/Applications"
hdiutil create -volname "Rollive" -srcfolder "$stage/content" -ov -format UDRW \
  "$stage/rw.dmg" >/dev/null
# Finder only lays out volumes mounted under /Volumes.
mount="$(hdiutil attach "$stage/rw.dmg" -noautoopen | awk -F'\t' '/\/Volumes\//{print $NF}')"
# Finder stores the window layout in the volume; without a GUI session the default layout stays.
osascript <<EOF || true
tell application "Finder"
  tell disk "Rollive"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set bounds of container window to {200, 120, 740, 480}
    set arrangement of icon view options of container window to not arranged
    set icon size of icon view options of container window to 112
    set position of item "Rollive.app" of container window to {140, 170}
    set position of item "Applications" of container window to {400, 170}
    close
  end tell
end tell
EOF
sync
hdiutil detach "$mount" -quiet
mount=""
hdiutil convert "$stage/rw.dmg" -format UDZO -o "$dmg" >/dev/null
echo "$dmg"

#!/usr/bin/env bash
# Writes the updater manifest (latest.json) for a release from its signed bundles.
# Usage: updater-manifest.sh <tag> <owner/repo> <artifacts dir> [notes file]
set -euo pipefail

tag="$1"
repo="$2"
dir="$3"
notes_file="${4:-}"
base="https://github.com/$repo/releases/download/$tag"

# Updater target name, then the bundle each platform installs from.
targets=(
  "darwin-aarch64:*.app.tar.gz"
  "windows-x86_64:*-setup.exe"
  "linux-x86_64:*.AppImage"
)

platforms='{}'
for entry in "${targets[@]}"; do
  target="${entry%%:*}"
  pattern="${entry#*:}"
  bundle="$(find "$dir" -type f -name "$pattern" | head -n 1)"
  if [[ -z "$bundle" || ! -f "$bundle.sig" ]]; then
    echo "updater-manifest: no signed bundle for $target" >&2
    continue
  fi
  # GitHub stores release assets with spaces turned into dots.
  asset="$(basename "$bundle" | tr ' ' '.')"
  platforms="$(jq --arg target "$target" --arg url "$base/$asset" \
    --rawfile signature "$bundle.sig" \
    '. + {($target): {url: $url, signature: ($signature | rtrimstr("\n"))}}' <<<"$platforms")"
done

notes=""
if [[ -n "$notes_file" && -f "$notes_file" ]]; then
  notes="$(cat "$notes_file")"
fi

jq -n --arg version "${tag#v}" --arg notes "$notes" \
  --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --argjson platforms "$platforms" \
  '{version: $version, notes: $notes, pub_date: $date, platforms: $platforms}'

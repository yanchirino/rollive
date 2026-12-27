#!/usr/bin/env bash
# Cargo runner on macOS: signs the desktop binary with an Apple Development identity before it
# runs. Its team id keeps the keychain trusting every rebuild; ad-hoc and self-signed builds are
# trusted only by their exact hash, so the keychain asks again after each build.
# ROLLIVE_SIGNING_IDENTITY picks one; without any identity (CI) the program just runs.
set -euo pipefail
if [[ "$(basename "$1")" == rollive-desktop ]]; then
  identity="${ROLLIVE_SIGNING_IDENTITY:-$(security find-identity -p codesigning -v |
    awk '/"Apple Development/ { print $2; exit }')}"
  if [[ -n "$identity" ]]; then
    codesign --force --sign "$identity" --identifier com.rollive.app.dev "$1" 2>/dev/null || true
  fi
fi
exec "$@"

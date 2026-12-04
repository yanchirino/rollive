#!/usr/bin/env bash
# Windows reports paths with backslashes, so every separator matches either form.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
grep -v '^#' coverage-exclusions.txt | sed 's#/#[/\\\\]#g' | paste -sd'|' -

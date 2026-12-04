#!/usr/bin/env bash
# A script rather than an inline package.json command: pnpm runs those through cmd.exe on Windows,
# which never expands the exclusion list.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# Windows reports paths with backslashes, so every separator matches either form.
exclusions=$(grep -v '^#' coverage-exclusions.txt | sed 's#/#[/\\\\]#g' | paste -sd'|' -)

cargo llvm-cov --workspace --no-fail-fast --fail-under-lines 85 \
  --ignore-filename-regex "$exclusions"
pnpm -r run coverage

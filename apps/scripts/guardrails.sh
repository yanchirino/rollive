#!/usr/bin/env bash
# Project rules that no linter enforces; scans only files git would track.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

failed=0
fail() {
  echo "guardrail: $1"
  printf '  %s\n' "${@:2}"
  failed=1
}

files() { git ls-files -co --exclude-standard -- "$@"; }

name="o""bs"
hits=$(files | xargs grep -IlwiE "$name" 2>/dev/null)
[ -n "$hits" ] && fail "the reference app is never named outside openspec/" $hits

hits=$(files '*package.json' | xargs grep -nE '"[^"]+": "(\^|~|>|<|\*|latest)' 2>/dev/null)
[ -n "$hits" ] && fail "npm versions must be exact" "$hits"

hits=$(files '*Cargo.toml' | xargs awk '
  /^\[/ { deps = /dependencies/ }
  deps && /^[a-z0-9_-]+ *= *(\{[^}]*version *= *)?"[^="]/ { print FILENAME ":" FNR ": " $0 }')
[ -n "$hits" ] && fail "cargo versions must be pinned with =" "$hits"

hits=$(files 'apps/crates/*/src/*.rs' 'apps/desktop/src-tauri/src/*.rs' | xargs grep -lE '#\[cfg\(test\)\]' 2>/dev/null)
[ -n "$hits" ] && fail "tests live in tests/, not in src/" $hits

hits=$(files 'apps/desktop/src/*' 'apps/guest-web/src/*' | grep -E '\.(test|spec)\.')
[ -n "$hits" ] && fail "frontend tests live in tests/" $hits

hits=$(files 'apps/*.ts' 'apps/*.svelte' | grep -v '/bindings/' | xargs grep -nE ':\s*any\b|as any\b' 2>/dev/null)
[ -n "$hits" ] && fail "no any" "$hits"

exit $failed

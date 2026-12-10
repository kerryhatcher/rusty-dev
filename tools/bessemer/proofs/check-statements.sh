#!/usr/bin/env bash
# Compare the theorem statements in Gate/Spec.lean with statements.lock.
# A statement is the text from `theorem` up to `:=`, with spaces collapsed.
# Use `--update` to write the lock. Commit that change in a reviewed commit.
set -euo pipefail
cd "$(dirname "$0")"

current() {
  awk '
    /^theorem / { collecting = 1; text = "" }
    collecting {
      text = text " " $0
      if (index($0, ":=") > 0) {
        sub(/:=.*/, "", text)
        gsub(/[ \t]+/, " ", text)
        sub(/^ /, "", text); sub(/ $/, "", text)
        print text
        collecting = 0
      }
    }
  ' Gate/Spec.lean | while IFS= read -r statement; do
    printf '%s  %s\n' "$(printf '%s' "${statement}" | sha256sum | cut -d' ' -f1)" "${statement}"
  done
}

if [ "${1:-}" = "--update" ]; then
  current > statements.lock
  echo "Wrote statements.lock"
else
  current > "${TMPDIR:-/tmp}/statements.current"
  if ! diff -u statements.lock "${TMPDIR:-/tmp}/statements.current"; then
    echo "A theorem statement changed, was added, or was removed." >&2
    echo "A person must review it. Then run: ./check-statements.sh --update" >&2
    exit 1
  fi
fi

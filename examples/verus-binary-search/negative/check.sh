#!/usr/bin/env bash
# Check that Verus rejects wrong code. Run it with `verus` on the PATH.
#   always_none.rs  must fail: the contract is not met.
#   assume_false.rs must pass by default and fail with --no-cheating.
set -uo pipefail
cd "$(dirname "$0")"

fail() { echo "FAIL: $*" >&2; exit 1; }

out=$(verus always_none.rs 2>&1) && fail "always_none.rs verified, but it must not"
grep -q "postcondition not satisfied" <<<"${out}" || fail "always_none.rs failed for another reason:
${out}"
echo "ok: an unconditional None fails verification"

verus assume_false.rs >/dev/null 2>&1 || fail "assume_false.rs must verify when cheating is allowed"
out=$(verus --no-cheating assume_false.rs 2>&1) && fail "assume_false.rs passed with --no-cheating"
grep -q "not allowed with \`--no-cheating\`" <<<"${out}" || fail "assume_false.rs failed for another reason:
${out}"
echo "ok: --no-cheating rejects assume"

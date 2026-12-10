# Verification

Bessemer has a small verified core. This file says what the proofs give and what
they do not give. The guide is
[Formal verification](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md).

## Scope

The functions in `src/gate.rs` are verified with Charon, Aeneas, and Lean: the
tier check, the level calculation, the blocking count, and the gate decision.
`src/engine.rs` calls them. No other code is verified. The rest of Bessemer
(the rules, the file scans, and the reports) has tests only.

## Theorems

The statements are in `proofs/Gate/Spec.lean`. The proofs are in
`proofs/Gate/Proofs.lean`.

| Theorem | In plain words | Preconditions |
|---------|----------------|---------------|
| `Gate.Spec.level_reached_spec` | The level is at most 3. Level n is reached if and only if tiers 1 to n are all full. | None |
| `Gate.Spec.blocking_never_spec` | With `fail-on = never`, no finding blocks the gate. | None |
| `Gate.Spec.blocking_error_spec` | With `fail-on = error`, the blocking count is the number of errors. | None |
| `Gate.Spec.blocking_warn_spec` | With `fail-on = warn`, the blocking count is errors plus warnings. | `errors + warnings <= U32.max` |
| `Gate.Spec.gate_passed_error_spec` | With `fail-on = error`, the gate passes if and only if there are no errors. | None |

`tier_full` and `gate_passed` for the other thresholds have no theorem. The
engine tests check them against the earlier code for small inputs.

## Trusted base

- Rust `nightly-2026-11-25` (Charon only) and the profile `overflow-checks = true`
  in `[profile.release]` of `Cargo.toml`
- Charon `0.1.338` and Aeneas `nightly-2026.12.10-0a8562f` (pins in `versions.env`)
- Lean `v4.36.0` and its kernel
- The Aeneas model of the standard library

## Axioms

No axioms other than `propext`, `Classical.choice`, and `Quot.sound`. The proof
job checks each theorem with `#print axioms` (see `proofs/Check.lean`).

## Out of scope

Timing and other side channels; code that is not extracted; callers that break
the preconditions; a release build with `overflow-checks` off; targets other
than x86-64 Linux. The size of the proofs here is small, because the functions
are small. Real projects need much more proof for each line of Rust.

## How to check

Install the tools from `versions.env`, then run these commands in this
directory.

- `just extract` extracts the code again and updates `proofs/Gate/Code`.
- `just drift` compares a fresh extraction with the committed files.
- `just prove` builds the proofs with `lake build --wfail` and compares the
  theorem statements with `proofs/statements.lock`.

The workflow `.github/workflows/verify.yml` runs a drift job and a proof job.
Run `just prove` after a change to a statement, and update the lock only in a
reviewed commit (`proofs/check-statements.sh --update`).

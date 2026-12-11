# Verification

Bessemer has a small verified core. This file says what the proofs give and what
they do not give. The guide is
[Formal verification](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md).

## Scope

The functions in `src/gate.rs` are verified with Charon, Aeneas, and Lean: the
tier check, the level calculation, the blocking count, and the gate decision.
`src/engine.rs` calls them: the pass or fail decision of the gate is the value of
`gate::gate_passed`, and the exit status follows that value. No other code is verified. The rest of Bessemer
(the rules, the file scans, and the reports) has tests only.

## Theorems

The statements are in `proofs/Gate/Spec.lean`. The proofs are in
`proofs/Gate/Proofs.lean`.

| Theorem | In plain words | Preconditions |
|---------|----------------|---------------|
| `Gate.Spec.level_reached_spec` | The level is at most 3. Level n is reached if and only if tiers 1 to n are all full. | None |
| `Gate.Spec.blocking_never_spec` | With `fail-on = never`, no finding blocks the gate. | None |
| `Gate.Spec.blocking_error_spec` | With `fail-on = error`, the blocking count is the number of errors. | None |
| `Gate.Spec.blocking_warn_spec` | With `fail-on = warn`, the blocking count is errors plus warnings, capped at `u32::MAX`. | None |
| `Gate.Spec.gate_passed_error_spec` | With `fail-on = error`, the gate passes if and only if there are no errors. | None |
| `Gate.Spec.gate_passed_warn_spec` | With `fail-on = warn`, the gate passes if and only if there are no errors and no warnings. | None |
| `Gate.Spec.gate_passed_never_spec` | With `fail-on = never`, the gate always passes. | None |

`tier_full` has no theorem. The engine tests check it for small inputs, and the
property tests check it for all `u32` pairs.

The proofs do not cover how the engine builds the inputs and the message:
the conversion from the configuration (`FailOn`) to the threshold, the count of
errors and warnings in the summary, and the text of the reason. Unit tests cover
them.

## Trusted base

- Rust `nightly-2026-11-25` (Charon only) and the profile `overflow-checks = true`
  in `[profile.release]` of `Cargo.toml`
- Charon `0.1.338` and Aeneas `nightly-2026.12.10-0a8562f` (pins in `versions.env`)
- Lean `v4.36.0` and its kernel
- The Aeneas model of the standard library, including `core::num::u32::saturating_add`
  (the sum capped at `u32::MAX`), which the `blocking` count uses for `fail-on = warn`

## Axioms

No axioms other than `propext`, `Classical.choice`, and `Quot.sound`. The proof
job checks each theorem with `#print axioms` (see `proofs/Check.lean`).

## Out of scope

Timing and other side channels; code that is not extracted; callers that break
the preconditions; a release build with `overflow-checks` off; targets other
than x86-64 Linux. The size of the proofs here is small, because the functions
are small. Real projects need much more proof for each line of Rust.

## Review of changes

`.github/CODEOWNERS` names an owner for each file that sets what the proofs
mean: `Spec.lean`, `statements.lock`, `check-statements.sh`, `Check.lean`, the
handwritten model files (`FunsExternal.lean`, `TypesExternal.lean`), the
`lakefile.lean`, `lake-manifest.json` and `lean-toolchain` pins, `versions.env`,
this file, and the verified core `src/gate.rs`. The workflow
`.github/workflows/verify.yml` is already covered by the rule for
`.github/workflows/`.

A reviewer of a change to these files checks:

1. **Statements.** Each changed theorem in `Spec.lean`: does it still say the
   right thing in plain words? Compare it with the table above.
2. **Preconditions.** Each new or changed hypothesis. A hypothesis is a
   precondition that callers must meet. Find the caller (`src/engine.rs`) and
   check that it meets the precondition.
3. **Postconditions.** A weaker conclusion is a weaker proof, even when the
   build passes.
4. **Statement lock.** A change to `statements.lock` must agree with the change
   in `Spec.lean`, and the commit message must say why. Do not accept a lock
   update that is not in the same pull request as the change to `Spec.lean`.
5. **Trusted assumptions.** Any new `axiom`, any change to the model files, and
   any change to the "Trusted base" list above.
6. **Pins.** A change to `versions.env`, the lake files, or `lean-toolchain`:
   was the extraction run again (`just drift`) and the proofs built (`just prove`)?
7. **Generated code.** The diff of `proofs/Gate/Code` shows what changed in the
   extracted model.

### Gap: code owner review is not required

The ruleset `Protect main` does not set `require_code_owner_review`, and it
needs zero approving reviews. `CODEOWNERS` therefore requests a review but does
not block a merge without one. The repository has one maintainer, who is the
code owner of every file in the list. If the project gets a second maintainer,
turn on **Require review from Code Owners** in the ruleset and set at least
one required approval.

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

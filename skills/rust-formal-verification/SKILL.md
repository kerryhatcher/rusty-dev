---
name: rust-formal-verification
description: Optional formal verification of a small Rust core with Charon, Aeneas, and Lean 4, or with Verus contracts. Use when deciding whether a function needs a proof (assurance ladder from proptest to Miri, Kani, and Lean), writing a verified-core crate, extracting Rust to Lean, writing or repairing Lean proofs with step, step*, and scalar_tac, setting up drift and proof CI jobs, or reviewing theorem statements, preconditions, and axioms.
license: MIT
metadata:
  author: kerryhatcher
  repository: https://github.com/kerryhatcher/rusty-dev
---

# Rust Formal Verification (Charon, Aeneas, Lean 4)

Prove that a small, safe Rust function meets a specification for all inputs that satisfy its preconditions. Pair with `rust-dev` for lints, CI, and supply-chain rules. The full guide is [formal-verification.md](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md). Read it before you set up a project.

Tool pins in the guide were tested on 2026-12-10: Aeneas `nightly-2026.12.10-0a8562f`, Lean `v4.36.0`, Rust `nightly-2026-11-25` (for Charon only). Read the project's `versions.env`, `lean-toolchain`, and `lakefile.lean` for the real pins. Never run `lake update` or change a pin unless the user asks.

## When to use a proof

Climb the assurance ladder only as far as the risk needs. Stop at the first step that covers it.

1. `proptest` and `cargo-fuzz`: finds defects, does not prove that none remain.
2. Miri: undefined behavior in `unsafe` code, on the executions that run.
3. Kani: bounded model checking of panics, overflow, and assertions. Loops need an unwinding bound.
4. Lean proof: a property for all inputs, checked by the Lean kernel. It costs much more than the Rust code. Use it for a small, stable, high-value core, for example a parser invariant, a state machine, or arithmetic that must not overflow.

Do not use a Lean proof for code with I/O, `unsafe`, floats, `dyn Trait`, or many dependencies. A proof says nothing about side channels, the compiler, code that is not extracted, callers that break the preconditions, or a build profile that was not extracted.

For concurrent or stateful service changes, start with the invariant the
customer observes. Compare implementation histories with a simple model
under cancellation, timeouts, and injected failures. Record seeds and
revisions for replay. Use these checks as validation evidence alongside
any proof, and state which schedules, failures, and environments were covered.

[AWS S3 Express validation](https://www.amazon.science/publications/validating-a-high-performance-cloud-object-store-with-lightweight-formal-methods) ·
[Dropbox sync testing](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine)

## Verified-core rules

- Put the verified code in a small safe module or crate that production code calls directly. Do not write a separate "model" of it.
- Extracts: integers, `bool`, structs, enums, `match`, `Vec`, slices, arrays, generics with trait bounds, `Fn` closures, `for` over ranges and slices, `while`, `wrapping_*`/`checked_*`/`saturating_*`.
- Extracts only as an axiom (no known behavior): `Cell`, `RefCell`, `Rc`, `Arc`, `HashMap`, `BTreeMap`, `String`, iterator adapters, `u32::pow`, and calls into other crates.
- Fails to extract: `dyn Trait`, function pointers, floats, `return` in a nested loop, `break` to an outer loop, `async`, raw pointers.
- Extraction follows the build profile's `overflow-checks`. Set `overflow-checks = true` in the workspace-root `[profile.release]`, because the proofs assume checked arithmetic.

## Commands

```bash
# Extract one module of a crate. Select the crate with -p in a workspace.
charon cargo --preset=aeneas --start-from crate::gate --dest-file=gate.llbc -- --lib
aeneas -backend lean gate.llbc -dest proofs -subdir /Gate/Code -split-files -namespace Gate

# Build the proofs. A warning or a sorry fails the build.
cd proofs && lake build --wfail
```

The project `justfile` should have `extract`, `drift`, and `prove` recipes. `just ci` does not run them. Run `just drift` and `just prove` before you report a change complete. For each top-level theorem, check the axioms with `#print axioms`; only `propext`, `Classical.choice`, and `Quot.sound` are expected.

## Proof workflow

1. Write the property in plain words.
2. Write the theorem statement in `Spec.lean`. Ask a person to approve it before you prove it.
3. Prove it. Use `step`, `step*`, `scalar_tac`, and `agrind`. The old name `progress` is now `step`. Do not use `omega`, `linarith`, `nlinarith`, `all_goals`, or `step* <;> …` (Aeneas style rules, not soundness rules). Do not run `lake clean`.
4. For a loop, use `loop.spec_decr_nat` with an invariant and a decreasing measure. If `apply` cannot infer the state type, use `refine` with explicit `(α := …) (β := …)` and give the measure, invariant, and start state. A private general lemma (`spec_gen`) is the usual pattern.
5. Build with `lake build --wfail` until it passes.

The Aeneas repository has agent documents in `documentation/skills/` (Apache-2.0): `aeneas-tactics-quickref`, `proof-patterns`, and others. Link to them. They change with each nightly, so check that they match the pinned tag. `lean-lsp-mcp` is optional for small proofs and useful for long ones.

## Verus (alternative route)

Verus proves a contract (`requires`, `ensures`, loop `invariant`, `decreases`) that sits in the Rust source, with an SMT solver (Z3). The guide section [Verus](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md#verus) and the tested example `examples/verus-binary-search` have the details. Pick one route for each function.

```bash
cargo verus verify --locked                      # prove, vstd included
cargo verus focus --locked -- --no-cheating      # prove, reject assume/admit/external_body in this crate
verus negative/always_none.rs                    # a negative test: must fail
```

- Read `versions.env` for the pins: Verus release and sha256, Rust version, and the `vstd` version in `Cargo.toml`. Change them together, and only when the user asks.
- Do not put `--no-cheating` on `cargo verus verify`. It reaches `vstd` and fails.
- Never add `assume`, `admit`, `#[verifier::external_body]`, `assume_specification`, or an `axiom`. Never edit `requires`, `ensures`, or the executable code to make a proof pass. If the proof does not work, report the Verus error and say whether the contract looks false. `--no-cheating` does not catch a weakened contract, so a person reviews that diff.
- State both outcomes in `ensures` (for example `Some` and `None`). Keep a negative test that shows a cheating body fails, and check its error message.
- A person reviews `requires`, `ensures`, the trusted modules, and the pins. List the trusted base in `VERIFICATION.md`: Verus, Z3, the Rust compiler, `vstd`, and every assumption.

## Guard rules

Never do these to make a proof pass, unless the user agrees in this conversation:

- Do not edit a generated file (`proofs/**/Code/*`). Change the Rust code and extract again.
- Do not weaken a theorem: do not add a hypothesis, weaken a postcondition, or delete or comment out a theorem. A passing build does not show that the theorem still says the right thing.
- Do not edit `Spec.lean` or `statements.lock`.
- Do not add `sorry`, `admit`, `native_decide`, or an `axiom`. The Aeneas agent documents suggest a local `private axiom` for a missing spec. Do not follow that advice here. Stop and ask a person.
- Do not change a pin (`versions.env`, `lean-toolchain`, `lakefile.lean`, `lake-manifest.json`) to make a build pass.

If the proof does not work, stop. Report the goal state, and say whether the statement looks false (for example, test it with `#eval` on a counterexample). Do not change the statement. In a test, an agent found that a theorem was false, added a hypothesis, explained it, and the build passed. The change was honest, but only a person can decide that it is the right one.

## What a person must review

- Theorem statements and every hypothesis in them (a hypothesis is a precondition that callers must meet).
- The specification in plain words.
- Every `axiom` and the external files `FunsExternal.lean` and `TypesExternal.lean`.
- Changes to pins.
- The diff of the generated Lean code.

A person does not need to read the proof bodies, because the kernel checks them. Put `Spec.lean`, `statements.lock`, the external files, `versions.env`, and `VERIFICATION.md` under `CODEOWNERS`. List theorems, preconditions, axioms, the trusted base, and what is out of scope in `VERIFICATION.md`.

## Lean CI

Use two jobs, with pins from `versions.env` and actions pinned by full SHA:

- **Drift**: extract again into a fresh directory and compare with `diff -r` (exclude the two handwritten External files). Also check that the release profile has checked arithmetic.
- **Proof**: `lake build --wfail`, then an axiom allow-list check. Cache the Lean and Mathlib build (about 2 GB).

See the [Lean CI guide](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md#ci) for the complete workflows.

## Verus CI

Install the pinned Rust toolchain and verify the downloaded Verus release checksum. Run `cargo verus verify --locked`, then `cargo verus focus --locked -- --no-cheating`, the negative tests, and `cargo test --locked`. See the [Verus CI guide](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md#ci-1) for the full workflow.

Bessemer checks for proof controls in project files. The verification jobs establish whether the proof obligations pass. See the [Bessemer checks](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md#bessemer-checks) for the Lean and Verus rule sets.

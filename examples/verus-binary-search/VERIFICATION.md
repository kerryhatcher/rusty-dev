# Verification

This example shows a Rust function with a contract that [Verus](https://verus-lang.github.io/verus/guide/)
proves for every input. The guide is
[Formal verification](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md).

## Scope

One function: `binary_search` in `src/lib.rs`. No other code is verified. For input that meets the `requires` clause, Verus also
checks the arithmetic and the indexing in the function: no overflow and no out-of-bounds index.

## The contract

| Part | In plain words |
|------|----------------|
| `requires sorted(v@)` | **Caller obligation.** The slice is sorted in ascending order. The function does not check this. |
| `Some(i)` | The index is less than the length, and `v[i]` equals the key. |
| `None` | No element of the slice equals the key. |

The contract covers both outcomes. A contract that only proves "if `Some(i)`, then `v[i] == key`" would
accept a function that always returns `None`. The second part rules that out.
`negative/always_none.rs` shows this: Verus rejects it.

## How the proof works

- **Loop invariant.** At the start of each round, every element before `lo` is less than the key,
  every element from `hi` on is greater than the key, and `lo <= hi <= v.len()`.
  When the loop ends (`lo == hi`), no element can equal the key. That proves the `None` branch.
- **Termination measure.** `decreases hi - lo`. Each round makes the interval smaller, so the
  loop ends. Verus checks this.
- **Proof-only code.** `sorted` is a specification function. Verus removes it from the compiled
  code. The compiled function is the plain Rust loop.

## What is trusted

- Verus `0.2026.12.06.d8ac11a`, its Z3 `4.16.0`, and the Rust compiler `1.100.1` that it links to.
  Pins are in `versions.env`. A bug in them can make a false proof.
- `vstd`, the Verus standard library. Its specifications of `Vec`, slices, and `Option` are trusted
  (`cargo verus verify` also checks the proofs in `vstd`, but not the match between its model and the
  real Rust standard library). Refer to the
  [trusted components](https://verus-lang.github.io/verus/guide/tcb.html).
- The `requires` clause and the `ensures` clause. A person must review them. A contract that is
  too weak or too strong still verifies.
- The `verus!` macro and the erasure of proof code.

In this crate no item is trusted by an annotation: `cargo verus focus -- --no-cheating`
rejects `assume`, `admit`, and `external_body` in the crate. `negative/assume_false.rs`
shows that mode rejecting an `assume`. (`--no-cheating` cannot apply to `vstd`, which uses these
items, so the command skips the dependencies with `focus`.)

## Out of scope

- A caller that gives an unsorted slice. The proof assumes `requires sorted(v@)`, so it says nothing
  about the result, or about panics, for other input.
- Timing and other side channels.
- Targets and compilers other than the pinned ones.

## How to check

Install the tools from `versions.env`, then run these commands in this directory.

- `just verify` proves the contract (`cargo verus verify --locked`).
- `just no-cheating` proves it again and rejects trusted assumptions.
- `just negative` checks that wrong code fails.
- `just test` runs the ordinary tests on the same source (`cargo test --locked`).

The workflow `.github/workflows/verus.yml` runs all four.

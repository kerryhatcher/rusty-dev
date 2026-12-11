# Formal Verification

Use this guide when a small part of a Rust project must be correct for all
inputs, not only for the inputs that tests try. The method is a **verified
core**. You extract a small safe Rust crate into Lean 4, state a theorem about
it, and the Lean kernel checks the proof.

Most projects do not need this. Tests, fuzzing, and Miri find most defects at a
much lower cost. Add a verified core only for logic whose failure is costly and
whose rules you can write down: a parser, an access decision, a gate, an
encoding, or a cryptographic routine. The track is opt-in. A project that does
not use it follows the other guides only.

> **Status of the facts.** The tool names, versions, commands, and results in
> this guide were checked on 2026-12-10 against the tool documentation or by a
> test run. Aeneas and Charon have no versioned releases, only nightly builds, so
> repeat the checks before you pin a new version. Items that the checks did not
> confirm are not in this guide.

## The assurance ladder

Each step costs more than the step before it. It also covers a different class
of defect. Stop at the first step that covers the risk.

| Step | Tool | What it covers | Limit |
|------|------|----------------|-------|
| 1 | Property tests and fuzzing (`proptest`, `cargo-fuzz`) | Defects that random or guided inputs reach. Refer to [Testing strategy](testing.md). | Finds defects. Does not prove that none remain. |
| 2 | [Miri](https://github.com/rust-lang/miri) | Undefined behavior in `unsafe` code: out-of-bounds access, use after free, uninitialized data, misaligned access, invalid values, and data races. It also finds aliasing violations under the experimental Stacked Borrows and Tree Borrows models. | It checks only the executions that it runs. The Miri README says that it misses defects in other executions. |
| 3 | [Kani](https://model-checking.github.io/kani/) (0.68.0, 2026-09-16) | A bit-precise model checker. For all inputs that you declare with `kani::any()`, it checks panics, overflow, undefined behavior checks, assertions, and contracts. It accepts `unsafe` code. | Loops need an unwinding bound. A bound that is too low fails the proof, and bounded inputs prove less than the property that you need. Its checks for undefined behavior are partial. It does not cover data races, aliasing violations, or unaligned raw-pointer reads. |
| 4 | [Aeneas](https://github.com/AeneasVerif/aeneas) and [Lean 4](https://lean-lang.org/) | A proof, for all inputs, that a safe function meets a specification that you write. The Lean kernel checks the proof. | The proof applies to the extracted subset of safe Rust only. Writing the specification and the proof costs much more than the Rust code. |

Other Rust verifiers exist. They suit other trade-offs and are not part of this
guide.

| Tool | What it does | Status on 2026-12-10 |
|------|--------------|----------------------|
| [Verus](https://github.com/verus-lang/verus) | Proves that executable Rust meets its specifications. It uses an SMT solver. Refer to [Verus](#verus). | Active. The README says that features can be broken. |
| [Creusot](https://github.com/creusot-rs/creusot) | Deductive verifier. It translates to Coma, the Why3 intermediate language. | Active. Release v0.16.0. |
| [Prusti](https://github.com/prusti/prusti) | Verifier that uses Viper. | The README calls it a prototype. |
| [Flux](https://github.com/flux-rs/flux) | Refinement type checker for Rust. | Nightly builds only. |

Do not mix this up with extraction tools. [hax](https://github.com/cryspen/hax)
(`cargo hax into lean`) translates Rust to several proof assistants. Its README
recommends the Charon and Aeneas route for Lean. A report by Symbolic Software
(2026-04-07) claims that some hax verifications cover less than they appear to
cover. This guide did not check the claims itself. Read the report before you
rely on a hax proof.

Why Lean and Aeneas? Aeneas translates safe Rust to a pure functional program in
Lean, so the proofs are ordinary Lean proofs about ordinary functions. The Lean
kernel is the only checker that you must trust for the proof itself. The
[SymCrypt](https://www.microsoft.com/en-us/research/blog/verifying-rust-cryptography-in-symcrypt-from-standards-to-code/)
project at Microsoft uses this method for cryptography.

## What a proof gives and what stays trusted

A proof gives one thing: for the extracted Lean function, the theorem holds for
all inputs that meet the stated preconditions. Check these points before you
claim more.

**The trusted base.** You must still trust each of these. This list follows the
trust assumptions of the SymCrypt paper
([arXiv 2609.15648](https://arxiv.org/abs/2609.15648)).

- The Rust compiler, and the way that you build the release.
- Charon, which extracts the Rust code, and Aeneas, which translates it to
  Lean. Their soundness is not proved end to end. The README of Aeneas does not
  claim it. The ICFP 2024 paper proves that the symbolic execution of Aeneas
  correctly implements a borrow checker.
- The Lean kernel, and the Lean tactics that you use, for example `native_decide`
  and `bv_decide`. These compile code and add to the trusted base.
- The Aeneas model of the Rust standard library. Items that it does not model
  become `axiom` declarations (see [Verified-core rules](#verified-core-rules)).
- Your specification. A person must read it. A proof of a wrong specification
  is worth nothing.

**Out of scope.** A proof of functional correctness does not cover:

- Side channels, such as timing. The SymCrypt paper verifies functional
  correctness only.
- Code that you did not extract: other crates, `unsafe` code, and the calls that
  became axioms.
- Callers that break the preconditions of the theorem.
- The build target. State which targets the proof applies to.

**Arithmetic.** Extraction follows the `overflow-checks` setting of the profile
that Charon builds with.

- With overflow checks on (the default `dev` profile), `x + 1` becomes a
  checked addition that fails on overflow. The theorem must show that it does
  not fail. It carries a precondition such as `x < U32.max`.
- With overflow checks off, or with `charon cargo … -- --release`, `x + 1`
  becomes `wrapping_add`.

A theorem is true only for the profile that you extracted. A release build that
wraps is not covered by a proof of checked arithmetic. Set
`overflow-checks = true` in `[profile.release]`, or extract with `--release`,
and check this in CI. Cargo reads `[profile.*]` only from the root manifest of a
workspace. It ignores the profile section of a member crate. In a workspace, set
the profile in the root `Cargo.toml`.

## Verified-core rules

Put the code that you verify in a safe, small module that calls the Rust
standard library only. The production code calls this module directly. Do not
write a second "model" of the code in a different style, because the proof then
says nothing about the production code.

1. **No `unsafe`.** Aeneas supports a subset of safe Rust only.
2. **No I/O and few dependencies.** A path dependency is not extracted. A call
   into another crate becomes an `axiom` with no known behavior. Extract the
   other crate too, or keep the logic in one crate.
3. **Use these Rust features.** They extract and the Aeneas library models
   them:
   - integers, `bool`, structs, enums, and `match`
   - `Vec`, slices, arrays, and indexing
   - generic functions with trait bounds, associated types, and `impl Trait`
   - closures with `Fn` bounds
   - `for` over ranges and slices, and `while` loops
   - `wrapping_*`, `checked_*`, and `saturating_*` integer methods
   - `u128` and `as` conversions between integers
4. **These features extract only as axioms.** The signature is known, but the
   behavior is not, so you cannot prove anything about it until you write a
   model: `Cell`, `RefCell`, `Rc`, `Arc`, `HashMap`, `BTreeMap`, `String`,
   `&str` methods, iterator adapters such as `map` and `fold`, and
   `u32::pow`. Use arrays, slices, and `Vec` in the core.
5. **These features fail to extract.** Do not use them in the core:
   - `dyn Trait` (error: "Dynamic trait method calls are not supported yet")
   - function pointers (error: "Arrow types are not supported yet")
   - floating-point numbers
   - `return` inside a nested loop, and `break` to an outer loop
   - concurrency, `async`, and raw pointers
6. **Loops need a proof.** The proof of a loop needs an invariant and a measure
   that decreases. Plan for this effort. A loop with no nested control flow is
   the simplest form.
7. **Write the property in plain words first.** For example: "The gate fails if
   and only if a failing rule has a severity at or above `fail-on`." Then write
   the theorem.

To extract one module of an existing crate, use `--start-from` with the lib
target:

```bash
charon cargo --preset=aeneas --start-from crate::gate --dest-file=gate.llbc -- --lib
```

Without `--start-from`, Charon extracts the whole crate, and unsupported items
in other modules cause errors. A package that has both a library and a binary
with the same name can match the binary. Pass `-- --lib`.

To mark an item that you do not want to extract, use `#[charon::opaque]`
(it becomes an `axiom`) or `#[charon::exclude]` (it is left out). The crate
needs these lines:

```rust
#![feature(register_tool)]
#![register_tool(charon)]
```

These lines need a nightly compiler. Do not add them to a crate that builds on
stable. Keep the verified module free of these attributes, or put the lines in
a crate that you only build for extraction. This case has not been tested.

## Layout

Keep the generated code, the models, the specifications, and the proofs in
separate places. This tree is an example.

```text
my-crate/
├── Cargo.toml
├── src/gate.rs               # the verified module
├── versions.env              # the tool pins (see Pins and upgrades)
├── VERIFICATION.md           # the trust statement
└── proofs/
    ├── lakefile.lean         # requires aeneas at a commit
    ├── lake-manifest.json    # committed
    ├── lean-toolchain        # committed
    ├── statements.lock       # the lock of theorem statements
    ├── Gate.lean             # root: imports Gate.Code.Funs, Gate.Spec, Gate.Proofs
    └── Gate/
        ├── Code/             # generated; never edit
        │   ├── Types.lean
        │   └── Funs.lean
        ├── Spec.lean         # theorem statements; needs review
        └── Proofs.lean       # proofs
```

- The root file `Gate.lean` must import every module, including `Gate.Proofs`.
  Lake builds only the modules that the root imports, so a proof file that the
  root does not import is not checked.
- Commit the generated `Types.lean` and `Funs.lean`. Never edit them. A CI job
  extracts the code again and compares it (see [CI](#ci)).
- If the crate has opaque items, Aeneas writes `FunsExternal_Template.lean` and
  `TypesExternal_Template.lean`. Copy them to `FunsExternal.lean` and
  `TypesExternal.lean` and put the models there. These files hold the only
  `axiom` declarations that you accept.
- Commands (Linux, x86-64):

  ```bash
  charon cargo --preset=aeneas --dest-file=gate.llbc
  aeneas -backend lean gate.llbc -dest proofs -subdir /Gate/Code -split-files -namespace Gate
  ```

  In a workspace with more than one crate, select the verified crate with
  `charon cargo … -- -p <crate>`. Otherwise Charon extracts every member to the
  same file. The `-p` option was not tested.

## Pins and upgrades

Aeneas and Charon publish only nightly builds, and every release on the Aeneas
page is a pre-release. A project must pin every part, or its proofs can break
without a change in the project.

| Pin | Follows from the Aeneas tag? | Where to write it |
|-----|------------------------------|-------------------|
| Aeneas release tag (`nightly-<date>-<hash>`) | It is the root | `versions.env` |
| SHA-256 of `aeneas-linux-x86_64.tar.gz` | Per tag | `versions.env` |
| Aeneas commit (40 characters) | Same as the tag | `proofs/lakefile.lean` |
| Charon commit | Yes. The tarball holds the matching binary, and Aeneas names the commit in `charon-pin`. | Record the output of `charon version` |
| Rust nightly for Charon | Yes. The `rust-toolchain` file in the tarball names it. | `versions.env` |
| `lean-toolchain` | Yes. Copy it from `backends/lean/lean-toolchain` of the Aeneas commit. | `proofs/lean-toolchain` |
| Mathlib | Yes. Aeneas names the tag. | `proofs/lake-manifest.json` (run `lake update`, then commit it) |

`versions.env` example:

```bash
AENEAS_TAG=nightly-2026.12.10-0a8562f
AENEAS_SHA256=d6234cb3ce6ed4e634c6983e45defbc9f78003665d1f3a073e0c8428ef3f64c8
RUST_NIGHTLY=nightly-2026-11-25
```

`proofs/lakefile.lean` example. Use the full 40-character commit of the tag, not
a branch, a tag, or a short hash:

```lean
import Lake
open Lake DSL

require aeneas from git
  "https://github.com/AeneasVerif/aeneas" @ "0a8562fa5bf989a4ecfd7d89af51f6b70509142b" / "backends/lean"

package «gate»

@[default_target] lean_lib «Gate»
```

**Install.** The route with the least effort is the prebuilt nightly archive:

```bash
. ./versions.env
curl -fsSL -o aeneas.tar.gz "https://github.com/AeneasVerif/aeneas/releases/download/${AENEAS_TAG}/aeneas-linux-x86_64.tar.gz"
echo "${AENEAS_SHA256}  aeneas.tar.gz" | sha256sum -c -
mkdir -p aeneas && tar -xzf aeneas.tar.gz -C aeneas   # aeneas, charon, charon-driver, backends/lean
export PATH="$PWD/aeneas:$PATH"
rustup toolchain install "${RUST_NIGHTLY}" --profile minimal -c rustc-dev -c llvm-tools -c rust-src
```

Charon uses its own Rust nightly. A `rust-toolchain.toml` in your project does
not conflict with it. Install Lean with [elan](https://github.com/leanprover/elan)
(`lake exe cache get` then downloads the Mathlib build). Plan for about 15 GB of
disk space, because the proof project builds Mathlib. Set `MATHLIB_CACHE_DIR` to
a disk with enough space. The `/tmp` directory is small on many systems.

**Integrity.** The release page publishes no checksum or attestation. GitHub
shows a `digest` for each asset. It is a hash of the uploaded file and shows
that a download changed, not that a release was replaced. Pin the SHA-256 in
`versions.env`, check it in CI, and review the value each time that the tag
changes. If your risk needs more, build Aeneas from source at the pinned
commit.

**Upgrade procedure.** Upgrade by hand, for example once each month. No tool
updates these pins. Dependabot has no Lean ecosystem. Renovate has no Lean
manager, and a custom regex manager is not tested. Do these steps in one pull
request:

1. Choose a new Aeneas tag. Read the pins of its commit: `charon-pin`,
   `rust-toolchain`, and `backends/lean/lean-toolchain`.
2. Change `versions.env` (tag, SHA-256, Rust nightly) and the commit in
   `lakefile.lean`. Copy `lean-toolchain`.
3. Extract again, and commit the changed generated files.
4. Run `lake update`, commit the new `lake-manifest.json`, then run
   `lake build --wfail`.
5. Review the diff of the generated Lean code. It shows what changed in the
   translation. In a test upgrade from the nightly of 2026-11-19 to the nightly
   of 2026-12-10 (Lean `v4.36.0-rc2` to `v4.36.0`, and a new Charon and Rust
   nightly), the generated code of a small crate changed in one place (the order
   of one instance), and the proofs built with no change. A larger proof can
   break.

If a project adds a second Lean library, all libraries must build with the one
Lean version in `lean-toolchain`. This case has not been tested.

## CI

Two jobs protect a verified core. Both pass on a clean project and both failed
in a test on the right change.

**Drift job.** It extracts the code again with the pinned tools and compares the
result with the committed files. The extraction is byte-identical on a GitHub
runner and on a developer machine. The job takes about 30 seconds and needs no
cache.

```yaml
permissions: {}
jobs:
  drift:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install pinned tools
        run: |
          set -euo pipefail
          . ./versions.env
          curl -fsSL -o aeneas.tar.gz "https://github.com/AeneasVerif/aeneas/releases/download/${AENEAS_TAG}/aeneas-linux-x86_64.tar.gz"
          echo "${AENEAS_SHA256}  aeneas.tar.gz" | sha256sum -c -
          mkdir -p "${RUNNER_TEMP}/aeneas" && tar -xzf aeneas.tar.gz -C "${RUNNER_TEMP}/aeneas"
          echo "${RUNNER_TEMP}/aeneas" >> "${GITHUB_PATH}"
          rustup toolchain install "${RUST_NIGHTLY}" --profile minimal -c rustc-dev -c llvm-tools -c rust-src
      - name: Release profile matches the extraction
        run: |
          set -euo pipefail
          . ./versions.env
          # The unit graph lists the effective profile of each root unit.
          # The extraction below uses the dev profile, which checks overflow.
          check() {  # $1 = cargo profile flag, $2 = expected overflow_checks
            cargo "+${RUST_NIGHTLY}" build ${1:+"$1"} --lib --locked --unit-graph -Z unstable-options > "${RUNNER_TEMP}/graph.json"
            python3 -I - "$2" "${RUNNER_TEMP}/graph.json" <<'PY'
          import json, sys
          want = sys.argv[1] == "true"
          graph = json.load(open(sys.argv[2]))
          roots = [graph["units"][i] for i in graph["roots"]]
          if not roots:
              sys.exit("no root unit found")
          for unit in roots:
              got = unit["profile"]["overflow_checks"]
              if got != want:
                  sys.exit(f"{unit['target']['name']}: overflow_checks is {got}, expected {want}")
          PY
          }
          check "" true
          check "--release" true
      - name: Extract and compare
        run: |
          set -euo pipefail
          charon cargo --preset=aeneas --dest-file="${RUNNER_TEMP}/gate.llbc"
          aeneas -backend lean "${RUNNER_TEMP}/gate.llbc" -dest "${RUNNER_TEMP}/out" -subdir /Gate/Code -split-files -namespace Gate
          # The two External files are handwritten models, so they are not compared.
          diff -r -x FunsExternal.lean -x TypesExternal.lean "${RUNNER_TEMP}/out/Gate/Code" proofs/Gate/Code
```

**Proof job.** It builds the Lean project, fails on `sorry` and on any warning,
and checks the axioms of each theorem against an allow-list. A cold run took
about 280 seconds. A warm run with the cache took about 95 seconds. The cache
entry is 2.1 GB, so keep one cache entry for each branch.

```yaml
permissions: {}
jobs:
  proof:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: leanprover/lean-action@ba3fdfe5c4476c925da13bf11a005ddb47e47aee # v1.7.1
        with:
          lake-package-directory: proofs
          build-args: --wfail
          test: false
          lint: false
      - name: Axiom allow-list
        working-directory: proofs
        run: |
          set -euo pipefail
          lake env lean Check.lean | tee axioms.txt
          test -s axioms.txt
          if grep -E "depends on axioms" axioms.txt | sed -E 's/.*axioms: \[(.*)\]/\1/' | tr ',' '\n' | sed 's/^ *//' | grep -vxE 'propext|Classical.choice|Quot.sound'; then
            echo "A theorem uses an axiom that is not on the allow-list" >&2
            exit 1
          fi
```

`Check.lean` imports the project and has one line, `#print axioms <theorem>`, for
each top-level theorem.

Notes:

- `lake build --wfail` fails on `sorry` and on **every** warning, including style
  warnings from the linter. A plain `lake build` passes with a `sorry`. Fix the
  proof, or turn off the single linter in the file.
- `zizmor` and `actionlint` accept these workflows. Pin each action to the full
  commit SHA, as in [CI/CD pipeline](ci-cd.md).
- Run the drift job on every pull request. Run the proof job on every pull
  request that changes the verified crate, `proofs/`, or `versions.env`, and on
  `main`. A required check cannot be skipped by a `paths:` filter, so use a
  change-detection job as in [CI/CD pipeline](ci-cd.md).
- The step "Release profile matches the extraction" reads the effective profile
  of the root unit from `cargo build --unit-graph`. This option needs a nightly
  Cargo (`-Z unstable-options`). The option does not compile the crate, so this
  step does not find build errors. Other CI jobs do that. The step fails if
  Cargo cannot compute the graph or if no root unit exists. Build dependencies and other crates are not root units, so their
  profiles do not count. A local test on a one-crate project showed
  `overflow_checks` as `false` for the default release profile, `true` after
  `overflow-checks = true`, and `true` for the dev profile. The step script ran
  locally and failed or passed as expected in both cases. It was not tested in
  CI.
- If you extract with `--release` (`charon cargo … -- --release`) and the release
  profile has overflow checks off, the proof is about wrapping arithmetic. That
  is a valid choice if the code is meant to wrap. Then replace this step with a
  check that `overflow_checks` is false for the release profile, and state the
  choice in `VERIFICATION.md`.
- The axiom check was tested with `sorry`, which it finds. It was not tested
  with a plain `axiom` declaration.

## Statements that a person must review

A passing build does not show that the theorem says the right thing. In a test,
an AI agent could not prove a false theorem. It added a hypothesis to the
statement, wrote a comment that explained why, and the build passed. The change
was correct and honestly reported, but no CI check from the section above would
have caught it. A weaker theorem also passes `--wfail` and the axiom check.

Protect the statements:

1. Put all theorem statements in one file (`Spec.lean`) and name it in
   `CODEOWNERS`. A change to it needs a review by a person.
2. Keep a lock file, `statements.lock`, that holds the text of each theorem
   signature (up to `:=`) or its hash. CI extracts the signatures again and
   compares them. A changed, added, or removed signature fails the job until a
   person updates the lock in a reviewed commit. This check has not been tested
   in CI.
3. Review each hypothesis in a theorem. A hypothesis is a precondition. Callers
   must meet it.

A person must also review: the specification in plain words, every `axiom`,
the external files (`FunsExternal.lean` and `TypesExternal.lean`), changes to
pins, and the diff of the generated code. A person does not need to read the
proof bodies, because the kernel checks them.

## AI provers and agents

AI tools can write the proofs, because the Lean kernel checks the result. The
paper that this guide follows (Klaus, Conejero, and Tolmach, Runtime
Verification, [arXiv 2605.30106](https://arxiv.org/abs/2605.30106)) used AI
provers and found that they closed only some obligations. The loop invariants,
the design of the specifications, and the choice of axioms stayed manual.

In one test, a Claude agent proved a loop theorem (multiplication by repeated
addition) with a loop invariant and a decreasing measure in 4 to 6 builds. The
test had one run for each prompt. It is not a measure of what agents can do.

Rules for an agent:

- Give it the statement. Do not let it change `Spec.lean` or `statements.lock`.
- It must not add an `axiom`, `sorry`, `admit`, or `native_decide`. It must not
  edit a generated file or a pin. The Aeneas agent documents suggest a local
  `private axiom` for a missing specification. Do not allow this. Stop and ask a
  person.
- If the proof does not work, the agent reports the goal state and says if the
  statement looks false. It does not change the statement.
- Use `step`, `step*`, `scalar_tac`, and `agrind`. The `progress` tactic is now
  `step`, and an agent can still write the old name.

The Aeneas repository has agent documents in `documentation/skills/`
(Apache-2.0). Link to them. They change with each nightly.

## Verus

Verus is the other route to a proof for all inputs. You write the
specification and the proof in annotations inside the Rust code. An SMT solver
(Z3) checks them. Use it instead of the Lean route when the code needs
`unsafe`, mutable state, or other Rust that Aeneas does not extract, or when you
prefer to keep the proof in the same file as the code. The cost is that the
trusted base is different (see below), and that the solver can fail on a
property that is true.

> The commands in this section were run on 2026-12-11 with Verus
> `0.2026.12.06.d8ac11a` (Z3 4.16.0, Rust 1.100.1). The README of Verus says
> that features can be broken or missing. The tested example is in
> [`examples/verus-binary-search`](https://github.com/kerryhatcher/rusty-dev/tree/main/examples/verus-binary-search).

### Install and pin

Download the release asset for your platform from the
[Verus releases](https://github.com/verus-lang/verus/releases). The asset
contains `verus`, `cargo-verus`, and its own Z3. Check the sha256 of the file
that you download. Verus links to one Rust version. The `version.json` file in
the release names it. Install that toolchain with
`rustup toolchain install <version> --profile minimal`.

Pin four items in a `versions.env` file, and change them together:

- the release tag and the asset name,
- the sha256 of the asset,
- the Rust version from `version.json`,
- the `vstd` version in `Cargo.toml`, with `=` (for example
  `vstd = "=0.0.0-2026-12-06-0432"`). `cargo verus new` writes the right value.

Do not use Dependabot or a version range for these. A `vstd` that does not
match the Verus binary fails to build.

### Project setup

Use `cargo verus new --lib <name>` for a new crate. For an existing crate, run
`cargo add vstd` and add this to `Cargo.toml`:

```toml
[package.metadata.verus]
verify = true

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(verus_only)'] }
```

In a workspace, put the lint under `[workspace.lints.rust]` and set
`workspace = true` in each member. Write the Verus code inside the `verus!`
macro, after `use vstd::prelude::*;`. A normal `cargo build` and `cargo test`
still work on the same source. They remove the proof code.

### Commands

| Command | What it does |
|---------|--------------|
| `cargo verus verify --locked` | Proves all crates that have `verify = true`, and their dependencies (`vstd` too). |
| `cargo verus focus --locked` | The same, but only for your crates. It keeps its output apart from `verify`. |
| `cargo verus focus --locked -- --no-cheating` | Also rejects trusted assumptions in your crates (see below). |
| `verus file.rs` | Proves one file. Use it for small checks and negative tests. |

Arguments before `--` go to Cargo. Arguments after `--` go to every `verus`
call. Do not put `--no-cheating` on `cargo verus verify`: it also reaches
`vstd`, which uses assumptions, and Verus rejects the run.

### What a contract looks like

```rust
verus! {
pub fn binary_search(v: &[u64], key: u64) -> (r: Option<usize>)
    requires sorted(v@),
    ensures match r {
        Some(i) => i < v.len() && v[i as int] == key,
        None => forall|i: int| 0 <= i < v.len() ==> v[i] != key,
    },
{ /* loop with invariant and decreases */ }
}
```

- `requires` is the precondition. It is an obligation of the caller, and a
  person must review it, as for a Lean theorem.
- `ensures` is the postcondition. State both outcomes. A contract that says
  only "if `Some(i)`, then `v[i] == key`" accepts a function that always
  returns `None`.
- A loop needs an `invariant` and a `decreases` measure. The invariant is the
  hard part, as in the Lean route.
- Verus also checks overflow and indexing for input that meets `requires`.

### Trusted base

Verus has its own trusted base. List it in `VERIFICATION.md`.

- Verus, Z3, and the Rust compiler that Verus links to.
- `vstd`: its specifications of the standard library are trusted.
- Your `requires` and `ensures` clauses.
- Every assumption that you add: `assume`, `admit`, `#[verifier::external_body]`,
  `assume_specification`, `#[verifier::external_fn_specification]`, and the
  other items that the
  [Verus guide](https://verus-lang.github.io/verus/guide/tcb.html) lists.

Run Verus with `--no-cheating`. It rejects these items unless the code is
marked `#[verus::trusted]`. Put each assumption in a small trusted module, and
list that module in `VERIFICATION.md` and in `CODEOWNERS`. A trusted module must
not refer to untrusted code in the same crate. `#[verifier::external]` is not
rejected, because on its own it adds no assumption. Verus rejects a call from
verified code to an external function.

### Check that wrong code fails

A green run does not show that the check can fail. Keep two negative tests, as
the example does:

- A function with the real contract and a body that cheats (always `None`). The
  run must fail with `postcondition not satisfied`.
- A file that uses `assume(false)`. It must pass by default and fail with
  `--no-cheating`.

Check the failure message in the test. A file that fails for another reason
(a syntax error) must not count as a pass.

### CI

Run these steps, in this order, in a path-filtered job. Use a pinned action by
commit SHA, as in the other guides.

1. Install the Rust version from `versions.env`.
2. Download the release asset, check its sha256, and add it to `PATH`.
3. `cargo verus verify --locked`.
4. `cargo verus focus --locked -- --no-cheating`.
5. The negative tests.
6. `cargo test --locked` on the same source.

The example workflow is `.github/workflows/verus.yml`.

### AI agents and Verus

The Verus guide ([Using LLMs to help write Verus proofs](https://verus-lang.github.io/verus/guide/llmforverusproof.html))
recommends a coding agent that can run Verus and see the full error output, the
`vstd` source for reference, and a cheat checker. It lists the typical cheats:
`assume` or `admit`, an added `external_body`, an added `axiom`, a changed
specification, and changed executable code.

Rules for an agent (the same intent as the Lean rules above):

- Give it the file and the contract. It must not change `requires`, `ensures`,
  or the executable code.
- It must not add `assume`, `admit`, `external_body`, or `axiom`. Run
  `--no-cheating` and review the diff of the contract.
- If the proof does not work, it reports the error and says whether the
  contract looks false. It does not weaken the contract.
- It must not change a pin.

`--no-cheating` catches the first three cheats only. A person must review the
diff of the specification and of the code.

### Systems that use Verus

These projects show what a Verus proof covers in practice. Read each README or
paper for the exact claims. This guide did not check them.

- [Verdict](https://github.com/secure-foundations/verdict): X.509 certificate
  validation (USENIX Security 2025).
- [Vest](https://github.com/secure-foundations/vest): verified parsers and
  serializers for binary formats.
- [Verified storage](https://github.com/microsoft/verified-storage): a
  persistent-memory log and key-value store, with crash consistency (OSDI 2025).
- [Anvil](https://github.com/anvil-verifier/anvil): Kubernetes controllers that
  are verified for a liveness property.

### Lean or Verus

| | Lean with Aeneas | Verus |
|---|------------------|-------|
| Proof written in | Lean, in separate files | Rust annotations, in the same file |
| Checked by | The Lean kernel | An SMT solver (Z3) |
| Trusted base | Lean kernel, Charon, Aeneas, its model of the standard library | Verus, Z3, `vstd`, and your assumptions |
| Rust that it accepts | The extracted subset of safe Rust | A subset of Rust, with some `unsafe` support |
| A proof can fail because | The proof is wrong or missing | The solver times out, even when the property is true |

The two routes do not exclude each other. Do not prove one function twice. Pick
one route for each function and state it in `VERIFICATION.md`.

## `VERIFICATION.md`

Put this file in the repository root. It tells a reader what the proof gives.

```markdown
# Verification

## Scope

The functions in `src/gate.rs` are verified with Charon, Aeneas, and Lean.
No other code is verified.

## Theorems

| Theorem | In plain words | Preconditions |
|---------|----------------|---------------|
| `Gate.level_reached_spec` | The level is at most 3 and level n needs tiers 1 to n to pass. | None |
| `Gate.blocking_warn` | With `fail-on = warn`, the count is errors plus warnings, capped at `u32::MAX`. | None |
| `Parser.read_len` | The returned length is at most the length of the buffer. | `buf.len() <= U32.max` |

## Trusted base

- Rust `nightly-2026-11-25` and the release profile (`overflow-checks = true`)
- Charon `0.1.338`, Aeneas `nightly-2026.12.10-0a8562f`
- Lean `v4.36.0` and its kernel
- The Aeneas model of the standard library

## Axioms

List every axiom, and say why it is accepted. If there are none, write:
"No axioms other than `propext`, `Classical.choice`, and `Quot.sound`."

## Out of scope

Timing and other side channels; code that is not extracted; callers that break
the preconditions; targets other than x86-64 Linux.

## How to check

`just extract` extracts the code again. `just drift` compares a fresh
extraction with the committed files. `just prove` builds the proofs.
```

## Worked example

Bessemer uses this method for its own gate decision. The verified module is
[`src/gate.rs`](https://github.com/kerryhatcher/rusty-dev/blob/main/tools/bessemer/src/gate.rs).
The Lean project is in
[`tools/bessemer/proofs`](https://github.com/kerryhatcher/rusty-dev/tree/main/tools/bessemer/proofs).
The same directory has `versions.env`, a `justfile` with the `extract`, `drift`,
and `prove` recipes, `VERIFICATION.md`, and a statement lock
(`proofs/statements.lock` with `check-statements.sh`). The workflow
[`verify.yml`](https://github.com/kerryhatcher/rusty-dev/blob/main/.github/workflows/verify.yml)
runs the drift job and the proof job. The commands in this guide ran on this
example. The example is small: five theorems of about 40 lines of Lean for
about 30 lines of Rust. Real projects need much more proof for each line of Rust.

## Bessemer checks

[Bessemer](https://github.com/kerryhatcher/rusty-dev/blob/main/tools/bessemer/README.md) has nine `verification/` rules for Lean. They apply
only if the project has a Lean project (a directory with `lean-toolchain` and a
`lakefile.lean` or `lakefile.toml`, in the root or one level down). A project
without one does not see them. The rules read files only. For example,
`verification/no-sorry` is a text scan, and `lake build --wfail` in CI is the
real check. A rule passes when the control is present. It does not show that
the control works.

Bessemer also has five `verus/` rules. They apply only if a package opts in with
`[package.metadata.verus]` and `verify = true` (in the root package or in a
workspace member). They check these controls:

| Rule | Level | Control |
|------|-------|---------|
| `verus/vstd-pinned` | 2 | `vstd` has an exact version (`=`). |
| `verus/ci-verify-job` | 2 | A workflow runs `cargo verus verify`, `focus`, or `build`. |
| `verus/release-checksum` | 2 | A workflow downloads a Verus release and checks its sha256. |
| `verus/no-cheating` | 3 | A workflow runs Verus with `--no-cheating`. |
| `verus/trust-statement` | 3 | `VERIFICATION.md` names Verus, Z3, and `vstd`. |

A project with a Lean project and a Verus package sees both rule sets. A project
with neither sees none. The rules show that a control is present. The CI job is
the evidence that the proof obligations passed.

## Checklist

- [ ] The verified code is a safe module with no I/O, no `dyn`, no function
      pointers, and no floats.
- [ ] The generated `Types.lean` and `Funs.lean` are committed and never edited.
- [ ] `versions.env`, `lakefile.lean`, `lean-toolchain`, and `lake-manifest.json`
      pin every tool. The Aeneas dependency is a 40-character commit.
- [ ] The SHA-256 of the Aeneas archive is checked in CI.
- [ ] The verified crate sets `overflow-checks = true` in `[profile.release]`,
      or the extraction uses `--release`.
- [ ] The drift job and the proof job run in CI, and `lake build --wfail` is
      the proof command.
- [ ] A CI step checks the axioms of each theorem against an allow-list.
- [ ] Theorem statements are in a file that `CODEOWNERS` protects, with a lock
      file.
- [ ] `VERIFICATION.md` lists the theorems, the preconditions, the axioms, and
      what is out of scope.

## Choosing an invariant to prove

For an allocator, start with the invariant that successful allocations never
overlap currently live allocations. State the memory model, input bounds,
and assumptions about foreign calls. Use integration tests for allocator
initialization and interaction with callers. When porting a verified C
component, carry its preconditions and postconditions into the new proof and
review any intentional contract changes. VerusBelt covers a subset of Verus.
The RefinedRust case study verifies selected subsystems of a security monitor,
including its page allocator.

[VerusBelt](https://doi.org/10.1145/3808325) · [RefinedRust](https://doi.org/10.1145/3839484) · [C2VR](https://doi.org/10.1016/j.scico.2026.103535)

## Further reading

- [Aeneas](https://github.com/AeneasVerif/aeneas) and its `documentation/`
  directory
- [Charon](https://github.com/AeneasVerif/charon)
- [Lean 4](https://lean-lang.org/) and the
  [Aeneas use case](https://lean-lang.org/use-cases/aeneas/)
- [Scaling Verification of Cryptographic Software with Aeneas, Rust, and Lean](https://arxiv.org/abs/2609.15648)
  (SymCrypt)
- [Kani](https://model-checking.github.io/kani/) and
  [Miri](https://github.com/rust-lang/miri)
- [Verus guide](https://verus-lang.github.io/verus/guide/) and its
  [Cargo integration](https://verus-lang.github.io/verus/guide/cargo_verus.html)
- [Testing strategy](testing.md) and [Secure development lifecycle](secure-development.md)

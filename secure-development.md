# Secure Development Lifecycle

Secure development includes design decisions, compiler checks, security tests, and records that users can verify.
A security scan before a release is not sufficient.
This guide applies the **NIST SSDF (SP 800-218)** and **ANSSI Secure Rust Guidelines** to Edition 2024 Rust projects.

## Secure-by-design principles for Rust

- **Make a threat model before you write code.** Identify assets, trust boundaries, attacker capabilities, and untrusted entry points.
  Identify privilege transitions, dependencies, and possible causes of resource exhaustion.
  If the architecture, protocols, or deployment boundaries change, update the threat model.
- **Select safe defaults.** Require explicit permission for network listeners, destructive file writes, telemetry, weak algorithms, and increased privileges.
  If authentication, authorization, or validation fails, refuse access.
- **Keep authority and attack surface to a minimum.** Use only necessary OS privileges, public APIs, Cargo features, and dependencies.
  Keep data only for the necessary period.
  For file isolation, use capability-oriented APIs such as [`cap-std`](https://docs.rs/cap-std).
  Its `Dir` handles use `openat2` / `O_RESOLVE_BENEATH`.
  These controls prevent path traversal and symlink TOCTOU races without manual path-string checks.
- **Treat external input as untrusted.** Before you parse input, set limits for payload size, allocation capacity, and recursion depth.
  Also set limits for decompression ratios, timeouts, and concurrency.
  Do not use `unwrap`, `expect`, or unchecked slice indexing on untrusted input.
- **Control integer arithmetic.** By default, Rust `+`, `-`, and `*` operators panic on overflow in `debug` builds.
  In `--release` builds, these operators wrap without a warning.
  For security-sensitive sizes, offsets, and quotas, use `.checked_*()`, `.saturating_*()`, or `TryFrom`, as ANSSI recommends.
  Alternatively, set `overflow-checks = true` in `[profile.release]` if panic or abort is preferable to wraparound.
- **Control `unsafe` with Edition 2024 rules.** Set `unsafe_code = "forbid"` in `[lints.rust]` by default.
  If `unsafe` or FFI is necessary, put it behind a small safe module.
  Keep the `unsafe_op_in_unsafe_fn`, `unsafe extern`, and `#[unsafe(...)]` checks active.
  Set `clippy::undocumented_unsafe_blocks = "deny"`.
- **Use reviewed cryptography.** Do not make custom cryptographic primitives or TLS stacks.
  Use memory-safe stacks such as [`rustls`](https://docs.rs/rustls), with `aws-lc-rs` or `ring`.
  Use [`zeroize`](https://docs.rs/zeroize) / [`secrecy`](https://docs.rs/secrecy) to clear secret keys on drop.
  Use [`subtle`](https://docs.rs/subtle) for constant-time comparisons of digests and tokens.
- **Apply the same controls to AI-assisted code.** Under **NIST SP 800-218A**, human reviewers must review AI-generated and AI-refactored code.
  Apply threat-model checks, license rules, provenance rules, and the full CI security gate.

## Required engineering loop

| When | Required activity | Evidence |
| --- | --- | --- |
| Design or major change | Threat model and security requirements; review trust boundaries and resource limits | ADR/design doc, issue, or `docs/security/threat-model.md` |
| Every change | Independent peer review; formatting, Clippy (`#[expect]`), tests, locked dependencies | Pull request, CI checks, review record |
| Boundary-sensitive change | Negative tests, `proptest` invariants, and `cargo-fuzz` targets for parsers/decoders | Tests, fuzz corpus, scheduled fuzz CI |
| `unsafe` / FFI change | CODEOWNER review, `// SAFETY:` proof comment, Miri / sanitizer / Kani verification | Review approval, Miri/Kani job log |
| Dependency or workflow change | License/source/advisory check, cooldown check, `cargo vet` update, `zizmor` check | PR rationale, `deny.toml`, `supply-chain/` |
| Release | Clean `--locked` `cargo-auditable` build, OIDC publish, CISA-compliant SBOM, SHA-256 hashes, SLSA provenance | Protected release workflow & release assets |
| Incident or escaped defect | Triage, patch, coordinated GitHub + RustSec advisory, blameless root-cause fix | Advisory record and regression test |

## Testing security properties

Select verification methods for the applicable failure modes:

- **Property testing (`proptest`)** verifies invariants with randomized inputs.
  Make sure that parsers do not panic and serializers preserve data through a round trip.
  Make sure that quotas do not overflow and access checks refuse access on failure.
- **Coverage-guided fuzzing (`cargo-fuzz` / `libFuzzer`)** is mandatory for binary formats, protocol frames, archive extractors, and FFI boundaries.
  Use continuous fuzzing, such as OSS-Fuzz, or scheduled CI with specified resource limits.
  Keep seed corpora in Git.
- **Mutation testing (`cargo-mutants`)** verifies that tests detect removed authorization checks, boundary guards, and error branches.
- **Miri** detects pointer-provenance and aliasing undefined behavior in `unsafe` Rust.
  Start `cargo +nightly miri test`.
- **LLVM sanitizers** (`ASAN`/`TSAN`/`UBSAN`) examine C/FFI boundaries.
- **[Kani](https://model-checking.github.io/kani/)** uses bounded model checking.
  Use it to prove that critical state machines have no panics or undefined behavior within the examined bounds.

## Rust-specific policy decisions

Write the following policies in the repository documentation:

| Topic | Policy to record |
| --- | --- |
| `unsafe` | Forbidden globally or restricted to named modules; CODEOWNER requirement; `// SAFETY:` invariant + Miri expectations |
| FFI / native code | Allowed Tier-1 targets, pure-Rust preference (`rustls`, `miniz_oxide`), C compiler flags, ABI validation, CVE ownership |
| Arithmetic & panics | Overflow policy (`checked_*` / `[profile.release] overflow-checks`), non-panicking untrusted input rule, `panic = "abort"` vs unwind |
| Features | Minimal default features, security impact of optional features, feature-combination CI coverage |
| Network and files | Mandatory timeouts, payload caps, TLS 1.2+/1.3 policy (`rustls`), `cap-std` directory confinement, secret redaction in logs |
| Dependencies | Approved registries (`crates.io`), cooldown window (`global-min-publish-age`), rolling MSRV rule, `cargo vet` exemption expiry |

## SSDF crosswalk

The NIST SSDF has four groups of outcomes:

- Prepare the Organization (**PO**).
- Protect the Software (**PS**).
- Produce Well-Secured Software (**PW**).
- Respond to Vulnerabilities (**RV**).

| SSDF outcome | Rust project implementation |
| --- | --- |
| **PO**: defined secure-development requirements, roles, and tooling | `GOVERNANCE.md`, `SECURITY.md`, `AGENTS.md`, CODEOWNERS, threat model, documented lint/MSRV/`unsafe` policies |
| **PS**: protected repositories, credentials, and build pipelines | Rulesets, MFA, Push Protection, SHA-pinned actions, `zizmor`, read-only default tokens, crates.io OIDC Trusted Publishing |
| **PW**: secure design, implementation, verification, and release | Safe defaults, Edition 2024 + Clippy gates, `proptest`/`cargo-fuzz`/Miri/Kani, `cargo-deny`, `cargo-vet`, cooldowns, `cargo-auditable`, SBOM, SLSA provenance |
| **RV**: identify, triage, remediate, and learn from vulnerabilities | Private reporting, EU CRA / SLA timelines, scheduled advisory scans, `cargo audit bin`, coordinated RustSec disclosure, regression tests |

## Source documents

- [NIST SP 800-218: Secure Software Development Framework (SSDF v1.1)](https://doi.org/10.6028/NIST.SP.800-218), [SP 800-218 Rev. 1 (SSDF v1.2 draft)](https://csrc.nist.gov/pubs/sp/800/218/r1/ipd), & [SP 800-218A](https://doi.org/10.6028/NIST.SP.800-218A)
- [ANSSI Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)
- [CISA Secure by Design](https://www.cisa.gov/securebydesign)
- [Rust Fuzz Book](https://rust-fuzz.github.io/book/)
- [Kani Rust Verifier](https://model-checking.github.io/kani/)
- [The Rustonomicon: Unsafe Rust](https://doc.rust-lang.org/nomicon/)

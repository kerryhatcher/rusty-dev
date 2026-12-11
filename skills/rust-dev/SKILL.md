---
name: rust-dev
description: Production Rust project setup, code quality, testing, MSRV, supply-chain security, CI/CD, and release automation using Rust Edition 2024. Use when scaffolding a Rust crate or workspace, configuring Cargo.toml lints or rust-toolchain.toml, setting up cargo-nextest/proptest/Miri, hardening dependencies with cargo-deny/cargo-vet/cargo-audit, building GitHub Actions CI or release-plz workflows, writing production Rust code, or measuring how mature a Rust project is and what to fix next with the bessemer CLI.
license: MIT
metadata:
  author: kerryhatcher
  repository: https://github.com/kerryhatcher/rusty-dev
---

# Production Rust Development

Apply these standards when creating, maintaining, reviewing, or releasing a production Rust crate or workspace.

## Core Principles

1. **Edition 2024 and Resolver v3**: Use `edition = "2024"` in `[package]` (and `resolver = "3"` in `[workspace]` for virtual workspaces). Declare `rust-version` explicitly.
2. **Zero-warning gate**: Format with `rustfmt` (2024 style), lint with Clippy (`all` + `pedantic` + selected `restriction` lints) under `-D warnings`, and build docs with `RUSTDOCFLAGS="-D warnings"`.
3. **Safe by default**: Forbid `unsafe_code` unless required by FFI or low-level primitives. Never panic (`unwrap`, `expect`, unchecked indexing) on untrusted input.
4. **Locked, audited supply chain**: Commit `Cargo.lock`, run CI and releases with `--locked`, enforce a minimum publication age (`7 days`), and gate dependencies with `cargo-deny`, `cargo-vet`, and `cargo-audit`.
5. **Reproducible local and CI checks**: Expose all quality and security checks through a `justfile` (`just ci`) so developers, agents, and CI run the exact same commands.
6. **Platform-specific guidance**: Pair this skill with the matching target-platform skill (`rust-cli-tui`, `rust-desktop-gui`, `rust-web-ui-wasm`, `rust-web-api`, or `rust-embedded`) when building an application.

## Project Configuration & Lints

Configure `Cargo.toml` with complete metadata (`name`, `version`, `edition = "2024"`, `rust-version`, `description`, `license = "MIT OR Apache-2.0"`, `repository`, `readme`, `exclude`) and strict lints:

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
allow_attributes = "warn"
allow_attributes_without_reason = "warn"
dbg_macro = "warn"
todo = "warn"
undocumented_unsafe_blocks = "warn"
```

- **Unused dependencies**: Never enable `unused_crate_dependencies` (the `rustc` lint is allow-by-default because it lints one crate while Cargo declares dependencies for the whole package, so `lib` + `bin` packages and dev-dependencies used only by `tests/cli.rs` give false positives under `--all-targets` and `-D warnings`). Use Cargo's `cargo::unused_dependencies` lint instead: warn by default, configured in `[lints.cargo]`, and gated in CI only by setting `unused_dependencies = "deny"` (a `-D warnings` rustflag does not change Cargo lint levels). It never examines `[dev-dependencies]`, so use `cargo machete --with-metadata` for those. Add `[lints.cargo]` only when `rust-version` is `1.100` or later; older Cargo reports it as an unused manifest key.
- **Workspaces**: Put `[workspace.lints.rust]` and `[workspace.lints.clippy]` in the root `Cargo.toml`, and set `[lints] workspace = true` in each member crate.
- **Lint exceptions**: Never use bare `#[allow(...)]`. Use `#[expect(clippy::..., reason = "...")]` (Rust 1.81+) so stale exceptions trigger `unfulfilled_lint_expectations`.
- **When `unsafe` is unavoidable**: Change `unsafe_code = "deny"`, scope `#[expect(unsafe_code, reason = "...")]` to a single small reviewed module with a safe public API (so `clippy::allow_attributes` still passes under `-D warnings`), set `clippy::undocumented_unsafe_blocks = "deny"`, and document invariants with `// SAFETY:` comments.
- **Binary + library split**: Keep logic in `src/lib.rs` and only the thin entry point in `src/main.rs` so unit, property, fuzz, doc, and integration tests all work.
- **Toolchain pinning**: Pin `channel`, `rustfmt`, and `clippy` in `rust-toolchain.toml`.

For full `Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `justfile`, `AGENTS.md`, and `.gitignore` templates, read `references/scaffolding-and-lints.md`.

## MSRV Policy

Choose and document an MSRV policy in `README.md`, then enforce it in CI with `RUSTUP_TOOLCHAIN` overriding `rust-toolchain.toml`:

| Project type | Recommended MSRV |
|--------------|------------------|
| Applications & CLIs | Latest stable or N-2 (~3 months) |
| General libraries | N-4 (~6 months) |
| Base libraries / Linux distro packages | Edition minimum (`1.85`) or target distro toolchain |

- Cargo Resolver v3 prefers dependency versions compatible with `package.rust-version`, but still verify in CI with `cargo test --all-features --locked` on the MSRV toolchain (and locally with `cargo msrv verify`).
- Avoid minor-version upper bounds (`<x.y`) in library dependencies unless working around a known defect or missing MSRV metadata (document the removal condition).
- Bump MSRV in its own dedicated PR (`chore: bump MSRV to X.Y`), updating `Cargo.toml`, CI workflow, `AGENTS.md`, and `Cargo.lock` together.

## Code Quality & Testing Workflow

Run checks before reporting a task complete:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
cargo nextest run --locked
cargo nextest run --all-features --locked
cargo test --doc --locked                  # omit if package has no library target
cargo test --doc --all-features --locked   # omit if package has no library target
```

### Testing Rules

- **Runner**: Use `cargo-nextest` (process-per-test isolation) plus `cargo test --doc --locked` for library doctests.
- **Test classes**: Put each test in one class by what it checks: positive (valid input gives the specified result), negative (invalid input or conditions are rejected as specified), or robustness (the code survives input or conditions it was not written for). Proptest, fuzzing, boundary values, and fault injection are techniques, not classes. Name tests with the scenario and result (`rejects_a_pool_larger_than_16_mib`); name property tests for the property.
- **Fault injection**: To test a fallback branch, make the file path, reader, or process spawner a parameter and pass one that fails (missing file, truncated file, unreadable `/proc`, disconnected peer).
- **Unit tests**: Place in `#[cfg(test)] mod tests` next to the code. Cover empty strings, zero, boundary values, invalid UTF-8, wrong types, missing fields, and every fallback branch.
- **Integration tests**: Place in `tests/`. Invoke compiled binaries via `env!("CARGO_BIN_EXE_<name>")`, `assert_cmd`, or `snapbox`. Use `tempfile::tempdir()` for filesystem isolation. Never call `std::env::set_var` / `remove_var` in multithreaded tests (unsafe in Edition 2024); configure child `Command` env instead.
- **Snapshots**: Use `insta` (`cargo insta review`) for large JSON, CLI output, or diagnostics.
- **Property & fuzz testing**: Use `proptest` for parsers, state machines, and boundary arithmetic (`NaN`, `±Infinity`, overflow). Use `cargo-fuzz` for binary formats, network frames, archives, and FFI.
- **Mutation & coverage**: Use `cargo-mutants` (`cargo mutants --in-diff git.diff`) and `cargo-llvm-cov` (`cargo llvm-cov nextest`) to find weak assertions and untested error branches.
- **`unsafe` verification**: Run `cargo +nightly miri test` in CI; use LLVM sanitizers (`ASAN`/`TSAN`/`UBSAN`) at C FFI boundaries and `Kani` for critical state machines.
- **Verified core (optional)**: Match the verification effort to the risk. Consider property tests, fuzzing, Miri, and Kani before proving a small core with Charon, Aeneas, and Lean 4 or with Verus contracts in Rust. Use the `rust-formal-verification` skill for tool selection, pinned workflows, and review of specifications and assumptions. See the [formal verification guide](https://github.com/kerryhatcher/rusty-dev/blob/main/formal-verification.md).
- **Regression-test-first**: For every bug fix, (1) write a failing regression test, (2) verify it fails before the fix, (3) implement the fix, (4) verify it passes, and include both in the same PR.
- **Never panic on untrusted input**: Add negative tests for hostile, truncated, empty, and mistyped inputs asserting structured error return / non-zero exit code with no `"panicked at"` in output.
- **Public API compatibility (libraries)**: Run `cargo semver-checks` against the merge base with `main` (and use `--release-type major` only when the PR title carries the Conventional Commits `!` marker).

## Dependencies & Supply Chain Security

- **Minimal dependencies**: If 30–50 lines of `std` code suffice, avoid adding a crate. Disable default features when only a subset is needed (`default-features = false`). Prefer pure-Rust backends (`miniz_oxide`, `gix`) over C `-sys` wrappers. For TLS, `rustls` is Rust, but its default `aws-lc-rs` provider builds C code and needs a C/C++ compiler.
- **Minimum publication age**: Set `global-min-publish-age = "7 days"` in the `[registry]` table of `.cargo/config.toml` (Cargo 1.100+) and `cooldown` in `.github/dependabot.yml` with grouped minor/patch updates. The age filters only new selections: `Cargo.lock` entries are kept, but a plain `cargo update` can still downgrade or fail on a locked version younger than the age ([cargo#17642](https://github.com/rust-lang/cargo/issues/17642)), so review the lockfile diff. `cargo install` ignores the age; pin `cargo install --locked tool@x.y.z`, which uses the published lockfile only when the package has one. `registries.<name>.min-publish-age` overrides the age for one registry.
- **Four-layer verification**:
  1. `cargo audit` — RustSec advisories on `Cargo.lock` (and `cargo audit bin` on `cargo-auditable` binaries).
  2. `cargo deny check` — Advisories, SPDX license allowlist, banned crates (e.g. `openssl-sys`), wildcards, `std`-replacements, and allowed sources (`crates.io` only).
  3. `cargo vet --locked` — First-party or imported (`google`, `mozilla`, `isrg`, `bytecode-alliance`) audits or time-boxed exemptions with owner and review date.
  4. `trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .` & `zizmor .github/workflows` — Secrets, filesystem vulnerabilities, and GitHub Actions security flaws.
- **Secure Rust coding**: Check security-sensitive integer math with `.checked_*()` / `.saturating_*()` / `TryFrom` (or `overflow-checks = true` in `[profile.release]`). Use `cap-std` for capability-based filesystem access, `rustls` for TLS, `zeroize`/`secrecy` for key material, and `subtle` for constant-time comparisons.
- **Sandboxing**: On Linux, apply the sandbox in the binary (never in a library) before any thread or async runtime starts: `PR_SET_NO_NEW_PRIVS`, then Landlock (`landlock` crate; use `HardRequirement` for rights you depend on and test that the status is `FullyEnforced`), then seccomp (`seccompiler`). glibc and musl builds, and x86_64 and aarch64 builds, need different syscall allowlists. Ship a hardened systemd unit and gate it in CI with `systemd-analyze security --offline=yes --threshold=30 path/to/my-service.service`. Do not depend on firejail.

For `deny.toml`, `supply-chain/config.toml`, `.github/dependabot.yml`, `SECURITY.md`, and security scanning setup, read `references/supply-chain-and-security.md`.

## CI/CD, Releases & Governance

- **CI workflow**: Split `test` (Linux/macOS/Windows matrix), `lint & doc`, `msrv`, `semver` (libraries), `security`, and `vet` into parallel jobs. Default `permissions: { contents: read }`, set `persist-credentials: false`, pin every GitHub Action to a full 40-character commit SHA (tags are mutable: in March 2026 attackers moved 76 of 77 `trivy-action` tags to credential-stealing code, `CVE-2026-33634`), and include `merge_group` + weekly `schedule` triggers.
- **Conventional Commits**: Enforce via `pr-title.yml` and squash-merge using PR title only (`PR_TITLE` + `BLANK` body). Use `!` in the header (`feat!:`, `refactor(api)!:`) for breaking changes; never rely solely on a `BREAKING CHANGE:` footer.
- **Automated releases**: Use `release-plz` with OIDC Trusted Publishing to crates.io (no long-lived `CARGO_REGISTRY_TOKEN`). Never manually edit `version` in `Cargo.toml` or `CHANGELOG.md`.
- **Release artifacts**: Build with `cargo-auditable` and `--locked`; publish SHA-256 checksums, a CISA 2026 SBOM (each component has a hash, an SPDX license identifier, and a PURL; the SBOM names its tool, tool version, and generation context), and GitHub build provenance attestations with `actions/attest` (SLSA v1.0 Build Level 2).
- **Packaging**: Treat `{bin}-{target}.tar.gz`/`.zip` archives as the source for every other channel (`.deb` via `cargo-deb`, `.rpm` via `cargo-generate-rpm`, Homebrew, winget, Scoop, containers). To add `dist` installers to a `release-plz` workflow, set `git_release_draft = true` in release-plz and `create-release = false` in dist, then make dist the only job that publishes the draft: remove the separate `publish-release` job and move every other upload (SBOMs, checksums, packages) into dist `global-artifacts-jobs`, which the dist `host` job waits for before it publishes (never `host-jobs`, which run in parallel with publication; dist starts all `global-artifacts-jobs` at once, so package, sign, checksum, and attest in order inside one reusable workflow; these jobs cannot see dist's installers, so checksum and attest only your own files and let dist with `github-attestations = true`, `github-attestations-phase = "host"`, and `github-release = "host"` cover its archives and installers (the default phase runs before the installers exist); if dist's `host` job runs before release-plz creates the draft, rerun the dist workflow; set `cargo-auditable = true` in dist), because the tag-triggered dist workflow cannot wait on jobs in the release-plz workflow and published releases are immutable. Allow the release tag pattern in the `release` environment's deployment rules. Sign before you checksum and attest. Run the winget job after publication as a dist `post-announce-jobs` workflow that reads the tag from the `plan` input (`.announcement_tag`), with no `needs` list or `if` guard on release-plz outputs; without dist, select the release-plz `releases` entry by `package_name`.
- **Governance**: Dual-license `MIT OR Apache-2.0` (`LICENSE-MIT` + `LICENSE-APACHE`), publish `SECURITY.md` with private vulnerability reporting and RustSec disclosure steps, protect `main` and `v*` tags with GitHub Rulesets, and define `CODEOWNERS` for `.github/workflows/`, `deny.toml`, `supply-chain/`, `SECURITY.md`, crypto, and `unsafe` modules.

For CI workflow YAML, `pr-title.yml`, `release-plz` config, and release verification steps, read `references/ci-and-releases.md`.

## Enterprise adoption and migration

For a component migration, organization-wide Rust rollout, or customer
assurance review, read [Enterprise adoption and assurance](references/enterprise-adoption.md).
Use the project's existing supported targets and approval criteria when
applying the guidance.

## Measure Maturity with `bessemer`

`bessemer` checks a project against these standards. It reads files only: it does not run `cargo`, use the network, or use AI tokens. It reports a maturity level (L1 Baseline, L2 Hardened, L3 Enterprise) and gives a fix and a guide link for each gap.

```bash
cargo install bessemer --locked   # Rust 1.96 or later
bessemer --target-level 2 --format json   # run from the repository root; exit code 1 if the gate fails
bessemer --explain ci/actions-pinned      # what one rule checks, with its guide link
```

- Fix failed findings in order: L1, then L2, then L3. Use the `fix` text and open `guide_url`. Run `bessemer` again until the gate passes at the level that the maintainer chose.
- Do not hide a failing rule. Do not set a rule to `off` or add an `[exempt]` entry in `bessemer.toml` unless the user agrees. An exemption needs a written reason.
- Set the level in `bessemer.toml`, not with `--target-level` in CI (a command-line value replaces the file).
- Keyword checks show that a control is present, not that it works.

For the JSON fields, the `bessemer.toml` example, severity rules, and the CI workflow, read `references/bessemer.md`.

## Design Documents

Keep PRDs, RFCs, ADRs, and research in the project wiki, not in the code repository. Use the templates in `docs/templates/`, write requirements as one EARS statement with one BCP 14 keyword (SHALL, not MUST), and never change an accepted ADR (write a new one that supersedes it). For the wiki procedure, the templates, and the writing rules, read `references/design-docs.md`.

## Tool Installation

Prefer prebuilt binaries via `cargo-binstall` (or `cargo install --locked` from source):

```bash
cargo install cargo-binstall --locked
cargo binstall -y just cargo-nextest cargo-semver-checks cargo-audit cargo-msrv cargo-deny cargo-vet zizmor cargo-geiger
```

Build Bessemer from source with `cargo install bessemer --locked` using Rust 1.96 or later. Check the [release page](https://github.com/kerryhatcher/rusty-dev/releases) for prebuilt archives and installers for your platform.

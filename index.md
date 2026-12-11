# Rust

These guides give instructions to configure a production Rust project. They
show how to control changes and build releases. They show how to record
what a release contains. They also give the procedure for security incidents.

Compare these procedures with the legal, contractual, and regulatory
requirements for your organization. US federal buyers commonly use the
[NIST Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218)
to examine supplier practices. The
[EU Cyber Resilience Act (CRA)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
specifies requirements for commercial products on the EU market. Use these
guides as examples. Do a compliance assessment for the applicable requirements.

## Contents

- [Enterprise readiness guide](enterprise-readiness.md) — Project controls, owners, and records for adopters
- [Enterprise Rust sources](enterprise-rust-sources.md) — Public coding guidance, adoption evidence, and procurement references
- [Secure development lifecycle](secure-development.md) — Threat models, secure defaults, Rust safety checks, and SSDF
- [Project configuration](scaffolding.md) — Cargo metadata, Rust edition, toolchain, and lints
- [Code quality checks](code-quality.md) — Format, lint, documentation, and API compatibility checks
- [Testing strategy](testing.md) — Test types, test tools, and tests for `unsafe` code
- [Rust performance](performance.md) — Measure CPU, memory, contention, and I/O
- [Observability](observability.md) — OpenTelemetry instrumentation and export validation
- [Rust migrations](rust-migrations.md) — Compare legacy and Rust implementations and plan rollout
- [Formal verification](formal-verification.md) — Optional proofs for a small safe core with Charon, Aeneas, and Lean 4
- [Supply chain security](supply-chain.md) — Dependency checks with `cargo-deny`, `cargo-vet`, and `cargo-audit`
- [Security scanning](security-scanning.md) — Scans for secrets, vulnerabilities, workflow errors, and `unsafe` code
- [Sandboxing and confinement](sandboxing.md) — Landlock, seccomp, systemd hardening, SELinux, AppArmor, and sandboxes on other operating systems
- [Minimum supported Rust version](msrv.md) — Version policy, Cargo Resolver v3, and CI checks
- [CI/CD pipeline](ci-cd.md) — GitHub Actions jobs, test platforms, and action versions
- [Release automation](releases.md) — Release pull requests, Trusted Publishing, and release verification
- [Packaging and distribution](packaging.md) — Linux packages, Homebrew, Windows installers, package managers, containers, and code signing
- [Dependency management](dependencies.md) — Dependabot, minimum publication age, and the lockfile
- [Local development](local-dev.md) — Tool installation, `justfile`, and contributor instructions
- [Rust tools and utilities](tools.md) — Categorized directory of Rust CLI tools, VCS, editors, web servers, and toolchain utilities
- [Security policy](security-policy.md) — Private vulnerability reports, response times, and RustSec advisories
- [Project governance](governance.md) — Roles, licenses, repository rules, and the code of conduct
- [Design documents](design-docs.md) — PRDs, RFCs, and ADRs in the wiki, templates, requirement syntax, and agent instructions

### Application guides

- [CLI and TUI applications](cli-tui.md) — Argument parsing, terminal recovery, output streams, and binary distribution
- [Desktop GUI applications](desktop-gui.md) — Framework selection, thread safety, security capabilities, accessibility, and code signing
- [Web UI (WebAssembly) applications](web-ui-wasm.md) — WASM frameworks, bundle optimization, Content Security Policy, and browser tests
- [Web API services](web-api.md) — HTTP frameworks, middleware limits, RFC 9457 errors, SQLx offline builds, and containers
- [Embedded applications](embedded.md) — `no_std` HALs, ESP32 and AVR targets, Embassy and RTIC, memory safety, and firmware testing
- [Safety-critical Rust](safety-critical.md) — Rust coding guidelines (MISRA C:2025 Addendum 6, MISRust), qualified toolchains, and verification tools

## Checker tool

[`tools/bessemer`](tools/bessemer/README.md) is a command-line tool that checks
a Rust project against these guides. It gives a maturity level (L1 to L3), a
terminal report, and JSON, SARIF, and Markdown reports for CI and AI agents.
A `bessemer.toml` file sets the level that CI must enforce.

```bash
cargo install bessemer --locked
bessemer --target-level 2
```

The [`rust-dev` skill](skills/rust-dev/SKILL.md) tells coding agents how to
install and use it.

## Agent skills

You can install these guides as [skills.sh](https://skills.sh/) agent skills:

```bash
# Install all skills interactively
npx skills add kerryhatcher/rusty-dev

# Or install specific skills
npx skills add kerryhatcher/rusty-dev --skill rust-dev --skill rust-embedded
```

| Skill | Scope |
|-------|-------|
| [`rust-dev`](skills/rust-dev/SKILL.md) | General production Rust setup, lints, MSRV, testing, supply-chain security, CI/CD, and releases |
| [`rust-cli-tui`](skills/rust-cli-tui/SKILL.md) | CLI and TUI applications (`clap`, `ratatui`, `crossterm`, `cargo-dist`) |
| [`rust-desktop-gui`](skills/rust-desktop-gui/SKILL.md) | Desktop GUI applications (Tauri v2, Iced, `egui`, Slint, GPUI, AccessKit, code signing) |
| [`rust-web-ui-wasm`](skills/rust-web-ui-wasm/SKILL.md) | Web UI / WebAssembly applications (Leptos, Dioxus, Yew, `wasm-bindgen`, CSP) |
| [`rust-web-api`](skills/rust-web-api/SKILL.md) | Web API services (`axum`, `tower-http`, `sqlx`, RFC 9457, `cargo-chef` containers) |
| [`rust-embedded`](skills/rust-embedded/SKILL.md) | Embedded firmware (`embedded-hal`, `esp-hal`, `avr-hal`, Embassy, RTIC, `probe-rs`, `defmt`) |
| [`rust-formal-verification`](skills/rust-formal-verification/SKILL.md) | Optional proofs of a small safe core with Charon, Aeneas, and Lean 4 or Verus, plus the assurance ladder and guard rules for AI agents |

## Minimum release requirements

Before you give a release to an organization, make sure that the project has
these controls.

- Publish a policy that identifies the supported versions.
- Give a private channel for vulnerability reports.
- Enable branch protection for the default branch.
- Review the inputs that continuous integration (CI) uses.
- Pin GitHub Actions to full commit SHAs.
- Commit the lockfile.
- Set rules for dependencies, licenses, advisories, and minimum publication age.
- If you publish to crates.io, use OIDC Trusted Publishing.

Give these files and instructions with the release.

- Publish a software bill of materials (SBOM) with the minimum elements that CISA specifies for 2026.
- Publish build provenance attestations.
- Publish checksums.
- Give adopters the commands to check the release files.

For a list of the records for each control, refer to the
[enterprise readiness guide](enterprise-readiness.md).

## Source documents

- [NIST SP 800-218: Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218)
- [ANSSI Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)
- [OpenSSF Best Practices Badge](https://www.bestpractices.dev/), [OpenSSF Scorecard](https://scorecard.dev/), and [OpenSSF OSPS Baseline](https://baseline.openssf.org/)
- [SLSA v1.2 specification](https://slsa.dev/spec/v1.2/)
- [CISA 2026 Minimum Elements for a Software Bill of Materials (SBOM)](https://www.cisa.gov/sbom)
- [CISA Software Acquisition Guide for Government Enterprise Consumers](https://www.cisa.gov/resources-tools/resources/software-acquisition-guide-government-enterprise-consumers)

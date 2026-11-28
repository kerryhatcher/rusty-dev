# Rust

This guide describes the setup of a production Rust project. It includes tools, CI/CD, security, tests, releases, and project governance.
Maintainers and users can use the guide to examine the project controls.
The controls show how maintainers approve changes, make releases, and correct problems.

This guide does not certify compliance. Compare the controls with the legal, contractual, and regulatory requirements of your organization.
US federal users assess suppliers against the [NIST Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218).
Commercial products on the EU market have requirements under the [EU Cyber Resilience Act (CRA)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj).

## Contents

- [Enterprise readiness guide](enterprise-readiness.md) — maturity model,
  adopter evidence, ownership, regulatory posture, and a retrofit sequence
- [Secure development lifecycle](secure-development.md) — threat modeling,
  secure defaults, ANSSI & Edition 2024 safety rules, testing, and SSDF mapping
- [Project scaffolding](scaffolding.md) — `Cargo.toml` setup, Edition 2024,
  `rust-toolchain.toml`, rolling MSRV, `[lints]`, and `unsafe_code = "forbid"`
- [Code quality gates](code-quality.md) — `rustfmt`, `clippy` (`#[expect]`),
  `rustdoc` checks, and `cargo-semver-checks`
- [Testing strategy](testing.md) — unit, integration, doctests, `cargo-nextest`,
  property-based testing, mutation testing (`cargo-mutants`), and Miri/Kani
- [Supply chain security](supply-chain.md) — `cargo-deny`, `cargo-vet`,
  `cargo-audit`, and dependency trust
- [Security scanning](security-scanning.md) — Trivy, Push Protection, `zizmor`
  workflow analysis, and `unsafe` tracking (`cargo-geiger` / `cargo-issafe`)
- [MSRV management](msrv.md) — rolling MSRV policy, Cargo Resolver v3,
  verification, and CI enforcement
- [CI/CD pipeline](ci-cd.md) — GitHub Actions matrix builds, SHA-pinned actions,
  separate job design, and `zizmor` verification
- [Release automation](releases.md) — Rust-native `release-plz`, Conventional
  Commits, crates.io OIDC Trusted Publishing, SBOMs, and provenance attestations
- [Dependency management](dependencies.md) — Dependabot groups & cooldowns,
  Cargo `global-min-publish-age`, lockfile policy, and dependency hygiene
- [Local development](local-dev.md) — `justfile`, `AGENTS.md` / `CLAUDE.md`,
  `cargo-binstall`, `CONTRIBUTING.md`, and the developer experience
- [Security policy](security-policy.md) — `SECURITY.md`, private vulnerability
  reporting, EU CRA timelines, and coordinated RustSec disclosure
- [Project governance](governance.md) — `GOVERNANCE.md`, Contributor Covenant
  v3.0, dual licensing, crates.io team ownership, and rulesets

## The non-negotiable release baseline

Before an organization uses a release, make sure that the project has these controls:

- A policy for supported versions.
- A private channel for vulnerability reports.
- A protected default branch.
- Reviewed CI inputs with commit SHA pins.
- A committed lockfile.
- Policies for dependencies, licenses, and security advisories, with cooldown gates.
- crates.io OIDC Trusted Publishing, if the project publishes crates.
- A published SBOM with the CISA 2026 minimum elements.
- Release provenance attestations and checksums.
- Instructions to verify the release artifacts.

The enterprise guide describes the evidence for each control.

## Source documents

- [NIST SP 800-218: Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218)
- [ANSSI Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)
- [OpenSSF Best Practices Badge](https://www.bestpractices.dev/), [OpenSSF Scorecard](https://scorecard.dev/), and [OpenSSF OSPS Baseline](https://baseline.openssf.org/)
- [SLSA v1.2 specification](https://slsa.dev/spec/v1.2/)
- [CISA 2026 Minimum Elements for a Software Bill of Materials (SBOM)](https://www.cisa.gov/sbom)
- [CISA Software Acquisition Guide for Government Enterprise Consumers](https://www.cisa.gov/resources-tools/resources/software-acquisition-guide-government-enterprise-consumers)

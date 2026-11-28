# Enterprise Readiness Guide

Enterprise security teams and government buyers need visible risks, assigned owners, and repeatable controls.
A Rust project must supply evidence for these four subjects:

1. **Responsibility:** Publish current role-based maintainer contacts, security contacts, CODEOWNERS, release approvers, and support commitments.
2. **Release verification:** Link each release to its immutable source commit, protected CI build, and locked dependency tree.
   Supply SHA-256 checksums, a CISA-aligned SBOM, crates.io OIDC Trusted Publishing provenance, and SLSA build attestations.
3. **Safe operation:** Document supported platforms, the MSRV policy, safe defaults, privilege boundaries, resource limits, and upgrade instructions.
4. **Problem response:** Establish private vulnerability reports, response targets, EU CRA and SLA escalation procedures, and coordinated GitHub and RustSec advisories.
   After incidents, correct the causes without personal blame.

Safe Rust removes classes of memory-safety defects, but a security program remains necessary.
Apply explicit controls to `unsafe`/FFI, access-control defects, arithmetic wraparound, denial of service, CI workflows, and third-party crates.

## Golden-pattern maturity model

| Stage | Minimum outcome | Evidence an adopter can inspect |
| --- | --- | --- |
| **1. Foundation** | Legally clear, buildable, and documented | `README.md`, `LICENSE-MIT` + `LICENSE-APACHE`, `CONTRIBUTING.md`, rolling MSRV & platform tiers |
| **2. Controlled development** | Reviewed, deterministic changes | GitHub Rulesets, `CODEOWNERS`, SHA-pinned CI, `zizmor`, `--locked` builds, `#[expect]` lints |
| **3. Secure supply chain** | Constrained, aged, and audited dependencies | Committed `Cargo.lock`, cooldowns (`global-min-publish-age` + Dependabot), `deny.toml`, `supply-chain/` (`cargo vet --locked`) |
| **4. Trusted releases** | Verifiable, secretless release artifacts | `release-plz` PR history, crates.io OIDC Trusted Publishing, `cargo-auditable`, CISA 2026 SBOM, `SHA256SUMS`, SLSA v1.2 attestations |
| **5. Sustainable operations** | Predictable maintenance and incident response | `SECURITY.md`, `GOVERNANCE.md`, `SUPPORT.md`, scheduled advisory scans, RustSec advisory history, deprecation notices |

Apply Stages 1–3 to each public repository.
Complete Stages 4–5 before you describe the project as infrastructure ready for production.

## What to publish in the repository

| Artifact | Owner | What it must answer |
| --- | --- | --- |
| `README.md` | maintainers | Purpose, supported OS/architectures, rolling MSRV policy, quick start, verification commands, and safe operational limits |
| `LICENSE-MIT`, `LICENSE-APACHE`, notices | governance/legal | Patent and redistribution rights, plus any required third-party notices |
| `SECURITY.md` | security response owner | Private reporting channels, supported versions, triage SLAs, EU CRA posture, and RustSec disclosure flow |
| `SUPPORT.md` (or README section) | maintainers | Supported release lines, maintenance window, community vs commercial support, and deprecation policy |
| `GOVERNANCE.md` | project lead | Decision rules, maintainer onboarding/emeritus rules, crates.io team ownership, and break-glass controls |
| `CONTRIBUTING.md`, `AGENTS.md`, `CODEOWNERS` | maintainers | Local `just ci` workflow, coding/agent guardrails, dual-license notice, and mandatory reviewers for sensitive paths |
| `CHANGELOG.md` and release notes | release automation (`release-plz`) | User-visible changes, MSRV bumps, breaking-change migration steps, and security fixes |
| `docs/security/` | security lead | Threat model, cryptographic choices (`rustls`, `zeroize`), `unsafe`/FFI inventory, and deployment hardening |

Do not publish personal contact details without permission.
Use GitHub Private Vulnerability Reporting, GitHub teams, and role mailboxes to preserve contact channels when personnel change.

## Repository and organization controls

Apply these controls through GitHub Rulesets and Organization Security Configurations:

- Require PRs, successful status checks, resolved conversations, and linear history.
- Require CODEOWNER reviews for sensitive paths.
- Dismiss previous approvals after new changes.
- Restrict `v*` tags to the release App.
- Require phishing-resistant MFA for organization members.
- Give teams only necessary privileges.
- Assign crates.io ownership to a GitHub Team (`github:org:team`).
- Publish through crates.io OIDC Trusted Publishing.
- Set top-level `permissions: contents: read`.
- Pin each action to a 40-character commit SHA.
- Audit workflows with `zizmor`.
- Enable Secret Scanning Push Protection.
- Keep release credentials and OIDC in protected GitHub Environments.

## Release evidence packet

For each production release, publish and keep these records:

1. An immutable `vX.Y.Z` tag and a `CHANGELOG.md` entry.
2. API compatibility results from `cargo-semver-checks` and MSRV verification results.
3. Binaries from `cargo auditable build --release --locked` and a `SHA256SUMS` file.
4. A CISA 2026-compliant SBOM from the exact release target and features, without dev-dependencies.
   Use CycloneDX (`cargo-cyclonedx`) or SPDX 2.3 (`cargo-sbom`).
   Include component hashes, licenses, the SBOM tool name, transitive coverage, and generation context.
5. SLSA v1.2 build and source provenance through GitHub Artifact Attestations (`actions/attest-build-provenance@v4`).
   Bind artifact digests to the repository, commit, and release workflow.
   Supply `gh attestation verify` instructions.
6. Successful cross-platform test logs and `cargo-deny` and `cargo-audit` results.
7. Documented `cargo-vet` exemptions with time limits.

## Start new or retrofit an existing project

### 1. Inventory and assign owners

1. List crates, binaries, container images, registries, supported platforms, maintainers, secrets, workflows, and downstream users.
2. Assign a release owner.
3. Assign a security-response owner.
4. Add crates.io GitHub Team ownership.

### 2. Close public-trust and governance gaps

1. Add `LICENSE-MIT` and `LICENSE-APACHE`.
2. Add `SECURITY.md`.
3. Enable GitHub Private Vulnerability Reporting.
4. Add `CONTRIBUTING.md`, `AGENTS.md`, and `CODEOWNERS`.
5. Document achievable support and MSRV policies.

### 3. Lock down paths to `main` and `release`

1. Enable branch and `v*` tag rulesets.
2. Enable GitHub Immutable Releases.
3. Enable Secret Scanning Push Protection.
4. Give workflows only necessary permissions.
5. Pin actions to full commit SHAs.
6. Enforce the pins through the Actions policy.
7. Add `zizmor` workflow scans.
8. Configure Dependabot `groups:` and `cooldown:`.

### 4. Make builds deterministic and modern

1. Set `edition = "2024"`.
2. Adopt a rolling MSRV policy.
3. Commit `Cargo.lock`.
4. Set Cargo `global-min-publish-age`.
5. Enforce `[lints]` and `#[expect(..., reason = "...")]`.
6. Use `--locked` in applicable `just ci` and GitHub Actions commands.

### 5. Layer supply-chain and release trust

1. Enable `cargo-audit` and `cargo-deny`.
2. Establish `cargo-vet` with imported peer audits and exemptions with time limits.
3. Use `cargo vet --locked` in CI.
4. Configure `release-plz` with crates.io OIDC Trusted Publishing.
5. Add `cargo-auditable`, CISA 2026 SBOMs, and `actions/attest-build-provenance@v4`.

### 6. Operate, test, and improve continuously

1. Add `proptest`, `cargo-fuzz`, `cargo-mutants`, and Miri/Kani as the threat model requires.
2. Rehearse a private advisory and RustSec submission.
3. Each quarter, review `cargo-vet` and `deny.toml` expiration dates.
4. For each incident, add an automated regression check.

## Procurement and regulatory posture

Keep a procurement record that maps repository controls to user requirements:



- **US Federal:** Map secure development controls to **NIST SP 800-218 (SSDF v1.1)** and the AI supplement **SP 800-218A**.
  Monitor the **SP 800-218 Rev. 1 (SSDF v1.2) draft**.
  Until v1.2 is final, use final v1.1 for the mapping.
  **OMB Memorandum M-26-05** rescinded the universal M-22-18/M-23-16 mandate in favor of risk-based agency procurement.
  Agencies can continue to require CISA Secure Software Development Attestations and machine-readable SBOMs through contracts.
  These SBOMs must meet **CISA's July 2026 Minimum Elements** where the contract requires them.
  Before you sign formal government attestations, get a legal and compliance review.
- **European Union:** The Cyber Resilience Act applies to commercial manufacturers that put software on the EU market.
  **Article 14** requires 24-hour and 72-hour reports for actively exploited vulnerabilities from **September 11, 2026**.
  Full CE-marking, security-lifecycle, and SBOM requirements take effect on **December 11, 2027**.
  Deferred Open-Source Steward requirements also apply from that date.
  Automated SBOMs, `cargo-auditable`, and coordinated disclosure help teams assess effects within 24 hours.
- **Public evidence:** Use the [OpenSSF Best Practices Badge](https://www.bestpractices.dev/), [OpenSSF Scorecard](https://scorecard.dev/), and [OpenSSF OSPS Baseline](https://baseline.openssf.org/).
  These tools give users automated results and a structured control catalog for risk reviews.

## Source documents

- [NIST SP 800-218: Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218) & [SP 800-218 Rev. 1 (SSDF v1.2 draft)](https://csrc.nist.gov/pubs/sp/800/218/r1/ipd)
- [CISA 2026 Minimum Elements for a Software Bill of Materials (SBOM)](https://www.cisa.gov/sbom)
- [CISA Software Acquisition Guide for Government Enterprise Consumers](https://www.cisa.gov/resources-tools/resources/software-acquisition-guide-government-enterprise-consumers)
- [EU Cyber Resilience Act (Regulation (EU) 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [SLSA v1.2 specification](https://slsa.dev/spec/v1.2/)
- [OpenSSF Best Practices Badge](https://www.bestpractices.dev/), [OpenSSF Scorecard](https://scorecard.dev/), & [OpenSSF OSPS Baseline](https://baseline.openssf.org/)
- [GitHub Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)

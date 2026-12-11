# Enterprise Readiness Guide

Give adopters records that show how the project controls risks. The records
must identify the persons responsible for each control. They must give
instructions to examine a release and manage incidents.

1. Publish the maintainer and security roles, `CODEOWNERS`, release approvers, and support policy.
2. Link each release to its immutable source commit and protected CI build.
   Give the locked dependency versions, SHA-256 checksums, SBOM, Trusted
   Publishing, and build attestations.
3. Record the supported platforms, minimum supported Rust version (MSRV) policy, secure defaults, privilege
   limits, resource limits, and upgrade instructions.
4. Give the private channel for vulnerability reports. Give response times
   and the escalation procedure for regulatory or service-level obligations.
   Record the GitHub and RustSec disclosure process. Record corrective actions
   after an incident.

Safe Rust prevents many memory-safety defects. Other controls are necessary
for `unsafe` code, foreign function interfaces (FFI), and access control.
Use controls for integer wraparound, denial of service, CI workflow security,
and third-party crates.

## Project maturity stages

| Stage | Minimum result | Records for adopters |
| --- | --- | --- |
| 1. Foundation | License terms, build instructions, and support policy | `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, minimum supported Rust version (MSRV), and platform tiers |
| 2. Controlled development | Reviews and deterministic builds | GitHub Rulesets, `CODEOWNERS`, full commit SHAs for CI actions, `zizmor`, `--locked`, and `#[expect]` |
| 3. Secure supply chain | Dependency audits and minimum publication age | `Cargo.lock`, `registry.global-min-publish-age` in `.cargo/config.toml` (Cargo 1.100 or later), Dependabot, `deny.toml`, and `cargo vet --locked` |
| 4. Release verification | Release files that adopters can check | `release-plz` pull requests, crates.io OIDC Trusted Publishing, `cargo-auditable`, CISA 2026 SBOM, `SHA256SUMS`, and GitHub build attestations (SLSA v1.0 Build Level 2) |
| 5. Maintenance | Support and incident response | `SECURITY.md`, `GOVERNANCE.md`, `SUPPORT.md`, scheduled scans, RustSec advisories, and deprecation notices |

Complete stages 1 to 3 for a public repository. Before you offer the project
for production infrastructure, complete stages 4 and 5.

## What to publish in the repository

| File | Owner | Information |
| --- | --- | --- |
| `README.md` | Maintainers | Purpose, supported operating systems and architectures, MSRV, setup, checks, and safe limits |
| `LICENSE-MIT`, `LICENSE-APACHE`, and notices | Governance or legal team | Patent rights, redistribution rights, and third-party notices |
| `SECURITY.md` | Security response owner | Private reports, supported versions, initial response times, CRA obligations, and RustSec procedure |
| `SUPPORT.md` or `README.md` | Maintainers | Supported releases, maintenance period, community and commercial support, and deprecation policy |
| `GOVERNANCE.md` | Project lead | Decision rules, maintainer roles, crates.io team ownership, and emergency access |
| `CONTRIBUTING.md`, `AGENTS.md`, and `CODEOWNERS` | Maintainers | Local checks, instructions for contributors and coding agents, license terms, and mandatory reviews |
| `CHANGELOG.md` and release notes | `release-plz` | Changes that affect users, MSRV changes, migration steps, and security fixes |
| `VERIFICATION.md` | Security lead | For a verified core: the proved theorems, their preconditions, every axiom, the trusted base, and what is out of scope. Refer to [Formal verification](formal-verification.md). |
| `docs/security/` | Security lead | Threat model, cryptography (such as `rustls` and `zeroize`), `unsafe` code, foreign function interfaces, and deployment controls |

Do not publish a personal email address or phone number without consent. Use
GitHub private vulnerability reporting, team accounts, and role email
addresses. These channels stay available when a maintainer leaves.

## Repository and organization controls

Use GitHub Rulesets and Organization Security Configurations to apply the
controls.

- Make pull requests, status checks, conversation resolution, and linear
  history mandatory. Make Code Owner review mandatory for sensitive paths.
  Dismiss previous approvals when new commits change a pull request.
  Limit updates to `v*` tags to the release GitHub App.
- Make phishing-resistant multi-factor authentication mandatory for
  organization members. Give each team only the necessary permissions.
  Assign crates.io ownership to a GitHub team (`github:org:team`). Use crates.io
  OIDC Trusted Publishing. After it works, enable **Trusted Publishing only**
  in the crate settings on crates.io, so that token-based publishing is disabled.
  crates.io blocks the `pull_request_target` and `workflow_run` triggers from
  Trusted Publishing.
- Set `permissions: contents: read` at the top of the workflow. Use each
  action's full 40-character commit SHA. Check the workflow with `zizmor`.
  Enable Secret Scanning Push Protection. Use protected GitHub environments
  for release credentials and OIDC.

## Release records

For each production release, publish and keep these records.

1. **Source and changes.** Give the immutable `vX.Y.Z` tag and the
   `CHANGELOG.md` entry. Include the API and MSRV check results.
2. **Binaries and checksums.** Build binaries with `cargo auditable build --release --locked`.
   Include `SHA256SUMS`.
3. **SBOM.** Use CycloneDX (`cargo-cyclonedx`) or SPDX 2.3 (`syft` or `cargo-sbom`;
   `cargo-sbom` has not had a release since 2025-06).
   Use the target and features of the release. Exclude development
   dependencies. Include component hashes, licenses, and the SBOM tool name.
   Record the transitive dependencies and how the tool made the SBOM.
4. **Build and source provenance.** Use GitHub Artifact Attestations
   (`actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6`, v4.2.2;
   `attest-build-provenance` is a wrapper around it). Link each artifact digest to the
   repository, commit, and release workflow. Give the instructions for
   `gh attestation verify`.
5. **CI and audit results.** Include successful test logs for each platform.
   Include results from `cargo-deny` and `cargo-audit`. Give the records of
   `cargo-vet` exemptions and their time limits.
6. **Verification records (verified core only).** Include `VERIFICATION.md`,
   the log of the drift job and the proof job, and the pins in `versions.env`.
   Refer to [Formal verification](formal-verification.md).

## Apply the controls to a project

### 1. Project inventory and owners

Make an inventory of crates, binaries, container images, registries,
platforms, maintainers, secrets, workflows, and downstream users. Name a
release owner. Name a security response owner. Assign crates.io ownership
to a GitHub team.

### 2. License, support, and governance

Add `LICENSE-MIT` and `LICENSE-APACHE`. Add `SECURITY.md`. Enable GitHub
private vulnerability reporting. Add `CONTRIBUTING.md`, `AGENTS.md`, and
`CODEOWNERS`. Publish the support and MSRV policies.

### 3. Repository controls

Enable branch rulesets and `v*` tag rulesets. Enable immutable releases.
Enable Secret Scanning Push Protection. Set only the necessary workflow
permissions. Make full commit SHAs mandatory for actions. Check workflows
with `zizmor`. Configure Dependabot `groups:` and `cooldown:`.

### 4. Build controls

Set `edition = "2024"`. Select a rolling MSRV policy. Commit `Cargo.lock`.
Set `registry.global-min-publish-age` in `.cargo/config.toml` (Cargo 1.100 or
later). Configure `[lints]` and use
`#[expect(..., reason = "...")]` for exceptions. Use `--locked` in CI and
`just ci` recipes where applicable.

### 5. Dependency and release checks

Enable `cargo-audit` and `cargo-deny`. Configure `cargo-vet` with peer
audits and exemptions with time limits. Use `cargo vet --locked` in CI.
Configure releases with `release-plz` and crates.io OIDC Trusted Publishing,
and enable Trusted Publishing only. Use `cargo-auditable` for binaries.
Generate a CISA 2026 SBOM. Add build attestations with `actions/attest`,
pinned by full commit SHA.

### 6. Tests and incident response

Select tests that apply to the threat model. Tools include `proptest`,
`cargo-fuzz`, `cargo-mutants`, Miri, and Kani. For a small safe core that must
be correct for all inputs, add Lean proofs. Do an exercise for private
disclosure and RustSec submission. Review `cargo-vet` and `deny.toml`
expiration dates each quarter. Add a regression check after each incident.

## Ownership for Rust across teams

Name a team to own the approved compiler and target matrix, CI templates,
shared libraries, debugger support, and developer onboarding. Give production
teams a way to escalate incidents and dependency rebuild requests to that team.
Before adding a workload to the supported list, record who owns deployment
and which compatibility guarantees users can rely on.

[Meta's supported-language guidance](https://engineering.fb.com/2022/07/27/developer-tools/programming-languages-endorsed-for-server-side-use-at-meta/) ·
[Enterprise Rust source review](enterprise-rust-sources.md)

## Procurement and regulatory references

Keep records that link the repository controls to the applicable frameworks.

- **US federal procurement.** Refer to NIST SP 800-218 (SSDF v1.1), SP 800-218A,
  and the SP 800-218 Rev. 1 draft (SSDF v1.2). Use the final v1.1 as the
  reference until NIST publishes the final v1.2.

  OMB Memorandum M-26-05 replaced the general attestation requirement in
  M-22-18 and M-23-16. The policy now uses risk to determine the applicable
  requirements. An agency can make CISA attestations and SBOMs
  mandatory in a contract. Refer to CISA's July 2026 Minimum Elements for
  SBOMs. Get legal or compliance review before you sign an attestation.
- **State and local procurement.** Confirm the buyer's secure development,
  testing, and cloud assurance requirements in the solicitation. Record the
  responsible team and acceptance evidence for each requirement. New York State
  includes specific development and coding standards in some solicitations.
  New York City publishes a citywide application security policy.
  [New York State procurement example](https://gaming.ny.gov/system/files/documents/2024/08/c202104-banking-rfp_full-rfp_0.pdf#page=32) ·
  [NYC application security policy](https://www.nyc.gov/assets/oti/downloads/pdf/vendor-resources/citywide-application-security-p-as-01.pdf)
- **DoD, NASA, and NATO.** Ask the program which language and toolchain it
  permits, which standard and revision apply, and what evidence it accepts.
  Record NATO interface profiles that the solicitation cites alongside the
  interoperability tests. For NASA, confirm software classification and
  assurance responsibilities before selecting verification methods.
  [DoD Software Acquisition Pathway](https://www.esd.whs.mil/Portals/54/Documents/DD/issuances/dodi/500087p.pdf) ·
  [NASA requirements](https://www.nasa.gov/intelligent-systems-division/software-management-office/nasa-software-engineering-procedural-requirements-standards-and-related-resources/) ·
  [NATO interoperability profiles](https://nhqc3s.hq.nato.int/apps/architecture/nisp/pdf/NISP-Vol1-v15-release.pdf)
- **European Union.** Article 14 of the Cyber Resilience Act (CRA) sets
  24-hour and 72-hour reporting deadlines for actively exploited
  vulnerabilities. These obligations started on September 11, 2026.

  Refer to the CRA for CE marking, software lifecycle, and SBOM obligations.
  Refer to the CRA also for Open-Source Software Steward obligations.
  These obligations apply from December 11, 2027.

  Use SBOMs, `cargo-auditable`, and coordinated disclosure to help examine
  the effects in 24 hours or less.
- **Cryptographic modules (FIPS 140-3).** NIST published FIPS 140-3,
  "Security Requirements for Cryptographic Modules", in 2019. It is based on
  ISO/IEC 19790:2012. NIST and the Canadian Centre for Cyber Security validate
  modules through the Cryptographic Module Validation Program (CMVP), which
  began validating to FIPS 140-3 on September 22, 2020. A validation applies to
  a named module, not to a crate. For Rust, `rustls` uses `aws-lc-rs` by
  default. Its `fips` feature enables support for approved cryptography through
  `aws-lc-rs`, but it does not force a configuration to use that provider. An
  application can enable `fips` and still select the `ring` provider. Select
  the AWS-LC FIPS provider explicitly and check `ClientConfig::fips()` or
  `ServerConfig::fips()` at run time. The AWS-LC FIPS module has FIPS 140-3 level 1
  certificates, for example #4631, which NIST lists as active and valid when
  the module runs in approved mode. Before you name a module in a contract,
  check the certificate for the module name, version, operating environment,
  and status.
- **Industrial and platform security standards.** IEC 62443-4-1:2018 sets
  requirements for the secure product development lifecycle of industrial
  automation and control systems. NIST SP 800-193, "Platform Firmware
  Resiliency Guidelines" (May 2018), covers protection, detection, and
  recovery for platform firmware. IEC 62443-4-2:2019 sets technical security
  requirements for components of industrial automation and control systems
  (Corrigendum 1 was published in 2022).
- **Common Criteria schemes.** In the EU, Commission Implementing Regulation
  (EU) 2024/482 (31 January 2024) adopts the European Common Criteria-based
  cybersecurity certification scheme (EUCC) under Regulation (EU) 2019/881.
  It builds on the SOG-IS mutual recognition arrangement and on ISO/IEC 15408
  and ISO/IEC 18045, and it does not allow self-assessment. ISO/IEC 15408 now
  has a 2026 edition in five parts (Parts 1 to 4 published in May 2026 and
  Part 5 in April 2026), so check which edition a scheme or protection
  profile names. Amending acts
  exist, so read the consolidated text. In the United States, NIAP publishes
  the "Protection Profile for General Purpose Operating Systems", version 4.3
  (2022-09-27), which describes the security functions of operating systems in
  Common Criteria terms. NIAP also published the "Protection Profile for
  Separation Kernels in Environments Requiring High Robustness" (SKPP, version
  1.03, dated 2007-06-29) for separation kernels and hypervisors. NIAP lists a
  sunset date of 2011-09-01 for it, so treat it as history, not an active
  evaluation route. The catalogue entry is on
  [NIAP](https://www.niap-ccevs.org/protectionprofiles/65) and a copy is in
  [docs/sources](docs/sources/niap-skpp-hr-v1.03-2007-06-29.pdf).
- **Automotive and avionics security.** ISO/SAE 21434, "Road Vehicles -
  Cybersecurity Engineering", was issued on 2021-08-31 and SAE lists it as
  current (DOI 10.4271/ISO/SAE21434). EUROCAE ED-202B, "Airworthiness
  Security Process Specification" (October 2024), supersedes ED-202A (June
  2014). RTCA publishes the matching document as DO-326B. Get the text from
  the publisher. This guide does not summarize these standards.
- **Public project records.** The [OpenSSF Best Practices Badge](https://www.bestpractices.dev/),
  [OpenSSF Scorecard](https://scorecard.dev/), and
  [OpenSSF OSPS Baseline](https://baseline.openssf.org/) give adopters
  information about project controls.

### Trace requirements to evidence

For a procurement or regulated release, record the issuer, revision, applicable
clause, owner, evidence location, and acceptance status. Use the contract and
official text to determine applicability. Keep advisory practices, draft
standards, and binding requirements distinguishable in the record.

For example, a secure development requirement may point to the approved
threat model and CI review record. A NATO interface requirement may point to a
named profile and conformance test. A customer vulnerability-handling
requirement may point to the notification owner, reporting procedure, and
release inventory used to identify affected versions.

[New York State secure SDLC](https://its.ny.gov/secure-system-development-life-cycle) ·
[UK Software Security Code of Practice](https://www.ncsc.gov.uk/section/software-security-code-of-practice/overview) ·
[ASD software development guidance](https://www.cyber.gov.au/ism/2026-09/guidelines-for-software-development) ·
[Enterprise Rust sources](enterprise-rust-sources.md)

## Source documents

- [NIST SP 800-218: Secure Software Development Framework (SSDF)](https://doi.org/10.6028/NIST.SP.800-218) & [SP 800-218 Rev. 1 (SSDF v1.2 draft)](https://csrc.nist.gov/pubs/sp/800/218/r1/ipd)
- [CISA 2026 Minimum Elements for a Software Bill of Materials (SBOM)](https://www.cisa.gov/sbom)
- [CISA Software Acquisition Guide for Government Enterprise Consumers](https://www.cisa.gov/resources-tools/resources/software-acquisition-guide-government-enterprise-consumers)
- [EU Cyber Resilience Act (Regulation (EU) 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [Implementing Regulation (EU) 2024/482 (EUCC)](https://eur-lex.europa.eu/eli/reg_impl/2024/482/oj/eng) & [NIAP Protection Profile for General Purpose Operating Systems v4.3](https://www.commoncriteriaportal.org/files/ppfiles/PP_OS_4.3.pdf)
- [SLSA v1.2 specification](https://slsa.dev/spec/v1.2/)
- [NIST FIPS 140-3](https://csrc.nist.gov/pubs/fips/140-3/final), [CMVP](https://csrc.nist.gov/projects/cryptographic-module-validation-program), & [AWS-LC FIPS module](https://github.com/aws/aws-lc/blob/main/crypto/fipsmodule/FIPS.md)
- [NIST SP 800-193: Platform Firmware Resiliency Guidelines](https://csrc.nist.gov/pubs/sp/800/193/final) & [IEC 62443-4-1:2018](https://webstore.iec.ch/en/publication/33615)
- [OpenSSF Best Practices Badge](https://www.bestpractices.dev/), [OpenSSF Scorecard](https://scorecard.dev/), & [OpenSSF OSPS Baseline](https://baseline.openssf.org/)
- [GitHub Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)

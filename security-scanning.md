# Security Scanning

Scan the repository for vulnerabilities and secrets. Check the workflows for
security defects. Record the use of `unsafe` code in the dependency tree.

## Secret protection and filesystem scans

### GitHub Push Protection

CI scanners examine a commit after the push. If a secret becomes public in a
branch or pull request, replace it immediately. An unauthorized person can use the
secret to get access to the service.

Enable **GitHub Secret Scanning and Push Protection**. The option is in
**Settings**, under **Security and quality**, in **Advanced Security**.
GitHub blocks pushes that contain recognizable tokens or keys. For an
additional local check, you can use a pre-commit scanner such as
[`gitleaks`](https://github.com/gitleaks/gitleaks).

### Repository & lockfile scanning: Trivy

[Trivy](https://trivy.dev) scans the repository for known vulnerabilities and
secrets in files. The scan includes `Cargo.lock`, containerfiles, scripts,
and configuration files.

```bash
trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .
```

- `--scanners vuln,secret` selects vulnerability and secret scans.
- `--exit-code 1` gives a failure exit code when the scan finds a problem.
- `--skip-dirs target` omits compiled files and decreases the scan time.

> **Caution.** Make sure that the scanner action uses a full 40-character
> commit SHA from its source repository.
> Set the Trivy binary version in `version:`. Use a read-only job with no
> secrets for each scan. A malicious scanner can get credentials from runner
> memory or environment variables.
>
> In March 2026, attackers published Trivy `v0.69.4` with malicious code. They
> also moved 76 of the 77 `trivy-action` tags and all 7 `setup-trivy` tags to
> malicious code (`CVE-2026-33634`,
> [GHSA-69fq-xp46-6x23](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)).
> A tag is not a safe pin. Only a full commit SHA protects you.

| Component | Do not use | Known-good at the time of the advisory |
|-----------|------------|----------------------------------------|
| Trivy binary | `v0.69.4`, and `latest` during 2026-03-19 | `v0.69.2`, `v0.69.3`, or a later release |
| Trivy container image | `0.69.4` on GHCR, ECR Public and Docker Hub; `0.69.5` and `0.69.6` on Docker Hub only; and `latest` during the window | A tag from `v0.69.3` or earlier. If you pin by digest, take the digest from a verified clean tag, because a digest alone does not show that the image is clean. Verify it with `cosign verify`. |
| `aquasecurity/trivy-action` | Any tag before `0.35.0`, and a SHA from before 2025-04-09 (that commit calls `setup-trivy` by tag, which was malicious during its window) | `v0.35.0` or later, pinned by SHA |
| `aquasecurity/setup-trivy` | Any tag before `v0.2.6` | `v0.2.6` or later, pinned by SHA |

Pin the binary in `version:` to an exact release. Never use `latest`. When you
update the pin, resolve the new commit SHA again.

## CI workflow static analysis: `zizmor`

A workflow defect can let an attacker steal release credentials. Examples
include a template injection, an action without a fixed commit SHA, or too many
permissions for `pull_request_target`.

Use [`zizmor`](https://docs.zizmor.sh/) to check `.github/workflows/` locally.
Use the same check in CI.

```bash
zizmor .github/workflows
```

## Checks for `unsafe` code

### 1. Compiler and Clippy checks

Start with `unsafe_code = "forbid"` in `[lints.rust]`:

```toml
[lints.rust]
unsafe_code = "forbid"
```

If `unsafe` is necessary, keep the Edition 2024 warning `unsafe_op_in_unsafe_fn` active.
Set `clippy::undocumented_unsafe_blocks = "deny"`. Clippy then rejects an
`unsafe` block that has no `// SAFETY:` comment for its invariant.

### 2. Dependency-tree `unsafe` metrics (`cargo-geiger` and alternatives)

[`cargo-geiger`](https://github.com/geiger-rs/cargo-geiger) counts `unsafe`
functions, expressions, traits, and implementations in the crate and its
transitive dependencies.

```makefile
# Ignore cargo-geiger failure exit codes because this recipe gives information only.
geiger:
    -cargo geiger
```

### How to use the results

- Use the counts to identify changes for review. Do not use the counts as a
  limit for the check result. A count does not show how well reviewers
  examined the code. Examine unexpected increases after a dependency change.
- `cargo-geiger` has many dependencies. New Rust syntax can make a scanner update necessary.
  For a smaller syntax scanner, use
  [`cargo-issafe`](https://crates.io/crates/cargo-issafe).
- For call-graph analysis of `unsafe`, filesystem, and network operations,
  you can use [`cargo-scan`](https://github.com/PLSysSec/cargo-scan).

## Additional scanners

The tools in this section overlap with `cargo-audit`, `cargo-deny`, and Trivy.
Add a tool only when it finds a class of defect that the others do not find.
Facts are correct on 2026-12-10.

Pin each action to the full commit SHA of a release, never to a tag. The March
2026 Trivy compromise changed 75 of the 76 `trivy-action` tags. Use the
least `permissions` that the job needs. Each tool also has published
security advisories, so keep it current.

| Tool | What it adds | Cost on a public repository | Pinned release |
|------|--------------|-----------------------------|----------------|
| [CodeQL](https://github.com/github/codeql-action) | Source-level data-flow analysis for Rust. It needs no build step. | Free | `v4.39.6` |
| [dependency-review-action](https://github.com/actions/dependency-review-action) | Checks the dependencies that a pull request adds or changes. Can enforce licence lists. | Free | `v5.0.1` |
| [OSV-Scanner](https://google.github.io/osv-scanner/) | Reads `Cargo.lock` and uses OSV.dev data. Gives SARIF output. | Free | `v2.7.1` |
| [TruffleHog](https://github.com/trufflesecurity/trufflehog) | Secret scanner that tests if a found credential is live | Free (AGPL-3.0) | `v3.100.1` |
| [Harden-Runner](https://github.com/step-security/harden-runner) | Monitors, and can block, network traffic from the runner | Free community tier | `v2.24.0` |
| [Syft](https://github.com/anchore/sbom-action) | Generates an SBOM in SPDX or CycloneDX format | Free | `v0.24.4` |
| [Grype](https://github.com/anchore/scan-action) | Vulnerability scanner for files and images. An alternative to Trivy. | Free | `v7.4.3` |
| [Semgrep CE](https://github.com/semgrep/semgrep) | Pattern rules that you can write yourself | Free (LGPL-2.1 engine) | `v1.189.0` |
| [OpenSSF Scorecard](https://github.com/ossf/scorecard-action) | Scores the repository settings, such as pinning and branch protection | Free | `v2.6.0` |
| [Socket](https://socket.dev/pricing) | Finds malicious or risky behavior in a crate | Free for open-source repositories | GitHub App |

### CodeQL

CodeQL analyzes Rust source for injection and unsafe data flow. Rust support is
generally available, and it does not run a build
([GitHub changelog](https://github.blog/changelog/2025-10-14-codeql-scanning-rust-and-c-c-without-builds-is-now-generally-available/)).
It does not scan dependencies.

```yaml
permissions:
  contents: read
  security-events: write
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
    with:
      persist-credentials: false
  - uses: github/codeql-action/init@819595899d1cfe1cc8699600736abce75d59edb3 # v4.39.6
    with:
      languages: rust
      build-mode: none
  - uses: github/codeql-action/analyze@819595899d1cfe1cc8699600736abce75d59edb3 # v4.39.6
```

Do not use the `releases/latest` API for this repository. It returns a
`codeql-bundle` tag. Use the highest `v4.x.y` tag.

### Dependency review and OSV-Scanner

`dependency-review-action` runs on a pull request. It fails the check when the
change adds a dependency with a known vulnerability or a forbidden licence.
`cargo-audit` scans the whole lockfile on a schedule and on each push. Use both.

```yaml
permissions:
  contents: read
steps:
  - uses: actions/dependency-review-action@bbc44d14a204704ccc493733616cd1e93a0321ec # v5.0.1
    with:
      fail-on-severity: low
      fail-on-scopes: runtime, development, unknown
      allow-licenses: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, Unicode-3.0, BSD-3-Clause
```

Set a licence policy. Without `allow-licenses` or `deny-licenses`, the action
does not check licences. Make the list match your `deny.toml`. The example
matches the policy in [Supply chain](supply-chain.md). The `low` threshold fails
the check for any known vulnerability. The `fail-on-scopes` input defaults to
`runtime` only. The example adds `development` and `unknown` so that build and test
dependencies, and dependencies of unknown scope, are also checked.

OSV-Scanner reads the same RustSec data through OSV.dev, so it adds little to
`cargo-audit`. Use it when you also scan other languages in the repository.
Its documentation describes reusable workflows, and the pinned release is
`v2.7.1`. Pin the workflow reference to a SHA as well.

### Secret scanning

Push protection and `gitleaks` find known token formats
([above](#github-push-protection)). TruffleHog also tests whether a
credential is live, so it reduces false positives. Set `fetch-depth: 0` on the
checkout, and set the `version` input. Its default is `latest`, which is a
moving target. The input is a container image tag, so write it without the
`v`: use `3.100.1` or later.

### Runner hardening

Harden-Runner records the network calls of each job. A compromised action or a
`build.rs` script can send secrets from the runner. Start with
`egress-policy: audit`, then change to `block` with a list of allowed hosts.
The community tier has had published egress-policy bypass advisories, so do not
make it your only control.

### SBOM and image scanning

Syft produces an SBOM for the release. Attach it to the GitHub release, and
refer to [Releases](releases.md) for attestation. Grype can scan an SBOM or an
image. For a Rust crate it adds little to Trivy, so pick one of the two. Use
Grype `v0.122.1` or later.

### Semgrep CE

Semgrep CE matches patterns inside one file or one function. Use it for
project-specific rules, for example "do not call this internal API". It does
not replace CodeQL for data flow. The Cargo dependency scan is in the paid
Semgrep Supply Chain product, not in CE.

### OpenSSF Scorecard

Scorecard checks the repository, not the code. It reports on pinned actions,
branch protection, token permissions, and more. It needs `id-token: write`
and `security-events: write` to publish results. It does not run on forks.
See [Enterprise readiness](enterprise-readiness.md) for how a score supports a
procurement review.

### Dependency updates: Renovate

Dependabot is the default in this repository. Renovate is an alternative that
reads `Cargo.toml` and updates `Cargo.lock`
([Renovate docs](https://docs.renovatebot.com/modules/manager/cargo/)). It
offers more grouping and scheduling rules. Neither tool finds vulnerabilities
by itself. Renovate had several high-severity advisories in 2026, so keep a
self-hosted instance current. See [Dependencies](dependencies.md).

### Socket

Socket is a GitHub App. It analyzes the behavior of a crate, for example network
access or build scripts, and can find a malicious crate before a RustSec
advisory exists. It supports crates.io only. Git and path dependencies are
not resolved. The free plan has no limit on public repositories.

## Security scans in CI

```yaml
jobs:
  security:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - uses: taiki-e/install-action@073e1fd0bc889c9aee68dbaaa927cde1b5653a83 # v2.90.11
        with:
          tool: just@1.59.0,cargo-audit@0.23.0,cargo-deny@0.22.1
          fallback: none
      - run: cargo install --locked cargo-geiger@0.14.0
        continue-on-error: true
      - run: cargo audit
      - run: cargo deny check
      - uses: aquasecurity/trivy-action@ed142fd0673e97e23eac54620cfb913e5ce36c25 # v0.36.0
        with:
          version: "v0.76.2"
          scan-type: fs
          scanners: vuln,secret
          exit-code: "1"
          skip-dirs: target
      - uses: zizmorcore/zizmor-action@1b4550e929643b8b26a62303c6bd64814271a4f1 # v0.9.2
        with:
          advanced-security: false
      - run: just geiger
```

## Further reading

- [Trivy documentation](https://trivy.dev)
- [zizmor documentation](https://docs.zizmor.sh/)
- [GitHub Secret Scanning & Push Protection](https://docs.github.com/en/code-security/secret-scanning/introduction/about-push-protection)
- [cargo-geiger](https://github.com/geiger-rs/cargo-geiger)

# CI/CD, Releases, and Governance Reference

## CI Workflow Design (`.github/workflows/ci.yml`)

- **Triggers**: `push` (`main`), `pull_request`, `merge_group`, and weekly `schedule` (`cron: "0 6 * * 1"`) to catch new advisories when no PRs land.
- **Concurrency**:
  ```yaml
  concurrency:
    group: ${{ github.workflow }}-${{ github.ref }}
    cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}
  ```
- **Least privilege**: Top-level `permissions: { contents: read }`. Every `actions/checkout` sets `persist-credentials: false`.
- **Action pinning**: Pin every `uses:` action to a full 40-character commit SHA with a `# vX.Y.Z` comment.
- **Parallel jobs**:
  1. `test`: Matrix `[ubuntu-latest, macos-latest, windows-latest]`, `fail-fast: false`, `Swatinem/rust-cache`, `cargo nextest run --locked`, `cargo nextest run --all-features --locked`, and (only when the package defines a library target) `cargo test --doc --locked` and `cargo test --doc --all-features --locked`.
  2. `lint & doc`: `cargo fmt --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`.
  3. `msrv`: `env.RUSTUP_TOOLCHAIN: "<msrv>"` (overrides `rust-toolchain.toml`), `cargo test --all-features --locked`.
  4. `semver` (libraries): Checkout with `fetch-depth: 0` (or fetch `origin/main` with full history so merge-base is available), then run `cargo semver-checks --baseline-rev "$(git merge-base HEAD origin/main)" --release-type minor` (or `major` when PR title has `!`).
  5. `security`: `cargo audit`, `cargo deny check`, Trivy (`vuln,secret`, `exit-code: "1"`, `skip-dirs: target`, pinned binary `version`), `zizmor`, and informational `cargo geiger`.
  6. `vet`: `cargo vet --locked`.
  7. `ci-success`: `if: always()`, `needs` `test`, `lint`, `msrv`, `security` and `vet` (not `semver`, which is skipped for non-libraries and a skipped result fails the check), fails unless each result is `success` (`echo "$NEEDS" | jq -e 'all(.[]; .result == "success")'` with `NEEDS: ${{ toJSON(needs) }}`). Require this one check (plus `semver` and `pr-title`) in the branch ruleset, not the matrix job names.
  8. `coverage` (optional, when the project uses SonarCloud): `fetch-depth: 0`, run `rustup component add llvm-tools-preview` in the checkout (a `rust-toolchain.toml` overrides `stable`), `mkdir -p build/sonar`, `cargo llvm-cov --workspace --locked --lcov --output-path build/sonar/lcov.info`, then `SonarSource/sonarqube-scan-action` with `sonar.rust.lcov.reportPaths` set and `sonar.qualitygate.wait=true` so a failed gate fails the job. Turn off SonarCloud automatic analysis, skip fork PRs (they cannot read `SONAR_TOKEN`), and upload coverage or change the default 80% new-code gate. Full workflow and the unverified Clippy import: `ci-cd.md`, section "`coverage` — SonarCloud coverage and quality gate".

## Conventional Commits Enforcement

Configure repository to allow **squash merges only**, using the PR title as the commit title and a blank body (`squash_merge_commit_title=PR_TITLE`, `squash_merge_commit_message=BLANK`).

Check PR titles in `.github/workflows/pr-title.yml` with `permissions: {}` and no third-party actions (read `TITLE` from `env:`, never interpolate `${{ github.event.pull_request.title }}` directly into shell code):

```regex
^(feat|fix|docs|chore|ci|refactor|test)(\([A-Za-z0-9._/-]+\))?!?: [^[:space:]].*$
```

| Prefix | Version impact |
|--------|----------------|
| `fix:` | Patch (`0.1.x` / `1.0.x`) |
| `feat:` | Minor (`1.x.0`) |
| `<type>!:` | Major (`x.0.0`, or minor for `0.x`) |
| `docs:`, `chore:`, `ci:`, `refactor:`, `test:` | Included in changelog, does not trigger a release PR on its own (when filtered via `release_commits` in `release-plz.toml`) |

Use `fix(deps): ...` when a dependency security fix needs its own release.

## Automated Releases (`release-plz`)

- `release-plz` runs `cargo-semver-checks` automatically, bumps versions, updates `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` in a reviewable Release PR, and publishes after human merge.
- Use **crates.io OIDC Trusted Publishing** (ephemeral GitHub OIDC token, no long-lived `CARGO_REGISTRY_TOKEN`). Configure it on crates.io before the first trusted publish (the first release of a crate name is manual). The release job needs `permissions: id-token: write`. Do not add `rust-lang/crates-io-auth-action` or set `CARGO_REGISTRY_TOKEN` in a workflow that runs `release-plz release`. When it works, enable **Trusted Publishing only** in the crate settings. crates.io blocks `pull_request_target` and `workflow_run` from Trusted Publishing.
- Build release binaries with `cargo-auditable` and `--locked`.
- Attach to every GitHub Release:
  - SHA-256 checksums (`SHA256SUMS`)
  - Software Bill of Materials (SBOM) meeting the CISA 2026 minimum elements: a component hash and hash algorithm, a license identifier, and a PURL or CPE for each component, and the SBOM's tool name, tool version, and generation context
  - GitHub build provenance attestations with `actions/attest`, pinned by full SHA (SLSA v1.0 Build Level 2; `attest-build-provenance` is a wrapper)
  - Adopter verification commands (`sha256sum -c`, `gh attestation verify`)

## Governance & Repository Rulesets

- **Licensing**: Dual-license `MIT OR Apache-2.0` (`LICENSE-MIT` + `LICENSE-APACHE` in root) and note Apache-2.0 Section 5 inbound=outbound licensing in `CONTRIBUTING.md`.
- **Rulesets**: Protect `main`, active release branches, and `v*` release tags (restrict `v*` tag creation/update/deletion to the release GitHub App). Require PR reviews, status checks, and no direct pushes.
- **`CODEOWNERS`**: Require expert review on `.github/workflows/`, `deny.toml`, `supply-chain/`, `SECURITY.md`, cryptography, authentication, and `unsafe`/FFI modules.
- **Continuity**: Two or more org owners with phishing-resistant MFA; grant crate ownership to a GitHub team (`cargo owner --add github:<org>:<team>`).

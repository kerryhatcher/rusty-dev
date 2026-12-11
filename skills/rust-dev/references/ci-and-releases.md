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

### Complete `ci.yml` skeleton

Installed skills cannot read the guides in the repository, so this is the complete workflow. Change the MSRV (`1.96`), remove the doctest step for a crate without a library, and check each pinned SHA for a newer release. The full guide is [ci-cd.md](https://github.com/kerryhatcher/rusty-dev/blob/main/ci-cd.md).

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
  # Mandatory checks must report a result to the merge queue.
  # Each merge group uses a different ref. Thus, a new group cannot cancel its checks.
  merge_group:
  schedule:
    # The weekly scan finds new advisories when there are no recent changes.
    - cron: "0 6 * * 1"

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}

env:
  CARGO_TERM_COLOR: always

# Give jobs read-only access by default.
# Give write or OIDC permissions only to release and attestation jobs on protected refs.
permissions:
  contents: read

jobs:
  test:
    name: test (${{ matrix.os }})
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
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
          tool: cargo-nextest@0.9.152
          fallback: none
      - run: cargo nextest run --all-features --locked
      # If the package has no library target (src/lib.rs), omit the doctest command.
      - run: cargo test --doc --all-features --locked

  lint:
    name: lint & doc
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - run: cargo fmt --check
      - run: cargo clippy --all-targets --all-features --locked -- -D warnings
      - name: Check rustdoc and intra-doc links
        env:
          RUSTDOCFLAGS: -D warnings
        run: cargo doc --no-deps --all-features --locked

  msrv:
    name: msrv (1.96)
    runs-on: ubuntu-latest
    env:
      # Use Rust 1.96 instead of the version in rust-toolchain.toml.
      RUSTUP_TOOLCHAIN: "1.96"
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: "1.96"
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - run: cargo test --all-features --locked

  security:
    name: security
    runs-on: ubuntu-latest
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

  vet:
    name: vet
    runs-on: ubuntu-latest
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
          tool: cargo-vet@0.10.4
          fallback: none
      - run: cargo vet --locked

  # One stable check name for branch protection. The matrix names, such as
  # test (ubuntu-latest), and the MSRV in a job name can change. This name does not.
  ci-success:
    name: ci-success
    # Run when a needed job fails, is skipped, or is cancelled. A skipped
    # required check would otherwise let the pull request merge.
    if: always()
    needs: [test, lint, msrv, security, vet]
    runs-on: ubuntu-latest
    steps:
      - name: Require every job to succeed
        env:
          NEEDS: ${{ toJSON(needs) }}
        run: echo "$NEEDS" | jq -e 'all(.[]; .result == "success")'
```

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

### Complete `pr-title.yml`

The title goes through `env:` and is never interpolated into the script. The full guide is [releases.md](https://github.com/kerryhatcher/rusty-dev/blob/main/releases.md).

```yaml
name: PR title

on:
  pull_request:
    # `edited` re-runs the check when the title changes; `synchronize` keeps
    # the required check attached to the latest commit.
    types: [opened, edited, reopened, synchronize]
  # Required checks must also report on merge queue runs. The title was
  # already validated on the PR, so the job passes without a check there.
  # This is only safe with the queue's "Only merge non-failing pull
  # requests" setting enabled (see releases.md, "Enforcing the convention").
  merge_group:

permissions: {}

jobs:
  pr-title:
    name: pr-title
    runs-on: ubuntu-latest
    steps:
      - name: Check PR title follows Conventional Commits
        if: github.event_name == 'pull_request'
        env:
          # Pass the title through an environment variable, never inline
          # `${{ }}` in the script, so a crafted title cannot inject shell.
          TITLE: ${{ github.event.pull_request.title }}
        run: |
          spec='See https://www.conventionalcommits.org/en/v1.0.0/'
          pattern='^(feat|fix|docs|chore|ci|refactor|test)(\([A-Za-z0-9._/-]+\))?!?: [^[:space:]].*$'
          if [[ ! "$TITLE" =~ $pattern ]]; then
            echo "::error title=PR title is not a Conventional Commit::Use '<type>[(scope)][!]: <description>', e.g. 'feat(cli): add --json output'. $spec"
            exit 1
          fi
          # The title becomes the commit on main; a skip marker there would
          # stop CI and the release workflow from running for that commit.
          skip='\[(skip ci|ci skip|no ci|skip actions|actions skip)\]'
          if [[ "${TITLE,,}" =~ $skip ]]; then
            echo "::error title=PR title contains a workflow skip marker::Remove it; it would skip CI and releases on main."
            exit 1
          fi
```

## Automated Releases (`release-plz`)

- `release-plz` runs `cargo-semver-checks` automatically, bumps versions, updates `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` in a reviewable Release PR, and publishes after human merge.
- Use **crates.io OIDC Trusted Publishing** (ephemeral GitHub OIDC token, no long-lived `CARGO_REGISTRY_TOKEN`). Configure it on crates.io before the first trusted publish (the first release of a crate name is manual). The release job needs `permissions: id-token: write`. Do not add `rust-lang/crates-io-auth-action` or set `CARGO_REGISTRY_TOKEN` in a workflow that runs `release-plz release`. When it works, enable **Trusted Publishing only** in the crate settings. crates.io blocks `pull_request_target` and `workflow_run` from Trusted Publishing.
- Build release binaries with `cargo-auditable` and `--locked`.
- Attach to every GitHub Release:
  - SHA-256 checksums (`SHA256SUMS`)
  - Software Bill of Materials (SBOM) meeting the CISA 2026 minimum elements: a component hash and hash algorithm, a license identifier, and a PURL or CPE for each component, and the SBOM's tool name, tool version, and generation context
  - GitHub build provenance attestations with `actions/attest`, pinned by full SHA (SLSA v1.0 Build Level 2; `attest-build-provenance` is a wrapper)
  - Adopter verification commands (`sha256sum -c`, `gh attestation verify`)

### `release-plz.toml`

```toml
# release-plz.toml
[workspace]
changelog_update = true
dependencies_update = false     # Dependabot updates external dependencies.
git_release_enable = true       # Create a GitHub release when the job publishes the tag.
git_release_draft = true        # Keep a draft until you upload the binaries and SBOMs.
pr_labels = ["release"]
# Open release pull requests for features, fixes, and incompatible changes (type!:).
# Other commits enter the changelog.
release_commits = "^((feat|fix)[(!:]|[a-z]+(\\([^)]*\\))?!:)"
semver_check = true             # Use cargo-semver-checks to calculate new versions.
```

`release_commits` opens release pull requests for `feat`, `fix`, and breaking `type!:` commits only. Other commits enter the changelog. For a repository with one package, remove the `[[package]]` table that sets `git_tag_name`. The full release workflow (release job, Trusted Publishing, attestations) is in [releases.md](https://github.com/kerryhatcher/rusty-dev/blob/main/releases.md).

## Governance & Repository Rulesets

- **Licensing**: Dual-license `MIT OR Apache-2.0` (`LICENSE-MIT` + `LICENSE-APACHE` in root) and note Apache-2.0 Section 5 inbound=outbound licensing in `CONTRIBUTING.md`.
- **Rulesets**: Protect `main`, active release branches, and `v*` release tags (restrict `v*` tag creation/update/deletion to the release GitHub App). Require PR reviews, status checks, and no direct pushes.
- **`CODEOWNERS`**: Require expert review on `.github/workflows/`, `deny.toml`, `supply-chain/`, `SECURITY.md`, cryptography, authentication, and `unsafe`/FFI modules.
- **Continuity**: Two or more org owners with phishing-resistant MFA; grant crate ownership to a GitHub team (`cargo owner --add github:<org>:<team>`).

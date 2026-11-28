# CI/CD Pipeline

A production Rust CI pipeline applies quality, compatibility, and security gates to each change.
It executes on the target operating systems.
By default, runner permissions are read-only.
Each third-party GitHub Action has an immutable commit SHA pin.

## Design principles

1. Use separate parallel jobs for tests, lints, documentation, SemVer, MSRV, security, and supply-chain reviews.
   A format error must not hide a Windows regression or security advisory.
2. Execute tests on Linux, macOS, and Windows.
   This finds differences in paths, newlines, file locks, and environments.
3. Use `concurrency` to cancel previous PR jobs after new pushes.
   Do not cancel `main` branch jobs.
4. Use `Swatinem/rust-cache` for `~/.cargo` and applicable `target/` artifacts.
   This can decrease CI elapsed time by 50–80%.
5. Scan `.github/workflows/` with `zizmor`.
   This identifies template injection, excessive token permissions, and unpinned actions.

## The CI workflow

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
  # Required checks must also report on merge queue runs, or a queue waits on
  # them forever. Merge-group refs are unique, so they are never cancelled.
  merge_group:
  schedule:
    # Weekly scan catches newly published advisories on quiet repositories.
    - cron: "0 6 * * 1"

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}

env:
  CARGO_TERM_COLOR: always

# Default every job to read-only. Grant narrowly scoped write/OIDC permissions
# only inside dedicated release/attestation jobs on protected refs.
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
          tool: cargo-nextest
      - run: cargo nextest run --all-features --locked
      # Omit `cargo test --doc` if the package has no library target (`src/lib.rs`).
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
      # Override any committed `rust-toolchain.toml` so cargo uses 1.96.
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
          tool: just,cargo-audit,cargo-deny,cargo-geiger
      - run: cargo audit
      - run: cargo deny check
      - uses: aquasecurity/trivy-action@ed142fd0673e97e23eac54620cfb913e5ce36c25 # v0.36.0
        with:
          version: "v0.76.2"
          scan-type: fs
          scanners: vuln,secret
          exit-code: "1"
          skip-dirs: target
      - uses: zizmorcore/zizmor-action@45d7276c9ca790aabd705e31ca99c6185c3e76dd # v0.8.1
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
          tool: cargo-vet
      - run: cargo vet --locked
```

### The `semver` workflow (`.github/workflows/semver.yml`)

The `semver` check has a separate workflow because it uses the PR title.
The check must repeat after a title change.
An `edited` trigger in the main CI workflow would repeat the full matrix after each title or description change.

```yaml
name: SemVer

on:
  pull_request:
    # `edited`: the PR title decides whether a break is allowed, so renaming
    # `feat!:` to `feat:` must re-run the check.
    types: [opened, edited, reopened, synchronize]
  # Required checks must report in merge queues. The job is skipped there (a
  # skipped job reports success) because the PR run already checked the title.
  # Only safe with the queue's "Only merge non-failing pull requests" setting.
  merge_group:

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

permissions:
  contents: read

jobs:
  semver:
    name: semver
    if: github.event_name == 'pull_request'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0 # the baseline commit must exist locally
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - uses: taiki-e/install-action@073e1fd0bc889c9aee68dbaaa927cde1b5653a83 # v2.90.11
        with:
          tool: cargo-semver-checks
      - name: Check API changes against the base branch
        env:
          BASE_SHA: ${{ github.event.pull_request.base.sha }}
          # Through env, never inline `${{ }}`, so a title cannot inject shell.
          TITLE: ${{ github.event.pull_request.title }}
        run: |
          # A title marked breaking (`feat!:`, `refactor(api)!:`) declares an
          # intentional break: reviewers approve it and release-plz bumps the
          # major version. Any other title must not break the public API.
          release_type=minor
          if [[ "$TITLE" =~ ^[a-z]+(\([^\)]*\))?!: ]]; then
            release_type=major
          fi
          cargo semver-checks --baseline-rev "$BASE_SHA" --release-type "$release_type"
```

## Job breakdown

### `test` — cross-platform nextest + doctests

- The job executes on Linux, macOS, and Windows.
  With `fail-fast: false`, a failure does not hide results from the other operating systems.
- The job uses `cargo nextest run --all-features --locked` for isolated parallel binary tests.
  It uses `cargo test --doc --all-features --locked` for documentation examples.

### `lint` — formatting, clippy, and rustdoc

- Runs `cargo fmt --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`,
  and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`.

### `semver` — public API compatibility (libraries)

- The check has its own [workflow](#the-semver-workflow-githubworkflowssemveryml), which repeats after a PR title change.
- `cargo-semver-checks` compares each PR with its base commit through `--baseline-rev`.
  This isolates the PR's API changes.
  A crates.io comparison would fail subsequent PRs after an intentional API break until the next publication.
- For an intentional API break, put `!` in the PR title.
  See [Commit conventions](releases.md#commit-conventions).
  The job then uses `--release-type major`, and reviewers can see the declared API break.
  `release-plz` increases the major version, or the minor version for `0.x`, in the next Release PR.
  No manual version change is necessary.
- Without `!`, the check uses `--release-type minor` and rejects detected API breaks.
  The tool does not detect all breaks, such as some return-type changes.
  Reviewers must also check for an absent `!`.
- The job executes only for pull requests. In a merge queue, it skips execution and reports success.
  If you use GitHub Merge Queue, enable **Only merge non-failing pull requests**.
  Otherwise, a group can merge a PR with a failed `semver` check.
- At release time, `release-plz` compares the crate with the published version through `semver_check = true`.
- Binary-only repositories without a published library target can remove this job.

### `msrv` — MSRV enforcement

- The job uses the exact `rust-version` from `Cargo.toml` (`"1.96"`).
  It executes the full test suite with `--locked`.

### `security` — advisories, licenses, secrets, workflow linting, and `unsafe`

- Runs `cargo audit` and `cargo deny check`.
- Runs SHA-pinned Trivy filesystem scanning (`vuln,secret`).
- Runs `zizmor` static security analysis against `.github/workflows/`.
- Runs `just geiger` (informational `unsafe` trend report).

### `vet` — locked supply-chain trust verification

- The job uses `cargo vet --locked` to verify the committed `supply-chain/imports.lock`.
  It does not fetch unreviewed remote audit state during the check.

## Pinning action versions and auditing workflows

Pin each first-party and third-party GitHub Action to a complete 40-character commit SHA.
Add a version comment after the SHA:

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
- uses: aquasecurity/trivy-action@ed142fd0673e97e23eac54620cfb913e5ce36c25 # v0.36.0
```

An attacker with access to an action repository can change mutable tags such as `@v1` and `@v0.36.0`.
In March 2026, an attacker changed more than 75 `aquasecurity/trivy-action` and `setup-trivy` tags to credential-theft code.
The identifiers are `CVE-2026-33634` and `GHSA-69fq-xp46-6x23`.
Workflows with mutable tags executed the code. SHA-pinned workflows were not affected.



Resolve each tag to its commit SHA yourself. Do not copy SHAs without verification:

```bash
gh api repos/actions/checkout/commits/v7.0.1 --jq .sha
```

Apply these additional workflow controls:

- Enable GitHub's **Actions SHA-pinning policy** for the repository or organization.
- Restrict permitted third-party actions and reusable workflows.
- Set `persist-credentials: false` on `actions/checkout`, unless a subsequent step in the job must push commits.
  The `zizmor` `artipacked` rule identifies an absent setting.
- Verify Node 24 support in pinned actions.
  GitHub removed Node 20 from hosted runners in September 2026, so previous `node20` actions fail.
- Block untrusted fork access to secrets and write tokens.
  `actions/checkout@v7` also blocks unsafe fork checkouts on `pull_request_target` triggers.

## Evidence retention and scheduled checks

PR checks execute when code changes. The weekly `schedule` trigger also detects new RustSec advisories in inactive repositories.
A new advisory can fail all open PRs at the same time.
Alternatively, use a separate daily advisory workflow rather than a required PR check.
In either case, record alert triage.

Keep release logs, checksums, SBOMs, provenance attestations, and test reports for the support or contractual retention period.
Do not upload sensitive logs or raw memory dumps as public artifacts.

## Further reading

- [GitHub Actions secure use reference](https://docs.github.com/en/actions/reference/security/secure-use)
- [zizmor: static security analysis for GitHub Actions](https://docs.zizmor.sh/)
- [cargo-nextest in CI](https://nexte.st/docs/ci-features/)
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)
- [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache)
- [taiki-e/install-action](https://github.com/taiki-e/install-action)

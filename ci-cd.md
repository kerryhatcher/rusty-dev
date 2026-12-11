# CI/CD Pipeline

The continuous integration (CI) pipeline checks quality, compatibility, and
security for each change. It starts jobs on each target operating system.
Jobs have read-only permissions by default. The workflow uses full commit
SHAs for GitHub Actions.

## Workflow configuration

1. Put the test, lint, SemVer, MSRV, security, and supply-chain checks in different jobs.
   The jobs can operate in parallel. A format error does not stop the Windows
   test job or the security job.
2. Use Linux, macOS, and Windows in the test matrix. The matrix can find
   differences in paths, newlines, file locks, and environment variables.
3. Use `concurrency` to cancel a previous pull request job after a new push.
   Do not cancel jobs for `main`.
4. Use `Swatinem/rust-cache` to cache `~/.cargo` and applicable files in `target/`.
   This can decrease elapsed CI time.
5. Scan `.github/workflows/` with `zizmor`. The scan can identify template injection and actions without full commit SHAs.
   It can also identify tokens that have more permissions than necessary.

## The CI workflow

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

Require `ci-success` in the branch ruleset, not the individual jobs. A required
check that never reports blocks every merge. The job names `test (ubuntu-latest)`,
`test (macos-latest)`, `test (windows-latest)` and `msrv (1.96)` change when you
edit the matrix or the MSRV, and the ruleset keeps waiting for the old names.
Add each new job to `needs`. The `semver` and `pr-title` workflows run
separately, so require those checks by name as well.

### The `semver` workflow (`.github/workflows/semver.yml`)

The `semver` check uses the pull request title. Its workflow starts again
when the title changes. Use the `edited` trigger only in this separate
workflow. The main CI workflow does not use `edited`, so a title or
description change does not start the full test matrix again.

```yaml
name: SemVer

on:
  pull_request:
    # Use edited to start the check again when the pull request title changes.
    # A change from feat!: to feat: can change the result.
    types: [opened, edited, reopened, synchronize]
  # Mandatory checks must report a result to the merge queue.
  # The job skips the check and reports success because CI checks each pull request.
  # In queue settings, enable "Only merge non-failing pull requests".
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
          tool: cargo-semver-checks@0.51.0
          fallback: none
      - name: Check API changes against the base branch
        env:
          BASE_SHA: ${{ github.event.pull_request.base.sha }}
          # Read the title from the environment. Do not insert it into shell code.
          TITLE: ${{ github.event.pull_request.title }}
        run: |
          # The ! marker tells reviewers about an intentional incompatible change.
          # release-plz selects the version for that change.
          # Without the marker, the public API must stay compatible.
          release_type=minor
          if [[ "$TITLE" =~ ^[a-z]+(\([^\)]*\))?!: ]]; then
            release_type=major
          fi
          cargo semver-checks --baseline-rev "$BASE_SHA" --release-type "$release_type"
```

## Job breakdown

### `test` — cross-platform nextest + doctests

The job uses Linux, macOS, and Windows. With `fail-fast: false`, a failure on
one platform does not stop the tests on the other platforms. The job uses
`cargo nextest run --all-features --locked` with one process for each test. It
uses `cargo test --doc --all-features --locked` for documentation examples.

### `lint` — formatting, clippy, and rustdoc

The job uses these commands.

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`

### `semver` — public API compatibility (libraries)

The [`semver` workflow](#the-semver-workflow-githubworkflowssemveryml) starts
again when the pull request title changes. The
`cargo-semver-checks` command compares the pull request with its base commit
(`--baseline-rev`). A comparison with crates.io could reject all
pull requests after an intentional incompatible change until the next release.

For an intentional incompatible change, add `!` to the pull request title.
Refer to [Commit conventions](releases.md#commit-conventions).
The job uses `--release-type major` when the title contains `!`. The title
shows the change to reviewers. `release-plz` increases the major version in
the next release pull request, or the minor version for `0.x`.

If the title has no `!`, the job uses `--release-type minor`. The job fails
when it finds an incompatible change. `cargo-semver-checks` can miss some
changes, such as some return-type changes. Reviewers must also check that the
title has the marker when necessary.

The job checks pull requests. A merge-queue job skips the check and reports
success. If you use GitHub Merge Queue, enable **Only merge non-failing pull requests**.
Otherwise, a pull request with a failed check can merge as part of a group.
At release time, `release-plz` checks the published crate (`semver_check = true`).

If the repository publishes only binaries, you can omit this job.

### `msrv` — MSRV enforcement

The workflow sets the MSRV directly. The job starts the full test suite with
`--locked` on that toolchain.

If you change `rust-version` in `Cargo.toml`, update the workflow in the same commit.
Refer to [Increase the MSRV](msrv.md#increase-the-msrv).

### `security` — advisories, licenses, secrets, workflow linting, and `unsafe`

The job uses these checks.

- `cargo audit` and `cargo deny check`.
- Trivy filesystem scans for vulnerabilities and secrets (`vuln,secret`). The
  workflow uses the full commit SHA for the scanner action.
- `zizmor` checks `.github/workflows/`.
- `just geiger` gives an informational report on `unsafe` code.

### `verify` — drift and proof jobs for a verified core (optional)

Use these two jobs only if the project has a verified core. Each job takes its
tool pins from `versions.env`.

- The drift job extracts the Rust code again with Charon and Aeneas and
  compares it with the committed Lean files.
- The proof job runs `lake build --wfail` and checks the axioms of each theorem
  against an allow-list.

Run the drift job on every pull request. Run the proof job on pull requests
that change the verified crate, `proofs/`, or `versions.env`, and on `main`.
The full workflows, the run times, and the notes are in
[Formal verification](formal-verification.md#ci).

### `vet` — locked supply-chain trust verification

The job uses `cargo vet --locked`. The command uses the reviewed
`supply-chain/imports.lock` and does not download new audit records.

### `coverage` — SonarCloud coverage and quality gate

[SonarCloud](https://sonarcloud.io) reports coverage on new code and applies a
quality gate to each pull request. For a Rust project, you generate an LCOV
file with `cargo-llvm-cov` and give the scanner its path.

```yaml
  coverage:
    name: coverage
    runs-on: ubuntu-latest
    # Fork pull requests cannot read SONAR_TOKEN, so the scan would fail.
    if: github.event_name == 'push' || github.event.pull_request.head.repo.full_name == github.repository
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          # Full history is needed for blame data and new-code detection.
          fetch-depth: 0
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      # Run in the checkout so that a rust-toolchain.toml selects the toolchain
      # that receives the component.
      - run: rustup component add llvm-tools-preview
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
      - uses: taiki-e/install-action@073e1fd0bc889c9aee68dbaaa927cde1b5653a83 # v2.90.11
        with:
          tool: cargo-llvm-cov@0.9.2
          fallback: none
      - run: mkdir -p build/sonar
      - run: cargo llvm-cov --workspace --locked --lcov --output-path build/sonar/lcov.info
      - uses: SonarSource/sonarqube-scan-action@70bad232163b09d998ea0707ee80c0ec80798c16 # v8.5.1
        env:
          SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
```

Put the scanner settings in `sonar-project.properties` at the repository root.

```properties
sonar.organization=my-org
sonar.projectKey=my-org_my-repo
sonar.rust.lcov.reportPaths=build/sonar/lcov.info
sonar.qualitygate.wait=true
```

The scan log shows a `Rust LCOV Coverage` sensor when SonarCloud reads the
file. In one test workspace with about 28 percent overall line coverage, the
pull request gate reported 56.1 percent coverage on new code.

Check these points when you set up a project.

- **Turn off automatic analysis.** SonarCloud enables it for a newly imported
  project. It conflicts with the CI-based scan. Turn it off in
  **Administration**, **Analysis Method**.
- **The default gate fails without coverage.** The built-in quality gate needs
  80 percent coverage on new code. A Rust project that does not upload a
  report fails every pull request. Upload coverage, or change the gate on
  purpose.
- **Enforce the gate in the job.** By default the scanner uploads the report
  and exits, so the job passes even when the quality gate fails.
  `sonar.qualitygate.wait=true` makes the scanner poll for the gate result and
  fail the job (`sonar.qualitygate.timeout` sets the wait, 300 seconds by
  default). A skipped fork pull request job reports no gate result, so do not
  rely on this check alone for forks.
- **Fork pull requests cannot read `SONAR_TOKEN`.** Use the `if:` guard in the
  example so those runs skip the job.
- **`rust-toolchain.toml` overrides the action's toolchain.**
  `dtolnay/rust-toolchain` installs the component on the toolchain you give it,
  not on the one the file pins. Run `rustup component add llvm-tools-preview`
  in the checkout so the pinned toolchain gets it.
- **The keys must match.** `sonar.organization` and `sonar.projectKey` must
  match the SonarCloud organization and project. The project key defaults to
  `<organization>_<repository>`.
- **SonarCloud and SonarQube differ.** SonarCloud needs only `SONAR_TOKEN`; its
  default host is `https://sonarcloud.io`. A self-hosted SonarQube server also
  needs `SONAR_HOST_URL`.
- **Doctests.** `cargo llvm-cov nextest` does not measure doctests, so they
  are not in the uploaded report.

> **Not verified.** `sonar.rust.clippy.reportPaths` imports the JSON output of
> `cargo clippy --message-format=json`. One test configured it, but the scan
> log did not confirm that SonarCloud applied it. Check your own scan log
> before you rely on it.

## Pinning action versions and auditing workflows

For each GitHub Action, use the full 40-character commit SHA. Add a comment
with the version.

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
- uses: aquasecurity/trivy-action@ed142fd0673e97e23eac54620cfb913e5ce36c25 # v0.36.0
```

A person with access to an upstream action repository can move a tag such as
`@v1` or `@v0.36.0`. In March 2026, attackers moved 76 of the 77 tags of
`trivy-action` to code that could steal credentials (`CVE-2026-33634`; see
[Security scanning](security-scanning.md#repository--lockfile-scanning-trivy)
for the affected versions).
Workflows that used the affected tags started the malicious code. Workflows
with unaffected commit SHAs continued to use their original code.

To find the correct commit SHA, resolve the version tag in the action repository.

```bash
gh api repos/actions/checkout/commits/v7.0.1 --jq .sha
```

Use these workflow security controls.

- Enable the GitHub Actions policy that makes full commit SHAs mandatory.
- Limit which third-party actions and reusable workflows can operate.
- If the job does not push commits, set `persist-credentials: false` in `actions/checkout`.
  `zizmor` can report an absent setting under `artipacked`.
- Make sure that the actions support Node 24. GitHub removed Node 20 from its
  hosted runners in September 2026.
- Block access to secrets and write tokens from untrusted forks.
  `actions/checkout@v7` also blocks unsafe fork checkouts with the
  `pull_request_target` and `workflow_run` triggers.

## Records and scheduled checks

Pull request checks occur when code changes. A weekly `schedule` check can
find new RustSec advisories in a repository without recent changes. A new
advisory can also cause all open pull requests to fail. If necessary, put
the advisory scan in its own daily workflow. Record the response to each alert.

Keep release job logs, checksums, SBOMs, provenance attestations, and test
reports for the support or contractual period. Do not publish logs with
sensitive data or raw memory dumps as public artifacts.

## Further reading

- [GitHub Actions secure use reference](https://docs.github.com/en/actions/reference/security/secure-use)
- [zizmor: static security analysis for GitHub Actions](https://docs.zizmor.sh/)
- [cargo-nextest: partitioning tests in CI](https://nexte.st/docs/ci-features/partitioning/)
- [cargo-nextest: archiving test binaries](https://nexte.st/docs/ci-features/archiving/)
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)
- [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache)
- [taiki-e/install-action](https://github.com/taiki-e/install-action)

# Release Automation

Releases must be repeatable and cryptographically verifiable.
Automate version calculation, changelogs, lockfile updates, crates.io publication, binary builds, SBOMs, and provenance attestations.
Require human review of the Release PR.
Make each tag, crates.io package, and binary artifact through a protected CI workflow.

## Rust-native release automation with `release-plz`

[`release-plz`](https://release-plz.dev/) is the Rust-native release automation
tool built specifically around Cargo workspaces, [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
and [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks).

`release-plz` supplies these controls:

1. It combines Conventional Commits with `cargo-semver-checks`.
   If the tool detects a public API break, it calculates an incompatible version increase even for a `fix:` or `feat:` commit.
   It records the API break in the PR.
2. It updates `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` in the Release PR.
   CI does the tests before merge. The tagged commit then needs no lockfile changes.
3. It exchanges a short-lived GitHub OIDC token with crates.io.
   It does not need a stored long-lived `CARGO_REGISTRY_TOKEN`.

### Commit conventions

| Prefix | Typical Bump | Example |
|--------|--------------|---------|
| `fix:` | Patch (`0.1.x` / `1.0.x`) | `fix: degrade wrong-typed JSON fields to None` |
| `feat:` | Minor (`1.x.0`) | `feat: add TOML config file support` |
| `<type>!:` (or an API break caught by `cargo-semver-checks` in a Release PR) | Major (`x.0.0`, or minor on `0.x`) | `feat!: require structured Error return` |

The `docs:`, `chore:`, `ci:`, `refactor:`, and `test:` prefixes do not cause releases if `release_commits` is configured.
See [Configuration](#configuration-release-plztoml).
Without that filter, each commit causes a package update and a Release PR with a patch increase.
These commits continue to appear in the changelog.
To release a dependency correction independently, use a PR title such as `fix(deps): …`.
This also applies to a security patch in a binary's `Cargo.lock`.

Mark each incompatible change with `!` in the commit header, such as `feat!:` or `refactor(api)!:`.
The specification permits a `BREAKING CHANGE:` footer alone, but this setup requires the header marker.
The `release_commits` pattern examines the header. Squash merges do not preserve a footer from the PR description.
A footer-only change can therefore receive an incorrect minor or patch version.

The CI [`semver` job](ci-cd.md#semver--public-api-compatibility-libraries) rejects detected public API breaks if the PR title has no `!`.
The tool does not detect all API breaks, behavior changes, or binary CLI breaks.
Reviewers must also examine parameter changes, return-type changes, behavior, and CLI changes for an absent `!`.

The full grammar (types, optional `(scope)`, `!`, and `BREAKING CHANGE:`
footers) is defined by the
[Conventional Commits 1.0.0 specification](https://www.conventionalcommits.org/en/v1.0.0/#specification).

### Enforcing the convention

`release-plz` uses commit messages to calculate versions and changelog entries.
Enforce the commit convention with these three controls:



1. **Use squash merges with the PR title as the complete commit message.**
   Each commit on `main` then corresponds to one PR title.
   Branch commits can use other messages.
   However, a `[skip ci]` marker in the latest branch commit also skips `pull_request` workflows.
   The required `pr-title` check then does not report.
   To restart the check, push a commit without the marker.
   A `pull_request_target` trigger avoids this condition, but `zizmor` identifies that trigger as dangerous.



   ```bash
   gh api -X PATCH repos/OWNER/REPO \
     -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
     -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=BLANK
   ```

   `BLANK` excludes the PR description from the commit message.
   Otherwise, a `[skip ci]` marker in the description can reach `main` and skip push workflows, including releases.
   This setting also excludes `BREAKING CHANGE:` footers in the description. Use `!` in the title.

   The settings supply only the default merge message. The person who merges can change it in the merge dialog.
   Review that message before merge.
   GitHub Enterprise Cloud can also enforce a **commit message pattern** restriction on `main`.



2. **Check the PR title in CI.** This workflow uses no third-party actions and
   no token permissions:

   ```yaml
   # .github/workflows/pr-title.yml
   name: PR title

   on:
     pull_request:
       # `edited` re-runs the check when the title changes; `synchronize` keeps
       # the required check attached to the latest commit.
       types: [opened, edited, reopened, synchronize]
     # Required checks must also report on merge queue runs. The title was
     # already validated on the PR, so the job passes without a check there.
     # This is only safe with the queue's "Only merge non-failing pull
     # requests" setting enabled (see below).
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

   Make `pr-title` a required status check in the branch ruleset.
   See [Project governance](governance.md#branch-and-tag-protection-with-github-rulesets).
   If you use GitHub Merge Queue, enable **Only merge non-failing pull requests**.
   Otherwise, a group can merge a PR with a failed title check. Merge-group execution does not examine titles again.



3. **Apply the convention to bot PRs.**
   `release-plz` uses `chore: release v…` or `chore(<package>): release v…`. These titles pass the check.
   Set the Dependabot `commit-message` configuration to make its titles pass too.
   See [Dependency management](dependencies.md#dependabot-with-grouping-and-cooldowns).

Keep the type list in the pattern the same as the lists in `CONTRIBUTING.md` and `AGENTS.md`.
If merge commits or rebase merges are permitted, all branch commits reach `main`.
In that case, use a per-commit check such as [`commitlint`](https://commitlint.js.org/) or [`cocogitto`](https://docs.cocogitto.io/).

### Configuration (`release-plz.toml`)

```toml
# release-plz.toml
[workspace]
changelog_update = true
dependencies_update = false     # Dependabot owns external dependency updates
git_release_enable = true       # Create GitHub Release when tag is published
git_release_draft = true        # Keep draft until binary/SBOM assets are uploaded (for immutable releases)
pr_labels = ["release"]
# Only features, fixes, and breaking changes (`type!:`) open a Release PR;
# other commits still reach the changelog.
release_commits = "^((feat|fix)[(!:]|[a-z]+(\\([^)]*\\))?!:)"
semver_check = true             # Run cargo-semver-checks when computing bumps

[[package]]
name = "my-crate"
git_tag_name = "v{{ version }}"
```

### Rules to preserve clean automation

- Do not edit `version` in `Cargo.toml` or `CHANGELOG.md` manually.
  To release the package, merge the automated Release PR.
- Merge only a current Release PR.
  `release-plz release` publishes the contents of `main` after merge.
  If other changes reach `main` after the last Release PR update, its version and changelog can be incorrect.
  For example, an incompatible change can receive a minor version.
- Wait for the `release-pr` job for the latest `main` commit to finish.
- Review the new version and changelog again.
- Do not click **Update branch** on the Release PR.
  That operation merges `main` without recalculation of the version or changelog.
  Let `release-plz` regenerate the PR.
- Keep **Require branches to be up to date** enabled.
  See [Project governance](governance.md#branch-and-tag-protection-with-github-rulesets).
- If you use a merge queue, add the Release PR only when the queue is empty.
  Otherwise, the queue can put other changes before a Release PR that did not include them in its calculation.
- Publish the initial `0.1.0` release manually.
  crates.io requires an initial publication before you can configure Trusted Publishing for a new crate name.
  Subsequent releases use OIDC.

## Crates.io OIDC Trusted Publishing setup

Before you automate releases, configure **Trusted Publishing** on crates.io.
This removes the need for a long-lived crates.io API token in GitHub Secrets.

1. Open the crate on [crates.io](https://crates.io).
2. Open **Settings → Trusted Publishing**.
3. Add a GitHub configuration with the **Repository owner**, **Repository name**, **Workflow filename** (`release.yml`), and **Environment** (`release`).
4. In GitHub **Settings → Environments**, make a protected `release` environment.
5. Restrict the environment to `main`.
6. Optionally, require reviewers.

If a custom workflow calls `cargo publish` directly, use the official authentication action:
`rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1.0.6`.
The action exchanges the OIDC JWT for a temporary `CARGO_REGISTRY_TOKEN`.

## The release workflow (`.github/workflows/release.yml`)

```yaml
name: Release

on:
  push:
    branches: [main]

permissions:
  contents: read

jobs:
  # Opens or updates the Release PR on every merge to main.
  release-pr:
    name: release-pr
    if: ${{ !startsWith(github.event.head_commit.message, 'chore(release):') }}
    # Serialize Release PR updates; the freshness step below handles ordering.
    concurrency:
      group: release-plz-${{ github.ref }}
      cancel-in-progress: false
      # Keep every pending run (FIFO) instead of letting a newly queued run
      # replace a pending one, so the run for the newest commit is never lost.
      # (actionlint <= 1.7.12 does not know this key yet: rhysd/actionlint#654.)
      queue: max
    runs-on: ubuntu-latest
    permissions:
      contents: write
      pull-requests: write
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      - uses: actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc # v3.4.0
        id: app-token
        with:
          client-id: ${{ vars.RELEASE_APP_CLIENT_ID }}
          private-key: ${{ secrets.RELEASE_APP_PRIVATE_KEY }}
          # Scope the token below the App's installation permissions:
          # release-pr pushes the release branch and opens/updates the PR.
          permission-contents: write
          permission-pull-requests: write
      # `concurrency` does not guarantee runs execute in push order. Skip this
      # run if `main` has moved on, so an older run never overwrites a Release
      # PR computed from a newer commit; the newer commit's run updates it.
      - name: Check this run is for the latest main commit
        id: fresh
        env:
          GH_TOKEN: ${{ github.token }}
          REPO: ${{ github.repository }}
          RUN_SHA: ${{ github.sha }}
        run: |
          head=$(gh api "repos/$REPO/commits/main" --jq .sha)
          if [ "$head" = "$RUN_SHA" ]; then latest=true; else latest=false; fi
          echo "latest=$latest" >> "$GITHUB_OUTPUT"
      - name: Update Release PR
        if: steps.fresh.outputs.latest == 'true'
        uses: release-plz/action@66b324fd6c72d05d2a08568492ecdd62bfb8a62b # v0.5.148
        with:
          command: release-pr
        env:
          GITHUB_TOKEN: ${{ steps.app-token.outputs.token }}

  # Publishes to crates.io via OIDC and creates the Git tag/GitHub Release
  # when a Release PR is merged to main.
  release:
    name: release
    runs-on: ubuntu-latest
    environment: release
    outputs:
      releases_created: ${{ steps.rp.outputs.releases_created }}
      releases: ${{ steps.rp.outputs.releases }}
    permissions:
      contents: write
      id-token: write # Required for crates.io OIDC Trusted Publishing
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      - uses: actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc # v3.4.0
        id: app-token
        with:
          client-id: ${{ vars.RELEASE_APP_CLIENT_ID }}
          private-key: ${{ secrets.RELEASE_APP_PRIVATE_KEY }}
          # release pushes tags and GitHub Releases; it only reads PRs (to
          # find the merged Release PR and credit contributors).
          permission-contents: write
          permission-pull-requests: read
      - name: Release crates and tag
        id: rp
        uses: release-plz/action@66b324fd6c72d05d2a08568492ecdd62bfb8a62b # v0.5.148
        with:
          command: release
        env:
          GITHUB_TOKEN: ${{ steps.app-token.outputs.token }}
          # Do NOT set CARGO_REGISTRY_TOKEN — release-plz uses OIDC automatically.
```

### Why use a dedicated GitHub App token?

The default `GITHUB_TOKEN` does not start CI for generated Release PRs or downstream workflows for generated tags.
Use `actions/create-github-app-token@v3` to make a short-lived installation token from a GitHub App with minimum permissions.
The Release PR then gets full CI before merge, and tag workflows start.

Request only necessary permissions through the action's `permission-*` inputs.
Without these inputs, the token inherits all App installation permissions.
`zizmor` reports this as a high-severity [`github-app`](https://docs.zizmor.sh/audits/#github-app) finding.
Give the App **Contents** and **Pull requests** read and write permissions, as `release-plz` requires.
Use the inputs to restrict each job's token further.

## Cross-platform binary builds and `cargo-auditable`

If you supply precompiled CLI or service binaries, build them on current native GitHub-hosted runners.
Do not use the retired `macos-14` runner:

```yaml
  build-binaries:
    name: build (${{ matrix.target }})
    needs: release
    if: ${{ needs.release.outputs.releases_created == 'true' }}
    runs-on: ${{ matrix.runner }}
    permissions:
      contents: write
      id-token: write
      attestations: write
      artifact-metadata: write
    strategy:
      fail-fast: false
      matrix:
        include:
          - runner: ubuntu-22.04
            target: x86_64-unknown-linux-gnu
            archive_ext: tar.gz
          - runner: ubuntu-22.04-arm
            target: aarch64-unknown-linux-gnu
            archive_ext: tar.gz
          - runner: macos-15
            target: aarch64-apple-darwin
            archive_ext: tar.gz
          - runner: windows-latest
            target: x86_64-pc-windows-msvc
            archive_ext: zip
          - runner: windows-11-arm
            target: aarch64-pc-windows-msvc
            archive_ext: zip
```

### Platform & libc notes

- GNU binaries from `ubuntu-22.04` link to an earlier `glibc` than binaries from `ubuntu-24.04`.
  This permits use on earlier enterprise Linux distributions.
  For static Linux binaries without `glibc`, use `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`.
- Rust 1.90 changed Intel macOS (`x86_64-apple-darwin`) to **Tier 2**.
  Rust supplies standard-library artifacts but does not execute automated test suites on Intel macOS.
  If you cross-compile this target from `macos-15`, state the Tier-2 support level in `README.md`.
- For generated shell or PowerShell installers, Homebrew formulas, or MSI packages, combine `release-plz` with [`dist`](https://github.com/axodotdev/cargo-dist).
  The previous name of `dist` was `cargo-dist`.

### Embedding the dependency graph with `cargo-auditable`

Compile every shipped binary with [`cargo-auditable`](https://github.com/rust-secure-code/cargo-auditable):

```bash
cargo auditable build --release --locked --target "${{ matrix.target }}"
```

`cargo-auditable` puts a compressed dependency manifest in the binary's `dep-v0` section.
`cargo audit bin`, Trivy, Grype, and OSV-Scanner can then examine deployed executables without source code or `Cargo.lock`.

## Packaging, checksums, SBOMs, and SLSA provenance

Archive each binary with `README.md`, `LICENSE-MIT`, and `LICENSE-APACHE`.
Then, publish the verification artifacts:

```bash
# 1. Deterministic SHA-256 checksum manifest across all release archives
sha256sum my-crate-*.tar.gz my-crate-*.zip > SHA256SUMS

# 2. Source-time CycloneDX SBOM scoped to shipped binary targets (omits dev-deps)
cargo cyclonedx --format json --describe binaries

# (Optional) SPDX 2.3 JSON SBOM for multi-crate workspaces
cargo sbom --output-format spdx_json_2_3 > my-crate.spdx.json
```

### Meeting CISA's 2026 Minimum Elements for an SBOM

CISA's July 2026 minimum elements require machine-readable SBOM information about these items:

- Component hashes.
- Component licenses.
- SBOM tool metadata.
- Transitive coverage.
- Generation context.

Generate SBOMs from the exact `--locked` release tree.
State the target triple and Cargo features in the release notes.
Attach the SBOM to the GitHub Release.
Attach `SHA256SUMS` to the GitHub Release.

### Cryptographic build provenance attestations and immutable releases

Use `actions/attest@v4` to bind each release archive and SBOM to the repository, commit SHA, and workflow identity.
`actions/attest-build-provenance@v4` is a wrapper around `actions/attest`:

```yaml
      - name: Attest release artifacts
        uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2
        with:
          subject-path: dist/my-crate-*
```

Enable **Immutable Releases** under **Settings → General → Releases → Enable release immutability**.
After publication, the release tag and uploaded assets cannot change, even if an attacker subsequently obtains a token.
This control preserved `trivy-action` `v0.35.0` during the March 2026 tag attack.

Set `git_release_draft = true` in `release-plz.toml`.
Upload all platform archives, SBOMs, and `SHA256SUMS` to the draft release.
As the final job step, publish the draft with `gh release edit "$TAG" --draft=false`.
After publication, you cannot add assets.



Give users the exact verification commands in `README.md` or the release notes:

```bash
sha256sum --check SHA256SUMS
gh release verify v0.2.0 --repo YOUR_ORGANIZATION/YOUR_REPOSITORY
gh attestation verify ./my-crate-0.2.0-x86_64-unknown-linux-gnu.tar.gz \
  --owner YOUR_ORGANIZATION \
  --signer-workflow YOUR_ORGANIZATION/YOUR_REPOSITORY/.github/workflows/release.yml
```

## Further reading

- [release-plz documentation](https://release-plz.dev/)
- [crates.io Trusted Publishing (OIDC) guide](https://crates.io/docs/trusted-publishing)
- [Conventional Commits 1.0.0 specification](https://www.conventionalcommits.org/en/v1.0.0/)
- [cargo-auditable documentation](https://github.com/rust-secure-code/cargo-auditable)
- [cargo-cyclonedx](https://github.com/CycloneDX/cyclonedx-rust-cargo) & [cargo-sbom](https://crates.io/crates/cargo-sbom)
- [CISA Software Bill of Materials (SBOM) resources](https://www.cisa.gov/sbom)
- [GitHub Artifact Attestations](https://docs.github.com/en/actions/concepts/security/artifact-attestations)

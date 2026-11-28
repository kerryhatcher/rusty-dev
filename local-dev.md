# Local Development

A local development setup must let contributors clone the repository, install tools, and do the same checks as CI.
These instructions apply to human contributors and AI agents.

## The `justfile`

Use the `justfile` for development tasks.
Start `just` to list the available recipes.
Start `just ci` to execute the full check suite:

```makefile
# List available recipes by default, or run `just ci` to execute every check.
default:
    @just --list

# Check formatting without modifying files.
fmt:
    cargo fmt --check

# Reformat in place.
fmt-fix:
    cargo fmt

# Lint all targets and features, treating warnings as errors.
lint:
    cargo clippy --all-targets --all-features --locked -- -D warnings

# Verify rustdoc builds cleanly with no broken intra-doc links.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked

# Run the test suite (nextest + doctests; omit `cargo test --doc` if the crate has no `src/lib.rs`).
test:
    cargo nextest run --locked
    cargo test --doc --locked

# Check this branch for public API breaks against main, as CI does (libraries).
# Baseline is the merge base, so commits added to main since branching are not
# reported as removals. Use `just semver major` for a PR titled `feat!:` etc.
semver release_type="minor":
    git fetch origin main
    cargo semver-checks --baseline-rev "$(git merge-base HEAD origin/main)" --release-type {{release_type}}

# Check dependencies against the RustSec advisory database.
audit:
    cargo audit

# Verify the crate still builds on its declared MSRV.
msrv:
    cargo msrv verify

# Check licenses, banned crates, duplicate versions, and dependency sources.
deny:
    cargo deny check

# Scan the filesystem for known vulnerabilities and hardcoded secrets.
trivy:
    trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .

# Audit GitHub Actions workflows for security vulnerabilities.
zizmor:
    zizmor .github/workflows

# Verify the dependency tree against our locked supply-chain trust policy.
vet:
    cargo vet --locked

# Report unsafe-code usage (informational; leading `-` ignores nonzero exit).
geiger:
    -cargo geiger

# Run every check. Fails fast on the first failing recipe.
ci: fmt lint doc test audit msrv deny trivy zizmor vet geiger
```

### Why `just`?

- `just` shows each recipe with its comment.
- `just` operates on Linux, macOS, and Windows.
- Each recipe uses `--locked` where applicable. Thus, local checks and CI use the same dependency versions.
- If a gate fails, `just ci` stops immediately.

Add a `rust-toolchain.toml` file. See [Project Scaffolding](scaffolding.md#toolchain-pinning-rust-toolchaintoml).
At the first Cargo command, `rustup` installs the specified compiler, `rustfmt`, and `clippy`.

## `AGENTS.md` and `CLAUDE.md`

Teams can use different AI assistants, such as Claude Code, Codex, Cursor, and Antigravity.
Keep project instructions in `AGENTS.md`, the vendor-neutral standard.
In `CLAUDE.md`, import that file with `@AGENTS.md`.
Thus, the tools use the same instructions:

```markdown
<!-- AGENTS.md -->
# Project Agent Guidelines

## Checks

Before you report completion, start `just ci`.
This command executes fmt, lint, doc, test, audit, msrv, deny, trivy, zizmor, vet, and geiger.
It stops at the first failed check.
Use `just fmt` to verify the format without file changes.
Use `just fmt-fix` to change the format.

## Invariants

- Do not panic on untrusted input.
  For malformed, truncated, or empty input, return a structured `Result` error or use a safe fallback.
  Do not use `unwrap` or `expect` on external data.
- Use Edition 2024 and MSRV 1.96.
  `Cargo.toml` specifies `rust-version`. CI enforces the rolling N-4 policy.
  Before you use APIs from subsequent Rust releases, submit an explicit MSRV increase PR.
- Keep the dependency tree small.
  For each new dependency, give a reason in the PR.
  Supply a `cargo vet` audit or an exemption with a time limit.

## Code standards

- `[lints.clippy]` enables `all`, `pedantic`, and selected restriction lints. CI uses `-D warnings`.
  If suppression is necessary, use `#[expect(clippy::..., reason = "...")]`.
  Do not use undocumented `#[allow]` attributes.
- Put unit tests in `mod tests` beside the code.
  Put integration tests in `tests/`.
  Include a regression test with each defect correction.

## Repo etiquette

- Make a branch from `main`. Repository rulesets block direct pushes.
- Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) for commit messages and PR titles.
  Permitted types are `feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, and `test:`.
  `release-plz` uses these messages and `cargo-semver-checks` to calculate the next version and changelog.
- Do not manually edit `version` in `Cargo.toml` or `CHANGELOG.md`.
  `release-plz` updates both through automated Release PRs.
```

And in `CLAUDE.md`:

```markdown
@AGENTS.md
```

## The `CONTRIBUTING.md` file

In `CONTRIBUTING.md`, give new contributors this information:

1. Links to issues with `good first issue` labels.
2. Instructions for prebuilt binary installation with `cargo-binstall`.
3. A table of the `just` recipes and their checks.
4. Code standards for lint suppression, tests, panics, and dependencies.
   Specify the `#[expect(..., reason = "...")]` policy.
5. The pull-request and release procedures.
   Include [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), branch rulesets, and automated `release-plz` PRs.
6. A notice that contributions use `MIT OR Apache-2.0`.

### Fast tool installation with `cargo-binstall`

Compilation of eight or more Rust subcommands with `cargo install` can take 15 minutes on a laptop.
Use [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall) to get verified prebuilt binaries:

```bash
cargo install cargo-binstall --locked
cargo binstall -y just cargo-nextest cargo-semver-checks cargo-audit cargo-msrv cargo-deny cargo-vet zizmor cargo-geiger

# Or build from source (always pass --locked):
cargo install --locked just cargo-nextest cargo-semver-checks cargo-audit cargo-msrv cargo-deny cargo-vet zizmor cargo-geiger
# trivy: https://trivy.dev/latest/getting-started/installation/
```

## The `.gitignore` file

Do not ignore `Cargo.lock`. Commit it for applications and usually for libraries.
See [Dependency Management](dependencies.md#lockfile-management).

```gitignore
# Generated by Cargo
debug
target

# rustfmt backups
**/*.rs.bk

# MSVC Windows debug symbols
*.pdb

# Compiler ICE dumps
rustc-ice-*.txt

# Mutation testing & coverage outputs
**/mutants.out*/
lcov.info

# Local agent / editor settings (not committed)
.claude/settings.local.json
```

## Further reading

- [just documentation](https://just.systems/man/en/)
- [AGENTS.md specification](https://agents.md/)
- [Claude Code documentation](https://code.claude.com/docs/en/overview)
- [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
- [Conventional Commits 1.0.0 specification](https://www.conventionalcommits.org/en/v1.0.0/)
- [GitHub: Setting guidelines for repository contributors](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/setting-guidelines-for-repository-contributors)

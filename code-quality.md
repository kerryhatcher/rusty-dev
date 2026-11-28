# Code Quality Gates

Apply the automated quality gates to each Rust change before the change reaches `main`.
Use `just` for local checks. CI uses the same gates with `--locked`.

## Formatting: `rustfmt`

```bash
# Verify (CI — does not modify files)
cargo fmt --check

# Fix (local — reformats in place)
cargo fmt
```

With `edition = "2024"`, `rustfmt` uses the 2024 style edition. This edition changes the sequence and format of some expressions.
If an edition migration must keep the previous format, set `style_edition` in `rustfmt.toml`.

Pin the toolchain in `rust-toolchain.toml`. See [Project Scaffolding](scaffolding.md#toolchain-pinning-rust-toolchaintoml).
The pin keeps local output and CI output the same.
CI starts `cargo fmt --check`. If a file has an incorrect format, the check fails.
Before you push a change, use format-on-save or start `just fmt-fix`.

## Linting: `clippy` and `rustc`

```bash
# Run clippy across all targets (lib, bins, tests, benches, examples) and features
cargo clippy --all-targets --all-features --locked -- -D warnings
```

The `-D warnings` flag changes each warning to a compiler error.
The compiler applies the `[lints]` policy in `Cargo.toml`:

```toml
[lints.rust]
unsafe_code = "forbid"
unused_crate_dependencies = "warn"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
allow_attributes = "warn"
allow_attributes_without_reason = "warn"
dbg_macro = "warn"
todo = "warn"
undocumented_unsafe_blocks = "warn"
```

### What each tier enforces

- **`[lints.rust]`** sets compiler checks, such as `unsafe_code = "forbid"` and `unused_crate_dependencies = "warn"`.
- **`clippy::all` and `clippy::pedantic`** check for defects, performance problems, and Rust style errors.
  Set `priority = -1` to let individual lints at priority `0` override these groups.
- **Selected `restriction` lints** apply specific policies. These include `allow_attributes`, `allow_attributes_without_reason`, `dbg_macro`, `todo`, and `undocumented_unsafe_blocks`.
  These policies do not enable the experimental `nursery` lints. New Rust releases can cause incorrect CI failures with those lints.

### Suppression discipline with `#[expect]`

Do not suppress a lint with an undocumented `#[allow(...)]` attribute.
For Rust 1.81 or later, put `#[expect(..., reason = "...")]` on the applicable expression or item:

```rust
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamp(0.0, 100.0) guarantees the value fits in u8 without truncation or sign loss"
)]
let pct = used.clamp(0.0, 100.0) as u8;
```

The compiler applies two checks:

1. If you do not supply `reason = "..."`, `clippy::allow_attributes_without_reason` fails.
2. If a change removes the cause of the lint, `rustc` reports `unfulfilled_lint_expectations`.
   Thus, the compiler identifies suppression attributes that the code no longer needs.

## Documentation & SemVer gates

### Broken doc-link and rustdoc validation

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
```

This command checks intra-doc links, HTML, Markdown, and warnings about absent crate documentation.
It finds problems before docs.rs builds a release.

### API compatibility: `cargo-semver-checks`

For published libraries, use [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks).
The tool compares the current `rustdoc` JSON with the latest crates.io release.
It finds some API compatibility problems, such as removed public items, stricter trait bounds, and removed `Send` or `Sync` auto-traits.

```bash
# Against the latest crates.io release (the default baseline)
cargo semver-checks

# Against the point where your branch left main, so only your branch's changes
# are judged (as CI does). Comparing with `origin/main` directly would report
# items that main added since you branched as "removed". Use `major` instead of
# `minor` when the PR title is marked breaking (`feat!:`).
git fetch origin main
cargo semver-checks --baseline-rev "$(git merge-base HEAD origin/main)" --release-type minor
```

`cargo-semver-checks` rejects the `--locked` flag.
In CI, the [`semver` job](ci-cd.md#semver--public-api-compatibility-libraries) compares each PR with its base commit.
The job accepts an intentional API break only if the PR title includes `!`.

## The `justfile`

A `justfile` gives developers and CI the same commands. Each recipe has a description:

```makefile
# List available recipes by default.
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

# Run every check. Fails fast on the first failing recipe.
ci: fmt lint doc test audit msrv deny trivy zizmor vet geiger
```

## What the gates protect

| Gate | Command | What it protects |
|------|---------|------------------|
| `just fmt` | `cargo fmt --check` | Consistent 2024-edition formatting |
| `just lint` | `cargo clippy --all-targets --all-features --locked -- -D warnings` | Correctness, style, documented `#[expect]` reasons |
| `just doc` | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked` | Valid API docs and intra-doc links |
| `just test` | `cargo nextest run --locked && cargo test --doc --locked` | Functional correctness and executable doc examples |
| `just audit` | `cargo audit` | Known RustSec advisories in `Cargo.lock` |
| `just msrv` | `cargo msrv verify` | Compatibility with declared `rust-version` |
| `just deny` | `cargo deny check` | Licenses, banned crates, duplicates, sources |
| `just trivy` | `trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .` | Filesystem vulnerabilities and leaked secrets |
| `just zizmor` | `zizmor .github/workflows` | GitHub Actions workflow security flaws |
| `just vet` | `cargo vet --locked` | Supply-chain audit and exemption policy |
| `just geiger` | `-cargo geiger` | Unsafe usage metrics (informational) |

## Installing the tools

For local installation, use [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall).
This tool installs verified prebuilt binaries. You do not have to compile each tool from source.

```bash
# Install cargo-binstall once, then fetch prebuilt CLI binaries rapidly:
cargo install cargo-binstall --locked
cargo binstall -y just cargo-nextest cargo-semver-checks cargo-audit cargo-msrv cargo-deny cargo-vet zizmor cargo-geiger

# Or compile from source (always pass --locked so tools build with tested deps):
cargo install --locked just cargo-nextest cargo-semver-checks cargo-audit cargo-msrv cargo-deny cargo-vet zizmor cargo-geiger
# trivy: https://trivy.dev/latest/getting-started/installation/
```

## Further reading

- [rustfmt documentation](https://github.com/rust-lang/rustfmt)
- [Clippy documentation](https://doc.rust-lang.org/clippy/)
- [Rustc lint expectations (`#[expect]`)](https://doc.rust-lang.org/rustc/lints/levels.html#expecting-a-lint)
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)
- [just documentation](https://just.systems/man/en/)

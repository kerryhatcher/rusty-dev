# Scaffolding, Lints, Local Dev, and MSRV Reference

## `Cargo.toml` Template

```toml
[package]
name = "my-crate"
version = "0.1.0"
edition = "2024"
rust-version = "1.96"
description = "A short, clear description of what this crate does"
license = "MIT OR Apache-2.0"
repository = "https://github.com/you/my-crate"
readme = "README.md"
keywords = ["cli", "tool"]
categories = ["command-line-utilities"]
exclude = ["docs/", "assets/", ".github/", "justfile"]

[lints.rust]
unsafe_code = "forbid"

# Optional, only when rust-version >= "1.100": Cargo's own unused-dependency
# lint. It warns by default; set "deny" to fail CI. Never set the rustc lint
# unused_crate_dependencies (false positives on lib+bin and on dev-dependencies
# used only by tests). It does not check [dev-dependencies]: use
# `cargo machete --with-metadata` for those. In a workspace, put this lint in
# [workspace.lints.cargo] in the root Cargo.toml; a member that inherits its
# lint table cannot also set [lints.cargo].
# [lints.cargo]
# unused_dependencies = "deny"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
allow_attributes = "warn"
allow_attributes_without_reason = "warn"
dbg_macro = "warn"
todo = "warn"
undocumented_unsafe_blocks = "warn"
```

- In a virtual workspace, set `resolver = "3"` in `[workspace]`, define `[workspace.package]` (`edition`, `rust-version`, `license`, `repository`) and `[workspace.lints]`, and inherit them in members with `workspace = true`.
- Do not enable `clippy::nursery` as a mandatory CI gate (experimental lints can break on Rust upgrades).
- Inspect what `cargo publish` will package with `cargo package --list`.

### Lint Exceptions

```rust
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamp(0.0, 100.0) guarantees the value fits in u8 without truncation or sign loss"
)]
let pct = used.clamp(0.0, 100.0) as u8;
```

## Shared API review

Use upstream Rust formatting with the project's pinned formatter. For public
APIs, use an enum for ambiguous boolean options and a structured error for
failure that callers can recover from. Document panic conditions and common
usage. Before exposing a dependency type, check its impact on supported
versions and downstream compatibility. Follow host-project conventions when
working in an SDK, Chromium, or the Linux kernel.

[Rust Style Guide](https://doc.rust-lang.org/style-guide/) ·
[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) ·
[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)

## `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
```

## `.cargo/config.toml`

```toml
[registry]
global-min-publish-age = "7 days"
```

Emergency override for a vetted security patch newer than the minimum age:

```bash
CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p '<crate>' --precise '<version>'
```

## `justfile`

```makefile
# Show recipes by default.
default:
    @just --list

# Check formatting without modifying files.
fmt:
    cargo fmt --check

# Format files.
fmt-fix:
    cargo fmt

# Lint all targets and features; warnings fail the build.
lint:
    cargo clippy --all-targets --all-features --locked -- -D warnings

# Build API docs and fail on broken intra-doc links or warnings.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked

# Run tests with both default features and --all-features (omit cargo test --doc if the package has no library target).
test:
    cargo nextest run --locked
    cargo nextest run --all-features --locked
    cargo test --doc --locked
    cargo test --doc --all-features --locked

# Check public API SemVer compatibility against merge-base with main (libraries).
# Pass release_type=major if the PR title uses the ! marker.
semver release_type="minor":
    git fetch origin main
    cargo semver-checks --baseline-rev "$(git merge-base HEAD origin/main)" --release-type {{release_type}}

# Check Cargo.lock against RustSec advisories.
audit:
    cargo audit

# Verify MSRV in Cargo.toml.
msrv:
    cargo msrv verify

# Check licenses, bans, duplicate versions, and sources.
deny:
    cargo deny check

# Scan repository for vulnerabilities and leaked secrets.
trivy:
    trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .

# Static analysis for GitHub Actions workflows.
zizmor:
    zizmor .github/workflows

# Verify supply-chain audit records.
vet:
    cargo vet --locked

# Informational unsafe usage metrics (leading hyphen ignores non-zero exit).
geiger:
    -cargo geiger

# Run full check suite; stops on first failure. `msrv` runs `cargo msrv verify`, which
# installs old toolchains and is slow on the first run; CI has its own msrv job, so drop
# `msrv` from this list if you want a fast local run.
ci: fmt lint doc test audit msrv deny trivy zizmor vet geiger
```

Verified core only (see `formal-verification.md`). `ci` does not run these. Add them
to the `justfile` and run `drift` and `prove` after `ci`:

```just
# Extract the verified crate to Lean (the crate name `gate` is an example).
# Use -p to select the verified crate in a workspace.
extract:
    charon cargo --preset=aeneas --dest-file=target/gate.llbc -- -p gate
    rm -rf target/lean-fresh
    aeneas -backend lean target/gate.llbc -dest target/lean-fresh -subdir /Gate/Code -split-files -namespace Gate
    # Remove old generated files, but keep the handwritten model files.
    find proofs/Gate/Code -type f ! -name FunsExternal.lean ! -name TypesExternal.lean -delete
    cp -r target/lean-fresh/Gate/Code/. proofs/Gate/Code/

# Extract again into a fresh directory and compare it with the committed files.
drift:
    rm -rf target/lean-fresh
    charon cargo --preset=aeneas --dest-file=target/gate.llbc -- -p gate
    aeneas -backend lean target/gate.llbc -dest target/lean-fresh -subdir /Gate/Code -split-files -namespace Gate
    diff -r -x FunsExternal.lean -x TypesExternal.lean target/lean-fresh/Gate/Code proofs/Gate/Code

# Build the proofs; a warning or a sorry fails the build.
prove:
    cd proofs && lake build --wfail
```

## `AGENTS.md` and `CLAUDE.md`

Put coding-agent instructions in `AGENTS.md` (and `@AGENTS.md` in `CLAUDE.md` if using Claude Code):

- Run `just ci` before reporting a task complete.
- Never `unwrap` or `expect` on external/untrusted input.
- Respect Edition 2024 and the declared MSRV; bump MSRV in its own PR.
- Use `#[expect(..., reason = "...")]` for lint exceptions; never bare `#[allow]`.
  This includes `#[expect(unsafe_code, reason = "...")]` for a reviewed `unsafe`
  module under `unsafe_code = "deny"`; a bare `#[allow(unsafe_code)]` fails
  `clippy::allow_attributes` under `-D warnings`, and `#[expect]` cannot
  override `unsafe_code = "forbid"` (error E0453).
- Write a failing regression test before fixing a bug; include both in the same PR.
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, `test:`, and `!` for breaking changes).
- Never manually edit `version` in `Cargo.toml` or `CHANGELOG.md` when using `release-plz`.

## `.gitignore`

```gitignore
debug
target
**/*.rs.bk
*.pdb
rustc-ice-*.txt
**/mutants.out*/
lcov.info
.claude/settings.local.json
```

Commit `Cargo.lock` for applications and usually for libraries too (add a scheduled non-blocking CI job on `stable` running `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow cargo update && cargo test` for libraries).

## MSRV Bump Procedure

1. Confirm the new MSRV aligns with the documented policy (e.g., N-4 in a minor release).
2. Update `rust-version` in `Cargo.toml`.
3. Update the CI `msrv` job name, `env.RUSTUP_TOOLCHAIN`, and toolchain action `with.toolchain`.
4. Update `AGENTS.md`.
5. Run `cargo update` if the old MSRV pinned older dependencies.
6. Commit all changes (including `Cargo.lock`) together (e.g., `chore: bump MSRV to 1.96`).

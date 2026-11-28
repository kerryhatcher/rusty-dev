# Project Scaffolding

The `Cargo.toml` file identifies a Rust project.
Set its metadata, edition, lints, and constraints at the start of the project.

## The `Cargo.toml` skeleton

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
keywords = ["cli", "tool", "productivity"]
categories = ["command-line-utilities"]
exclude = ["docs/", "assets/", ".github/", "justfile"]
```

### Key fields

| Field | Purpose |
|-------|---------|
| `edition` | Use `"2024"` (stabilized in Rust 1.85). Enables Cargo Resolver v3 (MSRV-aware dependency resolution), `rustfmt` 2024 style defaults, `unsafe_op_in_unsafe_fn` warnings, `unsafe extern` blocks, and `#[unsafe(...)]` attributes. |
| `rust-version` | The **minimum supported Rust version** (MSRV). Declare a deliberate rolling floor (for example, N-4 / ~6 months behind current stable `1.100`, such as `"1.96"`) so Cargo's resolver and CI enforce it. See [MSRV Management](msrv.md). |
| `license` | Use `"MIT OR Apache-2.0"` — the standard dual-license in the Rust ecosystem. Required (along with `description`) for `cargo publish`. See [licensing](#licensing). |
| `repository` | Link to the source. `cargo publish` warns if none of `repository`, `homepage`, or `documentation` is set, and crates.io provenance links expect it. |
| `keywords` / `categories` | Help people discover the crate on crates.io (up to 5 each). Keep them accurate. |
| `exclude` | Repo-only files to omit from the published `.crate` tarball. Inspect the final file list with `cargo package --list`. |

## Toolchain pinning (`rust-toolchain.toml`)

The `rust-version` field specifies the earliest supported compiler.
A toolchain pin in `rust-toolchain.toml` makes developers and CI use the same `rustc`, `rustfmt`, and `clippy` releases:

```toml
# rust-toolchain.toml
[toolchain]
channel = "1.100.0"
components = ["rustfmt", "clippy"]
```

When Rust publishes a new release, review and update `channel`.
Dependabot does not update `rust-toolchain.toml`. Renovate can update it.
In the CI MSRV job, set `RUSTUP_TOOLCHAIN` explicitly.
This prevents `rust-toolchain.toml` from overriding the MSRV compiler.
See [MSRV Management](msrv.md#enforcing-msrv-in-ci).

To follow the latest stable release automatically, remove the file or set `channel = "stable"`.

## Lints

Set the `rustc` and `clippy` lints in `Cargo.toml`:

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

In a multi-crate workspace, define `[workspace.lints.rust]` and `[workspace.lints.clippy]` in the root `Cargo.toml`.
In each member crate, inherit these lints:

```toml
[lints]
workspace = true
```

### Why this exact lint setup?

- Set `priority = -1` on the `all` and `pedantic` groups.
  Cargo requires a lower priority for groups than for individual lints, which have priority `0` by default.
  Thus, individual settings can override group settings without conflicts.
- Do not use `nursery` in mandatory CI gates.
  These experimental lints can cause incorrect failures or behavior changes with the six-week Rust release cycle.
  Use `all`, `pedantic`, and selected `restriction` lints such as `dbg_macro`, `todo`, and `undocumented_unsafe_blocks`.
- Set `unused_crate_dependencies = "warn"` to identify declared dependencies that the code does not import.
  Cargo 1.100 also supplies unused-dependency diagnostics.

In CI, start Clippy with `-D warnings`. Each warning then causes a build failure:

```bash
cargo clippy --all-targets --all-features --locked -- -D warnings
```

### Suppressing lints with `#[expect(..., reason = "...")]`

If a lint is incorrect for an item, use the `#[expect]` attribute with a `reason` string.
Rust 1.81 introduced this attribute.
The `clippy::allow_attributes` and `clippy::allow_attributes_without_reason` lints enforce this policy:

```rust
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamp(0.0, 100.0) guarantees the value fits in u8 with no truncation or sign loss"
)]
let pct = used.clamp(0.0, 100.0) as u8;
```

If the code no longer causes the expected lint, `#[expect(...)]` causes an `unfulfilled_lint_expectations` compiler warning.
Thus, maintainers can remove unnecessary suppressions. An `#[allow(...)]` attribute does not supply this check.

## Forbidding unsafe code

Set `unsafe_code = "forbid"` in `[lints.rust]`, or use `#![forbid(unsafe_code)]` at the crate root.
The compiler then refuses `unsafe` blocks, also for blocks from macro expansions.

If FFI or low-level primitives need `unsafe`, change the applicable policy to `"warn"` or `"allow"`.
Keep the Edition 2024 `unsafe_op_in_unsafe_fn` warning active.
Set `clippy::undocumented_unsafe_blocks = "deny"`.
Each `unsafe` block then needs a `// SAFETY:` comment that explains its invariant.

## Dependency declarations

Use the Edition 2024 MSRV-aware resolver for dependency declarations:

```toml
[dependencies]
# Standard semver range — accepts 1.x updates while excluding 2.0.
# With Edition 2024 (Resolver v3), `cargo update` automatically prefers
# versions compatible with your `package.rust-version`.
serde = { version = "1", features = ["derive"] }

# Disable default features when you only need a subset.
toml = { version = "0.8", default-features = false, features = ["parse"] }

# Opt out of C dependencies when possible. rust_backend routes through
# pure-Rust miniz_oxide instead of libz-sys, keeping a C toolchain out
# of the build and unsafe FFI out of the tree.
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
```

### Rules of thumb

1. Use standard semver ranges such as `"1"` and `"0.8"`.
2. Avoid `<x.y` upper bounds in libraries unless a known defect requires one.
   Upper bounds can prevent version unification and security patches for downstream users.
   Resolver v3 gives preference to dependencies compatible with `rust-version`.
   See [resolver limits](msrv.md#resolver-limits-why-the-ci-gate-is-still-required).
3. If you need only some features, disable default features.
   Each enabled feature increases the dependency graph and audit scope.
4. Prefer pure-Rust backends such as `rustls`, `miniz_oxide`, and `gix` to C wrappers.
   Examples of C wrappers are `openssl-sys`, `libz-sys`, and `libgit2-sys`.
   Pure-Rust backends simplify cross-compilation and remove C memory-safety risks.

## Licensing

The Rust ecosystem standard is **dual-licensed under MIT OR Apache-2.0**:

- Users can choose which license to follow.
- Apache-2.0's patent grant protects contributors and users.
- MIT remains compatible with GPLv2-only consumers.

Include both `LICENSE-MIT` and `LICENSE-APACHE` files in the repository root,
and state in `CONTRIBUTING.md` that contributions are dual-licensed under the
same terms.

## Dev-dependencies

Keep `[dev-dependencies]` minimal:

```toml
[dev-dependencies]
tempfile = "3"    # temporary directories for integration tests
proptest = "1"    # property-based testing
```

Release binaries do not link dev-dependencies. In `cargo-vet`, this corresponds to `safe-to-deploy`.
However, their build scripts, procedural macros, and test helpers execute arbitrary code on developer computers and CI runners.
This corresponds to `safe-to-run`.
Review dev-dependencies with `cargo-vet`.
Scan them with `cargo-deny` and `cargo-audit`.

## Binary and library targets

Cargo finds `src/lib.rs` and `src/main.rs` automatically and uses the package name for these targets.
Most crates do not need explicit target tables.
If you change a binary name or use a custom path, add `[[bin]]`:

```toml
[[bin]]
name = "my-tool"
path = "src/main.rs"
```

If the project is primarily a CLI binary, put its core logic in `src/lib.rs`.
Keep `src/main.rs` as a small entry point.
This structure permits `cargo test --doc` and simplifies unit, property, fuzz, and integration tests.

## Further reading

- [The Cargo Book: Manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html)
- [The Cargo Book: Configuring Lints](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)
- [Rust Edition Guide (2024 Edition)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
- [Rust API Guidelines: Crate metadata](https://rust-lang.github.io/api-guidelines/necessities.html#crate-metadata)

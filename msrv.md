# MSRV Management

The **Minimum Supported Rust Version** (MSRV) is the earliest toolchain that can compile your crate and pass its tests.
Document an MSRV policy.
Use the MSRV-aware resolver in Edition 2024.
In CI, do the tests with the specified toolchain.

## Choosing a rolling MSRV policy

Rust publishes a stable release every six weeks. Rust does not supply LTS branches or security fixes for previous stable releases.
When Rust publishes `1.100.0`, upstream support for `1.99.x` stops.

A fixed MSRV can leave users with compilers that have no security patches.
It also prevents use of new language and standard-library functions.
Select an MSRV policy.
Write the policy in `README.md`.

| Project type | Recommended MSRV policy | Example (when stable is `1.100`) |
|--------------|-------------------------|----------------------------------|
| **Applications / CLIs** | Latest stable or **N-2** (~3 months) | `"1.98"` – `"1.100"` |
| **General libraries** | **N-4 rolling window** (~6 months) | `"1.96"` |
| **Foundational / distro-packaged libraries** | Edition floor (`"1.85"` for Edition 2024) or target Linux distribution toolchain | `"1.85"` – `"1.92"` |

Declare your chosen floor in `Cargo.toml`:

```toml
[package]
edition = "2024"
rust-version = "1.96"
```

In workspaces, set `rust-version = "1.96"` in `[workspace.package]` and inherit
it with `rust-version.workspace = true` in every crate.

## How Cargo Resolver v3 prevents MSRV drift

In Edition 2024, Cargo uses an MSRV-aware dependency resolver by default.
Rust 1.84 or later also enables this behavior with `resolver = "3"`.
The default policy is `incompatible-rust-versions = "fallback"`.

- When you start `cargo add` or `cargo update`, Cargo examines the `package.rust-version` metadata of each candidate dependency.
- If your crate specifies Rust `1.96`, Cargo tries to select dependencies that support `1.96`.
  For example, it avoids a dependency version that needs Rust `1.99` if a compatible version is available.
- Thus, an MSRV policy usually does not need `<x.y` upper bounds in `Cargo.toml`.

To examine newer dependencies before an MSRV increase, use `cargo update --ignore-rust-version`.
Alternatively, examine crate metadata with `cargo info <crate>`.

### Resolver limits (why the CI gate is still required)

The `fallback` policy gives preference to compatible versions. It does not exclude all incompatible versions.

1. If no version in the specified semver range supports your MSRV, Cargo selects a newer version.
2. Workspace version and feature unification can select a shared version with a higher MSRV.
3. If a dependency omits `package.rust-version`, the resolver cannot check its MSRV.

If such a dependency increases its MSRV, set an upper bound.
Add a comment that gives the condition for removal of the bound.

## Verifying the MSRV locally

Use [`cargo-msrv`](https://github.com/foresterre/cargo-msrv) to verify local compilation with the toolchain in `rust-version`.
Alternatively, use `cargo hack check --rust-version` from [`cargo-hack`](https://github.com/taiki-e/cargo-hack).

```bash
cargo msrv verify
# Need to discover an unknown MSRV by bisecting toolchains? Run:
# cargo msrv find
```

### In the `justfile`

```makefile
# Verify the crate still builds on its declared MSRV (Cargo.toml's rust-version).
msrv:
    cargo msrv verify
```

## Enforcing MSRV in CI

CI executes the full test suite with the pinned MSRV toolchain and `--locked`.
A `cargo check` command alone is not sufficient:

```yaml
jobs:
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
```

### Why run the full test suite instead of `cargo check`?

- Standard-library behavior, `const` evaluation, and transitive crates can cause failures with an earlier compiler.
  These failures can occur during the link step or the tests.
- For published libraries, also examine direct lower bounds with `cargo +nightly update -Z direct-minimal-versions`.
  Make sure that the specified minimum dependency versions are sufficient.

## How to bump the MSRV

1. Make sure that the proposed MSRV agrees with the documented policy.
   For example, the policy can permit an increase to `N-4` in a minor release, but not a patch release.
2. Update `rust-version` in `Cargo.toml`.
3. Update the name and toolchain of the CI `msrv` job.
4. Update `AGENTS.md`.
5. Commit these changes together.
   Use `chore: bump MSRV to 1.96` or a `feat:` message, as your semver policy requires.
   The change must be clear in `CHANGELOG.md`.
6. If Resolver v3 previously excluded newer dependency versions, start `cargo update`.

## Further reading

- [The Cargo Book: MSRV-aware Resolver (`rust-version`)](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version)
- [The Cargo Book: `cargo info`](https://doc.rust-lang.org/cargo/commands/cargo-info.html)
- [cargo-msrv documentation](https://github.com/foresterre/cargo-msrv)
- [Rust Release Channel & Platform Support](https://doc.rust-lang.org/rustc/platform-support.html)

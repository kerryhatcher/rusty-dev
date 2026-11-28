# Dependency Management

Dependencies introduce external risks to a Rust project.
Use automated update groups, release-age cooldowns, MSRV-aware resolution, and small feature sets.
These controls keep the dependency tree small and easier to audit.

## Dependabot with grouping and cooldowns

[Dependabot](https://docs.github.com/en/code-security/dependabot) opens PRs for dependency updates that meet the configured policy:

```yaml
# .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    commit-message:
      prefix: "chore" # "chore(deps): bump …"; no release with `release_commits`
      include: "scope"
    cooldown:
      default-days: 7
      semver-major-days: 14
      semver-minor-days: 7
      semver-patch-days: 3
    groups:
      cargo-minor-and-patch:
        update-types:
          - "minor"
          - "patch"

  - package-ecosystem: "github-actions"
    directory: "/"
    schedule:
      interval: "weekly"
    commit-message:
      prefix: "ci" # PR title "ci(deps): bump …"
      include: "scope"
    cooldown:
      default-days: 7
    groups:
      actions:
        patterns:
          - "*"
```

### Why `groups:` and `cooldown:` both matter

- Set `groups:` to combine minor and patch updates into one weekly PR.
  Without `groups:`, `interval: "weekly"` opens a separate PR for each outdated crate.
  Keep major semver updates in separate PRs for individual review.
- Set `cooldown:` to delay new releases by three to seven days.
  Attackers can publish malicious releases that bots install before the community detects them.
  The delay gives the community time to identify and remove those releases.
  Security advisory updates bypass the cooldown automatically.

### What Dependabot covers (and does not)

- Routine updates cover dependencies in `Cargo.toml` and `Cargo.lock` and SHA-pinned GitHub Actions.
  Dependabot updates both the action commit SHA and its version comment.
- Security updates open immediate PRs for vulnerable dependencies, with no cooldown.
  These updates also cover transitive crates that appear only in the lockfile.
- Dependabot does not update `rust-toolchain.toml`.
  Update it manually, or use [Renovate](https://docs.renovatebot.com/) for automated toolchain PRs.

## Native Cargo publish-age cooldown (Rust 1.100+)

Dependabot cooldowns do not control manual `cargo update` commands or newly resolved transitive dependencies.
These operations can select a release published minutes before the command.
In Cargo 1.100, set the minimum publish age in `.cargo/config.toml`:

```toml
# .cargo/config.toml
[registry]
global-min-publish-age = "7 days"
```

If an emergency patch falls within the cooldown, verify the advisory first.
Then, update the affected package explicitly.

## Version specification strategies

### Prefer standard semver ranges (avoid `<x.y` upper bounds)

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", features = ["preserve_order"] }
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
```

Standard Cargo semver ranges, such as `"1"` and `"0.8"`, accept compatible minor and patch updates.
They exclude the next incompatible major version.

Avoid restrictive minor upper bounds such as `">=1.1, <1.2"` in published libraries.

- Edition 2024 uses Resolver v3, which examines `package.rust-version` in the dependency graph.
  During `cargo update`, it gives preference to MSRV-compatible versions.
- An upper bound such as `<1.2` can prevent downstream version unification and `1.2.x` security fixes.
  Add such a bound only for a known defect or absent upstream `rust-version` metadata.
  Write the reason beside the bound.
- Set accurate lower bounds in libraries.
  If the code needs an API from `serde 1.0.200`, specify `"1.0.200"`.
  Verify direct lower bounds with `cargo +nightly update -Z direct-minimal-versions`.
  Then, do a check build.

## Dependency hygiene


### Keep the tree small and prune unused crates

Each dependency can increase CVE exposure, compile time, maintainer trust requirements, and the number of `unsafe` blocks.

1. If a helper needs only 30–50 lines of safe standard-library Rust, write it in the project.
   Avoid a small external crate and its transitive dependencies where possible.
2. Examine transitive dependencies with `cargo tree`.
3. Examine duplicate versions with `cargo tree -d`.
4. Set `unused_crate_dependencies = "warn"` in `[lints.rust]`.
   Cargo 1.100 supplies unused-dependency diagnostics.
   For complex multi-target workspaces, also use `cargo-machete`.

### Disable default features and prefer pure-Rust backends

```toml
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }
```

If you disable default features, Cargo removes unnecessary optional dependencies.
Pure-Rust backends simplify cross-compilation and remove C toolchains and some unsafe FFI.
Examples include `miniz_oxide` instead of `libz-sys`, and `rustls` instead of `openssl-sys`.

### Justify every addition

For each new dependency, write the reason in the commit message or PR description.
Explain why existing dependencies or `std` are not sufficient.
Specify the license, maintenance status, and `cargo vet` status.

## Lockfile management

### Commit `Cargo.lock` for applications—and usually libraries too

- For applications, CLIs, and services, commit `Cargo.lock`.
  Use `--locked` in CI and release builds for repeatable dependency selection.
- Since Rust 1.75, `cargo new --lib` does not put `Cargo.lock` in `.gitignore` by default.
  A committed library lockfile gives contributors repeatable CI, MSRV checks, and useful `git bisect` results.
  Downstream crates.io users are not affected.
  Cargo ignores dependency lockfiles and resolves dependencies from `Cargo.toml`.
- If a library commits its lockfile, add a scheduled CI job on `stable` that does not block PRs.
  Start `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow cargo update`.
  Then, start `cargo test`.
  This identifies compatibility problems from new upstream releases, also for versions above the project MSRV.

### `cargo update` discipline

- Start `cargo update` explicitly, or review grouped Dependabot PRs.
- Examine added and updated transitive crates with `cargo vet diff` or `git diff Cargo.lock`.
- After each lockfile change, start `just ci`.

## Further reading

- [Dependabot options reference (`groups` and `cooldown`)](https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference)
- [The Cargo Book: Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- [The Cargo Book: Resolver MSRV-aware version selection](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version)
- [Rust Blog: Committing Lockfiles](https://blog.rust-lang.org/2023/08/29/committing-lockfiles/)

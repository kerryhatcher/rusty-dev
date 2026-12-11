# Dependency Management

Each dependency can add a security risk. Use Dependabot to group updates and
set a minimum publication age. Use Cargo to select versions that support the
minimum supported Rust version (MSRV). Enable only the necessary features.

## Dependabot groups and minimum publication age

[Dependabot](https://docs.github.com/en/code-security/dependabot) opens pull
requests for updates that meet the dependency policy.

```yaml
# .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    commit-message:
      prefix: "chore" # release_commits excludes titles such as "chore(deps): bump …".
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

  - package-ecosystem: "rust-toolchain"
    directory: "/"
    schedule:
      interval: "weekly"
    commit-message:
      prefix: "chore" # PR title "chore(deps): bump …"
      include: "scope"
    cooldown:
      default-days: 7
```

### Purposes of `groups:` and `cooldown:`

- With only `interval: "weekly"`, Dependabot opens a different pull request for
  each outdated crate. Use `groups:` to put minor and patch updates in one
  weekly pull request. Review major updates in different pull requests.
- Use `cooldown:` to give reviewers time to find malicious releases before
  Dependabot selects them. An interval of three to seven days is an example.
  `cooldown:` applies to version updates only. It never delays a security
  update. If you omit the `cooldown:` block, Dependabot applies a default
  cooldown of three days to version updates.

### Updates that Dependabot can make

- Dependabot updates dependencies in `Cargo.toml` and `Cargo.lock`.
  For GitHub Actions, it updates the commit SHA and the version comment.
- Dependabot opens security update pull requests immediately. This also
  applies to transitive dependencies that appear only in `Cargo.lock`.
- Dependabot updates `channel` in `rust-toolchain.toml` and in a
  `rust-toolchain` file when you add `package-ecosystem: "rust-toolchain"`.
  GitHub added this ecosystem in August 2025
  ([changelog](https://github.blog/changelog/2025-08-19-dependabot-now-supports-rust-toolchain-updates/)).
  It makes version updates only, not security updates.
- Dependabot does not update the pins of a verified core: the Aeneas tag and
  its SHA-256 in `versions.env`, the Aeneas commit in `lakefile.lean`,
  `lean-toolchain`, and `lake-manifest.json`. It has no Lean ecosystem, and the
  Charon nightly must match the Aeneas archive. Upgrade them by hand, for
  example once each month, in one pull request. Refer to
  [Formal verification](formal-verification.md#pins-and-upgrades).
- Keep the MSRV in `rust-version` and in the `RUSTUP_TOOLCHAIN` value of the
  MSRV job. The toolchain ecosystem changes only `channel`, so a toolchain
  update does not move the MSRV.

## Cargo minimum publication age (Rust 1.100 or later)

Dependabot's minimum publication age applies to Dependabot only. A manual
`cargo update` or a new transitive dependency can select a recent release.
Set the same minimum age in `.cargo/config.toml`. Cargo 1.100 added this option.

```toml
# .cargo/config.toml
[registry]
global-min-publish-age = "7 days"
```

`cargo install` ignores the minimum age. Pin the version of each tool that you
install, for example `cargo install --locked tool@x.y.z`. `--locked` uses the
`Cargo.lock` in the published package when the package has one. If the
package has no lockfile, `--locked` only prints a warning and Cargo resolves
the dependencies normally. Pinning `tool@x.y.z` fixes only the tool, not its
dependencies, so they can be newer than the age. Check that the package
contains a lockfile, check the dependency ages, or install from a lockfile
that you control.

Versions that are already in `Cargo.lock` are kept, so the minimum age filters
only new selections. A plain `cargo update` can still downgrade or fail on a
locked version that is younger than the minimum age
([cargo#17642](https://github.com/rust-lang/cargo/issues/17642)).

To use a different age for one registry, set
`registries.<name>.min-publish-age`. The environment variable
`CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE` sets the global age.

If a necessary security patch is newer than the minimum age, examine the advisory.
Then use this command to select the patch.

```bash
CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p '<crate>' --precise '<version>'
```

Replace `<crate>` and `<version>` with the crate name and patch version.
The override applies to all versions that Cargo selects for this command.
Examine new transitive versions in the `Cargo.lock` diff.

## Version requirements

### Standard Semantic Versioning ranges

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", features = ["preserve_order"] }
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
```

Standard Cargo ranges such as `"1"` and `"0.8"` permit compatible updates.
They exclude the next incompatible version.

- Use standard ranges in published libraries. Cargo Resolver v3 gives priority
  to dependencies that support `package.rust-version`.
- Use a minor-version upper limit such as `<1.2` only for a known defect or missing MSRV metadata.
  Record why the limit is necessary. An upper limit can prevent a user from
  using one dependency version or getting a security fix.
- Set the lowest version that has the APIs your library uses. For example,
  if an API first appears in Serde 1.0.200, set `"1.0.200"`.
- To check the lower limits for direct dependencies, use
  `cargo +nightly update -Z direct-minimal-versions`. Then build the library.

## Dependency maintenance

### Unused dependencies

Each dependency adds code to compile and review. It can also add
vulnerabilities or `unsafe` code.

1. If 30 to 50 lines of standard library code are sufficient, write the function in the crate.
2. Examine the dependency tree with `cargo tree`.
3. Examine duplicate versions with `cargo tree -d`.
4. Use the Cargo lint `cargo::unused_dependencies`. Cargo 1.100 adds this lint
   and sets it to `"warn"`. It examines the dependency tables that the built
   targets use.
5. Use [`cargo-machete`](https://github.com/bnjbvr/cargo-machete) for
   `[dev-dependencies]`. The Cargo lint does not examine that table.

Do not set `unused_crate_dependencies` in `[lints.rust]`. `rustc` sets this
lint to allow by default because it gives false positives. The lint examines
one crate, but Cargo declares the dependencies for the whole package. A
library target reports a binary-only dependency as unused, and a dependency
that only `tests/cli.rs` uses is reported as unused in every other target.
With `-D warnings`, the check then fails.

```toml
[lints.cargo]
unused_dependencies = "deny"
```

`-D warnings` does not change the level of a Cargo lint. To make CI fail on an
unused dependency, set `"deny"` in `[lints.cargo]`. Add that table only if
`rust-version` is `"1.100"` or later. Cargo before 1.100 reports the table as
an unused manifest key and ignores it. In a workspace, set it in
`[workspace.lints.cargo]` in the root `Cargo.toml` and inherit it with
`[lints] workspace = true`. Refer to
[Unused dependencies](scaffolding.md#unused-dependencies).

`cargo machete --with-metadata` examines `[dependencies]`, `[build-dependencies]`,
and `[dev-dependencies]`. Without `--with-metadata`, `cargo-machete` examines
only `[dependencies]`, so it does not report an unused `[build-dependencies]`
entry. The `--with-metadata` flag can change `Cargo.lock`.

### Default features and pure-Rust backends

```toml
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
reqwest = { version = "0.13", default-features = false, features = ["rustls", "json"] }
```

If only some features are necessary, disable the default features.
When possible, use a pure-Rust backend such as `miniz_oxide`.
You can then build without a C toolchain. It can also decrease the amount
of `unsafe` code at the foreign function interface (FFI).

Reqwest 0.13 renamed the `rustls-tls` feature to `rustls`, and rustls is now
the default TLS backend. The `rustls` feature uses the `aws-lc-rs`
cryptographic provider, which needs a C or C++ compiler for native builds. To
use a different provider, select `rustls-no-provider` and add the provider.

### New dependencies

If you add a dependency, show why it is necessary in the commit message or pull request.
Give the license, maintenance status, and `cargo vet` audit or exemption status.

## Lockfile management

### When to commit `Cargo.lock`

- For an application, command-line tool, or service, commit `Cargo.lock`.
  Use `--locked` in CI and release builds.
- For a library, usually commit `Cargo.lock`. This gives CI and MSRV checks a
  fixed set of dependency versions. It also supports `git bisect`. Cargo
  `new --lib` no longer adds the lockfile to `.gitignore` as of Rust 1.74
  ([cargo#12382](https://github.com/rust-lang/cargo/pull/12382)).
- Cargo uses the dependencies' `Cargo.toml` files to select versions for users
  of a published library. It ignores the dependencies' lockfiles.
- If you commit a library lockfile, add a scheduled, non-blocking CI job on `stable`.
  Use `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow cargo update` in that job.
  Then start the tests with `cargo test`. The job can identify compatibility
  problems with new dependencies, including versions above the library's MSRV.

### Updates to `Cargo.lock`

1. Use `cargo update` when you plan an update, or review a grouped Dependabot pull request.
2. Examine the changes in `Cargo.lock` with `cargo vet diff` or `git diff Cargo.lock`.
3. Start the checks with `just ci` after each lockfile change.

## Further reading

- [Dependabot options reference (`groups` and `cooldown`)](https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference)
- [The Cargo Book: Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- [The Cargo Book: Resolver MSRV-aware version selection](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version)
- [Rust Blog: Committing Lockfiles](https://blog.rust-lang.org/2023/08/29/committing-lockfiles/)

# Supply Chain Security

Rust crates increase development speed, but they also introduce supply-chain risks.
Direct and transitive crates can contain vulnerabilities, malicious build scripts, or dependencies without maintenance.
They can also introduce copyleft license requirements.
Use `cargo-deny`, `cargo-vet`, `cargo-audit`, and release-age cooldowns to control these risks.

Keep `deny.toml`, `supply-chain/`, and `Cargo.lock` in version control.
In CI and release builds, use `--locked`.
Thus, the build uses the reviewed dependency graph.

## `cargo-deny`: advisories, licenses, bans, and sources

[`cargo-deny`](https://embarkstudios.github.io/cargo-deny/) applies dependency, license, and source policies from `deny.toml`.
This example uses `cargo-deny` 0.20 or subsequent versions:

```toml
# deny.toml

[graph]
targets = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
]
all-features = true

[output]
feature-depth = 1

# `cargo deny check advisories` — vulnerabilities, unsoundness, and unmaintained crates.
[advisories]
unmaintained = "workspace"
unsound = "all"
yanked = "deny"
# Require advisory exceptions to expire so temporary waivers never become permanent.
ignore-expiry = "90d"
ignore = [
    # { id = "RUSTSEC-YYYY-NNNN", reason = "Not reachable; upstream fix tracked in #123", expiry = "60d" }
]

# `cargo deny check licenses` — SPDX license allowlist.
[licenses]
confidence-threshold = 0.93
allow = [
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "Unicode-3.0",
    "BSD-3-Clause",
]

[licenses.private]
ignore = false

# `cargo deny check bans` — duplicate versions, wildcards, C-wrapper bans, std overlaps.
[bans]
multiple-versions = "warn"
wildcards = "deny"
allow-wildcard-paths = true # Permit path-only intra-workspace private deps
highlight = "all"
deny = [
    { crate = "openssl-sys", use-instead = "rustls" },
]

# Flag crates superseded by modern Rust `std`/`core` (e.g., lazy_static, once_cell).
[bans.std-replacements]
scope = "workspace"

# `cargo deny check sources` — restrict packages exclusively to crates.io.
[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]

[sources.allow-org]
github = []
gitlab = []
bitbucket = []
```

### What each section protects

| Section | Command | What it catches |
|---------|---------|-----------------|
| `[advisories]` | `cargo deny check advisories` | RustSec CVEs, unsound crates, yanked versions, unmaintained dependencies, and expired waivers |
| `[licenses]` | `cargo deny check licenses` | Unapproved or copyleft SPDX licenses across all target platforms |
| `[bans]` | `cargo deny check bans` | Wildcard dependencies, duplicate versions, banned C wrappers (`openssl-sys`), and crates absorbed into `std` |
| `[sources]` | `cargo deny check sources` | Unvetted git repositories or alternate registries |

## `cargo-vet`: cryptographic human audit policy

[`cargo-vet`](https://mozilla.github.io/cargo-vet/) verifies the review status of third-party crates in `Cargo.lock`.
Each crate must have a team audit, an imported audit from a trusted organization, or an explicit version-pinned exemption:

```toml
# supply-chain/config.toml

[cargo-vet]
version = "0.10"

# Import public human-reviewed audit sets from Google, Mozilla, ISRG, and Bytecode Alliance.
[imports.google]
url = "https://raw.githubusercontent.com/google/rust-crate-audits/main/audits.toml"

[imports.mozilla]
url = "https://raw.githubusercontent.com/mozilla/supply-chain/main/audits.toml"

[imports.isrg]
url = "https://raw.githubusercontent.com/divviup/libprio-rs/main/supply-chain/audits.toml"

[imports.bytecode-alliance]
url = "https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/supply-chain/audits.toml"

[policy.my-crate]
audit-as-crates-io = false

# Explicit, version-pinned exemptions where no external audit exists yet.
[[exemptions.my-small-dep]]
version = "0.4.2"
criteria = "safe-to-deploy"
notes = "Reviewed by @owner on 2026-11-01; revisit by 2027-02-01 (#42)"
```

### Audit criteria

| Criteria | Meaning |
|----------|---------|
| `safe-to-deploy` | Safe to ship in production binaries: no malicious code or severe trustworthiness defects. |
| `safe-to-run` | Safe to execute during local development/CI (`[dev-dependencies]`, test helpers): will not exfiltrate secrets or compromise workstations. |

### Workflow and `--locked` discipline

1. Start `cargo vet init`.
   This command makes `supply-chain/` and initial exemptions for existing dependencies.
   Initial exemptions identify necessary audit work. They do not prove that a review occurred.
2. Start `cargo vet suggest` to identify small reviews first.
3. Examine changes with `cargo vet diff <crate> <old> <new>`.
4. Record human reviews with `cargo vet certify`.
   Alternatively, use `cargo vet trust` for a known publisher.
5. Use exemptions only for accepted risks that have no completed review.
6. Record the owner, reason, and review date in `notes`.
7. After updates, start `cargo vet prune` to remove exemptions that team or imported audits now cover.
8. In CI, always use `cargo vet --locked`.
   This command uses the reviewed `supply-chain/imports.lock`.
   Without `--locked`, the tool can fetch remote `audits.toml` files during the build.

```text
supply-chain/
├── config.toml    # Policy, trusted imports, and documented exemptions
├── audits.toml    # First-party audits performed by your maintainers
└── imports.lock   # Locked snapshot of imported audits (enforced by --locked)
```

## `cargo-audit`: RustSec advisory & binary scanning

[`cargo-audit`](https://github.com/rustsec/rustsec) checks `Cargo.lock`—and
compiled binaries built with `cargo-auditable`—against the
[RustSec Advisory Database](https://rustsec.org):

```bash
# Audit Cargo.lock in source/CI
cargo audit

# Audit a compiled release binary (requires cargo-audit built with `binary-scanning`)
cargo audit bin target/release/my-crate
```

Both tools consult RustSec for `Cargo.lock`, but their policies differ.

- With this `deny.toml`, `cargo deny check advisories` fails on vulnerabilities, unsound crates, and yanked crates.
  It also fails on unmaintained direct workspace dependencies.
- Plain `cargo audit` fails on vulnerabilities.
  It reports unmaintained and unsound advisories as warnings unless you use `--deny warnings`.
  It does not report a crate only because a newer version exists.
- A yanked version stays on crates.io. Existing lockfiles can fetch it, but new resolutions refuse it.
  Yanked versions can indicate severe defects or regressions. Block them in CI.
- `cargo audit bin` examines binaries made with `cargo-auditable`, even without source files or lockfiles.

## Putting it together in CI

Use `cargo-audit` and `cargo-deny` in the `security` job.
Use `cargo vet --locked` in the `vet` job.
Pin actions to commit SHAs:

```yaml
jobs:
  security:
    runs-on: ubuntu-latest
    permissions:
      contents: read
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
          tool: cargo-audit,cargo-deny
      - run: cargo audit
      - run: cargo deny check

  vet:
    runs-on: ubuntu-latest
    permissions:
      contents: read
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

Also use Dependabot `cooldown` and Cargo 1.100 `global-min-publish-age`.
These controls delay new releases before they enter the lockfile.
See [Dependency Management](dependencies.md).

## Further reading

- [cargo-deny documentation](https://embarkstudios.github.io/cargo-deny/)
- [cargo-vet documentation](https://mozilla.github.io/cargo-vet/)
- [RustSec Advisory Database & cargo-audit](https://rustsec.org)
- [NIST SP 800-218 SSDF](https://doi.org/10.6028/NIST.SP.800-218)

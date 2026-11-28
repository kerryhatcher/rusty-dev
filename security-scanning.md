# Security Scanning

In addition to Cargo dependency policies, a production repository needs security scans.
Prevent secrets from entering Git history.
Scan files for vulnerabilities across package ecosystems.
Examine CI workflows for injection defects.
Monitor `unsafe` code in the dependency tree.

## Secret prevention and Trivy filesystem scanning

### Pre-receive defense: GitHub Push Protection

CI scanners execute after a push.

**CAUTION:** If a secret reaches a public branch or PR, replace the secret immediately. An attacker can use the exposed secret.

Enable **GitHub Secret Scanning and Push Protection** under **Settings → Security and quality → Advanced Security**.
GitHub then rejects pushes with recognized tokens, cloud keys, or private keys before they enter Git history.
Optionally, add a local pre-commit scanner such as [`gitleaks`](https://github.com/gitleaks/gitleaks).

### Repository & lockfile scanning: Trivy

[Trivy](https://trivy.dev) scans your repository (`Cargo.lock`, containerfiles,
scripts, and configuration files) for known CVEs and hardcoded secrets:

```bash
trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .
```

- `--scanners vuln,secret` — focuses on vulnerability and secret detection.
- `--exit-code 1` — fails CI when findings exist.
- `--skip-dirs target` — skips compiled build artifacts for speed and signal.

> **CAUTION:** Pin the scanner action to a verified 40-character commit SHA. A compromised scanner can access runner memory and environment variables.
> Pin the Trivy binary through the `version:` input.
> Do not use `latest`.
> Execute scanners in read-only jobs without secrets.
>
> In March 2026, attackers published a malicious Trivy release (`v0.69.4`).
> They also changed more than 75 tags of `aquasecurity/trivy-action` and `setup-trivy` to credential-theft code.
> The identifiers are `CVE-2026-33634` and `GHSA-69fq-xp46-6x23`.

## CI workflow static analysis: `zizmor`

Workflow defects can expose release credentials even if the Rust binary is memory-safe.
Examples include template injection in `run:`, unpinned actions, and unsafe `pull_request_target` permissions.
Direct use of `${{ github.event.pull_request.title }}` in `run:` can permit template injection.

Use [`zizmor`](https://docs.zizmor.sh/) locally and in CI to examine `.github/workflows/`:

```bash
zizmor .github/workflows
```

## Tracking `unsafe` code in your tree

### 1. Compiler and Clippy enforcement (your own code)

Start with `unsafe_code = "forbid"` in `[lints.rust]`:

```toml
[lints.rust]
unsafe_code = "forbid"
```

If FFI or low-level primitives need `unsafe`, keep the Edition 2024 `unsafe_op_in_unsafe_fn` warning active.
Set `clippy::undocumented_unsafe_blocks = "deny"`.
The compiler then requires a `// SAFETY:` invariant comment for each `unsafe` block.

### 2. Dependency-tree `unsafe` metrics (`cargo-geiger` and alternatives)

[`cargo-geiger`](https://github.com/geiger-rs/cargo-geiger) counts `unsafe`
functions, expressions, traits, and `impl`s across your crate and every
transitive dependency:

```makefile
# Informational metric — leading `-` ignores cargo-geiger's nonzero exit codes
# on macro/resolver quirks.
geiger:
    -cargo geiger
```

### Practical guidance on `unsafe` scanners

- Use counts to identify review work. Do not use counts alone as a pass/fail gate.
  A small reviewed `unsafe` block in `std` or `zerocopy` can be safer than large unreviewed safe-code logic.
  After dependency changes, examine unexpected count increases.
- `cargo-geiger` has a large dependency tree. Support for new Rust syntax can take time.
  For a small structural scanner, consider [`cargo-issafe`](https://crates.io/crates/cargo-issafe) or [`cargo-trust`](https://github.com/ids1024/cargo-trust).
  For call-graph effects, examine [`cargo-scan`](https://github.com/PLSysSec/cargo-scan).
  It examines reachable unsafe operations, file operations, and network operations.

## Putting it together in CI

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
          tool: just,cargo-audit,cargo-deny,cargo-geiger
      - run: cargo audit
      - run: cargo deny check
      - uses: aquasecurity/trivy-action@ed142fd0673e97e23eac54620cfb913e5ce36c25 # v0.36.0
        with:
          version: "v0.76.2"
          scan-type: fs
          scanners: vuln,secret
          exit-code: "1"
          skip-dirs: target
      - uses: zizmorcore/zizmor-action@45d7276c9ca790aabd705e31ca99c6185c3e76dd # v0.8.1
        with:
          advanced-security: false
      - run: just geiger
```

## Further reading

- [Trivy documentation](https://trivy.dev)
- [zizmor documentation](https://docs.zizmor.sh/)
- [GitHub Secret Scanning & Push Protection](https://docs.github.com/en/code-security/secret-scanning/introduction/about-push-protection)
- [cargo-geiger](https://github.com/geiger-rs/cargo-geiger)

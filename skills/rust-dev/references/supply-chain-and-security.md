# Supply Chain & Security Reference

## `deny.toml` (`cargo-deny` >= 0.21)

```toml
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

[advisories]
unmaintained = "workspace"
unsound = "all"
yanked = "deny"
ignore = [
    # Use an absolute date (`YYYY-MM-DD`). A duration such as "P60D" counts
    # from the advisory's publish date, not from when you add the ignore.
    { id = "RUSTSEC-YYYY-NNNN", reason = "Not reachable; upstream fix tracked in #123", expiry = "2027-02-28" },
]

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

[bans]
multiple-versions = "warn"
wildcards = "deny"
allow-wildcard-paths = true
highlight = "all"
deny = [
    { crate = "openssl-sys", use-instead = "rustls" },
]

[bans.std-replacements]
scope = "workspace"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]

[sources.allow-org]
github = []
gitlab = []
bitbucket = []
```

## `supply-chain/config.toml` (`cargo-vet`)

```toml
[cargo-vet]
version = "0.10"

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

[[exemptions.my-small-dep]]
version = "0.4.2"
criteria = "safe-to-deploy"
notes = "Reviewed by @owner on 2026-11-01; revisit by 2027-02-01 (#42)"
```

Workflow:
- `cargo vet init` to bootstrap `supply-chain/` (`config.toml`, `audits.toml`, `imports.lock`).
- `cargo vet suggest` / `cargo vet diff <crate> <old> <new>` / `cargo vet certify` / `cargo vet prune`.
- Always run `cargo vet --locked` in CI so builds use reviewed `imports.lock`.
- Use `safe-to-deploy` for runtime dependencies and `safe-to-run` for dev-dependencies.

## `.github/dependabot.yml`

```yaml
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    commit-message:
      prefix: "chore"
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
      prefix: "ci"
      include: "scope"
    cooldown:
      default-days: 7
    groups:
      actions:
        patterns:
          - "*"
```

## Security Scanning

- Enable **GitHub Secret Scanning and Push Protection** in repository settings; optionally add `gitleaks` locally.
- Run `trivy fs --scanners vuln,secret --exit-code 1 --skip-dirs target .`. In CI, pin `aquasecurity/trivy-action` to a 40-char commit SHA, pin the `version:` input to an exact release, and run in a read-only job with no secrets. Never use `latest`, Trivy `v0.69.4`, the `0.69.5`/`0.69.6` Docker Hub images, or a `trivy-action` tag before `0.35.0` (March 2026 compromise, `CVE-2026-33634` / GHSA-69fq-xp46-6x23). For a local install, pin a release and verify its cosign signature.
- Run `zizmor .github/workflows` locally and in CI to catch template injection, unpinned actions, and excessive token permissions.
- Track dependency `unsafe` deltas with `cargo-geiger` (informational, not a hard threshold), or lighter alternatives `cargo-issafe` / `cargo-scan`.

## Secure Rust Design Checklist

- Threat model assets, trust boundaries, entry points, and resource-exhaustion risks before coding.
- Fail closed on auth/validation errors; make network listeners, destructive file ops, telemetry, and elevated privileges opt-in.
- Bound payload size, allocation, recursion depth, decompression ratio, timeouts, and concurrency before parsing untrusted input.
- Use `.checked_*()`, `.saturating_*()`, or `TryFrom` for security-sensitive arithmetic (or `overflow-checks = true` in `[profile.release]`).
- Use `cap-std` for capability-based directory access to prevent path traversal and symlink races.
- Use `rustls` (`aws-lc-rs` or `ring`), `zeroize`/`secrecy` for key material, and `subtle` for constant-time token/digest comparisons.
- If a contract requires FIPS 140-3, `rustls` with `aws-lc-rs` is not validated by default: enable the `fips` feature, select the AWS-LC FIPS provider explicitly, and check `ClientConfig::fips()`/`ServerConfig::fips()` at run time. Confirm the module version, certificate, and operating environment; see `enterprise-readiness.md` in the repo guides for FIPS, Common Criteria/EUCC, IEC 62443, and ISO/SAE 21434 references.

At an FFI boundary, record who owns and frees buffers and handles, what may
outlive the call, which threads can call back, and how the boundary handles
unwinding. Validate foreign input before constructing Rust types or references.
For an unsafe API, document caller obligations under `# Safety` and explain
each block's local invariant with `SAFETY:`. Test alternate paths that can
skip checks, such as cached responses and cancelled operations.

When importing crate audits, check the exact version or version transition,
accepted criteria, and source trust. Review newly enabled features and native
build paths even when the version is unchanged. If an exception is necessary,
record its owner and review date. For shipped artifacts, account for compiled
or vendored code when triaging advisories.

[ANSSI Secure Rust checklist](https://anssi-fr.github.io/rust-guide/checklist.html) ·
[Firefox Rust dependency process](https://firefox-source-docs.mozilla.org/build/buildsystem/rust.html)

## `SECURITY.md` Essentials

Include in repository root:
- Private reporting channel (GitHub Private Vulnerability Reporting + security email; never public issues).
- Target response times (e.g., 3 business days acknowledgment, 7 business days triage, 30 days fix/mitigation; note EU CRA 24h/72h/14d reporting if commercial on EU market).
- Supported versions table.
- Coordinated disclosure steps: private fork fix -> release -> GitHub Security Advisory -> CVE -> RustSec advisory (`rustsec/advisory-db`) -> yank affected crates.io version if severe.

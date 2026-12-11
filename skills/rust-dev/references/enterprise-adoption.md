# Enterprise adoption and assurance

## Plan adoption and migration

- Before standardizing on Rust, identify the team responsible for toolchain
  updates, shared libraries, supported targets, build and deployment templates,
  debugging, and incident escalation. Match the scope to the support that
  team can provide. [Meta's supported-language guidance](https://engineering.fb.com/2022/07/27/developer-tools/programming-languages-endorsed-for-server-side-use-at-meta/)
- Establish a baseline for security exposure, behavior, performance, and
  operational cost. Prefer a well-bounded component or new work when it
  delivers the intended improvement. Record remaining mixed-language
  boundaries and identify the owner of each migration milestone.
  [Joint memory-safe roadmap guidance](https://www.cyber.gov.au/publication/the-case-for-memory-safe-roadmaps) ·
  [Google firmware migration](https://security.googleblog.com/2024/09/deploying-rust-in-existing-firmware.html) ·
  [Databento feed handler decision](https://databento.com/blog/why-we-didnt-rewrite-our-feed-handler-in-rust)
- Compare implementations using a shared specification. Check old persisted
  data and observable side effects. Agree on rollout thresholds and rehearse
  reversals before increasing traffic. Attribute measured gains to workload and
  design changes where possible. [Shopify storefront migration](https://shopify.engineering/rust) ·
  [Cloudflare Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/)
- For stateful systems, keep randomized tests replayable by retaining seeds,
  revisions, and configuration. Use reference models and controlled failure
  injection to check outcomes across timeouts, cancellation, and concurrency.
  [Dropbox sync testing](https://dropbox.tech/infrastructure/-testing-our-new-sync-engine) ·
  [AWS S3 Express validation](https://www.amazon.science/publications/validating-a-high-performance-cloud-object-store-with-lightweight-formal-methods)

## Prepare delivery evidence

- For an enterprise package, verify the release's compiler, targets, build
  flags, and feature set. Record which vendored or statically linked components
  ship and who rebuilds affected packages after fixes. Follow the target
  distribution's packaging rules. [Ubuntu Rust MIR](https://ubuntu.com/project/docs/MIR/mir-rust/) ·
  [Red Hat Developer Tools](https://docs.redhat.com/en/documentation/red_hat_developer_tools/1/)
- For government, regulated, or safety-critical work, map each applicable
  requirement to its issuer, revision, clause, owner, evidence, and acceptance
  status. Verify which requirements come from the contract or applicable
  regulation. Flag missing contract text or approval as an evidence gap.
  [NIST SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) ·
  [New York State secure SDLC](https://its.ny.gov/secure-system-development-life-cycle) ·
  [NASA software engineering requirements](https://www.nasa.gov/intelligent-systems-division/software-management-office/nasa-software-engineering-procedural-requirements-standards-and-related-resources/)
- When a project relies on tool qualification, check the exact release, target,
  library subset, and claimed standard with the program. Record interoperability
  profiles cited by a NATO solicitation alongside the corresponding tests.
  [Ferrocene qualification scope](https://public-docs.ferrocene.dev/main/safety-manual/scope.html) ·
  [NATO interoperability profiles](https://nhqc3s.hq.nato.int/apps/architecture/nisp/pdf/NISP-Vol1-v15-release.pdf)

See the [Rusty Dev source catalog](https://github.com/kerryhatcher/rusty-dev/blob/main/enterprise-rust-sources.md)
for the source scopes and further examples.

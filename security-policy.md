# Security Policy

Each public Rust project needs a clear `SECURITY.md` file.
The file gives instructions for private vulnerability reports.
It specifies response targets and supported versions.
It also describes how maintainers publish fixes and RustSec advisories.

## The `SECURITY.md` file

Put `SECURITY.md` in the repository root. GitHub shows the file under the **Security** tab.

### Reporting a vulnerability

```markdown
# Security Policy

## Reporting a vulnerability

**Do not report security vulnerabilities through public GitHub issues.**

Use one of these private channels:

- [GitHub's private vulnerability reporting](https://github.com/you/my-crate/security/advisories/new)
  — the preferred channel. It keeps triage, the private fix fork, CVE assignment, and advisory publication together.
- Email **security@example.com** with `my-crate security` in the subject line.

Supply the affected version or commit SHA, target OS/arch, and necessary configuration or Cargo features.
Describe the security effect.
Supply a small reproducer.
```

### Response expectations and regulatory timelines

```markdown
## What to expect

| Stage | Target |
| ----- | ------ |
| Acknowledgement of your report | within 3 business days |
| Initial triage and severity assessment | within 7 business days |
| Fix released, or a mitigation plan with dates | within 30 days (faster for actively exploited flaws) |
```

Specify only response times that the maintainers can meet.

> **EU Cyber Resilience Act (CRA):** From **September 11, 2026**, Article 14 applies to commercial manufacturers of products with digital elements.
> It requires an early warning within **24 hours** and notification within **72 hours** for actively exploited vulnerabilities and severe incidents.
> Manufacturers submit these reports through ENISA's Single Reporting Platform.
> Non-commercial open-source projects and **Open-Source Software Stewards** are exempt from administrative fines.
> Their compliance requirements were deferred until **December 11, 2027**.
> If the crate has commercial backing or revenue, align its escalation procedure with the 24-hour and 72-hour limits.

### Supported versions

```markdown
## Supported versions

| Version | Supported |
| ------- | --------- |
| Latest minor release (`0.4.x` / `1.2.x`) | ✅ |
| Older releases | ❌ — upgrade to the latest release |
```

Most open-source crates supply patches only for the latest release line.
If customers need backports, specify the supported branches and the date when support for each branch stops.

### Coordinated disclosure and RustSec

```markdown
## Disclosure

We use coordinated vulnerability disclosure:

1. Verify the correction in a private GitHub temporary fork.
2. Publish a patched release.
3. Publish a [GitHub Security Advisory](https://github.com/you/my-crate/security/advisories).
4. If applicable, request a CVE ID through GitHub.
5. For affected crates on crates.io, submit an advisory to the [RustSec Advisory Database](https://github.com/rustsec/advisory-db).
6. In the advisory, link the GitHub Security Advisory, affected version ranges, and patched versions.
7. Yank a severely defective version only if its continued availability causes an immediate risk of harm.

`cargo audit` and `cargo deny` read RustSec directly.
A RustSec advisory therefore alerts downstream developers in CI.

We name reporters only with their explicit permission. Otherwise, reports stay anonymous.


```

### Scope notes

```markdown
## Scope notes

This policy covers these security defects:

- Memory unsafety.
- Arbitrary code execution.
- Privilege escalation.
- Authentication or authorization bypass.
- Path traversal outside permitted directories.
- Incorrect use of cryptography.
- Untrusted input that causes panics or denial of service in libraries or servers.

CI monitors known transitive-dependency vulnerabilities with `cargo audit` and `cargo deny`.
For a newly published upstream patch, you can open a normal issue or PR.


```

## Enabling GitHub private vulnerability reporting

Enable private reports to give researchers a known contact channel:

1. Open the repository on GitHub.
2. Click **Settings**.
3. In the left sidebar, find **Security and quality**.
4. Click **Advanced Security**.
5. Find **Private vulnerability reporting**.
6. Click **Enable**.
7. Optionally, add `.github/VULNERABILITY_REPORT.yml`.
   This file supplies report fields for the affected version, target triple, Cargo features, and proof of concept.



Organization owners can use Organization Security Configurations to enable private reports for all existing and future public repositories.

## Further reading

- [GitHub: Privately reporting a security vulnerability](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability)
- [RustSec Advisory Database](https://github.com/rustsec/advisory-db)
- [EU Cyber Resilience Act (Regulation (EU) 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)

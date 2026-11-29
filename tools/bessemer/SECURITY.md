# Security policy

`bessemer` reads files from projects that you point it at. Treat those files
as untrusted input. A hostile project must not make the tool crash, hang,
run a program, or read without limit. Reports about these problems are in
scope.

## Report a vulnerability

Do not open a public issue for a security problem.

1. Use GitHub private vulnerability reporting:
   [Report a vulnerability](https://github.com/kerryhatcher/rusty-dev/security/advisories/new).
2. If that page is not available, open an issue titled
   `Security contact request`. Do not put details in it. The maintainer
   replies with a private way to send the report.

Include the `bessemer` version (`bessemer --version`), the operating system,
and the smallest project or command that shows the problem.

## What to expect

| Step | Time |
|------|------|
| We confirm that we received the report | In 3 business days or less |
| We do the first severity assessment | In 7 business days or less |
| We publish a fix, or give a mitigation plan with dates | In 30 days or less |

We give priority to problems that are under active attack. We ask you to
keep the report private until a fix is available. We name you in the
advisory if you want that.

## Supported versions

| Version | Supported |
|---------|-----------|
| Latest `0.x` release | Yes |
| Older releases | No. Update to the latest release. |

## What is in scope

- A crash (panic), hang, or unbounded memory use caused by the files of the
  project that is checked.
- The tool runs a program, reads outside the project, or follows a link that
  it must not follow.
- A report format that lets file content change what a program that reads
  the report does, for example the JSON, SARIF, or Markdown output.
- A dependency with a known vulnerability that affects `bessemer`.

## What is out of scope

- Findings that the tool reports about your project. These are advice, not
  vulnerabilities in the tool.
- Missing or extra findings. Open a normal issue for those.

## How we publish fixes

We fix the problem in a private branch, release a new version to
[crates.io](https://crates.io/crates/bessemer), and publish a GitHub security
advisory. For a published crate, we also ask for a
[RustSec](https://rustsec.org/) advisory.

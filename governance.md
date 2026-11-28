# Project Governance

Governance documents identify decision procedures, privileges, and community rules.
They also describe how the project continues when maintainers change.

## Governance and continuity (`GOVERNANCE.md`)

If the project has multiple maintainers or production users, add `GOVERNANCE.md`.
Document these subjects:

- **Maintainer roles:** Describe how contributors become reviewers or maintainers, and how inactive maintainers get emeritus status.
- **Decisions:** Specify consensus, votes, or a project-lead tie-break procedure.
  Record architectural decisions in `docs/adr/`.
- **`CODEOWNERS`:** Require named expert reviews for `.github/workflows/`, `deny.toml`, `supply-chain/`, `SECURITY.md`, cryptography, authentication, and `unsafe`/FFI modules.
- **Release and security owners:** Use team handles and role mailboxes.
  Document an emergency-access procedure with logs and time limits for critical incidents.
- **Account continuity:** Assign at least two organization owners with hardware or phishing-resistant MFA.
  Use GitHub Team ownership on crates.io with `cargo owner --add github:your-org:maintainers`.
  Use crates.io OIDC Trusted Publishing so releases do not depend on one person's API token.

In `SUPPORT.md` or `README.md`, specify supported branches, the MSRV policy, tier-1 platforms, help channels, and deprecation notice periods.

## Code of Conduct (`CODE_OF_CONDUCT.md`)

Use the [Contributor Covenant](https://www.contributor-covenant.org) to specify community rules and enforcement procedures.

- [Contributor Covenant v3.0](https://www.contributor-covenant.org/version/3/0/) is the current major version.
  It supplies international language, repair and enforcement guidance, and official builder options.
  Version 2.1 also has wide use.
- Supply a monitored role contact, such as `conduct@example.com`.
- State who receives reports and how the project manages conflicts of interest.
- Apply the rules equally to maintainers, sponsors, and new contributors.

## Licensing

The Rust ecosystem standard is **dual-licensing under `MIT OR Apache-2.0`**:

- **MIT** — simple, permissive, and GPLv2-compatible.
- **Apache-2.0** — provides an explicit patent license and retaliation clause
  that enterprise legal teams strongly prefer.

Include both license texts in the repository root:

```text
LICENSE-MIT      # Full MIT license text
LICENSE-APACHE   # Full Apache License 2.0 text
```

State contribution licensing explicitly in `CONTRIBUTING.md` (matching Apache-2.0
Section 5):

> Unless you explicitly state otherwise, any contribution intentionally
> submitted for inclusion in this project by you, as defined in the Apache-2.0
> license, shall be dual-licensed as above (`MIT OR Apache-2.0`), without any
> additional terms or conditions.

## The `CONTRIBUTING.md` file

Use `CONTRIBUTING.md` to describe the procedure from repository clone to an approved PR:

1. Link to the Code of Conduct and `SECURITY.md`.
   Direct vulnerability reports to the private security channel.
2. Give local setup commands for `rustup` and `cargo binstall`.
3. Describe `just ci`, `just fmt-fix`, `just lint`, and `just test`.
4. Specify Edition 2024, the MSRV policy, lint suppression rules, regression tests, dependency limits, and panic rules.
5. Describe [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) and automated `release-plz` Release PRs.

### Example code standards snippet

```markdown
## Code standards

- Include tests with the change.
  Put unit tests in `mod tests` beside the code.
  Put integration tests in `tests/`.
  Include a regression test that fails without the defect correction.
- Treat Clippy warnings as errors.
  Apply `all`, `pedantic`, and selected policy lints with `-D warnings`.
  If suppression is necessary, use `#[expect(clippy::..., reason = "...")]`.
  Do not use undocumented `#[allow]` attributes.
- Keep dependencies to a minimum.
  Explain each new crate in the PR description.
  Supply its `cargo vet` audit or an exemption with a time limit.
- Do not panic on untrusted input.
  Return structured errors or use a safe fallback.
```

### Example pull-request snippet

```markdown
## Pull requests

1. Make a branch from `main`.
   Repository rulesets block direct pushes.
2. Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) in the PR title.
   Permitted types are `feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, and `test:`.
   The title becomes the squash-merge commit message. CI checks the title.
3. Before you request review, start `just ci` locally.
4. Do not manually edit `version` in `Cargo.toml` or `CHANGELOG.md`.
   `release-plz` updates both through automated Release PRs.
```

## Branch and tag protection with GitHub Rulesets

Use GitHub **Repository or Organization Rulesets**.
Rulesets cover branches and `v*` release tags, permit JSON exports for audits, and combine across an organization.



1. Target the default branch (`main`), long-lived release branches, and `v*`
   release tags.
2. Enable:
   - **Restrict creations, updates, and deletions** on `v*` tags to the release
     GitHub App only.
   - **Require a pull request before merging** with **at least one independent
     approving review** and **Require review from Code Owners**.
   - **Dismiss stale pull request approvals when new commits are pushed** and
     **Require approval of the most recent reviewable push**.
   - **Require status checks to pass** (`test`, `lint & doc`, `semver`, `msrv`,
     `security`, `vet`, and `pr-title` from
     [Release automation](releases.md#enforcing-the-convention)) with
     **Require branches to be up to date** (or enable **GitHub Merge Queue**
     on busy repositories, with **Only merge non-failing pull requests**
     enabled).
   - **Require conversation resolution**, **Require linear history**, and
     **Block force pushes**.
   - **Require signed commits** where compatible with your automated GitHub App
     bot commits (commits created through GitHub's GraphQL/REST API or
     `actions/create-github-app-token` can be web-flow signed automatically).

## Further reading

- [Contributor Covenant v3.0](https://www.contributor-covenant.org/version/3/0/)
- [The Cargo Book: `cargo owner` (GitHub team ownership)](https://doc.rust-lang.org/cargo/commands/cargo-owner.html)
- [Conventional Commits 1.0.0 specification](https://www.conventionalcommits.org/en/v1.0.0/)
- [GitHub Rulesets documentation](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)
- [Rust API Guidelines: Licensing & Metadata](https://rust-lang.github.io/api-guidelines/necessities.html)

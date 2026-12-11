<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/header.svg">
    <img src="assets/header-light.svg" alt="bessemer: how close is your Rust project to steel?" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/kerryhatcher/rusty-dev/actions/workflows/bessemer.yml"><img src="https://github.com/kerryhatcher/rusty-dev/actions/workflows/bessemer.yml/badge.svg?branch=main" alt="CI status"></a>
  <a href="https://crates.io/crates/bessemer"><img src="https://img.shields.io/crates/v/bessemer.svg?color=F97316" alt="Version on crates.io"></a>
  <a href="#-license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-F97316.svg" alt="License: MIT OR Apache-2.0"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.96%2B-F97316.svg" alt="Minimum supported Rust version: 1.96"></a>
  <a href="https://sonarcloud.io/summary/overall?id=kerryhatcher_bessemer"><img src="https://sonarcloud.io/api/project_badges/measure?project=kerryhatcher_bessemer&metric=alert_status" alt="SonarCloud quality gate"></a>
</p>

**bessemer** is a fast, offline command-line tool that scores a Rust project
against production best practices, then tells you exactly what to fix to reach
the next maturity level. It prints a readable report for people and JSON or
SARIF for CI and AI agents.

```text
$ bessemer tests/fixtures/good-l3 --target-level 3
bessemer  tests/fixtures/good-l3  (type: library)
Level reached: 3 of 3   Target: 3   Gate: PASSED

  L1 Baseline    ██████████  11/11  100%
  L2 Hardened    ██████████  15/15  100%
  L3 Enterprise  ██████████  12/12  100%

Summary: 38 passed, 0 failed (0 error, 0 warn, 0 info), 3 skipped, 0 exempt
```

```text
$ bessemer tests/fixtures/bad-l0 --target-level 2
bessemer  tests/fixtures/bad-l0  (type: library)
Level reached: 0 of 3   Target: 2   Gate: FAILED

  L1 Baseline    ░░░░░░░░░░  0/11  0%
  L2 Hardened    ░░░░░░░░░░  0/11  0%
  L3 Enterprise  ░░░░░░░░░░  0/12  0%

L1 Baseline
  ✗ error cargo/edition-2024
      Cargo.toml: edition is 2021
      fix:   Set `edition = "2024"` in [package].
      guide: https://github.com/kerryhatcher/rusty-dev/blob/main/scaffolding.md
  ...
```

<sub>Real output from the two fixture projects in this repository. Both
reports are shortened: the first drops the list of skipped rules, and the
second shows one of its findings.</sub>

## ✨ Features

- **📏 One honest number** — three maturity levels (Baseline, Hardened,
  Enterprise) from 66 rules, with a score for each level.
- **🔌 Offline and repeatable** — reads files only. It never runs `cargo` or
  any other program, and it never uses the network. The same files give the
  same report.
- **🧭 Every finding says what to do** — each failed rule gives a short fix
  and a link to the guide that explains it.
- **🤖 Made for CI and agents** — JSON with a stable schema, SARIF for GitHub
  code scanning, Markdown for pull requests, and exit codes you can gate on.
- **🎚️ You choose the bar** — enforce level 1, 2, or 3. Turn rules off, change
  their severity, or exempt a rule with a written reason.
- **🧩 Knows your project type** — CLI, GUI, WebAssembly, web API, and embedded
  projects get extra rules. Other projects do not see them.
- **🛡️ Safe on hostile projects** — files have a size limit, symlinks are not
  followed, and devices and pipes are skipped.
- **🖥️ Runs everywhere** — tested on Linux, macOS, and Windows, on stable Rust
  and on the minimum supported version (1.96).

## 🚀 Quick Start

```bash
cargo install bessemer --locked    # install
cd your-rust-project
bessemer                           # see your level and what to fix
bessemer --target-level 2          # fail with exit code 1 below level 2
```

Save the report as files for CI or for an agent:

```bash
bessemer -o bessemer.json -o bessemer.md
```

## 📑 Table of Contents

- [Why bessemer?](#-why-bessemer)
- [Installation](#-installation)
- [Usage](#-usage)
- [Maturity levels and rules](#-maturity-levels-and-rules)
- [Reference](#-reference)
- [Limits](#-limits)
- [Support](#-support)
- [Contributing](#-contributing)
- [Security](#-security)
- [License](#-license)
- [Acknowledgements](#-acknowledgements)

## 💡 Why bessemer?

In 1856, Henry Bessemer patented a way to make steel cheaply: blow air through
molten iron and burn off what makes it weak. A raw crate has the same problem.
It compiles and passes its tests, but it can have loose dependencies, CI
actions that anyone can change, no security policy, and no way to prove what
it shipped.

The [rusty-dev guides](https://github.com/kerryhatcher/rusty-dev/blob/main/index.md) describe how
to set up a production Rust project. **bessemer turns those guides into a
check** that you can run in seconds, on your laptop or in CI:

- You want to know how mature a project is, without reading 15 guides.
- You want CI to stop a regression, at the level that your team chose.
- You want an AI agent to find gaps and fix them, with no tokens spent on
  discovery.

## 📦 Installation

```bash
cargo install bessemer --locked
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/kerryhatcher/rusty-dev
cd rusty-dev/tools/bessemer
cargo install --path . --locked
```

You need Rust 1.96 or later.

</details>

Check the install with `bessemer --version`.

## 🧰 Usage

### See what to fix

```bash
bessemer                       # check the current directory
bessemer path/to/project       # check another project
bessemer --explain ci/actions-pinned
bessemer --list-rules
```

### Gate CI at the level you choose

Set `target-level` in `bessemer.toml` (see below) so that one file holds the
level for everyone. Do not pass `--target-level` in CI: a command-line value
replaces the file.

```yaml
# .github/workflows/maturity.yml
name: Maturity

on:
  pull_request:
  merge_group:   # a required check must also run for the merge queue

# Read-only by default. Only the job below gets more.
permissions:
  contents: read

jobs:
  bessemer:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      actions: read            # needed to upload SARIF in a private repository
      security-events: write   # upload SARIF; code scanning must be enabled
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # master
        with:
          toolchain: stable
      - run: cargo install bessemer --locked
      - run: bessemer --format sarif -o bessemer.sarif -o bessemer.md
      - uses: github/codeql-action/upload-sarif@<full commit SHA>
        if: always() && github.event_name != 'merge_group'   # the pull request run already uploaded it
        with:
          sarif_file: bessemer.sarif
      - uses: actions/upload-artifact@<full commit SHA>
        if: always()
        with:
          name: bessemer-report
          path: bessemer.md
```

The job checks out the repository first, because `bessemer` reads the files
in the working folder. Run it from the repository root. SARIF paths are
relative to the folder that you check, and code scanning reads them from the
repository root. The upload fails if code scanning is not enabled for the
repository. Keep `permissions: contents: read` at the top of the workflow:
the `ci/permissions-read` rule reads only the top-level permissions.
Replace each `<full commit SHA>` with the full commit SHA of the release that
you choose. The `ci/actions-pinned` rule fails on a tag.

### Give the findings to an AI agent

```bash
bessemer --format json \
  | jq '.findings[] | select(.status == "fail")
        | {id, severity, fix, path, line, guide_url}'
```

Each failed finding has the rule ID, a fix, a location, and a link to the
guide. No guessing is needed.

### Tune it with a config file

Create `bessemer.toml` in the project root. The
[example file](bessemer.example.toml) shows every option.

```toml
target-level = 2          # enforce Baseline and Hardened
fail-on = "error"         # exit code 1 only for errors

[rules]
"ci/msrv-job" = "warn"
"supply-chain/vet" = "off"

[exempt]
"governance/codeowners" = "Solo maintainer"   # a reason is required
```

By default, a rule at or below `target-level` has severity `error`, and a rule
above it has severity `info`: it shows in the report but does not fail the
check. A `[rules]` entry replaces that default in either direction. In the
example, a failing `ci/msrv-job` is a warning, so it does not fail the check
while `fail-on` is `"error"`.

## 📊 Maturity levels and rules

The tool reaches level N when every rule of levels 1 to N passes.

| Level | Name | What it means | Example rules |
|-------|------|---------------|---------------|
| L1 | Baseline | A safe, linted, tested crate with a `justfile`, a license, and a security policy | [edition 2024 and lints](https://github.com/kerryhatcher/rusty-dev/blob/main/scaffolding.md), `rust-version` ([MSRV](https://github.com/kerryhatcher/rusty-dev/blob/main/msrv.md)), [`SECURITY.md`](https://github.com/kerryhatcher/rusty-dev/blob/main/security-policy.md) |
| L2 | Hardened | A locked supply chain, pinned CI, and an MSRV job | [`cargo-deny`](https://github.com/kerryhatcher/rusty-dev/blob/main/supply-chain.md), actions pinned to a commit SHA ([CI/CD](https://github.com/kerryhatcher/rusty-dev/blob/main/ci-cd.md)), [Dependabot cooldown](https://github.com/kerryhatcher/rusty-dev/blob/main/dependencies.md) |
| L3 | Enterprise | Provable releases and clear ownership | `cargo-vet`, [Trusted Publishing, SBOM, and provenance](https://github.com/kerryhatcher/rusty-dev/blob/main/releases.md), [`CODEOWNERS`](https://github.com/kerryhatcher/rusty-dev/blob/main/governance.md) |

<details>
<summary>All 66 rules by area</summary>

| Area | Rules | Checks |
|------|-------|--------|
| `cargo` | 9 | Edition, MSRV, metadata, lints, documented `unsafe`, workspace lints, resolver, dual license |
| `toolchain` | 2 | Pinned toolchain, committed lockfile |
| `ci` | 10 | Pull request workflow, `--locked`, pinned actions, read-only permissions, merge queue, MSRV job, PR title check |
| `supply-chain` | 5 | `deny.toml`, minimum publish age, Dependabot, audit in CI, `cargo-vet` |
| `governance` | 4 | `SECURITY.md`, license files, `CODEOWNERS` |
| `release` | 4 | release-plz, Trusted Publishing, provenance, SBOM |
| `testing` | 5 | Tests, `cargo-nextest`, coverage, property tests, mutation testing |
| `local-dev` | 3 | `justfile`, `.gitignore`, `AGENTS.md` |
| `cli`, `gui`, `wasm`, `web-api`, `embedded` | 10 | Rules for one project type only |
| `verification` | 9 | Only for a project with a Lean proof project (`lean-toolchain` and a lakefile): pinned toolchain and Aeneas commit, committed `lake-manifest.json`, no `sorry`, no undeclared `axiom`, checked release arithmetic, proof and drift jobs in CI, and `VERIFICATION.md`. The rules read files only. They show that a control is present, not that it works. |
| `verus` | 5 | Only for a package with `[package.metadata.verus]` and `verify = true`: exact `vstd` version, a CI job that runs `cargo verus`, a checksum of the downloaded Verus release, `--no-cheating`, and a `VERIFICATION.md` that names Verus, Z3, and `vstd`. The rules read files only. A project can have both the Lean rules and the Verus rules. |

Run `bessemer --list-rules` for the IDs and `bessemer --explain <id>` for one
rule.

</details>

## 📚 Reference

### Options

| Option | Effect |
|--------|--------|
| `PATH` | Project to check. Default: the current directory. |
| `--config FILE` | Config file. Default: `bessemer.toml` in the project. |
| `--target-level N` | Level to enforce (1 to 3). Overrides the config file. |
| `--fail-on error\|warn\|never` | When the exit code is 1. Overrides the config file. |
| `--project-type TYPE` | `library`, `cli-tui`, `gui`, `wasm-ui`, `web-api`, or `embedded`. Default: detect. |
| `--format human\|json\|sarif\|markdown` | Format of the report on stdout. Default: `human`. |
| `-o, --output FILE` | Also write a report to a file. Repeat for more files. |
| `--format-file FORMAT` | Format for all `--output` files. Default: from the extension. |
| `--color auto\|always\|never`, `--no-color` | Colour for the human format. |
| `--list-rules`, `--explain ID` | Show the rules, or one rule, and exit. |

Report files never contain colour codes. The tool creates parent folders.

### Exit codes

| Code | Meaning |
|------|---------|
| 0 | The check passes |
| 1 | The gate fails |
| 2 | Tool error: bad path, bad config, or bad arguments |

<details>
<summary>JSON schema (version 1)</summary>

```json
{
  "schema_version": 1,
  "project": { "path": ".", "project_type": "cli-tui" },
  "level_reached": 1,
  "target_level": 2,
  "scores": [ { "tier": 1, "passed": 12, "total": 13, "percent": 92.3 } ],
  "gate": { "passed": false, "reason": "..." },
  "findings": [
    {
      "id": "ci/actions-pinned",
      "tier": 2,
      "severity": "error",
      "status": "fail",
      "message": "action not pinned to a full commit SHA: actions/checkout@v4",
      "fix": "Replace the tag with the 40-character commit SHA ...",
      "guide_url": "https://github.com/kerryhatcher/rusty-dev/blob/main/ci-cd.md",
      "path": ".github/workflows/ci.yml",
      "line": 12
    }
  ],
  "summary": { "passed": 30, "failed": 3, "skipped": 2, "exempt": 0,
               "errors": 2, "warnings": 1, "infos": 0 }
}
```

`status` is `pass`, `fail`, `skipped`, or `exempt`. `severity` is `error`,
`warn`, or `info`. `path` and `line` can be `null`.

</details>

## 🚧 Limits

- The tool checks the files in the folder that you give it. For a crate in a
  subfolder of a git repository, it also looks in the repository root (the
  nearest parent with a `.git` entry) for repository-level files: workflows,
  `SECURITY.md`, `LICENSE`, `CODEOWNERS`, Dependabot config, `.gitignore`,
  `deny.toml`, `supply-chain/config.toml`, and `release-plz.toml`. A copy in the
  crate folder wins, even when it cannot be read: the read error is reported and
  the repository copy is not used. Anchored `.gitignore` patterns count
  relative to the `.gitignore` that holds them, so a root `/target` does not
  cover a nested crate's `target` folder, but `target/` does. Paths in findings stay relative to the crate folder, for
  example `../../deny.toml`. `Cargo.lock` is still read only from the crate
  folder.
- Inside a git repository, workflows load only from the repository root's
  `.github/workflows`. A crate's own `.github/workflows` folder is ignored.
  Outside a git repository, the crate folder is the root.
- It cannot see GitHub settings, such as branch rules or private vulnerability
  reporting. These checks are not in the rule list.
- Keyword checks, such as "a workflow mentions `sbom`", show that a control is
  present. They do not show that it works.

## 💬 Support

- **Questions and bugs:** open an
  [issue](https://github.com/kerryhatcher/rusty-dev/issues) and say that it is
  about `bessemer`. Include `bessemer --version`, your operating system, and the
  command that you ran.
- **A rule is wrong for your project:** open an issue with the rule ID, or
  [exempt or tune the rule](#tune-it-with-a-config-file) in `bessemer.toml`.
- **A security problem:** do not use an issue. See [SECURITY.md](SECURITY.md).

## 🤝 Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) shows how to
build the tool, run the checks, add a rule, and send a pull request. Please
read the [Code of Conduct](CODE_OF_CONDUCT.md).

## 🔒 Security

The tool reads files from projects that you do not control, so security
reports are important. Do not open a public issue. Follow
[SECURITY.md](SECURITY.md).

## 📄 License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Unless you state otherwise, any contribution that you submit for inclusion in this crate is under the same dual license, with no additional terms.

## 🙏 Acknowledgements

- The [rusty-dev guides](https://github.com/kerryhatcher/rusty-dev) that every
  rule comes from.
- [Henry Bessemer](https://en.wikipedia.org/wiki/Henry_Bessemer), for the
  name.
- The crates that do the hard parts: [clap](https://crates.io/crates/clap),
  [serde](https://crates.io/crates/serde),
  [toml](https://crates.io/crates/toml),
  [saphyr](https://github.com/saphyr-rs/saphyr),
  [owo-colors](https://crates.io/crates/owo-colors),
  [insta](https://crates.io/crates/insta), and
  [assert_cmd](https://crates.io/crates/assert_cmd).

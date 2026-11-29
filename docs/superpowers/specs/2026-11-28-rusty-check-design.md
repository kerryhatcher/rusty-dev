# rusty-check design

## Intent

`rusty-check` is a CLI that checks a Rust project against the rusty-dev guides.
It runs without AI tokens and without network access. It answers one question:
how mature is this project, and what must change to reach the next level?

Three users need it:

- **A person** who audits a project and wants a readable report.
- **An AI agent** that needs structured findings with a fix pointer for each.
- **A CI job** that must warn or fail, based on the maturity level the repo
  maintainer chooses to enforce.

## Goals

- Read project files only. Never run `cargo` or any other tool. Results are
  fast and the same on every run.
- Give each rule an ID, a tier, a severity, a message, a fix hint, and a link
  to the guide section it comes from.
- Compute a maturity level (L1, L2, L3) and a percentage score for each tier.
- Output formats: `human` (colour, terminal), `json` (stable schema), `sarif`.
- Write a report to a file in any supported format with `--output <path>`.
  Multiple `--output` flags are allowed. The format comes from `--format-file`
  or the file extension (`.json`, `.sarif`, `.md`, `.txt`).
- Gate CI with an exit code from a config file `rusty-check.toml`.

## Non-goals

- Running `clippy`, `cargo-deny`, tests, or any other tool.
- Auto-fix. The tool reports only.
- Checking the quality of the project's Rust source code.
- Network checks, such as GitHub repository settings or branch rules. Rules
  that need them are listed as `skipped`, not as failures.

## Anti-goals

- A tool that gives different results on two machines.
- A report that an agent cannot parse without guessing.
- A rule set that a maintainer cannot tune.

## Approaches considered

| Approach | Trade-off |
|----------|-----------|
| A. Fixed maturity ladder | Simple, but cannot be tuned per rule |
| B. Per-rule severity only | Flexible, but gives no quick maturity answer |
| **C. Tiers plus per-rule overrides** | **Chosen.** One answer for the level, full control per rule |

## Design

### Location and layout

The crate is at `tools/rusty-check/`. It is a standalone package (not a
workspace member of anything else), edition 2024, and it follows the repo
guides itself (lint tables, `unsafe_code = "forbid"`, lib + thin bin split).

```
tools/rusty-check/
  Cargo.toml  rust-toolchain.toml  README.md
  src/main.rs          thin entry point
  src/lib.rs
  src/cli.rs           clap arguments
  src/config.rs        rusty-check.toml
  src/project.rs       project model and type detection
  src/rule.rs          Rule trait, Finding, Severity, Tier
  src/rules/           one module per area
  src/report/          model, human, json, sarif, markdown
  tests/               fixture projects and snapshot tests
```

### Rules

A rule is a Rust type with: `id` (for example `cargo/edition-2024`), `tier`,
`default severity`, `applies_to` (project types), `guide` link, and a `check`
function that returns `Pass`, `Fail(message, fix)`, or `Skipped(reason)`.

Areas: `cargo` (metadata, edition, rust-version, lints, workspace lints),
`toolchain`, `ci` (workflows: SHA pins, permissions, triggers, `--locked`,
MSRV job), `supply-chain` (`deny.toml`, `supply-chain/`, Dependabot, cooldown),
`governance` (`SECURITY.md`, licenses, `CODEOWNERS`, PR title workflow),
`release` (release-plz, Trusted Publishing, checksum, SBOM, provenance),
`testing` (nextest, tests directory), `local-dev` (`justfile`, `AGENTS.md`),
and type-specific areas (`cli`, `gui`, `wasm`, `web-api`, `embedded`).

Tiers: **L1 Baseline** (a safe, compiling, linted crate), **L2 Hardened**
(locked supply chain, pinned CI, MSRV), **L3 Enterprise** (vet, provenance,
SBOM, governance). The builder assigns each rule to a tier from the guides.
The first draft of the catalogue is part of the plan and is reviewed in the PR.

### Project model

Read `Cargo.toml` (package or virtual workspace, with members), workspace
lints, `rust-toolchain.toml`, `.cargo/config.toml`, and the standard files.
Parse workflow YAML. Detect the project type from dependencies and targets
(`clap`/`ratatui` = cli-tui, `tauri`/`iced`/`egui` = gui, `leptos`/`dioxus` =
wasm, `axum` = web-api, `no_std` + HAL = embedded). `--project-type` overrides.

### Config: `rusty-check.toml`

```toml
target-level = 2          # 1..3; default 1
fail-on = "error"         # "error" | "warn" | "never"
project-type = "auto"

[rules]
"supply-chain/vet" = "off"           # off | info | warn | error
"ci/msrv-job" = "warn"

[exempt]
"governance/codeowners" = "solo maintainer"   # reason is required
```

Severity rules: a rule at or below `target-level` uses its configured severity
(default `error`). A rule above `target-level` is `info` (advisory) unless the
config raises it. Exempt rules are reported as `exempt` with the reason, and do
not count in scores. A missing config file means defaults. `--config <path>`
chooses another file; `--target-level` and `--fail-on` override the file.

### Output

- **Human:** header (project, type, level reached, target), score per tier,
  findings grouped by tier with fix hints, summary line. Respects `NO_COLOR`
  and non-TTY output.
- **JSON:** `{ "schema_version": 1, "project": {...}, "level_reached": n,
  "target_level": n, "scores": {...}, "gate": {"passed": bool, "reason": "..."},
  "findings": [ {id, tier, severity, status, message, fix, guide_url, path,
  line} ], "summary": {...} }`. The schema is documented and tested by snapshot.
- **SARIF 2.1.0:** for GitHub code scanning.
- **Markdown file report:** the human report without colour, for committing or
  posting to a PR.
- Stdout carries the report. Diagnostics go to stderr. With `--output`, the
  tool writes the file and still prints to stdout in `--format`.

### Exit codes

`0` pass, `1` gate failed, `2` tool error (bad config, unreadable path).

### Testing

Unit tests for each rule against small fixture directories (one passing and one
failing case). Snapshot tests (`insta`) for the human, JSON, SARIF, and Markdown
output. Integration tests with `assert_cmd` for exit codes, config precedence,
and `--output`. A fixture of this repo's own scaffolding guide template must
reach L3.

## Left to the builder

- The exact rule list and tier for each rule, taken from the guides.
- Crate choices for YAML parsing and colour output.
- Wording of messages and fix hints (follow ASD-STE100 style as the repo does).
- Whether to add a CI workflow for the tool (propose it in the plan).

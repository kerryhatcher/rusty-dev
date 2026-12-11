# Bessemer Reference

The workflow, `bessemer.toml` example, severity rules, and CI job for `bessemer`. The summary is in `SKILL.md`.

`bessemer` checks a project against these standards. It reads files only. It does not run `cargo`, use the network, or use AI tokens. It reports a maturity level and gives a fix and a guide link for each gap.

| Level | Meaning |
|-------|---------|
| L1 Baseline | Safe, linted, tested crate with a `justfile`, a license, and a security policy |
| L2 Hardened | Locked supply chain, pinned CI actions, MSRV job, `cargo-deny`, Dependabot cooldown |
| L3 Enterprise | `cargo-vet`, Trusted Publishing, SBOM, provenance, `CODEOWNERS` |

Check the [release page](https://github.com/kerryhatcher/rusty-dev/releases) for prebuilt archives and installers. To build from source, use Rust 1.96 or later and check the installed version:

```bash
cargo install bessemer --locked
bessemer --version
```

Run it from the repository root. Findings for files above the folder that you check are reported as missing.

```bash
bessemer                          # report in the terminal; level 1 is the default target
bessemer --target-level 2         # exit code 1 if a level 1 or 2 rule fails
bessemer --explain ci/actions-pinned   # what one rule checks, with its guide link
bessemer --list-rules             # all rule IDs, tiers, and project types
```

Exit codes: `0` the check passes, `1` the gate fails, `2` tool error (bad path, config, or arguments).

## Fix the findings as an agent

1. Read the failed findings as JSON. Each one has `id`, `severity`, `message`, `fix`, `path`, `line`, and `guide_url`:

   ```bash
   bessemer --target-level 2 --format json \
     | jq '.findings[] | select(.status == "fail") | {id, severity, fix, path, line, guide_url}'
   ```

2. Fix L1 findings first, then L2, then L3. Open `guide_url` for the exact setup. Use the `fix` text as the instruction.
3. Run `bessemer` again. Repeat until the gate passes at the level that the maintainer chose.
4. Do not hide a failing rule. Do not set a rule to `off` or add an `[exempt]` entry in `bessemer.toml` unless the user agrees. An exemption needs a written reason.

Rules for one project type (CLI/TUI, GUI, WebAssembly, web API, embedded) run only for that type. The tool detects the type from the dependencies. Use `--project-type` to override it.

## Set the level for CI

Create `bessemer.toml` in the project root. Command-line options override it.

```toml
target-level = 2          # enforce Baseline and Hardened
fail-on = "error"         # "error", "warn", or "never"

[rules]
"ci/msrv-job" = "warn"    # off, info, warn, or error. A failing MSRV job is now only a warning.

[exempt]
"governance/codeowners" = "Solo maintainer"   # a reason is required
```

By default, a rule at or below `target-level` has severity `error`, and a rule above it has severity `info`: it shows in the report but does not fail the check. A `[rules]` entry replaces that default in either direction. With `fail-on = "error"`, a rule that you set to `warn` or `off` does not fail the gate.

Add it as a CI job. Do not pass `--target-level` in CI: a command-line value replaces the level in `bessemer.toml`. The job must check out the repository first, because `bessemer` reads the files in the working folder. Run it from the repository root, because SARIF paths are relative to the folder that you check. Keep `permissions: contents: read` at the top of the workflow (the `ci/permissions-read` rule reads only top-level permissions) and give the job `security-events: write`. Add `actions: read` for a private repository. The repository must have code scanning enabled. Pin each action to a full commit SHA, because the `ci/actions-pinned` rule fails on a tag. Check for newer releases and update the SHAs when you copy the job. Save the reports so that people and agents can read them:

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
      - uses: github/codeql-action/upload-sarif@819595899d1cfe1cc8699600736abce75d59edb3 # v4.39.6
        if: always() && github.event_name != 'merge_group'   # the pull request run already uploaded it
        with:
          sarif_file: bessemer.sarif
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: always()
        with:
          name: bessemer-report
          path: bessemer.md
```

Keyword checks show that a control is present, not that it works. The tool cannot see GitHub settings, such as branch rules. Source and full options: [`tools/bessemer`](https://github.com/kerryhatcher/rusty-dev/tree/main/tools/bessemer).

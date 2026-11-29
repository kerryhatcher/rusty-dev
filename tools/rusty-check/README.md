# rusty-check

`rusty-check` checks a Rust project against the
[rusty-dev](../../README.md) guides. It reads project files only. It does not
run `cargo` or any other tool, and it does not use the network. Two runs on
the same files give the same result.

It answers two questions: how mature is the project, and what must change to
reach the next level?

## Maturity levels

| Level | Name | Meaning |
|-------|------|---------|
| L1 | Baseline | A safe, linted, tested crate with a `justfile`, license, and security policy |
| L2 | Hardened | Locked supply chain, pinned CI actions, MSRV job, `cargo-deny`, Dependabot cooldown |
| L3 | Enterprise | `cargo-vet`, Trusted Publishing, SBOM, provenance, `CODEOWNERS`, dual license |

The tool reaches level N when every rule of levels 1 to N passes.
Rules for one project type (CLI/TUI, GUI, WASM UI, web API, embedded) run only
for that type. The tool detects the type from the dependencies.

## Install and run

```bash
cargo install --path tools/rusty-check --locked
rusty-check                    # check the current directory
rusty-check path/to/project --target-level 2
rusty-check --list-rules       # show all rules
rusty-check --explain ci/actions-pinned
```

## Output

| Option | Effect |
|--------|--------|
| `--format human\|json\|sarif\|markdown` | Format of the report on stdout. Default: `human`. |
| `-o, --output FILE` | Also write a report to a file. Repeat the option for more files. |
| `--format-file FORMAT` | Format for all `--output` files. Default: from the extension (`.json`, `.sarif`, `.md`; other = plain text). |
| `--color auto\|always\|never`, `--no-color` | Colour for the human format. `auto` uses colour only on a terminal when `NO_COLOR` is not set. |

Example for a CI job: print a readable report and keep both files.

```bash
rusty-check --target-level 2 -o rusty-check.json -o rusty-check.md
```

Files never contain colour codes. Parent directories are created.

### JSON schema (version 1)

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
  "summary": { "passed": 30, "failed": 3, "skipped": 2, "exempt": 0, "errors": 2, "warnings": 1, "infos": 0 }
}
```

`status` is `pass`, `fail`, `skipped`, or `exempt`. `severity` is `error`,
`warn`, or `info`. `path` and `line` can be `null`. AI agents can read
`findings` where `status` is `fail`, and use `fix` and `guide_url` to act.

## Configuration

Create `rusty-check.toml` in the project root (see
[`rusty-check.example.toml`](rusty-check.example.toml)), or use `--config FILE`.
Command-line options override the file.

- `target-level` (1 to 3, default 1): the level to enforce.
- `fail-on` (`error`, `warn`, or `never`, default `error`): which failures give exit code 1.
- `[rules]`: set a rule to `off`, `info`, `warn`, or `error`.
- `[exempt]`: exempt a rule. The reason is required. Exempt rules do not count in scores.

A rule at or below `target-level` has severity `error` unless you change it.
A rule above `target-level` has severity `info`: it shows in the report but
does not fail the check.

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | The check passes |
| 1 | The gate fails |
| 2 | Tool error: bad path, bad config, or bad arguments |

## Use in GitHub Actions

```yaml
- run: cargo install --path tools/rusty-check --locked
- run: rusty-check --target-level 2 --format sarif -o rusty-check.sarif -o rusty-check.md
- uses: github/codeql-action/upload-sarif@<full commit SHA>
  if: always()
  with:
    sarif_file: rusty-check.sarif
```

## Limits

- The tool checks files in the directory you give it. For a crate in a
  subdirectory of a larger repository, run it on the repository root, or
  repository-level files (CI, `SECURITY.md`, `LICENSE`) are reported as missing.
- It cannot see GitHub settings (branch rules, private vulnerability reporting).
  These checks are not in the catalogue.
- Keyword checks (for example "a workflow mentions `sbom`") show that a control
  is present. They do not show that it works.

## Add a rule

1. Add a function `fn my_rule(p: &Project) -> Outcome` to the module for its area in `src/rules/`.
2. Register it in that module's `rules()` with an ID (`area/name`), a tier, and the guide file.
3. Write a test for a passing and a failing project.
4. Run `cargo test --locked` and `cargo clippy --all-targets --locked -- -D warnings`.

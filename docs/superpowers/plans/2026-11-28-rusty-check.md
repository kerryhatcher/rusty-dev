# rusty-check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build `tools/rusty-check`, a file-reading CLI that scores a Rust project's maturity (L1-L3) against the rusty-dev guides and gates CI from a config file.

**Architecture:** A lib crate loads a `Project` model from disk, runs a registry of `Rule` objects against it, resolves each result into a `Finding` using `Config`, then computes a `Report` (levels, scores, gate). Renderers (human, json, sarif, markdown) are pure functions of `Report`. The binary only parses arguments and sets the exit code.

**Tech Stack:** Rust edition 2024, `clap` (derive), `serde`/`serde_json`, `toml`, `serde_yaml_ng`, `owo-colors`, `thiserror`; tests with `insta`, `assert_cmd`, `tempfile`.

**Spec:** `docs/superpowers/specs/2026-11-28-rusty-check-design.md`

## Global Constraints

- Crate path `tools/rusty-check/`; package name `rusty-check`; binary name `rusty-check`.
- `edition = "2024"`, `rust-version` declared, `[lints.rust] unsafe_code = "forbid"`, clippy `all` + `pedantic` at warn, `#[expect(..., reason)]` instead of `#[allow]`.
- Lib + thin bin split: logic in `src/lib.rs`, `src/main.rs` only parses args and exits.
- Read files only. Never spawn `cargo` or any other process. No network.
- Tiers: L1 Baseline, L2 Hardened, L3 Enterprise. Severities: `off | info | warn | error`. Statuses: `pass | fail | skipped | exempt`.
- Rule IDs have the form `area/name` (for example `cargo/edition-2024`).
- Exit codes: `0` pass, `1` gate failed, `2` tool error.
- JSON `schema_version` is `1`. SARIF version is `2.1.0`.
- Config file `rusty-check.toml`; keys `target-level` (1..3, default 1), `fail-on` (`error|warn|never`, default `error`), `project-type` (default `auto`), `[rules]`, `[exempt]` (reason string required).
- Respect `NO_COLOR` and non-TTY (no colour). Report on stdout, diagnostics on stderr.
- User-facing message and fix text follows ASD-STE100 style (short, active, one instruction per sentence).
- Run before every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (in `tools/rusty-check/`).
- Conventional Commits for commit messages.

## Review Focus

- Virtual workspace (no `[package]`) with members: rules must check the root and each member, not crash. Test in Task 2.
- Missing or malformed files (invalid TOML, empty YAML workflow, non-UTF-8): produce a `fail` finding or exit `2`, never a panic. Test in Tasks 2 and 5.
- Path argument that does not exist or is not a Rust project: exit `2` with a clear stderr message. Test in Task 10.
- `target-level` outside 1..3 or an unknown rule ID in `[rules]`/`[exempt]`: exit `2` naming the bad value. Test in Task 3.
- An `[exempt]` entry without a reason: exit `2`. Test in Task 3.
- Workflow `uses:` for local actions (`./.github/actions/x`) and `docker://` must not fail the SHA-pin rule. Test in Task 5.

---

### Task 1: Scaffold crate and core types

**Files:**
- Create: `tools/rusty-check/Cargo.toml`, `rust-toolchain.toml`, `.gitignore` (ignore `target/`), `src/main.rs`, `src/lib.rs`, `src/rule.rs`, `README.md` (stub)
- Test: `tools/rusty-check/src/rule.rs` (unit tests)

**Interfaces:**
- Produces (in `rule.rs`):
  - `enum Tier { L1, L2, L3 }` with `fn number(self) -> u8`, `Ord`, `Serialize` as `1|2|3`.
  - `enum Severity { Off, Info, Warn, Error }` (ordered, `Serialize`/`Deserialize` lowercase).
  - `enum Status { Pass, Fail, Skipped, Exempt }` (lowercase serde).
  - `enum Outcome { Pass, Fail { message: String, fix: String, path: Option<PathBuf>, line: Option<u32> }, Skipped(String) }`.
  - `enum ProjectType { Library, CliTui, Gui, WasmUi, WebApi, Embedded }` with `Deserialize` kebab-case.
  - `trait Rule { fn id(&self) -> &'static str; fn tier(&self) -> Tier; fn default_severity(&self) -> Severity; fn applies_to(&self) -> &'static [ProjectType]` (empty slice = all)`; fn guide(&self) -> &'static str; fn check(&self, project: &Project) -> Outcome; }`
  - `struct Finding { id, tier, severity, status, message, fix, guide_url, path, line }`.

- [ ] **Step 1: Write failing tests** `tier_orders_l1_below_l3` (`Tier::L1 < Tier::L3`, `Tier::L2.number() == 2`) and `severity_deserializes_lowercase` (`"warn"` parses to `Severity::Warn`, `"bogus"` errors).
- [ ] **Step 2: Run** `cargo test --locked` in `tools/rusty-check`. Expected: FAIL (crate does not exist).
- [ ] **Step 3: Create the crate** with `Cargo.toml` (metadata, lint tables from the rust-dev skill, dependencies listed in Tech Stack), `rust-toolchain.toml` pinning stable with `rustfmt` and `clippy`, a `main.rs` that calls `rusty_check::run()` stub returning `ExitCode::SUCCESS`, and the types above. `Project` is declared in `project.rs` as an empty struct for now (`pub struct Project;`) so the trait compiles.
- [ ] **Step 4: Run** `cargo test --locked`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): scaffold crate and core rule types`.

### Task 2: Project model and type detection

**Files:**
- Create: `src/project.rs`
- Test: `src/project.rs` unit tests using `tempfile`

**Interfaces:**
- Consumes: `ProjectType` (Task 1).
- Produces:
  - `struct Project { root: PathBuf, manifest: Option<toml::Table>, members: Vec<Member>, toolchain: Option<toml::Table>, cargo_config: Option<toml::Table>, workflows: Vec<Workflow>, project_type: ProjectType, parse_errors: Vec<(PathBuf, String)> }`
  - `struct Member { dir: PathBuf, manifest: toml::Table }`
  - `struct Workflow { path: PathBuf, doc: serde_yaml_ng::Value, text: String }`
  - `Project::load(root: &Path, type_override: Option<ProjectType>) -> Result<Project, LoadError>` (`LoadError` = `thiserror` enum: `NotFound`, `NoManifest`).
  - `Project::exists(&self, rel: &str) -> bool`, `Project::read(&self, rel: &str) -> Option<String>`.
  - `fn detect_type(manifest: &toml::Table, members: &[Member]) -> ProjectType`.

- [ ] **Step 1: Write failing tests:** `loads_package_manifest`; `loads_virtual_workspace_members` (root has `[workspace] members = ["a"]`, `a/Cargo.toml` exists, `members.len() == 1`); `invalid_toml_is_recorded_not_fatal` (`parse_errors` has the path, `load` returns `Ok`); `missing_dir_is_not_found`; `no_cargo_toml_is_no_manifest`; `detects_types` table test: `clap`->CliTui, `ratatui`->CliTui, `tauri`/`iced`/`eframe`->Gui, `leptos`/`dioxus`/`yew`->WasmUi, `axum`->WebApi, `embedded-hal`/`esp-hal`/`cortex-m`->Embedded, none->Library; override wins.
- [ ] **Step 2: Run** `cargo test --locked project::`. Expected: FAIL.
- [ ] **Step 3: Implement** the model. Workflows are every `*.yml`/`*.yaml` under `.github/workflows`; a YAML parse failure goes to `parse_errors`. Type detection scans `[dependencies]` of root and members; first match in the order Embedded, Gui, WasmUi, WebApi, CliTui wins.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): load project model and detect project type`.

### Task 3: Config, resolution, scoring, and gate

**Files:**
- Create: `src/config.rs`, `src/engine.rs`, `src/report/mod.rs` (the `Report` model only)
- Test: unit tests in each file

**Interfaces:**
- Consumes: `Rule`, `Outcome`, `Finding`, `Severity`, `Tier`, `Project` (Tasks 1-2).
- Produces:
  - `struct Config { target_level: u8, fail_on: FailOn, project_type: Option<ProjectType>, rules: BTreeMap<String, Severity>, exempt: BTreeMap<String, String> }`, `enum FailOn { Error, Warn, Never }`.
  - `Config::load(path: &Path) -> Result<Config, ConfigError>`, `Config::default()`, `Config::validate(&self, known_ids: &[&str]) -> Result<(), ConfigError>`.
  - `fn evaluate(project: &Project, rules: &[Box<dyn Rule>], config: &Config) -> Report`.
  - `struct Report { schema_version: u32, project: ProjectInfo, level_reached: u8, target_level: u8, scores: [TierScore; 3], gate: Gate, findings: Vec<Finding>, summary: Summary }`, `struct TierScore { tier: Tier, passed: u32, total: u32, percent: f64 }`, `struct Gate { passed: bool, reason: String }`.

Resolution rules (from the spec): a rule skipped by `applies_to` is omitted; `[exempt]` -> status `exempt`, excluded from scores; severity = `[rules]` value if set, else `default_severity` if tier <= `target_level`, else `Info`. Severity `Off` omits the rule. `level_reached` = highest N such that every non-exempt, non-skipped rule of tiers <= N passes (0 if L1 fails). Gate fails when any failed finding has severity `Error` (`fail-on=error`) or `Warn`/`Error` (`fail-on=warn`), or `level_reached < target_level`; `Never` always passes.

- [ ] **Step 1: Write failing tests** using stub rules: `above_target_rules_are_info`; `rules_override_sets_severity`; `off_omits_rule`; `exempt_excluded_from_scores`; `level_reached_requires_all_lower_tiers`; `gate_fails_when_below_target`; `gate_fail_on_warn`; `fail_on_never_always_passes`; `config_rejects_level_4`; `config_rejects_unknown_rule_id`; `config_rejects_exempt_without_reason` (empty string); `config_defaults_when_file_missing_is_caller_choice` (`Config::default().target_level == 1`).
- [ ] **Step 2: Run** `cargo test --locked`. Expected: FAIL.
- [ ] **Step 3: Implement** with the resolution rules above; `ConfigError` is a `thiserror` enum naming the bad key or value.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add config, scoring, and gate logic`.

### Task 4: Cargo and toolchain rules

**Files:**
- Create: `src/rules/mod.rs` (`pub fn all() -> Vec<Box<dyn Rule>>`), `src/rules/cargo.rs`, `src/rules/toolchain.rs`, `tests/fixtures/` helper `tests/common/mod.rs` (`fn project(files: &[(&str, &str)]) -> (TempDir, Project)`)
- Test: `src/rules/cargo.rs`, `src/rules/toolchain.rs`

**Interfaces:**
- Consumes: `Rule`, `Project`. Produces: rule structs registered in `rules::all()`.

Initial catalogue (id: tier; passes when):
- `cargo/edition-2024` L1: `package.edition == "2024"` in the root or in every member.
- `cargo/rust-version` L1: `package.rust-version` set.
- `cargo/metadata` L1: `description`, `license`, `repository` set (message lists the missing keys).
- `cargo/license-dual` L3: `license == "MIT OR Apache-2.0"`.
- `cargo/forbid-unsafe` L1: `lints.rust.unsafe_code` is `forbid` or `deny`.
- `cargo/clippy-lints` L1: `lints.clippy.all` and `pedantic` present.
- `cargo/workspace-lints` L1: for a workspace, `[workspace.lints]` exists and each member has `lints.workspace = true` (skipped for a single package).
- `cargo/resolver-3` L2: virtual workspace sets `resolver = "3"` (skipped otherwise).
- `cargo/release-overflow-checks` L3: skipped unless project type is Embedded or a security-sensitive flag is absent; implement as pass-through `Skipped("not checked")` is NOT allowed. Drop this rule.
- `toolchain/pinned` L2: `rust-toolchain.toml` has `toolchain.channel`, `components` containing `rustfmt` and `clippy`.
- `toolchain/lockfile` L1: `Cargo.lock` exists (skipped for library-only crates with no `[[bin]]` and no workspace bin; fail otherwise).

- [ ] **Step 1: Write failing tests**: for each rule above one `*_passes` and one `*_fails` test using `tests/common::project`. The fail test asserts the `fix` text is non-empty and `message` names the key. Also `workspace_rules_check_every_member` (one bad member fails `cargo/edition-2024` and the message names it).
- [ ] **Step 2: Run** `cargo test --locked rules::`. Expected: FAIL.
- [ ] **Step 3: Implement** each rule as a unit struct implementing `Rule`; `guide()` returns the GitHub Pages or repo URL of the matching guide (`scaffolding.md`, `msrv.md`, ...). Use a shared helper `fn all_manifests(p: &Project) -> Vec<(&Path, &toml::Table)>`.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add cargo and toolchain rules`.

### Task 5: CI workflow rules

**Files:**
- Create: `src/rules/ci.rs`
- Test: unit tests in `src/rules/ci.rs`

**Interfaces:**
- Consumes: `Project.workflows`. Produces rules registered in `rules::all()`.

Catalogue:
- `ci/workflow-exists` L1: at least one workflow runs on `pull_request`.
- `ci/locked-flag` L2: every `cargo build|test|clippy|nextest|doc` command in `run:` steps contains `--locked` (finding carries path and line of the first offender).
- `ci/actions-pinned` L2: each `uses:` is `owner/repo@<40 hex>` (ignores `./` and `docker://`).
- `ci/permissions-read` L2: top-level `permissions` exists and does not grant `write`.
- `ci/persist-credentials` L2: each `actions/checkout` step sets `persist-credentials: false`.
- `ci/merge-group` L2: some workflow has the `merge_group` trigger.
- `ci/msrv-job` L2: some job name or step references `msrv` or a toolchain taken from `rust-version`.
- `ci/pr-title` L2: a workflow references `pr-title` or `action-semantic-pull-request`.
- `ci/semver-checks` L3: `cargo-semver-checks` referenced (applies to Library only).
- `ci/scheduled` L3: a workflow has a `schedule` trigger.

- [ ] **Step 1: Write failing tests**: `actions_pinned_passes_on_sha`, `actions_pinned_fails_on_tag_and_reports_line`, `actions_pinned_ignores_local_and_docker`, `locked_flag_fails_when_missing`, `permissions_write_fails`, `checkout_without_persist_credentials_fails`, `empty_workflow_directory_fails_workflow_exists`, `unparseable_yaml_gives_fail_not_panic` (from `parse_errors`).
- [ ] **Step 2: Run** `cargo test --locked rules::ci`. Expected: FAIL.
- [ ] **Step 3: Implement** using `Workflow.doc` for structure and `Workflow.text` to find the line number of the offending string. YAML `on:` may parse as the boolean key `true`; handle both.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add CI workflow rules`.

### Task 6: Supply chain, governance, release, testing, and local-dev rules

**Files:**
- Create: `src/rules/supply_chain.rs`, `governance.rs`, `release.rs`, `testing.rs`, `local_dev.rs`
- Test: unit tests in each file

**Interfaces:** same pattern as Task 4.

Catalogue:
- `supply-chain/deny-toml` L2: `deny.toml` exists with `[advisories]`, `[licenses]`, `[bans]`, `[sources]`.
- `supply-chain/min-publish-age` L2: `.cargo/config.toml` has `global-min-publish-age`.
- `supply-chain/dependabot` L2: `.github/dependabot.yml` exists and has `cooldown`.
- `supply-chain/vet` L3: `supply-chain/config.toml` exists.
- `supply-chain/audit-in-ci` L2: some workflow text contains `cargo audit` or `cargo deny`.
- `governance/security-policy` L1: `SECURITY.md` exists.
- `governance/licenses` L1: `LICENSE*` file exists; L3 variant folded into `cargo/license-dual` plus `governance/license-files`: `LICENSE-MIT` and `LICENSE-APACHE` both exist.
- `governance/codeowners` L3: `CODEOWNERS` in root, `.github/`, or `docs/`.
- `release/release-plz` L3: `release-plz.toml` or workflow text references `release-plz`.
- `release/trusted-publishing` L3: a workflow has `id-token: write` and no `CARGO_REGISTRY_TOKEN` secret reference.
- `release/provenance` L3: workflow text references `attest-build-provenance` or `slsa`.
- `release/sbom` L3: workflow text references `sbom` (case-insensitive).
- `testing/nextest` L2: `.config/nextest.toml` exists or workflow/justfile text references `nextest`.
- `testing/tests-dir` L1: `tests/` directory exists or `#[test]` appears in `src` (any file).
- `local-dev/justfile` L1: `justfile` exists with a `ci` recipe.
- `local-dev/agents-md` L2: `AGENTS.md` exists.
- `local-dev/gitignore-target` L1: `.gitignore` lists `target`.

- [ ] **Step 1: Write failing tests**: one pass and one fail per rule (table-driven where the shape repeats), plus `trusted_publishing_fails_when_token_secret_used`.
- [ ] **Step 2: Run** `cargo test --locked rules::`. Expected: FAIL.
- [ ] **Step 3: Implement** and register in `rules::all()`.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add supply-chain, governance, release, testing, and local-dev rules`.

### Task 7: Project-type rules

**Files:**
- Create: `src/rules/app_types.rs`
- Test: unit tests in the same file

**Interfaces:** `Rule::applies_to` returns the single matching `ProjectType`.

Catalogue (from `cli-tui.md`, `desktop-gui.md`, `web-ui-wasm.md`, `web-api.md`, `embedded.md`; read each guide and confirm before coding):
- `cli/clap-derive` L1 (CliTui): `clap` dependency with the `derive` feature.
- `cli/dist` L3 (CliTui): `dist-workspace.toml` or `[workspace.metadata.dist]` exists.
- `wasm/csp` L2 (WasmUi): a file under the project contains `Content-Security-Policy`.
- `wasm/release-profile` L2 (WasmUi): `[profile.release]` has `opt-level` `"s"` or `"z"`.
- `web-api/error-rfc9457` L2 (WebApi): source or dependencies reference `application/problem+json` or `problem_details`.
- `web-api/sqlx-offline` L2 (WebApi, only when `sqlx` is a dependency): `.sqlx` directory exists.
- `web-api/dockerfile` L2 (WebApi): `Dockerfile` exists.
- `embedded/no-std` L1 (Embedded): `#![no_std]` appears in `src/main.rs` or `src/lib.rs`.
- `embedded/probe-rs` L2 (Embedded): `Embed.toml` or `.cargo/config.toml` runner mentions `probe-rs`.
- `gui/code-signing` L3 (Gui): workflow text references `codesign`, `signtool`, or `notarytool`.

- [ ] **Step 1: Write failing tests** per rule (pass and fail) and `rule_skipped_for_other_project_types` (the engine omits `cli/clap-derive` for a WebApi project).
- [ ] **Step 2: Run** `cargo test --locked rules::app_types`. Expected: FAIL.
- [ ] **Step 3: Implement** and register.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add project-type rules`.

### Task 8: Human, JSON, and Markdown renderers

**Files:**
- Create: `src/report/human.rs`, `src/report/json.rs`, `src/report/markdown.rs`; modify `src/report/mod.rs` to export `render(report: &Report, format: Format, color: bool) -> String` and `enum Format { Human, Json, Sarif, Markdown }`
- Test: `tests/render.rs` with `insta` snapshots from a fixed `Report` built in `tests/common`

**Interfaces:**
- Consumes: `Report` (Task 3). Produces: `render` as above; SARIF arrives in Task 9 (the match arm returns `unimplemented`-free by deferring the variant: add `Sarif` in Task 9).

Human layout: header (project path, type, `Level reached: 2 / target 3`, gate result), one line per tier with bar and `passed/total`, then findings grouped by tier, failed first, each with severity, id, message, `fix:`, `guide:`, optional `path:line`; final summary line. No ANSI when `color` is false. Markdown is the same structure with headings and a findings table.

- [ ] **Step 1: Write failing tests**: `json_matches_snapshot` (parse back with `serde_json::Value` and assert `schema_version == 1`, `gate.passed`, `findings[0].id`); `human_plain_snapshot`; `human_color_contains_ansi_only_when_enabled`; `markdown_snapshot`.
- [ ] **Step 2: Run** `cargo test --locked --test render`. Expected: FAIL.
- [ ] **Step 3: Implement** the renderers. JSON uses `serde_json::to_string_pretty` of `Report` with a trailing newline.
- [ ] **Step 4: Run** and accept reviewed snapshots with `cargo insta review`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): render human, JSON, and Markdown reports`.

### Task 9: SARIF renderer

**Files:**
- Create: `src/report/sarif.rs`; modify `src/report/mod.rs` (add `Format::Sarif`)
- Test: `tests/render.rs`

**Interfaces:** `Format::Sarif` -> SARIF 2.1.0 with `tool.driver.name = "rusty-check"`, one `rules` entry per distinct finding id (`helpUri` = guide URL), one `result` per failed finding (`level`: error->`error`, warn->`warning`, info->`note`; location `artifactLocation.uri` = path or `Cargo.toml` fallback, `region.startLine` when known).

- [ ] **Step 1: Write failing tests**: `sarif_has_version_and_schema`, `sarif_maps_severity_levels`, `sarif_omits_passing_findings`, `sarif_snapshot`.
- [ ] **Step 2: Run** `cargo test --locked --test render sarif`. Expected: FAIL.
- [ ] **Step 3: Implement** using `serde_json::json!`.
- [ ] **Step 4: Run** tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(rusty-check): add SARIF output`.

### Task 10: CLI wiring, outputs, exit codes, docs

**Files:**
- Create: `src/cli.rs`, `tests/cli.rs`, `tests/fixtures/good-l3/` and `tests/fixtures/bad-l0/` (minimal project trees), `tools/rusty-check/README.md` (full), `rusty-check.example.toml`
- Modify: `src/lib.rs` (`pub fn run(args: impl Iterator<Item = OsString>) -> ExitCode`), `src/main.rs`, repo `README.md` (add a "Checker tool" section linking to the tool README)

**Interfaces:**
- CLI: `rusty-check [PATH=.] [--config FILE] [--target-level N] [--fail-on error|warn|never] [--project-type T] [--format human|json|sarif|markdown] [--output FILE]... [--format-file FMT] [--no-color] [--list-rules] [--explain ID]`.
- `--output` format: from `--format-file` if given (applies to all), else from the extension (`.json`, `.sarif`, `.md`, anything else = human without colour). Parent directories of the output path are created.
- `--list-rules` prints id, tier, default severity, applies-to. `--explain ID` prints guide URL and the rule's fix text.
- Config discovery: `--config`, else `<PATH>/rusty-check.toml` if present, else defaults. CLI flags override the file.

- [ ] **Step 1: Write failing tests** in `tests/cli.rs` with `assert_cmd`: `passes_on_good_fixture_at_level_3` (exit 0); `fails_below_target_level` (bad fixture, `--target-level 1`, exit 1); `fail_on_never_exits_zero`; `json_stdout_is_valid_json_with_schema_version`; `writes_json_and_markdown_files` (two `--output` flags, both files exist, JSON parses); `output_creates_parent_dirs`; `missing_path_exits_2_with_stderr_message`; `non_rust_dir_exits_2`; `bad_config_level_exits_2_naming_value`; `no_color_env_disables_ansi`; `list_rules_includes_cargo_edition_2024`; `explain_unknown_rule_exits_2`; `no_panic_text_in_any_error_output` (stderr never contains `panicked at`).
- [ ] **Step 2: Run** `cargo test --locked --test cli`. Expected: FAIL.
- [ ] **Step 3: Implement** `cli.rs` (clap derive) and `run()`: load config, load project, `rules::all()`, validate config against ids, `evaluate`, render to stdout, write files, map result to exit code. Errors print `error: <message>` to stderr and return exit 2.
- [ ] **Step 4: Run** the full suite plus format and clippy gate from Global Constraints. Expected: all PASS, no warnings.
- [ ] **Step 5: Dogfood.** Run `cargo run --locked -- .` inside `tools/rusty-check` and `cargo run --locked -- ../..` from the tool directory. Fix any rule that is wrong; record in the tool README that the tool's own crate reaches at least L1 (add the missing `justfile`, `SECURITY.md` pointers only if the repo root lacks them; do not weaken rules to pass).
- [ ] **Step 6: Write** the tool README (install, usage, config reference, CI example for GitHub Actions with SARIF upload, JSON schema summary, how to add a rule) and `rusty-check.example.toml`.
- [ ] **Step 7: Commit** `feat(rusty-check): wire CLI, file outputs, exit codes, and docs`.

---

## Self-Review

- **Spec coverage:** goals (file-only, rule metadata, levels/scores, four formats, `--output`, config gate) map to Tasks 1-10; non-goals respected (no process spawn; network rules are not defined). Exempt reasons: Task 3. Skipped status: Task 1 `Outcome::Skipped`, used by Tasks 4-7. SARIF: Task 9. Exit codes: Task 10. Project type detection and override: Tasks 2, 10. Self-fixture reaching L3: Task 10 `good-l3`.
- **Gaps fixed:** `cargo/release-overflow-checks` was ill-defined; it is removed in Task 4 (the implementer must not add it).
- **Type consistency:** `Outcome`, `Finding`, `Report`, `Config`, `Project`, `Format`, `render` signatures are defined once (Tasks 1, 3, 8) and reused by name.
- **Proportion:** the plan lists signatures, rule catalogue, and test names. It does not contain function bodies.

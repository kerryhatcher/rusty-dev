//! Rules for tests.

use std::path::Path;

use super::{any_file, check};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new("testing/tests-dir", Tier::L1, "testing.md", tests_dir),
        FnRule::new("testing/nextest", Tier::L2, "testing.md", nextest),
        FnRule::new("testing/coverage", Tier::L2, "testing.md", coverage),
        FnRule::new(
            "testing/property-tests",
            Tier::L3,
            "testing.md",
            property_tests,
        ),
        FnRule::new("testing/mutation", Tier::L3, "testing.md", mutation),
    ]
}

fn nextest(p: &Project) -> Outcome {
    if p.exists(".config/nextest.toml") {
        return Outcome::Pass;
    }
    let just = p
        .read("justfile")
        .or_else(|| p.read("Justfile"))
        .unwrap_or_default();
    check(
        just.contains("nextest") || p.workflow_text().contains("nextest"),
        "cargo-nextest is not used",
        "Run tests with `cargo nextest run --locked` in the justfile and CI.",
    )
}

fn justfile(p: &Project) -> String {
    p.read("justfile")
        .or_else(|| p.read("Justfile"))
        .unwrap_or_default()
}

/// True when the justfile runs `cargo <subcommand>` as a command.
fn justfile_runs(p: &Project, subcommand: &str) -> bool {
    super::ci::runs_cargo(&justfile(p), subcommand)
}

/// True when an `if:` value is literally false, or, for a scheduled run, compares the
/// event name with an event other than `schedule`. Other expressions might be true.
fn condition_excludes(cond: Option<&saphyr::YamlOwned>, scheduled: bool) -> bool {
    let Some(cond) = cond else { return false };
    if cond.as_bool() == Some(false) {
        return true;
    }
    let Some(text) = cond.as_str() else {
        return false;
    };
    let expr = text
        .trim()
        .trim_start_matches("${{")
        .trim_end_matches("}}")
        .trim();
    if expr == "false" {
        return true;
    }
    if !scheduled {
        return false;
    }
    // Only a complete comparison with one quoted event name counts. A compound
    // expression such as `a == 'x' || a == 'schedule'` might be true.
    let literal = |v: &str| -> Option<String> {
        let v = v.trim();
        let inner = v
            .strip_prefix('\'')
            .and_then(|r| r.strip_suffix('\''))
            .or_else(|| v.strip_prefix('"').and_then(|r| r.strip_suffix('"')))?;
        inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
            .then(|| inner.to_string())
    };
    if let Some(event) = expr.strip_prefix("github.event_name == ") {
        return literal(event).is_some_and(|e| e != "schedule");
    }
    expr.strip_prefix("github.event_name != ")
        .and_then(literal)
        .is_some_and(|e| e == "schedule")
}

/// True when a step that runs `cargo <subcommand>` is not disabled. Jobs and steps with a
/// disabled `if:` do not count. With `scheduled`, neither do those limited to another event.
fn workflow_runs(w: &crate::project::Workflow, subcommand: &str, scheduled: bool) -> bool {
    let Some(jobs) = w
        .doc
        .as_mapping_get("jobs")
        .and_then(saphyr::YamlOwned::as_mapping)
    else {
        return false;
    };
    jobs.values().any(|job| {
        if condition_excludes(job.as_mapping_get("if"), scheduled) {
            return false;
        }
        job.as_mapping_get("steps")
            .and_then(saphyr::YamlOwned::as_sequence)
            .is_some_and(|steps| {
                steps.iter().any(|step| {
                    !condition_excludes(step.as_mapping_get("if"), scheduled)
                        && step
                            .as_mapping_get("run")
                            .and_then(saphyr::YamlOwned::as_str)
                            .is_some_and(|run| super::ci::runs_cargo(run, subcommand))
                })
            })
    })
}

fn coverage(p: &Project) -> Outcome {
    check(
        justfile_runs(p, "llvm-cov")
            || p.workflows
                .iter()
                .any(|w| workflow_runs(w, "llvm-cov", false)),
        "cargo-llvm-cov is not used",
        "Run `cargo llvm-cov nextest --locked` in CI.",
    )
}

fn property_tests(p: &Project) -> Outcome {
    let (workspace, members) = p.property_workspace();
    let workspace_deps = workspace
        .as_ref()
        .and_then(|w| w.get("workspace"))
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table);
    let has_proptest = |deps: &toml::Table| {
        deps.iter().any(|(alias, value)| {
            let inherited = value.get("workspace").and_then(toml::Value::as_bool) == Some(true);
            let effective = if inherited {
                workspace_deps.and_then(|d| d.get(alias))
            } else {
                Some(value)
            };
            effective.is_some_and(|v| {
                v.get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(alias)
                    == "proptest"
            })
        })
    };
    let found = p
        .manifest
        .iter()
        .chain(members.iter().map(|m| &m.manifest))
        .any(|m| {
            m.get("dev-dependencies")
                .and_then(toml::Value::as_table)
                .is_some_and(&has_proptest)
                || m.get("target")
                    .and_then(toml::Value::as_table)
                    .is_some_and(|targets| {
                        targets.values().any(|t| {
                            t.get("dev-dependencies")
                                .and_then(toml::Value::as_table)
                                .is_some_and(&has_proptest)
                        })
                    })
        });
    check(
        found,
        "proptest is not a dev-dependency",
        "Add `proptest` to a member's dev-dependencies.",
    )
}

fn mutation(p: &Project) -> Outcome {
    let scheduled = p.workflows.iter().any(|w| {
        super::ci::triggers(w).iter().any(|t| t == "schedule") && workflow_runs(w, "mutants", true)
    });
    check(
        p.exists(".cargo/mutants.toml") || justfile_runs(p, "mutants") || scheduled,
        "cargo-mutants is not configured",
        "Run `cargo mutants` in a justfile or scheduled workflow, or add `.cargo/mutants.toml`.",
    )
}

pub(crate) fn rs_has_tests(dir: &Path, depth: u32) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for e in rd.filter_map(Result::ok) {
        let Ok(kind) = e.file_type() else { continue };
        let path = e.path();
        if kind.is_dir() {
            let name = e.file_name().to_string_lossy().into_owned();
            if depth > 0
                && !matches!(name.as_str(), "target" | ".git")
                && rs_has_tests(&path, depth - 1)
            {
                return true;
            }
        } else if kind.is_file()
            && path.extension().is_some_and(|x| x == "rs")
            && crate::project::read_small_text(&path)
                .is_some_and(|t| t.contains("#[test]") || t.contains("#[cfg(test)]"))
        {
            return true;
        }
    }
    false
}

fn tests_dir(p: &Project) -> Outcome {
    let mut dirs = vec![std::path::PathBuf::new()];
    dirs.extend(p.members.iter().map(|m| m.dir.clone()));
    let configured = crate::project::target_files(p)
        .tests
        .iter()
        .any(|f| p.root.join(f).is_file());
    let found = configured
        || dirs.iter().any(|d| {
            let base = p.root.join(d);
            base.join("tests").is_dir() || rs_has_tests(&base.join("src"), 8)
        });
    if found {
        Outcome::Pass
    } else {
        any_file(
            p,
            &["tests"],
            "The project has no tests",
            "Add unit tests in `src` or integration tests in `tests/`.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{failure, passes, project};

    type Files = &'static [(&'static str, &'static str)];
    type Case = (&'static str, fn(&Project) -> Outcome, Files, Files);

    fn run(cases: &[Case]) {
        for (name, rule, ok, bad) in cases {
            let (_d, p) = project(ok);
            assert!(
                passes(&rule(&p)),
                "{name}: expected pass, got {:?}",
                rule(&p)
            );
            let (_d, p) = project(bad);
            let (msg, fix) = failure(&rule(&p));
            assert_ne!(msg, "", "{name}");
            assert_ne!(fix, "", "{name}");
        }
    }

    #[test]
    fn rules_pass_and_fail() {
        run(&[
            (
                "nextest-config",
                nextest,
                &[(".config/nextest.toml", "")],
                &[],
            ),
            (
                "nextest-just",
                nextest,
                &[("justfile", "test:\n  cargo nextest run\n")],
                &[("justfile", "test:\n  cargo test\n")],
            ),
            (
                "nextest-ci",
                nextest,
                &[(".github/workflows/a.yml", "run: cargo nextest run")],
                &[],
            ),
            (
                "coverage-just",
                coverage,
                &[("justfile", "cargo llvm-cov nextest")],
                &[],
            ),
            (
                "coverage-ci",
                coverage,
                &[(
                    ".github/workflows/a.yml",
                    "on: [push]\njobs:\n  t:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo llvm-cov report\n",
                )],
                &[("justfile", "cargo test")],
            ),
            (
                "property",
                property_tests,
                &[("Cargo.toml", "[dev-dependencies]\nproptest = \"1\"")],
                &[("Cargo.toml", "[dependencies]\nproptest = \"1\"")],
            ),
            (
                "mutation-just",
                mutation,
                &[("justfile", "cargo mutants")],
                &[(".gitignore", "**/mutants.out*/")],
            ),
            (
                "mutation-config",
                mutation,
                &[(".cargo/mutants.toml", "")],
                &[],
            ),
            (
                "mutation-ci",
                mutation,
                &[(
                    ".github/workflows/a.yml",
                    "on:\n  schedule:\n    - cron: '0 0 * * 1'\njobs:\n  test:\n    steps:\n      - run: cargo mutants\n",
                )],
                &[(
                    ".github/workflows/a.yml",
                    "on: [push]\njobs:\n  t:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo mutants\n",
                )],
            ),
            (
                "tests-dir",
                tests_dir,
                &[("tests/a.rs", "")],
                &[("src/lib.rs", "pub fn f() {}")],
            ),
            (
                "tests-unit",
                tests_dir,
                &[("src/lib.rs", "#[cfg(test)]\nmod tests {}")],
                &[],
            ),
        ]);
    }

    #[test]
    fn tests_found_in_workspace_member() {
        let (_d, p) = project(&[
            ("Cargo.toml", "[workspace]\nmembers=[\"a\"]\n"),
            ("a/Cargo.toml", "[package]\nname=\"a\"\n"),
            ("a/src/lib.rs", "#[test]\nfn t() {}"),
        ]);
        assert!(passes(&tests_dir(&p)));
    }

    #[test]
    fn property_tests_find_sibling_from_member_but_not_excluded_crates() {
        let (d, _) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"crates/*\"]\nexclude = [\"crates/excluded\"]\n",
            ),
            ("crates/a/Cargo.toml", "[package]\nname = \"a\"\n"),
            (
                "crates/b/Cargo.toml",
                "[package]\nname = \"b\"\n[dev-dependencies]\nproptest = \"1\"\n",
            ),
            (
                "crates/excluded/Cargo.toml",
                "[package]\nname = \"excluded\"\n",
            ),
        ]);
        let member = Project::load(&d.path().join("crates/a"), None).unwrap();
        assert!(passes(&property_tests(&member)));
        let excluded = Project::load(&d.path().join("crates/excluded"), None).unwrap();
        assert!(!passes(&property_tests(&excluded)));
    }

    #[test]
    fn property_tests_find_explicit_workspace_from_external_member() {
        let (d, _) = project(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"a\", \"b\"]\n"),
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\nworkspace = \"..\"\n",
            ),
            (
                "b/Cargo.toml",
                "[package]\nname = \"b\"\n[dev-dependencies]\nproptest = \"1\"\n",
            ),
        ]);
        let member = Project::load(&d.path().join("a"), None).unwrap();
        assert!(passes(&property_tests(&member)));
    }

    #[test]
    fn renamed_property_dependencies_resolve_in_workspace_and_members() {
        for (workspace_dep, member_dep, expected) in [
            (
                "prop = { package = \"proptest\", version = \"1\" }",
                "prop.workspace = true",
                true,
            ),
            (
                "proptest = { package = \"tempfile\", version = \"3\" }",
                "proptest.workspace = true",
                false,
            ),
            (
                "",
                "prop = { package = \"proptest\", version = \"1\" }",
                true,
            ),
            (
                "",
                "proptest = { package = \"tempfile\", version = \"3\" }",
                false,
            ),
        ] {
            let root = format!(
                "[workspace]\nmembers = [\"a\"]\n[workspace.dependencies]\n{workspace_dep}\n"
            );
            let member = format!(
                "[package]\nname = \"a\"\n[target.'cfg(unix)'.dev-dependencies]\n{member_dep}\n"
            );
            let (d, p) = project(&[("Cargo.toml", &root), ("a/Cargo.toml", &member)]);
            assert_eq!(passes(&property_tests(&p)), expected);
            let p = Project::load(&d.path().join("a"), None).unwrap();
            assert_eq!(passes(&property_tests(&p)), expected);
        }
    }

    #[test]
    fn disabled_commands_do_not_pass_testing_controls() {
        for files in [
            vec![(
                "justfile",
                "test:\n  # cargo llvm-cov nextest\n  # cargo mutants\n  cargo test # cargo llvm-cov cargo mutants\n",
            )],
            vec![(
                ".github/workflows/a.yml",
                "on:\n  schedule:\n    - cron: '0 0 * * 1'\njobs:\n  test:\n    steps:\n      # - run: cargo llvm-cov\n      # - run: cargo mutants\n      - run: |\n          # cargo llvm-cov\n          # cargo mutants\n          cargo test\n",
            )],
        ] {
            let (_d, p) = project(&files);
            assert!(!passes(&coverage(&p)));
            assert!(!passes(&mutation(&p)));
        }
    }

    const SCHEDULE: &str = "on:\n  schedule:\n    - cron: '0 0 * * 1'\n  workflow_dispatch:\n";

    fn workflow(steps: &str) -> String {
        format!("{SCHEDULE}jobs:\n  t:\n    runs-on: ubuntu-latest\n    steps:\n{steps}")
    }

    #[test]
    fn text_that_only_mentions_commands_does_not_pass_testing_controls() {
        let echoes = workflow(
            "      - run: echo \"cargo llvm-cov\"\n      - run: echo \"cargo mutants\"\n      - run: echo 'x; cargo llvm-cov' && echo \"a | cargo mutants\"\n",
        );
        for files in [
            vec![(
                "justfile",
                "help:\n  @echo \"Run cargo llvm-cov nextest for coverage and cargo mutants for mutation testing\"\n",
            )],
            vec![(
                "justfile",
                "help:\n  echo 'x; cargo llvm-cov' && echo \"a | cargo mutants\"\n  printf '%s' cargo-llvm-cov cargo-mutants\n",
            )],
            vec![(".github/workflows/a.yml", echoes.as_str())],
        ] {
            let (_d, p) = project(&files);
            assert!(!passes(&coverage(&p)), "{files:?}");
            assert!(!passes(&mutation(&p)), "{files:?}");
        }
    }

    #[test]
    fn real_commands_pass_testing_controls() {
        let ci = workflow(
            "      - run: |\n          cargo llvm-cov nextest --locked\n      - run: cargo +nightly mutants --in-diff git.diff\n",
        );
        for files in [
            vec![(
                "justfile",
                "cov:\n  @cargo llvm-cov nextest --locked\nmut:\n  -cargo +nightly mutants --in-diff x\n",
            )],
            vec![(".github/workflows/a.yml", ci.as_str())],
        ] {
            let (_d, p) = project(&files);
            assert!(passes(&coverage(&p)), "{files:?}");
            assert!(passes(&mutation(&p)), "{files:?}");
        }
    }

    #[test]
    fn disabled_or_unscheduled_steps_do_not_pass_testing_controls() {
        let off = workflow(
            "      - if: false\n        run: cargo llvm-cov\n      - if: ${{ false }}\n        run: cargo mutants\n",
        );
        let job_off = format!(
            "{SCHEDULE}jobs:\n  t:\n    if: false\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo llvm-cov\n      - run: cargo mutants\n"
        );
        let dispatch = workflow(
            "      - if: github.event_name == 'workflow_dispatch'\n        run: cargo mutants\n",
        );
        let not_scheduled = workflow(
            "      - if: ${{ github.event_name != 'schedule' }}\n        run: cargo mutants\n",
        );
        for text in [&off, &job_off] {
            let (_d, p) = project(&[(".github/workflows/a.yml", text)]);
            assert!(!passes(&coverage(&p)), "{text}");
            assert!(!passes(&mutation(&p)), "{text}");
        }
        for text in [&dispatch, &not_scheduled] {
            let (_d, p) = project(&[(".github/workflows/a.yml", text)]);
            assert!(!passes(&mutation(&p)), "{text}");
        }
        let on_schedule = workflow(
            "      - if: ${{ github.event_name == 'schedule' }}\n        run: cargo mutants\n      - if: github.ref == 'refs/heads/main'\n        run: cargo llvm-cov\n",
        );
        let (_d, p) = project(&[(".github/workflows/a.yml", on_schedule.as_str())]);
        assert!(passes(&mutation(&p)));
        assert!(passes(&coverage(&p)));
        let compound = workflow(
            "      - if: github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'\n        run: cargo mutants\n",
        );
        let (_d, p) = project(&[(".github/workflows/a.yml", compound.as_str())]);
        assert!(passes(&mutation(&p)));
    }

    #[test]
    fn property_tests_ignore_path_dependencies_under_excluded_directories() {
        let files = [
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"app\"]\nexclude = [\"vendor\"]\n",
            ),
            (
                "app/Cargo.toml",
                "[package]\nname = \"app\"\n[dependencies]\nhelper = { path = \"../vendor/helper\" }\n",
            ),
            (
                "vendor/helper/Cargo.toml",
                "[package]\nname = \"helper\"\n[dev-dependencies]\nproptest = \"1\"\n",
            ),
        ];
        let (d, root) = project(&files);
        assert!(!passes(&property_tests(&root)));
        let app = Project::load(&d.path().join("app"), None).unwrap();
        assert!(!passes(&property_tests(&app)));
    }

    #[test]
    fn tests_dir_includes_configured_test_targets() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[package]\nname=\"x\"\n[[test]]\nname = \"smoke\"\npath = \"integration/smoke.rs\"\n",
            ),
            ("integration/smoke.rs", "fn main() {}"),
            ("src/lib.rs", "pub fn f() {}"),
        ]);
        assert!(passes(&tests_dir(&p)));
    }
}

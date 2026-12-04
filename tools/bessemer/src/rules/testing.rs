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

fn active_command(text: &str, command: &str) -> bool {
    text.lines()
        .any(|line| line.split('#').next().unwrap_or_default().contains(command))
}

fn workflow_command(value: &serde_yaml_ng::Value, command: &str) -> bool {
    match value {
        serde_yaml_ng::Value::Mapping(map) => map.iter().any(|(key, value)| {
            if key.as_str() == Some("run") {
                value
                    .as_str()
                    .is_some_and(|run| active_command(run, command))
            } else {
                workflow_command(value, command)
            }
        }),
        serde_yaml_ng::Value::Sequence(values) => {
            values.iter().any(|v| workflow_command(v, command))
        }
        _ => false,
    }
}

fn coverage(p: &Project) -> Outcome {
    check(
        active_command(&justfile(p), "cargo llvm-cov")
            || p.workflows
                .iter()
                .any(|w| workflow_command(&w.doc, "cargo llvm-cov")),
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
        super::ci::triggers(w).iter().any(|t| t == "schedule")
            && workflow_command(&w.doc, "cargo mutants")
    });
    check(
        p.exists(".cargo/mutants.toml")
            || active_command(&justfile(p), "cargo mutants")
            || scheduled,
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
                &[(".github/workflows/a.yml", "run: cargo llvm-cov report")],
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
                &[(".github/workflows/a.yml", "on: [push]\nrun: cargo mutants")],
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

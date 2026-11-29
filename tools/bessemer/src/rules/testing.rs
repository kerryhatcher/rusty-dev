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

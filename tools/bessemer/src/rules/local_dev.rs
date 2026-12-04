//! Rules for local development files.

use super::{any_file, check};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new("local-dev/justfile", Tier::L1, "local-dev.md", justfile),
        FnRule::new(
            "local-dev/gitignore-target",
            Tier::L1,
            "local-dev.md",
            gitignore_target,
        ),
        FnRule::new("local-dev/agents-md", Tier::L2, "local-dev.md", agents_md),
    ]
}

fn justfile(p: &Project) -> Outcome {
    let Some(text) = p.read("justfile").or_else(|| p.read("Justfile")) else {
        return Outcome::fail_at(
            "justfile is missing",
            "Add a justfile with a `ci` recipe.",
            "justfile",
            None,
        );
    };
    let has_ci = text.lines().any(|l| {
        if l.starts_with(char::is_whitespace) || l.contains(":=") {
            return false;
        }
        l.split(':')
            .next()
            .and_then(|head| head.split_whitespace().next())
            == Some("ci")
            && l.contains(':')
    });
    check(
        has_ci,
        "justfile has no `ci` recipe",
        "Add a `ci` recipe that runs every quality and security check.",
    )
}

fn gitignore_target(p: &Project) -> Outcome {
    let text = p
        .repo_read_first(&[".gitignore"])
        .map(|(_, text)| text)
        .unwrap_or_default();
    check(
        text.lines()
            .any(|l| matches!(l.trim(), "target" | "/target" | "target/" | "/target/")),
        ".gitignore does not ignore target",
        "Add `/target` to .gitignore.",
    )
}

fn agents_md(p: &Project) -> Outcome {
    any_file(
        p,
        &["AGENTS.md"],
        "AGENTS.md is missing",
        "Add AGENTS.md with the project instructions for coding agents.",
    )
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
                "justfile",
                justfile,
                &[(
                    "justfile",
                    "set shell := [\"bash\"]\n\nci: fmt test\n  echo\n",
                )],
                &[("justfile", "test:\n  echo\n")],
            ),
            (
                "justfile-params",
                justfile,
                &[("Justfile", "ci *args:\n  echo\n")],
                &[],
            ),
            ("agents", agents_md, &[("AGENTS.md", "x")], &[]),
            (
                "gitignore",
                gitignore_target,
                &[(".gitignore", "# c\n/target\n")],
                &[(".gitignore", "node_modules\n")],
            ),
            (
                "gitignore-slash",
                gitignore_target,
                &[(".gitignore", "target/\n")],
                &[],
            ),
        ]);
    }

    #[test]
    fn justfile_assignment_named_ci_is_not_a_recipe() {
        let (_d, p) = project(&[("justfile", "ci := \"x\"\n")]);
        assert!(!passes(&justfile(&p)));
    }
}

//! Rules for local development files.

use super::{any_file, check};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};
use ignore::gitignore::GitignoreBuilder;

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

/// True when `.gitignore` text ignores the `target` directory that sits at `dir` (a `/`-separated
/// path relative to the directory holding that `.gitignore`; empty when they are the same).
///
/// Matching follows Git: anchored and unanchored patterns, parent directories, negation and
/// the last matching pattern all apply.
fn ignores_target(text: &str, dir: &str) -> bool {
    let target = if dir.is_empty() {
        "target".to_string()
    } else {
        format!("{dir}/target")
    };
    let mut builder = GitignoreBuilder::new("");
    for line in text.lines() {
        // Like Git, skip a line that is not a valid pattern.
        let _ = builder.add_line(None, line);
    }
    builder
        .build()
        .is_ok_and(|m| m.matched_path_or_any_parents(&target, true).is_ignore())
}

fn gitignore_target(p: &Project) -> Outcome {
    let fix = "Add `/target` to the project's .gitignore.";
    let Some((path, text)) = p.repo_read_first(&[".gitignore"]) else {
        return Outcome::fail_at(".gitignore does not ignore target", fix, ".gitignore", None);
    };
    let text = match text {
        Ok(text) => text,
        Err(e) => {
            return Outcome::fail_at(format!(".gitignore cannot be read: {e}"), fix, path, None);
        }
    };
    // Anchored patterns are relative to the .gitignore that holds them.
    let ignore_root = if path.starts_with("..") {
        p.repo_root()
    } else {
        std::fs::canonicalize(&p.root).unwrap_or_else(|_| p.root.clone())
    };
    let target = p.default_target_dir();
    let dir = target
        .parent()
        .and_then(|parent| parent.strip_prefix(ignore_root).ok());
    if dir.is_some_and(|dir| ignores_target(&text, &dir.to_string_lossy().replace('\\', "/"))) {
        Outcome::Pass
    } else {
        Outcome::fail_at(".gitignore does not ignore target", fix, path, None)
    }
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
                "gitignore-double-star",
                gitignore_target,
                &[(".gitignore", "**/target\n")],
                &[],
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
    fn anchored_patterns_are_relative_to_their_gitignore() {
        assert!(ignores_target("/target\n", ""));
        assert!(!ignores_target("/target\n", "crates/demo"));
        assert!(ignores_target("target/\n", "crates/demo"));
        assert!(ignores_target("/crates/demo/target/\n", "crates/demo"));
        assert!(!ignores_target("/other/target\n", "crates/demo"));
    }

    #[test]
    fn root_gitignore_slash_in_middle_anchors_the_pattern() {
        assert!(ignores_target("crates/demo/target/\n", "crates/demo"));
        assert!(!ignores_target("crates/other/target/\n", "crates/demo"));
        assert!(ignores_target("target/\n", ""));
        assert!(ignores_target("/target\n", ""));
    }

    #[test]
    fn later_negation_wins() {
        assert!(!ignores_target(
            "target/\n!/crates/demo/target/\n",
            "crates/demo"
        ));
        assert!(ignores_target("!/target\n/target\n", ""));
        assert!(!ignores_target("/target\n!/target\n", ""));
    }

    #[test]
    fn ignored_parent_directory_covers_target() {
        assert!(ignores_target("crates/\n", "crates/demo"));
    }

    #[test]
    fn justfile_assignment_named_ci_is_not_a_recipe() {
        let (_d, p) = project(&[("justfile", "ci := \"x\"\n")]);
        assert!(!passes(&justfile(&p)));
    }
}

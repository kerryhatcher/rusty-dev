//! Rules for governance files.

use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new(
            "governance/security-policy",
            Tier::L1,
            "security-policy.md",
            security_policy,
        ),
        FnRule::new(
            "governance/license-present",
            Tier::L1,
            "governance.md",
            license_present,
        ),
        FnRule::new(
            "governance/license-files",
            Tier::L3,
            "governance.md",
            license_files,
        ),
        FnRule::new(
            "governance/codeowners",
            Tier::L3,
            "governance.md",
            codeowners,
        ),
    ]
}

fn security_policy(p: &Project) -> Outcome {
    repo_file(
        p,
        &["SECURITY.md", ".github/SECURITY.md", "docs/SECURITY.md"],
        "SECURITY.md is missing",
        "Add SECURITY.md with the private reporting channel and response times.",
    )
}

fn license_present(p: &Project) -> Outcome {
    let found = [&p.root, &p.repo_root()].iter().any(|root| {
        std::fs::read_dir(root).is_ok_and(|rd| {
            rd.filter_map(Result::ok).any(|e| {
                let n = e.file_name().to_string_lossy().to_uppercase();
                n.starts_with("LICENSE") || n.starts_with("LICENCE") || n.starts_with("COPYING")
            })
        })
    });
    if found {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            "No license file found",
            "Add a LICENSE file.",
            "LICENSE",
            None,
        )
    }
}

fn license_files(p: &Project) -> Outcome {
    let missing: Vec<&str> = ["LICENSE-MIT", "LICENSE-APACHE"]
        .into_iter()
        .filter(|f| !p.repo_exists(f))
        .collect();
    if missing.is_empty() {
        Outcome::Pass
    } else {
        Outcome::fail(
            format!("Missing license files: {}", missing.join(", ")),
            "Add LICENSE-MIT and LICENSE-APACHE for the dual license.",
        )
    }
}

fn codeowners(p: &Project) -> Outcome {
    repo_file(
        p,
        &["CODEOWNERS", ".github/CODEOWNERS", "docs/CODEOWNERS"],
        "CODEOWNERS is missing",
        "Add .github/CODEOWNERS for workflows, deny.toml, supply-chain, and SECURITY.md.",
    )
}

fn repo_file(p: &Project, files: &[&str], message: &str, fix: &str) -> Outcome {
    if files.iter().any(|f| p.repo_exists(f)) {
        Outcome::Pass
    } else {
        Outcome::fail_at(message, fix, files[0], None)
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
            ("security", security_policy, &[("SECURITY.md", "x")], &[]),
            (
                "security-github",
                security_policy,
                &[(".github/SECURITY.md", "x")],
                &[],
            ),
            ("license", license_present, &[("LICENSE", "x")], &[]),
            ("license-md", license_present, &[("LICENSE-MIT", "x")], &[]),
            (
                "license-files",
                license_files,
                &[("LICENSE-MIT", "x"), ("LICENSE-APACHE", "x")],
                &[("LICENSE-MIT", "x")],
            ),
            (
                "codeowners",
                codeowners,
                &[(".github/CODEOWNERS", "* @a")],
                &[],
            ),
            (
                "codeowners-root",
                codeowners,
                &[("CODEOWNERS", "* @a")],
                &[],
            ),
        ]);
    }
}

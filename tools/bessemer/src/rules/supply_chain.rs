//! Rules for dependency and supply-chain controls.

use super::{check, get, repo_any_file};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new(
            "supply-chain/deny-toml",
            Tier::L2,
            "supply-chain.md",
            deny_toml,
        ),
        FnRule::new(
            "supply-chain/min-publish-age",
            Tier::L2,
            "dependencies.md",
            min_publish_age,
        ),
        FnRule::new(
            "supply-chain/dependabot",
            Tier::L2,
            "dependencies.md",
            dependabot,
        ),
        FnRule::new(
            "supply-chain/audit-in-ci",
            Tier::L2,
            "supply-chain.md",
            audit_in_ci,
        ),
        FnRule::new("supply-chain/vet", Tier::L3, "supply-chain.md", vet),
    ]
}

fn deny_toml(p: &Project) -> Outcome {
    let fix = "Create deny.toml with [advisories], [licenses], [bans], and [sources].";
    let Some((path, text)) = p.repo_read_first(&["deny.toml"]) else {
        return Outcome::fail_at("deny.toml is missing", fix, "deny.toml", None);
    };
    let text = match text {
        Ok(text) => text,
        Err(e) => {
            return Outcome::fail_at(format!("deny.toml cannot be read: {e}"), fix, path, None);
        }
    };
    let Ok(t) = text.parse::<toml::Table>() else {
        return Outcome::fail_at("deny.toml is not valid TOML", fix, path, None);
    };
    let missing: Vec<&str> = ["advisories", "licenses", "bans", "sources"]
        .into_iter()
        .filter(|k| !t.contains_key(*k))
        .collect();
    if missing.is_empty() {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            format!("deny.toml is missing sections: {}", missing.join(", ")),
            fix,
            path,
            None,
        )
    }
}

/// True when the configured age is a positive duration (`"7 days"`, `"1 week"`, `7`).
fn is_positive_age(v: &toml::Value) -> bool {
    match v {
        toml::Value::Integer(n) => *n > 0,
        toml::Value::String(s) => {
            let digits: String = s.trim().chars().take_while(char::is_ascii_digit).collect();
            digits.parse::<u64>().is_ok_and(|n| n > 0)
        }
        _ => false,
    }
}

fn min_publish_age(p: &Project) -> Outcome {
    let fix = "Add `[registry]` with `global-min-publish-age = \"7 days\"` to .cargo/config.toml.";
    match p
        .cargo_config
        .as_ref()
        .and_then(|c| get(c, &["registry", "global-min-publish-age"]))
    {
        None => Outcome::fail(
            ".cargo/config.toml does not set registry.global-min-publish-age",
            fix,
        ),
        Some(v) if is_positive_age(v) => Outcome::Pass,
        Some(_) => Outcome::fail(
            "registry.global-min-publish-age is not a positive duration, so it sets no minimum age",
            fix,
        ),
    }
}

fn dependabot(p: &Project) -> Outcome {
    let text = p.repo_read_first(&[".github/dependabot.yml", ".github/dependabot.yaml"]);
    match text {
        None => Outcome::fail_at(
            "Dependabot configuration is missing",
            "Create .github/dependabot.yml with grouped updates and `cooldown`.",
            ".github/dependabot.yml",
            None,
        ),
        Some((_, Ok(t))) if t.contains("cooldown") => Outcome::Pass,
        Some((path, Err(e))) => Outcome::fail_at(
            format!("Dependabot configuration cannot be read: {e}"),
            "Make the Dependabot configuration a readable UTF-8 file below 1 MB.",
            path,
            None,
        ),
        Some((path, Ok(_))) => Outcome::fail_at(
            "Dependabot configuration has no cooldown",
            "Add `cooldown` with `default-days: 7` to each update entry.",
            path,
            None,
        ),
    }
}

fn audit_in_ci(p: &Project) -> Outcome {
    let text = p.workflow_text();
    check(
        text.contains("cargo audit") || text.contains("cargo deny") || text.contains("cargo-deny"),
        "No CI job runs cargo audit or cargo deny",
        "Add a security job that runs `cargo deny check` and `cargo audit`.",
    )
}

fn vet(p: &Project) -> Outcome {
    repo_any_file(
        p,
        &["supply-chain/config.toml"],
        "cargo-vet is not set up (supply-chain/config.toml is missing)",
        "Run `cargo vet init` and commit the supply-chain directory.",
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
                "deny",
                deny_toml,
                &[("deny.toml", "[advisories]\n[licenses]\n[bans]\n[sources]\n")],
                &[("deny.toml", "[advisories]\n")],
            ),
            (
                "deny-missing",
                deny_toml,
                &[("deny.toml", "[advisories]\n[licenses]\n[bans]\n[sources]\n")],
                &[],
            ),
            (
                "age",
                min_publish_age,
                &[(
                    ".cargo/config.toml",
                    "[registry]\nglobal-min-publish-age = \"7 days\"\n",
                )],
                &[(".cargo/config.toml", "[build]\n")],
            ),
            (
                "dependabot",
                dependabot,
                &[(
                    ".github/dependabot.yml",
                    "version: 2\nupdates:\n  - package-ecosystem: cargo\n    cooldown:\n      default-days: 7\n",
                )],
                &[(".github/dependabot.yml", "version: 2\n")],
            ),
            ("vet", vet, &[("supply-chain/config.toml", "")], &[]),
            (
                "audit",
                audit_in_ci,
                &[(
                    ".github/workflows/a.yml",
                    "on: push\njobs:\n  a:\n    steps:\n      - run: cargo deny check --locked\n",
                )],
                &[(".github/workflows/a.yml", "on: push\njobs: {}\n")],
            ),
        ]);
    }

    #[test]
    fn dependabot_accepts_yaml_extension() {
        let (_d, p) = project(&[(".github/dependabot.yaml", "cooldown:\n")]);
        assert!(passes(&dependabot(&p)));
    }

    #[test]
    fn min_publish_age_must_be_positive() {
        let cfg = |v: &str| format!("[registry]\nglobal-min-publish-age = {v}\n");
        for ok in ["\"7 days\"", "\"1 week\"", "\"24 hours\""] {
            let (_d, p) = project(&[(".cargo/config.toml", &cfg(ok))]);
            assert!(passes(&min_publish_age(&p)), "{ok}");
        }
        for bad in ["\"0\"", "\"0 days\"", "0", "\"\"", "false"] {
            let (_d, p) = project(&[(".cargo/config.toml", &cfg(bad))]);
            assert!(!passes(&min_publish_age(&p)), "{bad}");
        }
    }
}

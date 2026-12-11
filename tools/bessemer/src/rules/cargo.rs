//! Rules for `Cargo.toml`.

use toml::{Table, Value};

use super::{each_package, get, slash};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new(
            "cargo/edition-2024",
            Tier::L1,
            "scaffolding.md",
            edition_2024,
        ),
        FnRule::new("cargo/rust-version", Tier::L1, "msrv.md", rust_version),
        FnRule::new("cargo/metadata", Tier::L1, "scaffolding.md", metadata),
        FnRule::new(
            "cargo/forbid-unsafe",
            Tier::L1,
            "scaffolding.md",
            forbid_unsafe,
        ),
        FnRule::new(
            "cargo/document-unsafe",
            Tier::L2,
            "scaffolding.md",
            document_unsafe,
        ),
        FnRule::new(
            "cargo/clippy-lints",
            Tier::L1,
            "scaffolding.md",
            clippy_lints,
        ),
        FnRule::new(
            "cargo/workspace-lints",
            Tier::L1,
            "scaffolding.md",
            workspace_lints,
        ),
        FnRule::new("cargo/resolver-3", Tier::L2, "msrv.md", resolver_3),
        FnRule::new(
            "cargo/license-dual",
            Tier::L3,
            "governance.md",
            license_dual,
        ),
    ]
}

/// Value of `package.<key>`, with workspace inheritance.
fn pkg_value<'a>(m: &'a Table, root: Option<&'a Table>, key: &str) -> Option<&'a Value> {
    let v = get(m, &["package", key])?;
    let inherits = v.as_table().and_then(|t| t.get("workspace")) == Some(&Value::Boolean(true));
    if inherits {
        get(root?, &["workspace", "package", key])
    } else {
        Some(v)
    }
}

fn pkg_str<'a>(m: &'a Table, root: Option<&'a Table>, key: &str) -> Option<&'a str> {
    pkg_value(m, root, key)?.as_str()
}

/// Check package values while attributing missing inherited keys to the workspace root.
fn each_package_value(
    p: &Project,
    keys: &[&str],
    check: impl Fn(&Table, Option<&Table>, &[&str]) -> Option<(String, String)>,
) -> Outcome {
    let root = p.manifest.as_ref();
    let mut missing_workspace = Vec::new();
    let mut problems = Vec::new();
    let mut fixes = Vec::new();
    let mut seen = 0;
    for (path, m) in p.all_manifests() {
        if !m.contains_key("package") {
            continue;
        }
        seen += 1;
        let missing: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|key| {
                get(m, &["package", key, "workspace"]) == Some(&Value::Boolean(true))
                    && pkg_value(m, root, key).is_none()
            })
            .collect();
        for key in &missing {
            if !missing_workspace.contains(key) {
                missing_workspace.push(*key);
            }
        }
        if let Some((detail, fix)) = check(m, root, &missing) {
            problems.push(format!("{}: {detail}", slash(&path)));
            fixes.push(format!("{}: {fix}", slash(&path)));
        }
    }
    if seen == 0 {
        return Outcome::Skipped("no package manifest found".to_string());
    }
    if missing_workspace.is_empty() && problems.is_empty() {
        return Outcome::Pass;
    }
    let member_problems = !problems.is_empty();
    for key in missing_workspace {
        problems.push(format!("Cargo.toml: {key} is inherited from the workspace, but [workspace.package].{key} is not set"));
        fixes.push(format!(
            "Set [workspace.package].{key} in the root Cargo.toml."
        ));
    }
    if member_problems {
        Outcome::fail(problems.join("; "), fixes.join(" "))
    } else {
        Outcome::fail_at(problems.join("; "), fixes.join(" "), "Cargo.toml", None)
    }
}

/// Lint table `[lints.<group>]`, with workspace inheritance.
fn lint_table<'a>(m: &'a Table, root: Option<&'a Table>, group: &str) -> Option<&'a Table> {
    let inherits = get(m, &["lints", "workspace"]) == Some(&Value::Boolean(true));
    if inherits {
        get(root?, &["workspace", "lints", group])?.as_table()
    } else {
        get(m, &["lints", group])?.as_table()
    }
}

fn edition_2024(p: &Project) -> Outcome {
    each_package_value(p, &["edition"], |m, root, missing| {
        match pkg_str(m, root, "edition") {
            Some("2024") => None,
            Some(other) => Some((
                format!("edition is {other}"),
                "Set `edition = \"2024\"` in [package].".to_string(),
            )),
            None if missing.contains(&"edition") => None,
            None => Some((
                "edition is not set".to_string(),
                "Set `edition = \"2024\"` in [package].".to_string(),
            )),
        }
    })
}

fn rust_version(p: &Project) -> Outcome {
    each_package_value(p, &["rust-version"], |m, root, missing| {
        if pkg_value(m, root, "rust-version").is_none() && !missing.contains(&"rust-version") {
            Some((
                "rust-version is not set".to_string(),
                "Set `rust-version` in [package] to your MSRV.".to_string(),
            ))
        } else {
            None
        }
    })
}

fn metadata(p: &Project) -> Outcome {
    let keys = ["description", "license", "repository"];
    each_package_value(p, &keys, |m, root, inherited_missing| {
        let missing: Vec<&str> = keys
            .into_iter()
            .filter(|k| !inherited_missing.contains(k) && pkg_value(m, root, k).is_none())
            .collect();
        if missing.is_empty() {
            None
        } else {
            Some((
                format!("missing {}", missing.join(", ")),
                format!(
                    "Set {} in [package].",
                    missing
                        .iter()
                        .map(|key| format!("`{key}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ))
        }
    })
}

/// True when the SPDX expression offers exactly the alternatives MIT and Apache-2.0, in any order.
fn is_mit_or_apache(expr: &str) -> bool {
    let normalized = expr.replace(['(', ')'], " ").replace('/', " OR ");
    if normalized
        .split_whitespace()
        .any(|w| w.eq_ignore_ascii_case("AND") || w.eq_ignore_ascii_case("WITH"))
    {
        return false;
    }
    let mut alternatives: Vec<String> = normalized
        .split_whitespace()
        .collect::<Vec<_>>()
        .split(|w| w.eq_ignore_ascii_case("OR"))
        .map(|group| group.join(" ").to_ascii_lowercase())
        .collect();
    alternatives.sort();
    alternatives == ["apache-2.0", "mit"]
}

fn license_dual(p: &Project) -> Outcome {
    each_package_value(p, &["license"], |m, root, missing| {
        match pkg_str(m, root, "license") {
            Some(l) if is_mit_or_apache(l) => None,
            Some(other) => Some((
                format!("license is {other}"),
                "Set `license = \"MIT OR Apache-2.0\"`.".to_string(),
            )),
            None if missing.contains(&"license") => None,
            None => Some((
                "license is not set".to_string(),
                "Set `license = \"MIT OR Apache-2.0\"`.".to_string(),
            )),
        }
    })
}

fn forbid_unsafe(p: &Project) -> Outcome {
    each_package(
        p,
        "Add `[lints.rust] unsafe_code = \"forbid\"`.",
        |m, root| match lint_table(m, root, "rust").and_then(|t| t.get("unsafe_code")) {
            Some(v) => {
                let level = lint_level(v);
                if matches!(level, Some("forbid" | "deny")) {
                    Ok(())
                } else {
                    Err(format!("unsafe_code is {}", level.unwrap_or("not a level")))
                }
            }
            None => Err("unsafe_code lint is not set".to_string()),
        },
    )
}

/// When `unsafe_code = "deny"` allows `unsafe` in a reviewed module, every `unsafe` block needs a
/// `// SAFETY:` comment. Clippy checks this with `undocumented_unsafe_blocks`.
fn document_unsafe(p: &Project) -> Outcome {
    each_package(
        p,
        "Set `undocumented_unsafe_blocks = \"deny\"` in `[lints.clippy]`, or use `unsafe_code = \"forbid\"`.",
        |m, root| {
            let denies_unsafe = lint_table(m, root, "rust")
                .and_then(|t| t.get("unsafe_code"))
                .and_then(lint_level)
                == Some("deny");
            if !denies_unsafe {
                return Ok(());
            }
            let clippy = lint_table(m, root, "clippy");
            let on = |name: &str| {
                clippy
                    .and_then(|t| t.get(name))
                    .and_then(lint_level)
                    .is_some_and(|l| matches!(l, "warn" | "deny" | "forbid"))
            };
            if on("undocumented_unsafe_blocks") || on("restriction") {
                Ok(())
            } else {
                Err("unsafe_code is \"deny\", but clippy::undocumented_unsafe_blocks is not enabled".to_string())
            }
        },
    )
}

/// The level of a lint entry, in string form (`"warn"`) or table form (`{ level = "warn" }`).
fn lint_level(v: &Value) -> Option<&str> {
    v.as_str()
        .or_else(|| v.get("level").and_then(Value::as_str))
}

/// Clippy lint groups that can be configured in `[lints.clippy]`.
const CLIPPY_GROUPS: &[&str] = &[
    "all",
    "cargo",
    "complexity",
    "correctness",
    "default",
    "nursery",
    "pedantic",
    "perf",
    "restriction",
    "style",
    "suspicious",
];

/// Cargo uses priority zero when a lint entry does not set one.
fn lint_priority(v: &Value) -> Option<i64> {
    match v.as_table().and_then(|table| table.get("priority")) {
        Some(priority) => priority.as_integer(),
        None if v.is_str() || v.as_table().is_some() => Some(0),
        None => None,
    }
}

/// Describes the first lint group that shares a priority with an individual lint at a different level.
fn priority_conflict(table: &Table) -> Option<String> {
    let individual: Vec<(&str, &str, i64)> = table
        .iter()
        .filter(|(name, _)| name.as_str() != "warnings" && !CLIPPY_GROUPS.contains(&name.as_str()))
        .filter_map(|(name, value)| {
            Some((name.as_str(), lint_level(value)?, lint_priority(value)?))
        })
        .collect();
    for group in CLIPPY_GROUPS {
        let Some(value) = table.get(*group) else {
            continue;
        };
        let (Some(level), Some(priority)) = (lint_level(value), lint_priority(value)) else {
            continue;
        };
        if let Some((name, _, _)) = individual.iter().find(|(_, lint_level, lint_priority)| {
            *lint_priority == priority && *lint_level != level
        }) {
            return Some(format!(
                "clippy lint group {group} priority {priority} conflicts with individual lint {name} at a different level"
            ));
        }
    }
    None
}

fn clippy_lints(p: &Project) -> Outcome {
    each_package(
        p,
        "Enable `all` and `pedantic` in [lints.clippy]; for a priority conflict, set the group below individual lints (for example, priority -1 when they use priority 0).",
        |m, root| {
            let t = lint_table(m, root, "clippy");
            let off: Vec<&str> = ["all", "pedantic"]
                .into_iter()
                .filter(|k| {
                    !t.and_then(|t| t.get(*k))
                        .and_then(lint_level)
                        .is_some_and(|l| matches!(l, "warn" | "deny" | "forbid"))
                })
                .collect();
            if !off.is_empty() {
                return Err(format!(
                    "clippy lint group missing or allowed: {}",
                    off.join(", ")
                ));
            }
            // The workspace table is checked on its own: a root package with its
            // own `[lints]` does not inherit it, but Clippy still lints it.
            let workspace =
                root.and_then(|r| get(r, &["workspace", "lints", "clippy"])?.as_table());
            match t.into_iter().chain(workspace).find_map(priority_conflict) {
                Some(conflict) => Err(conflict),
                None => Ok(()),
            }
        },
    )
}

fn workspace_lints(p: &Project) -> Outcome {
    let Some(root) = p.manifest.as_ref().filter(|m| m.contains_key("workspace")) else {
        return Outcome::Skipped("not a workspace".to_string());
    };
    if get(root, &["workspace", "lints"]).is_none() {
        return Outcome::fail_at(
            "Cargo.toml has no [workspace.lints]",
            "Add [workspace.lints.rust] and [workspace.lints.clippy] to the root Cargo.toml.",
            "Cargo.toml",
            None,
        );
    }
    let missing: Vec<String> = p
        .all_manifests()
        .into_iter()
        .filter(|(_, m)| m.contains_key("package"))
        .filter(|(_, m)| get(m, &["lints", "workspace"]) != Some(&Value::Boolean(true)))
        .map(|(path, _)| slash(&path))
        .collect();
    if missing.is_empty() {
        Outcome::Pass
    } else {
        Outcome::fail(
            format!(
                "missing `[lints] workspace = true` in: {}",
                missing.join(", ")
            ),
            "Add `[lints]` with `workspace = true` to each member Cargo.toml.",
        )
    }
}

fn resolver_3(p: &Project) -> Outcome {
    let Some(root) = p.manifest.as_ref() else {
        return Outcome::Skipped("no root manifest".to_string());
    };
    if !root.contains_key("workspace") || root.contains_key("package") {
        return Outcome::Skipped("not a virtual workspace".to_string());
    }
    match get(root, &["workspace", "resolver"]).and_then(Value::as_str) {
        Some("3") => Outcome::Pass,
        Some(other) => Outcome::fail(
            format!("workspace resolver is {other}"),
            "Set `resolver = \"3\"` in [workspace].",
        ),
        None => Outcome::fail(
            "workspace resolver is not set",
            "Set `resolver = \"3\"` in [workspace].",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{failure, passes, project};

    const PKG: &str = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n";

    #[test]
    fn member_scan_ignores_siblings_for_type_and_cargo_rules() {
        let (d, _) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"cli\", \"web\"]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.85\"\n",
            ),
            (
                "cli/Cargo.toml",
                "[package]\nname = \"cli\"\nedition = \"2024\"\nrust-version = \"1.85\"\n[dependencies]\nclap = \"4\"\n",
            ),
            (
                "web/Cargo.toml",
                "[package]\nname = \"web\"\nedition.workspace = true\nrust-version.workspace = true\n[dependencies]\naxum = \"0.8\"\n",
            ),
        ]);
        let p = Project::load(&d.path().join("cli"), None).unwrap();
        assert_eq!(p.project_type, crate::rule::ProjectType::CliTui);
        assert!(passes(&edition_2024(&p)));
        assert!(passes(&rust_version(&p)));
    }

    #[test]
    fn edition_passes_and_fails() {
        let (_d, p) = project(&[("Cargo.toml", "[package]\nname=\"x\"\nedition = \"2024\"\n")]);
        assert!(passes(&edition_2024(&p)));
        let (_d, p) = project(&[("Cargo.toml", "[package]\nname=\"x\"\nedition = \"2021\"\n")]);
        let (msg, fix) = failure(&edition_2024(&p));
        assert!(msg.contains("2021"), "{msg}");
        assert!(fix.contains("2024"));
    }

    #[test]
    fn edition_inherits_from_workspace_package() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.package]\nedition=\"2024\"\n",
            ),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\nedition.workspace = true\n",
            ),
        ]);
        assert!(passes(&edition_2024(&p)));
    }

    #[test]
    fn missing_inherited_keys_point_to_root_for_every_package_rule() {
        let (_d, p) = project(&[
            ("Cargo.toml", "[workspace]\nmembers=[\"a\",\"b\"]\n"),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\nedition.workspace=true\nrust-version.workspace=true\ndescription.workspace=true\nlicense.workspace=true\nrepository.workspace=true\n",
            ),
            (
                "b/Cargo.toml",
                "[package]\nname=\"b\"\nedition.workspace=true\nrust-version.workspace=true\ndescription.workspace=true\nlicense.workspace=true\nrepository.workspace=true\n",
            ),
        ]);
        for (outcome, keys) in [
            (edition_2024(&p), vec!["edition"]),
            (rust_version(&p), vec!["rust-version"]),
            (metadata(&p), vec!["description", "license", "repository"]),
            (license_dual(&p), vec!["license"]),
        ] {
            let Outcome::Fail {
                message, fix, path, ..
            } = outcome
            else {
                panic!("expected failure")
            };
            assert_eq!(path.as_deref(), Some(std::path::Path::new("Cargo.toml")));
            assert!(
                !message.contains("a/Cargo.toml") && !message.contains("b/Cargo.toml"),
                "{message}"
            );
            for key in keys {
                let field = format!("[workspace.package].{key}");
                assert_eq!(message.matches(&field).count(), 1, "{message}");
                assert!(fix.contains(&field), "{fix}");
            }
        }
    }

    #[test]
    fn mixed_inherited_and_member_missing_keys_are_both_reported() {
        let (_d, p) = project(&[
            ("Cargo.toml", "[workspace]\nmembers=[\"a\"]\n"),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\ndescription.workspace=true\nlicense=\"MIT\"\n",
            ),
        ]);
        let Outcome::Fail {
            message, fix, path, ..
        } = metadata(&p)
        else {
            panic!("expected failure")
        };
        assert_eq!(path, None);
        assert!(
            message.contains("a/Cargo.toml: missing repository"),
            "{message}"
        );
        assert!(
            message.contains("Cargo.toml: description is inherited"),
            "{message}"
        );
        assert!(
            fix.contains("a/Cargo.toml: Set `repository` in [package].")
                && fix.contains("[workspace.package].description")
                && !fix.contains("`description`")
                && !fix.contains("`license`"),
            "{fix}"
        );
    }

    #[test]
    fn workspace_package_inherits_rust_version_and_metadata() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.package]\nrust-version=\"1.85\"\ndescription=\"d\"\nlicense=\"MIT OR Apache-2.0\"\nrepository=\"r\"\n",
            ),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\nrust-version.workspace=true\ndescription.workspace=true\nlicense.workspace=true\nrepository.workspace=true\n",
            ),
        ]);
        assert!(passes(&rust_version(&p)));
        assert!(passes(&metadata(&p)));
        assert!(passes(&license_dual(&p)));
    }

    #[test]
    fn clippy_lints_inherit_workspace_table_or_report_missing() {
        for (root_lints, expected_pass) in [
            (
                "[workspace.lints.clippy]\nall=\"warn\"\npedantic=\"warn\"\n",
                true,
            ),
            ("[workspace.lints.rust]\nunsafe_code=\"forbid\"\n", false),
        ] {
            let root = format!("[workspace]\nmembers=[\"a\"]\n{root_lints}");
            let (_d, p) = project(&[
                ("Cargo.toml", &root),
                (
                    "a/Cargo.toml",
                    "[package]\nname=\"a\"\n[lints]\nworkspace=true\n",
                ),
            ]);
            let outcome = clippy_lints(&p);
            assert_eq!(passes(&outcome), expected_pass);
            if !expected_pass {
                let (message, _) = failure(&outcome);
                assert!(
                    message.contains("a/Cargo.toml")
                        && message.contains("all")
                        && message.contains("pedantic"),
                    "{message}"
                );
            }
        }
    }

    #[test]
    fn workspace_rules_check_every_member() {
        let (_d, p) = project(&[
            ("Cargo.toml", "[workspace]\nmembers=[\"a\",\"b\"]\n"),
            ("a/Cargo.toml", "[package]\nname=\"a\"\nedition=\"2024\"\n"),
            ("b/Cargo.toml", "[package]\nname=\"b\"\nedition=\"2021\"\n"),
        ]);
        let (msg, _) = failure(&edition_2024(&p));
        assert!(msg.contains("b/Cargo.toml"), "{msg}");
        assert!(!msg.contains("a/Cargo.toml"), "{msg}");
    }

    #[test]
    fn virtual_workspace_without_members_is_skipped() {
        let (_d, p) = project(&[("Cargo.toml", "[workspace]\nmembers=[]\n")]);
        assert!(matches!(edition_2024(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn rust_version_rule() {
        let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}rust-version = \"1.85\"\n"))]);
        assert!(passes(&rust_version(&p)));
        let (_d, p) = project(&[("Cargo.toml", PKG)]);
        assert!(failure(&rust_version(&p)).0.contains("rust-version"));
    }

    #[test]
    fn metadata_lists_missing_keys() {
        let full = format!("{PKG}description=\"d\"\nlicense=\"MIT\"\nrepository=\"r\"\n");
        let (_d, p) = project(&[("Cargo.toml", &full)]);
        assert!(passes(&metadata(&p)));
        let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}description=\"d\"\n"))]);
        let (msg, _) = failure(&metadata(&p));
        assert!(
            msg.contains("license") && msg.contains("repository"),
            "{msg}"
        );
        assert!(!msg.contains("description"), "{msg}");
    }

    #[test]
    fn license_dual_rule() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!("{PKG}license=\"MIT OR Apache-2.0\"\n"),
        )]);
        assert!(passes(&license_dual(&p)));
        let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}license=\"MIT\"\n"))]);
        assert!(failure(&license_dual(&p)).0.contains("MIT"));
    }

    #[test]
    fn forbid_unsafe_rule() {
        for level in ["forbid", "deny"] {
            let (_d, p) = project(&[(
                "Cargo.toml",
                &format!("{PKG}[lints.rust]\nunsafe_code=\"{level}\"\n"),
            )]);
            assert!(passes(&forbid_unsafe(&p)), "{level}");
        }
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!("{PKG}[lints.rust]\nunsafe_code=\"warn\"\n"),
        )]);
        assert!(!passes(&forbid_unsafe(&p)));
        let (_d, p) = project(&[("Cargo.toml", PKG)]);
        assert!(!passes(&forbid_unsafe(&p)));
    }

    #[test]
    fn document_unsafe_rule() {
        let case = |lints: &str| {
            let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}{lints}"))]);
            document_unsafe(&p)
        };
        // forbid or unset: nothing to check
        assert!(passes(&case("[lints.rust]\nunsafe_code=\"forbid\"\n")));
        assert!(passes(&case("")));
        // deny without the clippy lint fails
        let out = case("[lints.rust]\nunsafe_code=\"deny\"\n");
        assert!(failure(&out).0.contains("undocumented_unsafe_blocks"));
        // deny with the lint at warn, deny, table form, or through restriction passes
        for clippy in [
            "undocumented_unsafe_blocks=\"warn\"",
            "undocumented_unsafe_blocks=\"deny\"",
            "undocumented_unsafe_blocks={ level=\"deny\" }",
            "restriction={ level=\"warn\", priority=-1 }",
        ] {
            let lints = format!("[lints.rust]\nunsafe_code=\"deny\"\n[lints.clippy]\n{clippy}\n");
            assert!(passes(&case(&lints)), "{clippy}");
        }
        // the lint set to allow does not count
        let lints = "[lints.rust]\nunsafe_code=\"deny\"\n[lints.clippy]\nundocumented_unsafe_blocks=\"allow\"\n";
        assert!(!passes(&case(lints)));
    }

    #[test]
    fn document_unsafe_via_workspace_lints() {
        let member = (
            "a/Cargo.toml",
            "[package]\nname=\"a\"\n[lints]\nworkspace = true\n",
        );
        let bad = "[workspace]\nmembers=[\"a\"]\n[workspace.lints.rust]\nunsafe_code=\"deny\"\n";
        let (_d, p) = project(&[("Cargo.toml", bad), member]);
        assert!(!passes(&document_unsafe(&p)));
        let good = format!("{bad}[workspace.lints.clippy]\nundocumented_unsafe_blocks=\"deny\"\n");
        let (_d, p) = project(&[("Cargo.toml", &good), member]);
        assert!(passes(&document_unsafe(&p)));
    }

    #[test]
    fn forbid_unsafe_via_workspace_lints() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.lints.rust]\nunsafe_code=\"forbid\"\n",
            ),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\n[lints]\nworkspace = true\n",
            ),
        ]);
        assert!(passes(&forbid_unsafe(&p)));
    }

    #[test]
    fn clippy_lints_rule() {
        let ok = format!(
            "{PKG}[lints.clippy]\nall={{ level=\"warn\", priority=-1 }}\npedantic={{ level=\"warn\", priority=-1 }}\n"
        );
        let (_d, p) = project(&[("Cargo.toml", &ok)]);
        assert!(passes(&clippy_lints(&p)));
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!("{PKG}[lints.clippy]\nall=\"warn\"\n"),
        )]);
        assert!(failure(&clippy_lints(&p)).0.contains("pedantic"));
    }

    #[test]
    fn workspace_lints_rule() {
        let (_d, p) = project(&[("Cargo.toml", PKG)]);
        assert!(matches!(workspace_lints(&p), Outcome::Skipped(_)));
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.lints.rust]\nunsafe_code=\"forbid\"\n",
            ),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\n[lints]\nworkspace = true\n",
            ),
        ]);
        assert!(passes(&workspace_lints(&p)));
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.lints.rust]\nunsafe_code=\"forbid\"\n",
            ),
            ("a/Cargo.toml", "[package]\nname=\"a\"\n"),
        ]);
        assert!(failure(&workspace_lints(&p)).0.contains("a/Cargo.toml"));
    }

    #[test]
    fn resolver_3_rule() {
        let (_d, p) = project(&[("Cargo.toml", PKG)]);
        assert!(matches!(resolver_3(&p), Outcome::Skipped(_)));
        let (_d, p) = project(&[("Cargo.toml", "[workspace]\nmembers=[]\nresolver=\"3\"\n")]);
        assert!(passes(&resolver_3(&p)));
        let (_d, p) = project(&[("Cargo.toml", "[workspace]\nmembers=[]\nresolver=\"2\"\n")]);
        assert!(failure(&resolver_3(&p)).0.contains('2'));
    }

    #[test]
    fn clippy_lints_reject_allowed_groups() {
        let allowed = format!(
            "{PKG}[lints.clippy]\nall = \"allow\"\npedantic = {{ level = \"allow\", priority = -1 }}\n"
        );
        let (_d, p) = project(&[("Cargo.toml", &allowed)]);
        let (msg, _) = failure(&clippy_lints(&p));
        assert!(msg.contains("all") && msg.contains("pedantic"), "{msg}");
        let ok = format!(
            "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = {{ level = \"warn\", priority = -1 }}\n"
        );
        let (_d, p) = project(&[("Cargo.toml", &ok)]);
        assert!(passes(&clippy_lints(&p)));
        let deny = format!(
            "{PKG}[lints.clippy]\nall = {{ level = \"deny\", priority = -1 }}\npedantic = {{ level = \"forbid\", priority = -1 }}\n"
        );
        let (_d, p) = project(&[("Cargo.toml", &deny)]);
        assert!(passes(&clippy_lints(&p)));
    }

    #[test]
    fn clippy_lint_groups_reject_conflicting_priority_ties() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = \"warn\"\npedantic = {{ level = \"warn\", priority = -1 }}\nmodule_name_repetitions = \"allow\"\n"
            ),
        )]);
        let (msg, fix) = failure(&clippy_lints(&p));
        assert!(msg.contains("all") && msg.contains("priority 0"), "{msg}");
        assert!(fix.contains("priority -1"), "{fix}");

        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = {{ level = \"warn\", priority = -1 }}\nmodule_name_repetitions = {{ level = \"allow\", priority = -2 }}\n"
            ),
        )]);
        assert!(passes(&clippy_lints(&p)));

        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = {{ level = \"warn\", priority = -1 }}\nmodule_name_repetitions = {{ level = \"allow\", priority = -1 }}\ntoo_many_lines = \"allow\"\n"
            ),
        )]);
        let msg = failure(&clippy_lints(&p)).0;
        assert!(
            msg.contains("module_name_repetitions") && msg.contains("priority -1"),
            "{msg}"
        );

        for entries in [
            "all = \"warn\"\npedantic = \"warn\"\n",
            "all = \"warn\"\npedantic = \"warn\"\nmodule_name_repetitions = \"warn\"\n",
            "all = \"warn\"\npedantic = \"warn\"\nwarnings = \"deny\"\n",
        ] {
            let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}[lints.clippy]\n{entries}"))]);
            assert!(passes(&clippy_lints(&p)), "{entries}");
        }

        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -3 }}\npedantic = {{ level = \"warn\", priority = -3 }}\nnursery = {{ level = \"warn\", priority = -2 }}\nmodule_name_repetitions = \"allow\"\n"
            ),
        )]);
        assert!(passes(&clippy_lints(&p)));
    }

    #[test]
    fn clippy_lint_groups_cover_default_and_optional_groups() {
        let base = "all = { level = \"warn\", priority = -1 }\npedantic = { level = \"warn\", priority = -1 }\n";
        // `default` is a Clippy group, so it ties with an individual lint.
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\n{base}default = \"warn\"\nneedless_return = \"allow\"\n"
            ),
        )]);
        assert!(failure(&clippy_lints(&p)).0.contains("default"));
        // Groups are never compared with each other.
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = \"warn\"\ndefault = \"allow\"\n"
            ),
        )]);
        assert!(passes(&clippy_lints(&p)));
        // An optional group at the same priority as an individual lint conflicts.
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -3 }}\npedantic = {{ level = \"warn\", priority = -3 }}\nnursery = {{ level = \"warn\", priority = -2 }}\nmodule_name_repetitions = {{ level = \"allow\", priority = -2 }}\n"
            ),
        )]);
        assert!(failure(&clippy_lints(&p)).0.contains("nursery"));
    }

    #[test]
    fn clippy_workspace_table_conflicts_with_root_package_own_lints() {
        let ok_pkg = "[lints.clippy]\nall = { level = \"warn\", priority = -1 }\npedantic = { level = \"warn\", priority = -1 }\n";
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}{ok_pkg}[workspace]\n[workspace.lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = \"warn\"\nmodule_name_repetitions = \"allow\"\n"
            ),
        )]);
        let msg = failure(&clippy_lints(&p)).0;
        assert!(
            msg.contains("pedantic") && msg.contains("priority 0"),
            "{msg}"
        );
        let (_d, p) = project(&[(
            "Cargo.toml",
            &format!(
                "{PKG}{ok_pkg}[workspace]\n[workspace.lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = {{ level = \"warn\", priority = -1 }}\nmodule_name_repetitions = \"allow\"\n"
            ),
        )]);
        assert!(passes(&clippy_lints(&p)));
    }

    #[test]
    fn license_dual_accepts_either_order() {
        for ok in [
            "MIT OR Apache-2.0",
            "Apache-2.0 OR MIT",
            "Apache-2.0/MIT",
            "(MIT OR Apache-2.0)",
        ] {
            let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}license = \"{ok}\"\n"))]);
            assert!(passes(&license_dual(&p)), "{ok}");
        }
        for bad in [
            "MIT",
            "MIT AND Apache-2.0",
            "MIT OR Apache-2.0 OR GPL-3.0-only",
            "Apache-2.0",
        ] {
            let (_d, p) = project(&[("Cargo.toml", &format!("{PKG}license = \"{bad}\"\n"))]);
            assert!(!passes(&license_dual(&p)), "{bad}");
        }
    }
}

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
    each_package(
        p,
        "Set `edition = \"2024\"` in [package].",
        |m, root| match pkg_str(m, root, "edition") {
            Some("2024") => Ok(()),
            Some(other) => Err(format!("edition is {other}")),
            None => Err("edition is not set".to_string()),
        },
    )
}

fn rust_version(p: &Project) -> Outcome {
    each_package(
        p,
        "Set `rust-version` in [package] to your MSRV.",
        |m, root| {
            pkg_value(m, root, "rust-version")
                .map(|_| ())
                .ok_or_else(|| "rust-version is not set".to_string())
        },
    )
}

fn metadata(p: &Project) -> Outcome {
    each_package(
        p,
        "Set `description`, `license`, and `repository` in [package].",
        |m, root| {
            let missing: Vec<&str> = ["description", "license", "repository"]
                .into_iter()
                .filter(|k| pkg_value(m, root, k).is_none())
                .collect();
            if missing.is_empty() {
                Ok(())
            } else {
                Err(format!("missing {}", missing.join(", ")))
            }
        },
    )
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
    each_package(
        p,
        "Set `license = \"MIT OR Apache-2.0\"`.",
        |m, root| match pkg_str(m, root, "license") {
            Some(l) if is_mit_or_apache(l) => Ok(()),
            Some(other) => Err(format!("license is {other}")),
            None => Err("license is not set".to_string()),
        },
    )
}

fn forbid_unsafe(p: &Project) -> Outcome {
    each_package(
        p,
        "Add `[lints.rust] unsafe_code = \"forbid\"`.",
        |m, root| match lint_table(m, root, "rust").and_then(|t| t.get("unsafe_code")) {
            Some(v) => {
                let level = v
                    .as_str()
                    .or_else(|| v.get("level").and_then(Value::as_str));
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

/// The level of a lint entry, in string form (`"warn"`) or table form (`{ level = "warn" }`).
fn lint_level(v: &Value) -> Option<&str> {
    v.as_str()
        .or_else(|| v.get("level").and_then(Value::as_str))
}

fn clippy_lints(p: &Project) -> Outcome {
    each_package(
        p,
        "Add `all` and `pedantic` to [lints.clippy] with level `warn` and priority -1.",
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
            if off.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "clippy lint group missing or allowed: {}",
                    off.join(", ")
                ))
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
            "{PKG}[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\npedantic = \"warn\"\n"
        );
        let (_d, p) = project(&[("Cargo.toml", &ok)]);
        assert!(passes(&clippy_lints(&p)));
        let deny = format!("{PKG}[lints.clippy]\nall = \"deny\"\npedantic = \"forbid\"\n");
        let (_d, p) = project(&[("Cargo.toml", &deny)]);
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

//! The rule catalogue.

pub mod app_types;
pub mod cargo;
pub mod ci;
pub mod governance;
pub mod local_dev;
pub mod release;
pub mod supply_chain;
pub mod testing;
pub mod toolchain;
pub mod verification;
pub mod verus;

use crate::rule::Rule;

/// Every rule, in catalogue order.
#[must_use]
pub fn all() -> Vec<Box<dyn Rule>> {
    let groups = [
        cargo::rules(),
        toolchain::rules(),
        ci::rules(),
        supply_chain::rules(),
        governance::rules(),
        release::rules(),
        testing::rules(),
        local_dev::rules(),
        app_types::rules(),
        verification::rules(),
        verus::rules(),
    ];
    groups
        .into_iter()
        .flatten()
        .map(|r| Box::new(r) as Box<dyn Rule>)
        .collect()
}

use toml::{Table, Value};

use crate::project::Project;
use crate::rule::Outcome;

/// A path as text with forward slashes, so reports are the same on every platform.
pub(crate) fn slash(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Look up a nested value by key path.
pub(crate) fn get<'a>(t: &'a Table, path: &[&str]) -> Option<&'a Value> {
    let (first, rest) = path.split_first()?;
    let mut v = t.get(*first)?;
    for k in rest {
        v = v.get(*k)?;
    }
    Some(v)
}

/// Run `check` on every package manifest (root and members).
/// The closure gets the manifest and the root manifest, and returns `Err(detail)` on failure.
pub(crate) fn each_package(
    p: &Project,
    fix: &str,
    check: impl Fn(&Table, Option<&Table>) -> Result<(), String>,
) -> Outcome {
    let mut problems = Vec::new();
    let mut seen = 0;
    for (path, m) in p.all_manifests() {
        if m.get("package").is_none() {
            continue;
        }
        seen += 1;
        if let Err(detail) = check(m, p.manifest.as_ref()) {
            problems.push(format!("{}: {detail}", slash(&path)));
        }
    }
    if seen == 0 {
        Outcome::Skipped("no package manifest found".to_string())
    } else if problems.is_empty() {
        Outcome::Pass
    } else {
        Outcome::fail(problems.join("; "), fix)
    }
}

/// Pass when any of the files exists; otherwise fail with `message` and `fix`.
pub(crate) fn any_file(p: &Project, files: &[&str], message: &str, fix: &str) -> Outcome {
    if files.iter().any(|f| p.exists(f)) {
        Outcome::Pass
    } else {
        Outcome::fail_at(message, fix, files[0], None)
    }
}

/// Like [`any_file`], but also looks in the repository root.
pub(crate) fn repo_any_file(p: &Project, files: &[&str], message: &str, fix: &str) -> Outcome {
    if files.iter().any(|f| p.repo_exists(f)) {
        Outcome::Pass
    } else {
        Outcome::fail_at(message, fix, files[0], None)
    }
}

/// Pass when `ok`; otherwise fail with `message` and `fix`.
pub(crate) fn check(ok: bool, message: &str, fix: &str) -> Outcome {
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(message, fix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_has_every_area_and_unique_ids() {
        let rules = all();
        let ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
        for prefix in [
            "cargo/",
            "toolchain/",
            "ci/",
            "supply-chain/",
            "governance/",
            "release/",
            "testing/",
            "local-dev/",
            "cli/",
            "gui/",
            "wasm/",
            "web-api/",
            "embedded/",
            "verification/",
            "verus/",
        ] {
            assert!(
                ids.iter().any(|i| i.starts_with(prefix)),
                "no rule with prefix {prefix}"
            );
        }
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "duplicate rule IDs");
        assert!(ids.len() >= 45, "only {} rules", ids.len());
    }

    #[test]
    fn slash_uses_forward_slashes() {
        assert_eq!(
            slash(std::path::Path::new("a\\b\\Cargo.toml")),
            "a/b/Cargo.toml"
        );
        assert_eq!(slash(std::path::Path::new("a/b")), "a/b");
    }
}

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

use crate::rule::Rule;

/// Every rule, in catalogue order.
#[must_use]
pub fn all() -> Vec<Box<dyn Rule>> {
    let mut v: Vec<Box<dyn Rule>> = Vec::new();
    v.extend(
        cargo::rules()
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn Rule>),
    );
    v.extend(
        toolchain::rules()
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn Rule>),
    );
    v
}

use toml::{Table, Value};

use crate::project::Project;
use crate::rule::Outcome;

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
            problems.push(format!("{}: {detail}", path.display()));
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

/// Pass when `ok`; otherwise fail with `message` and `fix`.
pub(crate) fn check(ok: bool, message: &str, fix: &str) -> Outcome {
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(message, fix)
    }
}

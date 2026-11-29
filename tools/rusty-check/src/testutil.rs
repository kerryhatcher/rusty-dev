//! Helpers for unit tests.

use std::fs;

use tempfile::TempDir;

use crate::project::Project;

/// Build a project in a temp dir from `(relative path, text)` pairs.
/// A minimal `Cargo.toml` is added when the files do not give one.
pub fn project(files: &[(&str, &str)]) -> (TempDir, Project) {
    let d = TempDir::new().unwrap();
    if !files.iter().any(|(p, _)| *p == "Cargo.toml") {
        fs::write(
            d.path().join("Cargo.toml"),
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
    }
    for (rel, text) in files {
        let p = d.path().join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    let p = Project::load(d.path(), None).unwrap();
    (d, p)
}

/// True when the outcome is a pass.
pub fn passes(o: &crate::rule::Outcome) -> bool {
    matches!(o, crate::rule::Outcome::Pass)
}

/// Message and fix of a failure. Panics when the outcome is not a failure.
pub fn failure(o: &crate::rule::Outcome) -> (String, String) {
    match o {
        crate::rule::Outcome::Fail { message, fix, .. } => (message.clone(), fix.clone()),
        other => panic!("expected failure, got {other:?}"),
    }
}

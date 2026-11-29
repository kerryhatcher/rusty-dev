//! Rules for the toolchain and lockfile.

use super::get;
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new("toolchain/lockfile", Tier::L1, "dependencies.md", lockfile),
        FnRule::new("toolchain/pinned", Tier::L2, "scaffolding.md", pinned),
    ]
}

fn pinned(p: &Project) -> Outcome {
    let fix =
        "Create rust-toolchain.toml with `channel` and `components = [\"rustfmt\", \"clippy\"]`.";
    let Some(t) = p.toolchain.as_ref() else {
        return Outcome::fail_at(
            "rust-toolchain.toml is missing or invalid",
            fix,
            "rust-toolchain.toml",
            None,
        );
    };
    let mut missing = Vec::new();
    if get(t, &["toolchain", "channel"]).is_none() {
        missing.push("channel".to_string());
    }
    let comps: Vec<&str> = get(t, &["toolchain", "components"])
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    for c in ["rustfmt", "clippy"] {
        if !comps.contains(&c) {
            missing.push(c.to_string());
        }
    }
    if missing.is_empty() {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            format!("rust-toolchain.toml is missing: {}", missing.join(", ")),
            fix,
            "rust-toolchain.toml",
            None,
        )
    }
}

fn has_bin(p: &Project) -> bool {
    p.all_manifests()
        .into_iter()
        .any(|(_, m)| m.contains_key("bin"))
        || crate::project::target_files(p)
            .bins
            .iter()
            .any(|f| p.root.join(f).is_file())
}

fn lockfile(p: &Project) -> Outcome {
    if !has_bin(p) {
        return Outcome::Skipped("library only: lockfile is optional".to_string());
    }
    if p.exists("Cargo.lock") {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            "Cargo.lock is missing",
            "Run `cargo generate-lockfile` and commit Cargo.lock.",
            "Cargo.lock",
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{failure, passes, project};

    #[test]
    fn pinned_rule() {
        let ok = "[toolchain]\nchannel=\"1.90.0\"\ncomponents=[\"rustfmt\",\"clippy\"]\n";
        let (_d, p) = project(&[("rust-toolchain.toml", ok)]);
        assert!(passes(&pinned(&p)));
        let (_d, p) = project(&[]);
        assert!(failure(&pinned(&p)).0.contains("rust-toolchain.toml"));
        let (_d, p) = project(&[("rust-toolchain.toml", "[toolchain]\nchannel=\"stable\"\n")]);
        let (msg, _) = failure(&pinned(&p));
        assert!(msg.contains("rustfmt") && msg.contains("clippy"), "{msg}");
    }

    #[test]
    fn lockfile_required_for_binaries() {
        let (_d, p) = project(&[("src/main.rs", "fn main(){}"), ("Cargo.lock", "")]);
        assert!(passes(&lockfile(&p)));
        let (_d, p) = project(&[("src/main.rs", "fn main(){}")]);
        assert!(failure(&lockfile(&p)).0.contains("Cargo.lock"));
    }

    #[test]
    fn lockfile_skipped_for_libraries() {
        let (_d, p) = project(&[("src/lib.rs", "")]);
        assert!(matches!(lockfile(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn lockfile_required_for_src_bin_binaries() {
        let (_d, p) = project(&[("src/bin/tool.rs", "fn main(){}")]);
        assert!(failure(&lockfile(&p)).0.contains("Cargo.lock"));
        let (_d, p) = project(&[("src/bin/tool.rs", "fn main(){}"), ("Cargo.lock", "")]);
        assert!(passes(&lockfile(&p)));
        let (_d, p) = project(&[
            ("Cargo.toml", "[package]\nname=\"x\"\nautobins = false\n"),
            ("src/bin/tool.rs", "fn main(){}"),
        ]);
        assert!(matches!(lockfile(&p), Outcome::Skipped(_)));
    }
}

//! Rules for a Verus project. They apply only when a package opts in with
//! `[package.metadata.verus]` and `verify = true`. A project without the opt-in is not scored.
//! The rules read files. They show that a control is present. The CI job is the evidence
//! that the proof obligations passed.

use std::path::PathBuf;

use super::{get, slash};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

const GUIDE: &str = "formal-verification.md";

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    let rule = |id, tier, check| FnRule::new(id, tier, GUIDE, check).when(verifies);
    vec![
        rule("verus/vstd-pinned", Tier::L2, vstd_pinned),
        rule("verus/ci-verify-job", Tier::L2, ci_verify_job),
        rule("verus/release-checksum", Tier::L2, release_checksum),
        rule("verus/no-cheating", Tier::L3, no_cheating),
        rule("verus/trust-statement", Tier::L3, trust_statement),
    ]
}

/// A package that opted in: its directory (relative to the project root) and its manifest.
struct Opted<'a> {
    dir: PathBuf,
    manifest: &'a toml::Table,
}

impl Opted<'_> {
    fn file(&self) -> String {
        slash(&self.dir.join("Cargo.toml"))
    }
}

/// Packages with `[package.metadata.verus] verify = true`: the root package and each
/// workspace member.
fn opted_in(p: &Project) -> Vec<Opted<'_>> {
    let verify = |m: &toml::Table| {
        get(m, &["package", "metadata", "verus", "verify"]).and_then(toml::Value::as_bool)
            == Some(true)
    };
    let mut out = Vec::new();
    if let Some(m) = p.manifest.as_ref().filter(|m| verify(m)) {
        out.push(Opted {
            dir: PathBuf::new(),
            manifest: m,
        });
    }
    out.extend(
        p.members
            .iter()
            .filter(|m| verify(&m.manifest))
            .map(|m| Opted {
                dir: m.dir.clone(),
                manifest: &m.manifest,
            }),
    );
    out
}

fn verifies(p: &Project) -> bool {
    !opted_in(p).is_empty()
}

/// The version requirement of `vstd` for a package. `workspace = true` reads the workspace table.
fn vstd_requirement(p: &Project, o: &Opted<'_>) -> Option<String> {
    let dep = get(o.manifest, &["dependencies", "vstd"])?;
    let from = |v: &toml::Value| match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Table(t) => t
            .get("version")
            .and_then(toml::Value::as_str)
            .map(str::to_string),
        _ => None,
    };
    let inherits = dep
        .as_table()
        .and_then(|t| t.get("workspace"))
        .and_then(toml::Value::as_bool)
        == Some(true);
    if inherits {
        let root = p.manifest.as_ref()?;
        from(get(root, &["workspace", "dependencies", "vstd"])?)
    } else {
        from(dep)
    }
}

fn vstd_pinned(p: &Project) -> Outcome {
    let mut problems = Vec::new();
    let mut first_file = None;
    for o in opted_in(p) {
        let problem = match vstd_requirement(p, &o) {
            None => "has no `vstd` dependency with a version".to_string(),
            Some(r) if r.trim_start().starts_with('=') => continue,
            Some(r) => format!("uses `vstd = \"{r}\"`, which is not an exact version"),
        };
        first_file.get_or_insert_with(|| o.file());
        problems.push(format!("{}: {problem}", o.file()));
    }
    match first_file {
        None => Outcome::Pass,
        Some(file) => Outcome::fail_at(
            problems.join("; "),
            "Write the `vstd` version of the pinned Verus release with `=`, for example `vstd = \"=0.0.0-2026-12-06-0432\"`. `cargo verus new` writes it.",
            file,
            None,
        ),
    }
}

/// True when some workflow line runs the Verus proof, with `cargo verus` or `verus`.
fn ci_verify_job(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped("no workflow files".to_string());
    }
    let ok = p.workflow_text().lines().any(|l| {
        let l = l.trim_start();
        [
            "cargo verus verify",
            "cargo verus focus",
            "cargo verus build",
        ]
        .iter()
        .any(|c| l.contains(c))
    });
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(
            "No workflow runs `cargo verus verify`, `focus`, or `build`",
            "Add the Verus job from the guide. It runs `cargo verus verify --locked`.",
        )
    }
}

/// True when a workflow installs Verus and checks a checksum of the download.
fn release_checksum(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped("no workflow files".to_string());
    }
    let ok = p.workflows.iter().any(|w| {
        w.text.contains("verus-lang/verus")
            && (w.text.contains("sha256sum") || w.text.contains("shasum"))
    });
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(
            "No workflow downloads a pinned Verus release and checks its sha256",
            "Download the release asset by tag in CI and run `sha256sum -c` with the digest from `versions.env`.",
        )
    }
}

fn no_cheating(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped("no workflow files".to_string());
    }
    let ok = p
        .workflow_text()
        .lines()
        .any(|l| l.contains("verus") && l.contains("--no-cheating"));
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(
            "No workflow runs Verus with --no-cheating",
            "Add `cargo verus focus --locked -- --no-cheating`. It rejects `assume`, `admit`, and `external_body` in your crate.",
        )
    }
}

fn trust_statement(p: &Project) -> Outcome {
    let mut candidates = vec![PathBuf::from("VERIFICATION.md")];
    candidates.extend(
        opted_in(p)
            .into_iter()
            .map(|o| o.dir.join("VERIFICATION.md")),
    );
    let ok = candidates.iter().any(|c| {
        p.read(&slash(c))
            .is_some_and(|t| ["Verus", "vstd", "Z3"].iter().all(|w| t.contains(w)))
    });
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            "VERIFICATION.md is missing or does not name the trusted base",
            "Write VERIFICATION.md from the guide. Name Verus, Z3, `vstd`, and every assumption.",
            "VERIFICATION.md",
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{failure, passes, project};

    const OPTED: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nvstd = \"=0.0.0-2026-12-06-0432\"\n\n[package.metadata.verus]\nverify = true\n";
    const CI: &str = "name: v\non: push\njobs:\n  v:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: |\n          curl -fsSL -o v.zip https://github.com/verus-lang/verus/releases/download/x/v.zip\n          echo \"abc  v.zip\" | sha256sum -c -\n      - run: cargo verus verify --locked\n      - run: cargo verus focus --locked -- --no-cheating\n";

    fn run(id: &str, files: &[(&str, &str)]) -> Outcome {
        let (_d, p) = project(files);
        let rule = rules()
            .into_iter()
            .find(|r| crate::rule::Rule::id(r) == id)
            .unwrap();
        crate::rule::Rule::check(&rule, &p)
    }

    #[test]
    fn rules_apply_only_with_an_opt_in() {
        let (_d, none) = project(&[(
            "Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
        )]);
        let (_d1, off) = project(&[(
            "Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[package.metadata.verus]\nverify = false\n",
        )]);
        let (_d2, on) = project(&[("Cargo.toml", OPTED)]);
        assert!(!verifies(&none));
        assert!(!verifies(&off));
        assert!(verifies(&on));
    }

    #[test]
    fn engine_omits_the_rules_without_an_opt_in_and_scores_them_with_one() {
        let rules = crate::rules::all();
        let config = crate::config::Config::default();
        let (_d, none) = project(&[(
            "Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
        )]);
        let report = crate::engine::evaluate(&none, &rules, &config);
        assert!(report.findings.iter().all(|f| !f.id.starts_with("verus/")));
        let (_d2, some) = project(&[("Cargo.toml", OPTED)]);
        let report = crate::engine::evaluate(&some, &rules, &config);
        assert_eq!(
            report
                .findings
                .iter()
                .filter(|f| f.id.starts_with("verus/"))
                .count(),
            5
        );
    }

    #[test]
    fn workspace_member_opt_in_is_found() {
        let ws = "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"3\"\n";
        let a = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n";
        let (_d, p) = project(&[
            ("Cargo.toml", ws),
            ("crates/a/Cargo.toml", a),
            ("crates/b/Cargo.toml", OPTED),
        ]);
        let found = opted_in(&p);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].dir, PathBuf::from("crates/b"));
    }

    #[test]
    fn vstd_must_be_an_exact_version() {
        assert!(passes(&run("verus/vstd-pinned", &[("Cargo.toml", OPTED)])));
        let loose = OPTED.replace("\"=0.0.0-2026-12-06-0432\"", "\"0.0.0-2026-12-06-0432\"");
        let (m, fix) = failure(&run("verus/vstd-pinned", &[("Cargo.toml", &loose)]));
        assert!(m.contains("not an exact version"), "{m}");
        assert!(fix.contains('='));
        let none = OPTED.replace("vstd = \"=0.0.0-2026-12-06-0432\"\n", "");
        let (m, _) = failure(&run("verus/vstd-pinned", &[("Cargo.toml", &none)]));
        assert!(m.contains("no `vstd` dependency"), "{m}");
        let table = OPTED.replace(
            "vstd = \"=0.0.0-2026-12-06-0432\"",
            "vstd = { version = \"=0.0.0-2026-12-06-0432\" }",
        );
        assert!(passes(&run("verus/vstd-pinned", &[("Cargo.toml", &table)])));
    }

    #[test]
    fn vstd_inherited_from_the_workspace_is_read() {
        let ws = "[workspace]\nmembers = [\"b\"]\nresolver = \"3\"\n\n[workspace.dependencies]\nvstd = \"=0.0.0-2026-12-06-0432\"\n";
        let b = OPTED.replace(
            "vstd = \"=0.0.0-2026-12-06-0432\"",
            "vstd = { workspace = true }",
        );
        assert!(passes(&run(
            "verus/vstd-pinned",
            &[("Cargo.toml", ws), ("b/Cargo.toml", &b)]
        )));
        let loose = ws.replace("\"=0.0", "\"0.0");
        assert!(!passes(&run(
            "verus/vstd-pinned",
            &[("Cargo.toml", &loose), ("b/Cargo.toml", &b)]
        )));
    }

    #[test]
    fn ci_rules_look_for_the_commands() {
        let with = [("Cargo.toml", OPTED), (".github/workflows/v.yml", CI)];
        for id in [
            "verus/ci-verify-job",
            "verus/release-checksum",
            "verus/no-cheating",
        ] {
            assert!(passes(&run(id, &with)), "{id}");
        }
        let bare = "name: v\non: push\njobs:\n  v:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: cargo test\n";
        let without = [("Cargo.toml", OPTED), (".github/workflows/v.yml", bare)];
        for id in [
            "verus/ci-verify-job",
            "verus/release-checksum",
            "verus/no-cheating",
        ] {
            assert!(!passes(&run(id, &without)), "{id}");
        }
        // No workflow files: the CI rules are skipped, not failed.
        let none = [("Cargo.toml", OPTED)];
        assert!(matches!(
            run("verus/ci-verify-job", &none),
            Outcome::Skipped(_)
        ));
    }

    #[test]
    fn no_cheating_must_be_on_a_verus_command() {
        let other = CI.replace(
            "cargo verus focus --locked -- --no-cheating",
            "cargo build # --no-cheating",
        );
        assert!(!passes(&run(
            "verus/no-cheating",
            &[("Cargo.toml", OPTED), (".github/workflows/v.yml", &other)]
        )));
    }

    #[test]
    fn trust_statement_must_name_the_trusted_base() {
        let good = "Trusted: Verus, Z3, and vstd.\n";
        assert!(passes(&run(
            "verus/trust-statement",
            &[("Cargo.toml", OPTED), ("VERIFICATION.md", good)]
        )));
        let weak = "Trusted: Verus.\n";
        assert!(!passes(&run(
            "verus/trust-statement",
            &[("Cargo.toml", OPTED), ("VERIFICATION.md", weak)]
        )));
        assert!(!passes(&run(
            "verus/trust-statement",
            &[("Cargo.toml", OPTED)]
        )));
    }

    #[test]
    fn lean_and_verus_rules_apply_independently() {
        let files = [
            ("Cargo.toml", OPTED),
            ("proofs/lean-toolchain", "leanprover/lean4:v4.36.0\n"),
            (
                "proofs/lakefile.lean",
                "import Lake\nopen Lake DSL\npackage «g»\n",
            ),
            ("proofs/lake-manifest.json", "{}"),
        ];
        let rules = crate::rules::all();
        let config = crate::config::Config::default();
        let (_d, p) = project(&files);
        let report = crate::engine::evaluate(&p, &rules, &config);
        let count = |prefix: &str| {
            report
                .findings
                .iter()
                .filter(|f| f.id.starts_with(prefix))
                .count()
        };
        assert_eq!(count("verus/"), 5);
        assert_eq!(count("verification/"), 9);
    }
}

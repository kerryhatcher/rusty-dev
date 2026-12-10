//! Rules for release automation.

use super::check;
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new("release/release-plz", Tier::L3, "releases.md", release_plz),
        FnRule::new(
            "release/trusted-publishing",
            Tier::L3,
            "releases.md",
            trusted_publishing,
        ),
        FnRule::new("release/provenance", Tier::L3, "releases.md", provenance),
        FnRule::new("release/sbom", Tier::L3, "releases.md", sbom),
    ]
}

fn lower(p: &Project) -> String {
    p.workflow_text().to_lowercase()
}

fn release_plz(p: &Project) -> Outcome {
    check(
        p.repo_exists("release-plz.toml")
            || p.repo_exists(".release-plz.toml")
            || lower(p).contains("release-plz"),
        "release-plz is not set up",
        "Add release-plz.toml and a release-plz workflow.",
    )
}

/// Visit every value in a YAML document.
fn walk_yaml<'a>(
    v: &'a saphyr::YamlOwned,
    f: &mut impl FnMut(Option<&'a str>, &'a saphyr::YamlOwned),
) {
    use saphyr::YamlOwned as Value;
    match v {
        Value::Mapping(m) => {
            for (k, child) in m {
                f(k.as_str(), child);
                walk_yaml(child, f);
            }
        }
        Value::Sequence(s) => {
            for child in s {
                walk_yaml(child, f);
            }
        }
        _ => {}
    }
}

/// True when the text reads the stored secret `CARGO_REGISTRY_TOKEN` in an expression.
fn reads_stored_registry_token(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("secrets.cargo_registry_token")
        || t.contains("secrets['cargo_registry_token']")
        || t.contains("secrets[\"cargo_registry_token\"]")
}

fn trusted_publishing(p: &Project) -> Outcome {
    let (mut oidc, mut stored_secret) = (false, false);
    for w in &p.workflows {
        walk_yaml(&w.doc, &mut |key, value| {
            if key == Some("id-token") && value.as_str() == Some("write") {
                oidc = true;
            }
            if value.as_str().is_some_and(reads_stored_registry_token) {
                stored_secret = true;
            }
        });
    }
    if !oidc {
        return Outcome::fail(
            "No workflow has `id-token: write` for Trusted Publishing",
            "Give the release job `id-token: write` and use crates.io Trusted Publishing.",
        );
    }
    check(
        !stored_secret,
        "A workflow reads the long-lived secret CARGO_REGISTRY_TOKEN",
        "Remove the secret and use OIDC Trusted Publishing. A temporary token from the auth action is fine.",
    )
}

fn provenance(p: &Project) -> Outcome {
    let t = lower(p);
    check(
        t.contains("attest-build-provenance") || t.contains("actions/attest") || t.contains("slsa"),
        "No workflow creates build provenance attestations",
        "Add `actions/attest` to the release workflow. Pin it to a full commit SHA. `actions/attest-build-provenance` is only a wrapper around it.",
    )
}

fn sbom(p: &Project) -> Outcome {
    let t = lower(p);
    check(
        t.contains("sbom") || t.contains("cyclonedx"),
        "No workflow creates an SBOM",
        "Generate an SBOM with `cargo cyclonedx` or `cargo sbom` in the release workflow.",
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

    const WF: &str = ".github/workflows/release.yml";

    #[test]
    fn rules_pass_and_fail() {
        run(&[
            (
                "release-plz-file",
                release_plz,
                &[("release-plz.toml", "")],
                &[],
            ),
            (
                "release-plz-wf",
                release_plz,
                &[(WF, "uses: release-plz/action@abc")],
                &[(WF, "x: 1")],
            ),
            (
                "trusted",
                trusted_publishing,
                &[(WF, "permissions:\n  id-token: write\n")],
                &[(WF, "x: 1")],
            ),
            (
                "trusted-token",
                trusted_publishing,
                &[(WF, "permissions:\n  id-token: write\n")],
                &[(
                    WF,
                    "id-token: write\nenv:\n  T: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
                )],
            ),
            (
                "provenance",
                provenance,
                &[(WF, "uses: actions/attest-build-provenance@abc")],
                &[(WF, "x: 1")],
            ),
            (
                "sbom",
                sbom,
                &[(WF, "run: cargo cyclonedx")],
                &[(WF, "x: 1")],
            ),
            ("sbom-word", sbom, &[(WF, "run: make SBOM")], &[]),
        ]);
    }

    #[test]
    fn trusted_publishing_inspects_credential_references() {
        let comment = "# do not set CARGO_REGISTRY_TOKEN\npermissions:\n  id-token: write\n";
        let (_d, p) = project(&[(WF, comment)]);
        assert!(passes(&trusted_publishing(&p)));
        let temp = "permissions:\n  id-token: write\njobs:\n  a:\n    steps:\n      - id: auth\n        uses: rust-lang/crates-io-auth-action@abc\n      - run: cargo publish\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n";
        let (_d, p) = project(&[(WF, temp)]);
        assert!(passes(&trusted_publishing(&p)));
        let stored = "permissions:\n  id-token: write\njobs:\n  a:\n    steps:\n      - run: cargo publish\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
        let (_d, p) = project(&[(WF, stored)]);
        assert!(!passes(&trusted_publishing(&p)));
        let bracket =
            "permissions:\n  id-token: write\nenv:\n  T: ${{ secrets['CARGO_REGISTRY_TOKEN'] }}\n";
        let (_d, p) = project(&[(WF, bracket)]);
        assert!(!passes(&trusted_publishing(&p)));
    }

    #[test]
    fn provenance_fix_recommends_actions_attest() {
        let (_d, p) = crate::testutil::project(&[(WF, "x: 1")]);
        let (_, fix) = crate::testutil::failure(&provenance(&p));
        assert!(fix.contains("`actions/attest`"), "{fix}");
        assert!(fix.contains("full commit SHA"), "{fix}");
    }
}

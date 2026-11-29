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
        p.exists("release-plz.toml")
            || p.exists(".release-plz.toml")
            || lower(p).contains("release-plz"),
        "release-plz is not set up",
        "Add release-plz.toml and a release-plz workflow.",
    )
}

fn trusted_publishing(p: &Project) -> Outcome {
    let text = p.workflow_text();
    if !text.contains("id-token: write") {
        return Outcome::fail(
            "No workflow has `id-token: write` for Trusted Publishing",
            "Give the release job `id-token: write` and use crates.io Trusted Publishing.",
        );
    }
    check(
        !text.contains("CARGO_REGISTRY_TOKEN"),
        "A workflow uses the long-lived CARGO_REGISTRY_TOKEN secret",
        "Remove CARGO_REGISTRY_TOKEN and use OIDC Trusted Publishing.",
    )
}

fn provenance(p: &Project) -> Outcome {
    let t = lower(p);
    check(
        t.contains("attest-build-provenance") || t.contains("actions/attest") || t.contains("slsa"),
        "No workflow creates build provenance attestations",
        "Add `actions/attest-build-provenance` to the release workflow.",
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
}

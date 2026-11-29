//! Shared helpers for integration tests.

use std::path::PathBuf;

use rusty_check::report::{Gate, ProjectInfo, Report, SCHEMA_VERSION, Summary, TierScore};
use rusty_check::rule::{Finding, ProjectType, Severity, Status, Tier};

fn finding(
    id: &str,
    tier: Tier,
    severity: Severity,
    status: Status,
    message: &str,
    fix: &str,
) -> Finding {
    Finding {
        id: id.to_string(),
        tier,
        severity,
        status,
        message: message.to_string(),
        fix: fix.to_string(),
        guide_url: format!("https://example.test/{id}.md"),
        path: None,
        line: None,
    }
}

/// A fixed report with one finding of each kind.
pub fn sample_report() -> Report {
    let mut edition = finding(
        "cargo/edition-2024",
        Tier::L1,
        Severity::Error,
        Status::Fail,
        "edition is 2021",
        "Set `edition = \"2024\"`.",
    );
    edition.path = Some(PathBuf::from("Cargo.toml"));
    edition.line = Some(4);
    let findings = vec![
        edition,
        finding(
            "cargo/rust-version",
            Tier::L1,
            Severity::Error,
            Status::Pass,
            "",
            "",
        ),
        finding(
            "ci/msrv-job",
            Tier::L2,
            Severity::Warn,
            Status::Fail,
            "No CI job checks the MSRV",
            "Add an `msrv` job.",
        ),
        finding(
            "ci/scheduled",
            Tier::L3,
            Severity::Info,
            Status::Fail,
            "No schedule trigger",
            "Add a cron trigger.",
        ),
        finding(
            "supply-chain/vet",
            Tier::L3,
            Severity::Info,
            Status::Skipped,
            "not checked",
            "",
        ),
        finding(
            "governance/codeowners",
            Tier::L3,
            Severity::Info,
            Status::Exempt,
            "solo maintainer",
            "",
        ),
    ];
    Report {
        schema_version: SCHEMA_VERSION,
        project: ProjectInfo {
            path: PathBuf::from("/work/demo"),
            project_type: ProjectType::CliTui,
        },
        level_reached: 0,
        target_level: 2,
        scores: [
            TierScore {
                tier: Tier::L1,
                passed: 1,
                total: 2,
                percent: 50.0,
            },
            TierScore {
                tier: Tier::L2,
                passed: 0,
                total: 1,
                percent: 0.0,
            },
            TierScore {
                tier: Tier::L3,
                passed: 0,
                total: 1,
                percent: 0.0,
            },
        ],
        gate: Gate {
            passed: false,
            reason:
                "1 failing rule(s) at or above the fail-on threshold; level 0 reached, target 2"
                    .to_string(),
        },
        findings,
        summary: Summary {
            passed: 1,
            failed: 3,
            skipped: 1,
            exempt: 1,
            errors: 1,
            warnings: 1,
            infos: 1,
        },
    }
}

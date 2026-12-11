//! Run rules and build the report.

use std::path::PathBuf;

use crate::config::{Config, FailOn};
use crate::gate;
use crate::project::Project;
use crate::report::{Gate, ProjectInfo, Report, SCHEMA_VERSION, Summary, TierScore};
use crate::rule::{Finding, GUIDE_BASE, Outcome, Rule, Severity, Status, Tier};

/// ID of the built-in finding for files that do not parse.
pub const PARSE_ERROR_ID: &str = "project/parse-error";

/// Run `rules` against `project` and build the report.
#[must_use]
pub fn evaluate(project: &Project, rules: &[Box<dyn Rule>], config: &Config) -> Report {
    let mut findings = Vec::new();
    for rule in rules {
        let types = rule.applies_to();
        if !types.is_empty() && !types.contains(&project.project_type) {
            continue;
        }
        if !rule.applies(project) {
            continue;
        }
        let Some(severity) =
            resolve_severity(rule.id(), rule.tier(), rule.default_severity(), config)
        else {
            continue;
        };
        let guide_url = format!("{GUIDE_BASE}{}", rule.guide());
        let finding = if let Some(reason) = config.exempt.get(rule.id()) {
            make(
                rule.id(),
                rule.tier(),
                severity,
                Status::Exempt,
                reason,
                "",
                guide_url,
            )
        } else {
            match rule.check(project) {
                Outcome::Pass => make(
                    rule.id(),
                    rule.tier(),
                    severity,
                    Status::Pass,
                    "",
                    "",
                    guide_url,
                ),
                Outcome::Skipped(reason) => make(
                    rule.id(),
                    rule.tier(),
                    severity,
                    Status::Skipped,
                    &reason,
                    "",
                    guide_url,
                ),
                Outcome::Fail {
                    message,
                    fix,
                    path,
                    line,
                } => {
                    let mut f = make(
                        rule.id(),
                        rule.tier(),
                        severity,
                        Status::Fail,
                        &message,
                        &fix,
                        guide_url,
                    );
                    f.path = path.map(|p| PathBuf::from(crate::rules::slash(&p)));
                    f.line = line;
                    f
                }
            }
        };
        findings.push(finding);
    }
    parse_error_findings(project, config, &mut findings);
    build_report(project, config, findings)
}

fn resolve_severity(id: &str, tier: Tier, default: Severity, config: &Config) -> Option<Severity> {
    let sev = config
        .rules
        .get(id)
        .copied()
        .unwrap_or(if tier.number() <= config.target_level {
            default
        } else {
            Severity::Info
        });
    (sev != Severity::Off).then_some(sev)
}

fn make(
    id: &str,
    tier: Tier,
    severity: Severity,
    status: Status,
    message: &str,
    fix: &str,
    guide_url: String,
) -> Finding {
    Finding {
        id: id.to_string(),
        tier,
        severity,
        status,
        message: message.to_string(),
        fix: fix.to_string(),
        guide_url,
        path: None,
        line: None,
    }
}

fn parse_error_findings(project: &Project, config: &Config, out: &mut Vec<Finding>) {
    if project.parse_errors.is_empty() {
        return;
    }
    let Some(severity) = resolve_severity(PARSE_ERROR_ID, Tier::L1, Severity::Error, config) else {
        return;
    };
    let guide = format!("{GUIDE_BASE}scaffolding.md");
    if let Some(reason) = config.exempt.get(PARSE_ERROR_ID) {
        out.push(make(
            PARSE_ERROR_ID,
            Tier::L1,
            severity,
            Status::Exempt,
            reason,
            "",
            guide,
        ));
        return;
    }
    for (path, err) in &project.parse_errors {
        let mut f = make(
            PARSE_ERROR_ID,
            Tier::L1,
            severity,
            Status::Fail,
            &format!("Cannot parse {}: {err}", crate::rules::slash(path)),
            "Correct the syntax of the file.",
            guide.clone(),
        );
        f.path = Some(PathBuf::from(crate::rules::slash(path)));
        out.push(f);
    }
}

fn build_report(project: &Project, config: &Config, findings: Vec<Finding>) -> Report {
    let counts = |tier: Tier| {
        let mut passed = 0u32;
        let mut total = 0u32;
        for f in findings.iter().filter(|f| f.tier == tier) {
            match f.status {
                Status::Pass => {
                    passed += 1;
                    total += 1;
                }
                Status::Fail => total += 1,
                Status::Skipped | Status::Exempt => {}
            }
        }
        TierScore {
            tier,
            passed,
            total,
            percent: if total == 0 {
                100.0
            } else {
                f64::from(passed) / f64::from(total) * 100.0
            },
        }
    };
    let scores = [counts(Tier::L1), counts(Tier::L2), counts(Tier::L3)];
    let full = |s: &TierScore| gate::tier_full(s.passed, s.total);
    let level_reached = gate::level_reached(full(&scores[0]), full(&scores[1]), full(&scores[2]));

    let mut summary = Summary::default();
    for f in &findings {
        match f.status {
            Status::Pass => summary.passed += 1,
            Status::Skipped => summary.skipped += 1,
            Status::Exempt => summary.exempt += 1,
            Status::Fail => {
                summary.failed += 1;
                match f.severity {
                    Severity::Error => summary.errors += 1,
                    Severity::Warn => summary.warnings += 1,
                    Severity::Info | Severity::Off => summary.infos += 1,
                }
            }
        }
    }
    let gate = gate_for(config, &summary, level_reached);
    Report {
        schema_version: SCHEMA_VERSION,
        project: ProjectInfo {
            path: project.root.clone(),
            project_type: project.project_type,
        },
        level_reached,
        target_level: config.target_level,
        scores,
        gate,
        findings,
        summary,
    }
}

fn gate_for(config: &Config, summary: &Summary, level: u8) -> Gate {
    let threshold = match config.fail_on {
        FailOn::Never => gate::Threshold::Never,
        FailOn::Error => gate::Threshold::Error,
        FailOn::Warn => gate::Threshold::Warn,
    };
    // `gate_passed` is the decision with proofs (proofs/Gate/Spec.lean). `blocking` only gives
    // the number for the message.
    let passed = gate::gate_passed(threshold, summary.errors, summary.warnings);
    if !passed {
        let blocking = gate::blocking(threshold, summary.errors, summary.warnings);
        Gate {
            passed: false,
            reason: format!(
                "{blocking} failing rule(s) at or above the fail-on threshold; level {level} reached, target {}",
                config.target_level
            ),
        }
    } else if config.fail_on == FailOn::Never {
        Gate {
            passed: true,
            reason: "fail-on is never; level {level} reached"
                .replace("{level}", &level.to_string()),
        }
    } else {
        Gate {
            passed: true,
            reason: format!(
                "no failing rule at or above the fail-on threshold; level {level} reached, target {}",
                config.target_level
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, FailOn};
    use crate::rule::{Outcome, ProjectType, Rule, Severity, Status, Tier};
    use std::fs;
    use tempfile::TempDir;

    fn summary(errors: u32, warnings: u32) -> Summary {
        Summary {
            passed: 0,
            failed: errors.saturating_add(warnings),
            skipped: 0,
            exempt: 0,
            errors,
            warnings,
            infos: 0,
        }
    }

    #[test]
    fn gate_uses_the_proven_decision_for_every_threshold() {
        let cases = [
            (FailOn::Error, 0, 5, true),
            (FailOn::Error, 1, 0, false),
            (FailOn::Warn, 0, 1, false),
            (FailOn::Warn, 0, 0, true),
            (FailOn::Never, 7, 7, true),
            // The counts that overflowed `u32` before the sum saturated.
            (FailOn::Warn, u32::MAX, u32::MAX, false),
            (FailOn::Error, u32::MAX, u32::MAX, false),
            (FailOn::Never, u32::MAX, u32::MAX, true),
        ];
        for (fail_on, errors, warnings, expected) in cases {
            let config = Config {
                fail_on,
                ..Config::default()
            };
            let gate = gate_for(&config, &summary(errors, warnings), 1);
            assert_eq!(gate.passed, expected, "{fail_on:?} {errors} {warnings}");
        }
    }

    struct Stub {
        id: &'static str,
        tier: Tier,
        pass: bool,
        types: &'static [ProjectType],
    }

    impl Rule for Stub {
        fn id(&self) -> &'static str {
            self.id
        }
        fn tier(&self) -> Tier {
            self.tier
        }
        fn applies_to(&self) -> &'static [ProjectType] {
            self.types
        }
        fn guide(&self) -> &'static str {
            "scaffolding.md"
        }
        fn check(&self, _: &Project) -> Outcome {
            if self.pass {
                Outcome::Pass
            } else {
                Outcome::fail("bad", "fix it")
            }
        }
    }

    fn stub(id: &'static str, tier: Tier, pass: bool) -> Box<dyn Rule> {
        Box::new(Stub {
            id,
            tier,
            pass,
            types: &[],
        })
    }

    fn project() -> (TempDir, Project) {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        let p = Project::load(d.path(), None).unwrap();
        (d, p)
    }

    fn cfg(level: u8) -> Config {
        Config {
            target_level: level,
            ..Config::default()
        }
    }

    fn find<'a>(r: &'a Report, id: &str) -> &'a Finding {
        r.findings.iter().find(|f| f.id == id).unwrap()
    }

    #[test]
    fn above_target_rules_are_info() {
        let (_d, p) = project();
        let r = evaluate(
            &p,
            &[stub("a/l1", Tier::L1, false), stub("a/l3", Tier::L3, false)],
            &cfg(1),
        );
        assert_eq!(find(&r, "a/l1").severity, Severity::Error);
        assert_eq!(find(&r, "a/l3").severity, Severity::Info);
        assert!(!r.gate.passed);
    }

    #[test]
    fn failing_only_above_target_passes_gate() {
        let (_d, p) = project();
        let r = evaluate(
            &p,
            &[stub("a/l1", Tier::L1, true), stub("a/l3", Tier::L3, false)],
            &cfg(1),
        );
        assert!(r.gate.passed, "{}", r.gate.reason);
        // No L2 rules exist here, so L2 passes with no rules and L3 fails.
        assert_eq!(r.level_reached, 2);
    }

    #[test]
    fn rules_override_sets_severity() {
        let (_d, p) = project();
        let mut c = cfg(1);
        c.rules.insert("a/l3".into(), Severity::Error);
        c.rules.insert("a/l1".into(), Severity::Warn);
        let r = evaluate(
            &p,
            &[stub("a/l1", Tier::L1, false), stub("a/l3", Tier::L3, false)],
            &c,
        );
        assert_eq!(find(&r, "a/l3").severity, Severity::Error);
        assert_eq!(find(&r, "a/l1").severity, Severity::Warn);
    }

    #[test]
    fn off_omits_rule() {
        let (_d, p) = project();
        let mut c = cfg(1);
        c.rules.insert("a/l1".into(), Severity::Off);
        let r = evaluate(&p, &[stub("a/l1", Tier::L1, false)], &c);
        assert_eq!(r.findings.len(), 0);
        assert!(r.gate.passed);
    }

    #[test]
    fn exempt_excluded_from_scores() {
        let (_d, p) = project();
        let mut c = cfg(1);
        c.exempt.insert("a/l1".into(), "solo".into());
        let r = evaluate(
            &p,
            &[stub("a/l1", Tier::L1, false), stub("a/l1b", Tier::L1, true)],
            &c,
        );
        let f = find(&r, "a/l1");
        assert_eq!(f.status, Status::Exempt);
        assert_eq!(f.message, "solo");
        assert_eq!(r.scores[0].total, 1);
        assert_eq!(r.scores[0].passed, 1);
        assert!(r.gate.passed);
    }

    #[test]
    fn level_reached_requires_all_lower_tiers() {
        let (_d, p) = project();
        let rules = [
            stub("a/l1", Tier::L1, false),
            stub("a/l2", Tier::L2, true),
            stub("a/l3", Tier::L3, true),
        ];
        assert_eq!(evaluate(&p, &rules, &cfg(1)).level_reached, 0);
        let rules = [
            stub("a/l1", Tier::L1, true),
            stub("a/l2", Tier::L2, false),
            stub("a/l3", Tier::L3, true),
        ];
        assert_eq!(evaluate(&p, &rules, &cfg(1)).level_reached, 1);
        let rules = [
            stub("a/l1", Tier::L1, true),
            stub("a/l2", Tier::L2, true),
            stub("a/l3", Tier::L3, true),
        ];
        let r = evaluate(&p, &rules, &cfg(3));
        assert_eq!(r.level_reached, 3);
        assert!((r.scores[2].percent - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn gate_fails_when_in_scope_rule_fails() {
        let (_d, p) = project();
        let r = evaluate(&p, &[stub("a/l2", Tier::L2, false)], &cfg(2));
        assert!(!r.gate.passed);
        assert_ne!(r.gate.reason, "");
    }

    #[test]
    fn gate_fail_on_warn() {
        let (_d, p) = project();
        let mut c = cfg(1);
        c.rules.insert("a/l1".into(), Severity::Warn);
        let rules = [stub("a/l1", Tier::L1, false)];
        assert!(evaluate(&p, &rules, &c).gate.passed);
        c.fail_on = FailOn::Warn;
        assert!(!evaluate(&p, &rules, &c).gate.passed);
    }

    #[test]
    fn fail_on_never_always_passes() {
        let (_d, p) = project();
        let mut c = cfg(3);
        c.fail_on = FailOn::Never;
        assert!(
            evaluate(&p, &[stub("a/l1", Tier::L1, false)], &c)
                .gate
                .passed
        );
    }

    #[test]
    fn rules_for_other_project_types_are_omitted() {
        let (_d, p) = project();
        let rules: Vec<Box<dyn Rule>> = vec![Box::new(Stub {
            id: "cli/x",
            tier: Tier::L1,
            pass: false,
            types: &[ProjectType::CliTui],
        })];
        assert_eq!(evaluate(&p, &rules, &cfg(1)).findings.len(), 0);
    }

    #[test]
    fn skipped_rules_do_not_count() {
        struct Sk;
        impl Rule for Sk {
            fn id(&self) -> &'static str {
                "a/sk"
            }
            fn tier(&self) -> Tier {
                Tier::L1
            }
            fn guide(&self) -> &'static str {
                "x.md"
            }
            fn check(&self, _: &Project) -> Outcome {
                Outcome::Skipped("n/a".into())
            }
        }
        let (_d, p) = project();
        let r = evaluate(&p, &[Box::new(Sk)], &cfg(1));
        assert_eq!(find(&r, "a/sk").status, Status::Skipped);
        assert_eq!(r.scores[0].total, 0);
        assert!(r.gate.passed);
    }

    #[test]
    fn parse_errors_become_findings() {
        let d = TempDir::new().unwrap();
        fs::write(d.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        fs::write(d.path().join("rust-toolchain.toml"), "[bad").unwrap();
        let p = Project::load(d.path(), None).unwrap();
        let r = evaluate(&p, &[], &cfg(1));
        let f = find(&r, "project/parse-error");
        assert_eq!(f.status, Status::Fail);
        assert!(f.message.contains("rust-toolchain.toml"));
    }

    #[test]
    fn finding_paths_use_forward_slashes() {
        struct Win;
        impl Rule for Win {
            fn id(&self) -> &'static str {
                "a/win"
            }
            fn tier(&self) -> Tier {
                Tier::L1
            }
            fn guide(&self) -> &'static str {
                "x.md"
            }
            fn check(&self, _: &Project) -> Outcome {
                Outcome::fail_at("bad", "fix", "crates\\a\\Cargo.toml", Some(3))
            }
        }
        let (_d, p) = project();
        let r = evaluate(&p, &[Box::new(Win)], &cfg(1));
        assert_eq!(
            find(&r, "a/win").path.as_deref(),
            Some(std::path::Path::new("crates/a/Cargo.toml"))
        );
    }
}

//! Terminal renderer.

use std::fmt::Write as _;

use owo_colors::OwoColorize;

use super::{Report, TierScore, failures, location, severity_word, type_word};
use crate::rule::{Finding, Severity, Status, Tier};

struct Paint(bool);

impl Paint {
    fn bold(&self, s: &str) -> String {
        if self.0 {
            s.bold().to_string()
        } else {
            s.to_string()
        }
    }
    fn dim(&self, s: &str) -> String {
        if self.0 {
            s.dimmed().to_string()
        } else {
            s.to_string()
        }
    }
    fn red(&self, s: &str) -> String {
        if self.0 {
            s.red().to_string()
        } else {
            s.to_string()
        }
    }
    fn yellow(&self, s: &str) -> String {
        if self.0 {
            s.yellow().to_string()
        } else {
            s.to_string()
        }
    }
    fn green(&self, s: &str) -> String {
        if self.0 {
            s.green().to_string()
        } else {
            s.to_string()
        }
    }
    fn cyan(&self, s: &str) -> String {
        if self.0 {
            s.cyan().to_string()
        } else {
            s.to_string()
        }
    }
    fn severity(&self, sev: Severity) -> String {
        let w = format!("{:<5}", severity_word(sev));
        match sev {
            Severity::Error => self.red(&w),
            Severity::Warn => self.yellow(&w),
            Severity::Info | Severity::Off => self.cyan(&w),
        }
    }
}

fn bar(s: &TierScore) -> String {
    const WIDTH: usize = 10;
    let filled = if s.total == 0 {
        WIDTH
    } else {
        (s.passed as usize * WIDTH) / s.total as usize
    };
    format!(
        "{}{}",
        "\u{2588}".repeat(filled),
        "\u{2591}".repeat(WIDTH - filled)
    )
}

/// Render the report for a terminal.
#[must_use]
pub fn render(report: &Report, color: bool) -> String {
    let c = Paint(color);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}  {}  (type: {})",
        c.bold("rusty-check"),
        report.project.path.display(),
        type_word(report.project.project_type)
    );
    let gate = if report.gate.passed {
        c.green("PASSED")
    } else {
        c.red("FAILED")
    };
    let _ = writeln!(
        out,
        "Level reached: {} of 3   Target: {}   Gate: {gate}\n",
        report.level_reached, report.target_level
    );
    for s in &report.scores {
        let line = format!(
            "  L{} {:<11} {}  {}/{}  {:.0}%",
            s.tier.number(),
            s.tier.name(),
            bar(s),
            s.passed,
            s.total,
            s.percent
        );
        let _ = writeln!(
            out,
            "{}",
            if s.tier.number() <= report.target_level {
                line
            } else {
                c.dim(&line)
            }
        );
    }
    out.push('\n');

    findings_section(&mut out, &c, report);
    summary_section(&mut out, &c, report);
    out
}

fn findings_section(out: &mut String, c: &Paint, report: &Report) {
    let failed = failures(report);
    for tier in Tier::ALL {
        let in_tier: Vec<&&Finding> = failed.iter().filter(|f| f.tier == tier).collect();
        if in_tier.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "{}",
            c.bold(&format!("L{} {}", tier.number(), tier.name()))
        );
        for f in in_tier {
            let _ = writeln!(
                out,
                "  {} {} {}",
                c.red("\u{2717}"),
                c.severity(f.severity),
                c.bold(&f.id)
            );
            let _ = writeln!(out, "      {}", f.message);
            if let Some(loc) = location(f) {
                let _ = writeln!(out, "      at:    {loc}");
            }
            let _ = writeln!(out, "      fix:   {}", f.fix);
            let _ = writeln!(out, "      guide: {}", f.guide_url);
        }
        out.push('\n');
    }

    let notes: Vec<&Finding> = report
        .findings
        .iter()
        .filter(|f| matches!(f.status, Status::Skipped | Status::Exempt))
        .collect();
    if !notes.is_empty() {
        let _ = writeln!(out, "{}", c.bold("Not counted"));
        for f in notes {
            let word = if f.status == Status::Skipped {
                "skipped"
            } else {
                "exempt "
            };
            let _ = writeln!(
                out,
                "  {} {}  {}",
                c.dim(word),
                f.id,
                c.dim(&format!("({})", f.message))
            );
        }
        out.push('\n');
    }
}

fn summary_section(out: &mut String, c: &Paint, report: &Report) {
    let s = &report.summary;
    let _ = writeln!(
        out,
        "{} {} passed, {} failed ({} error, {} warn, {} info), {} skipped, {} exempt",
        c.bold("Summary:"),
        c.green(&s.passed.to_string()),
        s.failed,
        s.errors,
        s.warnings,
        s.infos,
        s.skipped,
        s.exempt
    );
    let _ = writeln!(out, "{} {}", c.bold("Gate:"), report.gate.reason);
}

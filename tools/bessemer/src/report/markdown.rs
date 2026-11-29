//! Markdown renderer. Never uses colour.

use std::fmt::Write as _;

use super::{Report, failures, location, severity_word, type_word};

/// An inline code span that is safe inside a table cell: backtick runs in the text get a longer
/// fence, and `|` is escaped.
fn code_span(s: &str) -> String {
    let text = s.replace('\n', " ");
    let mut longest = 0;
    let mut run = 0;
    for ch in text.chars() {
        run = if ch == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    let pad = if text.starts_with('`') || text.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{fence}{pad}{}{pad}{fence}", text.replace('|', "\\|"))
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

/// Render the report as Markdown.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# bessemer report\n");
    let _ = writeln!(out, "- **Project:** `{}`", report.project.path.display());
    let _ = writeln!(
        out,
        "- **Type:** {}",
        type_word(report.project.project_type)
    );
    let _ = writeln!(
        out,
        "- **Level reached:** {} of 3 (target {})",
        report.level_reached, report.target_level
    );
    let _ = writeln!(
        out,
        "- **Gate:** {} - {}\n",
        if report.gate.passed {
            "passed"
        } else {
            "failed"
        },
        report.gate.reason
    );
    let _ = writeln!(
        out,
        "## Scores\n\n| Tier | Passed | Total | Score |\n|---|---|---|---|"
    );
    for s in &report.scores {
        let _ = writeln!(
            out,
            "| L{} {} | {} | {} | {:.0}% |",
            s.tier.number(),
            s.tier.name(),
            s.passed,
            s.total,
            s.percent
        );
    }
    let failed = failures(report);
    if failed.is_empty() {
        let _ = writeln!(out, "\n## Findings\n\nNo failing rules.");
    } else {
        let _ = writeln!(
            out,
            "\n## Findings\n\n| Severity | Tier | Rule | Problem | Fix | Location |\n|---|---|---|---|---|---|"
        );
        for f in failed {
            let _ = writeln!(
                out,
                "| {} | L{} | [`{}`]({}) | {} | {} | {} |",
                severity_word(f.severity),
                f.tier.number(),
                f.id,
                f.guide_url,
                cell(&f.message),
                cell(&f.fix),
                location(f).map(|l| code_span(&l)).unwrap_or_default()
            );
        }
    }
    let s = &report.summary;
    let _ = writeln!(
        out,
        "\n## Summary\n\n{} passed, {} failed ({} errors, {} warnings, {} info), {} skipped, {} exempt.",
        s.passed, s.failed, s.errors, s.warnings, s.infos, s.skipped, s.exempt
    );
    out
}

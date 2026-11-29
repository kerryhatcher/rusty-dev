//! Report model and renderers.

use std::path::PathBuf;

use serde::Serialize;

use crate::rule::{Finding, ProjectType, Status, Tier};

pub mod human;
pub mod json;
pub mod markdown;
pub mod sarif;

/// Schema version of the JSON report.
pub const SCHEMA_VERSION: u32 = 1;

/// Facts about the checked project.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectInfo {
    /// Path given on the command line.
    pub path: PathBuf,
    /// Detected or chosen project type.
    pub project_type: ProjectType,
}

/// Score for one tier.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TierScore {
    /// The tier.
    pub tier: Tier,
    /// Rules that pass.
    pub passed: u32,
    /// Rules that count (not skipped, not exempt).
    pub total: u32,
    /// `passed / total * 100`, or 100 when `total` is 0.
    pub percent: f64,
}

/// Result of the CI gate.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gate {
    /// True when the check passes.
    pub passed: bool,
    /// Why the gate passed or failed.
    pub reason: String,
}

/// Counts of findings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// Passing rules.
    pub passed: u32,
    /// Failing rules.
    pub failed: u32,
    /// Skipped rules.
    pub skipped: u32,
    /// Exempt rules.
    pub exempt: u32,
    /// Failing rules with severity error.
    pub errors: u32,
    /// Failing rules with severity warn.
    pub warnings: u32,
    /// Failing rules with severity info.
    pub infos: u32,
}

/// The full result of a check.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    /// Version of the JSON schema.
    pub schema_version: u32,
    /// Facts about the project.
    pub project: ProjectInfo,
    /// Highest tier whose rules, and all lower tiers, pass. 0 when L1 fails.
    pub level_reached: u8,
    /// Level the maintainer wants.
    pub target_level: u8,
    /// Score for each tier.
    pub scores: [TierScore; 3],
    /// CI gate result.
    pub gate: Gate,
    /// All findings.
    pub findings: Vec<Finding>,
    /// Counts.
    pub summary: Summary,
}

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    /// Terminal report, with colour when enabled.
    Human,
    /// JSON with a stable schema.
    Json,
    /// Markdown, without colour.
    Markdown,
    /// SARIF 2.1.0 for code scanning.
    Sarif,
}

/// The report cannot be written in the requested format.
#[derive(Debug, thiserror::Error)]
#[error("cannot serialize report: {0}")]
pub struct RenderError(pub(crate) String);

/// Render the report in `format`. `color` only affects `Human`.
///
/// # Errors
/// Returns `RenderError` when JSON or SARIF serialization fails, for example when
/// a path is not valid UTF-8.
pub fn render(report: &Report, format: Format, color: bool) -> Result<String, RenderError> {
    match format {
        Format::Human => Ok(human::render(report, color)),
        Format::Json => json::render(report),
        Format::Markdown => Ok(markdown::render(report)),
        Format::Sarif => Ok(sarif::render(report)),
    }
}

/// Failed findings, most severe first, then in catalogue order.
pub(crate) fn failures(report: &Report) -> Vec<&Finding> {
    let mut v: Vec<&Finding> = report
        .findings
        .iter()
        .filter(|f| f.status == Status::Fail)
        .collect();
    v.sort_by_key(|f| std::cmp::Reverse(f.severity));
    v
}

/// `path` or `path:line` for a finding.
pub(crate) fn location(f: &Finding) -> Option<String> {
    let path = f.path.as_ref()?.display().to_string();
    Some(match f.line {
        Some(l) => format!("{path}:{l}"),
        None => path,
    })
}

fn severity_word(s: crate::rule::Severity) -> &'static str {
    match s {
        crate::rule::Severity::Error => "error",
        crate::rule::Severity::Warn => "warn",
        crate::rule::Severity::Info | crate::rule::Severity::Off => "info",
    }
}

fn type_word(t: ProjectType) -> &'static str {
    match t {
        ProjectType::Library => "library",
        ProjectType::CliTui => "cli-tui",
        ProjectType::Gui => "gui",
        ProjectType::WasmUi => "wasm-ui",
        ProjectType::WebApi => "web-api",
        ProjectType::Embedded => "embedded",
    }
}

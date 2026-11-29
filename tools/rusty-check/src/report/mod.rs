//! Report model and renderers.

use std::path::PathBuf;

use serde::Serialize;

use crate::rule::{Finding, ProjectType, Tier};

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

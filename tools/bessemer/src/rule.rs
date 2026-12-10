//! Core types: tiers, severities, outcomes, findings, and the `Rule` trait.

use std::path::PathBuf;

use serde::{Deserialize, Serialize, Serializer};

use crate::project::Project;

/// Maturity tier of a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    /// Baseline: a safe, linted crate.
    L1,
    /// Hardened: locked supply chain, pinned CI, MSRV.
    L2,
    /// Enterprise: vet, provenance, SBOM, governance.
    L3,
}

impl Tier {
    /// All tiers in order.
    pub const ALL: [Tier; 3] = [Tier::L1, Tier::L2, Tier::L3];

    /// Tier number, 1 to 3.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Tier::L1 => 1,
            Tier::L2 => 2,
            Tier::L3 => 3,
        }
    }

    /// Short human name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Tier::L1 => "Baseline",
            Tier::L2 => "Hardened",
            Tier::L3 => "Enterprise",
        }
    }
}

impl Serialize for Tier {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(self.number())
    }
}

/// How serious a failed rule is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Rule is disabled.
    Off,
    /// Advisory only.
    Info,
    /// Warning.
    Warn,
    /// Error.
    Error,
}

/// Result status of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// The project follows the rule.
    Pass,
    /// The project does not follow the rule.
    Fail,
    /// The rule could not be checked.
    Skipped,
    /// The maintainer exempted the rule.
    Exempt,
}

/// Raw result of one rule check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The project follows the rule.
    Pass,
    /// The project does not follow the rule.
    Fail {
        /// What is wrong.
        message: String,
        /// How to fix it.
        fix: String,
        /// File that has the problem.
        path: Option<PathBuf>,
        /// Line in that file.
        line: Option<u32>,
    },
    /// The rule could not be checked, with the reason.
    Skipped(String),
}

impl Outcome {
    /// Build a failure without a location.
    #[must_use]
    pub fn fail(message: impl Into<String>, fix: impl Into<String>) -> Self {
        Outcome::Fail {
            message: message.into(),
            fix: fix.into(),
            path: None,
            line: None,
        }
    }

    /// Build a failure with a file location.
    #[must_use]
    pub fn fail_at(
        message: impl Into<String>,
        fix: impl Into<String>,
        path: impl Into<PathBuf>,
        line: Option<u32>,
    ) -> Self {
        Outcome::Fail {
            message: message.into(),
            fix: fix.into(),
            path: Some(path.into()),
            line,
        }
    }
}

/// Kind of project, used to choose type-specific rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectType {
    /// A library or an unknown project type.
    Library,
    /// A command-line or terminal UI application.
    CliTui,
    /// A desktop GUI application.
    Gui,
    /// A WebAssembly UI application.
    WasmUi,
    /// A web API service.
    WebApi,
    /// An embedded firmware project.
    Embedded,
}

/// One rule in the catalogue.
pub trait Rule {
    /// Rule ID, for example `cargo/edition-2024`.
    fn id(&self) -> &'static str;
    /// Maturity tier of the rule.
    fn tier(&self) -> Tier;
    /// Severity when the rule is in scope.
    fn default_severity(&self) -> Severity {
        Severity::Error
    }
    /// Project types the rule applies to. An empty slice means all.
    fn applies_to(&self) -> &'static [ProjectType] {
        &[]
    }
    /// Guide file (relative to the repo root) the rule comes from.
    fn guide(&self) -> &'static str;
    /// True when the rule is in scope for this project. The engine leaves out the finding of a rule
    /// that is not in scope, so it is not counted as skipped.
    fn applies(&self, _project: &Project) -> bool {
        true
    }
    /// Check the project.
    fn check(&self, project: &Project) -> Outcome;
}

/// Base URL of the guides.
pub const GUIDE_BASE: &str = "https://github.com/kerryhatcher/rusty-dev/blob/main/";

/// A resolved result for one rule.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// Rule ID.
    pub id: String,
    /// Tier of the rule.
    pub tier: Tier,
    /// Resolved severity.
    pub severity: Severity,
    /// Result status.
    pub status: Status,
    /// What is wrong, the skip reason, or the exemption reason.
    pub message: String,
    /// How to fix it.
    pub fix: String,
    /// Link to the guide.
    pub guide_url: String,
    /// File that has the problem.
    pub path: Option<PathBuf>,
    /// Line in that file.
    pub line: Option<u32>,
}

/// A rule built from a plain function.
pub struct FnRule {
    id: &'static str,
    tier: Tier,
    severity: Severity,
    types: &'static [ProjectType],
    guide: &'static str,
    check: fn(&Project) -> Outcome,
    when: Option<fn(&Project) -> bool>,
}

impl FnRule {
    /// Build a rule with default severity `error` that applies to all project types.
    #[must_use]
    pub fn new(
        id: &'static str,
        tier: Tier,
        guide: &'static str,
        check: fn(&Project) -> Outcome,
    ) -> Self {
        FnRule {
            id,
            tier,
            severity: Severity::Error,
            types: &[],
            guide,
            check,
            when: None,
        }
    }

    /// Apply the rule only when `when` is true for the project.
    #[must_use]
    pub fn when(mut self, when: fn(&Project) -> bool) -> Self {
        self.when = Some(when);
        self
    }

    /// Limit the rule to the given project types.
    #[must_use]
    pub fn only(mut self, types: &'static [ProjectType]) -> Self {
        self.types = types;
        self
    }
}

impl Rule for FnRule {
    fn id(&self) -> &'static str {
        self.id
    }
    fn tier(&self) -> Tier {
        self.tier
    }
    fn default_severity(&self) -> Severity {
        self.severity
    }
    fn applies_to(&self) -> &'static [ProjectType] {
        self.types
    }
    fn guide(&self) -> &'static str {
        self.guide
    }
    fn applies(&self, project: &Project) -> bool {
        self.when.is_none_or(|f| f(project))
    }
    fn check(&self, project: &Project) -> Outcome {
        (self.check)(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_orders_l1_below_l3() {
        assert!(Tier::L1 < Tier::L3);
        assert_eq!(Tier::L2.number(), 2);
    }

    #[test]
    fn severity_deserializes_lowercase() {
        let ok: Severity = serde_json::from_str("\"warn\"").unwrap();
        assert_eq!(ok, Severity::Warn);
        assert!(serde_json::from_str::<Severity>("\"bogus\"").is_err());
    }
}

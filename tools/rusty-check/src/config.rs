//! `rusty-check.toml` configuration.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::rule::{ProjectType, Severity};

/// Error in the configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file could not be read.
    #[error("cannot read config {0}: {1}")]
    Read(PathBuf, String),
    /// The file is not valid.
    #[error("invalid config: {0}")]
    Parse(String),
    /// `target-level` is not 1, 2, or 3.
    #[error("invalid target-level {0}: use 1, 2, or 3")]
    TargetLevel(u8),
    /// A rule ID is not in the catalogue.
    #[error("unknown rule ID in [{0}]: {1}")]
    UnknownRule(&'static str, String),
    /// An exemption has no reason.
    #[error("exemption for {0} needs a reason")]
    EmptyReason(String),
    /// `project-type` is not a known type.
    #[error("unknown project-type: {0}")]
    ProjectType(String),
}

/// When the gate fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum FailOn {
    /// Fail on failed rules with severity error.
    Error,
    /// Fail on failed rules with severity warn or error.
    Warn,
    /// Never fail.
    Never,
}

/// Configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Level to enforce, 1 to 3.
    pub target_level: u8,
    /// When the gate fails.
    pub fail_on: FailOn,
    /// Project type. `None` means detect.
    pub project_type: Option<ProjectType>,
    /// Severity overrides by rule ID.
    pub rules: BTreeMap<String, Severity>,
    /// Exempt rules with reasons.
    pub exempt: BTreeMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            target_level: 1,
            fail_on: FailOn::Error,
            project_type: None,
            rules: BTreeMap::new(),
            exempt: BTreeMap::new(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Raw {
    target_level: Option<u8>,
    fail_on: Option<FailOn>,
    project_type: Option<String>,
    #[serde(default)]
    rules: BTreeMap<String, Severity>,
    #[serde(default)]
    exempt: BTreeMap<String, String>,
}

impl Config {
    /// Load and check a config file.
    ///
    /// # Errors
    /// Returns `ConfigError` when the file is missing, invalid, or has a bad value.
    pub fn load(path: &Path) -> Result<Config, ConfigError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| ConfigError::Read(path.to_path_buf(), e.to_string()))?;
        let raw: Raw = toml::from_str(&text).map_err(|e| ConfigError::Parse(e.to_string()))?;
        let target_level = raw.target_level.unwrap_or(1);
        if !(1..=3).contains(&target_level) {
            return Err(ConfigError::TargetLevel(target_level));
        }
        for (id, reason) in &raw.exempt {
            if reason.trim().is_empty() {
                return Err(ConfigError::EmptyReason(id.clone()));
            }
        }
        let project_type = match raw.project_type.as_deref() {
            None | Some("auto") => None,
            Some(s) => Some(
                serde_json::from_value::<ProjectType>(serde_json::Value::String(s.to_string()))
                    .map_err(|_| ConfigError::ProjectType(s.to_string()))?,
            ),
        };
        Ok(Config {
            target_level,
            fail_on: raw.fail_on.unwrap_or(FailOn::Error),
            project_type,
            rules: raw.rules,
            exempt: raw.exempt,
        })
    }

    /// Check that every rule ID in the config exists.
    ///
    /// # Errors
    /// Returns `ConfigError::UnknownRule` for the first unknown ID.
    pub fn validate(&self, known_ids: &[&str]) -> Result<(), ConfigError> {
        for id in self.rules.keys() {
            if !known_ids.contains(&id.as_str()) {
                return Err(ConfigError::UnknownRule("rules", id.clone()));
            }
        }
        for id in self.exempt.keys() {
            if !known_ids.contains(&id.as_str()) {
                return Err(ConfigError::UnknownRule("exempt", id.clone()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn load(text: &str) -> Result<Config, ConfigError> {
        let d = TempDir::new().unwrap();
        let p = d.path().join("rusty-check.toml");
        fs::write(&p, text).unwrap();
        Config::load(&p)
    }

    #[test]
    fn defaults() {
        let c = Config::default();
        assert_eq!(c.target_level, 1);
        assert_eq!(c.fail_on, FailOn::Error);
        assert_eq!(c.project_type, None);
    }

    #[test]
    fn parses_full_file() {
        let c = load(
            "target-level = 2\nfail-on = \"warn\"\nproject-type = \"web-api\"\n\
             [rules]\n\"ci/msrv-job\" = \"warn\"\n[exempt]\n\"governance/codeowners\" = \"solo\"\n",
        )
        .unwrap();
        assert_eq!(c.target_level, 2);
        assert_eq!(c.fail_on, FailOn::Warn);
        assert_eq!(c.project_type, Some(ProjectType::WebApi));
        assert_eq!(c.rules["ci/msrv-job"], Severity::Warn);
        assert_eq!(c.exempt["governance/codeowners"], "solo");
    }

    #[test]
    fn project_type_auto_is_none() {
        assert_eq!(load("project-type = \"auto\"").unwrap().project_type, None);
    }

    #[test]
    fn rejects_level_4() {
        let e = load("target-level = 4").unwrap_err();
        assert!(e.to_string().contains('4'), "{e}");
    }

    #[test]
    fn rejects_bad_toml_and_unknown_keys() {
        assert!(load("target-level =").is_err());
        assert!(load("bogus = 1").is_err());
    }

    #[test]
    fn rejects_unknown_rule_id() {
        let c = load("[rules]\n\"nope/x\" = \"warn\"").unwrap();
        let e = c.validate(&["cargo/edition-2024"]).unwrap_err();
        assert!(e.to_string().contains("nope/x"), "{e}");
    }

    #[test]
    fn rejects_unknown_exempt_id() {
        let c = load("[exempt]\n\"nope/x\" = \"why\"").unwrap();
        assert!(c.validate(&["cargo/edition-2024"]).is_err());
    }

    #[test]
    fn rejects_exempt_without_reason() {
        let e = load("[exempt]\n\"cargo/edition-2024\" = \"  \"").unwrap_err();
        assert!(e.to_string().contains("cargo/edition-2024"), "{e}");
    }

    #[test]
    fn missing_file_is_an_error_for_load() {
        let d = TempDir::new().unwrap();
        assert!(Config::load(&d.path().join("none.toml")).is_err());
    }
}

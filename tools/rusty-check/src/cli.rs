//! Command-line arguments.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::config::FailOn;
use crate::report::Format;
use crate::rule::ProjectType;

/// When to use colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorChoice {
    /// Colour when stdout is a terminal and `NO_COLOR` is not set.
    Auto,
    /// Always use colour.
    Always,
    /// Never use colour.
    Never,
}

/// Check a Rust project against the rusty-dev best practices.
#[derive(Debug, Parser)]
#[command(name = "rusty-check", version, about, long_about = None)]
pub struct Cli {
    /// Path of the project to check.
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Config file. Default: `rusty-check.toml` in the project, if present.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Maturity level to enforce (1 to 3). Overrides the config file.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u8).range(1..=3))]
    pub target_level: Option<u8>,

    /// When the exit code is 1. Overrides the config file.
    #[arg(long, value_enum)]
    pub fail_on: Option<FailOn>,

    /// Project type. Default: detect from the manifest.
    #[arg(long, value_enum)]
    pub project_type: Option<ProjectType>,

    /// Format of the report on stdout.
    #[arg(long, value_enum, default_value = "human")]
    pub format: Format,

    /// Also write a report to this file. Repeat for more files.
    /// The format comes from the extension: .json, .sarif, .md. Other: plain text.
    #[arg(short, long, value_name = "FILE")]
    pub output: Vec<PathBuf>,

    /// Format for all `--output` files. Overrides the extension.
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format_file: Option<Format>,

    /// When to use colour in the terminal report.
    #[arg(long, value_enum, default_value = "auto")]
    pub color: ColorChoice,

    /// Same as `--color never`.
    #[arg(long)]
    pub no_color: bool,

    /// List all rules and exit.
    #[arg(long)]
    pub list_rules: bool,

    /// Describe one rule and exit.
    #[arg(long, value_name = "RULE_ID")]
    pub explain: Option<String>,
}

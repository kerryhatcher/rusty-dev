//! Check a Rust project against the rusty-dev guides.

pub mod config;
pub mod engine;
pub mod project;
pub mod report;
pub mod rule;
pub mod rules;
#[cfg(test)]
pub(crate) mod testutil;

use std::ffi::OsString;
use std::process::ExitCode;

/// Run the tool with the given arguments (without the program name).
pub fn run(_args: impl Iterator<Item = OsString>) -> ExitCode {
    ExitCode::SUCCESS
}

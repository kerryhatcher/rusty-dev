//! Check a Rust project against the rusty-dev guides.

pub mod cli;
pub mod config;
pub mod engine;
pub mod project;
pub mod report;
pub mod rule;
pub mod rules;
#[cfg(test)]
pub(crate) mod testutil;

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, ColorChoice};
use crate::config::Config;
use crate::engine::PARSE_ERROR_ID;
use crate::project::Project;
use crate::report::{Format, render};
use crate::rule::Rule;

/// Exit code when the gate passes.
const EXIT_PASS: u8 = 0;
/// Exit code when the gate fails.
const EXIT_GATE: u8 = 1;
/// Exit code for a tool error.
const EXIT_ERROR: u8 = 2;

/// Run the tool with the given arguments (without the program name).
pub fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    let with_name = std::iter::once(OsString::from("bessemer")).chain(args);
    let cli = match Cli::try_parse_from(with_name) {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            return ExitCode::from(if e.use_stderr() {
                EXIT_ERROR
            } else {
                EXIT_PASS
            });
        }
    };
    match execute(&cli) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn execute(cli: &Cli) -> Result<u8, String> {
    let rules = rules::all();
    if cli.list_rules {
        emit(&list_rules(&rules))?;
        return Ok(EXIT_PASS);
    }
    if let Some(id) = &cli.explain {
        emit(&explain(&rules, id)?)?;
        return Ok(EXIT_PASS);
    }

    let mut config = load_config(cli)?;
    if let Some(level) = cli.target_level {
        config.target_level = level;
    }
    if let Some(fail_on) = cli.fail_on {
        config.fail_on = fail_on;
    }
    if let Some(t) = cli.project_type {
        config.project_type = Some(t);
    }
    let mut ids: Vec<&str> = rules.iter().map(|r| r.id()).collect();
    ids.push(PARSE_ERROR_ID);
    config.validate(&ids).map_err(|e| e.to_string())?;

    let project = Project::load(&cli.path, config.project_type).map_err(|e| e.to_string())?;
    let mut report = engine::evaluate(&project, &rules, &config);
    report.project.path.clone_from(&cli.path);

    let color = use_color(cli);
    let text = render(&report, cli.format, color).map_err(|e| e.to_string())?;
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| format!("cannot write to stdout: {e}"))?;

    for path in &cli.output {
        let format = cli
            .format_file
            .unwrap_or_else(|| format_from_extension(path));
        write_file(
            path,
            &render(&report, format, false).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(if report.gate.passed {
        EXIT_PASS
    } else {
        EXIT_GATE
    })
}

/// Write to stdout. A closed pipe ends the output quietly.
fn emit(text: &str) -> Result<(), String> {
    match std::io::stdout()
        .write_all(text.as_bytes())
        .and_then(|()| std::io::stdout().flush())
    {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
            Err(format!("cannot write to stdout: {e}"))
        }
        _ => Ok(()),
    }
}

fn load_config(cli: &Cli) -> Result<Config, String> {
    if let Some(path) = &cli.config {
        return Config::load(path).map_err(|e| e.to_string());
    }
    let default = cli.path.join("bessemer.toml");
    if default.is_file() {
        return Config::load(&default).map_err(|e| e.to_string());
    }
    Ok(Config::default())
}

fn use_color(cli: &Cli) -> bool {
    if cli.no_color {
        return false;
    }
    match cli.color {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => {
            std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
        }
    }
}

fn format_from_extension(path: &Path) -> Format {
    match path.extension().and_then(std::ffi::OsStr::to_str) {
        Some("json") => Format::Json,
        Some("sarif") => Format::Sarif,
        Some("md" | "markdown") => Format::Markdown,
        _ => Format::Human,
    }
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn types_word(rule: &dyn Rule) -> String {
    let t = rule.applies_to();
    if t.is_empty() {
        return "all".to_string();
    }
    t.iter()
        .filter_map(|t| clap::ValueEnum::to_possible_value(t).map(|v| v.get_name().to_string()))
        .collect::<Vec<_>>()
        .join(",")
}

fn list_rules(rules: &[Box<dyn Rule>]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for r in rules {
        let _ = writeln!(
            out,
            "{:<34} L{}  {:<5}  {}",
            r.id(),
            r.tier().number(),
            format!("{:?}", r.default_severity()).to_lowercase(),
            types_word(r.as_ref())
        );
    }
    out
}

fn explain(rules: &[Box<dyn Rule>], id: &str) -> Result<String, String> {
    let r = rules
        .iter()
        .find(|r| r.id() == id)
        .ok_or_else(|| format!("unknown rule ID: {id}"))?;
    Ok(format!(
        "{}\n  tier:       L{} {}\n  severity:   {}\n  applies to: {}\n  guide:      {}{}\n",
        r.id(),
        r.tier().number(),
        r.tier().name(),
        format!("{:?}", r.default_severity()).to_lowercase(),
        types_word(r.as_ref()),
        rule::GUIDE_BASE,
        r.guide()
    ))
}

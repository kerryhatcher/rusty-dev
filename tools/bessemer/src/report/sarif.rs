//! SARIF 2.1.0 renderer.

use serde_json::{Value, json};

use super::{Report, failures};
use crate::rule::Severity;

fn level(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warn => "warning",
        Severity::Info | Severity::Off => "note",
    }
}

/// Turn a relative file path into a URI reference: forward slashes, with every byte that is
/// not unreserved (letters, digits, `-`, `.`, `_`, `~`) or `/` percent-encoded.
fn uri_path(path: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(path.len());
    for b in path.replace('\\', "/").bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// Render failed findings as SARIF 2.1.0.
#[must_use]
pub fn render(report: &Report) -> String {
    let failed = failures(report);
    let mut rules: Vec<Value> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for f in &failed {
        if seen.contains(&f.id.as_str()) {
            continue;
        }
        seen.push(&f.id);
        rules.push(json!({
            "id": f.id,
            "name": f.id,
            "shortDescription": { "text": f.id },
            "helpUri": f.guide_url,
            "help": { "text": f.fix },
        }));
    }
    let results: Vec<Value> = failed
        .iter()
        .map(|f| {
            let uri = f.path.as_ref().map_or_else(
                || "Cargo.toml".to_string(),
                |p| uri_path(&p.to_string_lossy()),
            );
            let mut physical = json!({ "artifactLocation": { "uri": uri } });
            if let Some(line) = f.line {
                physical["region"] = json!({ "startLine": line });
            }
            json!({
                "ruleId": f.id,
                "level": level(f.severity),
                "message": { "text": format!("{} Fix: {}", f.message, f.fix) },
                "locations": [{ "physicalLocation": physical }],
            })
        })
        .collect();
    let doc = json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "bessemer",
                "version": env!("CARGO_PKG_VERSION"),
                "informationUri": "https://github.com/kerryhatcher/rusty-dev",
                "rules": rules,
            } },
            "results": results,
        }],
    });
    let mut s = serde_json::to_string_pretty(&doc).unwrap_or_default();
    s.push('\n');
    s
}

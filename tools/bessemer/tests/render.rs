mod common;

use bessemer::report::{Format, render};

#[test]
fn json_has_schema_and_fields() {
    let out = render(&common::sample_report(), Format::Json, false).unwrap();
    assert!(out.ends_with('\n'));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["schema_version"], 1);
    assert_eq!(v["gate"]["passed"], false);
    assert_eq!(v["findings"][0]["id"], "cargo/edition-2024");
    assert_eq!(v["findings"][0]["tier"], 1);
    assert_eq!(v["findings"][0]["severity"], "error");
    assert_eq!(v["findings"][0]["status"], "fail");
    assert_eq!(v["findings"][0]["line"], 4);
    assert_eq!(v["project"]["project_type"], "cli-tui");
    assert_eq!(v["summary"]["errors"], 1);
}

#[test]
fn json_snapshot() {
    insta::assert_snapshot!(render(&common::sample_report(), Format::Json, false).unwrap());
}

#[test]
fn human_plain_snapshot() {
    let out = render(&common::sample_report(), Format::Human, false).unwrap();
    assert!(!out.contains('\u{1b}'), "plain output has ANSI codes");
    insta::assert_snapshot!(out);
}

#[test]
fn human_color_has_ansi_only_when_enabled() {
    let r = common::sample_report();
    assert!(render(&r, Format::Human, true).unwrap().contains('\u{1b}'));
    assert!(!render(&r, Format::Human, false).unwrap().contains('\u{1b}'));
}

#[test]
fn markdown_snapshot() {
    let out = render(&common::sample_report(), Format::Markdown, true).unwrap();
    assert!(!out.contains('\u{1b}'), "markdown never has ANSI codes");
    insta::assert_snapshot!(out);
}

fn sarif() -> serde_json::Value {
    serde_json::from_str(&render(&common::sample_report(), Format::Sarif, false).unwrap()).unwrap()
}

#[test]
fn sarif_has_version_and_schema() {
    let v = sarif();
    assert_eq!(v["version"], "2.1.0");
    assert!(v["$schema"].as_str().unwrap().contains("sarif"));
    assert_eq!(v["runs"][0]["tool"]["driver"]["name"], "bessemer");
}

#[test]
fn sarif_maps_severity_levels() {
    let v = sarif();
    let results = v["runs"][0]["results"].as_array().unwrap();
    let level = |id: &str| results.iter().find(|r| r["ruleId"] == id).unwrap()["level"].clone();
    assert_eq!(level("cargo/edition-2024"), "error");
    assert_eq!(level("ci/msrv-job"), "warning");
    assert_eq!(level("ci/scheduled"), "note");
}

#[test]
fn sarif_omits_passing_skipped_and_exempt() {
    let v = sarif();
    let results = v["runs"][0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 3);
    let rules = v["runs"][0]["tool"]["driver"]["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 3);
    assert!(
        rules[0]["helpUri"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
}

#[test]
fn sarif_locations() {
    let v = sarif();
    let results = v["runs"][0]["results"].as_array().unwrap();
    let r = results
        .iter()
        .find(|r| r["ruleId"] == "cargo/edition-2024")
        .unwrap();
    let loc = &r["locations"][0]["physicalLocation"];
    assert_eq!(loc["artifactLocation"]["uri"], "Cargo.toml");
    assert_eq!(loc["region"]["startLine"], 4);
    let r = results
        .iter()
        .find(|r| r["ruleId"] == "ci/msrv-job")
        .unwrap();
    let loc = &r["locations"][0]["physicalLocation"];
    assert_eq!(loc["artifactLocation"]["uri"], "Cargo.toml");
    assert!(loc.get("region").is_none());
}

#[test]
fn sarif_snapshot() {
    // The tool version changes with each release. Keep it out of the snapshot. Only the
    // driver version changes: the SARIF schema and format version stay.
    let mut value: serde_json::Value =
        serde_json::from_str(&render(&common::sample_report(), Format::Sarif, false).unwrap())
            .unwrap();
    assert_eq!(
        value["runs"][0]["tool"]["driver"]["version"],
        env!("CARGO_PKG_VERSION")
    );
    value["runs"][0]["tool"]["driver"]["version"] = "[version]".into();
    let sarif = serde_json::to_string_pretty(&value).unwrap();
    insta::assert_snapshot!(sarif);
}

#[test]
fn sarif_percent_encodes_paths() {
    let mut r = common::sample_report();
    r.findings[0].path = Some(std::path::PathBuf::from(".github/workflows/ci#1 a?.yml"));
    let v: serde_json::Value =
        serde_json::from_str(&render(&r, Format::Sarif, false).unwrap()).unwrap();
    let results = v["runs"][0]["results"].as_array().unwrap();
    let res = results
        .iter()
        .find(|x| x["ruleId"] == "cargo/edition-2024")
        .unwrap();
    assert_eq!(
        res["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        ".github/workflows/ci%231%20a%3F.yml"
    );
}

#[test]
#[cfg(unix)]
fn render_json_reports_serialization_errors() {
    use std::os::unix::ffi::OsStrExt;
    let mut r = common::sample_report();
    r.project.path = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(b"bad-\xff-path"));
    let err = render(&r, Format::Json, false).unwrap_err();
    assert!(err.to_string().contains("cannot serialize"), "{err}");
    assert!(render(&r, Format::Human, false).is_ok());
}

fn column_count(row: &str) -> usize {
    let mut n = 0;
    let mut prev_backslash = false;
    for c in row.chars() {
        if c == '|' && !prev_backslash {
            n += 1;
        }
        prev_backslash = c == '\\';
    }
    n
}

#[test]
fn markdown_escapes_pipes_in_locations() {
    let mut r = common::sample_report();
    r.findings[0].path = Some(std::path::PathBuf::from("a|b/`weird`/Cargo.toml"));
    let out = render(&r, Format::Markdown, false).unwrap();
    let header = out.lines().find(|l| l.starts_with("| Severity")).unwrap();
    let row = out
        .lines()
        .find(|l| l.contains("cargo/edition-2024"))
        .unwrap();
    assert_eq!(column_count(row), column_count(header), "{row}");
    assert!(row.contains("a\\|b/"), "{row}");
}

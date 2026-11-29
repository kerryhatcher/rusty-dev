mod common;

use rusty_check::report::{Format, render};

#[test]
fn json_has_schema_and_fields() {
    let out = render(&common::sample_report(), Format::Json, false);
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
    insta::assert_snapshot!(render(&common::sample_report(), Format::Json, false));
}

#[test]
fn human_plain_snapshot() {
    let out = render(&common::sample_report(), Format::Human, false);
    assert!(!out.contains('\u{1b}'), "plain output has ANSI codes");
    insta::assert_snapshot!(out);
}

#[test]
fn human_color_has_ansi_only_when_enabled() {
    let r = common::sample_report();
    assert!(render(&r, Format::Human, true).contains('\u{1b}'));
    assert!(!render(&r, Format::Human, false).contains('\u{1b}'));
}

#[test]
fn markdown_snapshot() {
    let out = render(&common::sample_report(), Format::Markdown, true);
    assert!(!out.contains('\u{1b}'), "markdown never has ANSI codes");
    insta::assert_snapshot!(out);
}

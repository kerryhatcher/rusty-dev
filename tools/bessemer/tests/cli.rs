#![expect(
    clippy::many_single_char_names,
    reason = "short names keep the test code readable"
)]

use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;
use tempfile::TempDir;

fn cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_bessemer"))
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn stdout(a: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&a.get_output().stdout).into_owned()
}

fn stderr(a: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&a.get_output().stderr).into_owned()
}

#[test]
fn passes_on_good_fixture_at_level_3() {
    fn copy_dir(src: &std::path::Path, dst: &std::path::Path) {
        fs::create_dir_all(dst).unwrap();
        for entry in fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let target = dst.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_dir(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let dir = TempDir::new().unwrap();
    copy_dir(&fixture("good-l3"), dir.path());
    let a = cmd()
        .arg(dir.path())
        .args(["--target-level", "3", "--format", "json"])
        .assert();
    let out = stdout(&a);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let failing: Vec<_> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["status"] == "fail")
        .map(|f| f["id"].clone())
        .collect();
    assert!(failing.is_empty(), "failing rules: {failing:?}");
    assert_eq!(v["level_reached"], 3);
    a.code(0);
}

#[test]
fn fails_below_target_level() {
    cmd()
        .arg(fixture("bad-l0"))
        .args(["--target-level", "1"])
        .assert()
        .code(1);
}

#[test]
fn fail_on_never_exits_zero() {
    cmd()
        .arg(fixture("bad-l0"))
        .args(["--target-level", "3", "--fail-on", "never"])
        .assert()
        .code(0);
}

#[test]
fn json_stdout_is_valid_json_with_schema_version() {
    let a = cmd()
        .arg(fixture("bad-l0"))
        .args(["--format", "json"])
        .assert()
        .code(1);
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    assert_eq!(v["schema_version"], 1);
    assert_eq!(v["gate"]["passed"], false);
}

#[test]
fn sarif_stdout_is_valid() {
    let a = cmd()
        .arg(fixture("bad-l0"))
        .args(["--format", "sarif"])
        .assert()
        .code(1);
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    assert_eq!(v["version"], "2.1.0");
}

#[test]
fn writes_json_and_markdown_files() {
    let d = TempDir::new().unwrap();
    let j = d.path().join("r.json");
    let m = d.path().join("r.md");
    let s = d.path().join("r.sarif");
    let t = d.path().join("r.txt");
    cmd()
        .arg(fixture("bad-l0"))
        .arg("--output")
        .arg(&j)
        .arg("--output")
        .arg(&m)
        .arg("--output")
        .arg(&s)
        .arg("--output")
        .arg(&t)
        .assert()
        .code(1);
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&j).unwrap()).unwrap();
    assert_eq!(v["schema_version"], 1);
    assert!(
        fs::read_to_string(&m)
            .unwrap()
            .starts_with("# bessemer report")
    );
    let sv: serde_json::Value = serde_json::from_str(&fs::read_to_string(&s).unwrap()).unwrap();
    assert_eq!(sv["version"], "2.1.0");
    let txt = fs::read_to_string(&t).unwrap();
    assert!(txt.contains("Level reached"));
    assert!(!txt.contains('\u{1b}'));
}

#[test]
fn format_file_overrides_extension() {
    let d = TempDir::new().unwrap();
    let f = d.path().join("report.out");
    cmd()
        .arg(fixture("bad-l0"))
        .arg("-o")
        .arg(&f)
        .args(["--format-file", "json"])
        .assert()
        .code(1);
    serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&f).unwrap()).unwrap();
}

#[test]
fn output_creates_parent_dirs() {
    let d = TempDir::new().unwrap();
    let f = d.path().join("a/b/r.json");
    cmd()
        .arg(fixture("bad-l0"))
        .arg("-o")
        .arg(&f)
        .assert()
        .code(1);
    assert!(f.exists());
}

#[test]
fn missing_path_exits_2_with_stderr_message() {
    let a = cmd().arg("/definitely/not/here").assert().code(2);
    assert!(stderr(&a).contains("error:"), "{}", stderr(&a));
}

#[test]
fn non_rust_dir_exits_2() {
    let d = TempDir::new().unwrap();
    let a = cmd().arg(d.path()).assert().code(2);
    assert!(stderr(&a).contains("Cargo.toml"));
}

#[test]
fn bad_config_level_exits_2_naming_value() {
    let d = TempDir::new().unwrap();
    let c = d.path().join("c.toml");
    fs::write(&c, "target-level = 7\n").unwrap();
    let a = cmd()
        .arg(fixture("bad-l0"))
        .arg("--config")
        .arg(&c)
        .assert()
        .code(2);
    assert!(stderr(&a).contains('7'));
}

#[test]
fn unknown_rule_in_config_exits_2() {
    let d = TempDir::new().unwrap();
    let c = d.path().join("c.toml");
    fs::write(&c, "[rules]\n\"nope/x\" = \"warn\"\n").unwrap();
    let a = cmd()
        .arg(fixture("bad-l0"))
        .arg("--config")
        .arg(&c)
        .assert()
        .code(2);
    assert!(stderr(&a).contains("nope/x"));
}

#[test]
fn config_file_in_project_is_used_and_flags_override() {
    let d = TempDir::new().unwrap();
    fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname=\"x\"\nedition=\"2021\"\n",
    )
    .unwrap();
    fs::write(d.path().join("bessemer.toml"), "fail-on = \"never\"\n").unwrap();
    cmd().arg(d.path()).assert().code(0);
    cmd()
        .arg(d.path())
        .args(["--fail-on", "error"])
        .assert()
        .code(1);
}

#[test]
fn exempt_in_config_is_reported() {
    let d = TempDir::new().unwrap();
    let c = d.path().join("c.toml");
    fs::write(&c, "[exempt]\n\"cargo/edition-2024\" = \"legacy crate\"\n").unwrap();
    let a = cmd()
        .arg(fixture("bad-l0"))
        .arg("--config")
        .arg(&c)
        .args(["--format", "json"])
        .assert();
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    let f = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "cargo/edition-2024")
        .unwrap();
    assert_eq!(f["status"], "exempt");
    assert_eq!(f["message"], "legacy crate");
}

#[test]
fn color_flag_controls_ansi() {
    let always = cmd()
        .arg(fixture("bad-l0"))
        .args(["--color", "always"])
        .assert()
        .code(1);
    assert!(stdout(&always).contains('\u{1b}'));
    let never = cmd()
        .arg(fixture("bad-l0"))
        .args(["--color", "never"])
        .assert()
        .code(1);
    assert!(!stdout(&never).contains('\u{1b}'));
    let no_color = cmd()
        .arg(fixture("bad-l0"))
        .arg("--no-color")
        .assert()
        .code(1);
    assert!(!stdout(&no_color).contains('\u{1b}'));
    let auto = cmd().arg(fixture("bad-l0")).assert().code(1);
    assert!(
        !stdout(&auto).contains('\u{1b}'),
        "auto must not colour a pipe"
    );
}

#[test]
fn list_rules_includes_cargo_edition_2024() {
    let a = cmd().arg("--list-rules").assert().code(0);
    let out = stdout(&a);
    assert!(out.contains("cargo/edition-2024"));
    assert!(out.contains("L1"));
}

#[test]
fn rule_ids_are_unique() {
    let a = cmd().arg("--list-rules").assert().code(0);
    let out = stdout(&a);
    let mut ids: Vec<&str> = out
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n);
}

#[test]
fn explain_known_and_unknown() {
    let a = cmd()
        .args(["--explain", "ci/actions-pinned"])
        .assert()
        .code(0);
    assert!(stdout(&a).contains("https://"));
    cmd().args(["--explain", "nope/x"]).assert().code(2);
}

#[test]
fn project_type_flag_overrides_detection() {
    let a = cmd()
        .arg(fixture("bad-l0"))
        .args(["--project-type", "web-api", "--format", "json"])
        .assert();
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    assert_eq!(v["project"]["project_type"], "web-api");
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "web-api/dockerfile")
    );
}

#[test]
fn bad_usage_exits_2_without_panic() {
    let a = cmd().args(["--target-level", "9"]).assert().code(2);
    assert!(!stderr(&a).contains("panicked at"));
    let a = cmd().arg("--bogus").assert().code(2);
    assert!(!stderr(&a).contains("panicked at"));
}

#[test]
fn malformed_manifest_does_not_panic() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("Cargo.toml"), "[package\n").unwrap();
    fs::create_dir_all(d.path().join(".github/workflows")).unwrap();
    fs::write(d.path().join(".github/workflows/ci.yml"), "a: [oops\n").unwrap();
    let a = cmd().arg(d.path()).args(["--format", "json"]).assert();
    assert!(!stderr(&a).contains("panicked at"));
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "project/parse-error")
    );
}

#[test]
#[cfg(target_os = "linux")]
fn list_rules_reports_failed_stdout_without_panic() {
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_bessemer"))
        .arg("--list-rules")
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked at"));
}

#[test]
#[cfg(unix)]
fn non_utf8_project_path_with_json_exits_2() {
    use std::os::unix::ffi::OsStrExt;
    let d = TempDir::new().unwrap();
    let dir = d.path().join(std::ffi::OsStr::from_bytes(b"proj-\xff"));
    if fs::create_dir(&dir).is_err() {
        return; // This filesystem (for example APFS) rejects names that are not UTF-8.
    }
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"x\"\nedition=\"2024\"\n",
    )
    .unwrap();
    let a = cmd()
        .arg(&dir)
        .args(["--format", "json", "--fail-on", "never"])
        .assert()
        .code(2);
    assert!(stderr(&a).contains("cannot serialize"), "{}", stderr(&a));
    assert_eq!(stdout(&a), "");
}

#[test]
#[cfg(target_os = "linux")]
fn output_files_are_written_even_when_stdout_fails() {
    let d = TempDir::new().unwrap();
    let file = d.path().join("r.json");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_bessemer"))
        .arg(fixture("bad-l0"))
        .arg("-o")
        .arg(&file)
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&file).unwrap()).unwrap();
}

#[test]
fn closed_stdout_pipe_does_not_stop_output_files() {
    let d = TempDir::new().unwrap();
    let file = d.path().join("r.md");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_bessemer"))
        .arg(fixture("bad-l0"))
        .arg("-o")
        .arg(&file)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(1));
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .starts_with("# bessemer report")
    );
}

#[test]
fn nested_crate_discovers_repository_files() {
    let d = TempDir::new().unwrap();
    let source = fixture("nested-repo");
    for file in [
        "Cargo.toml",
        "crates/demo/Cargo.toml",
        ".github/workflows/ci.yml",
        ".github/dependabot.yml",
        ".github/CODEOWNERS",
        "LICENSE",
    ] {
        let dest = d.path().join(file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(source.join(file), dest).unwrap();
    }
    fs::write(d.path().join(".git"), "gitdir: /example\n").unwrap();
    let p = bessemer::project::Project::load(&d.path().join("crates/demo"), None).unwrap();
    assert_eq!(
        p.workflows[0].path,
        PathBuf::from("../../.github/workflows/ci.yml")
    );
    let a = cmd()
        .arg(d.path().join("crates/demo"))
        .args(["--format", "json", "--fail-on", "never"])
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
    for id in [
        "ci/workflow-exists",
        "ci/msrv-job",
        "supply-chain/dependabot",
        "governance/codeowners",
        "governance/license-present",
    ] {
        let finding = v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == id)
            .unwrap();
        assert_eq!(finding["status"], "pass", "{finding}");
    }
}

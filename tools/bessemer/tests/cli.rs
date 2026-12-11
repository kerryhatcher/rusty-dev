#![expect(
    clippy::many_single_char_names,
    reason = "short names keep the test code readable"
)]

use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;
use tempfile::TempDir;

fn project_dir() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();
    dir
}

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
    let dir = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
    let a = cmd().arg(d.path()).assert().code(2);
    assert!(stderr(&a).contains("Cargo.toml"));
}

#[test]
fn bad_config_level_exits_2_naming_value() {
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
    let d = project_dir();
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
fn nested_crate_finds_dist_config_at_the_repository_root() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join(".git"), "gitdir: /example\n").unwrap();
    fs::create_dir_all(d.path().join("tools/demo/src")).unwrap();
    fs::write(
        d.path().join("tools/demo/Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nclap = { version = \"4\", features = [\"derive\"] }\n",
    )
    .unwrap();
    fs::write(d.path().join("tools/demo/src/main.rs"), "fn main() {}\n").unwrap();
    let dist_status = |d: &TempDir| {
        let a = cmd()
            .arg(d.path().join("tools/demo"))
            .args([
                "--format",
                "json",
                "--fail-on",
                "never",
                "--project-type",
                "cli-tui",
            ])
            .assert()
            .success();
        let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "cli/dist")
            .unwrap()["status"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(dist_status(&d), "fail");
    fs::write(
        d.path().join("dist-workspace.toml"),
        "[workspace]\nmembers = [\"cargo:tools/demo\"]\n",
    )
    .unwrap();
    assert_eq!(dist_status(&d), "pass");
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

#[test]
fn nested_dependabot_prefers_local_extensions_and_reports_selected_path() {
    let d = project_dir();
    let root = d.path();
    let project = root.join("crates/demo");
    fs::create_dir_all(project.join(".github")).unwrap();
    fs::create_dir_all(root.join(".github")).unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let local = project.join(".github/dependabot.yaml");
    let remote = root.join(".github/dependabot.yml");
    let finding = || {
        let a = cmd()
            .arg(&project)
            .args(["--format", "json", "--fail-on", "never"])
            .assert()
            .success();
        let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "supply-chain/dependabot")
            .unwrap()
            .clone()
    };
    fs::write(&local, "version: 2\n").unwrap();
    fs::write(&remote, "cooldown:\n").unwrap();
    let f = finding();
    assert_eq!(f["status"], "fail");
    assert_eq!(f["path"], ".github/dependabot.yaml");
    fs::write(&local, "cooldown:\n").unwrap();
    fs::write(&remote, "version: 2\n").unwrap();
    assert_eq!(finding()["status"], "pass");
    fs::remove_file(&local).unwrap();
    let f = finding();
    assert_eq!(f["status"], "fail");
    assert_eq!(f["path"], "../../.github/dependabot.yml");
    fs::rename(&remote, root.join(".github/dependabot.yaml")).unwrap();
    assert_eq!(finding()["path"], "../../.github/dependabot.yaml");
}

#[test]
fn nested_crate_discovers_repository_tool_configs() {
    let d = project_dir();
    let root = d.path();
    let project = root.join("crates/demo");
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(root.join("supply-chain")).unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let ids = [
        "local-dev/gitignore-target",
        "supply-chain/deny-toml",
        "supply-chain/vet",
        "release/release-plz",
    ];
    let findings = || {
        let a = cmd()
            .arg(&project)
            .args(["--format", "json", "--fail-on", "never"])
            .assert()
            .success();
        let v: serde_json::Value = serde_json::from_str(&stdout(&a)).unwrap();
        let all = v["findings"].as_array().unwrap().clone();
        ids.map(|id| all.iter().find(|f| f["id"] == id).unwrap().clone())
    };
    assert!(findings().iter().all(|f| f["status"] == "fail"));
    // A root-anchored `/target` does not cover a nested crate's target directory.
    fs::write(root.join(".gitignore"), "/target\n").unwrap();
    let [gitignore, ..] = findings();
    assert_eq!(gitignore["status"], "fail");
    assert_eq!(gitignore["path"], "../../.gitignore");
    fs::write(root.join(".gitignore"), "target/\n").unwrap();
    fs::write(
        root.join("deny.toml"),
        "[advisories]\n[licenses]\n[bans]\n[sources]\n",
    )
    .unwrap();
    fs::write(root.join("supply-chain/config.toml"), "").unwrap();
    fs::write(root.join("release-plz.toml"), "").unwrap();
    for f in findings() {
        assert_eq!(f["status"], "pass", "{f}");
    }
    // A project-local copy wins over the repository copy.
    fs::write(project.join("deny.toml"), "[advisories]\n").unwrap();
    let [_, deny, ..] = findings();
    assert_eq!(deny["status"], "fail");
    assert_eq!(deny["path"], "deny.toml");
    // A local file that exists but cannot be read is reported, not replaced by the repository copy.
    fs::write(project.join("deny.toml"), [0xff, 0xfe, 0x00]).unwrap();
    let [_, deny, ..] = findings();
    assert_eq!(deny["status"], "fail");
    assert_eq!(deny["path"], "deny.toml");
    assert!(
        deny["message"].as_str().unwrap().contains("cannot be read"),
        "{deny}"
    );
    fs::remove_file(project.join("deny.toml")).unwrap();
    fs::write(root.join("deny.toml"), "[advisories]\n").unwrap();
    let [_, deny, ..] = findings();
    assert_eq!(deny["status"], "fail");
    assert_eq!(deny["path"], "../../deny.toml");
    // A project-local `/target` covers the project's own target directory.
    fs::write(project.join(".gitignore"), "/target\n").unwrap();
    let [gitignore, ..] = findings();
    assert_eq!(gitignore["status"], "pass");
}

#[test]
fn workspace_member_uses_workspace_target_for_gitignore() {
    let d = project_dir();
    let root = d.path();
    let project = root.join("crates/demo");
    fs::create_dir_all(&project).unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[package]\nname='demo'\nversion='0.1.0'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['crates/*']\n",
    )
    .unwrap();
    let finding = || {
        let output = cmd()
            .arg(&project)
            .args(["--format", "json", "--fail-on", "never"])
            .assert()
            .success();
        let value: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
        value["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "local-dev/gitignore-target")
            .unwrap()
            .clone()
    };
    fs::write(root.join(".gitignore"), "/target\n").unwrap();
    assert_eq!(finding()["status"], "pass");
    fs::write(root.join(".gitignore"), "/crates/demo/target/\n").unwrap();
    assert_eq!(finding()["status"], "fail");
    fs::write(project.join(".gitignore"), "/target\n").unwrap();
    assert_eq!(finding()["status"], "fail");
    fs::remove_file(project.join(".gitignore")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['crates/*']\nexclude=['crates/demo']\n",
    )
    .unwrap();
    assert_eq!(finding()["status"], "pass");
}

#[test]
fn explicit_package_workspace_selects_target_for_gitignore() {
    for (workspace_dir, workspace_path, workspace_manifest, target_pattern) in [
        ("rust", "../../rust", "../tools/cli", "/rust/target/"),
        ("", "../..", "tools/cli", "/target/"),
    ] {
        let d = project_dir();
        let root = d.path();
        let project = root.join("tools/cli");
        let workspace = root.join(workspace_dir);
        fs::create_dir_all(project.join("src")).unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(project.join("src/lib.rs"), "").unwrap();
        fs::write(project.join("Cargo.toml"), format!("[package]\nname='cli'\nversion='0.1.0'\nedition='2021'\nworkspace='{workspace_path}'\n")).unwrap();
        fs::write(
            workspace.join("Cargo.toml"),
            format!("[workspace]\nmembers=['{workspace_manifest}']\nresolver='2'\n"),
        )
        .unwrap();
        // An intervening workspace must not override the explicit path.
        fs::write(root.join("tools/Cargo.toml"), "[workspace]\nresolver='2'\n").unwrap();
        let metadata = std::process::Command::new("cargo")
            .args([
                "metadata",
                "--no-deps",
                "--format-version",
                "1",
                "--offline",
            ])
            .current_dir(&project)
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .unwrap();
        assert!(
            metadata.status.success(),
            "{}",
            String::from_utf8_lossy(&metadata.stderr)
        );
        let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
        assert_eq!(
            PathBuf::from(metadata["target_directory"].as_str().unwrap())
                .parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .join("target"),
            workspace.canonicalize().unwrap().join("target")
        );
        for (pattern, expected) in [(target_pattern, "pass"), ("/tools/cli/target/", "fail")] {
            fs::write(root.join(".gitignore"), pattern).unwrap();
            let output = cmd()
                .arg(&project)
                .args(["--format", "json", "--fail-on", "never"])
                .assert()
                .success();
            let value: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
            let finding = value["findings"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["id"] == "local-dev/gitignore-target")
                .unwrap();
            assert_eq!(finding["status"], expected, "{pattern}");
        }
    }
}

#[test]
fn cargo_workspace_target_matches_gitignore_for_implicit_and_excluded_crates() {
    for (implicit, ignore, expected) in [
        (true, "/target\n", "pass"),
        (true, "/internal/helper/target/\n", "fail"),
        (false, "/target\n", "fail"),
        (false, "/packages/standalone/demo/target/\n", "pass"),
    ] {
        let d = project_dir();
        let root = d.path();
        let write_crate = |dir: &str, name: &str, dependencies: &str| {
            let path = root.join(dir);
            fs::create_dir_all(path.join("src")).unwrap();
            fs::write(path.join("src/lib.rs"), "").unwrap();
            fs::write(
                path.join("Cargo.toml"),
                format!(
                    "[package]\nname='{name}'\nversion='0.1.0'\nedition='2021'\n{dependencies}"
                ),
            )
            .unwrap();
        };
        let project = if implicit {
            fs::write(
                root.join("Cargo.toml"),
                "[workspace]\nmembers=['crates/demo']\nresolver='2'\n",
            )
            .unwrap();
            write_crate(
                "crates/demo",
                "demo",
                "[dependencies]\nbridge={path='../../internal/bridge'}\n",
            );
            write_crate(
                "internal/bridge",
                "bridge",
                "[dependencies]\nhelper={path='../helper'}\n",
            );
            write_crate("internal/helper", "helper", "");
            root.join("internal/helper")
        } else {
            fs::write(root.join("Cargo.toml"), "[workspace]\nmembers=['packages/*/*']\nexclude=['packages/standalone']\nresolver='2'\n").unwrap();
            write_crate("packages/active/app", "app", "");
            write_crate("packages/standalone/demo", "demo", "");
            root.join("packages/standalone/demo")
        };
        fs::write(root.join(".gitignore"), ignore).unwrap();
        let metadata = std::process::Command::new("cargo")
            .args([
                "metadata",
                "--no-deps",
                "--format-version",
                "1",
                "--offline",
            ])
            .current_dir(&project)
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .unwrap();
        assert!(
            metadata.status.success(),
            "{}",
            String::from_utf8_lossy(&metadata.stderr)
        );
        let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
        let cargo_target = PathBuf::from(metadata["target_directory"].as_str().unwrap());
        let expected_target = if implicit {
            root.join("target")
        } else {
            project.join("target")
        };
        assert_eq!(
            cargo_target
                .parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .join("target"),
            expected_target
                .parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .join("target")
        );
        let output = cmd()
            .arg(&project)
            .args(["--format", "json", "--fail-on", "never"])
            .assert()
            .success();
        let value: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
        let finding = value["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "local-dev/gitignore-target")
            .unwrap();
        assert_eq!(finding["status"], expected, "{ignore}");
    }
}

#[test]
fn workspace_discovery_continues_above_excluding_workspace() {
    let d = project_dir();
    let root = d.path();
    let project = root.join("inner/excluded/demo");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::write(project.join("src/lib.rs"), "").unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[package]\nname='demo'\nversion='0.1.0'\nedition='2021'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['inner/excluded/demo']\nresolver='2'\n",
    )
    .unwrap();
    fs::write(
        root.join("inner/Cargo.toml"),
        "[workspace]\nexclude=['excluded']\nresolver='2'\n",
    )
    .unwrap();
    fs::write(root.join(".gitignore"), "/target\n").unwrap();
    let metadata = std::process::Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
        ])
        .current_dir(&project)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    assert!(
        metadata.status.success(),
        "{}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
    assert_eq!(
        PathBuf::from(metadata["target_directory"].as_str().unwrap())
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .join("target"),
        root.canonicalize().unwrap().join("target")
    );
    let output = cmd()
        .arg(&project)
        .args(["--format", "json", "--fail-on", "never"])
        .assert()
        .success();
    let value: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let finding = value["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "local-dev/gitignore-target")
        .unwrap();
    assert_eq!(finding["status"], "pass");
}

#[test]
fn nested_workflow_errors_do_not_rewrite_member_manifest_errors() {
    let d = project_dir();
    let root = d.path();
    let project = root.join("crates/demo");
    fs::create_dir_all(project.join(".github/workflows/helper")).unwrap();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[workspace]\nmembers = [\".github/workflows/helper\"]\n",
    )
    .unwrap();
    fs::write(
        project.join(".github/workflows/helper/Cargo.toml"),
        "[broken\n",
    )
    .unwrap();
    fs::write(root.join(".github/workflows/ci.yml"), "broken: [\n").unwrap();
    let p = bessemer::project::Project::load(&project, None).unwrap();
    let paths: Vec<_> = p
        .parse_errors
        .iter()
        .map(|(path, _)| path.clone())
        .collect();
    assert!(
        paths.contains(&PathBuf::from(".github/workflows/helper/Cargo.toml")),
        "{paths:?}"
    );
    assert!(
        paths.contains(&PathBuf::from("../../.github/workflows/ci.yml")),
        "{paths:?}"
    );
}

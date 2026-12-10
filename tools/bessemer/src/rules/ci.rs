//! Rules for GitHub Actions workflows.

use std::path::PathBuf;

use saphyr::{ScalarOwned, YamlOwned as Value};

use crate::project::{Project, Workflow};
use crate::rule::{FnRule, Outcome, ProjectType, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    vec![
        FnRule::new("ci/workflow-exists", Tier::L1, "ci-cd.md", workflow_exists),
        FnRule::new("ci/locked-flag", Tier::L2, "ci-cd.md", locked_flag),
        FnRule::new("ci/actions-pinned", Tier::L2, "ci-cd.md", actions_pinned),
        FnRule::new(
            "ci/permissions-read",
            Tier::L2,
            "ci-cd.md",
            permissions_read,
        ),
        FnRule::new(
            "ci/persist-credentials",
            Tier::L2,
            "ci-cd.md",
            persist_credentials,
        ),
        FnRule::new("ci/merge-group", Tier::L2, "ci-cd.md", merge_group),
        FnRule::new("ci/msrv-job", Tier::L2, "msrv.md", msrv_job),
        FnRule::new("ci/pr-title", Tier::L2, "releases.md", pr_title),
        FnRule::new(
            "ci/semver-checks",
            Tier::L3,
            "code-quality.md",
            semver_checks,
        )
        .only(&[ProjectType::Library]),
        FnRule::new("ci/scheduled", Tier::L3, "ci-cd.md", scheduled),
    ]
}

const SKIP_NO_WORKFLOWS: &str = "no workflow files";

/// Names of the triggers in the `on:` key.
pub(super) fn triggers(w: &Workflow) -> Vec<String> {
    let on = w.doc.as_mapping_get("on");
    match on {
        Some(Value::Value(ScalarOwned::String(s))) => vec![s.clone()],
        Some(Value::Sequence(seq)) => seq
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        Some(Value::Mapping(m)) => m
            .keys()
            .filter_map(|k| k.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn has_trigger(p: &Project, name: &str) -> bool {
    p.workflows
        .iter()
        .any(|w| triggers(w).iter().any(|t| t == name))
}

/// All steps of all jobs.
fn steps(w: &Workflow) -> Vec<&Value> {
    let Some(jobs) = w.doc.as_mapping_get("jobs").and_then(Value::as_mapping) else {
        return Vec::new();
    };
    jobs.values()
        .filter_map(|j| j.as_mapping_get("steps").and_then(Value::as_sequence))
        .flatten()
        .collect()
}

/// 1-based line of the first line that contains `needle`.
fn line_of(text: &str, needle: &str) -> Option<u32> {
    text.lines()
        .position(|l| l.contains(needle))
        .map(|i| u32::try_from(i + 1).unwrap_or(u32::MAX))
}

struct Offender {
    path: PathBuf,
    line: Option<u32>,
    what: String,
}

fn report_offenders(offenders: &[Offender], summary: &str, fix: &str) -> Outcome {
    let Some(first) = offenders.first() else {
        return Outcome::Pass;
    };
    let list: Vec<&str> = offenders.iter().take(5).map(|o| o.what.as_str()).collect();
    let more = if offenders.len() > 5 {
        format!(" (and {} more)", offenders.len() - 5)
    } else {
        String::new()
    };
    Outcome::fail_at(
        format!("{summary}: {}{more}", list.join("; ")),
        fix,
        first.path.clone(),
        first.line,
    )
}

fn workflow_exists(p: &Project) -> Outcome {
    if has_trigger(p, "pull_request") {
        Outcome::Pass
    } else {
        let dir = p.workflow_dir();
        Outcome::fail_at(
            "No workflow runs on pull_request",
            format!(
                "Add {}/ci.yml that runs on `pull_request`.",
                super::slash(&dir)
            ),
            dir,
            None,
        )
    }
}

const LOCKED_SUBCOMMANDS: [&str; 6] = ["build", "test", "clippy", "nextest", "doc", "check"];

/// Join lines that end in a backslash.
fn join_continuations(script: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in script.lines() {
        if let Some(stripped) = line.trim_end().strip_suffix('\\') {
            cur.push_str(stripped);
            cur.push(' ');
        } else {
            cur.push_str(line);
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Remove a `#` comment from a shell line.
fn strip_comment(line: &str) -> &str {
    let mut prev_space = true;
    for (i, ch) in line.char_indices() {
        if ch == '#' && prev_space {
            return &line[..i];
        }
        prev_space = ch.is_whitespace();
    }
    line
}

/// Split a shell line into simple commands at `&&`, `||`, `;`, and `|`.
fn segments(line: &str) -> Vec<String> {
    line.replace("&&", ";")
        .replace("||", ";")
        .replace('|', ";")
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Cargo global options that take a separate value (`--color always`, `-Z flag`).
const OPTIONS_WITH_VALUE: [&str; 4] = ["--color", "--config", "-Z", "-C"];

/// Split a script into simple commands, each as its words with quotes removed.
///
/// Commands end at an unquoted `;`, `|`, `&`, or newline. An unquoted `#` that starts a
/// word begins a comment. A backslash before a newline joins the lines. Text inside
/// quotes stays in one word, so `echo "a; cargo test"` is one `echo` command.
pub(super) fn shell_commands(script: &str) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    let mut chars = script.chars().peekable();
    let end_word = |words: &mut Vec<String>, word: &mut String, in_word: &mut bool| {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else if ch == '\\'
                && q == '"'
                && chars.peek().is_some_and(|c| matches!(c, '"' | '\\'))
            {
                word.extend(chars.next());
            } else {
                word.push(ch);
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                in_word = true;
            }
            '\\' => match chars.next() {
                Some('\n') | None => {}
                Some(next) => {
                    word.push(next);
                    in_word = true;
                }
            },
            '#' if !in_word => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                end_word(&mut words, &mut word, &mut in_word);
                if !words.is_empty() {
                    out.push(std::mem::take(&mut words));
                }
            }
            ';' | '|' | '&' | '\n' => {
                end_word(&mut words, &mut word, &mut in_word);
                if ch == '\n' {
                    if let Some(delimiter) = heredoc_delimiter(&words) {
                        skip_heredoc_body(&mut chars, &delimiter);
                    }
                }
                if !words.is_empty() {
                    out.push(std::mem::take(&mut words));
                }
            }
            c if c.is_whitespace() => end_word(&mut words, &mut word, &mut in_word),
            c => {
                word.push(c);
                in_word = true;
            }
        }
    }
    end_word(&mut words, &mut word, &mut in_word);
    if !words.is_empty() {
        out.push(words);
    }
    out
}

/// The delimiter of a here-document that a command opens (`cat <<'EOF'`, `cat <<-EOF`).
fn heredoc_delimiter(words: &[String]) -> Option<String> {
    let mut iter = words.iter();
    while let Some(w) = iter.next() {
        let Some(rest) = w.strip_prefix("<<") else {
            continue;
        };
        if rest.starts_with('<') {
            continue;
        }
        let rest = rest.strip_prefix('-').unwrap_or(rest);
        let delimiter = if rest.is_empty() {
            iter.next()?.as_str()
        } else {
            rest
        };
        return Some(delimiter.to_string());
    }
    None
}

/// Discard here-document body lines up to and including the closing delimiter line.
fn skip_heredoc_body(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, delimiter: &str) {
    let mut line = String::new();
    for c in chars.by_ref() {
        if c == '\n' {
            if line.trim() == delimiter {
                return;
            }
            line.clear();
        } else {
            line.push(c);
        }
    }
}

/// Words that may start a command after a shell control construct.
const CONTROL_WORDS: [&str; 8] = ["if", "then", "else", "elif", "do", "while", "until", "!"];

/// The cargo subcommand that a simple command runs, such as `llvm-cov` for
/// `RUSTFLAGS=x cargo +nightly llvm-cov nextest`. Leading `@` and `-` are just modifiers.
pub(super) fn cargo_subcommand(words: &[String]) -> Option<&str> {
    let mut tokens = words.iter().map(String::as_str);
    let first = tokens
        .by_ref()
        .map(|t| t.trim_start_matches(['@', '-']))
        .find(|t| !t.is_empty() && !is_env_assignment(t) && !CONTROL_WORDS.contains(t))?;
    if first != "cargo" {
        return None;
    }
    while let Some(t) = tokens.next() {
        if t.starts_with('+') {
            continue;
        }
        if t.starts_with('-') {
            if OPTIONS_WITH_VALUE.contains(&t) {
                tokens.next();
            }
            continue;
        }
        return Some(t);
    }
    None
}

fn is_env_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// True when a script runs `cargo <subcommand>` as an actual command.
pub(super) fn runs_cargo(script: &str, subcommand: &str) -> bool {
    shell_commands(script)
        .iter()
        .any(|words| cargo_subcommand(words) == Some(subcommand))
}

/// True when the command is a cargo build command without `--locked` or `--frozen`.
fn needs_locked(cmd: &str) -> bool {
    let mut tokens = cmd.split_whitespace().skip_while(|t| t.contains('='));
    if tokens.next() != Some("cargo") {
        return false;
    }
    let mut sub = tokens.next();
    while let Some(t) = sub {
        if t.starts_with('+') {
            sub = tokens.next();
        } else if t.starts_with('-') {
            if OPTIONS_WITH_VALUE.contains(&t) {
                tokens.next();
            }
            sub = tokens.next();
        } else {
            break;
        }
    }
    sub.is_some_and(|s| LOCKED_SUBCOMMANDS.contains(&s))
        && !cmd
            .split_whitespace()
            .any(|t| t == "--locked" || t == "--frozen")
}

fn locked_flag(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped(SKIP_NO_WORKFLOWS.to_string());
    }
    let mut offenders = Vec::new();
    for w in &p.workflows {
        for step in steps(w) {
            let Some(script) = step.as_mapping_get("run").and_then(Value::as_str) else {
                continue;
            };
            for cmd in join_continuations(script)
                .iter()
                .flat_map(|l| segments(strip_comment(l)))
                .filter(|c| needs_locked(c))
            {
                let shown = cmd.split_whitespace().collect::<Vec<_>>().join(" ");
                let first_word = shown.split(" --").next().unwrap_or(&shown).to_string();
                offenders.push(Offender {
                    path: w.path.clone(),
                    line: line_of(&w.text, &first_word).or_else(|| line_of(&w.text, "cargo")),
                    what: first_word,
                });
            }
        }
    }
    report_offenders(
        &offenders,
        "cargo command without --locked",
        "Add `--locked` to each cargo command.",
    )
}

fn is_pinned(uses: &str) -> bool {
    if uses.starts_with("./") || uses.starts_with("docker://") {
        return true;
    }
    uses.split_once('@')
        .is_some_and(|(_, r)| r.len() == 40 && r.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn actions_pinned(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped(SKIP_NO_WORKFLOWS.to_string());
    }
    let mut offenders = Vec::new();
    for w in &p.workflows {
        let mut uses: Vec<&str> = steps(w)
            .iter()
            .filter_map(|s| s.as_mapping_get("uses").and_then(Value::as_str))
            .collect();
        if let Some(jobs) = w.doc.as_mapping_get("jobs").and_then(Value::as_mapping) {
            uses.extend(
                jobs.values()
                    .filter_map(|j| j.as_mapping_get("uses").and_then(Value::as_str)),
            );
        }
        for u in uses.into_iter().filter(|u| !is_pinned(u)) {
            offenders.push(Offender {
                path: w.path.clone(),
                line: line_of(&w.text, &format!("uses: {u}")),
                what: u.to_string(),
            });
        }
    }
    report_offenders(
        &offenders,
        "action not pinned to a full commit SHA",
        "Replace the tag with the 40-character commit SHA and keep the tag in a comment.",
    )
}

fn permissions_read(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped(SKIP_NO_WORKFLOWS.to_string());
    }
    let mut offenders = Vec::new();
    for w in &p.workflows {
        let what = match w.doc.as_mapping_get("permissions") {
            None => Some("no top-level permissions".to_string()),
            Some(Value::Value(ScalarOwned::String(s))) if s == "write-all" => {
                Some("permissions: write-all".to_string())
            }
            Some(Value::Mapping(m)) if m.values().any(|v| v.as_str() == Some("write")) => {
                Some("top-level permission with write access".to_string())
            }
            _ => None,
        };
        if let Some(what) = what {
            offenders.push(Offender {
                path: w.path.clone(),
                line: line_of(&w.text, "permissions"),
                what,
            });
        }
    }
    report_offenders(
        &offenders,
        "workflow permissions are not read-only",
        "Set top-level `permissions: { contents: read }` and grant more only per job.",
    )
}

fn persist_credentials(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped(SKIP_NO_WORKFLOWS.to_string());
    }
    let mut offenders = Vec::new();
    for w in &p.workflows {
        for step in steps(w) {
            let uses = step
                .as_mapping_get("uses")
                .and_then(Value::as_str)
                .unwrap_or("");
            if !uses.starts_with("actions/checkout@") {
                continue;
            }
            // The checkout action reads the input as a string, so `"false"` also works.
            let ok = match step
                .as_mapping_get("with")
                .and_then(|x| x.as_mapping_get("persist-credentials"))
            {
                Some(Value::Value(ScalarOwned::Boolean(b))) => !b,
                Some(Value::Value(ScalarOwned::String(s))) => s.eq_ignore_ascii_case("false"),
                _ => false,
            };
            if !ok {
                offenders.push(Offender {
                    path: w.path.clone(),
                    line: line_of(&w.text, &format!("uses: {uses}")),
                    what: format!("{uses} without persist-credentials: false"),
                });
            }
        }
    }
    report_offenders(
        &offenders,
        "checkout keeps credentials",
        "Add `with: { persist-credentials: false }`.",
    )
}

fn text_has(p: &Project, needles: &[&str]) -> bool {
    let text = p.workflow_text().to_lowercase();
    needles.iter().any(|n| text.contains(n))
}

fn keyword_rule(p: &Project, ok: bool, message: &str, fix: &str) -> Outcome {
    if ok {
        Outcome::Pass
    } else {
        let dir = p.workflow_dir();
        Outcome::fail_at(
            message,
            format!("{fix} See {}.", super::slash(&dir)),
            dir,
            None,
        )
    }
}

fn merge_group(p: &Project) -> Outcome {
    keyword_rule(
        p,
        has_trigger(p, "merge_group"),
        "No workflow has the merge_group trigger",
        "Add `merge_group:` to the `on:` key of the CI workflow.",
    )
}

fn scheduled(p: &Project) -> Outcome {
    keyword_rule(
        p,
        has_trigger(p, "schedule"),
        "No workflow has a schedule trigger",
        "Add a weekly `schedule:` trigger with a cron value.",
    )
}

fn msrv_job(p: &Project) -> Outcome {
    keyword_rule(
        p,
        text_has(p, &["msrv"]),
        "No CI job checks the MSRV",
        "Add an `msrv` job that runs tests on the `rust-version` toolchain.",
    )
}

fn semver_checks(p: &Project) -> Outcome {
    keyword_rule(
        p,
        text_has(p, &["semver-checks"]),
        "No CI job runs cargo-semver-checks",
        "Add a job that runs `cargo semver-checks`.",
    )
}

fn pr_title(p: &Project) -> Outcome {
    let by_name = p
        .workflows
        .iter()
        .any(|w| w.path.to_string_lossy().contains("pr-title"));
    keyword_rule(
        p,
        by_name || text_has(p, &["pr-title", "action-semantic-pull-request"]),
        "No workflow checks the pull request title",
        "Add a pr-title workflow that enforces Conventional Commits.",
    )
}

#[cfg(test)]
mod tests {
    fn words(script: &str) -> Vec<Vec<String>> {
        shell_commands(script)
    }

    #[test]
    fn shell_commands_split_only_at_unquoted_separators() {
        assert_eq!(
            words("echo \"a; cargo test\" && cargo build | tee x\n# note\nls # tail"),
            vec![
                vec!["echo", "a; cargo test"],
                vec!["cargo", "build"],
                vec!["tee", "x"],
                vec!["ls"],
            ]
        );
        assert_eq!(
            words("cargo \\\n  llvm-cov nextest"),
            vec![vec!["cargo", "llvm-cov", "nextest"]]
        );
        assert_eq!(words("echo 'it'\"s\" # c"), vec![vec!["echo", "its"]]);
    }

    #[test]
    fn cargo_subcommand_skips_env_toolchain_and_options() {
        let sub = |s: &str| {
            let cmds = words(s);
            cmds.first()
                .and_then(|w| cargo_subcommand(w))
                .map(str::to_string)
        };
        assert_eq!(sub("cargo test").as_deref(), Some("test"));
        assert_eq!(
            sub("RUSTFLAGS=-Dwarnings cargo +nightly --color always mutants -j 2").as_deref(),
            Some("mutants")
        );
        assert_eq!(sub("@cargo llvm-cov nextest").as_deref(), Some("llvm-cov"));
        assert_eq!(sub("-cargo geiger").as_deref(), Some("geiger"));
        assert_eq!(sub("echo cargo test"), None);
        assert_eq!(sub("just cargo-test"), None);
        assert!(runs_cargo("echo hi\ncargo mutants", "mutants"));
        assert!(!runs_cargo("echo cargo mutants", "mutants"));
    }

    use super::*;
    use crate::testutil::{failure, passes, project};

    const SHA: &str = "de0fac2e4500dabe0009e67214ff5f5447ce83dd";

    fn wf(body: &str) -> Vec<(&'static str, String)> {
        vec![(".github/workflows/ci.yml", body.to_string())]
    }

    fn proj(body: &str) -> (tempfile::TempDir, Project) {
        let files = wf(body);
        let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        project(&refs)
    }

    #[test]
    fn nested_workflow_findings_point_to_repository_directory() {
        let (d, _) = project(&[
            (
                "crates/demo/Cargo.toml",
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
            ),
            (".github/workflows/ci.yml", "on: push\njobs: {}\n"),
        ]);
        let p = Project::load(&d.path().join("crates/demo"), None).unwrap();
        for outcome in [
            workflow_exists(&p),
            merge_group(&p),
            scheduled(&p),
            msrv_job(&p),
            semver_checks(&p),
            pr_title(&p),
        ] {
            match outcome {
                Outcome::Fail { path, fix, .. } => {
                    assert_eq!(
                        path.unwrap(),
                        std::path::PathBuf::from("../../.github/workflows")
                    );
                    assert!(fix.contains("../../.github/workflows"), "{fix}");
                }
                other => panic!("expected failure: {other:?}"),
            }
        }
    }

    #[test]
    fn workflow_exists_rule() {
        let (_d, p) = proj("on:\n  pull_request:\njobs: {}\n");
        assert!(passes(&workflow_exists(&p)));
        let (_d, p) = proj("on: [pull_request, push]\njobs: {}\n");
        assert!(passes(&workflow_exists(&p)));
        let (_d, p) = proj("on: push\njobs: {}\n");
        assert!(!passes(&workflow_exists(&p)));
    }

    #[test]
    fn workflow_triggers_accept_github_actions_forms() {
        for body in [
            "on: pull_request\njobs: {}\n",
            "'on': [push, pull_request, merge_group]\njobs: {}\n",
            "on:\n  pull_request:\n    branches: [main]\n  merge_group:\n  schedule:\n    - cron: '0 0 * * *'\njobs: {}\n",
        ] {
            let (_d, p) = proj(body);
            assert!(passes(&workflow_exists(&p)), "{body}");
        }
        let (_d, p) = proj("on: [pull_request, merge_group, schedule]\njobs: {}\n");
        assert!(passes(&merge_group(&p)));
        assert!(passes(&scheduled(&p)));
    }

    #[test]
    fn empty_workflow_directory_fails_workflow_exists() {
        let (_d, p) = project(&[]);
        assert!(failure(&workflow_exists(&p)).0.contains("workflow"));
        assert!(matches!(actions_pinned(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn actions_pinned_passes_on_sha() {
        let (_d, p) = proj(&format!(
            "on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@{SHA} # v6\n"
        ));
        assert!(passes(&actions_pinned(&p)));
    }

    #[test]
    fn actions_pinned_fails_on_tag_and_reports_line() {
        let (_d, p) =
            proj("on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@v4\n");
        match actions_pinned(&p) {
            Outcome::Fail {
                message,
                line,
                path,
                ..
            } => {
                assert!(message.contains("actions/checkout@v4"), "{message}");
                assert_eq!(line, Some(5));
                assert!(path.unwrap().ends_with("ci.yml"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn actions_pinned_ignores_local_and_docker() {
        let (_d, p) = proj(
            "on: push\njobs:\n  a:\n    steps:\n      - uses: ./.github/actions/x\n      - uses: docker://alpine:3\n",
        );
        assert!(passes(&actions_pinned(&p)));
    }

    #[test]
    fn locked_flag_rule() {
        let ok = "on: push\njobs:\n  a:\n    steps:\n      - run: cargo test --locked\n      - run: |\n          cargo clippy \\\n            --all-targets --locked\n      - run: cargo install cargo-deny\n";
        let (_d, p) = proj(ok);
        assert!(passes(&locked_flag(&p)));
        let (_d, p) =
            proj("on: push\njobs:\n  a:\n    steps:\n      - run: cargo +stable build --release\n");
        let (msg, _) = failure(&locked_flag(&p));
        assert!(msg.contains("cargo +stable build"), "{msg}");
    }

    #[test]
    fn permissions_read_rule() {
        let (_d, p) = proj("on: push\npermissions:\n  contents: read\njobs: {}\n");
        assert!(passes(&permissions_read(&p)));
        let (_d, p) = proj("on: push\njobs: {}\n");
        assert!(!passes(&permissions_read(&p)));
        let (_d, p) = proj("on: push\npermissions:\n  contents: write\njobs: {}\n");
        assert!(!passes(&permissions_read(&p)));
        let (_d, p) = proj("on: push\npermissions: write-all\njobs: {}\n");
        assert!(!passes(&permissions_read(&p)));
    }

    #[test]
    fn checkout_persist_credentials() {
        let bad =
            format!("on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@{SHA}\n");
        let (_d, p) = proj(&bad);
        assert!(!passes(&persist_credentials(&p)));
        let ok = format!(
            "on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@{SHA}\n        with:\n          persist-credentials: false\n"
        );
        let (_d, p) = proj(&ok);
        assert!(passes(&persist_credentials(&p)));
    }

    #[test]
    fn keyword_rules() {
        let (_d, p) = proj(
            "on:\n  merge_group:\n  schedule:\n    - cron: '0 0 * * 1'\njobs:\n  msrv:\n    steps:\n      - run: cargo semver-checks\n",
        );
        assert!(passes(&merge_group(&p)));
        assert!(passes(&scheduled(&p)));
        assert!(passes(&msrv_job(&p)));
        assert!(passes(&semver_checks(&p)));
        let (_d, p) = proj("on: push\njobs: {}\n");
        assert!(!passes(&merge_group(&p)));
        assert!(!passes(&scheduled(&p)));
        assert!(!passes(&msrv_job(&p)));
        assert!(!passes(&semver_checks(&p)));
    }

    #[test]
    fn pr_title_detected_by_file_name() {
        let (_d, p) = project(&[(
            ".github/workflows/pr-title.yml",
            "on: pull_request\njobs: {}\n",
        )]);
        assert!(passes(&pr_title(&p)));
        let (_d, p) = proj("on: push\njobs: {}\n");
        assert!(!passes(&pr_title(&p)));
    }

    #[test]
    fn unparseable_yaml_gives_fail_not_panic() {
        let (_d, p) = proj("a: [unclosed\n");
        let rules = rules()
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn crate::rule::Rule>)
            .collect::<Vec<_>>();
        let report = crate::engine::evaluate(&p, &rules, &crate::config::Config::default());
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.id == "project/parse-error" && f.message.contains("ci.yml"))
        );
    }

    #[test]
    fn locked_flag_checks_each_command_segment() {
        let (_d, p) = proj(
            "on: push\njobs:\n  a:\n    steps:\n      - run: cargo fmt --check && cargo test\n",
        );
        assert!(failure(&locked_flag(&p)).0.contains("cargo test"));
        let (_d, p) = proj(
            "on: push\njobs:\n  a:\n    steps:\n      - run: echo \"cargo test --locked is good\"; cargo clippy\n",
        );
        assert!(failure(&locked_flag(&p)).0.contains("cargo clippy"));
        let (_d, p) = proj(
            "on: push\njobs:\n  a:\n    steps:\n      - run: cargo fmt --check && cargo test --locked\n",
        );
        assert!(passes(&locked_flag(&p)));
    }

    #[test]
    fn locked_flag_ignores_comments() {
        let (_d, p) = proj(
            "on: push\njobs:\n  a:\n    steps:\n      - run: |\n          # cargo build is run below\n          cargo build --locked # cargo test\n",
        );
        assert!(passes(&locked_flag(&p)));
    }

    #[test]
    fn locked_flag_skips_cargo_global_options() {
        let wf = |cmd: &str| format!("on: push\njobs:\n  a:\n    steps:\n      - run: {cmd}\n");
        for bad in [
            "cargo --verbose test",
            "cargo -Z unstable-options test",
            "cargo --color always test",
        ] {
            let (_d, p) = proj(&wf(bad));
            assert!(!passes(&locked_flag(&p)), "{bad}");
        }
        for ok in [
            "cargo --verbose test --locked",
            "cargo --color always test --locked",
            "cargo -Z unstable-options build --locked",
        ] {
            let (_d, p) = proj(&wf(ok));
            assert!(passes(&locked_flag(&p)), "{ok}");
        }
    }

    #[test]
    fn heredoc_body_is_not_a_command() {
        let script = "cat <<'HELP'\ncargo llvm-cov\ncargo mutants\nHELP\ncargo nextest run\n";
        assert!(!runs_cargo(script, "llvm-cov"));
        assert!(!runs_cargo(script, "mutants"));
        assert!(runs_cargo(script, "nextest"));
        let dash = "cat <<-EOF > f\n\tcargo mutants\n\tEOF\ncargo mutants\n";
        assert!(runs_cargo(dash, "mutants"));
        assert!(!runs_cargo("cat <<EOF\ncargo mutants\nEOF\n", "mutants"));
    }

    #[test]
    fn commands_after_control_keywords_run() {
        assert!(runs_cargo(
            "if true; then cargo llvm-cov nextest; fi",
            "llvm-cov"
        ));
        assert!(runs_cargo("for x in a; do cargo mutants; done", "mutants"));
        assert!(runs_cargo(
            "if cargo mutants --list; then echo ok; fi",
            "mutants"
        ));
        assert!(!runs_cargo(
            "if true; then echo cargo mutants; fi",
            "mutants"
        ));
    }

    #[test]
    fn locked_flag_accepts_frozen() {
        let (_d, p) = proj("on: push\njobs:\n  a:\n    steps:\n      - run: cargo test --frozen\n");
        assert!(passes(&locked_flag(&p)));
    }

    #[test]
    fn persist_credentials_accepts_quoted_false() {
        let wf = |v: &str| {
            format!(
                "on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@{SHA}\n        with:\n          persist-credentials: {v}\n"
            )
        };
        for ok in ["false", "\"false\"", "'False'"] {
            let (_d, p) = proj(&wf(ok));
            assert!(passes(&persist_credentials(&p)), "{ok}");
        }
        for bad in ["true", "\"true\"", "\"no\""] {
            let (_d, p) = proj(&wf(bad));
            assert!(!passes(&persist_credentials(&p)), "{bad}");
        }
    }
}

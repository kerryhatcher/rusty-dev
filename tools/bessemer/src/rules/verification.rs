//! Rules for a Lean proof project (a verified core). The rules apply only when the
//! project contains a Lean project, so a project that does not verify is not scored.

use std::path::{Path, PathBuf};

use super::slash;
use crate::project::Project;
use crate::rule::{FnRule, Outcome, Tier};

const GUIDE: &str = "formal-verification.md";

/// Directory names that are never searched for a Lean project.
const SKIP_DIRS: [&str; 4] = [".lake", "target", "node_modules", ".git"];

/// Files that hold handwritten models of external items. An `axiom` is allowed here.
const EXTERNAL_FILES: [&str; 2] = ["FunsExternal.lean", "TypesExternal.lean"];

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    let rule = |id, tier, check| FnRule::new(id, tier, GUIDE, check).when(verifies);
    vec![
        rule("verification/toolchain-pinned", Tier::L2, toolchain_pinned),
        rule(
            "verification/dependency-pinned",
            Tier::L2,
            dependency_pinned,
        ),
        rule(
            "verification/manifest-committed",
            Tier::L2,
            manifest_committed,
        ),
        rule("verification/no-sorry", Tier::L2, no_sorry),
        rule("verification/overflow-profile", Tier::L2, overflow_profile),
        rule("verification/ci-proof-job", Tier::L2, ci_proof_job),
        rule("verification/axioms-declared", Tier::L3, axioms_declared),
        rule("verification/ci-drift-job", Tier::L3, ci_drift_job),
        rule("verification/trust-statement", Tier::L3, trust_statement),
    ]
}

/// True when the project contains a Lean project.
fn verifies(p: &Project) -> bool {
    !lean_dirs(&p.root).is_empty()
}

/// A directory is a Lean project when it has `lean-toolchain` and a lakefile.
fn is_lean_dir(dir: &Path) -> bool {
    dir.join("lean-toolchain").is_file()
        && (dir.join("lakefile.lean").is_file() || dir.join("lakefile.toml").is_file())
}

/// Lean project directories: the root, then each direct sub-directory. Paths are relative.
fn lean_dirs(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if is_lean_dir(root) {
        found.push(PathBuf::new());
    }
    let mut subs: Vec<PathBuf> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| !SKIP_DIRS.contains(&n))
        })
        .filter(|path| is_lean_dir(path))
        .filter_map(|path| path.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    subs.sort();
    found.extend(subs);
    found
}

fn rel(dir: &Path, file: &str) -> PathBuf {
    dir.join(file)
}

fn read(p: &Project, path: &Path) -> Option<String> {
    p.read(&slash(path))
}

/// Run `check` for each Lean directory. It returns the failures of one directory.
fn each_dir(
    p: &Project,
    fix: &str,
    check: impl Fn(&Path) -> Result<(), (String, PathBuf, Option<u32>)>,
) -> Outcome {
    let dirs = lean_dirs(&p.root);
    if dirs.is_empty() {
        return Outcome::Skipped("no Lean project".to_string());
    }
    let mut problems = Vec::new();
    for dir in &dirs {
        if let Err(problem) = check(dir) {
            problems.push(problem);
        }
    }
    let Some((first_message, first_path, first_line)) = problems.first().cloned() else {
        return Outcome::Pass;
    };
    let message = if problems.len() == 1 {
        first_message
    } else {
        problems
            .iter()
            .map(|(m, _, _)| m.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    };
    Outcome::fail_at(message, fix, first_path, first_line)
}

fn is_hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `leanprover/lean4:vX.Y.Z` or `leanprover/lean4:vX.Y.Z-rcN`.
fn is_exact_toolchain(s: &str) -> bool {
    let Some(v) = s.strip_prefix("leanprover/lean4:v") else {
        return false;
    };
    let (core, rc) = match v.split_once("-rc") {
        Some((c, r)) => (c, Some(r)),
        None => (v, None),
    };
    if rc.is_some_and(|r| r.is_empty() || !r.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
}

fn toolchain_pinned(p: &Project) -> Outcome {
    each_dir(
        p,
        "Copy `lean-toolchain` from `backends/lean` of the pinned Aeneas commit.",
        |dir| {
            let file = rel(dir, "lean-toolchain");
            let text = read(p, &file).unwrap_or_default();
            let value = text.trim();
            if value.lines().count() == 1 && is_exact_toolchain(value) {
                Ok(())
            } else {
                Err((
                    format!(
                        "{}: lean-toolchain is \"{value}\"; use an exact version such as leanprover/lean4:v4.36.0",
                        slash(&file)
                    ),
                    file,
                    Some(1),
                ))
            }
        },
    )
}

/// The text after `@` in a `require … from git "url" @ "rev"` command.
fn requires(text: &str) -> Vec<(String, Option<String>, bool, u32)> {
    // (package, rev, from_git, line)
    let code: Vec<(u32, &str)> = text
        .lines()
        .enumerate()
        .map(|(i, l)| {
            (
                u32::try_from(i + 1).unwrap_or(u32::MAX),
                l.split("--").next().unwrap_or(""),
            )
        })
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < code.len() {
        let (line, text_line) = code[i];
        if text_line.trim_start().starts_with("require ") {
            let mut segment = String::from(text_line);
            let mut j = i + 1;
            while j < code.len() {
                let t = code[j].1;
                let starts_new = !t.starts_with(char::is_whitespace) && !t.trim().is_empty();
                if starts_new || t.trim().is_empty() {
                    break;
                }
                segment.push(' ');
                segment.push_str(t);
                j += 1;
            }
            let after = segment
                .trim_start()
                .trim_start_matches("require")
                .trim_start();
            let package = after
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(['«', '»'])
                .to_string();
            let from_git = segment.contains(" from git");
            let rev = segment.split_once('@').and_then(|(_, r)| {
                let r = r.trim_start().strip_prefix('"')?;
                r.split_once('"').map(|(v, _)| v.to_string())
            });
            out.push((package, rev, from_git, line));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn dependency_pinned(p: &Project) -> Outcome {
    each_dir(
        p,
        "Write the 40-character commit hash of the Aeneas release tag as the rev, then run `lake update`.",
        |dir| {
            for name in ["lakefile.lean", "lakefile.toml"] {
                let file = rel(dir, name);
                let Some(text) = read(p, &file) else {
                    continue;
                };
                if name == "lakefile.lean" {
                    for (package, rev, from_git, line) in requires(&text) {
                        if !from_git {
                            continue;
                        }
                        match rev {
                            Some(r) if is_hex40(&r) => {}
                            Some(r) => {
                                return Err((
                                    format!(
                                        "{}: {package} is pinned to \"{r}\", not to a commit",
                                        slash(&file)
                                    ),
                                    file,
                                    Some(line),
                                ));
                            }
                            None => {
                                return Err((
                                    format!(
                                        "{}: {package} has no rev, so it is not pinned to a commit",
                                        slash(&file)
                                    ),
                                    file,
                                    Some(line),
                                ));
                            }
                        }
                    }
                } else if let Some(problem) = toml_requires(&text) {
                    return Err((format!("{}: {problem}", slash(&file)), file, None));
                }
            }
            Ok(())
        },
    )
}

/// Check the `[[require]]` tables of a `lakefile.toml`. Returns the first problem.
fn toml_requires(text: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    let reqs = table.get("require")?.as_array()?;
    for r in reqs {
        let r = r.as_table()?;
        if r.get("git").is_none() {
            continue;
        }
        let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("?");
        match r.get("rev").and_then(|v| v.as_str()) {
            Some(rev) if is_hex40(rev) => {}
            Some(rev) => return Some(format!("{name} is pinned to \"{rev}\", not to a commit")),
            None => {
                return Some(format!(
                    "{name} has no rev, so it is not pinned to a commit"
                ));
            }
        }
    }
    None
}

fn manifest_committed(p: &Project) -> Outcome {
    each_dir(
        p,
        "Run `lake update` and commit `lake-manifest.json`.",
        |dir| {
            let file = rel(dir, "lake-manifest.json");
            if !p.exists(&slash(&file)) {
                return Err((format!("{} is missing", slash(&file)), file, None));
            }
            if let Some(line) = ignored_line(p, &file) {
                return Err((
                    format!("{} is ignored by .gitignore", slash(&file)),
                    PathBuf::from(".gitignore"),
                    Some(line),
                ));
            }
            Ok(())
        },
    )
}

/// Line of a `.gitignore` entry that ignores `file`, found by a simple name match.
fn ignored_line(p: &Project, file: &Path) -> Option<u32> {
    let text = p.read(".gitignore")?;
    let full = slash(file);
    text.lines().enumerate().find_map(|(i, l)| {
        let l = l.trim().trim_start_matches('/');
        if l.is_empty() || l.starts_with('#') || l.starts_with('!') {
            return None;
        }
        (l == "lake-manifest.json" || l == full).then(|| u32::try_from(i + 1).unwrap_or(u32::MAX))
    })
}

/// Identifier tokens of Lean code, with the 1-based line of each. Comments, string literals,
/// raw strings, and character literals are skipped. This is a heuristic scan: the real control
/// is `lake build --wfail`.
fn lean_code_tokens(text: &str) -> Vec<(u32, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut line = 1u32;
    let mut i = 0;
    let is_ident = |c: char| c.is_alphanumeric() || matches!(c, '_' | '\'' | '.' | '!' | '?');
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            '-' if chars.get(i + 1) == Some(&'-') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'-') => {
                let mut depth = 1;
                i += 2;
                while i < chars.len() && depth > 0 {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    if chars[i] == '/' && chars.get(i + 1) == Some(&'-') {
                        depth += 1;
                        i += 2;
                    } else if chars[i] == '-' && chars.get(i + 1) == Some(&'/') {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            '"' => {
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    if chars[i] == '\\' {
                        i += 1;
                        if chars.get(i) == Some(&'\n') {
                            line += 1;
                        }
                    }
                    i += 1;
                }
                i += 1;
            }
            '\'' => {
                // Character literal: 'x' or '\x'. Otherwise a lone quote.
                if chars.get(i + 1) == Some(&'\\') {
                    i += 2;
                    while i < chars.len() && chars[i] != '\'' && chars[i] != '\n' {
                        i += 1;
                    }
                    i += 1;
                } else if chars.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            c if c == 'r'
                && matches!(chars.get(i + 1), Some('"' | '#'))
                && raw_string_end(&chars, i + 1).is_some() =>
            {
                let end = raw_string_end(&chars, i + 1).unwrap_or(chars.len());
                line += u32::try_from(chars[i..end].iter().filter(|&&x| x == '\n').count())
                    .unwrap_or(0);
                i = end;
            }
            c if is_ident(c) && !matches!(c, '.' | '\'' | '!' | '?') => {
                let start = i;
                while i < chars.len() && is_ident(chars[i]) {
                    i += 1;
                }
                tokens.push((line, chars[start..i].iter().collect()));
            }
            _ => i += 1,
        }
    }
    tokens
}

/// End index (after the closing quote and hashes) of a raw string that starts at `start`
/// (the first `#` or `"` after the `r`). `None` when it is not a raw string.
fn raw_string_end(chars: &[char], start: usize) -> Option<usize> {
    let mut i = start;
    let mut hashes = 0;
    while chars.get(i) == Some(&'#') {
        hashes += 1;
        i += 1;
    }
    if chars.get(i) != Some(&'"') {
        return None;
    }
    i += 1;
    while i < chars.len() {
        if chars[i] == '"' && (0..hashes).all(|k| chars.get(i + 1 + k) == Some(&'#')) {
            return Some(i + 1 + hashes);
        }
        i += 1;
    }
    Some(chars.len())
}

/// Every `.lean` file under `dir`, outside `.lake`, as paths relative to the project root.
fn lean_files(p: &Project, dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(p.root.join(&d)) else {
            continue;
        };
        for e in rd.filter_map(Result::ok) {
            let name = e.file_name().to_string_lossy().into_owned();
            let path = d.join(&name);
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) {
                    stack.push(path);
                }
            } else if t.is_file()
                && Path::new(&name)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("lean"))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn is_external(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| EXTERNAL_FILES.contains(&n))
}

/// First token in the Lean files of `dir` that satisfies `pick`.
fn find_token(
    p: &Project,
    dir: &Path,
    skip_external: bool,
    pick: impl Fn(&str) -> bool,
) -> Option<(PathBuf, u32, String)> {
    for file in lean_files(p, dir) {
        if skip_external && is_external(&file) {
            continue;
        }
        let Some(text) = read(p, &file) else { continue };
        if let Some((line, tok)) = lean_code_tokens(&text).into_iter().find(|(_, t)| pick(t)) {
            return Some((file, line, tok));
        }
    }
    None
}

fn no_sorry(p: &Project) -> Outcome {
    each_dir(
        p,
        "Finish the proof. `lake build --wfail` fails on the same line. This rule is a text scan, not the proof check.",
        |dir| match find_token(p, dir, false, |t| t == "sorry" || t == "admit") {
            None => Ok(()),
            Some((file, line, tok)) => Err((
                format!("{}:{line}: {tok} in a proof", slash(&file)),
                file,
                Some(line),
            )),
        },
    )
}

fn axioms_declared(p: &Project) -> Outcome {
    each_dir(
        p,
        "Move the item to `FunsExternal.lean`, prove it, or explain it in `VERIFICATION.md`. Do not add an axiom to make a proof pass.",
        |dir| {
            if let Some((file, line, _)) = find_token(p, dir, true, |t| t == "axiom") {
                return Err((
                    format!(
                        "{}:{line}: axiom outside the declared external files",
                        slash(&file)
                    ),
                    file,
                    Some(line),
                ));
            }
            if let Some((file, line, _)) = find_token(p, dir, false, |t| t == "native_decide") {
                return Err((
                    format!(
                        "{}:{line}: native_decide adds Lean.ofReduceBool to the trusted base",
                        slash(&file)
                    ),
                    file,
                    Some(line),
                ));
            }
            Ok(())
        },
    )
}

fn overflow_profile(p: &Project) -> Outcome {
    let release_checked = [p.manifest.as_ref()].into_iter().flatten().any(|m| {
        super::get(m, &["profile", "release", "overflow-checks"]).and_then(toml::Value::as_bool)
            == Some(true)
    });
    let text = p.workflow_text();
    let extracts_release = text
        .lines()
        .any(|l| l.contains("charon cargo") && l.contains("--release"));
    if release_checked || extracts_release {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            "A proof of checked arithmetic does not cover release builds that wrap",
            "Set `overflow-checks = true` in `[profile.release]` of the workspace root, or extract with `charon cargo … -- --release`.",
            "Cargo.toml",
            None,
        )
    }
}

fn ci_proof_job(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped("no workflow files".to_string());
    }
    let text = p.workflow_text();
    let ok = text
        .lines()
        .any(|l| l.contains("lake build") && l.contains("--wfail"))
        || (text.contains("leanprover/lean-action")
            && text
                .lines()
                .any(|l| l.contains("build-args") && l.contains("--wfail")));
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(
            "No workflow runs the Lean build with --wfail",
            "Add the proof job from the guide. It runs `lake build --wfail`.",
        )
    }
}

fn ci_drift_job(p: &Project) -> Outcome {
    if p.workflows.is_empty() {
        return Outcome::Skipped("no workflow files".to_string());
    }
    let text = p.workflow_text();
    let ok = text.contains("charon cargo")
        && text.contains("aeneas")
        && (text.contains("git diff --exit-code") || text.contains("diff -r"));
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail(
            "No workflow compares a fresh extraction with the committed Lean files",
            "Add the drift job from the guide.",
        )
    }
}

fn trust_statement(p: &Project) -> Outcome {
    let mut candidates = vec![PathBuf::from("VERIFICATION.md")];
    candidates.extend(
        lean_dirs(&p.root)
            .into_iter()
            .map(|d| d.join("VERIFICATION.md")),
    );
    let ok = candidates.iter().any(|c| {
        read(p, c).is_some_and(|t| {
            ["Charon", "Aeneas", "Lean", "axiom"]
                .iter()
                .all(|w| t.contains(w))
        })
    });
    if ok {
        Outcome::Pass
    } else {
        Outcome::fail_at(
            "VERIFICATION.md is missing or does not name the trusted base",
            "Write VERIFICATION.md from the template in the guide. Name Charon, Aeneas, Lean, and every axiom.",
            "VERIFICATION.md",
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{failure, passes, project};

    mod properties {
        use super::super::lean_code_tokens;
        use proptest::prelude::*;

        proptest! {
            /// The scanner reads untrusted files. It must not panic, and it must give lines
            /// that exist in the text.
            #[test]
            fn lean_scanner_handles_any_text(text in "\\PC{0,400}") {
                let lines = u32::try_from(text.matches('\n').count()).unwrap() + 1;
                for (line, token) in lean_code_tokens(&text) {
                    prop_assert!((1..=lines).contains(&line));
                    prop_assert!(!token.is_empty());
                }
            }

            #[test]
            fn text_inside_a_comment_or_string_is_never_a_token(word in "[a-z]{1,12}") {
                let in_line_comment = format!("-- {word}\n");
                let in_block_comment = format!("/- {word} -/\n");
                let in_string = format!("\"{word}\"\n");
                for src in [in_line_comment, in_block_comment, in_string] {
                    prop_assert!(lean_code_tokens(&src).is_empty(), "{src:?}");
                }
            }
        }
    }

    const GOOD_LAKE: &str = "import Lake\nopen Lake DSL\n\nrequire aeneas from git\n  \"https://github.com/AeneasVerif/aeneas\" @ \"0a8562fa5bf989a4ecfd7d89af51f6b70509142b\" / \"backends/lean\"\n\npackage «gate»\n";

    fn lean_files<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut v = vec![
            ("proofs/lean-toolchain", "leanprover/lean4:v4.36.0\n"),
            ("proofs/lakefile.lean", GOOD_LAKE),
            ("proofs/lake-manifest.json", "{}"),
        ];
        v.extend_from_slice(extra);
        v
    }

    fn run(id: &str, files: &[(&str, &str)]) -> Outcome {
        let (_d, p) = project(files);
        let rule = rules()
            .into_iter()
            .find(|r| crate::rule::Rule::id(r) == id)
            .unwrap();
        crate::rule::Rule::check(&rule, &p)
    }

    #[test]
    fn rules_apply_only_with_a_lean_project() {
        let (_d, none) = project(&[]);
        let (_d2, some) = project(&lean_files(&[]));
        assert!(!verifies(&none));
        assert!(verifies(&some));
    }

    #[test]
    fn engine_omits_the_rules_without_a_lean_project_and_scores_them_with_one() {
        let rules = crate::rules::all();
        let config = crate::config::Config::default();
        let (_d, none) = project(&[]);
        let report = crate::engine::evaluate(&none, &rules, &config);
        assert!(
            report
                .findings
                .iter()
                .all(|f| !f.id.starts_with("verification/"))
        );
        let (_d2, some) = project(&lean_files(&[]));
        let report = crate::engine::evaluate(&some, &rules, &config);
        let n = report
            .findings
            .iter()
            .filter(|f| f.id.starts_with("verification/"))
            .count();
        assert_eq!(n, 9);
    }

    #[test]
    fn lean_toolchain_alone_is_not_a_lean_project() {
        let (_d, p) = project(&[("proofs/lean-toolchain", "leanprover/lean4:v4.36.0")]);
        assert!(!verifies(&p));
    }

    #[test]
    fn lean_dir_in_root_and_skipped_dirs() {
        let (_d, p) = project(&[
            ("lean-toolchain", "x"),
            ("lakefile.toml", ""),
            ("target/lean-toolchain", "x"),
            ("target/lakefile.lean", ""),
        ]);
        assert_eq!(lean_dirs(&p.root), vec![PathBuf::new()]);
    }

    #[test]
    fn toolchain_accepts_exact_versions_only() {
        for good in ["leanprover/lean4:v4.36.0", "leanprover/lean4:v4.37.0-rc2"] {
            assert!(is_exact_toolchain(good), "{good}");
        }
        for bad in [
            "leanprover/lean4:stable",
            "leanprover/lean4:nightly",
            "leanprover/lean4:v4.36",
            "leanprover/lean4:v4.36.0-rc",
            "lean4:v4.36.0",
            "",
        ] {
            assert!(!is_exact_toolchain(bad), "{bad}");
        }
        assert!(passes(&run(
            "verification/toolchain-pinned",
            &lean_files(&[])
        )));
        let (m, _) = failure(&run(
            "verification/toolchain-pinned",
            &[
                ("proofs/lean-toolchain", "leanprover/lean4:stable"),
                ("proofs/lakefile.lean", GOOD_LAKE),
            ],
        ));
        assert!(m.contains("stable"), "{m}");
    }

    #[test]
    fn dependency_must_be_a_full_commit() {
        assert!(passes(&run(
            "verification/dependency-pinned",
            &lean_files(&[])
        )));
        for (rev, text) in [
            (
                "main",
                GOOD_LAKE.replace("0a8562fa5bf989a4ecfd7d89af51f6b70509142b", "main"),
            ),
            (
                "tag",
                GOOD_LAKE.replace(
                    "0a8562fa5bf989a4ecfd7d89af51f6b70509142b",
                    "nightly-2026.12.10-0a8562f",
                ),
            ),
            (
                "short",
                GOOD_LAKE.replace("0a8562fa5bf989a4ecfd7d89af51f6b70509142b", "0a8562f"),
            ),
        ] {
            let (m, _) = failure(&run(
                "verification/dependency-pinned",
                &[
                    ("proofs/lean-toolchain", "leanprover/lean4:v4.36.0"),
                    ("proofs/lakefile.lean", &text),
                ],
            ));
            assert!(m.contains("not to a commit"), "{rev}: {m}");
        }
    }

    #[test]
    fn dependency_without_a_rev_fails() {
        let text = "require aeneas from git\n  \"https://example.org/aeneas\"\n";
        let (m, _) = failure(&run(
            "verification/dependency-pinned",
            &[
                ("proofs/lean-toolchain", "leanprover/lean4:v4.36.0"),
                ("proofs/lakefile.lean", text),
            ],
        ));
        assert!(m.contains("no rev"), "{m}");
    }

    #[test]
    fn dependency_in_lakefile_toml() {
        let good = "[[require]]\nname = \"aeneas\"\ngit = \"https://example.org/a\"\nrev = \"0a8562fa5bf989a4ecfd7d89af51f6b70509142b\"\n";
        let bad = good.replace("0a8562fa5bf989a4ecfd7d89af51f6b70509142b", "main");
        let base = [("proofs/lean-toolchain", "leanprover/lean4:v4.36.0")];
        let mut g = base.to_vec();
        g.push(("proofs/lakefile.toml", good));
        let mut b = base.to_vec();
        b.push(("proofs/lakefile.toml", &bad));
        assert!(passes(&run("verification/dependency-pinned", &g)));
        assert!(!passes(&run("verification/dependency-pinned", &b)));
    }

    #[test]
    fn manifest_must_exist_and_not_be_ignored() {
        assert!(passes(&run(
            "verification/manifest-committed",
            &lean_files(&[])
        )));
        let no_manifest = [
            ("proofs/lean-toolchain", "leanprover/lean4:v4.36.0"),
            ("proofs/lakefile.lean", GOOD_LAKE),
        ];
        let (m, _) = failure(&run("verification/manifest-committed", &no_manifest));
        assert!(m.contains("missing"), "{m}");
        let (m, _) = failure(&run(
            "verification/manifest-committed",
            &lean_files(&[(".gitignore", "target\nlake-manifest.json\n")]),
        ));
        assert!(m.contains("ignored"), "{m}");
    }

    fn tokens(text: &str) -> Vec<String> {
        lean_code_tokens(text).into_iter().map(|(_, t)| t).collect()
    }

    #[test]
    fn scanner_skips_comments_strings_and_chars() {
        let text = "-- sorry\n/- sorry /- nested sorry -/ still sorry -/\n/-- doc sorry -/\ntheorem a : \"sorry\" = r#\"sorry \" sorry\"# := by\n  have c := '\"'\n  done\n";
        let t = tokens(text);
        assert!(!t.contains(&"sorry".to_string()), "{t:?}");
        assert!(t.contains(&"theorem".to_string()));
        assert!(t.contains(&"done".to_string()));
    }

    #[test]
    fn scanner_matches_whole_words_only() {
        let t = tokens("#print axioms foo\n#check sorryAx\nexact my_sorry\nFoo.sorry\nby sorry\n");
        assert!(t.contains(&"sorry".to_string()), "{t:?}");
        assert_eq!(t.iter().filter(|x| *x == "sorry").count(), 1, "{t:?}");
        assert!(!t.contains(&"axiom".to_string()));
    }

    #[test]
    fn scanner_reports_lines() {
        let found: Vec<_> = lean_code_tokens("a\n/- x\ny -/\nsorry\n")
            .into_iter()
            .filter(|(_, t)| t == "sorry")
            .collect();
        assert_eq!(found, vec![(4, "sorry".to_string())]);
    }

    #[test]
    fn no_sorry_finds_a_real_sorry() {
        let ok = lean_files(&[(
            "proofs/Gate/Proofs.lean",
            "-- sorry\ntheorem a : True := trivial\n",
        )]);
        assert!(passes(&run("verification/no-sorry", &ok)));
        let bad = lean_files(&[(
            "proofs/Gate/Proofs.lean",
            "theorem a : True := by\n  sorry\n",
        )]);
        let (m, _) = failure(&run("verification/no-sorry", &bad));
        assert!(m.contains("Proofs.lean:2"), "{m}");
    }

    #[test]
    fn no_sorry_ignores_lake_dir() {
        let files = lean_files(&[(
            "proofs/.lake/packages/x/A.lean",
            "theorem a : True := by sorry\n",
        )]);
        assert!(passes(&run("verification/no-sorry", &files)));
    }

    #[test]
    fn axioms_allowed_only_in_external_files() {
        let ok = lean_files(&[("proofs/Gate/Code/FunsExternal.lean", "axiom foo : Nat\n")]);
        assert!(passes(&run("verification/axioms-declared", &ok)));
        let bad = lean_files(&[("proofs/Gate/Proofs.lean", "private axiom foo : Nat\n")]);
        let (m, _) = failure(&run("verification/axioms-declared", &bad));
        assert!(m.contains("outside the declared external files"), "{m}");
        let nd = lean_files(&[(
            "proofs/Gate/Proofs.lean",
            "example : 1 = 1 := by native_decide\n",
        )]);
        let (m, _) = failure(&run("verification/axioms-declared", &nd));
        assert!(m.contains("native_decide"), "{m}");
    }

    #[test]
    fn overflow_profile_from_manifest_or_release_extraction() {
        let bad = run("verification/overflow-profile", &lean_files(&[]));
        assert!(!passes(&bad));
        let with_profile = [(
            "Cargo.toml",
            "[package]\nname=\"x\"\nversion=\"0.1.0\"\n[profile.release]\noverflow-checks = true\n",
        )];
        let mut f = lean_files(&[]);
        f.extend_from_slice(&with_profile);
        assert!(passes(&run("verification/overflow-profile", &f)));
        let mut f = lean_files(&[]);
        f.push((".github/workflows/p.yml", "on: push\njobs:\n  d:\n    runs-on: x\n    steps:\n      - run: charon cargo --preset=aeneas -- --release\n"));
        assert!(passes(&run("verification/overflow-profile", &f)));
    }

    #[test]
    fn ci_rules_look_for_the_commands() {
        let workflow = "on: push\njobs:\n  p:\n    runs-on: x\n    steps:\n      - run: lake build --wfail\n      - run: charon cargo --preset=aeneas\n      - run: aeneas -backend lean x.llbc\n      - run: diff -r a b\n";
        let mut f = lean_files(&[]);
        f.push((".github/workflows/v.yml", workflow));
        assert!(passes(&run("verification/ci-proof-job", &f)));
        assert!(passes(&run("verification/ci-drift-job", &f)));
        let mut none = lean_files(&[]);
        none.push((
            ".github/workflows/v.yml",
            "on: push\njobs:\n  p:\n    runs-on: x\n    steps:\n      - run: lake build\n",
        ));
        assert!(!passes(&run("verification/ci-proof-job", &none)));
        assert!(!passes(&run("verification/ci-drift-job", &none)));
        assert!(matches!(
            run("verification/ci-proof-job", &lean_files(&[])),
            Outcome::Skipped(_)
        ));
    }

    #[test]
    fn trust_statement_must_name_the_trusted_base() {
        let doc = "Charon and Aeneas extract. Lean checks. One axiom is declared.";
        let mut f = lean_files(&[]);
        f.push(("VERIFICATION.md", doc));
        assert!(passes(&run("verification/trust-statement", &f)));
        let mut weak = lean_files(&[]);
        weak.push(("VERIFICATION.md", "Proofs exist."));
        assert!(!passes(&run("verification/trust-statement", &weak)));
        assert!(!passes(&run(
            "verification/trust-statement",
            &lean_files(&[])
        )));
    }
}

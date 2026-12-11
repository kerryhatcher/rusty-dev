//! Rules for each project type (CLI/TUI, GUI, WASM UI, web API, embedded).

use std::path::{Path, PathBuf};

use toml::Value;

use super::{any_file, check, get, repo_any_file};
use crate::project::Project;
use crate::rule::{FnRule, Outcome, ProjectType, Tier};

/// Rules of this area.
#[must_use]
pub fn rules() -> Vec<FnRule> {
    const CLI: &[ProjectType] = &[ProjectType::CliTui];
    const GUI: &[ProjectType] = &[ProjectType::Gui];
    const WASM: &[ProjectType] = &[ProjectType::WasmUi];
    const API: &[ProjectType] = &[ProjectType::WebApi];
    const EMB: &[ProjectType] = &[ProjectType::Embedded];
    vec![
        FnRule::new("cli/clap-derive", Tier::L1, "cli-tui.md", clap_derive).only(CLI),
        FnRule::new("cli/dist", Tier::L3, "cli-tui.md", dist).only(CLI),
        FnRule::new("gui/code-signing", Tier::L3, "desktop-gui.md", code_signing).only(GUI),
        FnRule::new("wasm/csp", Tier::L2, "web-ui-wasm.md", csp).only(WASM),
        FnRule::new(
            "wasm/release-profile",
            Tier::L2,
            "web-ui-wasm.md",
            wasm_release_profile,
        )
        .only(WASM),
        FnRule::new(
            "web-api/error-rfc9457",
            Tier::L2,
            "web-api.md",
            error_rfc9457,
        )
        .only(API),
        FnRule::new("web-api/sqlx-offline", Tier::L2, "web-api.md", sqlx_offline).only(API),
        FnRule::new("web-api/dockerfile", Tier::L2, "web-api.md", dockerfile).only(API),
        FnRule::new("embedded/no-std", Tier::L1, "embedded.md", no_std).only(EMB),
        FnRule::new("embedded/probe-rs", Tier::L2, "embedded.md", probe_rs).only(EMB),
    ]
}

/// Every entry for the crate `name` that a package uses. See [`crate::project::dependency_values`].
fn dependency_values<'a>(p: &'a Project, name: &str) -> Vec<&'a Value> {
    crate::project::dependency_values(p, name)
}

/// True when any text file under the project (not `target`, `.git`, `node_modules`) contains `needle`.
/// Symlinks are not followed. Only regular files are read.
fn project_contains(p: &Project, needle: &str) -> bool {
    fn walk(dir: &Path, needle: &str, depth: u32) -> bool {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return false;
        };
        for e in rd.filter_map(Result::ok) {
            let Ok(kind) = e.file_type() else { continue };
            let path = e.path();
            if kind.is_dir() {
                let name = e.file_name().to_string_lossy().into_owned();
                if depth > 0
                    && !matches!(name.as_str(), "target" | ".git" | "node_modules" | "dist")
                    && walk(&path, needle, depth - 1)
                {
                    return true;
                }
            } else if kind.is_file()
                && crate::project::read_small_text(&path).is_some_and(|t| t.contains(needle))
            {
                return true;
            }
        }
        false
    }
    walk(&p.root, needle, 8)
}

fn clap_derive(p: &Project) -> Outcome {
    let entries = dependency_values(p, "clap");
    if entries.is_empty() {
        return Outcome::Skipped("clap is not a dependency".to_string());
    }
    let has_derive = entries.iter().any(|dep| {
        dep.get("features")
            .and_then(Value::as_array)
            .is_some_and(|f| f.iter().any(|x| x.as_str() == Some("derive")))
    });
    check(
        has_derive,
        "clap does not use the `derive` feature",
        "Use `clap = { version = \"4\", features = [\"derive\"] }` and `#[derive(Parser)]`.",
    )
}

fn dist(p: &Project) -> Outcome {
    let in_manifest = p.all_manifests().into_iter().any(|(_, m)| {
        get(m, &["workspace", "metadata", "dist"]).is_some()
            || get(m, &["package", "metadata", "dist"]).is_some()
    });
    if in_manifest {
        return Outcome::Pass;
    }
    // `dist` reads its configuration at the repository root, so a crate in a subdirectory
    // keeps `dist-workspace.toml` there.
    repo_any_file(
        p,
        &["dist-workspace.toml", "dist.toml"],
        "cargo-dist is not set up",
        "Run `dist init` to create the release configuration.",
    )
}

fn code_signing(p: &Project) -> Outcome {
    let t = p.workflow_text().to_lowercase();
    check(
        [
            "codesign",
            "signtool",
            "notarytool",
            "apple_certificate",
            "trusted-signing",
        ]
        .iter()
        .any(|k| t.contains(k)),
        "No workflow signs the application",
        "Sign macOS builds with `codesign` and notarize them. Sign Windows builds with `signtool`.",
    )
}

fn csp(p: &Project) -> Outcome {
    check(
        project_contains(p, "Content-Security-Policy"),
        "No Content-Security-Policy is set",
        "Send a Content-Security-Policy header that allows `'wasm-unsafe-eval'` only for WASM.",
    )
}

fn wasm_release_profile(p: &Project) -> Outcome {
    let level = p
        .manifest
        .as_ref()
        .and_then(|m| get(m, &["profile", "release", "opt-level"]))
        .and_then(Value::as_str);
    check(
        matches!(level, Some("s" | "z")),
        "[profile.release] opt-level is not \"s\" or \"z\"",
        "Set `opt-level = \"z\"` in [profile.release] to reduce the bundle size.",
    )
}

fn error_rfc9457(p: &Project) -> Outcome {
    check(
        project_contains(p, "problem+json") || project_contains(p, "problem_details"),
        "Errors do not use RFC 9457 Problem Details",
        "Return errors as `application/problem+json`.",
    )
}

fn sqlx_offline(p: &Project) -> Outcome {
    let root = p.manifest.as_ref();
    let users: Vec<PathBuf> = p
        .all_manifests()
        .into_iter()
        .filter(|(_, m)| {
            m.contains_key("package") && crate::project::manifest_has_dependency(m, root, "sqlx")
        })
        .map(|(path, _)| path.parent().map(Path::to_path_buf).unwrap_or_default())
        .collect();
    if users.is_empty() {
        return Outcome::Skipped("sqlx is not a dependency".to_string());
    }
    if p.root.join(".sqlx").is_dir() {
        return Outcome::Pass; // A consolidated workspace cache.
    }
    let missing: Vec<String> = users
        .iter()
        .filter(|d| !p.root.join(d).join(".sqlx").is_dir())
        .map(|d| {
            if d.as_os_str().is_empty() {
                ".".to_string()
            } else {
                d.to_string_lossy().replace('\\', "/")
            }
        })
        .collect();
    check(
        missing.is_empty(),
        &format!(".sqlx directory is missing for: {}", missing.join(", ")),
        "Run `cargo sqlx prepare` and commit the `.sqlx` directory.",
    )
}

fn dockerfile(p: &Project) -> Outcome {
    any_file(
        p,
        &["Dockerfile", "Containerfile"],
        "Dockerfile is missing",
        "Add a multi-stage Dockerfile that pins base images by digest.",
    )
}

/// A token of Rust source. Comments are dropped. String and character literals are one token.
#[derive(Debug, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Punct(char),
    Literal,
}

/// A cursor over Rust source that produces [`Tok`] values.
struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn skip_line_comment(&mut self) {
        while self.peek(0).is_some_and(|c| c != '\n') {
            self.pos += 1;
        }
    }

    /// Skip a block comment, including nested ones.
    fn skip_block_comment(&mut self) {
        let mut depth = 0;
        loop {
            match (self.peek(0), self.peek(1)) {
                (Some('/'), Some('*')) => {
                    depth += 1;
                    self.pos += 2;
                }
                (Some('*'), Some('/')) => {
                    depth -= 1;
                    self.pos += 2;
                    if depth == 0 {
                        return;
                    }
                }
                (Some(_), _) => self.pos += 1,
                (None, _) => return,
            }
        }
    }

    /// Skip a string whose body starts at `body_start`. `hashes` is the number of `#` of a raw string.
    fn skip_string(&mut self, hashes: usize, body_start: usize) {
        self.pos = body_start;
        while let Some(c) = self.peek(0) {
            if hashes == 0 && c == '\\' {
                self.pos += 2;
            } else if c == '"' && (1..=hashes).all(|k| self.peek(k) == Some('#')) {
                self.pos += 1 + hashes;
                return;
            } else {
                self.pos += 1;
            }
        }
    }

    /// A character literal (`'x'`, `'\n'`) or a lifetime (`'a`).
    fn char_or_lifetime(&mut self) -> Tok {
        if self.peek(1) == Some('\\') {
            self.pos += 2;
            while self.peek(0).is_some_and(|c| c != '\'') {
                self.pos += 1;
            }
            self.pos += 1;
            Tok::Literal
        } else if self.peek(2) == Some('\'') {
            self.pos += 3;
            Tok::Literal
        } else {
            self.pos += 1;
            Tok::Punct('\'')
        }
    }

    fn ident(&mut self) -> Tok {
        let start = self.pos;
        while self
            .peek(0)
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            self.pos += 1;
        }
        Tok::Ident(self.chars[start..self.pos].iter().collect())
    }

    /// Read the next token. Returns `None` after skipping white space or a comment.
    fn next_token(&mut self) -> Option<Tok> {
        let ch = self.peek(0)?;
        match (ch, self.peek(1)) {
            (c, _) if c.is_whitespace() => self.pos += 1,
            ('/', Some('/')) => self.skip_line_comment(),
            ('/', Some('*')) => self.skip_block_comment(),
            ('"', _) => {
                self.skip_string(0, self.pos + 1);
                return Some(Tok::Literal);
            }
            ('r', Some('"' | '#')) if raw_string_start(&self.chars, self.pos).is_some() => {
                let (hashes, body) = raw_string_start(&self.chars, self.pos)?;
                self.skip_string(hashes, body);
                return Some(Tok::Literal);
            }
            ('\'', _) => return Some(self.char_or_lifetime()),
            (c, _) if c.is_alphanumeric() || c == '_' => return Some(self.ident()),
            (c, _) => {
                self.pos += 1;
                return Some(Tok::Punct(c));
            }
        }
        None
    }
}

/// Split Rust source into tokens, skipping comments (also nested block comments).
fn rust_tokens(text: &str) -> Vec<Tok> {
    let mut lexer = Lexer {
        chars: text.chars().collect(),
        pos: 0,
    };
    let mut out = Vec::new();
    while lexer.pos < lexer.chars.len() {
        out.extend(lexer.next_token());
    }
    out
}

/// For a raw string starting at `c[i] == 'r'`, return the number of `#` and the index of the body.
fn raw_string_start(c: &[char], i: usize) -> Option<(usize, usize)> {
    let hashes = c[i + 1..].iter().take_while(|&&x| x == '#').count();
    (c.get(i + 1 + hashes) == Some(&'"')).then_some((hashes, i + 2 + hashes))
}

/// The tokens inside each inner attribute `#![...]`.
fn inner_attributes(tokens: &[Tok]) -> Vec<&[Tok]> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 2 < tokens.len() {
        if tokens[i] == Tok::Punct('#')
            && tokens[i + 1] == Tok::Punct('!')
            && tokens[i + 2] == Tok::Punct('[')
        {
            let start = i + 3;
            let mut depth = 1;
            let mut j = start;
            while j < tokens.len() && depth > 0 {
                match tokens[j] {
                    Tok::Punct('[' | '(' | '{') => depth += 1,
                    Tok::Punct(']' | ')' | '}') => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            if depth == 0 {
                out.push(&tokens[start..j - 1]);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// True when the attribute is `no_std`, or `cfg_attr(<condition>, ..., no_std, ...)`.
fn is_no_std_attribute(attr: &[Tok]) -> bool {
    let ident = |t: Option<&Tok>, name: &str| matches!(t, Some(Tok::Ident(s)) if s == name);
    if attr.len() == 1 && ident(attr.first(), "no_std") {
        return true;
    }
    if !(ident(attr.first(), "cfg_attr") && attr.get(1) == Some(&Tok::Punct('('))) {
        return false;
    }
    let mut depth = 0;
    let mut after_condition = false;
    for (k, t) in attr.iter().enumerate().skip(1) {
        match t {
            Tok::Punct('(' | '[' | '{') => depth += 1,
            Tok::Punct(')' | ']' | '}') => depth -= 1,
            Tok::Punct(',') if depth == 1 => after_condition = true,
            Tok::Ident(s)
                if depth == 1
                    && after_condition
                    && s == "no_std"
                    && matches!(attr.get(k - 1), Some(Tok::Punct(',')))
                    && matches!(attr.get(k + 1), Some(Tok::Punct(',' | ')'))) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// True when the source has `#![no_std]` or `#![cfg_attr(..., no_std)]` as an inner attribute.
fn declares_no_std(text: &str) -> bool {
    let tokens = rust_tokens(text);
    inner_attributes(&tokens)
        .into_iter()
        .any(is_no_std_attribute)
}

fn no_std(p: &Project) -> Outcome {
    let targets = crate::project::target_files(p);
    let found = targets.lib.iter().chain(&targets.bins).any(|f| {
        crate::project::read_small_text(&p.root.join(f)).is_some_and(|t| declares_no_std(&t))
    });
    check(
        found,
        "No crate uses #![no_std]",
        "Add `#![no_std]` to the firmware crate root.",
    )
}

fn probe_rs(p: &Project) -> Outcome {
    if p.exists("Embed.toml") {
        return Outcome::Pass;
    }
    let cfg = p.read(".cargo/config.toml").unwrap_or_default();
    check(
        cfg.contains("probe-rs"),
        "probe-rs is not set as the runner",
        "Set `runner = \"probe-rs run --chip <CHIP>\"` in .cargo/config.toml.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::Rule;
    use crate::testutil::{failure, passes, project};

    type Files = &'static [(&'static str, &'static str)];
    type Case = (&'static str, fn(&Project) -> Outcome, Files, Files);

    fn run(cases: &[Case]) {
        for (name, rule, ok, bad) in cases {
            let (_d, p) = project(ok);
            assert!(
                passes(&rule(&p)),
                "{name}: expected pass, got {:?}",
                rule(&p)
            );
            let (_d, p) = project(bad);
            let (msg, fix) = failure(&rule(&p));
            assert_ne!(msg, "", "{name}");
            assert_ne!(fix, "", "{name}");
        }
    }

    const PKG: &str = "[package]\nname=\"x\"\n";

    #[test]
    fn cli_rules() {
        run(&[
            (
                "clap",
                clap_derive,
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[dependencies]\nclap = { version = \"4\", features = [\"derive\"] }\n",
                )],
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[dependencies]\nclap = \"4\"\n",
                )],
            ),
            ("dist-file", dist, &[("dist-workspace.toml", "")], &[]),
            (
                "dist-meta",
                dist,
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[package.metadata.dist]\nci=\"github\"\n",
                )],
                &[],
            ),
        ]);
    }

    #[test]
    fn clap_derive_via_workspace_dependency() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers=[\"a\"]\n[workspace.dependencies]\nclap = { version = \"4\", features = [\"derive\"] }\n",
            ),
            (
                "a/Cargo.toml",
                "[package]\nname=\"a\"\n[dependencies]\nclap.workspace = true\n",
            ),
        ]);
        assert!(passes(&clap_derive(&p)));
    }

    #[test]
    fn clap_derive_skipped_without_clap() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            "[package]\nname=\"x\"\n[dependencies]\nratatui = \"0.30\"\n",
        )]);
        assert!(matches!(clap_derive(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn wasm_rules() {
        run(&[
            (
                "csp",
                csp,
                &[(
                    "index.html",
                    "<meta http-equiv=\"Content-Security-Policy\" content=\"x\">",
                )],
                &[("index.html", "<html></html>")],
            ),
            (
                "opt-z",
                wasm_release_profile,
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[profile.release]\nopt-level = \"z\"\n",
                )],
                &[("Cargo.toml", PKG)],
            ),
            (
                "opt-s",
                wasm_release_profile,
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[profile.release]\nopt-level = \"s\"\n",
                )],
                &[],
            ),
        ]);
    }

    #[test]
    fn web_api_rules() {
        run(&[
            (
                "problem",
                error_rfc9457,
                &[(
                    "src/lib.rs",
                    "const T: &str = \"application/problem+json\";",
                )],
                &[("src/lib.rs", "")],
            ),
            ("docker", dockerfile, &[("Dockerfile", "FROM scratch")], &[]),
            (
                "sqlx",
                sqlx_offline,
                &[
                    (
                        "Cargo.toml",
                        "[package]\nname=\"x\"\n[dependencies]\nsqlx = \"0.8\"\n",
                    ),
                    (".sqlx/query-a.json", "{}"),
                ],
                &[(
                    "Cargo.toml",
                    "[package]\nname=\"x\"\n[dependencies]\nsqlx = \"0.8\"\n",
                )],
            ),
        ]);
        let (_d, p) = project(&[]);
        assert!(matches!(sqlx_offline(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn embedded_rules() {
        run(&[
            (
                "no-std",
                no_std,
                &[("src/main.rs", "#![no_std]\n#![no_main]\n")],
                &[("src/main.rs", "fn main(){}")],
            ),
            ("probe-file", probe_rs, &[("Embed.toml", "")], &[]),
            (
                "probe-runner",
                probe_rs,
                &[(
                    ".cargo/config.toml",
                    "[target.thumbv7em-none-eabihf]\nrunner = \"probe-rs run --chip X\"\n",
                )],
                &[(".cargo/config.toml", "[build]\n")],
            ),
        ]);
    }

    #[test]
    fn gui_rules() {
        run(&[(
            "sign",
            code_signing,
            &[(".github/workflows/r.yml", "run: codesign --sign X app")],
            &[(".github/workflows/r.yml", "on: push")],
        )]);
    }

    #[test]
    fn each_rule_is_scoped_to_one_type() {
        for r in rules() {
            assert_eq!(r.applies_to().len(), 1, "{}", r.id());
        }
    }

    #[test]
    fn cli_rules_omitted_for_web_api_project() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            "[package]\nname=\"x\"\n[dependencies]\naxum = \"0.8\"\n",
        )]);
        let rules: Vec<Box<dyn Rule>> = rules()
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn Rule>)
            .collect();
        let report = crate::engine::evaluate(&p, &rules, &crate::config::Config::default());
        assert!(report.findings.iter().all(|f| !f.id.starts_with("cli/")));
        assert!(report.findings.iter().any(|f| f.id.starts_with("web-api/")));
    }

    #[test]
    fn no_std_accepts_cfg_attr_form() {
        let (_d, p) = project(&[("src/lib.rs", "#![cfg_attr(not(test), no_std)]\n")]);
        assert!(passes(&no_std(&p)));
    }

    #[test]
    #[cfg(unix)]
    fn walkers_do_not_follow_symlinks_or_read_fifos() {
        let (d, _p) = project(&[("src/lib.rs", "")]);
        for i in 0..8 {
            std::os::unix::fs::symlink(".", d.path().join(format!("src/l{i}"))).unwrap();
            std::os::unix::fs::symlink(".", d.path().join(format!("l{i}"))).unwrap();
        }
        assert!(
            std::process::Command::new("mkfifo")
                .arg(d.path().join("pipe"))
                .status()
                .unwrap()
                .success()
        );
        let root = d.path().to_path_buf();
        let (contains, tests) = crate::testutil::within(10, move || {
            let p = Project::load(&root, None).unwrap();
            (
                project_contains(&p, "needle-not-present"),
                crate::rules::testing::rs_has_tests(&root.join("src"), 8),
            )
        });
        assert!(!contains);
        assert!(!tests);
    }

    #[test]
    #[cfg(unix)]
    fn no_std_does_not_read_devices_through_symlinks() {
        let (d, _p) = project(&[("src/lib.rs", "")]);
        std::fs::remove_file(d.path().join("src/lib.rs")).unwrap();
        std::os::unix::fs::symlink("/dev/zero", d.path().join("src/main.rs")).unwrap();
        let root = d.path().to_path_buf();
        let failed = crate::testutil::within(10, move || {
            let p = Project::load(&root, None).unwrap();
            matches!(no_std(&p), Outcome::Fail { .. })
        });
        assert!(failed);
    }

    #[test]
    fn no_std_ignores_oversized_sources() {
        let big = format!("#![no_std]\n{}", "// pad\n".repeat(200_000));
        let (_d, p) = project(&[("src/lib.rs", &big)]);
        assert!(matches!(no_std(&p), Outcome::Fail { .. }));
    }

    #[test]
    fn clap_derive_sees_renamed_dependency() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            "[package]\nname=\"x\"\n[dependencies]\ncli = { package = \"clap\", version = \"4\", features = [\"derive\"] }\n",
        )]);
        assert!(passes(&clap_derive(&p)));
    }

    #[test]
    fn unused_workspace_dependency_does_not_trigger_sqlx_rule() {
        let (_d, p) = project(&[(
            "Cargo.toml",
            "[package]\nname=\"x\"\n[workspace]\n[workspace.dependencies]\nsqlx = \"0.8\"\n",
        )]);
        assert!(matches!(sqlx_offline(&p), Outcome::Skipped(_)));
    }

    #[test]
    fn no_std_reads_complete_attributes() {
        let ok = [
            "#![no_std]\n",
            "#![cfg_attr(not(test), no_std)]\n",
            "#![cfg_attr(\n    not(feature = \"std\"),\n    no_std\n)]\n",
            "//! docs\n\n#![no_std]\n",
        ];
        for src in ok {
            let (_d, p) = project(&[("src/lib.rs", src)]);
            assert!(passes(&no_std(&p)), "{src}");
        }
        let bad = [
            "#![doc = \"no_std\"]\n",
            "// #![no_std]\n",
            "/* #![no_std] */\n",
            "const S: &str = \"#![no_std]\";\n",
            "#![cfg_attr(feature = \"no_std\", allow(dead_code))]\n",
        ];
        for src in bad {
            let (_d, p) = project(&[("src/lib.rs", src)]);
            assert!(!passes(&no_std(&p)), "{src}");
        }
    }

    #[test]
    fn no_std_checks_configured_crate_roots() {
        let (_d, p) = project(&[
            (
                "Cargo.toml",
                "[package]\nname=\"x\"\n[lib]\npath = \"firmware.rs\"\n",
            ),
            ("firmware.rs", "#![no_std]\n"),
        ]);
        assert!(passes(&no_std(&p)));
        let (_d, p) = project(&[("src/bin/app.rs", "#![no_std]\n#![no_main]\n")]);
        assert!(passes(&no_std(&p)));
    }

    #[test]
    fn sqlx_offline_accepts_package_local_metadata() {
        let root = "[workspace]\nmembers = [\"api\", \"web\"]\n";
        let api = "[package]\nname=\"api\"\n[dependencies]\nsqlx = \"0.8\"\n";
        let web = "[package]\nname=\"web\"\n";
        let (_d, p) = project(&[
            ("Cargo.toml", root),
            ("api/Cargo.toml", api),
            ("web/Cargo.toml", web),
            ("api/.sqlx/query-a.json", "{}"),
        ]);
        assert!(passes(&sqlx_offline(&p)));
        let (_d, p) = project(&[
            ("Cargo.toml", root),
            ("api/Cargo.toml", api),
            ("web/Cargo.toml", web),
        ]);
        assert!(failure(&sqlx_offline(&p)).0.contains("api"));
        let (_d, p) = project(&[
            ("Cargo.toml", root),
            ("api/Cargo.toml", api),
            ("web/Cargo.toml", web),
            (".sqlx/query-a.json", "{}"),
        ]);
        assert!(passes(&sqlx_offline(&p)));
    }
}

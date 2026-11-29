//! Project model: the files of a Rust project, read once.

use std::fs;
use std::path::{Path, PathBuf};

use crate::rule::ProjectType;

/// Error while loading a project.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The path does not exist or is not a directory.
    #[error("path not found or not a directory: {0}")]
    NotFound(PathBuf),
    /// The directory has no `Cargo.toml`.
    #[error("no Cargo.toml in {0}; this is not a Rust project")]
    NoManifest(PathBuf),
}

/// A workspace member crate.
#[derive(Debug, Clone)]
pub struct Member {
    /// Directory of the member, relative to the project root.
    pub dir: PathBuf,
    /// Parsed `Cargo.toml` of the member.
    pub manifest: toml::Table,
}

/// A GitHub Actions workflow file.
#[derive(Debug, Clone)]
pub struct Workflow {
    /// Path relative to the project root.
    pub path: PathBuf,
    /// Parsed YAML.
    pub doc: serde_yaml_ng::Value,
    /// Raw text.
    pub text: String,
}

/// The loaded project.
#[derive(Debug)]
pub struct Project {
    /// Project root directory.
    pub root: PathBuf,
    /// Root `Cargo.toml`.
    pub manifest: Option<toml::Table>,
    /// Workspace members.
    pub members: Vec<Member>,
    /// `rust-toolchain.toml`.
    pub toolchain: Option<toml::Table>,
    /// `.cargo/config.toml`.
    pub cargo_config: Option<toml::Table>,
    /// Workflow files that parsed.
    pub workflows: Vec<Workflow>,
    /// Detected or chosen project type.
    pub project_type: ProjectType,
    /// Files that did not parse, with the error.
    pub parse_errors: Vec<(PathBuf, String)>,
}

impl Project {
    /// Load the project at `root`.
    ///
    /// # Errors
    /// Returns `LoadError` when `root` is not a directory or has no `Cargo.toml`.
    pub fn load(root: &Path, type_override: Option<ProjectType>) -> Result<Project, LoadError> {
        if !root.is_dir() {
            return Err(LoadError::NotFound(root.to_path_buf()));
        }
        if !root.join("Cargo.toml").is_file() {
            return Err(LoadError::NoManifest(root.to_path_buf()));
        }
        let mut errors = Vec::new();
        let manifest = read_toml(root, "Cargo.toml", &mut errors);
        let members = manifest
            .as_ref()
            .map(|m| load_members(root, m, &mut errors))
            .unwrap_or_default();
        let toolchain = read_toml(root, "rust-toolchain.toml", &mut errors);
        let cargo_config = read_toml(root, ".cargo/config.toml", &mut errors);
        let workflows = load_workflows(root, &mut errors);
        let project_type =
            type_override.unwrap_or_else(|| detect_type(manifest.as_ref(), &members));
        Ok(Project {
            root: root.to_path_buf(),
            manifest,
            members,
            toolchain,
            cargo_config,
            workflows,
            project_type,
            parse_errors: errors,
        })
    }

    /// True when `rel` exists under the root.
    #[must_use]
    pub fn exists(&self, rel: &str) -> bool {
        self.root.join(rel).exists()
    }

    /// Read `rel` as text. `None` when missing or not UTF-8.
    #[must_use]
    pub fn read(&self, rel: &str) -> Option<String> {
        fs::read_to_string(self.root.join(rel)).ok()
    }

    /// The root manifest and every member manifest, with their relative paths.
    #[must_use]
    pub fn all_manifests(&self) -> Vec<(PathBuf, &toml::Table)> {
        let mut out = Vec::new();
        if let Some(m) = &self.manifest {
            out.push((PathBuf::from("Cargo.toml"), m));
        }
        for member in &self.members {
            out.push((member.dir.join("Cargo.toml"), &member.manifest));
        }
        out
    }

    /// Text of every workflow, joined. Useful for keyword checks.
    #[must_use]
    pub fn workflow_text(&self) -> String {
        self.workflows
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn read_toml(root: &Path, rel: &str, errors: &mut Vec<(PathBuf, String)>) -> Option<toml::Table> {
    let path = root.join(rel);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if path.exists() => {
            errors.push((PathBuf::from(rel), e.to_string()));
            return None;
        }
        Err(_) => return None,
    };
    match text.parse::<toml::Table>() {
        Ok(t) => Some(t),
        Err(e) => {
            errors.push((PathBuf::from(rel), e.to_string()));
            None
        }
    }
}

fn load_members(
    root: &Path,
    manifest: &toml::Table,
    errors: &mut Vec<(PathBuf, String)>,
) -> Vec<Member> {
    let Some(list) = manifest
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
    else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in list.iter().filter_map(toml::Value::as_str) {
        if let Some(prefix) = entry.strip_suffix("/*") {
            if let Ok(rd) = fs::read_dir(root.join(prefix)) {
                let mut found: Vec<PathBuf> = rd
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.join("Cargo.toml").is_file())
                    .filter_map(|p| p.strip_prefix(root).ok().map(Path::to_path_buf))
                    .collect();
                found.sort();
                dirs.extend(found);
            }
        } else {
            dirs.push(PathBuf::from(entry));
        }
    }
    let mut members = Vec::new();
    for dir in dirs {
        let rel = dir.join("Cargo.toml");
        if let Some(manifest) = read_toml(root, &rel.to_string_lossy(), errors) {
            members.push(Member { dir, manifest });
        }
    }
    members
}

fn load_workflows(root: &Path, errors: &mut Vec<(PathBuf, String)>) -> Vec<Workflow> {
    let dir = root.join(".github/workflows");
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml")))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        match fs::read_to_string(&path) {
            Ok(text) => match serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text) {
                Ok(doc) => out.push(Workflow {
                    path: rel,
                    doc,
                    text,
                }),
                Err(e) => errors.push((rel, e.to_string())),
            },
            Err(e) => errors.push((rel, e.to_string())),
        }
    }
    out
}

fn dep_names(table: &toml::Table) -> Vec<String> {
    let mut names = Vec::new();
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(t) = table.get(key).and_then(toml::Value::as_table) {
            names.extend(t.keys().cloned());
        }
    }
    if let Some(t) = table
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table)
    {
        names.extend(t.keys().cloned());
    }
    names
}

/// Detect the project type from the dependencies of the root and members.
#[must_use]
pub fn detect_type(manifest: Option<&toml::Table>, members: &[Member]) -> ProjectType {
    let mut deps: Vec<String> = manifest.map(dep_names).unwrap_or_default();
    for m in members {
        deps.extend(dep_names(&m.manifest));
    }
    let has = |names: &[&str]| deps.iter().any(|d| names.contains(&d.as_str()));
    if has(&[
        "embedded-hal",
        "esp-hal",
        "cortex-m",
        "cortex-m-rt",
        "avr-hal-generic",
        "embassy-executor",
        "rtic",
    ]) {
        ProjectType::Embedded
    } else if has(&["tauri", "iced", "eframe", "egui", "slint", "gpui"]) {
        ProjectType::Gui
    } else if has(&["leptos", "dioxus", "yew", "wasm-bindgen"]) {
        ProjectType::WasmUi
    } else if has(&["axum", "actix-web", "rocket", "poem", "warp"]) {
        ProjectType::WebApi
    } else if has(&["clap", "ratatui", "crossterm"]) {
        ProjectType::CliTui
    } else {
        ProjectType::Library
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write(dir: &TempDir, rel: &str, text: &str) {
        let p = dir.path().join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    const PKG: &str = "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

    #[test]
    fn loads_package_manifest() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.manifest.is_some());
        assert!(p.members.is_empty());
        assert_eq!(p.project_type, ProjectType::Library);
    }

    #[test]
    fn loads_virtual_workspace_members() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"a\"]\n");
        write(&d, "a/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 1);
        assert_eq!(p.all_manifests().len(), 2);
    }

    #[test]
    fn expands_star_members() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
        write(&d, "crates/a/Cargo.toml", PKG);
        write(&d, "crates/b/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 2);
    }

    #[test]
    fn invalid_toml_is_recorded_not_fatal() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", PKG);
        write(&d, "rust-toolchain.toml", "[toolchain\n");
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.toolchain.is_none());
        assert_eq!(p.parse_errors.len(), 1);
        assert!(p.parse_errors[0].0.ends_with("rust-toolchain.toml"));
    }

    #[test]
    fn invalid_workflow_yaml_is_recorded() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", PKG);
        write(&d, ".github/workflows/ci.yml", "a: [unclosed\n");
        write(&d, ".github/workflows/ok.yaml", "name: ok\n");
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert_eq!(p.parse_errors.len(), 1);
    }

    #[test]
    fn missing_dir_is_not_found() {
        let d = TempDir::new().unwrap();
        let err = Project::load(&d.path().join("nope"), None).unwrap_err();
        assert!(matches!(err, LoadError::NotFound(_)));
    }

    #[test]
    fn no_cargo_toml_is_no_manifest() {
        let d = TempDir::new().unwrap();
        let err = Project::load(d.path(), None).unwrap_err();
        assert!(matches!(err, LoadError::NoManifest(_)));
    }

    #[test]
    fn detects_types() {
        let cases = [
            ("clap", ProjectType::CliTui),
            ("ratatui", ProjectType::CliTui),
            ("tauri", ProjectType::Gui),
            ("iced", ProjectType::Gui),
            ("eframe", ProjectType::Gui),
            ("leptos", ProjectType::WasmUi),
            ("dioxus", ProjectType::WasmUi),
            ("yew", ProjectType::WasmUi),
            ("axum", ProjectType::WebApi),
            ("embedded-hal", ProjectType::Embedded),
            ("esp-hal", ProjectType::Embedded),
            ("cortex-m", ProjectType::Embedded),
            ("serde", ProjectType::Library),
        ];
        for (dep, want) in cases {
            let d = TempDir::new().unwrap();
            write(
                &d,
                "Cargo.toml",
                &format!("{PKG}[dependencies]\n{dep} = \"1\"\n"),
            );
            let p = Project::load(d.path(), None).unwrap();
            assert_eq!(p.project_type, want, "dependency {dep}");
        }
    }

    #[test]
    fn member_dependencies_count_for_detection() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"a\"]\n");
        write(
            &d,
            "a/Cargo.toml",
            &format!("{PKG}[dependencies]\naxum = \"1\"\n"),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::WebApi);
    }

    #[test]
    fn override_wins() {
        let d = TempDir::new().unwrap();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[dependencies]\nclap = \"4\"\n"),
        );
        let p = Project::load(d.path(), Some(ProjectType::Embedded)).unwrap();
        assert_eq!(p.project_type, ProjectType::Embedded);
    }

    #[test]
    fn exists_and_read_helpers() {
        let d = TempDir::new().unwrap();
        write(&d, "Cargo.toml", PKG);
        write(&d, "justfile", "ci:\n");
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.exists("justfile"));
        assert!(!p.exists("nope"));
        assert_eq!(p.read("justfile").as_deref(), Some("ci:\n"));
        assert_eq!(p.read("nope"), None);
    }
}

//! Project model: the files of a Rust project, read once.

use saphyr::LoadableYamlNode;

use std::fs;
use std::io;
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

/// Largest text file the tool reads.
pub(crate) const MAX_TEXT_BYTES: u64 = 1_000_000;

/// Read a regular file (a symlink to a regular file is allowed) as UTF-8 text, with a size limit.
///
/// # Errors
/// Returns a message for devices, FIFOs, directories, files larger than [`MAX_TEXT_BYTES`],
/// and data that is not UTF-8.
pub(crate) fn read_bounded(path: &Path) -> Result<String, String> {
    use std::io::Read as _;
    let too_big = || format!("file is larger than {MAX_TEXT_BYTES} bytes");
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a regular file".to_string());
    }
    if meta.len() > MAX_TEXT_BYTES {
        return Err(too_big());
    }
    let mut text = String::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_TEXT_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() as u64 > MAX_TEXT_BYTES {
        return Err(too_big());
    }
    Ok(text)
}

/// Like [`read_bounded`], but `None` on any problem.
pub(crate) fn read_small_text(path: &Path) -> Option<String> {
    read_bounded(path).ok()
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
    /// Path relative to the project root, including `..` for repository-level workflows.
    pub path: PathBuf,
    /// Parsed YAML.
    pub doc: saphyr::YamlOwned,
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
        let repo_root = repository_root(root);
        let workflow_error_start = errors.len();
        let workflows = load_workflows(&repo_root, &mut errors);
        let prefix = relative_repo_prefix(root, &repo_root);
        let workflows = workflows
            .into_iter()
            .map(|mut w| {
                w.path = prefix.join(w.path);
                w
            })
            .collect();
        for (path, _) in &mut errors[workflow_error_start..] {
            *path = prefix.join(&*path);
        }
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
        read_small_text(&self.root.join(rel))
    }

    /// True when a repository-level file exists in the project or repository root.
    #[must_use]
    pub fn repo_exists(&self, rel: &str) -> bool {
        self.exists(rel) || repository_root(&self.root).join(rel).exists()
    }

    /// Pick the first candidate that exists, preferring all project-local candidates over the
    /// repository root, and read it. A local candidate that exists but cannot be inspected or read yields its
    /// error; the repository copy is only used when no local candidate exists.
    #[must_use]
    pub fn repo_read_first(&self, paths: &[&str]) -> Option<(PathBuf, Result<String, String>)> {
        let repo = repository_root(&self.root);
        let prefix = relative_repo_prefix(&self.root, &repo);
        for (root, relative) in [(&self.root, PathBuf::new()), (&repo, prefix)] {
            for path in paths {
                let full = root.join(path);
                match full.symlink_metadata() {
                    Ok(_) => return Some((relative.join(path), read_bounded(&full))),
                    // Only a missing candidate means "keep searching"; anything else (such as a
                    // permission failure) must not let a repository copy mask the local one.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Some((relative.join(path), Err(e.to_string()))),
                }
            }
        }
        None
    }

    pub(crate) fn repo_root(&self) -> PathBuf {
        repository_root(&self.root)
    }

    /// Cargo's default target directory for the checked manifest.
    pub(crate) fn default_target_dir(&self) -> PathBuf {
        let root = fs::canonicalize(&self.root).unwrap_or_else(|_| self.root.clone());
        if self
            .manifest
            .as_ref()
            .is_some_and(|m| m.contains_key("workspace"))
        {
            return root.join("target");
        }
        if let Some(workspace) = self
            .manifest
            .as_ref()
            .and_then(|m| m.get("package"))
            .and_then(|p| p.get("workspace"))
            .and_then(toml::Value::as_str)
        {
            let workspace = root.join(workspace);
            return fs::canonicalize(&workspace)
                .unwrap_or(workspace)
                .join("target");
        }
        for ancestor in root.ancestors().skip(1) {
            let Some(manifest) = read_bounded(&ancestor.join("Cargo.toml"))
                .ok()
                .and_then(|s| s.parse::<toml::Table>().ok())
            else {
                continue;
            };
            let Some(workspace) = manifest.get("workspace") else {
                continue;
            };
            let relative = root.strip_prefix(ancestor).unwrap_or(&root);
            if workspace_excludes(workspace, relative) {
                continue;
            }
            if workspace_contains(ancestor, &manifest, relative) {
                return ancestor.join("target");
            }
            // Cargo selects the first non-excluding root, then validates membership.
            break;
        }
        root.join("target")
    }

    pub(crate) fn workflow_dir(&self) -> PathBuf {
        relative_repo_prefix(&self.root, &self.repo_root()).join(".github/workflows")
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

    pub(crate) fn property_workspace(&self) -> (Option<toml::Table>, Vec<Member>) {
        match &self.manifest {
            Some(m) if m.contains_key("workspace") => (Some(m.clone()), self.members.clone()),
            Some(m) => load_project_members(&self.root, m, &mut Vec::new()),
            None => (None, Vec::new()),
        }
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

fn repository_root(root: &Path) -> PathBuf {
    let absolute = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    absolute
        .ancestors()
        .find(|p| p.join(".git").exists())
        .unwrap_or(&absolute)
        .to_path_buf()
}

fn relative_repo_prefix(root: &Path, repo: &Path) -> PathBuf {
    let absolute = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    absolute.strip_prefix(repo).map_or_else(
        |_| PathBuf::new(),
        |p| p.components().map(|_| "..").collect(),
    )
}

fn read_toml(root: &Path, rel: &str, errors: &mut Vec<(PathBuf, String)>) -> Option<toml::Table> {
    let path = root.join(rel);
    if !path.exists() {
        return None;
    }
    let result =
        read_bounded(&path).and_then(|t| t.parse::<toml::Table>().map_err(|e| e.to_string()));
    match result {
        Ok(t) => Some(t),
        Err(e) => {
            errors.push((PathBuf::from(rel), e));
            None
        }
    }
}

/// One element of a parsed glob pattern.
enum GlobToken {
    Star,
    Any,
    Literal(char),
    Class {
        ranges: Vec<(char, char)>,
        negate: bool,
    },
}

impl GlobToken {
    fn matches(&self, c: char) -> bool {
        match self {
            GlobToken::Star | GlobToken::Any => true,
            GlobToken::Literal(l) => *l == c,
            GlobToken::Class { ranges, negate } => {
                ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&c)) != *negate
            }
        }
    }
}

/// Parse `*`, `?`, and `[...]` classes (ranges, and `!` negation as in the `glob` crate that Cargo uses). A `[` without a closing `]`
/// is a literal.
fn parse_glob(pattern: &str) -> Vec<GlobToken> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' => {
                if !matches!(tokens.last(), Some(GlobToken::Star)) {
                    tokens.push(GlobToken::Star);
                }
                i += 1;
            }
            '?' => {
                tokens.push(GlobToken::Any);
                i += 1;
            }
            '[' => {
                let mut j = i + 1;
                let negate = chars.get(j) == Some(&'!');
                if negate {
                    j += 1;
                }
                let body_start = j;
                if chars.get(j) == Some(&']') {
                    j += 1; // A leading `]` is a literal member.
                }
                if let Some(n) = chars[j.min(chars.len())..].iter().position(|&c| c == ']') {
                    let end = j + n;
                    let body = &chars[body_start..end];
                    let mut ranges = Vec::new();
                    let mut k = 0;
                    while k < body.len() {
                        if k + 2 < body.len() && body[k + 1] == '-' {
                            ranges.push((body[k], body[k + 2]));
                            k += 3;
                        } else {
                            ranges.push((body[k], body[k]));
                            k += 1;
                        }
                    }
                    tokens.push(GlobToken::Class { ranges, negate });
                    i = end + 1;
                } else {
                    tokens.push(GlobToken::Literal('['));
                    i += 1;
                }
            }
            c => {
                tokens.push(GlobToken::Literal(c));
                i += 1;
            }
        }
    }
    tokens
}

/// Match `name` against a glob pattern. Uses dynamic programming, so the time is
/// `pattern length * name length` even for patterns with many `*`.
fn wildcard_match(pattern: &str, name: &str) -> bool {
    let tokens = parse_glob(pattern);
    let chars: Vec<char> = name.chars().collect();
    // `row[j]` is true when the tokens so far match the first `j` characters.
    let mut row = vec![false; chars.len() + 1];
    row[0] = true;
    for token in &tokens {
        let mut next = vec![false; chars.len() + 1];
        if matches!(token, GlobToken::Star) {
            next[0] = row[0];
            for j in 1..=chars.len() {
                next[j] = row[j] || next[j - 1];
            }
        } else {
            for j in 0..chars.len() {
                next[j + 1] = row[j] && token.matches(chars[j]);
            }
        }
        row = next;
    }
    row[chars.len()]
}

/// Child directories of `base` (not following symlinks), sorted. Problems with the directory
/// or its entries go to `errors`. A directory that does not exist is not an error.
fn child_dirs(root: &Path, base: &Path, errors: &mut Vec<(PathBuf, String)>) -> Vec<PathBuf> {
    let rd = match fs::read_dir(root.join(base)) {
        Ok(rd) => rd,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                errors.push((base.to_path_buf(), format!("cannot read directory: {e}")));
            }
            return Vec::new();
        }
    };
    let mut dirs = Vec::new();
    for entry in rd {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push((
                    base.to_path_buf(),
                    format!("cannot read directory entry: {e}"),
                ));
                continue;
            }
        };
        match entry.file_type() {
            Ok(t) if t.is_dir() => dirs.push(base.join(entry.file_name())),
            Ok(_) => {}
            Err(e) => errors.push((
                base.join(entry.file_name()),
                format!("cannot read file type: {e}"),
            )),
        }
    }
    dirs.sort();
    dirs
}

/// All directories below `base` (not following symlinks), including `base`. Depth is limited.
fn descendant_dirs(
    root: &Path,
    base: &Path,
    depth: u32,
    out: &mut Vec<PathBuf>,
    errors: &mut Vec<(PathBuf, String)>,
) {
    out.push(base.to_path_buf());
    if depth == 0 {
        return;
    }
    for dir in child_dirs(root, base, errors) {
        let skip = dir.file_name().is_some_and(|n| {
            matches!(
                n.to_string_lossy().as_ref(),
                "target" | ".git" | "node_modules"
            )
        });
        if !skip {
            descendant_dirs(root, &dir, depth - 1, out, errors);
        }
    }
}

/// Expand a workspace member pattern to directories (relative to `root`).
/// `*`, `?`, and `[...]` match inside one path segment. `**` matches zero or more directory
/// levels. Symlinked directories are not followed. Directories that cannot be read go to `errors`.
fn expand_member(root: &Path, pattern: &str, errors: &mut Vec<(PathBuf, String)>) -> Vec<PathBuf> {
    let mut current = vec![PathBuf::new()];
    let mut segments: Vec<&str> = pattern
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    // `**/**` matches the same directories as `**`.
    segments.dedup_by(|a, b| *a == "**" && *b == "**");
    for seg in segments {
        let mut next = Vec::new();
        for base in &current {
            if seg == "**" {
                descendant_dirs(root, base, 64, &mut next, errors);
            } else if seg.contains(['*', '?', '[']) {
                next.extend(child_dirs(root, base, errors).into_iter().filter(|d| {
                    d.file_name()
                        .is_some_and(|n| wildcard_match(seg, &n.to_string_lossy()))
                }));
            } else {
                next.push(base.join(seg));
            }
        }
        // Several bases can lead to the same directory. Keep each one once.
        next.sort();
        next.dedup();
        current = next;
    }
    current
}

/// Collapse `.` and `..` in a relative path. `None` when the path leaves the root.
fn normalize_relative(path: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some(out)
}

/// Workspace-relative directories of the local path dependencies that `manifest` uses.
/// A `workspace = true` entry takes its path from `[workspace.dependencies]`, relative to
/// the workspace root. Other entries are relative to `from_dir`. Paths that leave the
/// workspace are dropped.
fn path_dependencies(
    manifest: &toml::Table,
    from_dir: &Path,
    root: Option<&toml::Table>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for table in dependency_tables(manifest, true) {
        for (key, value) in table {
            let found = if inherits_workspace(value) {
                workspace_dependency(root, key)
                    .and_then(|w| w.get("path"))
                    .and_then(toml::Value::as_str)
                    .and_then(|p| normalize_relative(Path::new(p)))
            } else {
                value
                    .get("path")
                    .and_then(toml::Value::as_str)
                    .and_then(|p| normalize_relative(&from_dir.join(p)))
            };
            out.extend(found);
        }
    }
    out
}

// Cargo compares literal exclude and member paths as prefixes, without glob expansion.
fn workspace_excludes(workspace: &toml::Value, dir: &Path) -> bool {
    let has_prefix = |key: &str| {
        workspace
            .get(key)
            .and_then(toml::Value::as_array)
            .is_some_and(|entries| {
                entries.iter().filter_map(toml::Value::as_str).any(|entry| {
                    normalize_relative(Path::new(entry))
                        .is_some_and(|prefix| dir.starts_with(prefix))
                })
            })
    };
    has_prefix("exclude") && !has_prefix("members")
}

// Resolve only ownership for the target-directory rule, without changing project member loading.
fn workspace_contains(root: &Path, manifest: &toml::Table, wanted: &Path) -> bool {
    let Some(workspace) = manifest.get("workspace") else {
        return false;
    };
    let mut queue = vec![PathBuf::new()];
    if let Some(entries) = workspace.get("members").and_then(toml::Value::as_array) {
        for entry in entries.iter().filter_map(toml::Value::as_str) {
            queue.extend(expand_member(root, entry, &mut Vec::new()));
        }
    }
    let mut visited = std::collections::HashSet::new();
    while let Some(dir) = queue.pop() {
        let Some(dir) = normalize_relative(&dir) else {
            continue;
        };
        if !visited.insert(dir.clone()) || workspace_excludes(workspace, &dir) {
            continue;
        }
        let member_manifest = if dir.as_os_str().is_empty() {
            Some(manifest.clone())
        } else {
            read_small_text(&root.join(&dir).join("Cargo.toml"))
                .and_then(|text| text.parse::<toml::Table>().ok())
        };
        if let Some(member_manifest) = member_manifest {
            if dir == wanted {
                return true;
            }
            queue.extend(path_dependencies(&member_manifest, &dir, Some(manifest)));
        }
    }
    false
}

// Keep the scanned crate as the project root while including its owning workspace.
fn load_project_members(
    root: &Path,
    manifest: &toml::Table,
    errors: &mut Vec<(PathBuf, String)>,
) -> (Option<toml::Table>, Vec<Member>) {
    let absolute = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let explicit = manifest
        .get("package")
        .and_then(|p| p.get("workspace"))
        .and_then(toml::Value::as_str);
    let candidates: Vec<PathBuf> = if let Some(path) = explicit {
        vec![absolute.join(path)]
    } else {
        absolute
            .ancestors()
            .skip(1)
            .map(Path::to_path_buf)
            .collect()
    };
    for candidate in candidates {
        let candidate = fs::canonicalize(&candidate).unwrap_or(candidate);
        let Some(ws) = read_small_text(&candidate.join("Cargo.toml"))
            .and_then(|s| s.parse::<toml::Table>().ok())
        else {
            continue;
        };
        let Some(workspace) = ws.get("workspace") else {
            continue;
        };
        if explicit.is_none() {
            let Ok(relative) = absolute.strip_prefix(&candidate) else {
                continue;
            };
            if workspace_excludes(workspace, relative) {
                continue;
            }
            if !workspace_contains(&candidate, &ws, relative) {
                break;
            }
        }
        let Some(common) = absolute.ancestors().find(|a| candidate.starts_with(a)) else {
            continue;
        };
        let Ok(from_common) = absolute.strip_prefix(common) else {
            continue;
        };
        let Ok(to_workspace) = candidate.strip_prefix(common) else {
            continue;
        };
        let prefix: PathBuf = from_common
            .components()
            .map(|_| std::ffi::OsStr::new(".."))
            .chain(
                to_workspace
                    .components()
                    .map(std::path::Component::as_os_str),
            )
            .collect();
        let mut ws_errors = Vec::new();
        let mut members = load_members(&candidate, &ws, &mut ws_errors);
        if ws.contains_key("package") {
            members.push(Member {
                dir: PathBuf::new(),
                manifest: ws.clone(),
            });
        }
        errors.extend(
            ws_errors
                .into_iter()
                .map(|(path, error)| (prefix.join(path), error)),
        );
        members.retain(|m| {
            fs::canonicalize(candidate.join(&m.dir)).ok().as_deref() != Some(absolute.as_path())
        });
        for member in &mut members {
            member.dir = prefix.join(&member.dir);
        }
        return (Some(ws), members);
    }
    (None, Vec::new())
}

fn load_members(
    root: &Path,
    manifest: &toml::Table,
    errors: &mut Vec<(PathBuf, String)>,
) -> Vec<Member> {
    if !manifest.contains_key("workspace") {
        return Vec::new();
    }
    let strings = |key: &str| -> Vec<String> {
        manifest
            .get("workspace")
            .and_then(|w| w.get(key))
            .and_then(toml::Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let excluded: Vec<PathBuf> = strings("exclude")
        .iter()
        .flat_map(|e| expand_member(root, e, &mut Vec::new()))
        .collect();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in strings("members") {
        let has_wildcard = entry.contains(['*', '?', '[']);
        let found = expand_member(root, &entry, errors);
        if found.is_empty() && !has_wildcard {
            continue; // "." names the root package.
        }
        for dir in found {
            if dir.as_os_str().is_empty() || excluded.contains(&dir) || dirs.contains(&dir) {
                continue;
            }
            if !root.join(&dir).join("Cargo.toml").is_file() {
                if !has_wildcard {
                    errors.push((
                        dir.join("Cargo.toml"),
                        format!("workspace member not found: {entry}"),
                    ));
                }
                continue;
            }
            dirs.push(dir);
        }
    }
    let mut members = Vec::new();
    for dir in dirs {
        let rel = dir.join("Cargo.toml");
        if let Some(manifest) = read_toml(root, &rel.to_string_lossy(), errors) {
            members.push(Member { dir, manifest });
        }
    }
    add_implicit_members(root, manifest, &excluded, &mut members, errors);
    members
}

/// Cargo makes path dependencies that live inside the workspace directory members too.
/// Follow them from the root and from each member. Discovery stays offline.
fn add_implicit_members(
    root: &Path,
    root_manifest: &toml::Table,
    excluded: &[PathBuf],
    members: &mut Vec<Member>,
    errors: &mut Vec<(PathBuf, String)>,
) {
    let ws = Some(root_manifest);
    let workspace = root_manifest.get("workspace");
    let mut queue: Vec<(PathBuf, Vec<PathBuf>)> = vec![(
        PathBuf::new(),
        path_dependencies(root_manifest, Path::new(""), ws),
    )];
    queue.extend(
        members
            .iter()
            .map(|m| (m.dir.clone(), path_dependencies(&m.manifest, &m.dir, ws))),
    );
    while let Some((_, deps)) = queue.pop() {
        for dir in deps {
            // Cargo excludes everything under an excluded path, not only that directory.
            if dir.as_os_str().is_empty()
                || excluded.contains(&dir)
                || workspace.is_some_and(|w| workspace_excludes(w, &dir))
                || members.iter().any(|m| m.dir == dir)
            {
                continue;
            }
            let rel = dir.join("Cargo.toml");
            if !root.join(&rel).is_file() {
                continue;
            }
            if let Some(manifest) = read_toml(root, &rel.to_string_lossy(), errors) {
                queue.push((dir.clone(), path_dependencies(&manifest, &dir, ws)));
                members.push(Member { dir, manifest });
            }
        }
    }
}

// Bound the recursion and the expanded size that Saphyr's document loader sees on
// untrusted workflows. Saphyr clones an anchored subtree at every alias, and it
// counts a mapping key as one node without traversing it. Both limits therefore
// apply to the document after aliases are resolved.
const MAX_WORKFLOW_YAML_DEPTH: usize = 100;
const MAX_WORKFLOW_YAML_NODES: u64 = 100_000;
/// Total scalar bytes after aliases. One long anchored scalar can repeat cheaply by node count.
const MAX_WORKFLOW_YAML_BYTES: u64 = 16 * 1024 * 1024;

/// A collection that the parser has opened and not yet closed.
struct OpenCollection {
    anchor: usize,
    size: u64,
    height: usize,
    bytes: u64,
}

/// Adds a finished node to its parent, records it under its anchor, and applies both limits.
fn finish_yaml_node(
    open: &mut [OpenCollection],
    anchors: &mut std::collections::HashMap<usize, (u64, usize, u64)>,
    anchor: usize,
    (size, height, bytes): (u64, usize, u64),
) -> Result<(), String> {
    // Anchor 0 means that the node has no anchor.
    if anchor != 0 {
        anchors.insert(anchor, (size, height, bytes));
    }
    if open.len() + height > MAX_WORKFLOW_YAML_DEPTH {
        return Err(format!(
            "YAML nesting exceeds {MAX_WORKFLOW_YAML_DEPTH} collections"
        ));
    }
    if size > MAX_WORKFLOW_YAML_NODES {
        return Err(format!(
            "YAML expands to more than {MAX_WORKFLOW_YAML_NODES} nodes after aliases"
        ));
    }
    if bytes > MAX_WORKFLOW_YAML_BYTES {
        return Err(format!(
            "YAML expands to more than {MAX_WORKFLOW_YAML_BYTES} bytes of text after aliases"
        ));
    }
    if let Some(parent) = open.last_mut() {
        parent.size = parent.size.saturating_add(size);
        parent.bytes = parent.bytes.saturating_add(bytes);
        parent.height = parent.height.max(height + 1);
    }
    Ok(())
}

fn check_workflow_yaml_depth(text: &str) -> Result<(), String> {
    use saphyr_parser::{Event, Parser};
    use std::collections::HashMap;

    let mut parser = Parser::new_from_str(text);
    let mut open: Vec<OpenCollection> = Vec::new();
    // The expanded size and height of each anchored node that has ended.
    let mut anchors: HashMap<usize, (u64, usize, u64)> = HashMap::new();
    while let Some(event) = parser.next_event() {
        match event.map_err(|e| e.to_string())?.0 {
            Event::DocumentStart(_) => anchors.clear(),
            Event::SequenceStart(anchor, tag) | Event::MappingStart(anchor, tag) => {
                if open.len() >= MAX_WORKFLOW_YAML_DEPTH {
                    return Err(format!(
                        "YAML nesting exceeds {MAX_WORKFLOW_YAML_DEPTH} collections"
                    ));
                }
                open.push(OpenCollection {
                    anchor,
                    size: 1,
                    height: 1,
                    // Each alias clones the tag with the node, so it counts too.
                    bytes: tag_bytes(tag.as_deref()),
                });
            }
            Event::SequenceEnd | Event::MappingEnd => {
                if let Some(done) = open.pop() {
                    finish_yaml_node(
                        &mut open,
                        &mut anchors,
                        done.anchor,
                        (done.size, done.height, done.bytes),
                    )?;
                }
            }
            Event::Scalar(value, _, anchor, tag) => {
                check_tagged_scalar(&value, tag.as_deref())?;
                let node = (1, 0, value.len() as u64 + tag_bytes(tag.as_deref()));
                finish_yaml_node(&mut open, &mut anchors, anchor, node)?;
            }
            Event::Alias(id) => {
                let node = anchors.get(&id).copied().unwrap_or((1, 0, 0));
                finish_yaml_node(&mut open, &mut anchors, 0, node)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn tag_bytes(tag: Option<&saphyr_parser::Tag>) -> u64 {
    tag.map_or(0, |t| (t.handle.len() + t.suffix.len()) as u64)
}

/// Reject a scalar whose core-schema tag does not fit its text, such as `!!bool invalid`.
/// Saphyr turns these into `BadValue`, but its resolver is stricter than YAML for valid
/// text such as `!!bool False` or `!!int 0x10`, so the check is done here instead.
fn check_tagged_scalar(value: &str, tag: Option<&saphyr_parser::Tag>) -> Result<(), String> {
    let Some(tag) = tag.filter(|t| t.is_yaml_core_schema()) else {
        return Ok(());
    };
    let text = value.trim();
    let ok = match tag.suffix.as_str() {
        "bool" => matches!(text, "true" | "True" | "TRUE" | "false" | "False" | "FALSE"),
        "int" => {
            let digits = text.trim_start_matches(['+', '-']);
            let (radix, body) = if let Some(h) = digits.strip_prefix("0x") {
                (16, h)
            } else if let Some(o) = digits.strip_prefix("0o") {
                (8, o)
            } else {
                (10, digits)
            };
            !body.is_empty() && body.chars().all(|c| c.is_digit(radix))
        }
        "float" => {
            let lower = text.trim_start_matches(['+', '-']).to_ascii_lowercase();
            matches!(lower.as_str(), ".inf" | ".nan") || text.parse::<f64>().is_ok()
        }
        _ => true,
    };
    if ok {
        Ok(())
    } else {
        Err(format!(
            "YAML value `{}` does not match its tag !!{}",
            text.chars().take(40).collect::<String>(),
            tag.suffix
        ))
    }
}

fn load_workflows(root: &Path, errors: &mut Vec<(PathBuf, String)>) -> Vec<Workflow> {
    let dir = root.join(".github/workflows");
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml")))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        match read_bounded(&path) {
            Ok(text) => match check_workflow_yaml_depth(&text)
                .and_then(|()| saphyr::YamlOwned::load_from_str(&text).map_err(|e| e.to_string()))
            {
                Ok(mut docs) if docs.len() == 1 => out.push(Workflow {
                    path: rel,
                    doc: docs.remove(0),
                    text,
                }),
                Ok(_) => errors.push((rel, "expected a single YAML document".to_string())),
                Err(e) => errors.push((rel, e)),
            },
            Err(e) => errors.push((rel, e)),
        }
    }
    out
}

/// Tables that list dependencies of one kind in a manifest: `[dependencies]` and
/// `[target.*.dependencies]`, or all kinds when `all_kinds` is set.
fn dependency_tables(manifest: &toml::Table, all_kinds: bool) -> Vec<&toml::Table> {
    let kinds: &[&str] = if all_kinds {
        &["dependencies", "dev-dependencies", "build-dependencies"]
    } else {
        &["dependencies"]
    };
    let mut out = Vec::new();
    for kind in kinds {
        if let Some(t) = manifest.get(*kind).and_then(toml::Value::as_table) {
            out.push(t);
        }
    }
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        for target in targets.values() {
            for kind in kinds {
                if let Some(t) = target.get(*kind).and_then(toml::Value::as_table) {
                    out.push(t);
                }
            }
        }
    }
    out
}

/// The `[workspace.dependencies]` entry for `key` in the root manifest.
fn workspace_dependency<'a>(root: Option<&'a toml::Table>, key: &str) -> Option<&'a toml::Value> {
    root?.get("workspace")?.get("dependencies")?.get(key)
}

fn inherits_workspace(value: &toml::Value) -> bool {
    value.get("workspace") == Some(&toml::Value::Boolean(true))
}

/// Crate name of a dependency entry: the `package` rename when there is one,
/// also through `workspace = true`, and the table key otherwise.
fn effective_name(key: &str, value: &toml::Value, root: Option<&toml::Table>) -> String {
    let rename = |v: &toml::Value| {
        v.get("package")
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    };
    rename(value)
        .or_else(|| {
            if inherits_workspace(value) {
                workspace_dependency(root, key).and_then(rename)
            } else {
                None
            }
        })
        .unwrap_or_else(|| key.to_string())
}

/// Every dependency entry of `name` (by crate name) in the root and member manifests.
/// An entry that uses `workspace = true` also gives its `[workspace.dependencies]` value.
/// A workspace dependency that no package uses is not returned.
pub(crate) fn dependency_values<'a>(p: &'a Project, name: &str) -> Vec<&'a toml::Value> {
    let root = p.manifest.as_ref();
    let mut out = Vec::new();
    for (_, m) in p.all_manifests() {
        for table in dependency_tables(m, true) {
            for (key, value) in table {
                if effective_name(key, value, root) != name {
                    continue;
                }
                out.push(value);
                if inherits_workspace(value) {
                    out.extend(workspace_dependency(root, key));
                }
            }
        }
    }
    out
}

/// Crate names of the dependencies that ship in the product: `[dependencies]` and
/// `[target.*.dependencies]`. Dev and build dependencies do not count, and a
/// `[workspace.dependencies]` entry counts only when a package inherits it.
fn product_dependency_names(manifest: &toml::Table, root: Option<&toml::Table>) -> Vec<String> {
    dependency_tables(manifest, false)
        .into_iter()
        .flatten()
        .map(|(key, value)| effective_name(key, value, root))
        .collect()
}

/// Source files of the Cargo targets of every package, as paths relative to the project root.
/// The files may not exist: check them before use.
#[derive(Debug, Default)]
pub(crate) struct TargetFiles {
    /// Library crate roots.
    pub lib: Vec<PathBuf>,
    /// Binary crate roots.
    pub bins: Vec<PathBuf>,
    /// Integration test crate roots.
    pub tests: Vec<PathBuf>,
}

/// Names of the regular files (with a `.rs` extension) and of the directories in `dir`.
fn rs_files_and_dirs(dir: &Path) -> (Vec<String>, Vec<String>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    let Ok(rd) = fs::read_dir(dir) else {
        return (files, dirs);
    };
    for e in rd.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().into_owned();
        match e.file_type() {
            Ok(t) if t.is_file() && Path::new(&name).extension().is_some_and(|e| e == "rs") => {
                files.push(name);
            }
            Ok(t) if t.is_dir() => dirs.push(name),
            _ => {}
        }
    }
    files.sort();
    dirs.sort();
    (files, dirs)
}

/// Resolve the library, binary, and test targets of each package: configured `path` values
/// plus Cargo's automatic discovery (`src/main.rs`, `src/bin/*.rs`, `src/bin/*/main.rs`,
/// `tests/*.rs`, `tests/*/main.rs`), unless `autobins` or `autotests` is `false`.
pub(crate) fn target_files(p: &Project) -> TargetFiles {
    let mut out = TargetFiles::default();
    for (manifest_path, m) in p.all_manifests() {
        let Some(package) = m.get("package").and_then(toml::Value::as_table) else {
            continue;
        };
        let dir = manifest_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let enabled = |key: &str| package.get(key) != Some(&toml::Value::Boolean(false));
        let configured = |kind: &str, default_dir: &str| -> Vec<PathBuf> {
            m.get(kind)
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .flat_map(|t| {
                    if let Some(path) = t.get("path").and_then(toml::Value::as_str) {
                        vec![dir.join(path)]
                    } else if let Some(name) = t.get("name").and_then(toml::Value::as_str) {
                        vec![
                            dir.join(default_dir).join(format!("{name}.rs")),
                            dir.join(default_dir).join(name).join("main.rs"),
                        ]
                    } else {
                        Vec::new()
                    }
                })
                .collect()
        };

        out.lib.push(
            dir.join(
                m.get("lib")
                    .and_then(|l| l.get("path"))
                    .and_then(toml::Value::as_str)
                    .unwrap_or("src/lib.rs"),
            ),
        );

        out.bins.extend(configured("bin", "src/bin"));
        if enabled("autobins") {
            out.bins.push(dir.join("src/main.rs"));
            let (files, dirs) = rs_files_and_dirs(&p.root.join(&dir).join("src/bin"));
            out.bins
                .extend(files.into_iter().map(|f| dir.join("src/bin").join(f)));
            out.bins.extend(
                dirs.into_iter()
                    .map(|d| dir.join("src/bin").join(d).join("main.rs")),
            );
        }

        out.tests.extend(configured("test", "tests"));
        if enabled("autotests") {
            let (files, dirs) = rs_files_and_dirs(&p.root.join(&dir).join("tests"));
            out.tests
                .extend(files.into_iter().map(|f| dir.join("tests").join(f)));
            out.tests.extend(
                dirs.into_iter()
                    .map(|d| dir.join("tests").join(d).join("main.rs")),
            );
        }
    }
    for list in [&mut out.lib, &mut out.bins, &mut out.tests] {
        list.sort();
        list.dedup();
    }
    out
}

/// True when the manifest has a dependency on the crate `name` (renames and `workspace = true` included).
pub(crate) fn manifest_has_dependency(
    m: &toml::Table,
    root: Option<&toml::Table>,
    name: &str,
) -> bool {
    dependency_tables(m, true)
        .into_iter()
        .flatten()
        .any(|(key, value)| effective_name(key, value, root) == name)
}

/// Detect the project type from the product dependencies of the root and members.
#[must_use]
pub fn detect_type(manifest: Option<&toml::Table>, members: &[Member]) -> ProjectType {
    let mut deps: Vec<String> = manifest
        .map(|m| product_dependency_names(m, manifest))
        .unwrap_or_default();
    for m in members {
        deps.extend(product_dependency_names(&m.manifest, manifest));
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

    fn project_dir() -> TempDir {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        dir
    }

    fn write(dir: &TempDir, rel: &str, text: &str) {
        let p = dir.path().join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    const PKG: &str = "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

    #[test]
    fn loads_package_manifest() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.manifest.is_some());
        assert!(p.members.is_empty());
        assert_eq!(p.project_type, ProjectType::Library);
    }

    #[test]
    fn loads_virtual_workspace_members() {
        let d = project_dir();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"a\"]\n");
        write(&d, "a/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 1);
        assert_eq!(p.all_manifests().len(), 2);
    }

    #[test]
    fn expands_star_members() {
        let d = project_dir();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
        write(&d, "crates/a/Cargo.toml", PKG);
        write(&d, "crates/b/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 2);
    }

    #[test]
    fn invalid_toml_is_recorded_not_fatal() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        write(&d, "rust-toolchain.toml", "[toolchain\n");
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.toolchain.is_none());
        assert_eq!(p.parse_errors.len(), 1);
        assert!(p.parse_errors[0].0.ends_with("rust-toolchain.toml"));
    }

    #[test]
    fn invalid_workflow_yaml_is_recorded() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        write(&d, ".github/workflows/ci.yml", "a: [unclosed\n");
        write(&d, ".github/workflows/ok.yaml", "name: ok\n");
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert_eq!(p.parse_errors.len(), 1);
    }

    #[test]
    fn deeply_nested_workflows_are_recorded_and_other_workflows_load() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        let mut block = String::new();
        for i in 0..=MAX_WORKFLOW_YAML_DEPTH {
            block.push_str(&"  ".repeat(i));
            block.push_str("key:\n");
        }
        let flow = format!(
            "{}value{}\n",
            "[".repeat(MAX_WORKFLOW_YAML_DEPTH + 1),
            "]".repeat(MAX_WORKFLOW_YAML_DEPTH + 1)
        );
        write(&d, ".github/workflows/block.yml", &block);
        write(&d, ".github/workflows/flow.yml", &flow);
        write(&d, ".github/workflows/ok.yml", "name: ok\n");

        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert!(p.workflows[0].path.ends_with("ok.yml"));
        assert_eq!(p.parse_errors.len(), 2);
        for (path, error) in &p.parse_errors {
            assert!(path.ends_with("block.yml") || path.ends_with("flow.yml"));
            assert!(error.contains("YAML nesting exceeds"), "{error}");
        }
        let allowed = format!(
            "{}value{}",
            "[".repeat(MAX_WORKFLOW_YAML_DEPTH),
            "]".repeat(MAX_WORKFLOW_YAML_DEPTH)
        );
        assert!(check_workflow_yaml_depth(&allowed).is_ok());
    }

    #[test]
    fn repeated_long_scalars_and_bad_values_are_recorded() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        // Few nodes, but about 18 MB of text after the aliases resolve.
        let big = format!(
            "a: &s {}\nb: [{}]\n",
            "x".repeat(900_000),
            vec!["*s"; 20].join(", ")
        );
        write(&d, ".github/workflows/big.yml", &big);
        write(
            &d,
            ".github/workflows/bad.yml",
            "permissions: !!bool invalid\n",
        );
        write(
            &d,
            ".github/workflows/ok.yml",
            "permissions:\n  contents: read\n",
        );

        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert!(p.workflows[0].path.ends_with("ok.yml"));
        assert_eq!(p.parse_errors.len(), 2);
        let big_err = p
            .parse_errors
            .iter()
            .find(|(f, _)| f.ends_with("big.yml"))
            .unwrap();
        assert!(big_err.1.contains("bytes of text"), "{}", big_err.1);
        let bad_err = p
            .parse_errors
            .iter()
            .find(|(f, _)| f.ends_with("bad.yml"))
            .unwrap();
        assert!(
            bad_err.1.contains("does not match its tag"),
            "{}",
            bad_err.1
        );
    }

    #[test]
    fn valid_tagged_scalars_load_and_tag_bytes_are_bounded() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        write(
            &d,
            ".github/workflows/ok.yml",
            "env:\n  A: !!bool False\n  B: !!int 0x10\n  C: !!float .inf\n  D: !!str anything\n",
        );
        // A long tag on an anchored node, repeated by aliases.
        let tag = "t".repeat(900_000);
        let big = format!(
            "a: &s !<tag:example.com,2026:{tag}> x\nb: [{}]\n",
            vec!["*s"; 20].join(", ")
        );
        write(&d, ".github/workflows/big.yml", &big);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert!(p.workflows[0].path.ends_with("ok.yml"));
        assert_eq!(p.parse_errors.len(), 1);
        assert!(
            p.parse_errors[0].1.contains("bytes of text"),
            "{}",
            p.parse_errors[0].1
        );
    }

    #[test]
    fn alias_expansion_is_bounded_and_other_workflows_load() {
        use std::fmt::Write as _;

        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        // Each level doubles the expanded size. The final alias is a mapping key,
        // which Saphyr's loader clones without traversing.
        let mut size = String::from("l0: &a0 [x, x]\n");
        for i in 1..20 {
            writeln!(size, "l{i}: &a{i} [*a{}, *a{}]", i - 1, i - 1).unwrap();
        }
        size.push_str("? *a19\n: v\n");
        // A chain of single-element aliases is deeper than the literal text shows.
        let mut chain = String::from("l0: &a0 [x]\n");
        for i in 1..=MAX_WORKFLOW_YAML_DEPTH {
            writeln!(chain, "l{i}: &a{i} [*a{}]", i - 1).unwrap();
        }
        write(&d, ".github/workflows/size.yml", &size);
        write(&d, ".github/workflows/chain.yml", &chain);
        write(&d, ".github/workflows/ok.yml", "name: ok\n");

        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.workflows.len(), 1);
        assert!(p.workflows[0].path.ends_with("ok.yml"));
        assert_eq!(p.parse_errors.len(), 2, "{:?}", p.parse_errors);
        for (path, error) in &p.parse_errors {
            if path.ends_with("size.yml") {
                assert!(error.contains("YAML expands"), "{error}");
            } else {
                assert!(error.contains("YAML nesting exceeds"), "{error}");
            }
        }
    }

    #[test]
    fn ordinary_workflow_aliases_still_load() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        write(
            &d,
            ".github/workflows/ci.yml",
            "name: ci\non: push\nx-step: &step\n  run: echo hi\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps: [*step, *step]\n",
        );
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.parse_errors.is_empty(), "{:?}", p.parse_errors);
        assert_eq!(p.workflows.len(), 1);
    }

    #[test]
    fn missing_dir_is_not_found() {
        let d = project_dir();
        let err = Project::load(&d.path().join("nope"), None).unwrap_err();
        assert!(matches!(err, LoadError::NotFound(_)));
    }

    #[test]
    fn no_cargo_toml_is_no_manifest() {
        let d = project_dir();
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
            let d = project_dir();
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
        let d = project_dir();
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
        let d = project_dir();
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
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        write(&d, "justfile", "ci:\n");
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.exists("justfile"));
        assert!(!p.exists("nope"));
        assert_eq!(p.read("justfile").as_deref(), Some("ci:\n"));
        assert_eq!(p.read("nope"), None);
    }

    #[test]
    fn members_glob_star_and_prefix_patterns() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"*\", \"crates/foo-*\"]\n",
        );
        write(&d, "x/Cargo.toml", PKG);
        write(&d, "crates/foo-a/Cargo.toml", PKG);
        write(&d, "crates/bar/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        let mut dirs: Vec<PathBuf> = p.members.iter().map(|m| m.dir.clone()).collect();
        dirs.sort();
        assert_eq!(
            dirs,
            [PathBuf::from("crates").join("foo-a"), PathBuf::from("x")]
        );
    }

    #[test]
    fn members_exclude_and_dot_are_handled() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[workspace]\nmembers = [\".\", \"a\", \"b\"]\nexclude = [\"b\"]\n"),
        );
        write(&d, "a/Cargo.toml", PKG);
        write(&d, "b/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 1);
        assert_eq!(p.all_manifests().len(), 2);
    }

    #[test]
    fn unresolved_member_is_recorded() {
        let d = project_dir();
        write(&d, "Cargo.toml", "[workspace]\nmembers = [\"missing\"]\n");
        let p = Project::load(d.path(), None).unwrap();
        assert!(
            p.parse_errors.iter().any(|(_, e)| e.contains("missing")),
            "{:?}",
            p.parse_errors
        );
    }

    #[test]
    fn dev_dependencies_do_not_set_project_type() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[dependencies]\nclap = \"4\"\n[dev-dependencies]\naxum = \"0.8\"\n"),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::CliTui);
    }

    #[test]
    fn target_specific_dependencies_set_project_type() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[target.'cfg(unix)'.dependencies]\naxum = \"0.8\"\n"),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::WebApi);
    }

    #[test]
    #[cfg(unix)]
    fn fifo_named_like_a_project_file_does_not_hang() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        let fifo = d.path().join("justfile");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let root = d.path().to_path_buf();
        let got = crate::testutil::within(10, move || {
            let p = Project::load(&root, None).unwrap();
            (p.read("justfile"), p.read("Cargo.toml").is_some())
        });
        assert_eq!(got, (None, true));
    }

    #[test]
    fn members_double_star_matches_zero_or_more_levels() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/**/app\"]\n",
        );
        write(&d, "crates/app/Cargo.toml", PKG);
        write(&d, "crates/team/nested/app/Cargo.toml", PKG);
        write(&d, "crates/team/other/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        let mut dirs: Vec<PathBuf> = p.members.iter().map(|m| m.dir.clone()).collect();
        dirs.sort();
        assert_eq!(
            dirs,
            [
                PathBuf::from("crates").join("app"),
                PathBuf::from("crates")
                    .join("team")
                    .join("nested")
                    .join("app"),
            ]
        );
    }

    #[test]
    fn path_dependencies_inside_the_workspace_are_implicit_members() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[workspace]\n[dependencies]\nservice = {{ path = \"service\" }}\n"),
        );
        write(
            &d,
            "service/Cargo.toml",
            &format!("{PKG}[dependencies]\nshared = {{ path = \"../shared\" }}\naxum = \"0.8\"\n"),
        );
        write(&d, "shared/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        let mut dirs: Vec<String> = p
            .members
            .iter()
            .map(|m| m.dir.display().to_string())
            .collect();
        dirs.sort();
        assert_eq!(dirs, ["service", "shared"]);
        assert_eq!(
            p.project_type,
            ProjectType::WebApi,
            "member dependencies count for detection"
        );
    }

    #[test]
    fn implicit_members_skip_outside_excluded_duplicate_and_non_workspace() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!(
                "{PKG}[workspace]\nmembers = [\"a\"]\nexclude = [\"skip\"]\n[dependencies]\na = {{ path = \"a\" }}\nskip = {{ path = \"skip\" }}\nout = {{ path = \"../outside\" }}\nme = {{ path = \".\" }}\n"
            ),
        );
        write(&d, "a/Cargo.toml", PKG);
        write(&d, "skip/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(
            p.members.len(),
            1,
            "{:?}",
            p.members.iter().map(|m| &m.dir).collect::<Vec<_>>()
        );

        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[dependencies]\nservice = {{ path = \"service\" }}\n"),
        );
        write(&d, "service/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(
            p.members.len(),
            0,
            "no [workspace] table, so no implicit members"
        );
    }

    #[test]
    fn members_glob_character_classes_negation_and_deep_recursion() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/app-[12]\", \"neg/x-[!1]\", \"deep/**/app\"]\n",
        );
        for n in [
            "crates/app-1",
            "crates/app-2",
            "crates/app-3",
            "neg/x-1",
            "neg/x-2",
        ] {
            write(&d, &format!("{n}/Cargo.toml"), PKG);
        }
        write(&d, "deep/a/b/c/d/e/f/g/h/i/j/app/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        let mut dirs: Vec<String> = p
            .members
            .iter()
            .map(|m| m.dir.to_string_lossy().replace('\\', "/"))
            .collect();
        dirs.sort();
        assert_eq!(
            dirs,
            [
                "crates/app-1",
                "crates/app-2",
                "deep/a/b/c/d/e/f/g/h/i/j/app",
                "neg/x-2"
            ]
        );
        assert_eq!(p.parse_errors.len(), 0, "{:?}", p.parse_errors);
    }

    #[test]
    fn renamed_dependencies_use_the_package_name() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}[dependencies]\nhttp = {{ package = \"axum\", version = \"0.8\" }}\n"),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::WebApi);
    }

    #[test]
    fn unused_workspace_dependencies_do_not_set_project_type() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!(
                "{PKG}[workspace]\n[workspace.dependencies]\naxum = \"0.8\"\n[dependencies]\nclap = \"4\"\n"
            ),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::CliTui);
    }

    #[test]
    fn inherited_workspace_dependencies_set_project_type() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"a\"]\n[workspace.dependencies]\nweb = { package = \"axum\", version = \"0.8\" }\n",
        );
        write(
            &d,
            "a/Cargo.toml",
            &format!("{PKG}[dependencies]\nweb.workspace = true\n"),
        );
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.project_type, ProjectType::WebApi);
    }

    #[test]
    fn oversized_toml_and_yaml_are_diagnostics_not_reads() {
        let d = project_dir();
        write(&d, "Cargo.toml", PKG);
        let big = "# pad\n".repeat(200_000);
        write(&d, "rust-toolchain.toml", &big);
        write(&d, ".github/workflows/big.yml", &big);
        let p = Project::load(d.path(), None).unwrap();
        assert!(p.toolchain.is_none());
        assert_eq!(p.workflows.len(), 0);
        let big_errors = p
            .parse_errors
            .iter()
            .filter(|(_, e)| e.contains("larger than"))
            .count();
        assert_eq!(big_errors, 2, "{:?}", p.parse_errors);
    }

    #[test]
    fn unused_workspace_dependency_paths_are_not_members() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!(
                "{PKG}[workspace]\n[workspace.dependencies]\nother = {{ path = \"tools/other\" }}\n"
            ),
        );
        write(&d, "tools/other/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        assert_eq!(p.members.len(), 0);
    }

    #[test]
    fn inherited_path_dependency_is_a_member_relative_to_the_root() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"a\"]\n[workspace.dependencies]\nhelper = { path = \"tools/helper\" }\nunused = { path = \"tools/unused\" }\n",
        );
        write(
            &d,
            "a/Cargo.toml",
            &format!("{PKG}[dependencies]\nhelper.workspace = true\n"),
        );
        write(&d, "tools/helper/Cargo.toml", PKG);
        write(&d, "tools/unused/Cargo.toml", PKG);
        let p = Project::load(d.path(), None).unwrap();
        let mut dirs: Vec<String> = p
            .members
            .iter()
            .map(|m| m.dir.to_string_lossy().replace('\\', "/"))
            .collect();
        dirs.sort();
        assert_eq!(dirs, ["a", "tools/helper"]);
    }

    #[test]
    #[cfg(unix)]
    fn inaccessible_local_candidate_is_not_replaced_by_repository_copy() {
        use std::os::unix::fs::PermissionsExt;
        let d = project_dir();
        write(&d, ".github/dependabot.yml", "cooldown:\n");
        write(&d, "crates/demo/Cargo.toml", PKG);
        write(&d, "crates/demo/.github/dependabot.yaml", "version: 2\n");
        let locked = d.path().join("crates/demo/.github");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let readable_anyway = fs::symlink_metadata(locked.join("dependabot.yaml")).is_ok(); // For example as root.
        let p = Project::load(&d.path().join("crates/demo"), None).unwrap();
        let found = p.repo_read_first(&[".github/dependabot.yml", ".github/dependabot.yaml"]);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        if readable_anyway {
            return;
        }
        let (path, text) = found.expect("the local candidate is reported");
        assert_eq!(path, Path::new(".github/dependabot.yml"));
        assert!(text.is_err(), "{text:?}");
    }

    #[test]
    #[cfg(unix)]
    fn unreadable_directories_during_glob_expansion_are_reported() {
        use std::os::unix::fs::PermissionsExt;
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/**/app\", \"ok/*\"]\n",
        );
        write(&d, "crates/team/app/Cargo.toml", PKG);
        write(&d, "crates/open/app/Cargo.toml", PKG);
        write(&d, "ok/one/Cargo.toml", PKG);
        let locked = d.path().join("crates/team");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let readable_anyway = fs::read_dir(&locked).is_ok(); // For example when the tests run as root.
        let p = Project::load(d.path(), None).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        if readable_anyway {
            return;
        }
        let dirs: Vec<String> = p
            .members
            .iter()
            .map(|m| m.dir.to_string_lossy().replace('\\', "/"))
            .collect();
        assert!(dirs.contains(&"crates/open/app".to_string()), "{dirs:?}");
        assert!(dirs.contains(&"ok/one".to_string()), "{dirs:?}");
        assert!(
            p.parse_errors
                .iter()
                .any(|(path, e)| path.to_string_lossy().contains("crates")
                    && e.contains("cannot read directory")),
            "{:?}",
            p.parse_errors
        );
    }

    #[test]
    fn wildcard_matching_is_not_exponential() {
        let pattern = format!("{}b", "*a".repeat(25));
        let name = "a".repeat(50);
        let matched = crate::testutil::within(5, move || wildcard_match(&pattern, &name));
        assert!(!matched);
        assert!(wildcard_match("a*b?c[0-9]", "aXXbYc7"));
        assert!(!wildcard_match("a*b?c[0-9]", "aXXbYcx"));
    }

    #[test]
    fn target_files_follow_autodiscovery_and_configured_paths() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!(
                "{PKG}[lib]\npath = \"firmware.rs\"\n[[bin]]\nname = \"x\"\npath = \"tools/x.rs\"\n[[test]]\nname = \"smoke\"\npath = \"integration/smoke.rs\"\n"
            ),
        );
        for f in [
            "firmware.rs",
            "tools/x.rs",
            "integration/smoke.rs",
            "src/main.rs",
            "src/bin/tool.rs",
            "src/bin/multi/main.rs",
            "tests/a.rs",
            "tests/dir/main.rs",
        ] {
            write(&d, f, "");
        }
        let p = Project::load(d.path(), None).unwrap();
        let t = target_files(&p);
        let norm = |v: &[PathBuf]| -> Vec<String> {
            let mut s: Vec<String> = v
                .iter()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .collect();
            s.sort();
            s
        };
        assert_eq!(norm(&t.lib), ["firmware.rs"]);
        assert_eq!(
            norm(&t.bins),
            [
                "src/bin/multi/main.rs",
                "src/bin/tool.rs",
                "src/main.rs",
                "tools/x.rs"
            ]
        );
        assert_eq!(
            norm(&t.tests),
            ["integration/smoke.rs", "tests/a.rs", "tests/dir/main.rs"]
        );
    }

    #[test]
    fn autobins_and_autotests_can_be_turned_off() {
        let d = project_dir();
        write(
            &d,
            "Cargo.toml",
            &format!("{PKG}autobins = false\nautotests = false\n"),
        );
        for f in ["src/main.rs", "src/bin/tool.rs", "tests/a.rs"] {
            write(&d, f, "");
        }
        let p = Project::load(d.path(), None).unwrap();
        let t = target_files(&p);
        assert_eq!(t.bins.len(), 0);
        assert_eq!(t.tests.len(), 0);
    }

    #[test]
    fn repeated_double_star_segments_do_not_multiply_work() {
        let d = project_dir();
        let chain: String = (0..20)
            .map(|i| ["d", i.to_string().as_str(), "/"].concat())
            .collect();
        let pattern = format!("{}app", "**/".repeat(8));
        write(
            &d,
            "Cargo.toml",
            &format!("[workspace]\nmembers = [\"{pattern}\"]\n"),
        );
        write(&d, &format!("{chain}app/Cargo.toml"), PKG);
        write(&d, "app/Cargo.toml", PKG);
        let root = d.path().to_path_buf();
        let dirs = crate::testutil::within(10, move || {
            let p = Project::load(&root, None).unwrap();
            let mut dirs: Vec<String> = p
                .members
                .iter()
                .map(|m| m.dir.to_string_lossy().replace('\\', "/"))
                .collect();
            dirs.sort();
            dirs
        });
        assert_eq!(dirs, ["app".to_string(), format!("{chain}app")]);
    }

    #[test]
    fn caret_is_a_literal_in_character_classes() {
        // The `glob` crate that Cargo uses negates a class only with `!`.
        assert!(wildcard_match("app-[^1]", "app-1"));
        assert!(wildcard_match("app-[^1]", "app-^"));
        assert!(!wildcard_match("app-[^1]", "app-2"));
        assert!(wildcard_match("app-[!1]", "app-2"));
        assert!(!wildcard_match("app-[!1]", "app-1"));
    }
}

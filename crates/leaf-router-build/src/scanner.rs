//! Directory scanner for the routes tree.

use crate::error::BuildError;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// One URL segment of a route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Literal segment, e.g. `about`.
    Static(String),
    /// Dynamic segment `[id]`.
    Dynamic(String),
    /// Catch-all segment `[...rest]` (one or more).
    CatchAll(String),
    /// Optional catch-all segment `[[...rest]]` (zero or more).
    OptionalCatchAll(String),
}

impl Segment {
    /// The parameter name for dynamic / catch-all segments.
    pub fn param(&self) -> Option<&str> {
        match self {
            Segment::Static(_) => None,
            Segment::Dynamic(n) | Segment::CatchAll(n) | Segment::OptionalCatchAll(n) => Some(n),
        }
    }

    /// Match priority rank (lower wins).
    pub fn rank(&self) -> u8 {
        match self {
            Segment::Static(_) => 0,
            Segment::Dynamic(_) => 1,
            Segment::CatchAll(_) => 2,
            Segment::OptionalCatchAll(_) => 3,
        }
    }
}

/// A layout file wrapping routes below it.
#[derive(Debug, Clone)]
pub struct LayoutInfo {
    /// Absolute path of `layout.rs`.
    pub file: PathBuf,
    /// URL segments of the folder containing the layout (groups omitted).
    pub prefix_segments: Vec<Segment>,
}

/// One routable page.
#[derive(Debug, Clone)]
pub struct RouteInfo {
    /// URL pattern segments (groups omitted).
    pub segments: Vec<Segment>,
    /// PascalCase enum variant name.
    pub variant: String,
    /// Absolute path of `page.rs`.
    pub page_file: PathBuf,
    /// Layouts wrapping this route, outermost first.
    pub layouts: Vec<LayoutInfo>,
    /// Page title declared with `pub const TITLE` in `page.rs`, if present.
    pub title: Option<String>,
    /// Source directory (for diagnostics).
    pub dir: PathBuf,
}

impl RouteInfo {
    /// Canonical pattern key ignoring parameter names, e.g. `users/{}`.
    pub fn pattern_key(&self) -> String {
        if self.segments.is_empty() {
            return "/".to_string();
        }
        let mut out = String::new();
        for seg in &self.segments {
            out.push('/');
            match seg {
                Segment::Static(s) => out.push_str(s),
                Segment::Dynamic(_) => out.push_str("{}"),
                Segment::CatchAll(_) => out.push_str("{...}"),
                Segment::OptionalCatchAll(_) => out.push_str("{...?}"),
            }
        }
        out
    }

    /// Lower-cased pattern key for case-conflict detection.
    pub fn pattern_key_lower(&self) -> String {
        self.pattern_key().to_lowercase()
    }
}

/// Scan result.
#[derive(Debug, Clone)]
pub struct RouteTree {
    /// Canonical routes directory (absolute).
    pub root: PathBuf,
    /// All routes, in scan order.
    pub routes: Vec<RouteInfo>,
    /// Root `not_found.rs`, if present.
    pub not_found: Option<PathBuf>,
    /// Root `guard.rs`, if present.
    pub guard: Option<PathBuf>,
    /// Root page title. Reserved for future use; currently always `None`.
    pub root_title: Option<String>,
    /// Every file seen (for `cargo:rerun-if-changed`).
    pub files: Vec<PathBuf>,
}

/// Parse a folder name into a segment. `None` means transparent group.
fn parse_segment(name: &str) -> Result<Option<Segment>, BuildError> {
    if let Some(inner) = name.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        if inner.is_empty() {
            return Err(BuildError::InvalidName {
                name: name.to_string(),
                reason: "empty group name".into(),
            });
        }
        return Ok(None);
    }
    if let Some(inner) = name
        .strip_prefix("[[...")
        .and_then(|s| s.strip_suffix("]]"))
    {
        check_param(name, inner)?;
        return Ok(Some(Segment::OptionalCatchAll(inner.to_string())));
    }
    if let Some(inner) = name.strip_prefix("[...").and_then(|s| s.strip_suffix(']')) {
        check_param(name, inner)?;
        return Ok(Some(Segment::CatchAll(inner.to_string())));
    }
    if let Some(inner) = name.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        check_param(name, inner)?;
        return Ok(Some(Segment::Dynamic(inner.to_string())));
    }
    if name.contains('[') || name.contains(']') || name.contains('(') || name.contains(')') {
        return Err(BuildError::InvalidName {
            name: name.to_string(),
            reason: "malformed bracket or group syntax".into(),
        });
    }
    if name.is_empty() {
        return Err(BuildError::InvalidName {
            name: name.to_string(),
            reason: "empty folder name".into(),
        });
    }
    Ok(Some(Segment::Static(name.to_string())))
}

fn check_param(folder: &str, param: &str) -> Result<(), BuildError> {
    if param.is_empty()
        || !param.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        || param
            .chars()
            .next()
            .is_some_and(|c| !c.is_ascii_alphabetic() && c != '_')
    {
        return Err(BuildError::InvalidName {
            name: folder.to_string(),
            reason: format!("invalid parameter name `{param}`"),
        });
    }
    Ok(())
}

struct Walker {
    root: PathBuf,
}

impl Walker {
    fn entries_sorted(&self, dir: &Path) -> Result<Vec<PathBuf>, BuildError> {
        let mut out = Vec::new();
        let rd = std::fs::read_dir(dir).map_err(|e| BuildError::Io {
            path: dir.to_path_buf(),
            message: e.to_string(),
        })?;
        for entry in rd {
            let entry = entry.map_err(|e| BuildError::Io {
                path: dir.to_path_buf(),
                message: e.to_string(),
            })?;
            out.push(entry.path());
        }
        out.sort();
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)] // recursive directory walk context
    fn walk(
        &self,
        dir: &Path,
        segments: Vec<Segment>,
        layouts: Vec<LayoutInfo>,
        routes: &mut Vec<RouteInfo>,
        not_found: &mut Option<PathBuf>,
        guard: &mut Option<PathBuf>,
        depth: usize,
        files: &mut Vec<PathBuf>,
    ) -> Result<(), BuildError> {
        if depth > 64 {
            return Err(BuildError::InvalidName {
                name: dir.to_string_lossy().into_owned(),
                reason: "routes tree nested too deeply".into(),
            });
        }
        let entries = self.entries_sorted(dir)?;
        let is_root = dir == self.root.as_path();

        // Local layout.rs wraps this folder and everything below.
        let mut my_layouts = layouts;
        let layout_path = dir.join("layout.rs");
        if layout_path.is_file() {
            self.check_symlink(&layout_path)?;
            files.push(layout_path.clone());
            my_layouts.push(LayoutInfo {
                file: layout_path,
                prefix_segments: segments.clone(),
            });
        }

        let page_path = dir.join("page.rs");
        if page_path.is_file() {
            self.check_symlink(&page_path)?;
            files.push(page_path.clone());
            let title = extract_title(&page_path)?;
            // Duplicate param check.
            let mut seen: HashSet<&str> = HashSet::new();
            for seg in &segments {
                if let Some(p) = seg.param() {
                    if !seen.insert(p) {
                        return Err(BuildError::DuplicateParam {
                            file: page_path.clone(),
                            param: p.to_string(),
                        });
                    }
                }
            }
            routes.push(RouteInfo {
                variant: crate::codegen::variant_name(&segments),
                segments: segments.clone(),
                page_file: page_path,
                layouts: my_layouts.clone(),
                title,
                dir: dir.to_path_buf(),
            });
        }

        if is_root {
            let nf = dir.join("not_found.rs");
            if nf.is_file() {
                self.check_symlink(&nf)?;
                files.push(nf.clone());
                *not_found = Some(nf);
            }
            let g = dir.join("guard.rs");
            if g.is_file() {
                self.check_symlink(&g)?;
                files.push(g.clone());
                *guard = Some(g);
            }
        } else {
            let g = dir.join("guard.rs");
            if g.is_file() {
                return Err(BuildError::InvalidName {
                    name: g.to_string_lossy().into_owned(),
                    reason: "guard.rs is only supported at the routes root".into(),
                });
            }
        }

        for entry in entries {
            let Some(name_os) = entry.file_name() else {
                continue;
            };
            let Some(name) = name_os.to_str().map(|s| s.to_string()) else {
                return Err(BuildError::InvalidName {
                    name: name_os.to_string_lossy().into_owned(),
                    reason: "folder and file names must be valid UTF-8".into(),
                });
            };
            if name.starts_with('_') && !name.starts_with("__") {
                // _private convention: skip entirely (helpers live here).
                // (Underscore-prefixed generated names are not used on disk.)
                continue;
            }
            if entry.is_dir() {
                self.check_symlink(&entry)?;
                match parse_segment(&name)? {
                    None => {
                        // Group folder: transparent for URL, may carry layout.
                        self.walk(
                            &entry,
                            segments.clone(),
                            my_layouts.clone(),
                            routes,
                            not_found,
                            guard,
                            depth + 1,
                            files,
                        )?;
                    }
                    Some(seg) => {
                        // Catch-all must be a leaf: no routable descendants.
                        let mut child_segments = segments.clone();
                        child_segments.push(seg);
                        self.walk(
                            &entry,
                            child_segments,
                            my_layouts.clone(),
                            routes,
                            not_found,
                            guard,
                            depth + 1,
                            files,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    fn check_symlink(&self, path: &Path) -> Result<(), BuildError> {
        let meta = std::fs::symlink_metadata(path).map_err(|e| BuildError::Io {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        if meta.file_type().is_symlink() {
            let canonical = std::fs::canonicalize(path).map_err(|e| BuildError::Io {
                path: path.to_path_buf(),
                message: e.to_string(),
            })?;
            if !canonical.starts_with(&self.root) {
                return Err(BuildError::SymlinkEscape {
                    path: path.to_path_buf(),
                    target: canonical,
                });
            }
        }
        Ok(())
    }
}

/// Scan a routes directory. `routes_dir` may be relative to the current
/// working directory (the consuming crate root during `build.rs`).
pub fn scan(routes_dir: &Path) -> Result<RouteTree, BuildError> {
    let abs_input = if routes_dir.is_absolute() {
        routes_dir.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| BuildError::Io {
                path: routes_dir.to_path_buf(),
                message: e.to_string(),
            })?
            .join(routes_dir)
    };
    let root = std::fs::canonicalize(&abs_input).map_err(|e| BuildError::Io {
        path: abs_input.clone(),
        message: e.to_string(),
    })?;
    if !root.is_dir() {
        return Err(BuildError::Io {
            path: root.clone(),
            message: "routes directory does not exist or is not a directory".into(),
        });
    }
    let walker = Walker { root: root.clone() };
    let mut routes = Vec::new();
    let mut not_found: Option<PathBuf> = None;
    let mut guard: Option<PathBuf> = None;
    let mut files = Vec::new();
    walker.walk(
        &root,
        Vec::new(),
        Vec::new(),
        &mut routes,
        &mut not_found,
        &mut guard,
        0,
        &mut files,
    )?;
    check_conflicts(&routes)?;
    // Deterministic order: by pattern key.
    routes.sort_by_key(|a| a.pattern_key());
    Ok(RouteTree {
        root,
        routes,
        not_found,
        guard,
        root_title: None,
        files,
    })
}

/// Extract a page title declared as `pub const TITLE: &str = "...";`.
/// Titles are read at generation time so generated code can set the
/// window title without reading files at runtime.
fn extract_title(path: &Path) -> Result<Option<String>, BuildError> {
    let malformed = || BuildError::InvalidName {
        name: path.to_string_lossy().into_owned(),
        reason: "malformed TITLE constant".into(),
    };
    let content = std::fs::read_to_string(path).map_err(|e| BuildError::Io {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let Some(start) = content.find("const TITLE") else {
        return Ok(None);
    };
    let rest = &content[start + "const TITLE".len()..];
    let Some(eq) = rest.find('=') else {
        return Err(malformed());
    };
    let mut chars = rest[eq + 1..].trim_start().chars();
    if chars.next() != Some('"') {
        return Err(malformed());
    }
    let mut out = String::new();
    loop {
        match chars.next() {
            None | Some('\n' | '\r') => return Err(malformed()),
            Some('"') => return Ok(Some(out)),
            Some('\\') => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('0') => out.push('\0'),
                Some('u') => {
                    if chars.next() != Some('{') {
                        return Err(malformed());
                    }
                    let mut hex = String::new();
                    loop {
                        match chars.next() {
                            Some('}') => break,
                            Some(c) if c.is_ascii_hexdigit() => hex.push(c),
                            _ => return Err(malformed()),
                        }
                    }
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| malformed())?;
                    out.push(char::from_u32(code).ok_or_else(malformed)?);
                }
                _ => return Err(malformed()),
            },
            Some(c) => out.push(c),
        }
    }
}

fn check_conflicts(routes: &[RouteInfo]) -> Result<(), BuildError> {
    for i in 0..routes.len() {
        for j in (i + 1)..routes.len() {
            let a = &routes[i];
            let b = &routes[j];
            if a.pattern_key() == b.pattern_key() {
                return Err(BuildError::DuplicateRoute {
                    first: a.page_file.clone(),
                    second: b.page_file.clone(),
                    pattern: a.pattern_key(),
                });
            }
            if a.pattern_key_lower() == b.pattern_key_lower() {
                return Err(BuildError::CaseConflict {
                    first: a.page_file.clone(),
                    second: b.page_file.clone(),
                    pattern: a.pattern_key(),
                });
            }
            // Optional catch-all colliding with parent page:
            // /docs/[[...rest]] vs /docs
            if is_optional_child_of(a, b) || is_optional_child_of(b, a) {
                return Err(BuildError::CatchAllConflict {
                    first: a.page_file.clone(),
                    second: b.page_file.clone(),
                    detail: format!(
                        "optional catch-all `{}` collides with parent page `{}`",
                        a.pattern_key(),
                        b.pattern_key()
                    ),
                });
            }
        }
    }
    // Catch-all must be leaf (no page below it).
    for route in routes {
        for (idx, seg) in route.segments.iter().enumerate() {
            if matches!(seg, Segment::CatchAll(_) | Segment::OptionalCatchAll(_))
                && idx + 1 != route.segments.len()
            {
                return Err(BuildError::CatchAllConflict {
                    first: route.page_file.clone(),
                    second: route.page_file.clone(),
                    detail: format!(
                        "catch-all in `{}` must be the last segment",
                        route.pattern_key()
                    ),
                });
            }
        }
    }
    Ok(())
}

fn is_optional_child_of(child: &RouteInfo, parent: &RouteInfo) -> bool {
    // child = parent segments + one OptionalCatchAll
    if child.segments.len() != parent.segments.len() + 1 {
        return false;
    }
    if !matches!(child.segments.last(), Some(Segment::OptionalCatchAll(_))) {
        return false;
    }
    // compare prefix segments structurally (static values equal, param kinds equal)
    for (cs, ps) in child.segments[..child.segments.len() - 1]
        .iter()
        .zip(parent.segments.iter())
    {
        let same = match (cs, ps) {
            (Segment::Static(a), Segment::Static(b)) => a == b,
            (Segment::Dynamic(_), Segment::Dynamic(_)) => true,
            _ => false,
        };
        if !same {
            return false;
        }
    }
    true
}

/// Priority rank tuple for sorting routes in generated `parse`.
pub fn route_priority(route: &RouteInfo) -> (u8, usize) {
    let rank = route
        .segments
        .iter()
        .map(Segment::rank)
        .max()
        .unwrap_or(u8::MAX);
    (rank, route.segments.len())
}

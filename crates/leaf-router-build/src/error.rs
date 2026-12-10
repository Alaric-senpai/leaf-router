//! Typed errors for route scanning and code generation.

use std::fmt;
use std::path::PathBuf;

/// An error reported by the scanner or generator.
///
/// Generated code fails the consuming build with one of these messages
/// (via `compile_error!`-style propagation in `build.rs`) instead of
/// panicking on a malformed route tree.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BuildError {
    /// `state_type` was empty or never set.
    MissingStateType,
    /// `OUT_DIR` was not set (not running under Cargo).
    MissingOutDir,
    /// The routes directory does not exist or cannot be read.
    Io {
        /// The path that failed.
        path: PathBuf,
        /// The OS error message.
        message: String,
    },
    /// A file or directory name is not valid UTF-8 or not a valid segment.
    InvalidName {
        /// The offending name or path.
        name: String,
        /// Why it is invalid.
        reason: String,
    },
    /// A symlink inside the routes tree points outside the routes root.
    SymlinkEscape {
        /// The symlink path.
        path: PathBuf,
        /// The canonical target outside the root.
        target: PathBuf,
    },
    /// Two pages resolve to the same URL pattern.
    DuplicateRoute {
        /// First page file.
        first: PathBuf,
        /// Second page file.
        second: PathBuf,
        /// The conflicting URL pattern.
        pattern: String,
    },
    /// Two pages differ only in the case of a static segment.
    CaseConflict {
        /// First page file.
        first: PathBuf,
        /// Second page file.
        second: PathBuf,
        /// The conflicting URL pattern.
        pattern: String,
    },
    /// An optional catch-all collides with the page at its parent, or a
    /// catch-all has pages below it.
    CatchAllConflict {
        /// The page or directory that conflicts.
        first: PathBuf,
        /// The other page file.
        second: PathBuf,
        /// Detail message.
        detail: String,
    },
    /// A route repeats a parameter name.
    DuplicateParam {
        /// The page file.
        file: PathBuf,
        /// The repeated parameter name.
        param: String,
    },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingStateType => {
                write!(
                    f,
                    "no state_type configured; call .state_type(\"crate::AppState\")"
                )
            }
            Self::MissingOutDir => write!(f, "OUT_DIR is not set; run under Cargo"),
            Self::Io { path, message } => write!(f, "cannot read {}: {message}", path.display()),
            Self::InvalidName { name, reason } => {
                write!(f, "invalid route name {name:?}: {reason}")
            }
            Self::SymlinkEscape { path, target } => write!(
                f,
                "symlink {} escapes the routes root (target {})",
                path.display(),
                target.display()
            ),
            Self::DuplicateRoute {
                first,
                second,
                pattern,
            } => write!(
                f,
                "duplicate route {pattern:?}: {} and {} resolve to the same URL",
                first.display(),
                second.display()
            ),
            Self::CaseConflict {
                first,
                second,
                pattern,
            } => write!(
                f,
                "route conflict {pattern:?}: {} and {} differ only in case",
                first.display(),
                second.display()
            ),
            Self::CatchAllConflict {
                first,
                second,
                detail,
            } => write!(
                f,
                "catch-all conflict: {detail} ({} / {})",
                first.display(),
                second.display()
            ),
            Self::DuplicateParam { file, param } => {
                write!(f, "duplicate parameter {param:?} in {}", file.display())
            }
        }
    }
}

impl std::error::Error for BuildError {}

//! Build-time scanner and code generator for Leaf Router.
//!
//! Used from an app's `build.rs`:
//!
//! ```no_run
//! leaf_router_build::Builder::new()
//!     .routes_dir("src/routes")
//!     .state_type("crate::AppState")
//!     .build()
//!     .expect("route generation failed");
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Code generation from a scanned tree.
pub mod codegen;
/// Build errors.
pub mod error;
/// Routes directory scanner.
pub mod scanner;

pub use error::BuildError;
pub use scanner::{RouteInfo, RouteTree, Segment};

use std::path::{Path, PathBuf};

/// Builder for route generation, used from an app's `build.rs`.
#[derive(Debug, Clone)]
pub struct Builder {
    routes_dir: PathBuf,
    state_type: String,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    /// Create a builder with defaults: `src/routes`, no state type yet.
    pub fn new() -> Self {
        Self {
            routes_dir: PathBuf::from("src/routes"),
            state_type: String::new(),
        }
    }

    /// Set the routes directory (relative to the crate root, or absolute).
    pub fn routes_dir(mut self, dir: impl AsRef<Path>) -> Self {
        self.routes_dir = dir.as_ref().to_path_buf();
        self
    }

    /// Set the app state type path, e.g. `crate::AppState`.
    pub fn state_type(mut self, state_type: impl Into<String>) -> Self {
        self.state_type = state_type.into();
        self
    }

    /// Scan the routes directory without generating code.
    pub fn scan(&self) -> Result<RouteTree, BuildError> {
        scanner::scan(&self.routes_dir)
    }

    /// Scan, generate `leaf_routes.rs` into `OUT_DIR`, and emit
    /// `cargo:rerun-if-changed` directives. Returns the output path.
    pub fn build(self) -> Result<PathBuf, BuildError> {
        if self.state_type.trim().is_empty() {
            return Err(BuildError::MissingStateType);
        }
        let out_dir = std::env::var_os("OUT_DIR")
            .map(PathBuf::from)
            .ok_or(BuildError::MissingOutDir)?;
        let tree = scanner::scan(&self.routes_dir)?;
        let source = codegen::generate(&tree, &self.state_type)?;
        let out_path = out_dir.join("leaf_routes.rs");
        std::fs::write(&out_path, source).map_err(|e| BuildError::Io {
            path: out_path.clone(),
            message: e.to_string(),
        })?;
        println!("cargo:rerun-if-changed={}", tree.root.display());
        for file in &tree.files {
            println!("cargo:rerun-if-changed={}", file.display());
        }
        Ok(out_path)
    }
}

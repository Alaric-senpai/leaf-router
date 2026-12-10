#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Compile-time route scanner and code generator.
//!
//! Used from the application's `build.rs`. It never depends on CPUI and only
//! uses `std::fs`; route files become Rust code in the app's `OUT_DIR`.

/// Placeholder for the `Builder` API introduced in Phase 1.
pub struct Builder;

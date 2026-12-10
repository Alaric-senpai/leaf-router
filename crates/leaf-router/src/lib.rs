#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Core router types, independent of any UI framework.
//!
//! This crate has zero dependencies and never depends on CPUI (D-002).
//! Route tables are generated at compile time by `leaf-router-build`; nothing
//! here reads the filesystem at runtime.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! CPUI adapter: `Link`, render glue and the version-compatibility layer.
//!
//! All CPUI calls live in [`compat`]; no other module may call a CPUI API
//! directly (D-005). Future versions are absorbed by inherent-method
//! shadowing before version-gated `cfg` is considered.

pub mod compat;

pub use compat::Ui;

//! Typed errors for path and location handling.
//!
//! Hand-written (no `thiserror`) to keep the core crate dependency-free.
//! Variants are `#[non_exhaustive]` so new failure kinds can be added
//! without breaking downstream matches.

use std::fmt;

/// Errors produced when parsing or normalising untrusted paths.
///
/// ```
/// use leaf_router::{Location, RouteError};
/// let err = Location::parse("/../secret").unwrap_err();
/// assert!(matches!(err, RouteError::InvalidSegment(_)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RouteError {
    /// A path segment was empty after decoding, `.`/`..`, or contained a
    /// decoded slash, backslash, or control character.
    InvalidSegment(String),
    /// Percent-encoding was malformed or did not decode to valid UTF-8.
    InvalidEncoding(String),
    /// The path exceeded [`crate::MAX_PATH_BYTES`].
    PathTooLong,
    /// The path had more than [`crate::MAX_SEGMENTS`] segments.
    TooManySegments,
    /// The query string exceeded [`crate::MAX_SEARCH_BYTES`].
    SearchTooLong,
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouteError::InvalidSegment(seg) => write!(f, "invalid path segment: {seg:?}"),
            RouteError::InvalidEncoding(seg) => write!(f, "invalid percent-encoding: {seg:?}"),
            RouteError::PathTooLong => write!(f, "path exceeds maximum length"),
            RouteError::TooManySegments => write!(f, "path has too many segments"),
            RouteError::SearchTooLong => write!(f, "query string exceeds maximum length"),
        }
    }
}

impl std::error::Error for RouteError {}

//! The route abstraction implemented by generated code.

use crate::location::Location;
use crate::params::ParamMap;

/// A route type produced by the file-based router code generator.
///
/// Implementations are owned enums: dynamic parameters live inside the
/// variant as owned strings, so matching allocates only on navigation.
pub trait Route: Clone + Eq + std::fmt::Debug {
    /// Parses a normalized location into a route. Unmatched paths must
    /// produce the `not_found` route rather than failing.
    fn parse(location: &Location) -> Self;

    /// The canonical URL path for this route (no search or hash).
    fn path(&self) -> String;

    /// The route rendered when nothing matches.
    fn not_found() -> Self;

    /// A link target for this route. Defaults to [`Route::path`].
    fn href(&self) -> String {
        self.path()
    }

    /// The parameters captured by this route value, for hooks.
    fn param_map(&self) -> ParamMap {
        ParamMap::default()
    }
}

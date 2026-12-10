//! Queued navigation intents.
//!
//! Pages receive `&mut Nav` during render and queue an intent; the
//! router applies it once after render. Within one frame the last
//! intent wins, applying is idempotent, and a second `ui` run in the
//! same frame cannot double-push.

use crate::error::RouteError;
use crate::location::Location;
use crate::route::Route;

/// A pending navigation intent (internal to [`Nav`]).
#[derive(Debug, Clone)]
pub(crate) enum Intent {
    /// Push a location, truncating forward history.
    Push(Location),
    /// Replace the current history entry.
    Replace(Location),
    /// Move back one entry.
    Back,
    /// Move forward one entry.
    Forward,
    /// Remount the current route (bump generation only).
    Refresh,
    /// Redirect to a location (guard runs on the target).
    Redirect(Location),
    /// Navigate to the not-found route.
    NotFound,
}

/// A queue holding at most one pending intent: the last one queued.
#[derive(Debug, Clone, Default)]
pub struct Nav {
    pending: Option<Intent>,
}

impl Nav {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self { pending: None }
    }

    /// Queues a push to `path` (may include `?search` and `#hash`).
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn push_path(&mut self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        self.pending = Some(Intent::Push(location));
        Ok(())
    }

    /// Queues a push to a typed route.
    pub fn push<R: Route>(&mut self, route: &R) {
        if let Ok(location) = Location::parse(&route.path()) {
            self.pending = Some(Intent::Push(location));
        }
    }

    /// Queues replacing the current entry via a path string.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn replace_path(&mut self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        self.pending = Some(Intent::Replace(location));
        Ok(())
    }

    /// Queues replacing the current entry with a location.
    pub fn replace(&mut self, location: Location) {
        self.pending = Some(Intent::Replace(location));
    }

    /// Queues a push to an already-parsed location.
    pub fn push_location(&mut self, location: Location) {
        self.pending = Some(Intent::Push(location));
    }

    /// Queues moving back one history entry.
    pub fn back(&mut self) {
        self.pending = Some(Intent::Back);
    }

    /// Queues moving forward one history entry.
    pub fn forward(&mut self) {
        self.pending = Some(Intent::Forward);
    }

    /// Queues a refresh: remount the current route's state.
    pub fn refresh(&mut self) {
        self.pending = Some(Intent::Refresh);
    }

    /// Queues a redirect to `location`; the guard runs on the target.
    pub fn redirect(&mut self, location: Location) {
        self.pending = Some(Intent::Redirect(location));
    }

    /// Queues navigation to the not-found route.
    pub fn not_found(&mut self) {
        self.pending = Some(Intent::NotFound);
    }

    /// Whether an intent is queued.
    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Discards any queued intent.
    pub fn clear(&mut self) {
        self.pending = None;
    }

    /// Takes the queued intent, leaving the queue empty.
    pub(crate) fn take(&mut self) -> Option<Intent> {
        self.pending.take()
    }
}

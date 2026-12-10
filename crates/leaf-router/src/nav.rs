//! Queued navigation intents.
//!
//! Pages receive `&Nav` during render and queue an intent; the router
//! applies it once after render. Within one frame the last intent
//! wins, applying is idempotent, and a second `ui` run in the same
//! frame cannot double-push.
//!
//! The pending intent lives behind interior mutability, so one queue
//! can be shared by reference between the page being rendered, links,
//! and hooks for the whole frame. Queueing methods therefore take
//! `&self`; wrap the queue in an `Rc` when it must outlive one call.

use std::cell::RefCell;

use crate::error::RouteError;
use crate::location::Location;
use crate::route::Route;

/// A pending navigation intent (internal to [`Nav`]).
#[derive(Debug, Clone)]
pub(crate) enum Intent {
    /// Push a location, truncating forward history. The flag carries
    /// route state across the navigation.
    Push(Location, bool),
    /// Replace the current history entry.
    Replace(Location, bool),
    /// Move back one entry.
    Back,
    /// Move forward one entry.
    Forward,
    /// Remount the current route (bump generation only).
    Refresh,
    /// Redirect to a location (guard runs on the target).
    Redirect(Location, bool),
    /// Navigate to the not-found route.
    NotFound,
    /// Open a location in a new window. The application consumes this
    /// with [`Nav::take_new_window_location`] and opens the window
    /// itself; [`crate::Router::apply`] treats it as a no-op.
    OpenNewWindow(Location),
}

/// A queue holding at most one pending intent: the last one queued.
///
/// Queueing replaces any intent queued earlier in the same frame.
#[derive(Debug, Clone, Default)]
pub struct Nav {
    pending: RefCell<Option<Intent>>,
}

impl Nav {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self {
            pending: RefCell::new(None),
        }
    }

    /// Queues a push to `path` (may include `?search` and `#hash`).
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn push_path(&self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        *self.pending.borrow_mut() = Some(Intent::Push(location, false));
        Ok(())
    }

    /// Queues a push to a typed route.
    pub fn push<R: Route>(&self, route: &R) {
        if let Ok(location) = Location::parse(&route.path()) {
            *self.pending.borrow_mut() = Some(Intent::Push(location, false));
        }
    }

    /// Queues a push to `path`, carrying route state to the new route.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn push_path_keep_state(&self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        *self.pending.borrow_mut() = Some(Intent::Push(location, true));
        Ok(())
    }

    /// Queues a push to a typed route, carrying route state over.
    pub fn push_keep_state<R: Route>(&self, route: &R) {
        if let Ok(location) = Location::parse(&route.path()) {
            *self.pending.borrow_mut() = Some(Intent::Push(location, true));
        }
    }

    /// Queues replacing the current entry via a path string.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn replace_path(&self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        *self.pending.borrow_mut() = Some(Intent::Replace(location, false));
        Ok(())
    }

    /// Queues a replacement, carrying route state to the new route.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn replace_path_keep_state(&self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        *self.pending.borrow_mut() = Some(Intent::Replace(location, true));
        Ok(())
    }

    /// Queues replacing the current entry with a location.
    pub fn replace(&self, location: Location) {
        *self.pending.borrow_mut() = Some(Intent::Replace(location, false));
    }

    /// Queues a push to an already-parsed location.
    pub fn push_location(&self, location: Location) {
        *self.pending.borrow_mut() = Some(Intent::Push(location, false));
    }

    /// Queues moving back one history entry.
    pub fn back(&self) {
        *self.pending.borrow_mut() = Some(Intent::Back);
    }

    /// Queues moving forward one history entry.
    pub fn forward(&self) {
        *self.pending.borrow_mut() = Some(Intent::Forward);
    }

    /// Queues remounting the current route.
    pub fn refresh(&self) {
        *self.pending.borrow_mut() = Some(Intent::Refresh);
    }

    /// Queues a redirect to `location`; the guard runs on the target.
    pub fn redirect(&self, location: Location) {
        *self.pending.borrow_mut() = Some(Intent::Redirect(location, false));
    }

    /// Queues navigation to the not-found route.
    pub fn not_found(&self) {
        *self.pending.borrow_mut() = Some(Intent::NotFound);
    }

    /// Queues opening `location` in a new window instead of navigating
    /// the current one. Consume it after render with
    /// [`Nav::take_new_window_location`]; on platforms with a single
    /// window the request is ignored by the windowing system.
    pub fn open_new_window(&self, location: Location) {
        *self.pending.borrow_mut() = Some(Intent::OpenNewWindow(location));
    }

    /// Queues opening `path` in a new window.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn open_new_window_path(&self, path: &str) -> Result<(), RouteError> {
        let location = Location::parse(path)?;
        *self.pending.borrow_mut() = Some(Intent::OpenNewWindow(location));
        Ok(())
    }

    /// Takes a queued new-window request, leaving any other queued
    /// intent in place for [`crate::Router::apply`]. Returns `None`
    /// when the pending intent is not a new-window request.
    pub fn take_new_window_location(&self) -> Option<Location> {
        let mut pending = self.pending.borrow_mut();
        match pending.take() {
            Some(Intent::OpenNewWindow(location)) => Some(location),
            other => {
                *pending = other;
                None
            }
        }
    }

    /// Whether an intent is queued.
    pub fn has_pending(&self) -> bool {
        self.pending.borrow().is_some()
    }

    /// Discards any queued intent.
    pub fn clear(&self) {
        *self.pending.borrow_mut() = None;
    }

    /// Takes the queued intent, leaving the queue empty.
    pub(crate) fn take(&self) -> Option<Intent> {
        self.pending.borrow_mut().take()
    }
}

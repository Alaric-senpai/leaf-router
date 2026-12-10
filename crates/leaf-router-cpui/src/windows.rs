//! One router per window.
//!
//! CPUI builds every open window through the same `App`, so an
//! application serving several windows keeps one
//! [`leaf_router::Router`] per window. [`WindowRouters`] owns that
//! map: it creates a window's router on its first frame, remembers
//! the route a new window should start on, and opens new windows on
//! request. On platforms with a single window (such as iOS and
//! Android), open requests are ignored by CPUI and the initial route
//! simply never takes effect.

use std::collections::HashMap;

use leaf_router::{Nav, Route, Router};

use crate::compat::{Ui, Window};

/// Routers keyed by window identity.
///
/// Each frame, fetch the current window's router with
/// [`WindowRouters::router_for`], render with it, then consume any
/// queued new-window request with
/// [`WindowRouters::open_queued`] before applying navigation:
///
/// ```text
/// let router = self.routers.router_for(ui, || Route::Home);
/// // render + queue intents...
/// self.routers.open_queued(ui, &mut nav);
/// router.apply_without_guard(&mut nav);
/// ```
#[derive(Debug)]
pub struct WindowRouters<R: Route> {
    routers: HashMap<Window, Router<R>>,
    pending: HashMap<Window, R>,
    counter: u64,
}

impl<R: Route> WindowRouters<R> {
    /// Creates an empty set of window routers.
    pub fn new() -> Self {
        Self {
            routers: HashMap::new(),
            pending: HashMap::new(),
            counter: 0,
        }
    }

    /// Returns the router for the window being built, creating it on
    /// first use. A route queued by [`WindowRouters::open_in_new_window`]
    /// becomes the new window's initial route; otherwise `initial`
    /// supplies it. Later calls return the existing router and ignore
    /// `initial`.
    pub fn router_for(&mut self, ui: &Ui<'_>, initial: impl FnOnce() -> R) -> &mut Router<R> {
        let window = crate::compat::current_window(ui);
        if !self.routers.contains_key(&window) {
            let route = self.pending.remove(&window).unwrap_or_else(initial);
            self.routers.insert(window, Router::new(route));
        }
        self.routers.get_mut(&window).expect("just ensured")
    }

    /// Opens a new window showing `route`. The window's router is
    /// created from `route` when the window draws its first frame;
    /// the current window's navigation is unchanged. No-op where the
    /// platform allows only one window.
    pub fn open_in_new_window(&mut self, ui: &mut Ui<'_>, route: R) {
        self.counter += 1;
        let window = Window::named(("leaf-router-window", self.counter));
        self.pending.insert(window, route.clone());
        crate::compat::open_window(ui, window, &route.path());
    }

    /// Consumes a queued new-window request (for example from a
    /// [`Link`](crate::Link) with `.new_window()`) and opens it.
    /// Returns `true` when a request was consumed.
    pub fn open_queued(&mut self, ui: &mut Ui<'_>, nav: &mut Nav) -> bool {
        match nav.take_new_window_location() {
            Some(location) => {
                let route = R::parse(&location);
                self.open_in_new_window(ui, route);
                true
            }
            None => false,
        }
    }

    /// Returns the number of windows with a router so far.
    pub fn window_count(&self) -> usize {
        self.routers.len()
    }

    /// Returns the number of opened windows whose router has not been
    /// created yet (their first frame has not been built).
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Returns whether no window has a router yet.
    pub fn is_empty(&self) -> bool {
        self.routers.is_empty()
    }
}

impl<R: Route> Default for WindowRouters<R> {
    fn default() -> Self {
        Self::new()
    }
}

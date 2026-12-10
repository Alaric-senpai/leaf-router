//! The [`Router`]: owns history, the current route, and a generation
//! counter. Applies queued [`Nav`] intents once per frame.

use crate::error::RouteError;
use crate::history::History;
use crate::location::Location;
use crate::nav::{Intent, Nav};
use crate::route::Route;

/// Maximum guard redirect hops before falling back to not-found.
pub const MAX_GUARD_REDIRECTS: usize = 8;

/// The outcome of a guard check for a proposed location.
#[derive(Debug, Clone)]
pub enum GuardDecision {
    /// Allow the navigation.
    Allow,
    /// Redirect to this location instead (the guard runs again).
    Redirect(Location),
}

/// Owns navigation state for one window.
#[derive(Debug, Clone)]
pub struct Router<R: Route> {
    history: History,
    route: R,
    generation: u64,
}

impl<R: Route> Router<R> {
    /// Creates a router positioned at `route`.
    pub fn new(route: R) -> Self {
        let location = Location::parse(&route.path()).unwrap_or_default();
        Self {
            history: History::with_capacity(location, 100),
            route,
            generation: 0,
        }
    }

    /// Creates a router from an untrusted path string (CLI args, deep
    /// links). Unknown paths land on the not-found route.
    ///
    /// # Errors
    /// Returns [`RouteError`] if the path fails to parse.
    pub fn from_path(path: &str) -> Result<Self, RouteError> {
        let location = Location::parse(path)?;
        let route = R::parse(&location);
        Ok(Self {
            history: History::with_capacity(location, 100),
            route,
            generation: 0,
        })
    }

    /// The current route.
    pub fn route(&self) -> &R {
        &self.route
    }

    /// The current location.
    pub fn location(&self) -> &Location {
        self.history.current()
    }

    /// Monotonic counter bumped on every applied navigation/refresh.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether history allows moving back.
    pub fn can_go_back(&self) -> bool {
        self.history.can_go_back()
    }

    /// Whether history allows moving forward.
    pub fn can_go_forward(&self) -> bool {
        self.history.can_go_forward()
    }

    /// The underlying history (read access).
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Mutable history access for persistence restore etc.
    pub fn history_mut(&mut self) -> &mut History {
        &mut self.history
    }

    /// Applies a queued intent with no guard (always allow).
    pub fn apply_without_guard(&mut self, nav: &mut Nav) -> bool {
        self.apply(nav, |_| GuardDecision::Allow)
    }

    /// Applies the queued intent, if any, running `guard` on the
    /// target. Returns true when navigation state changed.
    ///
    /// Last intent wins (enforced by [`Nav`]); pushing the current
    /// URL is ignored; the queue is drained either way, so applying
    /// twice (double `ui` run) is a no-op the second time.
    pub fn apply(
        &mut self,
        nav: &mut Nav,
        mut guard: impl FnMut(&Location) -> GuardDecision,
    ) -> bool {
        let Some(intent) = nav.take() else {
            return false;
        };
        match intent {
            Intent::Refresh => {
                self.generation += 1;
                true
            }
            Intent::Back => {
                if !self.history.can_go_back() {
                    return false;
                }
                let target = self.history.entries()[self.history.index() - 1].clone();
                match self.resolve(&target, &mut guard) {
                    Resolution::Go(location) => {
                        if location == target {
                            self.history.back();
                        } else {
                            self.history.push(location.clone());
                        }
                        self.commit(location);
                    }
                    Resolution::NotFound => return self.apply_not_found(),
                }
                true
            }
            Intent::Forward => {
                if !self.history.can_go_forward() {
                    return false;
                }
                let target = self.history.entries()[self.history.index() + 1].clone();
                match self.resolve(&target, &mut guard) {
                    Resolution::Go(location) => {
                        if location == target {
                            self.history.forward();
                        } else {
                            self.history.push(location.clone());
                        }
                        self.commit(location);
                    }
                    Resolution::NotFound => return self.apply_not_found(),
                }
                true
            }
            Intent::Push(target) | Intent::Redirect(target) => {
                if target == *self.location() {
                    return false;
                }
                match self.resolve(&target, &mut guard) {
                    Resolution::Go(location) => {
                        if location == *self.location() {
                            return false;
                        }
                        self.history.push(location.clone());
                        self.commit(location);
                    }
                    Resolution::NotFound => return self.apply_not_found(),
                }
                true
            }
            Intent::Replace(target) => {
                match self.resolve(&target, &mut guard) {
                    Resolution::Go(location) => {
                        self.history.replace(location.clone());
                        self.commit(location);
                    }
                    Resolution::NotFound => return self.apply_not_found(),
                }
                true
            }
            Intent::NotFound => self.apply_not_found(),
        }
    }

    fn commit(&mut self, location: Location) {
        self.route = R::parse(&location);
        self.generation += 1;
    }

    fn apply_not_found(&mut self) -> bool {
        let location = Location::parse("/404").unwrap_or_default();
        if *self.location() == location {
            self.route = R::not_found();
            return false;
        }
        self.history.push(location);
        self.route = R::not_found();
        self.generation += 1;
        true
    }

    fn resolve(
        &self,
        target: &Location,
        guard: &mut impl FnMut(&Location) -> GuardDecision,
    ) -> Resolution {
        let mut current = target.clone();
        for _ in 0..MAX_GUARD_REDIRECTS {
            match guard(&current) {
                GuardDecision::Allow => return Resolution::Go(current),
                GuardDecision::Redirect(next) => {
                    if next == current {
                        return Resolution::NotFound;
                    }
                    current = next;
                }
            }
        }
        // Even after the hop budget, one final allow check is honoured
        // only if it settles; a still-redirecting guard is a loop.
        match guard(&current) {
            GuardDecision::Allow => Resolution::Go(current),
            GuardDecision::Redirect(_) => Resolution::NotFound,
        }
    }
}

enum Resolution {
    Go(Location),
    NotFound,
}

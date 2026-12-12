//! Scoped state handles owned by the router.
//!
//! Route state is scoped to the current location, so it is created on
//! first use and discarded when navigation moves to a different route
//! or parameters. Layout state is scoped by an explicit key chosen by
//! the application, so it survives route changes for as long as the
//! layout stays mounted. The router only stores the handles returned
//! here; application state remains owned by the application.

use std::any::{Any, TypeId};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::rc::Rc;

/// A shared handle to a scoped value.
///
/// Cloning a handle shares the same underlying value. Handles compare
/// by identity with [`State::inner`] when callers need to know whether
/// two lookups returned the same storage.
#[derive(Debug, Clone)]
pub struct State<T> {
    inner: Rc<RefCell<T>>,
}

impl<T> State<T> {
    /// Creates a handle to a new value.
    pub fn new(value: T) -> Self {
        Self {
            inner: Rc::new(RefCell::new(value)),
        }
    }

    /// Borrows the value.
    pub fn borrow(&self) -> Ref<'_, T> {
        self.inner.borrow()
    }

    /// Borrows the value mutably.
    pub fn borrow_mut(&self) -> RefMut<'_, T> {
        self.inner.borrow_mut()
    }

    /// Replaces the value.
    pub fn set(&self, value: T) {
        *self.inner.borrow_mut() = value;
    }

    /// Returns the shared storage behind this handle.
    pub fn inner(&self) -> &Rc<RefCell<T>> {
        &self.inner
    }
}

fn route_scope(path: &str) -> String {
    format!("route:{path}")
}

fn layout_scope(scope: &str) -> String {
    format!("layout:{scope}")
}

/// Storage for every scoped state handle created through a router.
///
/// Entries are keyed by scope and value type, so the same scope can
/// hold independent values of different types. The store is shared
/// behind an [`Rc`] so handles can be created during rendering, when
/// the router itself is only borrowed for reading.
#[derive(Debug, Default)]
pub struct StateStore {
    entries: RefCell<HashMap<(String, TypeId), Rc<dyn Any>>>,
}

impl StateStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn get_or<T: Clone + 'static>(&self, scope: String, init: impl FnOnce() -> T) -> State<T> {
        let key = (scope, TypeId::of::<T>());
        let mut entries = self.entries.borrow_mut();
        if let Some(existing) = entries.get(&key) {
            if let Some(handle) = existing.downcast_ref::<Rc<RefCell<T>>>() {
                return State {
                    inner: Rc::clone(handle),
                };
            }
        }
        let state = State::new(init());
        entries.insert(key, Rc::new(Rc::clone(&state.inner)) as Rc<dyn Any>);
        state
    }

    /// Returns the route-scoped state stored for `path`, creating it with
    /// `init` on first use.
    ///
    /// Rendering code uses this through the navigation hooks; the router
    /// discards the entry when navigation leaves `path`.
    pub fn get_or_route<T: Clone + 'static>(
        &self,
        path: &str,
        init: impl FnOnce() -> T,
    ) -> State<T> {
        self.get_or(route_scope(path), init)
    }

    /// Returns the layout-scoped state stored for `scope`, creating it with
    /// `init` on first use.
    ///
    /// Layout state persists until its scope is released with
    /// [`Router::retain_layout_scopes`][crate::Router::retain_layout_scopes].
    pub fn get_or_layout<T: Clone + 'static>(
        &self,
        scope: &str,
        init: impl FnOnce() -> T,
    ) -> State<T> {
        self.get_or(layout_scope(scope), init)
    }

    /// Discards every route entry stored for `path`.
    pub(crate) fn clear_route(&self, path: &str) {
        let scope = route_scope(path);
        self.entries
            .borrow_mut()
            .retain(|(key, _), _| *key != scope);
    }

    /// Discards route entries except those stored for `path`.
    ///
    /// Layout entries are always kept here; their lifetime is managed
    /// separately with [`StateStore::retain_layout_scopes`].
    pub(crate) fn prune_route_except(&self, path: &str) {
        let keep = route_scope(path);
        self.entries
            .borrow_mut()
            .retain(|(key, _), _| *key == keep || key.starts_with("layout:"));
    }

    /// Moves route entries from `old` to `new`, replacing any entries
    /// already stored for `new`.
    pub(crate) fn migrate_route(&self, old: &str, new: &str) {
        if old == new {
            return;
        }
        let from = route_scope(old);
        let to = route_scope(new);
        let mut entries = self.entries.borrow_mut();
        let moved: Vec<((String, TypeId), Rc<dyn Any>)> = entries
            .iter()
            .filter(|((key, _), _)| *key == from)
            .map(|((_, ty), value)| ((to.clone(), *ty), Rc::clone(value)))
            .collect();
        entries.retain(|(key, _), _| *key != from && *key != to);
        entries.extend(moved);
    }

    /// Discards layout entries whose scope is not in `scopes`.
    pub(crate) fn retain_layout_scopes(&self, scopes: &[String]) {
        self.entries
            .borrow_mut()
            .retain(|(key, _), _| match key.strip_prefix("layout:") {
                Some(scope) => scopes.iter().any(|retained| retained == scope),
                None => true,
            });
    }
}

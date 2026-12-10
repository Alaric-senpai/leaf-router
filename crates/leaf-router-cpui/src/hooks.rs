//! Rendering hooks for reading router state during a frame.
//!
//! Hooks are installed for the duration of rendering with [`with_scope`].
//! Outside a scope every hook returns `None`, so components can be rendered
//! (for example in tests) with or without a router present.
//!
//! Typical application glue, once per frame:
//!
//! ```text
//! let nav = Rc::new(RefCell::new(Nav::new()));
//! with_scope(&self.router, nav.clone(), || {
//!     render(self.router.route(), &mut self.state, ui, &mut nav.borrow_mut());
//! });
//! self.router.apply_without_guard(&mut nav.borrow_mut());
//! ```
//!
//! Storing the navigation queue in application state and reusing it across
//! frames keeps steady frames free of allocations.
//!
//! The scope is thread-local because rendering is single-threaded in
//! immediate-mode interfaces; no unsafe code is involved. Values are
//! returned as owned snapshots because a borrow cannot outlive the scope.

use std::cell::RefCell;
use std::rc::Rc;

use leaf_router::{Nav, ParamMap, Route, Router, SearchParams, State, StateStore};

thread_local! {
    static CURRENT: RefCell<Option<Rc<HookData>>> = const { RefCell::new(None) };
    static CURRENT_NAV: RefCell<Option<Rc<RefCell<Nav>>>> = const { RefCell::new(None) };
    static CACHE: RefCell<Option<Rc<HookData>>> = const { RefCell::new(None) };
}

/// Snapshot of the router state made available to hooks for one frame.
pub(crate) struct HookData {
    pathname: String,
    params: ParamMap,
    search: SearchParams,
    segments: Vec<String>,
    generation: u64,
    can_go_back: bool,
    can_go_forward: bool,
    store: Rc<StateStore>,
}

impl HookData {
    pub(crate) fn pathname(&self) -> &str {
        &self.pathname
    }
}

/// Restores the previous scope when dropped, including on panic unwind.
struct ScopeGuard {
    previous: Option<Rc<HookData>>,
    previous_nav: Option<Rc<RefCell<Nav>>>,
}

impl Drop for ScopeGuard {
    fn drop(&mut self) {
        let previous = self.previous.take();
        let previous_nav = self.previous_nav.take();
        CURRENT.with(|current| {
            *current.borrow_mut() = previous;
        });
        CURRENT_NAV.with(|current| {
            *current.borrow_mut() = previous_nav;
        });
    }
}

fn current() -> Option<Rc<HookData>> {
    CURRENT.with(|current| current.borrow().clone())
}

/// Runs `f` with access to the current snapshot, without cloning values
/// out of it.
pub(crate) fn with_current<R>(f: impl FnOnce(&HookData) -> R) -> Option<R> {
    let data = current()?;
    Some(f(&data))
}

/// Returns the shared navigation queue for the current scope, if any.
///
/// Widgets rendered inside a scope use this to queue navigation without
/// taking an explicit navigation parameter.
pub(crate) fn current_nav() -> Option<Rc<RefCell<Nav>>> {
    CURRENT_NAV.with(|current| current.borrow().clone())
}

/// Returns the snapshot for `router`, reusing the cached snapshot when the
/// router state it describes has not changed.
///
/// A hit is checked without allocating: the generation, pathname, history
/// flags, search parameters, and store identity determine the remaining
/// snapshot fields through the router's invariants, because the generation
/// advances on every applied navigation. Reuse keeps steady frames free
/// of allocations; a snapshot is rebuilt only after navigation.
fn snapshot<R: Route>(router: &Router<R>) -> Rc<HookData> {
    let store = router.state_store();
    let location = router.location();
    let hit = CACHE.with(|cache| {
        cache.borrow().as_ref().is_some_and(|cached| {
            cached.generation == router.generation()
                && cached.pathname == location.path()
                && cached.can_go_back == router.can_go_back()
                && cached.can_go_forward == router.can_go_forward()
                && Rc::ptr_eq(&cached.store, &store)
                && cached.search == *location.search_params()
        })
    });
    if hit {
        return CACHE.with(|cache| cache.borrow().clone().expect("cache checked above"));
    }
    let fresh = Rc::new(HookData {
        pathname: location.path().to_owned(),
        params: router.route().param_map(),
        search: location.search_params().clone(),
        segments: location
            .segments()
            .into_iter()
            .map(ToOwned::to_owned)
            .collect(),
        generation: router.generation(),
        can_go_back: router.can_go_back(),
        can_go_forward: router.can_go_forward(),
        store,
    });
    CACHE.with(|cache| {
        *cache.borrow_mut() = Some(fresh.clone());
    });
    fresh
}

/// Runs `f` with rendering hooks installed for `router` and `nav`.
///
/// The previous scope, if any, is restored afterwards, so scopes may nest.
/// Navigation queued through the hooks lands in the shared `nav`, which the
/// caller applies after rendering with the router.
pub fn with_scope<R: Route, T>(
    router: &Router<R>,
    nav: Rc<RefCell<Nav>>,
    f: impl FnOnce() -> T,
) -> T {
    let previous = CURRENT.with(|current| current.borrow_mut().take());
    let previous_nav = CURRENT_NAV.with(|current| current.borrow_mut().take());
    let data = snapshot(router);
    CURRENT.with(|current| {
        *current.borrow_mut() = Some(data);
    });
    CURRENT_NAV.with(|current| {
        *current.borrow_mut() = Some(nav);
    });
    let _guard = ScopeGuard {
        previous,
        previous_nav,
    };
    f()
}

/// Handle to the current router, returned by [`use_router`].
///
/// Read accessors return the snapshot taken when the scope was installed.
/// Queue methods delegate to the shared navigation queue for this frame.
#[derive(Clone)]
pub struct RouterHandle {
    data: Rc<HookData>,
    nav: Rc<RefCell<Nav>>,
}

impl RouterHandle {
    /// The current pathname, for example `"/users/42"`.
    pub fn pathname(&self) -> &str {
        &self.data.pathname
    }

    /// The router generation: incremented on every applied navigation.
    pub fn generation(&self) -> u64 {
        self.data.generation
    }

    /// Whether history has an entry behind the current one.
    pub fn can_go_back(&self) -> bool {
        self.data.can_go_back
    }

    /// Whether history has an entry ahead of the current one.
    pub fn can_go_forward(&self) -> bool {
        self.data.can_go_forward
    }

    /// The route parameters of the current route.
    pub fn params(&self) -> ParamMap {
        self.data.params.clone()
    }

    /// The search parameters of the current location.
    pub fn search_params(&self) -> SearchParams {
        self.data.search.clone()
    }

    /// The path segments of the current location.
    pub fn segments(&self) -> Vec<String> {
        self.data.segments.clone()
    }

    /// Queues a navigation to `path` (see `leaf_router::Nav::push_path`).
    pub fn push_path(&self, path: &str) -> Result<(), leaf_router::RouteError> {
        self.nav.borrow_mut().push_path(path)
    }

    /// Queues a navigation to a typed route.
    pub fn push<R: Route>(&self, route: &R) {
        self.nav.borrow_mut().push(route);
    }

    /// Queues replacing the current history entry with `path`.
    pub fn replace_path(&self, path: &str) -> Result<(), leaf_router::RouteError> {
        self.nav.borrow_mut().replace_path(path)
    }

    /// Queues moving one entry back in history.
    pub fn back(&self) {
        self.nav.borrow_mut().back();
    }

    /// Queues moving one entry forward in history.
    pub fn forward(&self) {
        self.nav.borrow_mut().forward();
    }

    /// Queues remounting the current route.
    pub fn refresh(&self) {
        self.nav.borrow_mut().refresh();
    }

    /// Queues rendering the not-found route.
    pub fn not_found(&self) {
        self.nav.borrow_mut().not_found();
    }
}

/// Returns a handle to the current router, or `None` outside a scope.
pub fn use_router() -> Option<RouterHandle> {
    let data = current()?;
    let nav = current_nav()?;
    Some(RouterHandle { data, nav })
}

/// Returns the current pathname, or `None` outside a scope.
pub fn use_pathname() -> Option<String> {
    current().map(|data| data.pathname.clone())
}

/// Returns the current route parameters, or `None` outside a scope.
pub fn use_params() -> Option<ParamMap> {
    current().map(|data| data.params.clone())
}

/// Returns the current search parameters, or `None` outside a scope.
pub fn use_search_params() -> Option<SearchParams> {
    current().map(|data| data.search.clone())
}

/// Returns the first segment of the current path, or `None` outside a
/// scope or at the root path.
pub fn use_selected_layout_segment() -> Option<String> {
    current().and_then(|data| data.segments.first().cloned())
}

/// Returns all segments of the current path, or `None` outside a scope.
pub fn use_selected_layout_segments() -> Option<Vec<String>> {
    current().map(|data| data.segments.clone())
}

/// Returns whether a navigation intent is currently queued, or `None`
/// outside a scope.
pub fn use_is_navigating() -> Option<bool> {
    CURRENT_NAV.with(|current| {
        current
            .borrow()
            .as_ref()
            .map(|nav| nav.borrow().has_pending())
    })
}

/// Returns the state for the current route, creating it with `init` on
/// first use, or `None` outside a scope.
///
/// The entry is discarded when navigation leaves the route or changes its
/// parameters, and when the route is refreshed.
pub fn use_route_state<T: Clone + 'static>(init: impl FnOnce() -> T) -> Option<State<T>> {
    current().map(|data| data.store.get_or_route(&data.pathname, init))
}

/// Returns the state for a named layout scope, creating it with `init` on
/// first use, or `None` outside a scope.
///
/// Layout state persists across navigations while the scope is retained
/// by the application's render glue.
pub fn use_layout_state<T: Clone + 'static>(
    scope: &str,
    init: impl FnOnce() -> T,
) -> Option<State<T>> {
    current().map(|data| data.store.get_or_layout(scope, init))
}

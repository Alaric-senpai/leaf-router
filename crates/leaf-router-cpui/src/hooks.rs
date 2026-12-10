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
//! The scope is thread-local because rendering is single-threaded in
//! immediate-mode interfaces; no unsafe code is involved. Values are
//! returned as owned snapshots because a borrow cannot outlive the scope.

use std::cell::RefCell;
use std::rc::Rc;

use leaf_router::{Nav, ParamMap, Route, Router, SearchParams, State, StateStore};

thread_local! {
    static CURRENT: RefCell<Option<Rc<HookData>>> = const { RefCell::new(None) };
}

/// Snapshot of the router state made available to hooks for one frame.
struct HookData {
    pathname: String,
    params: ParamMap,
    search: SearchParams,
    segments: Vec<String>,
    generation: u64,
    can_go_back: bool,
    can_go_forward: bool,
    store: Rc<StateStore>,
    nav: Rc<RefCell<Nav>>,
}

/// Restores the previous scope when dropped, including on panic unwind.
struct ScopeGuard {
    previous: Option<Rc<HookData>>,
}

impl Drop for ScopeGuard {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT.with(|current| {
            *current.borrow_mut() = previous;
        });
    }
}

fn current() -> Option<Rc<HookData>> {
    CURRENT.with(|current| current.borrow().clone())
}

/// Returns the shared navigation queue for the current scope, if any.
///
/// Widgets rendered inside a scope use this to queue navigation without
/// taking an explicit navigation parameter.
pub(crate) fn current_nav() -> Option<Rc<RefCell<Nav>>> {
    current().map(|data| data.nav.clone())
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
    let data = Rc::new(HookData {
        pathname: router.location().path().to_owned(),
        params: router.route().param_map(),
        search: router.location().search_params().clone(),
        segments: router
            .location()
            .segments()
            .into_iter()
            .map(ToOwned::to_owned)
            .collect(),
        generation: router.generation(),
        can_go_back: router.can_go_back(),
        can_go_forward: router.can_go_forward(),
        store: router.state_store(),
        nav,
    });
    CURRENT.with(|current| {
        *current.borrow_mut() = Some(data);
    });
    let _guard = ScopeGuard { previous };
    f()
}

/// Handle to the current router, returned by [`use_router`].
///
/// Read accessors return the snapshot taken when the scope was installed.
/// Queue methods delegate to the shared navigation queue for this frame.
#[derive(Clone)]
pub struct RouterHandle {
    data: Rc<HookData>,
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
        self.data.nav.borrow_mut().push_path(path)
    }

    /// Queues a navigation to a typed route.
    pub fn push<R: Route>(&self, route: &R) {
        self.data.nav.borrow_mut().push(route);
    }

    /// Queues replacing the current history entry with `path`.
    pub fn replace_path(&self, path: &str) -> Result<(), leaf_router::RouteError> {
        self.data.nav.borrow_mut().replace_path(path)
    }

    /// Queues moving one entry back in history.
    pub fn back(&self) {
        self.data.nav.borrow_mut().back();
    }

    /// Queues moving one entry forward in history.
    pub fn forward(&self) {
        self.data.nav.borrow_mut().forward();
    }

    /// Queues remounting the current route.
    pub fn refresh(&self) {
        self.data.nav.borrow_mut().refresh();
    }

    /// Queues rendering the not-found route.
    pub fn not_found(&self) {
        self.data.nav.borrow_mut().not_found();
    }
}

/// Returns a handle to the current router, or `None` outside a scope.
pub fn use_router() -> Option<RouterHandle> {
    current().map(|data| RouterHandle { data })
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
    current().map(|data| data.nav.borrow().has_pending())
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

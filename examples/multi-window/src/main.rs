//! Multiple windows example: every window owns an independent router, so
//! each window keeps its own page, history, and navigation state.

use cpui::{App, Options, Ui};
use leaf_router::Nav;

/// Application state owned by the app, passed to every page and layout.
pub struct AppState;

leaf_router::include_routes! {}

struct MultiWindowApp {
    state: AppState,
    routers: leaf_router_cpui::WindowRouters<Route>,
}

impl App for MultiWindowApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = std::rc::Rc::new(std::cell::RefCell::new(Nav::new()));
        let route = self.routers.router_for(ui, || Route::Home).route().clone();
        // Scope the router borrow to the render: hooks read it during
        // rendering, and navigation is applied afterwards.
        {
            let router = self.routers.router_for(ui, || Route::Home);
            leaf_router_cpui::with_scope(router, nav.clone(), || {
                render(&route, &mut self.state, ui, &mut nav.borrow_mut());
            });
        }
        // Links flagged for a new window queue an intent instead of
        // navigating this window; hand queued intents to the window
        // manager before applying this window's own navigation.
        self.routers.open_queued(ui, &mut nav.borrow_mut());
        let router = self.routers.router_for(ui, || Route::Home);
        let _ = router.apply_without_guard(&mut nav.borrow_mut());
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("Leaf Router Multiple Windows"),
        MultiWindowApp {
            state: AppState,
            routers: leaf_router_cpui::WindowRouters::new(),
        },
    )
}

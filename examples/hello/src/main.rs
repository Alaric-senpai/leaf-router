//! Minimal hello example: a file-based router with three pages.

use cpui::{App, Options, Ui};
use leaf_router::{Nav, Router};

/// Application state owned by the app, passed to every page and layout.
pub struct AppState;

leaf_router::include_routes! {}

struct HelloApp {
    state: AppState,
    router: Router<Route>,
}

// docs:start app-wiring
impl App for HelloApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = std::rc::Rc::new(std::cell::RefCell::new(Nav::new()));
        let route = self.router.route().clone();
        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
            render(&route, &mut self.state, ui, &mut nav.borrow_mut());
        });
        let HelloApp { state, router } = self;
        let _ = router.apply(&mut nav.borrow_mut(), |to| guard(state, to));
    }
}
// docs:end app-wiring

fn main() -> Result<(), cpui::Error> {
    let router = Router::from_path("/").expect("initial path is valid");
    cpui::run(
        Options::new("Leaf Router Hello"),
        HelloApp {
            state: AppState,
            router,
        },
    )
}

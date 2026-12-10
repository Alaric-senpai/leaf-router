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

impl App for HelloApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut nav = Nav::new();
        render(self.router.route(), &mut self.state, ui, &mut nav);
        let _ = self.router.apply_without_guard(&mut nav);
    }
}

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

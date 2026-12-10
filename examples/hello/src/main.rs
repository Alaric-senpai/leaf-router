//! Minimal hello example: a file-based router with three pages.

use cpui::{App, Appearance, Options, Ui};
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
        let nav = std::rc::Rc::new(Nav::new());
        let route = self.router.route().clone();
        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
            render(&route, &mut self.state, ui, &nav);
        });
        let HelloApp { state, router } = self;
        let _ = router.apply(&nav, |to| guard(state, to));
    }
}
// docs:end app-wiring

fn main() -> Result<(), cpui::Error> {
    // Screenshot mode renders the example offscreen and exits, so that the
    // documentation images are generated from the running example rather
    // than captured by hand.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--screenshot-raw") {
        let out = args
            .get(pos + 1)
            .expect("--screenshot-raw requires an output path");
        let route = args
            .iter()
            .position(|a| a == "--route")
            .and_then(|p| args.get(p + 1))
            .map(String::as_str)
            .unwrap_or("/");
        return screenshot(out, route);
    }
    let router = Router::from_path("/").expect("initial path is valid");
    let options = Options::new("Leaf router example")
        .appearance(Appearance::Dark)
        .decorations(false);
    cpui::run(
        options,
        HelloApp {
            state: AppState,
            router,
        },
    )
}

/// Renders one route offscreen and writes raw RGBA pixels.
///
/// The file starts with the width and height as little-endian `u32`s,
/// followed by one RGBA byte order pixel per entry. PNG compression
/// happens in the workspace tooling that invokes this mode, which keeps
/// the example free of extra dependencies.
fn screenshot(out: &str, route: &str) -> Result<(), cpui::Error> {
    let router = Router::from_path(route).expect("screenshot route is valid");
    let mut app = HelloApp {
        state: AppState,
        router,
    };
    let mut target = cpui::Offscreen::new(800.0, 500.0, 1.0)?;
    let mut ctx = cpui::Context::new(cpui::Theme::light());
    // A few frames let layout settle before the picture is taken.
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    let snapshot = target.snapshot();
    let mut raw = Vec::with_capacity(8 + snapshot.pixels.len() * 4);
    raw.extend_from_slice(&snapshot.width.to_le_bytes());
    raw.extend_from_slice(&snapshot.height.to_le_bytes());
    for &pixel in &snapshot.pixels {
        raw.extend_from_slice(&[
            ((pixel >> 16) & 0xff) as u8,
            ((pixel >> 8) & 0xff) as u8,
            (pixel & 0xff) as u8,
            ((pixel >> 24) & 0xff) as u8,
        ]);
    }
    std::fs::write(out, raw).expect("screenshot file is writable");
    Ok(())
}

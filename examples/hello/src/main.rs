//! Tutorial application: one app that exercises every router feature.
//!
//! Run it and click through the sidebar — each screen demonstrates one
//! part of the router (typed routes, parameters, layouts, guards, hooks,
//! scoped state, search params, scroll restoration, multiple windows)
//! and shows the live router state in the inspector panel on the right.
//!
//! `--screenshot-raw <path> [--route <path>]` renders one route
//! offscreen and exits; the documentation images are generated that way.

use cpui::{App, Appearance, Options, Ui};
use leaf_router::{Nav, Router};

mod ui_kit;

/// Application state owned by the app, passed to every page and layout.
///
/// `signed_in` drives the guard demo. `scroll_offset` mirrors the
/// current history entry's scroll offset: the shell layout records it
/// while rendering and `ui` writes it back to the router after every
/// navigation, so Back restores the previous scroll position.
#[derive(Default)]
pub struct AppState {
    pub signed_in: bool,
    pub scroll_offset: f32,
    /// Generation for which scroll restoration has already run.
    pub scroll_generation: u64,
}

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
        self.state.scroll_offset = self.router.current_scroll_offset();
        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
            render(&route, &mut self.state, ui, &nav);
        });
        // Keep only the layout scopes this frame actually mounted.
        self.router
            .retain_layout_scopes(&["shell".to_string(), "settings".to_string()]);
        let scroll = self.state.scroll_offset;
        let HelloApp { state, router } = self;
        let _ = router.apply(&nav, |to| guard(state, to));
        router.set_current_scroll_offset(scroll);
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
            state: AppState::default(),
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
        // Signed in so guarded screens render for documentation captures.
        state: AppState {
            signed_in: true,
            ..AppState::default()
        },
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
            ((pixel & 0xff) as u8),
            (((pixel >> 8) & 0xff) as u8),
            (((pixel >> 24) & 0xff) as u8),
        ]);
    }
    std::fs::write(out, raw).expect("screenshot file is writable");
    Ok(())
}

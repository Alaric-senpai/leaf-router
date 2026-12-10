//! Multiple windows example: every window owns an independent router, so
//! each window keeps its own page, history, and navigation state.
//!
//! The frame wiring is the same shape as the hello example, with
//! `WindowRouters` in place of a single `Router`: render inside the
//! current window's scope, hand queued new-window intents to the window
//! manager, then apply this window's own navigation.

use cpui::{App, Options, Ui};
use leaf_router::Nav;

mod ui_kit;

/// Application state owned by the app, passed to every page and layout.
pub struct AppState;

leaf_router::include_routes! {}

struct MultiWindowApp {
    state: AppState,
    routers: leaf_router_cpui::WindowRouters<Route>,
}

impl App for MultiWindowApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = std::rc::Rc::new(Nav::new());
        let route = self.routers.router_for(ui, || Route::Home).route().clone();
        // Scope the router borrow to the render: hooks read it during
        // rendering, and navigation is applied afterwards.
        {
            let router = self.routers.router_for(ui, || Route::Home);
            leaf_router_cpui::with_scope(router, nav.clone(), || {
                render(&route, &mut self.state, ui, &nav);
            });
        }
        // Links flagged for a new window queue an intent instead of
        // navigating this window; hand queued intents to the window
        // manager before applying this window's own navigation.
        self.routers.open_queued(ui, &nav);
        let router = self.routers.router_for(ui, || Route::Home);
        let _ = router.apply_without_guard(&nav);
    }
}

/// Renders the home screen offscreen and writes the pixels as a raw
/// width/height header followed by RGBA bytes. Used by
/// `cargo xtask screenshots` for smoke renders; not part of the tutorial.
fn screenshot(path: &str) -> Result<(), cpui::Error> {
    let mut app = MultiWindowApp {
        state: AppState,
        routers: leaf_router_cpui::WindowRouters::new(),
    };
    let mut ctx = cpui::Context::new(cpui::Theme::light());
    let mut target = cpui::Offscreen::new(800.0, 500.0, 1.0)?;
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
            (pixel & 0xff) as u8,
            (((pixel >> 8) & 0xff) as u8),
            (((pixel >> 24) & 0xff) as u8),
        ]);
    }
    std::fs::write(path, raw).expect("screenshot file is writable");
    Ok(())
}

fn main() -> Result<(), cpui::Error> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--screenshot-raw")
        && let Some(path) = args.get(2)
    {
        return screenshot(path);
    }
    cpui::run(
        Options::new("Leaf Router Multiple Windows"),
        MultiWindowApp {
            state: AppState,
            routers: leaf_router_cpui::WindowRouters::new(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clicks the control carrying `label` by driving pointer input at the
    /// center of its rendered bounds, mirroring a real press and release.
    fn click(
        ctx: &mut cpui::Context,
        target: &mut cpui::Offscreen,
        app: &mut MultiWindowApp,
        label: &str,
    ) {
        ctx.frame(target, app);
        let (_, node) = ctx
            .accessibility()
            .nodes
            .into_iter()
            .find(|(_, node)| node.label() == Some(label))
            .unwrap_or_else(|| panic!("no control labelled {label}"));
        let bounds = node.bounds().expect("control has bounds");
        let at = (
            ((bounds.x0 + bounds.x1) / 2.0) as f32,
            ((bounds.y0 + bounds.y1) / 2.0) as f32,
        );
        ctx.input.pointer = Some(at);
        ctx.input.pressed = true;
        ctx.input.down = true;
        // Hold the command modifier: modified activation is what makes a
        // .new_window() Link open a window instead of navigating here.
        ctx.input.command = true;
        ctx.frame(target, app);
        ctx.input.released = true;
        ctx.input.down = false;
        ctx.frame(target, app);
        ctx.input.pointer = None;
        ctx.input.pressed = false;
        ctx.input.released = false;
        ctx.input.command = false;
    }

    #[test]
    fn new_window_link_queues_a_pending_window_without_navigating() {
        let mut app = MultiWindowApp {
            state: AppState,
            routers: leaf_router_cpui::WindowRouters::new(),
        };
        let mut ctx = cpui::Context::new(cpui::Theme::light());
        let mut target = cpui::Offscreen::new(800.0, 500.0, 1.0).expect("offscreen target");

        click(&mut ctx, &mut target, &mut app, "About in a new window");

        assert_eq!(app.routers.pending_count(), 1);
        assert_eq!(app.routers.window_count(), 1);
    }
}

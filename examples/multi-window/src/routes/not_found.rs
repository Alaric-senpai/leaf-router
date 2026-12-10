use super::Params;

/// Not-found: rendered inside the current window when its router cannot
/// match the requested path.
pub fn not_found(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();

    ui.column().w_fill().p(24).gap(16).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "404",
            "Page not found",
            "This window's router matched nothing at the requested address.",
        );
        crate::ui_kit::stat_row(ui, "Requested", &pathname);
        let _ = ui.add(leaf_router_cpui::Link::new("Go home", crate::Route::Home));
    });
}

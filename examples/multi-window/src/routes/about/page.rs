use super::Params;

pub const TITLE: &str = "About";

/// About: reached three ways from Home — plain Link (this window), the
/// .new_window() Link, and Nav::open_new_window_path. Whichever window
/// opened it, this window's router owns the visit.
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(16).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "ABOUT",
            "About this window",
            "This page is src/routes/about/page.rs — rendered by whichever \
             window navigated here, with that window's own history.",
        );

        ui.row().gap(8).children(|ui| {
            if ui.button("Back").clicked() {
                nav.back();
            }
            let _ = ui.add(leaf_router_cpui::Link::new("Home", crate::Route::Home));
            let _ = ui.add(
                leaf_router_cpui::Link::new("About again, in a new window", crate::Route::About)
                    .new_window(),
            );
        });
    });
}

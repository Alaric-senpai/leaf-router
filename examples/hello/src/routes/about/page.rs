use super::Params;
use leaf_router_cpui::Link;

pub const TITLE: &str = "About";

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(16).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Static route",
            "About",
            "This page is src/routes/about/page.rs, and its URL is /about.",
        );
        ui.text(
            "The pub const TITLE above is picked up by the generator: the shell sets the \
window title from it whenever this route renders. Static folders need no \
parameters — matching just compares segment text.",
        )
        .muted();
        ui.row().gap(8).children(|ui| {
            if ui.button("Go back").primary().clicked() {
                nav.back();
            }
            let _ = ui.add(Link::new("Continue to Users", crate::Route::Users));
        });
        crate::ui_kit::section_label(ui, "What to look at");
        ui.text("The inspector (right) shows pathname /about and generation bumps as you navigate.").muted();
    });
}

use super::Params;
use leaf_router_cpui::Link;

pub fn not_found(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();
    ui.column().w_fill().p(24).gap(12).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Not found",
            "404",
            "No route matched this address. The root not_found.rs renders without the shell layout.",
        );
        crate::ui_kit::stat_row(ui, "requested path", &pathname);
        ui.row().gap(8).children(|ui| {
            let _ = ui.add(Link::new("Back to Home", crate::Route::Home));
            if ui.button("Queue not_found again").clicked() {
                nav.not_found();
            }
        });
        ui.text(
            "Pages reach this screen three ways: an unmatched path, nav.not_found(), \
or a guard redirect loop.",
        )
        .muted();
    });
}

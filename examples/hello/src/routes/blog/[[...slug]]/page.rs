use super::Params;

/// Optional catch-all blog page: `/blog` and `/blog/<...segments>`.
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("Blog");
        if params.slug.is_empty() {
            ui.text("Blog index");
        } else {
            ui.text(format_args!("Post: {}", params.slug.join("/")));
        }
    });
}

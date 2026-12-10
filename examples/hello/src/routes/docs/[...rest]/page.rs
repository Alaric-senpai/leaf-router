use super::Params;

/// Catch-all docs page: `/docs/<...segments>`.
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("Docs");
        ui.text(format_args!("Path: /{}", params.rest.join("/")));
    });
}

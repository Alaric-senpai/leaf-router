use super::Params;

pub const TITLE: &str = "About";

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("About");
        ui.text("This page is src/routes/about/page.rs in the multi-window example.");
    });
}

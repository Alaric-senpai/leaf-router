use super::Params;

pub fn not_found(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("Not Found");
        ui.text("There is no page at this address.");
    });
}

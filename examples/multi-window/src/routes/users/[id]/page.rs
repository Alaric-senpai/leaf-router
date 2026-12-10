use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("User");
        ui.text(format_args!("This is user {}.", params.id));
    });
}

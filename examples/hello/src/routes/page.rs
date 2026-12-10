use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("Home");
        ui.text("Welcome to the hello example.");
        if ui.button("Go to About").clicked() {
            let _ = nav.push_path("/about");
        }
        if ui.button("Open user 42").clicked() {
            let _ = nav.push_path("/users/42");
        }
    });
}

use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("Home");
        ui.text("Each window keeps its own router and history.");
        let _ = ui.add(leaf_router_cpui::Link::new(
            "About in this window",
            crate::Route::About,
        ));
        let _ = ui.add(
            leaf_router_cpui::Link::new("About in a new window", crate::Route::About)
                .new_window(),
        );
        if ui.button("Open user 42").clicked() {
            let _ = nav.push_path("/users/42");
        }
    });
}

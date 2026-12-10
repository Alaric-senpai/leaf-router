use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().gap(10).children(|ui| {
        ui.text("Profile").font_semibold();
        ui.text(
            "The display name is route state: it resets when you leave the route. \
Switch to Appearance and back — the name is gone, but the layout-scoped \
preference there survives.",
        )
        .muted();
        if let Some(name) = leaf_router_cpui::use_route_state(String::new) {
            let mut borrowed = name.borrow_mut();
            ui.text_input(&mut borrowed).placeholder("Display name");
            ui.text(format!("Current value: {borrowed}")).mono().text_sm();
        }
    });
}

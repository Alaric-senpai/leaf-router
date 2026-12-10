use super::Params;

/// Root layout: wraps every page (except `not_found`) in a shell column.
pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut leaf_router_cpui::Ui<'_>, &mut leaf_router::Nav),
) {
    let _ = nav;
    ui.column().children(|ui| {
        ui.heading("Leaf Shell");
        children(_app, ui, nav);
    });
}

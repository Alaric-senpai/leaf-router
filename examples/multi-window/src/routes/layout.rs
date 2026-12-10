use super::Params;

/// Root layout: wraps every page (except `not_found`) in a shell column.
pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    let _ = nav;
    ui.column().children(|ui| {
        ui.heading("Leaf Shell");
        children(_app, ui, nav);
    });
}

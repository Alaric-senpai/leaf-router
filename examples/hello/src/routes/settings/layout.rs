use super::Params;
use leaf_router_cpui::Link;

/// Settings layout: wraps every settings page and stays mounted while you
/// move between its tabs, so layout-scoped state survives the switches.
pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    ui.column().w_fill().p(24).gap(14).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Nested layout + guard",
            "Settings",
            "This layout wraps profile and appearance. It stays mounted across tabs below.",
        );
        ui.row().gap(8).children(|ui| {
            let _ = ui.add(Link::new("Overview", crate::Route::Settings).exact());
            let _ = ui.add(
                Link::new("Profile", crate::Route::SettingsProfile).exact(),
            );
            let _ = ui.add(
                Link::new("Appearance", crate::Route::SettingsAppearance).exact(),
            );
        });
        children(_app, ui, _nav);
    });
}

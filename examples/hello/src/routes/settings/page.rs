use super::Params;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().gap(10).children(|ui| {
        ui.text("Settings overview").font_semibold();
        ui.text(
            "Reaching this page while signed out is impossible: the guard sends you to \
/login?next=/settings first. Sign in there and you land back here.",
        )
        .muted();
        let _ = ui.add(Link::new("Edit your profile", crate::Route::SettingsProfile));
    });
}

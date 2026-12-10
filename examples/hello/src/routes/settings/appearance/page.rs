use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().gap(10).children(|ui| {
        ui.text("Appearance").font_semibold();
        ui.text(
            "This preference is layout state scoped \"settings\": it persists while the \
settings layout stays mounted, across Profile and Overview tabs.",
        )
        .muted();
        if let Some(accent) = leaf_router_cpui::use_layout_state("settings", || false) {
            let mut borrowed = accent.borrow_mut();
            ui.checkbox(&mut borrowed, "Use accent styling in settings");
        }
        ui.text("Toggle it, visit Profile, and come back — it is still on.").muted();
    });
}

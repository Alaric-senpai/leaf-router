use super::Params;

/// Root layout: a slim top bar, the page content, and the router inspector
/// showing the current window's navigation state.
pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    ui.column().w_fill().h_fill().children(|ui| {
        // Top bar: identity, history buttons, and window controls.
        ui.row().w_fill().h(48.0).items_center().px(12).gap(12).children(|ui| {
            if ui
                .button("")
                .ghost()
                .icon(cpui::IconName::Zap)
                .icon_only()
                .tooltip("Leaf Router — multiple windows example")
                .clicked()
            {
                let _ = nav.push_path("/");
            }
            ui.text("Leaf Router — Multiple Windows").mono().font_bold();

            ui.spacer();

            if let Some(router) = leaf_router_cpui::use_router() {
                if ui
                    .button("")
                    .ghost()
                    .icon(cpui::IconName::ArrowLeft)
                    .icon_only()
                    .tooltip("Back")
                    .disabled(!router.can_go_back())
                    .clicked()
                {
                    router.back();
                }
                if ui
                    .button("")
                    .ghost()
                    .icon(cpui::IconName::ArrowRight)
                    .icon_only()
                    .tooltip("Forward")
                    .disabled(!router.can_go_forward())
                    .clicked()
                {
                    router.forward();
                }
            }

            if ui
                .button("")
                .ghost()
                .icon(cpui::IconName::Minus)
                .icon_only()
                .tooltip("Minimize window")
                .clicked()
            {
                ui.minimize_window();
            }
            if ui
                .button("")
                .ghost()
                .icon(cpui::IconName::Close)
                .icon_only()
                .tooltip("Close window")
                .clicked()
            {
                ui.close_window();
            }
        });

        // Body: page content beside this window's router inspector.
        ui.row().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().h_fill().children(|ui| {
                children(_app, ui, nav);
            });
            ui.column()
                .w(300.0)
                .h_fill()
                .bg_surface()
                .p(12)
                .bordered()
                .children(|ui| {
                    crate::ui_kit::inspector(ui);
                });
        });
    });
}

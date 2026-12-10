use super::Params;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(12).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Dynamic parameters",
            "Users",
            "Each link below builds a typed Route::UsersId value — no string formatting.",
        );
        for (id, name) in [("42", "Ada"), ("7", "Grace"), ("13", "Linus")] {
            ui.row().items_center().gap(10).children(|ui| {
                let _ = ui.add(Link::new(
                    format!("{name} — /users/{id}"),
                    crate::Route::UsersId(id.to_owned()),
                )
                .exact());
                ui.text("same page shape, different parameters").muted().text_sm();
            });
        }
        ui.column()
            .w_fill()
            .bg_surface()
            .rounded_md()
            .p(12)
            .gap(6)
            .children(|ui| {
                ui.text("Try the guard").font_semibold();
                ui.text(
                    "User 0 does not exist. The guard redirects /users/0 to / before it commits.",
                )
                .muted();
                let _ = ui.add(Link::new(
                    "Visit /users/0",
                    crate::Route::UsersId("0".to_owned()),
                ));
            });
    });
}

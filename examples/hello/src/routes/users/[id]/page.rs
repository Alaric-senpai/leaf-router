use super::Params;
use cpui::IconName;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    let counter = leaf_router_cpui::use_route_state(|| 0u32);
    ui.column().w_fill().p(24).gap(14).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Dynamic parameter",
            format!("User {}", params.id).as_str(),
            "The [id] folder captured this segment into the typed Params struct.",
        );

        crate::ui_kit::section_label(ui, "Route-scoped state");
        if let Some(counter) = &counter {
            let value = *counter.borrow();
            ui.row().items_center().gap(10).children(|ui| {
                if ui.button("Increment").primary().clicked() {
                    counter.set(value + 1);
                }
                ui.text(format!("Counter on this route: {value}")).mono();
            });
            ui.text(
                "Route state is keyed by pathname: open a neighbouring user and the counter \
resets, because the parameters changed. Go back and it starts from zero again.",
            )
            .muted();
        }

        crate::ui_kit::section_label(ui, "Navigation");
        ui.row().gap(8).children(|ui| {
            if ui.button("Back").icon(IconName::ChevronLeft).clicked() {
                nav.back();
            }
            if let Ok(n) = params.id.parse::<u32>() {
                let next = crate::Route::UsersId((n + 1).to_string());
                let _ = ui.add(Link::new("Next user", next.clone()));
                let _ = ui.add(
                    Link::new("Next user, new window", next).new_window(),
                );
            }
        });
    });
}

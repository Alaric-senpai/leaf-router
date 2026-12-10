use super::Params;

/// User profile: route parameters, a per-window route-state counter, and
/// links that stay here or leave for a new window.
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    let Some(counter) = leaf_router_cpui::use_route_state(|| 0u32) else {
        return;
    };
    let next = params.id.parse::<u32>().map(|n| n + 1).unwrap_or(0);

    ui.column().w_fill().p(24).gap(16).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "USER",
            &format!("User {}", params.id),
            "The id comes from the [id] segment. Navigating to a different \
             id in this window resets the counter below; opening user pages \
             in other windows keeps independent counters.",
        );

        ui.column().gap(8).children(|ui| {
            crate::ui_kit::stat_row(ui, "id", params.id);
            crate::ui_kit::stat_row(ui, "Counter (this window)", &counter.borrow().to_string());
            if ui.button("Increment").clicked() {
                counter.set(counter.borrow().saturating_add(1));
            }
        });

        ui.row().gap(8).children(|ui| {
            if ui.button("Back").clicked() {
                nav.back();
            }
            let _ = ui.add(leaf_router_cpui::Link::new(
                format!("User {next} here"),
                crate::Route::UsersId(next.to_string()),
            ));
            let _ = ui.add(
                leaf_router_cpui::Link::new(
                    format!("User {next} in a new window"),
                    crate::Route::UsersId(next.to_string()),
                )
                .new_window(),
            );
        });
    });
}

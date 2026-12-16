if let Some(router) = &router {
    stat_row(ui, "pathname", router.pathname());
    stat_row(ui, "generation", &router.generation().to_string());
    stat_row(
        ui,
        "history",
        &format!(
            "{} / {}",
            yes_no(router.can_go_back()),
            yes_no(router.can_go_forward())
        ),
    );
    stat_row(ui, "segments", &router.segments().join(" / "));
}
stat_row(
    ui,
    "navigating",
    yes_no(leaf_router_cpui::use_is_navigating().unwrap_or(false)),
);

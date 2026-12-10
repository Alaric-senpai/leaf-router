use super::Params;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(14).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Catch-all",
            "Documentation",
            "The [...rest] folder captured every remaining segment.",
        );
        ui.text(format!("Path below /docs: {}", params.rest.join(" / ")))
            .mono();
        crate::ui_kit::section_label(ui, "Captured segments");
        ui.row().gap(6).children(|ui| {
            for segment in params.rest {
                ui.column()
                    .bg_surface()
                    .rounded_sm()
                    .px(8)
                    .py(4)
                    .children(|ui| {
                        ui.text(segment.to_string()).mono().text_sm();
                    });
            }
        });
        crate::ui_kit::section_label(ui, "Try deeper paths");
        ui.row().gap(8).children(|ui| {
            let _ = ui.add(Link::new(
                "Getting started",
                crate::Route::DocsRest(vec!["getting-started".to_owned()]),
            ));
            let _ = ui.add(Link::new(
                "Deep dive",
                crate::Route::DocsRest(vec!["guides".to_owned(), "deep".to_owned(), "dive".to_owned()]),
            ));
        });
        ui.text("A catch-all needs at least one segment: /docs alone does not match this page.")
            .muted();
    });
}

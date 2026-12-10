use super::Params;
use cpui::Align;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(20).children(|ui| {
        // docs:start home-page
        ui.column()
            .w_fill()
            .justify_center()
            .items_center()
            .gap(10)
            .children(|ui| {
                ui.text("LEAF ROUTER")
                    .line_height(80)
                    .font_bold()
                    .mono()
                    .w_fill()
                    .text_align(Align::Center)
                    .text_size(64);
                ui.text(
                    "File-based routing for CPUI apps, inspired by the Next.js App Router.",
                )
                .text_align(Align::Center)
                .muted()
                .font_medium();
                ui.row().gap(8).pt(6).children(|ui| {
                    let _ = ui.add(Link::new("Read the tour", crate::Route::About));
                    if ui.button("Open user 42").primary().clicked() {
                        let _ = nav.push_path("/users/42");
                    }
                });
            });
        // docs:end home-page

        crate::ui_kit::section_label(ui, "Every screen in this app, proving one feature");
        feature_card(
            ui,
            "File-based routes",
            "Folders under src/routes become URLs. This page is src/routes/page.rs.",
            crate::Route::About,
            "See About",
        );
        feature_card(
            ui,
            "Dynamic parameters",
            "A [id] folder captures one segment as typed data in Params and in the Route enum.",
            crate::Route::Users,
            "Meet the users",
        );
        feature_card(
            ui,
            "Catch-all segments",
            "[...rest] captures the rest of the path; [[...slug]] also matches with zero segments.",
            crate::Route::BlogSlug(Vec::new()),
            "Read the blog",
        );
        feature_card(
            ui,
            "Guards and titles",
            "A root guard can redirect signed-out visitors from /settings to /login.",
            crate::Route::Settings,
            "Try the guard",
        );
        feature_card(
            ui,
            "Search params and scroll",
            "Query strings live in the Location; scroll positions restore on Back.",
            crate::Route::SearchLab,
            "Open the search lab",
        );
    });
}

fn feature_card(
    ui: &mut cpui::Ui<'_>,
    title: &str,
    body: &str,
    target: crate::Route,
    link_label: &str,
) {
    ui.column()
        .w_fill()
        .bg_surface()
        .rounded_md()
        .p(14)
        .gap(6)
        .children(|ui| {
            ui.text(title.to_owned()).font_semibold();
            ui.text(body.to_owned()).muted();
            let _ = ui.add(Link::new(link_label.to_owned(), target));
        });
}

use super::Params;
use cpui::{IconName, Ui};
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let accent = ui.theme().accent;
    ui.column().w_fill().p(20).gap(16).children(|ui| {
        ui.column()
            .w_fill()
            .bg_surface()
            .bordered()
            .rounded_md()
            .shadow_sm()
            .p(18)
            .gap(8)
            .children(|ui| {
                ui.text("FILE-BASED ROUTING FOR CPUI")
                    .mono()
                    .text_sm()
                    .font_semibold()
                    .text_color(accent);
                ui.text("Routing, made visible.")
                    .text_size(26)
                    .font_bold()
                    .w_fill();
                ui.text(
                    "Navigate anywhere in this app and watch the inspector on the right report live router state.",
                )
                .muted()
                .w_fill();

                // docs:start home-page
                ui.row().gap(8).pt(4).children(|ui| {
                    let _ = ui.add(Link::new("Read the tour", crate::Route::About));
                    if ui.button("Open user 42").primary().clicked() {
                        let _ = nav.push_path("/users/42");
                    }
                });
                // docs:end home-page
            });

        crate::ui_kit::section_label(ui, "Explore the router");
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
    ui: &mut Ui<'_>,
    title: &str,
    body: &str,
    target: crate::Route,
    link_label: &str,
) {
    ui.column()
        .w_fill()
        .bg_surface()
        .bordered()
        .rounded_md()
        .p(14)
        .gap(6)
        .children(|ui| {
            ui.text(title.to_owned()).font_semibold();
            ui.text(body.to_owned()).muted().w_fill();
            if ui
                .button(link_label.to_owned())
                .icon(IconName::ArrowUpRight)
                .link()
                .clicked()
            {
                let _ = leaf_router_cpui::use_router()
                    .map(|router| router.push(&target));
            }
        });
}

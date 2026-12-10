use super::Params;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(14).children(|ui| {
        if params.slug.is_empty() {
            crate::ui_kit::page_header(
                ui,
                "Optional catch-all",
                "Blog",
                "[[...slug]] also matches with zero segments, so /blog is this index.",
            );
            for (slug, title) in [
                ("hello-routing", "Hello, routing"),
                ("why-queued-intents", "Why navigation is queued"),
                ("scroll-restoration", "Scroll positions remember"),
            ] {
                let _ = ui.add(Link::new(
                    title,
                    crate::Route::BlogSlug(vec![slug.to_owned()]),
                ));
            }
        } else {
            crate::ui_kit::page_header(
                ui,
                "Optional catch-all",
                params.slug.join(" / ").as_str(),
                "One or more segments land here with the same page file.",
            );
            ui.text(
                "The slug is borrowed from the location as &[&str] in Params, while the \
owned Route enum variant carries Vec<String>. Both views come from one parse.",
            )
            .muted();
            let _ = ui.add(Link::new(
                "Back to the index",
                crate::Route::BlogSlug(Vec::new()),
            ));
            for (slug, title) in [
                ("hello-routing", "Hello, routing"),
                ("why-queued-intents", "Why navigation is queued"),
                ("scroll-restoration", "Scroll positions remember"),
            ] {
                if params.slug[0] != slug {
                    let _ = ui.add(Link::new(
                        title,
                        crate::Route::BlogSlug(vec![slug.to_owned()]),
                    ));
                }
            }
        }
    });
}

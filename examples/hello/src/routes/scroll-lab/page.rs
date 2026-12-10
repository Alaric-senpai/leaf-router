use super::Params;
use leaf_router_cpui::Link;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.column().w_fill().p(24).gap(6).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Scroll restoration",
            "Scroll lab",
            "Scroll down, open another page from the sidebar, then press Back: \
the shell restores this exact offset.",
        );
        let _ = ui.add(Link::new("Open About, then come Back", crate::Route::About));
        for row in 1..=60 {
            ui.text(format!("Row {row:02} — the shell records this offset per history entry."))
                .mono()
                .text_sm();
        }
    });
}

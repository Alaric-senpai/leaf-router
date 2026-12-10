use super::Params;
use leaf_router::SearchParams;

const DOCUMENTS: [&str; 6] = [
    "File-based routing",
    "Dynamic segments",
    "Catch-all routes",
    "Queued navigation intents",
    "Scroll restoration",
    "Per-window routers",
];

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let params = leaf_router_cpui::use_search_params();
    let current_q = params
        .as_ref()
        .and_then(|p| p.get("q").map(str::to_owned))
        .unwrap_or_default();
    let current_page = params
        .as_ref()
        .and_then(|p| p.get("page").map(str::to_owned))
        .unwrap_or_else(|| "1".to_owned());
    let draft = leaf_router_cpui::use_route_state(|| current_q.clone());
    let page_state = leaf_router_cpui::use_route_state(|| current_page.clone());

    ui.column().w_fill().p(24).gap(14).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Search params",
            "Search lab",
            "Typing edits route state; Apply writes the query with a replace intent, so Back skips intermediate keystrokes.",
        );

        if let (Some(draft), Some(page_state)) = (&draft, &page_state) {
            ui.row().items_center().gap(8).children(|ui| {
                let mut borrowed = draft.borrow_mut();
                ui.text_input(&mut borrowed).placeholder("Filter documents");
            });
            ui.row().items_center().gap(8).children(|ui| {
                if ui.button("Apply").primary().clicked() {
                    let query = SearchParams::parse("")
                        .set("q", &draft.borrow())
                        .set("page", &page_state.borrow())
                        .to_query_string();
                    let _ = nav.replace_path(&format!("/search-lab?{query}"));
                }
                for page in ["1", "2", "3"] {
                    if ui.button(page).clicked() {
                        page_state.set(page.to_owned());
                        let query = SearchParams::parse("")
                            .set("q", &draft.borrow())
                            .set("page", page)
                            .to_query_string();
                        let _ = nav.replace_path(&format!("/search-lab?{query}"));
                    }
                }
            });
        }

        crate::ui_kit::section_label(ui, "Current query (from the URL)");
        match &params {
            Some(params) if !params.is_empty() => {
                for (key, value) in params.iter() {
                    crate::ui_kit::stat_row(ui, key, value);
                }
            }
            _ => {
                ui.text("No query string yet — press Apply.").muted();
            }
        }

        crate::ui_kit::section_label(ui, "Results");
        let needle = current_q.to_lowercase();
        let mut shown = 0;
        for doc in DOCUMENTS {
            if needle.is_empty() || doc.to_lowercase().contains(&needle) {
                ui.text(doc.to_owned());
                shown += 1;
            }
        }
        if shown == 0 {
            ui.text("No documents match.").muted();
        }
        ui.text(format!(
            "Showing page {current_page} of the URL — paging rewrites ?page= in place."
        ))
        .muted()
        .text_sm();
    });
}

//! Shared building blocks for the tutorial pages: headers, stat rows,
//! and the router inspector panel shown on every screen.
//!
//! The inspector is the point of this example. Every page renders it, so
//! you can watch the router's answers — path, generation, history
//! capabilities, parameters, and search params — change as you navigate.

use cpui::{IconName, Ui};

/// Page heading block: a small muted kicker, the title, and a lede line.
pub fn page_header(ui: &mut Ui<'_>, kicker: &str, title: &str, lede: &str) {
    ui.column().gap(6).children(|ui| {
        ui.text(kicker.to_owned())
            .mono()
            .text_sm()
            .muted()
            .font_medium();
        ui.heading(title.to_owned()).font_bold();
        ui.text(lede.to_owned()).muted();
    });
}

/// One label/value line, used by the inspector and page stat blocks.
pub fn stat_row(ui: &mut Ui<'_>, label: &str, value: &str) {
    ui.row().w_fill().justify_between().gap(12).children(|ui| {
        ui.text(label.to_owned()).muted().text_sm();
        ui.text(value.to_owned()).mono().font_medium().text_sm();
    });
}

/// Small section label for grouping content on a page.
pub fn section_label(ui: &mut Ui<'_>, text: &str) {
    ui.text(text.to_owned())
        .mono()
        .text_sm()
        .muted()
        .font_semibold();
}

/// Live router state, read through the hooks. Rendered on every screen.
pub fn inspector(ui: &mut Ui<'_>, app: &crate::AppState) {
    ui.column().gap(8).children(|ui| {
        ui.row().items_center().gap(8).children(|ui| {
            ui.button("Router inspector")
                .icon(IconName::Zap)
                .icon_only()
                .ghost()
                .tooltip("Router inspector")
                .disabled(true);
            ui.text("Router inspector").font_semibold();
        });
        ui.text("Live hook values for this frame.")
            .muted()
            .text_sm();

        if let Some(router) = leaf_router_cpui::use_router() {
            stat_row(ui, "pathname", router.pathname());
            stat_row(ui, "generation", &router.generation().to_string());
            stat_row(
                ui,
                "can go back / forward",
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
            "is navigating",
            yes_no(leaf_router_cpui::use_is_navigating().unwrap_or(false)),
        );
        stat_row(ui, "first segment", &segment_text());
        stat_row(ui, "signed in", yes_no(app.signed_in));
        stat_row(ui, "scroll offset", &format!("{:.0} px", app.scroll_offset));

        section_label(ui, "Params");
        match leaf_router_cpui::use_params() {
            Some(params) if !params.is_empty() => {
                for (key, value) in params.iter() {
                    let text = match value {
                        leaf_router::ParamValue::One(v) => v.clone(),
                        leaf_router::ParamValue::Many(v) => v.join(", "),
                    };
                    stat_row(ui, key, &text);
                }
            }
            _ => {
                ui.text("—").muted().text_sm();
            }
        }

        section_label(ui, "Search params");
        match leaf_router_cpui::use_search_params() {
            Some(params) if !params.is_empty() => {
                for (key, value) in params.iter() {
                    stat_row(ui, key, value);
                }
            }
            _ => {
                ui.text("—").muted().text_sm();
            }
        }

        section_label(ui, "History");
        if let Some(router) = leaf_router_cpui::use_router() {
            ui.row().gap(6).children(|ui| {
                if ui
                    .button("Back")
                    .icon(IconName::ChevronLeft)
                    .disabled(!router.can_go_back())
                    .clicked()
                {
                    router.back();
                }
                if ui
                    .button("Forward")
                    .icon(IconName::ChevronRight)
                    .disabled(!router.can_go_forward())
                    .clicked()
                {
                    router.forward();
                }
                if ui.button("Refresh").icon(IconName::RotateCcw).clicked() {
                    router.refresh();
                }
            });
        }
        ui.text("History buttons queue the same intents as Nav.")
            .muted()
            .text_sm();
    });
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn segment_text() -> String {
    leaf_router_cpui::use_selected_layout_segment().unwrap_or_else(|| "—".to_owned())
}

//! Shared building blocks for the tutorial pages.
//!
//! The shell, sidebar, and inspector live here so every screen looks and
//! behaves the same way. The inspector is the point of the example: it
//! reads router state through hooks on every frame, so you can watch the
//! answers change as you navigate.

use cpui::{IconName, Ui};

/// A short accent label above a page heading.
pub fn page_header(ui: &mut Ui<'_>, kicker: &str, title: &str, lede: &str) {
    let accent = ui.theme().accent;
    ui.column().w_fill().gap(6).children(|ui| {
        ui.text(kicker.to_owned())
            .mono()
            .text_sm()
            .font_semibold()
            .text_color(accent);
        ui.heading(title.to_owned()).font_bold().w_fill();
        ui.text(lede.to_owned()).muted().w_fill();
    });
}

/// A label/value pair. The fixed-width label keeps values inside the
/// panel even when the window is narrow; long values wrap instead of
/// being pushed past the edge.
pub fn stat_row(ui: &mut Ui<'_>, label: &str, value: &str) {
    ui.row().w_fill().gap(8).children(|ui| {
        ui.text(label.to_owned()).w(96).muted().text_sm();
        ui.text(value.to_owned()).mono().text_sm().w_fill();
    });
}

/// A small, quiet section heading inside a panel.
pub fn section_label(ui: &mut Ui<'_>, text: &str) {
    ui.text(text.to_owned())
        .mono()
        .text_sm()
        .font_semibold()
        .muted();
}

/// Live router state, read through the hooks and rendered on every screen.
pub fn inspector(ui: &mut Ui<'_>, app: &crate::AppState) {
    let router = leaf_router_cpui::use_router();
    let accent = ui.theme().accent;
    ui.column().w_fill().h_fill().children(|ui| {
        ui.scroll()
            .both_axes()
            .w_fill()
            .h_fill()
            .children_with_response(|ui| {
                ui.column().w_fill().gap(8).children(|ui| {
                    ui.row().w_fill().items_center().gap(8).children(|ui| {
                        ui.text("Router inspector").font_semibold().w_fill();
                        ui.text("LIVE")
                            .mono()
                            .text_sm()
                            .font_semibold()
                            .text_color(accent);
                    });
                    ui.text("Hook values for this frame").muted().text_sm();
                    ui.separator();

                    // docs:start inspector-hooks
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
                    // docs:end inspector-hooks
                    stat_row(ui, "scope", &segment_text());
                    stat_row(ui, "signed in", yes_no(app.signed_in));
                    stat_row(ui, "scroll", &format!("{:.0} px", app.scroll_offset));

                    // docs:start inspector-params
                    ui.separator();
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
                        _ => stat_row(ui, "none", "—"),
                    }

                    ui.separator();
                    section_label(ui, "Search params");
                    match leaf_router_cpui::use_search_params() {
                        Some(params) if !params.is_empty() => {
                            for (key, value) in params.iter() {
                                stat_row(ui, key, value);
                            }
                        }
                        _ => stat_row(ui, "none", "—"),
                    }
                    // docs:end inspector-params

                    ui.separator();
                    section_label(ui, "History intents");
                    if let Some(router) = &router {
                        ui.row().w_fill().gap(4).children(|ui| {
                            if ui
                                .button("Back")
                                .icon(IconName::ChevronLeft)
                                .w_fill()
                                .disabled(!router.can_go_back())
                                .clicked()
                            {
                                router.back();
                            }
                            if ui
                                .button("Forward")
                                .icon(IconName::ChevronRight)
                                .w_fill()
                                .disabled(!router.can_go_forward())
                                .clicked()
                            {
                                router.forward();
                            }
                        });
                        if ui
                            .button("Refresh")
                            .icon(IconName::RotateCcw)
                            .w_fill()
                            .clicked()
                        {
                            router.refresh();
                        }
                    }
                });
            });
    });
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn segment_text() -> String {
    leaf_router_cpui::use_selected_layout_segment().unwrap_or_else(|| "root".to_owned())
}

//! Shared building blocks for the multiple-windows tutorial.
//!
//! The inspector reads the current window's router through hooks. Opening
//! the same page in two windows and comparing the two inspectors is the
//! point of the example: each window owns its router and its state.

use cpui::{IconName, Ui};
use leaf_router::ParamValue;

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

/// A label/value pair with a fixed label width, so values never run past
/// the edge of the inspector panel.
pub fn stat_row(ui: &mut Ui<'_>, label: &str, value: &str) {
    ui.row().w_fill().gap(8).children(|ui| {
        ui.text(label.to_owned()).w(92).muted().text_sm();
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

/// Live state of this window's router, read through the hooks.
pub fn inspector(ui: &mut Ui<'_>) {
    let router = leaf_router_cpui::use_router();
    let accent = ui.theme().accent;
    let window = format!("{:?}", leaf_router_cpui::compat::current_window(ui));
    let window = window
        .trim_start_matches("Window(Id(")
        .trim_end_matches(')')
        .to_owned();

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
                    ui.text("Hook values for this window").muted().text_sm();
                    ui.separator();

                    stat_row(ui, "window", &window);
                    stat_row(
                        ui,
                        "pathname",
                        &leaf_router_cpui::use_pathname().unwrap_or_default(),
                    );
                    if let Some(router) = &router {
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
                    }
                    stat_row(
                        ui,
                        "navigating",
                        yes_no(leaf_router_cpui::use_is_navigating().unwrap_or(false)),
                    );

                    ui.separator();
                    section_label(ui, "Params");
                    match leaf_router_cpui::use_params() {
                        Some(params) if !params.is_empty() => {
                            for (key, value) in params.iter() {
                                let text = match value {
                                    ParamValue::One(v) => v.clone(),
                                    ParamValue::Many(v) => v.join(", "),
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

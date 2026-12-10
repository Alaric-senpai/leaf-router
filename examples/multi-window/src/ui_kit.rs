//! Small shared building blocks for the tutorial pages: a page header, a
//! label/value statistics row, and the router inspector panel that shows
//! the state of the current window's router while you explore.

use leaf_router::ParamValue;

/// Page heading block: small muted kicker, large title, and a lede line.
pub fn page_header(ui: &mut cpui::Ui<'_>, kicker: &str, title: &str, lede: &str) {
    ui.column().gap(4).children(|ui| {
        ui.text(kicker.to_owned()).muted();
        ui.text(title.to_owned()).text_size(28.0).font_semibold();
        ui.text(lede.to_owned()).muted();
    });
}

/// One statistics row: muted label on the left, value on the right.
pub fn stat_row(ui: &mut cpui::Ui<'_>, label: &str, value: &str) {
    ui.row().gap(12).children(|ui| {
        ui.text(label.to_owned()).muted();
        ui.text(value.to_owned());
    });
}

/// Router inspector: the live state of the current window's router,
/// read through the hooks. Every window has its own inspector values —
/// open the same page in two windows and the numbers diverge.
pub fn inspector(ui: &mut cpui::Ui<'_>) {
    ui.column().gap(8).children(|ui| {
        ui.row().gap(8).children(|ui| {
            ui.button("")
                .ghost()
                .icon(cpui::IconName::Info)
                .icon_only()
                .tooltip("Router inspector")
                .disabled(true);
            ui.text("Router inspector").font_semibold();
        });

        let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();
        stat_row(
            ui,
            "Window",
            &format!("{:?}", leaf_router_cpui::compat::current_window(ui)),
        );
        stat_row(ui, "Path", &pathname);

        if let Some(router) = leaf_router_cpui::use_router() {
            stat_row(ui, "Generation", &router.generation().to_string());
            stat_row(ui, "Can go back", yes_no(router.can_go_back()));
            stat_row(ui, "Can go forward", yes_no(router.can_go_forward()));
        }

        if let Some(params) = leaf_router_cpui::use_params() {
            for (key, value) in params.iter() {
                let text = match value {
                    ParamValue::One(v) => v.clone(),
                    ParamValue::Many(v) => v.join(", "),
                };
                stat_row(ui, key, &text);
            }
        }

        if let Some(search) = leaf_router_cpui::use_search_params() {
            for (key, value) in search.iter() {
                stat_row(ui, &format!("?{key}"), value);
            }
        }

        if let Some(router) = leaf_router_cpui::use_router() {
            ui.row().gap(8).children(|ui| {
                if ui.button("Back").disabled(!router.can_go_back()).clicked() {
                    router.back();
                }
                if ui
                    .button("Forward")
                    .disabled(!router.can_go_forward())
                    .clicked()
                {
                    router.forward();
                }
                if ui.button("Refresh").clicked() {
                    router.refresh();
                }
            });
        }
    });
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

use super::Params;
use cpui::{IconName, Ui};

/// Root layout: a toolbar, a navigation sidebar, the page content, and
/// the inspector for this window's router.
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    let accent = ui.theme().accent;
    ui.column().w_fill().h_fill().children(|ui| {
        topbar(ui, nav, accent);
        ui.row().w_fill().h_fill().children(|ui| {
            sidebar(ui, nav);
            ui.column().w_fill().h_fill().bg_muted().children(|ui| {
                ui.scroll().both_axes().w_fill().h_fill().children_with_response(|ui| {
                    children(app, ui, nav);
                });
            });
            ui.column()
                .w(270.0)
                .h_fill()
                .bg_surface()
                .bordered()
                .p(14)
                .children(|ui| {
                    crate::ui_kit::inspector(ui);
                });
        });
    });
}

fn topbar(ui: &mut Ui<'_>, nav: &leaf_router::Nav, accent: cpui::Color) {
    let router = leaf_router_cpui::use_router();
    let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();

    ui.row()
        .w_fill()
        .h(48)
        .items_center()
        .gap(10)
        .px(14)
        .bg_surface()
        .drag_window()
        .children(|ui| {
            if ui
                .button("Home")
                .icon(IconName::Zap)
                .icon_only()
                .ghost()
                .tooltip("Home")
                .clicked()
            {
                let _ = nav.push_path("/");
            }
            ui.text("LEAF ROUTER")
                .mono()
                .font_bold()
                .text_color(accent);
            ui.text("multiple windows").muted().text_sm();
            if pathname != "/" {
                ui.vertical_separator();
                ui.text(pathname).mono().text_sm().muted();
            }
            ui.spacer();
            ui.row().gap(2).p(3).rounded_md().bg_muted().children(|ui| {
                let can_back = router.as_ref().is_some_and(|r| r.can_go_back());
                let can_forward = router.as_ref().is_some_and(|r| r.can_go_forward());
                if ui
                    .button("Back")
                    .icon(IconName::ChevronLeft)
                    .icon_only()
                    .ghost()
                    .tooltip("Back")
                    .disabled(!can_back)
                    .clicked()
                {
                    if let Some(router) = &router {
                        router.back();
                    }
                }
                if ui
                    .button("Forward")
                    .icon(IconName::ChevronRight)
                    .icon_only()
                    .ghost()
                    .tooltip("Forward")
                    .disabled(!can_forward)
                    .clicked()
                {
                    if let Some(router) = &router {
                        router.forward();
                    }
                }
                if ui
                    .button("Refresh")
                    .icon(IconName::RotateCcw)
                    .icon_only()
                    .ghost()
                    .tooltip("Refresh")
                    .clicked()
                {
                    if let Some(router) = &router {
                        router.refresh();
                    }
                }
            });
            ui.row().gap(2).children(|ui| {
                if ui
                    .button("Minimize")
                    .icon(IconName::Minus)
                    .icon_only()
                    .ghost()
                    .tooltip("Minimize window")
                    .clicked()
                {
                    ui.minimize_window();
                }
                if ui
                    .button("Close")
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .tooltip("Close window")
                    .clicked()
                {
                    ui.close_window();
                }
            });
        });
}

fn sidebar(ui: &mut Ui<'_>, nav: &leaf_router::Nav) {
    let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();

    ui.column()
        .w(200.0)
        .h_fill()
        .bg_muted()
        .bordered()
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(48)
                .items_center()
                .px(12)
                .children(|ui| {
                    ui.text("NAVIGATION")
                        .mono()
                        .text_sm()
                        .font_semibold()
                        .muted();
                });
            ui.separator();
            ui.column().w_fill().p(8).gap(2).children(|ui| {
                crate::ui_kit::section_label(ui, "This window");
                nav_item(
                    ui,
                    nav,
                    IconName::Home,
                    "Home",
                    "/",
                    pathname == "/",
                );
                nav_item(
                    ui,
                    nav,
                    IconName::Info,
                    "About",
                    "/about",
                    pathname == "/about",
                );
                nav_item(
                    ui,
                    nav,
                    IconName::User,
                    "User 42",
                    "/users/42",
                    pathname == "/users/42",
                );

                crate::ui_kit::section_label(ui, "Open a new window");
                if ui
                    .button("About")
                    .icon(IconName::ExternalLink)
                    .ghost()
                    .w_fill()
                    .clicked()
                {
                    let _ = nav.open_new_window_path("/about");
                }
                if ui
                    .button("User 7")
                    .icon(IconName::ExternalLink)
                    .ghost()
                    .w_fill()
                    .clicked()
                {
                    let _ = nav.open_new_window_path("/users/7");
                }
            });
            ui.spacer();
            ui.separator();
            ui.column().w_fill().p(12).children(|ui| {
                ui.text("Each window has its own router and state.")
                    .muted()
                    .text_sm()
                    .w_fill();
            });
        });
}

fn nav_item(
    ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    icon: IconName,
    label: &str,
    path: &str,
    active: bool,
) {
    let clicked = if active {
        ui.button(label).icon(icon).w_fill().primary().clicked()
    } else {
        ui.button(label).icon(icon).w_fill().ghost().clicked()
    };
    if clicked {
        let _ = nav.push_path(path);
    }
}

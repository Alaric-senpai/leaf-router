use super::Params;
use cpui::{IconName, Ui};

/// Root layout: the application shell around every routed page.
///
/// A toolbar, a full-height sidebar with grouped navigation, the routed
/// page in its own scroll area, and the router inspector. The sidebar
/// collapse choice is layout state scoped `"shell"`; the scroll area
/// records its offset into app state and restores it once per navigation.
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    let accent = ui.theme().accent;
    let generation = leaf_router_cpui::use_router()
        .map(|router| router.generation())
        .unwrap_or(0);
    let collapsed = leaf_router_cpui::use_layout_state("shell", || false)
        .map(|state| *state.borrow())
        .unwrap_or(false);

    ui.column().w_fill().h_fill().children(|ui| {
        topbar(ui, nav, accent);
        ui.row().w_fill().h_fill().children(|ui| {
            sidebar(ui, nav, collapsed, accent);
            ui.column().w_fill().h_fill().bg_muted().children(|ui| {
                let (_, area) = ui
                    .scroll()
                    .both_axes()
                    .w_fill()
                    .h_fill()
                    .children_with_response(|ui| {
                        children(app, ui, nav);
                    });
                if app.scroll_generation != generation {
                    leaf_router_cpui::restore_scroll(ui, &area, app.scroll_offset);
                    app.scroll_generation = generation;
                }
                app.scroll_offset = leaf_router_cpui::scroll_offset(ui, &area);
            });
            ui.column()
                .w(270)
                .h_fill()
                .bg_surface()
                .bordered()
                .p(14)
                .children(|ui| {
                    crate::ui_kit::inspector(ui, app);
                });
        });
    });
}

fn topbar(ui: &mut Ui<'_>, nav: &leaf_router::Nav, accent: cpui::Color) {
    let router = leaf_router_cpui::use_router();
    let segments = leaf_router_cpui::use_selected_layout_segments().unwrap_or_default();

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
                .button("Leaf Router home")
                .icon(IconName::Zap)
                .icon_only()
                .ghost()
                .tooltip("Leaf Router home")
                .clicked()
            {
                let _ = nav.push_path("/");
            }
            ui.text("LEAF ROUTER")
                .mono()
                .font_bold()
                .text_color(accent);
            ui.text("tutorial app").muted().text_sm();
            if !segments.is_empty() {
                ui.vertical_separator();
                ui.text(format!("/ {}", segments.join(" / ")))
                    .mono()
                    .text_sm()
                    .muted();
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

fn sidebar(ui: &mut Ui<'_>, nav: &leaf_router::Nav, collapsed: bool, accent: cpui::Color) {
    let width = if collapsed { 60.0 } else { 200.0 };
    let pathname = leaf_router_cpui::use_pathname().unwrap_or_default();

    ui.column()
        .w(width)
        .h_fill()
        .bg_muted()
        .bordered()
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(48)
                .items_center()
                .gap(6)
                .px(12)
                .children(|ui| {
                    ui.text("◈").text_color(accent).font_bold();
                    if !collapsed {
                        ui.text("NAVIGATION")
                            .mono()
                            .text_sm()
                            .font_semibold()
                            .muted();
                    }
                });
            ui.separator();
            ui.column().w_fill().p(8).gap(2).children(|ui| {
                nav_group(ui, nav, &pathname, collapsed, "Workspace", &[
                    (IconName::Home, "Home", "/", "/"),
                    (IconName::Info, "About", "/about", "/about"),
                ]);
                nav_group(ui, nav, &pathname, collapsed, "Routing", &[
                    (IconName::Users, "Users", "/users", "/users"),
                    (IconName::FileText, "Docs", "/docs/guide", "/docs"),
                    (IconName::List, "Blog", "/blog", "/blog"),
                ]);
                nav_group(ui, nav, &pathname, collapsed, "Features", &[
                    (IconName::Gear, "Settings", "/settings", "/settings"),
                    (IconName::Search, "Search lab", "/search-lab", "/search-lab"),
                    (IconName::AlignLeft, "Scroll lab", "/scroll-lab", "/scroll-lab"),
                    (IconName::Lock, "Login", "/login", "/login"),
                ]);
            });
            ui.spacer();
            ui.separator();
            ui.column().w_fill().p(8).children(|ui| {
                let label = if collapsed { "Expand" } else { "Collapse" };
                if collapsed {
                    if ui
                        .button(label)
                        .icon(IconName::Sidebar)
                        .icon_only()
                        .ghost()
                        .tooltip(label)
                        .clicked()
                    {
                        toggle_sidebar();
                    }
                } else if ui
                    .button(label)
                    .icon(IconName::Sidebar)
                    .ghost()
                    .w_fill()
                    .clicked()
                {
                    toggle_sidebar();
                }
            });
        });
}

fn nav_group(
    ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    pathname: &str,
    collapsed: bool,
    title: &str,
    items: &[(IconName, &str, &str, &str)],
) {
    if collapsed {
        ui.column().w_fill().gap(3).children(|ui| {
            for (icon, label, path, _) in items {
                if ui
                    .button(*label)
                    .icon(*icon)
                    .icon_only()
                    .ghost()
                    .tooltip(*label)
                    .clicked()
                {
                    let _ = nav.push_path(path);
                }
            }
        });
    } else {
        ui.column().w_fill().gap(2).children(|ui| {
            crate::ui_kit::section_label(ui, title);
            for (icon, label, path, prefix) in items {
                let active = if *prefix == "/" {
                    pathname == "/"
                } else {
                    pathname == *prefix || pathname.starts_with(&format!("{prefix}/"))
                };
                let clicked = if active {
                    ui.button(*label).icon(*icon).w_fill().primary().clicked()
                } else {
                    ui.button(*label).icon(*icon).w_fill().ghost().clicked()
                };
                if clicked {
                    let _ = nav.push_path(path);
                }
            }
        });
    }
}

fn toggle_sidebar() {
    if let Some(state) = leaf_router_cpui::use_layout_state("shell", || false) {
        let next = !*state.borrow();
        state.set(next);
    }
}

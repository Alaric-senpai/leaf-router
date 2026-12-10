use super::Params;
use cpui::{IconName, Ui};
use leaf_router_cpui::Link;

/// Root layout: the application shell around every routed page.
///
/// Top bar (drag handle, breadcrumb, history buttons, window controls),
/// a collapsible sidebar of `Link`s, the page itself in its own scroll
/// area, and the router inspector. The sidebar collapse choice is layout
/// state scoped `"shell"`; the scroll area records the offset into app
/// state and restores it once per navigation.
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    let generation = leaf_router_cpui::use_router()
        .map(|router| router.generation())
        .unwrap_or(0);
    let collapsed = leaf_router_cpui::use_layout_state("shell", || false)
        .map(|state| *state.borrow())
        .unwrap_or(false);

    ui.column().w_fill().h_fill().children(|ui| {
        topbar(ui, nav);
        ui.row().w_fill().h_fill().children(|ui| {
            sidebar(ui, nav, collapsed);
            ui.column().w_fill().h_fill().children(|ui| {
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
                .w(300)
                .h_fill()
                .bg_surface()
                .p(12)
                .children(|ui| {
                    crate::ui_kit::inspector(ui, app);
                });
        });
    });
}

fn topbar(ui: &mut Ui<'_>, _nav: &leaf_router::Nav) {
    let router = leaf_router_cpui::use_router();
    let (can_back, can_forward) = router
        .as_ref()
        .map(|r| (r.can_go_back(), r.can_go_forward()))
        .unwrap_or((false, false));
    let segments = leaf_router_cpui::use_selected_layout_segments().unwrap_or_default();

    ui.row()
        .w_fill()
        .h(50)
        .items_center()
        .gap(10)
        .px(12)
        .bg_surface()
        .drag_window()
        .children(|ui| {
            if ui
                .button("Leaf Router")
                .icon(IconName::Zap)
                .icon_only()
                .ghost()
                .tooltip("Leaf Router tutorial app")
                .clicked()
            {
                // Logo button: informational only.
            }
            ui.text("Leaf Router").font_bold().mono();
            if !segments.is_empty() {
                let crumb = format!("/{}", segments.join(" / "));
                ui.text(crumb).muted().mono().text_sm();
            }
            ui.spacer();
            if let Some(router) = &router {
                if ui
                    .button("Back")
                    .icon(IconName::ChevronLeft)
                    .icon_only()
                    .ghost()
                    .tooltip("Back")
                    .disabled(!can_back)
                    .clicked()
                {
                    router.back();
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
                    router.forward();
                }
                if ui
                    .button("Refresh")
                    .icon(IconName::RotateCcw)
                    .icon_only()
                    .ghost()
                    .tooltip("Refresh")
                    .clicked()
                {
                    router.refresh();
                }
            }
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
}

fn sidebar(ui: &mut Ui<'_>, nav: &leaf_router::Nav, collapsed: bool) {
    let width = if collapsed { 64.0 } else { 230.0 };
    ui.column()
        .w(width)
        .h_fill()
        .gap(4)
        .p(8)
        .bg_surface()
        .children(|ui| {
            if collapsed {
                icon_link(ui, nav, IconName::Home, "Home", "/");
                icon_link(ui, nav, IconName::Info, "About", "/about");
                icon_link(ui, nav, IconName::Users, "Users", "/users");
                icon_link(ui, nav, IconName::FileText, "Docs", "/docs/guide");
                icon_link(ui, nav, IconName::List, "Blog", "/blog");
                icon_link(ui, nav, IconName::Gear, "Settings", "/settings");
                icon_link(ui, nav, IconName::Search, "Search lab", "/search-lab");
                icon_link(ui, nav, IconName::AlignLeft, "Scroll lab", "/scroll-lab");
            } else {
                crate::ui_kit::section_label(ui, "Start");
                let _ = ui.add(Link::new("Home", crate::Route::Home).exact());
                let _ = ui.add(Link::new("About", crate::Route::About).exact());
                crate::ui_kit::section_label(ui, "Explore");
                let _ = ui.add(Link::new("Users", crate::Route::Users).exact());
                let _ = ui.add(Link::new(
                    "Docs",
                    crate::Route::DocsRest(vec!["guide".to_owned()]),
                ));
                let _ = ui.add(Link::new(
                    "Blog",
                    crate::Route::BlogSlug(Vec::new()),
                ));
                crate::ui_kit::section_label(ui, "Try the router");
                let _ = ui.add(Link::new("Settings", crate::Route::Settings).exact());
                let _ = ui.add(Link::new("Search lab", crate::Route::SearchLab).exact());
                let _ = ui.add(Link::new("Scroll lab", crate::Route::ScrollLab).exact());
                let _ = ui.add(Link::new("Login", crate::Route::Login).exact());
            }
            ui.spacer();
            let label = if collapsed { "Expand" } else { "Collapse" };
            if ui
                .button(label)
                .icon(IconName::Sidebar)
                .icon_only()
                .ghost()
                .tooltip(label)
                .clicked()
            {
                if let Some(state) = leaf_router_cpui::use_layout_state("shell", || false) {
                    let next = !*state.borrow();
                    state.set(next);
                }
            }
        });
}

fn icon_link(ui: &mut Ui<'_>, nav: &leaf_router::Nav, icon: IconName, label: &str, path: &str) {
    if ui
        .button(label)
        .icon(icon)
        .icon_only()
        .ghost()
        .tooltip(label)
        .clicked()
    {
        let _ = nav.push_path(path);
    }
}

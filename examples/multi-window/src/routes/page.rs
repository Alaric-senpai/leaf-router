use super::Params;

/// Home: one router per window. Every control below demonstrates a
/// different way to open another window or navigate this one.
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    // Route-scoped scratch state. Each window owns a separate router, so
    // this counter is independent per window — increment it here, open the
    // same page in a new window, and compare.
    let Some(counter) = leaf_router_cpui::use_route_state(|| 0u32) else {
        return;
    };

    ui.column().w_fill().p(24).gap(16).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "MULTIPLE WINDOWS",
            "Many windows, many routers",
            "Each window owns an independent Router: its own page, history, \
             generation, and route state. The inspector on the right always \
             shows the window you are looking at.",
        );

        ui.column().gap(8).children(|ui| {
            ui.text("Open pages in new windows").font_semibold();

            // A Link flagged with .new_window() opens its target in a new
            // window on a modified click (Ctrl/Cmd or middle-click); a
            // plain click navigates this window as usual. The button below
            // queues the same intent directly, no modifier needed.
            let _ = ui.add(
                leaf_router_cpui::Link::new("About in a new window", crate::Route::About)
                    .new_window(),
            );
            let _ = ui.add(
                leaf_router_cpui::Link::new(
                    "User 42 in a new window",
                    crate::Route::UsersId("42".to_owned()),
                )
                .new_window(),
            );

            ui.text(
                "These Links open a new window on Ctrl/Cmd-click or middle-click; \
                 a plain click navigates this window.",
            )
            .muted();

            // The same intent without a Link: queue it on Nav and let the
            // window manager open the window (see main.rs).
            if ui.button("Open user 7 in a new window").clicked() {
                let _ = nav.open_new_window_path("/users/7");
            }
        });

        ui.column().gap(8).children(|ui| {
            ui.text("Or stay in this window").font_semibold();
            let _ = ui.add(leaf_router_cpui::Link::new(
                "About in this window",
                crate::Route::About,
            ));
            if ui.button("Open user 42 here").clicked() {
                let _ = nav.push_path("/users/42");
            }
        });

        ui.column().gap(8).children(|ui| {
            ui.text("Per-window route state").font_semibold();
            ui.text(format_args!("This window's counter: {}", counter.borrow()))
                .muted();
            if ui.button("Increment").clicked() {
                counter.set(counter.borrow().saturating_add(1));
            }
            ui.text(
                "Open this page in a second window: its counter starts at 0, \
                 proving each window has its own router store.",
            )
            .muted();
        });
    });
}

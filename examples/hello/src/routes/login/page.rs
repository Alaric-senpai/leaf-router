use super::Params;

pub const TITLE: &str = "Sign in";

pub fn page(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let next = leaf_router_cpui::use_search_params()
        .and_then(|params| params.get("next").map(str::to_owned))
        .filter(|next| next.starts_with('/'))
        .unwrap_or_else(|| "/settings".to_owned());

    ui.column().w_fill().p(24).gap(14).children(|ui| {
        crate::ui_kit::page_header(
            ui,
            "Guard demo",
            "Sign in",
            "The guard sent you here with ?next=… so you return to the page you asked for.",
        );
        if app.signed_in {
            ui.text("You are already signed in.").muted();
        }
        crate::ui_kit::stat_row(ui, "next parameter", &next);
        ui.row().gap(8).children(|ui| {
            if ui.button("Sign in and continue").primary().clicked() {
                app.signed_in = true;
                let _ = nav.replace_path(&next);
            }
        });
        ui.text(
            "Signing in flips one bool in AppState; the guard then allows the destination.",
        )
        .muted();
    });
}

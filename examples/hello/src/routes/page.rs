use super::Params;
use cpui::{Align};
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    // docs:start home-page
    ui.column()
    .w_fill()
    .justify_center()
    .items_center()
    .h_fill()
    .children(|ui| {
        ui.title("LEAF ROUTER")
            .line_height(150)
            .font_bold()
            .mono()
            .w_fill()
            .text_align(Align::Center)
            .text_size(120);
            
        
        ui.text("Welcome to leaf router. File based routing for cpui apps. inspired by next-router")
        .text_align(Align::Center)
        .muted()
        .line_height(70)
        .font_medium();
        // ERROR PRONE LEFT FOR LATER FIXING
        // let _ = ui.add(leaf_router_cpui::Link::new(
        //     "About",
        //     crate::Route::About,
        // ));
        
        if ui.button("Go to About").clicked() {
            let _ = nav.push_path("/about");
        }
        if ui.button("Open user 42").clicked() {
            let _ = nav.push_path("/users/42");
        }
    });
    // docs:end home-page
}

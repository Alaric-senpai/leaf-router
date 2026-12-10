use super::Params;
#[allow(unused_imports)]
use cpui::{Ui, IconName};
/// Root layout: wraps every page (except `not_found`) in a shell column.
pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    // ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut leaf_router_cpui::Ui<'_>, &leaf_router::Nav),
) {
    let _ = nav;
    ui.column()
    .w_fill()
    .drag_window()
    .children(|ui| {
        ui.row().w_fill().h(50).gap(6).justify_between().px(10)
            .children(|ui|{
                ui.text("Leaf router")
                    .line_height(10)
                    .font_bold()
                    .mono()
                ;
                ui.spacer();
                ui.row().justify_end().gap(5).children(|ui|{
                    // minimize screen
                    if ui.button("Collapse")
                        .icon(IconName::Minus)
                        .icon_only()
                        .ghost()
                        .tooltip("Collapse window")
                        .clicked(){
                            ui.minimize_window()
                        }
                    
                    // expand screen
                    
                    if ui.button("Maximize")
                        .icon(IconName::Expand)
                        .icon_only()
                        .tooltip("Expand screen")
                        .ghost()
                        .clicked(){
                            // replace with correct maximize later
                            ui.minimize_window();
                        }
                    
                    if ui.button("close")
                        .icon(IconName::Close)
                        .icon_only()
                        .ghost()
                        .tooltip("close window")
                        .clicked(){
                            ui.close_window();
                        }
                });
            });
        children(_app, ui, nav);
    });
}

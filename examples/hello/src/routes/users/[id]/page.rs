use super::Params;
use cpui::IconName;
pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.column().children(|ui| {
        ui.heading("User");
        ui.text(format_args!("This is user {}.", params.id));
        
        if ui.button("go back")
            .icon(IconName::ChevronLeft)
            .primary()
            .w(200)
            .clicked(){
                nav.back()
            }
    });
}

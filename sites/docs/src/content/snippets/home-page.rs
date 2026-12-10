ui.column()
    .w_fill()
    .justify_center()
    .items_center()
    .gap(10)
    .children(|ui| {
        ui.text("LEAF ROUTER")
            .line_height(80)
            .font_bold()
            .mono()
            .w_fill()
            .text_align(Align::Center)
            .text_size(64);
        ui.text(
            "File-based routing for CPUI apps, inspired by the Next.js App Router.",
        )
        .text_align(Align::Center)
        .muted()
        .font_medium();
        ui.row().gap(8).pt(6).children(|ui| {
            let _ = ui.add(Link::new("Read the tour", crate::Route::About));
            if ui.button("Open user 42").primary().clicked() {
                let _ = nav.push_path("/users/42");
            }
        });
    });

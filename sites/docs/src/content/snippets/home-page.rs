ui.row().gap(8).pt(4).children(|ui| {
    let _ = ui.add(Link::new("Read the tour", crate::Route::About));
    if ui.button("Open user 42").primary().clicked() {
        let _ = nav.push_path("/users/42");
    }
});

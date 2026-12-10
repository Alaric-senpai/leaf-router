---
title: Quick start
description: "Create a routed CPUI app in five minutes, by CLI or by hand."
---
Create the routes directory and a build script that generates the route table:

```rust
// build.rs
fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
```

Add the core and adapter crates, plus the build dependency. In your application crate, include the generated code and render the current route each frame:

```rust
pub struct AppState;

leaf_router::include_routes!{}

struct MyApp {
    state: AppState,
    router: leaf_router::Router<Route>,
}

impl cpui::App for MyApp {
    fn ui(&mut self, ui: &mut leaf_router_cpui::Ui<'_>) {
        let mut nav = leaf_router::Nav::new();
        render(self.router.route(), &mut self.state, ui, &mut nav);
        let _ = self.router.apply_without_guard(&mut nav);
    }
}
```

A page is a `page.rs` file exporting a `page` function. For a dynamic segment such as `src/routes/users/[id]/page.rs`, the generated parameters type exposes the value:

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.heading("User");
    ui.text(format_args!("This is user {}.", params.id));
}
```

Navigation is queued as an intent and applied once after rendering, so calling navigation helpers during a frame is safe in CPUI's immediate-mode model. See [Navigation](/concepts/navigation/).

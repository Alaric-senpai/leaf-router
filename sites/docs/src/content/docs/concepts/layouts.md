---
title: Layouts
description: "Nesting, persistence, and layout segments."
---
A `layout.rs` file wraps every page in its folder and every layout below it. The layout receives its own generated `Params` and a `children` callback that renders the wrapped content:

```rust
use super::Params;

pub fn layout(
    app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(
        &mut crate::AppState,
        &mut leaf_router_cpui::Ui<'_>,
        &mut leaf_router::Nav,
    ),
) {
    ui.column().children(|ui| {
        ui.heading("Section");
        children(app, ui, nav);
    });
}
```

Because layouts stay mounted while you navigate between pages beneath them, they are the right place for shared chrome such as a sidebar or header. Grouping folders may also carry a layout without contributing a URL segment.

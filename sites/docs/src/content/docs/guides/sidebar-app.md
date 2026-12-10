---
title: A sidebar + content app
description: "Build a persistent sidebar layout with routed content — active highlighting, collapsible state, and page scrolling."
---

The most common application shell is a sidebar that stays put while pages
change underneath it. In Leaf Router that shell is a root `layout.rs`:
the layout renders once per frame around every page, so the sidebar is
drawn by the layout and the page only supplies its content area through
the `children` callback.

## The root layout

```rust
use super::Params;

pub fn layout(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    ui.row().children(|ui| {
        // Sidebar column
        ui.column().children(|ui| {
            ui.heading("Leaf Shell");
            ui.add(leaf_router_cpui::Link::new("Home", Route::Home));
            ui.add(leaf_router_cpui::Link::new(
                "Settings",
                Route::Settings,
            ));
        });

        // Routed content renders here through the callback.
        children(_app, ui, nav);
    });
}
```

Three things make this work:

- **Links queue themselves.** `Link` reads the frame's navigation queue
  from the rendering scope, so the layout needs no wiring beyond being
  rendered inside `with_scope` (the standard frame does this — see
  [Hooks](/concepts/hooks/)).
- **Active highlighting is automatic.** `Link` compares its target with
  the current pathname, so the Settings link styles itself when a
  settings page is current — no manual path checks in the layout.
- **The layout persists.** Because the layout wraps every page, widgets
  inside it keep their identity across navigations: focus, scroll
  offsets, and any state the layout owns survive page changes. See
  [Layouts](/concepts/layouts/) for the full lifetime rules.

## Highlighting sections yourself

When you need more than link styling — a selected-section indicator, a
breadcrumb, a title — read the current path with hooks. Inside a layout,
`use_selected_layout_segment()` gives the first path segment, which is
usually the section the sidebar is highlighting:

```rust
let section = leaf_router_cpui::use_selected_layout_segment()
    .unwrap_or_default();
let selected = section == "settings";
```

## Collapsible sidebar state

Layout-owned UI state (collapsed/expanded, splitter position) belongs in
layout state, so it survives page changes without living in your app
state:

```rust
let Some(collapsed) = leaf_router_cpui::use_layout_state("sidebar", || false)
else {
    return;
};
if ui.button("Toggle sidebar").clicked() {
    *collapsed.borrow_mut() = !*collapsed.borrow();
}
```

## Scrolling content

Pages under a persistent shell usually scroll independently of the
sidebar. Give the content area its own scroll region in the layout (or
in each page) and record/restore its offset with the helpers on the
[Scroll restoration](/concepts/scroll-restoration/) page — offsets are
stored per history entry, so Back returns the reader to where they were.

## See also

- [Layouts](/concepts/layouts/) — nesting, persistence, and group layouts.
- [Navigation](/concepts/navigation/) — `Link`, active states, and intents.
- [State](/concepts/state/) — layout state in depth.

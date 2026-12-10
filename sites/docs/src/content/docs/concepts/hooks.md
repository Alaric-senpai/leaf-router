---
title: Hooks
description: "Every hook with its signature and gotchas."
---
Hooks give pages and layouts read access to router state during rendering: the current pathname, route parameters, search parameters, navigation capabilities, and whether a navigation intent is currently queued.

Hook values are snapshots taken for the current frame, so they can be called any number of times while rendering. When no router scope is active, hooks return no value rather than panicking, which keeps shared components safe to reuse outside routed content.

When no router scope is active, hooks return no value rather than panicking, which keeps shared components safe to reuse outside routed content.

## Rendering scope

Hooks read the router snapshot installed for the current frame. Install that scope around rendering, then apply queued navigation afterwards:

```rust
let nav = Rc::new(RefCell::new(Nav::new()));
let route = self.router.route().clone();
leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
    render(&route, &mut self.state, ui, &mut nav.borrow_mut())
});
let _ = self.router.apply_without_guard(&mut nav.borrow_mut());
```

Storing the navigation queue in application state and reusing it across frames keeps steady frames free of allocations. Outside a scope, every hook returns `None`; inside a scope, hooks return owned snapshot values.

## Available hooks

- `use_pathname()` returns the current path as `Option<String>`.
- `use_params()` returns the route parameters as `Option<ParamMap>`, for example `params.get_str("id")` on a dynamic route.
- `use_search_params()` returns the parsed search parameters as `Option<SearchParams>`.
- `use_selected_layout_segment()` returns the first segment of the current path, and `use_selected_layout_segments()` returns all segments.
- `use_is_navigating()` reports whether a navigation intent is currently queued.
- `use_router()` returns a handle with the pathname, generation, history capabilities, parameters, and search parameters, plus methods to queue navigation: `push_path`, `push`, `replace_path`, `back`, `forward`, `refresh`, and `not_found`.
- `use_route_state(init)` and `use_layout_state(scope, init)` return the scoped state handles described on the State page.

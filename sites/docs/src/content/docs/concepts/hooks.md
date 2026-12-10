---
title: Hooks
description: "Read the current route, parameters, search params, and history capabilities during rendering — every hook, its return type, and its gotchas."
---

Hooks are plain functions that let any page, layout, or reusable widget read
router state **while it renders**: the current path, the route's parameters,
the query string, whether Back is possible, and more. You call them like
ordinary functions — there is no registration, subscription, or re-render
machinery, because in an immediate-mode UI the whole interface is rebuilt
every frame anyway. Hooks simply read the snapshot of the current frame.

Two rules govern every hook:

- **A hook needs a scope.** Hooks read values installed by `with_scope` for
  the duration of one render (see below). Outside a scope, every hook
  returns `None` instead of panicking — shared components stay safe to
  render in previews, tests, and other contexts.
- **Hooks are pure reads.** Calling a hook changes nothing, allocates only
  the small owned values it returns, and is safe to call any number of
  times per frame. Queue navigation through `Nav` or `RouterHandle`
  methods instead of mutating anything from a hook.

## Installing the scope

Your `App::ui` installs the scope around rendering, then applies the
queued navigation afterwards:

```rust
let nav = Rc::new(Nav::new());
let route = self.router.route().clone();
leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
    render(&route, &mut self.state, ui, &nav);
});
let _ = self.router.apply_without_guard(&nav);
```

`with_scope(router, nav, f)` runs `f` with the router's snapshot and the
frame's `Nav` queue installed thread-locally. The snapshot is cached and
reused while the route is unchanged, so steady frames do not re-read or
re-allocate it. Pages, layouts, `Link`, and plain helper widgets rendered
inside the closure can all use hooks freely.

## use_router — the handle

`use_router() -> Option<RouterHandle>` returns a handle bundling snapshot
reads with navigation queueing. It is the one hook most components need:

| Method | Returns |
|---|---|
| `pathname()` | `&str` — current path, e.g. `"/users/42"` |
| `generation()` | `u64` — bumped on every applied navigation |
| `can_go_back()` / `can_go_forward()` | Whether history allows moving |
| `params()` | `ParamMap` — current route parameters |
| `search_params()` | `SearchParams` — current query parameters |
| `segments()` | `Vec<String>` — path segments of the current location |
| `push_path(path)` | Queues a push by path string (`Result`) |
| `push(&route)` | Queues a push to a typed route |
| `replace_path(path)` | Queues a replacement by path string (`Result`) |
| `back()` / `forward()` / `refresh()` / `not_found()` | Queues the matching `Nav` intent |

```rust
let Some(router) = leaf_router_cpui::use_router() else {
    return;
};
if router.can_go_back() {
    if ui.button("Back").clicked() {
        router.back();
    }
}
```

Reach for `use_router` when a component needs more than one fact (path +
capability, say) or needs to queue navigation without holding a `Nav`.

## The reading hooks

Each reading hook returns an `Option` snapshot value — `None` outside a
scope.

### use_pathname

`use_pathname() -> Option<String>` — the current path. The everyday use is
active-link highlighting and breadcrumb building:

```rust
let active = leaf_router_cpui::use_pathname().as_deref() == Some("/about");
```

### use_params

`use_params() -> Option<ParamMap>` — the route's parameters as an untyped
map. Prefer the typed `Params` struct in pages (see
[Dynamic and catch-all](/concepts/dynamic-and-catch-all/)); use this hook
in shared components that render under many routes:

```rust
let id = leaf_router_cpui::use_params()
    .and_then(|params| params.get_str("id").map(str::to_owned));
```

### use_search_params

`use_search_params() -> Option<SearchParams>` — the current query string,
parsed. See [Search params](/concepts/search-params/) for the full
`SearchParams` surface (`get`, `get_all`, `has`, and friends).

### use_selected_layout_segment / use_selected_layout_segments

`use_selected_layout_segment() -> Option<String>` returns the **first**
segment of the current path (`None` at the root path and outside a scope);
`use_selected_layout_segments() -> Option<Vec<String>>` returns all of
them. Layouts use them to highlight the current section:

```rust
let section = leaf_router_cpui::use_selected_layout_segment()
    .unwrap_or_default();
let selected = section == "settings";
```

### use_is_navigating

`use_is_navigating() -> Option<bool>` reports whether an intent is already
queued this frame — useful to disable a submit button after the first
click, or to avoid queueing conflicting navigation from two widgets:

```rust
let busy = leaf_router_cpui::use_is_navigating().unwrap_or(false);
```

## The state hooks

`use_route_state` and `use_layout_state` return router-owned state handles
whose lifetimes follow the route or a named layout scope. They are covered
in depth on the [State](/concepts/state/) page:

```rust
// Route-scoped: resets when the route or its parameters change.
let draft = leaf_router_cpui::use_route_state(|| String::new());

// Layout-scoped: persists while the scope is retained.
let selected = leaf_router_cpui::use_layout_state("sidebar", || 0usize);
```

Both are generic over `T: Clone + 'static` and return
`Option<State<T>>` (`None` outside a scope). The initializer runs once, on
first use, and must be cheap and free of side effects.

## Gotchas

- **Call once, reuse the value.** `params()` and `search_params()` on the
  handle clone small owned values, so grabbing one snapshot per component
  per frame is the intended pattern.
- **Hooks do not make the UI reactive.** There is nothing to subscribe to —
  the next frame simply reads fresh values. If a value must change without
  a frame, CPUI's `request_repaint` is the tool; the router never requests
  repaints itself.
- **No scope, no values — by design.** A component rendered outside
  `with_scope` (a preview, a dialog drawn separately) gets `None` from
  every hook and must render sensibly without router data, e.g. by taking
  plain constructor arguments.

## See also

- [State](/concepts/state/) — the route- and layout-state hooks in depth.
- [Search params](/concepts/search-params/) — the `SearchParams` type.
- [Navigation](/concepts/navigation/) — what the queued intents do.

---
title: CPUI adapter
description: "Exhaustive reference for the leaf-router-cpui crate — hooks, Link, window routers, and compat helpers."
---

The `leaf-router-cpui` crate connects the core router to CPUI and the
CPUI version line `>=0.1.3` with no upper bound (see
[Compatibility](/compatibility/version-matrix/)). Two design rules shape
its API:

- **CPUI types are never re-exported.** Your pages name `cpui::Ui` from
  your own `cpui` dependency (the same crate that provides `App` and
  `run`), so editor go-to-definition and the language server resolve
  against exactly the version you selected.
- **Version differences are absorbed inside.** Methods that arrived after
  0.1.3 (back/forward input, middle-click, scroll offsets) are reached
  through small helpers that degrade gracefully on older versions.

## Scope and hooks

`with_scope(router, nav, f)` installs the current frame's snapshot and the
shared `Rc<Nav>` while `f` renders:

```rust
pub fn with_scope<R: Route, T>(
    router: &Router<R>,
    nav: Rc<Nav>,
    f: impl FnOnce() -> T,
) -> T
```

All hooks return `None` outside a scope. Signatures at a glance (full
guide: [Hooks](/concepts/hooks/)):

| Function | Returns |
|---|---|
| `use_router()` | `Option<RouterHandle>` |
| `use_pathname()` | `Option<String>` |
| `use_params()` | `Option<ParamMap>` |
| `use_search_params()` | `Option<SearchParams>` |
| `use_selected_layout_segment()` | `Option<String>` (first segment) |
| `use_selected_layout_segments()` | `Option<Vec<String>>` |
| `use_is_navigating()` | `Option<bool>` |
| `use_route_state(init)` | `Option<State<T>>` |
| `use_layout_state(scope, init)` | `Option<State<T>>` |

`RouterHandle` (cloneable) exposes the snapshot and queueing shortcuts:

| Method | Notes |
|---|---|
| `pathname() -> &str`, `generation() -> u64` | reads |
| `can_go_back()`, `can_go_forward()` | history checks |
| `params() -> ParamMap`, `search_params() -> SearchParams` | clones from the snapshot |
| `segments() -> Vec<String>` | path segments |
| `push_path(path) -> Result` | queues a push |
| `push(&route)` | queues a typed push |
| `replace_path(path) -> Result` | queues a replacement |
| `back()`, `forward()`, `refresh()`, `not_found()` | queue the matching intent |

## Link

`Link<R: Route>` is a CPUI `Widget` (so `ui.add(Link::new(...))` returns a
clickable `Element`). It queues navigation into the frame's `Nav`
(install the scope first — outside a scope it renders but cannot
navigate).

```rust
ui.add(Link::new("About", Route::About));
ui.add(Link::new("User 42", Route::UsersId { id: "42".to_owned() })
    .exact());
```

Constructors and builders:

| Item | Effect |
|---|---|
| `Link::new(label, target)` | link showing `label`, navigating to `target` on click |
| `.replace()` | replaces the current history entry instead of pushing |
| `.keep_state()` | carries route state to the destination |
| `.exact()` | active only on an exact path match (default: root is exact, others match by segment prefix) |
| `.new_window()` | modified click (Command/Ctrl or middle) opens a new window instead of navigating here |

Getters: `label()`, `target()`, `is_replace()`, `is_keep_state()`,
`is_exact()`, `is_new_window()`. Active links use the theme's primary
button look; inactive links use the link look. Full behavior:
[Navigation](/concepts/navigation/).

## WindowRouters

One `Router<R>` per CPUI window, for multi-window apps:

| Method | Notes |
|---|---|
| `new()` | empty collection (also `Default`) |
| `router_for(ui, initial)` | `&mut Router<R>` for `ui`'s window; `initial: FnOnce() -> R` supplies the first route (or a queued new-window request wins) |
| `open_in_new_window(ui, route)` | requests a window that starts at `route` |
| `open_queued(ui, &nav)` | consumes a queued open-new-window intent; `bool` whether one was taken |
| `window_count()`, `pending_count()`, `is_empty()` | bookkeeping |

Wiring order matters (clone route → scoped render → `open_queued` →
re-fetch router → apply): [Multiple windows](/concepts/multiple-windows/).

## Compat helpers

Small functions wrapping CPUI calls whose availability varies by version.
On versions that have the real API, the real call is used; on 0.1.3 the
helpers degrade (no-op / neutral values) so the same app code compiles
and runs everywhere.

| Function | Purpose |
|---|---|
| `poll_back_forward(ui, nav)` | queue back/forward intents from hardware input when present; harmless before 0.1.4 |
| `scroll_offset(ui, area)` | read a scroll area's offset (`0.0` where unsupported) |
| `restore_scroll(ui, area, offset)` | restore a saved offset (no-op where unsupported) |
| `set_title(ui, title)` | set the window title (page `TITLE` handling) |

They are also available under `leaf_router_cpui::compat::`, alongside the
fallback traits (`BackPressedFallback`, `ForwardPressedFallback`,
`ScrollOffsetFallback`, `SetScrollOffsetFallback`,
`MiddleClickedFallback`) used internally — application code should prefer
the functions above.

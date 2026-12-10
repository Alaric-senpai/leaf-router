---
title: Multiple windows
description: "One independent router per window, shared application state, new-window links, and graceful single-window fallback."
---

CPUI builds every open window through the same application object, so a
multi-window app keeps **one router per window**. Each window then has
its own history, current route, generation, and scoped state — while your
`AppState` remains shared, exactly as CPUI intends. `WindowRouters` from
`leaf-router-cpui` owns the window-to-router mapping for you.

## The pieces

| Item | Role |
|---|---|
| `WindowRouters<Route>` | Owns every window's `Router` plus routes waiting for windows that haven't had their first frame yet |
| `router_for(ui, initial)` | Returns the current window's router, creating it on first frame |
| `open_in_new_window(ui, route)` | Requests a new window showing `route` |
| `open_queued(ui, &nav)` | Consumes a queued new-window request from `Nav` |
| `window_count()` / `pending_count()` / `is_empty()` | Bookkeeping for tests and diagnostics |

A `Link` with `.new_window()` (documented under
[Navigation](/concepts/navigation/)) queues the request on `Nav`; plain
code can skip the queue and call `open_in_new_window` directly.

## Wiring

The per-frame flow mirrors the single-window app, with the current
window's router fetched by identity (`ui.window()` under the hood). The
`examples/multi-window` application is the complete, runnable version;
its shape is:

```rust
fn ui(&mut self, ui: &mut cpui::Ui<'_>) {
    let nav = Rc::new(Nav::new());
    let route = self
        .routers
        .router_for(ui, || Route::Home)
        .route()
        .clone();
    {
        let router = self.routers.router_for(ui, || Route::Home);
        leaf_router_cpui::with_scope(router, nav.clone(), || {
            render(&route, &mut self.state, ui, &nav);
        });
    }
    // Rendering may have queued a new-window request; consume it
    // before applying the frame's navigation.
    let _ = self.routers.open_queued(ui, &nav);
    let router = self.routers.router_for(ui, || Route::Home);
    let _ = router.apply_without_guard(&nav);
}
```

Three details do the work:

- **`router_for`** creates the router lazily, on the window's first
  frame. If the window was opened for a specific route (see below), that
  route becomes its initial route; otherwise your `initial` closure
  supplies it. The closure runs only when a router is actually created.
- **The route is cloned before rendering** so the scoped render doesn't
  hold a borrow on the map while widgets queue navigation.
- **`open_queued`** is checked before applying, so a new-window intent
  never also navigates the current window.

## Opening a route in a new window

```rust
routers.open_in_new_window(ui, Route::User("42".to_string()));
```

Each call opens a distinct window titled with the target path. The
requested route is remembered as *pending*; when that window renders its
first frame, `router_for` adopts it as the initial route — with an empty
history beneath it, so Back at the root of the new window does nothing.
The current window does not navigate.

Through a link, the same thing happens on a **modified click** —
command/Ctrl held, or a middle click — while a plain click navigates the
current window. Without `.new_window()`, modified clicks behave exactly
like plain clicks. (Middle-click detection needs CPUI 0.1.4 or later;
the command modifier works on every supported version.)

## What is per-window, what is shared

| Per window (separate `Router`) | Shared (`AppState`) |
|---|---|
| History, current route/location | Your application data |
| Route and layout scoped state | Windows themselves |
| Generation counter | — |

Design for sharing: assume any window can render any screen, and keep
shared data in `AppState` fields (not in route state) when windows must
see each other's changes.

## Single-window platforms

iOS and Android support a single window: CPUI ignores open-window
requests there. The pending route simply never takes effect and the
current window keeps working normally. Treat new-window behavior as an
enhancement, never as the only way to reach a route — every screen must
also be reachable by ordinary navigation.

## See also

- [Navigation](/concepts/navigation/) — the intent queue and `Link`
  options, including `.new_window()`.
- [State](/concepts/state/) — scoped state lifetimes per router.
- [The immediate-mode model](/concepts/immediate-mode/) — why windows
  share one `ui` description.

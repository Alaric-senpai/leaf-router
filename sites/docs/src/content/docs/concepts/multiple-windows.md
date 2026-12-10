---
title: Multiple windows
description: "One router per window, with single-window fallback."
---

CPUI builds every open window through the same application, so a multi-window application keeps one router per window. Histories, current routes, and scoped state are then independent per window, while the application state remains shared, exactly as CPUI intends.

`WindowRouters` from `leaf-router-cpui` owns the mapping from window identity to router:

```rust
struct App {
    routers: WindowRouters<Route>,
    // ... application state shared by all windows
}

impl cpui::App for App {
    fn ui(&mut self, ui: &mut cpui::Ui<'_>) {
        let router = self.routers.router_for(ui, || Route::Home);
        // Render the current window's route with `router` and the
        // usual scoped navigation queue, then apply its intents.
        // Before applying, consume any new-window request:
        self.routers.open_queued(ui, &mut nav);
        router.apply_without_guard(&mut nav);
    }
}
```

`router_for` creates a window's router on its first frame. When the window was opened for a specific route, that route becomes the initial route; otherwise the supplied initial route is used. Later calls for the same window return the existing router.

## Opening a route in a new window

`open_in_new_window` opens a window showing the given route. The current window does not navigate:

```rust
routers.open_in_new_window(ui, Route::User("42".to_string()));
```

Each call opens a distinct window. The new window's router starts at the requested route, with an empty history beneath it.

## Links that open in a new window

A `Link` with `.new_window()` opens its target in a new window on a modified click (command key held, or a middle click); a plain click still navigates the current window. The link queues a new-window request, which the application consumes after rendering with `open_queued` (shown above). Without `.new_window()`, modified clicks navigate the current window like plain clicks.

## Single-window platforms

iOS and Android support a single window: CPUI ignores open-window requests there. The queued initial route simply never takes effect, and the current window keeps working. Applications should therefore treat new-window behavior as an enhancement, never as the only way to reach a route. The same graceful behavior applies to any platform that declines a second window.

## See also

- [Navigation](/concepts/navigation/) for queued intents and `Link` options.
- [State](/concepts/state/) for route and layout state, which is scoped per router and therefore per window.
- The `examples/multi-window` application in the repository demonstrates per-window routers and new-window links.

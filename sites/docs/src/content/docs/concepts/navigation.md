---
title: Navigation
description: "Nav intents, Link, back/forward, replace, and redirect."
---
Navigation uses queued intents. Pages receive a `Nav` handle and record what should happen — push a path, replace the current entry, go back, go forward, refresh, redirect, or show not-found — and the router applies the final intent once, after the frame renders.

```rust
nav.push_path("/about")?;
nav.push(&Route::UsersId("42".to_string()));
nav.back();
```

Applying the same intent twice is harmless, and pushing the current path is ignored, which suits CPUI frames that may be built more than once. A guard can intercept each navigation and redirect it; redirect chains are bounded, and a loop resolves to the not-found route instead of spinning.

History is a back/forward stack with a configurable capacity. The router exposes `can_go_back` and `can_go_forward` for rendering navigation controls.

## Link widget

The CPUI adapter provides a `Link` widget for typed navigation targets:

```rust
ui.add(leaf_router_cpui::Link::new("About", Route::About));
```

A plain click queues a push navigation. Builder options change the queued intent: `replace()` replaces the current history entry instead of pushing, `keep_state()` carries route state across the navigation, and `exact()` requires an exact path match for the active highlight. Without `exact()`, a link is also highlighted when the current path is nested below its target; the root path is only highlighted on an exact match. Modified clicks (with the command modifier, or a middle click where the platform reports one) navigate in the current window.

`Link` queues navigation through the hook scope, so it needs the rendering scope described on the Hooks page. Outside a scope it renders without navigating.

## Back and forward input

Where the platform reports back and forward input, queue the matching intents after rendering:

```rust
leaf_router_cpui::poll_back_forward(ui, &mut nav);
```

`poll_back_forward` checks the CPUI input for the current frame and queues a back or forward intent when one is present. Platform back/forward input is available from CPUI 0.1.4; on CPUI 0.1.3 the call is a no-op and you can bind keys or actions to `nav.back()` and `nav.forward()` instead. Queued intents are applied after the frame, like every other navigation intent.

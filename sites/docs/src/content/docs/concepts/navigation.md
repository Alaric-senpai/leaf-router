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

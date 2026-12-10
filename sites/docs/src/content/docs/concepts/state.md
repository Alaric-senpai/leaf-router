---
title: State
description: "Route state vs layout state vs your app state."
---
The router distinguishes three kinds of state. Your application state lives in your own state type and is never touched by the router. Navigation state — history, the current route, and the location — is owned by the router. Component state requested through router state helpers is keyed by route or by layout and follows the lifetimes described here.

Route-scoped state is identified by the full route value, including its parameters, so navigating from one user profile to another resets it. Layout-scoped state persists while the layout remains mounted, which makes it suitable for sidebar selections, scroll positions, and expanded sections. A refresh intent remounts the current route's state.

Route-scoped state is identified by the full route value, including its parameters, so navigating from one user profile to another resets it. Layout-scoped state persists while the layout remains mounted, which makes it suitable for sidebar selections, scroll positions, and expanded sections. A refresh intent remounts the current route's state.

## Creating state

From the core router, request handles directly:

```rust
let draft = router.route_state(|| String::new());
let selection = router.layout_state("sidebar", || 0usize);
```

`route_state` is keyed by the current location path, so a different route or different parameters start fresh. `layout_state` is keyed by the scope name you pass, so the same scope keeps its value across route changes while the layout stays mounted. Call `retain_layout_scopes` with the scopes that remain mounted after rendering to release state for layouts that have unmounted.

From rendered content, the hook equivalents return the same handles inside a router scope: `use_route_state(init)` follows the current route, and `use_layout_state(scope, init)` follows the named layout scope. Both return `None` outside a scope.

To carry route state across a navigation — for example, keeping an in-progress form when moving to a confirmation route — queue a keep-state intent such as `push_path_keep_state`. An ordinary navigation clears route state for the route being left, a refresh remounts it, and replacing the current entry with the same path also remounts it. The router only stores the handles you request; it never reads or modifies your application state.

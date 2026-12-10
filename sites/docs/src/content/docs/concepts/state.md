---
title: State
description: "Three kinds of state and who owns each — your app state, the router's navigation state, and route/layout-scoped handles."
---

Leaf Router keeps a strict separation, because CPUI apps own their state:

1. **Your application state** — your own struct, passed to every page as
   `&mut AppState`. The router never reads, clones, or resets it. Anything
   that must survive navigation, share across windows, or integrate with
   the rest of your app belongs here.

2. **Navigation state** — history, the current route and location, and the
   generation counter. Owned by `Router`, read through hooks.

3. **Scoped component state** — small values tied to a route or a layout,
   requested through the handles on this page. The router stores these so
   typing into a form or scrolling a page does not require fields on your
   app state for every screen.

If a value should outlive its screen, it belongs in (1). Scoped handles are
for scratch space with a screen-sized lifetime.

## Route state

```rust
let Some(count) = leaf_router_cpui::use_route_state(|| 0u32) else {
    return;
};
if ui.button("Increment").clicked() {
    *count.borrow_mut() += 1;
}
ui.text(format_args!("Count: {}", count.borrow()));
```

`use_route_state(init)` (and `Router::route_state(init)` outside rendering)
returns a `State<T>` handle keyed by the **current pathname**. That means:

- Navigating to a different route — or the same route with different
  parameters (`/users/1` → `/users/2`) — starts fresh; the initializer runs
  again. You never show one user's draft on another user's page.
- Navigating away and back creates a new value. Route state is not a cache.
- `nav.refresh()` remounts the current route state (generation bumps,
  initializer reruns).
- The initializer runs **once**, on first use in a mount. Keep it cheap
  and free of side effects; heavy or fallible setup belongs in your app
  state.

To carry route state across a navigation — keeping an in-progress form
when moving to a confirmation screen — use a keep-state intent such as
`nav.push_path_keep_state("/confirm")` or a `Link` with `.keep_state()`
(see [Navigation](/concepts/navigation/)). The handle follows you to the
new route.

## Layout state

```rust
let selected = leaf_router_cpui::use_layout_state("sidebar", || 0usize);
```

`use_layout_state(scope, init)` (and `Router::layout_state(scope, init)`)
keys the value by the scope name **you** choose. It persists across
navigations for as long as the scope is retained, which makes it right for
sidebar selections, expanded sections, per-layout scroll positions, and
filters that should survive page changes under one layout.

Retention is the render glue's job: after each frame, call
`router.retain_layout_scopes(&[...])` with the scopes of the layouts that
stayed mounted. Scopes you stop retaining are discarded; if the layout
remounts later, its initializer runs again. Naming each layout's scope
after its position (for example `"root"` and `"settings"`) keeps instances
distinct when similar layouts nest.

## The State handle

Both hooks return `State<T>` (`Rc<RefCell<T>>` under the hood; `T` must be
`Clone + 'static`):

| Method | Purpose |
|---|---|
| `borrow()` | Shared access: `&T` |
| `borrow_mut()` | Exclusive access: `&mut T` |
| `set(value)` | Replace the value outright |
| `inner()` | The underlying `Rc<RefCell<T>>`, for passing into widgets that need shared ownership |

Handles are cheap to clone and compare by identity of the stored value:
asking again with the same key returns the same state. The initializer is
a parameter, not part of the key — later calls with a different `init`
still get the existing value.

## Direct access without hooks

Inside your own `App::ui`, the router offers the same handles directly:

```rust
let draft = router.route_state(|| String::new());
let tab = router.layout_state("settings-tabs", || 0usize);
let store = router.state_store();
```

`state_store()` returns the shared `StateStore` (`Rc<StateStore>`) backing
both — useful when you want a component to receive the store instead of
reaching for hooks.

## Choosing where state lives

| Question | Answer |
|---|---|
| Must it survive leaving this screen? | Your `AppState`. |
| Should it reset when parameters change? | Route state. |
| Should it survive moving between pages under one layout? | Layout state (or an `AppState` field the layout owns). |
| Must every window share it? | Your `AppState` — see [Multiple windows](/concepts/multiple-windows/). |
| Is it derived from the URL? | Neither — read it from hooks/`Location`; the URL is the source of truth. |

The common mistake is putting screen scratch state in `AppState` (it grows
forever and leaks between screens) or app data in route state (it vanishes
on navigation). Use each lifetime for what it describes.

## See also

- [Hooks](/concepts/hooks/) — the `use_route_state` / `use_layout_state`
  signatures.
- [Layouts](/concepts/layouts/) — what stays mounted, and for how long.
- [Navigation](/concepts/navigation/) — keep-state intents and `refresh()`.

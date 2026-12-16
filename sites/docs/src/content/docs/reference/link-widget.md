---
title: Link widget
description: "The Link widget and every builder method, with the exact behavior each one selects."
---

`Link<R: Route>` is a CPUI `Widget` that renders a link and queues navigation
on click. Place it with `ui.add(Link::new(label, target))`.

```rust
ui.add(Link::new("About", Route::About));
ui.add(Link::new("User 42", Route::UsersId("42".to_owned())).exact());
```

A `Link` needs an active render scope to navigate; outside one it renders but
does nothing on click.

## Constructor

### `Link::new`

`pub fn new(label: impl Into<String>, target: R) -> Self`

Creates a link showing `label` that navigates to `target`. The label is
converted to an owned `String` once, at construction.

## Builders

Each builder consumes and returns `Self`, so they chain.

### `replace`

`pub fn replace(self) -> Self`

Queues a history replacement instead of a push: Back returns to the entry
*before* the current one, not to the page you left.

### `keep_state`

`pub fn keep_state(self) -> Self`

Carries route state to the destination entry (the keep-state navigation
intent). Use it when the next page should see the same route-scoped value.

### `exact`

`pub fn exact(self) -> Self`

Requires an exact pathname match for active styling. Default: the root path
matches exactly and other paths match by segment prefix (`/users` is active on
`/users/42`).

### `new_window`

`pub fn new_window(self) -> Self`

A modified click (Command/Ctrl or middle button) opens the target in a new
window instead of navigating here. A plain click always navigates in the
current window. On single-window platforms the request is ignored.

## Getters

`label() -> &str`, `target() -> &R`, `is_replace()`, `is_keep_state()`,
`is_exact()`, `is_new_window() -> bool` read the configured fields. They are
used by tests and by wrappers that decorate a link.

## See also

- [Navigation](/concepts/navigation/) — the queued-intent model behind clicks.
- [Multiple windows](/concepts/multiple-windows/) — `new_window` with
  `WindowRouters`.
- [CPUI adapter](/reference/cpui-adapter/#link) — active styling rules.

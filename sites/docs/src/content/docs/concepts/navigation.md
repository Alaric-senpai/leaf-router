---
title: Navigation
description: "Queued intents on Nav, the Link widget, history, and back/forward input — how moving between screens works."
---

Navigation in Leaf Router is **queued**, not immediate. During a frame,
pages and widgets record an *intent* on the `Nav` handle — push this,
replace that, go back. After the frame renders, the router applies the
final intent once: updates history, runs the guard, and changes the current
route for the next frame.

Why the indirection? In CPUI's immediate-mode model a frame may be built
twice (see [The immediate-mode model](/concepts/immediate-mode/)). Queued,
idempotent intents make double-building harmless: recording "push /about"
twice still navigates once. It also means calling navigation helpers from
any widget, at any point during rendering, is always safe.

## The Nav handle

Pages receive `nav: &Nav`. Every method takes `&self` and records an intent;
the **last intent recorded in a frame wins**, and pushing the path you are
already on is ignored.

| Method | Effect when applied |
|---|---|
| `push_path(path)` | Push a new history entry for a path string (query and hash included). |
| `push(&route)` | Push a typed `Route` value. |
| `replace_path(path)` / `replace(&route)` / `replace(Location)` | Replace the current history entry instead of pushing. |
| `push_location(&Location)` | Push an existing `Location` (for example one built with `Location::from_parts`). |
| `back()` / `forward()` | Move the history cursor, if possible. |
| `refresh()` | Stay on the route, bump the generation, and remount route state. |
| `redirect(&Location)` | Navigate to a location, subject to the guard. |
| `not_found()` | Navigate to the not-found route. |
| `keep_state` variants | `push_path_keep_state`, `push_keep_state`, `replace_path_keep_state` — like their counterparts, but route state is carried across. |

```rust
nav.push_path("/settings/profile?tab=security")?;
nav.push(&crate::Route::About);
nav.back();
```

Path-based methods return `Result` — malformed or oversized paths are
errors you choose how to handle, never panics. Typed `push(&route)` cannot
fail.

Two support methods complete the surface: `has_pending()` reports whether
an intent is waiting (the `use_is_navigating` hook exposes the same fact),
and `clear()` discards the pending intent. The queue belongs to one frame;
create it fresh each frame, as the [Quick start](/quick-start/) wiring does.

## Applying navigation

Your app applies the queue once per frame, after rendering:

```rust
router.apply_without_guard(&nav);
```

or, when a root `guard.rs` exists:

```rust
router.apply(&nav, |to| guard(&mut app_state, to));
```

Both return whether navigation happened. Applying also runs the guard,
enforces the redirect-hop limit (eight, then the not-found route), and
updates history. [Guards and redirects](/concepts/guards-and-redirects/)
covers the guard contract.

`refresh()` deserves a note: it does not rerun the guard and does not touch
history — it bumps the router generation so route state remounts. Reach
for it when you want "reload this screen" semantics.

## History

History is a stack of locations with a cursor:

- Pushing truncates any forward entries, as browsers do.
- Capacity defaults to 100 entries; the oldest are dropped beyond that.
- `can_go_back()` / `can_go_forward()` on the router (and the `use_router`
  hook) tell you whether to enable back/forward controls.
- Each entry also stores a scroll offset, restored on back/forward. See
  [Scroll restoration](/concepts/scroll-restoration/).
- `history.to_paths()` and `History::from_paths(...)` serialize and restore
  the stack as URL strings, if your app wants persistence between runs. See
  [Persisting history](/guides/persisting-history/).

Back and forward are ordinary intents: a guard may redirect them, and at
the ends of the stack they are no-ops.

## The Link widget

For clickable navigation, the adapter provides `Link`, a CPUI `Widget`
built from the theme's button styles (accent when active, link style
otherwise — no hardcoded colors):

```rust
ui.add(leaf_router_cpui::Link::new("About", crate::Route::About));
```

`Link::new(label, target)` takes a label and a typed route. A plain click
queues a push. Builder methods change the queued intent or presentation:

| Builder | Effect |
|---|---|
| `.replace()` | Replace the current entry instead of pushing — for tabs and wizards where Back should skip this screen. |
| `.keep_state()` | Carry route-scoped state across this navigation. |
| `.exact()` | Highlight only on an exact path match. Without it, a link is also active when the current path is nested below its target — except the root `/`, which matches exactly only. |
| `.new_window()` | A modified click (command-click, or middle-click where supported) opens the target in a new window instead of navigating the current one. Without this flag, modified clicks behave as plain clicks. |

`Link` queues through the render scope installed by `with_scope` (see
[Hooks](/concepts/hooks/)). Rendered outside a scope, it still draws but
navigates nowhere — handy for previews and tests. Read-only getters
(`label()`, `target()`, `is_replace()`, and friends) expose the
configuration for tests and tooling.

## Back and forward input

Where the platform reports mouse or keyboard Back/Forward, queue the
matching intent after rendering:

```rust
leaf_router_cpui::poll_back_forward(ui, &nav);
```

`poll_back_forward` checks the current frame's input and queues `back()`
or `forward()` when present. Since it records through the same queue, the
intent is applied after the frame like any other, and guards still run.

Platform back/forward input is available in CPUI 0.1.4 and later. On
CPUI 0.1.3 the call is a no-op; bind keys or actions to `nav.back()` and
`nav.forward()` there instead (for example an actions/keymap recipe — see
[Capability fallbacks](/compatibility/capability-fallbacks/)).

## Errors and edge cases

- Pushing the current URL (path, query, and hash) is ignored — no history
  entry, no generation bump.
- `back()` at the oldest entry and `forward()` at the newest are no-ops.
- A guard redirect loop stops after eight hops and resolves to the
  not-found route rather than spinning.
- Invalid path strings fail at the `push_path` call with a typed
  `RouteError`; nothing is queued.

## See also

- [Guards and redirects](/concepts/guards-and-redirects/) — intercepting
  navigation.
- [Hooks](/concepts/hooks/) — reading router state during rendering.
- [Multiple windows](/concepts/multiple-windows/) — opening routes in new
  windows.

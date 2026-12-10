---
title: Migrating a hand-written enum router
description: "Move an existing enum-and-match router to file-based routes, step by step, without rewriting your screens."
---

Many CPUI applications start with a hand-written enum and a `match` in
`ui`:

```rust
enum Screen {
    Home,
    User(u32),
}

// inside ui(...):
match self.screen {
    Screen::Home => draw_home(ui),
    Screen::User(id) => draw_user(ui, id),
}

// navigation is just an assignment:
self.screen = Screen::User(42);
```

Leaf Router replaces the enum and the match with folders and generated
code — but your screens, widgets, and application state carry over
unchanged. This guide walks through the migration.

## Step 1: Turn cases into folders

Each enum case becomes a folder under `src/routes/` with a `page.rs`
holding the code that used to sit behind that match arm:

```
src/routes/
├── page.rs               ← Screen::Home
├── users/
│   └── [id]/
│       └── page.rs       ← Screen::User(id)
├── layout.rs             ← chrome shared by every screen
└── not_found.rs          ← the case that had no enum variant
```

The rendering function inside `draw_user` moves into
`users/[id]/page.rs` as its `page` function, reading the id from its
typed `params` argument instead of from the match arm.

## Step 2: Swap navigation assignments for intents

Where you used to assign the enum, queue an intent instead:

| Before | After |
|---|---|
| `self.screen = Screen::Home` | `nav.push(&Route::Home)` or `nav.push_path("/")` |
| `self.screen = Screen::User(42)` | `nav.push(&Route::UsersId { id: "42".to_owned() })` |
| (no back stack) | `nav.back()` / `nav.forward()` come free |
| `match self.screen { ... }` | generated `render(...)` |

In widgets, prefer `Link` so active states and modified clicks come free:

```rust
ui.add(leaf_router_cpui::Link::new(
    "Open user 42",
    Route::UsersId { id: "42".to_owned() },
));
```

## Step 3: Move shared chrome into layouts

A `match` that always drew the same header or sidebar around each arm
becomes a root `layout.rs`: the chrome stays, and the former match
renders through the `children` callback. Layouts keep their own state
across page changes — something a hand-written match had to fake with
fields on the app struct.

## Step 4: Replace the hand-written enum

Delete your enum and use the generated `Route` (brought in by
`leaf_router::include_routes!()`; see [Generated code](/reference/generated-code/)).
Wire the frame once — scope, render, apply — as shown in the
[Quick start](/quick-start/). Your redesign of parameters changes type
along the way: a hand-stored `u32` becomes a `String` in the route enum
and an `&str` in `Params`; parse it in the page if you need a number.

## What you gain, and what stays

- **Gained:** URL parsing and generation, a real back/forward history,
  deep-linkable parameters, per-route state resets, guards, titles, and
  conflict-checked routes at build time.
- **Unchanged:** your `AppState` type, your widgets and event handling,
  and the immediate-mode frame loop. Nothing about the router takes over
  application state — see [State](/concepts/state/).

Migrate one screen at a time if you like: the generated `Route` can
coexist with your old enum while you move arms into folders, as long as
the frame wiring is switched over in one step (the generated `render`
is a single match — there is no half-way rendering mode).

## See also

- [File-based routing](/concepts/file-based-routing/) — the folder grammar.
- [Navigation](/concepts/navigation/) — every intent that replaces an
  assignment.
- [Quick start](/quick-start/) — a complete from-scratch frame.

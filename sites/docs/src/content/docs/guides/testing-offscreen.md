---
title: Testing navigation with Offscreen
description: "Render your app without a window, click real links with synthesized input, and assert route, history, and allocation behavior."
---

CPUI can render an application offscreen, which makes navigation testing
possible without a display server: create an `Offscreen` target and a
`Context`, drive frames, synthesize input, and assert on the router.

## The harness

```rust
let mut target = cpui::Offscreen::new(800.0, 600.0, 1.0).expect("offscreen target");
let mut ctx = cpui::Context::new(cpui::Theme::light());

ctx.frame(&mut target, &mut app);          // build the interface
let pixels = target.snapshot();            // rendered pixels, if you need them
```

Each `ctx.frame(&mut target, &mut app)` call runs one full frame —
including your `ui` logic, hook scope, render, and intent application —
and returns a `FrameOutput` describing it: `drawn` reports whether
pixels were produced, and `repaint` whether another frame was requested
(the router itself never requests repaints, so a stable frame reports
`repaint == false`).

Assert on navigation state after frames, not on pixels:

```rust
assert_eq!(app.router.location().path(), "/");
assert_eq!(app.router.route(), &Route::Home);
```

## Clicking a link

To click a `Link` (or any button) the way a user would, find its
position from the accessibility tree, then feed press and release as
separate frames:

```rust
// 1. Render once so widgets have positions.
ctx.frame(&mut target, &mut app);

// 2. Find the link's node by its label and take its center.
let (_, node) = ctx
    .accessibility()
    .nodes
    .into_iter()
    .find(|(_, node)| node.label() == Some("About"))
    .expect("link is in the accessibility tree");
let bounds = node.bounds().expect("link has bounds");
let at = (
    ((bounds.x0 + bounds.x1) / 2.0) as f32,
    ((bounds.y0 + bounds.y1) / 2.0) as f32,
);

// 3. Press, frame, release, frame — one input event per frame.
ctx.input.pointer = Some(at);
ctx.input.pressed = true;
ctx.input.down = true;
ctx.frame(&mut target, &mut app);

ctx.input.released = true;
ctx.input.down = false;
ctx.frame(&mut target, &mut app);

// 4. The click queued an intent; applying it navigated.
assert_eq!(app.router.location().path(), "/about");
```

Note what this exercises: the real layout, the real `Link` widget, the
real hook scope, and the real apply step — the same wiring your `main`
uses. A test that only calls `nav.push_path` directly proves less.

## What to assert

- **Route and location** after clicks and queued intents.
- **History shape:** `router.history().to_paths()` for back-stack
  contents, `can_go_back()` / `can_go_forward()` at the ends.
- **Guards:** a redirect target ends in history exactly once, and a
  redirect loop lands on the not-found route.
- **State lifetimes:** route state resets when parameters change;
  layout state persists across pages.
- **Hook absence:** rendering a page outside `with_scope` yields `None`
  from hooks rather than panicking — worth a test for shared components.

## Steady-state allocation checks

Idle frames should be free. The pattern:

1. Render several warm-up frames so CPUI caches fill.
2. Reset a counting allocator (a test-only `GlobalAlloc` wrapper in the
   test binary).
3. Render further unchanged frames.
4. Assert zero allocations, `repaint == false`, and an unchanged router
   generation.

This repository's adapter tests follow exactly that pattern for an
empty interface, a static text interface, and a hook-scoped interface —
copy the approach for your own shell.

## See also

- [Reference: CPUI adapter](/reference/cpui-adapter/) — hooks and
  `Link` signatures used above.
- [The immediate-mode model](/concepts/immediate-mode/) — why frames,
  scopes, and intents are shaped the way they are.
- [Multiple windows](/concepts/multiple-windows/) — testing per-window
  routers offscreen.

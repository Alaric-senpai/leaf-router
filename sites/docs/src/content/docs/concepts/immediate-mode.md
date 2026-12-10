---
title: The immediate-mode model
description: "How CPUI frames work, and the router rules that follow from them — double runs, idle frames, identity, and queued navigation."
---

CPUI is an **immediate-mode** UI framework. There is no retained widget
tree to mutate: your `ui` function runs and *describes the entire
interface from scratch*, every frame, from current state. This page
explains the consequences of that model — because once you understand
them, every design decision in Leaf Router (queued intents, snapshot
hooks, per-route keys) becomes obvious rather than arbitrary.

## Frames: what runs, and when

- **Nothing runs while idle.** CPUI builds a frame only when there is
  input, a resize, a running transition, an application-requested repaint
  (`ui.request_repaint()` / `request_repaint_after(d)`), or a wake from a
  `Waker`. Leaf Router never requests repaints, never polls, and never
  spawns threads or timers — navigation happens only in response to your
  UI describing it.
- **`ui` may run twice for one presented frame.** If input or layout
  changes state mid-frame, CPUI rebuilds the interface before presenting.
  Interaction results (what was clicked) are reported only on the first
  run, so the second run is a pure re-description.

The second rule shapes the router directly:

- **Navigation is queued, then applied once.** Widgets don't navigate
  mid-render; they record an intent on `Nav`. After rendering, the app
  calls `Router::apply`, which drains the queue exactly once. Running
  `ui` twice cannot double-navigate: the second `apply` finds an empty
  queue.
- **Intents are idempotent.** Last intent wins within a frame; pushing
  the URL you're already on is ignored. Applying the same intent twice
  is a no-op the second time.
- **Hooks are pure reads.** Anything you read during a discarded first
  pass is simply read again. Initializers passed to the state hooks run
  once per mount, but your `ui` code as a whole must tolerate running
  twice — never count, accumulate, or mutate app state in `ui` except in
  direct response to an interaction result.

## Steady frames cost nothing

A stable frame — no navigation, no state change — should not allocate.
The router's side of that bargain:

- URLs are parsed and allocated **on navigation only**. Route matching
  works on the decoded path already stored in the `Location`.
- The hook snapshot is cached per router and reused while the route is
  unchanged, so reading hooks on every frame doesn't re-parse parameters
  or search strings.
- No repaint is requested to "check again later" — if nothing changed,
  CPUI simply doesn't build a frame.

Your pages keep the bargain by avoiding allocation in `ui` on stable
frames (the usual immediate-mode discipline).

## Widget identity and per-route keys

CPUI identifies widgets by parent, kind, and index among same-kind
siblings. Without scoping, the first button on page A and the first
button on page B would share identity — focus, caret, and scroll would
leak across navigation. Generated `render` wraps every route in
`ui.key(route_key, …)`, giving each route its own identity namespace.
You get the same benefit for any repeated or conditional widget you
build yourself: wrap it in `ui.key(...)` with a stable key.

## Closures that declare widgets

A widget **borrows** `ui` until it is placed. A closure that merely
declares widgets (like a layout's `children`) needs a block body —
`|ui| { … }` — and `match` arms declaring different widget types need
care. The generated code follows these rules; when you write page code
with callbacks, keep them in mind. See [Layouts](/concepts/layouts/) for
the `children` callback in this role.

## The frame, end to end

```text
input event / resize / repaint request
        │
        ▼
App::ui ── install scope ──► render(route, app, ui, nav)
        │                        hooks read snapshot
        │                        Link/buttons queue intents on nav
        ▼
Router::apply(&nav) ── guard ──► history updated, generation bumped
        │
        ▼
   presented frame
```

That loop — describe, queue, apply — is the whole model. Everything on
the Concepts pages hangs off one of those three steps.

## See also

- [Navigation](/concepts/navigation/) — the intent queue and `apply`.
- [Hooks](/concepts/hooks/) — snapshot reads during the describe step.
- [Layouts](/concepts/layouts/) — keyed scopes and the `children` callback.

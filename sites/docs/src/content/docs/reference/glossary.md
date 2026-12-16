---
title: Glossary
description: "Every term the documentation uses, defined in one sentence."
---

The documentation uses these words with one fixed meaning each. When a
page uses a term differently, treat that as a bug.

## A to C

**adapter** — The `leaf-router-cpui` crate, which connects the framework-agnostic router to CPUI. Never "plugin" or "integration".

**app state** — Your own `AppState` struct, passed to every page and owned by you; the router never reads or modifies it. See [State](/concepts/state/).

**`App`** — CPUI's application trait; you implement `ui(&mut self, ui)` and CPUI calls it every frame. See the [CPUI guides](https://cpui.io).

**capability** — One CPUI API the adapter depends on, recorded in `compat/capabilities.toml` with the first CPUI version that has it. Not a Cargo feature.

**CPUI** — The immediate-mode UI library this router is built for. Leaf Router is unofficial and not affiliated with the CPUI project.

## F to L

**frame** — One complete pass in which CPUI calls your `ui` and draws the result. A frame may call `ui` twice when input changes layout.

**generation** — The counter the router bumps every time a navigation is applied. Hooks use it to tell whether the snapshot changed.

**hook** — A plain function such as `use_pathname` that reads router state during rendering; returns `None` outside a render scope. See [Hooks](/concepts/hooks/).

**immediate mode** — The UI model where the whole interface is rebuilt from code every frame, with no retained widget tree. See [Immediate mode](/concepts/immediate-mode/).

**layout** — The `layout.rs` function that wraps every page below its folder; layouts nest. Not "shell" or "wrapper".

**layout state** — A value from `use_layout_state`, kept while its named layout scope stays mounted.

**`Link`** — The router widget that navigates to a typed route on click. See [Navigation](/concepts/navigation/).

**location** — A parsed URL: path, search string, and hash. `Location` is the core type.

## M to R

**mounted** — Rendered in the current route tree. "Active" is reserved for `Link` styling.

**navigation intent** — A queued request (`push`, `replace`, `back`, ...) held by `Nav` until the router applies it after the frame. Not an "event" or an "action".

**`Nav`** — The queue of navigation intents shared by reference for one frame.

**page** — The `page.rs` function that draws a route's content. Not "view" or "component".

**params** — Values extracted from dynamic path segments, exposed to pages as a typed `Params` struct and to hooks as `ParamMap`. Not "variables".

**response** — CPUI's per-widget result (`.clicked()`, `.changed()`, `.disabled()`); the router reads responses and never constructs them.

**route** — A URL pattern plus the page that renders it; the generated `Route` enum has one variant per page. Not "screen" outside the landing page.

**route state** — A value from `use_route_state`, discarded when the route or its parameters change, or on refresh.

**router** — The `Router<R>` that owns history, the current route and location, the generation, and scoped state.

## S to Z

**search params** — The query string pairs after `?` (`?a=1`). "Query params" is an acceptable synonym once.

**segment** — One path component between slashes. Not "part" or "chunk".

**`Ui`** — CPUI's per-frame UI handle passed to widgets and pages; the router names it from your own `cpui` dependency, never re-exported.

**widget** — A CPUI type implementing the `Widget` trait and placed with `ui.add`; `Link` is one.

**window** — A native window; each window gets its own router through `WindowRouters`. See [Multiple windows](/concepts/multiple-windows/).

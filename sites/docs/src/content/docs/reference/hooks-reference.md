---
title: Hooks reference
description: "Every hook exported by the CPUI adapter, its signature, what it returns, and when it is None."
---

Hooks read the current frame's router snapshot. They are pure reads and may
be called any number of times per frame. **Outside a render scope every hook
returns `None`** instead of panicking. Install a scope with
[`with_scope`](/reference/cpui-adapter/#with_scope) before rendering.

The conceptual walkthrough is on [Hooks](/concepts/hooks/); this page is the
exact list.

## `use_router`

`pub fn use_router() -> Option<RouterHandle>`

A cloneable handle with snapshot reads (`pathname`, `generation`,
`can_go_back`, `can_go_forward`, `params`, `search_params`, `segments`) and
queueing shortcuts (`push_path`, `push`, `replace_path`, `back`, `forward`,
`refresh`, `not_found`). See [`RouterHandle`](/reference/cpui-adapter/#routerhandle).

## `use_pathname`

`pub fn use_pathname() -> Option<String>`

The current path, e.g. `"/users/42"`. Allocates a copy. Use it for active-link
checks and breadcrumbs.

## `use_params`

`pub fn use_params() -> Option<ParamMap>`

The route parameters as an untyped map. In a page, prefer the generated typed
`Params` struct.

## `use_search_params`

`pub fn use_search_params() -> Option<SearchParams>`

The parsed query string. See [Search params](/concepts/search-params/) for the
`SearchParams` methods.

## `use_selected_layout_segment`

`pub fn use_selected_layout_segment() -> Option<String>`

The first path segment, or `None` at the root path. Layouts use it to
highlight the current section.

## `use_selected_layout_segments`

`pub fn use_selected_layout_segments() -> Option<Vec<String>>`

All path segments. Allocates a vector per call.

## `use_is_navigating`

`pub fn use_is_navigating() -> Option<bool>`

Whether a navigation intent is queued in this frame. Useful to disable a
button after the first click.

## `use_route_state`

`pub fn use_route_state<T: Clone + 'static>(init: impl FnOnce() -> T) -> Option<State<T>>`

State keyed by the current pathname. `init` runs once per mount; the value is
discarded when navigation leaves the route or changes its parameters, and on
refresh. See [State](/concepts/state/).

## `use_layout_state`

`pub fn use_layout_state<T: Clone + 'static>(scope: &str, init: impl FnOnce() -> T) -> Option<State<T>>`

State keyed by a layout scope name, persisting across navigations while the
scope is retained with `Router::retain_layout_scopes`.

## See also

- [CPUI adapter](/reference/cpui-adapter/) — scope, `RouterHandle`, and the
  compat helpers.
- [Hooks concept](/concepts/hooks/) — the mental model and examples.

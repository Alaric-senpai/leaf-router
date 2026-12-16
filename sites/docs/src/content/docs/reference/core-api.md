---
title: Core API
description: "Exhaustive reference for the leaf-router crate — every public type, trait, method, and constant."
---

The `leaf-router` crate is framework-independent: it has **no dependencies**
and never mentions CPUI. It owns the parsed URL (`Location`), query
parameters (`SearchParams`), untyped parameter maps, history, the
navigation queue (`Nav`), the `Router`, and the scoped-state store. The
CPUI adapter builds on these types; applications usually meet them through
generated code, hooks, and `Link`.

Crate constants, enforced during parsing (§
[File-based routing](/concepts/file-based-routing/)):

| Constant | Value | Meaning |
|---|---|---|
| `MAX_PATH_BYTES` | 2048 | maximum encoded path length |
| `MAX_SEGMENTS` | 128 | maximum segments in a path |
| `MAX_SEARCH_BYTES` | 8192 | maximum query-string length |
| `MAX_GUARD_REDIRECTS` | 8 | guard redirect hops before not-found |

## include_routes!

`leaf_router::include_routes!{}` expands to an `include!` of the generated
`leaf_routes.rs` from `OUT_DIR` (written by your `build.rs`). Invoke it at
crate scope in your binary or library root — it brings the generated
`Route` enum, `render`, and `guard` (if any) into scope. See
[Generated code](/reference/generated-code/). The macro is exported at the
crate root via `#[macro_export]`.

## Location

A parsed URL: decoded normalized `path`, raw `search` string (no leading
`?`), optional `hash` fragment (no `#`), and lazily parsed search params.

| Item | Signature / notes |
|---|---|
| `parse` | `parse(input: &str) -> Result<Location, RouteError>` — splits `#` then `?`, normalizes, strictly percent-decodes |
| `from_parts` | `from_parts(path, search, hash) -> Result<Location, RouteError>` — builds from components |
| `path` | `path() -> &str` |
| `search` | `search() -> &str` |
| `hash` | `hash() -> Option<&str>` |
| `search_params` | `search_params() -> &SearchParams` — parsed on first call, cached |
| `segments` | `segments() -> Vec<&str>` — path split into segments |
| `to_url_string` | `to_url_string() -> String` — re-encoded `path?search#hash` |
| `Default` | the root location `"/"` |

Equality compares path, search, and hash — two locations are equal only if
all three match. Parsing never panics; see
[Errors and diagnostics](/reference/errors-and-diagnostics/) for the exact
failure modes.

## SearchParams

Ordered `(key, value)` pairs with repeated keys preserved. Parsing is
infallible.

| Method | Returns |
|---|---|
| `parse(input: &str) -> SearchParams` | pairs split on `&`, then first `=` |
| `get(key)` | `Option<&str>` — first value |
| `get_all(key)` | `Vec<&str>` — all values, in order |
| `has(key)` | `bool` |
| `iter()` | iterator of `(&str, &str)` in order |
| `len()` / `is_empty()` | pair count / emptiness |
| `set(key, value)` | **new** `SearchParams` (all values of `key` replaced) |
| `remove(key)` | **new** `SearchParams` without `key` |
| `to_query_string()` | encoded `a=1&b=2` string |

Decoding accepts `+` and percent-encoding; malformed percent sequences are
kept literally. Encoding writes spaces as `+` and percent-encodes reserved
bytes, so `parse(s.to_query_string())` round-trips. Details:
[Search params](/concepts/search-params/).

## ParamValue and ParamMap

The untyped parameter bag returned by hooks and `Route::param_map`:

```rust
pub enum ParamValue {
    One(String),
    Many(Vec<String>),
}
```

- `ParamValue::first() -> Option<&str>` — first value, if any.
- `ParamValue::all() -> &[String]` — every value (a one-element slice for
  `One`).

`ParamMap` is an ordered list of `(String, ParamValue)`:

| Method | Notes |
|---|---|
| `from_pairs(pairs)` | builds from any `IntoIterator<Item = (impl Into<String>, ParamValue)>` |
| `get(key)` | `Option<&ParamValue>` |
| `get_str(key)` | `Option<&str>` — first value as `&str` |
| `get_all(key)` | `&[String]` of values (empty when absent) |
| `iter()` | iterator of `(&String, &ParamValue)` |
| `len()` / `is_empty()` | entry count |

## Route trait

Implemented by the generated `Route` enum; you may also hand-write one for
tests or tools.

```rust
pub trait Route: Clone + Eq + Debug {
    fn parse(location: &Location) -> Self;
    fn path(&self) -> String;
    fn not_found() -> Self;
    fn href(&self) -> String { self.path() }
    fn param_map(&self) -> ParamMap { ParamMap::default() }
}
```

`parse`/`path` must round-trip: `Route::parse` of a location built from
`path()` yields an equal route. `href()` is the link target string.

## History

Entries plus a cursor, with a capacity. Scroll offsets are stored in
parallel (see [Scroll restoration](/concepts/scroll-restoration/)).

| Method | Notes |
|---|---|
| `new(location, capacity)` / `with_capacity(location, capacity)` | start with one entry |
| `current()` / `current_location()` | current `&Location` |
| `push(location)` | truncates forward entries, appends `0.0` offset, drops oldest beyond capacity |
| `replace(location)` | swaps current entry, resets its scroll offset |
| `back()` / `forward()` | move the cursor; `bool` success |
| `can_go_back()` / `can_go_forward()` | cursor position checks |
| `len()` / `is_empty()` / `index()` | entry count and cursor |
| `entries()` | `&[Location]` |
| `scroll_offset()` / `scroll_offsets()` | current entry's offset / all offsets |
| `set_current_scroll_offset(offset)` | record offset against the current entry |
| `to_paths()` | `Vec<String>` of full URL strings (`?`/`#` included) |
| `from_paths(paths, capacity)` | rebuilds; offsets start at `0.0` |

Capacity is at least 1. `to_paths`/`from_paths` are the persistence pair —
store the strings wherever the app stores data.

## Nav

The navigation intent queue. Every queueing method takes `&self` (the
pending intent is interior-mutable), so one `Rc<Nav>` can be shared
through a whole frame. **Last intent wins**; applying drains the queue, so
double application is a no-op.

| Method | Queues |
|---|---|
| `new()` | an empty queue |
| `push_path(path) -> Result` | push by path string |
| `push(&route)` | push a typed `R: Route` |
| `push_path_keep_state(path)` / `push_keep_state(&route)` | push, carrying route state |
| `replace_path(path)` / `replace_path_keep_state(path)` | replace current entry |
| `replace(location)` | replace with a `Location` |
| `push_location(location)` | push a `Location` |
| `back()` / `forward()` | history movement |
| `refresh()` | remount the current route |
| `redirect(location)` | guard-style redirect without a guard result |
| `not_found()` | render the not-found route |
| `open_new_window(location)` / `open_new_window_path(path)` | open in a new window (adapter consumes) |
| `take_new_window_location()` | `Option<Location>` — takes the intent only if it is an open-new-window; restores anything else |
| `has_pending()` | whether an intent is queued |
| `clear()` | drop the pending intent |

Path-string methods return `Result<_, RouteError>` and queue nothing on
error. Full semantics: [Navigation](/concepts/navigation/).

## GuardDecision

```rust
pub enum GuardDecision {
    Allow,
    Redirect(Location),
}
```

Returned by guards; see [Guards and redirects](/concepts/guards-and-redirects/).

## Router\<R\>

Owns the `History`, the current `R: Route`, the generation counter, and
the `StateStore`.

| Method | Notes |
|---|---|
| `new(route)` | start at a typed route |
| `from_path(path) -> Result<Self, RouteError>` | start at a path string (untrusted input welcome) |
| `route()` | `&R` — current typed route |
| `location()` | `&Location` — current history entry |
| `generation()` | `u64`, bumped on every applied change |
| `can_go_back()` / `can_go_forward()` | history checks |
| `history()` / `history_mut()` | `&History` / `&mut History` |
| `current_scroll_offset()` / `set_current_scroll_offset(f32)` | scroll delegates |
| `state_store()` | `Rc<StateStore>` |
| `route_state(init)` | `State<T>` keyed by current pathname |
| `layout_state(scope, init)` | `State<T>` keyed by scope name |
| `retain_layout_scopes(&[String])` | drop unmounted layout scopes |
| `apply(&nav, guard)` | apply with guard closure `FnMut(&Location) -> GuardDecision` |
| `apply_without_guard(&nav)` | apply, always allowing |

## `State<T>` and `StateStore`

`State<T>` (`T: Clone + 'static`) is the handle from
`route_state`/`layout_state` and the state hooks:

| Method | Notes |
|---|---|
| `borrow()` | `Ref<T>` shared access |
| `borrow_mut()` | `RefMut<T>` exclusive access |
| `set(value)` | replace contents |
| `inner()` | `&Rc<RefCell<T>>` |

`StateStore` backs both scopes: `new()`, `get_or_route(key, init)`, and
`get_or_layout(scope, init)`. You rarely touch it directly —
`Router::state_store()` hands it to components that prefer explicit
passing over hooks. Lifetimes: [State](/concepts/state/).

## RouteError

The single typed error for URL parsing:
`InvalidSegment(String)`, `InvalidEncoding(String)`, `PathTooLong`,
`TooManySegments`, `SearchTooLong`. It implements `Display` and
`std::error::Error` and is `#[non_exhaustive]`. Messages and triggers:
[Errors and diagnostics](/reference/errors-and-diagnostics/).

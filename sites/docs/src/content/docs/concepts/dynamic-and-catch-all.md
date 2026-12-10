---
title: Dynamic and catch-all
description: "[id], [...rest], and [[...rest]] segments — capturing URL parts as typed parameters, with matching priority and safety rules."
---

Static folders match one exact name. Dynamic folders match **any** one
segment and capture it. This page covers the three dynamic forms, the
generated `Params` type each page receives, and how priority resolves
overlaps between them.

## Dynamic segments: `[id]`

Wrap a folder name in brackets to capture one segment:

```text
src/routes/users/[id]/page.rs   →   /users/42, /users/ada, /users/anything
```

The page receives the captured value on its generated `Params` struct:

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.text(format_args!("Profile of {}", params.id));
}
```

`params.id` is a `&str` borrowed from the current route. It is decoded and
validated before your page renders: malformed encodings never reach the
page as parameters.

A route may capture several segments. Give each folder its own name:

```text
src/routes/orgs/[org]/repos/[repo]/page.rs
→ /orgs/leaf-router/repos/leaf-router
```

…gives the page both `params.org` and `params.repo`. Capturing the **same
name twice** in one route (`[id]/[id]/`) is a build error.

## Catch-all segments: `[...rest]`

Three dots capture **one or more** remaining segments as a slice:

```text
src/routes/docs/[...rest]/page.rs   →   /docs/a, /docs/a/b/c
```

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    // params.rest: &[&str] — ["a", "b", "c"] for /docs/a/b/c
    let path = params.rest.join("/");
    ui.text(format_args!("Reading {}", path));
}
```

A catch-all must be the **last** segment of its route. `[...rest]/page.rs`
works; `[...rest]/nested/page.rs` is a build error, because the catch-all
already consumed everything below it.

## Optional catch-alls: `[[...rest]]`

Double brackets capture **zero or more** segments, so the bare parent path
matches too:

```text
src/routes/docs/[[...rest]]/page.rs   →   /docs, /docs/a, /docs/a/b
```

At `/docs`, `params.rest` is an empty slice — no special case needed in
your page. Because an optional catch-all also claims its parent path, a
sibling `docs/page.rs` would be ambiguous, and having both is a build
error.

## Parameter types at a glance

| Segment | `Params` field | `Route` variant field |
|---|---|---|
| `[id]` | `id: &'a str` | `String` |
| `[...rest]` | `rest: &'a [&'a str]` | `Vec<String>` |
| `[[...rest]]` | `rest: &'a [&'a str]` (possibly empty) | `Vec<String>` (possibly empty) |

`Route` variants are tuple variants: a route with several parameters
takes one field per parameter, in path order.

The split matters: the `Route` enum **owns** its parameters (it is the
router's current state and must outlive any single frame), while `Params`
**borrows** them for the duration of one render. You construct routes with
owned values:

```rust
let route = crate::Route::UsersId("42".to_owned());
let list = crate::Route::DocsRest(vec!["a".to_owned(), "b".to_owned()]);
```

…or skip the enum entirely and navigate by path with `nav.push_path(...)`.
Both end at the same place.

## Priority when routes overlap

Matching is deterministic — static first, then dynamic, then catch-all,
then optional catch-all. A concrete tree:

```text
src/routes/users/new/page.rs          → /users/new
src/routes/users/[id]/page.rs         → /users/<anything else>
src/routes/docs/[...rest]/page.rs     → /docs/<one or more>
src/routes/blog/[[...slug]]/page.rs   → /blog, /blog/<anything>
```

- `/users/new` renders the static page, not `[id]` with `id = "new"`.
- `/users/42` renders `[id]`.
- `/docs` does **not** match `[...rest]` (it needs at least one segment),
  so it falls through to not-found unless you add an optional catch-all or
  a `docs/page.rs`.
- `/blog` matches the optional catch-all with an empty capture.

## Reading parameters without `Params`

Every page also has access to the untyped parameter map through the
`use_params` hook (see [Hooks](/concepts/hooks/)), and layouts receive
their **own** `Params` for their prefix:

```rust
// Inside a layout for users/[id]/, `params` describes the layout's segment.
```

Typed access through `Params` is preferred in pages: field names are
checked at compile time, and renaming a folder breaks the build where you
use it instead of failing silently at runtime.

## Safety rules for captured values

Captured segments come from untrusted strings (deep links, restored
history, typed input), so the router enforces them before matching:

- Percent-decoding is strict UTF-8; invalid sequences are rejected.
- Encoded separators (`%2F` → `/`) and dot segments (`.` / `..`, encoded or
  not) are rejected, so a parameter can never smuggle extra segments.
- Path length (2048 bytes), segment count (128), and query length (8192
  bytes) are capped. Violations are errors, never panics.

If you need numeric or UUID parameters, parse the string in your page —
the router stays string-based on purpose.

## See also

- [File-based routing](/concepts/file-based-routing/) — the folder
  conventions these segments belong to.
- [Route file conventions](/reference/route-file-conventions/) — grammar
  and conflict list.
- [Hooks](/concepts/hooks/) — `use_params` and selected-segment hooks.

---
title: "Route file conventions"
description: "The complete grammar: special files and their signatures, folder syntax, normalization, matching priority, and every build-time conflict."
---

Everything about routing is decided by the files under your routes
directory (default `src/routes/`). This page is the exhaustive reference
for those conventions; [File-based routing](/concepts/file-based-routing/)
teaches the same material as a guided tour.

## Special files

Four file names have meaning. Everything else is ignored by the router
(`cargo leaf check` reports unrecognized files so they don't confuse
anyone).

### page.rs — a routable URL

```rust
pub fn page(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    // ...
}
```

The presence of `page.rs` makes its folder a URL. `Params` is generated
per route and is in scope via `use super::Params;` (see
[Generated code](/reference/generated-code/)). A page may also declare
`pub const TITLE: &str = "…";` — a string literal only — and the router
sets it as the window title on arrival.

### layout.rs — wraps everything below it

```rust
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut cpui::Ui<'_>, &leaf_router::Nav),
) {
    // shell UI …
    children(app, ui, nav);
    // … more shell UI
}
```

`params` here carries the parameters matched by this layout's own prefix.
`children` renders the next layout down, or the page. Call it exactly
once, from a block-bodied closure context (see
[Layouts](/concepts/layouts/)).

### not_found.rs — the fallback page

Same signature as a page **without** params, at the routes root; rendered
for unmatched paths and explicit not-found navigation:

```rust
pub fn not_found(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
) {
    // …
}
```

Without a root `not_found.rs`, unmatched paths render a generated
`Not Found` text.

### guard.rs — one guard, at the root only

```rust
pub fn guard(app: &mut crate::AppState, to: &leaf_router::Location) -> leaf_router::GuardDecision;
```

A `guard.rs` anywhere below the root is a build error. See
[Guards and redirects](/concepts/guards-and-redirects/).

## Folder grammar

| Folder | URL contribution | Example |
|---|---|---|
| `about/` | static segment `about` | `/about` |
| `[id]/` | dynamic segment, captured as `id` | `/users/42` → `id = "42"` |
| `[...rest]/` | catch-all, one or more segments as `rest` | `/docs/a/b` → `rest = ["a", "b"]` |
| `[[...rest]]/` | optional catch-all, zero or more segments | `/docs` and `/docs/a/b` |
| `(marketing)/` | group: no segment, may carry a layout | `(marketing)/pricing` → `/pricing` |
| `_private/` | excluded from routing entirely | helpers, components, anything |

Parameter names become fields of the generated `Params` struct (and of
the `Route` variant), so they must be usable as identifiers after
sanitization: non-empty, and unique within their route.

## Normalization

Every incoming path string — from `Location::parse`, from deep links, from
persisted history — is normalized the same way:

- A leading slash is enforced (`"about"` becomes `"/about"`; `""` is `"/"`).
- Empty segments collapse (`/a//b/` becomes `/a/b`); trailing slashes are
  stripped (except at the root).
- `.` and `..` segments are **rejected**, including their percent-encoded
  forms (`%2e%2e`).
- Segments are percent-decoded strictly as UTF-8. Malformed sequences,
  invalid UTF-8, and decoded `/` or `\` inside a segment are errors.
- Caps: **2048** bytes of path, **128** segments, **8192** bytes of query
  string. Beyond the caps, parsing fails with `RouteError` — never a panic.
- Matching is case-sensitive.

## Matching priority

At each position, patterns compete in this order:

1. **Static** segments (`/users/new` beats `/users/[id]`)
2. **Dynamic** segments (`[id]`)
3. **Catch-all** (`[...rest]`, one or more)
4. **Optional catch-all** (`[[...rest]]`, zero or more)

Ordering is total and deterministic: the same URL always matches the same
route, regardless of filesystem enumeration order.

## Build-time conflicts

Ambiguity is a **build error**, never a runtime surprise. The error names
the files involved. The conflict catalogue:

| Situation | Why it errors |
|---|---|
| Two pages resolve to the same URL (including through different groups) | Ambiguous match |
| Two routes differ only in case (`About/` vs `about/`) | Collides on case-insensitive filesystems |
| Optional catch-all beside a parent `page.rs` | Both claim the bare path |
| Duplicate parameter name in one route | `Params` field collision |
| Catch-all folder with folders below it | A catch-all must be a leaf |
| `guard.rs` below the routes root | Exactly one guard exists |
| Malformed `TITLE` (not a string literal) | Titles are read at build time |
| Non-UTF-8 file or folder names | Cannot be matched safely |
| Symlinks escaping the routes root | Traversal protection |

Run `cargo leaf check` to see the same diagnostics without a full build.

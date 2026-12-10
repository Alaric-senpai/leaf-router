---
title: "Generated code"
description: "What the build script generates, where it lands, how to read it, and how to debug when something looks wrong."
---

Your routes become Rust code at build time. The app's `build.rs` runs the
scanner in `leaf-router-build` and writes one file,
`leaf_routes.rs`, into the crate's build output directory
(`target/<target>/debug/build/<crate>-<hash>/out/leaf_routes.rs`). The
app includes it with:

```rust
leaf_router::include_routes!{}
```

That macro expands to an `include!(…)` of the generated file, so the items
below appear in your crate at the inclusion point. Understand three
properties before reading further:

- **Never edit the generated file.** It is rewritten whenever the routes
  tree changes (the build script listens for changes to the routes
  directory and its files).
- **It is written to compile cleanly under `-D warnings`.** Lints are
  scoped with `allow` attributes on the generated items, and the file
  carries a do-not-edit header naming the generator.
- **Page files are referenced by absolute, forward-slash paths**, so the
  same generated code works on every operating system, in workspaces,
  and under cross-compilation.

## What is generated

### The Route enum

One variant per page, plus `NotFound`. Variant names are PascalCase of
the route's URL segments; the root route is `Home`. Parameters are owned
values (`String`, `Vec<String>`) — this is your navigation vocabulary:

```rust
Route::Home
Route::About
Route::UsersId { id: "42".to_string() }
Route::DocsRest { rest: vec!["a".to_string(), "b".to_string()] }
Route::NotFound
```

### The Route trait implementation

`parse(&Location) -> Route` implements the matching priority (static,
dynamic, catch-all, optional catch-all) and percent-decoded captures;
`path()` rebuilds the normalized URL; `href()` returns the same for link
targets; `param_map()` exposes parameters untyped via `ParamMap`. These
round-trip: `Route::parse` of `path()` returns the same route.

### Per-route page wrappers

For each page, a private wrapper module holds:

- `pub struct Params<'a>` — **borrowed** fields for the page function:
  dynamic parameters as `&'a str`, catch-alls as `&'a [&'a str]`, plus a
  `_marker: PhantomData<&'a ()>` anchoring the lifetime. This is the
  `Params` your page reaches with `use super::Params;`. You never
  construct it — generated `render` builds it from the owned route.
- The page file itself, included as a child module via an absolute
  `#[path]`, so `super::Params` resolves to the wrapper's struct.

Layout files get analogous wrappers (`__leaf_layout_<n>`), the root
`not_found.rs` gets one too, and a root `guard.rs` produces
`pub fn guard(app, to) -> GuardDecision` delegating to your file.

### render

```rust
pub fn render(
    route: &Route,
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
)
```

One `match` on the route. Each arm:

1. Enters `ui.key("<route-key>", …)` — the identity scope that keeps
   focus/caret/scroll from leaking between pages (see
   [The immediate-mode model](/concepts/immediate-mode/)).
2. Sets the window title when the page declares `TITLE`.
3. Constructs `Params` from the owned route values.
4. Nests the layout chain from the root down, each layout receiving a
   `children` closure that renders the next level, ending at the page.

Without a `not_found.rs`, the `NotFound` arm renders a plain
`Not Found` text.

## Reading generated code when debugging

- **Find it:** after any build, search `target/` for `leaf_routes.rs`
  under your crate's build directory. It is ordinary Rust — read it like
  any other source.
- **Type errors in your page file** point into the wrapper module; the
  expected signature is the one on the
  [Route file conventions](/reference/route-file-conventions/) page.
- **Conflicts and malformed trees** never reach codegen: the build fails
  earlier with a named diagnostic (see
  [Errors and diagnostics](/reference/errors-and-diagnostics/)).

## When does it regenerate?

The build script emits `cargo:rerun-if-changed` for the routes directory
and each file it contains, so adding, renaming, or editing a route file
— or a page's `TITLE` — regenerates on the next build with no manual
steps.

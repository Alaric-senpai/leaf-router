---
title: Generated code
description: "What is generated, where, and how to read it."
---
The build script writes `leaf_routes.rs` into your crate's build output directory. Including it with `leaf_router::include_routes!{}` places the generated items in your crate:

- A `Route` enum with one variant per page plus `NotFound`, holding owned `String` and `Vec<String>` parameters.
- `leaf_router::Route` implementations: `parse` from a `Location`, `path` back to a normalized URL string, `href` for typed link targets, and `param_map` for untyped parameter access.
- A `render` function that matches on the route, scopes each route with a UI key, constructs the per-route `Params`, and nests layouts from the root down to the page.

Generated code carries a do-not-edit header and is scoped with allows so it compiles cleanly under `-D warnings`. Absolute, forward-slash paths are embedded for page files, so builds work across operating systems, workspaces, and cross-compilation.

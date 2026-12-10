---
title: Configuration
description: "Builder options, defaults, rebuild triggers, CPUI version selection, and the recommended release profile."
---

Almost everything about Leaf Router is configured in two places: your
`build.rs` (how routes are generated) and your `Cargo.toml` (which CPUI
version the app uses). This page is the complete list — there are no
environment-variable overrides and no Cargo features in the router
crates.

## Build-time options

```rust
leaf_router_build::Builder::new()
    .routes_dir("src/routes")
    .state_type("crate::AppState")
    .build()?;
```

| Option | Default | Meaning |
|---|---|---|
| `routes_dir` | `"src/routes"` | directory scanned for `page.rs` / `layout.rs` files; relative paths resolve against the package root when run from `build.rs` |
| `state_type` | *(none — required)* | the type path written into every generated signature, e.g. `"crate::AppState"`; leaving it empty fails the build with a clear error |

`build()` writes `OUT_DIR/leaf_routes.rs` and returns its path. The same
builder can scan without writing:

```rust
let tree = leaf_router_build::Builder::new()
    .routes_dir("src/routes")
    .scan()?;
for route in &tree.routes {
    println!("{} -> {}", route.pattern_key(), route.page_file.display());
}
```

That is exactly what `cargo leaf routes` and `cargo leaf check` do under
the hood. Full API: [Build crate](/reference/build-crate/).

## When generation reruns

`build()` emits `cargo:rerun-if-changed` for **every** scanned file —
pages, layouts, `not_found.rs`, `guard.rs`, and even unrecognized files in
the tree. Editing, adding, or removing any route file regenerates the
output on the next build; no other inputs affect generation. (There are
no environment-variable inputs to declare.)

## Choosing a CPUI version

Applications depend on CPUI directly; the adapter accepts
`cpui = ">=0.1.3"` with no upper bound.

```toml
[dependencies]
cpui = ">=0.1.3"
leaf-router = "0.1"
leaf-router-cpui = "0.1"

[build-dependencies]
leaf-router-build = "0.1"
```

CPUI types are deliberately not re-exported from `leaf-router-cpui`, so
your code names `cpui::Ui` from this dependency and language-server
navigation lands in the version you picked. To pin an exact version
during development or bisection, run
`cargo update -p cpui --precise 0.1.3` (add `cpui@<other>` first if two
copies appear). Supported versions and behavior differences are listed
under [Version matrix](/compatibility/version-matrix/).

## Release profile

CPUI applications ship as a single executable with the recommended
profile. The router is also built and tested under it, including
`panic = "abort"` (the router never relies on unwinding):

```toml
[profile.release]
lto = "fat"
codegen-units = 1
strip = true
panic = "abort"
opt-level = 3
```

The `cargo leaf new` scaffold includes this profile. Binary-size budget
and verification live under [Compatibility](/compatibility/how-maintained/).

## Routes directory conventions

The folder grammar — static segments, `[params]`, catch-alls, `(groups)`,
`_private` — is fixed by design; the only freedom is the directory itself
(`routes_dir`). File conventions, param naming rules, and conflict rules:
[Route file conventions](/reference/route-file-conventions/).

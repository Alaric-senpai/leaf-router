---
title: Build crate
description: "Exhaustive reference for the leaf-router-build crate — Builder, route tree types, and code generation."
---

The `leaf-router-build` crate scans your routes directory at build time
and generates the `Route` enum, its `Route` trait implementation, the
`render` function, and an optional `guard` function. It is used from your
application's `build.rs` as a build-dependency and never appears in the
shipped binary. It depends only on `std` — the scanner performs no network
access and never panics on a malformed tree; problems are typed
`BuildError`s (see [Errors and diagnostics](/reference/errors-and-diagnostics/)).

## Builder

```rust
fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
```

| Method | Notes |
|---|---|
| `Builder::new()` | defaults: routes dir `src/routes`, no state type yet (`Default` too) |
| `.routes_dir(dir)` | `impl AsRef<Path>`; relative paths are taken relative to the package root under Cargo |
| `.state_type(path)` | `impl Into<String>`; the type path written into generated signatures, e.g. `"crate::AppState"` — required, empty is an error |
| `.scan()` | `scan(&self) -> Result<RouteTree, BuildError>` — describe the tree without writing files (what `cargo leaf routes`/`check` use) |
| `.build()` | `build(self) -> Result<PathBuf, BuildError>` — writes `OUT_DIR/leaf_routes.rs`, emits `cargo:rerun-if-changed` for every scanned file, returns the output path |

`OUT_DIR` must be set (i.e. the build script must run under Cargo);
otherwise `build()` reports `BuildError::MissingOutDir`.

## Route tree types

Returned by `Builder::scan` and consumed by code generation.

### Segment

One URL segment of a folder:

```rust
pub enum Segment {
    Static(String),           // about
    Dynamic(String),          // [id]
    CatchAll(String),         // [...rest]
    OptionalCatchAll(String), // [[...rest]]
}
```

- `param()` — the parameter name for dynamic/catch-all segments.
- `rank()` — match priority (lower wins): static, then dynamic, then
  catch-all, then optional catch-all.

### LayoutInfo

```rust
pub struct LayoutInfo {
    pub file: PathBuf,                   // absolute path of layout.rs
    pub prefix_segments: Vec<Segment>,   // folder's URL segments (groups omitted)
}
```

### RouteInfo

One routable page:

```rust
pub struct RouteInfo {
    pub segments: Vec<Segment>,     // URL pattern segments (groups omitted)
    pub variant: String,            // PascalCase enum variant name
    pub page_file: PathBuf,         // absolute path of page.rs
    pub layouts: Vec<LayoutInfo>,   // wrapping layouts, outermost first
    pub title: Option<String>,      // pub const TITLE, if declared
    pub dir: PathBuf,               // source directory (diagnostics)
}
```

`pattern_key()` renders the URL pattern, e.g. `"/users/[id]"` — the same
pattern `cargo leaf routes` prints.

### pattern_key_lower

`pub fn pattern_key_lower(&self) -> String`

The pattern key lowercased. The scanner uses it to detect routes that differ
only in case, which conflict on case-insensitive filesystems.

### route_priority

`pub fn route_priority(route: &RouteInfo) -> (u8, usize)`

The sort rank used when generating `Route::parse`: the highest segment rank in
the route (static, then dynamic, then catch-all, then optional catch-all),
then the segment count. Lower sorts first, so static routes win over dynamic
ones with the same shape.

### codegen::variant_name

`pub fn variant_name(segments: &[Segment]) -> String`

The PascalCase enum variant for a pattern: the root is `Home`, otherwise the
segments are concatenated (`users` + `[id]` becomes `UsersId`). Groups do not
contribute.

### codegen::ident

`pub fn ident(name: &str) -> String`

Makes a valid Rust identifier, raw-escaping language keywords (`type` becomes
`r#type`). Applied to parameter names and module names derived from folders.

### RouteTree

```rust
pub struct RouteTree {
    pub root: PathBuf,                 // canonical routes directory
    pub routes: Vec<RouteInfo>,        // all routes, in scan order
    pub not_found: Option<PathBuf>,    // root not_found.rs, if present
    pub guard: Option<PathBuf>,        // root guard.rs, if present
    pub root_title: Option<String>,    // reserved; currently always None
    pub files: Vec<PathBuf>,           // every scanned file (rerun-if-changed)
}
```

## Code generation

`leaf_router_build::codegen::generate(tree, state_type)` renders the
generated source as a `String` — the same text `Builder::build` writes.
Tooling (including the snapshot tests) can inspect output without touching
the filesystem. What the generated code contains, and how routes are
matched at runtime, is covered in
[Generated code](/reference/generated-code/) and
[Route file conventions](/reference/route-file-conventions/).

`BuildError` is `#[non_exhaustive]` and implements `Display` and
`std::error::Error`; every variant names the files involved.

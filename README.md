# Leaf Router

<div align="center">

**Your folder tree is your route table.**

File-based routing for [CPUI](https://cpui.io) apps — made for immediate mode, generated at build time, and boring in exactly the right ways.

[![crates.io](https://img.shields.io/crates/v/leaf-router.svg)](https://crates.io/crates/leaf-router)
[![Documentation](https://img.shields.io/badge/docs-leaf--router.vercel.app-brightgreen)](https://leaf-router.vercel.app)
[![CI](https://github.com/Alaric-senpai/leaf-router/actions/workflows/ci.yml/badge.svg)](https://github.com/Alaric-senpai/leaf-router/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE-MIT)

</div>

> **Unofficial project.** Leaf Router is independent and is not affiliated with, endorsed by, or sponsored by the CPUI project. "CPUI" is used here only to describe compatibility.

<div align="center">
  <img src="sites/docs/src/assets/generated/hello-home.png" width="720" alt="The leaf-example-hello tutorial app: file-based routes, a sidebar, and a live router inspector">
</div>

Stop hand-writing a route enum. Stop keeping a parallel list of `match` arms in sync with your screens. Drop a `page.rs` in a folder, and the route exists:

```text
src/routes/
├── layout.rs                 →  /           (shared shell, wraps everything below)
├── page.rs                   →  /
├── about/page.rs             →  /about
├── users/
│   ├── page.rs               →  /users
│   └── [id]/page.rs          →  /users/42     (params.id == "42")
├── docs/[...rest]/page.rs    →  /docs/a/b/c   (params.rest == ["a", "b", "c"])
├── blog/[[...slug]]/page.rs  →  /blog         (optional catch-all)
└── not_found.rs              →  whatever matches nothing else
```

At build time, `leaf-router-build` scans that tree and generates a typed `Route` enum, a `render` dispatcher, and per-page `Params` structs. Your pages are ordinary Rust functions. Nothing touches the filesystem at runtime, so single-executable packaging stays exactly as simple as it was before you added routing.

## Why this fits CPUI

CPUI is immediate mode: `ui` describes the whole interface every frame, it may run **twice** per frame, and nothing runs while idle. A router that fights that model produces double pushes, stale state, and allocated trash. Leaf Router is shaped around it:

- **Navigation is queued, then applied once.** Pages call `nav.push_path("/about")` (or click a `Link`); the intent is applied after the frame, last one wins, and applying twice is a no-op — so a double `ui` run can't double-navigate.
- **Steady frames allocate nothing.** Hooks read a cached per-frame snapshot. A test with a counting allocator renders frames with hooks and links on screen and asserts zero allocations.
- **Your state stays yours.** The router holds navigation state only — history, the current route, and handles you asked for (`use_route_state`, `use_layout_state`). App state is a struct you own.

```rust
// Inside fn ui(&mut self, ui: &mut Ui<'_>):
let nav = Rc::new(Nav::new());
let route = self.router.route().clone();
leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
    render(&route, &mut self.state, ui, &nav);
});
let _ = self.router.apply_without_guard(&nav);
```

That is the entire frame wiring. The screenshot above is this exact code, running.

## A page is one function

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.heading("User");
    ui.text(format_args!("This is user {}.", params.id));
}
```

Dynamic segments, catch-alls, nested `layout.rs` files, a root `guard.rs`, page titles (`TITLE`), search params, scroll restoration, and per-window routers all compose from the same small set of types. You get a typed `Route` enum (`Route::UsersId("42".to_owned())`), `parse`/`path` round-trips, and a `Link` widget — never stringly-typed paths.

## Get going in five minutes

Add the crates (your app depends on CPUI directly; the adapter never re-exports it):

```toml
[dependencies]
leaf-router = "0.1"
leaf-router-cpui = "0.1"
cpui = ">=0.1.3"

[build-dependencies]
leaf-router-build = "0.1"
```

Generate the route table from `build.rs`:

```rust
fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
```

Or start a project the whole way: `cargo leaf new my-app`, then `cargo leaf routes`, `cargo leaf check`, and `cargo leaf add page settings`.

## Highlights

- **File-based routes** — `page.rs`, `layout.rs`, `not_found.rs`, root-only `guard.rs` — with groups `(group)` and private folders `_private/`.
- **Typed everything** — generated `Route` enum, `Params` structs, `ParamMap`, immutable `SearchParams`, capped `History`.
- **Guards with loop protection** — allow or redirect any destination; eight hops max, then the not-found route.
- **Hooks that read the frame** — `use_pathname`, `use_params`, `use_search_params`, layout segments, route and layout state.
- **No runtime filesystem, no repaint polling, no threads** — idle stays idle.
- **One `cpui` in your graph** — `leaf-router-cpui` declares `cpui = ">=0.1.3"` with no upper bound and is harness-tested against every published release from 0.1.3 through 0.4.3, so you pin CPUI yourself and the adapter follows.
- **Zero-dependency core** — `leaf-router` has no dependencies at all.

## Crates

| Crate | Purpose |
|---|---|
| `leaf-router` | Core: `Location`, `SearchParams`, `History`, `Nav`, `Router`, state handles. Zero dependencies, no CPUI. |
| `leaf-router-cpui` | CPUI adapter: render scope, hooks, `Link`, multi-window support, version compatibility. |
| `leaf-router-build` | Build-time scanner and code generator for your `build.rs`. |
| `cargo-leaf` | `cargo leaf` CLI: `new`, `add`, `routes`, `check`, `dev`. |

## Compatibility

`leaf-router-cpui` works with every published CPUI release from **0.1.3 upward** and is tested against 0.1.3, 0.1.4, 0.2.0, 0.2.1, 0.3.0, 0.4.0, 0.4.1, 0.4.2, and 0.4.3. A daily canary checks the newest CPUI automatically. The capability table — which APIs are used, since which version, and what falls back on older releases — is in [`compat/capabilities.toml`](compat/capabilities.toml).

## Documentation

Full documentation lives at [leaf-router.vercel.app](https://leaf-router.vercel.app): concepts, guides, an exhaustive API reference, compatibility pages, and a cookbook in progress. The source is in [`sites/docs`](sites/docs).

Runnable examples ship in the repo:

- [`examples/hello`](examples/hello) — the tutorial app in the screenshot: shell, sidebar, inspector, guards, search params, scroll lab.
- [`examples/multi-window`](examples/multi-window) — one router per window.
- [`examples/api-tour`](examples/api-tour) — the compiled snippets behind the core reference.

## License

MIT. See [`LICENSE-MIT`](LICENSE-MIT). CPUI itself is Apache-2.0; run `cargo about` before you ship to generate your third-party notices.

# Leaf Router

A file-based router **for CPUI** applications, modelled on the Next.js App
Router: the folder tree under your app's `src/routes/` directory is the
route table.

> **Unofficial project.** Leaf Router is an independent project and is not
> affiliated with, endorsed by, or sponsored by the CPUI project. "CPUI"
> is used here only to describe compatibility.

Leaf Router turns your route folders into a typed `Route` enum and a
`render` dispatcher at build time. Pages, nested layouts, and a
not-found page are ordinary Rust functions; navigation is queued as
intents and applied once per frame, which fits CPUI's immediate-mode
model.

## Features

- File-based routes: `page.rs` files become routes automatically
- Dynamic segments (`[id]`), catch-alls (`[...rest]`), and optional
  catch-alls (`[[...slug]]`)
- Route groups (`(group)`) and private folders (`_private/`)
- Nested `layout.rs` chains that wrap pages and persist while mounted
- A typed, generated `Route` enum with `parse`, `path`, and typed
  params — no stringly-typed routing
- Core navigation primitives: `Location`, `SearchParams`, `History`,
  queued `Nav` intents, and a `Router` with guard application
- Build-time code generation in your app's `build.rs` — no filesystem
  access at runtime, so single-executable packaging is unaffected
- Tested against every published CPUI release from 0.1.3 upward

## Quick start

Add the crates to your CPUI app:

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

Include the generated routes in your app crate and render the current
route from your `App::ui` implementation:

```rust
pub struct AppState;

leaf_router::include_routes!{}

// Inside `fn ui(&mut self, ui: &mut Ui<'_>)`:
let mut nav = leaf_router::Nav::new();
render(self.router.route(), &mut self.state, ui, &mut nav);
let _ = self.router.apply_without_guard(&mut nav);
```

Each folder with a `page.rs` becomes a route. For example,
`src/routes/users/[id]/page.rs` handles `/users/42` and receives the
segment as typed `Params`:

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    params: &Params<'_>,
) {
    ui.heading("User");
    ui.text(format_args!("This is user {}.", params.id));
}
```

See [`examples/hello`](examples/hello) for a complete runnable app
(home, about, a dynamic user page, catch-all routes, a root layout,
and a not-found page).

## Crates

| Crate | Purpose |
|---|---|
| `leaf-router` | Core routing: location, search params, history, navigation intents, and the router. Zero dependencies and no CPUI dependency. |
| `leaf-router-cpui` | CPUI adapter: rendering integration, hooks, the Link widget, and the compatibility layer across CPUI versions. Supports every published CPUI from 0.1.3 upward. |
| `leaf-router-build` | Build-time route scanner and code generator, used from your app's `build.rs`. |
| `cargo-leaf` | Command-line tooling for Leaf Router projects (`cargo leaf …`). |

## Compatibility

`leaf-router-cpui` requires `cpui = ">=0.1.3"` with no upper bound and
is tested against CPUI 0.1.3, 0.1.4, 0.2.0, and 0.2.1. The detailed
capability table — which CPUI APIs are used, since which version, and
what fallback is provided on older releases — lives in
[`compat/capabilities.toml`](compat/capabilities.toml).

## Documentation

Full documentation lives in [`sites/docs`](sites/docs).

## License

MIT. See [`LICENSE-MIT`](LICENSE-MIT).

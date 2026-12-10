---
title: Installation
description: "Crates, versions, and requirements — everything you need before wiring up the router."
---

This page gets Leaf Router into your project: which crates to add, which
versions work together, and the Rust versions required. If you would rather
scaffold a ready-made app, run `cargo leaf new <name>` and skip to
[Quick start](/quick-start/).

## Requirements

| Requirement | Value |
|---|---|
| CPUI | `>= 0.1.3`, no upper bound |
| Rust — `leaf-router-cpui` | 1.89 or newer (the same minimum CPUI requires) |
| Rust — `leaf-router`, `leaf-router-build`, `cargo-leaf` | 1.85 or newer |
| Edition | 2024 (all crates) |

Newer CPUI versions work without pinning the router to an old copy: your app
resolves exactly one CPUI, and the adapter adapts to whichever version you
selected. Tested versions are listed in the
[version matrix](/compatibility/version-matrix/).

## The crates

| Crate | Role | Add it when |
|---|---|---|
| `leaf-router` | Core: `Router`, `History`, `Location`, `SearchParams`, `Nav`, the `Route` trait. Zero dependencies, no CPUI. | Always |
| `leaf-router-cpui` | Adapter: `Link` widget, hooks, per-window routers, and version compatibility. Depends on CPUI. | Always (for CPUI apps) |
| `leaf-router-build` | Build-time scanner and code generator. Runs inside your `build.rs`; never linked into your app. | Always, as a build dependency |
| `cargo-leaf` | The `cargo leaf …` command-line tool: project scaffolding, route listing, checks. | Optional, for development |

CPUI types (`Ui`, `Window`, and so on) are **not** re-exported from
`leaf-router-cpui`. Your app depends on CPUI itself — you need it for the
`App` trait anyway — and names `cpui::Ui` from your own dependency. That
keeps your editor's go-to-definition pointed at the exact CPUI version your
app builds against.

## Add the dependencies

In your application crate's `Cargo.toml`:

```toml
[dependencies]
leaf-router = "0.1"
leaf-router-cpui = "0.1"
cpui = ">=0.1.3"

[build-dependencies]
leaf-router-build = "0.1"
```

Then wire up a build script. Create `build.rs` in the app root:

```rust
fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
```

`Builder` options (`routes_dir`, `state_type`, and the generated-file name)
are described in [Configuration](/reference/configuration/). The full
`main.rs` wiring — router, scope, render, apply — is walked through in
[Quick start](/quick-start/).

## Verify the installation

```bash
cargo build
```

A successful build means the scanner accepted your routes tree and generated
`leaf_routes.rs` in the build output directory. To inspect what was found
without building, run:

```bash
cargo leaf routes
cargo leaf check
```

`routes` prints every route and the file behind it; `check` reports
conflicts and probable mistakes (for example, a missing `not_found.rs`).
Both are described in the [CLI reference](/reference/cli/).

## Updating later

- **Newer CPUI:** bump your `cpui` requirement. Nothing else changes; if a
  CPUI release ever breaks the adapter, the fix ships as a router patch and
  the [compatibility pages](/compatibility/how-maintained/) explain how new
  releases are tracked.
- **Newer router:** bump the three `0.1` requirements together. Minor router
  releases may change APIs; patch releases are compatible.

## See also

- [Version matrix](/compatibility/version-matrix/) — tested CPUI versions.
- [Capability fallbacks](/compatibility/capability-fallbacks/) — what
  degrades gracefully on older CPUI versions.
- [Packaging](/guides/packaging/) — single-executable builds, mobile
  library crates, and licence notices.

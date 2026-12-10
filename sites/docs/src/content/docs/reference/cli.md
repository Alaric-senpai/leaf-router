---
title: CLI
description: "Every cargo leaf command and flag."
---
The `cargo leaf` command supports project creation and route inspection: it scaffolds an application, adds pages, layouts, and not-found files, prints the route tree, and checks a routes directory for conflicts or unrecognized files.

The binary is installed as `cargo-leaf` and is normally invoked through Cargo. When Cargo runs it, the `leaf` argument is passed automatically and accepted:

```bash
cargo leaf new my-app
cargo leaf add page users/[id]
cargo leaf routes --json
cargo leaf check
```

Running the binary directly without the `leaf` prefix works the same way.

## `cargo leaf new <name>`

Creates a directory named `<name>` containing a runnable application: a `Cargo.toml` with the Leaf Router crates, `cpui`, and the recommended release profile, a `build.rs` that generates the routes, `src/main.rs` wiring the router into a CPUI `App`, and root `page.rs`, `layout.rs`, and `not_found.rs` stubs under `src/routes/`.

The name must start with a letter or underscore and contain only letters, digits, `-`, and `_`. An existing directory is never overwritten; the command fails instead. Run `cargo run` inside the new directory to start the application.

## `cargo leaf add page|layout|not-found <path>`

Writes a route file stub for `<path>` and creates any missing folders:

```bash
cargo leaf add page about
cargo leaf add page users/[id]
cargo leaf add layout settings
cargo leaf add not-found
```

- `page` writes `<path>/page.rs`. Folders use the same syntax as routes on disk, so `users/[id]` declares a dynamic segment. The stub references each declared parameter, for example `params.id`, so it compiles as written.
- `layout` writes `<path>/layout.rs`, wrapping every page below that folder.
- `not-found` writes the root `not_found.rs`. This page is only supported at the routes root, so a nested path is rejected.

Existing files are never overwritten. The application state type used in the stubs defaults to `crate::AppState` and can be changed with `--state-type <type>`.

## `cargo leaf routes [--routes-dir <dir>] [--json]`

Scans the routes directory (default `src/routes`) and prints one line per route: the URL pattern, the generated `Route` variant, and the `page.rs` file behind it. Layouts wrapping each route, the not-found page, and the guard, when present, are printed as well.

With `--json`, the routes are printed as a JSON array for consumption by tooling. Each entry has `pattern`, `variant`, `page_file`, `title` (the page's `TITLE`, or `null`), and `layouts`.

## `cargo leaf check [--routes-dir <dir>]`

Validates the routes directory. Conflicting routes — two pages resolving to the same URL, routes that differ only in letter case, an optional catch-all colliding with its parent page, and similar problems — are reported and cause a non-zero exit status.

Problems that do not prevent routing are printed as warnings with a zero exit status:

- no `not_found.rs` page was found (unmatched paths use the generated fallback page);
- files in the tree that are not recognized route files (`page.rs`, `layout.rs`, `not_found.rs`, `guard.rs`) and will be ignored.

## `cargo leaf dev [-- <cargo arguments>]`

Rebuilds and reruns the application whenever a source file changes, using [`cargo-watch`](https://github.com/cargo-watch/cargo-watch) when it is installed:

```bash
cargo leaf dev
cargo leaf dev -- run --release
```

Arguments after `--` are forwarded to the watched `cargo run` invocation; without them the application is run with `cargo run`. `cargo-watch` stays an optional external tool: when it is not installed, the command fails and prints installation guidance instead of starting anything.

## See also

- [Quick start](/quick-start/) for creating a project by hand.
- [Route file conventions](/reference/route-file-conventions/) for the files the scanner recognizes.

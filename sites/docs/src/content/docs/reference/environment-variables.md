---
title: Environment variables
description: "Every environment variable the router reads, and the ones it deliberately ignores."
---

The router reads no environment variables of its own. The only variables
involved are the standard ones Cargo sets for build scripts:

| Variable | Set by | Read by | Effect |
|---|---|---|---|
| `OUT_DIR` | Cargo | `leaf-router-build` | Where `leaf_routes.rs` is written. Missing means the build script is not running under Cargo, and `Builder::build` returns `BuildError::MissingOutDir`. |
| `CARGO_MANIFEST_DIR` | Cargo | your `build.rs` (via Cargo) | The package root that relative `routes_dir` paths resolve against. |

## What is not read

- No CPUI-version override variable: the adapter detects nothing at
  runtime; version differences are resolved at compile time.
- No runtime configuration: `Router`, `Nav`, and the hooks take all their
  settings as arguments or from the application's own state.

Applications are free to use their own environment variables (for example,
to pass an initial path from a command-line argument, or to pick a locale);
the router has no opinion about them.

## See also

- [Configuration](/reference/configuration/) — the builder options.
- [Build crate](/reference/build-crate/) — `OUT_DIR` handling.

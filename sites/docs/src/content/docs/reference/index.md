---
title: Reference overview
description: "Every reference page, what it covers, and where to start for a given question."
---

The reference answers one question: **what exactly happens if I call this?** It
is exhaustive and precise on purpose. For the why, start with
[Concepts](/concepts/file-based-routing/); for tasks, use the
[Guides](/guides/sidebar-app/).

## Router API

| Page | Covers |
|---|---|
| [Core API](/reference/core-api/) | `Location`, `SearchParams`, `ParamMap`, `Route`, `History`, `Nav`, `Router`, state, `RouteError`, limits |
| [CPUI adapter](/reference/cpui-adapter/) | Render scope, `RouterHandle`, hooks, `Link`, `WindowRouters`, compat helpers |
| [Hooks reference](/reference/hooks-reference/) | Every hook in one list |
| [Link widget](/reference/link-widget/) | Every `Link` builder and getter |
| [Build crate](/reference/build-crate/) | `Builder`, scanner types, code generation |

## Routes and generated code

| Page | Covers |
|---|---|
| [Route file conventions](/reference/route-file-conventions/) | Folder grammar, special files, signatures, priority, conflicts |
| [Generated code](/reference/generated-code/) | The `Route` enum and `render` the build script writes |

## Tooling

| Page | Covers |
|---|---|
| [CLI](/reference/cli/) | Every `cargo leaf` command and flag |
| [Configuration](/reference/configuration/) | Builder options and defaults |
| [Cargo features](/reference/cargo-features/) | Feature flags (none exist today) |
| [Environment variables](/reference/environment-variables/) | Variables the crates read |
| [Limits and constants](/reference/limits-and-constants/) | Every limit and the error it triggers |
| [Errors and diagnostics](/reference/errors-and-diagnostics/) | Every build and runtime error message |
| [Glossary](/reference/glossary/) | Terms used across the documentation |

## See also

- [Compatibility](/compatibility/version-matrix/) — supported CPUI versions.
- [Introduction](/introduction/) — what the router is and is not.

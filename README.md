# Leaf Router

A file-based router **for CPUI**, modelled on the Next.js App Router: the
folder tree under your app's `src/routes/` is the route table.

> **Unofficial project.** Leaf Router is an independent, unofficial project
> and is not affiliated with, endorsed by, or sponsored by the CPUI project.
> "CPUI" is used here only to describe compatibility. See the CPUI project's
> trademark notice for the terms governing use of its name.

## Status

Phase 0 (audit and foundations) is in progress. The public API is not yet
implemented; see the documentation site source under `sites/docs/` for the
planned design, and `CHANGELOG.md` for progress.

## Crates

| Crate | Purpose |
|---|---|
| `leaf-router` | Core routing: location, history, navigation intents. Zero dependencies, no CPUI dependency. |
| `leaf-router-cpui` | CPUI adapter: `Link` widget, hooks, render glue, compatibility layer. Supports every published CPUI from 0.1.3 upward. |
| `leaf-router-build` | Build-time route scanner and code generator, used from your app's `build.rs`. |
| `cargo-leaf` | CLI (`cargo leaf …`) for scaffolding projects and pages. |

## Compatibility

`leaf-router-cpui` declares `cpui = ">=0.1.3"` with no upper bound and is
tested against CPUI 0.1.3, 0.1.4, 0.2.0, and 0.2.1 (latest at scaffold time).
The full capability table lives in `compat/capabilities.toml`.

## License

MIT. See `LICENSE-MIT`.

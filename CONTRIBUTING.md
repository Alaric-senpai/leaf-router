# Contributing

Leaf Router is a file-based router for CPUI apps. Contributions are welcome.

## Setup

```bash
cargo xtask ai-docs-init   # create the local agent notebook under docs/ (git-ignored)
cargo xtask docs-check     # verify ignore rules and doc references
cargo test
```

## Rules that matter

- **Never invent CPUI APIs.** Verify any CPUI API against the exact version
  you target (docs.rs for that version, or the crate source) before using it.
- **All CPUI calls go through `crates/leaf-router-cpui/src/compat.rs`.**
  No other module in the adapter may call a CPUI API directly.
- **No tracked file may reference the untracked `docs/` notebook.** If a
  decision matters to users, promote it into `sites/docs/` instead.
- The core crate (`leaf-router`) has **zero dependencies** and must not
  depend on CPUI.
- Keep the router free of steady-frame allocations: parse and allocate on
  navigation only, and never request repaints from router code.

## Commits

Use Conventional Commits. Add a `CHANGELOG.md` entry for every user-visible
change; prefix breaking changes with `**Breaking**`.

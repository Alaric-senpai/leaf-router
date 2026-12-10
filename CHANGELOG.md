# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
entries that break compatibility start with `**Breaking**`.

## [Unreleased]

### Added

- Phase 0 foundations: workspace with four crates (`leaf-router`,
  `leaf-router-cpui`, `leaf-router-build`, `cargo-leaf`), `cargo xtask`
  helpers (`ai-docs-init`, `docs-check`), verified CPUI capability and
  version tables under `compat/`, CI workflow skeletons, and the official
  documentation site scaffold under `sites/docs/`.
- Phase 1 core crate (`leaf-router`): `Location` with strict path
  normalization and percent-decoding, `SearchParams`, `History`, queued
  `Nav` intents, `Router` with guard application (max 8 redirect hops),
  `Route` trait, and the `include_routes!{}` macro. Zero dependencies,
  no unsafe.
- Phase 1 scanner/codegen (`leaf-router-build`): file-based route scanner
  (static, `[dynamic]`, `[...catch-all]`, `[[...optional catch-all]]`,
  `(groups)`, `_private` folders, nested `layout.rs` chains) with typed
  conflict detection, and code generation for the `Route` enum,
  `parse`/`path`/`param_map`, and a `render` dispatcher with per-route
  `ui.key` scoping. Minimal `examples/hello` app (home, about, dynamic
  user page) builds and type-checks against CPUI 0.1.3 and 0.2.1.

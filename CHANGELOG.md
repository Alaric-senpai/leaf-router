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
  `Route` trait, and the `include_routes!()` macro. Zero dependencies,
  no unsafe. Scanner/codegen in `leaf-router-build` is in progress.

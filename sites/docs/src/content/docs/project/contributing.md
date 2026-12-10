---
title: Contributing
description: "Setting up, ground rules, and how changes are verified."
---

Contributions are welcome — bug reports with a reproduction, documentation
fixes, and focused pull requests. For anything larger than a focused fix,
please open an issue first so the design can be discussed before code is
written.

## Setting up

You need a stable Rust toolchain (the repository pins its development
toolchain in `rust-toolchain.toml`) and, for the documentation site, Node
LTS. Then:

```bash
git clone <repository-url> leaf-router
cd leaf-router
cargo test --workspace
cargo xtask docs-check
```

The docs site lives in `sites/docs/` (`npm install`, then `npm run dev`
or `npm run build`).

## Ground rules

- **Verify CPUI APIs against the exact version.** CPUI's online guides
  describe the newest release, which may differ from 0.1.3. Check
  versioned API documentation or the crate source for the version in
  question before using an API, and record the minimum version in
  `compat/capabilities.toml` when you rely on a new one.
- **CPUI calls belong in the compatibility module.** All CPUI usage in
  the adapter goes through `crates/leaf-router-cpui/src/compat.rs` (plus
  the documented fallback traits). Code elsewhere names CPUI types from
  the application's own dependency — the adapter deliberately does not
  re-export CPUI.
- **The core crate stays dependency-free.** `leaf-router` has no
  third-party dependencies and no CPUI dependency; new dependencies
  elsewhere need a clear justification (size, licence, maintenance).
- **Public API needs worked examples.** Every public item carries a doc
  comment with a runnable example, and user-facing behavior changes are
  documented on this site and in `CHANGELOG.md` in the same change.
  Documentation code samples are generated from compiled examples where
  possible, so they cannot drift from reality.
- **No steady-frame allocations, no repaints.** The router must not
  allocate on a stable frame, request repaints, spawn threads, or poll.
  Changes that affect rendering should keep the zero-allocation test
  green.
- **Comments explain why, not what**, and commit messages follow
  [Conventional Commits](https://www.conventionalcommits.org) with
  breaking changes marked.

## Verifying a change

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask docs-check
cargo xtask compat            # all supported CPUI versions
npm --prefix sites/docs run build   # when docs changed
```

`cargo xtask release-check` runs the Rust-side sequence (including the
compatibility matrix) in one go.

## Security reports

Please do not open public issues for security problems. Follow the
process in the repository's `SECURITY.md` (private reporting) so fixes
can land before details are published.

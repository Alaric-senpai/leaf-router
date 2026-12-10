---
title: Packaging and release notes
description: "Ship the single executable — release profile, cargo-packager, mobile library structure, and licence notices."
---

Leaf Router is designed so packaging needs no special handling:

- **No runtime files.** Routes are compiled into your binary by your
  `build.rs`; nothing is read from disk while the app runs. The
  single-executable model CPUI recommends is unaffected.
- **No threads, timers, or network.** The router spawns nothing and
  makes no build-time network requests; CI and offline builds work the
  same as online ones.
- **No extra dependencies in the core.** `leaf-router` depends on
  nothing, which keeps licence-notice generation (for example with
  `cargo-about`) simple: list the four Leaf Router crates under MIT
  alongside your other dependencies.

## Release profile

CPUI's recommended release profile composes with the router unchanged —
the router contains no `catch_unwind` and no panic-based control flow:

```toml
[profile.release]
lto = "fat"
codegen-units = 1
strip = true
panic = "abort"
opt-level = 3
```

`cargo leaf new` writes this profile into scaffolded projects for you.

## cargo-packager

Desktop packaging with `cargo-packager` (`.deb`, `.dmg`, NSIS/MSI, …)
works as documented for CPUI: its `before-packaging-command` runs a
normal `cargo build --release`, your `build.rs` executes, and the
generated routes land in the binary. Nothing router-specific belongs in
the packager configuration.

## Mobile and library structures

On iOS the app is built as a `staticlib` and on Android as a `cdylib`,
with platform glue elsewhere — the app crate may be a library with
`#[cfg(target_os = …)]` entry points. Route generation is independent of
crate type: `build.rs` runs for library crates too, and the generated
file lives in your crate's build output regardless of whether the crate
is a binary or a library. Keep the generated `route` rendering code
target-agnostic (it is) and put platform differences in your own
`lib.rs`/`main.rs` split.

Multi-window features degrade on single-window platforms: requests to
open new windows are treated as ordinary in-window navigation. See
[Multiple windows](/concepts/multiple-windows/).

## Binary size

The router is built to stay small: zero-dependency core, borrowed
parameters during rendering, and allocation only on navigation. The
workspace keeps a measured baseline of CPUI's own hello example
(8,499,840 bytes on Linux x86_64 with the profile above) and a budget of
a single-digit percentage delta; `cargo xtask size` in the router's
repository reports the current figure. For your app, compare release
binaries before and after adopting the router — the delta should be
small and stable across releases.

## See also

- [Installation](/installation/) — dependency setup and MSRV notes.
- [Compatibility: version matrix](/compatibility/version-matrix/) — CPUI
  versions the router builds against.
- [Generated code](/reference/generated-code/) — what ends up in your
  binary.

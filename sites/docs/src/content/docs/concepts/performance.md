---
title: Performance
description: "What the router costs per frame, per navigation, and in binary size, and how each claim is tested."
---

The router is built for immediate mode: it does no work on idle frames, allocates nothing on a steady frame, and its per-navigation cost is bounded by the length of the path.

## Steady frames

A steady frame is one where nothing navigates: the same route renders again with the same state. For those frames:

- **No allocation.** An integration test installs a counting global allocator, renders several warm-up frames through CPUI's `Offscreen`, then asserts zero allocations for the next frames with text, scoped hooks, and `Link` widgets on screen.
- **No repaint requests.** The router never calls `request_repaint` or `request_repaint_after`, and spawns no threads or timers. Frames happen because CPUI has input or because your app asks for them.
- **No polling.** Nothing runs between frames.

Hook values are cached per frame in the render scope, so calling a hook many times reads the same snapshot instead of rebuilding it.

## Navigation

A navigation parses the target path once, allocates the parsed `Location` (path, query, and any parameters), applies the queued intent, bumps the generation, and re-renders. The cost is proportional to the number of path segments:

- Matching is O(segments): no regular expressions, no backtracking beyond the documented priority order (static, then dynamic, then catch-all, then optional catch-all).
- Only one intent is applied per frame: within a frame the last queued intent wins, and applying twice is a no-op the second time (CPUI may run `ui` twice).
- History keeps at most 100 entries by default; pushing past the cap discards the oldest entry.

Criterion benchmarks in `crates/leaf-router/benches/router.rs` track `Location` parsing, URL rebuilding, search-param parsing, and applying a push. Run them with `cargo bench -p leaf-router`. Absolute numbers depend on the machine; watch for regressions between commits instead.

## Binary size

The router adds very little to a CPUI app. The documented budget is a single-digit percentage of a plain CPUI hello-world binary, checked by `cargo xtask size` against a tracked baseline (a CPUI hello app built with the recommended release profile). The release profile itself matters far more than the router: `lto = "fat"`, `codegen-units = 1`, `strip = true`, and `panic = "abort"` shrink the binary substantially.

The core crate has zero dependencies, so it pulls nothing into your dependency graph.

## See also

- [Immediate mode](/concepts/immediate-mode/) — why steady frames allocate nothing.
- [Limits and constants](/reference/limits-and-constants/) — the caps that bound parsing work.
- [Packaging](/guides/packaging/) — release profile and size settings.

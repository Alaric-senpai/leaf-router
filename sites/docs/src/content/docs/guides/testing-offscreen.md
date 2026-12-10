---
title: Testing navigation with Offscreen
description: "Driving Link clicks and assertions with Offscreen."
---
CPUI renders offscreen for tests. Create an `Offscreen` target and a `Context` with a theme, then drive frames and inspect the result:

```rust
let mut target = cpui::Offscreen::new(800.0, 600.0, 1.0)?;
let mut ctx = cpui::Context::new(cpui::Theme::light());
ctx.frame(&mut target, &mut app);
let pixels = target.snapshot();
```

Each `ctx.frame` call returns a `FrameOutput` describing that frame: `drawn` reports whether pixels were produced, and `repaint` reports whether another frame was requested. `target.snapshot()` returns the rendered pixels for pixel-level assertions. After driving frames, assert on the router's route, location, and history.

To verify steady-state rendering, warm up the context with several frames so CPUI fills its caches, then count allocations while rendering stable frames. A test-only counting allocator in the test binary can record allocations: render warmup frames, reset the counter, render further unchanged frames, and assert the count stays at zero together with `repaint == false` and an unchanged router generation. The steady-state test in this repository follows exactly that pattern and covers an empty interface, a static text interface, and a hook-scoped interface.

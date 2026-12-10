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

Simulate pointer input through the context input state between frames to exercise clicks, then assert on the router's route, location, and history. This is also the harness used to verify steady-state frames stay allocation-free and idle frames stay idle.

---
title: Configuration
description: "Builder options, Cargo features, and env overrides."
---
Configure generation in your build script:

```rust
leaf_router_build::Builder::new()
    .routes_dir("src/routes")
    .state_type("crate::AppState")
    .build()?;
```

`routes_dir` defaults to `src/routes`, and `state_type` is the path to your application state type as written in your crate. The same builder can scan a tree and return its description for tooling, without writing generated files. Builds rerun automatically when route files change.

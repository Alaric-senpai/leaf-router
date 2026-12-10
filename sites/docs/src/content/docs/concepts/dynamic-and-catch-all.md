---
title: Dynamic and catch-all
description: "[id], [...rest], [[...rest]], and typed Params."
---
Square brackets in a folder name make the segment dynamic. `[id]` captures exactly one segment as a string, `[...rest]` captures one or more segments as a list, and `[[...rest]]` captures zero or more, so the bare parent path also matches.

Values arrive typed and owned in the generated `Route` enum, and as borrowed fields on the generated `Params` struct for the page being rendered:

```rust
use super::Params;

pub fn page(
    _app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    params: &Params<'_>,
) {
    // params.id: &str for [id]; params.rest: &[&str] for [...rest]
    let _ = params;
}
```

Percent-decoding is strict UTF-8, encoded separators are rejected, and path length and segment counts are capped, so untrusted input cannot produce unbounded allocations. See [Route file conventions](/reference/route-file-conventions/).

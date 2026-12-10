---
title: A sidebar + content app
description: "A persistent sidebar layout with routed content."
---
A layout is the natural home for application chrome. Put the sidebar markup in a root `layout.rs`, render `children` beside it, and each page supplies only its content area:

```rust
ui.column().children(|ui| {
    ui.heading("Leaf Shell");
    children(app, ui, nav);
});
```

Navigation between sections is then a matter of queueing intents from the sidebar, while the layout itself stays mounted and keeps its internal state across page changes.

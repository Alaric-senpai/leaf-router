---
title: Persisting history between runs
description: "Saving and restoring history paths between runs."
---
History can be serialized without any router-specific format. `history.to_paths()` returns the full URL of every entry, and `History::from_paths` rebuilds a history from those strings with a chosen capacity:

```rust
let paths = router.history().to_paths();
// store `paths` however your application prefers

let restored = leaf_router::History::from_paths(paths, 100)?;
```

Restored entries are parsed and normalized like any other incoming path.

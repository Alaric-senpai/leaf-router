---
title: Passing an initial path
description: "CLI args and deep links via Router::from_path."
---
Start the router from an initial path when an application receives one from the command line or another entry point:

```rust
let router = leaf_router::Router::<Route>::from_path("/users/42")?;
```

Every incoming string is treated as untrusted: paths are normalized and percent-decoded strictly, length and segment caps apply, and an unmatched path resolves to the not-found route.

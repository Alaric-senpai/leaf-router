---
title: Search params
description: "Reading, updating, and round-tripping query parameters."
---
Search parameters live on the `Location`. Parse a path once and read the query through `location.search_params()`:

```rust
let location = leaf_router::Location::parse("/search?q=rust&page=2")?;
assert_eq!(location.search_params().get("q"), Some("rust"));
```

Repeated keys are preserved: use `get_all` for every value and `has` to test presence. Updates are immutable — `set` and `remove` return a new `SearchParams`, and converting back with `to_query_string` round-trips the encoding.

Paths are normalized on parse: a leading slash is enforced, duplicate separators collapse, and dot segments are rejected.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.

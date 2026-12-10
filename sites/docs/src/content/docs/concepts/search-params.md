---
title: Search params
description: "Reading, updating, and round-tripping query parameters."
---
Search parameters live on the `Location`. Parse a path once and read the query through `location.search_params()`:

```rust
let location = leaf_router::Location::parse("/search?q=rust&page=2")?;
assert_eq!(location.search_params().get("q"), Some("rust"));
```

Repeated keys are preserved. Use `get` for the first value, `get_all` for every value, and `has` to test presence:

```rust
let params = leaf_router::SearchParams::parse("tag=rust&tag=cpui");
assert_eq!(params.get_all("tag"), vec!["rust", "cpui"]);
assert!(params.has("tag"));
```

## Updating parameters

Updates are immutable: `set` and `remove` return a new `SearchParams` and leave the original unchanged.

```rust
let params = leaf_router::SearchParams::parse("page=1");
let next = params.set("page", "2");
assert_eq!(params.get("page"), Some("1"));
assert_eq!(next.get("page"), Some("2"));

let cleared = next.remove("page");
assert!(!cleared.has("page"));
```

Convert back with `to_query_string`. Encoding round-trips: spaces are written as `+`, and reserved characters such as `&` inside a value are percent-encoded. Decoding accepts both `+` and percent-encoded forms.

To build a new location from updated parameters, combine the path with the encoded query:

```rust
let location = leaf_router::Location::from_parts(
    "/search",
    &params.set("page", "2").to_query_string(),
    None,
);
```

## Navigation with a query string

Queue a full path, including its query string, with `Nav::push_path`; the query is preserved in history and exposed to hooks on arrival:

```rust
nav.push_path("/search?q=rust&page=2")?;
```

Inside a page, read the current parameters with [`use_search_params`](/concepts/hooks/):

```rust
let query = leaf_router_cpui::use_search_params()
    .and_then(|params| params.get("q").map(str::to_owned))
    .unwrap_or_default();
```

## Parsing rules

Paths are normalized on parse: a leading slash is enforced, duplicate separators collapse, dot segments are rejected, and percent-encoded segments are decoded strictly. The query string is capped in length, and malformed percent sequences in the query are preserved literally rather than causing an error, so untrusted input never panics the parser.

## See also

- [Navigation](/concepts/navigation/) — pushing, replacing, and redirecting
- [Hooks](/concepts/hooks/) — reading parameters inside a page

---
title: Search params
description: "Reading, updating, and round-tripping query parameters — Location, SearchParams, and navigation with query strings."
---

Search parameters are the part of a URL after the `?`: the `q=rust&page=2`
in `/search?q=rust&page=2`. They are the right tool for "view state" that
belongs in the address — current tab, page number, filter text — because
they restore with history, survive back/forward, and can be deep-linked.

This page covers the two types involved, `Location` and `SearchParams`,
and how query strings flow through navigation.

## Location: path, search, and hash

A `Location` is the parsed form of one URL string:

```rust
let location = leaf_router::Location::parse("/users/42?tab=posts#top")?;
assert_eq!(location.path(), "/users/42");
assert_eq!(location.search(), "tab=posts");
assert_eq!(location.hash(), Some("top"));
assert_eq!(location.search_params().get("tab"), Some("posts"));
```

| Accessor | Returns |
|---|---|
| `path()` | `&str` — the decoded, normalized path |
| `search()` | `&str` — the raw query string without `?` |
| `hash()` | `Option<&str>` — the fragment without `#` (kept, currently unused by matching) |
| `search_params()` | `&SearchParams` — parsed lazily on first call, cached after |
| `segments()` | `Vec<&str>` — the path split into segments |
| `to_url_string()` | `String` — path, query, and hash reassembled and re-encoded |

Parsing normalizes (leading slash enforced, empty segments collapsed,
dot segments rejected, strict percent-decoding) and enforces length caps:
2048 bytes of path, 128 segments, 8192 bytes of query. `Location::parse`
returns `Result<_, RouteError>` for paths — oversized or malformed input
is an error you decide how to handle, never a panic.

You can also build a location from parts:

```rust
let location = leaf_router::Location::from_parts(
    "/search",
    &leaf_router::SearchParams::parse("page=1")
        .set("page", "2")
        .to_query_string(),
    None,
)?; // "/search?page=2"
```

`Location::default()` is the root location `"/"`.

## SearchParams: reading

`SearchParams::parse("a=1&b=2")` is infallible and preserves order and
**repeated keys**. The read surface:

| Method | Returns |
|---|---|
| `get(key)` | `Option<&str>` — the **first** value for a key |
| `get_all(key)` | `Vec<&str>` — every value, in order |
| `has(key)` | `bool` — whether the key appears at all |
| `iter()` | iterator of `(key, value)` pairs, in order |
| `len()` / `is_empty()` | pair count (repeated keys count separately) |

```rust
let params = leaf_router::SearchParams::parse("tag=rust&tag=cpui&flag&empty=");
assert_eq!(params.get("tag"), Some("rust"));
assert_eq!(params.get_all("tag"), vec!["rust", "cpui"]);
assert_eq!(params.get("flag"), Some(""));   // a bare key has an empty value
assert_eq!(params.get("empty"), Some(""));
assert!(params.has("tag"));
assert_eq!(params.len(), 4);
```

Parsing rules worth knowing:

- Pairs split on `&`; each pair splits on its **first** `=` only, so values
  may contain `=`.
- A pair without `=` is a key with an empty value (`&flag` above); empty
  pairs between `&&` are skipped.
- Decoding accepts both `+` (a space) and percent-encoded bytes (`%26` is
  `&`). Malformed percent sequences are preserved literally rather than
  erroring — query parsing never panics on untrusted input.

## SearchParams: updating

Updates are **immutable**: `set` and `remove` return a new `SearchParams`
and leave the original untouched, so sharing snapshots between frames is
safe.

```rust
let params = leaf_router::SearchParams::parse("page=1&tag=rust");
let next = params.set("page", "2");          // replaces ALL values of "page"
assert_eq!(params.get("page"), Some("1"));   // original unchanged
assert_eq!(next.get("page"), Some("2"));

let cleared = next.remove("tag");
assert!(!cleared.has("tag"));
```

`set(key, value)` removes every existing value for the key and appends the
new pair at the end; `remove(key)` drops all of them. Convert back with
`to_query_string()`: spaces become `+`, and reserved characters inside keys
and values (such as `&` and `=`) are percent-encoded, so the output always
re-parses to the same pairs.

## Navigation with a query string

Queue a full path — query included — and the router keeps it in history
and exposes it to the destination page:

```rust
nav.push_path("/search?q=rust&page=2")?;
```

Inside the destination page, read the current values through the
`use_search_params` hook (see [Hooks](/concepts/hooks/)):

```rust
let query = leaf_router_cpui::use_search_params()
    .and_then(|params| params.get("q").map(str::to_owned))
    .unwrap_or_default();
```

Two consequences follow from storing the query in the location:

- **Back/forward restores the exact parameters**, because the whole
  location is the history entry.
- **Same path, different query is a different history entry** — pushing
  `/search?page=2` while on `/search?page=1` navigates. Only an identical
  full URL (path + query + hash) is ignored as a duplicate push.

To navigate to "same screen, different parameters", build a new location
from the current one (path from `location.path()`, updated query from
`SearchParams`, hash preserved) and push it, or simply construct the path
string as above.

## See also

- [Navigation](/concepts/navigation/) — pushing, replacing, and redirecting.
- [Hooks](/concepts/hooks/) — `use_search_params` and `RouterHandle`.
- [Guards and redirects](/concepts/guards-and-redirects/) — inspecting the
  destination's search params before allowing navigation.

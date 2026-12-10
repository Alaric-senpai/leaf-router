---
title: Persisting history between runs
description: "Save and restore the back stack between runs with to_paths and from_paths — no router-specific file format."
---

`History` serializes to plain strings: every entry's full URL, query
included. Your application stores those strings however it likes (a text
file, an app-data directory, a settings store), and rebuilds the history
on startup. There is no bespoke format to version or migrate — URLs are
just strings, and `History::from_paths` re-validates each one.

## Saving

```rust
let paths = router.history().to_paths();
// store `paths` however your application prefers
```

`to_paths()` returns the entries in stack order, oldest first, with the
current entry last, each rendered as a full URL string
(`/users/42?tab=posts#top`). Save **after** applying navigation — for
example, when `Router::apply` reports a change — so the last entry is
the current location.

## Restoring

`History::from_paths(paths, capacity)` rebuilds a history from those
strings. Each entry is parsed and normalized exactly like any incoming
path; a malformed saved entry fails the whole restore with `Err`, so
keep the previous file (or fall back to a fresh start) rather than
half-restoring. The cursor lands on the last entry.

```rust
let restored = leaf_router::History::from_paths(paths, 100)?;
```

## Putting the restored history into a router

A `Router` derives its current route from its history's current entry,
so restore in two steps: start the router at the saved current URL
(keeping route and location in agreement), then swap in the restored
back stack:

```rust
fn restore(saved: Vec<String>) -> leaf_router::Router<Route> {
    let current = saved.last().cloned().unwrap_or_else(|| "/".to_owned());
    let mut router = leaf_router::Router::<Route>::from_path(&current)
        .unwrap_or_else(|_| {
            leaf_router::Router::<Route>::from_path("/")
                .expect("root is valid")
        });

    if let Ok(history) = leaf_router::History::from_paths(saved, 100) {
        *router.history_mut() = history;
    }
    router
}
```

Saving after applying navigation guarantees the last saved entry equals
`current`, so the swapped-in history and the router's route describe the
same screen, and Back walks the restored stack from the right place.

## Capacity and growth

`from_paths` takes the same capacity you would pass to
`History::with_capacity` (default 100 in the examples). A larger saved
list is truncated to capacity, oldest entries first — decide whether
that matters to you, or save only what you need.

## See also

- [Passing an initial path](/guides/initial-path/) — starting from a
  single saved location.
- [Navigation](/concepts/navigation/) — history semantics: truncation on
  push, replacement, and the cap.
- [Reference: core API](/reference/core-api/) — `History` in full.

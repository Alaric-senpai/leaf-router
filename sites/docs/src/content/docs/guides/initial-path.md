---
title: Passing an initial path
description: "Start the router at a specific URL — CLI arguments, deep links, and restored locations — with Router::from_path."
---

An application often needs to start somewhere other than the home page:
a file passed on the command line, a deep link from another app, or a
location restored from a previous run. `Router::from_path` is the entry
point:

```rust
let router = leaf_router::Router::<Route>::from_path("/users/42?tab=posts")?;
```

It parses and normalizes the string, matches it against your route
table, and seeds history with that single entry. The typed alternative,
`Router::new(Route::UsersId { id: "42".to_owned() })`, is preferable when
the starting route is known at compile time; `from_path` is for strings
that arrive at runtime.

## From the command line

```rust
fn main() {
    let arg = std::env::args().nth(1);
    let start = arg
        .as_deref()
        .filter(|arg| !arg.starts_with('-'))
        .unwrap_or("/");

    let router = leaf_router::Router::<Route>::from_path(start)
        .unwrap_or_else(|_| {
            leaf_router::Router::<Route>::from_path("/").expect("root is valid")
        });

    // run the app with `router` as its navigation state
}
```

Every incoming string is treated as untrusted:

- Normalization applies exactly as for any parse: leading slash enforced,
  empty segments collapsed, dot segments rejected, strict UTF-8
  percent-decoding (an encoded slash cannot smuggle in extra segments).
- Caps apply: 2048 bytes of path, 128 segments, 8192 bytes of query.
  Oversized input returns `Err(RouteError::PathTooLong)` and similar —
  choose a fallback (the root route, above) instead of propagating.
- A well-formed but unknown path still starts the app: the location is
  kept as given and the route resolves to your not-found page, so the
  user lands on a sensible screen rather than a fallback home page.

## Restoring a previous location

Persisting where the user left off is the same mechanism with a stored
string: save `router.location().to_url_string()` when the app closes
(or whenever navigation is applied), then pass it to `from_path` on the
next run. For restoring the whole back stack as well, see
[Persisting history between runs](/guides/persisting-history/).

## Deep links from the operating system

Leaf Router deliberately stops at `from_path`: it does not register URL
schemes, handle platform deep-link events, or read the environment. Your
app (or a platform glue crate) receives the incoming URL however your
platform requires, then hands the string to `from_path` — the router
cannot tell a deep link from a CLI argument, and needs no special mode.

## See also

- [Persisting history between runs](/guides/persisting-history/) —
  saving and restoring the full back stack.
- [File-based routing](/concepts/file-based-routing/) — normalization and
  matching rules applied to the initial path.
- [Reference: core API](/reference/core-api/) — `Router`, `Location`, and
  `RouteError` in full.

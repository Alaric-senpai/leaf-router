---
title: Limits and constants
description: "Every size and depth limit the router enforces, where it is checked, and the error it raises."
---

The router bounds everything it parses so that untrusted input can never
cause unbounded memory use. The values are public constants in `leaf-router`.

## Path and query limits

| Constant | Value | Enforced by | Error |
|---|---|---|---|
| `MAX_PATH_BYTES` | 2048 | `Location::parse`, `Nav::push_path`, `Nav::replace_path` | `RouteError::PathTooLong` |
| `MAX_SEGMENTS` | 128 | `Location::parse` (after normalization) | `RouteError::TooManySegments` |
| `MAX_SEARCH_BYTES` | 8192 | `Location::parse` (query string only) | `RouteError::SearchTooLong` |
| `MAX_GUARD_REDIRECTS` | 8 | `Router::apply` while following guard redirects | none: the navigation resolves to the not-found route |

The limits apply to the **encoded** input as received, before percent
decoding, so an encoded path is measured in the bytes a caller actually
sent. A path exactly at a limit is accepted; one byte more is rejected with
the matching `RouteError`.

## What happens at a limit

- Parsing functions return the error; they never panic or truncate.
- `Nav::push_path` and `Nav::replace_path` return the error and queue
  nothing, so a rejected path cannot silently navigate somewhere else.
- `Router::from_path` returns the error; `Router::new` is infallible
  because it takes a typed route.
- A guard redirect loop is not an error: after eight hops the router
  renders the not-found route, writes it to history once, and stops.

## History capacity

`History` keeps at most 100 entries by default (`History::new`); the
constructor taking a capacity accepts any value, clamped to at least 1.
Pushing beyond the capacity drops the oldest entry. Scroll offsets are
stored per entry and dropped with it.

## Are they configurable?

No. The constants are fixed values of the public API; there are no
environment variables or builder options to change them. If a use case
needs a different bound, raise it upstream rather than working around it.

## See also

- [Errors and diagnostics](/reference/errors-and-diagnostics/) — the exact
  messages for each error.
- [Security](/concepts/security/) — why the limits exist.
- [Core API](/reference/core-api/) — the constants in context.

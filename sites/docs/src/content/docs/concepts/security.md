---
title: Security
description: "How the router treats untrusted input, what it bounds, and how to report a vulnerability."
---

The router treats every path and query string as untrusted input: it may
come from command-line arguments, deep links, saved history, or user typing.

## What is guaranteed

- **No panics on arbitrary input.** `Location::parse`, `SearchParams::parse`,
  and path normalization are total over all strings: they either succeed or
  return a typed `RouteError`. Property tests feed arbitrary strings and
  assert this.
- **Bounded work.** Paths, segment counts, and query strings are capped by
  [`MAX_PATH_BYTES`, `MAX_SEGMENTS`, and `MAX_SEARCH_BYTES`](/reference/limits-and-constants/),
  so a hostile URL cannot force unbounded allocation or recursion.
- **Strict decoding.** Percent-encoded path segments are decoded with strict
  UTF-8. An encoded slash (`%2F`) or backslash stays inside its segment and
  cannot fabricate extra segments; invalid sequences are rejected.
- **No filesystem or network access at runtime.** Routes are compiled into
  the binary. The scanner reads only the routes directory, refuses to follow
  symlinks that escape it, and rejects non-UTF-8 file names.

## What is not guaranteed

The router does not sanitize the *content* of a path for display. If you
render a pathname in your UI, that is CPUI text rendering, but if you use it
in a shell command, a filename, or a query to another service, apply the
usual escaping for that sink.

Query strings keep malformed percent sequences literally rather than
erroring, so treat parsed values as user data, not as validated tokens.

## Reporting a vulnerability

Please report security issues privately through the process in
[`SECURITY.md`](https://github.com/Alaric-senpai/leaf-router/blob/main/SECURITY.md)
rather than a public issue.

## See also

- [Limits and constants](/reference/limits-and-constants/)
- [Immediate mode](/concepts/immediate-mode/) — why repeated parsing is safe
- [Errors and diagnostics](/reference/errors-and-diagnostics/)

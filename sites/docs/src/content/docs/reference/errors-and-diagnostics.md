---
title: Errors and diagnostics
description: "Every build error and runtime parse error — exact messages, causes, and fixes."
---

Failures are typed, name the files involved, and never panic. Build-time
problems are `leaf_router_build::BuildError`s (surfaced when your
`build.rs` fails); runtime URL problems are `leaf_router::RouteError`s
(returned by `Location::parse`, `from_parts`, and the path-string
navigation methods). Message templates below use `{placeholders}` for the
variable parts.

## BuildError (route scanning and code generation)

`#[non_exhaustive]`; implements `Display` and `std::error::Error`. Your
`build.rs` typically propagates it with `?` or `.expect(...)`, which fails
the build with the message shown.

| Variant | Message | Cause | Fix |
|---|---|---|---|
| `MissingStateType` | `no state_type configured; call .state_type("crate::AppState")` | `build()` ran without `.state_type(...)` (or with an empty string) | set the path to your state type |
| `MissingOutDir` | `OUT_DIR is not set; run under Cargo` | `build()` ran outside Cargo | run the builder from a Cargo `build.rs` (or use `scan()` in tools) |
| `Io { path, message }` | `cannot read {path}: {message}` | the routes directory or a file cannot be read | check the path exists and is readable; run `cargo leaf check` |
| `InvalidName { name, reason }` | `invalid route name {name:?}: {reason}` | non-UTF-8 entry, invalid segment name, malformed parameter syntax, a `guard.rs` below the root, or a malformed `pub const TITLE` | fix the flagged name; guards live only at the root; `TITLE` must be one string literal |
| `SymlinkEscape { path, target }` | `symlink {path} escapes the routes root (target {target})` | a symlink in the tree points outside the routes directory | replace the symlink with a real file or move the target inside |
| `DuplicateRoute { first, second, pattern }` | `duplicate route {pattern:?}: {first} and {second} resolve to the same URL` | two pages produce the same URL — including through different `(groups)`, with different parameter names, static vs. group tricks, or an optional catch-all against its parent page | remove or rename one of the two pages |
| `CaseConflict { first, second, pattern }` | `route conflict {pattern:?}: {first} and {second} differ only in case` | URLs differ only by letter case (a collision on case-insensitive filesystems) | pick one spelling |
| `CatchAllConflict { first, second, detail }` | `catch-all conflict: {detail} ({first} / {second})` | a catch-all is not the last segment, has pages below it, or an optional catch-all competes with its parent's `page.rs` | make the catch-all a leaf; remove the competing parent page or the optional catch-all |
| `DuplicateParam { file, param }` | `duplicate parameter {param:?} in {file}` | one route repeats a parameter name (`[id]/[id]`, `[id]/[...id]`) | rename one of the parameters |

## RouteError (runtime URL parsing)

Returned by `Location::parse`, `Location::from_parts`, and the
path-string `Nav` methods (`push_path`, `replace_path`, and friends).
Arbitrary input never panics — worst case, these errors come back.

| Variant | Message | Trigger |
|---|---|---|
| `InvalidSegment(seg)` | `invalid path segment: {seg:?}` | a segment decodes to `.` or `..`, contains a decoded `/`, `\`, or control character, or a malformed percent escape such as `%2` |
| `InvalidEncoding(seg)` | `invalid percent-encoding: {seg:?}` | percent bytes are not valid UTF-8 (strict decoding) |
| `PathTooLong` | `path exceeds maximum length` | more than 2048 bytes of path |
| `TooManySegments` | `path has too many segments` | more than 128 segments |
| `SearchTooLong` | `query string exceeds maximum length` | more than 8192 bytes of query |

Query-string *contents* are deliberately lenient, unlike paths: malformed
percent sequences in the query are preserved literally and parsing never
fails (see [Search params](/concepts/search-params/)).

## Checking without building

`cargo leaf check` runs the same scanner and reports the same conflicts
with a failing exit code, plus warnings (exit code stays successful) for:

- a missing root `not_found.rs`;
- files inside the routes tree that no rule recognizes (pages must be
  named `page.rs`, `layout.rs`, `not_found.rs`, or `guard.rs`).

Use it in CI or before a build to see every problem at once. The `routes`
subcommand prints the resolved tree (`cargo leaf routes`,
`cargo leaf routes --json`) — see [CLI](/reference/cli/).

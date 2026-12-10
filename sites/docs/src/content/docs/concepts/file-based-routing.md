---
title: File-based routing
description: "Folders become URLs. Learn every file and folder convention, matching priority, and build-time conflicts."
---

File-based routing means one thing: **your folder tree is your route
table.** You do not register routes in code. You create a folder, put the
right file in it, and the build derives the URL, the parameters, and the
rendering wiring for you.

This page explains every convention. For the complete grammar in one place,
see [Route file conventions](/reference/route-file-conventions/).

## The routes directory

Everything lives under one directory — `src/routes/` by default. A build
script scans it whenever your app compiles (see
[Generated code](/reference/generated-code/) for how), so adding a page is
literally adding a file and recompiling.

```text
src/routes/
├── page.rs            ← the home page, URL: /
├── layout.rs          ← wraps everything below
├── not_found.rs       ← shown for unmatched URLs
├── guard.rs           ← optional navigation guard (root only)
├── about/
│   └── page.rs        ← URL: /about
└── users/
    └── [id]/
        └── page.rs    ← URL: /users/42, /users/ada, …
```

## The four special files

| File | Role |
|---|---|
| `page.rs` | Makes its folder a routable URL. The folder's path becomes the page's address. |
| `layout.rs` | Wraps the page in its folder and every page below it. Stays mounted while navigating between wrapped pages. |
| `not_found.rs` | Rendered when no route matches, or when navigation asks for not-found. Only the root one is used. |
| `guard.rs` | Optional. Runs before navigations complete and can allow or redirect them. Root only — a `guard.rs` anywhere else is a build error. |

Every page file exports a function with the same shape:

```rust
use super::Params;

pub fn page(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    params: &Params<'_>,
) {
    // Draw this screen with `ui`.
}
```

The four arguments, in order:

- `app` — your application state, by mutable reference. Name it `_app` when
  a page does not need it.
- `ui` — the CPUI interface for this frame. All drawing goes through it.
- `nav` — the navigation queue for this frame. Record intents such as
  `nav.push_path("/about")`; the router applies them after rendering. See
  [Navigation](/concepts/navigation/).
- `params` — this route's URL parameters, as a generated `Params` struct
  specific to the route. Layouts and `not_found` receive the same shape.

Two details worth knowing:

- `use super::Params;` works because the generator includes your file as a
  child module of a small wrapper that defines `Params`. You write page
  files as if `Params` were declared right above them.
- A layout additionally receives a `children` callback that renders the
  wrapped page or layout. Layouts are covered in
  [Layouts](/concepts/layouts/).

## Folder names are path segments

Each folder contributes one segment to the URL:

| Folder | URL segment | Matches |
|---|---|---|
| `about/` | `about` | Exactly `/about` |
| `[id]/` | any single segment | `/users/42` — captured as `id` |
| `[...rest]/` | one or more segments | `/docs/a/b/c` — captured as `rest` |
| `[[...rest]]/` | zero or more segments | `/docs` and `/docs/a/b` |
| `(marketing)/` | nothing | A grouping folder; contributes no segment |
| `_private/` | nothing (excluded) | Helpers and shared code live here, never routed |

Dynamic and catch-all segments are explained in
[Dynamic and catch-all](/concepts/dynamic-and-catch-all/). Groups and
private folders get their own sections below.

### Static segments

A plain folder name is a static segment. It matches only itself,
case-sensitively: `About/` and `about/` are different folders, and having
both is a build error (see Conflicts) because filesystems differ on case.

### Grouping folders: `(name)`

Group folders organize files without changing URLs. `(marketing)/pricing/`
with a `page.rs` serves `/pricing`. Groups are useful in two situations:

- Sharing a layout across pages that are not URL-neighbors — a group folder
  may carry its own `layout.rs`.
- Keeping alternative trees side by side, for example `(shop)/cart/` and
  `(info)/cart/`… but note only one of them can win: two pages resolving to
  the same URL are a conflict, groups or not.

### Private folders: `_private`

A folder whose name starts with `_` is excluded from routing entirely. Put
shared widgets, helpers, and page fragments there. Leaf Router never scans
inside it for routes, and `cargo leaf check` reports what it found there so
nothing is silently ignored by accident.

## Matching priority

When several routes could match a path, the winner is deterministic:

1. **Static** beats everything: `/users/new` wins over `/users/[id]`.
2. **Dynamic** (`[id]`) beats catch-alls.
3. **Catch-all** (`[...rest]`) beats optional catch-alls.
4. **Optional catch-all** (`[[...rest]]`) is last.

This ordering is part of the contract and is covered by tests, so you can
rely on it when you layer a specific page over a general one.

## Path normalization

Incoming paths — from `Router::from_path`, `nav.push_path`, links, or a
restored history — are normalized before matching:

- A leading slash is enforced; `""` becomes `"/"`.
- Empty segments collapse and a trailing slash is stripped: `/a//b/` is
  treated as `/a/b`.
- `.` and `..` segments are rejected, including percent-encoded forms such
  as `%2e%2e`. So are encoded separators (`%2F`) and invalid UTF-8.
- Segments are percent-decoded for display and matching, and re-encoded
  when a path is built back into a string.
- Length caps apply: paths are limited to 2048 bytes, 128 segments, and
  8192 bytes of query string. Oversized input is an error, never a panic
  or an unbounded allocation.

Matching itself is case-sensitive.

## Conflicts are build errors

Ambiguous trees fail the build with a message naming the files involved.
The conflict kinds are:

- **Duplicate URL.** Two pages resolve to the same URL — directly, or
  through different groups, e.g. `(a)/about/page.rs` and `(b)/about/page.rs`.
- **Case-only duplicates.** `About/page.rs` and `about/page.rs` would clash
  on case-insensitive filesystems.
- **Optional catch-all vs. parent page.** `docs/[[...rest]]/page.rs` already
  matches `/docs`, so `docs/page.rs` would be unreachable ambiguity.
- **Duplicate parameter name.** One route captures the same name twice,
  e.g. `[id]/[id]/`.
- **Catch-all not at the leaf.** `[...rest]/nested/page.rs` makes no sense:
  a catch-all already consumes the rest of the path.
- **Malformed names.** Empty or unbalanced brackets, non-UTF-8 file names,
  and symlinks that escape the routes directory are rejected.

Run `cargo leaf check` to see these without a full build, and
[cargo leaf routes](/reference/cli/) to print the resolved table.

## What is intentionally not supported

The router keeps a deliberately small surface. There are no loading states,
error boundaries, parallel or intercepting routes, metadata exports, or
route handlers — those belong on the web, not in a desktop binary. If a
folder contains a file the router does not recognize, `cargo leaf check`
tells you; it never guesses.

## See also

- [Dynamic and catch-all](/concepts/dynamic-and-catch-all/) — parameter
  segments in depth.
- [Layouts](/concepts/layouts/) — wrapping and nesting.
- [Route file conventions](/reference/route-file-conventions/) — the full
  reference table.

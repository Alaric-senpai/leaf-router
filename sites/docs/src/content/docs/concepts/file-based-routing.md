---
title: File-based routing
description: "Folders, page/layout/not_found files, groups, and private folders."
---
The routes directory mirrors the URL space. Folders become segments, and special files give folders their role:

| File or folder | Role |
|---|---|
| `page.rs` | Makes its folder a routable URL |
| `layout.rs` | Wraps pages and nested layouts in its folder |
| `not_found.rs` | Rendered for unmatched paths |
| `guard.rs` | Optional root-level navigation guard |
| `[id]/` | Dynamic segment matching one path segment |
| `[...rest]/` | Catch-all matching one or more segments |
| `[[...rest]]/` | Optional catch-all matching zero or more segments |
| `(group)/` | Grouping folder with no URL segment |
| `_private/` | Excluded from routing; free for helpers |

Page functions have the shape `page(app, ui, nav, params)` and layout functions additionally receive a `children` callback. Parameters for a route are available through a generated `Params` type, imported with `use super::Params;` inside the page file.

Matching follows a fixed priority: static segments first, then dynamic segments, then catch-alls, then optional catch-alls. Conflicting routes are reported at build time with the files involved.

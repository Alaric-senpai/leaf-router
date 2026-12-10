---
title: Route file conventions
description: "The full file-convention table and folder grammar."
---
| File or folder | Meaning |
|---|---|
| `page.rs` | Makes its folder a routable URL: `page(app, ui, nav, params)` |
| `layout.rs` | Wraps pages and layouts below it; receives `children` |
| `not_found.rs` | Rendered for unmatched paths and explicit not-found navigation |
| `guard.rs` (root only) | Optional navigation guard |
| `[name]/` | Dynamic segment, one path segment |
| `[...name]/` | Catch-all segment, one or more segments |
| `[[...name]]/` | Optional catch-all segment, zero or more segments |
| `(name)/` | Route group; contributes no URL segment, may carry a layout |
| `_name/` | Excluded from routing |

An optional `pub const TITLE: &str` in a `page.rs` sets the window title on arrival. Path normalization enforces a leading slash, strips trailing slashes, collapses empty segments, rejects `.` and `..`, and percent-decodes strictly as UTF-8. Matching is case-sensitive, with priority static, then dynamic, then catch-all, then optional catch-all.

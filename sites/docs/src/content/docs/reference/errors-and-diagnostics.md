---
title: Errors and diagnostics
description: "Each build error with its cause and fix."
---
Code generation reports problems as typed errors with the files involved, ready to surface as build failures:

- Duplicate routes that resolve to the same URL pattern, including through different groups.
- Routes that differ only in case, which would collide on case-insensitive filesystems.
- An optional catch-all competing with its parent folder's page.
- A catch-all that is not the final segment, or a repeated parameter name in one route.
- Invalid segment names, non-UTF-8 file names, and symlinks that escape the routes directory.

Runtime path parsing uses a single typed error for invalid segments, invalid percent-encoding, overlong paths, and excess segments or search length, and never panics on arbitrary input.

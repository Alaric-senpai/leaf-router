---
title: Router API
description: "Core, adapter, and build crate APIs."
---
The core crate provides the framework-independent pieces:

- `Location` — normalized path, raw search string, optional hash, lazily parsed `SearchParams`, and `to_url_string` round-tripping.
- `SearchParams` — repeated keys with `get`, `get_all`, `has`, and `iter`; immutable `set` and `remove`.
- `History` — back/forward entries with push truncation, a capacity cap, `replace`, and `to_paths`/`from_paths` persistence.
- `Nav` — queued intents: `push`, `push_path`, `replace`, `back`, `forward`, `refresh`, `redirect`, and `not_found`.
- `Router<R>` — owns history and the current route; `from_path` for initial locations, `apply` to commit intents (with guard support), and `apply_without_guard` for the common case.
- `Route` — the trait implemented by generated route enums.
- `ParamMap` and `ParamValue` — untyped parameter access for generic code.

The adapter crate provides the `Link` widget, navigation hooks, window management, and small CPUI helpers. Applications depend on CPUI directly and name `cpui::Ui` in their own code; the adapter does not re-export CPUI types. See [Generated code](/reference/generated-code/).

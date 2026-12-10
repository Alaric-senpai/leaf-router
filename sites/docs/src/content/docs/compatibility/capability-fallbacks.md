---
title: Capability fallbacks
description: "What works everywhere, what arrived in CPUI 0.1.4, and exactly how each feature behaves on CPUI 0.1.3."
---

Almost everything the router needs has been in CPUI since 0.1.3. Four
capabilities arrived later, in 0.1.4. On 0.1.3 those four degrade
gracefully — nothing breaks, and each has a documented workaround. This
page lists both groups so you know precisely what a version choice costs.

## Available since CPUI 0.1.3

| Capability | Used for |
|---|---|
| Widgets (`Widget`, `ui.add`) | The `Link` widget |
| Keyed scopes (`ui.key`) | Isolating widget state per route |
| Per-instance state (`ui.local`) | CPUI-side widget state (the router keeps its own) |
| Window identity (`ui.window`, `Window::named`) | One router per window |
| Opening windows (`ui.open_window`) | New-window links and `open_in_new_window` |
| Window titles (`ui.set_title`) | Page `TITLE` constants |
| Actions and keymaps | Optional keyboard shortcuts for navigation |
| Link-styled buttons (`Button::link`) | `Link` visuals from the theme |
| Command modifier input | Modified-click detection without a middle button |
| Offscreen rendering | Screenshot generation and navigation tests |

## Available since CPUI 0.1.4

| Capability | On 0.1.3 | Workaround |
|---|---|---|
| Back/forward input (`back_pressed` / `forward_pressed`) | No-op — `poll_back_forward` simply never fires | Bind Back/Forward to keys or buttons with CPUI actions/keymaps, e.g. `alt-left` / `alt-right`, calling `nav.back()` / `nav.forward()` |
| Middle-click (`middle_clicked`) | Middle-clicks are not detected; modified clicks still work via the command modifier | Treat command-click as the new-window gesture (the default `Link::new_window()` behavior already does) |
| Scroll offsets (`scroll_offset` / `set_scroll_offset`) | Reading returns `0.0` and restoring is a no-op — pages open at the top after Back/Forward | None needed in most apps; on 0.1.4+ scroll restoration works transparently (see [Scroll restoration](/concepts/scroll-restoration/)) |

## What this means in practice

On CPUI 0.1.3 an application loses three conveniences — hardware
Back/Forward buttons, middle-click, and scroll-position restoration — and
keeps everything else: routes, layouts, hooks, state, guards, titles,
search params, multi-window support, and the full CLI. None of the
fallbacks are silent failures in your own code paths; they are documented
behavior of the feature on that version.

## See also

- [Version matrix](/compatibility/version-matrix/) — supported releases.
- [How compatibility is maintained](/compatibility/how-maintained/) — how
  fallbacks are implemented and verified.
- [Navigation](/concepts/navigation/) — back/forward handling and the
  keymap recipe.
